//! `tokensave-bench`: standalone benchmark runner consuming `tokensave-core`
//! and `tokensave-mcp` directly, plus minimal CLI compatibility subcommands for
//! existing benchmark scripts.

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use tokensave_benchmarks::agent_bench::AgentCommand;
use tokensave_benchmarks::compat;
use tokensave_benchmarks::compare::{compare_files, RegressionConfig};
use tokensave_benchmarks::edge_probe;
use tokensave_benchmarks::host::init_bench_host;
use tokensave_benchmarks::index_bench::run_index_benchmark;
use tokensave_benchmarks::manifest::{self, BuildInfo, HardwareInfo, Tested};
use tokensave_benchmarks::mcp_bench::run_mcp_benchmark;
use tokensave_benchmarks::resolution_bench::{run_resolution_benchmark, ResolutionBenchConfig};
use tokensave_benchmarks::report::{
    render_comparison_markdown, render_index_markdown, render_mcp_markdown,
    render_resolution_markdown, render_retrieval_suite_markdown, to_website_retrieval_export,
};
use tokensave_benchmarks::retrieval::run_retrieval_suite;
use tokensave_benchmarks::shutdown;

#[derive(Parser)]
#[command(
    name = "tokensave-bench",
    version = manifest::VERSION,
    about = "Standalone benchmark runner for TokenSave (tokensave-core + tokensave-mcp)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the paired native-agent and TokenSave evaluation.
    Agent {
        #[command(subcommand)]
        command: AgentCommand,
    },

    /// Run and compare the weekly source benchmarks without a model provider.
    Weekly(tokensave_benchmarks::weekly::WeeklyArgs),
    /// Check graph and stdio retrieval correctness on a pinned language corpus.
    Corpus(tokensave_benchmarks::corpus_bench::CorpusArgs),

    /// Compare CPU or memory profiles of external binaries under contention.
    CpuProfiles(tokensave_benchmarks::cpu_profiles::CpuProfileArgs),

    /// Measure external MCP startup, schema footprint, and query latency.
    McpFootprint(tokensave_benchmarks::mcp_footprint::FootprintArgs),

    /// Run the external MCP tool matrix on pinned repositories.
    McpProbe(tokensave_benchmarks::mcp_probe::ProbeArgs),

    /// Compare external MCP startup, idle resources, and version reindex.
    McpStartup(tokensave_benchmarks::mcp_startup::StartupArgs),

    /// Measure the hooks of the Claude Code plugin: time, decisions and added text.
    PluginHooks(tokensave_benchmarks::plugin_hooks::PluginHooksArgs),

    /// Measure startup, the first call and warm calls of an MCP server, with one and several projects
    McpCalls(tokensave_benchmarks::mcp_calls::CallsArgs),

    /// Measure precision, recall and rank of search results against known answers.
    SearchQuality(tokensave_benchmarks::search_quality::SearchQualityArgs),
    /// Check that TokenSave and a command-output optimizer work side by side
    Interop(tokensave_benchmarks::interop::InteropArgs),

    /// Run the retrieval benchmark on four pinned repositories with any TokenSave binary.
    RetrievalRepos(tokensave_benchmarks::retrieval_repos::RetrievalReposArgs),

    /// Measure MCP servers under load: parallel clients, syncs, a slow reader and the watcher (Linux).
    McpLoad(tokensave_benchmarks::mcp_load::LoadArgs),

    /// Measure several projects in one folder: discovery, separation, sync and search.
    Workspace(tokensave_benchmarks::workspace_bench::WorkspaceArgs),

    /// Compare profiling modes in fresh database workload processes.
    ProfileOverhead(tokensave_benchmarks::profile_overhead::ProfileArgs),

    /// Compare TokenSave with an external Token-Savior MCP server.
    TokenSavior(tokensave_benchmarks::token_savior::TokenSaviorArgs),

    /// Check TokenSave's Graphify export against a pinned Graphify checkout.
    GraphifyCompat(tokensave_benchmarks::graphify_bench::GraphifyCompatArgs),

    /// Run TokenSave and Graphify side by side on one repository.
    GraphifyCoexistence(tokensave_benchmarks::graphify_bench::GraphifyCoexistenceArgs),

    /// Compare rename sites with references from pinned language servers.
    ResolverPrecision(tokensave_benchmarks::resolver_precision::ResolverPrecisionArgs),

    /// Print build, dependency, database backend, and hardware manifest as JSON.
    Info,

    /// Run reproducible multi-build retrieval benchmark (native or external binary).
    Retrieval {
        /// Path to the project directory to benchmark (copied into an isolated temp dir).
        #[arg(long)]
        project: PathBuf,
        /// Repository identifier used in reports and baseline comparison.
        #[arg(long)]
        name: Option<String>,
        /// Optional TOML query file (defaults to embedded benchmarks/queries/default.toml).
        #[arg(long)]
        queries: Option<PathBuf>,
        /// Number of independent index builds to measure.
        #[arg(long, default_value_t = 3)]
        runs: usize,
        /// Maximum nodes per context response.
        #[arg(long, default_value_t = 20)]
        max_nodes: usize,
        /// Pinned CPU usage profile (low, balanced, performance).
        #[arg(long, default_value = "balanced")]
        cpu_usage: String,
        /// Optional external tokensave binary (also reads TOKENSAVE_BIN when --use-env-bin is set).
        #[arg(long)]
        external_bin: Option<PathBuf>,
        /// Use TOKENSAVE_BIN from the environment as the external binary.
        #[arg(long)]
        use_env_bin: bool,
        /// Write machine-readable JSON output to this file.
        #[arg(long)]
        out_json: Option<PathBuf>,
        /// Write human-readable Markdown report to this file.
        #[arg(long)]
        out_md: Option<PathBuf>,
        /// Write stable website consumer JSON (`tokensave-website-benchmarks/1`).
        #[arg(long)]
        website_out: Option<PathBuf>,
        /// Language label for website export.
        #[arg(long, default_value = "Rust")]
        language: String,
        /// Repository URL for website export.
        #[arg(long, default_value = "")]
        repo_url: String,
    },

    /// Benchmark direct handler latency vs full MCP JSON-RPC round-trip latency.
    Mcp {
        /// Path to the project directory to benchmark (copied into an isolated temp dir).
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        name: Option<String>,
        #[arg(long, default_value_t = 5)]
        warmup: usize,
        #[arg(long, default_value_t = 50)]
        iterations: usize,
        #[arg(long, default_value = "balanced")]
        cpu_usage: String,
        /// Optional external binary for stdio subprocess MCP round-trip comparison.
        #[arg(long)]
        external_bin: Option<PathBuf>,
        /// Symbol for the queries. Without it, the first node of the graph is used.
        #[arg(long)]
        probe_symbol: Option<String>,
        #[arg(long)]
        out_json: Option<PathBuf>,
        #[arg(long)]
        out_md: Option<PathBuf>,
    },

    /// Benchmark cold full indexing, warm no-op sync, incremental sync, determinism, and memory.
    Index {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        name: Option<String>,
        #[arg(long, default_value_t = 3)]
        runs: usize,
        #[arg(long, default_value_t = 5)]
        sync_iterations: usize,
        #[arg(long, default_value = "balanced")]
        cpu_usage: String,
        #[arg(long)]
        out_json: Option<PathBuf>,
        #[arg(long)]
        out_md: Option<PathBuf>,
    },

    /// Benchmark reference resolution: cold full index and syncs after no-op,
    /// comment-only, one-file and multi-file semantic edits, and a forced
    /// full resolution, with the engine's phase breakdown (core#77).
    Resolution {
        #[arg(long)]
        project: PathBuf,
        #[arg(long)]
        name: Option<String>,
        /// Measured samples per scenario.
        #[arg(long, default_value_t = 5)]
        runs: usize,
        /// Unmeasured samples per scenario before the measured ones.
        #[arg(long, default_value_t = 1)]
        warmup: usize,
        /// Files edited by the multi-file scenario when no --edit-file is given.
        #[arg(long, default_value_t = 5)]
        multi_file_count: usize,
        /// Project-relative file to edit; repeat for the multi-file scenario.
        /// The first one is used by the single-file scenarios.
        #[arg(long = "edit-file")]
        edit_files: Vec<PathBuf>,
        #[arg(long, default_value = "balanced")]
        cpu_usage: String,
        /// `light` records the engine's phase breakdown; `off` measures wall
        /// time without profiler overhead.
        #[arg(long, default_value = "light", value_parser = ["light", "off"])]
        profile: String,
        #[arg(long)]
        out_json: Option<PathBuf>,
        #[arg(long)]
        out_md: Option<PathBuf>,
    },

    /// Check expected call edges in a pinned upstream sample. Verifies the
    /// pinned commit, exports the sample into a fresh isolated project,
    /// indexes it with this full-tier build, and fails unless every edge is
    /// listed by both `tokensave_callers` and `tokensave_callees`.
    EdgeProbe {
        /// Edge spec TOML, for example benchmarks/edges/rattle-examples.toml.
        #[arg(long)]
        spec: PathBuf,
        /// Existing clone to export from. Without it, the pinned commit is
        /// fetched into the isolated scratch directory.
        #[arg(long)]
        source: Option<PathBuf>,
        #[arg(long)]
        out_json: Option<PathBuf>,
        #[arg(long)]
        out_md: Option<PathBuf>,
    },
    /// Compare candidate benchmark JSON against a baseline JSON and detect regressions.
    Compare {
        #[arg(long)]
        baseline: PathBuf,
        #[arg(long)]
        candidate: PathBuf,
        /// Repository id when comparing against a multi-repo historical summary.json.
        #[arg(long)]
        repo: Option<String>,
        #[arg(long, default_value_t = 15.0)]
        max_latency_regression_pct: f64,
        #[arg(long, default_value_t = 1.5)]
        max_savings_drop_pp: f64,
        #[arg(long)]
        out_json: Option<PathBuf>,
        #[arg(long)]
        out_md: Option<PathBuf>,
    },

    // ---- Minimal CLI compatibility interface for migrated scripts ----

    /// Compatibility: initialize and index a project directory.
    Init {
        path: Option<PathBuf>,
        #[arg(long)]
        no_git_hook: bool,
        #[arg(long)]
        cpu_usage: Option<String>,
    },

    /// Compatibility: sync an initialized project directory.
    Sync {
        path: Option<PathBuf>,
        #[arg(short, long)]
        force: bool,
    },

    /// Compatibility: show index statistics.
    Status {
        path: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },

    /// Compatibility: run retrieval benchmark on an initialized project (`tokensave bench`).
    Bench {
        path: Option<PathBuf>,
        #[arg(long)]
        queries: Option<PathBuf>,
        #[arg(long, default_value_t = 20)]
        max_nodes: usize,
        #[arg(long)]
        json: bool,
    },

    /// Compatibility: run stdio MCP server (`tokensave serve`).
    Serve {
        #[arg(short, long)]
        path: Option<String>,
        #[arg(long)]
        timings: bool,
        #[arg(long)]
        idle_timeout: Option<u64>,
        #[arg(long)]
        watch: bool,
    },

    /// Compatibility: invoke an MCP tool handler directly (`tokensave tool ...`).
    Tool {
        #[command(subcommand)]
        sub: ToolSubcommand,
    },

    /// Compatibility: export one file to Graphify JSON (`tokensave graphify-export`).
    GraphifyExport {
        #[arg(long)]
        project: Option<PathBuf>,
        #[arg(long)]
        file: String,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value_t = 1000)]
        max_nodes: usize,
        #[arg(long, default_value_t = 5000)]
        max_edges: usize,
    },

    /// Compatibility: disable telemetry upload counter in the active HOME.
    DisableUploadCounter,

    /// Hidden worker entrypoint for subprocess extraction compatibility.
    #[command(hide = true, name = "extract-worker")]
    ExtractWorker,
}

