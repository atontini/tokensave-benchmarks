//! Coexistence of TokenSave with a command-output optimizer such as RTK.
//!
//! No agent or model runs. Both programs get the hook events and commands that
//! an agent would produce, in isolated homes, and the run records what each one
//! does with them.

mod commands;
mod hooks;
mod install;
mod output;
mod report;
mod settings;

use std::ffi::OsStr;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use clap::Args;
use serde_json::{json, Value};

use crate::isolation::IsolatedEnv;
use crate::manifest;
use crate::plugin_hooks;
use crate::process;
use crate::search_quality::{self, Query, Repo, QUERIES};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Args)]
pub struct InteropArgs {
    /// The `tokensave` program. It must have `install` and the hook commands.
    #[arg(long = "external-bin")]
    binary: PathBuf,
    /// The optimizer, with the `rtk` command line.
    #[arg(long = "optimizer-bin")]
    optimizer: PathBuf,
    /// Directory with local clones named as the repositories of the query set.
    #[arg(long)]
    sources: Option<PathBuf>,
    /// Run only these repositories.
    #[arg(long, value_delimiter = ',')]
    only: Vec<String>,
    /// Report with every case.
    #[arg(long)]
    json: Option<PathBuf>,
    /// Summary tables.
    #[arg(long)]
    markdown: Option<PathBuf>,
}

/// One isolated home where both programs are on `PATH` under their names.
struct Sandbox {
    iso: IsolatedEnv,
    path: std::ffi::OsString,
    programs: PathBuf,
}

/// What one process did.
struct Executed {
    run: output::Run,
    stderr: String,
}

impl Sandbox {
    fn new(args: &InteropArgs) -> Result<Self> {
        let iso = IsolatedEnv::new("balanced")?;
        let programs = iso.root().join("programs");
        fs::create_dir(&programs)?;
        link(&args.binary, &programs.join("tokensave"))?;
        link(&args.optimizer, &programs.join("rtk"))?;
        let mut path = programs.clone().into_os_string();
        path.push(":/usr/local/bin:/usr/bin:/bin");
        Ok(Self {
            iso,
            path,
            programs,
        })
    }

    fn command(&self, cwd: &Path, program: &str) -> Command {
        // The optimizer and TokenSave are found by name, as an agent finds them.
        let linked = self.programs.join(program);
        let program = if linked.exists() {
            linked
        } else {
            PathBuf::from(program)
        };
        let mut command = plugin_hooks::isolated(&self.iso, cwd, &program);
        command
            // Where a real installation has it, so the paths that the
            // optimizer prints have the same length.
            .env("XDG_DATA_HOME", self.iso.home.join(".local/share"))
            .env("PATH", &self.path)
            .env("RTK_TELEMETRY_DISABLED", "1")
            .env("LC_ALL", "C");
        command
    }

    async fn execute<S: AsRef<OsStr>>(
        &self,
        cwd: &Path,
        program: &str,
        arguments: &[S],
        input: Option<&str>,
    ) -> Result<Executed> {
        let mut command = self.command(cwd, program);
        command.args(arguments);
        let input = match input {
            Some(text) => {
                let file = self.iso.root().join("input");
                fs::write(&file, text)?;
                Stdio::from(File::open(file)?)
            }
            None => Stdio::null(),
        };
        let done = process::output_reading(command, input, process::STEP_DEADLINE).await?;
        Ok(Executed {
            run: output::Run {
                stdout: String::from_utf8_lossy(&done.stdout).into_owned(),
                exit: done.status.code(),
            },
            stderr: String::from_utf8_lossy(&done.stderr).into_owned(),
        })
    }

    /// Like [`Self::execute`], for a step that must succeed.
    async fn step(&self, cwd: &Path, program: &str, arguments: &[&str]) -> Result<String> {
        let done = self.execute(cwd, program, arguments, None).await?;
        if done.run.exit != Some(0) {
            return Err(format!("{program} {arguments:?} failed: {}", done.stderr.trim()).into());
        }
        Ok(done.run.stdout)
    }

    async fn shell(&self, cwd: &Path, command: &str) -> Result<Executed> {
        self.execute(cwd, "sh", &["-c", command], None).await
    }

    /// Asks one hook about one tool call.
    async fn hook(
        &self,
        cwd: &Path,
        program: &str,
        arguments: &[&str],
        tool: &str,
        input: &Value,
    ) -> Result<hooks::Decision> {
        let event = json!({
            "session_id": "interop",
            "hook_event_name": "PreToolUse",
            "tool_name": tool,
            "tool_input": input,
            "cwd": cwd,
        });
        let done = self
            .execute(cwd, program, arguments, Some(&event.to_string()))
            .await?;
        if done.run.exit != Some(0) {
            return Err(format!("{program} {arguments:?} failed: {}", done.stderr.trim()).into());
        }
        Ok(hooks::decision(&done.run.stdout)?)
    }
}

