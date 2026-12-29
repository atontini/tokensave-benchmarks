//! Averages over the measurements, and the tables that show them.

use std::fmt::Write;

use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::score::Score;
use super::{Measurement, Tool};
use crate::manifest::RunManifest;
use crate::stats::percentile;

const TOOLS: [Tool; 3] = [Tool::Search, Tool::Context, Tool::Native];

/// Bytes of text per token, for the estimate.
const BYTES_PER_TOKEN: f64 = 4.0;

/// Averages of one tool over one group of queries at one level.
#[derive(Debug, Clone, Serialize)]
pub(super) struct Ranking {
    pub(super) level: &'static str,
    /// A category, `names`, `descriptions` or a repository.
    pub(super) group: String,
    pub(super) tool: Tool,
    pub(super) queries: usize,
    pub(super) precision: f64,
    pub(super) recall_at_1: f64,
    pub(super) recall_at_5: f64,
    pub(super) recall_at_10: f64,
    pub(super) f1: f64,
    pub(super) mrr: f64,
    pub(super) top1: f64,
    pub(super) coverage: f64,
    /// Scored results that are answers.
    pub(super) hits: usize,
    /// Scored results that are not answers.
    pub(super) false_positives: usize,
    /// Answers missing from the scored results.
    pub(super) false_negatives: usize,
    /// Queries in which a wrapper ranked before the answer.
    pub(super) wrapper_above: usize,
}

