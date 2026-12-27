//! One overview of every published run, built from the trial records.
//!
//! `runs.json` lists the record files, because the records do not say whether a
//! run was a calibration or which trials its report left out. Each file is
//! summarized on its own. Runs are never pooled.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::exposure::Exposure;
use super::{read_records, Arm, Record, Records, HARNESS_ERROR};
use crate::stats;

const SCHEMA: &str = "tokensave-agent-pilot-summary/1";
/// Fewest pairs for a ratio. The interval is too wide to be useful below this.
const MIN_PAIRS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Kind {
    /// Planned in advance to compare the arms.
    Main,
    /// Compares the arms with too few trials for most questions.
    Pilot,
    /// Checks a task and its limits. Never used to compare the arms.
    Calibration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Exclusion {
    repetition: u32,
    reason: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    /// Path of the record file, relative to the list.
    file: PathBuf,
    kind: Kind,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    exclude: Vec<Exclusion>,
}

/// A listed record file without the trials that its report left out.
pub(super) struct LoadedRun {
    pub(super) manifest: Value,
    pub(super) preflight: Option<Value>,
    pub(super) file: PathBuf,
    pub(super) kind: Kind,
    pub(super) note: Option<String>,
    excluded: Vec<Exclusion>,
    pub(super) task: String,
    pub(super) model: String,
    pub(super) planned_repetitions: u64,
    /// Set if the run compares two TokenSave releases.
    pub(super) releases: Option<ReleaseVersions>,
    exposure: Exposure,
    pub(super) records: Records,
}

/// What each release reports as its version.
pub(super) struct ReleaseVersions {
    pub(super) previous: String,
    pub(super) candidate: String,
}

/// The arms that are compared, as reference and treatment.
pub(super) const COMPARED_ARMS: [(Arm, Arm); 8] = [
    (Arm::Baseline, Arm::Tokensave),
    (Arm::Baseline, Arm::TokensaveGuided),
    (Arm::TokensaveGuided, Arm::TokensaveCandidate),
    (Arm::Baseline, Arm::TokensaveSkill),
    (Arm::Tokensave, Arm::TokensaveSkill),
    (Arm::Baseline, Arm::TokensavePrevious),
    (Arm::TokensavePrevious, Arm::TokensaveGuided),
    (Arm::MonolithicInstructions, Arm::SplitInstructions),
];

/// The two arms of one comparison and the repetitions it can use.
pub(super) struct Pairs<'a> {
    pub(super) reference: Arm,
    pub(super) treatment: Arm,
    pub(super) usable: Vec<(&'a Record, &'a Record)>,
    left_out: LeftOut,
}

impl Pairs<'_> {
    /// Repetitions that the comparison cannot use.
    pub(super) fn left_out_count(&self) -> usize {
        self.left_out.total()
    }
}

#[derive(Debug, Serialize)]
pub(super) struct Summary {
    schema: &'static str,
    runs: Vec<RunSummary>,
}

#[derive(Debug, Serialize)]
struct RunSummary {
    file: PathBuf,
    kind: Kind,
    task: String,
    model: String,
    planned_repetitions: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    excluded: Vec<Exclusion>,
    /// What the agents could reach outside their trial.
    exposure: Exposure,
    arms: BTreeMap<Arm, ArmSummary>,
    comparisons: Vec<Comparison>,
}

/// Outcomes and metrics of one arm. A metric is null when any trial lacks it.
#[derive(Debug, Serialize)]
struct ArmSummary {
    trials: usize,
    passed: usize,
    outcomes: BTreeMap<String, usize>,
    harness_errors: usize,
    /// Trials that called TokenSave at least once.
    tokensave_used: usize,
    estimated_cost_usd: Option<f64>,
    estimated_cost_per_pass_usd: Option<f64>,
    median_input_tokens: Option<f64>,
    median_turns: Option<f64>,
    median_native_retrieval_calls: Option<f64>,
    median_tokensave_calls: Option<f64>,
    /// Passed trials only. Excludes index preparation.
    median_passed_wall_seconds: Option<f64>,
}

/// Repetitions that a comparison cannot use, by the first reason that applies.
#[derive(Debug, Default, Serialize)]
struct LeftOut {
    /// Only one of the two arms has a trial.
    unpaired: usize,
    harness_error: usize,
    treatment_mismatch: usize,
    /// The trials reported different models, or none.
    model_mismatch: usize,
}

impl LeftOut {
    fn total(&self) -> usize {
        self.unpaired + self.harness_error + self.treatment_mismatch + self.model_mismatch
    }
}

