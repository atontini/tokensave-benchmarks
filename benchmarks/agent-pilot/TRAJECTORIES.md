# Agent pilot trajectories

How agents used their tools in the runs that compare the arms. This page is generated from the
trial records. Do not edit it. [`TRAJECTORY-FINDINGS.md`](TRAJECTORY-FINDINGS.md) explains what it
shows, and [`RESULTS.md`](RESULTS.md) holds outcomes, cost and time. After adding a run, list its
files in [`runs.json`](runs.json) and run:

```sh
tokensave-bench agent trajectories --runs benchmarks/agent-pilot/runs.json > benchmarks/agent-pilot/TRAJECTORIES.md
tokensave-bench agent trajectories --runs benchmarks/agent-pilot/runs.json --format json > benchmarks/agent-pilot/trajectories.json
```

The records hold no tool arguments, prompts or answers. They show what an agent did, not why.
Runs are not pooled, and trials with a harness error are left out.

## Tool choices

Only the arms with TokenSave. The columns under *First search* count trials by their first
retrieval call: a TokenSave tool, a native one (`Read`, `Grep` or `Glob`), or a TokenSave tool
called without its `mcp__tokensave__` prefix, which always fails. `ToolSearch` only loads tool
definitions and is not counted. The agent chose whether to use TokenSave, so the last two
columns do not show its effect.