#[cfg(unix)]
fn link(target: &Path, link: &Path) -> Result<()> {
    Ok(std::os::unix::fs::symlink(target.canonicalize()?, link)?)
}

#[cfg(not(unix))]
fn link(_target: &Path, _link: &Path) -> Result<()> {
    Err("interop runs on Unix only".into())
}

async fn execute(mut args: InteropArgs) -> Result<bool> {
    args.binary = args.binary.canonicalize()?;
    args.optimizer = args.optimizer.canonicalize()?;
    let suite = search_quality::load(QUERIES)?;
    if let Some(name) = args
        .only
        .iter()
        .find(|name| suite.repo.iter().all(|repo| repo.name != **name))
    {
        return Err(format!("--only names an unknown repository: {name}").into());
    }

    let sandbox = Sandbox::new(&args)?;
    let versions = json!({
        "tokensave": sandbox.step(sandbox.iso.root(), "tokensave", &["--version"]).await?.trim(),
        "optimizer": sandbox.step(sandbox.iso.root(), "rtk", &["--version"]).await?.trim(),
    });

    eprintln!("hooks");
    let hook_report = hooks::run(&sandbox).await?;
    eprintln!("install");
    let install = install::run(&args).await?;

    let mut commands = Vec::new();
    let mut answers = Vec::new();
    let mut accounting = Vec::new();
    let mut datasets = Vec::new();
    for repo in &suite.repo {
        if !args.only.is_empty() && !args.only.contains(&repo.name) {
            continue;
        }
        let queries: Vec<&Query> = suite
            .query
            .iter()
            .filter(|query| query.repo == repo.name)
            .collect();
        eprintln!("{}", repo.name);
        let measured = run_repo(&args, repo, &queries).await?;
        commands.extend(measured.commands);
        answers.extend(measured.answers);
        accounting.push(measured.accounting);
        datasets.push(manifest::DatasetRevision {
            name: repo.name.clone(),
            source: repo.url.clone(),
            git_ref: None,
            commit: Some(repo.commit.clone()),
            tracked_files: None,
        });
    }

    let run = manifest::build_manifest(
        "interop",
        manifest::detect_external_execution(&args.binary).await,
        None,
        None,
        "balanced",
        "warm",
        None,
        0,
        1,
        datasets,
        report::disclosures(),
    );
    let measured = report::Measured {
        versions,
        hooks: hook_report,
        install,
        commands,
        answers,
        accounting,
    };
    if let Some(path) = &args.json {
        let document = json!({"manifest": run, "results": measured});
        fs::write(path, serde_json::to_string_pretty(&document)? + "\n")?;
    }
    let markdown = report::markdown(&run, &measured);
    match &args.markdown {
        Some(path) => fs::write(path, markdown)?,
        None => print!("{markdown}"),
    }
    Ok(measured.passed())
}

struct RepoRun {
    commands: Vec<commands::Comparison>,
    answers: Vec<commands::Answer>,
    accounting: report::Accounting,
}

/// Each repository gets its own home, so the ledgers of both tools hold only
/// what this repository ran.
async fn run_repo(args: &InteropArgs, repo: &Repo, queries: &[&Query]) -> Result<RepoRun> {
    let sandbox = Sandbox::new(args)?;
    let root = sandbox.iso.root().join(&repo.name);
    let source = args.sources.as_ref().map(|path| path.join(&repo.name));
    plugin_hooks::check_out(
        &sandbox.iso,
        &root,
        source.as_deref(),
        &repo.url,
        &repo.commit,
    )
    .await?;
    sandbox
        .step(&root, "tokensave", &["init", "--no-git-hook"])
        .await?;

    let commands = commands::compare(&sandbox, &root, &repo.name).await?;
    let (answers, mut accounting) = commands::answers(&sandbox, &root, repo, queries).await?;
    commands::optimizer_recorded(&sandbox, &root, &mut accounting).await?;
    accounting.tokensave_recorded = commands::tokensave_recorded(&sandbox, &root).await?;
    accounting.optimizer_ran += commands
        .iter()
        .filter(|comparison| comparison.rewritten.is_some())
        .count();
    Ok(RepoRun {
        commands,
        answers,
        accounting,
    })
}

pub async fn run(args: InteropArgs) -> std::result::Result<bool, String> {
    execute(args).await.map_err(|error| error.to_string())
}
