# Guided search pilot, 2026-12-20

Five live repetitions of `source-reader-callers` (Refs #3) with Claude Haiku
4.5 and three arms. The guided arm is the TokenSave arm plus the rules text that
`tokensave install` writes for Claude Code.

**With the rules, the agent used TokenSave in 5 of 5 trials and passed all five.
Without them, it used TokenSave in 1 of 5.** The guided arm cost 61% less than
the baseline in total. These are five trials per arm of one task with one model.
The task asks for a function's callers, which suits a code graph, so the result
does not support a general savings claim.

## Summary

| | Baseline | TokenSave | Guided |
|---|---:|---:|---:|
| Passed | 4 of 5 | 3 of 5 | 5 of 5 |
| Trials that called TokenSave | n/a | 1 of 5 | 5 of 5 |
| Estimated cost, all trials | $0.863 | $0.770 | $0.340 |
| Cost per success | $0.216 | $0.257 | $0.068 |
| Trial cost range | $0.126 to $0.229 | $0.042 to $0.237 | $0.035 to $0.115 |
| Mean wall time, all trials | 59.5 s | 68.1 s | 32.0 s |
| Mean total input tokens | 601,159 | 466,610 | 196,393 |

## Trials

| Repetition | Arm | Outcome | Correct | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls | Tool-result bytes |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| 2 | Guided | `pass` | 8 of 8 | 27.9 s | $0.069 | 107,734 | 1 | 10 | 25,577 |
| 2 | Baseline | `agent_failed` | n/a | 64.2 s | $0.229 | 794,429 | 23 | 0 | 157,402 |
| 2 | TokenSave | `agent_failed` | n/a | 129.8 s | $0.237 | 691,349 | 31 | 0 | 81,574 |
| 0 | Baseline | `pass` | 8 of 8 | 68.6 s | $0.185 | 738,569 | 29 | 0 | 89,703 |
| 0 | TokenSave | `pass` | 8 of 8 | 20.7 s | $0.042 | 83,163 | 2 | 3 | 23,350 |
| 0 | Guided | `pass` | 8 of 8 | 32.9 s | $0.071 | 199,252 | 0 | 18 | 28,883 |
| 1 | TokenSave | `pass` | 8 of 8 | 61.7 s | $0.169 | 487,461 | 25 | 0 | 102,212 |
| 1 | Guided | `pass` | 8 of 8 | 24.5 s | $0.049 | 114,770 | 0 | 13 | 20,010 |
| 1 | Baseline | `pass` | 8 of 8 | 61.8 s | $0.177 | 685,564 | 32 | 0 | 92,277 |
| 4 | Guided | `pass` | 8 of 8 | 54.8 s | $0.115 | 483,739 | 3 | 21 | 31,338 |
| 4 | Baseline | `pass` | 8 of 8 | 50.2 s | $0.126 | 354,178 | 25 | 0 | 77,638 |
| 4 | TokenSave | `pass` | 8 of 8 | 57.4 s | $0.165 | 556,173 | 28 | 0 | 90,397 |
| 3 | Baseline | `pass` | 8 of 8 | 52.6 s | $0.146 | 433,053 | 28 | 0 | 90,919 |
| 3 | TokenSave | `malformed_answer` | 0 of 8 | 71.0 s | $0.156 | 514,905 | 33 | 0 | 62,863 |
| 3 | Guided | `pass` | 8 of 8 | 20.0 s | $0.035 | 76,471 | 0 | 6 | 11,037 |

Rows follow run order. Wall time excludes 2.5 to 6.5 s of index preparation.

- **Cost per repetition:** the guided arm cost less than the baseline in all five
  repetitions and less than the TokenSave arm in four. In repetition 0, the only
  one where the unguided agent called TokenSave, the TokenSave arm was cheaper
  ($0.042 against $0.071).
- **Failures:** both `agent_failed` trials ended without an answer above the
  22-cent call limit. The `malformed_answer` trial named all eight functions but
  no entry had the required format, so it counts as a failure.
- **Guided tool use:** guided trials made 6 to 21 TokenSave calls, mostly
  `tokensave_read`.

## Scope

- The rules were appended to the system prompt. A normal installation loads them
  as a rules file and also installs hooks, which this run did not test.
- In this task, the TokenSave arms have nine read-only tools. The rules also
  mention `tokensave_more`, which is not available. Earlier runs had more tools,
  so do not pool them with this one.

## Deviations from the documented runner

The run used a Claude Code claude.ai login instead of `ANTHROPIC_API_KEY`.

- **The Claude Code process used the operator's real `HOME`.** This departs from
  isolation rule 1 in `AGENTS.md`. TokenSave's installation, indexing and MCP
  server kept isolated homes.
- `--bare` was removed because it ignores claude.ai logins. Empty setting
  sources, strict MCP configuration, and disabled memory and instruction files
  remained. The preflight reported no loaded instruction files. Claude Code's
  built-in plugins may have been active in all arms.

## Environment

- Runner: `b1f5a21` (#36) plus [`runner.patch`](runner.patch), dev profile, `lite` features
- TokenSave under test: `tokensave 8.0.0-rc.6`, binary SHA-256
  `de68c6237ddb41bbe52045ab50e65992c522c49579e3dafd66f8c2242e38db7b`
- Rules: 1,514 bytes, SHA-256
  `f74f99a797727d17aa222ad1f17bf674923ea8a83295b416e39c5dbe49d1cea3`
- Claude Code 2.1.353, `claude-haiku-4-5-20251001`, Rust 1.100.1, seed 948
- Limits: 30 turns, $0.22 per call and $3.52 in total. The runner counted
  $2.04, rounding each call up to a cent.

```sh
tokensave-bench agent run --task source-reader-callers --guided --repetitions 5 \
  --total-budget-cents 352 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

[`trials.jsonl`](trials.jsonl) and [`report.json`](report.json) hold no prompts,
answers or tool arguments.
