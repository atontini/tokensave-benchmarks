//! Held-out tests for the `worktree-config` task, adapted from the unit test of
//! the upstream fix, `tokensave-core` b831f43.

use std::path::{Path, PathBuf};
use std::process::Command;

use tokensave_core::config::{save_config, TokenSaveConfig};
use tokensave_core::tokensave::{EnsureOutcome, TokenSave};

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "core.hooksPath=", "-c", "commit.gpgsign=false"])
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

/// An indexed main checkout with its own settings, and a linked worktree that
/// has no index yet.
async fn checkouts(tmp: &Path) -> (PathBuf, PathBuf) {
    let main = tmp.join("main");
    std::fs::create_dir_all(main.join("src")).unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    std::fs::write(main.join(".gitignore"), ".tokensave/\n").unwrap();
    std::fs::write(main.join("src/lib.rs"), "pub fn base() {}\n").unwrap();
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "base"]);
    let wt = tmp.join("wt");
    git(
        &main,
        &["worktree", "add", "-q", "-b", "wt", wt.to_str().unwrap()],
    );
    std::fs::write(wt.join("src/wt.rs"), "pub fn wt_only() {}\n").unwrap();
    std::fs::write(wt.join("src/skip.rs"), "pub fn skipped() {}\n").unwrap();
    let config = TokenSaveConfig {
        exclude: vec!["src/skip.rs".into()],
        ..Default::default()
    };
    save_config(&main, &config).unwrap();
    let _ = TokenSave::ensure_initialized(&main).await.unwrap();
    (main, wt)
}

async fn indexed(ts: &TokenSave) -> Vec<String> {
    let mut paths: Vec<String> = ts
        .get_all_files()
        .await
        .unwrap()
        .into_iter()
        .map(|file| file.path)
        .filter(|path| path.starts_with("src/"))
        .collect();
    paths.sort();
    paths
}

#[tokio::test]
async fn first_index_keeps_the_worktree_configuration() {
    let tmp = tempfile::tempdir().unwrap();
    let (_main, wt) = checkouts(tmp.path()).await;
    let own = TokenSaveConfig {
        auto_track: false,
        exclude: vec!["src/wt.rs".into()],
        ..Default::default()
    };
    save_config(&wt, &own).unwrap();

    let (index, outcome) = TokenSave::ensure_initialized(&wt).await.unwrap();
    assert!(
        matches!(outcome, EnsureOutcome::Seeded { .. }),
        "{outcome:?}"
    );
    assert!(!index.get_config().auto_track);
    assert_eq!(index.get_config().exclude, own.exclude);
    assert_eq!(indexed(&index).await, ["src/lib.rs", "src/skip.rs"]);
}

#[tokio::test]
async fn first_index_without_configuration_uses_the_main_checkout_settings() {
    let tmp = tempfile::tempdir().unwrap();
    let (_main, wt) = checkouts(tmp.path()).await;
    let (index, outcome) = TokenSave::ensure_initialized(&wt).await.unwrap();
    assert!(
        matches!(outcome, EnsureOutcome::Seeded { .. }),
        "{outcome:?}"
    );
    assert_eq!(index.get_config().exclude, ["src/skip.rs"]);
    assert_eq!(indexed(&index).await, ["src/lib.rs", "src/wt.rs"]);
}
