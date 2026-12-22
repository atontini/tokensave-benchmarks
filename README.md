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
# Build standalone runner (patched libSQL, full language tier)
cargo build --release --bin tokensave-bench --config .cargo/patched-libsql.toml

# Build with published crates.io libSQL and lite tier
cargo build --release --bin tokensave-bench --no-default-features --features lite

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

To measure an unreleased core (for example a pull request branch), build the
runner with a local override and record its revision:

```bash
TOKENSAVE_BENCH_CORE_REVISION=$(git -C ../core rev-parse HEAD) \
  cargo build --release --bin tokensave-bench \
  --config 'patch.crates-io.tokensave-core.path="../core"'
```

The override rewrites the `tokensave-core` entry in `Cargo.lock`; do not commit
that change.

## Rust agent pilot

The `tokensave-bench agent` commands run the paired evaluation for
[#3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3). The
pilot uses Git, Claude Code, a TokenSave binary and `rustc` for the
held-out grader. For live runs, set `ANTHROPIC_API_KEY`, or set
`CLAUDE_CODE_OAUTH_TOKEN` to a token from `claude setup-token`. Claude Code runs with
an isolated home either way. The token does not work with `--bare`, so the runner
leaves that flag out and the manifest records it. Use
`--repo-source /path/to/clone` to fetch the pinned task from a local mirror.

```bash
./target/release/tokensave-bench agent plan
./target/release/tokensave-bench agent run --out target/agent-pilot.jsonl
./target/release/tokensave-bench agent report --input target/agent-pilot.jsonl
```

By default the plan uses the pinned Haiku 4.5 model for three matched pairs
and one isolation preflight. It reserves 105 cents for the patch task, 154
cents for each search task and 315 cents for each bug or feature task. Set
`--trial-budget-cents` and `--total-budget-cents` to change the limits.
`--model sonnet-5-6` runs every call, including the preflight, with
`claude-sonnet-5-6` instead of `claude-haiku-4-5-20251001`. The model is recorded in
the plan and as `requested_model`. If a session reports a different model, or
finishes without reporting one, the trial is a `harness_error` and the run stops.
In the preflight, either case stops the run before any trial. The default limits are set for
Haiku 4.5, so raise them for Sonnet.
The cap uses the agent's estimated cost. A missing cost counts as the full
trial cap when deciding whether to schedule another trial.

Select a pinned task with `--task` on `plan` and `run`:

| Task | Repository | Agent must | Graded on |
|---|---|---|---|
| `build-lock-package-fields` (default) | `tokensave-benchmarks` | Patch a function that the prompt names | Held-out Rust tests |
| `source-reader-callers` | `tokensave-core` | Find a function from its behavior, then every production caller | Exact set of `path::function` entries in the final answer |
| `helix-home-path-callers` | [`helix`](https://github.com/helix-editor/helix), a text editor unrelated to TokenSave | Same kind of search, across a workspace of several crates | Exact set of `path::function` entries in the final answer |
| `helix-field-impact` | `helix` | Find a struct from its behavior, then every function that a new required field would break | Exact set of `path::function` entries that the Rust compiler rejects |
| `java-enum-members` | `tokensave-core` | Find and fix a real bug in a file that the symptom suggests | Held-out and existing Cargo tests |
| `worktree-config` | `tokensave-core` | Find and fix a real bug in a file that the symptom does not suggest | Held-out and existing Cargo tests |
| `undecided-calls` | `tokensave-core` | Fix stale call records after incremental updates and full rebuilds | Held-out and existing Cargo tests |
| `helix-short-hex` | `helix` | Implement shorthand hexadecimal theme colors, a real upstream feature that spans two files | Held-out Cargo tests |

For the search, bug and feature tasks, the TokenSave arms get only the
server's nine core read-only tools. The search tasks are read-only in every arm.
The grader reads the last JSON array in a search answer. A partial or extra
answer is `wrong_answer`. `helix-field-impact` counts as a search task. The places it
asks for are uses of a struct, not calls, so a caller search does not answer it
directly. An answer with invalid JSON, or an entry that does not
name a file in the checkout and a function, is `malformed_answer`, which does
not count as a success. `answer_score` records the expected, correct,
unexpected and malformed counts. `names_found` counts how many distinct expected
function names appeared with any path, out of `names_expected`. It also lists the expected entries that are missing.
It omits the answer text. Use a separate output file
for each task.

Each bug task, and the feature task, starts from the parent of an upstream fix
or feature and uses held-out tests from or adapted from that commit, which the
agent never sees. Every arm edits with the built-in tools and none can run code.
Before any agent call, the runner builds the unpatched revision and checks that the held-out tests fail there and the
existing tests pass. This needs Cargo, the toolchain that the task repository
pins, network access for crates that are not cached, and about 1.5 GB in the
temporary directory. Set `TMPDIR` if that directory is small. When a patch
fails, the grader checks the unpatched revision again. If that fails too, the
trial is a `harness_error`: the run stops, and reports count it against no arm.

Each task graded with Cargo sets the crate that receives its held-out tests, the
directories whose `.rs` files a patch may change, and the package and feature
arguments for `cargo test`. The `tokensave-core` tasks use the root crate, `src/` and
the `lite` features. A task in another workspace can name a member crate and several
source directories. A change anywhere else is `patch_out_of_scope`.

When the tests of a Cargo task run, `test_score` records what they reported. For a
patch, `patched` holds the passed and failed counts of the held-out and regression
tests, and `failed_held_out` names the held-out tests that failed. The held-out tests
run separately from the regression tests, so a regression test with the same name is
never counted as a held-out failure. A name is kept
only if every part of it is a function or module in the task's held-out file, so
the records hold no names chosen by the agent. For a test-writing task, `fixed`
and `reverted` hold the counts of the agent's tests with and without the fix, and
no test names. When a test binary exits without a libtest summary, for example
after an abort, that run has no counts, which is different from a reported zero.
Records written before this field existed have no `test_score`.

The runner also has a grader for test-writing tasks. No task uses it now:
`helix-undo-branch-test` was removed after it passed 1 of 12 calibration trials
(#60, #62, #64). A test-writing task starts from an upstream fix instead of its parent. The
agent adds new `.rs` files directly in the `tests/` directory of the crate and
changes nothing else. The grader runs only those files, first at the pinned
revision and then with the fix reverted by a stored patch. The trial is a `pass`
when every test passes with the fix and libtest reports at least one failed test
without it. Tests that fail with the fix, or where none runs, are `fails_on_fixed`.
Tests that also pass without the fix are `misses_bug`. A test process that exits
without reporting a failure, for example because it was killed, is
`test_run_failed`. A build that fails is `grader_compile_failed`, and a build or
run that exceeds its time limit is `timed_out`. Every outcome except `pass` is
checked again with the reference test, as for the other Cargo tasks. Before any agent call, the grader checks the same
two conditions with the upstream regression test, which the agent never sees.
Only the upstream bug is reverted, so a pass shows that the tests catch that bug,
not that they cover the code. A test that inspected the source text instead of
its behavior could also pass.

Each agent call is limited to 12 turns and 15 cents for the patch task, 30 turns
and 22 cents for each search task, and 40 turns and 45 cents for each bug or
feature task. Set `--max-turns` on `run` to change
the turn limit.

Each arm starts from a fresh checkout. The TokenSave arm builds its index
before agent timing and records index time separately. The default task
patches the Rust build script at a pinned benchmark revision. A separate
Rust test executable grades the changed file outside the agent checkout.
Results include outcomes, per-pair metrics, and tool event names and
timestamps. The runner omits prompts, answers, and tool arguments from the
result file. The plan and run manifest include the task prompt's SHA-256
digest to identify the wording used in a trial.

The JSON report includes each arm's outcomes and each pair's trajectory
summary, including reported turns, tool errors and native retrieval after
the first TokenSave tool result. The paired summary reports sample counts,
mean differences and observed ranges (TokenSave minus baseline) for pairs
with the same reported model and no MCP treatment mismatch. A confirmed
MCP setup mismatch excludes a pair even if the agent later fails or times
out. These pairs retain their outcomes and trajectories, with a null
delta. Timing deltas require both arms to pass. Total input tokens
combine uncached, cache-read and cache-write tokens when all three are
available. Use the observed ranges to describe pilot variability. They are
descriptive ranges for the sampled trials.

Add `--guided` to `plan` and `run` for a third arm, `tokensave_guided`. It
matches the TokenSave arm and also appends the rules text that
`tokensave install --agent claude` writes to the system prompt. The runner
generates the text with the `--tokensave` binary in a disposable home and
records its size and SHA-256. Repetitions rotate the arm order. The report adds
`guided_comparisons` against the TokenSave arm, where the rules text is the only
difference, and against the baseline. This arm tests the rules text alone. It
does not install TokenSave's hooks. In the search task, the rules also mention
`tokensave_more`, which that task removes.

Use `--arms` to run only some arms and spend less, for example
`--arms baseline,tokensave_guided`. It accepts `baseline`, `tokensave` and
`tokensave_guided`, needs at least two, and replaces `--guided`. The order in the
list does not matter. Reports leave out the arms that were not selected.

Use `--compare-rules FILE` instead of `--guided` to test a change to the rules.
It runs two arms that differ only in the rules text: `tokensave_guided` uses the
rules from the `--tokensave` binary, and `tokensave_candidate` uses the file.
Pass the complete rules file, as `tokensave install` writes it. The manifest
records the size and SHA-256 of both texts, not the file path. The report adds
`rules_comparison` (candidate minus installed rules). This comparison has no
baseline arm, so it cannot show whether TokenSave helps.

Each trajectory includes `response_sizes`: the total, maximum, mean and
nearest-rank p95 bytes of tool results, overall and per tool. Both arms use the
same measurement.

- **Boundary:** sizes are UTF-8 bytes of the tool-result content in Claude
  Code's event stream. Non-text blocks count as serialized JSON. The stream
  does not show how much of that content reaches the model, so compare these
  sizes with the provider's input tokens and do not add the two.
- **Structured copy:** Claude Code can attach a structured copy of a result.
  `structured_copy_bytes` reports it separately and no total includes it.
- **Unmatched results:** a result without a known tool call counts in the totals
  and appears under `unknown`. A repeated result for the same call does not.
- **Unavailable values:** if any result has no size, the totals are null and
  `unmeasured_results` counts the gaps. Records from before this measurement
  still load and report null sizes.
- **Sources:** `by_source` separates native retrieval (`Read`, `Grep`, `Glob`),
  TokenSave, and other tools.
- **Tokens:** `estimated_tokens_at_4_bytes` divides the total by four. It is a rule
  of thumb for scale, not a tokenizer count, and no comparison uses it.

`context` measures what reached the model, from the provider's usage for each model
call: cached and uncached input tokens of the first, largest and mean call. The first
call holds the prompt, instructions and loaded schemas, before any tool result. The
paired difference in `first_call_context_tokens` is therefore the fixed cost of an arm,
which every later call pays again, mostly at the cache-read price. Records from before
this measurement report null. `failures` counts failed calls per source and how often
the agent then called the same tool again.

The manifest's `tokensave_footprint` measures the server on an indexed copy of the
task: the bytes of its instructions and of the tool list it returns.
`serialized_bytes` covers the whole definitions and `model_field_bytes` only the name,
description and input schema. It separates the tools the task offers, those marked
always loaded, and those left for tool search. These are sizes of what the server
offers. Use `first_call_context_tokens` for what the model received.

All costs are Claude Code's estimates. The runner does not see billed costs.

Pass `--expect-claude-version 2.1.354` to stop before any agent call when another
version is installed. The runner resolves `claude` once and also checks the version
that each session reports. A trial from another version is recorded as a
`harness_error`, which counts against no arm, and the run stops.

Each pair's `fewer_retrieval_calls_more_input` is true when the TokenSave arm
made fewer native and TokenSave calls in total but used more input tokens.
`fewer_retrieval_calls_not_cheaper` marks the same case for estimated cost.

## Benchmark Suites

| Suite | Location | Mode |
|---|---|---|
| Standalone runner (retrieval, MCP, index, resolution, compare) | `src/` (`tokensave-bench`) | Native + External |
| Held-out A/B agent pilot | `src/agent_bench/` (`tokensave-bench agent`) | Claude Code + TokenSave CLI |
| Retrieval multi-repo shell harness + summarizer | `benchmarks/retrieval/` | `tokensave-bench` or `TOKENSAVE_BIN` |
| Default query dataset | `benchmarks/queries/default.toml` | Shared |
| Pinned call-edge probes (`tokensave-bench edge-probe`) | `benchmarks/edges/` | Native, full tier |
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

### Call-edge probes

`tokensave-bench edge-probe` checks that a pinned upstream sample indexes with
the call edges its spec lists.

1. It verifies the full commit SHA.
2. It exports the spec's subdirectory with `git archive` into a fresh isolated
   project.
3. It indexes the project in-process. A build without the `full` tier is
   refused.
4. It asks `tokensave_callers` and `tokensave_callees` about each edge, with
   `resolve_dispatch: false`.

An edge passes only if both directions list the other endpoint, with the same
file and name, as a one-hop `calls` row. Rows marked `reference_only` (an
unresolved or ambiguous source reference) do not count, and neither do rows
reached through trait dispatch. Any missing edge, tool error or unexpected
response fails the run with exit code 1.

Without `--source`, the pinned commit is fetched into the scratch directory.
`--source <clone>` exports from an existing clone after the same SHA check.

#### Rattle

The Rattle spec, `benchmarks/edges/rattle-examples.toml`, needs Rattle support
from tokensave-core#111 (`9d52a569c02ea61e35606de66b9f6a07e0dbb3ef`). No
published Core includes it yet. A plain build from this repository uses
`tokensave-core = "=0.1.9"`, and the probe fails there, because neither
endpoint is indexed.

#111 declares version 0.1.10, while the pinned `tokensave-mcp` 0.2.6 requires
`tokensave-core = "=0.1.9"`. A Cargo source override is used only if its
version satisfies both pins. The tested positive run therefore relabels an
exported copy of that Core as 0.1.9 and patches it in as a path dependency.
The override rewrites `Cargo.lock`, so the build runs in a temporary clone of
this repository. Your checkout and its lockfile are never touched:

```sh
CORE_REV=9d52a569c02ea61e35606de66b9f6a07e0dbb3ef
CORE_DIR=$(mktemp -d)   # exported Core #111, relabelled
BENCH_DIR=$(mktemp -d)  # throwaway clone of this repository
git -C <tokensave-core clone> rev-parse --verify "$CORE_REV^{commit}"
git -C <tokensave-core clone> archive "$CORE_REV" | tar -x -C "$CORE_DIR"
sed -i '0,/^version = "0.1.10"/s//version = "0.1.9"/' "$CORE_DIR/Cargo.toml"
git clone -q <this repository> "$BENCH_DIR"
cd "$BENCH_DIR"
TOKENSAVE_BENCH_CORE_REVISION=$CORE_REV cargo build --bin tokensave-bench \
  --config "patch.crates-io.tokensave-core.path=\"$CORE_DIR\""
./target/debug/tokensave-bench edge-probe \
  --spec benchmarks/edges/rattle-examples.toml --out-json edge.json --out-md edge.md
```

`git clone` copies only committed files, so commit the revision you want to
test first. Delete both directories afterwards. Set `CARGO_TARGET_DIR` to an
existing target directory to reuse compiled dependencies.

The result's `build` section records the override: `core_source` is `path`
and `core_revision` is the #111 commit. `core_version` reads `0.1.9` only
because of the relabel. Once a Core release includes #111 and MCP accepts it,
a pin bump replaces this recipe.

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
