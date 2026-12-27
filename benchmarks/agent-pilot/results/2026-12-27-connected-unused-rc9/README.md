# What TokenSave costs when it is not needed, 8.0.0-rc.9, 20 repetitions, 2026-12-27

What does it cost to have TokenSave connected on a task that needs no code search? This compares native
tools with TokenSave alone and with TokenSave plus its rules (Refs #106, #52). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/106#issuecomment-8126165705) was posted
before any paid call for this task.

The task is `build-lock-package-fields`. Its prompt names the file and the function to change.

## Result

**Connected but unused, TokenSave added 2,521 input tokens to the first model call. Every later call
carried them again, read from the cache.** That is about 34% more context at the start, but about 4% of a
trial's cost here, because cached text is cheap.

- **The unused condition was real:** none of the 20 agents with the tools alone called TokenSave.
- **The rules add only 423 tokens,** for 2,944 in total. With them, 17 of 20 agents called
  `tokensave_context` once, although the prompt already said where to work.
- **No cost difference is shown** for either arm. The task's cost varies so much from trial to trial that
  this run could not have shown an overhead of 4%.
- **Correctness: no difference is shown.** Few patches passed in any arm, so this run says little about it.

| Compared with native tools, paired by repetition | Tools alone | Tools and rules |
|---|---:|---:|
| **Extra input tokens in the first call** | **2,521** (2,519 to 2,524) | **2,944** (2,942 to 2,946) |
| **Cost ratio** | **1.06** (0.87 to 1.29) | **0.99** (0.83 to 1.19) |
| Ratio of total input tokens | 1.09 (0.93 to 1.27) | 1.31 (1.13 to 1.51) |
| Ratio of input tokens per model call | 1.27 (1.22 to 1.31) | 1.36 (1.30 to 1.43) |
| Ratio of output tokens | 1.05 (0.81 to 1.35) | 0.87 (0.68 to 1.11) |
| Ratio of agent time | 1.03 (0.84 to 1.26) | 0.91 (0.75 to 1.09) |
| Passes, exact McNemar p | 0.45 | 1.00 |

The first row gives the mean and the full range. The ratios are geometric means with a 95% t interval on
their logarithms. Failed trials are included.

| | Native tools | Tools alone | Tools and rules |
|---|---:|---:|---:|
| Passed | 5 of 20 | 2 of 20 | 4 of 20 |
| Used TokenSave | n/a | 0 of 20 | 17 of 20 |
| Estimated cost, all trials | $1.086 | $1.128 | $1.076 |
| Cost per pass | $0.217 | $0.564 | $0.269 |
| Input tokens of the first call | 7,412 to 7,415 | 9,933 to 9,936 | 10,357 to 10,358 |
| of these, read from the cache | 6,313 | 8,120 | 8,544 |
| Mean input tokens | 47,395 | 51,702 | 64,073 |
| of these, read from the cache | 37,065 | 40,743 | 52,741 |
| of these, written to the cache | 10,292 | 10,926 | 11,296 |
| of these, neither read nor written | 38 | 33 | 36 |
| Mean output tokens | 5,991 | 6,093 | 5,179 |
| Mean model calls | 4.45 | 3.85 | 4.30 |
| Median agent time, all trials | 36.7 s | 40.8 s | 35.2 s |
| Mean index preparation | n/a | 1.1 s | 1.0 s |

The cost per pass rests on 2 to 5 passes, so do not compare it between the arms.

## Is the overhead paid once or in every call?

**In every call, at the cache-read price.** In this run, each later model call read the whole context of the
call before it from the cache, except 8 to 10 tokens (192 calls). So the added text stayed in the context and
in the cache until the end.

The same holds in all other main runs of the same day with TokenSave: 8 with Haiku (5,637 calls, 8 to 10 tokens
left over) and 2 with Sonnet (248 calls, 2 tokens). The
[overhead analysis of 2026-12-22](../2026-12-22-mcp-context-overhead) called this likely but could not
confirm it.

The recorded cost of every trial equals these prices for a million tokens exactly: input $1, cache read
$0.10, cache write $2, output $5. With them, the fixed overhead can be calculated:

| | Tools alone | Tools and rules |
|---|---:|---:|
| First call: tokens read from the cache | 1,807 | 2,231 |
| First call: tokens written to the cache | 714 | 713 |
| Cost of the first call's extra text | $0.0016 | $0.0016 |
| Cost in each later call | $0.00025 | $0.00029 |
| **Fixed overhead of a mean trial** | **$0.0023** | **$0.0026** |
| Share of a mean native trial ($0.0543) | 4% | 5% |
| First call if only the extra text is not cached | $0.0050 | $0.0059 |

- **This is a calculation, not a measured cost difference.** It leaves out what the agent does differently,
  such as the extra `tokensave_context` call.
- **Most of the extra text was cached already in the first call,** because an earlier session had sent the
  same text.
- **A first session after the cache has expired can pay more than the last row says.** In the calibration, native
  tools still read 5,513 tokens from the cache and both TokenSave arms read none, so they wrote the whole
  first call again. That cost about $0.016 more than with native tools. A likely reason is that the added tools
  change the start of the prompt, so the cached native text no longer matches. This is one observation in
  each arm, and the records do not show the reason.
- **A longer session pays more.** Fifty more calls add about $0.013 with the tools alone.

## What the rules change

None of these comparisons was planned. The effect of the rules is the difference between the two TokenSave arms:

| Tools and rules, compared with the tools alone | Ratio (95% interval) |
|---|---:|
| Cost | 0.94 (0.78 to 1.13) |
| Total input tokens | 1.20 (1.04 to 1.39) |
| Agent time | 0.88 (0.72 to 1.09) |

- **More TokenSave use:** 17 of 20 agents instead of none.
- **More input tokens,** but no cost difference is shown.
- **Fewer native retrieval calls:** 27 in total, against 38 with the tools alone and 50 with native tools.
- **A slower start is possible:** the first answer came 0.24 s later than with native tools (0.02 to 0.46), on a
  computer in normal use.

**The three trials with rules that never called TokenSave,** as a description only. All three failed. Of the
native trials of the same repetitions, only the one of repetition 15 passed:

| Repetition | Cost, rules and native | Input tokens, rules and native |
|---:|---:|---:|
| 2 | $0.094 and $0.075 | 190,718 and 53,890 |
| 15 | $0.034 and $0.045 | 51,255 and 49,668 |
| 17 | $0.030 and $0.059 | 50,638 and 35,561 |

A rule that keeps agents from calling TokenSave when the prompt names the place could save that call. This
run does not test it.

## The four conditions of #106

"Actively used" was measured in two other runs. The plan described the tools alone as free to use. Because no agent
used them, they are the unused condition here, and the arm with rules is the freely available one. The runs are shown for context and must not be pooled or
compared directly, because the tasks differ.

| Condition | Run | Agents that used it | Extra tokens in the first call | Cost ratio to native tools |
|---|---|---:|---:|---:|
| Native tools only | This run | n/a | 0 | 1 |
| Connected, unused | This run, tools alone | 0 of 20 | 2,521 | 1.06 (0.87 to 1.29) |
| Freely available with rules, not needed | This run, tools and rules | 17 of 20 | 2,944 | 0.99 (0.83 to 1.19) |
| Actively used, caller search in Helix | [rc.9 run](../2026-12-27-helix-rc9) | 20 of 20 | 2,899 | 0.46 (0.40 to 0.53) |
| Actively used, caller search in TokenSave Core | [rc.9 run](../2026-12-27-source-reader-rc9) | 20 of 20 | 2,899 | 0.31 (0.25 to 0.40) |

The search tasks offer 9 tools and this task 12, which can explain the difference of 45 tokens. With Sonnet
5.6, the two rc.8 runs of the same day show 3,939 extra tokens, also with 9 tools and the rules.

## Proposed regression budget

The first-call difference varies by at most 5 tokens between repetitions, so one repetition is enough to
measure it. **Proposal: a release that goes more than about 5% above rc.9 needs a reason and a review.**

| Measure | rc.9 | Limit | How to measure |
|---|---:|---:|---|
| Extra first-call tokens, tools alone, Haiku 4.5 | 2,521 | 2,650 | This task, one repetition, about $0.20 |
| Extra first-call tokens, tools and rules, Haiku 4.5 | 2,944 | 3,100 | The same trials |
| `tools/list` and instructions, core tools | 20,956 bytes | 22,000 bytes | `mcp-footprint`, free |
| Tools marked as always loaded | 4,646 bytes | 4,900 bytes | `tokensave_footprint.always_loaded.model_field_bytes` in a run's manifest |
| Rules that `tokensave install` writes | 1,494 bytes | 1,570 bytes | `guided_rules` in the manifest |

The limits hold only for Claude Code 2.1.354 and these tools. A new Claude Code version needs a new
baseline. Nothing enforces the budget yet. The 5% is a choice, not a result of this run.

`mcp-footprint` gave the same sizes for rc.9 as for rc.8: 12 core tools with 18,869 bytes, 2,087 bytes of
instructions, and 98,782 bytes for all 95 tools. The manifest gives 18,846 bytes for the core tools, because it
measures only the tools and not the whole response. Do not mix the two.

## Limits

- One task, one model, one agent. Other agents may load all tool definitions at once and pay more.
- The run cannot reliably show a cost difference below about 30%
  ([thresholds](../../RELEASES.md#cost-thresholds)). The overhead of 4% to 5% is calculated.
- Few patches passed. Most failed held-out tests, and one in each arm did not compile.
- A browser and a mail program were open during the run. That can affect times, not tokens.
- Costs are Claude Code's estimates.

## Calibration

[`calibration.jsonl`](calibration.jsonl): one repetition, $0.20 charged. No patch passed. The agent with the
tools alone did not call TokenSave, and the one with the rules did once. It is not pooled. Its first calls
found less text in the cache: 5,513 tokens for native tools and none in the other two arms.

## Setup

- **Runner:** debug build of `21acb43`, SHA-256
  `28a2a7a2a7c9822c93cd4c204b8de5452dc11015c3505d9a9ae785409d91154b`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`. **Repository:** `9074e37852f1a09d30a39d2ef88f1ac27f96c709`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 12 turns and $0.15 for each trial
- **Charged against the limits:** $3.58 for the main run and $0.20 for the calibration, of at most $9.75

```sh
tokensave-bench agent run --task build-lock-package-fields --arms baseline,tokensave,tokensave_guided \
  --repetitions 20 --total-budget-cents 915 --seed 948 --tokensave <rc.9> --claude <2.1.354> \
  --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | First call | Model calls | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `check_failed` | 49.2 s | $0.068 | 52,826 | 7,412 | 5 | 3 | 0 |
| 19 | Tools | `check_failed` | 33.1 s | $0.047 | 40,968 | 9,936 | 3 | 1 | 0 |
| 19 | Tools and rules | `check_failed` | 31.3 s | $0.048 | 57,643 | 10,358 | 4 | 1 | 1 |
| 17 | Tools | `check_failed` | 33.5 s | $0.047 | 66,621 | 9,934 | 5 | 3 | 0 |
| 17 | Tools and rules | `check_failed` | 20.7 s | $0.030 | 50,638 | 10,357 | 4 | 2 | 0 |
| 17 | Native | `check_failed` | 49.6 s | $0.059 | 35,561 | 7,414 | 3 | 1 | 0 |
| 0 | Tools and rules | `pass` | 47.7 s | $0.067 | 57,322 | 10,358 | 4 | 1 | 1 |
| 0 | Native | `check_failed` | 32.0 s | $0.044 | 49,701 | 7,414 | 5 | 3 | 0 |
| 0 | Tools | `check_failed` | 42.1 s | $0.058 | 63,649 | 9,935 | 5 | 3 | 0 |
| 14 | Native | `check_failed` | 51.6 s | $0.076 | 53,977 | 7,414 | 5 | 3 | 0 |
| 14 | Tools | `check_failed` | 36.3 s | $0.053 | 52,335 | 9,933 | 4 | 2 | 0 |
| 14 | Tools and rules | `check_failed` | 35.3 s | $0.053 | 58,194 | 10,357 | 4 | 1 | 1 |
| 6 | Tools | `check_failed` | 45.2 s | $0.058 | 42,567 | 9,935 | 3 | 1 | 0 |
| 6 | Tools and rules | `check_failed` | 39.1 s | $0.056 | 57,847 | 10,357 | 4 | 1 | 1 |
| 6 | Native | `check_failed` | 37.7 s | $0.051 | 50,584 | 7,415 | 5 | 3 | 0 |
| 11 | Tools and rules | `pass` | 43.0 s | $0.059 | 58,855 | 10,358 | 4 | 1 | 1 |
| 11 | Native | `check_failed` | 29.3 s | $0.041 | 49,132 | 7,412 | 5 | 3 | 0 |
| 11 | Tools | `pass` | 51.8 s | $0.068 | 65,230 | 9,935 | 5 | 3 | 0 |
| 8 | Native | `pass` | 54.7 s | $0.071 | 53,367 | 7,414 | 5 | 3 | 0 |
| 8 | Tools | `check_failed` | 42.4 s | $0.055 | 42,169 | 9,935 | 3 | 1 | 0 |
| 8 | Tools and rules | `check_failed` | 34.9 s | $0.048 | 57,039 | 10,357 | 4 | 1 | 1 |
| 1 | Tools | `pass` | 58.1 s | $0.080 | 45,764 | 9,934 | 3 | 1 | 0 |
| 1 | Tools and rules | `pass` | 28.9 s | $0.043 | 57,032 | 10,357 | 4 | 1 | 1 |
| 1 | Native | `check_failed` | 40.9 s | $0.049 | 34,033 | 7,413 | 3 | 1 | 0 |
| 7 | Tools and rules | `grader_compile_failed` | 22.2 s | $0.036 | 56,870 | 10,357 | 4 | 1 | 1 |
| 7 | Native | `check_failed` | 32.7 s | $0.038 | 32,561 | 7,414 | 3 | 1 | 0 |
| 7 | Tools | `check_failed` | 57.5 s | $0.070 | 65,513 | 9,934 | 5 | 3 | 0 |
| 15 | Native | `pass` | 32.2 s | $0.045 | 49,668 | 7,414 | 5 | 3 | 0 |
| 15 | Tools | `check_failed` | 46.5 s | $0.062 | 64,306 | 9,934 | 5 | 3 | 0 |
| 15 | Tools and rules | `check_failed` | 22.8 s | $0.034 | 51,255 | 10,357 | 4 | 2 | 0 |
| 5 | Tools | `check_failed` | 39.5 s | $0.055 | 42,153 | 9,935 | 3 | 1 | 0 |
| 5 | Tools and rules | `check_failed` | 35.1 s | $0.054 | 59,957 | 10,357 | 4 | 1 | 1 |
| 5 | Native | `check_failed` | 31.1 s | $0.039 | 48,671 | 7,414 | 5 | 3 | 0 |
| 2 | Tools and rules | `check_failed` | 64.6 s | $0.094 | 190,718 | 10,357 | 10 | 6 | 0 |
| 2 | Native | `check_failed` | 57.6 s | $0.075 | 53,890 | 7,414 | 5 | 3 | 0 |
| 2 | Tools | `check_failed` | 36.0 s | $0.051 | 62,853 | 9,935 | 5 | 3 | 0 |
| 18 | Native | `pass` | 59.0 s | $0.080 | 54,535 | 7,413 | 5 | 3 | 0 |
| 18 | Tools | `check_failed` | 33.5 s | $0.045 | 40,740 | 9,935 | 3 | 1 | 0 |
| 18 | Tools and rules | `check_failed` | 30.2 s | $0.044 | 57,231 | 10,357 | 4 | 1 | 1 |
| 13 | Tools | `grader_compile_failed` | 52.8 s | $0.070 | 65,411 | 9,935 | 5 | 3 | 0 |
| 13 | Tools and rules | `check_failed` | 32.1 s | $0.046 | 58,681 | 10,358 | 4 | 1 | 1 |
| 13 | Native | `check_failed` | 20.9 s | $0.026 | 30,674 | 7,413 | 3 | 1 | 0 |
| 16 | Tools and rules | `check_failed` | 45.6 s | $0.067 | 59,052 | 10,357 | 4 | 1 | 1 |
| 16 | Native | `check_failed` | 33.2 s | $0.045 | 33,413 | 7,412 | 3 | 1 | 0 |
| 16 | Tools | `check_failed` | 46.5 s | $0.062 | 43,089 | 9,933 | 3 | 1 | 0 |
| 9 | Native | `check_failed` | 46.9 s | $0.066 | 52,727 | 7,414 | 5 | 3 | 0 |
| 9 | Tools | `check_failed` | 38.9 s | $0.053 | 41,878 | 9,934 | 3 | 1 | 0 |
| 9 | Tools and rules | `check_failed` | 45.4 s | $0.062 | 60,434 | 10,357 | 4 | 1 | 1 |
| 10 | Tools | `check_failed` | 39.4 s | $0.056 | 42,137 | 9,934 | 3 | 1 | 0 |
| 10 | Tools and rules | `check_failed` | 28.8 s | $0.044 | 58,186 | 10,358 | 4 | 1 | 1 |
| 10 | Native | `pass` | 32.1 s | $0.044 | 49,941 | 7,413 | 5 | 3 | 0 |
| 4 | Tools and rules | `check_failed` | 50.2 s | $0.065 | 57,273 | 10,358 | 4 | 1 | 1 |
| 4 | Native | `pass` | 35.8 s | $0.048 | 47,536 | 7,414 | 4 | 2 | 0 |
| 4 | Tools | `check_failed` | 19.5 s | $0.028 | 38,338 | 9,934 | 3 | 1 | 0 |
| 12 | Native | `check_failed` | 33.9 s | $0.046 | 61,399 | 7,412 | 5 | 4 | 0 |
| 12 | Tools | `check_failed` | 30.4 s | $0.048 | 54,823 | 9,934 | 4 | 3 | 0 |
| 12 | Tools and rules | `check_failed` | 48.5 s | $0.072 | 60,707 | 10,357 | 4 | 1 | 1 |
| 3 | Tools | `check_failed` | 47.6 s | $0.063 | 53,490 | 9,933 | 4 | 2 | 0 |
| 3 | Tools and rules | `pass` | 37.1 s | $0.054 | 56,529 | 10,358 | 4 | 1 | 1 |
| 3 | Native | `grader_compile_failed` | 54.1 s | $0.073 | 53,697 | 7,413 | 5 | 3 | 0 |