/// Queries that have no answer.
#[derive(Debug, Clone, Serialize)]
pub(super) struct NoAnswer {
    pub(super) tool: Tool,
    pub(super) queries: usize,
    pub(super) queries_with_results: usize,
    pub(super) mean_results: f64,
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct Cost {
    pub(super) tool: Tool,
    pub(super) queries: usize,
    pub(super) failed: usize,
    pub(super) unstable: usize,
    pub(super) latency_p50_ms: f64,
    pub(super) latency_p95_ms: f64,
    pub(super) mean_bytes: f64,
    /// Bytes divided by four. Not measured with a tokenizer.
    pub(super) mean_estimated_tokens: f64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub(super) struct Summary {
    pub(super) ranking: Vec<Ranking>,
    pub(super) no_answer: Vec<NoAnswer>,
    pub(super) cost: Vec<Cost>,
}

pub(super) fn summarize(measurements: &[Measurement]) -> Summary {
    let mut categories: Vec<&str> = Vec::new();
    let mut repos: Vec<&str> = Vec::new();
    for measurement in measurements {
        if measurement.category != "no-answer" && !categories.contains(&&*measurement.category) {
            categories.push(&measurement.category);
        }
        if !repos.contains(&&*measurement.repo) {
            repos.push(&measurement.repo);
        }
    }

    let mut summary = Summary::default();
    for level in ["file", "symbol"] {
        let score = |m: &Measurement| match level {
            "file" => m.file.clone().zip(m.file_coverage),
            _ => m.symbol.clone().zip(m.symbol_coverage),
        };
        let mut group = |group: &str, keep: &dyn Fn(&Measurement) -> bool| {
            for tool in TOOLS {
                let scores: Vec<(Score, f64)> = measurements
                    .iter()
                    .filter(|m| m.tool == tool && keep(m))
                    .filter_map(score)
                    .collect();
                if !scores.is_empty() {
                    summary.ranking.push(ranking(level, group, tool, &scores));
                }
            }
        };
        for category in &categories {
            group(category, &|m| m.category == *category);
        }
        group("names", &|m| m.identifier);
        group("descriptions", &|m| !m.identifier);
        if level == "file" {
            for repo in &repos {
                group(repo, &|m| m.repo == *repo);
            }
        }
    }

    for tool in TOOLS {
        let calls: Vec<&Measurement> = measurements.iter().filter(|m| m.tool == tool).collect();
        if calls.is_empty() {
            continue;
        }
        let done: Vec<&&Measurement> = calls.iter().filter(|m| m.error.is_none()).collect();
        let mut latencies: Vec<f64> = done.iter().map(|m| m.latency_ms).collect();
        latencies.sort_by(f64::total_cmp);
        let mean_bytes = mean(done.iter().map(|m| m.bytes as f64));
        summary.cost.push(Cost {
            tool,
            queries: calls.len(),
            failed: calls.len() - done.len(),
            unstable: calls.iter().filter(|m| m.unstable).count(),
            latency_p50_ms: percentile(&latencies, 50.0),
            latency_p95_ms: percentile(&latencies, 95.0),
            mean_bytes,
            mean_estimated_tokens: mean_bytes / BYTES_PER_TOKEN,
        });
        let unanswerable: Vec<&&Measurement> = done
            .iter()
            .copied()
            .filter(|m| m.category == "no-answer")
            .collect();
        if !unanswerable.is_empty() {
            summary.no_answer.push(NoAnswer {
                tool,
                queries: unanswerable.len(),
                queries_with_results: unanswerable.iter().filter(|m| m.results > 0).count(),
                mean_results: mean(unanswerable.iter().map(|m| m.results as f64)),
            });
        }
    }
    summary
}

fn ranking(level: &'static str, group: &str, tool: Tool, scores: &[(Score, f64)]) -> Ranking {
    let average = |value: &dyn Fn(&(Score, f64)) -> f64| mean(scores.iter().map(value));
    let total = |value: &dyn Fn(&Score) -> usize| scores.iter().map(|s| value(&s.0)).sum();
    Ranking {
        level,
        group: group.to_owned(),
        tool,
        queries: scores.len(),
        precision: average(&|s| s.0.precision),
        recall_at_1: average(&|s| s.0.recall_at_1),
        recall_at_5: average(&|s| s.0.recall_at_5),
        recall_at_10: average(&|s| s.0.recall_at_10),
        f1: average(&|s| s.0.f1),
        mrr: average(&|s| s.0.reciprocal_rank),
        top1: average(&|s| f64::from(u8::from(s.0.top1))),
        coverage: average(&|s| s.1),
        hits: total(&|s| s.hits),
        false_positives: total(&|s| s.returned - s.hits),
        false_negatives: total(&|s| s.relevant - s.hits),
        wrapper_above: total(&|s| usize::from(s.wrapper_above)),
    }
}

fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = values.fold((0.0, 0), |(sum, count), value| (sum + value, count + 1));
    if count == 0 {
        0.0
    } else {
        sum / f64::from(count)
    }
}

pub(super) fn sha256(text: &str) -> String {
    hex::encode(Sha256::digest(text.as_bytes()))
}

pub(super) fn disclosures() -> Vec<String> {
    [
        "Answers come from Universal Ctags definitions, a text scan and reading the pinned source, never from TokenSave.",
        "Exact, partial, qualified and scoped queries have answers that a definition search finds by construction. They check that TokenSave does not lose what grep finds, and cannot show it finding more.",
        "The native baseline greps the source files of the repository's language: definitions of the name, then names containing it, then any mention. It is told when a name is a fragment and which type a qualified name belongs to. For a description it ranks files by the words of the query in their text and path, weighting rare words more, and only the ten best are counted in its size.",
        "The native baseline was made stronger in those three ways after a trial run on one repository and before the full run.",
        "Native results are locations. The reading that an agent does afterwards is not counted for any tool.",
        "File level counts each file once. Definition level needs the name and the line of the definition.",
        "tokensave_context ranks its entry points only. Its related symbols are grouped by file in path order and leave out test files, so they count for coverage and not for rank.",
        "Token counts are estimated as bytes divided by four. No tokenizer or model was used.",
        "Latency of TokenSave is one MCP call to a running server. Latency of the native search starts new git processes.",
    ]
    .map(str::to_owned)
    .to_vec()
}

pub(super) fn markdown(
    run: &RunManifest,
    tested_build: Option<&Value>,
    summary: &Summary,
    measurements: &[Measurement],
) -> String {
    let mut out = String::from("# Search quality\n\n");
    let tested = tested_build.map(|info| &info["build"]);
    let field = |name: &str| {
        tested
            .and_then(|build| build[name].as_str())
            .unwrap_or("not reported")
    };
    let _ =
        writeln!(
        out,
        "- Tested binary: `{}`, core `{}`, mcp `{}`\n- Date: {}\n- Calls per query: {} warm-up, \
         {} measured\n",
        run.execution.external_version.as_deref().unwrap_or("unknown"),
        field("core_revision"),
        field("mcp_revision"),
        run.timestamp_utc,
        run.warmup_count,
        run.repetition_count,
    );
    for (level, title) in [("file", "Files"), ("symbol", "Definitions")] {
        let _ = writeln!(
            out,
            "## {title}\n\n| Queries | Tool | n | Precision | R@1 | R@5 | R@10 | F1 | MRR | Top 1 \
             | Coverage | FP | FN |\n|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|"
        );
        for row in summary.ranking.iter().filter(|row| row.level == level) {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} \
                 | {} | {} |",
                row.group,
                name(row.tool),
                row.queries,
                row.precision,
                row.recall_at_1,
                row.recall_at_5,
                row.recall_at_10,
                row.f1,
                row.mrr,
                row.top1,
                row.coverage,
                row.false_positives,
                row.false_negatives,
            );
        }
        out.push('\n');
    }
    out.push_str(
        "## Queries without an answer\n\n| Tool | n | With results | Mean results |\n\
         |---|--:|--:|--:|\n",
    );
    for row in &summary.no_answer {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {:.1} |",
            name(row.tool),
            row.queries,
            row.queries_with_results,
            row.mean_results
        );
    }
    out.push_str(
        "\n## Cost\n\n| Tool | Calls | Failed | Unstable | p50 ms | p95 ms | Mean bytes \
         | Estimated tokens |\n|---|--:|--:|--:|--:|--:|--:|--:|\n",
    );
    for row in &summary.cost {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {:.1} | {:.1} | {:.0} | {:.0} |",
            name(row.tool),
            row.queries,
            row.failed,
            row.unstable,
            row.latency_p50_ms,
            row.latency_p95_ms,
            row.mean_bytes,
            row.mean_estimated_tokens
        );
    }
    let wrappers: Vec<&Ranking> = summary
        .ranking
        .iter()
        .filter(|row| row.group == "wrapper" && row.level == "symbol")
        .collect();
    if !wrappers.is_empty() {
        out.push_str("\n## Wrappers ranked before the function that does the work\n\n");
        for row in wrappers {
            let _ = writeln!(
                out,
                "- {}: {} of {} queries",
                name(row.tool),
                row.wrapper_above,
                row.queries
            );
        }
    }
    let failures: Vec<&Measurement> = measurements.iter().filter(|m| m.error.is_some()).collect();
    if !failures.is_empty() {
        out.push_str("\n## Failed calls\n\n");
        for failure in failures {
            let _ = writeln!(
                out,
                "- {} {}: {}",
                name(failure.tool),
                failure.id,
                failure.error.as_deref().unwrap_or_default()
            );
        }
    }
    out.push_str("\n## Method and limits\n\n");
    for disclosure in &run.methodology_disclosures {
        let _ = writeln!(out, "- {disclosure}");
    }
    out
}

