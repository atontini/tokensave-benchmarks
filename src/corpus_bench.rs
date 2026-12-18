//! Pinned source discovery, graph checks, and external MCP retrieval.

mod graph;
mod query;
#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use clap::{Args, ValueEnum};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::isolation::IsolatedEnv;
use crate::manifest::{file_sha256, HardwareInfo};
use crate::stdio_mcp::StdioMcp;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, ValueEnum)]
enum Language {
    Abap,
    Java,
}

impl Language {
    fn name(self) -> &'static str {
        match self {
            Self::Abap => "abap",
            Self::Java => "java",
        }
    }

    fn corpus(self) -> &'static [u8] {
        match self {
            Self::Abap => include_bytes!("../benchmarks/abap/corpus.json"),
            Self::Java => include_bytes!("../benchmarks/java/corpus.json"),
        }
    }

    fn pathspec(self) -> &'static str {
        match self {
            Self::Abap => "*.abap",
            Self::Java => "*.java",
        }
    }

    fn insensitive(self) -> bool {
        matches!(self, Self::Abap)
    }
}

#[derive(Args)]
pub struct CorpusArgs {
    #[arg(long, value_enum, default_value = "abap")]
    language: Language,
    #[arg(long = "external-bin", alias = "binary")]
    binary: PathBuf,
    /// Use local clones named after the corpus keys.
    #[arg(long)]
    sources: Option<PathBuf>,
    /// Override the selected language's embedded corpus.
    #[arg(long)]
    corpus: Option<PathBuf>,
    #[arg(long, num_args = 1..)]
    only: Vec<String>,
    #[arg(long, default_value_t = 1)]
    warmup: u32,
    #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u32).range(1..))]
    repetitions: u32,
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    index_repetitions: u32,
    /// Fail on new correctness regressions from a matching baseline.
    #[arg(long)]
    baseline: Option<PathBuf>,
    #[arg(long)]
    features: String,
    #[arg(long)]
    db_backend: String,
    #[arg(long)]
    extraction_mode: String,
    #[arg(long)]
    lockfile: PathBuf,
    #[arg(long)]
    rustc_version: String,
    #[arg(long)]
    output: PathBuf,
}

#[derive(Deserialize)]
struct Repository {
    url: String,
    commit: String,
    queries: Vec<query::Case>,
    edges: Vec<graph::Edge>,
    #[serde(default)]
    symbols: Vec<graph::Symbol>,
}

pub async fn run(args: CorpusArgs) -> std::result::Result<bool, String> {
    execute(args).await.map_err(|error| error.to_string())
}