| Task | Model | Run | Arm | Trials | First search: TokenSave | First search: native | First search: no prefix | Passed, used TokenSave | Passed, never used it |
|---|---|---|---|---:|---:|---:|---:|---:|---:|
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20) | Guided | 20 | 20 | 0 | 0 | 17 of 20 | 0 of 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16) | Guided | 16 | 11 | 5 | 0 | 7 of 11 | 1 of 5 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20) | Guided | 20 | 20 | 0 | 0 | 19 of 20 | 0 of 0 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20) | Guided | 20 | 20 | 0 | 0 | 8 of 20 | 0 of 0 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20) | Guided | 20 | 12 | 8 | 0 | 3 of 12 | 3 of 8 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20) | Guided | 20 | 9 | 11 | 0 | 9 of 12 | 7 of 8 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | TokenSave | 20 | 19 | 1 | 0 | 18 of 19 | 1 of 1 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | With skill | 20 | 20 | 0 | 0 | 18 of 20 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Guided | 20 | 20 | 0 | 0 | 15 of 20 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Previous release | 20 | 20 | 0 | 0 | 14 of 20 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Previous release | 20 | 20 | 0 | 0 | 12 of 20 | 0 of 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Guided | 20 | 20 | 0 | 0 | 18 of 20 | 0 of 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Previous release | 20 | 20 | 0 | 0 | 19 of 20 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8) | Guided | 16 | 16 | 0 | 0 | 9 of 16 | 0 of 0 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8) | Guided | 20 | 20 | 0 | 0 | 3 of 20 | 0 of 0 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Guided | 20 | 20 | 0 | 0 | 19 of 20 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Previous release | 20 | 20 | 0 | 0 | 19 of 20 | 0 of 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Guided | 20 | 20 | 0 | 0 | 18 of 20 | 0 of 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Previous release | 20 | 20 | 0 | 0 | 19 of 20 | 0 of 0 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9) | Guided | 20 | 20 | 0 | 0 | 9 of 20 | 0 of 0 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9) | Guided | 20 | 19 | 1 | 0 | 10 of 19 | 0 of 1 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | TokenSave | 20 | 0 | 20 | 0 | 0 of 0 | 2 of 20 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | Guided | 20 | 17 | 3 | 0 | 4 of 17 | 0 of 3 |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9) | Guided | 20 | 20 | 0 | 0 | 6 of 20 | 0 of 0 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Guided | 30 | 30 | 0 | 0 | 14 of 30 | 0 of 0 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Previous release | 30 | 30 | 0 | 0 | 14 of 30 | 0 of 0 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9) | Guided | 20 | 20 | 0 | 0 | 14 of 20 | 0 of 0 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9) | Guided | 40 | 40 | 0 | 0 | 25 of 40 | 0 of 0 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | Guided | 40 | 40 | 0 | 0 | 32 of 40 | 0 of 0 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | Candidate rules | 40 | 40 | 0 | 0 | 23 of 40 | 0 of 0 |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) | Guided | 20 | 20 | 0 | 0 | 20 of 20 | 0 of 0 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | TokenSave | 3 | 0 | 3 | 0 | 1 of 1 | 2 of 2 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | Guided | 3 | 1 | 2 | 0 | 2 of 2 | 1 of 1 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | TokenSave | 2 | 0 | 2 | 0 | 0 of 0 | 2 of 2 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | Guided | 2 | 1 | 0 | 1 | 2 of 2 | 0 of 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | TokenSave | 5 | 1 | 4 | 0 | 1 of 1 | 2 of 4 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | Guided | 5 | 5 | 0 | 0 | 5 of 5 | 0 of 0 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | Guided | 5 | 3 | 2 | 0 | 1 of 4 | 0 of 1 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | Candidate rules | 5 | 5 | 0 | 0 | 3 of 5 | 0 of 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs` | TokenSave | 5 | 0 | 5 | 0 | 1 of 1 | 2 of 4 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | TokenSave | 5 | 0 | 5 | 0 | 0 of 0 | 2 of 5 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | Guided | 5 | 0 | 4 | 1 | 1 of 1 | 3 of 4 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-20](results/2026-12-20) | TokenSave | 3 | 0 | 3 | 0 | 0 of 0 | 2 of 3 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Guided | 6 | 6 | 0 | 0 | 6 of 6 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Previous release | 6 | 6 | 0 | 0 | 4 of 6 | 0 of 0 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted` | Guided | 12 | 12 | 0 | 0 | 2 of 12 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Guided | 2 | 2 | 0 | 0 | 1 of 2 | 0 of 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Previous release | 1 | 1 | 0 | 0 | 1 of 1 | 0 of 0 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns` | Guided | 1 | 1 | 0 | 0 | 1 of 1 | 0 of 0 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped` | Guided | 6 | 6 | 0 | 0 | 6 of 6 | 0 of 0 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped` | Guided | 4 | 4 | 0 | 0 | 2 of 4 | 0 of 0 |

## Redundant searches and errors

- **Repeated** calls are native calls identical to an earlier one, with no edit in between.
  Overlapping searches with different arguments cannot be detected.
- **After TokenSave** counts native calls made after the first TokenSave result. Some are
  needed, for example to read a file before editing it.
- **Failed** calls returned an error to the agent. The reason is not recorded.

Medians are per trial. The other columns are totals for the arm.

| Task | Model | Run | Arm | Median TokenSave calls | Median native calls | Native calls | Repeated | After TokenSave | Failed native | Failed TokenSave |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20) | Baseline | n/a | 14.5 | 303 | 0 | n/a | 24 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20) | Guided | 5.5 | 0.0 | 3 | 0 | 3 | 0 | 4 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20) | Baseline | n/a | 28.5 | 594 | 1 | n/a | 26 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20) | Guided | 10.5 | 0.0 | 15 | 0 | 15 | 0 | 3 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16) | Baseline | n/a | 28.0 | 445 | 0 | n/a | 26 | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16) | Guided | 10.5 | 15.0 | 286 | 1 | 169 | 15 | 2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20) | Baseline | n/a | 13.0 | 280 | 0 | n/a | 21 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20) | Guided | 5.5 | 0.0 | 9 | 0 | 9 | 1 | 2 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20) | Baseline | n/a | 21.5 | 399 | 1 | n/a | 23 | n/a |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20) | Guided | 22.5 | 4.5 | 155 | 0 | 155 | 10 | 5 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20) | Baseline | n/a | 6.0 | 128 | 0 | n/a | 0 | n/a |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20) | Guided | 3.0 | 0.0 | 1 | 0 | 1 | 0 | 0 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20) | Baseline | n/a | 11.0 | 226 | 0 | n/a | 25 | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20) | Guided | 1.0 | 11.0 | 232 | 0 | 147 | 19 | 0 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20) | Baseline | n/a | 7.0 | 137 | 0 | n/a | 0 | n/a |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20) | Guided | 3.0 | 6.0 | 121 | 0 | 121 | 0 | 0 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20) | Baseline | n/a | 17.5 | 381 | 2 | n/a | 21 | n/a |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20) | Guided | 7.0 | 12.0 | 236 | 1 | 86 | 20 | 2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | Baseline | n/a | 14.0 | 302 | 0 | n/a | 19 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | TokenSave | 3.0 | 1.0 | 56 | 0 | 43 | 2 | 2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | With skill | 3.0 | 2.0 | 65 | 0 | 65 | 1 | 4 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Baseline | n/a | 14.0 | 283 | 0 | n/a | 22 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Guided | 5.5 | 0.0 | 4 | 0 | 4 | 0 | 3 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Previous release | 3.5 | 0.0 | 22 | 0 | 22 | 0 | 8 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Baseline | n/a | 14.0 | 285 | 0 | n/a | 23 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Guided | 4.5 | 0.0 | 4 | 0 | 4 | 1 | 9 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Previous release | 4.5 | 0.0 | 2 | 0 | 2 | 0 | 4 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Baseline | n/a | 30.0 | 593 | 1 | n/a | 27 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Guided | 11.0 | 0.0 | 7 | 0 | 7 | 0 | 9 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Previous release | 12.0 | 0.0 | 38 | 0 | 38 | 1 | 12 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8) | Baseline | n/a | 13.5 | 293 | 0 | n/a | 25 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8) | Guided | 5.0 | 0.0 | 11 | 0 | 11 | 0 | 32 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8) | Baseline | n/a | 28.5 | 580 | 1 | n/a | 32 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8) | Guided | 12.5 | 0.0 | 21 | 0 | 21 | 0 | 13 |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8) | Baseline | n/a | 23.5 | 403 | 0 | n/a | 28 | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8) | Guided | 7.5 | 18.0 | 282 | 1 | 282 | 15 | 7 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8) | Baseline | n/a | 9.0 | 196 | 0 | n/a | 16 | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8) | Guided | 2.0 | 14.0 | 272 | 0 | 272 | 29 | 0 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8) | Baseline | n/a | 6.0 | 128 | 0 | n/a | 0 | n/a |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8) | Guided | 3.0 | 5.0 | 104 | 0 | 104 | 0 | 1 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8) | Baseline | n/a | 6.0 | 114 | 0 | n/a | 0 | n/a |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8) | Guided | 3.0 | 0.0 | 1 | 0 | 1 | 0 | 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Baseline | n/a | 14.0 | 281 | 0 | n/a | 22 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Guided | 5.0 | 0.0 | 0 | 0 | 0 | 0 | 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Previous release | 4.0 | 0.0 | 2 | 0 | 2 | 0 | 6 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Baseline | n/a | 29.0 | 554 | 0 | n/a | 26 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Guided | 11.0 | 0.0 | 48 | 0 | 48 | 0 | 4 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Previous release | 12.5 | 0.0 | 13 | 0 | 12 | 2 | 16 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9) | Baseline | n/a | 23.0 | 459 | 1 | n/a | 25 | n/a |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9) | Guided | 21.5 | 8.5 | 200 | 0 | 200 | 5 | 8 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9) | Baseline | n/a | 18.5 | 411 | 5 | n/a | 24 | n/a |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9) | Guided | 12.0 | 13.0 | 242 | 0 | 223 | 9 | 1 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | Baseline | n/a | 3.0 | 50 | 0 | n/a | 14 | n/a |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | TokenSave | 0.0 | 1.5 | 38 | 0 | 0 | 7 | 0 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | Guided | 1.0 | 1.0 | 27 | 0 | 17 | 0 | 0 |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9) | Baseline | n/a | 13.0 | 279 | 0 | n/a | 20 | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9) | Guided | 8.0 | 8.0 | 179 | 0 | 179 | 7 | 0 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9) | Baseline | n/a | 9.0 | 178 | 0 | n/a | 0 | n/a |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9) | Guided | 8.0 | 2.0 | 71 | 0 | 71 | 0 | 3 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9) | Baseline | n/a | 28.5 | 566 | 1 | n/a | 9 | n/a |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9) | Guided | 6.0 | 0.0 | 32 | 0 | 32 | 0 | 0 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Baseline | n/a | 24.0 | 741 | 0 | n/a | 13 | n/a |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Guided | 6.0 | 0.0 | 39 | 0 | 39 | 0 | 2 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Previous release | 6.0 | 0.0 | 99 | 0 | 99 | 1 | 0 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9) | Baseline | n/a | 29.5 | 601 | 0 | n/a | 26 | n/a |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9) | Guided | 3.0 | 27.5 | 561 | 0 | 561 | 24 | 0 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9) | Baseline | n/a | 19.0 | 783 | 4 | n/a | 64 | n/a |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9) | Guided | 8.5 | 14.0 | 564 | 2 | 564 | 21 | 1 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | Guided | 12.0 | 12.0 | 517 | 2 | 517 | 26 | 2 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | Candidate rules | 15.0 | 9.0 | 452 | 4 | 452 | 19 | 4 |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9) | Baseline | n/a | 16.0 | 338 | 0 | n/a | 11 | n/a |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9) | Guided | 4.0 | 0.0 | 24 | 0 | 24 | 4 | 0 |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | Baseline | n/a | 7.0 | 136 | 0 | n/a | 0 | n/a |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | Guided | 3.0 | 0.0 | 3 | 0 | 3 | 0 | 0 |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) | Baseline | n/a | 3.0 | 64 | 0 | n/a | 0 | n/a |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) | Guided | 3.0 | 1.0 | 32 | 0 | 32 | 0 | 0 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) | Baseline | n/a | 6.0 | 115 | 0 | n/a | 0 | n/a |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) | Guided | 3.0 | 0.0 | 0 | 0 | 0 | 0 | 0 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | Baseline | n/a | 13.0 | 36 | 0 | n/a | 1 | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | TokenSave | 0.0 | 14.0 | 39 | 0 | 12 | 4 | 0 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | Guided | 1.0 | 19.0 | 43 | 0 | 23 | 3 | 0 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | Baseline | n/a | 10.5 | 21 | 0 | n/a | 1 | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | TokenSave | 0.0 | 16.0 | 32 | 0 | 0 | 5 | 0 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | Guided | 9.5 | 4.5 | 9 | 0 | 9 | 1 | 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | Baseline | n/a | 28.0 | 137 | 0 | n/a | 6 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | TokenSave | 0.0 | 28.0 | 119 | 0 | 2 | 3 | 0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | Guided | 13.0 | 0.0 | 4 | 0 | 4 | 1 | 2 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | Guided | 8.0 | 8.0 | 40 | 0 | 25 | 3 | 0 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | Candidate rules | 11.0 | 8.0 | 61 | 2 | 61 | 4 | 4 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs` | Baseline | n/a | 28.0 | 154 | 0 | n/a | 6 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs` | TokenSave | 0.0 | 32.0 | 143 | 0 | 7 | 5 | 0 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | Baseline | n/a | 22.0 | 115 | 0 | n/a | 6 | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | TokenSave | 0.0 | 32.0 | 162 | 0 | 0 | 8 | 0 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | Guided | 0.0 | 26.0 | 121 | 0 | 25 | 10 | 0 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-20](results/2026-12-20) | Baseline | n/a | 1.0 | 3 | 0 | n/a | 0 | n/a |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-20](results/2026-12-20) | TokenSave | 0.0 | 1.0 | 3 | 0 | 0 | 0 | 0 |
| `instructions-guide-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page` | One instruction file | n/a | 7.0 | 34 | 0 | n/a | 1 | n/a |
| `instructions-guide-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page` | Split instructions | n/a | 9.0 | 44 | 0 | n/a | 1 | n/a |
| `instructions-issue-triage` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage` | One instruction file | n/a | 0.0 | 0 | 0 | n/a | 0 | n/a |
| `instructions-issue-triage` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage` | Split instructions | n/a | 0.0 | 4 | 0 | n/a | 1 | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `module` | One instruction file | n/a | 0.0 | 0 | 0 | n/a | 0 | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `module` | Split instructions | n/a | 0.0 | 4 | 0 | n/a | 2 | n/a |
| `instructions-release-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page` | One instruction file | n/a | 6.0 | 27 | 0 | n/a | 0 | n/a |
| `instructions-release-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page` | Split instructions | n/a | 4.0 | 20 | 0 | n/a | 4 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Baseline | n/a | 12.0 | 79 | 0 | n/a | 5 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Guided | 6.5 | 0.0 | 0 | 0 | 0 | 0 | 2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Previous release | 5.0 | 0.0 | 0 | 0 | 0 | 0 | 0 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted` | Baseline | n/a | 9.0 | 132 | 0 | n/a | 13 | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted` | Guided | 2.0 | 14.0 | 167 | 0 | 167 | 11 | 1 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Baseline | n/a | 16.0 | 16 | 0 | n/a | 0 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Guided | 4.5 | 0.0 | 0 | 0 | 0 | 0 | 0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Previous release | 2.0 | 0.0 | 0 | 0 | 0 | 0 | 0 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns` | Baseline | n/a | 10.0 | 10 | 0 | n/a | 1 | n/a |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns` | Guided | 22.0 | 4.0 | 4 | 0 | 4 | 1 | 0 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9), `interrupted` | Baseline | n/a | n/a | 0 | 0 | n/a | 0 | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated) | One instruction file | n/a | 0.0 | 0 | 0 | n/a | 0 | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated) | Split instructions | n/a | 0.0 | 0 | 0 | n/a | 0 | n/a |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped` | Baseline | n/a | 9.0 | 47 | 0 | n/a | 0 | n/a |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped` | Guided | 10.0 | 1.5 | 17 | 0 | 17 | 0 | 0 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped` | Baseline | n/a | 33.0 | 100 | 0 | n/a | 6 | n/a |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped` | Guided | 3.0 | 26.0 | 103 | 0 | 103 | 3 | 0 |

## Where the time goes

Median seconds per trial, by the times at which the runner read each event:

- **Model** is the time without a pending tool call. It includes the network.
- **Tools** is the time with at least one pending call, so parallel calls count once. It includes
  commands such as builds and tests that the agent ran.
- **TokenSave** is the part of *Tools* in which a TokenSave call was pending. The last two
  columns are its share of the whole trial: the median, and the highest of any trial. Faster
  answers alone can save at most that share. Fewer calls can save more.

Each column has its own median, so the parts need not add up to the total. The total also includes the
time from the final result to the exit, but not the time to build the index before a trial.

| Task | Model | Run | Arm | Total | Startup | Model | Tools | TokenSave | TokenSave, % of total | Highest % |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20) | Baseline | 41.0 | 0.1 | 40.5 | 0.27 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20) | Guided | 26.3 | 0.2 | 25.7 | 0.18 | 0.17 | 0.7 | 4.2 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20) | Baseline | 67.0 | 0.1 | 66.3 | 0.51 | n/a | n/a | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20) | Guided | 24.7 | 0.2 | 24.1 | 0.36 | 0.34 | 1.1 | 2.1 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16) | Baseline | 100.1 | 0.1 | 99.1 | 0.76 | n/a | n/a | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16) | Guided | 110.9 | 0.2 | 108.7 | 1.16 | 0.86 | 0.7 | 2.3 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20) | Baseline | 33.5 | 0.4 | 32.8 | 0.42 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20) | Guided | 22.8 | 0.5 | 22.1 | 0.27 | 0.24 | 1.1 | 1.9 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20) | Baseline | 81.5 | 0.4 | 80.5 | 0.68 | n/a | n/a | n/a |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20) | Guided | 84.7 | 0.5 | 83.2 | 0.80 | 0.62 | 0.8 | 4.2 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20) | Baseline | 12.8 | 0.4 | 12.1 | 0.13 | n/a | n/a | n/a |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20) | Guided | 9.6 | 0.5 | 8.9 | 0.15 | 0.14 | 1.5 | 6.5 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20) | Baseline | 83.5 | 0.4 | 82.9 | 0.33 | n/a | n/a | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20) | Guided | 83.5 | 0.4 | 81.2 | 0.42 | 0.03 | 0.0 | 5.9 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20) | Baseline | 32.3 | 0.4 | 31.0 | 0.48 | n/a | n/a | n/a |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20) | Guided | 32.9 | 0.5 | 31.5 | 0.71 | 0.25 | 0.8 | 5.8 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20) | Baseline | 63.6 | 0.4 | 62.6 | 0.47 | n/a | n/a | n/a |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20) | Guided | 76.8 | 0.5 | 75.6 | 0.55 | 0.18 | 0.2 | 1.4 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | Baseline | 39.2 | 0.4 | 38.6 | 0.32 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | TokenSave | 17.6 | 0.5 | 16.6 | 0.12 | 0.07 | 0.4 | 3.6 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | With skill | 19.8 | 0.4 | 19.2 | 0.18 | 0.12 | 0.6 | 6.4 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Baseline | 41.9 | 0.5 | 40.4 | 0.48 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Guided | 27.2 | 0.5 | 26.2 | 0.36 | 0.35 | 1.3 | 3.6 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Previous release | 22.4 | 0.5 | 21.4 | 0.36 | 0.30 | 1.2 | 17.6 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Baseline | 38.1 | 0.4 | 37.3 | 0.38 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Guided | 19.3 | 0.5 | 18.7 | 0.15 | 0.14 | 0.7 | 1.3 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Previous release | 25.8 | 0.5 | 25.1 | 0.16 | 0.15 | 0.7 | 2.0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Baseline | 65.9 | 0.4 | 65.0 | 0.59 | n/a | n/a | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Guided | 25.5 | 0.5 | 24.1 | 0.26 | 0.26 | 0.9 | 5.9 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Previous release | 26.1 | 0.5 | 25.3 | 0.34 | 0.34 | 1.2 | 1.7 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8) | Baseline | 42.6 | 0.7 | 41.5 | 0.36 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8) | Guided | 24.2 | 0.7 | 23.2 | 0.28 | 0.27 | 1.0 | 2.0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8) | Baseline | 74.5 | 0.6 | 72.9 | 0.58 | n/a | n/a | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8) | Guided | 26.6 | 0.6 | 25.5 | 0.30 | 0.29 | 0.9 | 1.9 |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8) | Baseline | 95.9 | 0.6 | 93.5 | 0.87 | n/a | n/a | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8) | Guided | 91.9 | 0.7 | 89.5 | 1.02 | 0.52 | 0.8 | 1.6 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8) | Baseline | 85.3 | 0.6 | 84.4 | 0.30 | n/a | n/a | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8) | Guided | 85.3 | 0.6 | 84.1 | 0.42 | 0.10 | 0.1 | 1.3 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8) | Baseline | 31.3 | 0.6 | 30.3 | 0.28 | n/a | n/a | n/a |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8) | Guided | 34.0 | 0.7 | 32.8 | 0.51 | 0.27 | 0.8 | 6.8 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8) | Baseline | 13.7 | 0.5 | 13.0 | 0.18 | n/a | n/a | n/a |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8) | Guided | 9.5 | 0.6 | 8.7 | 0.13 | 0.13 | 1.4 | 3.2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Baseline | 40.4 | 0.6 | 39.5 | 0.30 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Guided | 19.3 | 0.6 | 18.6 | 0.15 | 0.14 | 0.7 | 2.2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Previous release | 19.8 | 0.6 | 19.0 | 0.13 | 0.13 | 0.6 | 1.2 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Baseline | 68.6 | 0.5 | 67.4 | 0.59 | n/a | n/a | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Guided | 24.6 | 0.6 | 23.7 | 0.27 | 0.24 | 0.9 | 1.6 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Previous release | 28.5 | 0.6 | 27.5 | 0.28 | 0.26 | 0.9 | 2.3 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9) | Baseline | 88.0 | 0.5 | 86.9 | 0.60 | n/a | n/a | n/a |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9) | Guided | 94.5 | 0.6 | 93.2 | 0.84 | 0.58 | 0.6 | 1.3 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9) | Baseline | 76.9 | 0.6 | 76.0 | 0.38 | n/a | n/a | n/a |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9) | Guided | 82.9 | 0.6 | 81.7 | 0.54 | 0.25 | 0.3 | 0.8 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | Baseline | 36.7 | 0.6 | 36.0 | 0.14 | n/a | n/a | n/a |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | TokenSave | 40.8 | 0.6 | 40.1 | 0.09 | 0.00 | 0.0 | 0.0 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | Guided | 35.2 | 0.6 | 34.5 | 0.11 | 0.03 | 0.1 | 0.2 |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9) | Baseline | 54.2 | 0.6 | 52.8 | 0.75 | n/a | n/a | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9) | Guided | 59.5 | 0.6 | 58.0 | 0.66 | 0.38 | 0.7 | 3.1 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9) | Baseline | 33.5 | 0.5 | 32.5 | 0.28 | n/a | n/a | n/a |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9) | Guided | 33.8 | 0.6 | 32.4 | 0.66 | 0.45 | 1.3 | 8.6 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9) | Baseline | 69.8 | 0.5 | 68.9 | 0.51 | n/a | n/a | n/a |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9) | Guided | 23.9 | 0.6 | 22.6 | 0.35 | 0.29 | 1.2 | 7.3 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Baseline | 55.4 | 0.5 | 54.2 | 0.59 | n/a | n/a | n/a |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Guided | 24.7 | 0.6 | 23.5 | 0.30 | 0.28 | 1.1 | 2.3 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Previous release | 26.0 | 0.6 | 25.0 | 0.32 | 0.25 | 1.0 | 1.7 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9) | Baseline | 152.9 | 0.6 | 150.7 | 0.96 | n/a | n/a | n/a |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9) | Guided | 142.5 | 0.7 | 140.1 | 1.06 | 0.14 | 0.1 | 0.2 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9) | Baseline | 77.4 | 0.6 | 76.5 | 0.38 | n/a | n/a | n/a |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9) | Guided | 86.6 | 0.7 | 85.3 | 0.52 | 0.22 | 0.2 | 0.7 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | Guided | 85.4 | 0.6 | 84.2 | 0.54 | 0.28 | 0.3 | 0.7 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | Candidate rules | 77.2 | 0.6 | 75.7 | 0.50 | 0.29 | 0.4 | 0.7 |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9) | Baseline | 44.7 | 0.6 | 43.6 | 0.40 | n/a | n/a | n/a |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9) | Guided | 19.4 | 0.7 | 18.7 | 0.14 | 0.12 | 0.6 | 0.9 |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | Baseline | 15.4 | 0.6 | 14.3 | 0.19 | n/a | n/a | n/a |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | Guided | 12.0 | 0.6 | 11.2 | 0.14 | 0.13 | 1.1 | 1.5 |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) | Baseline | 12.3 | 0.6 | 11.3 | 0.10 | n/a | n/a | n/a |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) | Guided | 13.2 | 0.6 | 12.4 | 0.25 | 0.20 | 1.6 | 1.9 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) | Baseline | 14.5 | 0.6 | 13.7 | 0.16 | n/a | n/a | n/a |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) | Guided | 10.6 | 0.7 | 9.4 | 0.13 | 0.13 | 1.1 | 1.9 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | Baseline | 47.0 | 0.2 | 46.0 | 0.61 | n/a | n/a | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | TokenSave | 71.6 | 0.3 | 70.7 | 0.45 | 0.00 | 0.0 | 0.1 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | Guided | 56.0 | 0.3 | 54.7 | 0.72 | 0.03 | 0.0 | 1.4 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | Baseline | 42.6 | 0.1 | 41.8 | 0.57 | n/a | n/a | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | TokenSave | 57.8 | 0.2 | 57.0 | 0.57 | 0.00 | 0.0 | 0.0 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | Guided | 52.1 | 0.3 | 51.2 | 0.63 | 0.39 | 0.8 | 0.8 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | Baseline | 61.8 | 0.1 | 60.9 | 0.55 | n/a | n/a | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | TokenSave | 61.7 | 0.2 | 60.9 | 0.43 | 0.00 | 0.0 | 0.6 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | Guided | 27.9 | 0.4 | 27.2 | 0.32 | 0.32 | 0.9 | 1.3 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | Guided | 69.6 | 0.2 | 66.8 | 1.06 | 0.28 | 0.5 | 3.1 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | Candidate rules | 87.3 | 0.3 | 84.9 | 1.50 | 0.76 | 1.2 | 2.1 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs` | Baseline | 58.6 | 0.1 | 57.7 | 0.75 | n/a | n/a | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs` | TokenSave | 56.3 | 0.2 | 55.5 | 0.72 | 0.00 | 0.0 | 0.2 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | Baseline | 65.9 | 0.1 | 64.4 | 0.72 | n/a | n/a | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | TokenSave | 122.4 | 0.3 | 121.5 | 0.95 | 0.00 | 0.0 | 0.0 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | Guided | 82.1 | 0.2 | 80.2 | 0.81 | 0.00 | 0.0 | 0.2 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-20](results/2026-12-20) | Baseline | 42.7 | 0.1 | 42.5 | 0.04 | n/a | n/a | n/a |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-20](results/2026-12-20) | TokenSave | 32.9 | 0.2 | 32.6 | 0.04 | 0.00 | 0.0 | 0.0 |
| `instructions-guide-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page` | One instruction file | 42.3 | 0.4 | 41.4 | 0.48 | n/a | n/a | n/a |
| `instructions-guide-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page` | Split instructions | 44.9 | 0.4 | 43.9 | 0.57 | n/a | n/a | n/a |
| `instructions-issue-triage` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage` | One instruction file | 19.8 | 0.4 | 19.3 | 0.03 | n/a | n/a | n/a |
| `instructions-issue-triage` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage` | Split instructions | 24.9 | 0.4 | 24.4 | 0.05 | n/a | n/a | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `module` | One instruction file | 9.0 | 0.4 | 8.6 | 0.03 | n/a | n/a | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `module` | Split instructions | 11.4 | 0.4 | 10.8 | 0.05 | n/a | n/a | n/a |
| `instructions-release-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page` | One instruction file | 23.1 | 0.4 | 22.5 | 0.17 | n/a | n/a | n/a |
| `instructions-release-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page` | Split instructions | 19.7 | 0.4 | 19.1 | 0.13 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Baseline | 34.5 | 0.4 | 33.9 | 0.28 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Guided | 22.6 | 0.5 | 21.9 | 0.14 | 0.13 | 0.6 | 0.9 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Previous release | 24.8 | 0.5 | 24.1 | 0.17 | 0.16 | 0.6 | 1.0 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted` | Baseline | 84.4 | 0.6 | 83.4 | 0.34 | n/a | n/a | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted` | Guided | 98.0 | 0.6 | 96.7 | 0.52 | 0.12 | 0.1 | 0.5 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Baseline | 50.5 | 0.6 | 49.6 | 0.37 | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Guided | 20.9 | 0.6 | 20.0 | 0.27 | 0.26 | 1.3 | 1.4 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Previous release | 20.0 | 0.6 | 19.2 | 0.07 | 0.07 | 0.3 | 0.3 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns` | Baseline | 67.1 | 0.5 | 66.3 | 0.28 | n/a | n/a | n/a |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns` | Guided | 58.6 | 0.5 | 57.0 | 1.02 | 0.81 | 1.4 | 1.4 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9), `interrupted` | Baseline | n/a | n/a | n/a | n/a | n/a | n/a | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated) | One instruction file | 9.6 | 0.6 | 8.9 | 0.05 | n/a | n/a | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated) | Split instructions | 9.5 | 0.6 | 8.9 | 0.03 | n/a | n/a | n/a |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped` | Baseline | 32.4 | 0.6 | 31.1 | 0.41 | n/a | n/a | n/a |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped` | Guided | 38.2 | 0.8 | 36.1 | 1.06 | 0.72 | 1.7 | 19.6 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped` | Baseline | 145.6 | 0.5 | 144.1 | 1.19 | n/a | n/a | n/a |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped` | Guided | 161.4 | 0.6 | 159.4 | 1.30 | 0.16 | 0.1 | 0.1 |

## Representative pairs

Fixed rules select up to three pairs from each main run:

1. the pair with the median cost ratio, or the lower of the two middle ones
2. the first repetition in which only the reference arm passed
3. the first repetition in which only the other arm passed

A run without such a pair has fewer. The last two show failures, so they are not typical
trials. Each line lists the calls in order. TokenSave tools are in bold without their prefix,
and `×` counts consecutive calls to the same tool.

### `helix-home-path-callers`, Haiku 4.5

[2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20)

Repetition 3: median cost ratio.

- Baseline, `pass`, $0.100, 323,837 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×10 (1 failed) → Grep
- Guided, `pass`, $0.053, 100,642 input tokens: **search** → **read** ×2 (1 failed) → **callers** → **read** ×4

Repetition 2: first in which only Baseline passed.

- Baseline, `pass`, $0.090, 267,342 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×6 → Grep ×2
- Guided, `wrong_answer`, $0.027, 49,780 input tokens: ToolSearch → **context** → **callers**

### `source-reader-callers`, Haiku 4.5

[2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20)

Repetition 5: median cost ratio.

- Baseline, `agent_failed`, $0.234, 400,439 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×4 → Grep → Read ×2 → Grep → Read ×2
- Guided, `pass`, $0.063, 142,548 input tokens: **search** → **read** ×2 (1 failed) → **callers** → **read** ×8 → Grep ×2 → **read** ×2

Repetition 1: first in which only Guided passed.

- Baseline, `agent_failed`, $0.177, 809,350 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep ×2 → Read → Grep → Read ×2 → Grep → Read ×8 → Grep → Read ×8 → Grep → Read
- Guided, `pass`, $0.080, 191,633 input tokens: **search** → **context** → ToolSearch → **read** → ToolSearch → **callers** → **read** ×8 → Grep ×6

### `undecided-calls`, Haiku 4.5

[2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16)

Repetition 9: median cost ratio.

- Baseline, `check_failed`, $0.330, 1,204,319 input tokens: Glob → Read ×4 → Grep ×2 (1 failed) → Read → Grep → Read ×2 → Grep → Read → Grep → Read ×2 → Grep → Read → Grep ×2 → Read → Grep → Edit → Read
- Guided, `check_failed`, $0.250, 866,715 input tokens: Glob → Read (1 failed) → Grep ×2 (1 failed) → Read ×2 → Grep → Read ×2 → Grep ×3 → Read ×4 → Grep → Read → Grep ×4 → Read → Edit

Repetition 2: first in which only Baseline passed.

- Baseline, `pass`, $0.317, 1,418,060 input tokens: Glob → Read ×4 → Grep ×2 (1 failed) → Read → Grep ×2 → Read → Grep → Read → Edit → Grep → Read ×3 → Edit → Grep ×2 → Read ×2 → Grep ×2 → Read → Grep ×4 → Edit → Read ×2
- Guided, `check_failed`, $0.243, 964,885 input tokens: Glob → Read ×5 → Grep ×2 (1 failed) → Read → Grep ×4 → Read ×2 → Grep ×2 → Read ×3 → Grep ×3 → Read → Edit

Repetition 1: first in which only Guided passed.

- Baseline, `check_failed`, $0.374, 1,329,467 input tokens: Glob → Read ×3 (1 failed) → Grep ×2 (2 failed) → Read → Grep → Read ×3 → Grep → Read ×3 → Grep → Read ×4 → Grep → Read → Grep → Read ×3 → Grep ×2 → Read → Grep → Read → Edit
- Guided, `pass`, $0.252, 817,361 input tokens: Glob → Read ×4 → Grep ×4 (2 failed) → Read → Grep → Read ×2 → Edit → Grep ×2 → Read → Edit

### `helix-home-path-callers`, Haiku 4.5

[2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20)

Repetition 11: median cost ratio.

- Baseline, `pass`, $0.074, 172,104 input tokens: Grep → Read → Grep → Read ×8 → Grep
- Guided, `pass`, $0.045, 111,457 input tokens: **search** → ToolSearch → **read** → ToolSearch → **callers** → **read** ×2

Repetition 16: first in which only Baseline passed.

- Baseline, `pass`, $0.103, 334,203 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×8 → Grep → Read
- Guided, `wrong_answer`, $0.034, 66,798 input tokens: **context** → **callers** → ToolSearch → **body** ×3

### `helix-field-impact`, Haiku 4.5

[2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20)

Repetition 8: median cost ratio.

- Baseline, `wrong_answer`, $0.110, 219,023 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read → Grep ×4
- Guided, `wrong_answer`, $0.104, 248,323 input tokens: **context** → **search** → ToolSearch → **read** → **search** → **read** ×16 → **search** → **read**

Repetition 2: first in which only Baseline passed.

- Baseline, `pass`, $0.157, 504,040 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×14 → Grep ×3
- Guided, `wrong_answer`, $0.098, 241,515 input tokens: **context** → **search** ×4 → ToolSearch → **read** → **callers** → Grep ×2 (1 failed) → **read** → Grep ×2

Repetition 5: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.310, 1,410,388 input tokens: Glob → Grep ×3 (1 failed) → Read → Grep → Read → Grep ×2 → Read ×15 → Grep ×4 → Read ×2 → Grep ×3 → Read → Grep
- Guided, `pass`, $0.217, 900,004 input tokens: ToolSearch → **context** → **search** ×3 → ToolSearch → **read** → **callers** → **search** → **read** ×19 → Grep ×2 → **read** → Grep ×3

### `helix-home-path-callers`, Sonnet 5.6

[2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20)

Repetition 2: median cost ratio.

- Baseline, `pass`, $0.071, 41,175 input tokens: Grep ×2 → Read → Grep → Read ×2
- Guided, `pass`, $0.042, 34,917 input tokens: **context** → **callers** → **search**

### `helix-short-hex`, Haiku 4.5

[2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20)

Repetition 0: median cost ratio.

- Baseline, `pass`, $0.177, 396,605 input tokens: Glob → Read ×2 → Edit ×3 → Read ×5 (1 failed)
- Guided, `pass`, $0.186, 478,707 input tokens: **search** → Read ×2 → Grep ×2 → Read → Edit ×4 → Read → Edit → Read ×4

Repetition 2: first in which only Baseline passed.

- Baseline, `pass`, $0.190, 470,295 input tokens: Glob → Read ×2 → Edit ×2 → Read ×2 → Grep → Read ×5
- Guided, `check_failed`, $0.106, 327,429 input tokens: Glob → Grep → Read ×3 → Edit ×3 → Read ×4

Repetition 6: first in which only Guided passed.

- Baseline, `check_failed`, $0.193, 579,333 input tokens: Glob → Read ×2 → Grep → Edit ×4 (1 failed) → Read → Edit → Read ×6 (2 failed)
- Guided, `pass`, $0.139, 451,055 input tokens: **search** → Read ×2 → Grep ×4 → Edit ×3 → Read → Edit → Read ×4 (1 failed)

### `helix-short-hex`, Sonnet 5.6

[2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20)

Repetition 13: median cost ratio.

- Baseline, `pass`, $0.123, 52,052 input tokens: Grep → Read ×5 → Grep → Edit ×4 → Read ×2
- Guided, `pass`, $0.132, 97,259 input tokens: **context** → **search** → Read ×4 → Grep → Read → Edit ×5

### `ripgrep-loop-error-impact`, Haiku 4.5

[2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20)

Repetition 14: median cost ratio.

- Baseline, `pass`, $0.111, 311,236 input tokens: Read (1 failed) → Glob → Read (1 failed) → Glob → Read → Grep → Read ×7 → Grep ×2 (1 failed) → Glob → Grep
- Guided, `pass`, $0.108, 360,173 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×7 → Grep → Read ×5

Repetition 5: first in which only Baseline passed.

- Baseline, `pass`, $0.112, 363,076 input tokens: Glob → Read → Grep → Read ×8 → Grep ×6 (1 failed)
- Guided, `wrong_answer`, $0.145, 303,016 input tokens: Glob → Read (1 failed) → Glob → Read → ToolSearch → **search** → Read ×7 → Grep

Repetition 3: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.090, 193,036 input tokens: Glob → Read → Grep → Read ×7 → Grep → Read → Grep ×2
- Guided, `pass`, $0.166, 693,056 input tokens: **status** → **search** ×2 → **read** ×2 (1 failed) → **search** → **callers** → **search** → **read** ×7 (1 failed) → **search** ×2 → Grep ×4 → Glob → Read (1 failed) → Glob ×2 → Read ×2 (1 failed) → Grep ×2

### `helix-home-path-callers`, Haiku 4.5

[2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20)

Repetition 13: median cost ratio.

- Baseline, `pass`, $0.082, 262,344 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×7 → Grep
- TokenSave, `pass`, $0.041, 73,426 input tokens: **context** → **search** ×2 → Read → **callers**

Repetition 3: first in which only Baseline passed.

- Baseline, `pass`, $0.096, 323,479 input tokens: Glob → Grep ×3 (1 failed) → Read → Grep → Read ×7 → Grep ×3
- TokenSave, `wrong_answer`, $0.042, 79,566 input tokens: **search** → Read → **callers** → Read ×2

Repetition 19: median cost ratio.

- Baseline, `pass`, $0.074, 217,661 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×6
- With skill, `pass`, $0.037, 65,451 input tokens: **context** → **search** → Read → **callers**

Repetition 6: first in which only Baseline passed.

- Baseline, `pass`, $0.123, 453,600 input tokens: Glob → Grep ×3 (1 failed) → Read ×9 → Grep ×5
- With skill, `wrong_answer`, $0.055, 97,534 input tokens: **search** → **read** (1 failed) → Read → **callers** → Read ×2

Repetition 7: median cost ratio.

- TokenSave, `pass`, $0.035, 54,047 input tokens: **search** ×2 → Read → **callers**
- With skill, `pass`, $0.035, 55,308 input tokens: **context** → **callers** → Read ×3

Repetition 6: first in which only TokenSave passed.

- TokenSave, `pass`, $0.084, 291,107 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×7 → Grep
- With skill, `wrong_answer`, $0.055, 97,534 input tokens: **search** → **read** (1 failed) → Read → **callers** → Read ×2

Repetition 3: first in which only With skill passed.

- TokenSave, `wrong_answer`, $0.042, 79,566 input tokens: **search** → Read → **callers** → Read ×2
- With skill, `pass`, $0.032, 54,241 input tokens: **search** ×2 → **callers** → Read

### `helix-home-path-callers`, Haiku 4.5

[2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20)

Repetition 13: median cost ratio.

- Baseline, `pass`, $0.110, 330,943 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×5 → Grep ×9
- Guided, `wrong_answer`, $0.060, 129,590 input tokens: **search** → ToolSearch → **read** → **callers** → **read** ×8 (1 failed)

Repetition 9: first in which only Baseline passed.

- Baseline, `pass`, $0.076, 223,316 input tokens: Glob → Grep ×2 (1 failed) → Read ×8 → Grep
- Guided, `wrong_answer`, $0.034, 76,070 input tokens: **search** → ToolSearch → **read** → ToolSearch → **callers**

Repetition 7: median cost ratio.

- Baseline, `pass`, $0.089, 282,222 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×9
- Previous release, `wrong_answer`, $0.045, 80,992 input tokens: **context** → **search** → **read** ×2 (1 failed) → **callers**

Repetition 3: first in which only Baseline passed.

- Baseline, `pass`, $0.070, 222,174 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×7
- Previous release, `wrong_answer`, $0.033, 57,724 input tokens: **context** → **callers** → Glob

Repetition 4: median cost ratio.

- Previous release, `wrong_answer`, $0.035, 85,722 input tokens: **context** → **callers** → Read ×3
- Guided, `pass`, $0.039, 79,588 input tokens: **search** → ToolSearch → **read** → **callers** → **read**

Repetition 9: first in which only Previous release passed.

- Previous release, `pass`, $0.043, 74,307 input tokens: **search** → **read** (1 failed) → Read → **callers**
- Guided, `wrong_answer`, $0.034, 76,070 input tokens: **search** → ToolSearch → **read** → ToolSearch → **callers**

Repetition 3: first in which only Guided passed.

- Previous release, `wrong_answer`, $0.033, 57,724 input tokens: **context** → **callers** → Glob
- Guided, `pass`, $0.059, 126,053 input tokens: **context** → **search** → ToolSearch → **read** → **callers** → **read** ×8

### `helix-home-path-callers`, Haiku 4.5

[2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers`

