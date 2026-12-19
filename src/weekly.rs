//! Run each weekly benchmark in a fresh process and compare compatible reports.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use clap::Args;
use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::index_bench::IndexBenchResult;
use crate::isolation::IsolatedEnv;
use crate::manifest::{BuildInfo, RunManifest};
use crate::mcp_bench::McpBenchResult;
use crate::retrieval::RetrievalSuiteResult;

const SCHEMA: &str = "tokensave-weekly-benchmarks/1";
const INDEX: &str = "index";
const RETRIEVAL: &str = "retrieval";
const MCP: &str = "mcp";

#[derive(Args)]
pub struct WeeklyArgs {
    /// Checkout of the benchmark fixture.
    #[arg(long)]
    project: PathBuf,
    /// Immutable Git tree or commit identifying the fixture.
    #[arg(long)]
    fixture_revision: String,
    /// Output directory. A new raw/ subdirectory holds suite results and logs.
    #[arg(long)]
    output: PathBuf,
    /// The report from the previous successful scheduled run.
    #[arg(long)]
    baseline: Option<PathBuf>,
    /// Explain why a previous successful report was unavailable.
    #[arg(long, default_value = "No previous successful report")]
    baseline_note: String,
    /// Enable informational performance comparisons on a dedicated runner.
    #[arg(long)]
    dedicated_runner: bool,
    #[arg(long, default_value_t = 10.0)]
    index_threshold_pct: f64,
    #[arg(long, default_value_t = 15.0)]
    mcp_threshold_pct: f64,
    #[arg(long, default_value_t = 10.0)]
    memory_threshold_pct: f64,
    #[arg(long, default_value_t = 15.0)]
    size_threshold_pct: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Suite {
    manifest: RunManifest,
    passed: bool,
    metrics: BTreeMap<String, f64>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Report {
    schema: String,
    core_revision: String,
    mcp_revision: String,
    fixture_revision: String,
    dedicated_runner: bool,
    suites: BTreeMap<String, Suite>,
    failures: BTreeMap<String, String>,
    skips: BTreeMap<String, String>,
    comparison: Comparison,
    passed: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Comparison {
    status: String,
    baseline_core_revision: Option<String>,
    baseline_mcp_revision: Option<String>,
    notes: Vec<String>,
    deltas: Vec<Delta>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Delta {
    suite: String,
    metric: String,
    baseline: f64,
    candidate: f64,
    change_pct: Option<f64>,
    threshold_pct: Option<f64>,
    flagged: bool,
}

pub fn run(args: WeeklyArgs) -> Result<bool, String> {
    let thresholds = [
        args.index_threshold_pct,
        args.mcp_threshold_pct,
        args.memory_threshold_pct,
        args.size_threshold_pct,
    ];
    if thresholds
        .iter()
        .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err("weekly thresholds must be finite nonnegative percentages".into());
    }
    let build = BuildInfo::current();
    if ![
        &build.core_revision,
        &build.mcp_revision,
        &args.fixture_revision,
    ]
    .into_iter()
    .all(|revision| revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit()))
        || !matches!(build.core_source.as_str(), "path" | "git")
        || !matches!(build.mcp_source.as_str(), "path" | "git")
    {
        return Err(
            "weekly benchmarks require a source-pinned runner and a full fixture revision".into(),
        );
    }

    let project = args
        .project
        .canonicalize()
        .map_err(|error| error.to_string())?;
    fs::create_dir_all(&args.output).map_err(|error| error.to_string())?;
    let raw = args.output.join("raw");
    fs::create_dir(&raw).map_err(|error| format!("create {}: {error}", raw.display()))?;
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut report = Report {
        schema: SCHEMA.into(),
        core_revision: build.core_revision,
        mcp_revision: build.mcp_revision,
        fixture_revision: args.fixture_revision.clone(),
        dedicated_runner: args.dedicated_runner,
        suites: BTreeMap::new(),
        failures: BTreeMap::new(),
        skips: BTreeMap::from([
            (
                "agent".into(),
                "Live model provider trials are outside this run".into(),
            ),
            (
                "corpus".into(),
                "Separate language corpus assertions are outside this run".into(),
            ),
        ]),
        comparison: Comparison::default(),
        passed: false,
    };

    for (name, flags) in [
        (INDEX, &["--runs", "5", "--sync-iterations", "20"][..]),
        (RETRIEVAL, &["--runs", "5"][..]),
        (MCP, &["--warmup", "10", "--iterations", "100"][..]),
    ] {
        let outcome = run_suite(&executable, &project, &raw, name, flags);
        match outcome {
            Ok(suite) => {
                if !suite.passed {
                    report.failures.insert(
                        name.into(),
                        format!("Suite failed. See raw/{name}.json and raw/{name}.log"),
                    );
                }
                report.suites.insert(name.into(), suite);
            }
            Err(error) => {
                report.failures.insert(name.into(), error);
            }
        }
    }

    report.passed = report.failures.is_empty();
    report.comparison = match args.baseline.as_deref() {
        Some(path) => match read_json::<Report>(path) {
            Ok(baseline) => compare(&baseline, &report, &args),
            Err(error) => Comparison {
                status: "unavailable".into(),
                notes: vec![error],
                ..Comparison::default()
            },
        },
        None => Comparison {
            status: "unavailable".into(),
            notes: vec![args.baseline_note],
            ..Comparison::default()
        },
    };
    report.passed &= !report
        .comparison
        .deltas
        .iter()
        .any(|delta| delta.metric == "empty_queries" && delta.flagged);
    let machine_report =
        serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?;
    fs::write(args.output.join("weekly.json"), machine_report + "\n")
        .map_err(|error| error.to_string())?;
    fs::write(args.output.join("weekly.md"), markdown(&report))
        .map_err(|error| error.to_string())?;
    Ok(report.passed)
}

fn run_suite(
    executable: &Path,
    project: &Path,
    raw: &Path,
    name: &str,
    flags: &[&str],
) -> Result<Suite, String> {
    let env = IsolatedEnv::new("balanced").map_err(|error| error.to_string())?;
    let output = raw.join(format!("{name}.json"));
    let log = File::create(raw.join(format!("{name}.log"))).map_err(|error| error.to_string())?;
    let mut command = Command::new(executable);
    command
        .arg(name)
        .arg("--project")
        .arg(project)
        .args(["--name", "weekly-fixture", "--out-json"])
        .arg(&output)
        .args(flags);
    if name == MCP {
        command.arg("--external-bin").arg(executable);
    }
    let status = env
        .configure_command(&mut command)
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(|error| error.to_string())?)
        .stderr(log)
        .status()
        .map_err(|error| error.to_string())?;
    if !output.is_file() {
        return Err(format!(
            "Suite exited with {status} before writing a report. See raw/{name}.log"
        ));
    }
    let mut suite = match name {
        INDEX => {
            let result: IndexBenchResult = read_json(&output)?;
            Suite {
                manifest: result.manifest,
                passed: result.passed,
                metrics: BTreeMap::from([
                    ("cold_index_p50_us".into(), result.cold_full_index.p50_us),
                    ("noop_sync_p50_us".into(), result.warm_noop_sync.p50_us),
                    (
                        "edit_sync_p50_us".into(),
                        result.incremental_edit_sync.p50_us,
                    ),
                    ("index_size_bytes".into(), result.db_size_bytes as f64),
                    (
                        "post_index_rss_bytes".into(),
                        result.memory_after_index.rss_bytes as f64,
                    ),
                ]),
            }
        }
        RETRIEVAL => {
            let result: RetrievalSuiteResult = read_json(&output)?;
            let empty = result
                .runs
                .iter()
                .filter(|run| run.error.is_none())
                .map(|run| run.report.aggregate.empty_queries)
                .max()
                .unwrap_or_default();
            Suite {
                manifest: result.manifest,
                passed: result.passed,
                metrics: BTreeMap::from([("empty_queries".into(), empty as f64)]),
            }
        }
        MCP => {
            let result: McpBenchResult = read_json(&output)?;
            let metrics = result
                .direct_handler
                .iter()
                .chain(&result.mcp_inprocess_roundtrip)
                .chain(&result.mcp_stdio_roundtrip)
                .filter(|workload| workload.summary.samples > 0)
                .map(|workload| {
                    (
                        format!("{}/{}_p50_us", workload.path, workload.tool),
                        workload.summary.p50_us,
                    )
                })
                .collect();
            Suite {
                manifest: result.manifest,
                passed: result.passed && !result.mcp_stdio_roundtrip.is_empty(),
                metrics,
            }
        }
        _ => unreachable!("weekly suite list is internal"),
    };
    suite.passed &= status.success();
    if !suite.passed {
        suite.metrics.clear();
    }
    Ok(suite)
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let data = fs::read(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    serde_json::from_slice(&data).map_err(|error| format!("parse {}: {error}", path.display()))
}

fn compare(baseline: &Report, candidate: &Report, args: &WeeklyArgs) -> Comparison {
    let mut report = Comparison {
        baseline_core_revision: Some(baseline.core_revision.clone()),
        baseline_mcp_revision: Some(baseline.mcp_revision.clone()),
        ..Comparison::default()
    };
    if baseline.schema != SCHEMA
        || !baseline.passed
        || baseline.fixture_revision != candidate.fixture_revision
    {
        report.status = "incomparable".into();
        report.notes.push(
            "Previous report failed, uses a different schema, or has a different fixture".into(),
        );
        return report;
    }
    let repeats = baseline.core_revision == candidate.core_revision
        && baseline.mcp_revision == candidate.mcp_revision;
    if repeats {
        report.status = "repeat".into();
        report
            .notes
            .push("Both source revisions match the previous run".into());
    }

    for (name, suite) in &candidate.suites {
        let Some(previous) = baseline.suites.get(name) else {
            report
                .notes
                .push(format!("{name}: no previous suite result"));
            continue;
        };
        if !suite.passed || !previous.passed {
            report.notes.push(format!("{name}: suite failed"));
            continue;
        }
        if !same_method(&previous.manifest, &suite.manifest) {
            report.notes.push(format!(
                "{name}: benchmark revision, build configuration, or workload settings changed"
            ));
            continue;
        }
        let comparable_host = same_host(&previous.manifest, &suite.manifest);
        if !comparable_host {
            report.notes.push(format!(
                "{name}: hardware or OS changed, so performance metrics were skipped"
            ));
        }

        for (metric, &value) in &suite.metrics {
            if !comparable_host && metric != "empty_queries" {
                continue;
            }
            let Some(&prior) = previous.metrics.get(metric) else {
                continue;
            };
            let change_pct = (prior > 0.0).then(|| (value - prior) / prior * 100.0);
            let threshold_pct = match metric.as_str() {
                "empty_queries" => None,
                "post_index_rss_bytes" => Some(args.memory_threshold_pct),
                "index_size_bytes" => Some(args.size_threshold_pct),
                _ if name == MCP => Some(args.mcp_threshold_pct),
                _ => Some(args.index_threshold_pct),
            };
            let performance_flag = !repeats
                && candidate.dedicated_runner
                && baseline.dedicated_runner
                && change_pct
                    .zip(threshold_pct)
                    .is_some_and(|(change, threshold)| change > threshold);
            let flagged = if metric == "empty_queries" {
                value > prior
            } else {
                performance_flag
            };
            report.deltas.push(Delta {
                suite: name.clone(),
                metric: metric.clone(),
                baseline: prior,
                candidate: value,
                change_pct,
                threshold_pct,
                flagged,
            });
        }
    }
    if !repeats {
        report.status = if report.deltas.is_empty() {
            "incomparable"
        } else {
            "compared"
        }
        .into();
    }
    if !baseline.dedicated_runner || !candidate.dedicated_runner {
        report
            .notes
            .push("Performance deltas from shared runners are informational".into());
    }
    report
}

fn same_method(a: &RunManifest, b: &RunManifest) -> bool {
    a.bench_repo_dirty == Some(false)
        && b.bench_repo_dirty == Some(false)
        && a.bench_repo_commit.is_some()
        && a.bench_repo_commit == b.bench_repo_commit
        && a.build.db_backend == b.build.db_backend
        && a.build.feature_tier == b.build.feature_tier
        && a.build.extraction_mode == b.build.extraction_mode
        && a.build.rustc_version == b.build.rustc_version
        && a.build.target == b.build.target
        && a.build.build_profile == b.build.build_profile
        && a.build.opt_level == b.build.opt_level
        && a.cpu_usage_profile == b.cpu_usage_profile
        && a.memory_usage_profile == b.memory_usage_profile
        && a.warmup_count == b.warmup_count
        && a.repetition_count == b.repetition_count
        && a.cache_state == b.cache_state
        && a.random_seed == b.random_seed
}

fn same_host(a: &RunManifest, b: &RunManifest) -> bool {
    let a = &a.hardware;
    let b = &b.hardware;
    a.arch == b.arch
        && a.os == b.os
        && a.kernel == b.kernel
        && a.cpu_brand == b.cpu_brand
        && a.logical_cpus == b.logical_cpus
        && a.total_memory_bytes == b.total_memory_bytes
}

fn markdown(report: &Report) -> String {
    let mut output = format!(
        "# Weekly TokenSave benchmarks\n\n- Core `{}`\n- MCP `{}`\n- Fixture `{}`\n- Comparison {}\n",
        report.core_revision, report.mcp_revision, report.fixture_revision, report.comparison.status,
    );
    if let (Some(core), Some(mcp)) = (
        &report.comparison.baseline_core_revision,
        &report.comparison.baseline_mcp_revision,
    ) {
        let _ = writeln!(output, "- Previous Core `{core}` and MCP `{mcp}`");
    }
    for note in &report.comparison.notes {
        let _ = writeln!(output, "- {note}");
    }
    for (suite, message) in &report.failures {
        let _ = writeln!(output, "- {suite} failed. {message}");
    }
    for (suite, message) in &report.skips {
        let _ = writeln!(output, "- {suite} skipped. {message}");
    }
    for (name, suite) in &report.suites {
        if suite.metrics.is_empty() {
            continue;
        }
        let _ = writeln!(
            output,
            "\n## {name}\n\n| Metric | Value | Change |\n| --- | ---: | --- |"
        );
        for (metric, value) in &suite.metrics {
            let delta = report
                .comparison
                .deltas
                .iter()
                .find(|delta| delta.suite == *name && delta.metric == *metric);
            let change = delta
                .and_then(|delta| delta.change_pct)
                .map_or_else(|| "—".into(), |percent| format!("{percent:+.2}%"));
            let alert = match delta {
                Some(delta) if delta.flagged && metric == "empty_queries" => {
                    " (more empty queries)"
                }
                Some(delta) if delta.flagged => " (above threshold, needs confirmation)",
                _ => "",
            };
            let _ = writeln!(output, "| `{metric}` | {value:.2} | {change}{alert} |");
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{build_manifest, native_execution};

    fn args() -> WeeklyArgs {
        WeeklyArgs {
            project: PathBuf::new(),
            fixture_revision: "fixture".into(),
            output: PathBuf::new(),
            baseline: None,
            baseline_note: String::new(),
            dedicated_runner: true,
            index_threshold_pct: 10.0,
            mcp_threshold_pct: 15.0,
            memory_threshold_pct: 10.0,
            size_threshold_pct: 15.0,
        }
    }

    fn report(revision: &str, index_us: f64, empty_queries: f64) -> Report {
        let mut manifest = build_manifest(
            INDEX,
            native_execution(),
            None,
            None,
            "balanced",
            "warm",
            None,
            10,
            100,
            Vec::new(),
            Vec::new(),
        );
        manifest.bench_repo_commit = Some("benchmark-revision".into());
        manifest.bench_repo_dirty = Some(false);
        manifest.hardware.total_memory_bytes = 16_000_000_000;
        Report {
            schema: SCHEMA.into(),
            core_revision: revision.into(),
            mcp_revision: "mcp".into(),
            fixture_revision: "fixture".into(),
            dedicated_runner: true,
            suites: BTreeMap::from([
                (
                    INDEX.into(),
                    Suite {
                        manifest: manifest.clone(),
                        passed: true,
                        metrics: BTreeMap::from([("cold_index_p50_us".into(), index_us)]),
                    },
                ),
                (
                    RETRIEVAL.into(),
                    Suite {
                        manifest,
                        passed: true,
                        metrics: BTreeMap::from([("empty_queries".into(), empty_queries)]),
                    },
                ),
            ]),
            failures: BTreeMap::new(),
            skips: BTreeMap::new(),
            comparison: Comparison::default(),
            passed: true,
        }
    }

    #[test]
    fn flags_threshold_breaches_only_for_distinct_pairs_on_dedicated_hosts() {
        let baseline = report("old", 100.0, 0.0);
        let at_threshold = report("new", 110.0, 0.0);
        assert!(compare(&baseline, &at_threshold, &args())
            .deltas
            .iter()
            .all(|delta| !delta.flagged));

        let mut candidate = report("new", 115.0, 0.0);
        assert!(compare(&baseline, &candidate, &args()).deltas[0].flagged);
        candidate.dedicated_runner = false;
        assert!(!compare(&baseline, &candidate, &args()).deltas[0].flagged);

        candidate.dedicated_runner = true;
        candidate.core_revision = baseline.core_revision.clone();
        let repeated = compare(&baseline, &candidate, &args());
        assert_eq!(repeated.status, "repeat");
        assert!(!repeated.deltas[0].flagged);
    }

    #[test]
    fn changed_host_still_allows_correctness_comparison() {
        let baseline = report("old", 100.0, 0.0);
        let mut candidate = report("new", 150.0, 2.0);
        for suite in candidate.suites.values_mut() {
            suite.manifest.hardware.cpu_brand = Some("another CPU".into());
        }
        let compared = compare(&baseline, &candidate, &args());
        assert_eq!(compared.deltas.len(), 1);
        assert_eq!(compared.deltas[0].metric, "empty_queries");
        assert!(compared.deltas[0].flagged);
        assert_eq!(compared.deltas[0].change_pct, None);
    }

    #[test]
    fn changed_fixture_or_failed_baseline_yields_no_deltas() {
        let mut baseline = report("old", 100.0, 0.0);
        let mut candidate = report("new", 150.0, 2.0);
        candidate.fixture_revision = "other-fixture".into();
        assert_eq!(
            compare(&baseline, &candidate, &args()).status,
            "incomparable"
        );

        candidate.fixture_revision = baseline.fixture_revision.clone();
        baseline.passed = false;
        assert!(compare(&baseline, &candidate, &args()).deltas.is_empty());
    }
}