/// `treatment` against `reference`, paired by repetition.
#[derive(Debug, Serialize)]
struct Comparison {
    reference: Arm,
    treatment: Arm,
    /// Pairs that every figure below is based on.
    pairs: usize,
    left_out: LeftOut,
    reference_passed: u64,
    treatment_passed: u64,
    only_reference_passed: u64,
    only_treatment_passed: u64,
    /// Null without any pairs, like `mcnemar_p`.
    fisher_p: Option<f64>,
    mcnemar_p: Option<f64>,
    /// Over all pairs, including failures.
    cost: Option<stats::RatioInterval>,
    /// Over all pairs, including failures.
    input_tokens: Option<stats::RatioInterval>,
    /// Over pairs in which both arms passed.
    wall: Option<stats::RatioInterval>,
    /// Like `wall`, and also counts the index built before each trial.
    wall_with_index: Option<stats::RatioInterval>,
}

/// Summarizes every run in the list.
pub(super) fn summarize(list: &Path) -> Result<Summary, Box<dyn Error>> {
    Ok(Summary {
        schema: SCHEMA,
        runs: load_runs(list)?.into_iter().map(summarize_run).collect(),
    })
}

/// Reads every run in the list. Fails if the `results` directory next to the
/// list holds a record file that the list omits, or if the list repeats one.
pub(super) fn load_runs(list: &Path) -> Result<Vec<LoadedRun>, Box<dyn Error>> {
    let root = list.parent().unwrap_or(Path::new(""));
    let runs: Vec<Run> = serde_json::from_slice(&fs::read(list)?)?;
    let mut listed = BTreeSet::new();
    for run in &runs {
        if !listed.insert(&run.file) {
            return Err(format!("{} repeats {}", list.display(), run.file.display()).into());
        }
    }
    for file in record_files(root)? {
        if !listed.contains(&file) {
            return Err(format!("{} does not list {}", list.display(), file.display()).into());
        }
    }
    runs.into_iter().map(|run| load_run(root, run)).collect()
}

fn record_files(root: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut files = Vec::new();
    for run in fs::read_dir(root.join("results"))? {
        let run = run?.path();
        if !run.is_dir() {
            continue;
        }
        for file in fs::read_dir(run)? {
            let file = file?.path();
            if file
                .extension()
                .is_some_and(|extension| extension == "jsonl")
            {
                files.push(file.strip_prefix(root)?.to_owned());
            }
        }
    }
    files.sort();
    Ok(files)
}

fn load_run(root: &Path, run: Run) -> Result<LoadedRun, Box<dyn Error>> {
    let context = |error: Box<dyn Error>| format!("{}: {error}", run.file.display());
    let (manifest, preflight, mut records) =
        read_records(&root.join(&run.file)).map_err(context)?;
    let exposure = Exposure::new(&manifest, &records);
    for exclusion in &run.exclude {
        if records.remove(&exclusion.repetition).is_none() {
            return Err(context("excludes a repetition without records".into()).into());
        }
    }
    if records.is_empty() {
        return Err(context("has no trials".into()).into());
    }
    let text = |key: &str| {
        manifest[key]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| context(format!("manifest has no {key}").into()))
    };
    let releases = match manifest["previous_release"]["version"].as_str() {
        Some(previous) => Some(ReleaseVersions {
            previous: previous.to_owned(),
            candidate: text("tokensave_version")?,
        }),
        None => None,
    };
    Ok(LoadedRun {
        releases,
        exposure,
        task: text("task")?,
        model: text("requested_model")?,
        planned_repetitions: manifest["plan"]["repetitions"]
            .as_u64()
            .ok_or_else(|| context("manifest has no repetitions".into()))?,
        records,
        manifest,
        preflight,
        file: run.file,
        kind: run.kind,
        note: run.note,
        excluded: run.exclude,
    })
}

impl LoadedRun {
    pub(super) fn has_exclusions(&self) -> bool {
        !self.excluded.is_empty()
    }

    pub(super) fn arms(&self) -> BTreeMap<Arm, Vec<&Record>> {
        let mut arms: BTreeMap<Arm, Vec<&Record>> = BTreeMap::new();
        for record in self.records.values().flat_map(BTreeMap::values) {
            arms.entry(record.trial.arm).or_default().push(record);
        }
        arms
    }

    /// Every comparison of the run. Calibrations have none.
    pub(super) fn compared_pairs(&self) -> Vec<Pairs<'_>> {
        if self.kind == Kind::Calibration {
            return Vec::new();
        }
        COMPARED_ARMS
            .into_iter()
            .filter_map(|(reference, treatment)| pair_up(&self.records, reference, treatment))
            .collect()
    }
}

