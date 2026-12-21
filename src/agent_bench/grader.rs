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

use super::task::CargoTests;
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
const HELD_OUT: &str = "tokensave_agent_held_out";

/// A checkout and build directory that grade patches with Cargo. Dependencies
/// are built once. The agent never sees this checkout.
pub(super) struct CargoGrader {
    tests: &'static CargoTests,
    cargo: PathBuf,
    env: IsolatedEnv,
    repo: TempDir,
    target: TempDir,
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
        let held_out = grader.held_out_path();
        let path = grader.repo.path().join(&held_out);
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(path, tests.held_out)?;
        // Commit the held-out tests so that each reset restores them, even
        // when an editable directory contains them.
        git_args(
            &grader.env,
            grader.repo.path(),
            &["add", "-f", "--", &held_out],
        )?;
        git_args(
            &grader.env,
            grader.repo.path(),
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
        let build = grader.cargo_test(&["--no-run"], Duration::from_secs(3600));
        if build.await?.is_none() {
            return Err("grader could not build the unpatched revision".into());
        }
        let passed = grader
            .cargo_test(&["--offline", "--no-fail-fast"], Duration::from_secs(600))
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

    pub(super) async fn grade(
        &self,
        cwd: &Path,
        env: &IsolatedEnv,
        revision: &str,
    ) -> PilotResult<&'static str> {
        let (tracked, untracked) = changes(cwd, env, revision)?;
        let editable = self.tests.editable;
        let held_out = self.held_out_path();
        let paths = match patched_sources(cwd, &tracked, &untracked, editable, &held_out)? {
            Ok(paths) => paths,
            Err(outcome) => return Ok(outcome),
        };
        let outcome = self.check(cwd, &paths).await?;
        // A full disk or a broken toolchain must not count against the agent.
        if outcome != "pass" && !self.unpatched_still_passes().await? {
            return Ok(super::HARNESS_ERROR);
        }
        Ok(outcome)
    }

    async fn check(&self, cwd: &Path, paths: &[String]) -> PilotResult<&'static str> {
        self.reset()?;
        for path in paths {
            let target = self.repo.path().join(path);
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
            return Ok("grader_compile_failed");
        }
        let passed = self
            .cargo_test(&["--offline", "--no-fail-fast"], GRADE_LIMIT)
            .await?;
        Ok(if passed == Some(self.tests.passes_after) {
            "pass"
        } else {
            "check_failed"
        })
    }

    async fn unpatched_still_passes(&self) -> PilotResult<bool> {
        self.reset()?;
        self.force_rebuild()?;
        let passed = self
            .cargo_test(&["--offline", "--no-fail-fast"], GRADE_LIMIT)
            .await?;
        Ok(passed == Some(self.tests.passes_before))
    }

    /// The held-out test file, relative to the repository root.
    fn held_out_path(&self) -> String {
        let file = format!("tests/{HELD_OUT}.rs");
        match self.tests.crate_dir.trim_end_matches('/') {
            "" => file,
            directory => format!("{directory}/{file}"),
        }
    }

    /// Restores the baseline commit, which holds the held-out tests, and
    /// removes files that the previous trial added. Unlike a checkout of each
    /// editable directory, this works when a directory has no tracked files.
    fn reset(&self) -> PilotResult<()> {
        let repo = self.repo.path();
        git_args(&self.env, repo, &["reset", "-q", "--hard", "HEAD"])?;
        git_args(&self.env, repo, &["clean", "-fdq"])?;
        Ok(())
    }

    /// Cargo compares timestamps. Touch each editable crate root so that no
    /// trial is graded with an earlier build.
    fn force_rebuild(&self) -> PilotResult<()> {
        for directory in self.tests.editable {
            for root in ["lib.rs", "main.rs"] {
                let root = self.repo.path().join(directory).join(root);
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

    /// Returns the number of passing tests, or `None` if Cargo timed out or
    /// `--no-run` failed.
    async fn cargo_test(&self, args: &[&str], limit: Duration) -> PilotResult<Option<u64>> {
        let mut command = isolated(&self.cargo, &self.env, self.repo.path());
        command
            .args(["test", "--locked"])
            .args(self.tests.cargo_args)
            .args(["--test", HELD_OUT])
            .args(
                self.tests
                    .regression
                    .iter()
                    .flat_map(|test| ["--test", test]),
            )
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
            return Ok(None);
        };
        let output = output?;
        if args.contains(&"--no-run") && !output.status.success() {
            return Ok(None);
        }
        Ok(Some(passing_tests(&String::from_utf8_lossy(
            &output.stdout,
        ))))
    }
}

/// Sums the `N passed` counts of the test binaries.
fn passing_tests(output: &str) -> u64 {
    output
        .lines()
        .filter(|line| line.starts_with("test result: "))
        .filter_map(|line| line.split_once(" passed")?.0.rsplit(' ').next())
        .filter_map(|count| count.parse::<u64>().ok())
        .sum()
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
        assert_eq!(passing_tests(output), 11);
        assert_eq!(passing_tests("error: could not compile"), 0);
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
        git_args(&env, root, &["init", "-q"]).unwrap();
        let generate = isolated("cargo", &env, root)
            .args(["generate-lockfile", "--offline"])
            .status()
            .unwrap();
        assert!(generate.success());
        let revision = super::super::snapshot(&env, root).unwrap();
        // `core/tests/` has no tracked files and will hold the held-out tests.
        let tests: &'static CargoTests = Box::leak(Box::new(CargoTests {
            held_out: "#[test]\nfn zero() { assert_eq!(core::double(0), 0); }\n\
                #[test]\nfn two() { assert_eq!(core::double(2), 4); }\n",
            crate_dir: "core",
            editable: &["core/src/", "core/tests/"],
            cargo_args: &["-p", "core"],
            regression: &[],
            passes_before: 1,
            passes_after: 2,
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
                grader.grade(first.path(), &env, &revision).await.unwrap()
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
                grader.grade(second.path(), &env, &revision).await.unwrap()
            },
            "pass"
        );

        let wrong = trial();
        let wrong_fix = lib("x + 1");
        let wrong_fix = [("core/src/lib.rs", wrong_fix.as_str())];
        assert_eq!(
            {
                patch(&wrong, &wrong_fix);
                grader.grade(wrong.path(), &env, &revision).await.unwrap()
            },
            "check_failed"
        );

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
            },
            "patch_out_of_scope"
        );
        let outside = trial();
        let other = [("app/src/lib.rs", "pub fn unused() { let _ = 1; }\n")];
        assert_eq!(
            {
                patch(&outside, &other);
                grader.grade(outside.path(), &env, &revision).await.unwrap()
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
}
