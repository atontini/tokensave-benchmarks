//! Compare profiling modes using warm workloads in independent processes.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use clap::Args;
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::isolation::IsolatedEnv;
use crate::stats::{median, shuffle};

const MODES: [&str; 3] = ["off", "light", "detailed"];

#[derive(Args)]
pub struct ProfileArgs {
    /// Path to the built db_workloads benchmark binary.
    #[arg(long)]
    binary: PathBuf,
    #[arg(long)]
    project: PathBuf,
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u32).range(2..))]
    repetitions: u32,
    #[arg(long, default_value_t = 1000, value_parser = clap::value_parser!(u32).range(100..))]
    iterations: u32,
    #[arg(long, default_value_t = 754)]
    seed: u64,
}

#[derive(Deserialize)]
struct Run {
    passed: bool,
    config: Config,
    dataset: Dataset,
    workloads: Vec<Workload>,
}

#[derive(Deserialize)]
struct Config {
    profiling: String,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Dataset {
    files: u64,
    nodes: u64,
    edges: u64,
}

#[derive(Deserialize)]
struct Workload {
    name: String,
    p50_us: f64,
    fingerprints: Value,
}

pub async fn run(args: ProfileArgs) -> Result<(), String> {
    execute(args).await.map_err(|error| error.to_string())
}

async fn execute(args: ProfileArgs) -> Result<(), Box<dyn std::error::Error>> {
    let binary = args.binary.canonicalize()?;
    let project = args.project.canonicalize()?;
    fs::create_dir_all(&args.out)?;
    let mut schedule: Vec<_> = (0..args.repetitions)
        .flat_map(|rep| MODES.map(|mode| (rep, mode)))
        .collect();
    shuffle(&mut schedule, args.seed);
    let mut runs = Vec::with_capacity(schedule.len());
    for (rep, mode) in &schedule {
        let iso = IsolatedEnv::new("balanced")?;
        let report = iso.root().join("measurement.json");
        let mut command = Command::new(&binary);
        iso.configure_command(&mut command);
        command
            .current_dir(iso.root())
            .arg("--project")
            .arg(&project)
            .args(["--profile", mode])
            .args(["--iterations", &args.iterations.to_string()])
            .args(["--warmup", &(args.iterations / 10).to_string()])
            .args(["--index-runs", "3"])
            .arg("--out")
            .arg(&report);
        let status = tokio::time::timeout(
            Duration::from_secs(1800),
            tokio::process::Command::from(command)
                .kill_on_drop(true)
                .status(),
        )
        .await
        .map_err(|_| format!("trial {rep}/{mode} timed out"))??;
        if report.is_file() {
            fs::copy(&report, args.out.join(format!("{rep}-{mode}.json")))?;
        }
        if !status.success() {
            return Err(format!("trial {rep}/{mode} exited {status}").into());
        }
        let run: Run = serde_json::from_slice(&fs::read(report)?)?;
        if run.config.profiling != *mode || !run.passed {
            return Err(format!(
                "trial {rep}/{mode} failed correctness or profiling mode validation"
            )
            .into());
        }
        runs.push(run);
    }
    let mut summary = summarize(&runs)?;
    summary["seed"] = json!(args.seed);
    summary["schedule"] = json!(schedule);
    fs::write(
        args.out.join("summary.json"),
        serde_json::to_string_pretty(&summary)? + "\n",
    )?;
    Ok(())
}

fn summarize(runs: &[Run]) -> Result<Value, String> {
    let reference = runs
        .iter()
        .find(|run| run.config.profiling == "off")
        .ok_or("missing profiling-off run")?;
    for run in runs {
        if !run.passed {
            return Err("a workload failed correctness validation".into());
        }
        if run.dataset != reference.dataset {
            return Err("dataset counts changed across runs".into());
        }
        if run
            .workloads
            .iter()
            .map(|w| &w.name)
            .ne(reference.workloads.iter().map(|w| &w.name))
        {
            return Err("workload set changed".into());
        }
        for (actual, expected) in run.workloads.iter().zip(&reference.workloads) {
            if actual.fingerprints != expected.fingerprints {
                return Err(format!("result fingerprints changed: {}", actual.name));
            }
        }
    }
    let mut workloads = Vec::new();
    for (index, reference_workload) in reference.workloads.iter().enumerate() {
        let baseline = distribution(runs, index, "off");
        let baseline_median = median(&baseline).ok_or("missing profiling-off samples")?;
        let mut modes = Map::new();
        for mode in MODES {
            let values = distribution(runs, index, mode);
            let middle =
                median(&values).ok_or_else(|| format!("missing {mode} profiling samples"))?;
            modes.insert(mode.to_owned(), json!({
                "repetitions": values.len(),
                "p50_us_by_run": values,
                "median_p50_us": middle,
                "stdev_p50_us": sample_stdev(&values),
                "overhead_percent": (baseline_median > 0.0).then(|| 100.0 * (middle / baseline_median - 1.0)),
            }));
        }
        workloads.push(json!({"name": reference_workload.name, "modes": modes}));
    }
    Ok(json!({
        "schema": "tokensave-profile-overhead/1",
        "workloads": workloads,
        "limitations": [
            "Warm cache, one sequential client, library API (no MCP transport).",
            "Detailed currently has the same recording path as light; no sampled traces exist.",
            "Off vs enabled measures incremental cost, not off vs an uninstrumented build.",
            "Per-run p50 variation is reported; this is not proof of a universal overhead bound."
        ],
    }))
}

fn distribution(runs: &[Run], index: usize, mode: &str) -> Vec<f64> {
    runs.iter()
        .filter(|run| run.config.profiling == mode)
        .map(|run| run.workloads[index].p50_us)
        .collect()
}

fn sample_stdev(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let variance = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / (values.len() - 1) as f64;
    Some(variance.sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs() -> Vec<Run> {
        [
            ("off", 10),
            ("off", 12),
            ("light", 12),
            ("light", 14),
            ("detailed", 14),
            ("detailed", 16),
        ]
        .into_iter()
        .map(|(mode, latency)| {
            serde_json::from_value(json!({
                "passed": true, "config": {"profiling": mode},
                "dataset": {"files": 1, "nodes": 3, "edges": 2},
                "workloads": [{"name": "lookup", "p50_us": latency, "fingerprints": ["same"]}],
            }))
            .unwrap()
        })
        .collect()
    }

    #[test]
    fn reports_variation_and_relative_cost() {
        let result = summarize(&runs()).unwrap();
        let modes = &result["workloads"][0]["modes"];
        assert_eq!(modes["off"]["median_p50_us"], 11.0);
        assert!(
            (modes["light"]["overhead_percent"].as_f64().unwrap() - 100.0 * (13.0 / 11.0 - 1.0))
                .abs()
                < 1e-10
        );
        assert!(modes["light"]["stdev_p50_us"].as_f64().unwrap() > 0.0);
    }

    #[test]
    fn rejects_failed_or_incomparable_workloads() {
        let mutations: [fn(&mut Run); 4] = [
            |run| run.passed = false,
            |run| run.dataset.nodes = 5,
            |run| run.workloads[0].name = "different".into(),
            |run| run.workloads[0].fingerprints = json!(["changed"]),
        ];
        for mutate in mutations {
            let mut runs = runs();
            mutate(runs.last_mut().unwrap());
            assert!(summarize(&runs).is_err());
        }
    }
}
