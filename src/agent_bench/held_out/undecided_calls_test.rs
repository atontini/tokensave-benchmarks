//! Held-out tests for the `undecided-calls` task, adapted from the integration
//! tests of the upstream fix, `tokensave-core` 662e133.

use std::fs;
use std::path::Path;

use tokensave_core::tokensave::TokenSave;
use tokensave_core::types::AmbiguousCall;
use tokensave_core::verify::verify;

const CALLER: &str = "export function caller(x: any) { return x.area(); }\n";
const KEEP: &str = "keep.ts";
const CHANGE: &str = "change.ts";

/// Two candidates for `area` and two files that call it.
async fn project(root: &Path) -> TokenSave {
    for (path, class) in [("a.ts", "A"), ("b.ts", "B")] {
        let source = format!("export class {class} {{ area() {{ return 1; }} }}\n");
        fs::write(root.join(path), source).unwrap();
    }
    fs::write(root.join(KEEP), CALLER).unwrap();
    fs::write(root.join(CHANGE), CALLER.replace("caller", "other")).unwrap();
    let index = TokenSave::init(root).await.unwrap();
    index.index_all().await.unwrap();
    assert!(recorded(&index, KEEP).await);
    assert!(recorded(&index, CHANGE).await);
    index
}

async fn calls(index: &TokenSave, path: &str) -> Vec<AmbiguousCall> {
    index
        .db()
        .get_ambiguous_calls(Some(path), 100)
        .await
        .unwrap()
}

async fn recorded(index: &TokenSave, path: &str) -> bool {
    !calls(index, path).await.is_empty()
}

async fn assert_consistent(root: &Path) {
    let report = verify(root, true, false).await;
    assert_eq!(report.exit_code(), 0, "{:?}", report.diagnostics);
}

#[tokio::test]
async fn sync_drops_records_of_a_deleted_file() {
    let dir = tempfile::tempdir().unwrap();
    let index = project(dir.path()).await;
    fs::remove_file(dir.path().join(CHANGE)).unwrap();
    index.sync().await.unwrap();
    assert!(!recorded(&index, CHANGE).await);
    assert!(recorded(&index, KEEP).await);
    assert_consistent(dir.path()).await;
}

#[tokio::test]
async fn sync_moves_records_of_a_renamed_file() {
    let dir = tempfile::tempdir().unwrap();
    let index = project(dir.path()).await;
    fs::rename(dir.path().join(CHANGE), dir.path().join("renamed.ts")).unwrap();
    index.sync().await.unwrap();
    assert!(!recorded(&index, CHANGE).await);
    assert!(recorded(&index, "renamed.ts").await);
    assert!(recorded(&index, KEEP).await);
    assert_consistent(dir.path()).await;
}

#[tokio::test]
async fn sync_drops_records_of_a_removed_caller() {
    let dir = tempfile::tempdir().unwrap();
    let index = project(dir.path()).await;
    fs::write(
        dir.path().join(CHANGE),
        "export const noCaller = 123456789;\n",
    )
    .unwrap();
    index.sync().await.unwrap();
    assert!(!recorded(&index, CHANGE).await);
    assert!(recorded(&index, KEEP).await);
    assert_consistent(dir.path()).await;
}

#[tokio::test]
async fn sync_replaces_records_when_the_caller_changes_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let index = project(dir.path()).await;
    let previous = calls(&index, CHANGE).await;
    fs::write(
        dir.path().join(CHANGE),
        CALLER.replace("caller", "replacement"),
    )
    .unwrap();
    index.sync().await.unwrap();

    let replacement = calls(&index, CHANGE).await;
    assert_eq!(replacement.len(), previous.len());
    assert!(replacement.iter().all(|new| previous
        .iter()
        .all(|old| new.from_node_id != old.from_node_id)));
    assert!(recorded(&index, KEEP).await);
    assert_consistent(dir.path()).await;
}

#[tokio::test]
async fn full_index_drops_records_of_a_deleted_file() {
    let dir = tempfile::tempdir().unwrap();
    let index = project(dir.path()).await;
    fs::remove_file(dir.path().join(CHANGE)).unwrap();
    index.index_all().await.unwrap();
    assert!(!recorded(&index, CHANGE).await);
    assert!(recorded(&index, KEEP).await);
    assert_consistent(dir.path()).await;
}

#[tokio::test]
async fn full_index_keeps_records_of_existing_callers() {
    let dir = tempfile::tempdir().unwrap();
    let index = project(dir.path()).await;
    index.index_all().await.unwrap();
    assert!(recorded(&index, KEEP).await);
    assert!(recorded(&index, CHANGE).await);
    assert_consistent(dir.path()).await;
}
