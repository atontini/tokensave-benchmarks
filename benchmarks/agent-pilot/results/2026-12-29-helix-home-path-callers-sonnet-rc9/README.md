# The caller search in Rust with Sonnet 5.6, 8.0.0-rc.9, 20 pairs, 2026-12-29

Of three caller searches with Sonnet 5.6, only the one in Rust, `helix-home-path-callers`, was cheaper with TokenSave. It was also the
only one with 8.0.0-rc.8. Is the saving still there with rc.9 (Refs #107)? The [plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8173338397)
was posted before the first trial.

## Result

**Yes. TokenSave and its rules cost 42% less, and all 40 answers were correct.** The planned criterion for a saving is met.

| Compared with native tools, paired by repetition | rc.9, this run | [rc.8](../2026-12-27-helix-sonnet-isolated-rc8) |
|---|---:|---:|
| **Cost ratio** | **0.58** (0.55 to 0.61) | 0.63 (0.58 to 0.69) |
| **Passes, TokenSave and native** | 20 and 20 of 20 | 20 and 20 of 20 |
| Ratio of input tokens | 1.02 (0.95 to 1.09) | 1.03 (0.97 to 1.10) |
| Ratio of output tokens | 0.64 (0.61 to 0.66) | 0.67 (0.62 to 0.72) |
| Ratio of agent time | 0.73 (0.70 to 0.77) | 0.73 (0.69 to 0.77) |
| Ratio of agent time and index preparation | 0.96 (0.92 to 1.00) | 0.98 (0.93 to 1.03) |

The ratios are geometric means with a 95% t interval on their logarithms, over all 20 pairs. TokenSave was cheaper in all 20. The two
runs are not pooled. rc.8 did not run again here, so this is no test of rc.9 against rc.8.

| | Native tools | TokenSave and rules |
|---|---:|---:|
| Passed | 20 of 20 | 20 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $1.35 | $0.78 |
| Cost per pass | $0.068 | $0.039 |
| Median input tokens | 33,982 | 34,543 |
| Tokens written to the cache, mean | 12,324 | 6,476 |
| Output tokens, mean | 1,601 | 1,024 |
| Tool results per trial, mean | 24 KB | 11 KB |
| Median agent time | 14.5 s | 10.6 s |
| Median native retrieval calls | 6 | 0 |
| Median TokenSave calls | n/a | 3 |
| Median turns | 7 | 4 |
| Failed tool calls, all trials | 0 | 0 |

## The three caller searches with Sonnet and rc.9

| Task | Language | Cost ratio | Tool results per trial, native | Tool results per trial, TokenSave |
|---|---|---:|---:|---:|
| `helix-home-path-callers` | Rust | 0.58 (0.55 to 0.61) | 24 KB | 11 KB |
| [`gh-clone-address-callers`](../2026-12-29-gh-clone-address-callers-sonnet-rc9) | Go | 1.13 (1.02 to 1.26) | 16 KB | 17 KB |
| [`excalidraw-json-copy-callers`](../2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | TypeScript | 1.35 (1.25 to 1.45) | 8 KB | 19 KB |

- **The version does not explain the different directions.** All three now ran with rc.9.
- **TokenSave was cheaper where native tools needed more text than it did.** This order was noticed after the results. Three tasks
  are too few to show a rule. They also differ in language, repository and number of callers.
- **No general saving in caller searches is shown for Sonnet.** One of three was cheaper, two were dearer.

## Two more observations

Both were looked at after the results were known.

- **No agent checked the callers again with `Grep`,** but all 20 made one exact search with `tokensave_search` (1,597 bytes). The last lines of a `tokensave_search` answer list the types of files that were not searched.

  | Task | Code files of the language in this list | TokenSave trials with a `Grep` |
  |---|---|---:|
  | Rust | none | 0 of 20 |
  | TypeScript | none | 2 of 20 |
  | Go | 74, all in `.github` | 20 of 20 |

  The warning as such is not enough: agents see it in all three tasks. The idea is that they react when the list names files of the
  language they search. It is still not tested. In TypeScript, one hidden JavaScript file is also missing in the index, but the
  list shows only the eight most frequent types.
- **The answer of `tokensave_callers` was three times as large in 6 of 20 trials:** 14,066 instead of 4,678 bytes. Asked by name, it also lists a test with
  the same name, `tests::expand_tilde`. All eight calls under this test are marked `other`, because they belong to the real function,
  and then follow again under that one. Asked by node ID, the first list is missing. The rc.8 run
  had the same size, also in 6 of 20 trials.

## Limits

- One question, one repository, one model and one agent for this run.
- All answers were correct, so the run says nothing about differences in correctness.
- Costs are Claude Code's estimates. No other benchmarks, builds or tests were started during the trials. GitHub commands and
  small checks of records ran.
- This run is not part of the [mix of eight tasks](../../AGGREGATE.md).

## Setup

- **Runner:** debug build of `c88da23`, SHA-256
  `c441972ef796effe1b0a82573baabc9f1ec2f9fe4f421fd10297f44c5377b3e3`. The rc.8 run used an older runner.
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-sonnet-5-6`. **Repository:** `a05c151bb6e8e9c65ec390b0ae2afe7a5efd619b`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 30 turns and $0.70 for each trial, as in the rc.8 run. No trial used more than 7 turns or $0.09
- **Calibration:** [one repetition](calibration.jsonl), not pooled. Both trials passed, for $0.071 (native) and $0.048 (TokenSave)
- **Charged against the limits:** $2.33 for the main run and $0.14 for the calibration, together $2.47, of at most $30.80

```sh
tokensave-bench agent run --task helix-home-path-callers --arms baseline,tokensave_guided --model sonnet-5-6 \
  --repetitions 20 --trial-budget-cents 70 --total-budget-cents 2870 --seed 954 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Output tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 15 | Native | `pass` | 18.2 s | $0.067 | 29,263 | 1,634 | 6 | 5 | 0 |
| 15 | TokenSave | `pass` | 11.4 s | $0.037 | 34,543 | 1,055 | 4 | 0 | 3 |
| 14 | TokenSave | `pass` | 10.0 s | $0.045 | 36,047 | 904 | 4 | 0 | 3 |
| 14 | Native | `pass` | 15.3 s | $0.079 | 46,234 | 1,569 | 7 | 6 | 0 |
| 2 | Native | `pass` | 14.3 s | $0.066 | 34,768 | 1,560 | 7 | 6 | 0 |
| 2 | TokenSave | `pass` | 12.1 s | $0.040 | 47,057 | 1,048 | 4 | 0 | 3 |
| 19 | TokenSave | `pass` | 9.5 s | $0.033 | 33,087 | 923 | 4 | 0 | 3 |
| 19 | Native | `pass` | 13.5 s | $0.065 | 28,832 | 1,663 | 6 | 5 | 0 |
| 13 | Native | `pass` | 14.8 s | $0.062 | 33,672 | 1,550 | 7 | 6 | 0 |
| 13 | TokenSave | `pass` | 9.9 s | $0.034 | 33,079 | 1,035 | 4 | 0 | 3 |
| 3 | TokenSave | `pass` | 9.8 s | $0.046 | 36,242 | 980 | 4 | 0 | 3 |
| 3 | Native | `pass` | 15.3 s | $0.066 | 34,768 | 1,729 | 7 | 6 | 0 |
| 17 | Native | `pass` | 13.9 s | $0.064 | 28,832 | 1,544 | 6 | 5 | 0 |
| 17 | TokenSave | `pass` | 10.6 s | $0.035 | 33,356 | 1,027 | 4 | 0 | 3 |
| 12 | TokenSave | `pass` | 11.6 s | $0.037 | 33,398 | 1,185 | 4 | 0 | 3 |
| 12 | Native | `pass` | 14.9 s | $0.065 | 34,243 | 1,552 | 7 | 6 | 0 |
| 18 | Native | `pass` | 14.9 s | $0.083 | 47,191 | 1,603 | 7 | 6 | 0 |
| 18 | TokenSave | `pass` | 14.0 s | $0.039 | 46,492 | 1,077 | 4 | 0 | 3 |
| 4 | TokenSave | `pass` | 11.4 s | $0.046 | 36,100 | 980 | 4 | 0 | 3 |
| 4 | Native | `pass` | 14.9 s | $0.079 | 45,658 | 1,635 | 7 | 6 | 0 |
| 7 | Native | `pass` | 14.5 s | $0.064 | 34,026 | 1,629 | 7 | 6 | 0 |
| 7 | TokenSave | `pass` | 10.1 s | $0.037 | 34,543 | 1,009 | 4 | 0 | 3 |
| 1 | TokenSave | `pass` | 9.4 s | $0.045 | 36,116 | 946 | 4 | 0 | 3 |
| 1 | Native | `pass` | 14.1 s | $0.078 | 45,151 | 1,548 | 7 | 6 | 0 |
| 16 | Native | `pass` | 14.7 s | $0.063 | 33,811 | 1,548 | 7 | 6 | 0 |
| 16 | TokenSave | `pass` | 10.1 s | $0.034 | 33,371 | 971 | 4 | 0 | 3 |
| 11 | TokenSave | `pass` | 11.1 s | $0.034 | 33,115 | 1,003 | 4 | 0 | 3 |
| 11 | Native | `pass` | 13.9 s | $0.063 | 33,798 | 1,557 | 7 | 6 | 0 |
| 6 | Native | `pass` | 14.1 s | $0.060 | 33,241 | 1,573 | 7 | 6 | 0 |
| 6 | TokenSave | `pass` | 10.7 s | $0.039 | 34,922 | 1,113 | 4 | 0 | 3 |
| 0 | TokenSave | `pass` | 10.9 s | $0.037 | 34,533 | 1,051 | 4 | 0 | 3 |
| 0 | Native | `pass` | 13.3 s | $0.064 | 28,562 | 1,617 | 6 | 5 | 0 |
| 5 | Native | `pass` | 13.9 s | $0.066 | 28,632 | 1,654 | 6 | 5 | 0 |
| 5 | TokenSave | `pass` | 10.7 s | $0.035 | 33,403 | 1,033 | 4 | 0 | 3 |
| 10 | TokenSave | `pass` | 10.8 s | $0.047 | 36,105 | 1,116 | 4 | 0 | 3 |
| 10 | Native | `pass` | 13.3 s | $0.063 | 33,937 | 1,500 | 7 | 6 | 0 |
| 8 | Native | `pass` | 14.5 s | $0.065 | 34,255 | 1,649 | 7 | 6 | 0 |
| 8 | TokenSave | `pass` | 9.8 s | $0.046 | 36,292 | 1,007 | 4 | 0 | 3 |
| 9 | TokenSave | `pass` | 9.8 s | $0.035 | 33,377 | 1,015 | 4 | 0 | 3 |
| 9 | Native | `pass` | 14.8 s | $0.070 | 41,367 | 1,704 | 7 | 6 | 0 |
