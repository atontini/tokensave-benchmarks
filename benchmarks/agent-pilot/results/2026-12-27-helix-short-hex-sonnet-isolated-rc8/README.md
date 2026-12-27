# Feature task in Helix with Sonnet 5.6 and 8.0.0-rc.8 under strict isolation, 20 repetitions, 2026-12-27

Does TokenSave still cost more on the feature task `helix-short-hex` with Sonnet when the known leaks
are closed? This repeats the [run of 2026-12-22](../2026-12-22-helix-short-hex-sonnet-20), whose agents
could open the held-out tests (Refs #104, #52). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8112901396) was
posted before any paid call for this repeat.

## Result

**By the rule fixed in the plan, this is a cost increase, as before. Its size is uncertain: from
about 1% to 28% more.** rc.8 with its rules cost 1.14 times as much as native tools (95% interval
1.01 to 1.28). The rule required the whole interval to be above 1.00. Without any one of 8 of the 20
pairs, the interval would include 1.00.

**Both arms passed 20 of 20,** so the task cannot separate them on correctness with this model.

| Guided divided by native | Ratio | 95% interval |
|---|---:|---:|
| **Cost (deciding measure)**, higher in 14 of 20 pairs | **1.14** | 1.01 to 1.28 |
| Total input tokens, higher in 18 of 20 pairs | 1.70 | 1.45 to 1.99 |
| Output tokens | 1.07 | 0.95 to 1.21 |
| Native retrieval calls | 0.81 | 0.74 to 0.89 |
| Agent time | 1.12 | 0.99 to 1.28 |
| Agent time and index preparation | 1.24 | 1.10 to 1.40 |

Ratios are geometric means, paired by repetition, with a t interval on their logarithms. Every trial
passed, so every measure covers all 20 pairs.

| | Native tools | rc.8 |
|---|---:|---:|
| Passed (all five held-out tests) | 20 of 20 | 20 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $2.132 | $2.424 |
| Cost per pass | $0.107 | $0.121 |
| Cost of a trial | $0.083 to $0.141 | $0.092 to $0.159 |
| Median input tokens | 48,361.5 | 86,005.5 |
| Median output tokens | 4,746 | 5,091.5 |
| Median agent time | 31.3 s | 34.0 s |
| Mean index preparation | n/a | 3.5 s |
| Native retrieval calls, all trials | 128 | 104 |
| TokenSave calls, all trials | n/a | 66 |
| Input tokens of the first call | 6,202 to 6,205 | 10,142 to 10,144 |
| Mean model calls | 4.25 | 5.15 |

## Where the cost comes from

- **Larger context from the start:** the first call has about 3,940 more input tokens with TokenSave.
  The records do not show how much of it later calls send again.
- **More calls:** the rc.8 arm made 24 fewer native retrieval calls and 66 TokenSave calls, and about
  one model call more for each trial.
- **By token type:** the recorded costs fit fixed prices for each type. Of the $0.0146 more per trial,
  cache writes make up about half (1,915 tokens more), and cache reads (35,941 more) and output (335
  more) about a quarter each. Cache reads are most of the extra input but cheap, so 70% more input goes
  with 14% more cost.

The records cannot show how much each of the first two adds.

## How firm the increase is

None of these checks decides the verdict. The plan required the first one and asked about limits.

| Check | Result |
|---|---|
| Without one pair, 20 variants | Lower end 0.99 to 1.04, below 1.00 in 8 of them |
| Trials stopped by a limit | None (at most 17 of 40 turns, $0.159 of $0.90) |
| Sign-flip test on the logarithms, not planned | p = 0.033 |
| Median cost ratio, corrected for the 5 isolated reruns so far | 1.26 (0.85 to 1.38) |
| Median cost ratio, corrected for all main runs in `runs.json` | 1.26 (0.85 to 1.46) |

- **The [inference protocol](../../INFERENCE.md) gives "inconclusive"** in both rows. The list of its
  runs was not fixed in advance, so neither is a decision.
- **The earlier run points the same way,** with a similar ratio, and there no single pair changes the
  verdict. The two are not pooled.
- **More input tokens and more time with index preparation are shown.** Agent time alone is not (1.12,
  0.99 to 1.28).

## Failed `tokensave_read` calls

Three trials called `tokensave_read`, all without an earlier tool search. In two of them every call
worked, and in the third the first call failed and two later ones worked.

**So a missing tool search alone does not make `tokensave_read` fail.** In the
[Haiku reruns](../2026-12-27-helix-isolated-rc8#compared-with-the-run-it-repeats), every trial without
one had a failed read. This fits the explanation given there, that Haiku guesses wrong parameters, but
does not prove it. The failure here has 501 bytes, a different message from those of the Haiku reruns (299 to
316 bytes, also in the [bug fix](../2026-12-27-undecided-calls-isolated-rc8), and one of 92).

## Compared with the run it repeats

Not pooled. Task, prompt, model, seed, limits and Claude Code version are the same.

| | 2026-12-22, not verified | **2026-12-27, sandbox** |
|---|---:|---:|
| TokenSave and its rules | An rc.6 build | 8.0.0-rc.8 |
| Cost ratio | 1.10 (1.03 to 1.19) | 1.14 (1.01 to 1.28) |
| Input token ratio | 1.56 (1.40 to 1.74) | 1.70 (1.45 to 1.99) |
| Passed, native and guided | 20 and 20 of 20 | 20 and 20 of 20 |
| Guided trials that used TokenSave | 20 of 20 | 20 of 20 |
| Mean cost of a native trial | $0.112 | $0.107 |
| Mean cost of a guided trial | $0.124 | $0.121 |

- **The conclusion is the same,** and the intervals overlap widely. This is no evidence that rc.8 costs
  more than the rc.6 build.
- **The passes did not depend on the leak:** both arms still pass every time without it.

With [Haiku 4.5](../2026-12-27-helix-short-hex-isolated-rc8), the same task showed no cost difference:
0.95 (0.77 to 1.16).

## Limits

- One feature task in one repository, with one model. It needs edits in few places that the agent finds
  quickly, which leaves little for a code search to save. The result does not extend to other features.
- The agents cannot compile or run code.
- A session still has the network and could open connections ([what is left](../../ISOLATION.md#what-is-left)).
- Costs are Claude Code's estimates.
- `agent releases` derives its thresholds from the guided arm of main runs that do not compare
  releases. With this one, the threshold of this task and model moves from 1.12 to 1.13. No verdict
  changes.

## Calibration

One pair checked the setup. Both arms passed. The pair is not pooled.

## Setup

- **Runner, TokenSave and Claude Code:** the same programs as in the
  [first Helix rerun](../2026-12-27-helix-isolated-rc8#setup), with the same isolation
- **Model:** `claude-sonnet-5-6`
- **Repository:** Helix at `0e4677bcafd587e33c6f9db1617a587a40dd5fb6`
- **Limits:** 40 turns and $0.90 for each trial
- **Charged against the limits:** $0.30 for the calibration and $4.77 for the main run, of $39.60

```sh
tokensave-bench agent run --task helix-short-hex --arms baseline,tokensave_guided \
  --model sonnet-5-6 --repetitions 20 --trial-budget-cents 90 --total-budget-cents 3690 --seed 948 \
  --claude <2.1.354> --expect-claude-version 2.1.354 --tokensave <rc.8> --out trials.jsonl
```

## Trials

| Repetition | Arm | Outcome | Agent time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 33.7 s | $0.121 | 72,848 | 14 | 6 | 0 | n/a |
| 19 | rc.8 | `pass` | 27.1 s | $0.098 | 104,113 | 12 | 6 | 2 | 3.5 s |
| 17 | rc.8 | `pass` | 38.4 s | $0.156 | 100,380 | 16 | 4 | 5 | 3.5 s |
| 17 | Native | `pass` | 26.5 s | $0.092 | 46,627 | 11 | 6 | 0 | n/a |
| 0 | Native | `pass` | 35.1 s | $0.114 | 49,617 | 13 | 7 | 0 | n/a |
| 0 | rc.8 | `pass` | 28.0 s | $0.098 | 83,344 | 13 | 6 | 3 | 3.6 s |
| 14 | rc.8 | `pass` | 38.2 s | $0.130 | 110,865 | 15 | 6 | 3 | 3.4 s |
| 14 | Native | `pass` | 27.7 s | $0.089 | 45,547 | 10 | 6 | 0 | n/a |
| 6 | Native | `pass` | 32.3 s | $0.125 | 57,796 | 11 | 5 | 0 | n/a |
| 6 | rc.8 | `pass` | 37.4 s | $0.159 | 132,429 | 17 | 4 | 6 | 3.6 s |
| 11 | rc.8 | `pass` | 39.8 s | $0.132 | 88,519 | 15 | 6 | 3 | 3.5 s |
| 11 | Native | `pass` | 28.4 s | $0.096 | 46,213 | 12 | 6 | 0 | n/a |
| 8 | Native | `pass` | 26.8 s | $0.083 | 42,748 | 11 | 6 | 0 | n/a |
| 8 | rc.8 | `pass` | 38.7 s | $0.136 | 109,819 | 16 | 5 | 5 | 3.5 s |
| 1 | rc.8 | `pass` | 35.1 s | $0.128 | 138,311 | 13 | 5 | 3 | 3.5 s |
| 1 | Native | `pass` | 28.6 s | $0.097 | 45,509 | 13 | 8 | 0 | n/a |
| 7 | Native | `pass` | 41.4 s | $0.125 | 68,251 | 13 | 6 | 0 | n/a |
| 7 | rc.8 | `pass` | 26.9 s | $0.092 | 80,902 | 11 | 4 | 3 | 3.5 s |
| 15 | rc.8 | `pass` | 33.1 s | $0.119 | 89,755 | 15 | 4 | 7 | 3.5 s |
| 15 | Native | `pass` | 26.7 s | $0.095 | 49,890 | 10 | 6 | 0 | n/a |
| 5 | Native | `pass` | 32.5 s | $0.101 | 46,506 | 11 | 6 | 0 | n/a |
| 5 | rc.8 | `pass` | 29.7 s | $0.104 | 83,972 | 13 | 6 | 3 | 3.6 s |
| 2 | rc.8 | `pass` | 32.9 s | $0.121 | 65,286 | 15 | 5 | 3 | 3.5 s |
| 2 | Native | `pass` | 33.1 s | $0.111 | 49,424 | 12 | 6 | 0 | n/a |
| 18 | Native | `pass` | 32.4 s | $0.106 | 47,299 | 14 | 8 | 0 | n/a |
| 18 | rc.8 | `pass` | 41.1 s | $0.142 | 71,315 | 14 | 6 | 2 | 3.8 s |
| 13 | rc.8 | `pass` | 78.0 s | $0.122 | 83,026 | 13 | 5 | 3 | 3.6 s |
| 13 | Native | `pass` | 36.9 s | $0.141 | 94,265 | 15 | 9 | 0 | n/a |
| 16 | Native | `pass` | 30.2 s | $0.108 | 50,113 | 13 | 7 | 0 | n/a |
| 16 | rc.8 | `pass` | 34.3 s | $0.110 | 81,575 | 13 | 5 | 2 | 3.6 s |
| 9 | rc.8 | `pass` | 33.7 s | $0.121 | 86,953 | 15 | 7 | 2 | 3.5 s |
| 9 | Native | `pass` | 26.5 s | $0.092 | 47,187 | 11 | 6 | 0 | n/a |
| 10 | Native | `pass` | 28.8 s | $0.096 | 45,980 | 13 | 7 | 0 | n/a |
| 10 | rc.8 | `pass` | 33.1 s | $0.122 | 113,518 | 16 | 6 | 4 | 3.5 s |
| 4 | rc.8 | `pass` | 32.4 s | $0.114 | 64,736 | 12 | 4 | 2 | 3.5 s |
| 4 | Native | `pass` | 37.9 s | $0.134 | 77,950 | 13 | 6 | 0 | n/a |
| 12 | Native | `pass` | 32.8 s | $0.118 | 54,326 | 12 | 6 | 0 | n/a |
| 12 | rc.8 | `pass` | 27.8 s | $0.101 | 85,058 | 13 | 6 | 3 | 3.5 s |
| 3 | rc.8 | `pass` | 35.9 s | $0.119 | 65,373 | 12 | 4 | 2 | 3.5 s |
| 3 | Native | `pass` | 29.6 s | $0.088 | 44,003 | 9 | 5 | 0 | n/a |

Rows follow run order. Total input tokens include cache reads and cache writes.