async fn execute(args: CorpusArgs) -> Result<bool> {
    let corpus_bytes = match &args.corpus {
        Some(path) => fs::read(path)?,
        None => args.language.corpus().to_vec(),
    };
    let corpus: Map<String, Value> = serde_json::from_slice(&corpus_bytes)?;
    let corpus_digest = hex::encode(Sha256::digest(&corpus_bytes));
    let baseline: Option<Value> = args
        .baseline
        .as_ref()
        .map(|path| -> Result<_> { Ok(serde_json::from_slice(&fs::read(path)?)?) })
        .transpose()?;
    if let Some(baseline) = &baseline {
        if baseline["corpus_sha256"] != corpus_digest || !baseline["known_misses"].is_object() {
            return Err(
                "baseline must describe the selected corpus and include known_misses".into(),
            );
        }
    }
    if corpus.is_empty() || args.only.iter().any(|name| !corpus.contains_key(name)) {
        return Err("corpus is empty or --only contains an unknown corpus key".into());
    }

    let binary = args.binary.canonicalize()?;
    let iso = IsolatedEnv::new("balanced")?;
    let version = checked(&iso, iso.root(), binary.as_os_str(), ["--version"])?;
    let hardware = HardwareInfo::collect();
    let mut repos = Map::new();
    for (name, value) in corpus {
        if !args.only.is_empty() && !args.only.contains(&name) {
            continue;
        }
        let spec: Repository = serde_json::from_value(value)?;
        println!("Benchmarking {name} at {}", spec.commit);
        let record = match run_repository(&args, &binary, &name, &spec).await {
            Ok(report) => report,
            Err(error) => json!({"commit": spec.commit, "error": error.to_string()}),
        };
        repos.insert(name, record);
    }
    let language = args.language.name();
    let mut report = json!({
        "schema": 3,
        "language": language,
        "binary": version.trim(),
        "binary_sha256": file_sha256(&binary).ok_or("could not hash the external binary")?,
        "lock_sha256": file_sha256(&args.lockfile).ok_or("could not hash the external lockfile")?,
        "build_features": args.features,
        "db_backend": args.db_backend,
        "extraction_mode": args.extraction_mode,
        "rustc": args.rustc_version,
        "hardware": {"os": hardware.os, "cpu": hardware.cpu_brand.unwrap_or_default(),
                     "logical_cpus": hardware.logical_cpus},
        "corpus_sha256": corpus_digest,
        "cpu_usage": "balanced",
        "index_repetitions": args.index_repetitions,
        "query_warmup": args.warmup,
        "query_repetitions": args.repetitions,
    });
    let mut passed = repos.values().all(|record| record.get("error").is_none());
    if let Some(baseline) = baseline {
        let regressions = compare_baseline(&repos, &baseline["known_misses"], language);
        for regression in &regressions {
            eprintln!("{} regression: {regression}", language.to_uppercase());
        }
        passed &= regressions.is_empty();
        report["regressions"] = json!(regressions);
    }
    report["repos"] = Value::Object(repos);
    if let Some(parent) = args.output.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::write(&args.output, serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(passed)
}

async fn run_repository(
    args: &CorpusArgs,
    binary: &Path,
    name: &str,
    spec: &Repository,
) -> Result<Value> {
    if spec.commit.len() != 40 || !spec.commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("expected an exact 40-character commit SHA".into());
    }
    if !matches!(
        Path::new(name).components().next(),
        Some(Component::Normal(_))
    ) || Path::new(name).components().count() != 1
    {
        return Err("repository key must be a single path component".into());
    }
    let source = match &args.sources {
        Some(sources) => sources.join(name).canonicalize()?.into_os_string(),
        None => spec.url.clone().into(),
    };
    let iso = IsolatedEnv::new("balanced")?;
    let project = iso.root().join("source");
    fs::create_dir(&project)?;
    git(&iso, &project, ["init", "-q"])?;
    git(
        &iso,
        &project,
        [
            OsStr::new("fetch"),
            OsStr::new("-q"),
            OsStr::new("--depth=1"),
            OsStr::new("--"),
            &source,
            OsStr::new(&spec.commit),
        ],
    )?;
    git(&iso, &project, ["checkout", "-q", "--detach", "FETCH_HEAD"])?;
    verify_head(&iso, &project, &spec.commit)?;
    let language = args.language;
    let listed = git(
        &iso,
        &project,
        ["ls-files", "-z", "--", language.pathspec()],
    )?;
    let tracked: BTreeSet<&str> = listed.split_terminator('\0').collect();

    // Prepare all copies before indexing any of them so no trial reuses index state.
    let mut projects = vec![project.clone()];
    for trial in 1..args.index_repetitions {
        let dest = iso.root().join(format!("source-{trial}"));
        git(
            &iso,
            iso.root(),
            [
                OsStr::new("clone"),
                OsStr::new("-q"),
                OsStr::new("--no-hardlinks"),
                OsStr::new("--"),
                project.as_os_str(),
                dest.as_os_str(),
            ],
        )?;
        verify_head(&iso, &dest, &spec.commit)?;
        projects.push(dest);
    }
    let mut index_trials = Vec::new();
    for trial_project in &projects {
        index_trials.push(index_project(binary, trial_project, &iso, &tracked, language).await?);
        if trial_project != &project {
            fs::remove_dir_all(trial_project)?;
        }
    }
    let db = graph::open(&graph::database(&project)?).await?;
    let edges = graph::verify_edges(&db, &spec.edges, &tracked, language).await?;
    let mut result = json!({
        "commit": spec.commit,
        "index": index_trials[0],
        "index_trials": index_trials,
        "edge_sample": graph::precision_recall(&edges),
        "edge_checks": edges,
    });
    if !spec.symbols.is_empty() {
        result["symbol_checks"] = json!(graph::verify_symbols(&db, &spec.symbols, language).await?);
    }
    drop(db);

    let mut client = StdioMcp::start(binary, &project, &iso, Duration::from_secs(600)).await?;
    let mut queries = Vec::new();
    let query_result: Result<()> = async {
        let mut ids = HashSet::new();
        for case in &spec.queries {
            if !ids.insert(&case.id) {
                return Err(format!("duplicate retrieval case {}", case.id).into());
            }
            queries.push(query::measure(&mut client, &project, case, &iso, args).await?);
        }
        Ok(())
    }
    .await;
    client.close().await;
    query_result?;
    result["queries"] = json!(queries);
    Ok(result)
}

fn verify_head(iso: &IsolatedEnv, cwd: &Path, expected: &str) -> Result<()> {
    let actual = git(iso, cwd, ["rev-parse", "HEAD"])?;
    if actual.trim() != expected {
        return Err(format!("expected {expected}, checked out {}", actual.trim()).into());
    }
    Ok(())
}

