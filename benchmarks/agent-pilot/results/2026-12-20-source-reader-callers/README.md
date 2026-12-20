# Live code search pilot, 2026-12-20

Live runs of the `source-reader-callers` task (Refs #3, #32) with Claude Haiku
4.5. The agent must find a function from its behavior in pinned
`tokensave-core` source, then name all eight production callers.

**The five-pair run shows no measurable difference between the arms.** Each arm
passed 3 of 5 at a similar cost. The agent called TokenSave in 1 of its 5
TokenSave trials, so this run mostly measures an agent that has the tools and
does not use them.

## Five pairs

| | Baseline | TokenSave |
|---|---:|---:|
| Passed | 3 of 5 | 3 of 5 |
| Trials that called TokenSave | n/a | 1 of 5 |
| Estimated cost, all trials | $0.798 | $0.815 |
| Cost per success | $0.266 | $0.272 |
| Mean wall time, all trials | 59.0 s | 58.8 s |

| Pair | Arm | Outcome | Correct | Wall time | Estimated cost | Total input tokens | Retrieval calls | TokenSave calls | Tool-result bytes |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| 2 | Baseline | `pass` | 8 of 8 | 66.8 s | $0.190 | 662,731 | 43 | 0 | 98,197 |
| 2 | TokenSave | `agent_failed` | n/a | 65.6 s | $0.229 | 866,923 | 37 | 0 | 124,581 |
| 0 | Baseline | `pass` | 8 of 8 | 60.9 s | $0.191 | 813,437 | 34 | 0 | 95,690 |
| 0 | TokenSave | `pass` | 8 of 8 | 54.9 s | $0.160 | 487,977 | 33 | 0 | 93,802 |
| 1 | TokenSave | `pass` | 8 of 8 | 31.1 s | $0.080 | 235,493 | 17 | 1 | 45,194 |
| 1 | Baseline | `wrong_answer` | 0 of 8 | 58.6 s | $0.152 | 591,790 | 27 | 0 | 75,376 |
| 4 | Baseline | `wrong_answer` | 6 of 8 | 54.6 s | $0.134 | 433,026 | 28 | 0 | 74,144 |
| 4 | TokenSave | `wrong_answer` | 7 of 8 | 86.1 s | $0.169 | 470,829 | 32 | 0 | 68,716 |
| 3 | TokenSave | `pass` | 8 of 8 | 56.3 s | $0.178 | 762,694 | 25 | 0 | 85,186 |
| 3 | Baseline | `pass` | 8 of 8 | 54.0 s | $0.131 | 303,796 | 22 | 0 | 87,055 |

Rows follow run order. Wall time excludes 2.6 to 3.7 s of index preparation.

- **Failed trial:** the pair 2 TokenSave trial ended without an answer at $0.229,
  above its 22-cent limit.
- **Possible grading error:** the pair 1 baseline answer had no correct entry and
  exactly eight unexpected ones. A different path format could explain that.
  Records omit answers, so it cannot be checked. The grader has since been
  changed to report format problems as `malformed_answer`. This result is
  published as it was graded.
- **Earlier grader:** these runs predate two grading and permission fixes in #34.
  The grader could fall back to an earlier draft if the final array was not a
  list of strings, so a `pass` could in principle come from a draft. The
  TokenSave arm also had edit tools available, but no trial called one. No trial
  had an unmatched tool result, so the byte totals are complete.
- **Response sizes:** pair 2 is flagged for fewer retrieval calls with more input
  tokens. Its TokenSave arm made six fewer calls and received 26,384 more bytes.

## Earlier attempts

These runs set the limits. They are not part of the five pairs.

| Run | Arm | Outcome | Wall time | Estimated cost | TokenSave calls |
|---|---|---|---:|---:|---:|
| 12 turns, 15 cents | Baseline | `agent_failed` | 33.6 s | $0.101 | 0 |
| 12 turns, 15 cents | TokenSave | `agent_failed` | 25.8 s | $0.100 | 0 |
| 30 turns, 22 cents | Baseline | `pass` | 61.7 s | $0.143 | 0 |
| 30 turns, 22 cents | TokenSave | `pass` | 39.0 s | $0.075 | 4 |

The 12-turn run was planned for three pairs. It was stopped by hand during its
third trial after both completed trials ran out of turns. The interrupted trial
left no record.

Across all runs, the two completed trials that called TokenSave were the two
cheapest and both passed. The agent chose when to use TokenSave, so these two
trials do not show that it caused the lower cost.

## Deviations from the documented runner

These runs used a Claude Code claude.ai login instead of `ANTHROPIC_API_KEY`.

- **The Claude Code process used the operator's real `HOME`.** This departs from
  isolation rule 1 in `AGENTS.md`. TokenSave indexing and the MCP server kept
  isolated homes.
- `--bare` was removed because it ignores claude.ai logins. Empty setting
  sources, strict MCP configuration, and disabled memory and instruction files
  remained. Each preflight reported no loaded instruction files. Claude Code's
  built-in plugins may have been active in both arms.

Do not pool these trials with runs of the unmodified runner.

## Environment

- TokenSave under test: `tokensave 8.0.0-rc.6`, binary SHA-256
  `de68c6237ddb41bbe52045ab50e65992c522c49579e3dafd66f8c2242e38db7b`
- Claude Code 2.1.353, `claude-haiku-4-5-20251001`, Rust 1.100.1, seed 948
- Runner: dev profile, `lite` features, from the #34 branch

| Records | Runner revision | Patch |
|---|---|---|
| [`attempt-12-turns.jsonl`](attempt-12-turns.jsonl) | `4987341` | [`runner-4987341.patch`](runner-4987341.patch) |
| [`calibration-30-turns.jsonl`](calibration-30-turns.jsonl), [report](calibration-30-turns-report.json) | `4987341` | [`runner-4987341.patch`](runner-4987341.patch) |
| [`five-pairs.jsonl`](five-pairs.jsonl), [report](five-pairs-report.json) | `5b62ca7` | [`runner-5b62ca7.patch`](runner-5b62ca7.patch) |

```sh
tokensave-bench agent run --task source-reader-callers --repetitions 5 \
  --total-budget-cents 242 --out five-pairs.jsonl
tokensave-bench agent report --input five-pairs.jsonl > five-pairs-report.json
```

The records hold no prompts, answers or tool arguments.
