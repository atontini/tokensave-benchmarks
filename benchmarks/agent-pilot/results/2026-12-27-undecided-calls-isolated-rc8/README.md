# Bug fix in `tokensave-core` with 8.0.0-rc.8 under strict isolation, 16 repetitions, 2026-12-27

Does TokenSave save money on the bug fix `undecided-calls` when the known leaks are closed? This
repeats the [run of 2026-12-20](../2026-12-20-undecided-calls-16), whose agents could open the
held-out tests and which showed no saving (Refs #104, #52). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8108074601) was
posted before any paid call for this task.

## Result

**By the rule fixed in the plan, this is a saving, but a fragile one.** rc.8 with its rules cost 0.75
times as much as native tools (95% interval 0.58 to 0.97). The rule required the whole interval to be
below 1.00. Without any one of 6 of the 16 pairs, the interval would reach 1.00.

**Correctness: no regression shown, but 16 pairs cannot rule one out.** rc.8 fixed the bug in 9 of 16
trials and native tools in 10.

| Guided divided by native | Ratio | 95% interval |
|---|---:|---:|
| **Cost (deciding measure)**, lower in 11 of 16 pairs | **0.75** | 0.58 to 0.97 |
| Total input tokens | 0.80 | 0.57 to 1.12 |
| Agent time, all pairs | 0.90 | 0.74 to 1.09 |
| Agent time, only the 6 pairs in which both passed | 0.92 | 0.75 to 1.14 |
| Agent time and index preparation, the same 6 pairs | 0.96 | 0.78 to 1.18 |

Ratios are geometric means, paired by repetition, with a t interval on their logarithms. **Neither
fewer tokens nor less time is shown:** those intervals include 1.00.

| | Native tools | rc.8 |
|---|---:|---:|
| Passed (all held-out and existing tests) | 10 of 16 | 9 of 16 |
| Used TokenSave | n/a | 16 of 16 |
| Estimated cost, all trials | $4.534 | $3.377 |
| Cost per pass | $0.453 | $0.375 |
| Cost of a trial | $0.139 to $0.428 | $0.112 to $0.290 |
| Median input tokens | 1,190,328.5 | 877,931.5 |
| Median output tokens | 10,003 | 9,366 |
| Median agent time, passed trials | 95.9 s | 83.7 s |
| Mean index preparation | n/a | 3.6 s |
| Native retrieval calls, all trials | 403 | 282 |
| TokenSave calls, all trials | n/a | 160 |
| Input tokens of the first call | 7,486 to 7,489 | 10,386 to 10,389 |

## How firm the saving is

None of these checks was planned, except the last one, which the
[inference protocol](../../INFERENCE.md) defines.

| Check | Cost ratio or p |
|---|---|
| Without one pair, 16 variants | Upper end 0.89 to 1.02, at or above 1.00 in 6 of them |
| Sign-flip test on the logarithms | p = 0.033 |
| Without the 4 pairs in which a trial reached the turn limit | 0.64 (0.50 to 0.81) |
| Only the 6 pairs in which both passed | 0.70 (0.57 to 0.86) |
| Median cost ratio, corrected for the 3 isolated reruns so far | 0.67 (0.45 to 1.26) |
| Median cost ratio, corrected for all main runs in `runs.json` | 0.67 (0.39 to 1.44) |

- **The protocol's decision is "inconclusive"** in both rows. It uses the median, corrects for the
  number of comparisons and also requires proof that rc.8 passes no less often. The list of its runs was
  not fixed in advance, so neither row is a decision.
- **The turn limit hides cost, and that matters here.** It stopped 3 rc.8 trials and 1 native trial. If
  these 4 had cost about 10% more, the interval would reach 1.00. With 25% more, the ratio would be 0.77
  (0.57 to 1.04).
- **The third and fourth rows do not support the saving,** because they select on the outcome. Both
  leave out the three pairs in which rc.8 was stopped, and rc.8 was the more expensive arm in all three.

## Failures

| Reason | Native tools | rc.8 |
|---|---:|---:|
| 40 turns reached | 1 | 3 |
| Only `full_index_drops_records_of_a_deleted_file` failed | 3 | 4 |
| That test and 4 `sync_*` tests failed | 2 | 0 |
| **Failed** | **6 of 16** | **7 of 16** |

All 9 patches that failed the tests failed on a full rebuild after a file was deleted. In 7 of them,
incremental updates were fixed. The four other tests are
`sync_drops_records_of_a_deleted_file`, `sync_drops_records_of_a_removed_caller`,
`sync_moves_records_of_a_renamed_file` and `sync_replaces_records_when_the_caller_changes_in_place`.

rc.8 passed 3 pairs that native tools failed, and native tools 4 that rc.8 failed (exact McNemar
p = 1.00).

**Failed `tokensave_read` calls:** all 7 trials that called `tokensave_read` without an earlier tool
search had one failed read, and the 2 that searched first had none. Both caller searches showed the
same ([explanation](../2026-12-27-helix-isolated-rc8#compared-with-the-run-it-repeats)). The other 7
trials did not call it.

## Compared with the run it repeats

Not pooled. Task, prompt, model, seed and limits are the same.

| | 2026-12-20, not verified | **2026-12-27, sandbox** |
|---|---:|---:|
| TokenSave and its rules | An rc.6 build | 8.0.0-rc.8 |
| Claude Code | 2.1.353, operator's real home | 2.1.354, isolated home |
| Cost ratio | 0.88 (0.69 to 1.13) | 0.75 (0.58 to 0.97) |
| Passed, native and guided | 8 and 8 of 16 | 10 and 9 of 16 |
| Guided trials that used TokenSave | 11 of 16 | 16 of 16 |
| Mean cost of a native trial | $0.311 | $0.283 |
| Mean cost of a guided trial | $0.267 | $0.211 |

- **The two results do not contradict each other.** Their intervals overlap widely, and 0.75 lies
  inside the earlier one. This is no evidence that rc.8 saves more than rc.6.
- **A change cannot be traced to the isolation alone,** because TokenSave, its rules and Claude Code
  changed too.
- **No sign that the leak had raised the passes:** neither arm passed less often without it. Runs this
  small could miss an effect.

## Limits

- One bug in TokenSave's own engine, with one model. The result does not extend to other bugs.
- A session still has the network and could open connections ([what is left](../../ISOLATION.md#what-is-left)).
- Costs are Claude Code's estimates. The grader builds between trials, not during them.
- `agent releases` derives its thresholds from the guided arm of main runs that do not compare
  releases. With this one, the threshold of this task moves from 1.20 to 1.26. No verdict changes.

## Calibration

One pair checked the setup. Both patches compiled and failed held-out tests, 5 for native tools and
`full_index_drops_records_of_a_deleted_file` for rc.8. The pair is not pooled.

## Setup

- **Runner, TokenSave, Claude Code and model:** the same programs as in the
  [Helix rerun](../2026-12-27-helix-isolated-rc8#setup), with the same isolation
- **Checked before the first paid call:** the long control `pinned_tasks_hold_no_answers` found no
  answers or held-out tests in the pinned revisions, and each real grader graded a patch in the sandbox
- **Repository:** `tokensave-core` at `5b7945afc671f7196b757046e88e4d5b7ce87a55`
- **Limits:** 40 turns and $0.45 for each trial
- **Charged against the limits:** $0.66 for the calibration and $8.07 for the main run, of $16.20

```sh
tokensave-bench agent run --task undecided-calls --arms baseline,tokensave_guided \
  --repetitions 16 --total-budget-cents 1485 --seed 948 --claude <2.1.354> \
  --expect-claude-version 2.1.354 --tokensave <rc.8> --out trials.jsonl
```

## Trials

| Repetition | Arm | Outcome | Agent time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 9 | Native | `pass` | 189.6 s | $0.428 | 1,629,845 | 27 | 24 | 0 | n/a |
| 9 | rc.8 | `check_failed` | 95.0 s | $0.203 | 837,550 | 27 | 12 | 13 | 4.5 s |
| 0 | rc.8 | `agent_failed` | 109.3 s | $0.265 | 1,330,644 | 41 | 18 | 19 | 3.4 s |
| 0 | Native | `check_failed` | 85.6 s | $0.210 | 851,781 | 28 | 25 | 0 | n/a |
| 10 | Native | `pass` | 78.4 s | $0.193 | 735,049 | 26 | 23 | 0 | n/a |
| 10 | rc.8 | `pass` | 62.7 s | $0.124 | 497,136 | 23 | 11 | 9 | 3.4 s |
| 1 | rc.8 | `pass` | 69.9 s | $0.175 | 765,200 | 27 | 20 | 4 | 3.3 s |
| 1 | Native | `pass` | 102.5 s | $0.260 | 894,621 | 20 | 17 | 0 | n/a |
| 14 | Native | `check_failed` | 60.5 s | $0.139 | 429,066 | 19 | 17 | 0 | n/a |
| 14 | rc.8 | `agent_failed` | 88.9 s | $0.275 | 1,441,920 | 41 | 22 | 19 | 3.4 s |
| 15 | rc.8 | `check_failed` | 96.7 s | $0.249 | 1,086,035 | 31 | 23 | 3 | 3.4 s |
| 15 | Native | `pass` | 82.2 s | $0.205 | 819,669 | 26 | 23 | 0 | n/a |
| 2 | Native | `agent_failed` | 119.8 s | $0.378 | 1,870,888 | 41 | 40 | 0 | n/a |
| 2 | rc.8 | `pass` | 86.5 s | $0.227 | 991,047 | 29 | 22 | 4 | 3.3 s |
| 13 | rc.8 | `check_failed` | 54.0 s | $0.112 | 318,596 | 15 | 6 | 7 | 3.4 s |
| 13 | Native | `check_failed` | 86.0 s | $0.289 | 1,203,763 | 26 | 20 | 0 | n/a |
| 4 | Native | `pass` | 101.3 s | $0.341 | 1,532,378 | 29 | 26 | 0 | n/a |
| 4 | rc.8 | `pass` | 94.9 s | $0.204 | 875,477 | 30 | 20 | 7 | 3.4 s |
| 7 | rc.8 | `pass` | 96.9 s | $0.189 | 880,386 | 35 | 17 | 14 | 4.0 s |
| 7 | Native | `check_failed` | 155.7 s | $0.422 | 1,827,822 | 39 | 37 | 0 | n/a |
| 11 | Native | `pass` | 90.5 s | $0.259 | 854,734 | 22 | 19 | 0 | n/a |
| 11 | rc.8 | `pass` | 83.7 s | $0.179 | 687,248 | 24 | 15 | 6 | 4.3 s |
| 12 | rc.8 | `agent_failed` | 124.2 s | $0.290 | 1,385,828 | 41 | 18 | 23 | 3.3 s |
| 12 | Native | `pass` | 79.0 s | $0.201 | 755,190 | 26 | 23 | 0 | n/a |
| 5 | Native | `pass` | 107.9 s | $0.278 | 1,176,894 | 30 | 27 | 0 | n/a |
| 5 | rc.8 | `check_failed` | 128.6 s | $0.268 | 1,084,153 | 35 | 18 | 15 | 3.4 s |
| 6 | rc.8 | `pass` | 81.7 s | $0.190 | 836,933 | 29 | 23 | 3 | 3.4 s |
| 6 | Native | `pass` | 74.5 s | $0.288 | 1,250,107 | 26 | 23 | 0 | n/a |
| 8 | Native | `check_failed` | 146.0 s | $0.371 | 1,349,850 | 27 | 25 | 0 | n/a |
| 8 | rc.8 | `pass` | 74.4 s | $0.146 | 481,999 | 21 | 12 | 6 | 4.5 s |
| 3 | rc.8 | `pass` | 121.1 s | $0.282 | 1,298,240 | 36 | 25 | 8 | 3.3 s |
| 3 | Native | `pass` | 102.3 s | $0.274 | 1,254,622 | 37 | 34 | 0 | n/a |

Rows follow run order. Total input tokens include cache reads and cache writes.
