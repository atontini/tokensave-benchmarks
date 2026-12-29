//! Search quality: ranked results compared with answers taken from source.
//!
//! Each query runs through `tokensave_search`, `tokensave_context` and the
//! search an agent can do without TokenSave. The answers come from the pinned
//! source, never from a tool under test.

mod native;
mod report;
pub(crate) mod responses;
pub(crate) mod score;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use clap::Args;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::isolation::IsolatedEnv;
use crate::manifest;
use crate::plugin_hooks::{check_out, checked, isolated};
use crate::stdio_mcp::StdioMcp;
use score::{Answers, Found, Level, Score, Target};

/// Embedded query set.
pub(crate) const QUERIES: &str = include_str!("../benchmarks/search-quality/queries.toml");

/// Longest wait for the server to start.
const START_DEADLINE: Duration = Duration::from_secs(120);

/// Ranked results kept in the report for review.
const REPORTED_RESULTS: usize = 10;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Args)]
pub struct SearchQualityArgs {
    /// `tokensave`, or `tokensave-bench` for the sources that it was built with.
    #[arg(long = "external-bin")]
    binary: PathBuf,
    /// Directory with local clones named as the repositories of the query set.
    #[arg(long)]
    sources: Option<PathBuf>,
    /// Override the embedded query set.
    #[arg(long)]
    queries: Option<PathBuf>,
    /// Run only these repositories.
    #[arg(long, value_delimiter = ',')]
    only: Vec<String>,
    /// Calls of each query before the measured ones.
    #[arg(long, default_value_t = 1)]
    warmup: u32,
    /// Measured calls of each query. The latency is their median.
    #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u32).range(1..))]
    repetitions: u32,
    /// Report with every query.
    #[arg(long)]
    json: Option<PathBuf>,
    /// Summary tables.
    #[arg(long)]
    markdown: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Suite {
    pub(crate) repo: Vec<Repo>,
    pub(crate) query: Vec<Query>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Repo {
    pub(crate) name: String,
    pub(crate) url: String,
    pub(crate) commit: String,
    pub(crate) extensions: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Query {
    pub(crate) repo: String,
    pub(crate) id: String,
    pub(crate) category: String,
    pub(crate) query: String,
    #[serde(default)]
    path_include: Vec<String>,
    /// The identifier to look up, when it differs from the query.
    name: Option<String>,
    relevant: Vec<String>,
    #[serde(default)]
    neutral: Vec<String>,
    #[serde(default)]
    wrapper: Vec<String>,
}

impl Query {
    /// The name an agent would grep for. A description has none.
    pub(crate) fn identifier(&self) -> Option<&str> {
        self.name
            .as_deref()
            .or_else(|| (!self.query.contains(char::is_whitespace)).then_some(&self.query))
    }

    /// What the native search is told about the name.
    fn lookup(&self) -> Option<native::Lookup> {
        let name = self.identifier()?;
        let owner = (self.category == "qualified")
            .then(|| self.query.strip_suffix(name))
            .flatten()
            .map(|owner| owner.trim_end_matches([':', '.']).to_owned())
            .filter(|owner| !owner.is_empty());
        Some(native::Lookup {
            name: name.to_owned(),
            partial: self.category == "partial",
            owner,
        })
    }

    pub(crate) fn answers(&self) -> std::result::Result<Answers, String> {
        let targets = |texts: &[String]| {
            texts
                .iter()
                .map(|text| text.parse::<Target>())
                .collect::<std::result::Result<Vec<_>, _>>()
        };
        Ok(Answers {
            relevant: targets(&self.relevant)?,
            neutral: targets(&self.neutral)?,
            wrapper: targets(&self.wrapper)?,
        })
    }
}

pub(crate) fn load(text: &str) -> Result<Suite> {
    let suite: Suite = toml::from_str(text)?;
    let mut ids = BTreeSet::new();
    for query in &suite.query {
        if !ids.insert(&query.id) {
            return Err(format!("duplicate query id: {}", query.id).into());
        }
        if !suite.repo.iter().any(|repo| repo.name == query.repo) {
            return Err(format!("{}: unknown repository {}", query.id, query.repo).into());
        }
        if query.answers()?.relevant.is_empty() != (query.category == "no-answer") {
            return Err(format!("{}: only no-answer queries have no answer", query.id).into());
        }
    }
    Ok(suite)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
enum Tool {
    Search,
    Context,
    Native,
}

/// One query with one tool.
#[derive(Debug, Serialize)]
struct Measurement {
    tool: Tool,
    repo: String,
    id: String,
    category: String,
    /// Whether the query is one name rather than a description.
    identifier: bool,
    /// Results that name the definition. Absent where the tool or the answer
    /// has no definition names.
    symbol: Option<Score>,
    /// Results that name the file.
    file: Option<Score>,
    /// Share of the answers named anywhere in the response.
    symbol_coverage: Option<f64>,
    file_coverage: Option<f64>,
    /// All results, before any cut.
    results: usize,
    top_results: Vec<String>,
    /// Size of the response, or of what the commands printed.
    bytes: usize,
    /// For the native search, the size of the lines that make its results.
    kept_bytes: usize,
    latency_ms: f64,
    /// Results differed between repetitions.
    unstable: bool,
    error: Option<String>,
}

/// One response of a tool.
#[derive(Debug, Default, PartialEq)]
struct Response {
    /// Ranked results.
    ranked: Vec<Found>,
    /// Further results without a rank.
    unranked: Vec<Found>,
    bytes: usize,
    kept_bytes: usize,
}

fn measurement(tool: Tool, query: &Query, response: &Response) -> Result<Measurement> {
    let answers = query.answers()?;
    // `tokensave_context` lists its entry points again as related symbols.
    let mut all: Vec<Found> = Vec::new();
    for result in response.ranked.iter().chain(&response.unranked) {
        if !all.contains(result) {
            all.push(result.clone());
        }
    }
    let has_names = !answers.relevant.iter().any(|target| target.name.is_none());
    let names_definitions = tool != Tool::Native || query.identifier().is_some();
    let scored = |level: Level| {
        (!answers.relevant.is_empty() && (level == Level::File || (has_names && names_definitions)))
            .then(|| {
                (
                    score::score(&response.ranked, &answers, level),
                    score::coverage(&all, &answers, level),
                )
            })
    };
    let (symbol, file) = (scored(Level::Symbol), scored(Level::File));
    Ok(Measurement {
        tool,
        repo: query.repo.clone(),
        id: query.id.clone(),
        category: query.category.clone(),
        identifier: query.identifier().is_some(),
        symbol_coverage: symbol.as_ref().map(|scored| scored.1),
        file_coverage: file.as_ref().map(|scored| scored.1),
        symbol: symbol.map(|scored| scored.0),
        file: file.map(|scored| scored.0),
        results: all.len(),
        top_results: all.iter().take(REPORTED_RESULTS).map(describe).collect(),
        bytes: response.bytes,
        kept_bytes: response.kept_bytes,
        latency_ms: 0.0,
        unstable: false,
        error: None,
    })
}

fn describe(found: &Found) -> String {
    match (found.line, &found.name) {
        (Some(line), Some(name)) => format!("{}:{line}:{name}", found.path),
        (Some(line), None) => format!("{}:{line}", found.path),
        _ => found.path.clone(),
    }
}

fn failure(tool: Tool, query: &Query, error: String) -> Result<Measurement> {
    // It found nothing, and counts as that.
    let mut failed = measurement(tool, query, &Response::default())?;
    failed.error = Some(error);
    Ok(failed)
}

/// Where one repository is indexed.
struct Project<'a> {
    iso: &'a IsolatedEnv,
    repo: &'a Repo,
    root: PathBuf,
}

async fn call(
    server: &mut StdioMcp,
    project: &Project<'_>,
    tool: Tool,
    query: &Query,
) -> std::result::Result<Response, String> {
    let scope = |mut arguments: Value| {
        if !query.path_include.is_empty() {
            arguments["path_include"] = json!(query.path_include);
        }
        arguments
    };
    match tool {
        Tool::Search => {
            let arguments =
                scope(json!({"query": query.query, "limit": score::CUT, "format": "json"}));
            let response = server.call("tokensave_search", &arguments).await?;
            let blocks = responses::text_blocks(&response)?;
            Ok(Response {
                ranked: responses::search(&blocks)?,
                unranked: Vec::new(),
                bytes: 0,
                kept_bytes: 0,
            })
        }
        Tool::Context => {
            let arguments = scope(json!({"task": query.query}));
            let response = server.call("tokensave_context", &arguments).await?;
            let blocks = responses::text_blocks(&response)?;
            let context = responses::context(&blocks)?;
            let bytes = blocks.iter().map(String::len).sum();
            Ok(Response {
                ranked: context.entry_points,
                unranked: context.related,
                bytes,
                kept_bytes: bytes,
            })
        }
        Tool::Native => {
            let checkout = native::Checkout {
                iso: project.iso,
                root: &project.root,
                extensions: &project.repo.extensions,
                scope: &query.path_include,
            };
            let found = match query.lookup() {
                Some(lookup) => native::identifier(&checkout, &lookup).await?,
                None => native::words(&checkout, &query.query).await?,
            };
            Ok(Response {
                ranked: found.results,
                unranked: Vec::new(),
                bytes: found.bytes,
                kept_bytes: found.kept_bytes,
            })
        }
    }
}

/// The size of what `tokensave_search` returns by default, which is text. The
/// ranking is read from its JSON form.
async fn search_bytes(server: &mut StdioMcp, query: &Query) -> std::result::Result<usize, String> {
    let mut arguments = json!({"query": query.query, "limit": score::CUT});
    if !query.path_include.is_empty() {
        arguments["path_include"] = json!(query.path_include);
    }
    let response = server.call("tokensave_search", &arguments).await?;
    let blocks = responses::text_blocks(&response)?;
    Ok(blocks.iter().map(String::len).sum())
}

/// Runs the warm-up and measured calls of one query with one tool.
async fn measure(
    args: &SearchQualityArgs,
    server: &mut StdioMcp,
    project: &Project<'_>,
    tool: Tool,
    query: &Query,
) -> Result<Measurement> {
    let mut first: Option<Response> = None;
    let mut unstable = false;
    let mut times = Vec::new();
    for attempt in 0..args.warmup + args.repetitions {
        let started = Instant::now();
        let response = call(server, project, tool, query).await;
        let elapsed = started.elapsed();
        let response = match response {
            Ok(response) => response,
            Err(error) => return failure(tool, query, error),
        };
        if attempt >= args.warmup {
            times.push(elapsed.as_secs_f64() * 1000.0);
        }
        match &first {
            Some(first) => unstable |= *first != response,
            None => first = Some(response),
        }
    }
    let mut measured = measurement(tool, query, &first.unwrap_or_default())?;
    times.sort_by(f64::total_cmp);
    measured.latency_ms = crate::stats::percentile(&times, 50.0);
    measured.unstable = unstable;
    if tool == Tool::Search {
        match search_bytes(server, query).await {
            Ok(bytes) => {
                measured.bytes = bytes;
                measured.kept_bytes = bytes;
            }
            Err(error) => return failure(tool, query, error),
        }
    }
    Ok(measured)
}

async fn run_repo(
    args: &SearchQualityArgs,
    binary: &Path,
    repo: &Repo,
    queries: &[&Query],
) -> Result<(String, Vec<Measurement>)> {
    // A home per repository: an index beside another one is mentioned in
    // responses, which would change their size.
    let iso = &IsolatedEnv::new("balanced")?;
    let root = iso.root().join(&repo.name);
    let source = args.sources.as_ref().map(|path| path.join(&repo.name));
    check_out(iso, &root, source.as_deref(), &repo.url, &repo.commit).await?;
    let indexed = checked(iso, &root, binary, &["init", "--no-git-hook"]).await?;
    let indexed = indexed.lines().last().unwrap_or_default().trim().to_owned();
    let project = Project { iso, repo, root };

    let mut command = isolated(iso, &project.root, binary);
    command.stderr(Stdio::null());
    let mut server = StdioMcp::spawn(command, &project.root, false)?;
    server
        .initialize(
            "2025-03-26",
            "tokensave-bench",
            env!("CARGO_PKG_VERSION"),
            START_DEADLINE,
        )
        .await?;
    let mut measurements = Vec::new();
    for query in queries {
        for tool in [Tool::Search, Tool::Context, Tool::Native] {
            measurements.push(measure(args, &mut server, &project, tool, query).await?);
        }
    }
    server.close().await;
    Ok((indexed, measurements))
}

async fn execute(args: SearchQualityArgs) -> Result<bool> {
    let text = match &args.queries {
        Some(path) => fs::read_to_string(path)?,
        None => QUERIES.to_owned(),
    };
    let suite = load(&text)?;
    if let Some(name) = args
        .only
        .iter()
        .find(|name| suite.repo.iter().all(|repo| repo.name != **name))
    {
        return Err(format!("--only names an unknown repository: {name}").into());
    }
    let binary = args.binary.canonicalize()?;
    let iso = IsolatedEnv::new("balanced")?;
    // Only a `tokensave-bench` binary describes its build.
    let tested_build = checked(&iso, iso.root(), &binary, &["info"])
        .await
        .ok()
        .and_then(|info| serde_json::from_str::<Value>(&info).ok());

    let mut repositories = Vec::new();
    let mut datasets = Vec::new();
    let mut measurements = Vec::new();
    for repo in &suite.repo {
        if !args.only.is_empty() && !args.only.contains(&repo.name) {
            continue;
        }
        let queries: Vec<&Query> = suite
            .query
            .iter()
            .filter(|query| query.repo == repo.name)
            .collect();
        eprintln!("{}: {} queries", repo.name, queries.len());
        let (indexed, measured) = run_repo(&args, &binary, repo, &queries).await?;
        repositories.push(json!({"name": repo.name, "indexed": indexed}));
        datasets.push(manifest::DatasetRevision {
            name: repo.name.clone(),
            source: repo.url.clone(),
            git_ref: None,
            commit: Some(repo.commit.clone()),
            tracked_files: None,
        });
        measurements.extend(measured);
    }

    let failed = measurements.iter().filter(|m| m.error.is_some()).count();
    let run = manifest::build_manifest(
        "search-quality",
        manifest::detect_external_execution(&binary).await,
        None,
        None,
        "balanced",
        "warm",
        None,
        args.warmup as usize,
        args.repetitions as usize,
        datasets,
        report::disclosures(),
    );
    let summary = report::summarize(&measurements);
    let markdown = report::markdown(&run, tested_build.as_ref(), &summary, &measurements);
    let document = json!({
        "manifest": run,
        "tested_build": tested_build,
        "queries_sha256": report::sha256(&text),
        "repositories": repositories,
        "summary": summary,
        "queries": measurements,
    });
    if let Some(path) = &args.json {
        fs::write(path, serde_json::to_string_pretty(&document)? + "\n")?;
    }
    match &args.markdown {
        Some(path) => fs::write(path, markdown)?,
        None => print!("{markdown}"),
    }
    Ok(failed == 0)
}

pub async fn run(args: SearchQualityArgs) -> std::result::Result<bool, String> {
    execute(args).await.map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(text: &str, name: Option<&str>, relevant: &[&str]) -> Query {
        Query {
            repo: "r".into(),
            id: "r-x".into(),
            category: "exact".into(),
            query: text.into(),
            path_include: Vec::new(),
            name: name.map(str::to_owned),
            relevant: relevant.iter().map(|&text| text.to_owned()).collect(),
            neutral: Vec::new(),
            wrapper: Vec::new(),
        }
    }

    fn found(path: &str, name: Option<&str>) -> Found {
        Found {
            path: path.into(),
            name: name.map(str::to_owned),
            line: Some(1),
            end: None,
        }
    }

    #[test]
    fn loads_the_embedded_queries() {
        let suite = load(QUERIES).expect("embedded queries");

        assert_eq!(suite.repo.len(), 5);
        assert!(suite.query.len() >= 150);
        assert!(suite
            .query
            .iter()
            .any(|query| query.id == "gh-cli-words-clone-protocol"));
    }

    #[test]
    fn looks_up_one_name_and_not_a_description() {
        assert_eq!(query("run", None, &[]).identifier(), Some("run"));
        assert_eq!(query("A::run", Some("run"), &[]).identifier(), Some("run"));
        assert_eq!(query("run the thing", None, &[]).identifier(), None);
    }

    #[test]
    fn tells_the_native_search_the_owner_and_that_a_name_is_partial() {
        let mut qualified = query("A::run", Some("run"), &[]);
        qualified.category = "qualified".into();
        let lookup = qualified.lookup().expect("lookup");
        assert_eq!(
            (lookup.name.as_str(), lookup.owner.as_deref()),
            ("run", Some("A"))
        );

        let mut partial = query("ru", None, &[]);
        partial.category = "partial".into();
        assert!(partial.lookup().is_some_and(|lookup| lookup.partial));
        assert!(query("run the thing", None, &[]).lookup().is_none());
    }

    #[test]
    fn counts_a_repeated_result_once() {
        let response = Response {
            ranked: vec![found("a.rs", Some("run"))],
            unranked: vec![found("a.rs", Some("run")), found("b.rs", Some("run"))],
            bytes: 10,
            kept_bytes: 10,
        };

        let measured = measurement(Tool::Context, &query("zz", None, &[]), &response);

        assert_eq!(measured.map(|m| m.results).ok(), Some(2));
    }

    #[test]
    fn scores_a_failed_call_as_no_results() {
        let lookup = query("run", None, &["a.rs:1:run"]);

        let failed = failure(Tool::Search, &lookup, "timeout".into()).expect("measurement");

        assert_eq!(failed.symbol.map(|score| score.recall_at_10), Some(0.0));
        assert_eq!(failed.error.as_deref(), Some("timeout"));
    }

    #[test]
    fn scores_definitions_only_where_both_sides_name_them() {
        let response = Response {
            ranked: vec![found("a.rs", Some("run"))],
            unranked: vec![found("b.rs", Some("run"))],
            bytes: 10,
            kept_bytes: 10,
        };
        let lookup = query("run", None, &["a.rs:1:run", "b.rs:1:run"]);

        let search = measurement(Tool::Context, &lookup, &response).expect("measurement");
        assert_eq!(search.symbol.map(|score| score.recall_at_10), Some(0.5));
        assert_eq!(search.symbol_coverage, Some(1.0));

        let words = query("run the thing", None, &["a.rs:1:run"]);
        let native = measurement(Tool::Native, &words, &response).expect("measurement");
        assert!(native.symbol.is_none() && native.file.is_some());

        let file = query("run the thing", None, &["a.rs"]);
        let search = measurement(Tool::Search, &file, &response).expect("measurement");
        assert!(search.symbol.is_none() && search.file.is_some());

        let nothing = query("zz", None, &[]);
        let search = measurement(Tool::Search, &nothing, &response).expect("measurement");
        assert!(search.file.is_none() && search.results == 2);
    }
}
