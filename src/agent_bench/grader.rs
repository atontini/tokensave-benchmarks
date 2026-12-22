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

use super::task::{CargoTests, TestWriting};
use super::{checkout, git_args, isolated, IsolatedEnv, PilotResult};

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
fn changes(cwd: &Path, env: &IsolatedEnv, revision: &str) -> PilotResult<(Vec<u8>, Vec<u8>)> {
    let tracked = git_args(
        env,
        cwd,
        &["diff", "--name-only", "--no-renames", "-z", revision, "--"],
    )?;
    let untracked = git_args(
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
    revision: &str,
    answer: &str,
    expected: &[&str],
) -> PilotResult<(&'static str, Option<AnswerScore>)> {
    let score = score_answer(cwd, answer, expected);
    let (tracked, untracked) = changes(cwd, env, revision)?;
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
        && cwd.join(path).is_file()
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
    revision: &str,
    rustc: &Path,
) -> PilotResult<&'static str> {
    let (tracked, untracked) = changes(cwd, env, revision)?;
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
    let source = cwd.join(FILE);
    if tracked.is_empty() || !fs::symlink_metadata(&source).is_ok_and(|metadata| metadata.is_file())
    {
        return Ok("missing_patch");
    }

    let scratch = TempDir::with_prefix("tokensave-agent-grader-")?;
    let grader_env = IsolatedEnv::new("balanced")?;
    let mut candidate = fs::File::create(scratch.path().join("candidate.rs"))?;
    std::io::copy(&mut fs::File::open(source)?, &mut candidate)?;
    candidate.write_all(b"\n")?;
    candidate.write_all(CHECKS.as_bytes())?;
    drop(candidate);
    let exe = scratch
        .path()
        .join(if cfg!(windows) { "check.exe" } else { "check" });
    let mut compile = isolated(rustc, &grader_env, scratch.path());
    compile
        .args(["--edition=2021", "--test", "candidate.rs", "-o"])
        .arg(&exe)
        .env("CARGO_MANIFEST_DIR", scratch.path());
    if !passes(compile).await? {
        return Ok("grader_compile_failed");
    }
    let mut test = isolated(&exe, &grader_env, scratch.path());
    test.args([OsStr::new("held_out::"), OsStr::new("--test-threads=1")]);
    test.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut test = tokio::process::Command::from(test);
    test.kill_on_drop(true);
    let result = tokio::time::timeout(Duration::from_secs(60), test.output()).await;
    Ok(
        if matches!(result, Ok(Ok(output)) if output.status.success()
        && String::from_utf8_lossy(&output.stdout).contains("4 passed; 0 failed"))
        {
            "pass"
        } else {
            "check_failed"
        },
    )
}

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
    /// Held-out and regression tests with the patch applied.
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

/// A grader's own checkout of the task repository, with a build directory
/// that keeps the dependencies between trials. The agent never sees it.
struct CargoCheckout {
    cargo: PathBuf,
    env: IsolatedEnv,
    repo: TempDir,
    target: TempDir,
}

impl CargoCheckout {
    fn new(cargo: &Path, source: &Path, revision: &str) -> PilotResult<Self> {
        let grader = Self {
            cargo: cargo.to_owned(),
            env: IsolatedEnv::new("balanced")?,
            repo: TempDir::with_prefix("tokensave-agent-grader-")?,
            target: TempDir::with_prefix("tokensave-agent-target-")?,
        };
        checkout(
            &grader.env,
            grader.repo.path(),
            source.as_os_str(),
            revision,
        )?;
        Ok(grader)
    }

    fn path(&self) -> &Path {
        self.repo.path()
    }