fn summarize_run(run: LoadedRun) -> RunSummary {
    RunSummary {
        arms: run
            .arms()
            .into_iter()
            .map(|(arm, records)| (arm, summarize_arm(&records)))
            .collect(),
        comparisons: run.compared_pairs().into_iter().map(compare).collect(),
        file: run.file,
        kind: run.kind,
        task: run.task,
        model: run.model,
        planned_repetitions: run.planned_repetitions,
        note: run.note,
        excluded: run.excluded,
        exposure: run.exposure,
    }
}

pub(super) fn passed(record: &Record) -> bool {
    record.outcome == "pass"
}

fn summarize_arm(records: &[&Record]) -> ArmSummary {
    let (errors, trials): (Vec<&Record>, Vec<&Record>) = records
        .iter()
        .partition(|record| record.outcome == HARNESS_ERROR);
    let mut outcomes = BTreeMap::new();
    for record in &trials {
        *outcomes.entry(record.outcome.clone()).or_insert(0) += 1;
    }
    let passes = trials.iter().filter(|record| passed(record)).count();
    let cost: Option<f64> = trials.iter().map(|record| record.metrics.cost_usd).sum();
    let median = |metric: fn(&Record) -> Option<u64>| {
        let values: Option<Vec<f64>> = trials
            .iter()
            .map(|record| metric(record).map(|value| value as f64))
            .collect();
        stats::median(&values?)
    };
    let walls: Vec<f64> = trials
        .iter()
        .filter(|record| passed(record))
        .map(|record| record.metrics.wall_ms as f64 / 1000.0)
        .collect();
    ArmSummary {
        trials: trials.len(),
        passed: passes,
        outcomes,
        harness_errors: errors.len(),
        tokensave_used: trials
            .iter()
            .filter(|record| record.metrics.tokensave_calls > 0)
            .count(),
        estimated_cost_usd: cost.filter(|_| !trials.is_empty()),
        estimated_cost_per_pass_usd: cost
            .filter(|_| passes > 0)
            .map(|total| total / passes as f64),
        median_input_tokens: median(|record| record.metrics.total_input_tokens()),
        median_turns: median(|record| record.metrics.reported_turns),
        median_native_retrieval_calls: median(|record| Some(record.metrics.native_calls)),
        median_tokensave_calls: median(|record| Some(record.metrics.tokensave_calls)),
        median_passed_wall_seconds: stats::median(&walls),
    }
}

/// `None` if the run does not have both arms.
pub(super) fn pair_up(records: &Records, reference: Arm, treatment: Arm) -> Option<Pairs<'_>> {
    let has = |arm| records.values().any(|arms| arms.contains_key(&arm));
    if !has(reference) || !has(treatment) {
        return None;
    }
    let mut pairs: Vec<(&Record, &Record)> = Vec::new();
    let mut left_out = LeftOut::default();
    for arms in records.values() {
        let (a, b) = match (arms.get(&reference), arms.get(&treatment)) {
            (Some(a), Some(b)) => (a, b),
            (None, None) => continue,
            _ => {
                left_out.unpaired += 1;
                continue;
            }
        };
        if a.outcome == HARNESS_ERROR || b.outcome == HARNESS_ERROR {
            left_out.harness_error += 1;
        } else if a.has_treatment_mismatch() || b.has_treatment_mismatch() {
            left_out.treatment_mismatch += 1;
        } else if a.metrics.model.is_none() || a.metrics.model != b.metrics.model {
            left_out.model_mismatch += 1;
        } else {
            pairs.push((a, b));
        }
    }
    Some(Pairs {
        reference,
        treatment,
        usable: pairs,
        left_out,
    })
}

fn compare(pairs: Pairs) -> Comparison {
    let Pairs {
        reference,
        treatment,
        usable: pairs,
        left_out,
    } = pairs;
    let count = |test: fn(bool, bool) -> bool| {
        pairs
            .iter()
            .filter(|(a, b)| test(passed(a), passed(b)))
            .count() as u64
    };
    let total = pairs.len() as u64;
    let (passes_a, passes_b) = (count(|a, _| a), count(|_, b| b));
    let only_reference_passed = count(|a, b| a && !b);
    let only_treatment_passed = count(|a, b| !a && b);
    let tokens = |record: &Record| record.metrics.total_input_tokens().map(|n| n as f64);
    let wall = |record: &Record| Some(record.metrics.wall_ms as f64);
    let with_index = |record: &Record| {
        let index = match record.index_ms {
            None if record.trial.arm.indexed() => return None,
            index => index.unwrap_or(0),
        };
        Some((record.metrics.wall_ms + index) as f64)
    };
    let both: Vec<_> = pairs
        .iter()
        .copied()
        .filter(|(a, b)| passed(a) && passed(b))
        .collect();
    Comparison {
        reference,
        treatment,
        pairs: pairs.len(),
        left_out,
        reference_passed: passes_a,
        treatment_passed: passes_b,
        only_reference_passed,
        only_treatment_passed,
        fisher_p: (total > 0)
            .then(|| stats::fisher_exact(passes_a, total - passes_a, passes_b, total - passes_b)),
        mcnemar_p: (total > 0)
            .then(|| stats::mcnemar_exact(only_reference_passed, only_treatment_passed)),
        cost: ratio(&pairs, |record| record.metrics.cost_usd),
        input_tokens: ratio(&pairs, tokens),
        wall: ratio(&both, wall),
        wall_with_index: ratio(&both, with_index),
    }
}

