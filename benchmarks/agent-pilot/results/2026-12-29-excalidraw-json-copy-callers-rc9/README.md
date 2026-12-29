# A caller search in TypeScript, 8.0.0-rc.9, 20 pairs, 2026-12-29

Does TokenSave also save cost on a caller search in TypeScript, with a function drawn at random (Refs #107)? The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8168376389) was posted before any paid call for this task.

The task is `excalidraw-json-copy-callers`, in the whiteboard application Excalidraw 0.18.1. The prompt describes a function that
copies a value through JSON. The agent has to find it and then the six functions that call it. An answer passes only if it
names exactly these six. The [main README](../../../../README.md) describes the draw.

> **Later run:** with the stronger model [Sonnet 5.6](../2026-12-29-excalidraw-json-copy-callers-sonnet-rc9), TokenSave cost 35% more in the
> same task, and all answers were correct in both setups.

## Result

**TokenSave with its rules cost 63% less, and all of its 20 answers were correct. With native tools, 9 of 20 were.** The planned
criterion for a cost saving is met, and the difference in correct answers is clear too.

| Compared with native tools, paired by repetition | Result |
|---|---:|
| **Cost ratio** | **0.37** (0.27 to 0.50) |
| **Passes** | **20 and 9 of 20.** Only TokenSave passed in 11 pairs, only native tools in none, exact McNemar p 0.001 |
| Ratio of input tokens | 0.30 (0.20 to 0.45) |
| Ratio of output tokens | 0.44 (0.38 to 0.52) |
| Ratio of agent time | 0.48 (0.41 to 0.57) |
| Ratio of agent time and index preparation | 0.52 (0.45 to 0.61) |

The ratios are geometric means with a 95% t interval on their logarithms, over all 20 pairs.
[`RESULTS.md`](../../RESULTS.md) counts only the pairs in which both answers passed for the times.

**The saving does not come from the wrong native answers.** The cost ratio is 0.26 (0.19 to 0.35) in the 9 pairs in which both
answers were correct, and 0.49 (0.30 to 0.79) in the other 11. This split was not planned.

| | Native tools | TokenSave and rules |
|---|---:|---:|
| Passed | 9 of 20 | 20 of 20 |
| Callers found, all trials | 109 of 120 | 120 of 120 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $2.74 | $0.98 |
| Cost per pass | $0.305 | $0.049 |
| Median input tokens | 435,673 | 81,813 |
| Median agent time | 44.7 s | 19.4 s |
| Median native retrieval calls | 16 | 0 |
| Median TokenSave calls | n/a | 4 |
| Median turns | 17 | 6 |
| Failed tool calls, all trials | 11 | 4 |

## Why native answers were wrong

**All 11 wrong answers miss the same function and name nothing wrong:** `bindLinearElementToElement` in
`packages/excalidraw/data/transform.ts`. Its call has a type argument between the name and the parenthesis:

```ts
const newPoints = cloneJSON<readonly LocalPoint[]>(linearElement.points);
```

**A text search for `cloneJSON(` does not find this line.** The other eight calls outside tests have no type argument. The records
hold no search text, but they hold the size of each result. After the run, searches were repeated on the same revision:

| Search in the whole repository | Size of the result | The line is listed |
|---|---:|---|
| `cloneJSON\(` | 2,361 bytes | no |
| `cloneJSON\(` with 1, 2 or 3 lines of context | 5,376, 8,135 or 10,936 bytes | no |
| `cloneJSON` | 3,233 bytes | yes |

- **10 of the 11 wrong trials** have a result with one of the four sizes that leave the line out.
- **3 of the 9 correct trials** have one too.
- **7 of the 9 correct trials read the whole file** `transform.ts` (25,543 bytes), and one has a result with the size of the plain
  `cloneJSON` search. None of the wrong trials has either. So a more careful agent avoids the mistake without TokenSave.
- A matching size does not prove that the search was the same, but four exact matches are unlikely to be chance. All of this was
  looked at after the results were known.

**The code graph recognises the call from the structure of the code,** so the type argument does not matter. All 20 agents with TokenSave asked for the callers, and
`tokensave_callers` returns all six functions.

## What was known and expected before the run

- **Known, in favour of TokenSave:** `tokensave_callers` returns all six callers. So its half of the result was partly known.
- **Known, against TokenSave:** the function was missing in three of six searches, and `tokensave_context` led to a similar function
  first, `deepCopyElement`.
- **The task was not changed because of this.** The function was drawn, and the task written, before TokenSave was tried on it.
- **Expected, and right:** a lower cost with TokenSave.
- **Expected, and wrong:** a smaller saving than in earlier caller searches. It lies in the middle of their range (cost ratios of
  0.28 to 0.63).
- **Expected, and wrong:** nearly all answers correct in both setups. That a text search for the calls misses one was not noticed
  before the run.

## Limits

- One question, one repository, one model and one agent.
- **The difference in correct answers depends on one line.** Without that type argument, native tools would probably have found
  all callers more often. Such calls are not unusual in TypeScript, but how common they are was not measured.
- The function was drawn at random from 65 candidates, but the criteria leave out indirect uses, where a code graph can fail.
- A [caller search in Go](../2026-12-28-gh-clone-address-callers-core-15a4b6d) showed the opposite weakness: there, TokenSave's search led agents to
  a similar function. The two tasks are not pooled.
- Costs are Claude Code's estimates. No other benchmarks, builds or tests were started on the computer during the trials.
- As planned, this run is not part of the [mix of eight tasks](../../AGGREGATE.md).

## Setup

- **Runner:** debug build of `c88da23`, SHA-256
  `c441972ef796effe1b0a82573baabc9f1ec2f9fe4f421fd10297f44c5377b3e3`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **Repository:** `a2ec2889babf7d2295469c6d90ebe77fae57df84`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 100 turns and $0.45 for each trial. No trial used more than 26 turns or $0.22
- **Calibration:** [one repetition](calibration.jsonl), not pooled. Both trials passed, for $0.136 (native) and $0.032 (TokenSave)
- **Charged against the limits:** $3.90 for the main run and $0.19 for the calibration, together $4.09, of at most $19.80

```sh
tokensave-bench agent run --task excalidraw-json-copy-callers --arms baseline,tokensave_guided \
  --repetitions 20 --max-turns 100 --trial-budget-cents 45 --total-budget-cents 1845 --seed 951 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Callers found | Agent time | Cost | Input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 18 | TokenSave | `pass` | 6 | 23.2 s | $0.088 | 134,920 | 8 | 2 | 5 |
| 18 | Native | `wrong_answer` | 5 | 26.6 s | $0.045 | 62,721 | 16 | 15 | 0 |
| 6 | Native | `pass` | 6 | 78.1 s | $0.219 | 511,594 | 21 | 20 | 0 |
| 6 | TokenSave | `pass` | 6 | 19.3 s | $0.035 | 75,422 | 6 | 1 | 4 |
| 0 | TokenSave | `pass` | 6 | 18.1 s | $0.037 | 79,803 | 6 | 0 | 5 |
| 0 | Native | `wrong_answer` | 5 | 43.6 s | $0.131 | 462,664 | 16 | 15 | 0 |
| 12 | Native | `wrong_answer` | 5 | 36.0 s | $0.110 | 256,470 | 19 | 18 | 0 |
| 12 | TokenSave | `pass` | 6 | 14.0 s | $0.032 | 51,533 | 5 | 0 | 4 |
| 1 | TokenSave | `pass` | 6 | 19.2 s | $0.040 | 82,730 | 6 | 0 | 4 |
| 1 | Native | `wrong_answer` | 5 | 32.3 s | $0.051 | 108,085 | 17 | 16 | 0 |
| 17 | Native | `pass` | 6 | 46.4 s | $0.195 | 445,592 | 19 | 18 | 0 |
| 17 | TokenSave | `pass` | 6 | 17.4 s | $0.035 | 64,440 | 5 | 0 | 4 |
| 8 | TokenSave | `pass` | 6 | 20.5 s | $0.066 | 114,771 | 7 | 2 | 4 |
| 8 | Native | `pass` | 6 | 53.5 s | $0.139 | 365,885 | 25 | 24 | 0 |
| 9 | Native | `wrong_answer` | 5 | 45.9 s | $0.129 | 451,858 | 17 | 16 | 0 |
| 9 | TokenSave | `pass` | 6 | 17.1 s | $0.032 | 60,219 | 5 | 0 | 4 |
| 7 | TokenSave | `pass` | 6 | 31.7 s | $0.064 | 208,192 | 12 | 0 | 11 |
| 7 | Native | `wrong_answer` | 5 | 36.8 s | $0.123 | 421,525 | 15 | 14 | 0 |
| 10 | Native | `pass` | 6 | 47.7 s | $0.178 | 431,310 | 12 | 11 | 0 |
| 10 | TokenSave | `pass` | 6 | 22.6 s | $0.068 | 113,662 | 7 | 3 | 3 |
| 15 | TokenSave | `pass` | 6 | 31.6 s | $0.061 | 168,588 | 15 | 3 | 10 |
| 15 | Native | `pass` | 6 | 65.1 s | $0.181 | 797,444 | 26 | 25 | 0 |
| 19 | Native | `pass` | 6 | 42.5 s | $0.169 | 440,035 | 13 | 12 | 0 |
| 19 | TokenSave | `pass` | 6 | 19.5 s | $0.041 | 96,648 | 7 | 0 | 4 |
| 13 | TokenSave | `pass` | 6 | 19.3 s | $0.039 | 80,896 | 6 | 0 | 4 |
| 13 | Native | `pass` | 6 | 30.7 s | $0.120 | 109,320 | 10 | 9 | 0 |
| 14 | Native | `wrong_answer` | 5 | 48.9 s | $0.136 | 402,001 | 23 | 22 | 0 |
| 14 | TokenSave | `pass` | 6 | 29.5 s | $0.063 | 213,677 | 13 | 8 | 4 |
| 5 | TokenSave | `pass` | 6 | 20.6 s | $0.040 | 80,744 | 6 | 0 | 4 |
| 5 | Native | `pass` | 6 | 61.6 s | $0.190 | 588,600 | 16 | 15 | 0 |
| 11 | Native | `wrong_answer` | 5 | 30.4 s | $0.109 | 239,533 | 17 | 16 | 0 |
| 11 | TokenSave | `pass` | 6 | 18.3 s | $0.034 | 64,830 | 5 | 0 | 4 |
| 16 | TokenSave | `pass` | 6 | 26.5 s | $0.078 | 156,453 | 9 | 2 | 5 |
| 16 | Native | `wrong_answer` | 5 | 30.7 s | $0.050 | 90,150 | 18 | 17 | 0 |
| 3 | Native | `wrong_answer` | 5 | 50.5 s | $0.159 | 505,717 | 23 | 22 | 0 |
| 3 | TokenSave | `pass` | 6 | 17.9 s | $0.038 | 68,986 | 6 | 0 | 5 |
| 2 | TokenSave | `pass` | 6 | 24.4 s | $0.054 | 140,107 | 10 | 3 | 5 |
| 2 | Native | `wrong_answer` | 5 | 41.2 s | $0.127 | 461,391 | 16 | 15 | 0 |
| 4 | Native | `pass` | 6 | 46.3 s | $0.183 | 533,495 | 19 | 18 | 0 |
| 4 | TokenSave | `pass` | 6 | 16.2 s | $0.033 | 64,244 | 5 | 0 | 4 |
