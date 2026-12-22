# Two-file bug pilot, 2026-12-20

Five live repetitions of `undecided-calls` (Refs #3) with Claude Haiku 4.5 and
three arms. The guided arm is the TokenSave arm plus the rules text that
`tokensave install` writes for Claude Code.

**The guided arm fixed the bug in 4 of 5 trials, against 2 of 5 for each other
arm. It called TokenSave in only 1 of 5, so the result does not show a benefit
from the TokenSave tools.** The difference in passes is also within chance
(guided against baseline: two-sided Fisher's exact test, p = 0.52).

## Summary

| | Baseline | TokenSave | Guided |
|---|---:|---:|---:|
| Passed | 2 of 5 | 2 of 5 | 4 of 5 |
| Trials that called TokenSave | n/a | 0 of 5 | 1 of 5 |
| Estimated cost, all trials | $1.362 | $1.707 | $1.293 |
| Cost per success | $0.681 | $0.853 | $0.323 |
| Trial cost range | $0.132 to $0.435 | $0.184 to $0.455 | $0.223 to $0.326 |
| Mean wall time | 99.5 s | 130.9 s | 88.4 s |
| Mean total input tokens | 1,108,318 | 1,518,231 | 1,074,509 |

## Trials

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|---:|
| 2 | Baseline | `check_failed` | 160.0 s | $0.395 | 1,457,847 | 28 | 24 | 0 |
| 2 | TokenSave | `agent_failed` | 179.8 s | $0.455 | 2,041,580 | 43 | 43 | 0 |
| 2 | Guided | `pass` | 62.8 s | $0.233 | 942,782 | 22 | 18 | 0 |
| 0 | TokenSave | `check_failed` | 110.3 s | $0.254 | 1,000,731 | 28 | 26 | 0 |
| 0 | Guided | `pass` | 74.1 s | $0.227 | 914,199 | 25 | 22 | 0 |
| 0 | Baseline | `check_failed` | 52.2 s | $0.141 | 486,993 | 18 | 15 | 0 |
| 1 | Guided | `pass` | 83.1 s | $0.223 | 985,601 | 33 | 26 | 4 |
| 1 | Baseline | `check_failed` | 46.7 s | $0.132 | 443,138 | 18 | 16 | 0 |
| 1 | TokenSave | `agent_failed` | 171.4 s | $0.428 | 1,965,277 | 41 | 39 | 0 |
| 4 | Baseline | `pass` | 65.9 s | $0.260 | 1,127,157 | 25 | 22 | 0 |
| 4 | TokenSave | `pass` | 70.5 s | $0.184 | 773,078 | 25 | 22 | 0 |
| 4 | Guided | `pass` | 82.1 s | $0.285 | 1,376,511 | 30 | 27 | 0 |
| 3 | TokenSave | `pass` | 122.4 s | $0.386 | 1,810,489 | 35 | 32 | 0 |
| 3 | Guided | `check_failed` | 139.5 s | $0.326 | 1,153,453 | 30 | 28 | 0 |
| 3 | Baseline | `pass` | 172.7 s | $0.435 | 2,026,454 | 41 | 38 | 0 |

Rows follow run order. Wall time excludes index preparation.

- **Failures:** five patches compiled but failed the tests. The patches were not
  kept, so the records do not show which part was missing. Both `agent_failed`
  trials ended near the limits of 40 turns and 45 cents.
- **Guided passes:** three of the four made no successful TokenSave call. A real
  difference would have to come mostly from the rules text itself.

## Why the guided agent skipped TokenSave

This analysis was done after the runs. It covers all 20 guided trials recorded
so far: five in [`2026-12-20-guided-rules`](../2026-12-20-guided-rules), eight in
[`2026-12-20-bug-tasks`](../2026-12-20-bug-tasks), and seven here.

| First tool call | Trials | Trials with a successful TokenSave call | TokenSave calls |
|---|---:|---:|---:|
| TokenSave, or `ToolSearch` to load it | 12 | 11 | 128 |
| `Glob` or `Read` | 8 | 3 | 9 |

- **Agents rarely switch.** One that starts with native tools mostly keeps using
  them. In this task, four of five guided trials started without a successful
  TokenSave call and never made one.
- **The short tool name fails.** The rules name `tokensave_search`, but Claude
  Code exposes `mcp__tokensave__tokensave_search`. In 2 of 20 trials the agent
  first called the short name and got an error. One recovered through
  `ToolSearch`. The other, repetition 2 here, did not try TokenSave again.

The table shows an association, not a cause. Different tasks may lead to both a
native start and less TokenSave use.

## Calibration

Two repetitions, run first to check the difficulty. They are not part of the
summary above.

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|---:|
| 0 | Baseline | `pass` | 66.2 s | $0.309 | 1,374,538 | 28 | 25 | 0 |
| 0 | TokenSave | `pass` | 64.3 s | $0.291 | 1,077,285 | 19 | 16 | 0 |
| 0 | Guided | `pass` | 85.7 s | $0.292 | 989,571 | 28 | 6 | 19 |
| 1 | TokenSave | `check_failed` | 76.7 s | $0.219 | 973,242 | 35 | 32 | 0 |
| 1 | Guided | `check_failed` | 49.3 s | $0.150 | 582,041 | 19 | 13 | 4 |
| 1 | Baseline | `check_failed` | 77.2 s | $0.253 | 862,674 | 19 | 16 | 0 |

## Scope

- One model, one repository and five trials per arm of one task. Do not pool
  these results with the other tasks.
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
- Runner: `19a2d92` (#42) plus [`runner.patch`](runner.patch), dev profile,
  `lite` features
- Limits: 40 turns and $0.45 per call. The runner counted $4.45 of $7.20 for the
  five repetitions and $1.56 of $3.15 for calibration, rounding each call up to a
  cent.

```sh
tokensave-bench agent run --task undecided-calls --guided --repetitions 2 \
  --total-budget-cents 315 --out calibration.jsonl
tokensave-bench agent run --task undecided-calls --guided --repetitions 5 \
  --total-budget-cents 720 --out trials.jsonl
```

The records hold no prompts, answers or tool arguments.
