# Does the search fix help the agent? Go caller search, 30 repetitions, 2026-12-28

In the [first run of this task](../2026-12-28-gh-clone-address-callers-rc9), TokenSave's search favoured a similar
function, and the agent often answered with the callers of the wrong one.
[core#174](https://github.com/tokensave-dev/tokensave-core/pull/174) changes the search. This run tests a build with that
change against 8.0.0-rc.9 and native tools (Refs #107). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8142450140) was posted before the run.

## Result

**No improvement is shown. Both TokenSave versions passed 14 of 30 trials.** The search fix alone does not solve the
problem of the wrong function.

| | Native tools | rc.9 and rules | Test build and rules |
|---|---:|---:|---:|
| **Passed** | **16 of 30** | **14 of 30** | **14 of 30** |
| Callers found, all trials | 249 of 300 | 140 of 300 | 149 of 300 |
| Trials that found no caller at all | 4 | 16 | 15 |
| Estimated cost, all trials | $3.99 | $1.72 | $1.37 |
| Cost per pass | $0.250 | $0.123 | $0.098 |
| Median input tokens | 368,855 | 119,689 | 107,672 |
| Median agent time | 55.4 s | 26.0 s | 24.7 s |
| Median native retrieval calls | 24 | 0 | 0 |
| Median TokenSave calls | n/a | 6 | 6 |
| Median turns | 25 | 9.5 | 8 |

| Paired by repetition | Test build and rc.9 | Test build and native | rc.9 and native |
|---|---:|---:|---:|
| Only the first passed, only the second passed | 8, 8 | 5, 7 | 4, 6 |
| Exact McNemar p | 1.00 | 0.77 | 0.75 |
| Cost ratio | 0.89 (0.72 to 1.09) | 0.36 (0.30 to 0.43) | 0.41 (0.32 to 0.52) |
| Ratio of input tokens | 0.84 (0.61 to 1.14) | 0.34 (0.24 to 0.47) | 0.40 (0.27 to 0.59) |
| Ratio of agent time | 0.93 (0.80 to 1.09) | 0.47 (0.39 to 0.57) | 0.51 (0.41 to 0.62) |
| Ratio of agent time and index preparation | 0.94 (0.83 to 1.06) | 0.63 (0.53 to 0.76) | 0.68 (0.56 to 0.82) |

The ratios are geometric means over all 30 repetitions, with a 95% t interval on their logarithms.

## This run does not confirm the lower number of correct answers

| Passed | Native tools | rc.9 and rules |
|---|---:|---:|
| First run, 20 pairs | 13 (65%) | 6 (30%) |
| This run, 30 repetitions | 16 (53%) | 14 (47%) |

- **The first run had p 0.04, this one 0.75.** The runs are not pooled. The first difference may have been partly chance.
- **That does not show that both are equally good.** With 30 repetitions, only a large difference would be visible.
- **The kind of error is mostly the same.** All but one of the 32 wrong TokenSave answers name none of the ten callers. Of the
  14 wrong native answers, 10 miss only one or two.
- **Native agents can probably choose the similar function too.** Four native trials found none of the ten callers and
  named one wrong function. In the first run, no native trial did that.
- **The lower cost is confirmed:** 0.41 here and 0.28 in the first run.

## Why no improvement is shown

**The agents still choose the wrong function.** The size of the recorded results shows whose callers they asked for, as in
the first report:

| Callers asked for | rc.9 | Test build |
|---|---:|---:|
| `remoteURL`, the wrong function, in failed trials | 16 of 16 | 15 of 16 |
| The right function or no such call, in passed trials | 14 of 14 | 14 of 14 |

In one failed trial, the test build's agent asked for the right function and still gave a wrong answer. In one passed
trial, it asked for the wrong function first and then for the right one.

**Probable reason: many searches of the agents do not trigger the fix.** It adds the called function only if the name of the
matching function contains a word of the search. The name `remoteURL` contains neither "clone" nor "protocol" nor "ssh". So
with the test build, too, these searches do not show the right function (limit 20):

| Search | Size of the result | `remoteURL` | `FormatRemoteURL` |
|---|---:|---:|---:|
| `clone protocol ssh` | 2,587 bytes | 1 | not listed |
| `clone protocol repository` | 2,602 bytes | 1 | not listed |
| `clone protocol` | 2,434 bytes | 1 | not listed |
| `clone protocol repo` | 2,724 bytes | 1 | not listed |
| `clone repository` | 2,661 bytes | 2 | not listed |

- **How often:** with the test build, a result of one of these sizes comes before the first request for callers in 8 of 16
  failed and 3 of 14 passed trials. The size 3,374 counts too, which is `clone protocol` with IDs.
- **Limits of this evidence:** the records hold no search text, and other searches can have the same size.
- **This is a gap in the fix.** The searches in the issue that led to it nearly all contain "url", so they did not show it.
  For `clone url` and `clone url protocol`, the fix works as built: the right function is 4th and 2nd.
- **Agents that looked at the right function mostly passed.** Before the first request for callers, 13 trials of both TokenSave
  versions had a result with the size of a search for `FormatRemoteURL` (396 or 540 bytes). 12 of them passed. This was not
  planned and is only a correlation. It fits the idea of a note such as "calls `FormatRemoteURL`" in the
  search result, which has not been tested.

## Limits

- One question, one repository, one model.
- **The fix was developed with this function as its example.** That makes a missing effect more telling, but says nothing
  about other searches. In the review of core#174, the fix brought the shared function into the first 10 results for 130
  instead of 53 of 297 pairs of functions.
- **The test build is not a release,** and it differs from rc.9 by three changes in Core (#160, #173 and #174). The first
  two concern Rust only.
- **Times are unreliable.** Other programs ran on the same computer.
- Costs are Claude Code's estimates.
- As planned, this run is not part of the [mix of eight tasks](../../AGGREGATE.md).

## Setup

- **Runner:** debug build of `f0e884e`, SHA-256
  `8826f6816b7e2a12c4f29ca767cab2bd07611273b81e9d9698d397ffb0562607`
- **Test build:** CLI `c4131b1c` (rc.9) and MCP 0.2.12 (`00c8d692`) with Core `14b599c`, whose files are identical to `15a4b6d` on
  `main`. Release profile, Linux x86-64, SHA-256
  `41984dd3c715669fdaef83b51be176f97e01049728e715c25ff9581065fec637`. It also reports the version 8.0.0-rc.9
- **rc.9:** the published program, SHA-256
  `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **Repository:** `2f28d66fec4786d7e0fe6e549407932b73435b81`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 100 turns and $0.45 for each trial. No trial used more than 44 turns or $0.26
- **Calibration:** one repetition, not pooled ([`calibration.jsonl`](calibration.jsonl)). Native tools passed, and both TokenSave
  versions answered with the wrong function
- **Charged against the limits:** $7.51 for the main run and $0.31 for the calibration, together $7.82, of at most
  $42.75

```sh
tokensave-bench agent run --task gh-clone-address-callers --repetitions 30 --max-turns 100 \
  --trial-budget-cents 45 --total-budget-cents 4095 --seed 948 --tokensave <test build> \
  --previous-tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Callers found | Wrong entries | Agent time | Cost | Input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 7 | Native | `pass` | 10 | 0 | 46.6 s | $0.117 | 219,035 | 31 | 30 | 0 |
| 7 | Test build | `wrong_answer` | 0 | 1 | 24.8 s | $0.046 | 132,516 | 9 | 1 | 6 |
| 7 | rc.9 | `pass` | 10 | 0 | 27.4 s | $0.041 | 91,697 | 7 | 0 | 6 |
| 29 | Test build | `wrong_answer` | 0 | 1 | 25.0 s | $0.046 | 137,078 | 10 | 1 | 7 |
| 29 | rc.9 | `pass` | 10 | 0 | 27.7 s | $0.050 | 152,314 | 11 | 5 | 5 |
| 29 | Native | `pass` | 10 | 0 | 67.6 s | $0.134 | 554,931 | 27 | 26 | 0 |
| 24 | rc.9 | `wrong_answer` | 0 | 1 | 27.0 s | $0.036 | 67,355 | 7 | 0 | 6 |
| 24 | Native | `pass` | 10 | 0 | 65.8 s | $0.124 | 484,521 | 25 | 24 | 0 |
| 24 | Test build | `pass` | 10 | 0 | 26.9 s | $0.042 | 104,812 | 9 | 0 | 8 |
| 21 | Native | `wrong_answer` | 8 | 1 | 53.1 s | $0.101 | 197,696 | 33 | 32 | 0 |
| 21 | Test build | `wrong_answer` | 9 | 0 | 26.7 s | $0.045 | 111,942 | 8 | 0 | 7 |
| 21 | rc.9 | `wrong_answer` | 0 | 1 | 38.9 s | $0.062 | 180,163 | 12 | 3 | 8 |
| 2 | Test build | `wrong_answer` | 0 | 1 | 12.7 s | $0.021 | 46,100 | 6 | 0 | 5 |
| 2 | rc.9 | `wrong_answer` | 0 | 1 | 37.0 s | $0.069 | 206,315 | 13 | 3 | 8 |
| 2 | Native | `wrong_answer` | 9 | 1 | 35.9 s | $0.076 | 137,444 | 23 | 22 | 0 |
| 26 | rc.9 | `wrong_answer` | 0 | 1 | 22.1 s | $0.037 | 88,555 | 7 | 0 | 6 |
| 26 | Native | `wrong_answer` | 9 | 0 | 65.7 s | $0.157 | 707,679 | 35 | 34 | 0 |
| 26 | Test build | `pass` | 10 | 0 | 26.6 s | $0.045 | 109,990 | 8 | 0 | 6 |
| 0 | Native | `wrong_answer` | 9 | 0 | 70.9 s | $0.154 | 665,738 | 31 | 30 | 0 |
| 0 | Test build | `pass` | 10 | 0 | 24.1 s | $0.039 | 92,267 | 7 | 0 | 6 |
| 0 | rc.9 | `wrong_answer` | 0 | 1 | 26.0 s | $0.048 | 143,736 | 10 | 3 | 6 |
| 19 | Test build | `wrong_answer` | 0 | 1 | 24.7 s | $0.037 | 107,990 | 8 | 1 | 6 |
| 19 | rc.9 | `pass` | 10 | 0 | 29.0 s | $0.064 | 176,690 | 11 | 0 | 10 |
| 19 | Native | `pass` | 10 | 0 | 44.3 s | $0.132 | 323,549 | 25 | 24 | 0 |
| 17 | rc.9 | `pass` | 10 | 0 | 76.7 s | $0.244 | 1,240,280 | 35 | 33 | 1 |
| 17 | Native | `wrong_answer` | 9 | 0 | 77.0 s | $0.157 | 668,015 | 33 | 32 | 0 |
| 17 | Test build | `pass` | 10 | 0 | 33.5 s | $0.049 | 91,698 | 9 | 0 | 7 |
| 12 | Native | `pass` | 10 | 0 | 66.4 s | $0.142 | 538,045 | 25 | 24 | 0 |
| 12 | Test build | `pass` | 10 | 0 | 22.1 s | $0.038 | 68,109 | 8 | 0 | 7 |
| 12 | rc.9 | `wrong_answer` | 0 | 1 | 12.4 s | $0.030 | 50,820 | 5 | 0 | 4 |
| 15 | Test build | `wrong_answer` | 0 | 1 | 22.1 s | $0.038 | 104,555 | 8 | 1 | 6 |
| 15 | rc.9 | `wrong_answer` | 0 | 1 | 24.7 s | $0.040 | 109,030 | 8 | 1 | 6 |
| 15 | Native | `wrong_answer` | 0 | 1 | 24.5 s | $0.049 | 86,814 | 7 | 6 | 0 |
| 25 | rc.9 | `pass` | 10 | 0 | 70.3 s | $0.190 | 879,677 | 31 | 29 | 1 |
| 25 | Native | `pass` | 10 | 0 | 55.0 s | $0.119 | 170,836 | 29 | 28 | 0 |
| 25 | Test build | `pass` | 10 | 0 | 23.0 s | $0.039 | 92,075 | 7 | 0 | 6 |
| 27 | Native | `pass` | 10 | 0 | 55.7 s | $0.125 | 377,564 | 28 | 27 | 0 |
| 27 | Test build | `wrong_answer` | 0 | 1 | 15.5 s | $0.025 | 57,914 | 6 | 0 | 5 |
| 27 | rc.9 | `wrong_answer` | 0 | 1 | 25.8 s | $0.047 | 140,734 | 10 | 0 | 9 |
| 10 | Test build | `wrong_answer` | 0 | 1 | 28.6 s | $0.044 | 126,334 | 9 | 0 | 8 |
| 10 | rc.9 | `wrong_answer` | 0 | 1 | 29.9 s | $0.046 | 140,763 | 10 | 2 | 7 |
| 10 | Native | `wrong_answer` | 0 | 1 | 27.7 s | $0.057 | 153,645 | 11 | 10 | 0 |
| 22 | rc.9 | `pass` | 10 | 0 | 29.7 s | $0.068 | 219,124 | 14 | 0 | 12 |
| 22 | Native | `pass` | 10 | 0 | 44.1 s | $0.136 | 338,813 | 21 | 20 | 0 |
| 22 | Test build | `pass` | 10 | 0 | 27.0 s | $0.062 | 169,848 | 14 | 1 | 11 |
| 28 | Native | `pass` | 10 | 0 | 50.7 s | $0.113 | 247,319 | 23 | 22 | 0 |
| 28 | Test build | `wrong_answer` | 0 | 1 | 24.3 s | $0.044 | 110,814 | 8 | 0 | 7 |
| 28 | rc.9 | `pass` | 10 | 0 | 21.8 s | $0.041 | 124,639 | 10 | 0 | 8 |
| 23 | Test build | `wrong_answer` | 0 | 1 | 25.0 s | $0.047 | 144,896 | 10 | 2 | 6 |
| 23 | rc.9 | `pass` | 10 | 0 | 18.6 s | $0.039 | 100,859 | 8 | 0 | 7 |
| 23 | Native | `pass` | 10 | 0 | 89.6 s | $0.235 | 1,197,535 | 44 | 43 | 0 |
| 5 | rc.9 | `wrong_answer` | 0 | 1 | 27.4 s | $0.062 | 148,692 | 10 | 3 | 6 |
| 5 | Native | `wrong_answer` | 0 | 1 | 25.9 s | $0.048 | 114,660 | 9 | 8 | 0 |
| 5 | Test build | `wrong_answer` | 0 | 1 | 31.7 s | $0.059 | 195,475 | 13 | 4 | 8 |
| 14 | Native | `wrong_answer` | 9 | 1 | 99.1 s | $0.184 | 583,971 | 38 | 37 | 0 |
| 14 | Test build | `wrong_answer` | 0 | 1 | 23.1 s | $0.036 | 78,893 | 6 | 0 | 5 |
| 14 | rc.9 | `pass` | 10 | 0 | 31.6 s | $0.077 | 261,444 | 16 | 0 | 14 |
| 9 | Test build | `wrong_answer` | 0 | 1 | 23.5 s | $0.037 | 93,668 | 7 | 0 | 6 |
| 9 | rc.9 | `wrong_answer` | 0 | 1 | 21.7 s | $0.033 | 90,547 | 7 | 0 | 5 |
| 9 | Native | `wrong_answer` | 9 | 0 | 75.8 s | $0.158 | 685,688 | 31 | 30 | 0 |
| 16 | rc.9 | `wrong_answer` | 0 | 1 | 16.5 s | $0.026 | 71,924 | 6 | 0 | 5 |
| 16 | Native | `wrong_answer` | 9 | 1 | 78.5 s | $0.164 | 746,568 | 37 | 36 | 0 |
| 16 | Test build | `wrong_answer` | 0 | 1 | 22.8 s | $0.037 | 107,353 | 8 | 0 | 7 |
| 18 | Native | `wrong_answer` | 9 | 0 | 77.6 s | $0.259 | 1,261,856 | 34 | 33 | 0 |
| 18 | Test build | `pass` | 10 | 0 | 24.1 s | $0.049 | 137,982 | 10 | 4 | 5 |
| 18 | rc.9 | `wrong_answer` | 0 | 1 | 23.7 s | $0.039 | 126,720 | 10 | 2 | 7 |
| 1 | Test build | `pass` | 10 | 0 | 24.6 s | $0.062 | 163,617 | 17 | 2 | 13 |
| 1 | rc.9 | `wrong_answer` | 0 | 1 | 26.9 s | $0.042 | 111,255 | 8 | 2 | 5 |
| 1 | Native | `pass` | 10 | 0 | 88.0 s | $0.144 | 155,772 | 25 | 24 | 0 |
| 13 | rc.9 | `wrong_answer` | 0 | 1 | 23.5 s | $0.040 | 106,083 | 8 | 0 | 7 |
| 13 | Native | `pass` | 10 | 0 | 60.3 s | $0.138 | 518,725 | 24 | 23 | 0 |
| 13 | Test build | `pass` | 10 | 0 | 22.6 s | $0.039 | 92,795 | 7 | 0 | 6 |
| 20 | Native | `pass` | 10 | 0 | 43.9 s | $0.150 | 360,146 | 22 | 21 | 0 |
| 20 | Test build | `pass` | 10 | 0 | 43.3 s | $0.082 | 269,603 | 16 | 13 | 2 |
| 20 | rc.9 | `pass` | 10 | 0 | 21.7 s | $0.043 | 96,339 | 7 | 0 | 6 |
| 11 | Test build | `pass` | 10 | 0 | 25.8 s | $0.042 | 105,636 | 8 | 0 | 7 |
| 11 | rc.9 | `wrong_answer` | 0 | 1 | 26.1 s | $0.041 | 121,568 | 9 | 0 | 8 |
| 11 | Native | `pass` | 10 | 0 | 64.5 s | $0.201 | 937,682 | 29 | 28 | 0 |
| 8 | rc.9 | `pass` | 10 | 0 | 29.0 s | $0.046 | 106,688 | 14 | 7 | 6 |
| 8 | Native | `wrong_answer` | 9 | 1 | 42.7 s | $0.084 | 119,939 | 23 | 22 | 0 |
| 8 | Test build | `pass` | 10 | 0 | 39.7 s | $0.070 | 212,342 | 14 | 2 | 10 |
| 6 | Native | `pass` | 10 | 0 | 52.5 s | $0.164 | 482,464 | 18 | 17 | 0 |
| 6 | Test build | `pass` | 10 | 0 | 19.7 s | $0.041 | 99,075 | 7 | 4 | 2 |
| 6 | rc.9 | `pass` | 10 | 0 | 24.8 s | $0.045 | 117,809 | 9 | 3 | 5 |
| 4 | Test build | `wrong_answer` | 0 | 1 | 41.5 s | $0.076 | 272,313 | 17 | 3 | 12 |
| 4 | rc.9 | `pass` | 10 | 0 | 25.8 s | $0.042 | 92,027 | 7 | 0 | 6 |
| 4 | Native | `pass` | 10 | 0 | 38.6 s | $0.133 | 194,932 | 21 | 20 | 0 |
| 3 | rc.9 | `pass` | 10 | 0 | 21.2 s | $0.040 | 101,496 | 8 | 3 | 4 |
| 3 | Native | `wrong_answer` | 0 | 1 | 20.5 s | $0.038 | 105,325 | 9 | 8 | 0 |
| 3 | Test build | `wrong_answer` | 0 | 1 | 20.4 s | $0.034 | 88,582 | 7 | 0 | 6 |
