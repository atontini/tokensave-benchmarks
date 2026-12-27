# Feature task in Helix with 8.0.0-rc.8 under strict isolation, 20 repetitions, 2026-12-27

Does TokenSave change the cost or correctness of the feature task `helix-short-hex` when the known
leaks are closed? This repeats the [run of 2026-12-22](../2026-12-22-helix-short-hex-20), whose agents
could open the held-out tests (Refs #104, #52). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8109841834) was
posted before any paid call for this repeat.

## Result

**No difference in cost shown, as in the run that this one repeats.** rc.8 with its rules cost 0.95
times as much as native tools (95% interval 0.77 to 1.16). The plan required the whole interval below
or above 1.00 for a verdict.

**Correctness: no regression shown, but 20 pairs cannot rule one out.** rc.8 passed 3 of 20 trials and
native tools 5.

| Guided divided by native | Ratio | 95% interval |
|---|---:|---:|
| **Cost (deciding measure)**, lower in 10 of 20 pairs | **0.95** | 0.77 to 1.16 |
| Total input tokens | 1.31 | 0.88 to 1.93 |
| Output tokens | 0.88 | 0.72 to 1.07 |
| Agent time, all pairs | 0.99 | 0.81 to 1.20 |

Ratios are geometric means, paired by repetition, with a t interval on their logarithms. No pair passed
in both arms, so there is no ratio of agent time for passed pairs.

| | Native tools | rc.8 |
|---|---:|---:|
| Passed (all five held-out tests) | 5 of 20 | 3 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $3.236 | $3.133 |
| Cost per pass | $0.647 | $1.044 |
| Cost of a trial | $0.110 to $0.241 | $0.077 to $0.247 |
| Median input tokens | 392,582.5 | 545,123 |
| Median output tokens | 10,362 | 9,740 |
| Median agent time, passed trials | 114.0 s (5) | 122.1 s (3) |
| Mean index preparation | n/a | 3.5 s |
| Native retrieval calls, all trials | 196 | 272 |
| TokenSave calls, all trials | n/a | 41 |
| Input tokens of the first call | 7,545 to 7,549 | 10,446 to 10,449 |

- **Cost per pass** differs mainly because rc.8 passed two trials fewer, which is well within chance.
- **TokenSave calls did not replace native ones here.** Every rc.8 trial called TokenSave, about twice,
  and the arm still made more native calls than the native arm (272 against 196). Input tokens point the
  same way, but this run shows neither increase: the interval of the token ratio includes 1.00.
- **The verdict is not fragile.** Without any single pair, the lower end stays at 0.75 to 0.84 and the
  upper end at 1.12 to 1.19. No trial reached a turn or cost limit (at most 34 of 40 turns).
- **The [inference protocol](../../INFERENCE.md) gives "inconclusive",** corrected for the 4 isolated
  reruns so far or for all main runs in `runs.json`. The list of its runs was not fixed in advance, so
  neither is a decision.

## Failures

| Reason | Native tools | rc.8 |
|---|---:|---:|
| Only the multibyte test failed | 14 | 15 |
| `theme_colors_accept_short_forms_and_ignore_alpha` and `themes_resolve_short_colors` failed | 0 | 1 |
| The patch did not compile | 1 | 1 |
| **Failed** | **15 of 20** | **17 of 20** |

**The multibyte test decides this task again.** `theme_colors_ignore_malformed_unicode` checks that a
malformed color such as `#abé` does not cause a panic. It alone failed 29 of the 32 failed patches, and
the upstream Helix commit fails it too. So the pass counts say little about the feature itself.

rc.8 passed 3 pairs that native tools failed, and native tools 5 that rc.8 failed (exact McNemar
p = 0.73).

**Failed `tokensave_read` calls:** no trial of this run called `tokensave_read`, so it says nothing about
the pattern in the [earlier reruns](../2026-12-27-helix-isolated-rc8#compared-with-the-run-it-repeats).

## Compared with the run it repeats

Not pooled. Task, prompt, model, seed, limits and Claude Code version are the same.

| | 2026-12-22, not verified | **2026-12-27, sandbox** |
|---|---:|---:|
| TokenSave and its rules | An rc.6 build | 8.0.0-rc.8 |
| Cost ratio | 1.01 (0.88 to 1.17) | 0.95 (0.77 to 1.16) |
| Passed, native and guided | 4 and 6 of 20 | 5 and 3 of 20 |
| Failed only the multibyte test | 29 of 30 failures | 29 of 32 failures |
| Guided trials that used TokenSave | 12 of 20 | 20 of 20 |
| Mean cost of a native trial | $0.166 | $0.162 |
| Mean cost of a guided trial | $0.166 | $0.157 |

- **The conclusion is the same:** no difference shown.
- **No sign that the leak had raised the passes:** the native arm passed about as often without it. The
  guided arm passed 3 instead of 6, which is within chance, and its TokenSave version changed too.
- **More TokenSave use did not bring a saving that this run could show.** Why every guided trial used it
  now cannot be told apart, because TokenSave, its rules and the sandbox all changed.

## Interrupted start

The first start ended at trial 26 of 40, when the account's usage limit was reached. Its 12 complete
pairs are in [`interrupted.jsonl`](interrupted.jsonl) and are not pooled. The refused trial is there as
`harness_error` and is not counted.

The complete run started from the first repetition, with the same plan, **after these partial results
were known**. A [note on #104](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8110771224)
announced it before it started. The partial results show no difference in cost or passes either: cost
ratio 0.92 (0.78 to 1.09) and passes 4 of 13 for native tools and 2 of 12 for rc.8. Input tokens were
higher with rc.8, 1.20 times native (1.01 to 1.43).

## Limits

- One feature task in one repository, with one model. The result does not extend to other features.
- The agents cannot compile or run code.
- A session still has the network and could open connections ([what is left](../../ISOLATION.md#what-is-left)).
- Costs are Claude Code's estimates.
- `agent releases` derives its thresholds from the guided arm of main runs that do not compare
  releases. With this one, the threshold of this task moves from 1.21 to 1.30. No verdict changes.

## Calibration

One pair checked the setup. Native tools passed, and rc.8 failed only the multibyte test. The pair is
not pooled.

## Setup

- **Runner, TokenSave, Claude Code and model:** the same programs as in the
  [first Helix rerun](../2026-12-27-helix-isolated-rc8#setup), with the same isolation
- **Repository:** Helix at `0e4677bcafd587e33c6f9db1617a587a40dd5fb6`
- **Limits:** 40 turns and $0.45 for each trial
- **Charged against the limits:** $0.50 for the calibration, $4.42 for the interrupted start and $6.57
  for the complete run. That is $11.49. The plan allowed $19.80, and the second start added a limit
  of $18.45

```sh
tokensave-bench agent run --task helix-short-hex --arms baseline,tokensave_guided \
  --repetitions 20 --total-budget-cents 1845 --seed 948 --claude <2.1.354> \
  --expect-claude-version 2.1.354 --tokensave <rc.8> --out trials.jsonl
```

## Trials

| Repetition | Arm | Outcome | Agent time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `check_failed` | 106.9 s | $0.213 | 792,249 | 28 | 23 | 0 | n/a |
| 19 | rc.8 | `check_failed` | 66.8 s | $0.106 | 228,449 | 10 | 6 | 1 | 3.7 s |
| 17 | rc.8 | `check_failed` | 109.9 s | $0.160 | 492,815 | 23 | 16 | 3 | 3.5 s |
| 17 | Native | `check_failed` | 63.1 s | $0.125 | 202,516 | 8 | 3 | 0 | n/a |
| 0 | Native | `check_failed` | 60.6 s | $0.122 | 279,368 | 12 | 9 | 0 | n/a |
| 0 | rc.8 | `check_failed` | 89.9 s | $0.168 | 575,546 | 19 | 12 | 3 | 3.6 s |
| 14 | rc.8 | `check_failed` | 78.6 s | $0.141 | 410,785 | 15 | 9 | 2 | 3.5 s |
| 14 | Native | `check_failed` | 97.9 s | $0.182 | 606,538 | 23 | 18 | 0 | n/a |
| 6 | Native | `pass` | 127.5 s | $0.219 | 506,036 | 17 | 13 | 0 | n/a |
| 6 | rc.8 | `check_failed` | 79.8 s | $0.140 | 451,257 | 19 | 13 | 2 | 3.4 s |
| 11 | rc.8 | `check_failed` | 108.2 s | $0.219 | 942,158 | 34 | 25 | 3 | 3.5 s |
| 11 | Native | `check_failed` | 70.8 s | $0.125 | 197,966 | 8 | 3 | 0 | n/a |
| 8 | Native | `check_failed` | 80.1 s | $0.137 | 373,405 | 16 | 12 | 0 | n/a |
| 8 | rc.8 | `check_failed` | 62.6 s | $0.096 | 295,714 | 16 | 12 | 1 | 3.6 s |
| 1 | rc.8 | `check_failed` | 47.5 s | $0.077 | 225,545 | 13 | 8 | 2 | 3.5 s |
| 1 | Native | `pass` | 127.1 s | $0.241 | 646,770 | 19 | 14 | 0 | n/a |
| 7 | Native | `check_failed` | 67.9 s | $0.110 | 261,683 | 13 | 9 | 0 | n/a |
| 7 | rc.8 | `check_failed` | 52.3 s | $0.090 | 116,770 | 6 | 2 | 2 | 3.5 s |
| 15 | rc.8 | `check_failed` | 93.8 s | $0.169 | 620,084 | 25 | 17 | 2 | 3.4 s |
| 15 | Native | `grader_compile_failed` | 73.7 s | $0.150 | 410,192 | 14 | 9 | 0 | n/a |
| 5 | Native | `check_failed` | 90.5 s | $0.158 | 450,470 | 17 | 12 | 0 | n/a |
| 5 | rc.8 | `pass` | 161.8 s | $0.247 | 933,507 | 32 | 24 | 2 | 3.5 s |
| 2 | rc.8 | `check_failed` | 86.7 s | $0.145 | 531,935 | 24 | 18 | 2 | 3.5 s |
| 2 | Native | `check_failed` | 66.3 s | $0.117 | 162,555 | 7 | 4 | 0 | n/a |
| 18 | Native | `check_failed` | 107.9 s | $0.170 | 221,370 | 8 | 5 | 0 | n/a |
| 18 | rc.8 | `pass` | 113.9 s | $0.225 | 866,239 | 27 | 17 | 3 | 3.6 s |
| 13 | rc.8 | `grader_compile_failed` | 93.5 s | $0.219 | 922,549 | 25 | 17 | 2 | 3.5 s |
| 13 | Native | `pass` | 100.1 s | $0.195 | 452,854 | 14 | 9 | 0 | n/a |
| 16 | Native | `pass` | 114.0 s | $0.174 | 458,471 | 18 | 13 | 0 | n/a |
| 16 | rc.8 | `check_failed` | 82.8 s | $0.189 | 688,598 | 21 | 14 | 2 | 3.5 s |
| 9 | rc.8 | `check_failed` | 83.8 s | $0.132 | 310,703 | 12 | 5 | 2 | 3.5 s |
| 9 | Native | `check_failed` | 76.5 s | $0.138 | 221,457 | 8 | 5 | 0 | n/a |
| 10 | Native | `check_failed` | 70.7 s | $0.121 | 168,105 | 8 | 4 | 0 | n/a |
| 10 | rc.8 | `pass` | 122.1 s | $0.202 | 691,637 | 25 | 17 | 2 | 3.5 s |
| 4 | rc.8 | `check_failed` | 80.7 s | $0.159 | 558,311 | 20 | 14 | 2 | 3.6 s |
| 4 | Native | `pass` | 111.2 s | $0.205 | 494,796 | 16 | 9 | 0 | n/a |
| 12 | Native | `check_failed` | 107.2 s | $0.200 | 517,028 | 19 | 14 | 0 | n/a |
| 12 | rc.8 | `check_failed` | 89.6 s | $0.160 | 607,473 | 24 | 18 | 2 | 3.5 s |
| 3 | rc.8 | `check_failed` | 68.6 s | $0.090 | 168,582 | 12 | 8 | 1 | 3.6 s |
| 3 | Native | `check_failed` | 57.1 s | $0.136 | 374,973 | 13 | 8 | 0 | n/a |

Rows follow run order. Total input tokens include cache reads and cache writes.