fn name(tool: Tool) -> &'static str {
    match tool {
        Tool::Search => "search",
        Tool::Context => "context",
        Tool::Native => "native",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measurement(tool: Tool, category: &str, rank: Option<usize>) -> Measurement {
        let score = rank.map(|rank| Score {
            returned: 4,
            relevant: 2,
            hits: usize::from(rank > 0),
            reciprocal_rank: if rank > 0 { 1.0 / rank as f64 } else { 0.0 },
            top1: rank == 1,
            ..Score::default()
        });
        Measurement {
            tool,
            repo: "r".into(),
            id: "q".into(),
            category: category.into(),
            identifier: category == "exact",
            symbol: None,
            file: score,
            symbol_coverage: None,
            file_coverage: rank.map(|_| 1.0),
            results: 3,
            top_results: Vec::new(),
            bytes: 40,
            latency_ms: 2.0,
            unstable: false,
            error: None,
        }
    }

    #[test]
    fn averages_each_tool_over_each_group() {
        let mut failed = measurement(Tool::Search, "exact", None);
        failed.error = Some("timeout".into());
        failed.latency_ms = 0.0;
        let measurements = [
            measurement(Tool::Search, "exact", Some(1)),
            measurement(Tool::Search, "exact", Some(0)),
            measurement(Tool::Search, "words", Some(2)),
            measurement(Tool::Search, "no-answer", None),
            failed,
        ];

        let summary = summarize(&measurements);

        let row = |group: &str| {
            summary
                .ranking
                .iter()
                .find(|row| row.group == group && row.level == "file")
                .cloned()
                .expect("row")
        };
        let exact = row("exact");
        assert_eq!((exact.queries, exact.hits), (2, 1));
        assert_eq!((exact.false_positives, exact.false_negatives), (7, 3));
        assert!((exact.mrr - 0.5).abs() < 1e-9 && (exact.top1 - 0.5).abs() < 1e-9);
        assert_eq!(row("names").queries, 2);
        assert!((row("descriptions").mrr - 0.5).abs() < 1e-9);
        assert_eq!(row("r").queries, 3);
        assert!(!summary.ranking.iter().any(|row| row.level == "symbol"));

        assert_eq!(summary.no_answer.len(), 1);
        assert_eq!(summary.no_answer[0].queries_with_results, 1);
        let cost = &summary.cost[0];
        assert_eq!((cost.queries, cost.failed), (5, 1));
        assert!((cost.latency_p50_ms - 2.0).abs() < 1e-9);
        assert!((cost.mean_estimated_tokens - 10.0).abs() < 1e-9);
    }
}
