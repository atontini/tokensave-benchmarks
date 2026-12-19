# tokensave-benchmarks

Standalone benchmarking repository for [TokenSave](https://github.com/tokensave-dev),
consuming `tokensave-core` and `tokensave-mcp` directly without depending on
the production `tokensave` CLI crate.

## Architecture

- **`tokensave-bench`** — standalone Rust runner implementing minimal offline
  host services (`BenchHostServices`, `BenchServeHost`), strict environment
  isolation (`IsolatedEnv`), and full reproducibility manifests (`RunManifest`).
- **Dual execution modes:**
  1. **Native library mode** — drives `tokensave-core` and `tokensave-mcp` directly
     in-process (`TokenSave`, `handle_tool_call`, `McpServer` + `ChannelTransport`).
  2. **External binary mode** — drives the production `tokensave` CLI binary or
     competitor binaries via `--external-bin` / `TOKENSAVE_BIN`.
- **Language feature tiers:** `lite`, `medium`, and `full` (default), forwarded
  directly to `tokensave-core`.
- **Dual libSQL backends:**
  - **Published registry backend (default):** `cargo build --release` links
    crates.io `libsql 0.10.0`.
  - **Patched vendored backend:** `cargo build --release --config .cargo/patched-libsql.toml`
    links `vendor/libsql` (`0.10.0` + failed-open handle fix `#704`).
  - Every benchmark result records `build.db_backend` and `build.db_backend_kind`.

## Quick Start

```bash
# Prepare from the latest Core and MCP main commits, then build with the effective lockfile
cargo source-bench --output target/source-run --patched
(
  bench_target="$PWD/target"
  cd target/source-run/benchmarks
  cargo build --locked --target-dir "$bench_target" --release --bin tokensave-bench \
    --config .cargo/patched-libsql.toml
)

# Inspect active versions, backend, features, and hardware
./target/release/tokensave-bench info

# Run retrieval benchmark (native) and export website-compatible JSON
./target/release/tokensave-bench retrieval \
  --project /path/to/repo \
  --name ripgrep \
  --runs 5 \
  --out-json target/retrieval.json \
  --out-md target/retrieval.md \
  --website-out target/website-retrieval.json

# Compare against the December 6, 2026 TokenSave 7.19.1 baseline
./target/release/tokensave-bench compare \
  --baseline historical/retrieval/2026-12-06-tokensave-7.19.1/summary.json \
  --candidate target/retrieval.json \
  --repo ripgrep

# Measure direct handler latency vs complete MCP JSON-RPC round-trip latency
./target/release/tokensave-bench mcp \
  --project src \
  --name tokensave-benchmarks \
  --warmup 10 \
  --iterations 100 \
  --external-bin "$(which tokensave)" \
  --out-json target/mcp.json \
  --out-md target/mcp.md

# Measure cold full index, warm no-op sync, incremental sync, determinism, and RSS/PSS
./target/release/tokensave-bench index \
  --project src \
  --name tokensave-benchmarks \
  --runs 3 \
  --out-json target/index.json \
  --out-md target/index.md

# Resolution phase breakdown: cold index, no-op/comment/semantic/multi-file
# edits and forced full resolution, with p50/p95, peak RSS and engine phases
./target/release/tokensave-bench resolution \
  --project /path/to/pinned/repo \
  --runs 20 \
  --warmup 1 \
  --cpu-usage performance \
  --out-json target/resolution.json \
  --out-md target/resolution.md
```

The preparer fetches each requested ref once and verifies that the runner and
MCP link the same Core checkout. It writes the resolved pair to
`target/source-run/sources.json` and the effective lockfile to
`target/source-run/benchmarks/Cargo.lock`. Use a new output directory for
each preparation and pass matching tier and backend flags to Cargo.

To reproduce a run, pass the recorded full SHAs as `--core-ref` and
`--mcp-ref`. Branches and tags are also supported. Use `--core-source` and
`--mcp-source` to fetch from local mirrors. For example, with sibling clones:

```bash
cargo source-bench --output target/source-repro --tier lite \
  --core-source ../tokensave-core --mcp-source ../tokensave-mcp \
  --core-ref refs/remotes/origin/main --mcp-ref refs/remotes/origin/main
```

Build that workspace with `--locked --no-default-features --features lite`.
For a published Core and MCP comparison, explicitly build from the repository
root with `cargo build --locked --release --bin tokensave-bench`. The output
records `registry` for the Core and MCP source fields.

## Weekly source benchmarks

The **Weekly Source Benchmarks** workflow runs on Sundays at 09:00 UTC and
can also be dispatched with explicit Core and MCP refs. It runs index and
incremental sync, retrieval, and direct, in-process JSON-RPC, and stdio MCP
latency on the Git-pinned profile fixture. It uploads `weekly.json`,
`weekly.md`, the raw suite reports and logs, `sources.json`, and the
effective `Cargo.lock` as a 90-day Actions artifact. Language corpora and
live agent trials are reported as skipped.

The workflow compares with the latest successful scheduled run on the
default branch. It reports incomparable results when the fixture, benchmark
revision, build configuration, workload settings, or host differ. Repeated
source pairs are labeled as repeats. Increased empty retrieval counts fail
a comparable run. If `BENCHMARK_RUNNER` selects a dedicated runner, set
`WEEKLY_DEDICATED_RUNNER=true` to flag performance changes for confirmation.
Thresholds default to 10% for indexing and
post-index RSS, and 15% for MCP latency and index size. The workflow accepts
repository variables `WEEKLY_INDEX_THRESHOLD_PCT`, `WEEKLY_MCP_THRESHOLD_PCT`,
`WEEKLY_MEMORY_THRESHOLD_PCT`, and `WEEKLY_SIZE_THRESHOLD_PCT`.

Run the same suite locally with a source-pinned runner from the Quick Start.

```bash
./target/release/tokensave-bench weekly --project benchmarks/profile-fixture \
  --fixture-revision "$(git rev-parse HEAD:benchmarks/profile-fixture)" \
  --output target/weekly-run
```

Add `--baseline /path/to/weekly.json` to compare with a saved report.

## Rust agent pilot

The `tokensave-bench agent` commands run the paired evaluation for
[#3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3). The
pilot uses Git, Claude Code, a TokenSave binary and `rustc` for the
held-out grader. Set `ANTHROPIC_API_KEY` for live runs. Use
`--repo-source /path/to/clone` to fetch the pinned task from a local mirror.

```bash
./target/release/tokensave-bench agent plan
./target/release/tokensave-bench agent run --out target/agent-pilot.jsonl
./target/release/tokensave-bench agent report --input target/agent-pilot.jsonl
```

By default the plan uses the pinned Haiku 4.5 model for three matched pairs
and one isolation preflight. It reserves 105 cents. Set
`--trial-budget-cents` and `--total-budget-cents` to change the limits.
The cap uses the agent's estimated cost. A missing cost counts as the full
trial cap when deciding whether to schedule another trial.

Each arm starts from a fresh checkout. The TokenSave arm builds its index
before agent timing and records index time separately. The held-out task
patches the Rust build script at a pinned benchmark revision. A separate
Rust test executable grades the changed file outside the agent checkout.
Results include outcomes, per-pair metrics, and tool event names and
timestamps. The runner omits prompts, answers, and tool arguments from the
result file.

## Benchmark Suites

| Suite | Location | Mode |
|---|---|---|
| Standalone runner (retrieval, MCP, index, resolution, compare) | `src/` (`tokensave-bench`) | Native + External |
| Held-out A/B agent pilot | `src/agent_bench/` (`tokensave-bench agent`) | Claude Code + TokenSave CLI |
| Retrieval multi-repo shell harness + summarizer | `benchmarks/retrieval/` | `tokensave-bench` or `TOKENSAVE_BIN` |
| Default query dataset | `benchmarks/queries/default.toml` | Shared |
| Criterion large-repo micro-benchmarks | `benches/large_repos.rs` | Native (`tokensave-core` + `tokensave-mcp`) |
| Database workload latency harness | `benches/db_workloads/` | Native (`tokensave-core`) |
| Language detection benchmark | `benches/language_detection.rs` | Native (`tokensave-core`) |
| Single-file C/C++ extractor micro-bench | `examples/bench_extract.rs` | Native (`tokensave-core`) |
| Database compatibility & Turso FTS probes | `benchmarks/db-compat/` | Standalone Rust crate |
| CPU & RAM profile contention harness | `benchmarks/cpu_profiles.py` | External / `tokensave-bench` |
| MCP startup, idle & footprint probes | `benchmarks/mcp_startup.py`, `benchmarks/mcp_footprint.py` | External / `tokensave-bench` |
| Resolver precision (LSP oracle) | `scripts/resolver-precision/` | External / `tokensave-bench` |
| ABAP indexing, graph quality and retrieval | [`benchmarks/abap/`](benchmarks/abap/) | External TokenSave CLI |
| Resource management micro-harnesses | `benchmarks/resource-management/` | Python / Rust |
| Graphify coexistence & export probes | `scripts/graphify/`, `scripts/graphify_probe.py` | External / `tokensave-bench` |
| Token-Savior comparison | `benchmarks/run_benchmarks.py` | External / `tokensave-bench` |
| `tsbench` 96-task agent integration | `benchmarks/tsbench/` | External / `tokensave-bench` |
| Profiler overhead harness | `scripts/profile-overhead.py` | `db_workloads` binary |
| End-to-end agent workflow harness | `scripts/agent-bench/` | Claude Code + `TOKENSAVE_BIN` |
| Immutable historical archive & 7.19.1 baseline | `historical/` (`historical/INDEX.md`) | Read-only reference |

## Running Infrastructure Tests

```bash
# Rust tests (automatically sandboxed to target/test-home via .cargo/config.toml)
cargo test --tests

# Python infrastructure tests
python3 -m unittest discover -s benchmarks/tests -v
python3 -m unittest discover -s scripts/resolver-precision -v
python3 -m unittest discover -s scripts -p 'test_*.py' -v
```

## Documentation

- [`CHANGELOG.md`](CHANGELOG.md) — notable changes to the benchmark runner, suites, methodology, and schemas.
- [`METHODOLOGY.md`](METHODOLOGY.md) — measurement methodology, methodological fixes, and disclosure rules.
- [`historical/INDEX.md`](historical/INDEX.md) — catalog of immutable historical results and the December 6, 2026 `7.19.1` baseline.
- [`docs/API-LIMITATIONS.md`](docs/API-LIMITATIONS.md) — upstream `tokensave-core` / `tokensave-mcp` API gaps and proposed minimal changes.
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — contribution and regression-testing guidelines.
- [`AGENTS.md`](AGENTS.md) — repository ownership and isolation rules for contributors and AI agents.
