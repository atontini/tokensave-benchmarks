# Caller search in Helix with Sonnet 5.6 and 8.0.0-rc.8 under strict isolation, 20 repetitions, 2026-12-27

Does the saving with Sonnet on `helix-home-path-callers` hold when the known leaks are closed? This
repeats the [run of 2026-12-22](../2026-12-22-helix-home-path-callers-sonnet-20), whose isolation was
not verified (Refs #104, #52). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8113623614) was
posted before any paid call for this repeat.

> **Later run:** a [run with rc.9](../2026-12-29-helix-home-path-callers-sonnet-rc9) also shows a lower cost with TokenSave (ratio 0.58).

## Result

**The saving holds.** rc.8 with its rules cost 0.63 times as much as native tools (95% interval 0.58 to
0.69), and less in all 20 pairs. The plan required the whole interval to be below 1.00.

**Both arms passed 20 of 20,** so no correctness regression is shown, although 20 pairs cannot rule
one out.

| Guided divided by native | Ratio | 95% interval |
|---|---:|---:|
| **Cost (deciding measure)**, lower in 20 of 20 pairs | **0.63** | 0.58 to 0.69 |
| Total input tokens | 1.03 | 0.97 to 1.10 |
| Output tokens | 0.67 | 0.62 to 0.72 |
| Agent time | 0.73 | 0.69 to 0.77 |
| Agent time and index preparation | 0.98 | 0.93 to 1.03 |

Ratios are geometric means, paired by repetition, with a t interval on their logarithms. Every trial
passed, so every measure covers all 20 pairs.

| | Native tools | rc.8 |
|---|---:|---:|
| Passed (all 7 callers, nothing else) | 20 of 20 | 20 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $1.272 | $0.817 |
| Cost per pass | $0.064 | $0.041 |
| Cost of a trial | $0.049 to $0.081 | $0.033 to $0.079 |
| Median input tokens | 33,750 | 34,766.5 |
| Median output tokens | 1,596.5 | 1,007 |
| Median agent time | 13.7 s | 9.5 s |
| Mean index preparation | n/a | 3.4 s |
| Native retrieval calls, all trials | 114 | 1 |
| TokenSave calls, all trials | n/a | 60 |
| Input tokens of the first call | 5,470 to 5,472 | 9,409 to 9,411 |
| Mean model calls | 3.9 | 3.1 |

- **The saving is not in the number of input tokens, but in their kind.** No difference in the total is
  shown, but fewer of them are cache writes, which cost 40 times as much as cache reads. The recorded
  costs fit fixed prices for each token type. Of the $0.0227 less per trial, fewer cache writes make up about 80%
  (6,872 against 11,407 tokens) and less output about 23% (1,044 against 1,558). More cache reads take
  back about 2%.
- **Building the index takes about as long as the agent saves.** Without the index, rc.8 was faster. With
  it, no difference in time is shown. Here an index is built for every trial. In normal use it is built
  once for a project and then kept up to date. This run did not measure the time for those updates.
- **The verdict is not fragile.** Without any single pair, the upper end stays between 0.67 and 0.70. No
  trial reached a turn or cost limit (at most 8 of 30 turns, $0.081 of $0.70).
- **The [inference protocol](../../INFERENCE.md) gives "inconclusive",** although the cost interval is
  far below its limit of 0.90: median ratio 0.66 (0.53 to 0.71) corrected for the 6 isolated reruns so
  far, and 0.66 (0.50 to 0.76) for all main runs in `runs.json`. It also requires proof that rc.8 passes no
  less often, which 20 pairs without a failure do not give. The list of its runs was not fixed in
  advance, so neither is a decision.
- **Failed `tokensave_read` calls:** no trial called `tokensave_read`, so this run says nothing about them.

## Compared with the run it repeats

Not pooled. Task, prompt, model, seed, limits and Claude Code version are the same.

| | 2026-12-22, not verified | **2026-12-27, sandbox** |
|---|---:|---:|
| TokenSave and its rules | An rc.6 build | 8.0.0-rc.8 |
| Cost ratio | 0.67 (0.59 to 0.76) | 0.63 (0.58 to 0.69) |
| Input token ratio | 0.93 (0.84 to 1.04) | 1.03 (0.97 to 1.10) |
| Agent time ratio, without and with the index | 0.75 and 1.10 (1.02 to 1.20) | 0.73 and 0.98 (0.93 to 1.03) |
| Passed, native and guided | 20 and 20 of 20 | 20 and 20 of 20 |
| Mean cost of a native trial | $0.066 | $0.064 |
| Mean cost of a guided trial | $0.044 | $0.041 |

The conclusion on cost is the same, and the intervals overlap. This is no evidence that rc.8 saves more
than the rc.6 build. The earlier run was slower when the index counted, and this one shows no
difference. Index preparation took 3.4 s on average here and 4.7 s there, for reasons that were not
examined.

With [Haiku 4.5](../2026-12-27-helix-isolated-rc8), the same task gave 0.52 (0.43 to 0.63) in the sandbox.

## Limits

- One caller search in one repository, with one model. Finding callers is what a code graph is built
  for. On the feature task [`helix-short-hex`](../2026-12-27-helix-short-hex-sonnet-isolated-rc8), rc.8
  cost more with the same model.
- A session still has the network and could open connections ([what is left](../../ISOLATION.md#what-is-left)).
- Costs are Claude Code's estimates. Short GitHub and file commands ran on the machine during the
  trials, but no builds.
- `agent releases` derives its thresholds from the guided arm of main runs that do not compare
  releases. With this one, the threshold of this task and model moves from 1.16 to 1.19. No verdict
  changes.

## Calibration

One pair checked the setup. Both arms passed. The pair is not pooled.

## Setup

- **Runner, TokenSave and Claude Code:** the same programs as in the
  [first Helix rerun](../2026-12-27-helix-isolated-rc8#setup), with the same isolation
- **Model:** `claude-sonnet-5-6`
- **Repository:** Helix at `a05c151bb6e8e9c65ec390b0ae2afe7a5efd619b`
- **Limits:** 30 turns and $0.70 for each trial
- **Charged against the limits:** $0.17 for the calibration and $2.25 for the main run, of $30.80

```sh
tokensave-bench agent run --task helix-home-path-callers --arms baseline,tokensave_guided \
  --model sonnet-5-6 --repetitions 20 --trial-budget-cents 70 --total-budget-cents 2870 --seed 948 \
  --claude <2.1.354> --expect-claude-version 2.1.354 --tokensave <rc.8> --out trials.jsonl
```

## Trials

| Repetition | Arm | Outcome | Agent time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 14.6 s | $0.065 | 35,362 | 8 | 7 | 0 | n/a |
| 19 | rc.8 | `pass` | 9.6 s | $0.045 | 36,134 | 4 | 0 | 3 | 3.3 s |
| 17 | rc.8 | `pass` | 10.1 s | $0.037 | 34,570 | 4 | 0 | 3 | 3.4 s |
| 17 | Native | `pass` | 13.6 s | $0.077 | 31,941 | 6 | 5 | 0 | n/a |
| 0 | Native | `pass` | 13.2 s | $0.069 | 29,749 | 6 | 5 | 0 | n/a |
| 0 | rc.8 | `pass` | 9.5 s | $0.034 | 33,185 | 4 | 0 | 3 | 3.3 s |
| 14 | rc.8 | `pass` | 9.5 s | $0.046 | 36,100 | 4 | 0 | 3 | 3.2 s |
| 14 | Native | `pass` | 12.0 s | $0.056 | 33,130 | 4 | 3 | 0 | n/a |
| 6 | Native | `pass` | 11.5 s | $0.057 | 33,249 | 4 | 3 | 0 | n/a |
| 6 | rc.8 | `pass` | 9.8 s | $0.038 | 34,944 | 4 | 0 | 3 | 3.2 s |
| 11 | rc.8 | `pass` | 10.2 s | $0.047 | 36,282 | 4 | 0 | 3 | 3.3 s |
| 11 | Native | `pass` | 13.6 s | $0.079 | 45,577 | 7 | 6 | 0 | n/a |
| 8 | Native | `pass` | 13.8 s | $0.050 | 30,587 | 7 | 6 | 0 | n/a |
| 8 | rc.8 | `pass` | 11.1 s | $0.037 | 44,941 | 4 | 0 | 3 | 3.2 s |
| 1 | rc.8 | `pass` | 9.4 s | $0.046 | 36,323 | 4 | 0 | 3 | 3.3 s |
| 1 | Native | `pass` | 13.8 s | $0.066 | 35,393 | 7 | 6 | 0 | n/a |
| 7 | Native | `pass` | 13.7 s | $0.058 | 35,041 | 8 | 7 | 0 | n/a |
| 7 | rc.8 | `pass` | 9.5 s | $0.034 | 33,207 | 4 | 0 | 3 | 3.4 s |
| 15 | rc.8 | `pass` | 15.0 s | $0.079 | 55,900 | 5 | 1 | 3 | 3.5 s |
| 15 | Native | `pass` | 13.7 s | $0.081 | 46,961 | 7 | 6 | 0 | n/a |
| 5 | Native | `pass` | 13.9 s | $0.049 | 30,360 | 7 | 6 | 0 | n/a |
| 5 | rc.8 | `pass` | 9.0 s | $0.033 | 33,104 | 4 | 0 | 3 | 3.6 s |
| 2 | rc.8 | `pass` | 9.9 s | $0.046 | 36,162 | 4 | 0 | 3 | 3.8 s |
| 2 | Native | `pass` | 13.9 s | $0.065 | 34,772 | 7 | 6 | 0 | n/a |
| 18 | Native | `pass` | 14.0 s | $0.069 | 35,977 | 7 | 6 | 0 | n/a |
| 18 | rc.8 | `pass` | 9.2 s | $0.046 | 36,103 | 4 | 0 | 3 | 3.2 s |
| 13 | rc.8 | `pass` | 9.9 s | $0.039 | 34,983 | 4 | 0 | 3 | 3.3 s |
| 13 | Native | `pass` | 13.6 s | $0.060 | 33,239 | 7 | 6 | 0 | n/a |
| 16 | Native | `pass` | 13.9 s | $0.066 | 35,044 | 7 | 6 | 0 | n/a |
| 16 | rc.8 | `pass` | 9.2 s | $0.035 | 33,415 | 4 | 0 | 3 | 3.3 s |
| 9 | rc.8 | `pass` | 10.5 s | $0.038 | 34,589 | 4 | 0 | 3 | 3.4 s |
| 9 | Native | `pass` | 13.2 s | $0.076 | 44,339 | 7 | 6 | 0 | n/a |
| 10 | Native | `pass` | 13.8 s | $0.059 | 32,971 | 7 | 6 | 0 | n/a |
| 10 | rc.8 | `pass` | 8.7 s | $0.033 | 33,136 | 4 | 0 | 3 | 3.2 s |
| 4 | rc.8 | `pass` | 9.5 s | $0.034 | 33,360 | 4 | 0 | 3 | 3.2 s |
| 4 | Native | `pass` | 14.4 s | $0.050 | 30,754 | 7 | 6 | 0 | n/a |
| 12 | Native | `pass` | 13.8 s | $0.063 | 33,961 | 7 | 6 | 0 | n/a |
| 12 | rc.8 | `pass` | 9.8 s | $0.034 | 33,120 | 4 | 0 | 3 | 3.5 s |
| 3 | rc.8 | `pass` | 9.3 s | $0.034 | 33,411 | 4 | 0 | 3 | 3.6 s |
| 3 | Native | `pass` | 13.0 s | $0.059 | 33,539 | 7 | 6 | 0 | n/a |

Rows follow run order. Total input tokens include cache reads and cache writes.