impl Commands {
    /// What a benchmark tests. `None` for the commands that print or compare
    /// reports, and for the ones that other benchmarks start.
    fn tested(&self) -> Option<Tested> {
        match self {
            Self::Agent {
                command: AgentCommand::Run { .. },
            } => Some(Tested::External),
            Self::Retrieval {
                external_bin,
                use_env_bin,
                ..
            } if external_bin.is_some() || *use_env_bin => Some(Tested::External),
            Self::Index { .. }
            | Self::Resolution { .. }
            | Self::Retrieval { .. }
            | Self::Mcp { .. }
            | Self::EdgeProbe { .. }
            | Self::Weekly(_) => Some(Tested::Runner),
            Self::Agent { .. }
            | Self::Info
            | Self::Compare { .. }
            | Self::Init { .. }
            | Self::Sync { .. }
            | Self::Status { .. }
            | Self::Bench { .. }
            | Self::Serve { .. }
            | Self::Tool { .. }
            | Self::GraphifyExport { .. }
            | Self::DisableUploadCounter
            | Self::ExtractWorker => None,
            _ => Some(Tested::External),
        }
    }
}

#[derive(Subcommand)]
enum ToolSubcommand {
    Search {
        query: String,
        #[arg(long)]
        project: Option<PathBuf>,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
    Rename {
        #[arg(long)]
        project: Option<PathBuf>,
        #[arg(long)]
        symbol: String,
        #[arg(long)]
        new_name: Option<String>,
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        dry_run: bool,
        #[arg(long)]
        json: bool,
    },
}

fn write_optional(path: Option<&PathBuf>, content: &str) -> Result<(), String> {
    if let Some(p) = path {
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("create dir {}: {e}", parent.display()))?;
            }
        }
        std::fs::write(p, content).map_err(|e| format!("write {}: {e}", p.display()))?;
    }
    Ok(())
}

