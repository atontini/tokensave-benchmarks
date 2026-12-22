# Changelog

All notable changes to this repository are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

No benchmark release has been tagged yet. The changes below are on `main`.

### Changed

- **`helix-undo-branch-test` removed.** It passed 1 of 12 trials in three
  calibrations (#60, #62, #64), and in every failing trial that compiled the
  agent's tests already failed with the fix in place, so it could not compare
  the arms. The test-writing grader and its tests stay (Refs #52).
- **Clearer prompts for the new Helix tasks.** After two calibrations (#60, #62) in
  which 1 of 16 trials passed, `helix-short-hex` now states that a theme must never
  panic on a malformed color, including one with non-ASCII characters, which a
  held-out test checks. `helix-undo-branch-test` now describes an edit sequence
  that shows the bug. Results from the earlier prompts are not comparable (Refs #52).
- **Core and MCP pins.** `tokensave-core` moves from `=0.1.5` to `=0.1.9` and
  `tokensave-mcp` from `=0.2.1` to `=0.2.6`, so local overrides of current
  core and MCP checkouts resolve (Refs #15).
- **Language-agnostic corpus correctness CI.** The ABAP-only CI job is now
  `corpus-regression`, with one matrix entry per language corpus: language,
  pinned reference binary, lockfile and baseline. ABAP with RC.6 is the only
  entry, and its report is uploaded as `corpus-abap-rc6`. Java stays out of
  per-PR CI because of its build cost.
- **No CI for results-only changes.** Pull requests and pushes that only
  change `benchmarks/*/results/**` or `historical/**` do not start CI.

### Added

- **Model option for the agent pilot.** `--model sonnet-5-6` runs every call
  with `claude-sonnet-5-6`. The default is still `claude-haiku-4-5-20251001`.
  The plan records the model, and a session that reports a different model
  stops the run (Refs #52).
- **Test results in agent-pilot records.** Trials graded with Cargo now record
  `test_score`: test counts and the names of the held-out tests that failed
  for feature and bug tasks, and the counts of the agent's tests with and without
  the fix for the test-writing task. Names chosen by the agent are never
  recorded (Refs #52).
- **Test-writing task for the agent pilot.** `helix-undo-branch-test` asks the agent to
  write a regression test for a fixed bug in Helix's undo tree. It starts from the
  upstream fix `199fb1bd`. A new `TestGrader` runs the agent's new test files with the
  fix and with the fix reverted by a stored patch: a pass needs every test to pass with
  the fix and libtest to report a failed test without it. A test process that exits
  without one is `test_run_failed`, and a build or run past its limit is `timed_out`. Before any trial it checks the same with the
  upstream regression test. The Cargo graders now share one checkout and `cargo test`
  helper. No live trial has run (Refs #52).
- **Feature task for the agent pilot.** `helix-short-hex` asks the agent to add the
  `#RGB` and `#RGBA` color forms to Helix themes. It starts from the parent of the
  upstream commit `e3fd0b17`, and its held-out tests are adapted from that commit and use
  only the public API. Two of the five pass at the pinned revision, and three when only
  one of the two files is changed. The upstream change itself passes four: a malformed
  color with a multibyte character at byte 4 makes it panic instead of ignoring the
  color, as the task requires. The same change with a safe slice passes all five. No live
  trial has run (Refs #52).
- **Cargo grader for other repositories.** A task graded with Cargo tests now names the
  crate that holds its held-out tests, the directories that a patch may change, and the
  package and feature arguments. The grader commits the held-out tests in its own
  checkout and resets to that commit between trials, so an editable directory may
  contain them, and rejects a patch that writes them. The `tokensave-core` bug tasks
  keep their settings, so their grading is unchanged (Refs #52).
- **Impact analysis task for the agent pilot.** `helix-field-impact` asks which
  functions in the Helix editor stop compiling when a struct gains a field. The Rust
  compiler supplied the expected answer. The sites are uses of the struct, not calls
  (Refs #52).
- **Distinct function names in agent pilot search records.** `answer_score.names_found`
  counts a name shared by several expected functions once, and `names_expected` gives
  the number of distinct names. Counts for the earlier search tasks are unchanged,
  because their names do not repeat (Refs #52).
- **Context overhead in agent pilot reports.** Trials record the input tokens of each
  model call, so reports separate an arm's fixed context from its tool results.
  Trajectories split response sizes and errors by native and TokenSave tools, and count
  tool searches and retries. The manifest records the size of the TokenSave server's
  instructions and tool schemas (Refs #52).
- **Claude Code version check for the agent pilot.** `--expect-claude-version` stops a
  run before any agent call when another version is installed. The runner also checks
  the version that each session reports (Refs #52).
- **Subscription login for the agent pilot.** Live runs accept a token from
  `claude setup-token` in `CLAUDE_CODE_OAUTH_TOKEN`, and keep Claude Code in an isolated
  home (Refs #52).
- **Missing entries in agent pilot search records.** `answer_score.missing` lists the
  expected entries that an answer left out, so an incomplete answer can be traced to
  a specific caller. It holds no answer text (Refs #3, #52).
- **Search task in an unrelated repository.** `helix-home-path-callers` asks the
  agent pilot for every caller of a function in the Helix editor, so caller search
  is no longer measured only on TokenSave's own code (Refs #3).
- **Arm selection for the agent pilot.** `--arms` runs only the listed arms, such
  as `baseline,tokensave_guided`, so a larger run does not pay for an arm it does
  not need (Refs #3).
- **Rules comparison for the agent pilot.** `--compare-rules FILE` runs the rules
  that `tokensave install` writes against the rules text in a file, without the
  other arms. The report adds `rules_comparison` (Refs #3).
- **Stale call records task for the agent pilot.** `--task undecided-calls`
  asks the agent to fix a `tokensave-core` bug in incremental updates and
  full rebuilds. The grader checks that both operations discard stale records
  and preserve records for existing callers (Refs #3).
- **Bug tasks for the agent pilot.** `--task java-enum-members` and
  `--task worktree-config` ask the agent to find and fix a real `tokensave-core`
  bug from its symptom. Only the first symptom suggests the file. Held-out and
  existing Cargo tests grade the patch (Refs #3).
- **Guided arm for the agent pilot.** `tokensave-bench agent` accepts
  `--guided`, which adds a TokenSave arm with the rules text from
  `tokensave install`. Rules installation uses the configured timeout.
  Reports compare the guided arm with the TokenSave and baseline arms (Refs #3).
- **Code search task for the agent pilot.** `tokensave-bench agent` accepts
  `--task`. `source-reader-callers` asks for a function described by behavior
  and all of its production callers in `tokensave-core`, and grades the exact
  set (Refs #3). The existing patch task stays the default.
- **Tool response sizes.** Agent pilot trajectories report tool-result bytes
  per run and per tool for both arms. Pairs report the differences and flag
  fewer retrieval calls with more input tokens (Refs #32).
- **Paired agent pilot summaries.** Report matched-model metric differences,
  sample counts, outcome totals and per-pair tool trajectory summaries (Refs #3).
  Exclude confirmed MCP treatment mismatches even when the agent fails.
  Measure native follow-up after the first TokenSave tool result.
- **Rust agent pilot.** `tokensave-bench agent` plans, runs, grades, and
  reports a budgeted paired evaluation on a pinned Rust patch task (Refs #3).
- **Resolution phase benchmark.** `tokensave-bench resolution` measures a
  cold full index and syncs after no-op, comment-only, one-file semantic,
  multi-file semantic and forced full resolution (`TOKENSAVE_FULL_RESOLVE=1`)
  edits on an isolated copy. Each scenario reports p50/p95 wall time, per-sample
  peak RSS (Linux) and the engine's own phase breakdown from the
  `tokensave-core` profiler, including the `resolve.*` steps when the core has
  them (tokensave-dev/tokensave-core#77). `--profile off` measures wall time
  without profiler overhead.
- **Dependency source in the manifest.** `build.core_source`/`core_revision`
  and `build.mcp_source`/`mcp_revision` record whether `tokensave-core` and
  `tokensave-mcp` come from the registry, a Git revision or a local path
  override (`TOKENSAVE_BENCH_CORE_REVISION`/`TOKENSAVE_BENCH_MCP_REVISION` at
  build time), so a run against a local checkout is not mistaken for the
  published crate of the same version.
- **Held-out agent patch task.** Grade a report-loader fix on a pinned
  benchmark checkout using harness-owned tests and a source-file allowlist.
- **Pinned Java corpus benchmark.** Run the corpus runner with
  `--language java` on pinned Kafka and Spring Framework commits. The cases
  check overload selection with same-named negative controls, inherited and
  anonymous-class calls, enum and nested members, and the absence of generated
  message classes. Edges and symbols can pin a declaration line, symbol checks
  report presence or absence, and MCP cases can list forbidden records. The ABAP
  runner is now `benchmarks/corpus_benchmark.py`; its default ABAP profile,
  report keys and baseline are unchanged.
- **Budgeted agent A/B pilot.** Run paired native and TokenSave trials on
  pinned repository tasks with Claude Haiku, isolated trial state, per-run
  and per-trial spend controls, sanitized trajectories, and matched reports.
- **ABAP correctness regression check.** Validate per-record MCP evidence,
  report missing graph endpoints and same-named targets, and check new misses
  against the pinned RC.6 baseline in CI. The runner supports repeated index
  builds and alternates MCP and grep trial order.
- **ZAPCommander FORM/PERFORM fixture.** Query the indexed lowercase
  `status_0100` symbol so the caller check reaches its ABAP call site.
- **Pinned ABAP corpus benchmark.** Measures file discovery, cold indexing,
  sampled call and type edges, and answer-checked stdio MCP retrieval against
  scoped Git grep across five public repositories.
- **Rattle probe corpus and `edge-probe` command.** Adds retrieval queries for
  Anthropic's Rattle examples at `3237c14`, and `tokensave-bench edge-probe`,
  which verifies a pinned commit, exports the sample into a fresh isolated
  project, indexes it with the full-tier build and fails unless every expected
  call edge appears in both `tokensave_callers` and `tokensave_callees` as a
  direct one-hop `calls` row, matched by file and name. Reference-only and
  trait-dispatch rows do not count. `benchmarks/edges/rattle-examples.toml`
  expects `compile` → `evaluate`. Rattle needs tokensave-core#111, which no
  published Core includes yet; the README gives the tested override.
- **Standalone `tokensave-bench` runner.** Drives published `tokensave-core`
  (`0.1.5`) and `tokensave-mcp` (`0.2.1`) directly in-process with zero
  dependency on the `tokensave` CLI crate, or measures an external binary
  through `--external-bin` / `TOKENSAVE_BIN`. Supports `lite`, `medium` and
  `full` language feature tiers, both the published crates.io `libsql 0.10.0`
  backend and the patched vendored `libsql 0.10.0` backend
  (`--config .cargo/patched-libsql.toml`), strict sandboxed environment
  isolation (`IsolatedEnv`, with telemetry and update checks disabled), and
  subcommands for retrieval (`retrieval`), baseline comparison (`compare`), MCP
  latency (`mcp`), indexing and sync (`index`) and CLI-compatible harness
  dispatch.
  ([#1](https://github.com/tokensave-dev/tokensave-benchmarks/pull/1))
- **Migrated benchmark suites and methodological guards.** Hosts the Criterion
  micro-benchmarks (`large_repos`, `db_workloads`, `language_detection`),
  single-file extractor micro-benchmark (`bench_extract`), libSQL/Turso FTS
  compatibility probes (`benchmarks/db-compat/`), multi-repository retrieval
  harness (`benchmarks/retrieval/`), MCP startup and footprint probes, CPU and
  RAM contention profiles, resource-management micro-harnesses, LSP
  resolver-precision harness (`scripts/resolver-precision/`), competitor
  comparisons (`Token-Savior`, `Graphify`, `tsbench`) and end-to-end Claude Code
  workflow harness (`scripts/agent-bench/`). Enforces pinned repository commits,
  strict failure exclusion from timing samples, separate direct handler vs
  in-process MCP vs stdio JSON-RPC round-trip latency, child RSS and Linux PSS
  reporting, retrieval quality guards and graph SHA-256 determinism checks; see
  [`METHODOLOGY.md`](METHODOLOGY.md).
  ([#1](https://github.com/tokensave-dev/tokensave-benchmarks/pull/1))
- **Immutable historical archive and 7.19.1 baseline.** Preserves prior
  measurements from `tokensave-cli` unmodified under
  [`historical/`](historical/INDEX.md), including the December 6, 2026
  `TokenSave 7.19.1` retrieval baseline under
  `historical/retrieval/2026-12-06-tokensave-7.19.1/`.
  ([#1](https://github.com/tokensave-dev/tokensave-benchmarks/pull/1))
- **Result schemas and CI regression workflows.** Publishes versioned consumer
  schemas ([`schemas/benchmark-result.v1.schema.json`](schemas/benchmark-result.v1.schema.json)
  and [`schemas/website-benchmarks.v1.schema.json`](schemas/website-benchmarks.v1.schema.json))
  alongside pull-request smoke checks across backend and feature-tier
  combinations, weekly scheduled regression runs and manual `workflow_dispatch`
  runs.
  ([#1](https://github.com/tokensave-dev/tokensave-benchmarks/pull/1))

### Security

- Replace yanked Serde packages in both lockfiles. The database compatibility
  probes now build only libSQL's local engine and use patched JSON, Rustix and
  Zstandard dependencies.
