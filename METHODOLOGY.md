# Benchmark Methodology & Integrity Standards

This document defines the measurement rules for `tokensave-benchmarks` and
documents the methodological weaknesses audited and fixed during migration from
`tokensave-cli`.

## 1. Audited Weaknesses & Fixes

| Weakness in legacy harnesses | Root cause | Fix implemented in `tokensave-benchmarks` |
|---|---|---|
| **Unpinned repository revisions** | `run_benchmarks.py` cloned default branch `HEAD`; `retrieval/run.sh` reused cached repos without verifying `HEAD`; `tsbench` cloned `Mibayy/tsbench` `HEAD`. | `PINNED_REPOS` in `run_benchmarks.py` and `REPOS` in `retrieval/run.sh` pin explicit tags **and** verify `git rev-parse HEAD == expected_commit` before running. `--skip-clone` now fails fast if a repo is missing. |
| **Inconsistent memory measurement methods** | `run_benchmarks.py` compared Python `tracemalloc` (heap-only) vs cumulative `getrusage(RUSAGE_CHILDREN).ru_maxrss` deltas (which returned `0` whenever a prior child had a larger peak); Linux `/proc` scripts summed per-process RSS (double-counting shared pages). | `run_benchmarks.py` uses per-child `os.wait4` `ru_maxrss` and explicitly tags units (`python_tracemalloc_heap_bytes` vs `os_wait4_child_ru_maxrss_bytes`). `tokensave-bench index` and `cpu_profiles.py` record Linux PSS from `/proc/<pid>/smaps_rollup` alongside RSS. |
| **Failed tool calls counted as timing samples** | `benches/large_repos.rs` turned `Err(_)` into `Value::Null` inside Criterion's timed loop; `run_benchmarks.py` averaged `_meta.duration_us` without checking `error` or `result.isError`. | `benches/large_repos.rs` pre-validates queries and panics on runtime error. `Recorder` (`src/stats.rs`), `tokensave-bench mcp`, and `run_benchmarks.py` exclude every failed call from timing samples and record `errors` explicitly. |
| **Direct handler vs full MCP round-trip conflation** | Criterion `large_repos` measured `handle_tool_call` directly while `mcp_footprint.py` measured wall-clock stdio round-trip and `run_benchmarks.py` reported `_meta.duration_us` only. | `tokensave-bench mcp` measures and reports `direct_handler`, `mcp_inprocess_roundtrip` (`McpServer` + `ChannelTransport`), and `mcp_stdio_roundtrip` separately, plus a `protocol_overhead_us` table. `run_benchmarks.py` and `mcp_footprint.py` report both handler and round-trip latencies. |
| **Query selection bias** | `mcp_footprint.py` hardcoded `tokensave-cli`-specific search terms (`McpServer`, `Toolset`); `benchmarks/queries/default.toml` contains generic prompts that may not apply equally to every repo. | `mcp_footprint.py` defaults to repository-agnostic search terms and accepts `--search-queries`. `METHODOLOGY.md` and every report disclose generic query-set limitations. |
| **Retrieval quality regressions hidden by token savings** | Reporting only `mean_savings_pct` allows an engine change that returns fewer or empty results to look like higher "savings". | `tokensave-bench retrieval`, `retrieval/summarize.py`, and `tokensave-bench compare` track `nodes_returned`, `files_referenced`, `empty_queries`, and `weighted_savings_pct`. `compare` fails if `empty_queries` increases (`fail_on_empty_query_increase = true`). |
| **Non-deterministic indexing results** | Heavy-load runs in Dec 2026 showed occasional variance in per-question matched files across fresh index builds. | `tokensave-bench retrieval` and `tokensave-bench index` compute a canonical SHA-256 over sorted `(files, nodes, edges)` after each build and report `deterministic_graph` and `deterministic_tokens` (plus min–max ranges across `RUNS`). |
| **Inconsistent CPU profiles** | Unpinned `init` triggers a hardware probe that varies with transient host load; legacy scripts did not strip `TOKENSAVE_WORKERS` / `RAYON_NUM_THREADS` / `TOKENSAVE_CPU_USAGE`. | `IsolatedEnv` writes an offline `config.toml` with `[benchmark] enabled = false, auto_run = false`, pins `TOKENSAVE_CPU_USAGE` (default `balanced`), and unsets `TOKENSAVE_WORKERS` and `RAYON_NUM_THREADS`. |
| **Cold vs warm cache conflation** | Sequential runs in `mcp_footprint.py`, `run_benchmarks.py`, and `retrieval/run.sh` labeled runs "cold" even though OS page cache remained warm after run 1. | Every `RunManifest` records `cache_state` explicitly (`warm`, `warm-os-cold-index`, or `cold`), and discloses when OS page caches are not flushed (flushing requires root privileges). |

## 2. Mandatory Disclosures

Every published comparison or report MUST disclose:

1. **Architecture & versions:** `tokensave-core` version, `tokensave-mcp` version,
   external CLI version (if any), and git commit hashes.
2. **Database backend:** `libsql-0.10.0-patched-vendored` vs
   `libsql-0.10.0-registry`, plus SQLite runtime version and `PRAGMA user_version`.
3. **Extraction mode:** `subprocess` (production `tokensave` binary) vs
   `in-process` (Rayon in `tokensave-bench`; see [`docs/API-LIMITATIONS.md`](docs/API-LIMITATIONS.md)).
4. **Measurement boundary:** direct library call vs in-process MCP JSON-RPC vs
   stdio subprocess MCP round-trip.
5. **Memory unit:** OS `ru_maxrss` vs Linux PSS vs language allocator heap (`tracemalloc`).
6. **Cache state & sample reliability:** warm vs cold OS/index state, warm-up
   iterations, repetition counts, and `p95_reliable` (`n >= 20`) / `p99_reliable`
   (`n >= 100`) flags.
7. **Historical vs current separation:** Historical results in `historical/`
   (such as the December 6, 2026 `7.19.1` retrieval benchmark) represent their
   original versions and hardware and are never relabeled as `8.0.0` results.

### Resolution benchmark

- Every sample restores the edit targets and runs an unmeasured sync first, so
  samples start from the same files and an up-to-date index.
- Phase timings come from `tokensave-core`'s profiler in light mode, with each
  sample wrapped in one profiler invocation so nested phases report exclusive
  time. Profiling overhead is part of wall time; publish wall-time comparisons
  from `--profile off` runs and phase breakdowns from `--profile light` runs.
- Disclose `build.core_source` and `build.core_revision`. A `path` source with
  an empty revision is not reproducible and must not be published.
- Peak RSS is this process's `VmHWM`, reset per sample through
  `/proc/self/clear_refs` (Linux only); extraction runs in-process.
- p95 is flagged reliable only from 20 samples (`--runs 20`).

## 3. Baseline Regression Policy

The December 6, 2026 retrieval benchmark (`historical/retrieval/2026-12-06-tokensave-7.19.1/summary.json`,
TokenSave `7.19.1`) serves as the initial baseline for evaluating the `8.0.0`
modular architecture.

Authoritative performance regression checks run on controlled hardware
(`vars.BENCHMARK_RUNNER` in GitHub Actions) to avoid shared-VM noise on
`ubuntu-latest`. Pull request CI runs fast smoke suites and infrastructure tests
on `ubuntu-latest` to catch functional, determinism, isolation, and contract
regressions early.
