# Impact task in ripgrep, 20 repetitions, 2026-12-22

> **Isolation not verified** (added on 2026-12-24): agents could open files outside their checkout.
> No record shows that one did, and the records cannot rule it out. See
> [`ISOLATION.md`](../../ISOLATION.md).
>
> **Repeated on 2026-12-27** in the sandbox with rc.9: again no difference is shown in cost, and 10
> against 17 of 20 trials passed (p = 0.065). See the [new run](../2026-12-27-ripgrep-impact-rc9).

The first main run of `ripgrep-loop-error-impact` (Refs #3, #71). The agent reads ripgrep
without changing it and answers an impact question. One kind of the traversal library's error
gains a third named field without a default, and the agent lists every function whose body
would have to be edited before the workspace compiles again. The expected answer has five
functions in two crates. An answer passes only if it matches the set exactly.

**No difference between the arms was shown. Baseline passed 18 of 20 and guided 16 of 20
(two-sided Fisher p = 0.66). The cost ratio is 1.06, with an interval of 0.89 to 1.26.**

## Result

| 20 repetitions | Baseline | Guided |
|---|---:|---:|
| Passed: exact set of 5 functions (deciding measure) | 18 of 20 | 16 of 20 |
| Missed only `crates/ignore/src/lib.rs::fmt` | 2 | 4 |
| Answers with an entry not in the expected set | 0 | 0 |

| Paired by repetition | Repetitions |
|---|---:|
| Both passed | 14 |
| Only baseline passed | 4 |
| Only guided passed | 2 |
| Neither passed | 0 |

| Guided divided by baseline | Ratio | 95% interval |
|---|---:|---:|
| Cost, all trials | 1.06 | 0.89 to 1.26 |
| Total input tokens, all trials | 1.16 | 0.89 to 1.52 |
| Agent time, 14 repetitions in which both passed | 1.08 | 0.90 to 1.30 |
| The same, including index preparation | 1.11 | 0.92 to 1.33 |

Ratios are geometric means, paired by repetition, with a t interval on the log ratios.

- **Passes:** the exact McNemar test on the pairs, the planned sensitivity check, gives
  p = 0.69. Neither test shows a difference.
- **Cost:** by the rule set before the run, this is neither a saving nor added cost, because
  the interval includes 1.00. Guided was cheaper in 11 of 20 repetitions.
- **One way to fail:** all six wrong answers named the other four functions and missed `fmt`.
  The records hold no answers, so they do not say why.

## TokenSave use

| | Baseline | Guided |
|---|---:|---:|
| Trials that called TokenSave | n/a | 12 of 20 |
| TokenSave calls | n/a | 161 |
| Native retrieval calls (Read, Glob, Grep) | 381 | 236 |

Of the 161 calls, 110 were `tokensave_read` and 39 `tokensave_search`. Nine of the 12 guided
trials that called TokenSave passed, and 7 of the 8 that did not. The agent chose when to call
it, so these counts do not show an effect of the calls. The first model call was 2,880 tokens
larger in the guided arm on average, as in the earlier Haiku runs.

## Limits

No call reached a limit. The most turns were 30 of 40, and the highest trial cost was $0.294 of
$0.45. No API error stopped a trial. The runner charged $5.63 of the $18.45 reserved.

The computer was in use during the run. In the first repetitions this included low-priority
builds and tests, so treat the times as a guide. They were not the deciding measure.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7966870053)
was posted before any trial, and the run followed it. All 40 trials are included. No trial was
repeated, dropped or added, and the run is not pooled with the
[calibration](../2026-12-22-ripgrep-calibrations).

## Environment

- **TokenSave under test:** the binary of the
  [isolated caller-search run](../2026-12-21-helix-home-path-callers-isolated-20),
  SHA-256 `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`
  (`tokensave 8.0.0-rc.6` plus a backport of tokensave-core#113), built separately
- `claude-haiku-4-5-20251001`, Claude Code 2.1.354 checked with `--expect-claude-version`,
  Rust 1.100.1, seed 948
- ripgrep at `13e024427a291fc90c1d7310d00b5f6218fe3aef`, prompt SHA-256 `645edef0…`
- Runner: `main` at `5ae17e5`, dev profile, default `full` features
- Login: `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`, with an isolated `HOME`

```sh
CLAUDE_CODE_OAUTH_TOKEN=... tokensave-bench agent run --task ripgrep-loop-error-impact \
  --arms baseline,tokensave_guided --repetitions 20 --seed 948 --max-turns 40 \
  --trial-budget-cents 45 --total-budget-cents 1845 \
  --tokensave <binary> --expect-claude-version 2.1.354 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The records hold no prompts, answers, tool arguments or credentials. Every trial's metrics are
in `trials.jsonl`, and the per-pair comparison is in `report.json`.
