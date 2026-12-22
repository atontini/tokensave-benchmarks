//! Resolution benchmark (tokensave-dev/tokensave-core#77): wall time, peak
//! memory and the engine's own phase breakdown for a cold full index and for
//! syncs after no-op, comment-only, one-file and multi-file semantic edits,
//! plus a forced full resolution (`TOKENSAVE_FULL_RESOLVE=1`).
//!
//! The phase breakdown comes from `tokensave-core`'s opt-in profiler: every
//! series the engine records during one measured operation, keyed by its
//! metric name. A core that has the `resolve.*` steps (core#88) reports them;
//! an older core reports only the `index.*`, `sync.*` and `db.*` series it
//! has. Each sample runs as one profiler invocation, so a nested step's
//! exclusive time is reported apart from its enclosing phase. Nothing here
//! re-implements engine logic.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokensave_core::cpu::CpuUsage;
use tokensave_core::profile::{self, Mode, Snapshot};
use tokensave_core::tokensave::TokenSave;

use crate::isolation::IsolatedEnv;
use crate::manifest::{
    build_manifest, git_stdout, native_execution, query_db_info, DatasetRevision, RunManifest,
};
use crate::retrieval::copy_project_clean;
use crate::stats::{percentile, Recorder, Summary};

/// Environment variable that makes a sync re-attempt every stored reference.
pub const FULL_RESOLVE_ENV: &str = "TOKENSAVE_FULL_RESOLVE";

/// Marker on every line the benchmark appends, so edits are recognizable.
const EDIT_MARKER: &str = "tokensave-bench-edit";

/// How the benchmark appends to a source file of one language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditTemplate {
    pub extension: &'static str,
    pub comment_prefix: &'static str,
    /// A top-level declaration; `{id}` is replaced by a unique identifier.
    pub declaration: &'static str,
}

/// Languages whose files accept a top-level declaration appended at the end.
pub const EDIT_TEMPLATES: &[EditTemplate] = &[
    EditTemplate {
        extension: "rs",
        comment_prefix: "//",
        declaration: "pub fn {id}() {}",
    },
    EditTemplate {
        extension: "ts",
        comment_prefix: "//",
        declaration: "export function {id}() {}",
    },
    EditTemplate {
        extension: "js",
        comment_prefix: "//",
        declaration: "export function {id}() {}",
    },
    EditTemplate {
        extension: "go",
        comment_prefix: "//",
        declaration: "func {id}() {}",
    },
    EditTemplate {
        extension: "py",
        comment_prefix: "#",
        declaration: "def {id}():\n    pass",
    },
];

pub fn template_for(path: &Path) -> Option<&'static EditTemplate> {
    let ext = path.extension()?.to_str()?;
    EDIT_TEMPLATES.iter().find(|t| t.extension == ext)
}

/// The text a comment-only (`semantic == false`) or semantic edit appends.
pub fn edit_suffix(template: &EditTemplate, semantic: bool, run: usize) -> String {
    if semantic {
        let id = format!("tokensave_bench_edit_{run}");
        format!(
            "\n{} {EDIT_MARKER}\n{}\n",
            template.comment_prefix,
            template.declaration.replace("{id}", &id)
        )
    } else {
        format!("\n{} {EDIT_MARKER} {run}\n", template.comment_prefix)
    }
}

/// Picks `count` edit targets: the largest files with an [`EditTemplate`],
/// ties broken by path, so the choice is deterministic for a pinned corpus.
pub fn select_edit_targets(project: &Path, count: usize) -> Vec<PathBuf> {
    let mut candidates: Vec<(u64, PathBuf)> = Vec::new();
    collect_candidates(project, project, &mut candidates);
    candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    candidates.into_iter().take(count).map(|(_, p)| p).collect()
}

fn collect_candidates(root: &Path, dir: &Path, out: &mut Vec<(u64, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ty) = entry.file_type() else { continue };
        if ty.is_dir() {
            if entry.file_name() != ".tokensave" {
                collect_candidates(root, &path, out);
            }
        } else if ty.is_file() && template_for(&path).is_some() {
            if let (Ok(meta), Ok(rel)) = (entry.metadata(), path.strip_prefix(root)) {
                out.push((meta.len(), rel.to_path_buf()));
            }
        }
    }
}

/// Peak resident memory of this process, which also runs extraction
/// in-process. Linux only: the high-water mark is reset before each measured
/// operation through `/proc/self/clear_refs`.
pub fn reset_peak_rss() -> bool {
    std::fs::write("/proc/self/clear_refs", "5").is_ok()
}

