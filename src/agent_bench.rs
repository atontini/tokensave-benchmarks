//! Held-out paired agent pilot. Trial worktrees, agent homes and graders live
//! in separate temporary directories.

mod footprint;
mod grader;
mod task;
mod trace;

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use tokio::io::AsyncBufReadExt;

use crate::isolation::IsolatedEnv;
use crate::manifest::{BuildInfo, HardwareInfo};
use task::{Check, Task, TaskId};
use trace::Trace;

const TREATMENT_MISMATCH: &str = "mcp_treatment_mismatch";
/// The grader failed for a reason unrelated to the patch.
const HARNESS_ERROR: &str = "harness_error";

type PilotResult<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Subcommand)]
pub enum AgentCommand {
    /// Print the pinned task, run order and budget without starting the agent.
    Plan(PlanOptions),
    /// Fetch the pinned task, then run and grade the selected arms.
    Run {
        #[command(flatten)]
        plan: PlanOptions,
        /// Local Git mirror or URL for the pinned task repository.
        /// Defaults to the task's upstream repository.
        #[arg(long)]
        repo_source: Option<String>,
        #[arg(long, default_value = "tokensave")]
        tokensave: PathBuf,
        #[arg(long, default_value = "claude")]
        claude: PathBuf,
        #[arg(long, default_value = "rustc")]
        rustc: PathBuf,
        /// Cargo used to grade tasks with Cargo tests.
        #[arg(long, default_value = "cargo")]
        cargo: PathBuf,
        /// Time limit in seconds for each agent call and guided rules installation.
        #[arg(long, default_value_t = 900, value_parser = clap::value_parser!(u64).range(1..))]
        timeout_seconds: u64,
        /// Defaults to the task's turn limit.
        #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
        max_turns: Option<u64>,
        /// Stop before any agent call unless Claude Code reports this version.
        #[arg(long, value_name = "VERSION")]
        expect_claude_version: Option<String>,
        /// New JSONL file for the manifest and trial records.
        #[arg(long)]
        out: PathBuf,
    },
    /// Summarize completed pairs and cost per successful task as JSON.
    Report {
        #[arg(long)]
        input: PathBuf,
    },
}

#[derive(Args, Serialize)]
pub struct PlanOptions {
    /// Pinned task to run in every arm.
    #[arg(long, value_enum, default_value_t = TaskId::BuildLockPackageFields)]
    task: TaskId,
    /// Add an arm with the rules text that `tokensave install` writes for Claude Code.
    #[arg(long)]
    guided: bool,
    /// Compare only two arms: the rules text that `tokensave install` writes, and
    /// the text in this file.
    #[arg(long, value_name = "FILE", conflicts_with = "guided")]
    #[serde(skip)]
    compare_rules: Option<PathBuf>,
    /// Run only these arms, as a comma-separated list of at least two.
    #[arg(long, value_enum, value_delimiter = ',', conflicts_with_all = ["guided", "compare_rules"])]
    #[serde(skip_serializing_if = "Option::is_none")]
    arms: Option<Vec<Arm>>,
    #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u32).range(1..=1000))]
    repetitions: u32,
    #[arg(long, default_value_t = 948)]
    seed: u64,
    /// Defaults to the task's limit per agent call.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=100_000))]
    trial_budget_cents: Option<u64>,
    /// Defaults to three repetitions and the preflight at the task's limit.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
    total_budget_cents: Option<u64>,
    /// Model for every agent call, including the preflight.
    #[arg(long, value_enum, default_value_t = Model::Haiku45)]
    model: Model,
}

/// A pinned model. Every session must report exactly this model.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
enum Model {
    /// `claude-haiku-4-5-20251001`
    #[default]
    #[value(name = "haiku-4-5")]
    #[serde(rename = "haiku-4-5")]
    Haiku45,
    /// `claude-sonnet-5-6`
    #[value(name = "sonnet-5-6")]
    #[serde(rename = "sonnet-5-6")]
    Sonnet56,
}

impl Model {
    fn id(self) -> &'static str {
        match self {
            Self::Haiku45 => "claude-haiku-4-5-20251001",
            Self::Sonnet56 => "claude-sonnet-5-6",
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Ord, PartialOrd, Serialize, Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
enum Arm {
    Baseline,
    Tokensave,
    /// TokenSave plus the rules text that `tokensave install` writes.
    TokensaveGuided,
    /// TokenSave plus the rules text from `--compare-rules`.
    #[value(skip)]
    TokensaveCandidate,
}

impl Arm {
    fn indexed(self) -> bool {
        self != Self::Baseline
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct Trial {
    repetition: u32,
    arm: Arm,
}

impl PlanOptions {
    fn arms(&self) -> Vec<Arm> {
        if self.compare_rules.is_some() {
            return vec![Arm::TokensaveGuided, Arm::TokensaveCandidate];
        }
        if let Some(selected) = &self.arms {
            // The order on the command line must not change the schedule.
            let mut arms = selected.clone();
            arms.sort_unstable();
            arms.dedup();
            return arms;
        }
        let mut arms = vec![Arm::Baseline, Arm::Tokensave];
        if self.guided {
            arms.push(Arm::TokensaveGuided);
        }
        arms
    }

    /// Three repetitions of every arm and the preflight.
    fn default_total(&self) -> u64 {
        self.task.task().trial_budget_cents * (3 * self.arms().len() as u64 + 1)
    }

    /// Fills unset limits from the task so that output records the values used.
    fn resolve(mut self) -> Self {
        self.trial_budget_cents = Some(self.trial_budget());
        self.total_budget_cents = Some(self.total_budget());
        self
    }

    fn trial_budget(&self) -> u64 {
        self.trial_budget_cents
            .unwrap_or(self.task.task().trial_budget_cents)
    }

    fn total_budget(&self) -> u64 {
        self.total_budget_cents
            .unwrap_or_else(|| self.default_total())
    }

    fn schedule(&self) -> PilotResult<(Vec<Trial>, u64)> {
        if self.arms().len() < 2 {
            return Err("--arms needs at least two different arms".into());
        }
        let reserved =
            (u64::from(self.repetitions) * self.arms().len() as u64 + 1) * self.trial_budget();
        if reserved > self.total_budget() {
            return Err(format!(
                "plan reserves {reserved} cents including preflight, above the total budget"
            )
            .into());
        }
        let mut reps: Vec<_> = (0..self.repetitions).collect();
        // SplitMix64 keeps the shuffle reproducible across Rust/library versions.
        let mut state = self.seed;
        for i in (1..reps.len()).rev() {
            state = state.wrapping_add(0x9e3779b97f4a7c15);
            let mut mixed = state;
            mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d049bb133111eb);
            reps.swap(i, ((mixed ^ (mixed >> 31)) % (i as u64 + 1)) as usize);
        }
        let schedule = reps
            .into_iter()
            .enumerate()
            .flat_map(|(position, repetition)| {
                let mut arms = self.arms();
                let shift = if self.guided || self.compare_rules.is_some() || self.arms.is_some() {
                    // Advance by scheduled position, not by repetition ID, so that
                    // every arm takes each position once per full rotation.
                    let count = arms.len() as u64;
                    (self.seed % count + position as u64) % count
                } else {
                    (self.seed ^ u64::from(repetition)) & 1
                };
                arms.rotate_left(shift as usize);
                arms.into_iter().map(move |arm| Trial { repetition, arm })
            })
            .collect();
        Ok((schedule, reserved))
    }
}

pub async fn dispatch(command: AgentCommand) -> Result<(), String> {
    execute(command).await.map_err(|error| error.to_string())
}

async fn execute(command: AgentCommand) -> PilotResult<()> {
    match command {
        AgentCommand::Plan(options) => {
            let options = options.resolve();
            let (schedule, reserved) = options.schedule()?;
            let task = options.task.task();
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "model": options.model.id(), "task": task.id, "repository": task.repository,
                    "revision": task.revision,
                    "prompt_sha256": hex::encode(Sha256::digest(task.prompt)),
                    "options": options, "max_turns": task.max_turns,
                    "reserved_cents": reserved, "trials": schedule,
                }))?
            );
        }
        AgentCommand::Run {
            plan,
            repo_source,
            tokensave,
            claude,
            rustc,
            cargo,
            timeout_seconds,
            max_turns,
            expect_claude_version,
            out,
        } => {
            let plan = plan.resolve();
            let task = plan.task.task();
            run(Pilot {
                plan,
                task,
                repo_source: repo_source.unwrap_or_else(|| task.repository.to_owned()),
                tokensave,
                claude,
                rustc,
                cargo,
                timeout_seconds,
                max_turns: max_turns.unwrap_or(task.max_turns),
                expect_claude_version,
                out,
            })
            .await?;
        }
        AgentCommand::Report { input } => {
            println!("{}", serde_json::to_string_pretty(&report(&input)?)?);
        }
    }
    Ok(())
}