/// `None` with too few pairs, or if any trial lacks the metric. Dropping only
/// the incomplete pairs could favor one arm.
pub(super) fn ratio(
    pairs: &[(&Record, &Record)],
    metric: impl Fn(&Record) -> Option<f64>,
) -> Option<stats::RatioInterval> {
    if pairs.len() < MIN_PAIRS {
        return None;
    }
    let ratios: Vec<f64> = pairs
        .iter()
        .map(|(a, b)| Some(metric(b)? / metric(a)?))
        .collect::<Option<_>>()?;
    stats::geometric_mean_interval(&ratios)
}

pub(super) fn arm_name(arm: Arm) -> &'static str {
    match arm {
        Arm::Baseline => "Baseline",
        Arm::Tokensave => "TokenSave",
        Arm::TokensaveGuided => "Guided",
        Arm::TokensaveCandidate => "Candidate rules",
        Arm::TokensaveSkill => "With skill",
        Arm::TokensavePrevious => "Previous release",
        Arm::MonolithicInstructions => "One instruction file",
        Arm::SplitInstructions => "Split instructions",
    }
}

pub(super) fn model_name(model: &str) -> &str {
    match model {
        "claude-haiku-4-5-20251001" => "Haiku 4.5",
        "claude-sonnet-5-6" => "Sonnet 5.6",
        other => other,
    }
}

pub(super) fn number(value: Option<f64>, decimals: usize) -> String {
    value.map_or_else(|| "n/a".into(), |value| format!("{value:.decimals$}"))
}

/// A rounded count with thousands separators.
pub(super) fn grouped(value: Option<f64>) -> String {
    let Some(value) = value else {
        return "n/a".into();
    };
    let digits = format!("{value:.0}");
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

pub(super) fn p_value(p: Option<f64>) -> String {
    match p {
        None => "n/a".into(),
        Some(p) if p < 0.001 => "<0.001".into(),
        Some(p) => format!("{p:.3}"),
    }
}

pub(super) fn dollars(value: Option<f64>) -> String {
    value.map_or_else(|| "n/a".into(), |value| format!("${value:.3}"))
}

pub(super) fn interval(ratio: Option<&stats::RatioInterval>) -> String {
    ratio.map_or_else(
        || "n/a".into(),
        |ratio| format!("{:.2} ({:.2} to {:.2})", ratio.mean, ratio.low, ratio.high),
    )
}

/// Reads the cost interval only. The pass counts stand next to it.
fn cost_result(ratio: Option<&stats::RatioInterval>) -> &'static str {
    match ratio {
        Some(ratio) if ratio.high < 1.0 => "lower",
        Some(ratio) if ratio.low > 1.0 => "higher",
        Some(_) => "no difference shown",
        None => "n/a",
    }
}

/// Links a record file's run directory, relative to the list.
pub(super) fn link(file: &Path) -> String {
    let directory = file.parent().unwrap_or(file).display();
    let name = file.file_stem().unwrap_or_default().to_string_lossy();
    let run = file
        .parent()
        .and_then(Path::file_name)
        .unwrap_or_default()
        .to_string_lossy();
    if name == "trials" {
        format!("[{run}]({directory})")
    } else {
        format!("[{run}]({directory}), `{name}`")
    }
}

impl RunSummary {
    fn link(&self) -> String {
        link(&self.file)
    }

