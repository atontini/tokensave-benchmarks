# Caller search in Helix with a fixed TokenSave, isolated, 20 repetitions, 2026-12-21

The isolated repeat of the Helix caller search with the TokenSave fix
[tokensave-core#113](https://github.com/tokensave-dev/tokensave-core/pull/113) (Refs #3, #52).
It replaces the [provisional run](https://github.com/tokensave-dev/tokensave-benchmarks/tree/results/agent-pilot-isolation-pending/benchmarks/agent-pilot/results/2026-12-21-helix-home-path-callers-fixed-20)
of the same day, whose Claude Code process used the operator's real `HOME`. Here Claude
Code had an isolated `HOME` and logged in with `CLAUDE_CODE_OAUTH_TOKEN`, so the run
follows isolation rule 1 in [`AGENTS.md`](../../../../AGENTS.md).

**TokenSave and its rules cost about 42% less than native tools, and no answer in either
arm missed a caller.** One TokenSave answer named all seven callers and one function too
many, so it failed. TokenSave passed 19 of 20 trials, and native tools passed 20 of 20.

## Result

| Helix caller search, 20 repetitions | Baseline | Guided |
|---|---:|---:|
| Passed: all seven callers, nothing else (deciding measure) | 20 of 20 | **19 of 20** |
| Answers that missed a caller | 0 | 0 |
| Answers with an entry that is not a caller | 0 | 1 |

The guided failure, repetition 16, listed the seven callers and one more function.
The records do not say which function it was: they keep counts and the expected entries
that are missing, never the answer text.

| Guided divided by baseline | Ratio | 95% interval | Repetitions below 1.00 |
|---|---:|---:|---:|
| Cost | **0.58** | 0.50 to 0.67 | 20 of 20 |
| Wall time, both arms passed | 0.67 | 0.58 to 0.78 | 18 of 19 |
| Wall time including index preparation, both arms passed | 0.81 | 0.70 to 0.94 | 14 of 19 |
| Total input tokens | 0.43 | 0.33 to 0.58 | 18 of 20 |

Ratios are geometric means, paired by repetition. Cost and input tokens cover all
trials, including the failure. Wall time leaves out repetition 16, because a failed
trial is not a timing sample. Each guided trial first built a fresh index, recorded
as `index_ms`, a mean of 4.7 s (3.3 to 9.8 s) in those 19 pairs. The baseline built none.
The first wall time row covers the agent call only, and the second adds that index
preparation. The intervals use a t distribution on log ratios. In the
19 repetitions where both arms passed, the cost ratio is 0.59 (0.52 to 0.68). By the rule
set for the earlier runs, this counts as a saving: the whole cost interval is below 1.00,
without clearly fewer passes (19 against 20, two-sided Fisher p = 1.0).

## Summary

| | Baseline | Guided |
|---|---:|---:|
| Passed | 20 of 20 | 19 of 20 |
| Trials that called TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $1.691 | $0.975 |
| Cost per success | $0.085 | $0.051 |
| Trial cost range | $0.064 to $0.131 | $0.034 to $0.063 |
| Mean wall time, passed trials | 35.2 s (20) | 23.5 s (19) |
| Mean index preparation, passed trials | n/a | 4.7 s (19) |
| Mean total input tokens | 245,560 | 105,587 |
| Native retrieval calls, all trials | 280 | 9 |
| TokenSave calls, all trials | n/a | 120 |

## Compared with the earlier runs

The three runs are shown side by side and are not pooled. All use the same task, model,
limits, seed and rules text.

| | Without the fix (#51) | With the fix, provisional | **With the fix, isolated** |
|---|---:|---:|---:|
| Claude Code `HOME` | Operator's | Operator's | Isolated |
| Claude Code | 2.1.353 | 2.1.354 | 2.1.354 |
| Guided passed | 17 of 20 | 20 of 20 | 19 of 20 |
| Guided answers that missed a caller | 3 | 0 | 0 |
| Baseline passed | 20 of 20 | 19 of 20 | 20 of 20 |
| Cost ratio, 95% interval | 0.53 (0.43 to 0.65) | 0.51 (0.42 to 0.62) | 0.58 (0.50 to 0.67) |
| Guided cost per success | $0.062 | $0.049 | $0.051 |

- **Missed callers:** no guided answer in this run missed a caller, as in the
  provisional run. The run without the fix had three, each missing one caller. This is consistent
  with the fix but does not prove that the wrong link caused those misses: 19 of 20
  against 17 of 20 is not statistically clear (two-sided Fisher p = 0.61), and the
  earlier records do not say which caller was missing.
- **A new kind of failure:** an extra entry, not a missing one. With one case, it says
  nothing about a cause.
- **The saving is a little smaller** than in the provisional run, and the intervals
  overlap. The baseline used fewer input tokens than in the provisional run, a mean of
  245,560 against 309,607, while the guided arm stayed about the same, 105,587 against
  106,277. The runs do not show whether isolation caused this.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7927283781)
was posted before any trial. The task, limits, arms, seed, rules text and TokenSave binary
match the provisional run. The run was not stopped early or extended, and all 40 trials
are included.

## Scope

- One model and one caller question in one Rust repository. Finding callers is what a
  code graph is built for. On the bug-fix task
  [`undecided-calls`](../2026-12-20-undecided-calls-16), no saving was shown.
- Helix is a popular project, so the model may know parts of it from training. That
  applies to both arms.
- The comparison covers TokenSave and its rules together. The rules were appended to
  the system prompt. A normal installation loads them as a rules file and also installs
  hooks, which this run did not test.

## Deviations

None from the plan.

- `--bare` stayed off, as planned, because it accepts only an API key. Empty setting
  sources, strict MCP configuration, and disabled memory and instruction files remained.
  The preflight passed. Claude Code's built-in plugins may have been active in both arms.

## Environment

- **TokenSave under test:** the binary of the provisional run, SHA-256
  `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`. It is the published
  `tokensave 8.0.0-rc.6` and `tokensave-core 0.1.9` crates, plus
  [`core-0.1.9-pr113.patch`](core-0.1.9-pr113.patch), a backport of #113. Release profile,
  default features, dependencies from the crate's `Cargo.lock`. The binary still reports
  `8.0.0-rc.6`, so the records do too.
- `claude-haiku-4-5-20251001`, Claude Code 2.1.354 checked with `--expect-claude-version`
  and in every session, Rust 1.100.1, seed 948
- Runner: `de14a45` (`main`), dev profile, `lite` features
- Login: `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`, with an isolated `HOME`
- Limits: 30 turns and $0.22 per call. The runner counted $2.89 of $9.02, rounding each
  call up to a cent.

```sh
CLAUDE_CODE_OAUTH_TOKEN=... tokensave-bench agent run --task helix-home-path-callers \
  --arms baseline,tokensave_guided --repetitions 20 --total-budget-cents 902 \
  --tokensave <fixed binary> --expect-claude-version 2.1.354 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The records hold no prompts, answers, tool arguments or credentials.

## Trials

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|
| 19 | Baseline | `pass` | 33.8 s | $0.093 | 290,022 | 14 | 0 |
| 19 | Guided | `pass` | 28.1 s | $0.061 | 117,397 | 0 | 7 |
| 17 | Guided | `pass` | 21.1 s | $0.041 | 93,198 | 0 | 5 |
| 17 | Baseline | `pass` | 40.2 s | $0.098 | 283,274 | 17 | 0 |
| 0 | Baseline | `pass` | 40.0 s | $0.089 | 282,583 | 14 | 0 |
| 0 | Guided | `pass` | 18.2 s | $0.038 | 80,929 | 0 | 4 |
| 14 | Guided | `pass` | 16.7 s | $0.046 | 86,304 | 2 | 3 |
| 14 | Baseline | `pass` | 51.1 s | $0.115 | 311,043 | 21 | 0 |
| 6 | Baseline | `pass` | 28.4 s | $0.064 | 117,918 | 12 | 0 |
| 6 | Guided | `pass` | 26.0 s | $0.056 | 125,641 | 0 | 11 |
| 11 | Guided | `pass` | 23.4 s | $0.045 | 111,457 | 0 | 5 |
| 11 | Baseline | `pass` | 28.5 s | $0.074 | 172,104 | 12 | 0 |
| 8 | Baseline | `pass` | 32.1 s | $0.078 | 177,024 | 13 | 0 |
| 8 | Guided | `pass` | 30.5 s | $0.062 | 150,784 | 0 | 11 |
| 1 | Guided | `pass` | 32.7 s | $0.063 | 135,250 | 2 | 9 |
| 1 | Baseline | `pass` | 30.3 s | $0.065 | 115,015 | 12 | 0 |
| 7 | Baseline | `pass` | 33.6 s | $0.082 | 248,421 | 13 | 0 |
| 7 | Guided | `pass` | 31.7 s | $0.061 | 162,629 | 4 | 6 |
| 15 | Guided | `pass` | 16.8 s | $0.035 | 63,839 | 0 | 4 |
| 15 | Baseline | `pass` | 29.5 s | $0.072 | 227,877 | 12 | 0 |
| 5 | Baseline | `pass` | 30.9 s | $0.075 | 232,038 | 12 | 0 |
| 5 | Guided | `pass` | 19.5 s | $0.049 | 94,386 | 1 | 3 |
| 2 | Guided | `pass` | 25.4 s | $0.053 | 121,231 | 0 | 7 |
| 2 | Baseline | `pass` | 53.0 s | $0.131 | 501,241 | 21 | 0 |
| 18 | Baseline | `pass` | 29.0 s | $0.066 | 140,626 | 12 | 0 |
| 18 | Guided | `pass` | 20.7 s | $0.044 | 100,686 | 0 | 5 |
| 13 | Guided | `pass` | 23.4 s | $0.050 | 120,606 | 0 | 6 |
| 13 | Baseline | `pass` | 35.3 s | $0.094 | 301,310 | 15 | 0 |
| 16 | Baseline | `pass` | 42.8 s | $0.103 | 334,203 | 15 | 0 |
| 16 | Guided | `wrong_answer` | 18.2 s | $0.034 | 66,798 | 0 | 5 |
| 9 | Guided | `pass` | 24.4 s | $0.050 | 120,681 | 0 | 6 |
| 9 | Baseline | `pass` | 33.5 s | $0.078 | 210,400 | 11 | 0 |
| 10 | Baseline | `pass` | 35.5 s | $0.082 | 271,169 | 14 | 0 |
| 10 | Guided | `pass` | 16.1 s | $0.043 | 71,615 | 0 | 3 |
| 4 | Guided | `pass` | 27.1 s | $0.059 | 130,853 | 0 | 11 |
| 4 | Baseline | `pass` | 28.9 s | $0.068 | 163,712 | 13 | 0 |
| 12 | Baseline | `pass` | 39.1 s | $0.091 | 304,958 | 15 | 0 |
| 12 | Guided | `pass` | 22.3 s | $0.035 | 36,567 | 0 | 2 |
| 3 | Guided | `pass` | 22.1 s | $0.048 | 120,883 | 0 | 7 |
| 3 | Baseline | `pass` | 28.7 s | $0.072 | 226,257 | 12 | 0 |

Rows follow run order. Wall time excludes index preparation, which is in
`index_ms` in [`trials.jsonl`](trials.jsonl).
