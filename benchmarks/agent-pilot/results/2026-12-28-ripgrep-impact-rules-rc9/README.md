# One more rule for the ripgrep impact question, 8.0.0-rc.9, 40 pairs, 2026-12-28

Does one more rule prevent the function that agents miss in `ripgrep-loop-error-impact` (Refs #52)? In the
[run before](../2026-12-28-ripgrep-impact-rc9), 14 of 15 wrong answers with TokenSave missed `fmt`. The agents had mostly read
parts of its file, and the installed rules ask them to read line ranges. The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/52#issuecomment-8160499313) was posted before this run.

Both setups use TokenSave 8.0.0-rc.9. They differ only in this added rule ([complete text](candidate-rules.md)):

> When you list what a change affects, read each function that may be affected completely before you leave it out. A matching
> line is not enough.

## Result

**The added rule did not help.** 23 of 40 trials passed with it and 32 of 40 with the installed rules. By the planned test
this is not a shown difference (exact McNemar p 0.093), but it points against the rule. **The rule is not proposed for
TokenSave.**

| Added rule compared with the installed rules, paired by repetition | Result |
|---|---:|
| **Passes** | **23 and 32 of 40.** Only the installed rules passed in 16 pairs, only the added rule in 7, exact McNemar p 0.093 |
| Cost ratio | 0.94 (0.85 to 1.03) |
| Ratio of input tokens | 0.94 (0.79 to 1.11) |
| Ratio of agent time | 0.96 (0.88 to 1.04) |
| Ratio of agent time and index preparation | 0.96 (0.88 to 1.04) |

The ratios are geometric means with a 95% t interval on their logarithms, over all 40 pairs.

| | Installed rules | With the added rule |
|---|---:|---:|
| Passed | 32 of 40 | 23 of 40 |
| Wrong answers that missed only `fmt` | 8 of 8 | 17 of 17 |
| Trials with a whole read of `crates/ignore/src/lib.rs` | 4 of 40 | 1 of 40 |
| Estimated cost, all trials | $6.41 | $5.98 |
| Cost per pass | $0.200 | $0.260 |
| Median turns | 27 | 24 |
| Median native retrieval calls | 12 | 9 |
| Median TokenSave calls | 12 | 15 |
| Failed tool calls, all trials | 28 | 23 |

## What this says about the idea

- **There is no sign that the rule changed how agents read.** In total they did not clearly read more (21,768 bytes per trial on average
  instead of 23,402, paired ratio 0.98, 0.83 to 1.16, calculated after the results were known). Whole reads of the file stayed
  rare, and agents did not work longer. The records do not show which functions they read completely.
- **So it stays open** whether reading `fmt` completely, or the whole file, would help.
- **The cause of the missed function is still unknown.**

## The same setup varies a lot between runs

TokenSave with its installed rules passed 25 of 40 trials a few hours earlier and 32 of 40 here, with the same program,
task, prompt and limits. The runs are not pooled, and this run has no native setup. So the warning of the earlier runs is
neither confirmed nor removed by it. A difference of this size between two runs can be
chance (Fisher p 0.14, not planned).

## Limits

- One question, one repository and one model.
- The rule was written after seeing the mistakes of this task. That should have favoured it.
- One wording was tested. Another one could work differently.
- Costs are Claude Code's estimates. No other benchmarks, builds or tests were started on the computer during the trials.

## Setup

- **Runner:** debug build of `92a83f9`, SHA-256
  `a3f9be745ea6cded3871d61ac580bfce33a57c6e11787c8553293721acba1b88`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Rules:** installed, 1,494 bytes, SHA-256 `36fad12b39b2ae408653a87e8f571dc5ec341ada37e3fa357d46836dcacfe734`. With the added
  rule, 1,640 bytes, SHA-256 `83830a0878f5276806a7c78d9954e9ebd0b7574bd9c1b7d0b94b9de13d539503`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **ripgrep:** `13e024427a291fc90c1d7310d00b5f6218fe3aef`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 80 turns and $0.45 for each trial. No trial used more than 42 turns or $0.28
- **Calibration:** [one repetition](calibration.jsonl), not pooled. Both trials passed, for $0.114 and $0.158
- **Charged against the limits:** $12.79 for the main run and $0.29 for the calibration, together $13.08, of at most $37.80

```sh
tokensave-bench agent run --task ripgrep-loop-error-impact --compare-rules candidate-rules.md \
  --repetitions 40 --max-turns 80 --trial-budget-cents 45 --total-budget-cents 3645 --seed 950 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Rules | Outcome | Missing | Agent time | Cost | Input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---|---:|---:|---:|---:|---:|---:|
| 36 | Installed | `pass` | none | 77.3 s | $0.168 | 647,078 | 29 | 5 | 22 |
| 36 | Added rule | `pass` | none | 75.1 s | $0.153 | 673,845 | 31 | 5 | 24 |
| 20 | Added rule | `pass` | none | 66.5 s | $0.127 | 411,164 | 19 | 4 | 13 |
| 20 | Installed | `pass` | none | 66.8 s | $0.169 | 760,891 | 29 | 8 | 19 |
| 38 | Installed | `pass` | none | 91.8 s | $0.176 | 683,171 | 27 | 23 | 3 |
| 38 | Added rule | `wrong_answer` | `fmt` | 78.5 s | $0.146 | 577,714 | 27 | 22 | 4 |
| 10 | Added rule | `pass` | none | 57.0 s | $0.112 | 384,744 | 19 | 4 | 13 |
| 10 | Installed | `pass` | none | 70.5 s | $0.145 | 624,621 | 27 | 5 | 20 |
| 23 | Installed | `pass` | none | 64.0 s | $0.146 | 420,536 | 16 | 12 | 3 |
| 23 | Added rule | `wrong_answer` | `fmt` | 127.5 s | $0.249 | 1,129,016 | 39 | 19 | 18 |
| 32 | Added rule | `pass` | none | 92.4 s | $0.175 | 704,718 | 28 | 6 | 20 |
| 32 | Installed | `wrong_answer` | `fmt` | 97.8 s | $0.170 | 669,680 | 30 | 26 | 3 |
| 27 | Installed | `pass` | none | 107.3 s | $0.204 | 843,063 | 33 | 12 | 19 |
| 27 | Added rule | `pass` | none | 87.8 s | $0.146 | 495,972 | 23 | 6 | 15 |
| 34 | Added rule | `pass` | none | 76.8 s | $0.139 | 507,172 | 23 | 15 | 7 |
| 34 | Installed | `wrong_answer` | `fmt` | 87.7 s | $0.178 | 800,179 | 33 | 7 | 24 |
| 35 | Installed | `pass` | none | 52.3 s | $0.097 | 304,800 | 15 | 3 | 10 |
| 35 | Added rule | `pass` | none | 67.4 s | $0.131 | 528,316 | 24 | 2 | 20 |
| 31 | Added rule | `wrong_answer` | `fmt` | 86.2 s | $0.164 | 767,801 | 34 | 30 | 3 |
| 31 | Installed | `pass` | none | 76.4 s | $0.127 | 432,525 | 23 | 8 | 14 |
| 28 | Installed | `wrong_answer` | `fmt` | 88.7 s | $0.134 | 315,494 | 15 | 11 | 3 |
| 28 | Added rule | `pass` | none | 92.0 s | $0.165 | 629,298 | 27 | 22 | 3 |
| 25 | Added rule | `wrong_answer` | `fmt` | 102.5 s | $0.156 | 509,147 | 24 | 14 | 9 |
| 25 | Installed | `pass` | none | 79.1 s | $0.164 | 725,564 | 31 | 2 | 27 |
| 13 | Installed | `pass` | none | 75.2 s | $0.125 | 420,979 | 24 | 12 | 10 |
| 13 | Added rule | `wrong_answer` | `fmt` | 75.4 s | $0.155 | 595,687 | 26 | 6 | 18 |
| 11 | Added rule | `pass` | none | 77.8 s | $0.147 | 503,693 | 20 | 16 | 3 |
| 11 | Installed | `pass` | none | 94.2 s | $0.191 | 866,070 | 34 | 16 | 16 |
| 22 | Installed | `pass` | none | 82.7 s | $0.124 | 368,477 | 16 | 11 | 4 |
| 22 | Added rule | `wrong_answer` | `fmt` | 85.9 s | $0.168 | 740,286 | 30 | 24 | 5 |
| 1 | Added rule | `pass` | none | 63.5 s | $0.122 | 492,933 | 23 | 20 | 2 |
| 1 | Installed | `pass` | none | 114.5 s | $0.219 | 968,609 | 36 | 13 | 21 |
| 33 | Installed | `pass` | none | 69.4 s | $0.131 | 495,597 | 23 | 18 | 4 |
| 33 | Added rule | `wrong_answer` | `fmt` | 48.8 s | $0.098 | 376,721 | 20 | 2 | 16 |
| 21 | Added rule | `pass` | none | 71.7 s | $0.115 | 353,720 | 18 | 14 | 3 |
| 21 | Installed | `pass` | none | 86.6 s | $0.168 | 729,971 | 31 | 11 | 18 |
| 4 | Installed | `pass` | none | 57.6 s | $0.097 | 317,567 | 18 | 0 | 16 |
| 4 | Added rule | `pass` | none | 69.0 s | $0.131 | 491,889 | 23 | 5 | 16 |
| 3 | Added rule | `pass` | none | 62.6 s | $0.116 | 425,937 | 21 | 2 | 17 |
| 3 | Installed | `wrong_answer` | `fmt` | 118.0 s | $0.223 | 1,033,133 | 37 | 33 | 3 |
| 18 | Installed | `pass` | none | 72.8 s | $0.150 | 524,531 | 24 | 3 | 19 |
| 18 | Added rule | `pass` | none | 72.6 s | $0.131 | 429,501 | 20 | 3 | 15 |
| 7 | Added rule | `wrong_answer` | `fmt` | 77.7 s | $0.136 | 496,065 | 23 | 7 | 14 |
| 7 | Installed | `pass` | none | 65.5 s | $0.163 | 666,585 | 27 | 10 | 15 |
| 8 | Installed | `pass` | none | 91.1 s | $0.198 | 832,505 | 29 | 24 | 4 |
| 8 | Added rule | `wrong_answer` | `fmt` | 173.3 s | $0.276 | 1,114,889 | 38 | 34 | 3 |
| 5 | Added rule | `wrong_answer` | `fmt` | 101.8 s | $0.150 | 433,191 | 25 | 21 | 3 |
| 5 | Installed | `pass` | none | 92.8 s | $0.196 | 875,185 | 34 | 10 | 22 |
| 30 | Installed | `wrong_answer` | `fmt` | 74.3 s | $0.165 | 733,455 | 31 | 10 | 19 |
| 30 | Added rule | `pass` | none | 89.0 s | $0.160 | 730,274 | 34 | 10 | 22 |
| 24 | Added rule | `pass` | none | 76.4 s | $0.161 | 586,551 | 24 | 4 | 18 |
| 24 | Installed | `pass` | none | 69.2 s | $0.139 | 467,242 | 19 | 14 | 4 |
| 12 | Installed | `wrong_answer` | `fmt` | 82.4 s | $0.140 | 429,962 | 20 | 16 | 3 |
| 12 | Added rule | `pass` | none | 61.1 s | $0.113 | 334,526 | 17 | 12 | 4 |
| 17 | Added rule | `wrong_answer` | `fmt` | 74.1 s | $0.141 | 579,234 | 26 | 12 | 12 |
| 17 | Installed | `pass` | none | 91.4 s | $0.158 | 532,619 | 21 | 15 | 5 |
| 14 | Installed | `wrong_answer` | `fmt` | 92.8 s | $0.166 | 699,437 | 33 | 26 | 5 |
| 14 | Added rule | `pass` | none | 63.0 s | $0.132 | 474,458 | 23 | 4 | 17 |
| 26 | Added rule | `wrong_answer` | `fmt` | 74.5 s | $0.131 | 412,363 | 21 | 1 | 18 |
| 26 | Installed | `pass` | none | 85.9 s | $0.138 | 426,870 | 21 | 3 | 16 |
| 9 | Installed | `pass` | none | 86.2 s | $0.127 | 262,190 | 14 | 11 | 2 |
| 9 | Added rule | `pass` | none | 81.7 s | $0.151 | 563,080 | 24 | 5 | 17 |
| 29 | Added rule | `wrong_answer` | `fmt` | 82.9 s | $0.146 | 608,548 | 28 | 8 | 18 |
| 29 | Installed | `pass` | none | 92.8 s | $0.216 | 953,838 | 32 | 17 | 13 |
| 0 | Installed | `pass` | none | 84.9 s | $0.209 | 1,010,098 | 34 | 22 | 11 |
| 0 | Added rule | `pass` | none | 73.5 s | $0.122 | 356,889 | 17 | 12 | 4 |
| 37 | Added rule | `wrong_answer` | `fmt` | 61.1 s | $0.122 | 481,169 | 23 | 3 | 18 |
| 37 | Installed | `pass` | none | 72.3 s | $0.114 | 403,318 | 21 | 16 | 4 |
| 2 | Installed | `pass` | none | 87.8 s | $0.140 | 437,467 | 21 | 17 | 3 |
| 2 | Added rule | `pass` | none | 100.1 s | $0.186 | 592,206 | 29 | 24 | 4 |
| 6 | Added rule | `wrong_answer` | `fmt` | 83.8 s | $0.151 | 518,025 | 33 | 2 | 29 |
| 6 | Installed | `pass` | none | 117.9 s | $0.241 | 1,164,399 | 42 | 19 | 21 |
| 39 | Installed | `wrong_answer` | `fmt` | 86.4 s | $0.140 | 516,188 | 25 | 4 | 19 |
| 39 | Added rule | `wrong_answer` | `fmt` | 90.4 s | $0.189 | 892,777 | 36 | 16 | 18 |
| 16 | Added rule | `pass` | none | 67.5 s | $0.167 | 702,995 | 27 | 10 | 15 |
| 16 | Installed | `pass` | none | 72.8 s | $0.122 | 363,119 | 17 | 12 | 4 |
| 15 | Installed | `pass` | none | 101.9 s | $0.200 | 917,831 | 35 | 30 | 4 |
| 15 | Added rule | `wrong_answer` | `fmt` | 78.6 s | $0.139 | 545,422 | 26 | 21 | 4 |
| 19 | Added rule | `pass` | none | 87.0 s | $0.157 | 551,979 | 24 | 5 | 17 |
| 19 | Installed | `pass` | none | 71.8 s | $0.125 | 402,327 | 20 | 2 | 16 |