pub fn read_peak_rss_bytes() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    let rest = text.lines().find_map(|l| l.strip_prefix("VmHWM:"))?;
    let kib: u64 = rest.split_whitespace().next()?.parse().ok()?;
    Some(kib.saturating_mul(1024))
}

/// One engine series across the measured runs of a scenario.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PhaseStat {
    pub name: String,
    /// Runs in which the series recorded at least one sample.
    pub runs_present: usize,
    pub calls_p50: f64,
    pub inclusive_p50_us: f64,
    pub inclusive_p95_us: f64,
    pub exclusive_p50_us: f64,
    pub exclusive_p95_us: f64,
    pub rows_returned_p50: f64,
    pub rows_affected_p50: f64,
    pub errors: u64,
}

/// Per-run totals of one series, before aggregation.
#[derive(Debug, Clone, Copy, Default)]
struct PhaseRun {
    calls: u64,
    inclusive_us: u64,
    exclusive_us: u64,
    rows_returned: u64,
    rows_affected: u64,
    errors: u64,
}

#[derive(Debug, Default)]
pub struct PhaseAggregator {
    runs: usize,
    series: BTreeMap<String, Vec<PhaseRun>>,
}

impl PhaseAggregator {
    /// Adds one measured run's snapshot. Series absent from a run count as
    /// zero for that run.
    pub fn add(&mut self, snapshot: &Snapshot) {
        let run = self.runs;
        self.runs += 1;
        for (name, s) in snapshot {
            if s.count == 0 && s.errors == 0 {
                continue;
            }
            let runs = self.series.entry(name.clone()).or_default();
            runs.resize(run, PhaseRun::default());
            runs.push(PhaseRun {
                calls: s.count,
                inclusive_us: s.sum_us,
                exclusive_us: s.exclusive_sum_us,
                rows_returned: s.rows_returned,
                rows_affected: s.rows_affected,
                errors: s.errors,
            });
        }
    }