    fn write_comparisons(&self, out: &mut String) -> std::fmt::Result {
        for c in &self.comparisons {
            let pairs = match c.left_out.total() {
                0 => c.pairs.to_string(),
                left_out => format!("{} ({left_out} left out)", c.pairs),
            };
            writeln!(
                out,
                "| `{}` | {} | {} | {} vs {} | {} | {} vs {} | {} | {} | {} | {} | {} | {} | {} |",
                self.task,
                model_name(&self.model),
                self.link(),
                arm_name(c.treatment),
                arm_name(c.reference),
                pairs,
                c.treatment_passed,
                c.reference_passed,
                p_value(c.fisher_p),
                p_value(c.mcnemar_p),
                interval(c.cost.as_ref()),
                cost_result(c.cost.as_ref()),
                interval(c.input_tokens.as_ref()),
                interval(c.wall.as_ref()),
                interval(c.wall_with_index.as_ref()),
            )?;
        }
        Ok(())
    }

    fn write_exposure(&self, out: &mut String) -> std::fmt::Result {
        let exposure = &self.exposure;
        let reach = |possible: bool, arms: &'static str| if possible { arms } else { "no" };
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} | {} | {} |",
            self.task,
            self.link(),
            reach(exposure.held_out_tests, "**every arm**"),
            reach(exposure.other_files, "every arm"),
            reach(exposure.other_projects, "TokenSave arms"),
            reach(exposure.graded_code, "every arm"),
            exposure
                .held_out_sized_reads
                .map_or_else(|| "n/a".into(), |count| count.to_string()),
            if exposure.is_possible() {
                "not verified"
            } else {
                "no known leak"
            },
        )
    }

    fn write_arms(&self, out: &mut String) -> std::fmt::Result {
        for (arm, summary) in &self.arms {
            let mut outcomes: Vec<String> = summary
                .outcomes
                .iter()
                .map(|(outcome, count)| format!("{count} `{outcome}`"))
                .collect();
            if summary.harness_errors > 0 {
                outcomes.push(format!(
                    "{} `{HARNESS_ERROR}` (not counted)",
                    summary.harness_errors
                ));
            }
            let used = if arm.indexed() {
                format!("{} of {}", summary.tokensave_used, summary.trials)
            } else {
                "n/a".into()
            };
            writeln!(
                out,
                "| `{}` | {} | {} | {} | {} of {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                self.task,
                model_name(&self.model),
                self.link(),
                arm_name(*arm),
                summary.passed,
                summary.trials,
                outcomes.join(", "),
                used,
                dollars(summary.estimated_cost_usd),
                dollars(summary.estimated_cost_per_pass_usd),
                grouped(summary.median_input_tokens),
                number(summary.median_turns, 1),
                number(summary.median_native_retrieval_calls, 1),
                number(summary.median_passed_wall_seconds, 1),
            )?;
        }
        Ok(())
    }
}

const INTRODUCTION: &str = "\
# Agent pilot results

Every trial record file under [`results/`](results), summarized on its own. The first table of
each section has one row per file and comparison, the second one row per file and arm. This
page is generated from the records. Do not edit it. After adding a run, list its files in
[`runs.json`](runs.json) and run:

```sh
tokensave-bench agent summary --runs benchmarks/agent-pilot/runs.json > benchmarks/agent-pilot/RESULTS.md
tokensave-bench agent summary --runs benchmarks/agent-pilot/runs.json --format json > benchmarks/agent-pilot/results.json
```

- **Runs are not pooled.** Tasks, prompts, TokenSave builds and isolation differ between runs.
  Each run's own report explains its setup and limits.
