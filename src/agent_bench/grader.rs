use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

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

pub(super) async fn grade(
    cwd: &Path,
    env: &IsolatedEnv,
    revision: &str,
    rustc: &Path,
) -> PilotResult<&'static str> {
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
