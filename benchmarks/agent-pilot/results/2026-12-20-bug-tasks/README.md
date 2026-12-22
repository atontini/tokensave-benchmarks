# Bug-fix pilot, 2026-12-20

Live trials of the two bug tasks (Refs #3) with Claude Haiku 4.5 and three
arms. The guided arm is the TokenSave arm plus the rules text that
`tokensave install` writes for Claude Code.

**In `worktree-config`, all 15 scored trials fixed the bug. The rules raised
TokenSave use from 1 of 5 trials to 4 of 5. The guided arm cost
19% less than the baseline in total, but was cheaper in only 3 of 5 repetitions
and slower in all five.** This is too small and mixed to show a saving. Every
trial passed, so the task cannot show a difference in correctness.

## `worktree-config`, five repetitions

| | Baseline | TokenSave | Guided |
|---|---:|---:|---:|
| Passed | 5 of 5 | 5 of 5 | 5 of 5 |
| Trials that called TokenSave | n/a | 1 of 5 | 4 of 5 |
| Estimated cost, all trials | $1.052 | $0.950 | $0.853 |
| Trial cost range | $0.175 to $0.294 | $0.117 to $0.287 | $0.122 to $0.245 |
| Mean wall time | 46.0 s | 62.3 s | 56.9 s |
| Mean total input tokens | 664,171 | 681,921 | 692,414 |

Run 2 replaces the two repetitions that run 1 did not complete.

| Run / repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|
| 1 / 2 | Guided | `pass` | 53.8 s | $0.245 | 1,040,827 | 19 | 0 |
| 1 / 2 | Baseline | `pass` | 47.0 s | $0.196 | 647,050 | 13 | 0 |
| 1 / 2 | TokenSave | `pass` | 78.0 s | $0.188 | 567,266 | 14 | 0 |
| 1 / 0 | Baseline | `pass` | 55.7 s | $0.294 | 999,632 | 14 | 0 |
| 1 / 0 | TokenSave | `pass` | 71.6 s | $0.221 | 822,653 | 14 | 1 |
| 1 / 0 | Guided | `pass` | 56.0 s | $0.122 | 470,910 | 3 | 15 |
| 1 / 1 | TokenSave | `pass` | 46.1 s | $0.137 | 423,034 | 11 | 0 |
| 1 / 1 | Guided | `pass` | 70.6 s | $0.211 | 934,773 | 21 | 1 |
| 1 / 1 | Baseline | `pass` | 42.0 s | $0.175 | 499,907 | 9 | 0 |
| 2 / 0 | Baseline | `pass` | 44.0 s | $0.180 | 523,768 | 10 | 0 |
| 2 / 0 | TokenSave | `pass` | 74.1 s | $0.287 | 1,309,094 | 24 | 0 |
| 2 / 0 | Guided | `pass` | 57.3 s | $0.147 | 554,907 | 6 | 10 |
| 2 / 1 | TokenSave | `pass` | 41.5 s | $0.117 | 287,558 | 8 | 0 |
| 2 / 1 | Guided | `pass` | 46.9 s | $0.128 | 460,652 | 3 | 9 |
| 2 / 1 | Baseline | `pass` | 41.2 s | $0.206 | 650,498 | 11 | 0 |

Rows follow run order. Wall time excludes index preparation.

### Run 1 stopped early

Run 1 was planned with five repetitions. In repetition 4, TokenSave indexing
failed with a disk I/O error, probably because the temporary directory reached
its quota. Two trials of that repetition had already been recorded:

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|
| 4 | Guided | `grader_compile_failed` | 60.5 s | $0.219 | 744,959 | 12 | 3 |
| 4 | Baseline | `grader_compile_failed` | 45.8 s | $0.210 | 773,858 | 15 | 0 |

They are excluded from the summary. The patches were not kept, so it is unknown
whether the patches or the machine caused the compile failures. If the patches
were at fault, the baseline and guided arms would each have one failure.
`worktree-config-1.report.json` still counts both. The decision to exclude them
was made after seeing the outcomes but before run 2. The runner now detects this
case and records a `harness_error` (#39).

## Calibration

One repetition of each task, run first to set limits. These trials are not part
of the summary above.

| Task / repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|
| `java-enum-members` / 0 | Baseline | `check_failed` | 87.3 s | $0.209 | 458,593 | 8 | 0 |
| `java-enum-members` / 0 | TokenSave | `agent_failed` | 156.9 s | $0.309 | 632,199 | 10 | 0 |
| `java-enum-members` / 0 | Guided | `pass` | 122.7 s | $0.273 | 872,995 | 22 | 0 |
| `worktree-config` / 0 | Baseline | `pass` | 56.5 s | $0.199 | 620,824 | 15 | 0 |
| `worktree-config` / 0 | TokenSave | `pass` | 57.8 s | $0.237 | 960,562 | 20 | 0 |
| `worktree-config` / 0 | Guided | `pass` | 42.7 s | $0.095 | 306,583 | 7 | 4 |

In `java-enum-members`, the symptom suggests the file, and no arm called
TokenSave. The TokenSave trial ended above its 30-cent limit.

## Scope

- One model, one repository and five scored trials of one task. Do not pool these
  results with the search task.
- The rules were appended to the system prompt. A normal installation loads them
  as a rules file and also installs hooks, which this run did not test.
- The TokenSave arms have nine read-only tools. All arms edit with the built-in
  tools and cannot run code.

## Deviations from the documented runner

The runs used a Claude Code claude.ai login instead of `ANTHROPIC_API_KEY`.

- **The Claude Code process used the operator's real `HOME`.** This departs from
  isolation rule 1 in `AGENTS.md`. TokenSave's installation, indexing and MCP
  server kept isolated homes.
- `--bare` was removed because it ignores claude.ai logins. Empty setting
  sources, strict MCP configuration, and disabled memory and instruction files
  remained. The preflight reported no loaded instruction files. Claude Code's
  built-in plugins may have been active in all arms.

## Environment

- TokenSave under test: `tokensave 8.0.0-rc.6`
- Claude Code 2.1.353, `claude-haiku-4-5-20251001`, Rust 1.100.1, seed 948
- Runner: the #39 commit below plus [`runner.patch`](runner.patch), dev profile,
  `lite` features

| Records | Runner commit | Limit per call | Total limit | Counted |
|---|---|---:|---:|---:|
| `java-enum-members-calibration` | `a4832d2` | $0.30 | $1.20 | $0.81 |
| `worktree-config-calibration` | `21dbc6b` | $0.45 | $1.80 | $0.55 |
| `worktree-config-1` | `21dbc6b` | $0.35 | $5.60 | $2.29 |
| `worktree-config-2` | `6df23b6` | $0.35 | $3.31 | $1.10 |

Every run allowed 40 turns. The runner rounds each call up to a cent.

```sh
tokensave-bench agent run --task worktree-config --guided --repetitions 5 \
  --trial-budget-cents 35 --total-budget-cents 560 --out worktree-config-1.jsonl
tokensave-bench agent run --task worktree-config --guided --repetitions 2 \
  --trial-budget-cents 35 --total-budget-cents 331 --out worktree-config-2.jsonl
```

The records hold no prompts, answers or tool arguments.
