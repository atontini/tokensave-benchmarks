# A caller search in Go, 8.0.0-rc.9, 20 pairs, 2026-12-28

All earlier agent tasks were in Rust. Does TokenSave also save cost on a caller search in another language (Refs #107)?
The [plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8131215485) was posted
before any paid call for this task.

The task is `gh-clone-address-callers`, in GitHub CLI 2.108.0. The prompt describes what a function does: it builds the
address from which Git can clone a repository. The agent has to find that function and then the ten functions that call it.
An answer passes only if it names exactly these ten.

> **Later run:** a [second run with 30 repetitions](../2026-12-28-gh-clone-address-callers-core-15a4b6d) confirms the lower
> cost, but not the lower number of correct answers (14 of 30, against 16 of 30 with native tools).
> With the stronger model [Sonnet 5.6](../2026-12-29-gh-clone-address-callers-sonnet-rc9), TokenSave cost 13% more, and all answers were correct in both
> setups.

## Result

**TokenSave with its rules cost 72% less, but it gave fewer correct answers: 6 of 20 instead of 13 of 20.** The planned
criterion for a cost saving is met. The saving is worth little here, because most of the cheaper answers were wrong.

| Compared with native tools, paired by repetition | Result |
|---|---:|
| **Cost ratio** | **0.28** (0.23 to 0.35) |
| **Passes** | **6 and 13 of 20.** Only native passed in 8 pairs, only TokenSave in 1, exact McNemar p 0.04 |
| Ratio of input tokens | 0.20 (0.15 to 0.28) |
| Ratio of agent time | 0.37 (0.31 to 0.43) |
| Ratio of agent time and index preparation | 0.50 (0.43 to 0.58) |

The ratios are geometric means with a 95% t interval on their logarithms, over all 20 pairs.
[`RESULTS.md`](../../RESULTS.md) counts only the pairs in which both answers passed for the times.

| | Native tools | TokenSave and rules |
|---|---:|---:|
| Passed | 13 of 20 | 6 of 20 |
| **Callers found, all trials** | **193 of 200** | **60 of 200** |
| Trials that found no caller at all | 0 | 14 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $3.15 | $0.95 |
| Cost per pass | $0.242 | $0.158 |
| Median input tokens | 626,293 | 107,609 |
| Median agent time | 69.8 s | 23.9 s |
| Median native retrieval calls | 28.5 | 0 |
| Median TokenSave calls | n/a | 6 |
| Median turns | 29.5 | 8 |
| Failed tool calls, all trials | 9 | 0 |

**The cost per pass is misleading here.** It is lower with TokenSave, but a wrong answer has to be noticed first, and
an answer with one caller gives no sign that it is wrong.

**Part of the saving comes from stopping early at the wrong function.** In the 5 pairs in which both answers passed, the
cost ratio is 0.42 (0.33 to 0.54). This comparison was not planned, and the pairs are few and selected.

## Why the answers were wrong

**The two arms fail in different ways.** The seven failed native answers each miss one caller: five miss
`cmdsForMissingRemote` and two miss `handlePush`. Two of them also name one wrong function. The 14 failed TokenSave
answers contain none of the ten callers and exactly one wrong function.

**All 14 failed TokenSave trials asked for the callers of the wrong function.** `remoteURL` in
`pkg/cmd/repo/clone/clone.go` also takes a repository and a protocol and returns an address. For SSH it returns an
address from the API and does not build it, so the prompt rules it out. It has exactly one caller, `cloneRun`, which
fits the single wrong entry. The records hold no answers or arguments, but they hold the size of each tool result. The
same calls were repeated on a new index:

| `tokensave_callers` for | Size of the text | Trials |
|---|---:|---|
| `remoteURL`, by name | 3,039 bytes | 12 failed |
| `remoteURL`, by node ID | 701 bytes | 2 failed |
| `FormatRemoteURL`, the right function | 8,995 bytes | 5 passed |

The sixth passed trial did not call this tool.

**There are two causes: a misleading search result, and an agent that did not reject it.**

1. **The search favours the wrong function.** The table below shows this.
2. **The agents read the wrong function and kept it.** In 13 of the 14 failed trials, one result has exactly the size of
   a range that contains all of `remoteURL`, in 10 of them before the call for its callers. Its nine lines show that it
   returns an address from the API and calls `FormatRemoteURL` in the other case.

These are the positions in the first 10 results of `tokensave_search`:

| Search | `remoteURL`, the wrong one | `FormatRemoteURL`, the right one |
|---|---:|---:|
| `clone url` | 2 | not listed |
| `clone url protocol` | 1 | not listed |
| `git clone url protocol` | 1 | 8 |
| `repository url protocol` | 1 | 6 |
| `ssh url protocol` | not listed | 8 |
| `clone address` | not listed | not listed |
| `remote url` | not listed | 5 |
| `format remote url` | 7 | 1 |

These searches were chosen after the run. The records do not hold the text of the agents' own searches.

- **The graph itself is right.** For the right function, `tokensave_callers` returns all ten callers.
- **All 20 native agents found the right function.** They probably saw the similar functions side by side, at a higher
  cost.
- **A third similar function,** `formatRemoteURL` for gists, also ranks high (3, 2, 2 and 8 in the first four searches).
  The prompt excludes it.

## What follows

- **A low cost does not mean a good answer.** Of the four other search tasks with Haiku 4.5 and rc.9, only the
  ripgrep question also had fewer correct answers with TokenSave (10 instead of 17 of 20), and that difference is not
  clearly shown (p 0.065).
- **A possible improvement** is a search result that shows similar functions together, or a rule that tells the agent to
  compare candidates before it asks for callers. Neither was tested. The passed trials did search more (median 5 calls
  of `tokensave_search`, against 2 in the failed ones), which is only a correlation.

## Limits

- One question in one Go repository, one model and one agent. This result says little about Go in general: the
  difficulty is the similar function, not the language.
- **The weak search was known before the run.** The task was chosen from a list of 126 functions before TokenSave was used
  on the repository. A free check then showed that its search does not find the function easily from the description.
  The plan says so, and the task was not changed because of it. That `remoteURL` misleads was noticed only after the run.
- The answer list was proven without TokenSave ([program](https://github.com/tokensave-dev/tokensave-benchmarks/pull/136#issuecomment-8131132361)).
- **Times are unreliable.** Builds and tests of other work ran on the same computer.
- Costs are Claude Code's estimates.
- As planned, this run is not part of the [mix of eight tasks](../../AGGREGATE.md).

## Calibrations

Each is one repetition and not pooled. The limits were raised twice before the main run, because a native trial had used
more than half of its limits: first the turns and the budget (from $0.22 to $0.45), then only the turns. Both changes
were posted on the issue first.

| File | Turns allowed | Native: callers, turns, cost | TokenSave: callers, turns, cost |
|---|---:|---:|---:|
| [`calibration-1.jsonl`](calibration-1.jsonl) | 30 | 10 of 10, 26, $0.158 | 10 of 10, 9, $0.063 |
| [`calibration-2.jsonl`](calibration-2.jsonl) | 60 | 9 of 10, 31, $0.168 | 10 of 10, 8, $0.042 |
| [`calibration-3.jsonl`](calibration-3.jsonl) | 100 | 9 of 10, 35, $0.159 | 0 of 10, 9, $0.041 |

## Setup

- **Runner:** debug build of `f0e884e`, SHA-256
  `8826f6816b7e2a12c4f29ca767cab2bd07611273b81e9d9698d397ffb0562607`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **Repository:** `2f28d66fec4786d7e0fe6e549407932b73435b81`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 100 turns and $0.45 for each trial. No trial used more than 38 turns or $0.25
- **Charged against the limits:** $4.31 for the main run and $0.69 for the three calibrations, together $5.00, of at
  most about $20.25

```sh
tokensave-bench agent run --task gh-clone-address-callers --arms baseline,tokensave_guided \
  --repetitions 20 --max-turns 100 --trial-budget-cents 45 --total-budget-cents 1845 --seed 948 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Callers found | Wrong entries | Agent time | Cost | Input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 10 | 0 | 88.8 s | $0.244 | 1,020,887 | 28 | 27 | 0 |
| 19 | TokenSave | `pass` | 10 | 0 | 69.7 s | $0.137 | 578,437 | 27 | 20 | 6 |
| 17 | TokenSave | `wrong_answer` | 0 | 1 | 27.2 s | $0.040 | 106,974 | 8 | 1 | 6 |
| 17 | Native | `pass` | 10 | 0 | 85.4 s | $0.189 | 812,426 | 32 | 31 | 0 |
| 0 | Native | `pass` | 10 | 0 | 70.6 s | $0.145 | 591,588 | 27 | 26 | 0 |
| 0 | TokenSave | `wrong_answer` | 0 | 1 | 17.6 s | $0.026 | 61,414 | 5 | 0 | 4 |
| 14 | TokenSave | `pass` | 10 | 0 | 20.8 s | $0.035 | 78,451 | 6 | 0 | 4 |
| 14 | Native | `wrong_answer` | 9 | 0 | 63.5 s | $0.105 | 245,793 | 23 | 22 | 0 |
| 6 | Native | `pass` | 10 | 0 | 84.1 s | $0.179 | 837,802 | 36 | 35 | 0 |
| 6 | TokenSave | `wrong_answer` | 0 | 1 | 25.5 s | $0.039 | 118,586 | 9 | 0 | 7 |
| 11 | TokenSave | `wrong_answer` | 0 | 1 | 24.1 s | $0.036 | 90,520 | 7 | 0 | 6 |
| 11 | Native | `wrong_answer` | 9 | 1 | 62.8 s | $0.113 | 425,829 | 23 | 22 | 0 |
| 8 | Native | `wrong_answer` | 9 | 0 | 76.9 s | $0.179 | 831,512 | 34 | 33 | 0 |
| 8 | TokenSave | `wrong_answer` | 0 | 1 | 18.8 s | $0.030 | 77,705 | 7 | 0 | 5 |
| 1 | TokenSave | `wrong_answer` | 0 | 1 | 17.0 s | $0.025 | 70,164 | 6 | 0 | 5 |
| 1 | Native | `pass` | 10 | 0 | 89.6 s | $0.243 | 1,229,190 | 38 | 37 | 0 |
| 7 | Native | `pass` | 10 | 0 | 71.4 s | $0.154 | 623,408 | 29 | 28 | 0 |
| 7 | TokenSave | `pass` | 10 | 0 | 26.4 s | $0.052 | 128,252 | 9 | 0 | 8 |
| 15 | TokenSave | `wrong_answer` | 0 | 1 | 25.7 s | $0.040 | 110,408 | 8 | 4 | 3 |
| 15 | Native | `pass` | 10 | 0 | 75.5 s | $0.176 | 805,345 | 36 | 35 | 0 |
| 5 | Native | `wrong_answer` | 9 | 0 | 58.2 s | $0.132 | 420,692 | 31 | 30 | 0 |
| 5 | TokenSave | `wrong_answer` | 0 | 1 | 41.9 s | $0.089 | 287,101 | 15 | 2 | 11 |
| 2 | TokenSave | `wrong_answer` | 0 | 1 | 33.3 s | $0.055 | 177,149 | 12 | 0 | 11 |
| 2 | Native | `pass` | 10 | 0 | 69.1 s | $0.161 | 646,277 | 28 | 27 | 0 |
| 18 | Native | `wrong_answer` | 9 | 1 | 51.5 s | $0.141 | 315,760 | 30 | 29 | 0 |
| 18 | TokenSave | `wrong_answer` | 0 | 1 | 23.7 s | $0.039 | 96,240 | 7 | 0 | 5 |
| 13 | TokenSave | `pass` | 10 | 0 | 23.1 s | $0.052 | 115,345 | 9 | 0 | 7 |
| 13 | Native | `pass` | 10 | 0 | 55.2 s | $0.124 | 486,025 | 23 | 22 | 0 |
| 16 | Native | `wrong_answer` | 9 | 0 | 59.6 s | $0.112 | 267,422 | 26 | 25 | 0 |
| 16 | TokenSave | `wrong_answer` | 0 | 1 | 22.4 s | $0.037 | 103,706 | 8 | 0 | 7 |
| 9 | TokenSave | `wrong_answer` | 0 | 1 | 16.1 s | $0.026 | 61,081 | 5 | 0 | 4 |
| 9 | Native | `pass` | 10 | 0 | 72.0 s | $0.163 | 689,444 | 30 | 29 | 0 |
| 10 | Native | `pass` | 10 | 0 | 76.0 s | $0.193 | 822,966 | 31 | 30 | 0 |
| 10 | TokenSave | `wrong_answer` | 0 | 1 | 23.4 s | $0.039 | 108,244 | 8 | 1 | 6 |
| 4 | TokenSave | `pass` | 10 | 0 | 27.4 s | $0.057 | 152,936 | 10 | 0 | 8 |
| 4 | Native | `pass` | 10 | 0 | 62.4 s | $0.152 | 629,178 | 28 | 27 | 0 |
| 12 | Native | `wrong_answer` | 9 | 0 | 57.8 s | $0.118 | 433,117 | 23 | 22 | 0 |
| 12 | TokenSave | `wrong_answer` | 0 | 1 | 21.3 s | $0.036 | 81,118 | 7 | 1 | 5 |
| 3 | TokenSave | `pass` | 10 | 0 | 26.6 s | $0.058 | 182,318 | 12 | 3 | 8 |
| 3 | Native | `pass` | 10 | 0 | 57.2 s | $0.129 | 378,525 | 30 | 29 | 0 |
