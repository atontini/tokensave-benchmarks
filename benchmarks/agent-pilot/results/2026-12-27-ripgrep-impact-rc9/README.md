# Impact question in ripgrep with 8.0.0-rc.9, 20 repetitions, 2026-12-27

Does the result of `ripgrep-loop-error-impact` hold with the known leaks closed and the current release?
This repeats the [run of 2026-12-22](../2026-12-22-ripgrep-loop-error-impact-20), whose isolation was not
verified (Refs #104, #52, #3). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8120079263) was posted
before this run.

One variant of the traversal library's error type gains a third named field without a default. The agent
lists every function that would have to be edited: five, in two crates. Only the exact set passes.

> **Later run:** a [run with 40 pairs](../2026-12-28-ripgrep-impact-rc9) tested the warning below. TokenSave passed 25 of 40
> trials and native tools 34 (p 0.064), and TokenSave cost 13% more.

## Result

**TokenSave shows no benefit on this task, as before. It passed fewer trials, but not enough fewer to show
a difference.**

- **Cost: no difference is shown.** rc.9 cost 1.02 times as much as native tools (95% interval 0.88 to
  1.18).
- **Correctness: no difference is shown.** rc.9 passed 10 of 20 trials and native tools 17. Only rc.9
  passed in 2 repetitions and only native tools in 9 (exact McNemar p = 0.065, above the planned 0.05).
- **The lower pass count is still a warning.** Fisher's exact test, which ignores the pairing and was not
  the planned test, gives p = 0.041. The earlier run pointed the same way, with 16 against 18 passes. This
  run can neither confirm nor rule out that TokenSave makes answers worse here.

| rc.9 divided by native tools, paired by repetition | Ratio | 95% interval | Lower in |
|---|---:|---:|---:|
| **Cost** | **1.02** | 0.88 to 1.18 | 9 of 20 |
| Total input tokens | 1.13 | 0.87 to 1.46 | 8 of 20 |
| Output tokens | 0.99 | 0.88 to 1.12 | 12 of 20 |
| Agent time | 1.03 | 0.92 to 1.15 | 10 of 20 |
| Agent time and index preparation | 1.05 | 0.93 to 1.17 | 9 of 20 |

Ratios are geometric means with a t interval on the log ratios. Failed trials are included.

| | Native tools | rc.9 |
|---|---:|---:|
| Passed | 17 of 20 | 10 of 20 |
| Used TokenSave | n/a | 19 of 20 |
| Estimated cost, all trials | $2.894 | $2.874 |
| Cost per pass | $0.170 | $0.287 |
| Cost of a trial | $0.093 to $0.227 | $0.101 to $0.217 |
| Median input tokens | 406,256 | 523,191 |
| of these, read from the cache | 380,985 | 495,830 |
| of these, written to the cache | 25,773 | 25,950 |
| Median output tokens | 8,007 | 7,929 |
| Median agent time | 76.9 s | 82.9 s |
| Mean index preparation | n/a | 1.3 s |
| Native retrieval calls, all trials | 411 | 242 |
| TokenSave calls, all trials | n/a | 216 |
| Mean size of all tool responses in a trial | 53,292 bytes | 42,146 bytes |
| Input tokens of the first call | 6,787 to 6,790 | 9,686 to 9,688 |

The medians of the token types do not add up to the median of the total. The higher cost per pass comes
from the lower pass count, so it is as uncertain as that count.

## Why trials failed

| Reason | Native tools | rc.9 |
|---|---:|---:|
| Missed only `crates/ignore/src/lib.rs::fmt` | 2 | 10 |
| Turn limit of 40 reached | 1 | 0 |
| **Failed** | **3** | **10** |

All 12 wrong answers named the other four functions and nothing else. The six wrong answers of the
earlier run missed the same function. `fmt` prints the error and names both existing fields in a `match`
pattern without `..`, so a third field would break it.

## Did TokenSave hide the missed function?

**In most trials, there is no sign of it.** This check was made after the results were known.

- **It can happen.** In a free check with rc.9 on the same revision, a literal `tokensave_search` for
  `Loop` or `Loop {` lists 10 results by default and says that the list is truncated. The line in `fmt`
  is among those left out. With a limit of 20, it is listed.
- **It was rare in this run.** The records keep the size of each response, but no arguments or text. Only
  two trials have a search response with the size of that cut-off list (1,366 bytes). One passed and
  one failed.
- **Agents failed with the complete list too.** Seven trials have a response with the size of a complete
  list that contains `fmt`: 1,459 bytes for `Loop {` or 1,423 for `Error::Loop`, each with a higher limit.
  Four passed and three failed. The other 11 trials, six of them failed, have no search response of either
  size.
- **The cut-off list omits another function too:** `check_symlink_loop`, which no wrong answer missed.

A matching size does not prove that the response was the same. The records do not show why agents left
`fmt` out.

## How TokenSave was used

- **Mostly to read files:** 129 of the 216 TokenSave calls were `tokensave_read`. Agents made 65 searches,
  19 context calls, and one call each for callers, a function body and the status.
- **One trial never called TokenSave** (repetition 7). It failed too.
- **1 of 129 reads failed.** The records do not keep the text.
- **Agents kept using native tools,** with 126 `Grep`, 101 `Read` and 15 `Glob` calls.

## Limits

- One question, one model, one repository. Agents could not compile the code.
- 20 repetitions find a cost increase of about 25% in four of five cases
  ([thresholds](../../RELEASES.md#cost-thresholds)). Smaller differences can stay hidden.
- The release and the sandbox both changed since the earlier run, so a difference between the two runs
  cannot be assigned to either. They are not pooled.
- Costs are Claude Code's estimates. No builds ran on the machine during the trials.

## Calibration and interrupted start

Neither is pooled with the main run:

- [`calibration.jsonl`](calibration.jsonl): one repetition. Native tools passed and rc.9 missed `fmt`. No
  harness error, $0.33 charged
- [`interrupted.jsonl`](interrupted.jsonl): the account's usage limit stopped the first start in its first
  trial, $0.04 charged. No trial had finished. The plan allowed one restart, which is the main run.

## Setup

- **Runner:** debug build of `21acb43`, SHA-256
  `28a2a7a2a7c9822c93cd4c204b8de5452dc11015c3505d9a9ae785409d91154b`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`, with the rules
  that it installs
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **ripgrep:** `13e024427a291fc90c1d7310d00b5f6218fe3aef`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Charged against the limits:** $5.97 for the main run and $0.37 before it, of at most $19.80

```sh
tokensave-bench agent run --task ripgrep-loop-error-impact --arms baseline,tokensave_guided \
  --repetitions 20 --max-turns 40 --trial-budget-cents 45 --total-budget-cents 1845 --seed 948 \
  --tokensave <rc.9> --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Turns | Native calls | TokenSave calls | Index |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 97.8 s | $0.132 | 234,047 | 13 | 12 | 0 | n/a |
| 19 | rc.9 | `wrong_answer` | 111.5 s | $0.217 | 869,302 | 35 | 17 | 17 | 1.3 s |
| 17 | rc.9 | `wrong_answer` | 96.9 s | $0.152 | 528,830 | 24 | 20 | 3 | 1.3 s |
| 17 | Native | `pass` | 67.3 s | $0.138 | 443,748 | 22 | 21 | 0 | n/a |
| 0 | Native | `pass` | 73.8 s | $0.133 | 464,640 | 24 | 23 | 0 | n/a |
| 0 | rc.9 | `pass` | 73.7 s | $0.121 | 418,931 | 22 | 1 | 19 | 1.3 s |
| 14 | rc.9 | `pass` | 85.5 s | $0.140 | 417,069 | 26 | 7 | 17 | 1.3 s |
| 14 | Native | `pass` | 74.4 s | $0.135 | 518,536 | 23 | 22 | 0 | n/a |
| 6 | Native | `pass` | 70.7 s | $0.108 | 334,431 | 19 | 18 | 0 | n/a |
| 6 | rc.9 | `wrong_answer` | 68.2 s | $0.106 | 351,042 | 19 | 1 | 16 | 1.3 s |
| 11 | rc.9 | `pass` | 104.3 s | $0.172 | 573,826 | 25 | 19 | 5 | 1.3 s |
| 11 | Native | `wrong_answer` | 115.1 s | $0.208 | 870,718 | 34 | 33 | 0 | n/a |
| 8 | Native | `pass` | 76.9 s | $0.110 | 317,788 | 18 | 17 | 0 | n/a |
| 8 | rc.9 | `wrong_answer` | 87.8 s | $0.125 | 369,613 | 18 | 14 | 3 | 1.3 s |
| 1 | rc.9 | `wrong_answer` | 86.4 s | $0.169 | 770,098 | 31 | 14 | 15 | 1.3 s |
| 1 | Native | `pass` | 85.0 s | $0.133 | 398,858 | 20 | 19 | 0 | n/a |
| 7 | Native | `pass` | 92.0 s | $0.134 | 392,288 | 18 | 17 | 0 | n/a |
| 7 | rc.9 | `wrong_answer` | 77.8 s | $0.101 | 251,121 | 20 | 19 | 0 | 1.3 s |
| 15 | rc.9 | `wrong_answer` | 86.8 s | $0.169 | 786,915 | 33 | 12 | 19 | 1.3 s |
| 15 | Native | `agent_failed` | 121.2 s | $0.222 | 1,046,290 | 41 | 40 | 0 | n/a |
| 5 | Native | `pass` | 56.5 s | $0.095 | 253,891 | 15 | 14 | 0 | n/a |
| 5 | rc.9 | `pass` | 84.2 s | $0.114 | 323,622 | 16 | 12 | 3 | 1.3 s |
| 2 | rc.9 | `pass` | 71.8 s | $0.110 | 307,573 | 18 | 6 | 10 | 1.4 s |
| 2 | Native | `pass` | 86.3 s | $0.227 | 862,797 | 21 | 20 | 0 | n/a |
| 18 | Native | `pass` | 87.2 s | $0.147 | 434,262 | 19 | 18 | 0 | n/a |
| 18 | rc.9 | `pass` | 75.1 s | $0.138 | 494,118 | 22 | 2 | 18 | 1.3 s |
| 13 | rc.9 | `pass` | 77.8 s | $0.158 | 629,434 | 24 | 20 | 3 | 1.3 s |
| 13 | Native | `pass` | 106.8 s | $0.200 | 824,436 | 32 | 31 | 0 | n/a |
| 16 | Native | `wrong_answer` | 122.6 s | $0.221 | 875,716 | 30 | 29 | 0 | n/a |
| 16 | rc.9 | `pass` | 82.3 s | $0.144 | 571,734 | 27 | 23 | 3 | 1.3 s |
| 9 | rc.9 | `pass` | 86.9 s | $0.153 | 613,114 | 26 | 17 | 8 | 1.3 s |
| 9 | Native | `pass` | 60.6 s | $0.113 | 381,359 | 19 | 18 | 0 | n/a |
| 10 | Native | `pass` | 76.8 s | $0.119 | 319,939 | 16 | 15 | 0 | n/a |
| 10 | rc.9 | `pass` | 72.4 s | $0.145 | 517,551 | 22 | 6 | 14 | 1.3 s |
| 4 | rc.9 | `wrong_answer` | 83.4 s | $0.143 | 479,864 | 22 | 19 | 2 | 1.3 s |
| 4 | Native | `pass` | 65.6 s | $0.119 | 413,654 | 21 | 20 | 0 | n/a |
| 12 | Native | `pass` | 64.2 s | $0.106 | 224,280 | 12 | 11 | 0 | n/a |
| 12 | rc.9 | `wrong_answer` | 78.1 s | $0.149 | 614,577 | 29 | 5 | 22 | 1.3 s |
| 3 | rc.9 | `wrong_answer` | 70.8 s | $0.148 | 577,742 | 29 | 8 | 19 | 1.3 s |
| 3 | Native | `pass` | 50.3 s | $0.093 | 268,269 | 14 | 13 | 0 | n/a |
