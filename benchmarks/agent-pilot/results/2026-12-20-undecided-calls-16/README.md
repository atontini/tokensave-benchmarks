# Bug fix with TokenSave and its rules, 16 repetitions, 2026-12-20

> **Isolation not verified** (added on 2026-12-24): agents could open files outside their checkout,
> including the held-out tests. No record shows that one did, and the records cannot rule it out.
> See [`ISOLATION.md`](../../ISOLATION.md).
>
> **Repeated in the sandbox on 2026-12-27** with
> [8.0.0-rc.8](../2026-12-27-undecided-calls-isolated-rc8): cost ratio 0.75 (0.58 to 0.97), a fragile
> saving. The two results do not contradict each other, and TokenSave and Claude Code also changed.

Sixteen live repetitions of `undecided-calls` (Refs #3) with Claude Haiku 4.5. The
baseline has native tools only. The guided arm adds TokenSave and the rules text
that `tokensave install` writes for Claude Code.

**This run does not show that TokenSave saves money on this task.** The guided arm
cost 0.88 times as much as the baseline, with a 95% interval from 0.69 to 1.13. The
rule set before the run required the whole interval to be below 1.00. Both arms
fixed the bug in 8 of 16 trials.

## Result

| Guided divided by baseline | Ratio | 95% interval | Repetitions below 1.00 |
|---|---:|---:|---:|
| **Cost (deciding measure)** | 0.88 | 0.69 to 1.13 | 11 of 16 |
| Wall time | 1.03 | 0.72 to 1.49 | 7 of 16 |
| Total input tokens | 0.89 | 0.69 to 1.15 | 11 of 16 |

Ratios are geometric means, paired by repetition, over all trials including
failures. The intervals use a t distribution on log ratios.

The interval makes a saving of more than about 30% on this task unlikely. A smaller
saving is possible, but this run was too small to detect it.

## Summary

| | Baseline | Guided |
|---|---:|---:|
| Passed | 8 of 16 | 8 of 16 |
| Trials that called TokenSave | n/a | 11 of 16 |
| Estimated cost, all trials | $4.974 | $4.274 |
| Cost per success | $0.622 | $0.534 |
| Trial cost range | $0.167 to $0.469 | $0.182 to $0.402 |
| Mean wall time | 113.5 s | 113.9 s |
| Mean total input tokens | 1,308,784 | 1,125,121 |
| Native retrieval calls, all trials | 445 | 286 |
| TokenSave calls, all trials | n/a | 186 |

- **Failures:** 5 baseline and 5 guided patches failed the tests, and 1 guided patch did
  not compile. 3 baseline and 2 guided trials ended without finishing, so the
  call limits capped their cost.
- **TokenSave use:** 11 of 16 guided trials called TokenSave. The 1 of 5 and 4 of 5
  seen in the pilot are consistent with a rate of about two in three.
- **Found afterwards:** 7 of the 11 guided trials that called TokenSave passed, against
  1 of the 5 that did not. This comparison was not planned, and trials were not
  assigned to use TokenSave or not, so it is only a question for a later run.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7884933308)
set the deciding measure before the run. A
[later comment](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7885038975),
also posted before any trial, reduced the repetitions from 20 to 16 to keep the cap
under $15. The run was not stopped early or extended. All 32 trials finished.

## Trials

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|
| 9 | Baseline | `check_failed` | 101.0 s | $0.330 | 1,204,319 | 23 | 0 |
| 9 | Guided | `check_failed` | 122.2 s | $0.250 | 866,715 | 23 | 0 |
| 0 | Guided | `pass` | 115.3 s | $0.233 | 992,254 | 13 | 20 |
| 0 | Baseline | `pass` | 99.1 s | $0.330 | 1,379,254 | 22 | 0 |
| 10 | Baseline | `pass` | 79.8 s | $0.307 | 1,484,086 | 24 | 0 |
| 10 | Guided | `check_failed` | 84.3 s | $0.199 | 838,562 | 14 | 16 |
| 1 | Guided | `pass` | 50.2 s | $0.252 | 817,361 | 16 | 0 |
| 1 | Baseline | `check_failed` | 159.3 s | $0.374 | 1,329,467 | 31 | 0 |
| 14 | Baseline | `pass` | 70.2 s | $0.167 | 573,308 | 19 | 0 |
| 14 | Guided | `check_failed` | 266.8 s | $0.402 | 1,172,295 | 28 | 0 |
| 15 | Guided | `pass` | 73.7 s | $0.182 | 823,510 | 12 | 15 |
| 15 | Baseline | `agent_failed` | 203.9 s | $0.426 | 1,773,820 | 40 | 0 |
| 2 | Baseline | `pass` | 117.6 s | $0.317 | 1,418,060 | 30 | 0 |
| 2 | Guided | `check_failed` | 86.9 s | $0.243 | 964,885 | 24 | 0 |
| 13 | Guided | `pass` | 138.5 s | $0.288 | 1,237,093 | 24 | 6 |
| 13 | Baseline | `pass` | 74.9 s | $0.219 | 1,031,823 | 29 | 0 |
| 4 | Baseline | `agent_failed` | 239.0 s | $0.469 | 1,759,992 | 39 | 0 |
| 4 | Guided | `agent_failed` | 116.7 s | $0.322 | 1,594,048 | 13 | 22 |
| 7 | Guided | `grader_compile_failed` | 99.6 s | $0.228 | 992,049 | 23 | 5 |
| 7 | Baseline | `pass` | 82.8 s | $0.248 | 1,067,254 | 24 | 0 |
| 11 | Baseline | `check_failed` | 118.2 s | $0.335 | 1,576,920 | 37 | 0 |
| 11 | Guided | `pass` | 87.7 s | $0.236 | 1,122,090 | 5 | 24 |
| 12 | Guided | `pass` | 109.8 s | $0.271 | 1,326,363 | 14 | 20 |
| 12 | Baseline | `pass` | 84.6 s | $0.243 | 1,112,702 | 27 | 0 |
| 5 | Baseline | `pass` | 60.2 s | $0.178 | 731,329 | 20 | 0 |
| 5 | Guided | `pass` | 111.9 s | $0.300 | 1,473,351 | 31 | 5 |
| 6 | Guided | `pass` | 86.8 s | $0.234 | 1,104,313 | 6 | 25 |
| 6 | Baseline | `agent_failed` | 125.1 s | $0.463 | 2,265,325 | 34 | 0 |
| 8 | Baseline | `check_failed` | 44.4 s | $0.207 | 760,592 | 16 | 0 |
| 8 | Guided | `agent_failed` | 128.6 s | $0.312 | 1,523,325 | 14 | 28 |
| 3 | Guided | `check_failed` | 143.9 s | $0.323 | 1,153,721 | 26 | 0 |
| 3 | Baseline | `check_failed` | 156.2 s | $0.360 | 1,472,287 | 30 | 0 |

Rows follow run order. Wall time excludes index preparation.

## Scope

- One model, one repository and one task. The result does not extend to other
  bugs.
- The held-out tests are stricter than in
  [`2026-12-20-undecided-calls`](../2026-12-20-undecided-calls). Do not pool the two.
- The rules were appended to the system prompt. A normal installation loads them
  as a rules file and also installs hooks, which this run did not test.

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
- Limits: 40 turns and $0.45 per call. The runner counted $9.41 of $14.85,
  rounding each call up to a cent.

```sh
tokensave-bench agent run --task undecided-calls --arms baseline,tokensave_guided \
  --repetitions 16 --total-budget-cents 1485 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The records hold no prompts, answers or tool arguments.
