//! Expected call-edge probe for a pinned upstream sample.
//!
//! The probe verifies the pinned commit, exports the sample subdirectory into
//! a fresh isolated scratch project, indexes it with this full-tier build, and
//! asks the MCP handlers for callers and callees. Every expected edge must
//! appear in both directions with the qualified endpoints (file and name).
//! A missing edge, a tool error or an unexpected response shape fails the run.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokensave_core::cpu::CpuUsage;
use tokensave_core::tokensave::TokenSave;
use tokensave_mcp::mcp::handle_tool_call;

use crate::isolation::IsolatedEnv;
use crate::manifest::{BuildInfo, HardwareInfo};

/// A pinned upstream sample and the call edges its index must contain.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EdgeSpec {
    pub repository: String,
    /// Full 40-character commit SHA.
    pub revision: String,
    /// Directory inside the repository used as the project root.
    pub subdir: String,
    #[serde(rename = "edge")]
    pub edges: Vec<ExpectedEdge>,
}

/// One expected `calls` edge. Endpoints are `path/from/project/root::name`.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct ExpectedEdge {
    pub caller: String,
    pub callee: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EdgeCheck {
    pub caller: String,
    pub callee: String,
    /// `tokensave_callers` on the callee listed the caller.
    pub found_by_callers: bool,
    /// `tokensave_callees` on the caller listed the callee.
    pub found_by_callees: bool,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EdgeProbeResult {
    pub schema: &'static str,
    pub repository: String,
    pub revision: String,
    pub subdir: String,
    pub exported_files: usize,
    pub indexed_nodes: usize,
    pub build: BuildInfo,
    pub hardware: HardwareInfo,
    pub edges: Vec<EdgeCheck>,
    pub passed: bool,
}

pub fn load_spec(path: &Path) -> Result<EdgeSpec, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let spec: EdgeSpec =
        toml::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))?;
    validate_spec(&spec)?;
    Ok(spec)
}

fn validate_spec(spec: &EdgeSpec) -> Result<(), String> {
    if spec.revision.len() != 40 || !spec.revision.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "revision must be a full 40-character commit SHA, got {:?}",
            spec.revision
        ));
    }
    if spec.edges.is_empty() {
        return Err("spec lists no [[edge]]".into());
    }
    for edge in &spec.edges {
        split_endpoint(&edge.caller)?;
        split_endpoint(&edge.callee)?;
    }
    Ok(())
}

/// Splits `path/file.ext::name` into its file and bare name.
fn split_endpoint(endpoint: &str) -> Result<(&str, &str), String> {
    match endpoint.rsplit_once("::") {
        Some((file, name)) if !file.is_empty() && !name.is_empty() => Ok((file, name)),
        _ => Err(format!("endpoint {endpoint:?} is not path::name")),
    }
}

/// Runs the probe. `source` is an existing clone to export from; without it
/// the repository is cloned into the isolated scratch directory.
pub async fn run_edge_probe(
    spec: &EdgeSpec,
    source: Option<&Path>,
) -> Result<EdgeProbeResult, String> {
    // Library callers can build an `EdgeSpec` without `load_spec`.
    validate_spec(spec)?;
    let build = BuildInfo::current();
    if build.feature_tier != "full" {
        return Err(format!(
            "the edge probe needs a full-tier build, this one is {:?}",
            build.feature_tier
        ));
    }
    let iso = IsolatedEnv::new("balanced").map_err(|e| format!("isolated env: {e}"))?;
    iso.apply_to_current_process();

    let clone = match source {
        Some(path) => path.to_path_buf(),
        None => clone_repository(&iso, &spec.repository, &spec.revision)?,
    };
    verify_revision(&iso, &clone, &spec.revision)?;

    let project = iso.root().join("project");
    std::fs::create_dir_all(&project).map_err(|e| format!("create project dir: {e}"))?;
    let exported_files = export_subdir(&iso, &clone, &spec.revision, &spec.subdir, &project)?;
    if exported_files == 0 {
        return Err(format!(
            "{}:{} exported no files",
            spec.revision, spec.subdir
        ));
    }

    let cg = TokenSave::init_with_cpu_usage(&project, Some(CpuUsage::Balanced))
        .await
        .map_err(|e| format!("init: {e}"))?;
    cg.index_all()
        .await
        .map_err(|e| format!("index_all: {e}"))?;
    let indexed_nodes = cg.get_all_nodes().await.map(|n| n.len()).unwrap_or(0);

    let mut edges = Vec::new();
    for edge in &spec.edges {
        edges.push(check_edge(&cg, edge).await);
    }
    let passed = !edges.is_empty() && edges.iter().all(EdgeCheck::passed);
    Ok(EdgeProbeResult {
        schema: "tokensave-edge-probe/1",
        repository: spec.repository.clone(),
        revision: spec.revision.clone(),
        subdir: spec.subdir.clone(),
        exported_files,
        indexed_nodes,
        build,
        hardware: HardwareInfo::collect(),
        edges,
        passed,
    })
}

