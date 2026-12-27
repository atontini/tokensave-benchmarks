# Caller search in `tokensave-core` with 8.0.0-rc.9, 20 repetitions, 2026-12-27

What does 8.0.0-rc.9 change on `source-reader-callers`, compared with rc.8 and with native tools?
This is the second run with rc.9, after the [Helix caller search](../2026-12-27-helix-rc9)
(Refs #104, #52). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8117529649)
was posted before any paid call for this task.

## Result

- **rc.9 against rc.8, the deciding comparison: no difference in cost is shown.** The ratio is 1.08
  (95% interval 0.81 to 1.46). The interval is wide: it allows a saving of 19% or an increase of 46%,
  so this run does not show that the two cost the same. In total rc.9 cost 14% more. Most of that is
  repetition 7: without it the totals are $1.053 and $1.025.
- **The saving against native tools is confirmed.** rc.9 cost 0.31 times as much (0.25 to 0.40). The
  plan required an upper end below 0.90. It cost less in all 20 repetitions.
- **Correctness: no regression shown.** rc.9 passed 18 of 20 trials, rc.8 19 and native tools 14.
  McNemar p is 1.0 against rc.8 and 0.29 against native tools.
- **Some `tokensave_read` calls still fail with rc.9:** 4 of 152, in 2 trials. With rc.8, 16 of 172
  failed, in 10 trials.

| Paired by repetition | rc.9 / rc.8 | rc.9 / native | rc.8 / native |
|---|---:|---:|---:|
| **Cost** | **1.08** (0.81 to 1.46) | **0.31** (0.25 to 0.40) | 0.29 (0.24 to 0.35) |
| Total input tokens | 1.17 (0.77 to 1.77) | 0.21 (0.15 to 0.29) | 0.18 (0.13 to 0.24) |
| Output tokens | 1.05 (0.79 to 1.38) | 0.47 (0.38 to 0.57) | 0.45 (0.37 to 0.54) |
| Agent time | 1.07 (0.81 to 1.40) | 0.42 (0.34 to 0.51) | 0.39 (0.33 to 0.47) |
| Agent time and index preparation | 1.06 (0.84 to 1.36) | 0.47 (0.39 to 0.57) | 0.45 (0.38 to 0.52) |
| Lower cost in | 9 of 20 | 20 of 20 | 20 of 20 |

Ratios are geometric means over all 20 repetitions, failed trials included, with a t interval on their
logarithms. Without any single repetition, rc.9 / rc.8 stays between 1.00 and 1.13, and rc.9 / native
between 0.30 and 0.33.

| | Native tools | rc.9 | rc.8 |
|---|---:|---:|---:|
| Passed (all 8 callers, nothing else, in the requested form) | 14 of 20 | 18 of 20 | 19 of 20 |
| Used TokenSave | n/a | 20 of 20 | 20 of 20 |
| Estimated cost, all trials | $3.465 | $1.195 | $1.052 |
| Cost per pass | $0.248 | $0.066 | $0.055 |
| Cost of a trial | $0.126 to $0.214 | $0.026 to $0.141 | $0.020 to $0.086 |
| Median input tokens | 665,546 | 115,212 | 126,414 |
| of these, read from the cache | 628,747 | 103,157 | 112,986 |
| of these, written to the cache | 39,014 | 11,987 | 12,613 |
| Median output tokens | 6,861 | 2,842 | 3,271 |
| Median agent time | 68.6 s | 24.6 s | 28.5 s |
| Mean index preparation | n/a | 3.7 s | 3.6 s |
| Native retrieval calls, all trials | 554 | 48 | 13 |
| TokenSave calls, all trials | n/a | 220 | 236 |
| Input tokens of the first call | 6,730 to 6,732 | 9,630 to 9,631 | 9,629 to 9,631 |

The medians of the token types do not add up to the median of the total.

## Why trials failed

| Reason | Native tools | rc.9 | rc.8 |
|---|---:|---:|---:|
| Turn limit of 30 reached | 4 | 0 | 0 |
| All 8 functions named, but not in the requested form | 2 | 1 | 1 |
| Two callers missing | 0 | 1 | 0 |

- **The most expensive rc.9 trial is the one with missing callers** (repetition 7, $0.141). After one
  context call and two searches, the agent never asked for callers and used native tools 34 times. These
  are 34 of the 48 native calls with rc.9. Nothing in the records shows a failed TokenSave call before
  that.
- **Native passes vary from run to run:** 14 of 20 here, 7 in the
  [run of the same day](../2026-12-27-source-reader-isolated-rc8) and 16 on 2026-12-24. This fits the
  warning there against reading 7 of 20 as a stable result.

## Failed reads

`tokensave_read` is one of the tools that Claude Code loads only after a tool search. An agent that
skips the search does not know its parameters:

| Trials | rc.9 | rc.8 |
|---|---:|---:|
| Read before any tool search: trials with failed reads | 2 of 9 | 10 of 11 |
| Tool search before the first read: trials with failed reads | 0 of 10 | 0 of 8 |
| No read | 1 | 1 |

- **What still fails:** each of the 4 messages has 333 bytes. The records keep neither the text nor the
  arguments. When rc.9 rejects one unknown parameter with a name of three letters, such as `len`, its
  message has exactly this length. No other message that we tried has it. So that is the likely reason,
  but the name is not known.
- **The effect:** one agent (repetition 14) failed three times, then read successfully and passed. The
  other (repetition 3) switched to the native `Read` and passed.
- **A free check of the two releases** with guessed parameters: rc.9 accepts `file_path` with
  `offset`/`limit`, `start_line`/`end_line`, `start`/`end` or `lines`. It still rejects `line_start`,
  `startLine`, `line_range`, `range`, `ranges`, `num_lines`, `filePath` and `len`.

The plan had no decision rule for this count.

## Limits

- One caller search, one model, one repository. The task repository is TokenSave's own engine.
- The spread between the releases was larger than usual here: the ratio of a pair went from 0.47 to
  5.24. With this spread, 20 repetitions find a cost increase of about 51% in four of five cases, not the
  32% of the [threshold table](../../RELEASES.md#cost-thresholds). The generated release page calls the
  cost comparison inconclusive, because the interval also contains that threshold.
- The rc.8 arm is a new measurement and is not pooled with earlier runs.
- Costs are Claude Code's estimates. No builds ran on the machine during the trials, but Git, GitHub and
  short analysis commands did, which can affect the times slightly.

## Calibration

One repetition ran first and is not pooled. Both releases passed. Native tools gave a wrong answer: one
caller was missing and another function was named in its place. No harness error occurred.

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
- **Model:** `claude-haiku-4-5-20251001`. **`tokensave-core`:** `18263d38f92176f2c8f388a3238df0e37f401d6f`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Charged against the limits:** $0.30 for the calibration and $5.99 for the main run, of at most $14.30

```sh
tokensave-bench agent run --task source-reader-callers --tokensave <rc.9> \
  --previous-tokensave <rc.8> --repetitions 20 --total-budget-cents 1342 --seed 948 \
  --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Turns | Native calls | TokenSave calls | Index |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `malformed_answer` | 59.0 s | $0.169 | 497,811 | 31 | 30 | 0 | n/a |
| 19 | rc.9 | `pass` | 15.7 s | $0.026 | 48,191 | 4 | 0 | 3 | 3.5 s |
| 19 | rc.8 | `pass` | 26.1 s | $0.055 | 139,999 | 16 | 0 | 14 | 3.4 s |
| 17 | rc.9 | `pass` | 20.0 s | $0.037 | 82,726 | 8 | 0 | 6 | 3.5 s |
| 17 | rc.8 | `pass` | 21.9 s | $0.040 | 108,546 | 8 | 0 | 6 | 3.5 s |
| 17 | Native | `pass` | 53.6 s | $0.127 | 367,463 | 31 | 30 | 0 | n/a |
| 0 | rc.8 | `pass` | 27.9 s | $0.056 | 93,224 | 13 | 0 | 11 | 3.4 s |
| 0 | Native | `pass` | 61.9 s | $0.172 | 678,472 | 24 | 23 | 0 | n/a |
| 0 | rc.9 | `pass` | 26.9 s | $0.056 | 144,907 | 17 | 0 | 15 | 3.6 s |
| 14 | Native | `pass` | 75.7 s | $0.201 | 690,581 | 37 | 36 | 0 | n/a |
| 14 | rc.9 | `pass` | 25.0 s | $0.041 | 82,866 | 11 | 0 | 10 | 3.5 s |
| 14 | rc.8 | `pass` | 21.8 s | $0.039 | 80,708 | 12 | 0 | 11 | 3.5 s |
| 6 | rc.9 | `pass` | 28.6 s | $0.058 | 199,982 | 13 | 0 | 12 | 3.6 s |
| 6 | rc.8 | `pass` | 44.5 s | $0.086 | 223,295 | 22 | 0 | 20 | 3.8 s |
| 6 | Native | `pass` | 61.3 s | $0.142 | 388,291 | 27 | 26 | 0 | n/a |
| 11 | rc.8 | `pass` | 33.1 s | $0.066 | 190,095 | 24 | 0 | 22 | 3.5 s |
| 11 | Native | `agent_failed` | 71.0 s | $0.194 | 831,378 | 31 | 30 | 0 | n/a |
| 11 | rc.9 | `pass` | 24.2 s | $0.048 | 101,702 | 18 | 0 | 17 | 3.8 s |
| 8 | Native | `pass` | 54.2 s | $0.126 | 470,926 | 22 | 21 | 0 | n/a |
| 8 | rc.9 | `pass` | 48.9 s | $0.116 | 386,510 | 27 | 2 | 23 | 3.5 s |
| 8 | rc.8 | `pass` | 31.8 s | $0.056 | 149,145 | 16 | 2 | 13 | 3.4 s |
| 1 | rc.9 | `pass` | 43.8 s | $0.086 | 264,418 | 23 | 5 | 16 | 3.5 s |
| 1 | rc.8 | `pass` | 11.4 s | $0.020 | 33,509 | 3 | 0 | 2 | 3.5 s |
| 1 | Native | `pass` | 70.7 s | $0.203 | 777,223 | 32 | 31 | 0 | n/a |
| 7 | rc.8 | `pass` | 14.9 s | $0.027 | 36,296 | 4 | 0 | 3 | 3.6 s |
| 7 | Native | `pass` | 75.2 s | $0.169 | 622,732 | 25 | 24 | 0 | n/a |
| 7 | rc.9 | `wrong_answer` | 75.7 s | $0.141 | 422,896 | 38 | 34 | 3 | 3.6 s |
| 15 | Native | `agent_failed` | 75.7 s | $0.214 | 932,880 | 31 | 30 | 0 | n/a |
| 15 | rc.9 | `pass` | 23.4 s | $0.050 | 95,739 | 14 | 0 | 12 | 3.5 s |
| 15 | rc.8 | `pass` | 21.3 s | $0.041 | 82,932 | 14 | 0 | 13 | 3.4 s |
| 5 | rc.9 | `pass` | 17.7 s | $0.035 | 65,734 | 11 | 0 | 10 | 3.6 s |
| 5 | rc.8 | `pass` | 35.3 s | $0.064 | 149,796 | 10 | 3 | 6 | 3.5 s |
| 5 | Native | `pass` | 71.7 s | $0.164 | 652,620 | 27 | 26 | 0 | n/a |
| 2 | rc.8 | `pass` | 29.5 s | $0.055 | 146,923 | 17 | 0 | 15 | 3.5 s |
| 2 | Native | `pass` | 68.8 s | $0.192 | 650,894 | 31 | 30 | 0 | n/a |
| 2 | rc.9 | `pass` | 31.6 s | $0.067 | 242,285 | 14 | 0 | 12 | 3.5 s |
| 18 | Native | `malformed_answer` | 68.4 s | $0.180 | 702,818 | 26 | 25 | 0 | n/a |
| 18 | rc.9 | `pass` | 17.9 s | $0.033 | 64,463 | 11 | 0 | 10 | 3.5 s |
| 18 | rc.8 | `pass` | 32.8 s | $0.057 | 130,597 | 15 | 1 | 13 | 3.4 s |
| 13 | rc.9 | `malformed_answer` | 24.0 s | $0.046 | 113,201 | 14 | 0 | 12 | 3.6 s |
| 13 | rc.8 | `pass` | 22.2 s | $0.036 | 79,490 | 8 | 0 | 7 | 3.5 s |
| 13 | Native | `pass` | 70.6 s | $0.159 | 449,139 | 30 | 29 | 0 | n/a |
| 16 | rc.8 | `pass` | 24.0 s | $0.048 | 115,589 | 14 | 0 | 12 | 3.4 s |
| 16 | Native | `pass` | 61.1 s | $0.148 | 577,930 | 25 | 24 | 0 | n/a |
| 16 | rc.9 | `pass` | 20.5 s | $0.039 | 94,739 | 11 | 0 | 9 | 3.6 s |
| 9 | Native | `agent_failed` | 66.2 s | $0.198 | 881,942 | 31 | 30 | 0 | n/a |
| 9 | rc.9 | `pass` | 41.1 s | $0.082 | 205,921 | 19 | 1 | 15 | 3.5 s |
| 9 | rc.8 | `malformed_answer` | 32.6 s | $0.063 | 223,228 | 14 | 0 | 13 | 3.5 s |
| 10 | rc.9 | `pass` | 44.6 s | $0.083 | 225,713 | 12 | 2 | 9 | 5.2 s |
| 10 | rc.8 | `pass` | 31.7 s | $0.063 | 157,496 | 15 | 5 | 9 | 3.9 s |
| 10 | Native | `pass` | 77.0 s | $0.176 | 747,533 | 30 | 29 | 0 | n/a |
| 4 | rc.8 | `pass` | 38.9 s | $0.081 | 220,224 | 22 | 1 | 20 | 3.8 s |
| 4 | Native | `pass` | 65.2 s | $0.177 | 746,650 | 26 | 25 | 0 | n/a |
| 4 | rc.9 | `pass` | 24.0 s | $0.049 | 117,223 | 16 | 0 | 14 | 3.8 s |
| 12 | Native | `pass` | 62.7 s | $0.154 | 627,095 | 26 | 25 | 0 | n/a |
| 12 | rc.9 | `pass` | 40.4 s | $0.070 | 215,161 | 13 | 3 | 9 | 3.7 s |
| 12 | rc.8 | `pass` | 29.0 s | $0.057 | 122,230 | 15 | 1 | 12 | 3.6 s |
| 3 | rc.9 | `pass` | 20.3 s | $0.031 | 63,255 | 5 | 1 | 3 | 4.4 s |
| 3 | rc.8 | `pass` | 21.8 s | $0.040 | 81,784 | 15 | 0 | 14 | 4.3 s |
| 3 | Native | `agent_failed` | 99.3 s | $0.203 | 925,530 | 31 | 30 | 0 | n/a |
