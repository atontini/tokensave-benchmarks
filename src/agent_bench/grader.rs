use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tempfile::TempDir;

use super::{git_args, isolated, IsolatedEnv, PilotResult};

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

/// Counts that compare the submitted and expected sets without storing the
/// answer. The last two are missing from records written before they existed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct AnswerScore {
    expected: usize,
    correct: usize,
    /// Well-formed entries outside the expected set.
    unexpected: usize,
    /// Entries that do not name a file in the checkout and a function.
    #[serde(default)]
    malformed: Option<usize>,
    /// Expected function names submitted with any path or none.
    #[serde(default)]
    names_found: Option<usize>,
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
    let outcome = match score {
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
    let correct = expected
        .iter()
        .filter(|entry| submitted.contains(**entry))
        .count();
    let names_found = expected
        .iter()
        .filter_map(|entry| entry.rsplit_once("::"))
        .filter(|(_, name)| {
            entries.iter().filter_map(Value::as_str).any(|entry| {
                entry
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| word == *name)
            })
        })
        .count();
    Some(AnswerScore {
        expected: expected.len(),
        correct,
        unexpected: submitted.len() - correct,
        malformed: Some(malformed.len()),
        names_found: Some(names_found),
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
    fn older_scores_load_without_format_counts() {
        let old: AnswerScore =
            serde_json::from_str(r#"{"expected":8,"correct":0,"unexpected":8}"#).unwrap();
        assert_eq!((old.malformed, old.names_found), (None, None));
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
}