impl EdgeCheck {
    pub fn passed(&self) -> bool {
        self.found_by_callers && self.found_by_callees && self.errors.is_empty()
    }
}

fn git(iso: &IsolatedEnv, dir: Option<&Path>) -> Command {
    let mut cmd = Command::new("git");
    iso.configure_command(&mut cmd);
    if let Some(dir) = dir {
        cmd.arg("-C").arg(dir);
    }
    cmd
}

fn run(cmd: &mut Command, what: &str) -> Result<Vec<u8>, String> {
    let out = cmd.output().map_err(|e| format!("spawn {what}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{what} failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}

fn clone_repository(iso: &IsolatedEnv, url: &str, revision: &str) -> Result<PathBuf, String> {
    let dir = iso.root().join("source");
    run(git(iso, None).args(["init", "-q"]).arg(&dir), "git init")?;
    run(
        git(iso, Some(&dir)).args(["fetch", "-q", "--depth", "1", url, revision]),
        "git fetch of the pinned revision",
    )?;
    Ok(dir)
}

fn verify_revision(iso: &IsolatedEnv, clone: &Path, revision: &str) -> Result<(), String> {
    let spec = format!("{revision}^{{commit}}");
    let out = run(
        git(iso, Some(clone)).args(["rev-parse", "--verify", "--quiet", &spec]),
        "git rev-parse of the pinned revision",
    )?;
    let resolved = String::from_utf8_lossy(&out).trim().to_string();
    if resolved != revision {
        return Err(format!("pinned revision {revision} resolved to {resolved}"));
    }
    Ok(())
}

/// Exports `revision:subdir` into `dest` with `git archive` and returns the
/// number of files written.
fn export_subdir(
    iso: &IsolatedEnv,
    clone: &Path,
    revision: &str,
    subdir: &str,
    dest: &Path,
) -> Result<usize, String> {
    let tree = format!("{revision}:{subdir}");
    let archive = run(
        git(iso, Some(clone)).args(["archive", "--format=tar", &tree]),
        "git archive",
    )?;
    let mut tar = Command::new("tar")
        .arg("-xf")
        .arg("-")
        .arg("-C")
        .arg(dest)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn tar: {e}"))?;
    tar.stdin
        .take()
        .ok_or("tar stdin unavailable")?
        .write_all(&archive)
        .map_err(|e| format!("write archive to tar: {e}"))?;
    let out = tar.wait_with_output().map_err(|e| format!("tar: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "tar failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    count_files(dest).map_err(|e| format!("count exported files: {e}"))
}

fn count_files(dir: &Path) -> std::io::Result<usize> {
    let mut count = 0;
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            count += count_files(&entry.path())?;
        } else if ty.is_file() {
            count += 1;
        }
    }
    Ok(count)
}

async fn check_edge(cg: &TokenSave, edge: &ExpectedEdge) -> EdgeCheck {
    let mut check = EdgeCheck {
        caller: edge.caller.clone(),
        callee: edge.callee.clone(),
        found_by_callers: false,
        found_by_callees: false,
        errors: Vec::new(),
    };
    let directions = [
        ("tokensave_callers", &edge.callee, &edge.caller, "callers"),
        ("tokensave_callees", &edge.caller, &edge.callee, "callees"),
    ];
    for (tool, subject, expected, key) in directions {
        // Direct edges only: no trait-dispatch expansion.
        let args = json!({ "symbol": subject, "max_depth": 1, "resolve_dispatch": false });
        let found = match handle_tool_call(cg, tool, args, None, None).await {
            Ok(result) => tool_payload(&result.value)
                .and_then(|payload| lists_neighbor(&payload, subject, key, expected)),
            Err(e) => Err(format!("{tool} failed: {e}")),
        };
        match found {
            Ok(found) => {
                if !found {
                    check
                        .errors
                        .push(format!("{tool} on {subject} did not list {expected}"));
                }
                if key == "callers" {
                    check.found_by_callers = found;
                } else {
                    check.found_by_callees = found;
                }
            }
            Err(e) => check.errors.push(format!("{tool} on {subject}: {e}")),
        }
    }
    check
}

/// Extracts the JSON document a tool returned as text content.
fn tool_payload(value: &Value) -> Result<Value, String> {
    if value.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err("tool returned isError=true".into());
    }
    let text = value
        .get("content")
        .and_then(Value::as_array)
        .and_then(|blocks| {
            blocks
                .iter()
                .find_map(|b| b.get("text").and_then(Value::as_str))
        })
        .ok_or("tool result has no text content")?;
    serde_json::from_str(text).map_err(|e| format!("tool text is not JSON: {e}"))
}

/// True when the match for `subject` lists `expected` under `key` as a
/// direct graph edge, both compared by file and bare name. Rows that only
/// report an unresolved or ambiguous source reference (`reference_only`),
/// rows reached through trait dispatch, rows of another edge kind and rows
/// deeper than one hop do not count.
fn lists_neighbor(
    payload: &Value,
    subject: &str,
    key: &str,
    expected: &str,
) -> Result<bool, String> {
    let (subject_file, subject_name) = split_endpoint(subject)?;
    let (expected_file, expected_name) = split_endpoint(expected)?;
    let matches = payload
        .get("matches")
        .and_then(Value::as_array)
        .ok_or("response has no matches array")?;
    let subject_match = matches
        .iter()
        .find(|m| is_endpoint(m, subject_file, subject_name, "qualified_name"));
    let Some(subject_match) = subject_match else {
        return Err(format!("no match for {subject}"));
    };
    let neighbors = subject_match
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("match for {subject} has no {key} array"))?;
    Ok(neighbors
        .iter()
        .any(|n| is_direct_call(n) && is_endpoint(n, expected_file, expected_name, "name")))
}

fn is_direct_call(row: &Value) -> bool {
    let flag = |key: &str| row.get(key).and_then(Value::as_bool) == Some(true);
    row.get("edge_kind").and_then(Value::as_str) == Some("calls")
        && !flag("reference_only")
        && !flag("dispatch_via_trait")
        && row.get("depth").and_then(Value::as_u64).unwrap_or(1) == 1
}

fn is_endpoint(node: &Value, file: &str, name: &str, name_key: &str) -> bool {
    let node_file = node.get("file").and_then(Value::as_str);
    let node_name = node
        .get(name_key)
        .or_else(|| node.get("name"))
        .and_then(Value::as_str);
    node_file == Some(file) && node_name == Some(name)
}

pub fn render_markdown(result: &EdgeProbeResult) -> String {
    let mut md = format!(
        "# Edge probe: {} at {}:{}\n\n{} files exported, {} nodes indexed, `{}` tier.\n\n\
         | Caller | Callee | Callers lists caller | Callees lists callee |\n|---|---|---|---|\n",
        result.repository,
        result.revision,
        result.subdir,
        result.exported_files,
        result.indexed_nodes,
        result.build.feature_tier,
    );
    let mark = |b: bool| if b { "yes" } else { "**no**" };
    for e in &result.edges {
        md.push_str(&format!(
            "| `{}` | `{}` | {} | {} |\n",
            e.caller,
            e.callee,
            mark(e.found_by_callers),
            mark(e.found_by_callees)
        ));
    }
    for e in result.edges.iter().flat_map(|e| &e.errors) {
        md.push_str(&format!("\n- {e}"));
    }
    md.push_str(&format!(
        "\n\n**{}**\n",
        if result.passed { "Passed" } else { "Failed" }
    ));
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(doc: Value) -> Value {
        json!({ "content": [{ "type": "text", "text": doc.to_string() }] })
    }

    fn callers_of_evaluate(caller_file: &str) -> Value {
        json!({
            "symbol": "exprc/src/evaluate.rt::evaluate",
            "matches": [{
                "qualified_name": "evaluate",
                "file": "exprc/src/evaluate.rt",
                "callers": [{ "name": "compile", "file": caller_file, "edge_kind": "calls",
                    "depth": 1, "dispatch_via_trait": false }]
            }]
        })
    }

    #[test]
    fn finds_a_listed_caller_by_file_and_name() {
        let payload = tool_payload(&text(callers_of_evaluate("exprc/src/lib.rt"))).unwrap();
        assert_eq!(
            lists_neighbor(
                &payload,
                "exprc/src/evaluate.rt::evaluate",
                "callers",
                "exprc/src/lib.rt::compile"
            ),
            Ok(true)
        );
    }

    #[test]
    fn a_same_named_caller_in_another_file_is_not_the_edge() {
        let payload = callers_of_evaluate("other/src/lib.rt");
        assert_eq!(
            lists_neighbor(
                &payload,
                "exprc/src/evaluate.rt::evaluate",
                "callers",
                "exprc/src/lib.rt::compile"
            ),
            Ok(false)
        );
    }

    #[test]
    fn empty_or_unrelated_results_fail() {
        let empty = json!({ "symbol": "x", "matches": [] });
        assert!(lists_neighbor(&empty, "a.rt::f", "callers", "b.rt::g").is_err());
        let unrelated = json!({ "matches": [{ "qualified_name": "f", "file": "a.rt",
            "callees": [{ "name": "h", "file": "b.rt", "edge_kind": "calls" }] }] });
        assert_eq!(
            lists_neighbor(&unrelated, "a.rt::f", "callees", "b.rt::g"),
            Ok(false)
        );
        assert!(
            tool_payload(&json!({ "content": [{ "type": "text", "text": "No callers" }] }))
                .is_err()
        );
        assert!(tool_payload(&json!({ "isError": true, "content": [] })).is_err());
    }

    fn callers_with_row(row: Value) -> Value {
        json!({ "matches": [{ "qualified_name": "evaluate", "file": "exprc/src/evaluate.rt",
            "callers": [row] }] })
    }

    fn lists_compile(payload: &Value) -> Result<bool, String> {
        lists_neighbor(
            payload,
            "exprc/src/evaluate.rt::evaluate",
            "callers",
            "exprc/src/lib.rt::compile",
        )
    }

    #[test]
    fn a_reference_only_row_is_not_an_edge() {
        // MCP 0.2.6 emits unresolved or ambiguous references with
        // `edge_kind: "calls"` and `reference_only: true`.
        let row = json!({ "name": "compile", "file": "exprc/src/lib.rt", "edge_kind": "calls",
            "dispatch_via_trait": false, "reference_only": true });
        assert_eq!(lists_compile(&callers_with_row(row)), Ok(false));
    }

    #[test]
    fn dispatch_other_kinds_and_deeper_rows_are_not_direct_edges() {
        let base = json!({ "name": "compile", "file": "exprc/src/lib.rt", "edge_kind": "calls",
            "depth": 1, "dispatch_via_trait": false });
        assert_eq!(lists_compile(&callers_with_row(base.clone())), Ok(true));
        for (key, value) in [
            ("dispatch_via_trait", json!(true)),
            ("edge_kind", json!("uses")),
            ("depth", json!(2)),
        ] {
            let mut row = base.clone();
            row[key] = value;
            assert_eq!(lists_compile(&callers_with_row(row)), Ok(false), "{key}");
        }
        let mut no_kind = base;
        no_kind.as_object_mut().unwrap().remove("edge_kind");
        assert_eq!(lists_compile(&callers_with_row(no_kind)), Ok(false));
    }

    #[test]
    fn an_edge_passes_only_in_both_directions() {
        let mut check = EdgeCheck {
            caller: "a.rt::f".into(),
            callee: "b.rt::g".into(),
            found_by_callers: true,
            found_by_callees: false,
            errors: vec![],
        };
        assert!(!check.passed());
        check.found_by_callees = true;
        assert!(check.passed());
    }

    #[test]
    fn the_runner_rejects_a_spec_without_edges_before_any_work() {
        let spec = EdgeSpec {
            repository: "https://example.invalid/none.git".into(),
            revision: "3237c1496bb7566637d2bacf51c67d8c984d4e56".into(),
            subdir: "s".into(),
            edges: vec![],
        };
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let err = rt.block_on(run_edge_probe(&spec, None)).unwrap_err();
        assert!(err.contains("no [[edge]]"), "{err}");
    }

    #[test]
    fn the_rattle_spec_is_pinned_and_valid() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("benchmarks/edges/rattle-examples.toml");
        let spec = load_spec(&path).unwrap();
        assert_eq!(spec.revision, "3237c1496bb7566637d2bacf51c67d8c984d4e56");
        assert_eq!(spec.subdir, "rattle/examples");
        assert!(spec.edges.contains(&ExpectedEdge {
            caller: "exprc/src/lib.rt::compile".into(),
            callee: "exprc/src/evaluate.rt::evaluate".into(),
        }));
    }

    #[test]
    fn specs_need_a_full_sha_and_qualified_endpoints() {
        let mut spec = EdgeSpec {
            repository: "r".into(),
            revision: "3237c14".into(),
            subdir: "s".into(),
            edges: vec![ExpectedEdge {
                caller: "a.rt::f".into(),
                callee: "b.rt::g".into(),
            }],
        };
        assert!(validate_spec(&spec).is_err());
        spec.revision = "3237c1496bb7566637d2bacf51c67d8c984d4e56".into();
        assert!(validate_spec(&spec).is_ok());
        spec.edges[0].callee = "g".into();
        assert!(validate_spec(&spec).is_err());
    }
}
