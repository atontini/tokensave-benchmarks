# Impact question in ripgrep with 8.0.0-rc.9, 40 pairs, 2026-12-28

Does TokenSave lead to more wrong answers in `ripgrep-loop-error-impact` (Refs #52, #107)? The
[run of 27 December](../2026-12-27-ripgrep-impact-rc9) left a warning: 10 of 20 answers were correct with TokenSave and 17
of 20 without, with p 0.065. This run tests that warning with twice as many pairs. The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/52#issuecomment-8153625312) was posted before it.

One variant of an error type gains a third named field. The agent lists every function that would have to be edited: five, in
two crates. Only the exact set passes.

## Result

**The warning is not confirmed by the planned test, but it is not removed either.** TokenSave passed 25 of 40 trials and native
tools 34 of 40, with an exact McNemar p of 0.064. The planned threshold was 0.05.

**TokenSave cost 13% more here,** with an interval from 1% to 26% more.

| Compared with native tools, paired by repetition | Result |
|---|---:|
| **Passes** | **25 and 34 of 40.** Only native passed in 14 pairs, only TokenSave in 5, exact McNemar p 0.064 |
| **Cost ratio** | **1.13** (1.01 to 1.26) |
| Ratio of input tokens | 1.35 (1.13 to 1.61) |
| Ratio of output tokens | 1.09 (0.99 to 1.20) |
| Ratio of agent time | 1.13 (1.02 to 1.25) |
| Ratio of agent time and index preparation | 1.14 (1.03 to 1.26) |
| Ratio of turns | 1.27 (1.12 to 1.44) |

The ratios are geometric means with a 95% t interval on their logarithms, over all 40 pairs.

| | Native tools | TokenSave and rules |
|---|---:|---:|
| Passed | 34 of 40 | 25 of 40 |
| Used TokenSave | n/a | 40 of 40 |
| Estimated cost, all trials | $5.52 | $6.21 |
| Cost per pass | $0.162 | $0.248 |
| Median input tokens | 440,815 | 563,275 |
| Median agent time | 77.4 s | 86.6 s |
| Median native retrieval calls | 19 | 14 |
| Median TokenSave calls | n/a | 8.5 |
| Median turns | 20 | 25 |
| Failed tool calls, all trials | 64 | 22 |

## How to read the number of correct answers

- **The decision was fixed before the run:** this run decides alone, by the exact McNemar test. By that rule, no difference is
  shown.
- **It is a close result.** The difference is 22.5 percentage points against TokenSave. A rough 95% interval, which was not
  planned, goes from 43 to 2 points less. It leaves out zero, while the exact test does not reach its threshold. Fisher's exact test, which
  ignores the pairs and was not planned either, gives p 0.041.
- **All three runs of this task point the same way.** They are not pooled, and the release and the sandbox changed after the first:

| Run | Native tools | TokenSave and rules | Cost ratio |
|---|---:|---:|---:|
| [22 December](../2026-12-22-ripgrep-loop-error-impact-20) | 18 of 20 | 16 of 20 | 1.06 (0.89 to 1.26) |
| [27 December](../2026-12-27-ripgrep-impact-rc9) | 17 of 20 | 10 of 20 | 1.02 (0.88 to 1.18) |
| This run | 34 of 40 | 25 of 40 | 1.13 (1.01 to 1.26) |

Only this run shows a higher cost. The plan named the cost as an additional result, not as the main question.

**For a release decision, a disadvantage on this question should be treated as possible,** although no single run shows it. The
other impact question, [`helix-field-impact`](../2026-12-27-helix-field-impact-rc9), did not show one: 9 of 20 with TokenSave
and 8 of 20 without.

## Why trials failed

| Reason | Native tools | TokenSave and rules |
|---|---:|---:|
| Missed only `crates/ignore/src/lib.rs::fmt` | 5 | 14 |
| Missed only another function | 1 | 1 |
| **Failed** | **6** | **15** |

No answer named a wrong function. `fmt` prints the error and names both existing fields in a pattern, so a third field would
break it.

**The cause is not known.** The records hold the size of each result, but no arguments, text or answers. These checks were made
after the results were known:

- **The default limit of the literal search does not explain it.** With that limit of 10, a search for `Loop {` leaves out the line in
  `fmt`. No trial of this run has a result with the size of that list (1,366 bytes).
- **Agents failed with the complete list too.** 12 trials have a result with the size of a list that contains the line
  (1,423, 1,459 or 1,559 bytes). Eight passed and four failed. Of the other 28, 17 passed and 11 failed. These can have seen
  the line in another way, for example with `Grep`.
- **TokenSave was mostly used to read and search, not for the graph:** 234 reads, 138 searches, 36 context calls, 4 status
  calls and one call for callers.
- **Failed trials were longer,** with 29.3 turns on average, against 23.7 in passed ones.

### A clear difference: who read the whole file

`crates/ignore/src/lib.rs` holds `fmt` and two of the other four functions. A native `Read` of the whole file gives exactly
20,254 bytes. Trials with such a result:

| Run | Native tools | TokenSave and rules |
|---|---:|---:|
| 22 December | 20 of 20 | 10 of 20 |
| 27 December | 20 of 20 | 0 of 20 |
| This run | 39 of 40 | 6 of 40 |

No trial read the whole file at once with `tokensave_read` either. With TokenSave, the agents mostly read parts of it.

**An idea, not a finding:** an agent that sees only one line of `fmt` in a list may not check whether its pattern breaks.

- **For it:** no agent with TokenSave read the whole file on 27 December, the run with the worst result.
- **Against it:** within the TokenSave setup, the link is weak. In this run, 4 of 6 trials with a whole read passed and 21 of 34
  without one. Native agents also missed `fmt` in 5 trials after reading the whole file.

A test would have to change only this. A [first attempt](../2026-12-28-ripgrep-impact-rules-rc9) with a rule to read all of a
function before leaving it out did not help: 23 of 40 trials passed with it and 32 of 40 with the installed rules (p 0.093).

## Limits

- One question, one repository and one model. The agents could not compile the code.
- **Power:** 40 pairs find a difference as large as on 27 December in about 84% of cases. The difference was smaller this time.
- **One setting differs from 27 December:** the limit was 80 turns instead of 40. No trial used more than 44. On
  27 December, one native trial had failed at the old limit.
- Costs are Claude Code's estimates. No other benchmarks, builds or tests were started on the computer during the trials.
- This run does not replace the one of 27 December in the [mix of eight tasks](../../AGGREGATE.md).

## Setup

- **Runner:** debug build of `92a83f9`, SHA-256
  `a3f9be745ea6cded3871d61ac580bfce33a57c6e11787c8553293721acba1b88`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **ripgrep:** `13e024427a291fc90c1d7310d00b5f6218fe3aef`
- **Prompt:** the same as on 27 December, SHA-256
  `645edef03735cc2572cf006c33756de8401e02f8b783e10ebc56143f2aeba9af`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 80 turns and $0.45 for each trial. No trial cost more than $0.26
- **Charged against the limits:** $12.15, of at most $36.45. There was no calibration, as planned

```sh
tokensave-bench agent run --task ripgrep-loop-error-impact --arms baseline,tokensave_guided \
  --repetitions 40 --max-turns 80 --trial-budget-cents 45 --total-budget-cents 3645 --seed 949 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Missing | Agent time | Cost | Input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---|---:|---:|---:|---:|---:|---:|
| 6 | TokenSave | `pass` | none | 86.2 s | $0.173 | 614,470 | 26 | 18 | 7 |
| 6 | Native | `pass` | none | 80.4 s | $0.140 | 475,074 | 23 | 22 | 0 |
| 11 | Native | `pass` | none | 86.3 s | $0.148 | 529,802 | 25 | 24 | 0 |
| 11 | TokenSave | `pass` | none | 68.0 s | $0.106 | 362,376 | 19 | 0 | 17 |
| 38 | TokenSave | `wrong_answer` | `fmt` | 107.6 s | $0.179 | 763,692 | 34 | 20 | 13 |
| 38 | Native | `pass` | none | 104.6 s | $0.143 | 465,043 | 20 | 19 | 0 |
| 15 | Native | `pass` | none | 91.5 s | $0.165 | 638,927 | 26 | 25 | 0 |
| 15 | TokenSave | `pass` | none | 78.0 s | $0.110 | 324,148 | 17 | 11 | 5 |
| 37 | TokenSave | `wrong_answer` | `fmt` | 91.0 s | $0.159 | 599,542 | 24 | 18 | 5 |
| 37 | Native | `pass` | none | 50.9 s | $0.094 | 248,710 | 13 | 12 | 0 |
| 25 | Native | `wrong_answer` | `check_symlink_loop` | 53.5 s | $0.095 | 233,751 | 14 | 13 | 0 |
| 25 | TokenSave | `pass` | none | 90.1 s | $0.152 | 562,225 | 25 | 4 | 19 |
| 19 | TokenSave | `wrong_answer` | `fmt` | 124.6 s | $0.236 | 1,179,663 | 44 | 28 | 14 |
| 19 | Native | `wrong_answer` | `fmt` | 98.0 s | $0.202 | 979,048 | 39 | 38 | 0 |
| 22 | Native | `pass` | none | 71.9 s | $0.240 | 818,172 | 17 | 16 | 0 |
| 22 | TokenSave | `wrong_answer` | `fmt` | 101.8 s | $0.186 | 704,834 | 25 | 18 | 6 |
| 8 | TokenSave | `wrong_answer` | `fmt` | 90.6 s | $0.162 | 681,453 | 30 | 4 | 24 |
| 8 | Native | `pass` | none | 71.2 s | $0.109 | 324,985 | 18 | 17 | 0 |
| 26 | Native | `pass` | none | 135.1 s | $0.224 | 941,687 | 36 | 35 | 0 |
| 26 | TokenSave | `pass` | none | 101.8 s | $0.160 | 556,646 | 25 | 20 | 4 |
| 0 | TokenSave | `wrong_answer` | `fmt` | 86.6 s | $0.130 | 471,939 | 24 | 8 | 14 |
| 0 | Native | `pass` | none | 82.5 s | $0.125 | 391,373 | 21 | 20 | 0 |
| 39 | Native | `pass` | none | 71.9 s | $0.111 | 277,736 | 14 | 13 | 0 |
| 39 | TokenSave | `pass` | none | 83.1 s | $0.140 | 558,925 | 25 | 7 | 16 |
| 35 | TokenSave | `wrong_answer` | `fmt` | 91.3 s | $0.150 | 613,050 | 27 | 23 | 3 |
| 35 | Native | `pass` | none | 80.1 s | $0.123 | 371,444 | 19 | 18 | 0 |
| 18 | Native | `pass` | none | 75.6 s | $0.134 | 440,292 | 26 | 25 | 0 |
| 18 | TokenSave | `wrong_answer` | `fmt` | 77.0 s | $0.146 | 503,202 | 27 | 11 | 14 |
| 32 | TokenSave | `pass` | none | 147.4 s | $0.231 | 1,081,175 | 40 | 36 | 3 |
| 32 | Native | `pass` | none | 75.0 s | $0.120 | 320,788 | 16 | 15 | 0 |
| 21 | Native | `pass` | none | 58.4 s | $0.097 | 247,785 | 13 | 12 | 0 |
| 21 | TokenSave | `pass` | none | 86.5 s | $0.141 | 499,089 | 21 | 16 | 4 |
| 33 | TokenSave | `pass` | none | 69.8 s | $0.144 | 595,092 | 24 | 8 | 14 |
| 33 | Native | `pass` | none | 77.6 s | $0.129 | 348,422 | 17 | 16 | 0 |
| 31 | Native | `pass` | none | 81.7 s | $0.143 | 525,643 | 25 | 24 | 0 |
| 31 | TokenSave | `pass` | none | 110.4 s | $0.199 | 833,805 | 32 | 15 | 16 |
| 1 | TokenSave | `pass` | none | 85.1 s | $0.154 | 547,950 | 22 | 19 | 2 |
| 1 | Native | `pass` | none | 89.6 s | $0.148 | 512,671 | 24 | 23 | 0 |
| 17 | Native | `pass` | none | 116.5 s | $0.230 | 1,010,774 | 37 | 36 | 0 |
| 17 | TokenSave | `pass` | none | 61.7 s | $0.107 | 364,993 | 19 | 2 | 15 |
| 13 | TokenSave | `pass` | none | 52.2 s | $0.080 | 224,356 | 14 | 9 | 4 |
| 13 | Native | `pass` | none | 59.9 s | $0.106 | 252,839 | 12 | 11 | 0 |
| 7 | Native | `pass` | none | 52.1 s | $0.093 | 213,814 | 13 | 12 | 0 |
| 7 | TokenSave | `pass` | none | 76.1 s | $0.145 | 542,905 | 21 | 15 | 5 |
| 2 | TokenSave | `wrong_answer` | `escape_error` | 117.8 s | $0.203 | 902,323 | 35 | 31 | 3 |
| 2 | Native | `pass` | none | 77.0 s | $0.136 | 441,337 | 20 | 19 | 0 |
| 29 | Native | `wrong_answer` | `fmt` | 87.1 s | $0.143 | 513,309 | 24 | 23 | 0 |
| 29 | TokenSave | `pass` | none | 64.5 s | $0.123 | 367,632 | 22 | 2 | 18 |
| 20 | TokenSave | `wrong_answer` | `fmt` | 88.0 s | $0.155 | 594,935 | 25 | 13 | 11 |
| 20 | Native | `pass` | none | 62.2 s | $0.125 | 396,081 | 18 | 17 | 0 |
| 36 | Native | `pass` | none | 90.5 s | $0.164 | 611,926 | 25 | 24 | 0 |
| 36 | TokenSave | `wrong_answer` | `fmt` | 103.6 s | $0.174 | 687,013 | 31 | 22 | 8 |
| 27 | TokenSave | `pass` | none | 68.9 s | $0.126 | 422,275 | 21 | 16 | 4 |
| 27 | Native | `pass` | none | 95.3 s | $0.135 | 345,201 | 16 | 15 | 0 |
| 4 | Native | `pass` | none | 77.2 s | $0.107 | 231,126 | 12 | 11 | 0 |
| 4 | TokenSave | `pass` | none | 73.9 s | $0.128 | 307,368 | 13 | 9 | 3 |
| 14 | TokenSave | `pass` | none | 132.1 s | $0.256 | 1,235,169 | 44 | 20 | 22 |
| 14 | Native | `wrong_answer` | `fmt` | 58.0 s | $0.112 | 404,941 | 19 | 18 | 0 |
| 24 | Native | `pass` | none | 58.7 s | $0.086 | 171,349 | 10 | 9 | 0 |
| 24 | TokenSave | `wrong_answer` | `fmt` | 98.7 s | $0.175 | 768,967 | 33 | 11 | 20 |
| 16 | TokenSave | `wrong_answer` | `fmt` | 68.8 s | $0.126 | 511,942 | 22 | 15 | 6 |
| 16 | Native | `pass` | none | 61.0 s | $0.097 | 240,376 | 13 | 12 | 0 |
| 5 | Native | `wrong_answer` | `fmt` | 76.9 s | $0.160 | 599,308 | 26 | 25 | 0 |
| 5 | TokenSave | `pass` | none | 115.3 s | $0.194 | 857,687 | 34 | 28 | 5 |
| 10 | TokenSave | `pass` | none | 93.8 s | $0.141 | 366,386 | 18 | 12 | 5 |
| 10 | Native | `pass` | none | 84.1 s | $0.140 | 509,202 | 22 | 21 | 0 |
| 34 | Native | `pass` | none | 84.7 s | $0.139 | 460,281 | 23 | 22 | 0 |
| 34 | TokenSave | `pass` | none | 117.9 s | $0.193 | 774,301 | 30 | 25 | 4 |
| 9 | TokenSave | `wrong_answer` | `fmt` | 90.3 s | $0.174 | 776,510 | 31 | 9 | 20 |
| 9 | Native | `pass` | none | 66.9 s | $0.113 | 302,917 | 17 | 16 | 0 |
| 30 | Native | `pass` | none | 92.3 s | $0.194 | 795,030 | 30 | 29 | 0 |
| 30 | TokenSave | `pass` | none | 69.9 s | $0.131 | 387,023 | 17 | 13 | 3 |
| 23 | TokenSave | `pass` | none | 68.9 s | $0.115 | 375,266 | 19 | 3 | 14 |
| 23 | Native | `wrong_answer` | `fmt` | 90.3 s | $0.149 | 485,050 | 22 | 21 | 0 |
| 28 | Native | `pass` | none | 74.5 s | $0.139 | 445,441 | 20 | 19 | 0 |
| 28 | TokenSave | `pass` | none | 63.2 s | $0.113 | 391,175 | 20 | 2 | 16 |
| 12 | TokenSave | `wrong_answer` | `fmt` | 77.8 s | $0.143 | 600,132 | 28 | 8 | 18 |
| 12 | Native | `pass` | none | 96.4 s | $0.150 | 519,006 | 23 | 22 | 0 |
| 3 | Native | `pass` | none | 64.4 s | $0.109 | 290,884 | 15 | 14 | 0 |
| 3 | TokenSave | `pass` | none | 85.9 s | $0.150 | 564,324 | 25 | 15 | 9 |
