# Feature task in Helix with Sonnet 5.6, 20 repetitions, 2026-12-22

> **Isolation not verified** (added on 2026-12-24): agents could open files outside their checkout,
> including the held-out tests. No record shows that one did, and the records cannot rule it out.
> See [`ISOLATION.md`](../../ISOLATION.md).
>
> **Repeated in the sandbox on 2026-12-27** with
> [8.0.0-rc.8](../2026-12-27-helix-short-hex-sonnet-isolated-rc8): a cost increase there too, ratio
> 1.14 (1.01 to 1.28).

The feature task `helix-short-hex` of the [Haiku 4.5 run](../2026-12-22-helix-short-hex-20),
repeated with `claude-sonnet-5-6` (Refs #3, #52). This is the second-tier implementation
task from #52. The prompt, held-out tests, grader, TokenSave binary, rules text, seed and
isolation are the same. The model and the per-call cost limit differ.

**Both arms passed 20 of 20. TokenSave and its rules cost 10% more (ratio 1.10, 1.03 to
1.19) and used 56% more input tokens. The agent call took about as long, and with index
preparation guided was 25% slower.**

## Result

| `helix-short-hex`, Sonnet 5.6, 20 repetitions | Baseline | Guided |
|---|---:|---:|
| Passed: all five held-out tests (deciding measure) | 20 of 20 | 20 of 20 |

| Guided divided by baseline | Ratio | 95% interval | Repetitions below 1.00 |
|---|---:|---:|---:|
| Cost | **1.10** | 1.03 to 1.19 | 6 of 20 |
| Total input tokens | 1.56 | 1.40 to 1.74 | 0 of 20 |
| Wall time, agent call | 1.05 | 0.97 to 1.14 | 9 of 20 |
| Wall time including index preparation | 1.25 | 1.15 to 1.36 | 2 of 20 |

Ratios are geometric means, paired by repetition, with a t interval on the log ratios.
Every trial passed, so every measure covers all 20 pairs. By the rule fixed in the plan,
the cost result is added cost: the whole interval is above 1.00.

- **Correctness:** Sonnet passed the multibyte test that decided the Haiku run, in all 40
  trials. The task cannot separate the arms on correctness with this model.
- **Why guided cost more:** the TokenSave rules and tool definitions added about 3,910
  tokens on average to the first model call (see the
  [overhead analysis](../2026-12-22-mcp-context-overhead)). Later calls record only
  aggregate usage, so the records cannot show how much of that prefix was carried into
  them or how it was billed. Guided also made slightly more model calls, a mean of 5.2
  against 4.45. The task needs
  reading and editing two files the agent can find quickly, so TokenSave's answers
  replaced only part of the native search: guided still made 121 native retrieval calls
  against 137.
- **Tool use:** every guided trial called TokenSave, 63 calls in all.

## Summary

| | Baseline | Guided |
|---|---:|---:|
| Passed | 20 of 20 | 20 of 20 |
| Trials that called TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $2.247 | $2.483 |
| Cost per success | $0.112 | $0.124 |
| Trial cost range | $0.091 to $0.134 | $0.090 to $0.146 |
| Mean wall time | 31.4 s | 33.1 s |
| Mean index preparation | n/a | 6.3 s |
| Mean total input tokens | 59,024 | 92,350 |
| Native retrieval calls, all trials | 137 | 121 |
| TokenSave calls, all trials | n/a | 63 |
| Most turns in one call (limit 40) | 14 | 18 |

## Compared with Haiku 4.5

The runs are side by side and not pooled. Both the model tier and the model generation
differ.

| | Haiku 4.5 (#65) | **Sonnet 5.6** |
|---|---:|---:|
| Baseline passed | 4 of 20 | 20 of 20 |
| Guided passed | 6 of 20 | 20 of 20 |
| Cost ratio, 95% interval | 1.01 (0.88 to 1.17) | 1.10 (1.03 to 1.19) |
| Total input tokens ratio | 1.17 (0.98 to 1.41) | 1.56 (1.40 to 1.74) |
| Guided trials that called TokenSave | 12 of 20 | 20 of 20 |

With both models, TokenSave did not reduce cost on this feature task. With Sonnet, which
called TokenSave in every trial and needed few model calls, guided cost more. The
first-call overhead is a likely contributor, but the records cannot isolate its share.

## Calibration

Two repetitions, run first to check the limits. They are not part of the result above.

| Repetition | Arm | Outcome | Held-out tests passed of 5 | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| 0 | Baseline | `pass` | 5 | 29.4 s | $0.134 | 52,014 | 12 | 6 | 0 |
| 0 | Guided | `pass` | 5 | 32.3 s | $0.163 | 88,895 | 16 | 6 | 4 |
| 1 | Guided | `pass` | 5 | 33.4 s | $0.132 | 96,911 | 15 | 5 | 3 |
| 1 | Baseline | `pass` | 5 | 40.3 s | $0.131 | 106,253 | 15 | 7 | 0 |

## How the run was planned

The [calibration plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7942408831)
and the [main-run plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7942545749)
were posted on #3 before their first trials. The main run was not stopped early or
extended, and all 40 trials are included. No call reached the turn or cost limit.

## Scope

- One model and one feature task in one Rust repository. The agents could not compile
  or run code.
- The comparison covers TokenSave and its rules together. The rules were appended to the
  system prompt. A normal installation loads them as a rules file and also installs hooks,
  which this run did not test.
- Helix is a popular project, so the model may know parts of it from training. That
  applies to both arms.

## Deviations

None from the plan. As in #68, Claude Code 2.1.354 was run through `--claude`, as the
plan stated, and every session reported 2.1.354 and `claude-sonnet-5-6`.

## Environment

- **TokenSave under test:** the binary of #59, SHA-256
  `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`
  (`tokensave 8.0.0-rc.6` plus a backport of tokensave-core#113), built separately
- `claude-sonnet-5-6`, Claude Code 2.1.354, Rust 1.100.1, seed 948, prompt SHA-256
  `03c22371…` as in the records
- Runner: `6d5411a` (`main`), dev profile, default `full` features, as
  `build.feature_tier` in the records shows
- Login: `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`, with an isolated `HOME`
- Limits: 40 turns and $0.90 per call. The runner counted $4.94 of $36.90 for the main
  run and $0.60 of $4.50 for the calibration, rounding each call up to a cent.

```sh
CLAUDE_CODE_OAUTH_TOKEN=... tokensave-bench agent run --task helix-short-hex \
  --model sonnet-5-6 --arms baseline,tokensave_guided --repetitions 20 \
  --trial-budget-cents 90 --total-budget-cents 3690 --tokensave <binary> \
  --claude <Claude Code 2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The calibration used `--repetitions 2 --total-budget-cents 450` and wrote
`calibration.jsonl`. The records hold no prompts, answers, patches, tool arguments or
credentials.

## Trials

| Repetition | Arm | Outcome | Held-out tests passed of 5 | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Baseline | `pass` | 5 | 32.0 s | $0.119 | 69,773 | 14 | 8 | 0 |
| 19 | Guided | `pass` | 5 | 32.7 s | $0.127 | 90,396 | 15 | 5 | 4 |
| 17 | Guided | `pass` | 5 | 34.9 s | $0.110 | 61,957 | 12 | 6 | 2 |
| 17 | Baseline | `pass` | 5 | 27.2 s | $0.098 | 47,217 | 13 | 7 | 0 |
| 0 | Baseline | `pass` | 5 | 34.1 s | $0.128 | 76,134 | 14 | 6 | 0 |
| 0 | Guided | `pass` | 5 | 30.6 s | $0.130 | 89,437 | 16 | 6 | 4 |
| 14 | Guided | `pass` | 5 | 34.4 s | $0.124 | 85,646 | 15 | 6 | 3 |
| 14 | Baseline | `pass` | 5 | 32.6 s | $0.122 | 74,486 | 14 | 7 | 0 |
| 6 | Baseline | `pass` | 5 | 27.3 s | $0.091 | 43,293 | 12 | 6 | 0 |
| 6 | Guided | `pass` | 5 | 37.6 s | $0.135 | 92,747 | 14 | 6 | 2 |
| 11 | Guided | `pass` | 5 | 33.7 s | $0.138 | 119,594 | 16 | 6 | 4 |
| 11 | Baseline | `pass` | 5 | 27.9 s | $0.109 | 52,252 | 12 | 6 | 0 |
| 8 | Baseline | `pass` | 5 | 33.1 s | $0.120 | 53,645 | 12 | 6 | 0 |
| 8 | Guided | `pass` | 5 | 28.3 s | $0.109 | 76,648 | 14 | 6 | 3 |
| 1 | Guided | `pass` | 5 | 30.1 s | $0.120 | 92,519 | 14 | 6 | 2 |
| 1 | Baseline | `pass` | 5 | 29.4 s | $0.110 | 67,315 | 13 | 8 | 0 |
| 7 | Baseline | `pass` | 5 | 29.8 s | $0.100 | 62,430 | 14 | 7 | 0 |
| 7 | Guided | `pass` | 5 | 31.9 s | $0.137 | 100,489 | 15 | 6 | 3 |
| 15 | Guided | `pass` | 5 | 34.7 s | $0.132 | 87,983 | 16 | 5 | 5 |
| 15 | Baseline | `pass` | 5 | 23.1 s | $0.093 | 50,479 | 10 | 7 | 0 |
| 5 | Baseline | `pass` | 5 | 37.4 s | $0.134 | 77,027 | 13 | 7 | 0 |
| 5 | Guided | `pass` | 5 | 34.6 s | $0.129 | 111,098 | 16 | 7 | 4 |
| 2 | Guided | `pass` | 5 | 29.0 s | $0.108 | 103,894 | 14 | 6 | 4 |
| 2 | Baseline | `pass` | 5 | 35.6 s | $0.112 | 64,733 | 13 | 7 | 0 |
| 18 | Baseline | `pass` | 5 | 35.0 s | $0.112 | 46,632 | 12 | 6 | 0 |
| 18 | Guided | `pass` | 5 | 33.0 s | $0.129 | 82,801 | 15 | 6 | 3 |
| 13 | Guided | `pass` | 5 | 31.6 s | $0.132 | 97,259 | 14 | 6 | 2 |
| 13 | Baseline | `pass` | 5 | 33.0 s | $0.123 | 52,052 | 14 | 9 | 0 |
| 16 | Baseline | `pass` | 5 | 31.6 s | $0.112 | 50,037 | 13 | 6 | 0 |
| 16 | Guided | `pass` | 5 | 30.8 s | $0.106 | 60,410 | 12 | 5 | 2 |
| 9 | Guided | `pass` | 5 | 41.6 s | $0.146 | 91,210 | 16 | 7 | 3 |
| 9 | Baseline | `pass` | 5 | 29.7 s | $0.109 | 51,189 | 12 | 6 | 0 |
| 10 | Baseline | `pass` | 5 | 29.6 s | $0.101 | 65,470 | 13 | 8 | 0 |
| 10 | Guided | `pass` | 5 | 25.1 s | $0.090 | 78,308 | 12 | 6 | 2 |
| 4 | Guided | `pass` | 5 | 35.1 s | $0.130 | 110,260 | 16 | 7 | 3 |
| 4 | Baseline | `pass` | 5 | 33.4 s | $0.119 | 72,396 | 13 | 7 | 0 |
| 12 | Baseline | `pass` | 5 | 33.3 s | $0.117 | 52,704 | 12 | 6 | 0 |
| 12 | Guided | `pass` | 5 | 31.7 s | $0.109 | 79,033 | 14 | 6 | 3 |
| 3 | Guided | `pass` | 5 | 40.2 s | $0.141 | 135,316 | 18 | 7 | 5 |
| 3 | Baseline | `pass` | 5 | 33.0 s | $0.116 | 51,208 | 12 | 7 | 0 |

Rows follow run order. Wall time excludes index preparation, which is in `index_ms` in
[`trials.jsonl`](trials.jsonl).
