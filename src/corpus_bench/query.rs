use std::path::Path;
use std::time::Instant;

use regex::{Regex, RegexBuilder};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::isolation::IsolatedEnv;
use crate::stats::median;
use crate::stdio_mcp::{response_error, StdioMcp};

use super::{entries, git, CorpusArgs, Language, Result};

#[derive(Deserialize)]
pub(super) struct Case {
    pub(super) id: String,
    tool: String,
    args: Value,
    grep: String,
    grep_paths: Option<Vec<String>>,
    grep_expected: Vec<String>,
    #[serde(default)]
    mcp_expected: Vec<String>,
    mcp_records: Option<Vec<Map<String, Value>>>,
    #[serde(default)]
    mcp_subject: Map<String, Value>,
    #[serde(default)]
    mcp_forbidden: Vec<Map<String, Value>>,
}

pub(super) fn patterns(patterns: &[String], language: Language) -> Result<Vec<Regex>> {
    patterns
        .iter()
        .map(|pattern| {
            Ok(RegexBuilder::new(pattern)
                .case_insensitive(language.insensitive())
                .multi_line(true)
                .build()?)
        })
        .collect()
}

fn matches(fields: &Map<String, Value>, row: &Value) -> bool {
    fields
        .iter()
        .all(|(key, value)| row.get(key) == Some(value))
}

fn missing_evidence(blocks: &[&str], case: &Case, expected: &[Regex]) -> Result<Vec<Value>> {
    let Some(required) = &case.mcp_records else {
        return Ok(expected
            .iter()
            .filter(|pattern| {
                !blocks
                    .iter()
                    .flat_map(|block| block.lines())
                    .any(|line| pattern.is_match(line))
            })
            .map(|pattern| json!(pattern.as_str()))
            .collect());
    };
    let field = case.tool.trim_start_matches("tokensave_");
    for block in blocks {
        let Ok(payload) = serde_json::from_str::<Value>(block) else {
            continue;
        };
        let Some(subjects) = payload["matches"].as_array() else {
            continue;
        };
        let records: Vec<_> = subjects
            .iter()
            .filter(|subject| matches(&case.mcp_subject, subject))
            .flat_map(|subject| entries(&subject[field]))
            .collect();
        let mut missing: Vec<_> = required
            .iter()
            .filter(|expected| !records.iter().any(|row| matches(expected, row)))
            .map(|expected| json!(expected))
            .collect();
        missing.extend(
            case.mcp_forbidden
                .iter()
                .filter(|forbidden| records.iter().any(|row| matches(forbidden, row)))
                .map(|forbidden| json!({"unexpected": forbidden})),
        );
        return Ok(missing);
    }
    Err(format!("{}: missing structured {field} response", case.id).into())
}

pub(super) async fn measure(
    client: &mut StdioMcp,
    project: &Path,
    case: &Case,
    iso: &IsolatedEnv,
    args: &CorpusArgs,
) -> Result<Value> {
    let mut grep_args = vec!["grep", "-n"];
    if args.language.insensitive() {
        grep_args.push("-i");
    }
    grep_args.extend(["-E", "-e", &case.grep, "--"]);
    if let Some(paths) = &case.grep_paths {
        grep_args.extend(paths.iter().map(String::as_str));
    } else {
        grep_args.push(args.language.pathspec());
    }
    let grep_expected = patterns(&case.grep_expected, args.language)?;
    let mcp_expected = patterns(&case.mcp_expected, args.language)?;
    let mut grep_samples = Samples::default();
    let mut mcp_samples = Samples::default();
    let mut failures = Vec::new();

    for trial in -i64::from(args.warmup)..i64::from(args.repetitions) {
        // Alternate the order so one method does not always benefit from a warm cache.
        for is_mcp in [trial % 2 != 0, trial % 2 == 0] {
            let started = Instant::now();
            if is_mcp {
                let response = client.call(&case.tool, &case.args).await;
                let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
                match evaluate_response(response, case, &mcp_expected, trial) {
                    Ok(bytes) => mcp_samples.record(trial, elapsed_ms, bytes),
                    Err(failure) => failures.push(failure),
                }
            } else {
                let evidence = git(iso, project, grep_args.iter().copied())?;
                let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
                if !grep_expected
                    .iter()
                    .all(|pattern| pattern.is_match(&evidence))
                {
                    return Err(format!(
                        "pinned source no longer verifies the answer for {}",
                        case.id
                    )
                    .into());
                }
                grep_samples.record(trial, elapsed_ms, evidence.len());
            }
        }
    }
    let grep_bytes = median(&grep_samples.bytes).ok_or("no grep samples")?;
    let mcp_bytes = median(&mcp_samples.bytes);
    let correct = mcp_samples.ms.len() == args.repetitions as usize;
    let correct_bytes = mcp_bytes.filter(|_| correct);
    Ok(json!({
        "id": case.id,
        "grep_correct": true,
        "mcp_correct": correct,
        "grep_samples_ms": grep_samples.ms,
        "grep_median_ms": median(&grep_samples.ms),
        "mcp_samples_ms": mcp_samples.ms,
        "mcp_median_ms": median(&mcp_samples.ms),
        "grep_bytes": grep_bytes,
        "mcp_bytes": mcp_bytes,
        "grep_tokens_est": grep_bytes / 4.0,
        "mcp_tokens_est": correct_bytes.map(|bytes| bytes / 4.0),
        "mcp_vs_grep_savings_pct": correct_bytes.filter(|_| grep_bytes > 0.0).map(|bytes| (1.0 - bytes / grep_bytes) * 100.0),
        "failures": failures,
    }))
}

pub(super) fn evaluate_response(
    response: std::result::Result<Value, String>,
    case: &Case,
    expected: &[Regex],
    trial: i64,
) -> std::result::Result<usize, Value> {
    let tool_error = |error: Value| json!({"trial": trial, "kind": "tool_error", "error": error});
    let response = response.map_err(|error| tool_error(json!(error)))?;
    if let Some(error) = response_error(&response) {
        return Err(tool_error(error));
    }
    let content = response["result"]["content"]
        .as_array()
        .ok_or_else(|| tool_error(json!("MCP response has no content array")))?;
    let blocks: Vec<_> = content
        .iter()
        .filter_map(|block| block["text"].as_str())
        .collect();
    let missing = missing_evidence(&blocks, case, expected)
        .map_err(|error| tool_error(json!(error.to_string())))?;
    if !missing.is_empty() {
        return Err(json!({"trial": trial, "kind": "missing_evidence", "missing": missing}));
    }
    Ok(blocks.iter().map(|block| block.len()).sum::<usize>() + blocks.len().saturating_sub(1))
}

#[derive(Default)]
struct Samples {
    ms: Vec<f64>,
    bytes: Vec<f64>,
}

impl Samples {
    fn record(&mut self, trial: i64, elapsed_ms: f64, bytes: usize) {
        if trial >= 0 {
            self.ms.push(elapsed_ms);
            self.bytes.push(bytes as f64);
        }
    }
}
