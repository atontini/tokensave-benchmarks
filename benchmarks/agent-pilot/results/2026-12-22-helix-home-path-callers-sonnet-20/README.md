# Caller search in Helix with Sonnet 5.6, 20 repetitions, 2026-12-22

> **Isolation not verified** (added on 2026-12-24): agents could open files outside their checkout.
> No record shows that one did, and the records cannot rule it out. See
> [`ISOLATION.md`](../../ISOLATION.md).
>
> **Repeated in the sandbox on 2026-12-27** with
> [8.0.0-rc.8](../2026-12-27-helix-sonnet-isolated-rc8): the saving holds, cost ratio 0.63 (0.58 to 0.69).

The Helix caller search of the [isolated Haiku 4.5 run](../2026-12-21-helix-home-path-callers-isolated-20),
repeated with `claude-sonnet-5-6` as a second model tier (Refs #3, #52). The task, grader,
TokenSave binary, rules text, seed and isolation are the same. The model, the per-call
cost limit and the runner differ.

**Both arms passed 20 of 20. TokenSave and its rules cost 33% less (ratio 0.67, 0.59 to
0.76), and the agent call was 25% faster. Counting the index that each guided trial builds
first, guided was 10% slower (1.10, 1.02 to 1.20).**

## Result

| Helix caller search, Sonnet 5.6, 20 repetitions | Baseline | Guided |
|---|---:|---:|
| Passed: all seven callers, nothing else (deciding measure) | 20 of 20 | 20 of 20 |

| Guided divided by baseline | Ratio | 95% interval | Repetitions below 1.00 |
|---|---:|---:|---:|
| Cost | **0.67** | 0.59 to 0.76 | 19 of 20 |
| Wall time, agent call | 0.75 | 0.71 to 0.79 | 20 of 20 |
| Wall time including index preparation | 1.10 | 1.02 to 1.20 | 8 of 20 |
| Total input tokens | 0.93 | 0.84 to 1.04 | 13 of 20 |

Ratios are geometric means, paired by repetition, with a t interval on the log ratios.
Every trial passed, so every measure covers all 20 pairs. By the rule fixed in the plan,
the cost result is a saving: the whole interval is below 1.00, and guided did not have
fewer passes.

- **Where the saving comes from:** total input tokens are about the same. Guided wrote
  fewer tokens to the prompt cache, a mean of 7,449 against 11,559, and produced fewer
  output tokens, 1,151 against 1,666. Both cost more per token than cache reads.
- **Index preparation:** each guided trial first built an index, a mean of 4.7 s (3.2 to
  9.4 s). With Sonnet, a baseline call took only 13.0 s on average, so the index costs more
  time than the shorter call saves. Here an index is built for every trial. In normal use
  it is built once per project and kept up to date.
- **Tool use:** every guided trial called TokenSave, 60 calls in all, and made 1 native
  retrieval call across all 20 trials. The baseline made 128.

## Summary

| | Baseline | Guided |
|---|---:|---:|
| Passed | 20 of 20 | 20 of 20 |
| Trials that called TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $1.313 | $0.884 |
| Cost per success | $0.066 | $0.044 |
| Trial cost range | $0.046 to $0.080 | $0.039 to $0.075 |
| Mean wall time | 13.0 s | 9.7 s |
| Mean index preparation | n/a | 4.7 s |
| Mean total input tokens | 39,063 | 36,240 |
| Native retrieval calls, all trials | 128 | 1 |
| TokenSave calls, all trials | n/a | 60 |
| Most turns in one call (limit 30) | 9 | 5 |

## Compared with Haiku 4.5

The runs are side by side and not pooled. Both the model tier and the model generation
differ, so this comparison cannot say which of the two causes a difference.

| | Haiku 4.5 (#59) | **Sonnet 5.6** |
|---|---:|---:|
| Baseline passed | 20 of 20 | 20 of 20 |
| Guided passed | 19 of 20 | 20 of 20 |
| Cost ratio, 95% interval | 0.58 (0.50 to 0.67) | 0.67 (0.59 to 0.76) |
| Wall time ratio, agent call | 0.67 (0.58 to 0.78) | 0.75 (0.71 to 0.79) |
| Wall time ratio including index | 0.81 (0.70 to 0.94) | 1.10 (1.02 to 1.20) |
| Total input tokens ratio | 0.43 (0.33 to 0.58) | 0.93 (0.84 to 1.04) |
| Baseline mean cost | $0.085 | $0.066 |
| Baseline mean total input tokens | 245,560 | 39,063 |
| Baseline mean wall time | 35.2 s | 13.0 s |

- Sonnet's baseline was already efficient, with about a sixth of Haiku's input tokens.
  That leaves TokenSave less to save, but it still cut cost by a third.
- With the faster model, the index preparation in each trial outweighs the time saved in
  the call.

## Calibration

Two repetitions, run first to check the limits. They are not part of the result above.

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|---:|
| 0 | Baseline | `pass` | 12.3 s | $0.076 | 41,064 | 7 | 6 | 0 |
| 0 | Guided | `pass` | 10.9 s | $0.073 | 46,980 | 4 | 0 | 3 |
| 1 | Guided | `pass` | 10.1 s | $0.041 | 34,835 | 4 | 0 | 3 |
| 1 | Baseline | `pass` | 12.5 s | $0.082 | 46,472 | 7 | 6 | 0 |

## How the run was planned

The [calibration plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7940603675)
and the [main-run plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7940656675)
were posted on #3 before their first trials. The main run was not stopped early or
extended, and all 40 trials are included.

## Scope

- One model, one caller question, one Rust repository. Finding callers is what a code
  graph is built for. On the feature task [`helix-short-hex`](../2026-12-22-helix-short-hex-20),
  Haiku 4.5 showed no difference.
- Helix is a popular project, so the model may know parts of it from training. That
  applies to both arms.
- The comparison covers TokenSave and its rules together. The rules were appended to the
  system prompt. A normal installation loads them as a rules file and also installs
  hooks, which this run did not test.

## Deviations

- The first attempt at the calibration stopped before any agent call, at no cost:
  Claude Code had updated itself to 2.1.355, and `--expect-claude-version 2.1.354`
  refused it. Both runs then used the installed 2.1.354 binary through `--claude`, which
  the calibration plan did not mention. Every session reported 2.1.354.
- `--bare` stayed off, as in #59, because it accepts only an API key.

## Environment

- **TokenSave under test:** the binary of #59, SHA-256
  `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`
  (`tokensave 8.0.0-rc.6` plus a backport of tokensave-core#113), built separately
- `claude-sonnet-5-6`, reported by every session. Claude Code 2.1.354, Rust 1.100.1,
  seed 948.
- Runner: `a2397fd`, the head of #67 before merge, dev profile, default `full` features,
  as `build.feature_tier` in the records shows
- Login: `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`, with an isolated `HOME`
- Limits: 30 turns and $0.70 per call. The runner counted $2.47 of $28.70 for the main run
  and $0.31 of $3.50 for the calibration, rounding each call up to a cent.

```sh
CLAUDE_CODE_OAUTH_TOKEN=... tokensave-bench agent run --task helix-home-path-callers \
  --model sonnet-5-6 --arms baseline,tokensave_guided --repetitions 20 \
  --trial-budget-cents 70 --total-budget-cents 2870 --tokensave <binary> \
  --claude <Claude Code 2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The calibration used `--repetitions 2 --total-budget-cents 350` and wrote
`calibration.jsonl`. The records hold no prompts, answers, tool arguments or credentials.

## Trials

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|---:|
| 19 | Baseline | `pass` | 12.0 s | $0.069 | 40,853 | 7 | 6 | 0 |
| 19 | Guided | `pass` | 9.3 s | $0.041 | 34,846 | 4 | 0 | 3 |
| 17 | Guided | `pass` | 10.3 s | $0.041 | 34,392 | 4 | 0 | 3 |
| 17 | Baseline | `pass` | 12.5 s | $0.070 | 40,749 | 7 | 6 | 0 |
| 0 | Baseline | `pass` | 12.4 s | $0.071 | 41,155 | 7 | 6 | 0 |
| 0 | Guided | `pass` | 10.3 s | $0.041 | 34,391 | 4 | 0 | 3 |
| 14 | Guided | `pass` | 11.2 s | $0.041 | 34,887 | 4 | 0 | 3 |
| 14 | Baseline | `pass` | 14.0 s | $0.067 | 35,416 | 7 | 6 | 0 |
| 6 | Baseline | `pass` | 13.5 s | $0.056 | 33,203 | 8 | 7 | 0 |
| 6 | Guided | `pass` | 9.9 s | $0.052 | 37,733 | 4 | 0 | 3 |
| 11 | Guided | `pass` | 12.1 s | $0.075 | 54,912 | 5 | 1 | 3 |
| 11 | Baseline | `pass` | 12.3 s | $0.046 | 30,082 | 9 | 8 | 0 |
| 8 | Baseline | `pass` | 15.0 s | $0.078 | 60,123 | 8 | 7 | 0 |
| 8 | Guided | `pass` | 9.6 s | $0.041 | 34,818 | 4 | 0 | 3 |
| 1 | Guided | `pass` | 9.0 s | $0.041 | 34,844 | 4 | 0 | 3 |
| 1 | Baseline | `pass` | 14.2 s | $0.075 | 41,956 | 7 | 6 | 0 |
| 7 | Baseline | `pass` | 12.5 s | $0.054 | 32,375 | 7 | 6 | 0 |
| 7 | Guided | `pass` | 9.5 s | $0.041 | 34,793 | 4 | 0 | 3 |
| 15 | Guided | `pass` | 9.5 s | $0.052 | 37,783 | 4 | 0 | 3 |
| 15 | Baseline | `pass` | 12.1 s | $0.070 | 41,099 | 7 | 6 | 0 |
| 5 | Baseline | `pass` | 12.3 s | $0.071 | 41,245 | 7 | 6 | 0 |
| 5 | Guided | `pass` | 9.6 s | $0.041 | 34,866 | 4 | 0 | 3 |
| 2 | Guided | `pass` | 10.3 s | $0.042 | 34,917 | 4 | 0 | 3 |
| 2 | Baseline | `pass` | 12.4 s | $0.071 | 41,175 | 7 | 6 | 0 |
| 18 | Baseline | `pass` | 13.1 s | $0.080 | 45,990 | 7 | 6 | 0 |
| 18 | Guided | `pass` | 8.3 s | $0.039 | 34,821 | 4 | 0 | 3 |
| 13 | Guided | `pass` | 9.0 s | $0.041 | 34,929 | 4 | 0 | 3 |
| 13 | Baseline | `pass` | 13.1 s | $0.073 | 41,410 | 7 | 6 | 0 |
| 16 | Baseline | `pass` | 12.7 s | $0.070 | 40,950 | 7 | 6 | 0 |
| 16 | Guided | `pass` | 9.3 s | $0.041 | 34,818 | 4 | 0 | 3 |
| 9 | Guided | `pass` | 9.3 s | $0.041 | 34,823 | 4 | 0 | 3 |
| 9 | Baseline | `pass` | 12.3 s | $0.070 | 41,113 | 7 | 6 | 0 |
| 10 | Baseline | `pass` | 13.4 s | $0.055 | 32,962 | 8 | 7 | 0 |
| 10 | Guided | `pass` | 9.6 s | $0.041 | 34,813 | 4 | 0 | 3 |
| 4 | Guided | `pass` | 9.1 s | $0.040 | 34,865 | 4 | 0 | 3 |
| 4 | Baseline | `pass` | 12.9 s | $0.055 | 32,991 | 8 | 7 | 0 |
| 12 | Baseline | `pass` | 13.5 s | $0.057 | 33,247 | 8 | 7 | 0 |
| 12 | Guided | `pass` | 9.6 s | $0.052 | 37,719 | 4 | 0 | 3 |
| 3 | Guided | `pass` | 9.8 s | $0.041 | 34,827 | 4 | 0 | 3 |
| 3 | Baseline | `pass` | 13.0 s | $0.056 | 33,173 | 8 | 7 | 0 |

Rows follow run order. Wall time excludes index preparation, which is in `index_ms` in
[`trials.jsonl`](trials.jsonl).
