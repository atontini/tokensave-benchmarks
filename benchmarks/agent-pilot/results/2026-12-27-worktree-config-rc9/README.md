# A second bug fix, 8.0.0-rc.9, 20 pairs, 2026-12-27

Does TokenSave also save cost on a bug fix whose report does not name the place? The only earlier saving on a
bug fix in the sandbox was uncertain (Refs #107, #52). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8128230646) was posted
before any paid call of this run.

The task is `worktree-config`. The prompt describes the symptom: a Git worktree loses its own settings when
its index is created for the first time. The agent has to find the cause in TokenSave Core and fix it.
Held-out tests grade the patch.

A [small run of 20 December](../2026-12-20-bug-tasks) had used the same task. All five repetitions passed, and the arm
with rules cost 19% less in total, but it was cheaper in only three of the five. Its isolation is not verified.

## Result

**TokenSave with its rules cost 38% less, and every patch passed in both arms.** The planned criterion for a
saving is met, because the whole interval is below 1.00.

| Compared with native tools, paired by repetition | Ratio (95% interval) |
|---|---:|
| **Cost** | **0.62** (0.53 to 0.73) |
| Input tokens | 0.69 (0.54 to 0.87) |
| Agent time | 1.12 (0.99 to 1.28), no difference shown |
| **Agent time and index preparation** | **1.20** (1.06 to 1.36), slower |
| Passes, exact McNemar p | 1.00 |

The ratios are geometric means with a 95% t interval on their logarithms.

| | Native tools | TokenSave and rules |
|---|---:|---:|
| Passed | 20 of 20 | 20 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $4.54 | $2.82 |
| **Cost per pass** | **$0.227** | **$0.141** |
| Median input tokens | 670,931 | 473,949 |
| Mean input tokens written to the cache | 62,511 | 28,642 |
| Mean output tokens | 5,891 | 6,500 |
| Median agent time | 54.2 s | 59.5 s |
| Median native retrieval calls | 13 | 8 |
| Median TokenSave calls | n/a | 8 |
| Median turns | 15.5 | 21 |
| Failed tool calls, all trials | 20 | 13 |

- **Where the saving comes from:** less new text entered the context. Text written to the cache costs 20 times
  as much as text read from it, and TokenSave halved that part.
  Of the $1.72 saved, $1.35 are cache writes and $0.43 cache reads. Output cost $0.06 more.
- **It did not reduce the number of steps.** The agents took more turns with TokenSave.
- **It took longer when the index is counted.** Each trial builds a new index, 4.2 s on average. In daily work,
  the index is usually there already.
- **18 of the 20 pairs were cheaper with TokenSave.** The other two cost 3% and 17% more.

## Limits

- One bug in one repository, which is TokenSave's own code. One model and one agent.
- Every patch passed, so the task cannot show a gain in correctness, only a large loss.
- **The times are less reliable than the costs.** A separate build was running during the first trials, and a
  browser was open.
- Costs are Claude Code's estimates.

## Calibration and the stopped attempt

- [`calibration.jsonl`](calibration.jsonl): one repetition, both patches passed, $0.18 with native tools and
  $0.13 with TokenSave. Not pooled.
- [`stopped.json`](stopped.json): the first attempt stopped at the setup check, before any trial. The check asks
  the model to list its loaded instructions and expects `NONE`. Haiku listed eight section titles that look like
  Claude Code's own prompt, and none that names a user or project file. The runner does not save that answer, so
  the file cannot confirm it. The plan did not allow a restart for
  this reason. The
  [change](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8128388495) was posted
  before the restart, with unchanged settings and the unchanged check, which then passed. The
  summary command rejects record files without trials, so this one is stored as reformatted JSON and is not in the
  generated tables.

## Setup

- **Runner:** debug build of `21acb43`, SHA-256
  `28a2a7a2a7c9822c93cd4c204b8de5452dc11015c3505d9a9ae785409d91154b`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **Repository:** `5b7945afc671f7196b757046e88e4d5b7ce87a55`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 40 turns and $0.45 for each trial. Claude Code can report slightly more turns than its limit, as
  in repetition 6
- **Charged against the limits:** $7.60 for the main run, $0.34 for the calibration and $0.01 for the stopped
  attempt, of at most $19.80

```sh
tokensave-bench agent run --task worktree-config --arms baseline,tokensave_guided \
  --repetitions 20 --total-budget-cents 1845 --seed 948 --tokensave <rc.9> --claude <2.1.354> \
  --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 48.8 s | $0.206 | 573,177 | 14 | 11 | 0 |
| 19 | TokenSave | `pass` | 48.1 s | $0.093 | 279,474 | 13 | 7 | 3 |
| 17 | TokenSave | `pass` | 76.4 s | $0.194 | 744,684 | 25 | 7 | 13 |
| 17 | Native | `pass` | 44.7 s | $0.189 | 611,077 | 14 | 11 | 0 |
| 0 | Native | `pass` | 34.0 s | $0.168 | 333,941 | 10 | 8 | 0 |
| 0 | TokenSave | `pass` | 58.7 s | $0.130 | 502,533 | 23 | 7 | 11 |
| 14 | TokenSave | `pass` | 58.4 s | $0.105 | 379,550 | 19 | 6 | 10 |
| 14 | Native | `pass` | 74.5 s | $0.260 | 992,222 | 19 | 17 | 0 |
| 6 | Native | `pass` | 59.0 s | $0.292 | 1,071,960 | 18 | 16 | 0 |
| 6 | TokenSave | `pass` | 90.1 s | $0.246 | 1,206,241 | 42 | 8 | 31 |
| 11 | TokenSave | `pass` | 64.8 s | $0.156 | 672,194 | 27 | 11 | 11 |
| 11 | Native | `pass` | 56.0 s | $0.235 | 850,123 | 17 | 15 | 0 |
| 8 | Native | `pass` | 73.9 s | $0.295 | 1,205,640 | 21 | 18 | 0 |
| 8 | TokenSave | `pass` | 76.0 s | $0.119 | 445,364 | 20 | 11 | 6 |
| 1 | TokenSave | `pass` | 58.2 s | $0.113 | 396,264 | 18 | 10 | 6 |
| 1 | Native | `pass` | 58.3 s | $0.286 | 1,074,075 | 18 | 16 | 0 |
| 7 | Native | `pass` | 55.5 s | $0.202 | 630,942 | 15 | 13 | 0 |
| 7 | TokenSave | `pass` | 67.9 s | $0.175 | 773,741 | 25 | 19 | 3 |
| 15 | TokenSave | `pass` | 53.4 s | $0.112 | 312,065 | 15 | 8 | 5 |
| 15 | Native | `pass` | 49.7 s | $0.197 | 677,337 | 15 | 12 | 0 |
| 5 | Native | `pass` | 52.8 s | $0.237 | 722,653 | 14 | 12 | 0 |
| 5 | TokenSave | `pass` | 61.8 s | $0.142 | 514,605 | 21 | 5 | 11 |
| 2 | TokenSave | `pass` | 77.3 s | $0.171 | 654,814 | 21 | 15 | 3 |
| 2 | Native | `pass` | 46.4 s | $0.241 | 664,524 | 12 | 10 | 0 |
| 18 | Native | `pass` | 45.7 s | $0.182 | 597,300 | 15 | 13 | 0 |
| 18 | TokenSave | `pass` | 86.6 s | $0.214 | 868,273 | 29 | 7 | 17 |
| 13 | TokenSave | `pass` | 51.2 s | $0.111 | 445,318 | 21 | 14 | 4 |
| 13 | Native | `pass` | 63.4 s | $0.366 | 1,696,957 | 24 | 22 | 0 |
| 16 | Native | `pass` | 82.7 s | $0.214 | 875,178 | 25 | 23 | 0 |
| 16 | TokenSave | `pass` | 62.5 s | $0.144 | 555,504 | 26 | 8 | 15 |
| 9 | TokenSave | `pass` | 60.3 s | $0.155 | 579,636 | 25 | 3 | 17 |
| 9 | Native | `pass` | 62.4 s | $0.319 | 1,242,388 | 18 | 15 | 0 |
| 10 | Native | `pass` | 37.6 s | $0.158 | 414,533 | 11 | 9 | 0 |
| 10 | TokenSave | `pass` | 37.2 s | $0.100 | 246,446 | 10 | 7 | 1 |
| 4 | TokenSave | `pass` | 49.1 s | $0.110 | 390,558 | 17 | 12 | 2 |
| 4 | Native | `pass` | 50.3 s | $0.151 | 464,246 | 16 | 14 | 0 |
| 12 | Native | `pass` | 62.2 s | $0.161 | 534,715 | 16 | 13 | 0 |
| 12 | TokenSave | `pass` | 56.0 s | $0.114 | 396,407 | 17 | 10 | 4 |
| 3 | TokenSave | `pass` | 49.5 s | $0.118 | 439,385 | 18 | 4 | 10 |
| 3 | Native | `pass` | 51.1 s | $0.186 | 535,994 | 13 | 11 | 0 |
