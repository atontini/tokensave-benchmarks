# Caller search in `tokensave-core` with 8.0.0-rc.8 under strict isolation, 20 repetitions, 2026-12-27

Does the saving published for rc.8 on `source-reader-callers` remain when the known leaks are closed?
This repeats the native and rc.8 arms of the [run of 2026-12-24](../2026-12-24-release-rc8), whose
isolation was not verified (Refs #104, #52). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8106997355) was
posted before any paid call for this task.

## Result

**The saving is confirmed for this task and model.** rc.8 with its rules cost 0.28 times as much as
native tools (95% interval 0.24 to 0.34). The plan required an upper end below 0.90. rc.8 passed 20
of 20 trials and native tools 7 of 20.

**Do not read the pass counts as a stable gap.** Native tools passed 16 of 20 in the run that this one
repeats, and why they passed less often now is not known ([below](#why-native-tools-failed)).

| Guided divided by native | Ratio | 95% interval |
|---|---:|---:|
| **Cost (deciding measure)**, lower in 20 of 20 pairs | **0.28** | 0.24 to 0.34 |
| Total input tokens | 0.20 | 0.16 to 0.25 |
| Agent time, only the 7 pairs in which both passed | 0.41 | 0.27 to 0.61 |
| Agent time and index preparation, the same 7 pairs | 0.46 | 0.32 to 0.66 |

Ratios are geometric means, paired by repetition, with a t interval on their logarithms.

| | Native tools | rc.8 |
|---|---:|---:|
| Passed (all 8 callers, nothing else, in the requested form) | 7 of 20 | 20 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $3.709 | $1.091 |
| Cost per pass | $0.530 | $0.055 |
| Cost of a trial | $0.141 to $0.231 | $0.029 to $0.107 |
| Median input tokens | 703,400 | 125,980 |
| Median output tokens | 6,964.5 | 2,818.5 |
| Median agent time, passed trials | 70.5 s | 26.6 s |
| Mean index preparation | n/a | 3.5 s |
| Native retrieval calls, all trials | 580 | 21 |
| TokenSave calls, all trials | n/a | 237 |
| Input tokens of the first call | 6,731 to 6,733 | 9,629 to 9,631 |

**Correctness:** rc.8 passed 13 pairs that native tools failed, and none the other way round. By the
[inference protocol](../../INFERENCE.md), the list of runs must be fixed before the first one, which
did not happen. So neither row is a decision, and the result depends on what is counted:

| Counted comparisons | Median cost ratio | Pass difference, percentage points | Decision, if fixed in advance |
|---|---:|---:|---|
| This run and the [Helix rerun](../2026-12-27-helix-isolated-rc8) | 0.27 (0.22 to 0.36) | +65 (+8 to +90) | Improved |
| All main runs in `runs.json` | 0.27 (0.20 to 0.41) | +65 (−8 to +93) | Inconclusive |

"Improved" rests on the native failures below, whose cause is not known. The plan said that 20 pairs
cannot show non-inferiority. That is true only when rc.8 gains no pairs, so the plan was wrong there.

## Why native tools failed

| Reason | 2026-12-24 | 2026-12-27 |
|---|---:|---:|
| Turn or cost limit reached | 3 | 6 |
| All 8 functions named, but not in the requested form | 1 | 3 |
| One caller missing, in two answers with a wrong one in its place | 0 | 4 |
| **Failed** | **4 of 20** | **13 of 20** |

- **Not explained by failing tools:** native agents made 580 retrieval calls, against 593 before. 32 of
  them failed, against 27, and 23 and 25 of those are `Grep` calls with a message of 116 bytes. The
  same kind of failure appears in the run of 2026-12-20.
- **No sign of truncated results:** median `Read` results have 1,750 bytes, against 1,969 before, and
  `Grep` results 2,367, against 1,292. The records keep no search patterns, so different searches are
  the likely but unproven reason.
- **Not ruled out:** chance (Fisher p 0.010 against 16 of 20, not planned), a change in the model
  service, or an effect of the sandbox that the records do not show. In the run of 2026-12-20, native
  tools passed 12 of 20.
- **Only 4 of the 13 are known to have wrong content.** 3 named all 8 functions in another form, and 6
  reached a limit before an answer. A larger limit or a looser format might change those 9.
- **The cost ratio does not depend on the pass counts,** because it covers all trials. The 6 trials
  that a limit stopped would probably have cost more without it.

## Compared with the run it repeats

Not pooled. Task, prompt, model, seed, limits, Claude Code and TokenSave are the same, and both
programs are byte-identical.

| | 2026-12-24, not verified | **2026-12-27, sandbox** |
|---|---:|---:|
| Passed, native and rc.8 | 16 and 18 of 20 | 7 and 20 of 20 |
| Cost ratio | 0.28 (0.25 to 0.33) | 0.28 (0.24 to 0.34) |
| Mean cost of a native trial | $0.175 | $0.185 |
| Mean cost of an rc.8 trial | $0.051 | $0.055 |

**Failed `tokensave_read` calls:** the plan asked whether the pattern of the Helix runs appears here.
It does. All 7 trials that called `tokensave_read` before a tool search had failed reads, and none of
the 12 that searched first. In the run of 2026-12-24 it was 6 of 6 against 0 of 14. The 13 failures
here have 305 or 316 bytes, the sizes of rejected parameters of Claude Code's own `Read`
([explanation](../2026-12-27-helix-isolated-rc8#compared-with-the-run-it-repeats)). The records keep no
arguments, so the cause is likely, not proven.

## Limits

- One caller search in TokenSave's own engine, with one model. The task was already known to favor a
  caller search. The result says nothing about bug fixes or features, where no saving was shown.
- A session still has the network and could open connections ([what is left](../../ISOLATION.md#what-is-left)).
- Costs are Claude Code's estimates. No builds ran on the machine during the trials, only a few short
  Git and GitHub commands.
- `agent releases` derives its thresholds from the guided arm of main runs that do not compare
  releases. With this one, the threshold of this task moves from 1.33 to 1.32. No verdict changes.

## Calibration

One pair checked the setup. rc.8 passed. Native tools named all 8 functions, but not in the requested
form, so they failed. The pair is not pooled.

## Setup

- **Runner, TokenSave, Claude Code and model:** the same programs as in the
  [Helix rerun](../2026-12-27-helix-isolated-rc8#setup), with the same isolation. The checks without a
  model ran before that rerun and were not repeated for the unchanged programs
- **Repository:** `tokensave-core` at `18263d38f92176f2c8f388a3238df0e37f401d6f`
- **Charged against the limits:** $0.31 for the calibration and $5.02 for the main run, of $9.68

```sh
tokensave-bench agent run --task source-reader-callers --arms baseline,tokensave_guided \
  --repetitions 20 --total-budget-cents 902 --seed 948 --claude <2.1.354> \
  --expect-claude-version 2.1.354 --tokensave <rc.8> --out trials.jsonl
```

## Trials

| Repetition | Arm | Outcome | Agent time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `agent_failed` | 74.2 s | $0.231 | 859,247 | 29 | 28 | 0 | n/a |
| 19 | rc.8 | `pass` | 25.9 s | $0.047 | 114,676 | 11 | 0 | 9 | 3.5 s |
| 17 | rc.8 | `pass` | 35.5 s | $0.062 | 142,445 | 16 | 10 | 5 | 3.5 s |
| 17 | Native | `agent_failed` | 71.8 s | $0.196 | 802,173 | 31 | 30 | 0 | n/a |
| 0 | Native | `wrong_answer` | 81.7 s | $0.152 | 548,679 | 25 | 24 | 0 | n/a |
| 0 | rc.8 | `pass` | 24.9 s | $0.044 | 101,061 | 14 | 0 | 13 | 3.4 s |
| 14 | rc.8 | `pass` | 25.3 s | $0.049 | 116,876 | 16 | 0 | 14 | 3.4 s |
| 14 | Native | `agent_failed` | 79.0 s | $0.187 | 776,870 | 31 | 30 | 0 | n/a |
| 6 | Native | `pass` | 53.9 s | $0.148 | 365,086 | 24 | 23 | 0 | n/a |
| 6 | rc.8 | `pass` | 31.6 s | $0.055 | 131,282 | 15 | 1 | 13 | 3.5 s |
| 11 | rc.8 | `pass` | 55.2 s | $0.107 | 391,422 | 33 | 5 | 25 | 3.4 s |
| 11 | Native | `pass` | 67.5 s | $0.155 | 616,086 | 26 | 25 | 0 | n/a |
| 8 | Native | `malformed_answer` | 70.8 s | $0.177 | 729,546 | 29 | 28 | 0 | n/a |
| 8 | rc.8 | `pass` | 42.5 s | $0.082 | 294,279 | 23 | 2 | 19 | 3.6 s |
| 1 | rc.8 | `pass` | 27.1 s | $0.044 | 120,677 | 9 | 0 | 7 | 3.4 s |
| 1 | Native | `malformed_answer` | 85.5 s | $0.190 | 659,749 | 38 | 37 | 0 | n/a |
| 7 | Native | `pass` | 69.9 s | $0.177 | 571,118 | 31 | 30 | 0 | n/a |
| 7 | rc.8 | `pass` | 16.0 s | $0.029 | 63,704 | 9 | 0 | 8 | 3.4 s |
| 15 | rc.8 | `pass` | 25.7 s | $0.051 | 135,013 | 16 | 0 | 14 | 3.4 s |
| 15 | Native | `wrong_answer` | 78.6 s | $0.192 | 813,047 | 30 | 29 | 0 | n/a |
| 5 | Native | `agent_failed` | 71.0 s | $0.205 | 888,737 | 31 | 30 | 0 | n/a |
| 5 | rc.8 | `pass` | 24.1 s | $0.046 | 100,458 | 14 | 0 | 12 | 3.4 s |
| 2 | rc.8 | `pass` | 28.7 s | $0.058 | 156,693 | 16 | 2 | 12 | 3.4 s |
| 2 | Native | `malformed_answer` | 64.2 s | $0.141 | 550,389 | 25 | 24 | 0 | n/a |
| 18 | Native | `wrong_answer` | 94.5 s | $0.191 | 522,865 | 36 | 35 | 0 | n/a |
| 18 | rc.8 | `pass` | 25.5 s | $0.049 | 117,103 | 16 | 0 | 14 | 3.5 s |
| 13 | rc.8 | `pass` | 41.4 s | $0.077 | 282,469 | 17 | 1 | 15 | 3.4 s |
| 13 | Native | `agent_failed` | 74.6 s | $0.214 | 925,024 | 31 | 30 | 0 | n/a |
| 16 | Native | `pass` | 75.9 s | $0.181 | 704,175 | 27 | 26 | 0 | n/a |
| 16 | rc.8 | `pass` | 31.5 s | $0.062 | 147,456 | 16 | 0 | 15 | 3.5 s |
| 9 | rc.8 | `pass` | 19.8 s | $0.034 | 76,452 | 6 | 0 | 4 | 3.5 s |
| 9 | Native | `agent_failed` | 74.3 s | $0.227 | 732,010 | 41 | 40 | 0 | n/a |
| 10 | Native | `pass` | 74.7 s | $0.180 | 702,625 | 26 | 25 | 0 | n/a |
| 10 | rc.8 | `pass` | 24.9 s | $0.039 | 91,642 | 7 | 0 | 6 | 3.5 s |
| 4 | rc.8 | `pass` | 30.9 s | $0.060 | 144,852 | 17 | 0 | 15 | 3.5 s |
| 4 | Native | `pass` | 70.5 s | $0.165 | 615,849 | 26 | 25 | 0 | n/a |
| 12 | Native | `pass` | 94.0 s | $0.212 | 689,159 | 35 | 34 | 0 | n/a |
| 12 | rc.8 | `pass` | 26.0 s | $0.043 | 109,093 | 10 | 0 | 8 | 3.5 s |
| 3 | rc.8 | `pass` | 30.1 s | $0.053 | 148,054 | 10 | 0 | 9 | 3.4 s |
| 3 | Native | `wrong_answer` | 80.7 s | $0.189 | 813,681 | 28 | 27 | 0 | n/a |

Rows follow run order. Total input tokens include cache reads and cache writes.