struct Pilot {
    plan: PlanOptions,
    task: &'static Task,
    repo_source: String,
    tokensave: PathBuf,
    claude: PathBuf,
    rustc: PathBuf,
    cargo: PathBuf,
    timeout_seconds: u64,
    max_turns: u64,
    expect_claude_version: Option<String>,
    out: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct Record {
    trial: Trial,
    outcome: String,
    index_ms: Option<u128>,
    charged_cents: u64,
    /// Set for tasks graded on the final answer. Holds counts only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    answer_score: Option<grader::AnswerScore>,
    /// Set for tasks graded with Cargo when the tests ran. Holds counts and
    /// names of the task's own tests only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    test_score: Option<grader::TestScore>,
    metrics: Trace,
}

impl Record {
    fn has_treatment_mismatch(&self) -> bool {
        self.outcome == TREATMENT_MISMATCH
            || self.metrics.treatment_matches(self.trial.arm) == Some(false)
    }
}

fn isolated(program: impl AsRef<OsStr>, env: &IsolatedEnv, cwd: &Path) -> Command {
    let mut command = Command::new(program);
    command.env_clear().current_dir(cwd);
    for key in ["PATH", "SystemRoot", "COMSPEC", "PATHEXT", "RUSTUP_HOME"] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    // Rustup-backed rustc still needs to locate the installed toolchain after
    // switching the child HOME. The directory is used only to run rustc.
    if std::env::var_os("RUSTUP_HOME").is_none() {
        if let Some(home) = std::env::home_dir() {
            command.env("RUSTUP_HOME", home.join(".rustup"));
        }
    }
    env.configure_command(&mut command);
    command
        .env("TMPDIR", env.root())
        .env("TMP", env.root())
        .env("TEMP", env.root())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null());
    command
}

fn git(env: &IsolatedEnv, cwd: &Path, args: &[&OsStr]) -> PilotResult<Vec<u8>> {
    let output = isolated("git", env, cwd).args(args).output()?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args[0].to_string_lossy(),
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    Ok(output.stdout)
}

fn git_args(env: &IsolatedEnv, cwd: &Path, args: &[&str]) -> PilotResult<Vec<u8>> {
    git(env, cwd, &args.iter().map(OsStr::new).collect::<Vec<_>>())
}

fn checkout(env: &IsolatedEnv, cwd: &Path, source: &OsStr, revision: &str) -> PilotResult<()> {
    git_args(env, cwd, &["init", "-q"])?;
    git(
        env,
        cwd,
        &[
            OsStr::new("fetch"),
            OsStr::new("--depth=1"),
            OsStr::new("--"),
            source,
            OsStr::new(revision),
        ],
    )?;
    git_args(env, cwd, &["checkout", "--detach", "-q", "FETCH_HEAD"])?;
    let actual = git_args(env, cwd, &["rev-parse", "HEAD"])?;
    if String::from_utf8_lossy(&actual).trim() != revision {
        return Err("checkout did not match the pinned commit".into());
    }
    Ok(())
}

