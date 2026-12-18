//! MCP latency benchmark separating direct handler latency from full MCP
//! JSON-RPC round-trip latency.
//!
//! Methodological guarantees:
//! - Failed tool calls (JSON-RPC errors or `isError: true`) are NEVER counted
//!   as timing samples; they increment `errors` and fail validation.
//! - Direct handler (`handle_tool_call`), in-process MCP JSON-RPC round-trip
//!   (`McpServer` + `ChannelTransport`), and external stdio subprocess MCP
//!   round-trip are measured and reported separately so protocol overhead is
//!   explicit and never conflated.

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokensave_core::cpu::CpuUsage;
use tokensave_core::tokensave::TokenSave;
use tokensave_mcp::mcp::transport::ChannelTransport;
use tokensave_mcp::mcp::{handle_tool_call, McpServer};

use crate::isolation::IsolatedEnv;
use crate::manifest::{
    build_manifest, detect_external_execution, git_stdout, native_execution, query_db_info,
    DatasetRevision, RunManifest,
};
use crate::retrieval::copy_project_clean;
use crate::stats::{Recorder, Summary};
use crate::stdio_mcp::{response_error, StdioMcp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolWorkloadResult {
    pub tool: String,
    pub path: String,
    pub summary: Summary,
    pub first_errors: Vec<String>,
    pub individual_us: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpBenchResult {
    pub manifest: RunManifest,
    pub project_name: String,
    pub direct_handler: Vec<ToolWorkloadResult>,
    pub mcp_inprocess_roundtrip: Vec<ToolWorkloadResult>,
    pub mcp_stdio_roundtrip: Vec<ToolWorkloadResult>,
    pub protocol_overhead_us: Vec<ProtocolOverheadRow>,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolOverheadRow {
    pub tool: String,
    pub direct_p50_us: f64,
    pub roundtrip_p50_us: f64,
    pub overhead_p50_us: f64,
}

fn build_probe_calls(search_term: &str, node_id: Option<&str>) -> Vec<(&'static str, Value)> {
    let mut calls = vec![
        (
            "tokensave_search",
            json!({ "query": search_term, "limit": 10 }),
        ),
        (
            "tokensave_context",
            json!({ "task": "How is configuration loaded at startup?", "max_nodes": 10 }),
        ),
        ("tokensave_files", json!({})),
    ];
    if let Some(id) = node_id {
        calls.push(("tokensave_node", json!({ "id": id })));
        calls.push((
            "tokensave_callers",
            json!({ "node_id": id, "max_depth": 2 }),
        ));
    }
    calls
}

/// Runs direct handler + in-process MCP JSON-RPC round-trip (and optional
/// external stdio subprocess MCP round-trip) benchmarks on `project_dir`.
pub async fn run_mcp_benchmark(
    project_dir: &Path,
    project_name: &str,
    warmup: usize,
    iterations: usize,
    cpu_usage_str: &str,
    external_bin: Option<&Path>,
) -> std::result::Result<McpBenchResult, String> {
    let iso = IsolatedEnv::new(cpu_usage_str).map_err(|e| format!("isolated env: {e}"))?;
    iso.apply_to_current_process();

    let work_project = iso.root().join("project");
    let copied =
        copy_project_clean(project_dir, &work_project).map_err(|e| format!("copy project: {e}"))?;

    let cpu_usage = match cpu_usage_str {
        "low" => CpuUsage::Low,
        "performance" => CpuUsage::Performance,
        _ => CpuUsage::Balanced,
    };

    let cg = TokenSave::init_with_cpu_usage(&work_project, Some(cpu_usage))
        .await
        .map_err(|e| format!("init: {e}"))?;
    cg.index_all()
        .await
        .map_err(|e| format!("index_all: {e}"))?;

    let (sqlite_version, schema_version) = query_db_info(&cg).await;
    let mut nodes = cg.get_all_nodes().await.unwrap_or_default();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));
    let sample_node = nodes.first();
    let search_term = sample_node
        .map(|n| n.name.clone())
        .unwrap_or_else(|| "main".to_string());
    let sample_id = sample_node.map(|n| n.id.as_str());
    let probe_calls = build_probe_calls(&search_term, sample_id);

    // 1. Direct handler benchmark (no JSON-RPC framing / server dispatch).
    let mut direct_results = Vec::new();
    for (tool, args) in &probe_calls {
        let mut rec = Recorder::with_capacity(iterations);
        for i in 0..(warmup + iterations) {
            let started = Instant::now();
            let res = handle_tool_call(&cg, tool, args.clone(), None, None).await;
            let elapsed = started.elapsed();
            if i < warmup {
                continue;
            }
            match res {
                Ok(_) => rec.record(elapsed),
                Err(e) => rec.fail(format!("iter {i}: {e}")),
            }
        }
        direct_results.push(ToolWorkloadResult {
            tool: (*tool).to_string(),
            path: "direct_handler".to_string(),
            summary: rec.summary(),
            first_errors: rec.errors().iter().take(5).cloned().collect(),
            individual_us: rec.samples_us(),
        });
    }

    // 2. Full in-process MCP JSON-RPC round-trip via McpServer + ChannelTransport.
    drop(cg);
    let cg_server = TokenSave::open(&work_project)
        .await
        .map_err(|e| format!("reopen for mcp server: {e}"))?;
    let server: Arc<McpServer> =
        McpServer::new_with_global_db_path(cg_server, None, iso.global_db.clone()).await;
    server.set_timings_enabled(true);

    let (transport, to_server, mut from_server) = ChannelTransport::new();
    let server_handle = {
        let srv = Arc::clone(&server);
        tokio::spawn(async move {
            let _ = srv.run(transport).await;
        })
    };

    // MCP handshake
    let init_req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "tokensave-bench", "version": env!("CARGO_PKG_VERSION") }
        }
    });
    to_server
        .send(init_req.to_string())
        .map_err(|e| format!("send initialize: {e}"))?;
    let _ = from_server
        .recv()
        .await
        .ok_or_else(|| "MCP server closed before initialize response".to_string())?;
    let _ = to_server.send(
        json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized",
            "params": {}
        })
        .to_string(),
    );

    let mut next_id = 2u64;
    let mut roundtrip_results = Vec::new();
    for (tool, args) in &probe_calls {
        let mut rec = Recorder::with_capacity(iterations);
        for i in 0..(warmup + iterations) {
            let id = next_id;
            next_id += 1;
            let req = json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "tools/call",
                "params": { "name": tool, "arguments": args }
            })
            .to_string();
            let started = Instant::now();
            if let Err(e) = to_server.send(req) {
                if i >= warmup {
                    rec.fail(format!("iter {i}: send failed: {e}"));
                }
                continue;
            }
            let raw_resp = loop {
                match from_server.recv().await {
                    Some(line) => {
                        let parsed: Value = match serde_json::from_str(&line) {
                            Ok(v) => v,
                            Err(_) => continue,
                        };
                        if parsed.get("id").and_then(Value::as_u64) == Some(id) {
                            break Ok(parsed);
                        }
                    }
                    None => break Err("server closed transport unexpectedly".to_string()),
                }
            };
            let elapsed = started.elapsed();
            if i < warmup {
                continue;
            }
            match raw_resp {
                Ok(resp) => {
                    if let Some(err) = resp.get("error") {
                        rec.fail(format!("iter {i}: JSON-RPC error: {err}"));
                    } else if resp
                        .get("result")
                        .and_then(|r| r.get("isError"))
                        .and_then(Value::as_bool)
                        == Some(true)
                    {
                        rec.fail(format!("iter {i}: tool returned isError=true"));
                    } else {
                        rec.record(elapsed);
                    }
                }
                Err(e) => rec.fail(format!("iter {i}: {e}")),
            }
        }
        roundtrip_results.push(ToolWorkloadResult {
            tool: (*tool).to_string(),
            path: "mcp_inprocess_roundtrip".to_string(),
            summary: rec.summary(),
            first_errors: rec.errors().iter().take(5).cloned().collect(),
            individual_us: rec.samples_us(),
        });
    }

    drop(to_server);
    let _ = server_handle.await;
    server.shutdown().await;

    // 3. Optional external binary stdio MCP round-trip benchmark.
    // Index a dedicated clean copy with the external binary itself so beta
    // builds (`.tokensave/beta/`) and differing DB schemas work seamlessly.
    let mut stdio_results = Vec::new();
    if let Some(bin) = external_bin {
        let ext_project = iso.root().join("ext-project");
        copy_project_clean(project_dir, &ext_project)
            .map_err(|e| format!("copy project for external bin: {e}"))?;
        let mut init_cmd = Command::new(bin);
        iso.configure_command(&mut init_cmd);
        let init_out = init_cmd
            .args(["init", "--no-git-hook", "--cpu-usage", cpu_usage_str])
            .arg(&ext_project)
            .output()
            .map_err(|e| format!("spawn {} init: {e}", bin.display()))?;
        if !init_out.status.success() {
            return Err(format!(
                "external binary init failed ({}): {}",
                init_out.status,
                String::from_utf8_lossy(&init_out.stderr)
            ));
        }
        stdio_results =
            run_stdio_mcp_probe(bin, &ext_project, &iso, &probe_calls, warmup, iterations).await?;
    }

    let mut overhead = Vec::new();
    for (d, r) in direct_results.iter().zip(roundtrip_results.iter()) {
        overhead.push(ProtocolOverheadRow {
            tool: d.tool.clone(),
            direct_p50_us: d.summary.p50_us,
            roundtrip_p50_us: r.summary.p50_us,
            overhead_p50_us: r.summary.p50_us - d.summary.p50_us,
        });
    }

    let passed = direct_results
        .iter()
        .chain(roundtrip_results.iter())
        .chain(stdio_results.iter())
        .all(|w| w.summary.errors == 0 && w.summary.samples > 0);

    let execution = match external_bin {
        Some(bin) => detect_external_execution(bin),
        None => native_execution(),
    };
    let dataset = DatasetRevision {
        name: project_name.to_string(),
        source: project_dir.display().to_string(),
        git_ref: git_stdout(project_dir, &["rev-parse", "--abbrev-ref", "HEAD"]),
        commit: git_stdout(project_dir, &["rev-parse", "HEAD"]),
        tracked_files: Some(copied),
    };
    let disclosures = vec![
        "Direct handler latency calls tokensave_mcp::mcp::handle_tool_call directly without JSON-RPC serialization or McpServer dispatch.".to_string(),
        "In-process MCP round-trip drives tokensave_mcp::mcp::McpServer over ChannelTransport (includes JSON-RPC parse/dispatch/serialize, excludes OS pipe syscalls).".to_string(),
        "External stdio MCP round-trip (when --external-bin is passed) includes OS pipe I/O and process boundary.".to_string(),
        "Failed tool calls (JSON-RPC error or result.isError == true) are excluded from timing samples and fail the run.".to_string(),
    ];

    let manifest = build_manifest(
        "mcp",
        execution,
        sqlite_version,
        schema_version,
        cpu_usage_str,
        "warm",
        None,
        warmup,
        iterations,
        vec![dataset],
        disclosures,
    );

    Ok(McpBenchResult {
        manifest,
        project_name: project_name.to_string(),
        direct_handler: direct_results,
        mcp_inprocess_roundtrip: roundtrip_results,
        mcp_stdio_roundtrip: stdio_results,
        protocol_overhead_us: overhead,
        passed,
    })
}