fn main() {
    // Handle hidden extract-worker before starting Tokio runtime.
    if std::env::args().nth(1).as_deref() == Some(tokensave_core::extraction_worker::WORKER_SUBCOMMAND) {
        tokensave_core::extraction_worker::run_worker();
    }

    init_bench_host();
    let cli = Cli::parse();
    if let Some(notice) = cli.command.tested().and_then(manifest::published_notice) {
        eprintln!("{notice}");
    }

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("create tokio runtime");

    let exit_code = match rt.block_on(shutdown::until_interrupted(dispatch(cli))) {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!("tokensave-bench: {e}");
            2
        }
    };
    std::process::exit(exit_code);
}

async fn dispatch(cli: Cli) -> Result<bool, String> {
    match cli.command {
        Commands::Corpus(args) => tokensave_benchmarks::corpus_bench::run(args).await,
        Commands::CpuProfiles(args) => {
            tokensave_benchmarks::cpu_profiles::run(args).await?;
            Ok(true)
        }
        Commands::McpFootprint(args) => {
            tokensave_benchmarks::mcp_footprint::run(args).await?;
            Ok(true)
        }
        Commands::McpProbe(args) => tokensave_benchmarks::mcp_probe::run(args).await,
        Commands::PluginHooks(args) => tokensave_benchmarks::plugin_hooks::run(args).await,
        Commands::SearchQuality(args) => tokensave_benchmarks::search_quality::run(args).await,
        Commands::Interop(args) => tokensave_benchmarks::interop::run(args).await,
        Commands::McpCalls(args) => tokensave_benchmarks::mcp_calls::run(args).await,
        Commands::RetrievalRepos(args) => tokensave_benchmarks::retrieval_repos::run(args).await,
        Commands::McpLoad(args) => tokensave_benchmarks::mcp_load::run(args).await,
        Commands::Workspace(args) => tokensave_benchmarks::workspace_bench::run(args).await,
        Commands::GraphifyCompat(args) => {
            tokensave_benchmarks::graphify_bench::run_compat(args).await?;
            Ok(true)
        }
        Commands::GraphifyCoexistence(args) => {
            tokensave_benchmarks::graphify_bench::run_coexistence(args).await?;
            Ok(true)
        }
        Commands::ResolverPrecision(args) => {
            tokensave_benchmarks::resolver_precision::run(args).await?;
            Ok(true)
        }
        Commands::TokenSavior(args) => tokensave_benchmarks::token_savior::run(args).await,
        Commands::McpStartup(args) => tokensave_benchmarks::mcp_startup::run(args).await,
        Commands::ProfileOverhead(args) => {
            tokensave_benchmarks::profile_overhead::run(args).await?;
            Ok(true)
        }
        Commands::Agent { command } => {
            tokensave_benchmarks::agent_bench::dispatch(command).await?;
            Ok(true)
        }
        Commands::Weekly(args) => tokensave_benchmarks::weekly::run(args).await,
        Commands::Info => {
            let doc = serde_json::json!({
                "build": BuildInfo::current(),
                "hardware": HardwareInfo::collect(),
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        Commands::Retrieval {
            project,
            name,
            queries,
            runs,
            max_nodes,
            cpu_usage,
            external_bin,
            use_env_bin,
            out_json,
            out_md,
            website_out,
            language,
            repo_url,
        } => {
            let proj_name = name.unwrap_or_else(|| {
                project
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("project")
                    .to_string()
            });
            let ext = match external_bin {
                None if use_env_bin => {
                    let binary = std::env::var_os("TOKENSAVE_BIN");
                    Some(binary.ok_or("--use-env-bin needs TOKENSAVE_BIN")?.into())
                }
                external_bin => external_bin,
            };
            let res = run_retrieval_suite(
                &project,
                &proj_name,
                queries.as_deref(),
                runs,
                max_nodes,
                &cpu_usage,
                ext.as_deref(),
            )
            .await?;
            let json_str = serde_json::to_string_pretty(&res).map_err(|e| e.to_string())?;
            let md_str = render_retrieval_suite_markdown(&res);
            write_optional(out_json.as_ref(), &json_str)?;
            write_optional(out_md.as_ref(), &md_str)?;
            if let Some(wpath) = website_out.as_ref() {
                let web = to_website_retrieval_export(&res, &language, &repo_url);
                let web_str = serde_json::to_string_pretty(&web).map_err(|e| e.to_string())?;
                write_optional(Some(wpath), &web_str)?;
            }
            if out_md.is_none() && out_json.is_none() {
                print!("{md_str}");
            }
            Ok(res.passed)
        }
        Commands::Mcp {
            project,
            name,
            warmup,
            iterations,
            cpu_usage,
            external_bin,
            probe_symbol,
            out_json,
            out_md,
        } => {
            let proj_name = name.unwrap_or_else(|| {
                project
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("project")
                    .to_string()
            });
            let res = run_mcp_benchmark(
                &project,
                &proj_name,
                warmup,
                iterations,
                &cpu_usage,
                external_bin.as_deref(),
                probe_symbol.as_deref(),
            )
            .await?;
            let json_str = serde_json::to_string_pretty(&res).map_err(|e| e.to_string())?;
            let md_str = render_mcp_markdown(&res);
            write_optional(out_json.as_ref(), &json_str)?;
            write_optional(out_md.as_ref(), &md_str)?;
            if out_md.is_none() && out_json.is_none() {
                print!("{md_str}");
            }
            Ok(res.passed)
        }
        Commands::Index {
            project,
            name,
            runs,
            sync_iterations,
            cpu_usage,
            out_json,
            out_md,
        } => {
            let proj_name = name.unwrap_or_else(|| {
                project
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("project")
                    .to_string()
            });
            let res =
                run_index_benchmark(&project, &proj_name, runs, sync_iterations, &cpu_usage)
                    .await?;
            let json_str = serde_json::to_string_pretty(&res).map_err(|e| e.to_string())?;
            let md_str = render_index_markdown(&res);
            write_optional(out_json.as_ref(), &json_str)?;
            write_optional(out_md.as_ref(), &md_str)?;
            if out_md.is_none() && out_json.is_none() {
                print!("{md_str}");
            }
            Ok(res.passed)
        }
        Commands::Resolution {
            project,
            name,
            runs,
            warmup,
            multi_file_count,
            edit_files,
            cpu_usage,
            profile,
            out_json,
            out_md,
        } => {
            let proj_name = name.unwrap_or_else(|| {
                project
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("project")
                    .to_string()
            });
            let config = ResolutionBenchConfig {
                runs,
                warmup,
                multi_file_count,
                edit_files,
                cpu_usage,
                profile: profile == "light",
            };
            let res = run_resolution_benchmark(&project, &proj_name, &config).await?;
            let json_str = serde_json::to_string_pretty(&res).map_err(|e| e.to_string())?;
            let md_str = render_resolution_markdown(&res);
            write_optional(out_json.as_ref(), &json_str)?;
            write_optional(out_md.as_ref(), &md_str)?;
            if out_md.is_none() && out_json.is_none() {
                print!("{md_str}");
            }
            Ok(res.passed)
        }
        Commands::EdgeProbe {
            spec,
            source,
            out_json,
            out_md,
        } => {
            let spec = edge_probe::load_spec(&spec)?;
            let res = edge_probe::run_edge_probe(&spec, source.as_deref()).await?;
            let json_str = serde_json::to_string_pretty(&res).map_err(|e| e.to_string())?;
            let md_str = edge_probe::render_markdown(&res);
            write_optional(out_json.as_ref(), &json_str)?;
            write_optional(out_md.as_ref(), &md_str)?;
            if out_md.is_none() && out_json.is_none() {
                print!("{md_str}");
            }
            Ok(res.passed)
        }
        Commands::Compare {
            baseline,
            candidate,
            repo,
            max_latency_regression_pct,
            max_savings_drop_pp,
            out_json,
            out_md,
        } => {
            let cfg = RegressionConfig {
                max_latency_regression_pct,
                max_savings_drop_pp,
                fail_on_empty_query_increase: true,
            };
            let cmp = compare_files(&baseline, &candidate, repo.as_deref(), &cfg)?;
            let json_str = serde_json::to_string_pretty(&cmp).map_err(|e| e.to_string())?;
            let md_str = render_comparison_markdown(&cmp);
            write_optional(out_json.as_ref(), &json_str)?;
            write_optional(out_md.as_ref(), &md_str)?;
            if out_md.is_none() && out_json.is_none() {
                print!("{md_str}");
            }
            Ok(cmp.passed)
        }
        Commands::Init {
            path,
            no_git_hook: _,
            cpu_usage,
        } => {
            compat::cmd_init(path, cpu_usage).await?;
            Ok(true)
        }
        Commands::Sync { path, force } => {
            compat::cmd_sync(path, force).await?;
            Ok(true)
        }
        Commands::Status { path, json } => {
            compat::cmd_status(path, json).await?;
            Ok(true)
        }
        Commands::Bench {
            path,
            queries,
            max_nodes,
            json,
        } => {
            compat::cmd_bench(path, queries, max_nodes, json).await?;
            Ok(true)
        }
        Commands::Serve {
            path,
            timings,
            idle_timeout,
            watch,
        } => {
            compat::cmd_serve(path, timings, idle_timeout, watch).await?;
            Ok(true)
        }
        Commands::Tool { sub } => match sub {
            ToolSubcommand::Search {
                query,
                project,
                limit,
            } => {
                compat::cmd_tool_search(project, query, limit).await?;
                Ok(true)
            }
            ToolSubcommand::Rename {
                project,
                symbol,
                new_name,
                dry_run,
                json: _,
            } => {
                compat::cmd_tool_rename(project, symbol, new_name, dry_run).await?;
                Ok(true)
            }
        },
        Commands::GraphifyExport {
            project,
            file,
            output,
            max_nodes,
            max_edges,
        } => {
            compat::cmd_graphify_export(project, file, output, max_nodes, max_edges).await?;
            Ok(true)
        }
        Commands::DisableUploadCounter => {
            compat::cmd_disable_upload_counter()?;
            Ok(true)
        }
        Commands::ExtractWorker => {
            tokensave_core::extraction_worker::run_worker();
        }
    }
}