Repetition 7: median cost ratio.

- Baseline, `pass`, $0.079, 249,496 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×8
- Guided, `pass`, $0.039, 80,390 input tokens: **context** → **search** → ToolSearch → **read** → **callers**

Repetition 4: median cost ratio.

- Baseline, `pass`, $0.086, 296,085 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×10 (1 failed)
- Previous release, `pass`, $0.045, 94,412 input tokens: **context** → **callers** → ToolSearch → **read** ×2

Repetition 0: first in which only Baseline passed.

- Baseline, `pass`, $0.091, 200,796 input tokens: Glob → Grep ×4 (2 failed) → Read → Grep → Read ×6 → Grep ×2 → Read
- Previous release, `wrong_answer`, $0.031, 60,354 input tokens: **search** → **body** → **callers** → **read** ×5 (3 failed)

Repetition 15: median cost ratio.

- Previous release, `pass`, $0.048, 101,646 input tokens: **search** → ToolSearch → **read** → **callers** → **read** ×4
- Guided, `pass`, $0.046, 100,159 input tokens: **context** → **search** → **read** ×2 (1 failed) → **callers** → **read**

Repetition 0: first in which only Guided passed.

- Previous release, `wrong_answer`, $0.031, 60,354 input tokens: **search** → **body** → **callers** → **read** ×5 (3 failed)
- Guided, `pass`, $0.049, 87,640 input tokens: **context** → **search** → **read** ×2 (1 failed) → **callers**