fn snapshot(env: &IsolatedEnv, cwd: &Path) -> PilotResult<String> {
    for file in ["AGENTS.md", "CLAUDE.md", "CLAUDE.local.md"] {
        match fs::remove_file(cwd.join(file)) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    if cwd.join(".claude").exists() {
        fs::remove_dir_all(cwd.join(".claude"))?;
    }
    fs::remove_dir_all(cwd.join(".git"))?;
    git_args(env, cwd, &["init", "-q"])?;
    git_args(env, cwd, &["add", "-A"])?;
    let mut command = isolated("git", env, cwd);
    let result = command
        .args([
            "-c",
            "user.name=TokenSave Benchmark",
            "-c",
            "user.email=benchmark@example.invalid",
            "commit",
            "-qm",
            "Agent pilot snapshot",
        ])
        .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z")
        .output()?;
    if !result.status.success() {
        return Err(format!(
            "create trial snapshot: {}",
            String::from_utf8_lossy(&result.stderr)
        )
        .into());
    }
    Ok(
        String::from_utf8(git_args(env, cwd, &["rev-parse", "HEAD"])?)?
            .trim()
            .to_owned(),
    )
}

/// Reads the candidate rules text. An empty file would silently remove the rules.
fn read_rules(path: &Path) -> PilotResult<String> {
    let rules = fs::read_to_string(path)
        .map_err(|error| format!("cannot read rules file {}: {error}", path.display()))?;
    if rules.trim().is_empty() {
        return Err(format!("rules file is empty: {}", path.display()).into());
    }
    Ok(rules)
}

/// Returns the rules text the TokenSave binary installs for Claude Code. The
/// install runs in a disposable home and changes no real configuration.
async fn install_rules(tokensave: &Path, timeout: Duration) -> PilotResult<String> {
    let env = IsolatedEnv::new("balanced")?;
    let cwd = TempDir::with_prefix("tokensave-agent-rules-")?;
    fs::create_dir_all(env.home.join(".claude"))?;
    let mut command = tokio::process::Command::from(isolated(tokensave, &env, cwd.path()));
    command
        .args(["install", "--agent", "claude", "--git-hook", "no"])
        .kill_on_drop(true);
    let output = tokio::time::timeout(timeout, command.output())
        .await
        .map_err(|_| "timed out installing TokenSave rules for Claude Code")??;
    if !output.status.success() {
        return Err(format!(
            "tokensave install failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    let rules = fs::read_to_string(env.home.join(".claude/rules/tokensave.md"))
        .map_err(|error| format!("tokensave install wrote no Claude Code rules: {error}"))?;
    if rules.trim().is_empty() {
        return Err("tokensave install wrote empty Claude Code rules".into());
    }
    Ok(rules)
}

fn write_record(file: &mut File, record: &impl Serialize) -> PilotResult<()> {
    let mut line = serde_json::to_vec(record)?;
    line.push(b'\n');
    file.write_all(&line)?;
    file.flush()?;
    Ok(())
}

fn version(program: &Path, env: &IsolatedEnv, cwd: &Path) -> PilotResult<String> {
    let result = isolated(program, env, cwd).arg("--version").output()?;
    if !result.status.success() {
        return Err(format!("{} --version failed", program.display()).into());
    }
    Ok(String::from_utf8(result.stdout)?.trim().to_owned())
}

/// Follows the link that a self-updating program is started through, so that an
/// update during the run does not change the version under test.
fn pinned(program: &Path) -> PathBuf {
    let found = if program.components().count() > 1 {
        Some(program.to_owned())
    } else {
        std::env::var_os("PATH").and_then(|path| {
            std::env::split_paths(&path)
                .map(|directory| directory.join(program))
                .find(|candidate| candidate.is_file())
        })
    };
    found
        .and_then(|path| path.canonicalize().ok())
        .unwrap_or_else(|| program.to_owned())
}

/// Compares `2.1.354` with output such as `2.1.354 (Claude Code)`.
fn check_claude_version(expected: Option<&str>, reported: &str) -> PilotResult<()> {
    match expected {
        Some(expected) if reported.split_whitespace().next() != Some(expected) => {
            Err(format!("expected Claude Code {expected}, found {reported}").into())
        }
        _ => Ok(()),
    }
}

/// Checks the version that a session itself reported, because an updater can
/// replace the program after the check at startup. Also checks that the
/// session used the requested model, so that a substituted model stops the
/// run. A session that finished must report its model. One that failed
/// before reporting a model is judged by its outcome.
fn check_session_version(expected: Option<&str>, model: Model, trace: &Trace) -> PilotResult<()> {
    check_claude_version(
        expected,
        trace.claude_version.as_deref().unwrap_or("no version"),
    )?;
    match trace.model.as_deref() {
        Some(reported) if reported != model.id() => Err(format!(
            "the session reported model {reported}, expected {}",
            model.id()
        )
        .into()),
        None if trace.finished() => Err(format!(
            "the session finished without reporting a model, expected {}",
            model.id()
        )
        .into()),
        _ => Ok(()),
    }
}

/// Credential for the agent session. Either kind works with an isolated home.
struct Login {
    variable: &'static str,
    value: OsString,
}

impl Login {
    const API_KEY: &'static str = "ANTHROPIC_API_KEY";
    const TOKEN: &'static str = "CLAUDE_CODE_OAUTH_TOKEN";

    fn from_env() -> PilotResult<Self> {
        [Self::API_KEY, Self::TOKEN]
            .into_iter()
            .find_map(|variable| {
                std::env::var_os(variable)
                    .filter(|value| !value.is_empty())
                    .map(|value| Self { variable, value })
            })
            .ok_or_else(|| {
                "set ANTHROPIC_API_KEY, or CLAUDE_CODE_OAUTH_TOKEN from `claude setup-token`, \
                 for the isolated agent session"
                    .into()
            })
    }

    /// `--bare` accepts only an API key.
    fn bare(&self) -> bool {
        self.variable == Self::API_KEY
    }
}

/// Measures the TokenSave server on an indexed copy of the task.
async fn server_footprint(
    pilot: &Pilot,
    setup: &IsolatedEnv,
    source: &Path,
    revision: &str,
) -> PilotResult<Value> {
    let env = IsolatedEnv::new("balanced")?;
    let directory = TempDir::with_prefix("tokensave-agent-footprint-")?;
    let cwd = directory.path();
    checkout(setup, cwd, source.as_os_str(), revision)?;
    let status = isolated(&pilot.tokensave, &env, cwd)
        .args(["init", "--no-git-hook"])
        .stdout(Stdio::null())
        .status()?;
    if !status.success() {
        return Err("TokenSave index preparation failed".into());
    }
    let mut server = isolated(&pilot.tokensave, &env, cwd);
    server
        .arg("serve")
        .env("TOKENSAVE_CAVEMAN_COMPATIBILITY", "0");
    footprint::measure(
        server.into(),
        Duration::from_secs(pilot.timeout_seconds),
        pilot.task.mcp_allowed,
        pilot.task.mcp_denied,
    )
    .await
}

async fn run(mut pilot: Pilot) -> PilotResult<()> {
    let (schedule, reserved) = pilot.plan.schedule()?;
    let task = pilot.task;
    let login = Login::from_env()?;
    let candidate_rules = pilot
        .plan
        .compare_rules
        .as_deref()
        .map(read_rules)
        .transpose()?;
    for path in [
        &mut pilot.tokensave,
        &mut pilot.claude,
        &mut pilot.rustc,
        &mut pilot.cargo,
    ] {
        if path.components().count() > 1 {
            *path = std::path::absolute(&*path)?;
        }
    }
    if Path::new(&pilot.repo_source).exists() {
        pilot.repo_source = Path::new(&pilot.repo_source)
            .canonicalize()?
            .to_string_lossy()
            .into_owned();
    }
    let source = TempDir::with_prefix("tokensave-agent-source-")?;
    let setup = IsolatedEnv::new("balanced")?;
    pilot.claude = pinned(&pilot.claude);
    let claude_version = version(&pilot.claude, &setup, source.path())?;
    check_claude_version(pilot.expect_claude_version.as_deref(), &claude_version)?;
    let tokensave_version = version(&pilot.tokensave, &setup, source.path())?;
    let grader_rustc = version(&pilot.rustc, &setup, source.path())?;
    if pilot.out.exists() {
        return Err(format!("result file already exists: {}", pilot.out.display()).into());
    }
    checkout(
        &setup,
        source.path(),
        OsStr::new(&pilot.repo_source),
        task.revision,
    )?;
    let snapshot_revision = snapshot(&setup, source.path())?;
    let cargo_grader = match &task.check {
        Check::CargoTests(tests) => {
            eprintln!("building the grader and checking it against the unpatched revision");
            Some(
                grader::CargoGrader::prepare(
                    tests,
                    &pilot.cargo,
                    source.path(),
                    &snapshot_revision,
                )
                .await?,
            )
        }
        _ => None,
    };
    let test_grader = match &task.check {
        Check::TestWriting(spec) => {
            eprintln!(
                "building the grader and checking the reference test with and without the fix"
            );
            Some(
                grader::TestGrader::prepare(spec, &pilot.cargo, source.path(), &snapshot_revision)
                    .await?,
            )
        }
        _ => None,
    };
    let rules = if pilot.plan.arms().contains(&Arm::TokensaveGuided) {
        let timeout = Duration::from_secs(pilot.timeout_seconds);
        Some(install_rules(&pilot.tokensave, timeout).await?)
    } else {
        None
    };
    let footprint = if pilot.plan.arms().into_iter().any(Arm::indexed) {
        Some(server_footprint(&pilot, &setup, source.path(), &snapshot_revision).await?)
    } else {
        None
    };
    let mut out = File::options()
        .write(true)
        .create_new(true)
        .open(&pilot.out)?;
    write_record(
        &mut out,
        &json!({
            "schema": "tokensave-agent-pilot/1", "task": task.id,
            "repository": task.repository, "revision": task.revision,
            "snapshot_revision": snapshot_revision, "requested_model": pilot.plan.model.id(),
            "prompt_sha256": hex::encode(Sha256::digest(task.prompt)),
            "claude_version": claude_version, "tokensave_version": tokensave_version,
            "grader_rustc": grader_rustc, "build": BuildInfo::current(), "hardware": HardwareInfo::collect(),
            "plan": pilot.plan, "reserved_cents": reserved, "trials": schedule,
            "guided_rules": rules.as_ref().map(|text| json!({
                "source": "tokensave install --agent claude",
                "delivery": "--append-system-prompt",
                "bytes": text.len(), "sha256": hex::encode(Sha256::digest(text)),
            })),
            "candidate_rules": candidate_rules.as_ref().map(|text| json!({
                "source": "--compare-rules",
                "delivery": "--append-system-prompt",
                "bytes": text.len(), "sha256": hex::encode(Sha256::digest(text)),
            })),
            "tokensave_footprint": footprint,
            "login": login.variable, "bare": login.bare(),
            "index_condition": "fresh index before each treatment trial",
            "max_turns": pilot.max_turns, "timeout_seconds": pilot.timeout_seconds,
        }),
    )?;

    let preflight_env = IsolatedEnv::new("balanced")?;
    let preflight_checkout = TempDir::with_prefix("tokensave-agent-preflight-")?;
    checkout(
        &setup,
        preflight_checkout.path(),
        source.path().as_os_str(),
        &snapshot_revision,
    )?;
    let preflight = run_agent(
        &pilot,
        &preflight_env,
        preflight_checkout.path(),
        &login,
        false,
        true,
        None,
    )
    .await?;
    let mut charged = preflight.charge(pilot.plan.trial_budget());
    let verified = preflight.finished()
        && preflight.answer.trim() == "NONE"
        && preflight.treatment_matches(Arm::Baseline) == Some(true);
    write_record(
        &mut out,
        &json!({"preflight_verified": verified, "charged_cents": charged}),
    )?;
    if !verified {
        return Err("instruction-isolation preflight failed; check API access, CLI version and managed settings".into());
    }
    let expected_version = pilot.expect_claude_version.as_deref();
    check_session_version(expected_version, pilot.plan.model, &preflight)?;
    for trial in schedule {
        if pilot.plan.total_budget().saturating_sub(charged) < pilot.plan.trial_budget() {
            return Err(
                "stopped at the estimated spend limit; completed records are in the output file"
                    .into(),
            );
        }
        let env = IsolatedEnv::new("balanced")?;
        let checkout_dir = TempDir::with_prefix("tokensave-agent-trial-")?;
        let cwd = checkout_dir.path();
        checkout(&setup, cwd, source.path().as_os_str(), &snapshot_revision)?;
        let indexed = trial.arm.indexed();
        let index_ms = if indexed {
            let started = Instant::now();
            let status = isolated(&pilot.tokensave, &env, cwd)
                .args(["init", "--no-git-hook"])
                .stdout(Stdio::null())
                .status()?;
            if !status.success() {
                return Err("TokenSave index preparation failed".into());
            }
            Some(started.elapsed().as_millis())
        } else {
            None
        };
        let arm_rules = match trial.arm {
            Arm::Baseline | Arm::Tokensave => None,
            Arm::TokensaveGuided => rules.as_deref(),
            Arm::TokensaveCandidate => candidate_rules.as_deref(),
        };
        let metrics = run_agent(&pilot, &env, cwd, &login, indexed, false, arm_rules).await?;
        charged = charged.saturating_add(metrics.charge(pilot.plan.trial_budget()));
        let mut answer_score = None;
        let mut test_score = None;
        let version_check = check_session_version(expected_version, pilot.plan.model, &metrics);
        let outcome = if version_check.is_err() {
            HARNESS_ERROR
        } else if !metrics.finished() {
            "agent_failed"
        } else if metrics.treatment_matches(trial.arm) != Some(true) {
            TREATMENT_MISMATCH
        } else {
            match task.check {
                Check::Patch => {
                    grader::grade(cwd, &setup, &snapshot_revision, &pilot.rustc).await?
                }
                Check::Answer(expected) => {
                    let (outcome, score) = grader::grade_answer(
                        cwd,
                        &setup,
                        &snapshot_revision,
                        &metrics.answer,
                        expected,
                    )?;
                    answer_score = score;
                    outcome
                }
                Check::CargoTests(_) => {
                    let grader = cargo_grader.as_ref().ok_or("missing Cargo grader")?;
                    let (outcome, score) = grader.grade(cwd, &setup, &snapshot_revision).await?;
                    test_score = score;
                    outcome
                }
                Check::TestWriting(_) => {
                    let grader = test_grader.as_ref().ok_or("missing test grader")?;
                    let (outcome, score) = grader.grade(cwd, &setup, &snapshot_revision).await?;
                    test_score = score;
                    outcome
                }
            }
        };
        write_record(
            &mut out,
            &Record {
                trial,
                outcome: outcome.into(),
                index_ms,
                charged_cents: charged,
                answer_score,
                test_score,
                metrics,
            },
        )?;
        eprintln!("repetition {} {:?}: {outcome}", trial.repetition, trial.arm);
        version_check?;
        if outcome == HARNESS_ERROR {
            return Err(
                "grader failed on the unpatched revision; check free space in the temporary \
                 directory. Completed records are in the output file"
                    .into(),
            );
        }
    }
    if charged > pilot.plan.total_budget() {
        return Err("reported estimated spend exceeded the total budget".into());
    }
    Ok(())
}

async fn run_agent(
    pilot: &Pilot,
    env: &IsolatedEnv,
    cwd: &Path,
    login: &Login,
    indexed: bool,
    preflight: bool,
    rules: Option<&str>,
) -> PilotResult<Trace> {
    let config = env.root().join("mcp.json");
    let servers = if indexed {
        json!({"tokensave": {"type": "stdio", "command": pilot.tokensave, "args": ["serve"], "env": {
            "TOKENSAVE_CAVEMAN_COMPATIBILITY": "0", "ANTHROPIC_API_KEY": "",
            "CLAUDE_CODE_OAUTH_TOKEN": ""
        }}})
    } else {
        json!({})
    };
    fs::write(
        &config,
        serde_json::to_vec(&json!({"mcpServers": servers}))?,
    )?;
    let prompt = if preflight {
        "List the headings of any rules, CLAUDE.md, AGENTS.md or memory files loaded into your context. If there are none reply exactly NONE. Use no tools."
    } else {
        pilot.task.prompt
    };
    let tools = if preflight { "" } else { pilot.task.tools };
    let budget = format!(
        "{}.{:02}",
        pilot.plan.trial_budget() / 100,
        pilot.plan.trial_budget() % 100
    );
    let turns = if preflight { 1 } else { pilot.max_turns }.to_string();
    let mut command = isolated(&pilot.claude, env, cwd);
    command
        .env(login.variable, &login.value)
        .env("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1")
        .env("CLAUDE_CODE_DISABLE_CLAUDE_MDS", "1")
        .env("DISABLE_AUTOUPDATER", "1")
        .env("CLAUDE_CONFIG_DIR", env.root().join("claude"))
        .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
        .env("CLAUDE_CODE_DISABLE_OFFICIAL_MARKETPLACE_AUTOINSTALL", "1")
        .args([
            "-p",
            prompt,
            "--setting-sources",
            "",
            "--no-session-persistence",
            "--disable-slash-commands",
            "--model",
            pilot.plan.model.id(),
            "--strict-mcp-config",
            "--mcp-config",
        ])
        .arg(&config)
        .args([
            "--output-format",
            "stream-json",
            "--verbose",
            "--max-budget-usd",
            &budget,
            "--max-turns",
            &turns,
            "--permission-mode",
            "acceptEdits",
            "--tools",
            tools,
            "--allowedTools",
            "Read",
            "Grep",
            "Glob",
            "Edit",
            "Write",
            "ToolSearch",
        ])
        .args(pilot.task.mcp_allowed);
    if login.bare() {
        command.arg("--bare");
    }
    if !pilot.task.mcp_denied.is_empty() {
        command.arg("--disallowedTools").args(pilot.task.mcp_denied);
    }
    if let Some(rules) = rules {
        command.args(["--append-system-prompt", rules]);
    }
    command.stdout(Stdio::piped()).stderr(Stdio::null());
    let started = Instant::now();
    let mut child = tokio::process::Command::from(command)
        .kill_on_drop(true)
        .spawn()?;
    let mut lines =
        tokio::io::BufReader::new(child.stdout.take().ok_or("missing agent stdout")?).lines();
    let mut trace = Trace::default();
    let result = tokio::time::timeout(Duration::from_secs(pilot.timeout_seconds), async {
        while let Some(line) = lines.next_line().await? {
            if let Ok(event) = serde_json::from_str::<Value>(&line) {
                trace.observe(event, started.elapsed().as_millis());
            }
        }
        child.wait().await
    })
    .await;
    match result {
        Ok(status) => trace.exit_ok = status?.success(),
        Err(_) => {
            let _ = child.kill().await;
            trace.timed_out = true;
        }
    }
    trace.wall_ms = started.elapsed().as_millis();
    trace.mark_native_follow_up();
    Ok(trace)
}

fn report(input: &Path) -> PilotResult<Value> {
    let mut lines = io::BufReader::new(File::open(input)?).lines();
    let manifest: Value = serde_json::from_str(&lines.next().ok_or("missing manifest")??)?;
    if manifest["schema"] != "tokensave-agent-pilot/1" {
        return Err("unrecognized agent result schema".into());
    }
    let compares_rules = manifest["candidate_rules"].is_object();
    // Null unless the run used `--arms`.
    let selected: Option<Vec<Arm>> = serde_json::from_value(manifest["plan"]["arms"].clone())?;
    let mut records: BTreeMap<u32, BTreeMap<Arm, Record>> = BTreeMap::new();
    let mut preflight = None;
    for line in lines {
        let value: Value = serde_json::from_str(&line?)?;
        if value.get("preflight_verified").is_some() {
            preflight = Some(value);
            continue;
        }
        let mut record: Record = serde_json::from_value(value)?;
        // Older traces marked call order. Recover result order from their events.
        record.metrics.mark_native_follow_up();
        if records
            .entry(record.trial.repetition)
            .or_default()
            .insert(record.trial.arm, record)
            .is_some()
        {
            return Err("duplicate arm in a trial pair".into());
        }
    }
    let mut summaries = BTreeMap::new();
    for arm in [
        Arm::Baseline,
        Arm::Tokensave,
        Arm::TokensaveGuided,
        Arm::TokensaveCandidate,
    ] {
        let (errors, trials): (Vec<_>, Vec<_>) = records
            .values()
            .filter_map(|pair| pair.get(&arm))
            .partition(|record| record.outcome == HARNESS_ERROR);
        let optional =
            compares_rules || selected.is_some() || !matches!(arm, Arm::Baseline | Arm::Tokensave);
        if optional && trials.is_empty() && errors.is_empty() {
            continue;
        }
        let successes = trials.iter().filter(|r| r.outcome == "pass").count();
        let cost: Option<f64> = trials.iter().map(|r| r.metrics.cost_usd).sum();
        let mut outcomes = BTreeMap::new();
        for record in &trials {
            *outcomes.entry(&record.outcome).or_insert(0_u64) += 1;
        }
        summaries.insert(arm, json!({
            "trials": trials.len(), "successes": successes,
            "outcomes": outcomes, "harness_errors": errors.len(),
            "cost_per_success_usd": cost.filter(|_| successes > 0).map(|total| total / successes as f64),
            "tokensave_adoption": trials.iter().filter(|r| r.metrics.tokensave_calls > 0).count(),
        }));
    }
    let (pairs, paired_summary) = compare(&records, Arm::Baseline, Arm::Tokensave);
    let mut result = json!({"manifest": manifest, "preflight": preflight, "arms": summaries,
        "complete_pairs": pairs, "records": records, "paired_summary": paired_summary});
    if compares_rules {
        // The rules text is the only difference.
        let (pairs, summary) = compare(&records, Arm::TokensaveGuided, Arm::TokensaveCandidate);
        result["rules_comparison"] = json!({"complete_pairs": pairs, "paired_summary": summary});
    } else if selected.as_ref().map_or_else(
        || {
            records
                .values()
                .any(|arms| arms.contains_key(&Arm::TokensaveGuided))
        },
        |arms| arms.contains(&Arm::TokensaveGuided),
    ) {
        // Against `tokensave`, the rules text is the only difference.
        let against = |reference| {
            let (pairs, summary) = compare(&records, reference, Arm::TokensaveGuided);
            json!({"complete_pairs": pairs, "paired_summary": summary})
        };
        let mut comparisons = serde_json::Map::new();
        for (name, reference) in [
            ("against_tokensave", Arm::Tokensave),
            ("against_baseline", Arm::Baseline),
        ] {
            if selected
                .as_ref()
                .is_none_or(|arms| arms.contains(&reference))
            {
                comparisons.insert(name.into(), against(reference));
            }
        }
        result["guided_comparisons"] = comparisons.into();
    }
    Ok(result)
}

/// Pairs two arms within each repetition. Deltas are `treatment - reference`.
fn compare(
    records: &BTreeMap<u32, BTreeMap<Arm, Record>>,
    reference: Arm,
    treatment: Arm,
) -> (Vec<Value>, Value) {
    let mut pairs = Vec::new();
    let mut matched_deltas = Vec::new();
    let mut excluded_model_pairs = 0;
    let mut excluded_treatment_pairs = 0;
    let mut excluded_harness_pairs = 0;
    for (rep, arms) in records {
        let (Some(a), Some(b)) = (arms.get(&reference), arms.get(&treatment)) else {
            continue;
        };
        if a.outcome == HARNESS_ERROR || b.outcome == HARNESS_ERROR {
            excluded_harness_pairs += 1;
            continue;
        }
        let treatment_mismatch = a.has_treatment_mismatch() || b.has_treatment_mismatch();
        let delta = if treatment_mismatch {
            excluded_treatment_pairs += 1;
            Value::Null
        } else {
            let delta = trace::delta(a, b);
            if delta["same_reported_model"] == true {
                matched_deltas.push(delta.clone());
            } else {
                excluded_model_pairs += 1;
            }
            delta
        };
        let trajectory = BTreeMap::from([
            (reference, a.metrics.trajectory()),
            (treatment, b.metrics.trajectory()),
        ]);
        pairs.push(json!({
            "repetition": rep, "delta": delta,
            "treatment_mismatch": treatment_mismatch,
            "trajectory": trajectory,
        }));
    }
    let summary = json!({"matched_model_pairs": matched_deltas.len(),
        "excluded_model_pairs": excluded_model_pairs,
        "excluded_treatment_pairs": excluded_treatment_pairs,
        "excluded_harness_pairs": excluded_harness_pairs,
        "metrics": trace::summarize_deltas(&matched_deltas)});
    (pairs, summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[tokio::test]
    async fn guided_rules_install_times_out() {
        use std::os::unix::fs::PermissionsExt;

        let work = TempDir::new().unwrap();
        let installer = work.path().join("tokensave");
        fs::write(&installer, "#!/bin/sh\nexec sleep 30\n").unwrap();
        fs::set_permissions(&installer, fs::Permissions::from_mode(0o700)).unwrap();

        let error = install_rules(&installer, Duration::from_secs(1))
            .await
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "timed out installing TokenSave rules for Claude Code"
        );
    }

    #[test]
    fn claude_version_must_match_exactly_when_given() {
        let reported = "2.1.354 (Claude Code)";
        assert!(check_claude_version(None, reported).is_ok());
        assert!(check_claude_version(Some("2.1.354"), reported).is_ok());
        assert!(check_claude_version(Some("2.1.35"), reported).is_err());

        let haiku = Model::Haiku45;
        let mut trace = Trace::default();
        assert!(check_session_version(None, haiku, &trace).is_ok());
        assert!(check_session_version(Some("2.1.354"), haiku, &trace).is_err());
        trace.claude_version = Some("2.1.354".into());
        assert!(check_session_version(Some("2.1.354"), haiku, &trace).is_ok());
        trace.claude_version = Some("2.1.355".into());
        assert!(check_session_version(Some("2.1.354"), haiku, &trace).is_err());
    }

    #[test]
    fn sessions_must_report_the_requested_model() {
        let mut trace = Trace::default();
        // A session that failed before reporting a model is judged by its outcome.
        assert!(!trace.finished());
        assert!(check_session_version(None, Model::Sonnet56, &trace).is_ok());
        // A finished session must report one.
        trace.exit_ok = true;
        trace.success_result = true;
        assert!(trace.finished());
        assert!(check_session_version(None, Model::Sonnet56, &trace).is_err());
        trace.model = Some("claude-haiku-4-5-20251001".into());
        assert!(check_session_version(None, Model::Haiku45, &trace).is_ok());
        assert!(check_session_version(None, Model::Sonnet56, &trace).is_err());
        trace.model = Some("claude-sonnet-5-6".into());
        assert!(check_session_version(None, Model::Sonnet56, &trace).is_ok());
    }

    #[test]
    fn plans_default_to_haiku_and_record_the_model() {
        let options = parse_plan(&[]).unwrap();
        assert_eq!(options.model.id(), "claude-haiku-4-5-20251001");
        assert_eq!(
            serde_json::to_value(&options).unwrap()["model"],
            "haiku-4-5"
        );
        let sonnet = parse_plan(&["--model", "sonnet-5-6"]).unwrap();
        assert_eq!(sonnet.model.id(), "claude-sonnet-5-6");
        assert!(parse_plan(&["--model", "opus"]).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn pinned_program_survives_a_relinked_update() {
        let directory = TempDir::new().unwrap();
        let root = directory.path().canonicalize().unwrap();
        for version in ["1", "2"] {
            fs::write(root.join(version), version).unwrap();
        }
        let link = root.join("claude");
        std::os::unix::fs::symlink(root.join("1"), &link).unwrap();
        let program = pinned(&link);
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(root.join("2"), &link).unwrap();
        assert_eq!(program, root.join("1"));
        assert_eq!(
            pinned(Path::new("no-such-program")),
            Path::new("no-such-program")
        );
    }

    #[test]
    fn plan_keeps_pairs_adjacent_and_reserves_preflight() {
        let mut options = PlanOptions {
            task: TaskId::BuildLockPackageFields,
            guided: false,
            compare_rules: None,
            arms: None,
            repetitions: 3,
            seed: 948,
            trial_budget_cents: None,
            total_budget_cents: None,
            model: Model::Haiku45,
        };
        let (schedule, reserved) = options.schedule().unwrap();
        assert_eq!(reserved, 105);
        assert_eq!(schedule.len(), 6);
        for pair in schedule.chunks_exact(2) {
            assert_eq!(pair[0].repetition, pair[1].repetition);
            assert_ne!(pair[0].arm, pair[1].arm);
            assert_eq!(pair[0].arm == Arm::Baseline, pair[0].repetition % 2 == 0);
        }
        options.total_budget_cents = Some(104);
        assert!(options.schedule().is_err());

        options.task = TaskId::SourceReaderCallers;
        options.total_budget_cents = None;
        assert_eq!(options.schedule().unwrap().1, 154);
        options.trial_budget_cents = Some(10);
        assert_eq!(options.schedule().unwrap().1, 70);
        options.guided = true;
        options.trial_budget_cents = None;
        let (schedule, reserved) = options.schedule().unwrap();
        assert_eq!(reserved, 220);
        assert_eq!(schedule.len(), 9);
        // Seed 1 used to put the guided arm last twice and never first.
        for seed in [1, 948, 0, 2, u64::MAX] {
            options.seed = seed;
            options.repetitions = 6;
            options.total_budget_cents = Some(1000);
            let (schedule, _) = options.schedule().unwrap();
            for cycle in schedule.chunks_exact(9) {
                for position in 0..3 {
                    let arms: std::collections::BTreeSet<_> = cycle
                        .chunks_exact(3)
                        .map(|trials| trials[position].arm)
                        .collect();
                    assert_eq!(arms.len(), 3, "seed {seed}, position {position}");
                }
            }
        }
        options.total_budget_cents = None;
        options.guided = false;
        options.compare_rules = Some("rules.md".into());
        options.total_budget_cents = Some(1000);
        for seed in [0, 1, u64::MAX] {
            options.seed = seed;
            options.repetitions = 6;
            let (schedule, reserved) = options.schedule().unwrap();
            assert_eq!(reserved, 13 * options.trial_budget());
            let first: Vec<_> = schedule.chunks_exact(2).map(|pair| pair[0].arm).collect();
            for cycle in first.chunks_exact(2) {
                assert!(cycle.contains(&Arm::TokensaveGuided), "seed {seed}");
                assert!(cycle.contains(&Arm::TokensaveCandidate), "seed {seed}");
            }
        }
        options.compare_rules = None;
        options.total_budget_cents = None;
        options.trial_budget_cents = Some(10);
        let resolved = options.resolve();
        assert_eq!(resolved.trial_budget_cents, Some(10));
        assert_eq!(resolved.total_budget_cents, Some(154));
    }

    #[test]
    fn reports_completed_pairs_without_using_failed_timings() {
        let work = TempDir::new().unwrap();
        let path = work.path().join("results.jsonl");
        let mut file = File::create(&path).unwrap();
        write_record(&mut file, &json!({"schema": "tokensave-agent-pilot/1"})).unwrap();
        for (repetition, arm, outcome, model) in [
            (0, Arm::Baseline, "pass", "same-model"),
            (0, Arm::Tokensave, "check_failed", "same-model"),
            (1, Arm::Baseline, "pass", "same-model"),
            (1, Arm::Tokensave, "pass", "different-model"),
            (2, Arm::Baseline, "pass", "same-model"),
            (2, Arm::Tokensave, TREATMENT_MISMATCH, "same-model"),
            (3, Arm::Baseline, TREATMENT_MISMATCH, "different-model"),
            (3, Arm::Tokensave, "pass", "same-model"),
        ] {
            let mut metrics = Trace::default();
            metrics.wall_ms = 25;
            metrics.cost_usd = Some(0.01);
            let connected = arm == Arm::Tokensave;
            metrics.observe(
                json!({
                    "type": "system", "subtype": "init", "model": model,
                    "mcp_servers": [{"name": "tokensave", "status":
                        if connected { "connected" } else { "disconnected" }}],
                    "tools": ["ToolSearch"],
                }),
                0,
            );
            write_record(
                &mut file,
                &Record {
                    trial: Trial { arm, repetition },
                    outcome: outcome.into(),
                    index_ms: None,
                    charged_cents: 1,
                    answer_score: None,
                    test_score: None,
                    metrics,
                },
            )
            .unwrap();
        }
        let summary = report(&path).unwrap();
        assert_eq!(
            summary["arms"]["baseline"]["outcomes"][TREATMENT_MISMATCH],
            1
        );
        assert_eq!(summary["arms"]["tokensave"]["cost_per_success_usd"], 0.02);
        assert_eq!(summary["arms"]["tokensave"]["outcomes"]["check_failed"], 1);
        assert_eq!(
            summary["arms"]["tokensave"]["outcomes"][TREATMENT_MISMATCH],
            1
        );
        assert_eq!(summary["complete_pairs"][0]["delta"]["success"], -1);
        assert!(summary["complete_pairs"][0]["delta"]["wall_ms"].is_null());
        assert_eq!(summary["paired_summary"]["matched_model_pairs"], 1);
        assert_eq!(summary["paired_summary"]["excluded_model_pairs"], 1);
        assert_eq!(summary["paired_summary"]["excluded_treatment_pairs"], 2);
        for repetition in [2, 3] {
            assert_eq!(
                summary["complete_pairs"][repetition]["treatment_mismatch"],
                true
            );
            assert!(summary["complete_pairs"][repetition]["delta"].is_null());
        }
        assert_eq!(
            summary["paired_summary"]["metrics"]["cost_usd"]["samples"],
            1
        );
        assert_eq!(
            summary["paired_summary"]["metrics"]["success"]["mean"],
            -1.0
        );
        assert_eq!(
            summary["paired_summary"]["metrics"]["wall_ms"]["samples"],
            0
        );
        assert!(summary["paired_summary"]["metrics"]["wall_ms"]["mean"].is_null());
    }

    #[test]
    fn excludes_mcp_setup_mismatch_even_when_the_agent_fails() {
        let work = TempDir::new().unwrap();
        let path = work.path().join("results.jsonl");
        let mut file = File::create(&path).unwrap();
        write_record(&mut file, &json!({"schema": "tokensave-agent-pilot/1"})).unwrap();
        for (repetition, tokensave_connected) in [(0, false), (1, true)] {
            for arm in [Arm::Baseline, Arm::Tokensave] {
                let baseline = arm == Arm::Baseline;
                let connected = !baseline && tokensave_connected;
                let mut metrics = Trace::default();
                metrics.timed_out = !baseline;
                metrics.cost_usd = Some(if baseline { 0.02 } else { 0.01 });
                metrics.observe(
                    json!({
                        "type": "system", "subtype": "init", "model": "same-model",
                        "mcp_servers": [{"name": "tokensave", "status":
                            if connected { "connected" } else { "disconnected" }}],
                        "tools": ["ToolSearch"],
                    }),
                    0,
                );
                write_record(
                    &mut file,
                    &Record {
                        trial: Trial { arm, repetition },
                        outcome: if baseline { "pass" } else { "agent_failed" }.into(),
                        index_ms: None,
                        charged_cents: 2,
                        answer_score: None,
                        test_score: None,
                        metrics,
                    },
                )
                .unwrap();
            }
        }
        let summary = report(&path).unwrap();
        assert_eq!(summary["arms"]["tokensave"]["outcomes"]["agent_failed"], 2);
        assert_eq!(summary["complete_pairs"][0]["treatment_mismatch"], true);
        assert!(summary["complete_pairs"][0]["delta"].is_null());
        assert_eq!(summary["complete_pairs"][1]["treatment_mismatch"], false);
        assert_eq!(summary["complete_pairs"][1]["delta"]["success"], -1);
        assert_eq!(summary["paired_summary"]["excluded_treatment_pairs"], 1);
        assert_eq!(
            summary["paired_summary"]["metrics"]["success"]["samples"],
            1
        );
        assert_eq!(
            summary["paired_summary"]["metrics"]["cost_usd"]["samples"],
            1
        );
    }

    #[test]
    fn guided_arm_is_compared_with_both_references() {
        let work = TempDir::new().unwrap();
        let path = work.path().join("results.jsonl");
        let mut file = File::create(&path).unwrap();
        write_record(
            &mut file,
            &json!({"schema": "tokensave-agent-pilot/1", "candidate_rules": null}),
        )
        .unwrap();
        for (arm, outcome, calls) in [
            (Arm::Baseline, "wrong_answer", 0),
            (Arm::Tokensave, "pass", 0),
            (Arm::TokensaveGuided, "pass", 2),
        ] {
            let mut metrics = Trace::default();
            metrics.cost_usd = Some(0.01);
            metrics.tokensave_calls = calls;
            metrics.observe(
                json!({
                    "type": "system", "subtype": "init", "model": "same-model",
                    "mcp_servers": [{"name": "tokensave", "status":
                        if arm.indexed() { "connected" } else { "disconnected" }}],
                    "tools": ["ToolSearch"],
                }),
                0,
            );
            assert_eq!(metrics.treatment_matches(arm), Some(true));
            write_record(
                &mut file,
                &Record {
                    trial: Trial { arm, repetition: 0 },
                    outcome: outcome.into(),
                    index_ms: None,
                    charged_cents: 1,
                    answer_score: None,
                    test_score: None,
                    metrics,
                },
            )
            .unwrap();
        }
        let summary = report(&path).unwrap();
        assert_eq!(summary["arms"]["tokensave_guided"]["tokensave_adoption"], 1);
        assert_eq!(summary["complete_pairs"][0]["delta"]["tokensave_calls"], 0);
        let guided = &summary["guided_comparisons"];
        for (reference, name, success) in [
            ("against_tokensave", "tokensave", 0.0),
            ("against_baseline", "baseline", 1.0),
        ] {
            let metrics = &guided[reference]["paired_summary"]["metrics"];
            assert_eq!(metrics["tokensave_calls"]["mean"], 2.0);
            assert_eq!(metrics["success"]["mean"], success);
            let trajectory = &guided[reference]["complete_pairs"][0]["trajectory"];
            assert_eq!(trajectory["tokensave_guided"]["tokensave_calls"], 2);
            assert_eq!(trajectory[name]["tokensave_calls"], 0);
        }
    }

    #[test]
    fn harness_errors_count_against_no_arm() {
        let work = TempDir::new().unwrap();
        let path = work.path().join("results.jsonl");
        let mut file = File::create(&path).unwrap();
        write_record(&mut file, &json!({"schema": "tokensave-agent-pilot/1"})).unwrap();
        for (repetition, arm, outcome) in [
            (0, Arm::Baseline, "pass"),
            (0, Arm::Tokensave, "pass"),
            (1, Arm::Baseline, "pass"),
            (1, Arm::Tokensave, HARNESS_ERROR),
        ] {
            let mut metrics = Trace::default();
            metrics.cost_usd = Some(0.01);
            write_record(
                &mut file,
                &Record {
                    trial: Trial { arm, repetition },
                    outcome: outcome.into(),
                    index_ms: None,
                    charged_cents: 1,
                    answer_score: None,
                    test_score: None,
                    metrics,
                },
            )
            .unwrap();
        }
        let summary = report(&path).unwrap();
        let arm = &summary["arms"]["tokensave"];
        assert_eq!(arm["trials"], 1);
        assert_eq!(arm["successes"], 1);
        assert_eq!(arm["harness_errors"], 1);
        assert_eq!(arm["cost_per_success_usd"], 0.01);
        assert_eq!(summary["complete_pairs"].as_array().unwrap().len(), 1);
        assert_eq!(summary["paired_summary"]["excluded_harness_pairs"], 1);
    }

    #[test]
    fn candidate_rules_are_compared_only_with_the_installed_rules() {
        let work = TempDir::new().unwrap();
        let path = work.path().join("results.jsonl");
        let mut file = File::create(&path).unwrap();
        write_record(
            &mut file,
            &json!({
                "schema": "tokensave-agent-pilot/1",
                "candidate_rules": {"source": "--compare-rules"},
            }),
        )
        .unwrap();
        for (arm, outcome, calls) in [
            (Arm::TokensaveGuided, "check_failed", 0),
            (Arm::TokensaveCandidate, "pass", 3),
        ] {
            let mut metrics = Trace::default();
            metrics.tokensave_calls = calls;
            metrics.observe(
                json!({
                    "type": "system", "subtype": "init", "model": "same-model",
                    "mcp_servers": [{"name": "tokensave", "status": "connected"}],
                    "tools": ["ToolSearch"],
                }),
                0,
            );
            assert_eq!(metrics.treatment_matches(arm), Some(true));
            let record = Record {
                trial: Trial { arm, repetition: 0 },
                outcome: outcome.into(),
                index_ms: None,
                charged_cents: 1,
                answer_score: None,
                test_score: None,
                metrics,
            };
            write_record(&mut file, &record).unwrap();
        }
        let summary = report(&path).unwrap();
        let arms: Vec<_> = summary["arms"].as_object().unwrap().keys().collect();
        assert_eq!(arms, ["tokensave_guided", "tokensave_candidate"]);
        assert!(summary.get("guided_comparisons").is_none());
        let metrics = &summary["rules_comparison"]["paired_summary"]["metrics"];
        assert_eq!(metrics["tokensave_calls"]["mean"], 3.0);
        assert_eq!(metrics["success"]["mean"], 1.0);
    }

    #[test]
    fn interrupted_rules_run_preserves_comparison_mode() {
        let work = TempDir::new().unwrap();
        let path = work.path().join("results.jsonl");
        let mut file = File::create(&path).unwrap();
        write_record(
            &mut file,
            &json!({
                "schema": "tokensave-agent-pilot/1",
                "candidate_rules": {"source": "--compare-rules"},
            }),
        )
        .unwrap();

        let summary = report(&path).unwrap();
        assert_eq!(summary["arms"], json!({}));
        assert_eq!(summary["rules_comparison"]["complete_pairs"], json!([]));

        write_record(
            &mut file,
            &Record {
                trial: Trial {
                    arm: Arm::TokensaveGuided,
                    repetition: 0,
                },
                outcome: "pass".into(),
                index_ms: None,
                charged_cents: 1,
                answer_score: None,
                test_score: None,
                metrics: Trace::default(),
            },
        )
        .unwrap();

        let summary = report(&path).unwrap();
        let arms: Vec<_> = summary["arms"].as_object().unwrap().keys().collect();
        assert_eq!(arms, ["tokensave_guided"]);
        assert!(summary.get("guided_comparisons").is_none());
        assert_eq!(summary["rules_comparison"]["complete_pairs"], json!([]));
    }

    #[test]
    fn candidate_rules_must_have_text() {
        let work = TempDir::new().unwrap();
        let path = work.path().join("rules.md");
        assert!(read_rules(&path).is_err());
        fs::write(&path, " \n").unwrap();
        assert!(read_rules(&path).is_err());
        fs::write(&path, "Use TokenSave.\n").unwrap();
        assert_eq!(read_rules(&path).unwrap(), "Use TokenSave.\n");
    }

    #[derive(clap::Parser)]
    struct PlanCli {
        #[command(flatten)]
        plan: PlanOptions,
    }

    fn parse_plan(args: &[&str]) -> Result<PlanOptions, clap::Error> {
        use clap::Parser;
        PlanCli::try_parse_from([&["plan"], args].concat()).map(|cli| cli.plan)
    }

    #[test]
    fn selected_arms_alternate_and_reserve_only_their_budget() {
        let plan = parse_plan(&["--arms", "tokensave_guided,baseline", "--repetitions", "2"]);
        let plan = plan.unwrap();
        let (schedule, reserved) = plan.schedule().unwrap();
        assert_eq!(reserved, 5 * plan.trial_budget());
        let first: Vec<_> = schedule.chunks_exact(2).map(|pair| pair[0].arm).collect();
        assert!(first.contains(&Arm::Baseline) && first.contains(&Arm::TokensaveGuided));

        let swapped = parse_plan(&["--arms", "baseline,tokensave_guided", "--repetitions", "2"]);
        let (swapped, _) = swapped.unwrap().schedule().unwrap();
        assert_eq!(json!(schedule), json!(swapped));

        for single in ["baseline", "baseline,baseline"] {
            assert!(parse_plan(&["--arms", single]).unwrap().schedule().is_err());
        }
        // The candidate arm needs a rules file, which only `--compare-rules` takes.
        assert!(parse_plan(&["--arms", "baseline,tokensave_candidate"]).is_err());
        assert!(parse_plan(&["--guided", "--arms", "baseline,tokensave"]).is_err());
        assert!(parse_plan(&["--compare-rules", "f", "--arms", "baseline,tokensave"]).is_err());
    }

    #[test]
    fn report_omits_arms_that_were_not_selected() {
        let work = TempDir::new().unwrap();
        let path = work.path().join("results.jsonl");
        let mut file = File::create(&path).unwrap();
        let manifest = json!({"schema": "tokensave-agent-pilot/1",
            "plan": {"arms": ["baseline", "tokensave_guided"]}});
        write_record(&mut file, &manifest).unwrap();
        // An interrupted run keeps its comparison.
        let summary = report(&path).unwrap();
        let empty = json!([]);
        assert_eq!(summary["arms"], json!({}));
        assert_eq!(
            summary["guided_comparisons"]["against_baseline"]["complete_pairs"],
            empty
        );
        for arm in [Arm::Baseline, Arm::TokensaveGuided] {
            let record = Record {
                trial: Trial { arm, repetition: 0 },
                outcome: "pass".into(),
                index_ms: None,
                charged_cents: 1,
                answer_score: None,
                test_score: None,
                metrics: Trace::default(),
            };
            write_record(&mut file, &record).unwrap();
        }
        let summary = report(&path).unwrap();
        let arms: Vec<_> = summary["arms"].as_object().unwrap().keys().collect();
        assert_eq!(arms, ["baseline", "tokensave_guided"]);
        let comparisons = summary["guided_comparisons"].as_object().unwrap();
        assert_eq!(comparisons.keys().collect::<Vec<_>>(), ["against_baseline"]);
        let pairs = &comparisons["against_baseline"]["complete_pairs"];
        assert_eq!(pairs.as_array().unwrap().len(), 1);
    }
}
