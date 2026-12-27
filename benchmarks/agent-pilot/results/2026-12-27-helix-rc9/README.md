# Helix caller search with 8.0.0-rc.9, 20 repetitions, 2026-12-27

What does 8.0.0-rc.9 change on `helix-home-path-callers`, compared with rc.8 and with native tools?
This is the first run with rc.9 (Refs #104, #52). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8116156678)
was posted before any paid call.

## Result

- **rc.9 against rc.8, the deciding comparison: no difference in cost is shown.** The ratio is 0.98
  (95% interval 0.81 to 1.20). The interval still allows a saving of 19% or an increase of 20%.
- **The saving against native tools is confirmed.** rc.9 cost 0.46 times as much (0.40 to 0.53). The
  plan required an upper end below 0.90. It cost less in all 20 repetitions.
- **Correctness: no difference shown.** Each arm passed 19 of 20 trials, and each failed in a
  different repetition.
- **No `tokensave_read` call failed with rc.9** (0 of 62). With rc.8, 6 of 51 failed, in 5 trials.

| Paired by repetition | rc.9 / rc.8 | rc.9 / native | rc.8 / native |
|---|---:|---:|---:|
| **Cost** | **0.98** (0.81 to 1.20) | **0.46** (0.40 to 0.53) | 0.47 (0.40 to 0.56) |
| Total input tokens | 1.05 (0.75 to 1.46) | 0.32 (0.24 to 0.41) | 0.30 (0.23 to 0.40) |
| Output tokens | 0.93 (0.79 to 1.10) | 0.50 (0.43 to 0.58) | 0.53 (0.45 to 0.64) |
| Agent time | 0.98 (0.83 to 1.16) | 0.50 (0.42 to 0.59) | 0.51 (0.42 to 0.62) |
| Agent time and index preparation | 0.98 (0.85 to 1.14) | 0.58 (0.50 to 0.69) | 0.59 (0.50 to 0.71) |
| Lower cost in | 11 of 20 | 20 of 20 | 20 of 20 |

Ratios are geometric means over all 20 repetitions, with a t interval on their logarithms. No single
repetition decides a verdict: without any one of them, rc.9 / rc.8 stays between 0.95 and 1.03, and
rc.9 / native between 0.45 and 0.47.

| | Native tools | rc.9 | rc.8 |
|---|---:|---:|---:|
| Passed (all 7 callers, nothing else) | 19 of 20 | 19 of 20 | 19 of 20 |
| Used TokenSave | n/a | 20 of 20 | 20 of 20 |
| Estimated cost, all trials | $1.820 | $0.840 | $0.862 |
| Cost per pass | $0.096 | $0.044 | $0.045 |
| Cost of a trial | $0.050 to $0.152 | $0.026 to $0.067 | $0.024 to $0.066 |
| Median input tokens | 278,149 | 85,908 | 88,502 |
| of these, read from the cache | 258,148 | 73,058 | 72,780 |
| of these, written to the cache | 20,511 | 11,885 | 12,148 |
| Median output tokens | 4,237 | 1,970 | 2,187 |
| Median agent time | 40.4 s | 19.3 s | 19.8 s |
| Mean index preparation | n/a | 3.3 s | 3.2 s |
| Native retrieval calls, all trials | 281 | 0 | 2 |
| TokenSave calls, all trials | n/a | 117 | 102 |
| Input tokens of the first call | 6,727 to 6,729 | 9,625 to 9,629 | 9,626 to 9,629 |

The medians of the token types do not add up to the median of the total.

**Failures.** The native agent of repetition 12 found none of the 7 callers. The rc.9 agent of
repetition 14 and the rc.8 agent of repetition 2 named all 7 and one function too many. Neither had
read a file: both answered from the list of callers.

## Failed reads

rc.9 accepts `file_path`, `offset` and `limit`, the parameters of Claude Code's own `Read`
(tokensave-dev/tokensave-mcp#102). `tokensave_read` is one of the tools that Claude Code loads only
after a tool search, so an agent that skips the search does not know its parameters:

| Trials | rc.9 | rc.8 |
|---|---:|---:|
| Read before any tool search: trials with failed reads | 0 of 5 | 5 of 5 |
| Tool search before the first read: trials with failed reads | 0 of 11 | 0 of 10 |
| No read | 4 | 5 |

This is the pattern of the [earlier rc.8 runs](../2026-12-27-helix-isolated-rc8), and rc.9 does not
show it. The records keep no arguments, so they do not prove that the accepted parameters are the
reason. The plan had no decision rule for this count. Fewer failed reads did not come with a
measurable saving here.

## Limits

- One caller search, one model, one repository. The other changes of rc.9, such as those for Python,
  C, C++ and JavaScript, are not used by this task.
- 20 repetitions find a cost increase of about 32% in four of five cases
  ([thresholds](../../RELEASES.md#cost-thresholds)). Smaller changes can stay hidden.
- Equal passes do not prove equal correctness.
- The rc.8 arm is a new measurement and is not pooled with the
  [run of the same day](../2026-12-27-helix-isolated-rc8), which had 0.52 (0.43 to 0.63) against
  native tools.
- Costs are Claude Code's estimates. No builds ran on the machine during the trials.

## Interrupted start and calibration

The first start stopped at trial 5 of 60, because the account's usage limit was reached. Its records
are in [`interrupted.jsonl`](interrupted.jsonl): one repetition passed in all three arms, one more rc.9
trial gave a wrong answer, and one rc.8 trial ended in the harness error. The run then started again
from the first trial with the same schedule, programs and rules. The plan did not say whether to start
again. This was decided after the interruption.

One calibration repetition had passed in all three arms before. Neither is pooled.

## Setup

- **Runner:** debug build of `21acb43`, SHA-256
  `28a2a7a2a7c9822c93cd4c204b8de5452dc11015c3505d9a9ae785409d91154b`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **TokenSave rc.8:** the published Linux x86-64 program (CLI `011f031a`, Core `65d26582`, MCP
  `8ad44d96`), SHA-256 `332de0b0c3114fd54bdcadef960e2486693f9b3e1fab6c5e1995f594f5e75cc8`
- **Rules:** each release with the text that it installs. The two texts are identical.
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **Helix:** `a05c151bb6e8e9c65ec390b0ae2afe7a5efd619b`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Checked before the paid calls:** the release archive matches `SHA256SUMS`, and the program passes a
  small fixture for the changed reads, searches, Python aliases and Rust macros that rc.8 fails
- **Charged against the limits:** $0.24 for the calibration, $0.31 for the interrupted start and $3.80
  for the main run

```sh
tokensave-bench agent run --task helix-home-path-callers --tokensave <rc.9> \
  --previous-tokensave <rc.8> --repetitions 20 --total-budget-cents 1342 --seed 948 \
  --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Turns | Native calls | TokenSave calls | Index |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 33.3 s | $0.074 | 246,966 | 15 | 14 | 0 | n/a |
| 19 | rc.9 | `pass` | 19.5 s | $0.039 | 80,356 | 6 | 0 | 4 | 3.2 s |
| 19 | rc.8 | `pass` | 25.5 s | $0.050 | 137,508 | 12 | 0 | 10 | 3.2 s |
| 17 | rc.9 | `pass` | 13.9 s | $0.027 | 36,928 | 3 | 0 | 2 | 3.2 s |
| 17 | rc.8 | `pass` | 18.7 s | $0.048 | 89,579 | 6 | 0 | 5 | 3.2 s |
| 17 | Native | `pass` | 41.8 s | $0.091 | 286,684 | 15 | 14 | 0 | n/a |
| 0 | rc.8 | `pass` | 20.5 s | $0.049 | 88,274 | 6 | 0 | 4 | 3.2 s |
| 0 | Native | `pass` | 42.5 s | $0.089 | 297,427 | 16 | 15 | 0 | n/a |
| 0 | rc.9 | `pass` | 20.0 s | $0.041 | 82,305 | 6 | 0 | 5 | 3.2 s |
| 14 | Native | `pass` | 41.0 s | $0.087 | 279,140 | 15 | 14 | 0 | n/a |
| 14 | rc.9 | `wrong_answer` | 19.1 s | $0.028 | 49,079 | 4 | 0 | 2 | 3.2 s |
| 14 | rc.8 | `pass` | 31.6 s | $0.066 | 170,877 | 14 | 0 | 12 | 3.2 s |
| 6 | rc.9 | `pass` | 12.9 s | $0.027 | 36,492 | 3 | 0 | 2 | 3.3 s |
| 6 | rc.8 | `pass` | 20.0 s | $0.048 | 86,983 | 6 | 0 | 5 | 3.2 s |
| 6 | Native | `pass` | 39.9 s | $0.090 | 266,278 | 14 | 13 | 0 | n/a |
| 11 | rc.8 | `pass` | 18.6 s | $0.049 | 88,729 | 6 | 0 | 4 | 3.2 s |
| 11 | Native | `pass` | 37.5 s | $0.088 | 251,262 | 14 | 13 | 0 | n/a |
| 11 | rc.9 | `pass` | 17.7 s | $0.048 | 89,620 | 6 | 0 | 4 | 3.3 s |
| 8 | Native | `pass` | 42.9 s | $0.098 | 327,724 | 16 | 15 | 0 | n/a |
| 8 | rc.9 | `pass` | 21.9 s | $0.046 | 117,822 | 8 | 0 | 6 | 3.3 s |
| 8 | rc.8 | `pass` | 15.5 s | $0.029 | 36,796 | 3 | 0 | 2 | 3.3 s |
| 1 | rc.9 | `pass` | 25.0 s | $0.045 | 110,943 | 10 | 0 | 8 | 3.3 s |
| 1 | rc.8 | `pass` | 27.2 s | $0.051 | 90,594 | 6 | 0 | 4 | 3.3 s |
| 1 | Native | `pass` | 39.5 s | $0.099 | 295,589 | 14 | 13 | 0 | n/a |
| 7 | rc.8 | `pass` | 11.8 s | $0.026 | 36,782 | 3 | 0 | 2 | 3.2 s |
| 7 | Native | `pass` | 57.9 s | $0.124 | 365,256 | 17 | 16 | 0 | n/a |
| 7 | rc.9 | `pass` | 17.5 s | $0.045 | 73,576 | 6 | 0 | 5 | 3.3 s |
| 15 | Native | `pass` | 29.4 s | $0.070 | 219,005 | 12 | 11 | 0 | n/a |
| 15 | rc.9 | `pass` | 17.6 s | $0.048 | 89,511 | 6 | 0 | 4 | 3.2 s |
| 15 | rc.8 | `pass` | 18.1 s | $0.040 | 79,911 | 6 | 0 | 4 | 3.3 s |
| 5 | rc.9 | `pass` | 32.9 s | $0.056 | 150,611 | 14 | 0 | 12 | 3.2 s |
| 5 | rc.8 | `pass` | 21.7 s | $0.044 | 99,867 | 7 | 0 | 5 | 3.2 s |
| 5 | Native | `pass` | 47.1 s | $0.096 | 307,137 | 16 | 15 | 0 | n/a |
| 2 | rc.8 | `wrong_answer` | 15.6 s | $0.024 | 34,465 | 3 | 0 | 2 | 3.2 s |
| 2 | Native | `pass` | 22.6 s | $0.057 | 96,228 | 11 | 10 | 0 | n/a |
| 2 | rc.9 | `pass` | 17.0 s | $0.037 | 66,438 | 5 | 0 | 4 | 3.3 s |
| 18 | Native | `pass` | 40.9 s | $0.088 | 277,158 | 15 | 14 | 0 | n/a |
| 18 | rc.9 | `pass` | 19.2 s | $0.043 | 102,358 | 7 | 0 | 5 | 3.2 s |
| 18 | rc.8 | `pass` | 20.9 s | $0.044 | 100,098 | 7 | 0 | 5 | 3.2 s |
| 13 | rc.9 | `pass` | 21.9 s | $0.051 | 158,421 | 10 | 0 | 8 | 3.2 s |
| 13 | rc.8 | `pass` | 14.6 s | $0.032 | 53,842 | 4 | 1 | 2 | 3.3 s |
| 13 | Native | `pass` | 60.8 s | $0.140 | 548,151 | 23 | 22 | 0 | n/a |
| 16 | rc.8 | `pass` | 11.6 s | $0.026 | 37,634 | 3 | 0 | 2 | 3.2 s |
| 16 | Native | `pass` | 43.9 s | $0.090 | 280,338 | 15 | 14 | 0 | n/a |
| 16 | rc.9 | `pass` | 17.6 s | $0.040 | 54,000 | 11 | 0 | 10 | 3.3 s |
| 9 | Native | `pass` | 69.0 s | $0.152 | 572,822 | 23 | 22 | 0 | n/a |
| 9 | rc.9 | `pass` | 19.4 s | $0.044 | 102,982 | 7 | 0 | 5 | 3.3 s |
| 9 | rc.8 | `pass` | 31.0 s | $0.052 | 103,059 | 13 | 1 | 11 | 3.2 s |
| 10 | rc.9 | `pass` | 25.8 s | $0.045 | 97,068 | 12 | 0 | 11 | 3.3 s |
| 10 | rc.8 | `pass` | 30.0 s | $0.059 | 163,390 | 10 | 0 | 8 | 3.2 s |
| 10 | Native | `pass` | 37.3 s | $0.088 | 273,425 | 15 | 14 | 0 | n/a |
| 4 | rc.8 | `pass` | 19.5 s | $0.047 | 83,617 | 6 | 0 | 4 | 3.2 s |
| 4 | Native | `pass` | 36.2 s | $0.082 | 252,942 | 14 | 13 | 0 | n/a |
| 4 | rc.9 | `pass` | 33.9 s | $0.067 | 251,275 | 15 | 0 | 13 | 3.3 s |
| 12 | Native | `wrong_answer` | 20.4 s | $0.050 | 96,714 | 9 | 8 | 0 | n/a |
| 12 | rc.9 | `pass` | 20.4 s | $0.036 | 81,303 | 7 | 0 | 5 | 3.2 s |
| 12 | rc.8 | `pass` | 18.5 s | $0.032 | 64,047 | 5 | 0 | 4 | 3.2 s |
| 3 | rc.9 | `pass` | 11.2 s | $0.026 | 36,539 | 3 | 0 | 2 | 3.2 s |
| 3 | rc.8 | `pass` | 23.0 s | $0.045 | 97,743 | 8 | 0 | 7 | 3.2 s |
| 3 | Native | `pass` | 30.7 s | $0.067 | 162,005 | 12 | 11 | 0 | n/a |
