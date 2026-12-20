# Contributing to `tokensave-benchmarks`

Thank you for contributing to TokenSave's benchmarking infrastructure.

## Where Changes Belong

- **Benchmark runners, datasets, schemas, scripts, CI workflows:** `tokensave-benchmarks` (this repo).
- **Indexing, extraction, resolution, graph, DB, context engine:** [`tokensave-core`](https://github.com/tokensave-dev/tokensave-core).
- **MCP server, tools, transport, hooks, registry:** [`tokensave-mcp`](https://github.com/tokensave-dev/tokensave-mcp).
- **CLI front-end UX:** [`tokensave-cli`](https://github.com/tokensave-dev/tokensave-cli).

## Adding or Updating a Benchmark Suite

1. **Use isolated environments.** Every new Rust benchmark must initialize
   `tokensave_benchmarks::host::init_bench_host()` and `IsolatedEnv::new(...)`.
   Every shell/Python script must set private `HOME`, `USERPROFILE`, `XDG_*`,
   and disable telemetry and update checks.
2. **Pin external repositories.** Always pin both tag/ref and full 40-char commit
   SHA, and assert `git rev-parse HEAD == expected_commit`.
3. **Never count errors as timing samples.** Use `tokensave_benchmarks::stats::Recorder`
   or equivalent explicit error separation.
4. **Emit machine-readable JSON + Markdown.** Conform to
   [`schemas/benchmark-result.v1.schema.json`](schemas/benchmark-result.v1.schema.json)
   (and [`schemas/website-benchmarks.v1.schema.json`](schemas/website-benchmarks.v1.schema.json)
   for website-published retrieval suites).
5. **Preserve historical results.** Never modify files in `historical/`. Add new
   dated directories when archiving a new release baseline.

## Verification Before Opening a PR

```bash
# 1. Verify zero CLI dependency
cargo tree -p tokensave-benchmarks | grep -E 'tokensave ' && exit 1 || true

# 2. Verify both libSQL backends build
cargo check --all-targets --no-default-features --features lite
cargo check --all-targets --config .cargo/patched-libsql.toml

# 3. Run Rust and Python infrastructure tests
cargo test --tests
python3 -m unittest discover -s benchmarks/tests -v
python3 -m unittest discover -s scripts/resolver-precision -v
python3 -m unittest discover -s scripts -p 'test_*.py' -v
```

## Rust coding style

For Rust changes, follow the [Rust style guide in AGENTS.md](AGENTS.md#rust-style-guide). It covers which sources are in scope, which rules take precedence, and what authors and reviewers check.