fn git(
    iso: &IsolatedEnv,
    cwd: &Path,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Result<String> {
    checked(iso, cwd, OsStr::new("git"), args)
}

fn checked(
    iso: &IsolatedEnv,
    cwd: &Path,
    program: &OsStr,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Result<String> {
    let output = subprocess(iso, cwd, program, args)?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn subprocess(
    iso: &IsolatedEnv,
    cwd: &Path,
    program: &OsStr,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Result<Output> {
    let mut command = Command::new("timeout");
    iso.configure_command(&mut command);
    // Inherited GIT_DIR, hooks, and command-scope config could target a real repository.
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            command.env_remove(key);
        }
    }
    command
        .current_dir(cwd)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C.UTF-8")
        .args(["--kill-after=5s", "--", "600s"])
        .arg(program)
        .args(args);
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "{} exited {}: {}",
            program.to_string_lossy(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim(),
        )
        .into());
    }
    Ok(output)
}

async fn index_project(
    binary: &Path,
    project: &Path,
    iso: &IsolatedEnv,
    tracked: &BTreeSet<&str>,
    language: Language,
) -> Result<Value> {
    let metrics = iso.root().join("index-rss");
    let started = Instant::now();
    let output = subprocess(
        iso,
        project,
        OsStr::new("/usr/bin/time"),
        [
            OsStr::new("-f"),
            OsStr::new("%M"),
            OsStr::new("-o"),
            metrics.as_os_str(),
            binary.as_os_str(),
            OsStr::new("init"),
            OsStr::new("--no-git-hook"),
            OsStr::new("--cpu-usage"),
            OsStr::new("balanced"),
            project.as_os_str(),
        ],
    )?;
    let seconds = started.elapsed().as_secs_f64();
    let peak: u64 = fs::read_to_string(metrics)?.trim().parse()?;
    let path = graph::database(project)?;
    let db = graph::open(&path).await?;
    let indexed = graph::indexed_files(&db, language).await?;
    let missing: Vec<_> = tracked
        .iter()
        .filter(|file| !indexed.contains_key(**file))
        .collect();
    let empty: Vec<_> = indexed
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(path, _)| path)
        .collect();
    let stderr = String::from_utf8_lossy(&output.stderr);
    let warning = regex::Regex::new(r"(?:warning|error):[^\n]*")?;
    let warnings: Vec<_> = warning.find_iter(&stderr).map(|m| m.as_str()).collect();
    let label = language.name();
    Ok(json!({
        "seconds": seconds,
        "peak_process_rss_kib": peak,
        "database_bytes": fs::metadata(path)?.len(),
        format!("{label}_tracked_files"): tracked.len(),
        format!("{label}_indexed_files"): tracked.len() - missing.len(),
        format!("{label}_missing_files"): missing,
        format!("{label}_files_without_nodes"): empty,
        format!("{label}_nodes"): indexed.values().sum::<i64>(),
        "reported_warnings_and_errors": warnings,
    }))
}

fn entries(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    entries(value).filter_map(Value::as_str)
}

fn compare_baseline(repos: &Map<String, Value>, known: &Value, label: &str) -> Vec<String> {
    let mut regressions = Vec::new();
    let missing_key = format!("{label}_missing_files");
    for (repo, record) in repos {
        if let Some(error) = record["error"].as_str() {
            regressions.push(format!("{repo}: repository error: {error}"));
            continue;
        }
        let known = &known[repo];
        let known_files: HashSet<_> = strings(&known["missing_files"]).collect();
        for trial in entries(&record["index_trials"]) {
            let missing: Vec<_> = strings(&trial[&missing_key])
                .filter(|file| !known_files.contains(file))
                .collect();
            if !missing.is_empty() {
                regressions.push(format!(
                    "{repo}: missing indexed files: {}",
                    missing.join(", ")
                ));
            }
        }
        for (case, check) in record["edge_checks"].as_object().into_iter().flatten() {
            if check["observed"] != check["expected"]
                && !strings(&known["edges"]).any(|id| id == case)
            {
                regressions.push(format!("{repo}/{case}: graph edge mismatch"));
            }
            for endpoint in ["source", "target"] {
                if check[format!("{endpoint}_nodes")] == 0
                    && !strings(&known[format!("{endpoint}_endpoints")]).any(|id| id == case)
                {
                    regressions.push(format!("{repo}/{case}: missing {endpoint} node"));
                }
            }
        }
        for (case, check) in record["symbol_checks"].as_object().into_iter().flatten() {
            if check["observed"] != check["expected"]
                && !strings(&known["symbols"]).any(|id| id == case)
            {
                regressions.push(format!("{repo}/{case}: symbol mismatch"));
            }
        }
        for query in entries(&record["queries"]) {
            let case = query["id"].as_str().unwrap_or_default();
            if entries(&query["failures"]).any(|failure| failure["kind"] == "tool_error") {
                regressions.push(format!("{repo}/{case}: MCP tool error"));
            } else if query["mcp_correct"] == false
                && !strings(&known["queries"]).any(|id| id == case)
            {
                regressions.push(format!("{repo}/{case}: missing expected MCP evidence"));
            }
        }
    }
    regressions
}
