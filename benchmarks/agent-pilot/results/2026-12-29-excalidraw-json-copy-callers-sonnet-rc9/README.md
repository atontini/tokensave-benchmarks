# The caller search in TypeScript with Sonnet 5.6, 8.0.0-rc.9, 20 pairs, 2026-12-29

With Haiku 4.5, TokenSave [cost 63% less](../2026-12-29-excalidraw-json-copy-callers-rc9) in `excalidraw-json-copy-callers`, and more of its answers
were correct. Does this also hold for Sonnet 5.6 (Refs #107)? The [plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8172445104) was
posted before the first trial with Sonnet.

## Result

**No. With Sonnet, TokenSave and its rules cost 35% more, and all 40 answers were correct.** The planned criterion for a higher
cost is met.

| Compared with native tools, paired by repetition | Result |
|---|---:|
| **Cost ratio** | **1.35** (1.25 to 1.45) |
| **Passes** | 20 and 20 of 20 |
| Ratio of input tokens | 1.28 (1.15 to 1.43) |
| Ratio of output tokens | 0.77 (0.73 to 0.82) |
| Ratio of agent time | 0.82 (0.77 to 0.87) |
| Ratio of agent time and index preparation | 0.93 (0.88 to 0.99) |
| Ratio of turns | 0.53 (0.50 to 0.57) |

The ratios are geometric means with a 95% t interval on their logarithms, over all 20 pairs.

**Agents were faster with TokenSave:** 18% less time, or 7% less with the time for the index. The times are less reliable than the
costs, because a review ran on the computer during the first minutes.

| | Native tools | TokenSave and rules |
|---|---:|---:|
| Passed | 20 of 20 | 20 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $0.83 | $1.11 |
| Cost per pass | $0.042 | $0.055 |
| Median input tokens | 29,318 | 38,526 |
| Mean tokens written to the cache | 5,329 | 9,657 |
| Mean output tokens | 1,742 | 1,350 |
| Median agent time | 15.4 s | 12.0 s |
| Median native retrieval calls | 7 | 0 |
| Median TokenSave calls | n/a | 3 |
| Median turns | 8 | 4 |
| Failed tool calls, all trials | 0 | 0 |

## Why the result differs from Haiku

All of this was looked at after the results were known.

- **Sonnet did not make the mistake of Haiku.** Each of the 20 native trials has a result of 3,233 bytes, the size of a search for the
  plain name `cloneJSON`. That search lists the call with a type argument, which `cloneJSON(` leaves out.
- **Sonnet needed little text.** Native trials received 8 KB of tool results on average. Native Haiku received 93 KB, because it read
  whole files.
- **TokenSave starts with more context.** At the first model call, before any search, it has 9,502 tokens, against 5,563 with native
  tools. The tool descriptions and the rules are the likely source of these 3,939 tokens. They are sent again with every
  call, partly from the cache, which is cheaper.
- **TokenSave returned more text than native tools.** Its results come to 19 KB for each trial on average, and `tokensave_callers` makes up
  12 KB of them.

**In 15 of 18 calls, the answer of `tokensave_callers` has 14,040 bytes for 16 callers.** The other three have 10,719 bytes. The same call on the same revision gives a text of this size
outside the benchmark:

| The same 16 callers | Size |
|---|---:|
| As returned: indented JSON with 15 fields for each caller | 14,040 bytes |
| The same JSON without indentation | 7,911 bytes |
| One line for each caller, with file, call lines and name | 1,150 bytes |

- Ten of the 16 callers are in test code, which the question excludes.
- [`tokensave-mcp` #58](https://github.com/tokensave-dev/tokensave-mcp/issues/58) already proposes shorter answers.
- **This answer cannot be the only reason.** Two agents did not call `tokensave_callers`, and their trials still cost 8% and 37% more
  than their native partners. Two trials show little more than that.
- Whether shorter answers or fewer tool descriptions would remove the higher cost was not tested.

## What this means

- **The saving with Haiku does not carry over to a stronger model on this task.** This fits the idea that
  a model that searches precisely leaves little to save.
- **It fits the earlier runs with Sonnet only in part.** The [Helix caller search](../2026-12-27-helix-sonnet-isolated-rc8) cost 37% less with TokenSave,
  [`worktree-config`](../2026-12-28-worktree-config-sonnet-rc9) showed no difference, and [`helix-short-hex`](../2026-12-27-helix-short-hex-sonnet-isolated-rc8) cost 14% more.
- **The expectation in the plan was wrong.** It expected a lower cost with TokenSave, only a smaller saving than with Haiku.

## Limits

- One question, one repository, one model and one agent. The runs with Haiku and Sonnet are not pooled.
- The task is easy for a text search, as the [main README](../../../../README.md) says.
- All answers were correct, so the run says nothing about differences in correctness.
- Costs are Claude Code's estimates. No other benchmarks, builds or tests were started during the trials. The review of the
  Haiku report ran at the same time as the first minutes.
- This run is not part of the [mix of eight tasks](../../AGGREGATE.md).

## Setup

- **Runner:** debug build of `c88da23`, SHA-256
  `c441972ef796effe1b0a82573baabc9f1ec2f9fe4f421fd10297f44c5377b3e3`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-sonnet-5-6`. **Repository:** `a2ec2889babf7d2295469c6d90ebe77fae57df84`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 100 turns and $0.45 for each trial. No trial used more than 9 turns or $0.06
- **Calibration:** [one repetition](calibration.jsonl), not pooled. Both trials passed, for $0.044 (native) and $0.092 (TokenSave)
- **Charged against the limits:** $2.14 for the main run and $0.16 for the calibration, together $2.30, of at most $19.80

```sh
tokensave-bench agent run --task excalidraw-json-copy-callers --arms baseline,tokensave_guided --model sonnet-5-6 \
  --repetitions 20 --max-turns 100 --trial-budget-cents 45 --total-budget-cents 1845 --seed 952 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Output tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 8 | Native | `pass` | 17.1 s | $0.053 | 43,324 | 1,995 | 9 | 8 | 0 |
| 8 | TokenSave | `pass` | 13.5 s | $0.059 | 51,561 | 1,431 | 4 | 0 | 3 |
| 2 | TokenSave | `pass` | 13.0 s | $0.057 | 38,482 | 1,450 | 4 | 0 | 3 |
| 2 | Native | `pass` | 13.2 s | $0.037 | 28,601 | 1,574 | 7 | 6 | 0 |
| 1 | Native | `pass` | 13.8 s | $0.040 | 29,330 | 1,629 | 6 | 5 | 0 |
| 1 | TokenSave | `pass` | 11.6 s | $0.055 | 38,587 | 1,276 | 4 | 0 | 3 |
| 15 | TokenSave | `pass` | 13.3 s | $0.054 | 38,294 | 1,242 | 4 | 0 | 3 |
| 15 | Native | `pass` | 17.1 s | $0.045 | 40,416 | 1,780 | 7 | 6 | 0 |
| 4 | Native | `pass` | 15.8 s | $0.038 | 28,365 | 1,769 | 8 | 7 | 0 |
| 4 | TokenSave | `pass` | 11.3 s | $0.055 | 38,482 | 1,266 | 4 | 0 | 3 |
| 3 | TokenSave | `pass` | 11.5 s | $0.055 | 38,488 | 1,303 | 4 | 0 | 3 |
| 3 | Native | `pass` | 14.3 s | $0.035 | 27,897 | 1,669 | 8 | 7 | 0 |
| 10 | Native | `pass` | 14.9 s | $0.037 | 28,020 | 1,775 | 8 | 7 | 0 |
| 10 | TokenSave | `pass` | 11.3 s | $0.052 | 37,342 | 1,308 | 4 | 0 | 3 |
| 12 | TokenSave | `pass` | 10.9 s | $0.053 | 38,325 | 1,202 | 4 | 0 | 3 |
| 12 | Native | `pass` | 15.1 s | $0.038 | 28,285 | 1,791 | 8 | 7 | 0 |
| 0 | Native | `pass` | 15.8 s | $0.048 | 42,358 | 1,773 | 7 | 6 | 0 |
| 0 | TokenSave | `pass` | 15.2 s | $0.051 | 49,083 | 1,702 | 5 | 2 | 2 |
| 13 | TokenSave | `pass` | 13.7 s | $0.058 | 51,638 | 1,352 | 4 | 0 | 3 |
| 13 | Native | `pass` | 14.4 s | $0.041 | 29,542 | 1,624 | 7 | 6 | 0 |
| 16 | Native | `pass` | 15.2 s | $0.037 | 27,989 | 1,817 | 8 | 7 | 0 |
| 16 | TokenSave | `pass` | 12.8 s | $0.050 | 50,534 | 1,410 | 5 | 1 | 3 |
| 17 | TokenSave | `pass` | 15.5 s | $0.059 | 51,609 | 1,471 | 4 | 0 | 3 |
| 17 | Native | `pass` | 13.4 s | $0.039 | 29,305 | 1,474 | 6 | 5 | 0 |
| 7 | Native | `pass` | 14.7 s | $0.036 | 27,945 | 1,745 | 8 | 7 | 0 |
| 7 | TokenSave | `pass` | 12.4 s | $0.057 | 39,323 | 1,304 | 4 | 0 | 3 |
| 19 | TokenSave | `pass` | 11.3 s | $0.056 | 38,496 | 1,359 | 4 | 0 | 3 |
| 19 | Native | `pass` | 16.1 s | $0.042 | 29,335 | 1,793 | 8 | 7 | 0 |
| 9 | Native | `pass` | 15.8 s | $0.055 | 45,689 | 1,747 | 8 | 7 | 0 |
| 9 | TokenSave | `pass` | 11.8 s | $0.056 | 38,519 | 1,349 | 4 | 0 | 3 |
| 11 | TokenSave | `pass` | 12.0 s | $0.055 | 38,482 | 1,242 | 4 | 0 | 3 |
| 11 | Native | `pass` | 16.1 s | $0.057 | 46,365 | 1,826 | 9 | 8 | 0 |
| 18 | Native | `pass` | 15.5 s | $0.034 | 27,642 | 1,681 | 8 | 7 | 0 |
| 18 | TokenSave | `pass` | 14.6 s | $0.059 | 51,600 | 1,413 | 4 | 0 | 3 |
| 6 | TokenSave | `pass` | 12.0 s | $0.055 | 38,532 | 1,309 | 4 | 0 | 3 |
| 6 | Native | `pass` | 14.6 s | $0.035 | 27,893 | 1,702 | 8 | 7 | 0 |
| 14 | Native | `pass` | 16.7 s | $0.043 | 39,545 | 1,819 | 9 | 8 | 0 |
| 14 | TokenSave | `pass` | 11.5 s | $0.054 | 38,514 | 1,220 | 4 | 0 | 3 |
| 5 | TokenSave | `pass` | 11.9 s | $0.058 | 39,485 | 1,391 | 5 | 0 | 4 |
| 5 | Native | `pass` | 16.0 s | $0.042 | 38,863 | 1,865 | 9 | 8 | 0 |
