# A refactoring in Helix, 8.0.0-rc.9, 20 pairs, 2026-12-28

Does TokenSave lower the cost of a refactoring (Refs #107)? No task covered this kind of work before. The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8147051689) was posted before any paid call for this task.

The task is `helix-terminal-config`, in the text editor Helix: remove the configuration argument from two operations at
every level, ten functions in five files, without changing the output to the terminal. The agent cannot compile. The held-out
tests run the terminal backend and the real editor in a pseudo-terminal.

## Result

**No cost difference is shown: the ratio is 1.01, with an interval from 0.90 to 1.12.** Neither the planned criterion for a
saving nor the one for a higher cost is met.

**TokenSave passed 14 of 20 trials and native tools 17 of 20.** That is 15 percentage points less, with a rough 95% interval
from 44 points less to 14 points more, which was not planned. So a real disadvantage is not shown, but it remains possible.

| Compared with native tools, paired by repetition | Result |
|---|---:|
| **Cost ratio** | **1.01** (0.90 to 1.12) |
| **Passes** | **14 and 17 of 20.** Only native passed in 6 pairs, only TokenSave in 3, exact McNemar p 0.51 |
| Ratio of input tokens | 1.05 (0.92 to 1.19) |
| Ratio of output tokens | 0.96 (0.85 to 1.10) |
| Ratio of agent time | 0.98 (0.84 to 1.14) |
| Ratio of agent time and index preparation | 1.00 (0.86 to 1.16) |

The ratios are geometric means with a 95% t interval on their logarithms, over all 20 pairs.
[`RESULTS.md`](../../RESULTS.md) counts only the pairs in which both patches passed for the times.

| | Native tools | TokenSave and rules |
|---|---:|---:|
| Passed | 17 of 20 | 14 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $6.43 | $6.54 |
| Cost per pass | $0.378 | $0.467 |
| Median input tokens | 1,392,376 | 1,443,844 |
| Median agent time | 152.9 s | 142.5 s |
| Median native retrieval calls | 29.5 | 27.5 |
| Median TokenSave calls | n/a | 3 |
| Median turns | 40 | 42.5 |
| Failed tool calls, all trials | 27 | 25 |

The higher cost per pass comes from the three fewer passes, so it is as uncertain as they are.

## What the trials show

- **TokenSave was mostly additional work at the start.** The agents used it 77 times in 20 trials, 57 searches and 20 calls of
  `tokensave_context`, and always before the first edit. They made 638 retrieval calls in total, 561 of them native, instead
  of 601 with native tools alone. The median number of calls before the first edit was 16 instead of 11.
- **The call graph was not tested.** In the main run, no agent asked for callers or impact, although the task goes through
  several levels of callers. So the run does not show whether the graph would help. Only the trial in the third
  calibration asked for callers, three times, and it passed.
- **A weakness known before the run:** `tokensave_context` does not list the functions for a paraphrase of the prompt. All 20
  agents called it once.
- **Most of the work is the same in both setups.** The agents made about 10 edits per trial and read the files for them.
- **No clear cost advantage was expected.** The plan's reason was that text search finds the same function names. The author
  of the task had expected 50 to 75% passes. The result was 85% with native tools and 70% with TokenSave.

The nine failed patches:

| Failure | Native tools | TokenSave and rules |
|---|---:|---:|
| The patch does not compile | 3 | 3 |
| The patch compiles, but held-out tests fail | 0 | 3 |

In all three patches with failed tests, the application still prepares a configuration, according to the source check. One also keeps functions that accept it,
and in the other two the editor does not follow a changed option correctly. The records do not hold the patches, so the
exact mistakes are not known. Three cases are too few to say that TokenSave causes such mistakes.

## Limits

- One refactoring in one Rust repository, one model and one agent.
- **Twenty pairs show only large differences in passes.** The result does not prove that both setups are equally good.
- The task was chosen by hand from a filtered list, as the [main README](../../../../README.md) describes, which also says
  what the held-out tests cannot see.
- **Times are unreliable.** Other programs ran on the same computer.
- Costs are Claude Code's estimates.
- As planned, this run is not part of the [mix of eight tasks](../../AGGREGATE.md).

## Calibrations and the stopped run

None of these is pooled. The limits were raised twice before the main run, because a trial had used more than half of them:
first from 40 to 100 turns and from $0.45 to $0.90, then to 150 turns. Each change was posted on the issue first.

| File | Turns allowed | Native: outcome, turns, cost | TokenSave: outcome, turns, cost |
|---|---:|---:|---:|
| [`calibration-1.jsonl`](calibration-1.jsonl) | 40 | stopped by the limit, 41, $0.306 | `pass`, 38, $0.292 |
| [`calibration-2.jsonl`](calibration-2.jsonl) | 100 | `grader_compile_failed`, 40, $0.308 | `pass`, 52, $0.397 |
| [`calibration-3.jsonl`](calibration-3.jsonl) | 150 | `pass`, 38, $0.317 | `pass`, 40, $0.317 |

**The first main run was [stopped](stopped.jsonl)** after 8 of 40 trials by the usage limit of the account. Native tools had passed 3
of 3 valid trials and TokenSave 2 of 4. The plan allowed one complete repetition, which is the run reported here.

## Setup

- **Runner:** debug build of `92a83f9`, SHA-256
  `a3f9be745ea6cded3871d61ac580bfce33a57c6e11787c8553293721acba1b88`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **Repository:** `fe1393cec85678682efe970343188113c2ff8ab8`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 150 turns and $0.90 for each trial. No trial used more than 60 turns or $0.54
- **Charged against the limits:** $13.18 for the main run, $2.53 for the stopped run and $1.99 for the three calibrations,
  together $17.70, of at most $41.42

```sh
tokensave-bench agent run --task helix-terminal-config --arms baseline,tokensave_guided \
  --repetitions 20 --max-turns 150 --trial-budget-cents 90 --total-budget-cents 3690 --seed 948 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 205.2 s | $0.320 | 1,178,666 | 34 | 24 | 0 |
| 19 | TokenSave | `check_failed` | 364.1 s | $0.539 | 2,140,993 | 47 | 25 | 4 |
| 17 | TokenSave | `pass` | 104.0 s | $0.240 | 1,056,113 | 33 | 20 | 3 |
| 17 | Native | `pass` | 152.9 s | $0.311 | 1,345,399 | 38 | 27 | 0 |
| 0 | Native | `grader_compile_failed` | 166.0 s | $0.328 | 1,410,557 | 42 | 33 | 0 |
| 0 | TokenSave | `pass` | 143.4 s | $0.358 | 1,899,119 | 54 | 39 | 4 |
| 14 | TokenSave | `pass` | 149.7 s | $0.361 | 1,801,892 | 47 | 29 | 6 |
| 14 | Native | `grader_compile_failed` | 267.4 s | $0.434 | 2,139,539 | 49 | 34 | 0 |
| 6 | Native | `pass` | 122.0 s | $0.301 | 1,479,091 | 48 | 36 | 0 |
| 6 | TokenSave | `pass` | 135.7 s | $0.297 | 1,464,987 | 46 | 33 | 3 |
| 11 | TokenSave | `pass` | 116.4 s | $0.257 | 1,156,073 | 34 | 20 | 3 |
| 11 | Native | `pass` | 94.6 s | $0.220 | 880,435 | 39 | 29 | 0 |
| 8 | Native | `pass` | 152.9 s | $0.372 | 1,968,144 | 60 | 43 | 0 |
| 8 | TokenSave | `grader_compile_failed` | 212.8 s | $0.430 | 2,278,939 | 54 | 35 | 3 |
| 1 | TokenSave | `check_failed` | 113.1 s | $0.258 | 1,167,566 | 40 | 25 | 3 |
| 1 | Native | `pass` | 222.0 s | $0.380 | 1,612,937 | 40 | 28 | 0 |
| 7 | Native | `pass` | 139.3 s | $0.291 | 1,374,195 | 43 | 31 | 0 |
| 7 | TokenSave | `pass` | 187.2 s | $0.389 | 1,779,471 | 45 | 32 | 3 |
| 15 | TokenSave | `pass` | 144.2 s | $0.296 | 1,315,117 | 43 | 32 | 2 |
| 15 | Native | `pass` | 164.4 s | $0.373 | 1,617,770 | 42 | 32 | 0 |
| 5 | Native | `pass` | 109.5 s | $0.242 | 1,038,169 | 36 | 24 | 0 |
| 5 | TokenSave | `grader_compile_failed` | 113.6 s | $0.254 | 1,198,941 | 39 | 25 | 3 |
| 2 | TokenSave | `pass` | 118.4 s | $0.262 | 1,097,262 | 41 | 25 | 6 |
| 2 | Native | `pass` | 136.1 s | $0.311 | 1,519,576 | 44 | 33 | 0 |
| 18 | Native | `pass` | 137.6 s | $0.319 | 1,454,241 | 39 | 31 | 0 |
| 18 | TokenSave | `pass` | 141.5 s | $0.291 | 1,314,308 | 43 | 26 | 6 |
| 13 | TokenSave | `grader_compile_failed` | 173.1 s | $0.407 | 2,168,417 | 52 | 36 | 4 |
| 13 | Native | `pass` | 114.2 s | $0.280 | 1,288,337 | 40 | 30 | 0 |
| 16 | Native | `pass` | 160.4 s | $0.338 | 1,606,090 | 42 | 34 | 0 |
| 16 | TokenSave | `pass` | 110.3 s | $0.269 | 1,172,703 | 46 | 29 | 7 |
| 9 | TokenSave | `check_failed` | 149.8 s | $0.301 | 1,353,836 | 42 | 28 | 3 |
| 9 | Native | `pass` | 124.7 s | $0.287 | 1,342,796 | 40 | 26 | 0 |
| 10 | Native | `pass` | 131.5 s | $0.294 | 1,327,013 | 38 | 26 | 0 |
| 10 | TokenSave | `pass` | 132.6 s | $0.326 | 1,519,119 | 39 | 21 | 6 |
| 4 | TokenSave | `pass` | 128.9 s | $0.315 | 1,537,917 | 42 | 27 | 3 |
| 4 | Native | `pass` | 156.3 s | $0.329 | 1,348,807 | 36 | 26 | 0 |
| 12 | Native | `pass` | 161.6 s | $0.318 | 1,305,199 | 36 | 26 | 0 |
| 12 | TokenSave | `pass` | 191.8 s | $0.388 | 1,654,519 | 40 | 28 | 2 |
| 3 | TokenSave | `pass` | 154.9 s | $0.305 | 1,422,700 | 40 | 26 | 3 |
| 3 | Native | `grader_compile_failed` | 190.2 s | $0.384 | 1,641,122 | 46 | 28 | 0 |
