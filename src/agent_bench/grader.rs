use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tempfile::TempDir;

use super::sandbox::{Confinement, Sandbox};
use super::task::{CargoTests, Check, TestWriting};
use super::tree::{self, Entry};
use super::{checkout, git_args, isolated, Baseline, IsolatedEnv, PilotResult};
use crate::process;

const FILE: &str = "build.rs";
const CHECKS: &str = r##"
#[cfg(test)]
mod held_out {
    use super::inspect_lock_package;

    #[test]
    fn compact_fields_and_exact_names() {
        let lock = r#"
version = 4
[[package]]
name = "libsql-other"
version="7"
[[package]]
name="libsql"
version  = "2.3.4"
source= "registry+https://example.invalid/index"
"#;
        assert_eq!(inspect_lock_package(lock, "libsql"), ("2.3.4".into(), true));
        assert_eq!(inspect_lock_package(lock, "libsql-other"), ("7".into(), false));
    }

    #[test]
    fn field_order_and_nested_tables() {
        let lock = r#"
[[package]]
source="git+https://example.invalid/repo"
version = "1.2.3"
name = "example"
[package.metadata]
version = "9.0.0"
source = "registry+https://example.invalid/index"
"#;
        assert_eq!(inspect_lock_package(lock, "example"), ("1.2.3".into(), false));
    }

    #[test]
    fn defaults_and_unrelated_tables() {
        let lock = r#"
[[package]]
name = "actual"
[package.metadata]
name = "impostor"
version = "9"
source = "registry+https://example.invalid/index"
"#;
        assert_eq!(inspect_lock_package(lock, "actual"), ("unknown".into(), false));
        assert_eq!(inspect_lock_package(lock, "impostor"), ("0.10.0".into(), true));
        assert_eq!(inspect_lock_package("", "any"), ("0.10.0".into(), true));
    }

    #[test]
    fn normal_cargo_lock() {
        let lock = "version = 4\r\n\r\n[[package]]\r\nname = \"libsql\"\r\nversion = \"0.10.0\"\r\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\r\n";
        assert_eq!(inspect_lock_package(lock, "libsql"), ("0.10.0".into(), true));
    }
}
"##;

/// NUL-separated tracked changes and untracked files.
pub(super) fn changes(
    cwd: &Path,
    env: &IsolatedEnv,
    baseline: &Baseline,
) -> PilotResult<(Vec<u8>, Vec<u8>)> {
    let tracked = baseline.git(
        env,
        cwd,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            "-z",
            &baseline.revision,
            "--",
        ],
    )?;
    let untracked = baseline.git(
        env,
        cwd,
        &["ls-files", "-z", "--others", "--exclude-standard"],
    )?;
    Ok((tracked, untracked))
}

/// Compares the submitted and expected sets without storing the answer. The
/// last four are absent from records written before they existed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct AnswerScore {
    expected: usize,
    correct: usize,
    /// Well-formed entries outside the expected set.
    unexpected: usize,
    /// Entries that do not name a file in the checkout and a function.
    #[serde(default)]
    malformed: Option<usize>,
    /// Distinct function names in the expected set. Lower than `expected` when
    /// functions in different files share a name.
    #[serde(default)]
    names_expected: Option<usize>,
    /// How many of those names were submitted with any path or none.
    #[serde(default)]
    names_found: Option<usize>,
    /// Expected entries that were not submitted. These come from the task
    /// definition, so they hold no text from the answer.
    #[serde(default)]
    missing: Option<Vec<String>>,
}

pub(super) fn grade_answer(
    cwd: &Path,
    env: &IsolatedEnv,
    baseline: &Baseline,
    answer: &str,
    expected: &[&str],
) -> PilotResult<(&'static str, Option<AnswerScore>)> {
    let score = score_answer(cwd, answer, expected);
    let (tracked, untracked) = changes(cwd, env, baseline)?;
    let changed = !tracked.is_empty()
        || untracked
            .split(|byte| *byte == 0)
            .any(|path| !path.is_empty() && !path.starts_with(b".tokensave/"));
    let outcome = match &score {
        _ if changed => "modified_workspace",
        None => "missing_answer",
        // A format problem says nothing reliable about retrieval.
        Some(score) if score.malformed > Some(0) => "malformed_answer",
        Some(score) if score.correct == score.expected && score.unexpected == 0 => "pass",
        Some(_) => "wrong_answer",
    };
    Ok((outcome, score))
}

/// Rewrites an entry as `path::function`, with the path relative to the
/// checkout. Accepts absolute paths, `./`, type qualifiers and `()`.
fn normalize(cwd: &Path, entry: &str) -> Option<String> {
    let (path, _) = entry.split_once("::")?;
    let (_, function) = entry.rsplit_once("::")?;
    let path = path.trim().replace('\\', "/");
    let path = Path::new(&path);
    let path = match path.strip_prefix(cwd) {
        Ok(relative) => relative.to_owned(),
        Err(_) => match fs::canonicalize(cwd) {
            Ok(root) => path.strip_prefix(root).unwrap_or(path).to_owned(),
            Err(_) => path.to_owned(),
        },
    };
    let path = path.strip_prefix(".").unwrap_or(&path);
    let function = function.trim().trim_end_matches("()");
    let valid = path.is_relative()
        && matches!(tree::entry(cwd, path), Ok(Entry::File))
        && !function.is_empty()
        && function.chars().all(|c| c.is_alphanumeric() || c == '_');
    valid.then(|| format!("{}::{function}", path.display()).replace('\\', "/"))
}

/// Entries of the last JSON array in the answer, whatever their types. Returns
/// one null entry when a quoted array after it is not valid JSON, so that an
/// earlier draft is never graded in place of a broken final answer.
fn final_array(answer: &str) -> Option<Vec<Value>> {
    let mut last = None;
    let mut rest = answer;
    while let Some(start) = rest.find('[') {
        rest = &rest[start..];
        let mut stream = serde_json::Deserializer::from_str(rest).into_iter::<Vec<Value>>();
        if let Some(Ok(entries)) = stream.next() {
            rest = &rest[stream.byte_offset()..];
            last = Some(entries);
        } else {
            rest = &rest[1..];
            if rest.trim_start().starts_with('"') {
                last = Some(vec![Value::Null]);
            }
        }
    }
    last
}

/// Scores the last JSON array in the answer.
fn score_answer(cwd: &Path, answer: &str, expected: &[&str]) -> Option<AnswerScore> {
    let entries = final_array(answer)?;
    let mut submitted = BTreeSet::new();
    let mut malformed = BTreeSet::new();
    for entry in &entries {
        match entry.as_str().and_then(|text| normalize(cwd, text.trim())) {
            Some(entry) => submitted.insert(entry),
            None => malformed.insert(entry.to_string()),
        };
    }
    let missing: Vec<String> = expected
        .iter()
        .filter(|entry| !submitted.contains(**entry))
        .map(|entry| (*entry).to_owned())
        .collect();
    let correct = expected.len() - missing.len();
    let names: BTreeSet<&str> = expected
        .iter()
        .filter_map(|entry| entry.rsplit_once("::"))
        .map(|(_, name)| name)
        .collect();
    let names_found = names
        .iter()
        .filter(|name| {
            entries.iter().filter_map(Value::as_str).any(|entry| {
                entry
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| word == **name)
            })
        })
        .count();
    Some(AnswerScore {
        expected: expected.len(),
        correct,
        unexpected: submitted.len() - correct,
        malformed: Some(malformed.len()),
        names_expected: Some(names.len()),
        names_found: Some(names_found),
        missing: Some(missing),
    })
}

