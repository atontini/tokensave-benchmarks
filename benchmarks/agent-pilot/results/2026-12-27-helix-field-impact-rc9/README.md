# Impact question in Helix with 8.0.0-rc.9, 20 repetitions, 2026-12-27

Does the result of `helix-field-impact` hold with the known leaks closed and the current release? This
repeats the [run of 2026-12-22](../2026-12-22-helix-field-impact-20), whose isolation was not verified
(Refs #104, #52, #3). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8118664594) and its
[correction](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8118832935)
were posted before this run.

A small options struct in `helix-tui` gains a second public field without a default. The agent lists
every function that would have to be edited: six in `helix-term`, two in `helix-tui`. Only the exact set
passes.

## Result

**TokenSave shows no benefit on this task, as before.**

- **Cost: no difference is shown.** rc.9 cost 0.99 times as much as native tools (95% interval 0.83 to
  1.18).
- **Correctness: no difference is shown.** rc.9 passed 9 of 20 trials and native tools 8. Only rc.9 passed
  in 5 repetitions and only native tools in 4 (McNemar p = 1.0).
- **The gap of the earlier run did not come back.** There, 8 trials passed with TokenSave and 3 with
  native tools, which was not significant either.
- **The run measures TokenSave's nine core read-only tools.** The benchmark blocks a further tool that
  lists struct literals. That does not explain the result, because the tools that agents had can find
  every place ([below](#could-the-agents-find-every-place)).

| rc.9 divided by native tools, paired by repetition | Ratio | 95% interval | Lower in |
|---|---:|---:|---:|
| **Cost** | **0.99** | 0.83 to 1.18 | 9 of 20 |
| Total input tokens | 1.08 | 0.76 to 1.54 | 10 of 20 |
| Output tokens | 0.99 | 0.85 to 1.14 | 12 of 20 |
| Agent time | 0.99 | 0.86 to 1.13 | 9 of 20 |
| Agent time and index preparation | 1.03 | 0.90 to 1.18 | 9 of 20 |

Ratios are geometric means over all 20 repetitions, failed trials included, with a t interval on their
logarithms. Without any single repetition, the cost ratio stays between 0.96 and 1.03.

| | Native tools | rc.9 |
|---|---:|---:|
| Passed | 8 of 20 | 9 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $3.761 | $3.768 |
| Cost per pass | $0.470 | $0.419 |
| Cost of a trial | $0.114 to $0.294 | $0.088 to $0.317 |
| Median input tokens | 691,640 | 712,368 |
| of these, read from the cache | 649,626 | 683,594 |
| of these, written to the cache | 38,608 | 32,827 |
| Median output tokens | 9,114 | 10,012 |
| Median agent time | 88.0 s | 94.5 s |
| Mean index preparation | n/a | 3.5 s |
| Native retrieval calls, all trials | 459 | 200 |
| TokenSave calls, all trials | n/a | 330 |
| Mean size of all tool responses in a trial | 74,421 bytes | 59,716 bytes |
| Input tokens of the first call | 6,762 to 6,765 | 9,661 to 9,663 |

The medians of the token types do not add up to the median of the total. The lower cost per pass rests on
one more pass and is no evidence of a saving.

## Why trials failed

| Reason | Native tools | rc.9 |
|---|---:|---:|
| Missed the 6 functions in `helix-term` | 5 | 4 |
| Missed the 2 functions in `helix-tui` | 6 | 3 |
| Missed all 8 | 1 | 1 |
| Turn limit of 40 reached | 0 | 3 |
| **Failed** | **12** | **11** |

Both arms fail in the same two ways as in the earlier run: they find only one half of the
answer. In 5 of the 12 wrong native answers and 5 of the 8 wrong rc.9 answers, they also named one
function that does not belong.

## How TokenSave was used

- **Mostly to read files:** 227 of the 330 TokenSave calls were `tokensave_read`. Agents made 79 searches,
  20 context calls, 3 calls for callers and 1 for a function body.
- **Callers do not answer this question.** A struct literal is not a call. In a free check,
  `tokensave_callers` found the struct and reported no callers and no references.
- **8 of 227 reads failed,** in 5 trials. None was rejected for an unknown parameter name, because those
  messages are longer than 330 bytes and these have 91 to 141. The records do not keep the text.

## Could the agents find every place?

**Yes, in both arms.** In a free check outside the benchmark, a literal `tokensave_search` for `Wrap {`
with rc.9 and a limit of 50 returned 18 lines. They include all nine places of the expected answer. A native `Grep` finds the
same lines.

**But not with the default limit.** The search shows 10 results by default and says that the list is
truncated. The two places in `helix-tui` are not among them. The records keep no arguments, so they do not
show whether this caused any of the misses.

**One tool was out of reach.** TokenSave also has `tokensave_constructors`, which lists every place where a struct is built. It is not among
the tools that the server lists at the start. An agent finds it through `tokensave_more`, and the
benchmark denies that tool, because it also leads to tools that edit files or run tests.
The tool itself is not on the benchmark's list of allowed tools either.

In a free check, one call on the same Helix revision returned 13 places:

- all 7 places in the 6 expected `helix-term` functions, one of which builds the struct twice;
- none of the 2 expected `helix-tui` functions. They take the struct apart in an `if let` pattern, and the
  tool says that it ignores such patterns;
- 6 places that the question excludes: 3 in documentation examples and 3 in commented-out
  tests.

So its answer is less complete than the literal search that agents could already make.

## Limits

- One question, one model, one repository. Agents could not compile the code.
- 20 repetitions find a cost increase of about a third in four of five cases
  ([thresholds](../../RELEASES.md#cost-thresholds)). Smaller differences can stay hidden.
- The release and the sandbox both changed since the earlier run, so a difference between the two runs
  cannot be assigned to either. They are not pooled.
- Costs are Claude Code's estimates. No builds ran on the machine during the trials.

## A start with the wrong turn limit

The first start used the task's default of 30 turns instead of the planned 40, because the option was
missing. It was stopped during its third trial for that reason and not because of results. Its records are
published and not pooled:

- [`calibration-30-turns.jsonl`](calibration-30-turns.jsonl): one repetition, both answers wrong, no harness
  error, $0.36 charged
- [`stopped-30-turns.jsonl`](stopped-30-turns.jsonl): one repetition, native tools gave a wrong answer and
  rc.9 passed, $0.26 charged. The third trial has no record; it can have cost at most $0.45.

The calibration was not repeated, because only the turn limit changed.

## Setup

- **Runner:** debug build of `21acb43`, SHA-256
  `28a2a7a2a7c9822c93cd4c204b8de5452dc11015c3505d9a9ae785409d91154b`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`, with the rules
  that it installs
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **Helix:** `a05c151bb6e8e9c65ec390b0ae2afe7a5efd619b`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Charged against the limits:** $7.72 for the main run and $0.62 for the first start, plus the trial
  without a record, of at most $19.80

```sh
tokensave-bench agent run --task helix-field-impact --arms baseline,tokensave_guided \
  --repetitions 20 --max-turns 40 --trial-budget-cents 45 --total-budget-cents 1845 --seed 948 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Turns | Native calls | TokenSave calls | Index |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 93.6 s | $0.239 | 1,074,906 | 33 | 32 | 0 | n/a |
| 19 | rc.9 | `wrong_answer` | 88.1 s | $0.212 | 979,897 | 32 | 4 | 26 | 3.3 s |
| 17 | rc.9 | `wrong_answer` | 58.1 s | $0.098 | 270,015 | 13 | 8 | 4 | 4.0 s |
| 17 | Native | `wrong_answer` | 79.1 s | $0.126 | 319,511 | 16 | 15 | 0 | n/a |
| 0 | Native | `pass` | 95.0 s | $0.232 | 920,728 | 27 | 26 | 0 | n/a |
| 0 | rc.9 | `pass` | 106.1 s | $0.273 | 1,217,477 | 33 | 8 | 24 | 4.5 s |
| 14 | rc.9 | `agent_failed` | 96.2 s | $0.206 | 976,324 | 41 | 10 | 29 | 4.4 s |
| 14 | Native | `wrong_answer` | 116.6 s | $0.294 | 1,337,686 | 35 | 34 | 0 | n/a |
| 6 | Native | `pass` | 85.3 s | $0.234 | 912,654 | 37 | 36 | 0 | n/a |
| 6 | rc.9 | `pass` | 126.5 s | $0.244 | 811,676 | 23 | 17 | 5 | 3.8 s |
| 11 | rc.9 | `wrong_answer` | 62.0 s | $0.136 | 395,035 | 18 | 12 | 5 | 3.9 s |
| 11 | Native | `wrong_answer` | 61.9 s | $0.114 | 265,046 | 13 | 12 | 0 | n/a |
| 8 | Native | `wrong_answer` | 112.2 s | $0.209 | 688,403 | 24 | 23 | 0 | n/a |
| 8 | rc.9 | `agent_failed` | 105.0 s | $0.266 | 1,351,846 | 41 | 16 | 23 | 3.3 s |
| 1 | rc.9 | `wrong_answer` | 95.5 s | $0.151 | 272,885 | 13 | 3 | 8 | 3.3 s |
| 1 | Native | `wrong_answer` | 92.1 s | $0.232 | 1,099,341 | 35 | 34 | 0 | n/a |
| 7 | Native | `wrong_answer` | 83.9 s | $0.198 | 859,796 | 30 | 29 | 0 | n/a |
| 7 | rc.9 | `wrong_answer` | 91.4 s | $0.174 | 688,169 | 30 | 22 | 7 | 3.3 s |
| 15 | rc.9 | `pass` | 95.4 s | $0.192 | 806,822 | 30 | 3 | 26 | 3.2 s |
| 15 | Native | `pass` | 78.7 s | $0.180 | 676,062 | 24 | 23 | 0 | n/a |
| 5 | Native | `wrong_answer` | 103.1 s | $0.147 | 329,037 | 14 | 13 | 0 | n/a |
| 5 | rc.9 | `pass` | 107.8 s | $0.250 | 1,153,681 | 37 | 9 | 26 | 3.2 s |
| 2 | rc.9 | `agent_failed` | 146.1 s | $0.317 | 1,430,834 | 41 | 10 | 29 | 3.3 s |
| 2 | Native | `pass` | 80.9 s | $0.194 | 808,587 | 28 | 27 | 0 | n/a |
| 18 | Native | `wrong_answer` | 88.6 s | $0.146 | 388,869 | 17 | 16 | 0 | n/a |
| 18 | rc.9 | `pass` | 94.6 s | $0.177 | 676,462 | 27 | 4 | 22 | 3.2 s |
| 13 | rc.9 | `wrong_answer` | 48.1 s | $0.088 | 222,282 | 12 | 0 | 10 | 3.3 s |
| 13 | Native | `pass` | 87.9 s | $0.198 | 738,295 | 24 | 23 | 0 | n/a |
| 16 | Native | `wrong_answer` | 64.1 s | $0.123 | 394,981 | 19 | 18 | 0 | n/a |
| 16 | rc.9 | `pass` | 94.5 s | $0.179 | 736,568 | 31 | 26 | 4 | 3.3 s |
| 9 | rc.9 | `wrong_answer` | 53.0 s | $0.114 | 331,696 | 14 | 7 | 6 | 3.2 s |
| 9 | Native | `pass` | 68.2 s | $0.170 | 494,020 | 26 | 25 | 0 | n/a |
| 10 | Native | `wrong_answer` | 84.9 s | $0.117 | 218,122 | 11 | 10 | 0 | n/a |
| 10 | rc.9 | `pass` | 72.2 s | $0.140 | 404,558 | 20 | 16 | 3 | 3.3 s |
| 4 | rc.9 | `pass` | 76.9 s | $0.159 | 438,708 | 33 | 6 | 25 | 3.2 s |
| 4 | Native | `pass` | 123.9 s | $0.269 | 1,158,523 | 34 | 33 | 0 | n/a |
| 12 | Native | `wrong_answer` | 88.1 s | $0.198 | 694,876 | 21 | 20 | 0 | n/a |
| 12 | rc.9 | `pass` | 74.6 s | $0.154 | 549,820 | 36 | 13 | 21 | 3.3 s |
| 3 | rc.9 | `wrong_answer` | 110.1 s | $0.240 | 1,115,726 | 35 | 6 | 27 | 3.3 s |
| 3 | Native | `wrong_answer` | 91.5 s | $0.140 | 229,643 | 11 | 10 | 0 | n/a |
