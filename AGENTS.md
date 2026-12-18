# AGENTS.md — Repository Rules for `tokensave-benchmarks`

## Repository Ownership Boundaries

- **Benchmark infrastructure belongs in `tokensave-benchmarks`.**
  This includes benchmark runners, query datasets, Criterion suites, profiling
  scripts, competitor comparison harnesses, CI regression workflows, website
  export schemas, and historical archives.
- **Implement every benchmark directly in Rust in `tokensave-benchmarks`.**
  Put benchmark execution and measurement in the Rust benchmark runner or a
  Cargo benchmark target. Do not use standalone Python scripts or Python
  wrappers to implement or run benchmarks.
- **Engine improvements belong in `tokensave-core`.**
  Never copy or fork indexing, extraction, resolution, graph, or context engine
  logic into `tokensave-benchmarks`. If a benchmark requires an engine API that
  `tokensave-core` does not yet expose, document it in
  [`docs/API-LIMITATIONS.md`](docs/API-LIMITATIONS.md) and open a minimal PR
  against `tokensave-core`.
- **MCP server improvements belong in `tokensave-mcp`.**
  Never duplicate MCP dispatch, transport, or tool definitions here.
- **Zero dependency on `tokensave` (CLI crate).**
  `Cargo.toml` must depend only on `tokensave-core` and `tokensave-mcp`. To
  measure the production CLI binary, invoke it as an external process via
  `--external-bin` or `TOKENSAVE_BIN`.
- **Do not make unrelated changes to `tokensave-cli`.**
  Do not delete `tokensave-cli/benchmarks` or `tokensave-cli/benches` until
  this repository has achieved reviewed functional parity.

## Task-specific guidance

Before planning or editing, read the relevant files below in full. Read all
applicable files for cross-cutting tasks. These files are mandatory within
their scope. Before editing agent guidance, read every topic file and preserve
its rules. Paths in the topic files are relative to the repository root.

- [AGENTS-releases.md](AGENTS-releases.md) for changelog entries, tagging and release announcements.
- [AGENTS-github.md](AGENTS-github.md) for issue triage and labels.

## Isolation Rules (Non-Negotiable)

1. Every benchmark and test MUST run with isolated `HOME`, `USERPROFILE`,
   `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, `XDG_DATA_HOME`, and `.tokensave/`
   directories.
2. Never modify the user's real `~/.tokensave`, registered projects, Git hooks,
   or existing project indexes.
3. Disable telemetry (`TOKENSAVE_TELEMETRY=off`, `DO_NOT_TRACK=1`,
   `upload_enabled = false`), update checks (`TOKENSAVE_UPDATE_CHECK=off`),
   auto-init (`TOKENSAVE_AUTO_INIT=0`), and agent maintenance
   (`TOKENSAVE_SKIP_AGENT_MAINTENANCE=1`) during every controlled run.
4. Destructive or write-operation benchmarks MUST run on disposable copies or
   RAII-owned scratch directories (`ScratchDir`) and never touch unrelated
   working-tree files.

## Historical Archive Rules

1. Never edit, reformat, or overwrite measurements under `historical/`.
2. Never present historical measurements (including the December 6, 2026
   `TokenSave 7.19.1` retrieval baseline) as measurements of the `8.0.0`
   (`tokensave-core` / `tokensave-mcp`) architecture.
3. When comparing against a historical baseline, explicitly disclose differences
   in architecture, database backend, extraction mode, and hardware.

## Correctness & Reproducibility Standards

- Pin all benchmark repository clones to immutable tags and verify exact commit SHAs.
- Record build features (`lite`/`medium`/`full`), `db_backend` (`patched` vs
  `registry`), `extraction_mode` (`subprocess` vs `in-process`), `Cargo.lock`
  SHA-256, `rustc` version, OS/hardware, seed, warm-up, and repetition counts.
- Failed operations (`Err`, JSON-RPC `error`, or `result.isError == true`) MUST
  NEVER be counted as timing samples; record them as explicit failures.
- Keep direct handler latency (`handle_tool_call`) strictly separated from full
  MCP JSON-RPC round-trip latency (`McpServer` / stdio).