    /// Restores `HEAD` and removes files that the previous trial added. Unlike
    /// a checkout of each editable directory, this works when a directory has
    /// no tracked files.
    fn reset(&self) -> PilotResult<()> {
        git_args(&self.env, self.path(), &["reset", "-q", "--hard", "HEAD"])?;
        git_args(&self.env, self.path(), &["clean", "-fdq"])?;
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
        let mut command = isolated(&self.cargo, &self.env, self.path());
        command
            .args(["test", "--locked"])
            .args(cargo_args)
            .args(targets.iter().flat_map(|target| ["--test", target]))
            .args(args)
            .env("CARGO_TARGET_DIR", self.target.path())
            .env("CARGO_INCREMENTAL", "0")
            .env("CARGO_PROFILE_DEV_DEBUG", "0")
            .env("CARGO_PROFILE_TEST_DEBUG", "0")
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // Reuse the operator's crate downloads, as `isolated` does for Rustup.
        let cargo_home = std::env::var_os("CARGO_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::home_dir().map(|home| home.join(".cargo")));
        if let Some(cargo_home) = cargo_home {
            command.env("CARGO_HOME", cargo_home);
        }
        let mut command = tokio::process::Command::from(command);
        command.kill_on_drop(true);
        let Ok(output) = tokio::time::timeout(limit, command.output()).await else {
            return Ok(CargoOutcome::TimedOut);
        };
        let output = output?;
        if args.contains(&"--no-run") && !output.status.success() {
            return Ok(CargoOutcome::BuildFailed);
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(CargoOutcome::Ran(CargoRun {
            success: output.status.success(),
            passed: test_count(&stdout, "passed"),
            failed: test_count(&stdout, "failed"),
            failed_names: failed_tests(&stdout),
            reported: reported(&stdout),
        }))
    }
}

/// Grades patches with held-out Cargo tests. Dependencies are built once.
pub(super) struct CargoGrader {
    tests: &'static CargoTests,
    checkout: CargoCheckout,
}

impl CargoGrader {
    /// Builds the unpatched revision and verifies that the held-out tests fail
    /// there while the existing tests pass.
    pub(super) async fn prepare(
        tests: &'static CargoTests,
        cargo: &Path,
        source: &Path,
        revision: &str,
    ) -> PilotResult<Self> {
        let grader = Self {
            tests,
            checkout: CargoCheckout::new(cargo, source, revision)?,
        };
        let repo = grader.checkout.path();
        let env = &grader.checkout.env;
        let held_out = grader.held_out_path();
        let path = repo.join(&held_out);
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(path, tests.held_out)?;
        // Commit the held-out tests so that each reset restores them, even
        // when an editable directory contains them.
        git_args(env, repo, &["add", "-f", "--", &held_out])?;
        git_args(
            env,
            repo,
            &[
                "-c",
                "user.name=TokenSave Benchmark",
                "-c",
                "user.email=benchmark@example.invalid",
                "commit",
                "-qm",
                "Held-out tests",
            ],
        )?;
        if grader
            .cargo_test(&["--no-run"], BUILD_LIMIT)
            .await?
            .is_none()
        {
            return Err("grader could not build the unpatched revision".into());
        }
        let passed = grader
            .cargo_test(&["--offline", "--no-fail-fast"], GRADE_LIMIT)
            .await?;
        if passed != Some(tests.passes_before) {
            return Err(format!(
                "grader expected {} passing tests before the fix, found {passed:?}",
                tests.passes_before
            )
            .into());
        }
        Ok(grader)
    }

    /// Returns the outcome and, if the tests ran, what they reported.
    pub(super) async fn grade(
        &self,
        cwd: &Path,
        env: &IsolatedEnv,
        revision: &str,
    ) -> PilotResult<(&'static str, Option<TestScore>)> {
        let (tracked, untracked) = changes(cwd, env, revision)?;
        let editable = self.tests.editable;
        let held_out = self.held_out_path();
        let paths = match patched_sources(cwd, &tracked, &untracked, editable, &held_out)? {
            Ok(paths) => paths,
            Err(outcome) => return Ok((outcome, None)),
        };
        let (outcome, score) = self.check(cwd, &paths).await?;
        // A full disk or a broken toolchain must not count against the agent.
        if outcome != "pass" && !self.unpatched_still_passes().await? {
            return Ok((super::HARNESS_ERROR, score));
        }
        Ok((outcome, score))
    }

    async fn check(
        &self,
        cwd: &Path,
        paths: &[String],
    ) -> PilotResult<(&'static str, Option<TestScore>)> {
        self.checkout.reset()?;
        for path in paths {
            let target = self.checkout.path().join(path);
            if cwd.join(path).exists() {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(cwd.join(path), target)?;
            } else {
                fs::remove_file(target)?;
            }
        }
        self.force_rebuild()?;
        if self
            .cargo_test(&["--offline", "--no-run"], GRADE_LIMIT)
            .await?
            .is_none()
        {
            return Ok(("grader_compile_failed", None));
        }
        // The held-out tests run alone, so that a failed name is attributed
        // to them and not to a regression test of the same name.
        let args = ["--offline", "--no-fail-fast"];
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
        let passed = held_out.passed + regression.as_ref().map_or(0, |run| run.passed);
        let outcome = if passed == self.tests.passes_after {
            "pass"
        } else {
            "check_failed"
        };
        let patched = match (held_out.counts(), regression.as_ref().map(CargoRun::counts)) {
            (Some(counts), None) => Some(counts),
            (Some(held), Some(Some(other))) => Some(TestCounts {
                passed: held.passed + other.passed,
                failed: held.failed + other.failed,
            }),
            _ => None,
        };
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
        self.checkout.reset()?;
        self.force_rebuild()?;
        let passed = self
            .cargo_test(&["--offline", "--no-fail-fast"], GRADE_LIMIT)
            .await?;
        Ok(passed == Some(self.tests.passes_before))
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
    /// The patch that reverts the fix, kept outside the checkout.
    bug: PathBuf,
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
    ) -> PilotResult<Self> {
        let checkout = CargoCheckout::new(cargo, source, revision)?;
        let bug = checkout.target.path().join("tokensave-agent-bug.patch");
        fs::write(&bug, spec.bug)?;
        let grader = Self {
            spec,
            checkout,
            bug,
            limit: GRADE_LIMIT,
        };
        grader.write_reference()?;
        let build = grader
            .checkout
            .test(spec.cargo_args, &[REFERENCE], &["--no-run"], BUILD_LIMIT);
        if !matches!(build.await?, CargoOutcome::Ran(_)) {
            return Err("grader could not build the pinned revision".into());
        }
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
        revision: &str,
    ) -> PilotResult<(&'static str, Option<TestScore>)> {
        let (tracked, untracked) = changes(cwd, env, revision)?;
        let paths = match new_tests(cwd, &tracked, &untracked, self.spec.crate_dir)? {
            Ok(paths) => paths,
            Err(outcome) => return Ok((outcome, None)),
        };
        self.checkout.reset()?;
        for path in &paths {
            let target = self.checkout.path().join(path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(cwd.join(path), target)?;
        }
        let targets: Vec<&str> = paths
            .iter()
            .filter_map(|path| Path::new(path).file_stem()?.to_str())
            .collect();
        let (outcome, score) = self.verdict(&targets).await?;
        let score = (score != TestScore::default()).then_some(score);
        // A full disk or a broken toolchain must not count against the agent.
        if outcome != "pass" && !self.reference_detects_bug().await? {
            return Ok((super::HARNESS_ERROR, score));
        }
        Ok((outcome, score))
    }

    fn write_reference(&self) -> PilotResult<()> {
        let path = self
            .checkout
            .path()
            .join(format!("{}{REFERENCE}.rs", tests_dir(self.spec.crate_dir)));
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(path, self.spec.reference)?;
        Ok(())
    }

    async fn reference_detects_bug(&self) -> PilotResult<bool> {
        self.checkout.reset()?;
        self.write_reference()?;
        Ok(self.verdict(&[REFERENCE]).await?.0 == "pass")
    }

    /// Runs the test targets at the pinned revision and then without the fix.
    /// Leaves the fix reverted. Only a failure that libtest reports counts:
    /// a test process that exits without one, for example because it was
    /// killed, is `test_run_failed`.
    /// Also returns the test counts of each run that reached libtest.
    async fn verdict(&self, targets: &[&str]) -> PilotResult<(&'static str, TestScore)> {
        let build = ["--offline", "--no-run"];
        let run = ["--offline", "--no-fail-fast"];
        let cargo_args = self.spec.cargo_args;
        let test = |args| self.checkout.test(cargo_args, targets, args, self.limit);
        let built = |outcome| match outcome {
            CargoOutcome::TimedOut => Some("timed_out"),
            CargoOutcome::BuildFailed => Some("grader_compile_failed"),
            CargoOutcome::Ran(_) => None,
        };
        let mut score = TestScore::default();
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
        let apply = [OsStr::new("apply"), self.bug.as_os_str()];
        super::git(&self.checkout.env, self.checkout.path(), &apply)?;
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
        let regular = match fs::symlink_metadata(cwd.join(path)) {
            Ok(metadata) => metadata.is_file(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
            Err(error) => return Err(error.into()),
        };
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
            && fs::symlink_metadata(cwd.join(&path)).is_ok_and(|metadata| metadata.is_file());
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

async fn passes(mut command: std::process::Command) -> PilotResult<bool> {
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = tokio::process::Command::from(command)
        .kill_on_drop(true)
        .spawn()?;
    Ok(
        match tokio::time::timeout(Duration::from_secs(60), child.wait()).await {
            Ok(status) => status?.success(),
            Err(_) => {
                let _ = child.kill().await;
                false
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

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
            grade_answer(cwd, &env, &revision, answer, EXPECTED)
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
            passes_before: 2,
            passes_after: 3,
        }));
        let grader = CargoGrader::prepare(tests, Path::new("cargo"), root, &revision)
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
                grader.grade(first.path(), &env, &revision).await.unwrap().0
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
                    .grade(second.path(), &env, &revision)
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
        let (outcome, score) = grader.grade(wrong.path(), &env, &revision).await.unwrap();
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
            .grade(regressed.path(), &env, &revision)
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
                    .grade(overwrite.path(), &env, &revision)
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
                    .grade(outside.path(), &env, &revision)
                    .await
                    .unwrap()
                    .0
            },
            "patch_out_of_scope"
        );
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
            let (tracked, untracked) = changes(cwd, &env, &revision).unwrap();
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
        let (tracked, untracked) = changes(cwd, &env, &revision).unwrap();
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
        let mut grader = TestGrader::prepare(spec, Path::new("cargo"), root, &revision)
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
            grader.grade(cwd, &env, &revision).await.unwrap()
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
        assert_eq!(grader.verdict(&[REFERENCE]).await.unwrap().0, "timed_out");
        grader.limit = GRADE_LIMIT;
        assert!(grader.reference_detects_bug().await.unwrap());

        // The grader refuses a bug that its reference test does not catch.
        let spec: &'static TestWriting = Box::leak(Box::new(TestWriting {
            reference: misses,
            ..*spec
        }));
        let refused = TestGrader::prepare(spec, Path::new("cargo"), root, &revision).await;
        assert!(refused.is_err());
    }
}