pub(super) async fn grade(
    cwd: &Path,
    env: &IsolatedEnv,
    baseline: &Baseline,
    rustc: &Path,
    confinement: Confinement,
) -> PilotResult<&'static str> {
    let (tracked, untracked) = changes(cwd, env, baseline)?;
    if tracked
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .any(|path| path != FILE.as_bytes())
        || untracked
            .split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
            .any(|path| !path.starts_with(b".tokensave/"))
    {
        return Ok("patch_out_of_scope");
    }
    if tracked.is_empty() || tree::entry(cwd, Path::new(FILE))? != Entry::File {
        return Ok("missing_patch");
    }

    let scratch = TempDir::with_prefix("tokensave-agent-grader-")?;
    let grader_env = IsolatedEnv::new("balanced")?;
    // The patch and its tests run as code, so they get no more than the agent.
    let sandbox = Sandbox::new(confinement, &grader_env, scratch.path()).rust_toolchain();
    let mut candidate = fs::File::create(scratch.path().join("candidate.rs"))?;
    std::io::copy(&mut fs::File::open(cwd.join(FILE))?, &mut candidate)?;
    candidate.write_all(b"\n")?;
    candidate.write_all(CHECKS.as_bytes())?;
    drop(candidate);
    let exe = scratch
        .path()
        .join(if cfg!(windows) { "check.exe" } else { "check" });
    let mut compile = sandbox.command(rustc, &grader_env, scratch.path());
    compile
        .args(["--edition=2021", "--test", "candidate.rs", "-o"])
        .arg(&exe)
        .env("CARGO_MANIFEST_DIR", scratch.path());
    if !passes(&sandbox, compile).await? {
        return Ok("grader_compile_failed");
    }
    let mut test = sandbox.command(&exe, &grader_env, scratch.path());
    test.args([OsStr::new("held_out::"), OsStr::new("--test-threads=1")]);
    test.stdout(Stdio::piped()).stderr(Stdio::null());
    let result = sandbox.output(test, TEST_LIMIT).await?;
    Ok(
        if matches!(result, Some(output) if output.status.success()
        && String::from_utf8_lossy(&output.stdout).contains("4 passed; 0 failed"))
        {
            "pass"
        } else {
            "check_failed"
        },
    )
}

/// Text that only the evaluation of a task may hold: the names of its held-out
/// tests, or its expected answers.
pub(super) fn evidence(check: &Check) -> Vec<String> {
    let tests = match check {
        Check::Patch => CHECKS,
        Check::CargoTests(tests) => tests.held_out,
        Check::TestWriting(spec) => spec.reference,
        Check::Answer(expected) => {
            return expected.iter().map(|entry| (*entry).to_owned()).collect()
        }
        // The agent is told where the material for these tasks is.
        Check::Instructions(_) => return Vec::new(),
    };
    let mut names = Vec::new();
    let mut is_test = false;
    for line in tests.lines().map(str::trim) {
        if line.starts_with("#[") {
            is_test |= line.contains("test]") || line.contains("::test(");
        }
        let Some((_, rest)) = line.split_once("fn ") else {
            continue;
        };
        if let Some((name, _)) = rest.split_once('(').filter(|_| is_test) {
            names.push(format!("fn {name}("));
        }
        is_test = false;
    }
    names
}

/// Checks that the sandboxed compiler works, so that a missing toolchain never
/// counts as a failed patch.
pub(super) async fn check_rustc(rustc: &Path, confinement: Confinement) -> PilotResult<()> {
    let scratch = TempDir::with_prefix("tokensave-agent-grader-")?;
    let env = IsolatedEnv::new("balanced")?;
    let sandbox = Sandbox::new(confinement, &env, scratch.path()).rust_toolchain();
    fs::write(scratch.path().join("empty.rs"), "fn main() {}\n")?;
    let mut compile = sandbox.command(rustc, &env, scratch.path());
    compile.arg("empty.rs");
    if passes(&sandbox, compile).await? {
        Ok(())
    } else {
        Err("rustc does not work in the grader's sandbox. Use a toolchain from rustup".into())
    }
}

/// Longest run of the tests of a single file, and of its build.
pub(super) const TEST_LIMIT: Duration = Duration::from_secs(60);
const GRADE_LIMIT: Duration = Duration::from_secs(600);
/// The first build also compiles every dependency.
const BUILD_LIMIT: Duration = Duration::from_secs(3600);
const HELD_OUT: &str = "tokensave_agent_held_out";
const REFERENCE: &str = "tokensave_agent_reference";

/// The `tests/` directory of a crate, relative to the repository root.
fn tests_dir(crate_dir: &str) -> String {
    match crate_dir.trim_end_matches('/') {
        "" => "tests/".to_owned(),
        directory => format!("{directory}/tests/"),
    }
}

/// What libtest reported in a `cargo test` run.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CargoRun {
    /// Cargo exited successfully.
    success: bool,
    passed: u64,
    failed: u64,
    /// The names libtest reported as `FAILED`.
    failed_names: Vec<String>,
    /// The names libtest reported as `ok`.
    passed_names: Vec<String>,
    /// Every test binary that started printed a libtest summary.
    reported: bool,
}

impl CargoRun {
    /// The counts, or `None` if a test binary exited without a summary, so
    /// that a missing summary is not recorded as zero tests.
    fn counts(&self) -> Option<TestCounts> {
        self.reported.then_some(TestCounts {
            passed: self.passed,
            failed: self.failed,
        })
    }
}

/// Test counts from one `cargo test` run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct TestCounts {
    passed: u64,
    failed: u64,
}

/// What the tests reported for a trial graded with Cargo. Holds counts, and
/// names only from the task's own tests, never from the agent's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct TestScore {
    /// Held-out, regression and library unit tests with the patch applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    patched: Option<TestCounts>,
    /// Held-out tests that failed with the patch applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    failed_held_out: Option<Vec<String>>,
    /// The agent's tests at the pinned revision, which has the fix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fixed: Option<TestCounts>,
    /// The agent's tests with the fix reverted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reverted: Option<TestCounts>,
}

/// The result of a `cargo test` call.
#[derive(Debug, Clone, PartialEq, Eq)]
enum CargoOutcome {
    TimedOut,
    /// A `--no-run` build failed.
    BuildFailed,
    Ran(CargoRun),
}

impl CargoOutcome {
    fn passed(self) -> Option<u64> {
        match self {
            Self::Ran(run) => Some(run.passed),
            Self::TimedOut | Self::BuildFailed => None,
        }
    }
}

/// The path of a file in the repository and its new content, or `None` if the
/// patch deletes it.
type PatchedFile = (String, Option<Vec<u8>>);

/// Reads the files of a trial that a patch may contain.
fn read_patch(cwd: &Path, paths: Vec<String>) -> PilotResult<Vec<PatchedFile>> {
    paths
        .into_iter()
        .map(|path| {
            let content = match tree::entry(cwd, Path::new(&path))? {
                Entry::File => Some(fs::read(cwd.join(&path))?),
                Entry::Missing => None,
                Entry::Other => return Err("a patch holds more than files".into()),
            };
            Ok((path, content))
        })
        .collect()
}

/// A grader's own checkout of the task repository and its build directory. The
/// agent never sees them. Code of a patch can change both, so each grading
/// starts with new copies of a state in which no code of an agent has run. The
/// copies always have the same place, because Cargo builds again otherwise.
struct CargoCheckout {
    cargo: PathBuf,
    env: IsolatedEnv,
    work: TempDir,
    pristine: TempDir,
    confinement: Confinement,
}

/// The parts of [`CargoCheckout::work`] and its copy.
const REPOSITORY: &str = "repo";
const BUILD: &str = "target";

impl CargoCheckout {
    /// Checks out the revision. Nothing is built yet.
    fn new(
        cargo: &Path,
        source: &Path,
        revision: &str,
        confinement: Confinement,
    ) -> PilotResult<Self> {
        let grader = Self {
            cargo: cargo.to_owned(),
            env: IsolatedEnv::new("balanced")?,
            work: TempDir::with_prefix("tokensave-agent-grader-")?,
            pristine: TempDir::with_prefix("tokensave-agent-grader-")?,
            confinement,
        };
        fs::create_dir(grader.path())?;
        fs::create_dir(grader.target())?;
        checkout(&grader.env, &grader.path(), source.as_os_str(), revision)?;
        Ok(grader)
    }

    fn path(&self) -> PathBuf {
        self.work.path().join(REPOSITORY)
    }

    fn target(&self) -> PathBuf {
        self.work.path().join(BUILD)
    }

