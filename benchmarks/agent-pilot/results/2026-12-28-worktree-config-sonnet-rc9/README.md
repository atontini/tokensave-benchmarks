# The second bug fix with Sonnet 5.6, 8.0.0-rc.9, 20 pairs, 2026-12-28

With Haiku 4.5, TokenSave with its rules cost 38% less on the bug fix `worktree-config`
([run of 27 December](../2026-12-27-worktree-config-rc9)). Does that hold with a stronger model (Refs #107, #52)? The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/107#issuecomment-8130701910) was posted
before any paid call of this run. Task, prompt, limits, seed and programs are the same. Only the model differs.

## Result

**No. With Sonnet, no cost difference is shown.** The interval includes 1.00, so the planned criterion for a saving is
not met.

| Compared with native tools, paired by repetition | Sonnet 5.6, this run | Haiku 4.5, 27 December |
|---|---:|---:|
| **Cost ratio** | **0.93** (0.82 to 1.06) | **0.62** (0.53 to 0.73) |
| Ratio of input tokens | 1.09 (0.93 to 1.28) | 0.69 (0.54 to 0.87) |
| Ratio of agent time | 1.05 (0.94 to 1.18) | 1.12 (0.99 to 1.28) |
| Ratio of agent time and index preparation | 1.20 (1.08 to 1.34) | 1.20 (1.06 to 1.36) |
| Passes, exact McNemar p | 1.00 | 1.00 |

The ratios are geometric means with a 95% t interval on their logarithms. The two runs are shown side by side. They are
not pooled, and the difference between the models was not tested.
The time ratios count all 20 pairs. [`RESULTS.md`](../../RESULTS.md) counts only the 19 in which both patches passed, and
shows 1.08 and 1.23.

| Sonnet 5.6 | Native tools | TokenSave and rules |
|---|---:|---:|
| Passed | 19 of 20 | 20 of 20 |
| Used TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $3.49 | $3.23 |
| Cost per pass | $0.183 | $0.161 |
| Median input tokens | 171,322 | 181,365 |
| Mean input tokens written to the cache | 29,538 | 25,499 |
| Mean output tokens | 4,112 | 4,261 |
| Median agent time | 33.5 s | 33.8 s |
| Median native retrieval calls | 9 | 2 |
| Median TokenSave calls | n/a | 8 |
| Median turns | 13.5 | 16.5 |
| Failed tool calls, all trials | 0 | 3 |

- **Sonnet needs less text without help.** With native tools it wrote 29,538 tokens to the cache on average, against
  62,511 with Haiku. TokenSave brought Haiku down to 28,642, about where Sonnet starts. This fits the missing saving,
  but the run does not prove the reason. The two models count tokens differently, so the comparison is rough.
- **TokenSave reduced the new text less.** With Sonnet it wrote 14% less to the cache, with Haiku 54% less.
- **TokenSave replaced native searches, but not steps.** 13 of the 20 pairs were cheaper with it, and 7 were dearer.
- **One native patch failed** the held-out tests. One trial is no evidence of a difference in correctness.

## Limits

- One bug in one repository, which is TokenSave's own code, and one agent.
- The interval allows a saving of up to 18% and extra cost of up to 6%.
- **Do not draw conclusions from the times,** as the plan said. Builds and tests of other work ran on the same computer.
- Costs are Claude Code's estimates.

## Calibration and the stopped run

- [`calibration.jsonl`](calibration.jsonl): one repetition, both patches passed, $0.19 with native tools and $0.21 with
  TokenSave. Not pooled.
- [`stopped.jsonl`](stopped.jsonl): the first main run ended after 5 complete pairs, when the account reached its
  5-hour usage limit. The plan allowed one complete restart for this. The 5 pairs had a cost ratio of 1.08 (0.96 to
  1.22). They were known before the restart and are not used in the result. The limit cut off the native trial of the sixth
  pair, which is in the file as `harness_error`. A first note on the issue counted 6 pairs by mistake.

## Setup

- **Runner:** debug build of `21acb43`, SHA-256
  `28a2a7a2a7c9822c93cd4c204b8de5452dc11015c3505d9a9ae785409d91154b`
- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP
  `00c8d692`), SHA-256 `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-sonnet-5-6`. **Repository:** `5b7945afc671f7196b757046e88e4d5b7ce87a55`
- **Isolation:** Bubblewrap and Landlock, isolated home, token login
- **Limits:** 40 turns and $0.45 for each trial. The dearest trial cost $0.24
- **Charged against the limits:** $6.94 for the main run, $2.11 for the stopped run and $0.42 for the calibration,
  together $9.47. The restart raised the maximum from $19.80 to about $21

