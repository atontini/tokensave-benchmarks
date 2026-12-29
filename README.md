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
# Build from the latest Core and MCP main commits and run one benchmark
cargo source-bench --patched -- index --project src --name tokensave-benchmarks --runs 3

# Or prepare the workspace once, and build a runner for several benchmarks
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

### Build from source

`cargo source-bench` fetches each requested ref once, by default the `main` of
Core and MCP. It checks that the runner and MCP link the same Core checkout.

**With arguments after `--`,** it also builds a release runner with the
effective lockfile and runs it with these arguments in the current directory:

- Without `--output`, the workspace is a new folder under `target/source-bench/`.
  It has the runner, `sources.json` and the used `Cargo.lock`. You can delete
  its `core`, `mcp` and `benchmarks` folders later. Reports go where `--out-json`
  or `--output` of the benchmark says.
- The build files are in `target/source-bench/build`, or in `CARGO_TARGET_DIR`.
- Before the benchmark starts, the runner must report the fetched commits, the
  benchmark commit and the hash of the lockfile. If you edit `core` or `mcp` in a
  prepared workspace, later builds report the commit with `-dirty`. An edit in
  `benchmarks` sets `bench_repo_dirty`.
- The exit code is that of the benchmark. An error before it starts names both
  commits, or the refs if a fetch failed. It never falls back to published crates
  or older commits.
- `corpus`, `mcp-calls`, `mcp-load`, `mcp-footprint`, `mcp-probe` and
  `retrieval-repos` test a program. Without `--external-bin`, that is the new
  build, and `cargo source-bench` also fills in the options that describe it. With
  `--external-bin`, they test your program and not the latest `main`.
- `plugin-hooks` and `workspace` need `--external-bin` with the real CLI. The
  other suites that compare programs test the ones that you pass.
- `TOKENSAVE_BIN` is ignored.
- Each run compiles Core, MCP and the runner again, which takes several minutes.
  `--tier lite` builds faster than the default, `full`. For more benchmarks on
  the same commits, start `tokensave-bench` in the folder of the run directly.

**Without them,** it only prepares the workspace in `--output`, which must be a
new directory. Pass matching tier and backend flags when you build it.

**For `cargo bench` on `main`,** prepare a workspace and start the benchmark there with the same
tier. `large_repos` needs a folder for its clones. Without the filter, it clones four large repositories:

```bash
cargo source-bench --output target/main-lite --tier lite
cd target/main-lite/benchmarks
TOKENSAVE_BENCH_REPOS_DIR="$HOME/tokensave-bench-cache" TOKENSAVE_BENCH_REPOS=scipy \
  cargo bench --locked --no-default-features --features lite --bench large_repos
```

If you prepare it with `--patched`, also pass `--config .cargo/patched-libsql.toml` to `cargo bench`.

To reproduce a run, pass the recorded full SHAs as `--core-ref` and
`--mcp-ref`. Branches and tags are also supported. Use `--core-source` and
`--mcp-source` to fetch from local mirrors. The default ref is then the `main`
branch of the clone, which can be old, and a notice says so. Reports have
`core_fetched_from` and `mcp_fetched_from`: `repository` or `mirror`. For example, with sibling clones:

```bash
cargo source-bench --output target/source-repro --tier lite \
  --core-source ../tokensave-core --mcp-source ../tokensave-mcp \
  --core-ref refs/remotes/origin/main --mcp-ref refs/remotes/origin/main
```

Build that workspace with `--locked --no-default-features --features lite`.

### Build with the published crates

A plain `cargo run` or `cargo build` in this repository uses the published Core
and MCP versions in `Cargo.toml`, not the latest `main`. Use it only to check
published versions: `cargo build --locked --release --bin tokensave-bench`.
Such a runner says so:

- `info` and the reports have `"dependencies": "published"` in the build
  section. A build from source has `"source"`.
- `--version` names the published versions, or the commits of a build from source.
- Each benchmark starts with a notice on stderr.

If a benchmark tests an external program, these fields describe only the runner.

## Weekly source benchmarks