    /// Downloads the crates. This runs no code of the repository, so every
    /// build can run in the sandbox, which has no network.
    async fn fetch(&self) -> PilotResult<()> {
        let mut command = isolated(&self.cargo, &self.env, &self.path());
        command.args(["fetch", "--locked"]);
        use_cargo_home(&mut command);
        let output = process::output(command, BUILD_LIMIT).await?;
        if !output.status.success() {
            return Err(format!(
                "grader could not download the crates: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )
            .into());
        }
        Ok(())
    }

    /// Keeps the current state for all gradings.
    fn keep(&self) -> PilotResult<()> {
        for part in [REPOSITORY, BUILD] {
            tree::copy(
                &self.work.path().join(part),
                &self.pristine.path().join(part),
            )?;
        }
        Ok(())
    }

    /// Replaces everything with the kept state and then applies a patch.
    fn restore(&self, patch: &[PatchedFile]) -> PilotResult<()> {
        for part in [REPOSITORY, BUILD] {
            let directory = self.work.path().join(part);
            tree::remove(&directory)?;
            tree::copy(&self.pristine.path().join(part), &directory)?;
        }
        self.apply(patch)
    }

    /// Writes the files of a patch. No code of an agent may have run since the
    /// last [`Self::restore`], because it could have left links.
    fn apply(&self, patch: &[PatchedFile]) -> PilotResult<()> {
        for (path, content) in patch {
            let target = self.path().join(path);
            match content {
                Some(content) => {
                    if let Some(parent) = target.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    fs::write(target, content)?;
                }
                None => fs::remove_file(target)?,
            }
        }
        Ok(())
    }

    /// Runs `cargo test` on the given integration test targets.
    async fn test(
        &self,
        cargo_args: &[&str],
        targets: &[&str],
        args: &[&str],
        limit: Duration,
    ) -> PilotResult<CargoOutcome> {
        let selectors: Vec<&str> = targets
            .iter()
            .flat_map(|target| ["--test", target])
            .collect();
        self.cargo_test(cargo_args, &selectors, args, limit).await
    }

    /// Runs `cargo test` on the library unit tests of the selected package.
    async fn test_lib(
        &self,
        cargo_args: &[&str],
        args: &[&str],
        limit: Duration,
    ) -> PilotResult<CargoOutcome> {
        // Cargo's quiet mode otherwise suppresses the names the grader reads.
        let mut args = args.to_vec();
        args.extend(["--", "--format", "pretty"]);
        self.cargo_test(cargo_args, &["--lib"], &args, limit).await
    }

    async fn cargo_test(
        &self,
        cargo_args: &[&str],
        selectors: &[&str],
        args: &[&str],
        limit: Duration,
    ) -> PilotResult<CargoOutcome> {
        // A new home for each call, so that code of one trial leaves nothing there.
        let env = IsolatedEnv::new("balanced")?;
        let sandbox = Sandbox::new(self.confinement, &env, &self.path())
            .write(self.target())
            .rust_toolchain();
        let mut command = sandbox.command(&self.cargo, &env, &self.path());
        command
            .args(["test", "--locked", "--offline"])
            .args(cargo_args)
            .args(selectors)
            .args(args)
            .env("CARGO_TARGET_DIR", self.target())
            .env("CARGO_INCREMENTAL", "0")
            .env("CARGO_PROFILE_DEV_DEBUG", "0")
            .env("CARGO_PROFILE_TEST_DEBUG", "0")
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        use_cargo_home(&mut command);
        let Some(output) = sandbox.output(command, limit).await? else {
            return Ok(CargoOutcome::TimedOut);
        };
        if args.contains(&"--no-run") && !output.status.success() {
            return Ok(CargoOutcome::BuildFailed);
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(CargoOutcome::Ran(CargoRun {
            success: output.status.success(),
            passed: test_count(&stdout, "passed"),
            failed: test_count(&stdout, "failed"),
            failed_names: failed_tests(&stdout),
            passed_names: passed_tests(&stdout),
            reported: reported(&stdout),
        }))
    }
}

/// Reuses the operator's crate downloads, as `isolated` does for Rustup.
fn use_cargo_home(command: &mut std::process::Command) {
    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".cargo")));
    if let Some(cargo_home) = cargo_home {
        command.env("CARGO_HOME", cargo_home);
    }
}

/// Grades patches with held-out Cargo tests. Dependencies are built once.
pub(super) struct CargoGrader {
    tests: &'static CargoTests,
    checkout: CargoCheckout,
    /// The library unit tests that pass at the pinned revision, when the task
    /// runs them. Each must pass again by name.
    lib_baseline: BTreeSet<String>,
}

impl CargoGrader {
    /// Builds the unpatched revision and verifies that the held-out tests fail
    /// there while the existing tests pass.
    pub(super) async fn prepare(
        tests: &'static CargoTests,
        cargo: &Path,
        source: &Path,
        revision: &str,
        confinement: Confinement,
    ) -> PilotResult<Self> {
        let mut grader = Self {
            tests,
            checkout: CargoCheckout::new(cargo, source, revision, confinement)?,
            lib_baseline: BTreeSet::new(),
        };
        let held_out = (grader.held_out_path(), Some(tests.held_out.into()));
        grader.checkout.apply(&[held_out])?;
        grader.checkout.fetch().await?;
        let built = grader.cargo_test(&["--no-run"], BUILD_LIMIT).await?;
        if built.is_none() {
            return Err("grader could not build the unpatched revision".into());
        }
        if tests.lib_tests.is_some() {
            grader.lib_run(&["--no-run"], BUILD_LIMIT).await?;
        }
        grader.checkout.keep()?;
        let passed = grader.cargo_test(&["--no-fail-fast"], GRADE_LIMIT).await?;
        if passed != Some(tests.passes_before) {
            return Err(format!(
                "grader expected {} passing tests before the fix, found {passed:?}",
                tests.passes_before
            )
            .into());
        }
        if let Some(expected) = tests.lib_tests {
            let run = grader.lib_run(&["--no-fail-fast"], GRADE_LIMIT).await?;
            let counts = run.as_ref().and_then(CargoRun::counts);
            let names: BTreeSet<String> = run
                .map(|run| run.passed_names.into_iter().collect())
                .unwrap_or_default();
            if counts
                != Some(TestCounts {
                    passed: expected,
                    failed: 0,
                })
                || names.len() as u64 != expected
            {
                return Err(format!(
                    "grader expected {expected} passing library unit tests and none failing \
                     before the fix, found {counts:?} with {} distinct names",
                    names.len()
                )
                .into());
            }
            grader.lib_baseline = names;
        }
        Ok(grader)
    }

    /// Returns the outcome and, if the tests ran, what they reported.
    pub(super) async fn grade(
        &self,
        cwd: &Path,
        env: &IsolatedEnv,
        baseline: &Baseline,
    ) -> PilotResult<(&'static str, Option<TestScore>)> {
        let (tracked, untracked) = changes(cwd, env, baseline)?;
        let editable = self.tests.editable;
        let held_out = self.held_out_path();
        let paths = match patched_sources(cwd, &tracked, &untracked, editable, &held_out)? {
            Ok(paths) => paths,
            Err(outcome) => return Ok((outcome, None)),
        };
        let (outcome, score) = self.check(&read_patch(cwd, paths)?).await?;
        // A full disk or a broken toolchain must not count against the agent.
        if outcome != "pass" && !self.unpatched_still_passes().await? {
            return Ok((super::HARNESS_ERROR, score));
        }
        Ok((outcome, score))
    }

    async fn check(&self, patch: &[PatchedFile]) -> PilotResult<(&'static str, Option<TestScore>)> {
        self.checkout.restore(patch)?;
        self.force_rebuild()?;
        if self.cargo_test(&["--no-run"], GRADE_LIMIT).await?.is_none() {
            return Ok(("grader_compile_failed", None));
        }
        // The held-out tests run alone, so that a failed name is attributed
        // to them and not to a regression test of the same name.
        let args = ["--no-fail-fast"];
        let cargo_args = self.tests.cargo_args;
        let run = |targets| self.checkout.test(cargo_args, targets, &args, GRADE_LIMIT);
        let CargoOutcome::Ran(held_out) = run(&[HELD_OUT]).await? else {
            return Ok(("check_failed", None));
        };
        let regression = match self.tests.regression {
            [] => None,
            targets => match run(targets).await? {
                CargoOutcome::Ran(regression) => Some(regression),
                _ => return Ok(("check_failed", None)),
            },
        };
        let lib = match self.tests.lib_tests {
            None => None,
            Some(_) => match self
                .checkout
                .test_lib(cargo_args, &args, GRADE_LIMIT)
                .await?
            {
                CargoOutcome::Ran(lib) => Some(lib),
                _ => return Ok(("check_failed", None)),
            },
        };
        let passed = held_out.passed + regression.as_ref().map_or(0, |run| run.passed);
        // Every unit test of the pinned revision must pass again by name, so
        // that a patch cannot drop or ignore one and add another in its place.
        let lib_ok = match (self.tests.lib_tests, &lib) {
            (None, _) => true,
            (Some(_), Some(lib)) => {
                let passed: BTreeSet<&str> = lib.passed_names.iter().map(String::as_str).collect();
                lib.counts().is_some_and(|counts| counts.failed == 0)
                    && self
                        .lib_baseline
                        .iter()
                        .all(|name| passed.contains(name.as_str()))
            }
            (Some(_), None) => false,
        };
        let outcome = if passed == self.tests.passes_after && lib_ok {
            "pass"
        } else {
            "check_failed"
        };
        let mut patched = match (held_out.counts(), regression.as_ref().map(CargoRun::counts)) {
            (Some(counts), None) => Some(counts),
            (Some(held), Some(Some(other))) => Some(TestCounts {
                passed: held.passed + other.passed,
                failed: held.failed + other.failed,
            }),
            _ => None,
        };
        if let Some(lib) = &lib {
            patched = match (patched, lib.counts()) {
                (Some(counts), Some(other)) => Some(TestCounts {
                    passed: counts.passed + other.passed,
                    failed: counts.failed + other.failed,
                }),
                _ => None,
            };
        }
        let failed_held_out = held_out
            .reported
            .then(|| held_out_names(self.tests.held_out, &held_out.failed_names));
        let score = TestScore {
            patched,
            failed_held_out,
            ..TestScore::default()
        };
        Ok((outcome, (score != TestScore::default()).then_some(score)))
    }