async fn run_stdio_mcp_probe(
    binary: &Path,
    project: &Path,
    iso: &IsolatedEnv,
    probe_calls: &[(&str, Value)],
    warmup: usize,
    iterations: usize,
) -> Result<Vec<ToolWorkloadResult>, String> {
    let mut client = StdioMcp::start(binary, project, iso, Duration::from_secs(30)).await?;
    let mut results = Vec::new();
    for (tool, args) in probe_calls {
        let mut rec = Recorder::with_capacity(iterations);
        for i in 0..(warmup + iterations) {
            let started = Instant::now();
            let response = client.call(tool, args).await;
            let elapsed = started.elapsed();
            if i < warmup {
                continue;
            }
            match response {
                Ok(response) => match response_error(&response) {
                    Some(error) => rec.fail(format!("iter {i}: {error}")),
                    None => rec.record(elapsed),
                },
                Err(error) => rec.fail(format!("iter {i}: {error}")),
            }
        }
        results.push(ToolWorkloadResult {
            tool: (*tool).to_string(),
            path: "mcp_stdio_roundtrip".to_string(),
            summary: rec.summary(),
            first_errors: rec.errors().iter().take(5).cloned().collect(),
            individual_us: rec.samples_us(),
        });
    }
    client.close().await;
    Ok(results)
}
