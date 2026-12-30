# Changelog

All notable changes to this repository are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

No benchmark release has been tagged yet. The changes below are on `main`.

### Added

- `interop` command: checks TokenSave next to a command-output optimizer such
  as RTK, without agent runs: hook decisions, install and removal in either
  order, rewritten command output, name lookups and savings records. Repeated
  rewrites and changed exit codes fail validation.
- **Search quality.** `tokensave-bench search-quality` runs 159 queries with answers taken
  from the source of five pinned repositories through `tokensave_search`,
  `tokensave_context` and a `git grep` baseline. It reports precision, recall, F1,
  reciprocal rank, top-result accuracy, coverage, response size and latency.

### Fixed

- **Source benchmark provenance.** Weekly artifacts keep the previous runner's effective
  lockfile alongside the current one. The profiling recipe builds both programs in one
  prepared source workspace. Large-repository manifests record the configured Criterion
  sample count, including `--sample-size` overrides (Refs #15).
- **Agent isolation control.** The real-server check gives its second fixture a Git
  repository so TokenSave creates a separate index even under an indexed temporary
  directory. The check verifies local initialization in both fixtures (Refs #104).
- **Agent sandbox startup and cleanup.** Supervise Bubblewrap with a guardian process (removing
  `--die-with-parent`), report `child-pid` over an anonymous `memfd`, and gate execution behind a
  POSIX shell script on descriptor 9 that receives session login credentials only after the sandbox
  is ready. Killing the runner with `SIGKILL` during startup leaves 0 `bwrap` processes behind
  across 200 staggered early kills and keeps login tokens out of Bubblewrap's environment. Sandbox
  startup failures now return explicit `io::Error` harness errors with Bubblewrap's stderr
  preview instead of passing through `bwrap`'s exit code (including in single-file graders and
  instruction checks), and waiting for Bubblewrap's startup report and guardian handshake is
  bounded with timeouts that clean up the child (Refs #113).

### Changed

- **Sixth agent pilot rerun under strict isolation.** Publish 20 repetitions of the caller search
  `helix-home-path-callers` with Sonnet 5.6, 8.0.0-rc.8 and native tools in the sandbox. The saving of the
  unverified run remains (cost ratio 0.63, 0.58 to 0.69), with 20 of 20 passes in both arms. With index
  preparation, no difference in time is shown. The release threshold of this task and model moves from
  1.16 to 1.19 (Refs #104, #52).
- **Fifth agent pilot rerun under strict isolation.** Publish 20 repetitions of the feature task
  `helix-short-hex` with Sonnet 5.6, 8.0.0-rc.8 and native tools in the sandbox. By the rule fixed before
  the run, TokenSave costs more on this task, as in the unverified run (ratio 1.14, 1.01 to 1.28), but
  leaving out any one of 8 of the 20 pairs would undo that verdict, and the inference protocol gives
  "inconclusive". Both arms passed 20 of 20 trials. Every main run whose held-out tests were in reach is
  now repeated. The release threshold of this task and model moves from 1.12 to 1.13 (Refs #104, #52).
- **Fourth agent pilot rerun under strict isolation.** Publish 20 repetitions of the feature task
  `helix-short-hex` with 8.0.0-rc.8 and native tools in the sandbox. As in the unverified run, no cost
  difference is shown (ratio 0.95, 0.77 to 1.16). rc.8 passed 3 of 20 trials and native tools 5. A first
  start that the account's usage limit ended is published separately. The release threshold of this task
  moves from 1.21 to 1.30 (Refs #104, #52).
- **Third agent pilot rerun under strict isolation.** Publish 16 repetitions of the bug fix
  `undecided-calls` with 8.0.0-rc.8 and native tools in the sandbox. By the rule fixed before the run,
  this is a saving on this task (cost ratio 0.75, 0.58 to 0.97), but a fragile one: leaving out any one
  of 6 of the 16 pairs would undo it, and the inference protocol gives "inconclusive". rc.8 passed 9 of
  16 trials and native tools 10. The release threshold of this task moves from 1.20 to 1.26
  (Refs #104, #52).
- **Second agent pilot rerun under strict isolation.** Publish 20 repetitions of
  `source-reader-callers` with 8.0.0-rc.8 and native tools in the sandbox. The saving remains: cost
  ratio 0.28 (0.24 to 0.34). rc.8 passed 20 of 20 trials and native tools 7, after 16 in the unverified
  run, for reasons that are not known. The release threshold of this task moves from 1.33 to 1.32
  (Refs #104, #52).
- **Agent pilot rerun under strict isolation.** Publish 20 repetitions of the Helix caller search with
  8.0.0-rc.8 and native tools in the sandbox. The saving of the unverified run remains: cost ratio 0.52
  (0.43 to 0.63), 20 of 20 passes in both arms. The release threshold of this task, which is derived
  from the guided main runs that do not compare releases, rises from 1.27 to 1.32. This changes the
  interrupted rc.8 pilot from inconclusive to no regression shown (Refs #104, #52).
- **Agent pilot isolation.** Bubblewrap and Landlock now confine agent sessions, their TokenSave
  server and graded code to their own trial. Before, the TokenSave arms could query any indexed
  project through `graph_root`, and code in a patch ran with all of the operator's rights. The
  runner no longer uses a Git repository that a session or a patch could change, and each grading
  starts from new copies, so a patch cannot change a later grade. `agent run` now needs Linux 6.12
  or later and Bubblewrap, or `--allow-unsandboxed`. It checks the TokenSave server in the sandbox
  before the first paid call, and stops if the built-in or the TokenSave tools do not work at all.
  Sandboxed code also gets no open file or session key of the runner, and ends with it, also when
  the runner is killed. Negative controls try each leak and escape. `RESULTS.md` marks the 46 of
  52 record files whose runs could have leaked, and `ISOLATION.md` lists the runs to repeat. No
  record shows a leak that was used, and no measurement changed (Refs #104).
- **Agent instruction file pilot.** Publish five trials per task of one `AGENTS.md` against split
  files. Split files cost 41% to 52% less in two short tasks, and no difference is shown in a
  longer one. Only 2 of 20 agents opened the file for their task, and those that did not open it in
  the triage task broke its label rules. The comparison uses Claude Code only (Refs #26).
- **Agent pilot release run.** Publish 20 repetitions of the caller search with 8.0.0-rc.7,
  rc.5 and native tools. The cost comparison of the releases is inconclusive. Both releases cost
  less than native tools but passed less often, mostly because of one wrong call link that
  `tokensave-core` 0.1.11 fixes. Two reports of 2026-12-23 now say that their TokenSave build has
  that fix (Refs #3).
- **Agent pilot release comparison.** `agent run --previous-tokensave BINARY` runs a candidate
  release, the previous one and native tools. `agent releases` compares published release runs
  with cost thresholds from the variation in earlier runs, in `RELEASES.md`. CI shows the page
  and checks that the generated pages match the records. It never starts a paid run (Refs #3).
- **Agent pilot test-writing calibration.** `ripgrep-sibling-root-test` (#82) passed 0 of 4
  calibration trials, so it is removed again. Its records are published (Refs #3).
- **Agent pilot skill run.** Publish 20 repetitions of the caller search with TokenSave's Claude
  Code skill. The agent never activated it, and no cost difference is shown against the tools
  alone. The tools alone cost about half as much as native tools (Refs #3).
- **Agent pilot skill arm.** `agent run --skill FILE` adds an arm with the TokenSave tools and
  one skill, and records whether the skill was available, activated and loaded. `SKILLS.md`
  lists TokenSave's skills and explains why none can be tested without the tools (Refs #3).
- **Agent pilot controls.** Agents can no longer use the file tools outside their checkout,
  where the grader keeps its held-out tests. Earlier runs allowed it. The manifest records
  the SHA-256 of the Claude Code and TokenSave programs, sessions list their tools, skills
  and plugins, and each model call has its `cache_read_tokens`. `CONTROLS.md` documents every
  control and its limits (Refs #3).
- **Agent pilot trajectory report.** `tokensave-bench agent trajectories` compares first
  searches, repeated and native calls, errors and selected pairs of trials for every
  published run that compares arms. The result is in `benchmarks/agent-pilot/TRAJECTORIES.md`,
  with an analysis in `TRAJECTORY-FINDINGS.md` (Refs #3).
- **Agent pilot results overview.** `tokensave-bench agent summary` builds one page of
  outcomes, metrics and paired comparisons for every published record file, as Markdown and JSON.
  The result is in `benchmarks/agent-pilot/RESULTS.md` (Refs #3).
- **Agent pilot failure reasons.** A failed preflight or trial now prints Claude Code's
  message, and the record keeps its error codes in `failure`. Login, usage limit, server
  and connection errors are now `harness_error` and stop the run. They were counted as
  `agent_failed` against the arm. API retries are recorded as events (Refs #3).
- **Rust MCP probes.** Add `tokensave-bench mcp-startup`, `mcp-footprint`, and
  `mcp-probe` for paired startup and idle measurements, payload and query
  measurements, and the language tool matrix. They replace `mcp_startup.py`,
  `mcp_footprint.py`, `probe.py` and `isolated.py`. The probe repositories now
  have exact commits. `mcp-footprint` reports the `chars/4` estimate and saves the
  raw payloads, so exact tokenizer counts can be taken from those files (Refs #23).
- **Rust CPU and memory profile runner.** `tokensave-bench cpu-profiles` replaces
  `cpu_profiles.py` and keeps its cases, graph checks and result fields. It
  requires build metadata, and `--repo` now needs an exact `--rev`. The competing
  hash load runs in Rust threads, so `peer_hashes_per_second` is not comparable
  with earlier results (Refs #23).
- **Rust Token-Savior comparison.** `tokensave-bench token-savior` replaces
  `run_benchmarks.py`. Both tools now run as external MCP servers, symbols are
  sampled from the source, and answers that are empty or about another symbol or
  file are not timed. Direct dependents must refer to the function in the syntax
  tree, and query times cover only answers that both tools got right. Results use
  schema `tokensave-vs-tokensavior/4` and are not comparable with earlier ones (Refs #23).
- **Rust resolver precision runner.** `tokensave-bench resolver-precision`
  replaces `resolver_precision.py` with the same fixtures, scoring and result
  fields. It also requires build metadata and records the binary, build and
  hardware. Every language runs in its own isolated home directory (Refs #23).
- **Rust Graphify runners.** `tokensave-bench graphify-compat` and
  `graphify-coexistence` replace `graphify/run.py` and `graphify_probe.py` with
  the same steps, checks and result fields. Both also require build metadata
  (Refs #23).
- **External CLI isolation.** `retrieval --external-bin` and the Graphify corpus
  copy now pass the project path to `tokensave init`. Without it, the CLI reused
  an index in a parent directory such as `/tmp`. Interrupting `tokensave-bench`
  now also stops child processes and removes scratch directories. Corpus commands
  no longer run through `timeout`, so `grep` samples exclude its startup.
- **Rattle edge probe.** `edge-probe` now says when the build does not index the
  sample instead of reporting missing edges. The full-tier CI job runs the Rattle
  probe on Core and MCP `main`.
- **MCP client lifecycle.** The shared Rust client caps responses at 16 MiB and
  kills the server's process group when the session ends, on Linux and macOS. Its tests
  replace the Python lifecycle and storage probes, whose recorded results stay
  under `historical/` (Refs #23).
- **Rust corpus runner.** `tokensave-bench corpus` runs the pinned ABAP and Java
  corpora and drives the corpus correctness CI job. It retains schema 3,
  isolated index trials, graph and retrieval checks, and baseline enforcement
  (Refs #23).
- **Rust profiler-overhead runner.** `tokensave-bench profile-overhead` runs
  `db_workloads` in fresh isolated processes and retains the per-trial
  reports, correctness checks and summary schema. The recorded schedule uses
  the Rust runner's seeded shuffle (Refs #23).
- **Core and MCP source benchmarks.** `cargo source-bench` and benchmark CI
  resolve the current main refs to full commits and verify a single linked
  Core checkout. The prepared workspace records both repositories, revisions,
  feature tier, database backend, and effective Cargo lockfile (Refs #15).
  `sources.json` says whether each commit was fetched from the repository or
  from a local mirror. A separate CI job keeps building and testing the root
  runner on the published Core and MCP pins, which the agent pilot uses. The
  Rattle edge probe now builds from a prepared Core and MCP pair, replacing the
  version-relabel override.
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

### Fixed

- **Missing external binary.** `retrieval --use-env-bin` fails without `TOKENSAVE_BIN`. It tested the
  runner instead (Refs #15).
- **Weekly benchmarks.** The pinned commit of `tokensave-cli` v7.19.1 moved when that repository's
  history was rewritten, which stopped the runs of 2026-12-13 and 2026-12-20. The new commit has the
  same files. The workflow can now also be started by hand (Refs #13).

### Added

- **The Rust caller search with Sonnet 5.6 stays cheaper with rc.9.** In `helix-home-path-callers`, 20 pairs, TokenSave with its rules cost 42% less
  (ratio 0.58, 95% interval 0.55 to 0.61), and all 40 answers were correct. So the direction of the three caller searches
  with Sonnet depends on the task (Refs #107).
- **The Go task with Sonnet 5.6 shows a higher cost too.** In `gh-clone-address-callers`, 20 pairs with 8.0.0-rc.9, TokenSave with its rules cost
  13% more (ratio 1.13, 95% interval 1.02 to 1.26), and all 40 answers were correct. Of three caller searches with Sonnet,
  one was cheaper with TokenSave and two were dearer (Refs #107).
- **The TypeScript task with Sonnet 5.6 shows a higher cost.** In `excalidraw-json-copy-callers`, 20 pairs with 8.0.0-rc.9, TokenSave with its rules
  cost 35% more (ratio 1.35, 95% interval 1.25 to 1.45), and all 40 answers were correct. TokenSave
  starts with 3,939 more tokens of context, and most answers of `tokensave_callers` have 14,040 bytes for 16 callers
  (Refs #107).
- **First agent run in TypeScript.** `excalidraw-json-copy-callers`, 20 pairs with Haiku 4.5 and 8.0.0-rc.9: TokenSave with its rules cost
  63% less (ratio 0.37, 95% interval 0.27 to 0.50), and 20 of 20 answers were correct, against 9 of 20 with native tools
  (p 0.001). All wrong answers missed one call with a type argument, which a text search for the name and a parenthesis
  does not find (Refs #107).
- **A rule against the missed function did not help.** `ripgrep-loop-error-impact`, 40 pairs with Haiku 4.5 and 8.0.0-rc.9: with a rule
  to read each function completely, 23 trials passed, and 32 with the installed rules (p 0.093). The rule is not proposed for
  TokenSave (Refs #52).
- **The warning about the ripgrep impact question stays open.** `ripgrep-loop-error-impact`, 40 pairs with Haiku 4.5 and 8.0.0-rc.9:
  TokenSave with its rules passed 25 trials and native tools 34. By the planned test this is not a shown difference (p 0.064),
  but all three runs of the task point the same way. TokenSave cost 13% more (ratio 1.13, 95% interval 1.01 to 1.26)
  (Refs #52, #107).
- **First agent run of a refactoring.** `helix-terminal-config`, 20 pairs with Haiku 4.5 and 8.0.0-rc.9: no cost difference
  is shown (ratio 1.01, 95% interval 0.90 to 1.12). TokenSave with its rules passed 14 of 20 trials and native tools
  17 of 20, which is not a clear difference (p 0.51) (Refs #107).
- **First refactoring task.** `helix-terminal-config` removes a parameter from two operations of the Helix
  editor at every level, ten functions in five files, without changing the output to the terminal. It is part of
  a real upstream commit. The held-out tests run the terminal backend and the real editor in a pseudo-terminal
  (Refs #107).
- **First agent task in TypeScript.** `excalidraw-json-copy-callers` asks for the callers of one function in
  Excalidraw 0.18.1: six functions in five files. The function was drawn at random from 65 candidates, by criteria fixed
  before. The TypeScript compiler confirmed the list in two ways, and a
  text search found no other use (Refs #107).
- **First agent task outside Rust.** `gh-clone-address-callers` asks for the callers of one function in the
  Go repository of the GitHub CLI 2.108.0: ten functions in seven files. The Go type checker and compiler
  confirmed the list (Refs #107).
- **8.0.0-rc.9 on all language corpora.** Compared with rc.8, it fixes 32 of 168 wrong answers in 16 languages,
  and one answer about the Rust standard library is newly wrong. All wrong answers of ABAP and Java are fixed.
  The corpus job in CI now tests rc.9, also for ABAP (Refs #8).
- **Speed of 8.0.0-rc.9 against rc.8** on three large projects, in `benchmarks/corpora-rc9.md`. Indexing is not slower, and
  the Rust standard library was about 15% faster with a quarter less memory. In Spring, the tested search in a
  single file takes about 17 ms instead of 8 ms. `benchmarks/java/search-scope.json` holds the searches (Refs #8).
- **No improvement by the search fix is shown in the Go task.** `gh-clone-address-callers` with 30 repetitions, native tools,
  8.0.0-rc.9 and a build of Core `15a4b6d` with tokensave-core#174. Both TokenSave versions passed 14 of 30 trials,
  native tools 16. The lower number of passes in the first run is not confirmed, the lower cost is (Refs #107).
- **First agent run outside Rust.** `gh-clone-address-callers` in GitHub CLI (Go), 20 pairs with Haiku 4.5 and
  8.0.0-rc.9. TokenSave with its rules cost 72% less (ratio 0.28, 95% interval 0.23 to 0.35), but only 6 of 20 answers
  were correct, against 13 of 20 with native tools. Its search favoured a similar function, and the agents did
  not reject it (Refs #107).
- **The second bug fix with Sonnet 5.6.** `worktree-config`, 20 pairs with 8.0.0-rc.9: no cost difference is shown
  (ratio 0.93, 95% interval 0.82 to 1.06). With Haiku 4.5, TokenSave had cost 38% less on the same task (Refs #107,
  #52).
- **A mix of eight agent tasks.** `benchmarks/agent-pilot/AGGREGATE.md` combines the sandbox runs of
  2026-12-27 with Haiku 4.5, counting each task once. TokenSave with its rules cost 25% less (ratio 0.75, 95%
  interval 0.70 to 0.81). Without the two caller searches the ratio is 0.85, and no saving per correct answer is
  shown. Eight tasks are too few for a general claim (Refs #107).
- **A second bug fix with 8.0.0-rc.9.** `worktree-config`, 20 pairs with Haiku 4.5: cost ratio 0.62 (0.53 to
  0.73), and every patch passed in both arms. With the index build, TokenSave took 20% longer (Refs #107, #52).
- **Cost of an unused TokenSave.** `build-lock-package-fields`, a task without code search, with 8.0.0-rc.9
  and Haiku 4.5 in the sandbox, 20 repetitions. Unused, the tools add 2,521 input tokens to the first model
  call, and with the rules 2,944. Later calls read them from the cache. No cost difference is shown (1.06,
  0.87 to 1.29, and 0.99, 0.83 to 1.19). The report proposes a regression budget (Refs #106, #52).
- **Rust module of the instruction benchmark in the sandbox.** Repeated with Haiku 4.5, 5 repetitions,
  without TokenSave. Split instruction files again cost less than one large file (0.42, 0.35 to 0.51),
  and all 10 trials passed. This completes the list of runs to repeat in `ISOLATION.md` (Refs #104, #26).
- **ripgrep impact task with 8.0.0-rc.9.** The ripgrep impact question repeated in the sandbox with
  Haiku 4.5, 20 repetitions. No cost difference to native tools is shown (1.02, 0.88 to 1.18). 10
  against 17 of 20 trials passed, which is no significant difference (p = 0.065) (Refs #104, #52, #3).
- **Field impact task with 8.0.0-rc.9.** The Helix impact question repeated in the sandbox with
  Haiku 4.5, 20 repetitions. No cost difference to native tools is shown (0.99, 0.83 to 1.18), and 9
  against 8 of 20 trials passed (Refs #104, #52, #3).
- **Second agent run with 8.0.0-rc.9.** The caller search in `tokensave-core` with native tools, rc.9
  and rc.8, Haiku 4.5, 20 repetitions each. No cost difference is shown between the releases (1.08,
  0.81 to 1.46), and the saving against native tools is confirmed (0.31, 0.25 to 0.40). 4 of 152
  `tokensave_read` calls failed with rc.9, against 16 of 172 with rc.8 (Refs #104, #52).
- **First agent run with 8.0.0-rc.9.** The Helix caller search compares native tools, rc.9 and rc.8
  in the sandbox with Haiku 4.5, 20 repetitions each. No cost difference is shown between the
  releases (0.98, 0.81 to 1.20), and the saving against native tools is confirmed (0.46, 0.40 to
  0.53). No `tokensave_read` call failed with rc.9 (Refs #104, #52).
- **Tokio sleep calls.** The Rust corpus CI job checks both calls to `Sleep::new_timeout`
  and rejects a spurious edge from `sleep` to `sleep_until` implied only by documentation.
  The supplemental corpus has its own rc.8 baseline (Refs #8).
- **Paired agent inference.** `agent inference` reports median cost ratios, pass-rate
  differences, simultaneous confidence intervals and planning power for main runs.
  Decisions use prospective cost and correctness margins. Earlier records without
  verified sandbox controls remain exploratory (Refs #105).
- **Offline Codex control.** Check the Helix caller release schedule with three isolated Codex
  CLI sessions against a local fixture. Verify both releases' guidance, perform real TokenSave
  lookups and grade all three mock answers. The test uses no account and measures no model
  performance (Refs #104).
- **One command for the latest `main`.** `cargo source-bench -- <command>` builds `tokensave-bench`
  from the latest `main` of Core and MCP, or from given refs, and runs it. An error before the start
  names both commits, and it never falls back to other versions. Suites that test a program, such as
  `corpus`, use the new build if you do not pass another one (Refs #15).
- **Label for published builds.** `info` and the reports have `dependencies`: `published`, `source`
  or `mixed`. A runner without both Core and MCP from source prints a notice on stderr before a
  benchmark. `--version` names the versions or commits of Core and MCP. Markdown reports about an
  external program name it, and mark the Core and MCP of the runner as such (Refs #15).
- **Runner build in every report.** The `corpus`, `plugin-hooks`, `mcp-calls`, `mcp-load`,
  `workspace`, `retrieval-repos`, `profile-overhead` and `db_workloads` reports now have the build of
  the runner: Core and MCP commits, lockfile hash, features and benchmark commit. The benchmark
  commit is now read when the runner is built. The export of `retrieval --website-out` has the
  commits and the lockfile hash of native runs. For an external program, its fields about Core, MCP
  and the database are now empty, because they described the runner (Refs #15).
- **Commits of the `cargo bench` benchmarks.** After a run, `large_repos` and `language_detection`
  write a manifest with the Core and MCP commits, build, hardware and tested repository to
  `target/criterion`. Criterion's results are now always there, or in `CRITERION_HOME`, also with
  `CARGO_TARGET_DIR` (Refs #15).
- **Queries of `large_repos`.** The five `tokensave_rank` queries are measured again: they were left
  out, because the tool requires `edge_kind`. Those of `tokensave_largest` and `tokensave_god_class`
  had an argument that the tools ignore, so all five were the same call. Their times cannot be
  compared with earlier ones (Refs #15).
- **Release comparison rc.8 against rc.7.** On `helix-home-path-callers`, rc.8 gave the full answer in 20
  of 20 trials and rc.7 in 12. Six of the eight failed rc.7 answers miss only the caller that
  tokensave-core#113 fixed. On `source-reader-callers` it was 18 and 19 of 20. No difference in cost
  is shown. The releases page now shows the notes of single runs (Refs #52).
- **Weekly source benchmarks.** A workflow compares the latest Core and MCP `main` commits with those
  of the last scheduled run that passed or was accepted. Both run in turn on the same machine, and a
  slowdown counts only if all three rounds show it. Reports go to the `benchmark-history` branch with
  a trend file for the website, and regressions and failed runs open or update an issue (Refs #13).
- **Query plans for removing stale edges.** [`edge-invalidation`](benchmarks/edge-invalidation/README.md)
  moves the harness from the reviews in Core to this repository and adds Core's current statement and
  indexes. With the current indexes, Core's statement takes 19 to 396 ms on all four
  graphs, which have reduced tables without Core's triggers. With the
  earlier ones, two graphs take more than 7 seconds (Refs #18).
- **Guide for checking a change.** [`VALIDATING-CHANGES.md`](docs/VALIDATING-CHANGES.md) lists which benchmark
  fits which change and how to compare two commits, with an example each from Core, MCP and the CLI (Refs #47).
- **Time split of agent trials.** `agent trajectories` shows how long each trial waited for the model,
  the tools and TokenSave. In every arm of the published comparisons, the median share of TokenSave
  calls is at most 1.5%. The highest share in one trial is 17.6% (Refs #23).
- **MCP call benchmark.** `tokensave-bench mcp-calls` measures the start of a server, its first answer
  and single warm calls, with one project and with several. With 8.0.0-rc.8 and an up-to-date index,
  the first answer comes after about 30 ms, also on Django. CI checks the answers (Refs #4).
- **MCP load benchmark.** `tokensave-bench mcp-load` checks answers and times with 1 to 16 clients,
  during syncs, with a client that reads late and with bursts of changes for the watcher. With
  8.0.0-rc.8 every answer is correct. One server does not get faster with more clients, while
  separate servers do. CI checks the answers (Refs #4).
- **Workspace benchmark.** `tokensave-bench workspace` indexes the projects of `tokensave-workspace`
  in one shared index and in separate ones. It checks discovery, separation, links between
  projects, sync and search. With 8.0.0-rc.8 the projects stay separate, but 12% of the links between
  them contradict their dependencies. CI checks the answers (Refs #47).
- **Plugin hook benchmark.** `tokensave-bench plugin-hooks` runs the hooks of the Claude Code plugin
  and checks their answers, time and added text. With 8.0.0-rc.8 every answer is the expected one,
  and a hook before a tool call takes about 4 to 6 ms. The first `Stop` hook takes several seconds
  with a long session history. CI checks the answers (Refs #47).
- **Comparison of agent instruction files.** Four `agent run` tasks, `instructions-module`,
  `instructions-release-page`, `instructions-guide-page` and `instructions-issue-triage`, compare
  one large `AGENTS.md` with the same rules split into task-specific files. They check the result
  and the rules followed separately, without TokenSave.
  [`INSTRUCTIONS.md`](benchmarks/agent-pilot/INSTRUCTIONS.md) describes the method. There are no
  results yet (Refs #26).
- **Bash corpus.** `tokensave-bench corpus` accepts `--language bash` and checks sourced files,
  functions that hide commands, and names in strings and heredocs on Kubernetes and Homebrew. The
  first run, with 8.0.0-rc.8, finds all links correct but does not index a function inside another
  function. CI checks Kubernetes on every pull request (Refs #8).
- **Lua corpus.** `tokensave-bench corpus` accepts `--language lua` and checks module tables, methods
  with `:`, metatables and `require` on Kong and Neovim. The first run, with 8.0.0-rc.8, shows that
  `self:name()` is not linked and that functions assigned to a field or inside a `do` block are not
  indexed. CI checks Kong on every pull request (Refs #8).
- **Scala corpus.** `tokensave-bench corpus` accepts `--language scala` and checks companion objects,
  traits, overloads, implicit conversions, extension methods and Scala 3 syntax on Spark and the
  Scala 3 compiler. The first run, with 8.0.0-rc.8, shows that a call that is the whole body of a
  method is not linked, overloads are mixed up and a `given` is not indexed. CI checks Spark on every
  pull request (Refs #8).
- **Dart corpus.** `tokensave-bench corpus` accepts `--language dart` and checks mixins, extensions,
  named and factory constructors and part files on Flutter and the Dart SDK. The first run, with
  8.0.0-rc.8, shows that `with`, `implements` and calls to named constructors give no link and that
  extension types are not indexed. CI checks the Dart SDK on every pull request (Refs #8).
- **PHP corpus.** `tokensave-bench corpus` accepts `--language php`. It checks traits, aliases,
  static calls and namespaces on Laravel and Symfony. The first run, with 8.0.0-rc.8, shows that
  calls to PHP methods and `implements` are not recorded at all. CI checks both repositories on
  every pull request (Refs #8).
- **Ruby corpus.** `tokensave-bench corpus` accepts `--language ruby`. It checks mixins, reopened
  classes, blocks and local variables with the name of a method on Rails and Discourse. The first
  run, with 8.0.0-rc.8, has no wrong link, but misses calls to modules with `extend self`. CI checks
  both repositories on every pull request (Refs #8).
- **Kotlin corpus.** `tokensave-bench corpus` accepts `--language kotlin`. It checks extension
  functions, companion objects, import aliases and overloads on kotlinx.coroutines and the Kotlin
  repository. The first run, with 8.0.0-rc.8, shows that import aliases are ignored, which can link a
  call to the wrong function. CI checks kotlinx.coroutines on every pull request (Refs #8).
- **Swift corpus.** `tokensave-bench corpus` accepts `--language swift`. It checks protocols,
  extensions, overloads by label and targets with copied code on SwiftNIO and SwiftPM. The first
  run, with 8.0.0-rc.8, shows that two valid statements make the index lose code, such as the class
  `BuildOperation`. CI checks both repositories on every pull request (Refs #8).
- **C++, JavaScript and C# corpora.** `tokensave-bench corpus` accepts `--language cpp`,
  `javascript` and `csharp`. They check overloads, headers, templates, CommonJS and ES modules,
  partial types and extension methods on OpenCV, LLVM, webpack, Node.js, ASP.NET Core and Roslyn.
  The first run, with 8.0.0-rc.8, shows that C++ definitions outside a class lose the class name,
  functions from `require(...)` are often not linked, and calls to C# extension methods on an object
  are not linked. CI checks OpenCV, webpack and ASP.NET Core on every pull request (Refs #8).
- **Python, Go and C corpora.** `tokensave-bench corpus` accepts `--language python`, `go` and `c`.
  They check import and package aliases, methods with common names, interfaces, static functions,
  headers and conditional variants on Django, NumPy, Kubernetes, Prometheus, Git and Linux. The
  first run, with 8.0.0-rc.8, shows that calls through Python import aliases are often not linked,
  Go interface methods are not indexed, and part of a Linux file is missing from the index. CI
  checks NumPy, Prometheus and Git on every pull request. `paths` in a corpus can now also name
  single files (Refs #8).
- **TypeScript corpus.** `tokensave-bench corpus --language typescript` checks package exports,
  re-exports, type-only imports, same-named declarations, classes and TSX on the TypeScript and
  VS Code repositories. The first run, with 8.0.0-rc.8, shows that imports through `exports` in a
  `package.json` are not linked. CI checks the TypeScript packages on every pull request. A corpus
  language can now have several file extensions (Refs #8).
- **Rust corpus.** `tokensave-bench corpus --language rust` checks imports, re-exports, methods,
  trait implementations and macros on Tokio and the Rust standard library. The first run, with
  8.0.0-rc.8, shows that items written inside macros are missing from the index. CI checks Tokio on
  every pull request. A corpus can now limit a large repository with `paths` (Refs #8).
- **Second impact analysis task.** `ripgrep-loop-error-impact` asks which
  functions in ripgrep stop compiling when the file-system loop variant of
  `ignore::Error` gains a field. The Rust compiler supplied the five expected
  functions in two crates, the `ignore` library and the `rg` binary. Matches
  that use `..` and a test that builds the variant are not in the answer
  (Refs #52, #3).
- **`ripgrep-posix-classes` agent task.** A feature task in a second
  repository unrelated to TokenSave: add POSIX character classes to globset's
  bracket expressions, pinned at the parent of ripgrep `109c400`. Six held-out
  tests use only the public API; two pass before the change and the upstream
  commit passes all six. The grader also runs globset's library unit tests:
  none may fail, and each of the 307 that pass at the pinned revision must
  pass again by name. The
  prompt exempts the new `[:` syntax inside brackets, which replaces some legacy
  matches, and leaves unknown class names ungraded. The change is local to one
  parser, so a code graph has no obvious advantage (Refs #71, #52).
- **Library unit tests in the Cargo grader.** A `CargoTests` task can set
  `lib_tests` to run the crate's unit tests as well. The grader checks the exact
  count at the pinned revision and records the passing names. A patch must
  fail none and pass every recorded name again, so it cannot drop or ignore an
  existing test and add another in its place. Added tests are allowed. The
  grader requests libtest's named output even when Cargo runs in quiet mode.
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
  published Core includes yet; the README gives the tested source build.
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

### Removed

- **Retrieval shell script.** `tokensave-bench retrieval-repos` replaces `benchmarks/retrieval/run.sh`,
  which used Python for its timing. It writes the same reports (Refs #23). The differences:
  - `--runs` and `--cpu-usage` replace the variables `RUNS` and `TOKENSAVE_CPU_USAGE`.
  - A report without results is an error, and repositories are fetched by commit.
  - Error output of a failed command goes to the terminal, not to `.err` files.
- **Python agent benchmark.** `tokensave-bench agent` replaces `scripts/agent-bench`.
  [`PYTHON-RUNNER.md`](benchmarks/agent-pilot/PYTHON-RUNNER.md) says what was ported, what was not, and
  how to run the old version again (Refs #23, #19).