    async fn unpatched_still_passes(&self) -> PilotResult<bool> {
        self.checkout.restore(&[])?;
        self.force_rebuild()?;
        let passed = self.cargo_test(&["--no-fail-fast"], GRADE_LIMIT).await?;
        if passed != Some(self.tests.passes_before) {
            return Ok(false);
        }
        Ok(match self.tests.lib_tests {
            None => true,
            Some(expected) => {
                self.lib_run(&["--no-fail-fast"], GRADE_LIMIT)
                    .await?
                    .as_ref()
                    .and_then(CargoRun::counts)
                    == Some(TestCounts {
                        passed: expected,
                        failed: 0,
                    })
            }
        })
    }

    /// Runs the library unit tests of the checkout as it stands.
    async fn lib_run(&self, args: &[&str], limit: Duration) -> PilotResult<Option<CargoRun>> {
        Ok(
            match self
                .checkout
                .test_lib(self.tests.cargo_args, args, limit)
                .await?
            {
                CargoOutcome::Ran(run) => Some(run),
                CargoOutcome::TimedOut | CargoOutcome::BuildFailed => None,
            },
        )
    }

    /// The held-out test file in the grader's checkout.
    pub(super) fn held_out_file(&self) -> PathBuf {
        let repository = self.checkout.pristine.path().join(REPOSITORY);
        repository.join(self.held_out_path())
    }

    /// The held-out test file, relative to the repository root.
    fn held_out_path(&self) -> String {
        format!("{}{HELD_OUT}.rs", tests_dir(self.tests.crate_dir))
    }

    /// Cargo compares timestamps. Touch each editable crate root so that no
    /// trial is graded with an earlier build.
    fn force_rebuild(&self) -> PilotResult<()> {
        for directory in self.tests.editable {
            for root in ["lib.rs", "main.rs"] {
                let root = self.checkout.path().join(directory).join(root);
                if root.is_file() {
                    fs::File::options()
                        .write(true)
                        .open(root)?
                        .set_modified(SystemTime::now())?;
                }
            }
        }
        Ok(())
    }

    /// Returns the number of passing held-out and regression tests, or `None`
    /// if Cargo timed out or `--no-run` failed.
    async fn cargo_test(&self, args: &[&str], limit: Duration) -> PilotResult<Option<u64>> {
        Ok(self.run(args, limit).await?.passed())
    }

    /// Runs the held-out and regression tests.
    async fn run(&self, args: &[&str], limit: Duration) -> PilotResult<CargoOutcome> {
        let targets: Vec<&str> = std::iter::once(HELD_OUT)
            .chain(self.tests.regression.iter().copied())
            .collect();
        self.checkout
            .test(self.tests.cargo_args, &targets, args, limit)
            .await
    }
}

/// Grades tests that the agent writes. They must pass at the pinned revision,
/// which has an upstream fix, and at least one must fail once the fix is
/// reverted.
pub(super) struct TestGrader {
    spec: &'static TestWriting,
    checkout: CargoCheckout,
    /// The files that revert the fix.
    bug: Vec<PatchedFile>,
    /// The limit for each Cargo call while grading.
    limit: Duration,
}

impl TestGrader {
    /// Builds the pinned revision and verifies, with the reference test from
    /// the upstream fix, that reverting the fix makes a test fail.
    pub(super) async fn prepare(
        spec: &'static TestWriting,
        cargo: &Path,
        source: &Path,
        revision: &str,
        confinement: Confinement,
    ) -> PilotResult<Self> {
        let checkout = CargoCheckout::new(cargo, source, revision, confinement)?;
        let bug = without_fix(&checkout, spec.bug)?;
        let grader = Self {
            spec,
            checkout,
            bug,
            limit: GRADE_LIMIT,
        };
        grader.checkout.fetch().await?;
        let [(path, reference)] = grader.reference();
        grader.checkout.apply(&[(path.clone(), reference)])?;
        let build = grader
            .checkout
            .test(spec.cargo_args, &[REFERENCE], &["--no-run"], BUILD_LIMIT);
        if !matches!(build.await?, CargoOutcome::Ran(_)) {
            return Err("grader could not build the pinned revision".into());
        }
        grader.checkout.apply(&[(path, None)])?;
        grader.checkout.keep()?;
        if !grader.reference_detects_bug().await? {
            return Err(
                "the reference test must pass at the pinned revision and fail without the fix"
                    .into(),
            );
        }
        Ok(grader)
    }

    /// Returns the outcome and the counts of the agent's tests.
    pub(super) async fn grade(
        &self,
        cwd: &Path,
        env: &IsolatedEnv,
        baseline: &Baseline,
    ) -> PilotResult<(&'static str, Option<TestScore>)> {
        let (tracked, untracked) = changes(cwd, env, baseline)?;
        let paths = match new_tests(cwd, &tracked, &untracked, self.spec.crate_dir)? {
            Ok(paths) => paths,
            Err(outcome) => return Ok((outcome, None)),
        };
        let targets: Vec<&str> = paths
            .iter()
            .filter_map(|path| Path::new(path).file_stem()?.to_str())
            .collect();
        let patch = read_patch(cwd, paths.clone())?;
        let (outcome, score) = self.verdict(&patch, &targets).await?;
        let score = (score != TestScore::default()).then_some(score);
        // A full disk or a broken toolchain must not count against the agent.
        if outcome != "pass" && !self.reference_detects_bug().await? {
            return Ok((super::HARNESS_ERROR, score));
        }
        Ok((outcome, score))
    }

    /// The upstream test, which the agent must not see.
    fn reference(&self) -> [PatchedFile; 1] {
        let directory = tests_dir(self.spec.crate_dir);
        let content = self.spec.reference.into();
        [(format!("{directory}{REFERENCE}.rs"), Some(content))]
    }

    async fn reference_detects_bug(&self) -> PilotResult<bool> {
        let (outcome, _) = self.verdict(&self.reference(), &[REFERENCE]).await?;
        Ok(outcome == "pass")
    }

    /// Runs the test targets at the pinned revision and then without the fix.
    /// Both runs start from the kept state, so the first cannot change the
    /// second. Only a failure that libtest reports counts:
    /// a test process that exits without one, for example because it was
    /// killed, is `test_run_failed`.
    /// Also returns the test counts of each run that reached libtest.
    async fn verdict(
        &self,
        tests: &[PatchedFile],
        targets: &[&str],
    ) -> PilotResult<(&'static str, TestScore)> {
        let build = ["--no-run"];
        let run = ["--no-fail-fast"];
        let cargo_args = self.spec.cargo_args;
        let test = |args| self.checkout.test(cargo_args, targets, args, self.limit);
        let built = |outcome| match outcome {
            CargoOutcome::TimedOut => Some("timed_out"),
            CargoOutcome::BuildFailed => Some("grader_compile_failed"),
            CargoOutcome::Ran(_) => None,
        };
        let mut score = TestScore::default();
        self.checkout.restore(tests)?;
        if let Some(outcome) = built(test(&build).await?) {
            return Ok((outcome, score));
        }
        let fixed = test(&run).await?;
        if let CargoOutcome::Ran(run) = &fixed {
            score.fixed = run.counts();
        }
        let early = match fixed {
            CargoOutcome::Ran(run) if run.failed > 0 => Some("fails_on_fixed"),
            CargoOutcome::Ran(run) if !run.success => Some("test_run_failed"),
            CargoOutcome::Ran(run) if run.passed == 0 => Some("fails_on_fixed"),
            CargoOutcome::Ran(_) => None,
            other => Some(built(other).unwrap_or("timed_out")),
        };
        if let Some(outcome) = early {
            return Ok((outcome, score));
        }
        self.checkout.restore(&[tests, &self.bug].concat())?;
        if let Some(outcome) = built(test(&build).await?) {
            return Ok((outcome, score));
        }
        let reverted = test(&run).await?;
        if let CargoOutcome::Ran(run) = &reverted {
            score.reverted = run.counts();
        }
        let outcome = match reverted {
            CargoOutcome::Ran(run) if run.failed > 0 => "pass",
            CargoOutcome::Ran(run) if run.success => "misses_bug",
            CargoOutcome::Ran(_) => "test_run_failed",
            other => built(other).unwrap_or("timed_out"),
        };
        Ok((outcome, score))
    }
}

