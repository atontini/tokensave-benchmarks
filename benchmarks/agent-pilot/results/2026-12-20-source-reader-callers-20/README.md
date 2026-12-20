# Caller search with TokenSave and its rules, 20 repetitions, 2026-12-20

Twenty live repetitions of `source-reader-callers` (Refs #3) with Claude Haiku 4.5.
The baseline has native tools only. The guided arm adds TokenSave and the rules
text that `tokensave install` writes for Claude Code.

**TokenSave with its rules cost about 72% less on this task.** The guided arm cost
0.28 times as much as the baseline, with a 95% interval from 0.24 to 0.33. The rule set
before the run required the whole interval to be below 1.00, without clearly fewer
passes. The guided arm passed 20 of 20 trials and the baseline 12 of 20.

## Result

| Guided divided by baseline | Ratio | 95% interval | Repetitions below 1.00 |
|---|---:|---:|---:|
| **Cost (deciding measure)** | 0.28 | 0.24 to 0.33 | 20 of 20 |
| Wall time | 0.39 | 0.33 to 0.46 | 20 of 20 |
| Total input tokens | 0.20 | 0.16 to 0.26 | 20 of 20 |

Ratios are geometric means, paired by repetition, over all trials including
failures. The intervals use a t distribution on log ratios.

The saving does not come from the failed trials. In the 12 repetitions where both
arms passed, the cost ratio is 0.30 (0.24 to 0.37). This check was added after the
run.

## Summary

| | Baseline | Guided |
|---|---:|---:|
| Passed | 12 of 20 | 20 of 20 |
| Trials that called TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $3.497 | $1.014 |
| Cost per success | $0.291 | $0.051 |
| Trial cost range | $0.129 to $0.234 | $0.031 to $0.086 |
| Mean wall time | 66.3 s | 26.1 s |
| Mean total input tokens | 596,441 | 124,834 |
| Native retrieval calls, all trials | 594 | 15 |
| TokenSave calls, all trials | n/a | 190 |

The eight baseline failures:

- **Four ended without finishing** (`agent_failed`). The call limits capped their
  cost.
- **Three were rejected for their format** (`malformed_answer`). Two of them named
  all eight functions and one named seven, so they are not clear search failures.
- **One was wrong:** seven of eight callers, plus one unexpected entry.

The difference in passes has a two-sided Fisher p of 0.003. If the two malformed
answers that named every function counted as passes, it would be 14 against 20
(p = 0.02). Passes were not the deciding measure.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7884933308)
set the deciding measure, the repetitions and the cap before the run. The run was
not stopped early or extended. All 40 trials finished.

