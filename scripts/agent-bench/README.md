# Agent workflow benchmark (#948)

Measures what TokenSave changes in **end-to-end agent tasks**: correctness,
wall time, model turns, tool calls, tokens and cost. Fast local queries matter
only when they change these numbers. The harness drives a real agent headless,
runs each task with and without TokenSave, and checks every answer itself.

TokenSave-internal time comes from the existing opt-in profiler (#754,
described in the [historical methodology and results](../../historical/agent-bench/AGENT-WORKFLOW-BENCHMARK.md)).
The [issue #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3)
pilot reuses this runner, task format, trace parser, and profiler. The
[standardized coding-task proposal](https://github.com/tokensave-dev/tokensave-cli/issues/1101)
informs the grading design. CodeSpeed release reporting follows pilot
calibration. The archived runs predate this pilot and
used a different TokenSave architecture and benchmark environment.

## Prerequisites

- Python 3.9+, git, and a `tokensave` binary (the one under test).
- [Claude Code](https://code.claude.com/docs/en/cli-reference) (`claude`)
  with `--bare` and an `ANTHROPIC_API_KEY` for paid runs. Record the Claude
  Code version and the TokenSave binary used to prepare and run each pilot.
- Network access to fetch the pinned repository once (or a local clone passed
  with `--repo-source`).

## Commands

```sh
bench_work=/path/to/private/disposable/agent-eval
bench_runner=scripts/agent-bench/agent_bench.py
python3 "$bench_runner" run --work "$bench_work" --plan
python3 "$bench_runner" prepare --work "$bench_work" --repos tokensave
python3 "$bench_runner" run --work "$bench_work" --budget 0.15 --total-budget 5
python3 "$bench_runner" report --work "$bench_work" --out report.md
```

Useful `run` options: `--only-tasks definition,bugfix`, `--only-arms
baseline,tokensave`, `--effort low`, `--timeout 900`, `--no-profile`,
`--keep-raw` (see Privacy). `report --json` prints the aggregates.
`report --run <id>` selects an invocation. Pass the same `--tokensave` binary
to `prepare` and `run` when testing a release other than the one on PATH.
A local mirror can supply the source via `prepare --repo-source tokensave=/path/to/clone`.

The default pilot runs `diagnostics-drivers` and `multi-hop` at the pinned
TokenSave CLI commit. Both tasks use match criteria stored outside the trial
checkout. Three repetitions in each of two arms give 12 trials. The seeded
order shuffles task/repetition blocks, runs each block's arms together, and
rotates which arm runs first across repetitions. Claude Code exposes no model sampling seed for
these trials. The model defaults to `claude-haiku-5-5`. The
[provider pricing table](https://platform.claude.com/docs/en/about-claude/pricing)
lists $0.10 input and $0.50 output per million tokens for Haiku 5.5 prompts
up to 100,000 tokens. Use `--allow-expensive-model` to select a model outside
the pilot allowlist.

The runner reserves the full per-trial cap for each scheduled call, including
preflight and any warmups, before launching the agent. It then accounts for
Claude Code's reported cost, reserving the full trial cap for missing cost,
and stops scheduling trials when the next cap exceeds the remaining budget.
Claude Code checks its estimated cost after a model call, so provider billing
can exceed the estimate. Set an appropriate provider-side spending limit for
a hard billing ceiling. The default 12-trial plan plus preflight reserves $1.95.

Unit tests (synthetic traces, no model calls):

```sh
python3 -m unittest discover -s scripts/agent-bench -v
```

## What is compared

The opt-in held-out patch pilot uses the same arms and budget controls. Prepare
and run it with `--tasks scripts/agent-bench/patch-tasks.json` in a separate
`--work` directory. It pins the benchmarks repository before the grader was
added. The harness independently checks the patch after each trial. The grader
receives only copies of the allowed source files in a temporary directory, with
no provider key in its environment. A missing patch or an out-of-scope change
fails grading. The grader and its inputs stay outside the trial checkout.

Run three matched repetitions with the dated Haiku 4.5 model ID. The plan
reserves $1.05 for six trials and one preflight at $0.15 each.

```sh
bench_work=$(mktemp -d)
bench_runner=scripts/agent-bench/agent_bench.py
bench_tasks=scripts/agent-bench/patch-tasks.json
set -- --work "$bench_work" --tasks "$bench_tasks"
python3 "$bench_runner" prepare "$@" --repo-source benchmarks=.
python3 "$bench_runner" run "$@" --model claude-haiku-4-5-20251001 --total-budget 1.05 --plan
python3 "$bench_runner" run "$@" --model claude-haiku-4-5-20251001 --total-budget 1.05
python3 "$bench_runner" report --work "$bench_work" --out "$bench_work/report.md"
```

[`arms.json`](arms.json) defines agent configurations. All arms share the
model, CLI arguments and permission allowlist; they differ only in the
declared fields. The default pilot selects `baseline` and `tokensave`.
The runner checks that TokenSave connects and exposes tools directly or through
`ToolSearch`. Tool use remains optional and successful trials can have zero
TokenSave calls.

| Arm | MCP servers | Checkout | Extra prompt |
|---|---|---|---|
| `baseline` | none | unindexed | none |
| `tokensave` | `tokensave serve` (libSQL) | indexed | none (server instructions only) |
| `tokensave-guided` | `tokensave serve` (libSQL) | indexed | `~/.claude/rules/tokensave.md`, as `tokensave install` writes it |

`tokensave-guided` is skipped and reported as unsupported when the rules file
does not exist.

### Caveman arms (#797)

Three more arms compare TokenSave with and without
[Caveman](https://github.com/JuliusBrussee/caveman). They run only when `run`
gets `--caveman-skill PATH`, the `SKILL.md` of a Caveman checkout you pinned
yourself. The harness never fetches or installs Caveman. Without the option
these arms are skipped and reported as unsupported.

| Arm | MCP servers | Extra prompt | Cooperation | Compared with |
|---|---|---|---|---|
| `caveman` | none | the Caveman skill | n/a | `baseline` |
| `tokensave-caveman-nocoop` | `tokensave serve` | the Caveman skill | off | `caveman` |
| `tokensave-caveman` | `tokensave serve` | the Caveman skill | on | `tokensave-caveman-nocoop` |

Each comparison changes one thing. `tokensave` against `baseline` and
`tokensave-caveman-nocoop` against `caveman` show TokenSave's effect
without and with Caveman; `tokensave-caveman` against
`tokensave-caveman-nocoop` shows the effect of the cooperation paragraph
alone (#971).

- The skill must be UTF-8, at most 64 KiB and contain a `name: caveman`
  line, the same checks TokenSave's discovery applies. It is appended
  verbatim to the system prompt with `--append-system-prompt`. This is
  not stock plugin activation: Claude Code's plugin, its hooks and its
  mode switching are not loaded (`--setting-sources ""` drops them), and
  the intensity is whatever the skill text defaults to.
- For both TokenSave+Caveman arms the server gets a temporary
  `CLAUDE_CONFIG_DIR` which holds only the pinned skill, so
  discovery finds that skill. The agent uses a fresh configuration
  directory per trial. The arms differ only in
  `TOKENSAVE_CAVEMAN_COMPATIBILITY` (`1` or `0`). Every other TokenSave arm
  gets `0`, so a `caveman_compatibility = true` in your config cannot leak
  into them.
- Before the first trial, `run` starts the server of each TokenSave+Caveman
  arm, sends MCP `initialize`, and stops unless the cooperation paragraph
  is present exactly in `tokensave-caveman`. The `--tokensave` binary must
  include #971.
- Each trial records `conditions.caveman` and
  `conditions.caveman_cooperation`. The run environment records the
  skill's SHA-256, the verified cooperation state per arm, and the SHA-256
  of each arm's appended prompt text.

Isolation keeps the arms comparable:

- `--bare`, empty setting sources, and `--strict-mcp-config` isolate
  agent settings and load only the declared MCP configuration. Run on a
  machine without organization-managed Claude Code settings or hooks.
- Agent instruction files (`AGENTS.md`, `CLAUDE.md`, `.claude/`) are removed
  from the checkouts.
- Each trial gets a fresh home, XDG directories, Claude config, and global
  TokenSave state. The runner disables TokenSave telemetry, uploads, update
  checks, auto-init and agent maintenance. Shell access runs with the
  operator's OS permissions. Use a disposable machine or container when
  running unfamiliar repositories or agent configurations.
- Before the first trial, `run` asks the agent, with the arms' arguments and
  no MCP server, to list the instruction files it loaded. It stops unless
  the answer is `NONE` (one cheap model call; `--skip-preflight` skips it
  and records `instruction_isolation: not-checked`).

A Grafeo arm (#904) is not defined: Grafeo is beta-only, and an equivalent
workload needs its build and locking model on the binary under test. Add an
arm with a beta `--tokensave` binary when that holds.

## Tasks

[`tasks.json`](tasks.json) holds the suite. Repositories are pinned:
`tokensave` at a fixed commit (expected answers hold only at that commit) and
`fixtures/inventory`, a small Python project with one seeded bug.

| Task | Category | Check |
|---|---|---|
| `definition` | symbol definition | answer names `src/profile/storage.rs` and `file_path`; no file changed |
| `callers` | references | answer names `load` and `flush` in `storage.rs`; no file changed |
| `impact` | impact analysis | answer names `load` and `flush` and says old files are skipped |
| `multi-hop` | multi-hop retrieval | answer names `handle_profile_action`, `load`, `sanitized` |
| `missing-symbol` | missing information | answer says `NOT FOUND` |
| `unindexed-file` | stale or unindexed | a file written after indexing is found |
| `implementers` | cross-file search | answer gives 21 and names five of the `AgentIntegration` implementers |
| `diagnostics-drivers` | cross-file search | answer names `PyrightDriver`, `CargoDriver`, `TscDriver` and `pyright`, `cargo`, `tsc` |
| `request-flow` | multi-hop retrieval | answer names `handle_request`, `profiled_tools_call`, `handle_tools_call`, `handle_tool_call_with_session` and `src/mcp/tools/handlers/mod.rs` |
| `staleness` | concept | answer names `find_stale_files` or `check_file_staleness`, `src/tokensave/staleness.rs` and the modification time |
| `bugfix` | patch | `python -m unittest discover -s tests` passes, `tests/` unchanged |

Checks are independent of the agent: regular expressions over the final
answer, a command run in the checkout after the trial, and `git status`.
Every trial restores the prepared Git snapshot and its saved index, then
creates the task's `setup_files`. Outcomes include `pass`, `wrong_answer`, `check_failed`,
`modified_workspace`, `modified_protected_files`, `timeout`,
`agent_<subtype>` (for example `agent_error_max_budget_usd`) or
`agent_crash`, or `harness_error` when a check itself could not run.

## What is measured

Times are harness receipt times of each stream-json line.

- **Wall time** is partitioned into startup (launch to the agent's `init`
  event), model wait (no tool call pending), tool wait (at least one tool
  call pending) and tail (final result to exit). The four add up to the wall
  time, so nothing is double counted when tools run in parallel.
- **Model wait** is the observable API round trip, including streaming and
  network. It is not provider inference time, which no client can observe.
  The agent's own `duration_api_ms` is recorded beside it.
- **Summed per-tool wait** is recorded separately. It can exceed tool wait
  when calls overlap.
- **Tokens and cost** are as reported by the agent (`usage`,
  `total_cost_usd`, the agent's own estimate at its built-in rates).
  Missing values are `null` and shown as `n/a`, never zero.
- **Model calls** are distinct top-level assistant messages; **turns** are
  the agent's `num_turns`. Subagent tool calls are counted apart.
- **Duplicates:** an *exact duplicate* is a retrieval call with the same
  tool and arguments as an earlier one, with no file-changing call
  (`Edit`, `Write`, shell, TokenSave edit tools) in between. After such a
  change it is a *revalidation*, which is legitimate. A *near duplicate*
  repeats the same normalized query argument (`query`, `task`, `pattern`,
  `symbol`, `path`, ...) with other arguments changed.
- **TokenSave response size** is the byte size of TokenSave tool results;
  `tokens_est` divides it by 4.
- **TokenSave internals** (#754): with `--profile`, the MCP server runs with
  `TOKENSAVE_PROFILE=light`. After each trial the harness merges the profile
  files created during it: MCP calls and time (`mcp.total`), freshness
  checks, database time and operations attributed to tools, repeated
  per-call database operations (N+1 candidates), and catch-up sync/index time.
  These are subsets of tool wait (sync on connect may also overlap startup).

The report pairs the arm and its reference within each run, task and
repetition. It reports pair counts and descriptive bootstrap intervals over
paired differences, including uncached input, cache reads and writes, and
native retrieval calls and repeats. Native retrieval counts cover
`Read`, `Grep` and `Glob`, with repeats based on the trace's exact and near
duplicate labels. Wall-time samples require success in both arms. Cost per
success includes failed trials and requires cost data for every trial in the
group. Use the small pilot to check measurement and grading, then collect a
larger sample before drawing release-level conclusions.

The report's verdict per task and arm is a documented heuristic, applied in
this order: lower success than the reference arm means **response/context quality**;
database time of at least 10% of wall time means **database latency**;
exact plus near duplicates of at least 20% of TokenSave calls means **number
of calls**; model wait of at least 50% of wall time means **agent/model
overhead**. Otherwise no single bottleneck dominates.

## Privacy

By default schema 2 records hold run metadata, metrics and observable
trajectories with elapsed timestamps, tool names, call references, response
sizes, duplicate markers and error flags. Prompts, answers, arguments,
source and tool output stay out of these records. Duplicate detection uses HMAC-SHA-256
with a random key that exists only for one run and is never written.
Profile data is the profiler's own sanitized aggregates. Nothing is
uploaded.

`--keep-raw` is the explicit opt-in for full traces under
`<work>/raw/<run>/`. They contain prompts, arguments, paths, source and
answers. Review and scrub them before sharing.

The agent itself sends prompts and code to its model provider, as in normal
use.

## Limitations

- Models are not deterministic. Report repetitions, ranges and confidence
  intervals, not single runs. The order of trials is shuffled with a seed;
  `--warmup` runs one discarded trial per task and arm first.
- Each trial uses a new process and a prebuilt index. OS and provider
  caches are uncontrolled. Cold indexing and controlled cache comparisons
  remain follow-ups.
- Claude Code reports estimated cost and available tool count. Billed cost
  and incremental MCP schema and instruction token counts are unavailable
  in this pilot. Prompt appendices have a recorded byte count.
- Stream JSON shows assistant messages and tool results. Provider requests,
  internal retries and hidden reasoning are outside its visibility.
- The pinned real tasks are read-only and use keyword rubrics. Real patch
  tasks with held-out tests, TokenSave skill discovery and ablation, measured
  pilot results, and release regression thresholds are follow-up work.
- Keep `--work` outside the system temp directory. Claude Code protects its
  own temp folder, so edits there are denied and the `bugfix` task fails
  with `check_failed`.
- Only Claude Code is supported. Another agent needs its own runner and
  trace parser.