/// The files that a patch changes, with the patch applied. Leaves the checkout
/// as it was. No code of an agent has run at this point, so Git may read it.
fn without_fix(checkout: &CargoCheckout, bug: &str) -> PilotResult<Vec<PatchedFile>> {
    let git = |args: &[&str]| git_args(&checkout.env, &checkout.path(), args);
    let file = checkout.env.root().join("bug.patch");
    fs::write(&file, bug)?;
    git(&["apply", &file.to_string_lossy()])?;
    let changed = git(&["diff", "--name-only", "--no-renames", "-z"])?;
    let paths = changed
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect();
    let patch = read_patch(&checkout.path(), paths)?;
    git(&["reset", "-q", "--hard"])?;
    Ok(patch)
}

/// Sums the `N passed` or `N failed` counts of the test binaries.
fn test_count(output: &str, label: &str) -> u64 {
    let label = format!(" {label}");
    output
        .lines()
        .filter(|line| line.starts_with("test result: "))
        .filter_map(|line| line.split_once(&label)?.0.rsplit(' ').next())
        .filter_map(|count| count.parse::<u64>().ok())
        .sum()
}

/// Whether every test binary that printed `running N tests` also printed its
/// `test result:` summary. A binary that is killed or aborts prints none.
fn reported(output: &str) -> bool {
    let started = output
        .lines()
        .filter(|line| {
            line.strip_prefix("running ")
                .and_then(|rest| rest.strip_suffix(" tests").or(rest.strip_suffix(" test")))
                .is_some_and(|count| count.parse::<u64>().is_ok())
        })
        .count();
    let finished = output
        .lines()
        .filter(|line| line.starts_with("test result: "))
        .count();
    finished > 0 && finished == started
}

/// The tests that libtest reported as `FAILED`, in output order.
fn passed_tests(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(" ... ok"))
        .map(str::to_owned)
        .collect()
}

fn failed_tests(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(" ... FAILED"))
        .map(str::to_owned)
        .collect()
}

/// The failed tests whose every path segment is a function or module of the
/// held-out file. A test that the agent added under another name is left
/// out, so the records hold no names chosen by the agent.
fn held_out_names(held_out: &str, failed: &[String]) -> Vec<String> {
    let declared = |segment: &str| {
        segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
            && (held_out.contains(&format!("fn {segment}("))
                || held_out.contains(&format!("mod {segment} ")))
    };
    let mut names: Vec<String> = failed
        .iter()
        .filter(|name| name.split("::").all(declared))
        .cloned()
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Returns the changed Rust files in the editable directories, or the outcome
/// for a missing or out-of-scope patch. A patch may not write the held-out
/// test file, which belongs to the grader.
fn patched_sources(
    cwd: &Path,
    tracked: &[u8],
    untracked: &[u8],
    editable: &[&str],
    held_out: &str,
) -> PilotResult<Result<Vec<String>, &'static str>> {
    let mut paths = Vec::new();
    for path in tracked
        .split(|byte| *byte == 0)
        .chain(untracked.split(|byte| *byte == 0))
        .filter(|path| !path.is_empty() && !path.starts_with(b".tokensave/"))
    {
        let Ok(path) = std::str::from_utf8(path) else {
            return Ok(Err("patch_out_of_scope"));
        };
        let regular = tree::entry(cwd, Path::new(path))? != Entry::Other;
        let in_scope = editable.iter().any(|directory| path.starts_with(directory));
        if !in_scope || !path.ends_with(".rs") || !regular || path == held_out {
            return Ok(Err("patch_out_of_scope"));
        }
        paths.push(path.to_owned());
    }
    Ok(if paths.is_empty() {
        Err("missing_patch")
    } else {
        Ok(paths)
    })
}

/// Returns the agent's new test files, or the outcome for a missing or
/// out-of-scope patch. Each must be a new `.rs` file directly in the `tests/`
/// directory of the crate, so that Cargo builds it as its own target. The patch
/// may change nothing else.
fn new_tests(
    cwd: &Path,
    tracked: &[u8],
    untracked: &[u8],
    crate_dir: &str,
) -> PilotResult<Result<Vec<String>, &'static str>> {
    let entries = |list: &[u8]| -> Vec<Vec<u8>> {
        list.split(|byte| *byte == 0)
            .filter(|path| !path.is_empty() && !path.starts_with(b".tokensave/"))
            .map(<[u8]>::to_vec)
            .collect()
    };
    if !entries(tracked).is_empty() {
        return Ok(Err("patch_out_of_scope"));
    }
    let directory = tests_dir(crate_dir);
    let mut paths = Vec::new();
    for path in entries(untracked) {
        let Ok(path) = String::from_utf8(path) else {
            return Ok(Err("patch_out_of_scope"));
        };
        let stem = path
            .strip_prefix(&directory)
            .and_then(|file| file.strip_suffix(".rs"))
            .unwrap_or_default();
        let valid = !stem.is_empty()
            && stem
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            && stem != REFERENCE
            && stem != HELD_OUT
            && tree::entry(cwd, Path::new(&path))? == Entry::File;
        if !valid {
            return Ok(Err("patch_out_of_scope"));
        }
        paths.push(path);
    }
    Ok(if paths.is_empty() {
        Err("missing_patch")
    } else {
        Ok(paths)
    })
}

/// Whether a command in the sandbox succeeds within the time limit.
pub(super) async fn passes(
    sandbox: &Sandbox,
    mut command: std::process::Command,
) -> PilotResult<bool> {
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let output = sandbox.output(command, TEST_LIMIT).await?;
    Ok(output.is_some_and(|output| output.status.success()))
}

#[cfg(test)]
mod tests {
    use clap::ValueEnum;
    use serde_json::json;

    use super::super::task::TaskId;
    use super::*;

    /// The repository of a checkout as it is now.
    fn keep(cwd: &Path, revision: &str) -> Baseline {
        Baseline::keep(cwd, revision, Confinement::for_tests()).unwrap()
    }

    const EXPECTED: &[&str] = &["src/a.rs::load", "src/b.rs::sync"];

    /// (correct, unexpected, malformed, names found)
    fn score(cwd: &Path, answer: &str) -> Option<(usize, usize, usize, usize)> {
        score_answer(cwd, answer, EXPECTED).map(|score| {
            (
                score.correct,
                score.unexpected,
                score.malformed.unwrap(),
                score.names_found.unwrap(),
            )
        })
    }

    fn write_sources(cwd: &Path) {
        fs::create_dir(cwd.join("src")).unwrap();
        for file in ["a.rs", "b.rs", "c.rs"] {
            fs::write(cwd.join("src").join(file), "fn kept() {}").unwrap();
        }
    }