    pub fn stats(&self) -> Vec<PhaseStat> {
        self.series
            .iter()
            .map(|(name, runs)| {
                let mut runs = runs.clone();
                runs.resize(self.runs, PhaseRun::default());
                let pick = |f: fn(&PhaseRun) -> u64| -> Vec<f64> {
                    let mut v: Vec<f64> = runs.iter().map(|r| f(r) as f64).collect();
                    v.sort_by(f64::total_cmp);
                    v
                };
                let inclusive = pick(|r| r.inclusive_us);
                let exclusive = pick(|r| r.exclusive_us);
                PhaseStat {
                    name: name.clone(),
                    runs_present: runs.iter().filter(|r| r.calls > 0).count(),
                    calls_p50: percentile(&pick(|r| r.calls), 50.0),
                    inclusive_p50_us: percentile(&inclusive, 50.0),
                    inclusive_p95_us: percentile(&inclusive, 95.0),
                    exclusive_p50_us: percentile(&exclusive, 50.0),
                    exclusive_p95_us: percentile(&exclusive, 95.0),
                    rows_returned_p50: percentile(&pick(|r| r.rows_returned), 50.0),
                    rows_affected_p50: percentile(&pick(|r| r.rows_affected), 50.0),
                    errors: runs.iter().map(|r| r.errors).sum(),
                }
            })
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioResult {
    pub name: String,
    pub description: String,
    pub wall: Summary,
    pub peak_rss_p50_bytes: Option<u64>,
    pub peak_rss_max_bytes: Option<u64>,
    pub phases: Vec<PhaseStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolutionBenchResult {
    pub manifest: RunManifest,
    pub project_name: String,
    pub profile_mode: String,
    pub files: usize,
    pub nodes: usize,
    pub edges: usize,
    pub edit_targets: Vec<String>,
    pub scenarios: Vec<ScenarioResult>,
    pub errors: Vec<String>,
    pub passed: bool,
}

#[derive(Debug, Clone)]
pub struct ResolutionBenchConfig {
    pub runs: usize,
    pub warmup: usize,
    pub multi_file_count: usize,
    pub edit_files: Vec<PathBuf>,
    pub cpu_usage: String,
    /// Record the engine's phase breakdown (adds profiler overhead to wall
    /// time); `false` measures wall time and memory only.
    pub profile: bool,
}

/// The work one measured sample performs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Workload {
    ColdFullIndex,
    NoopSync,
    CommentEdit,
    SemanticEdit { files: usize },
    ForcedFullCommentEdit,
}

const SCENARIOS: &[(&str, &str, Workload)] = &[
    (
        "cold_full_index",
        "Clear .tokensave, init and index the whole project.",
        Workload::ColdFullIndex,
    ),
    (
        "noop_sync",
        "Sync with no file changed.",
        Workload::NoopSync,
    ),
    (
        "comment_only_edit",
        "Append a comment line to the first edit target, then sync.",
        Workload::CommentEdit,
    ),
    (
        "semantic_one_file",
        "Append a top-level declaration to the first edit target, then sync.",
        Workload::SemanticEdit { files: 1 },
    ),
    (
        "semantic_multi_file",
        "Append a top-level declaration to every edit target, then sync.",
        Workload::SemanticEdit { files: usize::MAX },
    ),
    (
        "forced_full_resolution",
        "Append a comment line to the first edit target, then sync with TOKENSAVE_FULL_RESOLVE=1.",
        Workload::ForcedFullCommentEdit,
    ),
];

struct Targets {
    paths: Vec<PathBuf>,
    originals: Vec<Vec<u8>>,
}

impl Targets {
    fn restore(&self) -> std::io::Result<()> {
        for (path, original) in self.paths.iter().zip(&self.originals) {
            std::fs::write(path, original)?;
        }
        Ok(())
    }

    fn apply(&self, files: usize, semantic: bool, run: usize) -> std::io::Result<()> {
        for path in self.paths.iter().take(files.max(1)) {
            let template = template_for(path).ok_or_else(|| {
                std::io::Error::other(format!("no edit template for {}", path.display()))
            })?;
            let mut text = std::fs::read(path)?;
            text.extend_from_slice(edit_suffix(template, semantic, run).as_bytes());
            std::fs::write(path, text)?;
        }
        Ok(())
    }
}

fn drain_profile(enabled: bool) -> Snapshot {
    if !enabled {
        return Snapshot::new();
    }
    profile::recorder().map(|r| r.drain()).unwrap_or_default()
}

pub async fn run_resolution_benchmark(
    project_dir: &Path,
    project_name: &str,
    config: &ResolutionBenchConfig,
) -> std::result::Result<ResolutionBenchResult, String> {
    let iso = IsolatedEnv::new(&config.cpu_usage).map_err(|e| format!("isolated env: {e}"))?;
    iso.apply_to_current_process();
    std::env::remove_var(FULL_RESOLVE_ENV);

    let work_project = iso.root().join("project");
    let copied =
        copy_project_clean(project_dir, &work_project).map_err(|e| format!("copy project: {e}"))?;
    let cpu_usage = match config.cpu_usage.as_str() {
        "low" => CpuUsage::Low,
        "performance" => CpuUsage::Performance,
        _ => CpuUsage::Balanced,
    };

    let relative_targets = if config.edit_files.is_empty() {
        select_edit_targets(&work_project, config.multi_file_count.max(1))
    } else {
        config.edit_files.clone()
    };
    if relative_targets.is_empty() {
        return Err(format!(
            "no edit target: the project has no file with one of the extensions {:?}",
            EDIT_TEMPLATES
                .iter()
                .map(|t| t.extension)
                .collect::<Vec<_>>()
        ));
    }
    let paths: Vec<PathBuf> = relative_targets
        .iter()
        .map(|p| work_project.join(p))
        .collect();
    let originals = paths
        .iter()
        .map(std::fs::read)
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|e| format!("read edit target: {e}"))?;
    let targets = Targets { paths, originals };

    if config.profile {
        profile::set_mode(Mode::Light);
    } else {
        profile::set_mode(Mode::Off);
    }
    let peak_supported = reset_peak_rss();

    let mut errors = Vec::new();
    let mut scenarios = Vec::new();
    let mut graph = (0usize, 0usize, 0usize);
    let mut db_info = (None, None);
    let runs = config.runs.max(1);
    let mut cg: Option<TokenSave> = None;

    for &(name, description, workload) in SCENARIOS {
        let mut rec = Recorder::with_capacity(runs);
        let mut phases = PhaseAggregator::default();
        let mut peaks = Vec::new();
        for iteration in 0..config.warmup + runs {
            let measured = iteration >= config.warmup;
            // Every sample starts from the same files and an up-to-date index.
            if let Err(e) = targets.restore() {
                rec.fail(format!("{name} {iteration}: restore: {e}"));
                continue;
            }
            if workload != Workload::ColdFullIndex {
                match cg.as_ref() {
                    Some(ts) => {
                        if let Err(e) = ts.sync().await {
                            rec.fail(format!("{name} {iteration}: reset sync: {e}"));
                            continue;
                        }
                    }
                    None => {
                        rec.fail(format!("{name}: no index from cold_full_index"));
                        break;
                    }
                }
            }
            let edit = match workload {
                Workload::CommentEdit | Workload::ForcedFullCommentEdit => {
                    targets.apply(1, false, iteration)
                }
                Workload::SemanticEdit { files } => targets.apply(files, true, iteration),
                Workload::ColdFullIndex | Workload::NoopSync => Ok(()),
            };
            if let Err(e) = edit {
                rec.fail(format!("{name} {iteration}: edit: {e}"));
                continue;
            }
            if workload == Workload::ColdFullIndex {
                drop(cg.take());
                let dir = work_project.join(".tokensave");
                if dir.exists() {
                    if let Err(e) = std::fs::remove_dir_all(&dir) {
                        rec.fail(format!("{name} {iteration}: remove .tokensave: {e}"));
                        continue;
                    }
                }
            }
            if workload == Workload::ForcedFullCommentEdit {
                std::env::set_var(FULL_RESOLVE_ENV, "1");
            }
            let _ = drain_profile(config.profile);
            if peak_supported {
                reset_peak_rss();
            }

            let measure = async {
                let started = Instant::now();
                let outcome: std::result::Result<Duration, String> = match workload {
                    Workload::ColdFullIndex => {
                        match TokenSave::init_with_cpu_usage(&work_project, Some(cpu_usage)).await {
                            Ok(ts) => match ts.index_all().await {
                                Ok(res) => {
                                    let elapsed = started.elapsed();
                                    graph = (res.file_count, res.node_count, res.edge_count);
                                    cg = Some(ts);
                                    Ok(elapsed)
                                }
                                Err(e) => Err(format!("index_all: {e}")),
                            },
                            Err(e) => Err(format!("init: {e}")),
                        }
                    }
                    _ => match cg.as_ref() {
                        None => Err("no index".to_string()),
                        Some(ts) => match ts.sync().await {
                            Ok(r) => {
                                let elapsed = started.elapsed();
                                let changed = r.files_added + r.files_modified + r.files_removed;
                                match (workload, changed) {
                                    (Workload::NoopSync, 0) => Ok(elapsed),
                                    (Workload::NoopSync, n) => {
                                        Err(format!("expected 0 changes, got {n}"))
                                    }
                                    (_, 0) => Err("sync did not detect the edit".to_string()),
                                    _ => Ok(elapsed),
                                }
                            }
                            Err(e) => Err(format!("sync: {e}")),
                        },
                    },
                };
                outcome
            };
            // One invocation per sample, as for an MCP call: nested spans then
            // report exclusive time apart from their parent phase.
            let (outcome, _) = profile::invocation(measure).await;
            let snapshot = drain_profile(config.profile);
            let peak = if peak_supported {
                read_peak_rss_bytes()
            } else {
                None
            };
            std::env::remove_var(FULL_RESOLVE_ENV);

            match outcome {
                Ok(elapsed) if measured => {
                    rec.record(elapsed);
                    phases.add(&snapshot);
                    peaks.extend(peak);
                }
                Ok(_) => {}
                Err(e) => rec.fail(format!("{name} {iteration}: {e}")),
            }
        }
        if let Some(ts) = cg.as_ref() {
            if db_info.0.is_none() {
                db_info = query_db_info(ts).await;
            }
        }
        errors.extend(rec.errors().iter().cloned());
        peaks.sort_unstable();
        scenarios.push(ScenarioResult {
            name: name.to_string(),
            description: description.to_string(),
            wall: rec.summary(),
            peak_rss_p50_bytes: peaks.get(peaks.len().saturating_sub(1) / 2).copied(),
            peak_rss_max_bytes: peaks.last().copied(),
            phases: phases.stats(),
        });
    }

    let _ = targets.restore();
    profile::set_mode(Mode::Off);

    let dataset = DatasetRevision {
        name: project_name.to_string(),
        source: project_dir.display().to_string(),
        git_ref: git_stdout(project_dir, &["rev-parse", "--abbrev-ref", "HEAD"]),
        commit: git_stdout(project_dir, &["rev-parse", "HEAD"]),
        tracked_files: Some(copied),
    };
    let mut disclosures = vec![
        "Each sample restores the edit targets and resyncs (unmeasured) first, so every sample starts from the same files and an up-to-date index.".to_string(),
        "cold_full_index clears .tokensave before each sample; the OS page cache is not dropped. The sync scenarios are warm: they reuse the last cold index.".to_string(),
        format!("Edit targets: {}. Picked as the largest files with an edit template unless --edit-file is given.", relative_targets.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")),
    ];
    disclosures.push(if config.profile {
        "Phase breakdown from tokensave-core's profiler in light mode; profiling overhead is included in wall time. Run with --profile off for wall time without it.".to_string()
    } else {
        "Profiling off: no phase breakdown, wall time without profiler overhead.".to_string()
    });
    disclosures.push(if peak_supported {
        "Peak RSS is this process's VmHWM, reset before each sample through /proc/self/clear_refs; extraction runs in-process, so it covers the whole operation.".to_string()
    } else {
        "Peak RSS is unavailable on this platform (needs Linux /proc/self/clear_refs).".to_string()
    });
    let manifest = build_manifest(
        "resolution",
        native_execution(),
        db_info.0,
        db_info.1,
        &config.cpu_usage,
        "warm-os",
        None,
        config.warmup,
        runs,
        vec![dataset],
        disclosures,
    );

    let passed = errors.is_empty();
    Ok(ResolutionBenchResult {
        manifest,
        project_name: project_name.to_string(),
        profile_mode: if config.profile { "light" } else { "off" }.to_string(),
        files: graph.0,
        nodes: graph.1,
        edges: graph.2,
        edit_targets: relative_targets
            .iter()
            .map(|p| p.display().to_string())
            .collect(),
        scenarios,
        errors,
        passed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokensave_core::profile::SeriesSnapshot;

    fn series(count: u64, sum_us: u64, exclusive_us: u64, returned: u64) -> SeriesSnapshot {
        SeriesSnapshot {
            count,
            sum_us,
            exclusive_sum_us: exclusive_us,
            rows_returned: returned,
            ..SeriesSnapshot::default()
        }
    }

    #[test]
    fn edits_are_comment_only_or_one_declaration() {
        let rs = template_for(Path::new("src/lib.rs")).unwrap();
        assert_eq!(edit_suffix(rs, false, 3), "\n// tokensave-bench-edit 3\n");
        assert_eq!(
            edit_suffix(rs, true, 3),
            "\n// tokensave-bench-edit\npub fn tokensave_bench_edit_3() {}\n"
        );
        let py = template_for(Path::new("a/b.py")).unwrap();
        assert!(edit_suffix(py, true, 0).contains("def tokensave_bench_edit_0():\n    pass"));
        assert!(template_for(Path::new("Main.java")).is_none());
        assert!(template_for(Path::new("Makefile")).is_none());
    }

    #[test]
    fn targets_are_the_largest_editable_files_in_path_order() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("src/nested")).unwrap();
        std::fs::create_dir_all(root.join(".tokensave")).unwrap();
        std::fs::write(root.join("src/big.rs"), "x".repeat(300)).unwrap();
        std::fs::write(root.join("src/nested/b.ts"), "x".repeat(100)).unwrap();
        std::fs::write(root.join("src/a.ts"), "x".repeat(100)).unwrap();
        std::fs::write(root.join("README.md"), "x".repeat(1000)).unwrap();
        std::fs::write(root.join(".tokensave/huge.rs"), "x".repeat(5000)).unwrap();
        assert_eq!(
            select_edit_targets(root, 2),
            vec![PathBuf::from("src/big.rs"), PathBuf::from("src/a.ts")]
        );
        assert_eq!(select_edit_targets(root, 10).len(), 3);
    }

    #[test]
    fn phases_aggregate_per_run_and_count_absent_runs_as_zero() {
        let mut agg = PhaseAggregator::default();
        let mut a = Snapshot::new();
        a.insert("resolve.match".into(), series(2, 100, 80, 10));
        a.insert("db.unused".into(), SeriesSnapshot::default());
        agg.add(&a);
        let mut b = Snapshot::new();
        b.insert("resolve.match".into(), series(2, 300, 240, 30));
        b.insert("resolve.invalidate".into(), series(1, 50, 50, 5));
        agg.add(&b);
        agg.add(&Snapshot::new());

        let stats = agg.stats();
        assert_eq!(stats.len(), 2, "empty series are dropped: {stats:?}");
        let invalidate = stats
            .iter()
            .find(|s| s.name == "resolve.invalidate")
            .unwrap();
        assert_eq!(invalidate.runs_present, 1);
        assert_eq!(
            invalidate.inclusive_p50_us, 0.0,
            "absent in two of three runs"
        );
        let matched = stats.iter().find(|s| s.name == "resolve.match").unwrap();
        assert_eq!(matched.runs_present, 2);
        assert_eq!(matched.inclusive_p50_us, 100.0);
        assert_eq!(matched.rows_returned_p50, 10.0);
    }

    #[test]
    fn peak_rss_is_readable_where_supported() {
        if reset_peak_rss() {
            assert!(read_peak_rss_bytes().unwrap() > 0);
        }
    }
}