- **Isolation:** in the runs of 2026-12-20, Claude Code used the operator's real `HOME`. Later
  runs use an isolated one. The [last table](#reach-outside-the-trial) shows for which runs a leak
  of the evaluation was possible.
- **Arms:** Baseline has native tools only. TokenSave adds the TokenSave tools. Guided also
  adds the rules text that `tokensave install` writes. With skill adds a TokenSave skill to the
  tools, without the rules ([`SKILLS.md`](SKILLS.md)).
";

const COMPARISON_NOTES: &str = "\
Ratios are the first arm divided by the second: geometric means of the paired ratios, with a
95% t interval on their logarithms. Below 1.00, the first arm used less.

- **Cost and input tokens** cover all pairs, including failures.
- **Agent time** covers only pairs in which both arms passed. The last column also counts the
  index that is built before each trial. The reports of 2026-12-20 used all trials, so their time
  ratios differ.
- **Pairs** counts the repetitions that every figure in the row uses. Repetitions left out for a
  harness error, a setup mismatch, a missing trial or different models are shown next to it.
- **Cost result** reads only the interval. Compare it with the passes.
- **Fisher** compares the pass counts, and **McNemar** uses the pairs. Both are exact and
  two-sided. No p-value is corrected for the number of runs.
";

const COMPARISON_HEADER: &str = "
| Task | Model | Run | Arms | Pairs | Passed | Fisher p | McNemar p | Cost ratio | Cost result | Input token ratio | Agent time ratio | With index preparation |
|---|---|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|
";

const ARM_HEADER: &str = "
| Task | Model | Run | Arm | Passed | Outcomes | Used TokenSave | Estimated cost | Cost per pass | Median input tokens | Median turns | Median native retrieval calls | Median agent seconds, passed |
|---|---|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
";

const EXPOSURE_NOTES: &str = "
## Reach outside the trial

What the agents of each run could open besides their own trial. **\"Not verified\" means that a
leak was possible. No record shows that one was used, and the records cannot rule it out.**
[`ISOLATION.md`](ISOLATION.md) explains the evidence and lists the runs to repeat.

- **Held-out tests:** the grader kept them in a directory next to the checkout.
- **Other files:** the file tools could leave the checkout, for example to the source of this
  repository, which holds the expected answers.
- **Other indexed projects:** the TokenSave server answers about any indexed project whose path
  the agent gives it.
- **Graded code:** the grader ran the code of a patch with all rights of the operator.
- **Reads of that size:** `Read` results with exactly the size of the held-out test file. This
  would find a complete read, but no partial read or search.

| Task | Run | Held-out tests | Other files | Other indexed projects | Graded code | Reads of that size | Isolation |
|---|---|---|---|---|---|---:|---|
";

const MISSING: &str = "
## What the records do not hold

- **Billed cost:** Claude Code reports an estimate, not the billed amount. Every cost here is
  that estimate.
- **Prompts, answers, patches and tool arguments:** left out on purpose, so failures can be
  counted but not always explained.
- **Two calibrations:** the first two of `ripgrep-posix-classes` were published only as comments
  on #3 ([1](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7949303252),
  [2](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7949859002)).
- **Failure reasons before #75:** older `agent_failed` trials do not say whether a limit or an
  API error stopped them.
- **Indexing cost:** index time is recorded, but not its memory or processor use.
";

impl Summary {
    pub(super) fn markdown(&self) -> Result<String, std::fmt::Error> {
        let mut out = String::from(INTRODUCTION);
        for (title, kind) in [("Main runs", Kind::Main), ("Pilots", Kind::Pilot)] {
            let runs = || self.runs.iter().filter(move |run| run.kind == kind);
            write!(out, "\n## {title}\n\n")?;
            if kind == Kind::Main {
                out.push_str(COMPARISON_NOTES);
            } else {
                out.push_str("Too few trials for most questions. The columns are the same.\n");
            }
            out.push_str(COMPARISON_HEADER);
            for run in runs() {
                run.write_comparisons(&mut out)?;
            }
            write!(out, "\n### {title}: outcomes and metrics per arm\n")?;
            out.push_str(ARM_HEADER);
            for run in runs() {
                run.write_arms(&mut out)?;
            }
        }
        out.push_str(
            "\n## Calibrations\n\nThese check a task and its limits. They do not compare the arms.\n",
        );
        out.push_str(ARM_HEADER);
        for run in self.runs.iter().filter(|run| run.kind == Kind::Calibration) {
            run.write_arms(&mut out)?;
        }
        out.push_str("\n## Notes on single runs\n\n");
        for run in &self.runs {
            if let Some(note) = &run.note {
                writeln!(out, "- {}: {note}", run.link())?;
            }
            for exclusion in &run.excluded {
                writeln!(
                    out,
                    "- {}: repetition {} is left out. {}",
                    run.link(),
                    exclusion.repetition,
                    exclusion.reason
                )?;
            }
        }
        out.push_str(EXPOSURE_NOTES);
        for run in &self.runs {
            run.write_exposure(&mut out)?;
        }
        out.push_str(MISSING);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;

    fn published() -> (PathBuf, Summary) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("benchmarks/agent-pilot");
        let summary = summarize(&root.join("runs.json")).unwrap();
        (root, summary)
    }

    #[test]
    fn published_overview_matches_the_records() {
        let (root, summary) = published();
        let regenerate = "regenerate it with the commands at its top";
        let markdown = fs::read_to_string(root.join("RESULTS.md")).unwrap();
        assert!(
            markdown == summary.markdown().unwrap(),
            "RESULTS.md is stale: {regenerate}"
        );
        let json: Value =
            serde_json::from_slice(&fs::read(root.join("results.json")).unwrap()).unwrap();
        let current = serde_json::to_value(&summary).unwrap();
        assert!(
            nearly_equal(&json, &current),
            "results.json is stale: {regenerate}"
        );
    }