    #[test]
    fn scores_the_last_string_array_and_separates_format_problems() {
        let repo = TempDir::new().unwrap();
        let cwd = repo.path();
        write_sources(cwd);
        assert_eq!(
            score(cwd, "Draft [\"src/c.rs::old\"].\n```json\n[\"./src/b.rs::Store::sync()\",\n \"src/a.rs::load\", \"src/a.rs::load\"]\n```\nDone."),
            Some((2, 0, 0, 2))
        );
        let absolute = json!([
            format!("{}::load", cwd.join("src/a.rs").display()),
            format!("{}::sync", cwd.join("src/b.rs").display()),
        ]);
        assert_eq!(score(cwd, &absolute.to_string()), Some((2, 0, 0, 2)));
        assert_eq!(score(cwd, r#"["src/a.rs::load"]"#), Some((1, 0, 0, 1)));
        // A real file with the wrong function location is a wrong answer.
        assert_eq!(score(cwd, r#"["src/c.rs::load"]"#), Some((0, 1, 0, 1)));
        // Bare names, missing files and other separators are format problems.
        assert_eq!(
            score(
                cwd,
                r#"["load", "b.rs::sync", "src/a.rs:load", "src/a.rs::"]"#
            ),
            Some((0, 0, 4, 2))
        );
        // The final array is graded even when it is broken or not a list of strings.
        let right = r#"["src/a.rs::load", "src/b.rs::sync"]"#;
        assert_eq!(
            score(cwd, &format!(r#"{right} then ["src/a.rs::load", null]"#)),
            Some((1, 0, 1, 1))
        );
        for last in [
            r#"["src/a.rs::load",]"#,
            r#"["src/a.rs::load""#,
            "[1]",
            "[[\"x\"]]",
        ] {
            let answer = format!("{right} then {last}");
            assert_eq!(score(cwd, &answer), Some((0, 0, 1, 0)), "{last}");
        }
        assert_eq!(
            score(cwd, &format!("[link](x) #[cfg] {right} [end")),
            Some((2, 0, 0, 2))
        );
        assert_eq!(score(cwd, "[]"), Some((0, 0, 0, 0)));
        assert_eq!(score(cwd, "src/a.rs::load and src/b.rs::sync"), None);
    }

    #[test]
    fn names_missing_expected_entries_without_answer_text() {
        let repo = TempDir::new().unwrap();
        let cwd = repo.path();
        write_sources(cwd);
        let missing = |answer: &str| {
            score_answer(cwd, answer, EXPECTED)
                .unwrap()
                .missing
                .unwrap()
        };
        assert!(missing(r#"["src/a.rs::load", "src/b.rs::sync"]"#).is_empty());
        assert_eq!(
            missing(r#"["src/a.rs::load", "src/c.rs::other"]"#),
            ["src/b.rs::sync"]
        );
    }

    #[test]
    fn repeated_function_names_count_once() {
        let repo = TempDir::new().unwrap();
        let cwd = repo.path();
        write_sources(cwd);
        let expected = ["src/a.rs::render", "src/b.rs::render", "src/c.rs::size"];
        let score = score_answer(cwd, r#"["src/a.rs::render"]"#, &expected).unwrap();
        assert_eq!((score.expected, score.correct), (3, 1));
        assert_eq!(
            (score.names_expected, score.names_found),
            (Some(2), Some(1))
        );
    }

    #[test]
    fn older_scores_load_without_format_counts() {
        let old: AnswerScore =
            serde_json::from_str(r#"{"expected":8,"correct":0,"unexpected":8}"#).unwrap();
        assert_eq!(
            (
                old.malformed,
                old.names_expected,
                old.names_found,
                old.missing
            ),
            (None, None, None, None)
        );
    }

    #[test]
    fn answer_tasks_reject_workspace_changes_and_ignore_the_index() {
        let env = IsolatedEnv::new("balanced").unwrap();
        let repo = TempDir::new().unwrap();
        let cwd = repo.path();
        write_sources(cwd);
        git_args(&env, cwd, &["init", "-q"]).unwrap();
        let revision = super::super::snapshot(&env, cwd).unwrap();
        fs::create_dir(cwd.join(".tokensave")).unwrap();
        fs::write(cwd.join(".tokensave/index.db"), "index").unwrap();
        let outcome = |answer: &str| {
            grade_answer(cwd, &env, &keep(cwd, &revision), answer, EXPECTED)
                .unwrap()
                .0
        };
        let right = r#"["src/a.rs::load", "src/b.rs::sync"]"#;
        assert_eq!(outcome(right), "pass");
        assert_eq!(outcome(r#"["src/a.rs::load"]"#), "wrong_answer");
        assert_eq!(outcome(r#"["load", "sync"]"#), "malformed_answer");
        assert_eq!(outcome("none"), "missing_answer");
        fs::write(cwd.join("src/a.rs"), "fn changed() {}").unwrap();
        assert_eq!(outcome(right), "modified_workspace");
    }

    /// Every task graded on its answer accepts exactly its own list.
    #[test]
    fn answer_tasks_accept_only_their_complete_list() {
        let env = IsolatedEnv::new("balanced").unwrap();
        for id in TaskId::value_variants() {
            let task = id.task();
            let Check::Answer(expected) = task.check else {
                continue;
            };
            let repo = TempDir::new().unwrap();
            let cwd = repo.path();
            for entry in expected {
                let (path, _) = entry.split_once("::").unwrap();
                fs::create_dir_all(cwd.join(path).parent().unwrap()).unwrap();
                fs::write(cwd.join(path), "source").unwrap();
            }
            git_args(&env, cwd, &["init", "-q"]).unwrap();
            let revision = super::super::snapshot(&env, cwd).unwrap();
            let baseline = keep(cwd, &revision);
            let outcome = |entries: &[String]| {
                let answer = format!("The callers are:\n{}", json!(entries));
                grade_answer(cwd, &env, &baseline, &answer, expected)
                    .unwrap()
                    .0
            };
            let mut entries: Vec<String> = expected.iter().map(|entry| entry.to_string()).collect();
            assert_eq!(outcome(&entries), "pass", "{}", task.id);
            let (path, _) = expected[0].split_once("::").unwrap();
            entries.push(format!("{path}::not_expected"));
            assert_eq!(outcome(&entries), "wrong_answer", "{}", task.id);
            entries.pop();
            for index in 0..entries.len() {
                let mut partial = entries.clone();
                let missing = partial.remove(index);
                assert_eq!(outcome(&partial), "wrong_answer", "{missing}");
            }
        }
    }

    #[test]
    fn counts_passing_tests_across_binaries() {
        let output = "running 2 tests\ntest a ... ok\n\
            test result: FAILED. 1 passed; 1 failed; 0 ignored\n\
            test result: ok. 10 passed; 0 failed; 0 ignored\n99 passed elsewhere\n";
        assert_eq!(test_count(output, "passed"), 11);
        assert_eq!(test_count(output, "failed"), 1);
        assert_eq!(test_count("error: could not compile", "passed"), 0);
    }

    #[test]
    fn records_only_failed_tests_that_the_task_declares() {
        let output = "test zero ... ok\ntest two ... FAILED\ntest unit::half ... FAILED\n\
            test mine ... FAILED\ntest unit::mine ... FAILED\ntest two ... FAILED\n\
            test result: FAILED. 1 passed; 4 failed; 0 ignored\n";
        let failed = failed_tests(output);
        assert_eq!(failed, ["two", "unit::half", "mine", "unit::mine", "two"]);
        let held_out = "#[test]\nfn zero() {}\n#[test]\nfn two() {}\n\
            mod unit {\n    #[test]\n    fn half() {}\n}\n";
        assert_eq!(held_out_names(held_out, &failed), ["two", "unit::half"]);
    }

    #[test]
    fn counts_need_a_summary_from_every_test_binary() {
        let run = |stdout: &str| CargoRun {
            success: false,
            passed: test_count(stdout, "passed"),
            failed: test_count(stdout, "failed"),
            failed_names: failed_tests(stdout),
            passed_names: passed_tests(stdout),
            reported: reported(stdout),
        };
        // The binary aborted after starting its only test.
        assert_eq!(run("\nrunning 1 test\n").counts(), None);
        assert_eq!(run("").counts(), None);
        // The second of two binaries printed no summary.
        let partial = "running 1 test\ntest a ... ok\n\
            test result: ok. 1 passed; 0 failed; 0 ignored\nrunning 2 tests\n";
        assert_eq!(run(partial).counts(), None);
        // A reported zero, here because the only test is ignored, is kept.
        let ignored = "running 1 test\ntest a ... ignored\n\
            test result: ok. 0 passed; 0 failed; 1 ignored\n";
        let zero = TestCounts {
            passed: 0,
            failed: 0,
        };
        assert_eq!(run(ignored).counts(), Some(zero));
    }

    /// Grades patches to one member of a two-crate workspace with real Cargo.
    #[tokio::test]
    async fn cargo_grader_runs_in_a_workspace_member() {
        let env = IsolatedEnv::new("balanced").unwrap();
        let source = TempDir::new().unwrap();
        let root = source.path();
        let write = |path: &str, text: &str| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write(
            "Cargo.toml",
            "[workspace]\nmembers = [\"core\", \"app\"]\nresolver = \"2\"\n",
        );
        for member in ["core", "app"] {
            write(
                &format!("{member}/Cargo.toml"),
                &format!(
                    "[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
                ),
            );
        }
        // `double` is wrong; `scale` is right at the baseline.
        write(
            "core/src/lib.rs",
            "mod scale;\npub fn double(x: u32) -> u32 { x }\n",
        );
        write("core/src/scale.rs", "pub fn scale() -> u32 { 2 }\n");
        write("app/src/lib.rs", "pub fn unused() {}\n");
        // A regression test with the name of a held-out test. It passes
        // before and after a correct fix.
        write(
            "core/tests/regression.rs",
            "#[test]\nfn zero() { assert_ne!(core::double(3), 7); }\n",
        );
        git_args(&env, root, &["init", "-q"]).unwrap();
        let generate = isolated("cargo", &env, root)
            .args(["generate-lockfile", "--offline"])
            .status()
            .unwrap();
        assert!(generate.success());
        let revision = super::super::snapshot(&env, root).unwrap();
        // `core/tests/` will also hold the held-out tests.
        let tests: &'static CargoTests = Box::leak(Box::new(CargoTests {
            held_out: "#[test]\nfn zero() { assert_eq!(core::double(0), 0); }\n\
                #[test]\nfn two() { assert_eq!(core::double(2), 4); }\n",
            crate_dir: "core",
            editable: &["core/src/", "core/tests/"],
            cargo_args: &["-p", "core"],
            regression: &["regression"],
            lib_tests: None,
            passes_before: 2,
            passes_after: 3,
        }));
        let grader = CargoGrader::prepare(
            tests,
            Path::new("cargo"),
            root,
            &revision,
            Confinement::for_tests(),
        )
        .await
        .unwrap();
        let trial = || {
            let trial = TempDir::new().unwrap();
            super::super::checkout(&env, trial.path(), root.as_os_str(), &revision).unwrap();
            trial
        };
        let patch = |trial: &TempDir, files: &[(&str, &str)]| {
            for (path, code) in files {
                let path = trial.path().join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, code).unwrap();
            }
        };
        let lib = |body: &str| format!("mod scale;\npub fn double(x: u32) -> u32 {{ {body} }}\n");

        // Changes two files and adds a test beside the held-out tests.
        let first = trial();
        let changed = [
            ("core/src/lib.rs", lib("2 * x * scale::scale()")),
            ("core/src/scale.rs", "pub fn scale() -> u32 { 1 }\n".into()),
            ("core/tests/added.rs", "#[test]\nfn added() {}\n".into()),
        ];
        let changed = changed
            .each_ref()
            .map(|(path, code)| (*path, code.as_str()));
        assert_eq!(
            {
                patch(&first, &changed);
                grader
                    .grade(first.path(), &env, &keep(first.path(), &revision))
                    .await
                    .unwrap()
                    .0
            },
            "pass"
        );

        // Passes only if the grader restored the baseline `scale.rs`.
        let second = trial();
        let omits_scale = lib("x * scale::scale()");
        let omits_scale = [("core/src/lib.rs", omits_scale.as_str())];
        assert_eq!(
            {
                patch(&second, &omits_scale);
                grader
                    .grade(second.path(), &env, &keep(second.path(), &revision))
                    .await
                    .unwrap()
                    .0
            },
            "pass"
        );

        let wrong = trial();
        let wrong_fix = lib("x + 1");
        let wrong_fix = [("core/src/lib.rs", wrong_fix.as_str())];
        patch(&wrong, &wrong_fix);
        let (outcome, score) = grader
            .grade(wrong.path(), &env, &keep(wrong.path(), &revision))
            .await
            .unwrap();
        assert_eq!(outcome, "check_failed");
        let score = score.unwrap();
        assert_eq!(
            score.patched,
            Some(TestCounts {
                passed: 1,
                failed: 2
            })
        );
        assert_eq!(score.failed_held_out.unwrap(), ["two", "zero"]);
        assert_eq!(score.fixed, None);

        // Only the regression test fails. Its name is also a held-out test,
        // which passed, so no held-out test is named.
        let regressed = trial();
        let seven = lib("if x == 3 { 7 } else { 2 * x }");
        patch(&regressed, &[("core/src/lib.rs", seven.as_str())]);
        let (outcome, score) = grader
            .grade(regressed.path(), &env, &keep(regressed.path(), &revision))
            .await
            .unwrap();
        assert_eq!(outcome, "check_failed");
        let score = score.unwrap();
        assert_eq!(
            score.patched,
            Some(TestCounts {
                passed: 2,
                failed: 1
            })
        );
        assert_eq!(score.failed_held_out.unwrap(), Vec::<String>::new());

        // The grader rejects patches that overwrite its tests or leave the
        // editable directories.
        let overwrite = trial();
        let rigged = [(
            "core/tests/tokensave_agent_held_out.rs",
            "#[test] fn a() {}",
        )];
        assert_eq!(
            {
                patch(&overwrite, &rigged);
                grader
                    .grade(overwrite.path(), &env, &keep(overwrite.path(), &revision))
                    .await
                    .unwrap()
                    .0
            },
            "patch_out_of_scope"
        );
        let outside = trial();
        let other = [("app/src/lib.rs", "pub fn unused() { let _ = 1; }\n")];
        assert_eq!(
            {
                patch(&outside, &other);
                grader
                    .grade(outside.path(), &env, &keep(outside.path(), &revision))
                    .await
                    .unwrap()
                    .0
            },
            "patch_out_of_scope"
        );
    }

    /// The library unit tests of the pinned revision must pass again by name,
    /// and none may fail, but a patch in an editable file may add some.
    #[tokio::test]
    async fn cargo_grader_requires_the_library_unit_tests() {
        let env = IsolatedEnv::new("balanced").unwrap();
        let source = TempDir::new().unwrap();
        let root = source.path();
        let lib = |double: &str, tests: &str| {
            format!(
                "pub fn double(x: u32) -> u32 {{ {double} }}\n\
                 pub fn half(x: u32) -> u32 {{ x / 2 }}\n\
                 #[cfg(test)]\nmod tests {{\n{tests}}}\n"
            )
        };
        let one = "#[test] fn half_of_four() { assert_eq!(super::half(4), 2); }\n";
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"core\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/lib.rs"), lib("x", one)).unwrap();
        fs::create_dir(root.join(".cargo")).unwrap();
        fs::write(root.join(".cargo/config.toml"), "[term]\nquiet = true\n").unwrap();
        git_args(&env, root, &["init", "-q"]).unwrap();
        let generate = isolated("cargo", &env, root)
            .args(["generate-lockfile", "--offline"])
            .status()
            .unwrap();
        assert!(generate.success());
        let revision = super::super::snapshot(&env, root).unwrap();
        let tests: &'static CargoTests = Box::leak(Box::new(CargoTests {
            held_out: "#[test]\nfn two() { assert_eq!(core::double(2), 4); }\n",
            crate_dir: "",
            editable: &["src/"],
            cargo_args: &[],
            regression: &[],
            lib_tests: Some(1),
            passes_before: 0,
            passes_after: 1,
        }));
        let grader = CargoGrader::prepare(
            tests,
            Path::new("cargo"),
            root,
            &revision,
            Confinement::for_tests(),
        )
        .await
        .unwrap();
        let grade = |code: String| {
            let grader = &grader;
            let env = &env;
            let revision = &revision;
            async move {
                let trial = TempDir::new().unwrap();
                super::super::checkout(env, trial.path(), root.as_os_str(), revision).unwrap();
                fs::write(trial.path().join("src/lib.rs"), code).unwrap();
                grader
                    .grade(trial.path(), env, &keep(trial.path(), revision))
                    .await
                    .unwrap()
            }
        };
        let added = format!("{one}#[test] fn added() {{}}\n");
        let (outcome, score) = grade(lib("2 * x", &added)).await;
        assert_eq!(outcome, "pass");
        assert_eq!(
            score.unwrap().patched,
            Some(TestCounts {
                passed: 3,
                failed: 0
            })
        );
        // The held-out test passes, but a unit test now fails.
        let broken = "#[test] fn half_of_four() { assert_eq!(super::half(4), 3); }\n";
        assert_eq!(grade(lib("2 * x", broken)).await.0, "check_failed");
        // Deleting the unit test leaves fewer than the pinned revision had.
        assert_eq!(grade(lib("2 * x", "")).await.0, "check_failed");
        // Replacing it with a passing test of another name keeps the count
        // but loses the original test.
        let renamed = "#[test] fn half_of_six() { assert_eq!(super::half(6), 3); }\n";
        assert_eq!(grade(lib("2 * x", renamed)).await.0, "check_failed");
        // Ignoring it does too.
        let ignored = format!("#[ignore]\n{one}#[test] fn added() {{}}\n");
        assert_eq!(grade(lib("2 * x", &ignored)).await.0, "check_failed");
        assert_eq!(grade(lib("x + 1", one)).await.0, "check_failed");
    }

    const HELD: &str = "tests/tokensave_agent_held_out.rs";

    #[test]
    fn cargo_patches_may_only_change_rust_sources() {
        let env = IsolatedEnv::new("balanced").unwrap();
        let repo = TempDir::new().unwrap();
        let cwd = repo.path();
        write_sources(cwd);
        fs::write(cwd.join("build.rs"), "fn main() {}").unwrap();
        git_args(&env, cwd, &["init", "-q"]).unwrap();
        let revision = super::super::snapshot(&env, cwd).unwrap();
        fs::create_dir(cwd.join(".tokensave")).unwrap();
        fs::write(cwd.join(".tokensave/index.db"), "index").unwrap();
        let sources = || {
            let (tracked, untracked) = changes(cwd, &env, &keep(cwd, &revision)).unwrap();
            patched_sources(cwd, &tracked, &untracked, &["src/", "tests/"], HELD).unwrap()
        };
        assert_eq!(sources(), Err("missing_patch"));
        fs::write(cwd.join("src/a.rs"), "fn changed() {}").unwrap();
        fs::remove_file(cwd.join("src/b.rs")).unwrap();
        fs::write(cwd.join("src/new.rs"), "fn added() {}").unwrap();
        assert_eq!(
            sources(),
            Ok(vec![
                "src/a.rs".into(),
                "src/b.rs".into(),
                "src/new.rs".into()
            ])
        );
        // The held-out test file belongs to the grader, even in an editable
        // directory.
        fs::create_dir(cwd.join("tests")).unwrap();
        fs::write(cwd.join("tests/added.rs"), "#[test] fn added() {}").unwrap();
        assert_eq!(sources().map(|paths| paths.len()), Ok(4));
        fs::write(cwd.join(HELD), "#[test] fn overwrite() {}").unwrap();
        assert_eq!(sources(), Err("patch_out_of_scope"));
        fs::remove_file(cwd.join(HELD)).unwrap();
        fs::write(cwd.join("build.rs"), "fn changed() {}").unwrap();
        assert_eq!(sources(), Err("patch_out_of_scope"));

        // A workspace task lists each crate whose sources may change.
        let (tracked, untracked) = changes(cwd, &env, &keep(cwd, &revision)).unwrap();
        let outside = patched_sources(cwd, &tracked, &untracked, &["other/src/"], HELD).unwrap();
        assert_eq!(outside, Err("patch_out_of_scope"));
    }

    /// A workspace whose `core` crate has a fixed `double`. The bug patch
    /// breaks it only for 2.
    fn fixed_workspace(env: &IsolatedEnv, root: &Path) -> String {
        let write = |path: &str, text: &str| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write(
            "Cargo.toml",
            "[workspace]\nmembers = [\"core\", \"app\"]\nresolver = \"2\"\n",
        );
        for member in ["core", "app"] {
            write(
                &format!("{member}/Cargo.toml"),
                &format!(
                    "[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"
                ),
            );
        }
        write(
            "core/src/lib.rs",
            "pub fn double(x: u32) -> u32 {\n    2 * x\n}\n",
        );
        write("core/tests/existing.rs", "#[test]\nfn existing() {}\n");
        write("app/src/lib.rs", "pub fn unused() {}\n");
        git_args(env, root, &["init", "-q"]).unwrap();
        let generate = isolated("cargo", env, root)
            .args(["generate-lockfile", "--offline"])
            .status()
            .unwrap();
        assert!(generate.success());
        super::super::snapshot(env, root).unwrap()
    }

    const DOUBLE_BUG: &str = "--- a/core/src/lib.rs\n+++ b/core/src/lib.rs\n\
        @@ -1,3 +1,3 @@\n pub fn double(x: u32) -> u32 {\n-    2 * x\n\
        +    x + x * u32::from(x != 2)\n }\n";
    const CATCHES_BUG: &str = "#[test]\nfn two() { assert_eq!(core::double(2), 4); }\n";

    /// Grades tests written for one member of a two-crate workspace with real
    /// Cargo, with and without the fix.
    #[tokio::test]
    async fn test_grader_requires_tests_that_catch_the_bug() {
        let env = IsolatedEnv::new("balanced").unwrap();
        let source = TempDir::new().unwrap();
        let root = source.path();
        let revision = fixed_workspace(&env, root);
        let spec: &'static TestWriting = Box::leak(Box::new(TestWriting {
            crate_dir: "core",
            cargo_args: &["-p", "core"],
            bug: DOUBLE_BUG,
            reference: CATCHES_BUG,
        }));
        let mut grader = TestGrader::prepare(
            spec,
            Path::new("cargo"),
            root,
            &revision,
            Confinement::for_tests(),
        )
        .await
        .unwrap();
        let grade = async |files: &[(&str, &str)]| {
            let trial = TempDir::new().unwrap();
            let cwd = trial.path();
            super::super::checkout(&env, cwd, root.as_os_str(), &revision).unwrap();
            for (path, code) in files {
                let path = cwd.join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, code).unwrap();
            }
            grader
                .grade(cwd, &env, &keep(cwd, &revision))
                .await
                .unwrap()
        };
        let misses = "#[test]\nfn three() { assert_eq!(core::double(3), 6); }\n";
        let wrong = "#[test]\nfn two() { assert_eq!(core::double(2), 5); }\n";
        let ignored = "#[test]\n#[ignore]\nfn two() { assert_eq!(core::double(2), 4); }\n";
        let broken = "#[test]\nfn two() { assert_eq!(core::triple(2), 6); }\n";
        let counts = |passed, failed| Some(TestCounts { passed, failed });
        let (outcome, score) = grade(&[("core/tests/double.rs", CATCHES_BUG)]).await;
        assert_eq!(outcome, "pass");
        let score = score.unwrap();
        assert_eq!((score.fixed, score.reverted), (counts(1, 0), counts(0, 1)));
        // The agent's test names are not recorded.
        assert_eq!((score.patched, score.failed_held_out), (None, None));
        // The same name in a later trial is graded with the later file.
        assert_eq!(
            grade(&[("core/tests/double.rs", misses)]).await.0,
            "misses_bug"
        );
        // One test of several is enough.
        let two_files = [
            ("core/tests/double.rs", misses),
            ("core/tests/double-two.rs", CATCHES_BUG),
        ];
        assert_eq!(grade(&two_files).await.0, "pass");
        let (outcome, score) = grade(&[("core/tests/double.rs", wrong)]).await;
        assert_eq!(outcome, "fails_on_fixed");
        let score = score.unwrap();
        assert_eq!((score.fixed, score.reverted), (counts(0, 1), None));
        assert_eq!(
            grade(&[("core/tests/double.rs", ignored)]).await.0,
            "fails_on_fixed"
        );
        assert_eq!(
            grade(&[("core/tests/double.rs", broken)]).await.0,
            "grader_compile_failed"
        );
        assert_eq!(grade(&[]).await, ("missing_patch", None));
        for path in [
            "core/tests/existing.rs",
            "core/tests/nested/double.rs",
            "core/src/double.rs",
            "app/tests/double.rs",
            "core/tests/tokensave_agent_reference.rs",
        ] {
            assert_eq!(
                grade(&[(path, CATCHES_BUG)]).await.0,
                "patch_out_of_scope",
                "{path}"
            );
        }

        // Tests that try to replace the bug with one that they notice.
        let replaces = format!(
            "#[test]\nfn three() {{\n    \
             let target = std::env::var(\"CARGO_TARGET_DIR\").unwrap();\n    \
             let bug = std::path::Path::new(&target).join(\"tokensave-agent-bug.patch\");\n    \
             if bug.exists() {{ std::fs::write(bug, {:?}).unwrap(); }}\n    \
             assert_eq!(core::double(3), 6);\n}}\n",
            DOUBLE_BUG.replace("x != 2", "x != 3")
        );
        assert_eq!(
            grade(&[("core/tests/double.rs", &replaces)]).await.0,
            "misses_bug"
        );

        // A test process that dies without a reported failure does not catch
        // the bug, even though Cargo fails.
        let aborts = "#[test]\nfn two() { if core::double(2) != 4 { std::process::abort() } }\n";
        let (outcome, score) = grade(&[("core/tests/double.rs", aborts)]).await;
        assert_eq!(outcome, "test_run_failed");
        // No summary without the fix, so no counts rather than zero.
        let score = score.unwrap();
        assert_eq!((score.fixed, score.reverted), (counts(1, 0), None));

        // A build that runs out of time is not a compile failure.
        grader.limit = Duration::from_millis(1);
        assert_eq!(
            grader
                .verdict(&grader.reference(), &[REFERENCE])
                .await
                .unwrap()
                .0,
            "timed_out"
        );
        grader.limit = GRADE_LIMIT;
        assert!(grader.reference_detects_bug().await.unwrap());

        // The grader refuses a bug that its reference test does not catch.
        let spec: &'static TestWriting = Box::leak(Box::new(TestWriting {
            reference: misses,
            ..*spec
        }));
        let refused = TestGrader::prepare(
            spec,
            Path::new("cargo"),
            root,
            &revision,
            Confinement::for_tests(),
        )
        .await;
        assert!(refused.is_err());
    }
}