```sh
tokensave-bench agent run --task worktree-config --arms baseline,tokensave_guided --model sonnet-5-6 \
  --repetitions 20 --total-budget-cents 1845 --seed 948 --tokensave <rc.9> --claude <2.1.354> \
  --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Arm | Outcome | Agent time | Cost | Input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 33.4 s | $0.150 | 140,748 | 12 | 8 | 0 |
| 19 | TokenSave | `pass` | 42.6 s | $0.209 | 180,482 | 19 | 6 | 8 |
| 17 | TokenSave | `pass` | 41.2 s | $0.188 | 258,480 | 22 | 1 | 14 |
| 17 | Native | `pass` | 28.9 s | $0.145 | 150,208 | 11 | 7 | 0 |
| 0 | Native | `pass` | 35.6 s | $0.212 | 204,241 | 14 | 9 | 0 |
| 0 | TokenSave | `pass` | 33.6 s | $0.170 | 221,374 | 17 | 1 | 11 |
| 14 | TokenSave | `pass` | 33.8 s | $0.129 | 177,256 | 13 | 4 | 5 |
| 14 | Native | `pass` | 29.2 s | $0.151 | 121,538 | 11 | 7 | 0 |
| 6 | Native | `pass` | 31.4 s | $0.175 | 198,823 | 12 | 8 | 0 |
| 6 | TokenSave | `pass` | 32.8 s | $0.151 | 179,728 | 14 | 1 | 9 |
| 11 | TokenSave | `pass` | 32.4 s | $0.128 | 156,884 | 16 | 6 | 6 |
| 11 | Native | `pass` | 33.5 s | $0.187 | 183,791 | 14 | 10 | 0 |
| 8 | Native | `pass` | 38.6 s | $0.194 | 245,136 | 17 | 12 | 0 |
| 8 | TokenSave | `pass` | 40.1 s | $0.169 | 193,475 | 16 | 2 | 9 |
| 1 | TokenSave | `pass` | 30.9 s | $0.152 | 177,522 | 16 | 1 | 10 |
| 1 | Native | `pass` | 34.8 s | $0.220 | 222,721 | 15 | 10 | 0 |
| 7 | Native | `pass` | 37.7 s | $0.189 | 156,121 | 14 | 9 | 0 |
| 7 | TokenSave | `pass` | 39.9 s | $0.162 | 196,960 | 18 | 10 | 4 |
| 15 | TokenSave | `pass` | 24.3 s | $0.113 | 120,481 | 10 | 2 | 4 |
| 15 | Native | `check_failed` | 37.5 s | $0.202 | 234,031 | 14 | 10 | 0 |
| 5 | Native | `pass` | 37.0 s | $0.214 | 227,814 | 14 | 10 | 0 |
| 5 | TokenSave | `pass` | 41.3 s | $0.173 | 277,372 | 19 | 2 | 11 |
| 2 | TokenSave | `pass` | 37.0 s | $0.173 | 181,756 | 17 | 5 | 7 |
| 2 | Native | `pass` | 35.4 s | $0.239 | 223,032 | 14 | 10 | 0 |
| 18 | Native | `pass` | 26.3 s | $0.141 | 115,555 | 11 | 7 | 0 |
| 18 | TokenSave | `pass` | 35.3 s | $0.166 | 164,245 | 17 | 5 | 7 |
| 13 | TokenSave | `pass` | 29.1 s | $0.160 | 180,973 | 14 | 6 | 4 |
| 13 | Native | `pass` | 31.5 s | $0.137 | 115,153 | 13 | 9 | 0 |
| 16 | Native | `pass` | 31.2 s | $0.123 | 110,804 | 12 | 8 | 0 |
| 16 | TokenSave | `pass` | 25.1 s | $0.131 | 119,236 | 14 | 6 | 4 |
| 9 | TokenSave | `pass` | 33.0 s | $0.171 | 191,831 | 16 | 1 | 10 |
| 9 | Native | `pass` | 42.3 s | $0.222 | 270,240 | 16 | 11 | 0 |
| 10 | Native | `pass` | 34.5 s | $0.160 | 210,774 | 15 | 10 | 0 |
| 10 | TokenSave | `pass` | 25.6 s | $0.159 | 188,455 | 13 | 1 | 7 |
| 4 | TokenSave | `pass` | 33.8 s | $0.142 | 167,315 | 19 | 2 | 12 |
| 4 | Native | `pass` | 24.8 s | $0.145 | 148,614 | 11 | 7 | 0 |
| 12 | Native | `pass` | 29.5 s | $0.137 | 158,852 | 13 | 8 | 0 |
| 12 | TokenSave | `pass` | 39.7 s | $0.172 | 305,482 | 20 | 7 | 8 |
| 3 | TokenSave | `pass` | 44.9 s | $0.214 | 242,425 | 20 | 2 | 12 |
| 3 | Native | `pass` | 26.9 s | $0.143 | 149,840 | 12 | 8 | 0 |