The **Weekly Source Benchmarks** workflow runs on Sundays at 09:00 UTC and can be started by hand.
It needs no model provider.

1. It takes the latest `main` commits of Core and MCP, or the refs that you enter.
2. It builds the runner twice with the same benchmark code: with these sources, and with those of the
   last scheduled run that passed, or of a later run that you accepted.
3. Both runners measure indexing, sync, retrieval and MCP latency on ripgrep 16.0.0.
   They take turns for three rounds on the same machine, so other hardware than last week does not
   matter.
4. A slowdown counts as a regression only if it is above the threshold in every round, and at least
   0.1 ms. A query that no longer finds anything, and a suite that fails in every round but did not
   before, are always regressions. If the sources did not change, the run is a repeat.
5. A changed number of files, nodes or edges is a warning, because it can be intended. Losing more
   than 5% of them is a regression.

A run with a regression does not become the reference, so the regression is reported each week until
it is fixed. If the change is intended, start the workflow by hand with `accept` and the commits from
the issue. Without the commits, everything merged since then is accepted too. Several small slowdowns
below the threshold are not reported, but the trend shows them. If the previous sources no longer
compile with the benchmark code, that run has no comparison. It opens an issue, and the reference
stays the same.

The thresholds are 10% for indexing, sync and memory after indexing, and 15% for MCP latency and index
size. The repository variables `WEEKLY_INDEX_THRESHOLD_PCT`, `WEEKLY_MEMORY_THRESHOLD_PCT`,
`WEEKLY_MCP_THRESHOLD_PCT` and `WEEKLY_SIZE_THRESHOLD_PCT` change them.

**Results.** The Actions artifact has the reports, logs, `sources.json` and `Cargo.lock` for 90 days.
Runs on the default branch also go to the `benchmark-history` branch, which keeps them:

| Path | Content |
| --- | --- |
| `weekly/` | reports of the scheduled runs |
| `manual/` | reports of runs started by hand |
| `failed/` | runs that ended without a report |
| `latest.json` | the current reference |
| `website.json` | the trend of the scheduled runs |

A scheduled run with a regression opens an issue in this repository, one for each suite, or adds a
comment if it is still open. So does a scheduled run that fails or cannot compare.

**Not included.** Agent trials, language corpora, database workloads, CPU profiles, MCP startup and
resolver precision are listed as skipped, with the reason. To add a suite, add an
entry to `SUITES` in [`src/weekly.rs`](src/weekly.rs).

To run it locally, build a runner with the Quick Start's source pair, and a second one with the
previous commits:

```bash
./target/release/tokensave-bench weekly --project /path/to/ripgrep \
  --project-revision "$(git -C /path/to/ripgrep rev-parse HEAD)" \
  --previous-runner /path/to/previous/tokensave-bench \
  --output target/weekly-run
```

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
cents for each search task and 315 cents for each bug, feature or refactoring task. Two search tasks,
`ripgrep-loop-error-impact` and `excalidraw-json-copy-callers`, also reserve 315 cents. Set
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
| `ripgrep-loop-error-impact` | `ripgrep` | Find an error variant from its behavior, then every function in either crate that a new required field would break | Exact set of `path::function` entries that the Rust compiler rejects |
| `gh-clone-address-callers` | [`cli`](https://github.com/cli/cli), the GitHub command line tool, in Go | Same kind of search as `helix-home-path-callers`, in a language other than Rust | Exact set of `path::function` entries in the final answer |
| `excalidraw-json-copy-callers` | [`excalidraw`](https://github.com/excalidraw/excalidraw), a whiteboard application, in TypeScript | Same kind of search as `gh-clone-address-callers`, for a function drawn at random | Exact set of `path::function` entries in the final answer |
| `java-enum-members` | `tokensave-core` | Find and fix a real bug in a file that the symptom suggests | Held-out and existing Cargo tests |
| `worktree-config` | `tokensave-core` | Find and fix a real bug in a file that the symptom does not suggest | Held-out and existing Cargo tests |
| `undecided-calls` | `tokensave-core` | Fix stale call records after incremental updates and full rebuilds | Held-out and existing Cargo tests |
| `helix-short-hex` | `helix` | Implement shorthand hexadecimal theme colors, a real upstream feature that spans two files | Held-out Cargo tests |
| `ripgrep-posix-classes` | `ripgrep` | Add POSIX character classes such as `[[:digit:]]` to globset's bracket expressions, a real upstream feature local to one parser | Held-out Cargo tests |
| `helix-terminal-config` | `helix` | Refactor: remove a parameter from two operations at every level, ten functions in five files, part of a real upstream commit | Held-out and existing Cargo tests |

For the search, bug, feature and refactoring tasks, the TokenSave arms get only the
server's nine core read-only tools. The search tasks are read-only in every arm.
The grader reads the last JSON array in a search answer. A partial or extra
answer is `wrong_answer`. `helix-field-impact` and `ripgrep-loop-error-impact`
count as search tasks. The places they ask for are uses of a struct or an enum
variant, not calls, so a caller search does not answer them directly. An answer with invalid JSON, or an entry that does not
name a file in the checkout and a function, is `malformed_answer`, which does
not count as a success. `answer_score` records the expected, correct,
unexpected and malformed counts. `names_found` counts how many distinct expected
function names appeared with any path, out of `names_expected`. It also lists the expected entries that are missing.
It omits the answer text. Use a separate output file
for each task.

The function of `excalidraw-json-copy-callers` was chosen without TokenSave and drawn at random. The
[criteria](benchmarks/agent-pilot/selection/excalidraw-json-copy-callers/CRITERIA.md) (SHA-256 `954235b6…`) were written before any
function was listed, but the time is only recorded locally. They ask for an exported function with 6 to 15 callers outside
tests, in at least 4 files, that is only ever called directly. The TypeScript compiler found 65 such functions among 866
exported ones. The first function drawn was `cloneJSON`. The [whole draw](benchmarks/agent-pilot/selection/excalidraw-json-copy-callers/candidates.json)
also records functions with similar names: `cloneJSON` has none by the rule fixed in advance, 40 of the 65 have some.

One rule rejects a function if a copy or pure wrapper of it would give the question two right answers. `cloneLibraryItems` is a
wrapper around `cloneJSON`, but it accepts only library items. `cloneJSON` was kept, because the prompt asks for a function that
takes any value and makes the copy itself. The prompt was written after the draw.

**What the task can show:** the criteria leave out indirect uses, so the task does not test them. It is an easy case for a text
search: the prompt has to say that the copy goes through JSON, and `JSON.parse(JSON.stringify(` occurs only once in the
repository. If nearly all answers are correct in both setups, the task says something about cost and little about correctness.

Each bug task, and the feature task, starts from the parent of an upstream fix
or feature and uses held-out tests from or adapted from that commit, which the
agent never sees. Every arm edits with the built-in tools and none can run code.
Before any agent call, the runner builds the unpatched revision and checks that the held-out tests fail there and the
existing tests pass. This needs Cargo, the toolchain that the task repository
pins, network access for crates that are not cached, and about 1.5 GB in the
temporary directory. Set `TMPDIR` if that directory is small. When a patch
fails, the grader checks the unpatched revision again. If that fails too, the
trial is a `harness_error`: the run stops, and reports count it against no arm.

The refactoring task `helix-terminal-config` also starts from the parent of an upstream commit, which
has no tests. Its held-out tests check three things:

- **Output:** a test runs the terminal backend in a pseudo-terminal and compares its complete output and the raw mode
  after each step with those of the unpatched revision. It also runs the real editor there: start, suspend, resume and
  quit, with mouse support changed by a command or by a new configuration file. For the editor it compares only the
  parts that take over the terminal or give it back, not the rest of the screen, and the terminal settings when the
  editor is suspended or has quit.
- **Signatures:** the changed functions of the terminal library must have the new form. No other function there may
  take a configuration and take over the terminal or give it back.
- **Preparation in the application:** a function that takes over the terminal or gives it back may not read the
  configuration or pass one to the terminal.

The last check and the search for other functions read the source code and go by names. They miss a configuration that is
passed in a type of another name or as a single value, and one that the application prepares in a separate function
without a further call of `reconfigure`. The search for other functions leaves out the names `new`, `reconfigure`, `from` and
`from_env_or_default`, whose functions keep their configuration. It misses a function that takes over the terminal or gives
it back under one of these names or only through one of them. The tests do not cover Windows, a crash of the editor,
`SIGTERM`, or the repeated attempts to take over the terminal again after a failure when the editor resumes.

How the task was chosen: a filter over the history of Helix and ripgrep listed the commits without merges that change 3 to
14 Rust files and 16 to 140 lines, with about as many added as deleted ones. For Helix it also asked for a word such as
"refactor", "remove" or "take" in the title, and some lists had wider limits. The choice from these lists was made by hand. The
criteria were set before TokenSave was tried on any candidate, but not saved beforehand. The first pick, `22f4f313`, was
dropped because its old toolchain and package index were too costly to build with, also before TokenSave was tried. A
change through several levels of callers may favour a code graph.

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
(#60, #62, #64), and `ripgrep-sibling-root-test` after 0 of 4 (#82). A test-writing task starts from an upstream fix instead of its parent. The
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
and 22 cents for each search task, and 40 turns and 45 cents for each bug,
feature or refactoring task. Two search tasks have higher limits: `ripgrep-loop-error-impact` with 40 turns and 45 cents,
and `excalidraw-json-copy-callers` with 100 turns and 45 cents. Set `--max-turns` on `run` to change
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

Use `--skill FILE` to test a skill (a `SKILL.md` file). It adds the arm `tokensave_skill`, which
has the TokenSave tools and the skill, and gives every arm the `Skill` tool. Combine it with
`--arms` to run fewer arms. The report adds `skill_comparisons`. Against `tokensave`, the skill is
the only difference. [`SKILLS.md`](benchmarks/agent-pilot/SKILLS.md) lists TokenSave's skills and
explains the arms.

Use `--previous-tokensave BINARY` to compare two TokenSave releases. `--tokensave` is the
candidate. The run has three arms: native tools (`baseline`), the candidate (`tokensave_guided`)
and the previous release (`tokensave_previous`), each release with the rules text that it
installs. The manifest records the version, SHA-256, rules size and tool footprint of both. The
report adds `release_comparison` (candidate minus previous). `agent releases --runs FILE` compares
all published release runs with thresholds from the variation in earlier runs, without starting an
agent. CI runs only that command and never a paid run. The result is in
[`RELEASES.md`](benchmarks/agent-pilot/RELEASES.md).

The four `instructions-*` tasks compare one large `AGENTS.md` with the same rules split into
task-specific files, without TokenSave.
[`INSTRUCTIONS.md`](benchmarks/agent-pilot/INSTRUCTIONS.md) describes them.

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

Every session, the TokenSave server that it starts, and every grader that runs an
agent's code are confined to their own trial with Bubblewrap and Landlock, so they cannot
open the held-out tests, other sessions or other projects, and cannot reach the operator's
processes and services. This needs Linux 6.12 or later, `bwrap` with user namespaces, and
the native build of Claude Code. The runner checks the sandbox before the first call that
costs money. `--allow-unsandboxed` runs without it, for example on macOS, and the manifest
records that. [`ISOLATION.md`](benchmarks/agent-pilot/ISOLATION.md) describes the leaks
that this closes, what is left, and the published runs that they affect. The manifest records the SHA-256 of the Claude Code and TokenSave
programs, and the run stops if the TokenSave program changes. Each session's `init` event
lists its built-in tools, skills and plugins, and each `assistant` event has the
`cache_read_tokens` of that model call. The first call's value shows whether the
provider's prompt cache was warm.
[`CONTROLS.md`](benchmarks/agent-pilot/CONTROLS.md) lists every control, how it is
checked and what is not controlled.

[`benchmarks/agent-pilot/RESULTS.md`](benchmarks/agent-pilot/RESULTS.md) lists every
trial record file under `results/` with its outcomes, cost, tokens, turns, time and TokenSave use per arm, and the
paired comparisons. `results.json` next to it holds the same figures for programs. `agent
summary` generates both from the trial records:

```bash
./target/release/tokensave-bench agent summary --runs benchmarks/agent-pilot/runs.json
```

`runs.json` gives each record file a kind (`main`, `pilot` or `calibration`), an optional note,
and any repetition that the run's report left out, with the reason. The command fails if a
record file under `results/` is not listed, is listed twice or has no trials, and a test fails if the generated files are stale.
Runs are never pooled, and calibrations are not compared.

[`AGGREGATE.md`](benchmarks/agent-pilot/AGGREGATE.md) combines eight tasks into one mix. This page is not generated.
For decisions on future main runs, use the [paired inference protocol](benchmarks/agent-pilot/INFERENCE.md).
The command reads records offline and leaves the published summaries unchanged.

```bash
./target/release/tokensave-bench agent inference --runs benchmarks/agent-pilot/runs.json
./target/release/tokensave-bench agent inference --runs benchmarks/agent-pilot/runs.json --format json
```

`agent trajectories` takes the same options and compares how the agents used their tools: first
search, repeated and native searches, failed calls, and pairs of trials selected by fixed rules.
It generates [`TRAJECTORIES.md`](benchmarks/agent-pilot/TRAJECTORIES.md) and `trajectories.json`.
[`TRAJECTORY-FINDINGS.md`](benchmarks/agent-pilot/TRAJECTORY-FINDINGS.md) explains the results.

When a session fails, the runner prints Claude Code's own message: the result text, the
result's `errors` list, or stderr, whichever comes first. The record's `failure` holds only the fixed codes: `subtype`,
`terminal_reason`, `api_error_status`, `api_error_type` and `api_error`, which is Claude
Code's code for a request that got no HTTP response. The message can name the
account, so it is never stored. A failed preflight stores the same codes. Each API
retry in a trial appears as an `api_retry` event. The preflight record lists its own under
`api_retries`.

`service_error` is true for login, billing, permission, usage limit and server errors
(401, 402, 403, 429 and 5xx), for a missing or invalid credential, and when the connection
fails or is lost and retries run out. These
say nothing about the arm, so the trial is a `harness_error` and the run stops. Other API
errors, such as a 400 for an oversized request, stay `agent_failed`, as do turn, cost and
time limits. Records from before this field have no `failure`, and their API errors count
as `agent_failed`.

Each pair's `fewer_retrieval_calls_more_input` is true when the TokenSave arm
made fewer native and TokenSave calls in total but used more input tokens.
`fewer_retrieval_calls_not_cheaper` marks the same case for estimated cost.

## Benchmark Suites

| Suite | Location | Mode |
|---|---|---|
| Standalone runner (retrieval, MCP, index, resolution, compare) | `src/` (`tokensave-bench`) | Native + External |
| Held-out A/B agent pilot | `src/agent_bench/` (`tokensave-bench agent`) | Claude Code + TokenSave CLI |
| Retrieval on four pinned repositories (`tokensave-bench retrieval-repos`) | `benchmarks/retrieval/` | External TokenSave CLI or `tokensave-bench` |
| Default query dataset | `benchmarks/queries/default.toml` | Shared |
| Pinned call-edge probes (`tokensave-bench edge-probe`) | `benchmarks/edges/` | Native, full tier |
| Criterion large-repo micro-benchmarks | `benches/large_repos.rs` | Native (`tokensave-core` + `tokensave-mcp`) |
| Database workload latency harness | `benches/db_workloads/` | Native (`tokensave-core`) |
| Language detection benchmark | `benches/language_detection.rs` | Native (`tokensave-core`) |
| Single-file C/C++ extractor micro-bench | `examples/bench_extract.rs` | Native (`tokensave-core`) |
| Query plans for removing stale edges, with old and new statements and indexes | [`benchmarks/edge-invalidation/`](benchmarks/edge-invalidation/) | Standalone Rust crate (SQLite) |
| Database compatibility & Turso FTS probes | `benchmarks/db-compat/` | Standalone Rust crate |
| CPU & RAM profile contention harness | `tokensave-bench cpu-profiles` | External TokenSave CLI |
| MCP startup, idle & footprint probes | `tokensave-bench mcp-startup`, `tokensave-bench mcp-footprint` | External TokenSave CLI |
| MCP tool matrix on pinned repositories | `tokensave-bench mcp-probe` ([`scripts/mcp_probe/`](scripts/mcp_probe/)) | External TokenSave CLI |
| Resolver precision (LSP oracle) | `tokensave-bench resolver-precision` ([`scripts/resolver-precision/`](scripts/resolver-precision/)) | External TokenSave CLI + language servers |
| ABAP, Bash, C, C++, C#, Dart, Go, Java, JavaScript, Kotlin, Lua, PHP, Python, Ruby, Rust, Scala, Swift and TypeScript indexing, graph quality and retrieval | [`benchmarks/abap/`](benchmarks/abap/), [`benchmarks/bash/`](benchmarks/bash/), [`benchmarks/c/`](benchmarks/c/), [`benchmarks/cpp/`](benchmarks/cpp/), [`benchmarks/csharp/`](benchmarks/csharp/), [`benchmarks/dart/`](benchmarks/dart/), [`benchmarks/go/`](benchmarks/go/), [`benchmarks/java/`](benchmarks/java/), [`benchmarks/javascript/`](benchmarks/javascript/), [`benchmarks/kotlin/`](benchmarks/kotlin/), [`benchmarks/lua/`](benchmarks/lua/), [`benchmarks/php/`](benchmarks/php/), [`benchmarks/python/`](benchmarks/python/), [`benchmarks/ruby/`](benchmarks/ruby/), [`benchmarks/rust/`](benchmarks/rust/), [`benchmarks/scala/`](benchmarks/scala/), [`benchmarks/swift/`](benchmarks/swift/), [`benchmarks/typescript/`](benchmarks/typescript/) | `tokensave-bench corpus` + external TokenSave CLI |
| Search results against known answers: precision, recall, rank, size and time | [`benchmarks/search-quality/`](benchmarks/search-quality/) | `tokensave-bench search-quality` + external TokenSave CLI or `tokensave-bench` |
| Coexistence with command-output optimizers such as RTK | [`benchmarks/interop/`](benchmarks/interop/) | `tokensave-bench interop` + external TokenSave CLI and optimizer |
| Hooks of the Claude Code plugin: answers and time | [`benchmarks/plugin-hooks/`](benchmarks/plugin-hooks/) | `tokensave-bench plugin-hooks` + external TokenSave CLI |
| Several projects in one folder: separation, links, sync and search | [`benchmarks/workspace/`](benchmarks/workspace/) | `tokensave-bench workspace` + external TokenSave CLI |
| MCP startup, first call and warm calls, with one and several projects | [`benchmarks/mcp-calls/`](benchmarks/mcp-calls/) | `tokensave-bench mcp-calls` + external TokenSave CLI |
| MCP servers under load: parallel clients, syncs, a late reader and the watcher | [`benchmarks/mcp-load/`](benchmarks/mcp-load/) | `tokensave-bench mcp-load` + external TokenSave CLI |
| MCP client lifecycle tests | `src/stdio_mcp.rs` ([`MCP-LIFECYCLE.md`](benchmarks/MCP-LIFECYCLE.md)) | Real child processes |
| Graphify coexistence & export probes | `tokensave-bench graphify-compat`, `tokensave-bench graphify-coexistence` ([`scripts/graphify/`](scripts/graphify/)) | External TokenSave CLI + Graphify |
| Token-Savior comparison | `tokensave-bench token-savior` ([`benchmarks/token-savior/`](benchmarks/token-savior/)) | External TokenSave CLI + Token-Savior |
| `tsbench` 96-task agent run | `benchmarks/tsbench/` | Record of an earlier run with an external Python benchmark |
| Profiler overhead harness | `tokensave-bench profile-overhead` | `db_workloads` binary |
| End-to-end agent tasks | `tokensave-bench agent` ([`benchmarks/agent-pilot/`](benchmarks/agent-pilot/)) | Claude Code + external TokenSave CLI |
| Immutable historical archive & 7.19.1 baseline | `historical/` (`historical/INDEX.md`) | Read-only reference |

`large_repos` and `language_detection` run with `cargo bench`. After a run, they write the Core and
MCP commits, build, hardware and tested repository to `large-repos-<repository>.manifest.json` and
`language-detection-<case>.manifest.json` in `target/criterion`, where Criterion keeps its results.
Set `CRITERION_HOME` for another folder. `CARGO_TARGET_DIR` does not change it. A baseline has no
manifest of its own, so use a new folder for each version that you compare. Published crates have
only a version. To test and record the commits of `main`, use a
[workspace built from source](#build-from-source).

### Profiler overhead

Prepare a fresh source workspace and build both programs there with the same effective
lockfile and database backend. Keep the workspace's `sources.json` and `benchmarks/Cargo.lock`
with the results. Pass the workload executable path printed by Cargo to the runner.

```bash
cargo source-bench --output target/profile-source --patched
cd target/profile-source/benchmarks
cargo bench --locked --config .cargo/patched-libsql.toml --bench db_workloads --no-run
cargo run --locked --config .cargo/patched-libsql.toml --release --bin tokensave-bench -- profile-overhead \
  --binary /path/to/db_workloads \
  --project benchmarks/profile-fixture \
  --out target/profile-overhead
```

The runner records the seeded order and each fresh-process trial alongside
`summary.json`. The current runner uses SplitMix64 for its shuffle, so use the
recorded schedule when comparing run order with results from the Python runner.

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
response fails the run with exit code 1. If the build does not index a file that
an edge names, the probe stops with exit code 2 and names the spec's `requires`.

Without `--source`, the pinned commit is fetched into the scratch directory.
`--source <clone>` exports from an existing clone after the same SHA check.

#### Rattle

The Rattle spec, `benchmarks/edges/rattle-examples.toml`, needs Rattle support
from tokensave-core#111. Published Core releases do not include it yet. A plain
build from this repository uses the published `tokensave-core = "=0.1.9"`. The
probe stops there with exit code 2 and says that the build does not index the
sample. The full-tier CI job builds Core and MCP from `main` and runs the probe.

Build the runner from a prepared source workspace instead. The preparer links
Core and MCP as path dependencies, so their version pins do not apply. This
pair was tested and passes:

```sh
cargo source-bench \
  --core-ref 68bb214270b9ff94a4f85e0198187dc2f25bc175 \
  --mcp-ref 0848a36f96cd686c43f623d78eff8c73f8d025e5 \
  -- edge-probe --spec benchmarks/edges/rattle-examples.toml \
  --out-json target/edge.json --out-md target/edge.md
```

The workspace has its own `Cargo.lock`, so this checkout's lockfile is never
rewritten. The result's `build` section records `core_source: path`, both
revisions and repositories, and the real Core version (`0.1.10`).

## Running Infrastructure Tests

```bash
# Rust tests (automatically sandboxed to target/test-home via .cargo/config.toml)
cargo test --tests

# Tests of cargo source-bench, with local Git repositories and no network
cargo test --locked --manifest-path tools/source-bench/Cargo.toml

# Python infrastructure tests
python3 -m unittest discover -s benchmarks/tests -v
```

## Documentation

- [`CHANGELOG.md`](CHANGELOG.md) — notable changes to the benchmark runner, suites, methodology, and schemas.
- [`docs/VALIDATING-CHANGES.md`](docs/VALIDATING-CHANGES.md) — which benchmark fits which change, and how to compare two commits, with [three examples](benchmarks/change-examples/README.md).
- [`METHODOLOGY.md`](METHODOLOGY.md) — measurement methodology, methodological fixes, and disclosure rules.
- [`historical/INDEX.md`](historical/INDEX.md) — catalog of immutable historical results and the December 6, 2026 `7.19.1` baseline.
- [`docs/API-LIMITATIONS.md`](docs/API-LIMITATIONS.md) — upstream `tokensave-core` / `tokensave-mcp` API gaps and proposed minimal changes.
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — contribution and regression-testing guidelines.
- [`AGENTS.md`](AGENTS.md) — repository ownership and isolation rules for contributors and AI agents.