### `source-reader-callers`, Haiku 4.5

[2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers`

Repetition 4: median cost ratio.

- Baseline, `pass`, $0.182, 620,524 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×12 → Grep ×2 → Read ×4 → Grep ×3 → Read ×3 → Grep ×3 (1 failed)
- Guided, `pass`, $0.050, 115,964 input tokens: **context** → **callers** → **read** ×11 (3 failed)

Repetition 0: first in which only Baseline passed.

- Baseline, `pass`, $0.140, 548,175 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read → Grep → Read ×17
- Guided, `malformed_answer`, $0.063, 144,059 input tokens: **context** → **search** → **read** ×4 (1 failed) → **callers** → Glob → Grep

Repetition 6: first in which only Guided passed.

- Baseline, `agent_failed`, $0.208, 929,002 input tokens: Glob → Grep ×3 (1 failed) → Read ×3 → Grep → Read ×7 → Grep → Read ×9 → Grep → Read ×2 → Grep ×2
- Guided, `pass`, $0.070, 202,843 input tokens: **context** → **search** → ToolSearch → **read** → **callers** → **read** ×4 → Grep ×2 → **read** ×3

Repetition 17: median cost ratio.

- Baseline, `pass`, $0.179, 713,851 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×2 → Grep → Read → Grep ×2 → Read ×13 → Grep
- Previous release, `pass`, $0.051, 124,737 input tokens: **search** ×2 → ToolSearch → **read** → **callers** → **read** ×8

Repetition 18: first in which only Baseline passed.

- Baseline, `pass`, $0.173, 533,721 input tokens: Glob → Grep ×5 (3 failed) → Read ×4 → Grep → Read ×9 → Grep → Read ×8 → Grep → Read ×3
- Previous release, `agent_failed`, $0.161, 751,057 input tokens: **context** → **search** ×2 → Grep → **search** → ToolSearch → **read** → **search** ×2 → **read** → Grep ×2 → **read** → Grep ×2 → **read** → **callers** → **read** ×9 → Grep ×3 (1 failed) → **read**

Repetition 6: first in which only Previous release passed.

- Baseline, `agent_failed`, $0.208, 929,002 input tokens: Glob → Grep ×3 (1 failed) → Read ×3 → Grep → Read ×7 → Grep → Read ×9 → Grep → Read ×2 → Grep ×2
- Previous release, `pass`, $0.047, 114,406 input tokens: **context** → **search** → ToolSearch → **read** → **callers** → **read** ×8

Repetition 7: median cost ratio.

- Previous release, `pass`, $0.051, 115,240 input tokens: **search** → ToolSearch → **read** → ToolSearch → **callers** → **read** ×8
- Guided, `pass`, $0.054, 136,849 input tokens: **context** → **search** → ToolSearch → **read** → **callers** → **read** ×8

Repetition 0: first in which only Previous release passed.

- Previous release, `pass`, $0.097, 314,064 input tokens: **context** → **search** → Grep → **search** → **read** → **callers** → **read** ×12 (4 failed) → Grep ×2 → **read** ×3 → Grep ×5 → **read** ×2
- Guided, `malformed_answer`, $0.063, 144,059 input tokens: **context** → **search** → **read** ×4 (1 failed) → **callers** → Glob → Grep

Repetition 18: first in which only Guided passed.

- Previous release, `agent_failed`, $0.161, 751,057 input tokens: **context** → **search** ×2 → Grep → **search** → ToolSearch → **read** → **search** ×2 → **read** → Grep ×2 → **read** → Grep ×2 → **read** → **callers** → **read** ×9 → Grep ×3 (1 failed) → **read**
- Guided, `pass`, $0.034, 80,035 input tokens: **context** → **callers** → ToolSearch → **read** ×2

### `helix-home-path-callers`, Haiku 4.5

[2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8)

Repetition 10: median cost ratio.

- Baseline, `pass`, $0.084, 278,455 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×7 → Glob → Grep
- Guided, `pass`, $0.038, 97,580 input tokens: **context** → **callers** → ToolSearch → **read** ×3

### `source-reader-callers`, Haiku 4.5

[2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8)

Repetition 15: median cost ratio.

- Baseline, `wrong_answer`, $0.192, 813,047 input tokens: Glob → Grep ×4 (1 failed) → Read → Grep → Read → Grep → Read ×6 → Grep → Read ×12 → Grep
- Guided, `pass`, $0.051, 135,013 input tokens: **context** → **search** ×3 → ToolSearch → **read** → **callers** → **read** ×8

Repetition 0: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.152, 548,679 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×5 → Grep → Read ×12 → Grep
- Guided, `pass`, $0.044, 101,061 input tokens: **context** → **callers** → **read** ×11 (3 failed)

### `undecided-calls`, Haiku 4.5

[2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8)

Repetition 6: median cost ratio.

- Baseline, `pass`, $0.288, 1,250,107 input tokens: Glob → Read ×3 → Grep (1 failed) → Read ×2 → Grep → Read → Grep → Read → Grep ×2 → Read → Grep ×2 → Edit ×2 → Read ×2 → Grep ×4 → Read
- Guided, `pass`, $0.190, 836,933 input tokens: **context** → **search** → **read** (1 failed) → Read ×4 → Grep ×2 (1 failed) → Read → Grep → Read ×2 → Edit → Grep → Read → Edit → Grep → Read → Grep ×2 → Read ×3 → Grep → Read → Grep → Read

Repetition 5: first in which only Baseline passed.

- Baseline, `pass`, $0.278, 1,176,894 input tokens: Read (1 failed) → Glob → Read ×3 → Grep ×2 (1 failed) → Read ×2 → Grep → Read → Grep → Read ×2 → Grep ×5 → Read → Edit → Grep → Read ×2 → Edit → Grep ×2 → Read ×2
- Guided, `check_failed`, $0.268, 1,084,153 input tokens: **context** → **search** ×3 → Read (1 failed) → **body** ×4 → **search** → **body** → **search** → **read** (1 failed) → Read → **search** → **body** ×2 → Grep ×2 → Read → Grep ×2 → Glob → Grep → Read → Grep → Read ×3 → Grep ×3 (1 failed) → Read → Edit

Repetition 2: first in which only Guided passed.

- Baseline, `agent_failed`, $0.378, 1,870,888 input tokens: Glob → Read ×3 → Grep ×2 (1 failed) → Read → Grep ×3 → Read ×2 → Grep → Read → Grep → Read → Grep → Read → Grep → Read → Grep ×2 → Read ×2 → Grep → Read ×5 → Grep ×3 → Read → Grep ×2 → Edit → Grep ×3 → Read
- Guided, `pass`, $0.227, 991,047 input tokens: **status** → Glob → **context** → **search** ×2 → Read ×2 → Grep ×2 (1 failed) → Read ×2 → Grep ×3 → Read ×2 → Grep → Read ×2 → Grep → Read ×2 (1 repeated) → Edit ×2 → Read ×2 → Grep ×2

### `helix-short-hex`, Haiku 4.5

[2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8)

Repetition 9: median cost ratio.

- Baseline, `check_failed`, $0.138, 221,457 input tokens: Glob → Read ×2 → Edit ×2 → Read ×2
- Guided, `check_failed`, $0.132, 310,703 input tokens: **context** → **search** → Read ×2 → Edit ×4 → Read ×3

Repetition 1: first in which only Baseline passed.

- Baseline, `pass`, $0.241, 646,770 input tokens: Glob → Grep ×2 (1 failed) → Read ×2 → Edit ×2 → Read ×3 → Edit → Read ×3 → Edit → Read ×3
- Guided, `check_failed`, $0.077, 225,545 input tokens: **context** → **search** → Read ×4 → Grep → Edit ×2 → Read ×3

Repetition 5: first in which only Guided passed.

- Baseline, `check_failed`, $0.158, 450,470 input tokens: Glob → Read ×3 → Grep ×2 → Read ×2 → Edit ×4 → Grep → Read ×3
- Guided, `pass`, $0.247, 933,507 input tokens: **context** → **search** → Read ×6 → Edit ×3 (1 failed) → Read → Edit → Read ×3 (1 failed) → Edit → Read ×2 → Grep → Read ×3 (1 failed) → Grep ×2 → Read ×6 (2 failed)

### `helix-short-hex`, Sonnet 5.6

[2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8)

Repetition 15: median cost ratio.

- Baseline, `pass`, $0.095, 49,890 input tokens: Grep → Read ×5 → Edit ×3
- Guided, `pass`, $0.119, 89,755 input tokens: **context** → **read** (1 failed) → Read ×4 → **search** → **read** ×2 → **search** ×2 → Edit ×3

### `helix-home-path-callers`, Sonnet 5.6

[2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8)

Repetition 13: median cost ratio.

- Baseline, `pass`, $0.060, 33,239 input tokens: Grep ×2 → Read ×2 → Grep → Read
- Guided, `pass`, $0.039, 34,983 input tokens: **context** → **callers** → **search**

### `helix-home-path-callers`, Haiku 4.5

[2026-12-27-helix-rc9](results/2026-12-27-helix-rc9)

Repetition 0: median cost ratio.

- Baseline, `pass`, $0.089, 297,427 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×6 → Grep ×2 → Glob → Read
- Guided, `pass`, $0.041, 82,305 input tokens: **context** → **search** ×2 → **read** → **callers**

Repetition 14: first in which only Baseline passed.

- Baseline, `pass`, $0.087, 279,140 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×7 → Grep ×2
- Guided, `wrong_answer`, $0.028, 49,079 input tokens: **context** → **callers** → ToolSearch

Repetition 12: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.050, 96,714 input tokens: Glob → Grep ×3 (2 failed) → Read → Grep → Read → Grep
- Guided, `pass`, $0.036, 81,303 input tokens: **context** → **callers** → ToolSearch → **read** ×3

Repetition 17: median cost ratio.

- Baseline, `pass`, $0.091, 286,684 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×7 (1 failed) → Grep ×2
- Previous release, `pass`, $0.048, 89,579 input tokens: **context** → **search** → **read** ×2 (1 failed) → **callers**

Repetition 2: first in which only Baseline passed.

- Baseline, `pass`, $0.057, 96,228 input tokens: Glob → Grep (1 failed) → Read → Grep → Read ×6
- Previous release, `wrong_answer`, $0.024, 34,465 input tokens: **context** → **callers**

Repetition 12: first in which only Previous release passed.

- Baseline, `wrong_answer`, $0.050, 96,714 input tokens: Glob → Grep ×3 (2 failed) → Read → Grep → Read → Grep
- Previous release, `pass`, $0.032, 64,047 input tokens: **context** → **callers** → **read** ×2 (1 failed)

Repetition 18: median cost ratio.

- Previous release, `pass`, $0.044, 100,098 input tokens: **context** → **search** → ToolSearch → **read** → **callers** → **read**
- Guided, `pass`, $0.043, 102,358 input tokens: **context** → **search** → ToolSearch → **read** → **callers** → **read**

Repetition 14: first in which only Previous release passed.

- Previous release, `pass`, $0.066, 170,877 input tokens: **context** → **search** → ToolSearch → **read** → **callers** → **read** ×8
- Guided, `wrong_answer`, $0.028, 49,079 input tokens: **context** → **callers** → ToolSearch

Repetition 2: first in which only Guided passed.

- Previous release, `wrong_answer`, $0.024, 34,465 input tokens: **context** → **callers**
- Guided, `pass`, $0.037, 66,438 input tokens: **context** → **search** → **read** → **callers**

### `source-reader-callers`, Haiku 4.5

[2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9)

Repetition 17: median cost ratio.

- Baseline, `pass`, $0.127, 367,463 input tokens: Glob → Grep ×3 (1 failed) → Read → Grep → Read ×14 → Grep → Read ×3 → Grep → Read ×3 (1 failed) → Grep ×2
- Guided, `pass`, $0.037, 82,726 input tokens: **context** → **callers** → ToolSearch → **read** ×4

Repetition 7: first in which only Baseline passed.

- Baseline, `pass`, $0.169, 622,732 input tokens: Glob → Grep ×3 (1 failed) → Read ×3 → Grep → Read ×14 → Grep → Read
- Guided, `wrong_answer`, $0.141, 422,896 input tokens: **context** → **search** ×2 → Grep ×2 → Read → Grep → Read ×17 → Grep ×6 → Read ×7

Repetition 3: first in which only Guided passed.

- Baseline, `agent_failed`, $0.203, 925,530 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×2 → Grep → Read ×14 → Grep → Read → Grep ×5 → Read
- Guided, `pass`, $0.031, 63,255 input tokens: **context** → **callers** → **read** (1 failed) → Read

Repetition 9: median cost ratio.

- Baseline, `agent_failed`, $0.198, 881,942 input tokens: Glob → Grep ×2 (1 failed) → Read ×3 → Grep → Read ×16 → Grep ×2 → Read → Glob → Read ×3
- Previous release, `malformed_answer`, $0.063, 223,228 input tokens: **context** → **search** → **read** ×2 (1 failed) → **callers** → **read** ×8

Repetition 3: first in which only Previous release passed.

- Baseline, `agent_failed`, $0.203, 925,530 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read ×2 → Grep → Read ×14 → Grep → Read → Grep ×5 → Read
- Previous release, `pass`, $0.040, 81,784 input tokens: **context** → **callers** → **read** ×12 (4 failed)

Repetition 0: median cost ratio.

- Previous release, `pass`, $0.056, 93,224 input tokens: **context** → ToolSearch → **read** → **callers** → **read** ×8
- Guided, `pass`, $0.056, 144,907 input tokens: **context** → **search** ×3 → ToolSearch → **read** → **callers** → **read** ×9

Repetition 7: first in which only Previous release passed.

- Previous release, `pass`, $0.027, 36,296 input tokens: **context** → **read** → **callers**
- Guided, `wrong_answer`, $0.141, 422,896 input tokens: **context** → **search** ×2 → Grep ×2 → Read → Grep → Read ×17 → Grep ×6 → Read ×7

Repetition 9: first in which only Guided passed.

- Previous release, `malformed_answer`, $0.063, 223,228 input tokens: **context** → **search** → **read** ×2 (1 failed) → **callers** → **read** ×8
- Guided, `pass`, $0.082, 205,921 input tokens: **context** → **search** ×3 → ToolSearch → **read** → ToolSearch → **callers** → **read** ×9 → Grep

### `helix-field-impact`, Haiku 4.5

[2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9)

Repetition 6: median cost ratio.

- Baseline, `pass`, $0.234, 912,654 input tokens: Glob → Grep (1 failed) → Read (1 failed) → Grep → Read ×2 → Grep ×2 → Read ×10 → Grep → Read ×2 → Grep ×5 → Read → Grep → Read → Grep → Read ×5 → Grep
- Guided, `pass`, $0.244, 811,676 input tokens: **context** → **search** → **read** → **search** → **read** → Grep ×3 → Read ×12 → Grep ×2

Repetition 2: first in which only Baseline passed.

- Baseline, `pass`, $0.194, 808,587 input tokens: Glob → Grep ×2 (1 failed) → Read → Grep → Read → Grep → Read ×15 → Grep ×2 → Read → Grep → Glob
- Guided, `agent_failed`, $0.317, 1,430,834 input tokens: **context** → **search** → ToolSearch → **read** → **search** → **read** → Grep → **search** → Grep ×2 → **read** ×8 → Grep → **read** ×4 → Grep → **read** ×11 (1 failed) → Grep ×5 (1 failed)

Repetition 5: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.147, 329,037 input tokens: Glob → Grep → Read → Grep → Read → Grep ×3 → Read → Grep ×4
- Guided, `pass`, $0.250, 1,153,681 input tokens: **context** → **search** ×4 → ToolSearch → **read** → **search** → Grep ×2 (1 failed) → **read** → Grep ×2 → **read** ×15 → Grep ×2 → **read** → Grep ×2 → **read** ×2 → Grep

### `ripgrep-loop-error-impact`, Haiku 4.5

[2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9)

Repetition 14: median cost ratio.

- Baseline, `pass`, $0.135, 518,536 input tokens: Glob → Read → Grep ×2 → Read ×5 → Grep ×4 → Read ×2 → Grep → Read ×3 → Grep → Read ×2
- Guided, `pass`, $0.140, 417,069 input tokens: **status** → **context** → **search** ×2 → ToolSearch → **read** → **search** → Grep → **read** ×9 → Grep ×3 (1 failed) → **search** ×2 → Grep ×3

Repetition 1: first in which only Baseline passed.

- Baseline, `pass`, $0.133, 398,858 input tokens: Read (1 failed) → Glob → Read (1 failed) → Glob → Read → Grep → Read ×7 → Grep → Read → Glob → Grep ×3
- Guided, `wrong_answer`, $0.169, 770,098 input tokens: **context** → **search** → ToolSearch → **read** → Grep → **read** ×6 → Grep ×3 (1 failed) → **read** ×6 → Grep ×5 → Glob ×4 → Grep

Repetition 11: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.208, 870,718 input tokens: Read (1 failed) → Glob ×2 → Read → Grep → Read ×6 → Grep ×4 → Glob ×8 (1 failed, 1 repeated) → Read ×9 (2 failed, 3 repeated) → Grep
- Guided, `pass`, $0.172, 573,826 input tokens: **context** → **search** ×2 → Read → Grep → Read ×5 → Grep ×3 → Read → Grep ×2 → **search** → **callers** → Read → Grep → Read → Grep → Read → Grep

### `build-lock-package-fields`, Haiku 4.5

[2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9)

Repetition 12: median cost ratio.

- Baseline, `check_failed`, $0.046, 61,399 input tokens: Glob → Read ×3 (1 failed) → Edit
- TokenSave, `check_failed`, $0.048, 54,823 input tokens: Glob → Read ×2 (1 failed) → Edit

Repetition 4: first in which only Baseline passed.

- Baseline, `pass`, $0.048, 47,536 input tokens: Read ×2 → Edit
- TokenSave, `check_failed`, $0.028, 38,338 input tokens: Read → Edit

Repetition 1: first in which only TokenSave passed.

- Baseline, `check_failed`, $0.049, 34,033 input tokens: Read → Edit
- TokenSave, `pass`, $0.080, 45,764 input tokens: Read → Edit

Repetition 7: median cost ratio.

- Baseline, `check_failed`, $0.038, 32,561 input tokens: Read → Edit
- Guided, `grader_compile_failed`, $0.036, 56,870 input tokens: **context** → Read → Edit

Repetition 4: first in which only Baseline passed.

- Baseline, `pass`, $0.048, 47,536 input tokens: Read ×2 → Edit
- Guided, `check_failed`, $0.065, 57,273 input tokens: **context** → Read → Edit

Repetition 0: first in which only Guided passed.

- Baseline, `check_failed`, $0.044, 49,701 input tokens: Read (1 failed) → Glob → Read → Edit
- Guided, `pass`, $0.067, 57,322 input tokens: **context** → Read → Edit

### `worktree-config`, Haiku 4.5

[2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9)

Repetition 10: median cost ratio.

- Baseline, `pass`, $0.158, 414,533 input tokens: Read (1 failed) → Glob → Read ×2 → Grep → Read ×2 → Grep → Edit → Read
- Guided, `pass`, $0.100, 246,446 input tokens: **context** → Glob → Read → Grep ×2 (1 failed) → Read → Grep → Read → Edit

### `worktree-config`, Sonnet 5.6

[2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9)

Repetition 6: median cost ratio.

- Baseline, `pass`, $0.175, 198,823 input tokens: Grep ×2 → Read ×3 → Grep → Read → Grep → Edit ×3
- Guided, `pass`, $0.151, 179,728 input tokens: **context** → **search** ×2 → **read** ×3 → **search** ×2 → **read** → Read → Edit ×3

Repetition 15: first in which only Guided passed.

- Baseline, `check_failed`, $0.202, 234,031 input tokens: Grep ×3 → Read ×4 → Grep → Edit → Grep → Edit → Read → Edit
- Guided, `pass`, $0.113, 120,481 input tokens: **context** → **search** → Read ×2 → **context** → **search** → Edit ×3

### `gh-clone-address-callers`, Haiku 4.5

[2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9)

Repetition 12: median cost ratio.

- Baseline, `wrong_answer`, $0.118, 433,117 input tokens: Glob → Grep → Read → Grep → Read ×9 → Grep → Read ×8
- Guided, `wrong_answer`, $0.036, 81,118 input tokens: **context** → **search** → **read** → **callers** → **read** → Grep

Repetition 0: first in which only Baseline passed.

- Baseline, `pass`, $0.145, 591,588 input tokens: Glob → Grep → Read → Grep ×2 → Read → Grep → Read ×11 → Grep → Read ×3 → Grep → Read → Grep ×2
- Guided, `wrong_answer`, $0.026, 61,414 input tokens: **context** → **search** → **read** → **callers**

Repetition 14: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.105, 245,793 input tokens: Glob → Grep → Read → Grep → Read ×12 → Grep ×3 → Read ×3
- Guided, `pass`, $0.035, 78,451 input tokens: **context** → **search** → ToolSearch → **read** → **callers**

### `gh-clone-address-callers`, Haiku 4.5

[2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d)

Repetition 17: median cost ratio.

- Baseline, `wrong_answer`, $0.157, 668,015 input tokens: Glob → Grep → Read → Glob → Grep → Read → Grep → Read ×7 → Grep → Read ×10 → Grep → Read ×6
- Guided, `pass`, $0.049, 91,698 input tokens: **context** → **search** → ToolSearch → **read** → **search** → **callers** → **read** → **callers**

Repetition 4: first in which only Baseline passed.

- Baseline, `pass`, $0.133, 194,932 input tokens: Glob → Grep ×2 → Read → Grep ×8 → Read ×8
- Guided, `wrong_answer`, $0.076, 272,313 input tokens: **context** → **search** ×6 → **read** (1 failed) → ToolSearch → **read** → **callers** → **read** ×2 → Glob → Grep ×2

Repetition 0: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.154, 665,738 input tokens: Glob → Grep → Read → Grep ×2 → Read → Grep → Read ×23
- Guided, `pass`, $0.039, 92,267 input tokens: **context** → **search** → **read** → **search** → **read** → **callers**

Repetition 7: median cost ratio.

- Baseline, `pass`, $0.117, 219,035 input tokens: Glob → Grep → Read ×2 → Grep → Read ×22 → Grep ×3
- Previous release, `pass`, $0.041, 91,697 input tokens: **context** → **search** → **read** → **search** → **read** → **callers**

Repetition 1: first in which only Baseline passed.

- Baseline, `pass`, $0.144, 155,772 input tokens: Glob → Grep ×2 → Read ×2 → Grep → Read ×12 → Grep ×6
- Previous release, `wrong_answer`, $0.042, 111,255 input tokens: **context** → **search** → **read** → **callers** → **read** → Grep ×2

Repetition 3: first in which only Previous release passed.

- Baseline, `wrong_answer`, $0.038, 105,325 input tokens: Glob → Grep → Read → Grep → Read → Glob → Grep ×2
- Previous release, `pass`, $0.040, 101,496 input tokens: **context** → **search** ×2 → Grep ×2 → Read → **callers**

Repetition 10: median cost ratio.

- Previous release, `wrong_answer`, $0.046, 140,763 input tokens: **context** → **search** → **read** → **callers** → **read** → Grep ×2 → **read** ×2
- Guided, `wrong_answer`, $0.044, 126,334 input tokens: **context** → **search** → **read** → **callers** → **read** ×4

Repetition 3: first in which only Previous release passed.

- Previous release, `pass`, $0.040, 101,496 input tokens: **context** → **search** ×2 → Grep ×2 → Read → **callers**
- Guided, `wrong_answer`, $0.034, 88,582 input tokens: **context** → **search** ×2 → **read** → **callers** → **read**

Repetition 0: first in which only Guided passed.

- Previous release, `wrong_answer`, $0.048, 143,736 input tokens: **context** → **search** ×4 → Read → **callers** → Read → Grep
- Guided, `pass`, $0.039, 92,267 input tokens: **context** → **search** → **read** → **search** → **read** → **callers**

### `helix-terminal-config`, Haiku 4.5

[2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9)

Repetition 6: median cost ratio.

- Baseline, `pass`, $0.301, 1,479,091 input tokens: Glob ×2 → Grep ×4 (2 failed) → Read ×4 → Grep → Read ×3 → Edit ×9 → Read ×5 → Grep ×2 → Edit → Grep ×2 → Read ×3 → Grep ×2 → Read ×2 (1 failed) → Edit → Grep → Read ×3 (1 failed) → Grep ×2
- Guided, `pass`, $0.297, 1,464,987 input tokens: **context** → **search** ×2 → Read (1 failed) → Glob → Read → Grep → Read → Grep → Read ×2 → Glob → Read ×2 → Grep ×2 → Read → Grep → Read ×2 → Grep → Edit ×9 → Grep ×2 → Read ×8 (1 failed) → Glob → Grep → Read ×3

Repetition 1: first in which only Baseline passed.

- Baseline, `pass`, $0.380, 1,612,937 input tokens: Glob → Read ×5 → Grep ×2 (1 failed) → Read ×4 → Edit ×11 → Grep → Read ×8 → Glob → Read → Grep ×2 → Read ×3
- Guided, `check_failed`, $0.258, 1,167,566 input tokens: **context** → **search** ×2 → Glob → Grep ×2 (1 failed) → Read ×4 → Grep → Read ×3 → Grep → Read → Edit ×11 → Grep → Read ×8 → Grep ×2 → Read

Repetition 0: first in which only Guided passed.

- Baseline, `grader_compile_failed`, $0.328, 1,410,557 input tokens: Glob ×2 → Read ×4 → Grep → Read → Grep → Read ×2 → Edit ×7 → Read → Edit → Grep ×2 → Read ×5 → Grep ×4 → Read → Grep → Read → Grep → Read ×2 → Grep → Read ×3
- Guided, `pass`, $0.358, 1,899,119 input tokens: **context** → **search** ×3 → Read (1 failed) → Glob → Grep ×3 → Read ×2 → Grep → Glob → Read ×3 → Grep → Read → Grep ×2 → Read → Edit ×9 → Grep ×2 → Read ×6 → Grep ×2 → Read → Edit → Grep ×4 (1 failed) → Read ×7 (2 failed)

### `ripgrep-loop-error-impact`, Haiku 4.5

[2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9)

Repetition 4: median cost ratio.

- Baseline, `pass`, $0.107, 231,126 input tokens: Glob → Read → Grep → Read ×8
- Guided, `pass`, $0.128, 307,368 input tokens: **context** → **search** ×2 → Read → Grep → Read ×4 → Grep ×3

Repetition 0: first in which only Baseline passed.

- Baseline, `pass`, $0.125, 391,373 input tokens: Glob → Read (1 failed) → Glob → Grep ×2 (1 failed) → Read ×2 → Grep → Read ×8 → Glob → Grep → Read ×2
- Guided, `wrong_answer`, $0.130, 471,939 input tokens: **context** → **search** ×2 → ToolSearch → **read** → Grep ×2 → **read** ×6 → Grep ×3 → **read** ×2 → Grep ×2 → **read** ×2 → Grep

Repetition 5: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.160, 599,308 input tokens: Glob → Read (1 failed) → Glob → Read → Grep ×2 (1 failed) → Read ×7 → Grep ×5 → Glob ×2 → Read (1 failed) → Glob → Grep → Read ×2
- Guided, `pass`, $0.194, 857,687 input tokens: **context** → **search** ×2 → Read → **search** → Read ×6 → Grep ×3 → Read ×4 → Grep ×2 → **search** → Read ×2 → Grep → Read ×4 → Glob → Read → Grep ×2 → Read (1 repeated)

### `ripgrep-loop-error-impact`, Haiku 4.5

[2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9)

Repetition 17: median cost ratio.

- Guided, `pass`, $0.158, 532,619 input tokens: **status** → **search** ×2 → Read → Grep → Read ×2 → Grep → Read ×3 → Grep ×5 (1 failed) → Read → **search** ×2 → Grep
- Candidate rules, `wrong_answer`, $0.141, 579,234 input tokens: **context** → **search** ×2 → ToolSearch → **read** → Grep ×2 → **read** ×7 → Grep → **read** → Grep → Glob ×6 → Read ×2

Repetition 5: first in which only Guided passed.

- Guided, `pass`, $0.196, 875,185 input tokens: **context** → **search** ×4 → ToolSearch → **read** → Grep ×2 → **read** ×6 → Grep ×2 → **read** ×2 → Grep ×2 → **read** → **search** ×5 → Grep ×4 → **read** ×2
- Candidate rules, `wrong_answer`, $0.150, 433,191 input tokens: **context** → **search** ×2 → Read → Grep → Read ×9 → Grep ×2 → Read → Grep ×2 → Read ×2 → Grep ×3

Repetition 3: first in which only Candidate rules passed.

- Guided, `wrong_answer`, $0.223, 1,033,133 input tokens: **context** → **search** ×2 → Read → Grep → Read ×8 → Grep ×8 → Glob → Read ×4 → Glob ×3 → Read → Glob → Read → Glob ×2 → Read → Glob
- Candidate rules, `pass`, $0.116, 425,937 input tokens: **context** → **search** ×3 → ToolSearch → **read** → Grep → **read** ×5 → Grep → **read** ×7

### `excalidraw-json-copy-callers`, Haiku 4.5

[2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9)

Repetition 11: median cost ratio.

- Baseline, `wrong_answer`, $0.109, 239,533 input tokens: Glob ×2 → Grep → Read → Grep ×3 (1 failed) → Read ×9
- Guided, `pass`, $0.034, 64,830 input tokens: **context** → **search** → **read** → **callers**

Repetition 0: first in which only Guided passed.

- Baseline, `wrong_answer`, $0.131, 462,664 input tokens: Glob → Grep → Read → Grep → Read ×10 → Glob
- Guided, `pass`, $0.037, 79,803 input tokens: **context** → **search** ×2 → **read** → **callers**

### `excalidraw-json-copy-callers`, Sonnet 5.6

[2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9)

Repetition 5: median cost ratio.

- Baseline, `pass`, $0.042, 38,863 input tokens: Grep ×3 → Read ×3 → Grep ×2
- Guided, `pass`, $0.058, 39,485 input tokens: **context** → **search** → **callers** → **search**

### `gh-clone-address-callers`, Sonnet 5.6

[2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9)

Repetition 18: median cost ratio.

- Baseline, `pass`, $0.051, 34,317 input tokens: Grep ×3
- Guided, `pass`, $0.060, 69,591 input tokens: **context** → **callers** → **search** → Grep ×3

### `helix-home-path-callers`, Sonnet 5.6

[2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9)

Repetition 14: median cost ratio.

- Baseline, `pass`, $0.079, 46,234 input tokens: Grep ×2 → Read → Grep ×2 → Read
- Guided, `pass`, $0.045, 36,047 input tokens: **context** → **callers** → **search**
