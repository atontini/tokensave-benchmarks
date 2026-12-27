# Helix caller search with 8.0.0-rc.8 under strict isolation, 20 repetitions, 2026-12-27

Does the saving published for rc.8 on `helix-home-path-callers` remain when the known leaks are
closed? This repeats the native and rc.8 arms of the
[run of 2026-12-24](../2026-12-24-release-rc8), whose isolation was not verified (Refs #104, #52).
The [plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8106247499)
was posted before any paid call.

## Result

**The saving is confirmed for this task and model.** rc.8 with its rules cost 0.52 times as much as
native tools (95% interval 0.43 to 0.63). The plan required an upper end below 0.90. Both arms gave
the full answer in 20 of 20 trials.

| Guided divided by native | Ratio | 95% interval | Below 1.00 |
|---|---:|---:|---:|
| **Cost (deciding measure)** | **0.52** | 0.43 to 0.63 | 18 of 20 |
| Total input tokens | 0.34 | 0.24 to 0.49 | |
| Agent time | 0.52 | 0.42 to 0.65 | |
| Agent time and index preparation | 0.61 | 0.50 to 0.75 | |

Ratios are geometric means, paired by repetition, with a t interval on their logarithms.

| | Native tools | rc.8 |
|---|---:|---:|
| Passed (all 7 callers, nothing else) | 20 of 20 | 20 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $1.826 | $0.973 |
| Cost per pass | $0.091 | $0.049 |
| Cost of a trial | $0.065 to $0.168 | $0.026 to $0.083 |
| Median input tokens | 273,240 | 88,454 |
| Median output tokens | 3,987 | 2,738.5 |
| Median agent time | 42.6 s | 24.2 s |
| Mean index preparation | n/a | 3.7 s |
| Native retrieval calls, all trials | 293 | 11 |
| TokenSave calls, all trials | n/a | 162 |
| Input tokens of the first call | 6,727 to 6,730 | 9,625 to 9,628 |

**Correctness:** no difference shown, and equal passes do not prove equal correctness. By the
[inference protocol](../../INFERENCE.md), taken as a campaign of one comparison, the median cost
ratio is 0.46 (0.41 to 0.75) and the pass difference 0 (−22 to +22 percentage points). Its decision
is therefore **inconclusive**: it asks for a proof that rc.8 loses fewer than 5 points, which needs
at least 99 pairs. The plan said so in advance. No blocker was found: this is the first main run
that meets the protocol's isolation requirements.

## Compared with the run it repeats

Not pooled. Task, prompt, model, seed, limits, Claude Code and TokenSave are the same, and both
programs are byte-identical.

| | 2026-12-24, not verified | **2026-12-27, sandbox** |
|---|---:|---:|
| Passed, native and rc.8 | 20 and 20 of 20 | 20 and 20 of 20 |
| Cost ratio | 0.48 (0.42 to 0.55) | 0.52 (0.43 to 0.63) |
| Cost per pass, native | $0.088 | $0.091 |
| Cost per pass, rc.8 | $0.043 | $0.049 |
| TokenSave calls | 101 | 162 |
| Failed `tokensave_read` calls | 9 of 46, in 7 trials | 32 of 111, in 8 trials |

The conclusion does not change. This gives no sign that a leak produced the earlier saving, but it
does not show what the earlier agents did.

**The sandbox does not explain the failed reads.** `tokensave_read` is one of the tools that Claude
Code loads only after a tool search:

| rc.8 trials | 2026-12-24 | 2026-12-27 |
|---|---:|---:|
| Read before any tool search: trials with failed reads | 7 of 7 | 8 of 8 |
| Tool search before the first read: trials with failed reads | 0 of 9 | 0 of 7 |
| No read | 4 | 5 |

The likely cause is that agents called the tool without its schema and guessed the parameters of
Claude Code's own `Read`. rc.8 rejects unknown names. Outside the sandbox, on a copy of the same Helix
revision, the message for `offset` and `limit` has 305 bytes. With `file_path` added it would have 316.
Of the 32 failures, 8 have 305 bytes and 19 have 316. The other five have 306 (four) and 92 bytes and
are not explained. The records keep no arguments or messages, so this is not proven. Whether the
failures made the trials more expensive was not tested.

## Limits

- One caller search, one model, one repository. The result says nothing about bug fixes or
  features, where no saving was shown.
- The task was already known to favor a caller search, and rc.8 has the fix for the caller that rc.7
  misses.
- A session still has the network and could open connections ([what is left](../../ISOLATION.md#what-is-left)).
- Costs are Claude Code's estimates. Times come from a machine in light use: no builds ran during the
  trials, and one short offline report ran at the start.
- `agent releases` derives its thresholds from the guided arm of main runs that do not compare
  releases. With this one, the threshold of this task rises from 1.27 to 1.32 for 20 pairs. The
  interrupted rc.8 pilot (6 pairs, threshold 1.67 to 1.80) changes from inconclusive to no regression
  shown, without new data on that comparison. The main comparison of rc.8 with rc.7 was decided with
  1.27 and keeps its verdict.

## Calibration

One pair checked the first live sessions in the sandbox. Native tools passed. rc.8 named all 7
callers and one function too many, so it failed. The pair is not pooled.

## Setup

- **Runner:** debug build of `21acb43` from a clean checkout, SHA-256
  `28a2a7a2a7c9822c93cd4c204b8de5452dc11015c3505d9a9ae785409d91154b`
- **TokenSave:** the published Linux x86-64 program of 8.0.0-rc.8 (CLI `011f031a`, Core `65d26582`,
  MCP `8ad44d96`), SHA-256 `332de0b0c3114fd54bdcadef960e2486693f9b3e1fab6c5e1995f594f5e75cc8`
- **Claude Code** 2.1.354 from npm (`@anthropic-ai/claude-code-linux-x64`), SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **Helix:** `a05c151bb6e8e9c65ec390b0ae2afe7a5efd619b`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Checks before the paid calls:** 255 library tests with the negative controls, and the control with
  the real rc.8 server
- **Charged against the limits:** $0.20 for the calibration and $3.00 for the main run, of $9.68

```sh
tokensave-bench agent run --task helix-home-path-callers --arms baseline,tokensave_guided \
  --repetitions 20 --total-budget-cents 902 --seed 948 --claude <2.1.354> \
  --expect-claude-version 2.1.354 --tokensave <rc.8> --out trials.jsonl
```

## Trials

| Repetition | Arm | Outcome | Agent time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 43.8 s | $0.092 | 330,396 | 18 | 17 | 0 | n/a |
| 19 | rc.8 | `pass` | 15.3 s | $0.029 | 37,584 | 3 | 0 | 2 | 3.2 s |
| 17 | rc.8 | `pass` | 25.1 s | $0.049 | 89,107 | 18 | 0 | 17 | 3.2 s |
| 17 | Native | `pass` | 49.5 s | $0.105 | 355,515 | 18 | 17 | 0 | n/a |
| 0 | Native | `pass` | 47.8 s | $0.097 | 352,269 | 19 | 18 | 0 | n/a |
| 0 | rc.8 | `pass` | 19.2 s | $0.040 | 82,191 | 6 | 0 | 4 | 3.2 s |
| 14 | rc.8 | `pass` | 18.5 s | $0.046 | 87,801 | 6 | 0 | 4 | 3.3 s |
| 14 | Native | `pass` | 46.8 s | $0.086 | 273,541 | 15 | 14 | 0 | n/a |
| 6 | Native | `pass` | 58.8 s | $0.105 | 396,670 | 22 | 21 | 0 | n/a |
| 6 | rc.8 | `pass` | 11.5 s | $0.026 | 36,541 | 3 | 0 | 2 | 3.2 s |
| 11 | rc.8 | `pass` | 40.0 s | $0.075 | 201,138 | 14 | 0 | 12 | 3.2 s |
| 11 | Native | `pass` | 42.9 s | $0.100 | 294,676 | 14 | 13 | 0 | n/a |
| 8 | Native | `pass` | 31.1 s | $0.070 | 142,351 | 14 | 13 | 0 | n/a |
| 8 | rc.8 | `pass` | 16.0 s | $0.030 | 36,688 | 3 | 0 | 2 | 3.2 s |
| 1 | rc.8 | `pass` | 26.2 s | $0.047 | 69,423 | 8 | 1 | 6 | 3.2 s |
| 1 | Native | `pass` | 41.5 s | $0.084 | 272,939 | 15 | 14 | 0 | n/a |
| 7 | Native | `pass` | 60.8 s | $0.092 | 266,731 | 14 | 13 | 0 | n/a |
| 7 | rc.8 | `pass` | 21.2 s | $0.041 | 80,713 | 6 | 0 | 5 | 4.2 s |
| 15 | rc.8 | `pass` | 28.0 s | $0.054 | 118,740 | 14 | 0 | 12 | 3.8 s |
| 15 | Native | `pass` | 90.0 s | $0.168 | 627,545 | 26 | 25 | 0 | n/a |
| 5 | Native | `pass` | 30.0 s | $0.065 | 177,945 | 11 | 10 | 0 | n/a |
| 5 | rc.8 | `pass` | 22.0 s | $0.046 | 71,383 | 19 | 0 | 18 | 4.2 s |
| 2 | rc.8 | `pass` | 13.7 s | $0.027 | 36,960 | 3 | 0 | 2 | 3.9 s |
| 2 | Native | `pass` | 39.3 s | $0.082 | 238,043 | 13 | 12 | 0 | n/a |
| 18 | Native | `pass` | 29.1 s | $0.069 | 195,870 | 11 | 10 | 0 | n/a |
| 18 | rc.8 | `pass` | 13.1 s | $0.029 | 49,461 | 4 | 0 | 3 | 4.2 s |
| 13 | rc.8 | `pass` | 39.9 s | $0.074 | 229,389 | 13 | 2 | 10 | 4.3 s |
| 13 | Native | `pass` | 40.5 s | $0.073 | 118,417 | 13 | 12 | 0 | n/a |
| 16 | Native | `pass` | 37.9 s | $0.071 | 200,386 | 12 | 11 | 0 | n/a |
| 16 | rc.8 | `pass` | 31.0 s | $0.055 | 152,678 | 14 | 0 | 12 | 4.5 s |
| 9 | rc.8 | `pass` | 45.0 s | $0.083 | 264,502 | 14 | 8 | 5 | 3.8 s |
| 9 | Native | `pass` | 41.0 s | $0.078 | 230,629 | 13 | 12 | 0 | n/a |
| 10 | Native | `pass` | 42.4 s | $0.084 | 278,455 | 15 | 14 | 0 | n/a |
| 10 | rc.8 | `pass` | 23.5 s | $0.038 | 97,580 | 7 | 0 | 5 | 4.4 s |
| 4 | rc.8 | `pass` | 42.2 s | $0.074 | 283,518 | 18 | 0 | 17 | 4.1 s |
| 4 | Native | `pass` | 46.1 s | $0.089 | 291,434 | 16 | 15 | 0 | n/a |
| 12 | Native | `pass` | 41.7 s | $0.077 | 225,433 | 13 | 12 | 0 | n/a |
| 12 | rc.8 | `pass` | 28.3 s | $0.055 | 92,551 | 20 | 0 | 19 | 3.5 s |
| 3 | rc.8 | `pass` | 24.9 s | $0.057 | 115,262 | 7 | 0 | 5 | 3.3 s |
| 3 | Native | `pass` | 62.6 s | $0.139 | 495,161 | 21 | 20 | 0 | n/a |

Rows follow run order. Total input tokens include cache reads and cache writes.