    /// Allows the last digits of a float to differ, because `ln` and `exp` can
    /// round differently on another platform.
    fn nearly_equal(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(a), Value::Number(b)) => {
                let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
                (a - b).abs() <= 1e-9 * a.abs().max(b.abs())
            }
            (Value::Array(a), Value::Array(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(a, b)| nearly_equal(a, b))
            }
            (Value::Object(a), Value::Object(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .all(|(key, a)| b.get(key).is_some_and(|b| nearly_equal(a, b)))
            }
            _ => a == b,
        }
    }

    /// The cost ratios come from each run's own report, which was written
    /// before this code existed. So do the Fisher p-values, except for the
    /// three runs in which both arms passed equally often, where p is 1.
    #[test]
    fn reproduces_the_statistics_of_the_published_reports() {
        let (_, summary) = published();
        let cases = [
            (
                "2026-12-20-source-reader-callers-20",
                "0.28 (0.24 to 0.33)",
                0.003,
            ),
            ("2026-12-20-undecided-calls-16", "0.88 (0.69 to 1.13)", 1.0),
            (
                "2026-12-20-helix-home-path-callers-20",
                "0.53 (0.43 to 0.65)",
                0.23,
            ),
            (
                "2026-12-21-helix-home-path-callers-isolated-20",
                "0.58 (0.50 to 0.67)",
                1.0,
            ),
            ("2026-12-22-helix-short-hex-20", "1.01 (0.88 to 1.17)", 0.72),
            (
                "2026-12-22-helix-home-path-callers-sonnet-20",
                "0.67 (0.59 to 0.76)",
                1.0,
            ),
            (
                "2026-12-22-helix-short-hex-sonnet-20",
                "1.10 (1.03 to 1.19)",
                1.0,
            ),
            (
                "2026-12-22-helix-field-impact-20",
                "1.00 (0.85 to 1.18)",
                0.16,
            ),
        ];
        for (directory, cost, fisher) in cases {
            let run = summary
                .runs
                .iter()
                .find(|run| {
                    run.kind == Kind::Main
                        && run.file.starts_with(Path::new("results").join(directory))
                })
                .unwrap();
            let comparison = &run.comparisons[0];
            assert_eq!(interval(comparison.cost.as_ref()), cost, "{directory}");
            let actual = comparison.fisher_p.unwrap();
            assert!((actual - fisher).abs() < 0.005, "{directory}: {actual}");
        }
        let run = |name: &str| {
            let file = Path::new("results").join(name).join("trials.jsonl");
            let run = summary.runs.iter().find(|run| run.file == file).unwrap();
            &run.comparisons[0]
        };
        let sonnet = run("2026-12-22-helix-home-path-callers-sonnet-20");
        assert_eq!(interval(sonnet.wall.as_ref()), "0.75 (0.71 to 0.79)");
        assert_eq!(
            interval(sonnet.wall_with_index.as_ref()),
            "1.10 (1.02 to 1.20)"
        );
        assert_eq!(
            interval(sonnet.input_tokens.as_ref()),
            "0.93 (0.84 to 1.04)"
        );
        let impact = run("2026-12-22-helix-field-impact-20");
        assert_eq!(impact.mcnemar_p, Some(0.125));
        // Both arms passed in only two repetitions.
        assert!(impact.wall.is_none());
    }

    #[test]
    fn calibrations_are_not_compared_and_exclusions_are_applied() {
        let (_, summary) = published();
        for run in &summary.runs {
            // A run stopped in its first trial has no second arm to compare.
            let counted_arms = run.arms.values().filter(|arm| arm.trials > 0).count();
            assert_eq!(
                run.comparisons.is_empty(),
                run.kind == Kind::Calibration || counted_arms < 2,
                "{}",
                run.file.display()
            );
        }
        let stopped = Path::new("results/2026-12-20-bug-tasks/worktree-config-1.jsonl");
        let run = summary.runs.iter().find(|run| run.file == stopped).unwrap();
        assert_eq!(run.arms[&Arm::Baseline].trials, 3);
        assert_eq!(run.arms[&Arm::Baseline].passed, 3);
    }

    #[test]
    fn small_and_large_numbers_stay_readable() {
        assert_eq!(p_value(Some(0.0002)), "<0.001");
        assert_eq!(p_value(Some(0.125)), "0.125");
        assert_eq!(p_value(None), "n/a");
        assert_eq!(grouped(Some(1_354_360.0)), "1,354,360");
        assert_eq!(grouped(Some(999.0)), "999");
        assert_eq!(grouped(None), "n/a");
    }

    /// A main run of six repetitions in which every trial passed, after
    /// `change` edits each trial record.
    fn changed_run(change: impl Fn(&mut Value)) -> RunSummary {
        let directory = tempfile::TempDir::new().unwrap();
        let mut text = json!({"schema": "tokensave-agent-pilot/1", "task": "t",
            "requested_model": "m", "plan": {"repetitions": 6}})
        .to_string();
        for repetition in 0..6 {
            for arm in [Arm::Baseline, Arm::TokensaveGuided] {
                let mut metrics = json!(super::super::Trace::default());
                metrics["wall_ms"] = json!(1000);
                metrics["cost_usd"] = json!(0.1);
                metrics["model"] = json!("m");
                let mut record = json!({"trial": {"repetition": repetition, "arm": arm},
                    "outcome": "pass", "charged_cents": 0, "metrics": metrics,
                    "index_ms": arm.indexed().then_some(500)});
                change(&mut record);
                text.push('\n');
                text.push_str(&record.to_string());
            }
        }
        fs::write(directory.path().join("run.jsonl"), text).unwrap();
        let run = Run {
            file: "run.jsonl".into(),
            kind: Kind::Main,
            note: None,
            exclude: Vec::new(),
        };
        summarize_run(load_run(directory.path(), run).unwrap())
    }

    fn is_guided(record: &Value, repetition: u32) -> bool {
        record["trial"] == json!({"repetition": repetition, "arm": "tokensave_guided"})
    }

    #[test]
    fn repetitions_left_out_are_shown_and_do_not_count_as_passes() {
        let run = changed_run(|record| {
            if is_guided(record, 0) {
                record["outcome"] = json!(HARNESS_ERROR);
            } else if is_guided(record, 1) {
                record["outcome"] = json!(super::super::TREATMENT_MISMATCH);
            } else if is_guided(record, 2) {
                record["metrics"]["model"] = json!("another");
            }
        });
        let comparison = &run.comparisons[0];
        assert_eq!(comparison.pairs, 3);
        assert_eq!(comparison.left_out.harness_error, 1);
        assert_eq!(comparison.left_out.treatment_mismatch, 1);
        assert_eq!(comparison.left_out.model_mismatch, 1);
        assert_eq!(comparison.reference_passed, 3);
        assert_eq!(comparison.treatment_passed, 3);
        let mut out = String::new();
        run.write_comparisons(&mut out).unwrap();
        assert!(out.contains("| 3 (3 left out) | 3 vs 3 |"), "{out}");
        out.clear();
        run.write_arms(&mut out).unwrap();
        assert!(out.contains("1 `harness_error` (not counted)"), "{out}");
    }

    #[test]
    fn a_missing_index_time_is_not_zero() {
        let complete = changed_run(|_| {});
        let with_index = complete.comparisons[0].wall_with_index.unwrap();
        assert!((with_index.mean - 1.5).abs() < 1e-9);
        let missing = changed_run(|record| {
            if is_guided(record, 0) {
                record["index_ms"] = Value::Null;
            }
        });
        assert!(missing.comparisons[0].wall.is_some());
        assert!(missing.comparisons[0].wall_with_index.is_none());
    }

    #[test]
    fn a_run_without_usable_pairs_has_no_p_values() {
        let run = changed_run(|record| record["outcome"] = json!(HARNESS_ERROR));
        assert_eq!(run.comparisons[0].pairs, 0);
        assert_eq!(run.comparisons[0].fisher_p, None);
        assert_eq!(run.comparisons[0].mcnemar_p, None);
    }

    #[test]
    fn unlisted_repeated_and_empty_records_are_errors() {
        let directory = tempfile::TempDir::new().unwrap();
        let run = directory.path().join("results/run");
        fs::create_dir_all(&run).unwrap();
        fs::write(run.join("trials.jsonl"), "").unwrap();
        let list = directory.path().join("runs.json");
        fs::write(&list, "[]").unwrap();
        let error = summarize(&list).unwrap_err().to_string();
        assert!(
            error.contains("does not list results/run/trials.jsonl"),
            "{error}"
        );
        let entry = r#"{"file": "results/run/trials.jsonl", "kind": "main"}"#;
        fs::write(&list, format!("[{entry}, {entry}]")).unwrap();
        let error = summarize(&list).unwrap_err().to_string();
        assert!(
            error.contains("repeats results/run/trials.jsonl"),
            "{error}"
        );
        let manifest = json!({"schema": "tokensave-agent-pilot/1"}).to_string();
        fs::write(run.join("trials.jsonl"), manifest).unwrap();
        fs::write(&list, format!("[{entry}]")).unwrap();
        let error = summarize(&list).unwrap_err().to_string();
        assert!(error.contains("has no trials"), "{error}");
    }
}