## Trials

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|
| 19 | Baseline | `pass` | 68.6 s | $0.166 | 498,209 | 33 | 0 |
| 19 | Guided | `pass` | 31.1 s | $0.086 | 176,198 | 3 | 12 |
| 17 | Guided | `pass` | 19.2 s | $0.033 | 74,152 | 0 | 5 |
| 17 | Baseline | `malformed_answer` | 61.5 s | $0.149 | 593,396 | 24 | 0 |
| 0 | Baseline | `pass` | 76.4 s | $0.172 | 700,525 | 28 | 0 |
| 0 | Guided | `pass` | 29.0 s | $0.053 | 139,806 | 4 | 7 |
| 14 | Guided | `pass` | 18.2 s | $0.036 | 66,684 | 0 | 11 |
| 14 | Baseline | `pass` | 53.6 s | $0.129 | 342,405 | 26 | 0 |
| 6 | Baseline | `pass` | 76.4 s | $0.213 | 789,501 | 35 | 0 |
| 6 | Guided | `pass` | 16.5 s | $0.032 | 63,003 | 0 | 4 |
| 11 | Guided | `pass` | 25.6 s | $0.052 | 135,309 | 0 | 12 |
| 11 | Baseline | `pass` | 50.8 s | $0.130 | 335,226 | 27 | 0 |
| 8 | Baseline | `pass` | 67.3 s | $0.173 | 710,973 | 26 | 0 |
| 8 | Guided | `pass` | 31.9 s | $0.065 | 204,818 | 0 | 14 |
| 1 | Guided | `pass` | 45.4 s | $0.080 | 191,633 | 6 | 12 |
| 1 | Baseline | `agent_failed` | 63.5 s | $0.177 | 809,350 | 30 | 0 |
| 7 | Baseline | `pass` | 49.9 s | $0.132 | 380,201 | 25 | 0 |
| 7 | Guided | `pass` | 21.5 s | $0.043 | 82,327 | 0 | 12 |
| 15 | Guided | `pass` | 36.8 s | $0.071 | 254,596 | 0 | 14 |
| 15 | Baseline | `pass` | 70.9 s | $0.182 | 635,506 | 37 | 0 |
| 5 | Baseline | `agent_failed` | 41.7 s | $0.234 | 400,439 | 15 | 0 |
| 5 | Guided | `pass` | 33.1 s | $0.063 | 142,548 | 2 | 14 |
| 2 | Guided | `pass` | 26.3 s | $0.050 | 141,847 | 0 | 10 |
| 2 | Baseline | `pass` | 66.7 s | $0.146 | 466,440 | 36 | 0 |
| 18 | Baseline | `agent_failed` | 55.4 s | $0.223 | 766,377 | 22 | 0 |
| 18 | Guided | `pass` | 24.1 s | $0.050 | 115,056 | 0 | 11 |
| 13 | Guided | `pass` | 21.6 s | $0.041 | 100,669 | 0 | 9 |
| 13 | Baseline | `pass` | 68.5 s | $0.189 | 794,764 | 29 | 0 |
| 16 | Baseline | `agent_failed` | 91.2 s | $0.223 | 758,827 | 37 | 0 |
| 16 | Guided | `pass` | 18.5 s | $0.031 | 64,910 | 0 | 4 |
| 9 | Guided | `pass` | 33.9 s | $0.063 | 175,634 | 0 | 12 |
| 9 | Baseline | `malformed_answer` | 56.3 s | $0.139 | 421,552 | 34 | 0 |
| 10 | Baseline | `wrong_answer` | 92.7 s | $0.218 | 810,495 | 42 | 0 |
| 10 | Guided | `pass` | 25.2 s | $0.042 | 91,647 | 0 | 7 |
| 4 | Guided | `pass` | 21.9 s | $0.037 | 94,032 | 0 | 5 |
| 4 | Baseline | `pass` | 66.5 s | $0.160 | 460,081 | 27 | 0 |
| 12 | Baseline | `malformed_answer` | 75.3 s | $0.182 | 713,406 | 27 | 0 |
| 12 | Guided | `pass` | 22.7 s | $0.046 | 87,865 | 0 | 10 |
| 3 | Guided | `pass` | 19.1 s | $0.037 | 93,955 | 0 | 5 |
| 3 | Baseline | `pass` | 72.3 s | $0.161 | 541,155 | 34 | 0 |

Rows follow run order. Wall time excludes index preparation.

## Scope

- One model, one repository and one question. Finding callers is what a code graph
  is built for, so this task favours TokenSave. On the bug-fix task from the same
  plan, `undecided-calls`, no saving was shown (#48).
- The comparison covers TokenSave and its rules together. It does not separate
  them.
- The rules were appended to the system prompt. A normal installation loads them
  as a rules file and also installs hooks, which this run did not test.
- Do not pool these trials with the earlier
  [pilot](../2026-12-20-guided-rules) of the same task.

## Deviations from the documented runner

The run used a Claude Code claude.ai login instead of `ANTHROPIC_API_KEY`.

- **The Claude Code process used the operator's real `HOME`.** This departs from
  isolation rule 1 in `AGENTS.md`. TokenSave's installation, indexing and MCP
  server kept isolated homes.
- `--bare` was removed because it ignores claude.ai logins. Empty setting
  sources, strict MCP configuration, and disabled memory and instruction files
  remained. The preflight reported no loaded instruction files. Claude Code's
  built-in plugins may have been active in both arms.

## Environment

- TokenSave under test: `tokensave 8.0.0-rc.6`
- Claude Code 2.1.353, `claude-haiku-4-5-20251001`, Rust 1.100.1, seed 948
- Runner: `8429501` (#46) plus [`runner.patch`](runner.patch), dev profile,
  `lite` features
- Limits: 30 turns and $0.22 per call. The runner counted $4.77 of $9.02,
  rounding each call up to a cent.

```sh
tokensave-bench agent run --task source-reader-callers --arms baseline,tokensave_guided \
  --repetitions 20 --total-budget-cents 902 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The records hold no prompts, answers or tool arguments.
