# The caller search in Go with Sonnet 5.6, 8.0.0-rc.9, 20 pairs, 2026-12-29

With Sonnet 5.6, two caller searches disagreed: TokenSave cost [37% less in Rust](../2026-12-27-helix-sonnet-isolated-rc8) and
[35% more in TypeScript](../2026-12-29-excalidraw-json-copy-callers-sonnet-rc9). This run adds a third one, `gh-clone-address-callers` in the GitHub command line tool (Refs #107).
The [plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8172860460) was posted before the first trial with Sonnet.

> **Later run:** the caller search in Rust was [repeated with rc.9](../2026-12-29-helix-home-path-callers-sonnet-rc9). TokenSave cost 42% less there, so the
> direction depends on the task and not on the version.

## Result

**TokenSave and its rules cost 13% more, and all 40 answers were correct.** The planned criterion for a higher cost is met.

| Compared with native tools, paired by repetition | Result |
|---|---:|
| **Cost ratio** | **1.13** (1.02 to 1.26) |
| **Passes** | 20 and 20 of 20 |
| Ratio of input tokens | 1.80 (1.62 to 2.00) |
| Ratio of output tokens | 1.12 (1.01 to 1.25) |
| Ratio of agent time | 1.12 (1.03 to 1.20) |
| Ratio of agent time and index preparation | 1.67 (1.58 to 1.78) |
| Ratio of turns | 1.35 (1.24 to 1.46) |

The ratios are geometric means with a 95% t interval on their logarithms, over all 20 pairs. The interval of the cost ends close
to 1, so the difference may be small. No single pair decides it: without any one of them, the interval stays above 1, at the
lowest from 1.002. This was checked after the results were known. 16 of the 20 pairs were dearer with TokenSave.

| | Native tools | TokenSave and rules |
|---|---:|---:|
| Passed | 20 of 20 | 20 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $1.03 | $1.17 |
| Cost per pass | $0.051 | $0.058 |
| Median input tokens | 33,060 | 61,060 |
| Tokens read from the cache, mean | 25,593 | 52,563 |
| Tokens written to the cache, mean | 9,134 | 9,767 |
| Tokens of context at the first model call, mean | 5,525 | 9,464 |
| Tool results per trial, mean | 16 KB | 17 KB |
| Median agent time | 12.3 s | 13.2 s |
| Median native retrieval calls | 3 | 1 |
| Median TokenSave calls | n/a | 3 |
| Median turns | 4 | 5 |
| Failed tool calls, all trials | 0 | 0 |

## What the records show

All of this was looked at after the results were known.

- **Sonnet was not misled.** With Haiku, many TokenSave trials asked for the callers of a similar function, `remoteURL`. No answer
  of `tokensave_callers` in this run has the size of that list. All 20 agents got the callers of the right one, `FormatRemoteURL`.
- **The likely main source of the higher cost is one more model call with a larger context.** TokenSave starts with 3,939 more tokens
  before the first search, as in the TypeScript run, and sends them again with every call. So it reads twice as many tokens from the
  cache. These are cheap, which fits 80% more input but only 13% more cost. Tool results are about equal in size.
- **All 20 TokenSave agents checked the callers twice.** After `tokensave_callers`, each has a `tokensave_search` result of 1,998 bytes and then a
  `Grep` result of 1,371 bytes. Exact searches for `FormatRemoteURL` with both tools give these sizes, and both list every call.

**A possible reason for the second check:** the answer of `tokensave_search` ends with a warning that 456 files were not searched, 74 of them
Go files, and that "this result may be incomplete".

- All 74 are in the hidden folder `.github` and have nothing to do with the question. The warning does not say where they are.
- In the TypeScript run, the same warning names no `.ts` or `.tsx` files among the most frequent types, and only 2 of 20 agents used
  `Grep` at all.
- This is an idea and not a finding. Whether a clearer warning would save the second check was not tested.

| The callers of `FormatRemoteURL` | Size | Names the calling functions |
|---|---:|---|
| `tokensave_callers` by name, in 14 of 20 trials: 11 callers, one of them in test code | 8,995 bytes | yes |
| `tokensave_callers` by node ID, in the other 6 trials | 6,714 bytes | yes |
| Text search for the name and all function headers in the seven files, in all 20 native trials | 11,725 bytes | yes |
| Text search for the name only | 1,371 bytes | no |

So for this question, the answer of `tokensave_callers` is smaller than what native agents needed. One TokenSave trial (repetition 19) first got an
answer of 14,333 bytes, which could not be reproduced.

## The three caller searches with Sonnet

| Task | Language | TokenSave | Cost ratio | Passes, TokenSave and native |
|---|---|---|---:|---:|
| [`helix-home-path-callers`](../2026-12-27-helix-sonnet-isolated-rc8) | Rust | rc.8 | 0.63 (0.58 to 0.69) | 20 and 20 of 20 |
| [`excalidraw-json-copy-callers`](../2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | TypeScript | rc.9 | 1.35 (1.25 to 1.45) | 20 and 20 of 20 |
| `gh-clone-address-callers` | Go | rc.9 | 1.13 (1.02 to 1.26) | 20 and 20 of 20 |

- **No general saving in caller searches is shown for Sonnet.** One of three was cheaper with TokenSave, two were dearer.
- **With Haiku, all three were cheaper** with TokenSave, by 54% to 72% in the first runs with rc.9.
- The runs are not pooled. They differ in repository, language, task and partly in the version, so the reason for the
  different directions is not known.

## Limits

- One question, one repository, one model and one agent for this run.
- All answers were correct, so the run says nothing about differences in correctness.
- Costs are Claude Code's estimates. No other benchmarks, builds or tests were started during the trials. A review of
  another report ran during the calibration and ended before the main run. Small edits and checks of records ran during the main run.
- The search arguments are not recorded. A matching size does not prove that a search was the same.
- This run is not part of the [mix of eight tasks](../../AGGREGATE.md).

## Setup

- **Runner:** debug build of `c88da23`, SHA-256
  `c441972ef796effe1b0a82573baabc9f1ec2f9fe4f421fd10297f44c5377b3e3`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-sonnet-5-6`. **Repository:** `2f28d66fec4786d7e0fe6e549407932b73435b81`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 100 turns and $0.45 for each trial. No trial used more than 8 turns or $0.10
- **Calibration:** [one repetition](calibration.jsonl), not pooled. Both trials passed, for $0.052 (native) and $0.051 (TokenSave)
- **Charged against the limits:** $2.43 for the main run and $0.13 for the calibration, together $2.56, of at most $19.80

```sh
tokensave-bench agent run --task gh-clone-address-callers --arms baseline,tokensave_guided --model sonnet-5-6 \
  --repetitions 20 --max-turns 100 --trial-budget-cents 45 --total-budget-cents 1845 --seed 953 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Output tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 10 | TokenSave | `pass` | 15.3 s | $0.058 | 68,964 | 1,712 | 6 | 2 | 3 |
| 10 | Native | `pass` | 11.7 s | $0.044 | 30,909 | 1,090 | 4 | 3 | 0 |
| 13 | Native | `pass` | 11.1 s | $0.070 | 49,342 | 1,124 | 4 | 3 | 0 |
| 13 | TokenSave | `pass` | 11.6 s | $0.047 | 51,071 | 1,144 | 5 | 1 | 3 |
| 16 | TokenSave | `pass` | 11.5 s | $0.051 | 53,938 | 1,137 | 5 | 1 | 3 |
| 16 | Native | `pass` | 11.9 s | $0.051 | 34,103 | 1,332 | 4 | 3 | 0 |
| 5 | Native | `pass` | 12.6 s | $0.052 | 26,365 | 1,627 | 5 | 4 | 0 |
| 5 | TokenSave | `pass` | 12.9 s | $0.063 | 60,696 | 1,429 | 5 | 1 | 3 |
| 8 | TokenSave | `pass` | 13.0 s | $0.054 | 53,811 | 1,421 | 5 | 1 | 3 |
| 8 | Native | `pass` | 13.2 s | $0.053 | 34,160 | 1,402 | 5 | 4 | 0 |
| 18 | Native | `pass` | 13.2 s | $0.051 | 34,317 | 1,358 | 4 | 3 | 0 |
| 18 | TokenSave | `pass` | 16.7 s | $0.060 | 69,591 | 1,770 | 7 | 3 | 3 |
| 3 | TokenSave | `pass` | 15.1 s | $0.063 | 71,842 | 1,444 | 6 | 2 | 3 |
| 3 | Native | `pass` | 12.1 s | $0.053 | 35,483 | 1,371 | 4 | 3 | 0 |
| 9 | Native | `pass` | 11.1 s | $0.043 | 30,874 | 1,028 | 4 | 3 | 0 |
| 9 | TokenSave | `pass` | 11.6 s | $0.061 | 61,015 | 1,113 | 5 | 1 | 3 |
| 12 | TokenSave | `pass` | 11.9 s | $0.061 | 61,104 | 1,126 | 5 | 1 | 3 |
| 12 | Native | `pass` | 12.6 s | $0.050 | 33,409 | 1,385 | 4 | 3 | 0 |
| 7 | Native | `pass` | 11.3 s | $0.079 | 54,337 | 1,174 | 5 | 4 | 0 |
| 7 | TokenSave | `pass` | 16.1 s | $0.061 | 70,170 | 1,796 | 7 | 3 | 3 |
| 19 | TokenSave | `pass` | 13.5 s | $0.091 | 70,623 | 1,527 | 6 | 1 | 4 |
| 19 | Native | `pass` | 10.1 s | $0.045 | 32,360 | 983 | 4 | 3 | 0 |
| 0 | Native | `pass` | 13.1 s | $0.054 | 34,089 | 1,536 | 5 | 4 | 0 |
| 0 | TokenSave | `pass` | 14.8 s | $0.059 | 71,714 | 1,458 | 6 | 2 | 3 |
| 17 | TokenSave | `pass` | 10.9 s | $0.047 | 51,832 | 1,022 | 5 | 1 | 3 |
| 17 | Native | `pass` | 10.4 s | $0.045 | 32,048 | 1,049 | 4 | 3 | 0 |
| 15 | Native | `pass` | 14.5 s | $0.054 | 37,234 | 1,242 | 4 | 3 | 0 |
| 15 | TokenSave | `pass` | 12.1 s | $0.048 | 51,819 | 1,140 | 5 | 1 | 3 |
| 14 | TokenSave | `pass` | 15.5 s | $0.059 | 69,919 | 1,585 | 7 | 3 | 3 |
| 14 | Native | `pass` | 11.0 s | $0.050 | 35,721 | 1,022 | 4 | 3 | 0 |
| 4 | Native | `pass` | 11.3 s | $0.044 | 31,349 | 1,021 | 4 | 3 | 0 |
| 4 | TokenSave | `pass` | 13.4 s | $0.052 | 51,903 | 1,493 | 5 | 1 | 3 |
| 11 | TokenSave | `pass` | 11.4 s | $0.050 | 53,771 | 1,033 | 5 | 1 | 3 |
| 11 | Native | `pass` | 12.6 s | $0.046 | 32,710 | 1,072 | 4 | 3 | 0 |
| 6 | Native | `pass` | 12.5 s | $0.047 | 30,772 | 1,402 | 4 | 3 | 0 |
| 6 | TokenSave | `pass` | 18.2 s | $0.068 | 79,998 | 1,917 | 8 | 3 | 4 |
| 2 | TokenSave | `pass` | 15.1 s | $0.061 | 69,861 | 1,456 | 6 | 2 | 3 |
| 2 | Native | `pass` | 14.1 s | $0.049 | 32,649 | 1,355 | 4 | 3 | 0 |
| 1 | Native | `pass` | 12.9 s | $0.045 | 32,474 | 1,006 | 4 | 3 | 0 |
| 1 | TokenSave | `pass` | 12.2 s | $0.050 | 53,137 | 1,097 | 5 | 1 | 3 |
