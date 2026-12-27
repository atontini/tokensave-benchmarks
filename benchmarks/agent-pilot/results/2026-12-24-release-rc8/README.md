# Releases 8.0.0-rc.8 and rc.7 on two caller searches, 20 repetitions each

> **Isolation not verified** (added on 2026-12-24): the agents with TokenSave could query other
> indexed projects on the machine. No record shows that one did, and the records cannot rule it
> out. See [`ISOLATION.md`](../../ISOLATION.md).
>
> **Repeated in the sandbox on 2026-12-27:** native tools and rc.8 on
> [`helix-home-path-callers`](../2026-12-27-helix-isolated-rc8) and
> [`source-reader-callers`](../2026-12-27-source-reader-isolated-rc8). Both cost savings remain. On the
> second task, native tools passed less often than here. rc.7 was not repeated.

Does 8.0.0-rc.8 cost more or answer worse than rc.7? Claude Haiku 4.5, 60 trials for each task on
2026-12-24. The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/52#issuecomment-8015561361) was
posted before any trial.

## Result

**No regression shown.** On `helix-home-path-callers`, which tests a known rc.7 bug, rc.8 gave the
full answer more often: in 20 of 20 trials against 12 (McNemar p = 0.008, not the deciding measure).

The plan calls it a regression if the whole interval of the cost ratio is above 1.00 and the ratio
reaches the threshold, or if rc.8 passes less often with a McNemar p below 0.05.

| Task | Passed, rc.8 vs rc.7 | McNemar p | **Cost ratio rc.8 / rc.7 (deciding measure)** | Threshold |
|---|---:|---:|---:|---:|
| `helix-home-path-callers` | 20 vs 12 of 20 | 0.008 | **0.92 (0.76 to 1.12)** | 1.27 |
| `source-reader-callers` | 18 vs 19 of 20 | 1.000 | **0.93 (0.71 to 1.21)** | 1.33 |

- **Cost:** no difference shown on either task. Both intervals end below the threshold, so an increase
  of that size is unlikely.
- **Against native tools:** both releases cost less. rc.8 cost 0.48 times as much on the first task
  (0.42 to 0.55) and 0.28 times on the second (0.25 to 0.33).
- **Passes against native tools:** no difference shown for rc.8 on either task. rc.7 passed less often
  than native tools on the first task (12 vs 20, p = 0.008).

### `helix-home-path-callers`

| | Native tools | rc.8 | rc.7 |
|---|---:|---:|---:|
| Passed (full answer) | 20 of 20 | 20 of 20 | 12 of 20 |
| Used TokenSave | n/a | 20 of 20 | 20 of 20 |
| Estimated cost, all trials | $1.758 | $0.852 | $0.961 |
| Cost per pass | $0.088 | $0.043 | $0.080 |
| Median input tokens | 255,125.5 | 88,870.5 | 86,993.5 |
| Input tokens of the first call | 6,725 to 6,727 | 9,623 to 9,626 | 9,605 to 9,608 |

**Six of the eight failed rc.7 answers miss only `helix-stdx/src/path.rs::expand`. No rc.8 answer
misses it.** A seventh rc.7 answer has none of the expected callers and two wrong entries. The eighth
misses only `canonicalize`, which rc.7 does list.

Asked without a model, `tokensave tool callers` in rc.7 links the call in `expand` to a test function
with the same name. rc.8 lists all 7 callers. This is the bug that tokensave-core#113 fixed. rc.8 has
`tokensave-core` 0.1.11 with the fix, and rc.7 has 0.1.9.

### `source-reader-callers`

| | Native tools | rc.8 | rc.7 |
|---|---:|---:|---:|
| Passed (full answer) | 16 of 20 | 18 of 20 | 19 of 20 |
| Used TokenSave | n/a | 20 of 20 | 20 of 20 |
| Estimated cost, all trials | $3.498 | $1.021 | $1.208 |
| Cost per pass | $0.219 | $0.057 | $0.064 |
| Median input tokens | 614,427 | 120,529.5 | 121,709 |
| Input tokens of the first call | 6,728 to 6,730 | 9,627 to 9,629 | 9,608 to 9,610 |

Without a model, both releases list all 8 callers. The failures have other causes:

- **Format:** two rc.8 answers and one native answer name all 8 functions, but not in the requested
  form.
- **Limits:** two native trials and one rc.7 trial ran out of turns, and one native trial reached its
  cost limit.

## Interrupted starts

Two earlier starts of `helix-home-path-callers` did not reach 20 repetitions. Neither was
stopped because of its results, and neither is pooled with the complete run.

1. **The setup check failed and no trial ran.** The check asks the model which project instructions it
   sees. It listed headings of Claude Code's own system prompt instead of `NONE`. This start cost
   $0.01 and has no trial record.
2. **The account's usage limit ended the run at trial 19.** In the 6 complete pairs, rc.8 passed 6 and
   rc.7 passed 4. Both rc.7 failures miss `expand`. One native trial reached its cost limit. The
   records are in `helix-home-path-callers-interrupted.jsonl`.
   The refused trial is in the file as `harness_error` and is not counted.

The complete run started after these partial results were known. Its plan was not changed.

## Limits

- `helix-home-path-callers` was chosen knowing that rc.7 misses one of its callers. Its better result
  does not carry over to other tasks.
- Both tasks search for callers, with one model. They do not judge a whole release.
- The releases differ in engine, rules and tool descriptions. The missing caller has a known cause in
  the engine, but the run does not prove that the fix alone explains the better result. A difference in
  cost could not be traced to one part either.
- The p-values are not corrected for the number of comparisons.
- Times are less reliable than costs. No builds or tests ran during the main runs, but the machine was
  in normal use. The cost depends on tokens, not on speed.
- Costs are Claude Code's estimates.

## Calibration

Two repetitions for each arm checked the setup before the main runs. On the first task, native tools
passed 2 of 2, rc.8 2 and rc.7 1. On the second, every trial passed. They are not pooled.

## Setup

- **Runner:** release build of `685c6e4`, SHA-256
  `1203c3554c8a52a75eedda3582359803e3072897ac90217b20e6f35bc292c004`. `build` in the records describes
  the runner, not the releases
- **Releases:** the published Linux x86-64 programs, SHA-256:
  - rc.8 `332de0b0c3114fd54bdcadef960e2486693f9b3e1fab6c5e1995f594f5e75cc8`
  - rc.7 `3aaf809ba54a9be0c591bd196500d8dd98f56d829e27c8d51770e7edf4b2267e`
- **Claude Code** 2.1.354, seed 948, 30 turns, isolated home, token login
- **Charged against the limits,** including the setup checks: $3.87 and $6.06 for the main
  runs, $1.37 for the interrupted starts and $1.16 for the calibration. In total $12.46 of $29.92

```sh
tokensave-bench agent run --task helix-home-path-callers --repetitions 20 \
  --total-budget-cents 1342 --seed 948 --tokensave <rc.8> --previous-tokensave <rc.7> \
  --expect-claude-version 2.1.354 --out helix-home-path-callers.jsonl
```

## Trials of `helix-home-path-callers`

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 35.8 s | $0.093 | 288,502 | 14 | 13 | 0 | n/a |
| 19 | rc.8 | `pass` | 15.1 s | $0.034 | 50,083 | 5 | 0 | 3 | 3.5 s |
| 19 | rc.7 | `wrong_answer` | 41.1 s | $0.080 | 128,242 | 11 | 0 | 9 | 3.6 s |
| 17 | rc.8 | `pass` | 24.1 s | $0.040 | 104,528 | 8 | 0 | 7 | 3.4 s |
| 17 | rc.7 | `pass` | 20.3 s | $0.041 | 73,345 | 5 | 0 | 3 | 3.5 s |
| 17 | Native | `pass` | 41.4 s | $0.096 | 258,514 | 17 | 16 | 0 | n/a |
| 0 | rc.7 | `wrong_answer` | 20.5 s | $0.031 | 60,354 | 9 | 0 | 8 | 3.6 s |
| 0 | Native | `pass` | 39.5 s | $0.091 | 200,796 | 17 | 16 | 0 | n/a |
| 0 | rc.8 | `pass` | 21.2 s | $0.049 | 87,640 | 6 | 0 | 5 | 3.4 s |
| 14 | Native | `pass` | 43.2 s | $0.095 | 335,267 | 18 | 17 | 0 | n/a |
| 14 | rc.8 | `pass` | 20.9 s | $0.043 | 82,043 | 6 | 0 | 4 | 3.5 s |
| 14 | rc.7 | `wrong_answer` | 20.7 s | $0.040 | 67,668 | 6 | 0 | 4 | 3.5 s |
| 6 | rc.8 | `pass` | 28.2 s | $0.063 | 187,567 | 14 | 0 | 12 | 3.5 s |
| 6 | rc.7 | `pass` | 27.5 s | $0.044 | 55,396 | 4 | 1 | 2 | 3.8 s |
| 6 | Native | `pass` | 34.2 s | $0.080 | 251,737 | 13 | 12 | 0 | n/a |
| 11 | rc.7 | `pass` | 31.5 s | $0.066 | 173,639 | 16 | 1 | 13 | 3.5 s |
| 11 | Native | `pass` | 48.6 s | $0.099 | 293,901 | 16 | 15 | 0 | n/a |
| 11 | rc.8 | `pass` | 16.6 s | $0.049 | 88,873 | 6 | 1 | 4 | 3.5 s |
| 8 | Native | `pass` | 38.0 s | $0.091 | 304,164 | 15 | 14 | 0 | n/a |
| 8 | rc.8 | `pass` | 17.7 s | $0.048 | 89,623 | 6 | 0 | 5 | 3.5 s |
| 8 | rc.7 | `pass` | 28.2 s | $0.062 | 115,389 | 7 | 0 | 5 | 3.6 s |
| 1 | rc.8 | `pass` | 20.2 s | $0.044 | 108,036 | 7 | 0 | 5 | 3.5 s |
| 1 | rc.7 | `wrong_answer` | 22.0 s | $0.040 | 64,222 | 5 | 0 | 3 | 3.5 s |
| 1 | Native | `pass` | 44.0 s | $0.095 | 304,510 | 16 | 15 | 0 | n/a |
| 7 | rc.7 | `pass` | 40.4 s | $0.067 | 79,575 | 12 | 0 | 10 | 3.5 s |
| 7 | Native | `pass` | 36.5 s | $0.079 | 249,496 | 14 | 13 | 0 | n/a |
| 7 | rc.8 | `pass` | 16.4 s | $0.039 | 80,390 | 6 | 0 | 4 | 3.5 s |
| 15 | Native | `pass` | 35.4 s | $0.093 | 308,451 | 15 | 14 | 0 | n/a |
| 15 | rc.8 | `pass` | 22.5 s | $0.046 | 100,159 | 7 | 0 | 6 | 3.4 s |
| 15 | rc.7 | `pass` | 24.7 s | $0.048 | 101,646 | 9 | 0 | 7 | 3.3 s |
| 5 | rc.8 | `pass` | 11.7 s | $0.027 | 36,824 | 3 | 0 | 2 | 3.3 s |
| 5 | rc.7 | `pass` | 26.8 s | $0.061 | 160,779 | 11 | 0 | 9 | 3.3 s |
| 5 | Native | `pass` | 25.8 s | $0.062 | 137,055 | 12 | 11 | 0 | n/a |
| 2 | rc.7 | `wrong_answer` | 18.0 s | $0.039 | 78,448 | 6 | 0 | 4 | 3.4 s |
| 2 | Native | `pass` | 45.5 s | $0.121 | 447,409 | 19 | 18 | 0 | n/a |
| 2 | rc.8 | `pass` | 10.5 s | $0.025 | 36,703 | 3 | 0 | 2 | 3.2 s |
| 18 | Native | `pass` | 41.0 s | $0.080 | 166,814 | 14 | 13 | 0 | n/a |
| 18 | rc.8 | `pass` | 21.8 s | $0.045 | 107,003 | 7 | 0 | 5 | 3.2 s |
| 18 | rc.7 | `pass` | 29.0 s | $0.043 | 101,239 | 8 | 0 | 7 | 3.3 s |
| 13 | rc.8 | `pass` | 19.1 s | $0.050 | 88,441 | 6 | 0 | 4 | 3.3 s |
| 13 | rc.7 | `pass` | 35.3 s | $0.055 | 95,505 | 7 | 0 | 4 | 3.4 s |
| 13 | Native | `pass` | 34.1 s | $0.079 | 231,285 | 13 | 12 | 0 | n/a |
| 16 | rc.7 | `wrong_answer` | 14.4 s | $0.028 | 36,595 | 3 | 0 | 2 | 3.4 s |
| 16 | Native | `pass` | 23.6 s | $0.059 | 118,700 | 13 | 12 | 0 | n/a |
| 16 | rc.8 | `pass` | 17.6 s | $0.037 | 85,490 | 6 | 3 | 2 | 3.2 s |
| 9 | Native | `pass` | 38.5 s | $0.087 | 239,374 | 18 | 17 | 0 | n/a |
| 9 | rc.8 | `pass` | 20.7 s | $0.044 | 101,315 | 14 | 0 | 13 | 3.2 s |
| 9 | rc.7 | `wrong_answer` | 13.2 s | $0.023 | 34,175 | 3 | 0 | 2 | 3.3 s |
| 10 | rc.8 | `pass` | 15.9 s | $0.032 | 60,061 | 5 | 0 | 4 | 3.2 s |
| 10 | rc.7 | `wrong_answer` | 9.5 s | $0.020 | 34,032 | 3 | 0 | 2 | 3.3 s |
| 10 | Native | `pass` | 51.6 s | $0.114 | 392,974 | 19 | 18 | 0 | n/a |
| 4 | rc.7 | `pass` | 22.2 s | $0.045 | 94,412 | 6 | 0 | 4 | 3.4 s |
| 4 | Native | `pass` | 38.3 s | $0.086 | 296,085 | 16 | 15 | 0 | n/a |
| 4 | rc.8 | `pass` | 19.5 s | $0.045 | 115,022 | 8 | 0 | 5 | 3.3 s |
| 12 | Native | `pass` | 36.5 s | $0.085 | 228,562 | 13 | 12 | 0 | n/a |
| 12 | rc.8 | `pass` | 19.4 s | $0.049 | 88,868 | 6 | 0 | 4 | 3.4 s |
| 12 | rc.7 | `pass` | 28.9 s | $0.064 | 146,788 | 14 | 0 | 12 | 3.3 s |
| 3 | rc.8 | `pass` | 18.4 s | $0.042 | 98,181 | 7 | 0 | 5 | 3.2 s |
| 3 | rc.7 | `pass` | 33.5 s | $0.065 | 111,460 | 14 | 0 | 12 | 3.3 s |
| 3 | Native | `pass` | 34.1 s | $0.074 | 224,347 | 13 | 12 | 0 | n/a |

## Trials of `source-reader-callers`

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 19 | Native | `pass` | 65.0 s | $0.151 | 450,533 | 34 | 33 | 0 | n/a |
| 19 | rc.8 | `pass` | 25.8 s | $0.047 | 143,515 | 10 | 0 | 8 | 3.5 s |
| 19 | rc.7 | `pass` | 22.6 s | $0.039 | 92,905 | 7 | 0 | 5 | 2.9 s |
| 17 | rc.8 | `pass` | 38.2 s | $0.073 | 197,978 | 18 | 2 | 15 | 3.5 s |
| 17 | rc.7 | `pass` | 24.6 s | $0.051 | 124,737 | 14 | 0 | 12 | 2.9 s |
| 17 | Native | `pass` | 57.1 s | $0.179 | 713,851 | 26 | 25 | 0 | n/a |
| 0 | rc.7 | `pass` | 50.0 s | $0.097 | 314,064 | 31 | 8 | 22 | 2.8 s |
| 0 | Native | `pass` | 58.7 s | $0.140 | 548,175 | 25 | 24 | 0 | n/a |
| 0 | rc.8 | `malformed_answer` | 33.2 s | $0.063 | 144,059 | 10 | 2 | 7 | 3.5 s |
| 14 | Native | `pass` | 57.5 s | $0.141 | 460,815 | 32 | 31 | 0 | n/a |
| 14 | rc.8 | `malformed_answer` | 26.3 s | $0.050 | 97,894 | 16 | 0 | 14 | 3.6 s |
| 14 | rc.7 | `pass` | 28.5 s | $0.054 | 136,278 | 14 | 0 | 12 | 2.8 s |
| 6 | rc.8 | `pass` | 36.1 s | $0.070 | 202,843 | 15 | 2 | 11 | 3.5 s |
| 6 | rc.7 | `pass` | 22.4 s | $0.047 | 114,406 | 14 | 0 | 12 | 2.9 s |
| 6 | Native | `agent_failed` | 68.0 s | $0.208 | 929,002 | 31 | 30 | 0 | n/a |
| 11 | rc.7 | `pass` | 49.6 s | $0.104 | 290,187 | 23 | 5 | 16 | 2.9 s |
| 11 | Native | `pass` | 59.3 s | $0.169 | 608,330 | 41 | 40 | 0 | n/a |
| 11 | rc.8 | `pass` | 27.0 s | $0.054 | 142,341 | 13 | 0 | 11 | 3.5 s |
| 8 | Native | `pass` | 78.1 s | $0.217 | 771,253 | 37 | 36 | 0 | n/a |
| 8 | rc.8 | `pass` | 28.6 s | $0.054 | 147,931 | 16 | 0 | 14 | 3.5 s |
| 8 | rc.7 | `pass` | 25.2 s | $0.051 | 118,681 | 13 | 0 | 12 | 2.9 s |
| 1 | rc.8 | `pass` | 20.8 s | $0.043 | 119,224 | 9 | 0 | 6 | 3.6 s |
| 1 | rc.7 | `pass` | 39.4 s | $0.081 | 197,779 | 24 | 5 | 17 | 2.9 s |
| 1 | Native | `pass` | 86.6 s | $0.190 | 633,339 | 31 | 30 | 0 | n/a |
| 7 | rc.7 | `pass` | 27.0 s | $0.051 | 115,240 | 14 | 0 | 11 | 2.9 s |
| 7 | Native | `pass` | 71.0 s | $0.206 | 895,332 | 30 | 29 | 0 | n/a |
| 7 | rc.8 | `pass` | 27.1 s | $0.054 | 136,849 | 14 | 0 | 12 | 3.4 s |
| 15 | Native | `pass` | 58.5 s | $0.139 | 352,279 | 25 | 24 | 0 | n/a |
| 15 | rc.8 | `pass` | 17.5 s | $0.031 | 63,479 | 7 | 0 | 6 | 3.5 s |
| 15 | rc.7 | `pass` | 11.0 s | $0.020 | 33,780 | 3 | 0 | 2 | 2.9 s |
| 5 | rc.8 | `pass` | 23.2 s | $0.051 | 123,232 | 16 | 0 | 14 | 3.5 s |
| 5 | rc.7 | `pass` | 11.5 s | $0.020 | 33,904 | 3 | 0 | 2 | 2.8 s |
| 5 | Native | `pass` | 55.7 s | $0.125 | 312,250 | 24 | 23 | 0 | n/a |
| 2 | rc.7 | `pass` | 44.6 s | $0.095 | 300,395 | 27 | 4 | 21 | 2.9 s |
| 2 | Native | `pass` | 68.0 s | $0.172 | 525,861 | 31 | 30 | 0 | n/a |
| 2 | rc.8 | `pass` | 25.2 s | $0.053 | 121,106 | 16 | 0 | 14 | 3.5 s |
| 18 | Native | `pass` | 63.4 s | $0.173 | 533,721 | 34 | 33 | 0 | n/a |
| 18 | rc.8 | `pass` | 20.0 s | $0.034 | 80,035 | 6 | 0 | 4 | 3.5 s |
| 18 | rc.7 | `agent_failed` | 58.8 s | $0.161 | 751,057 | 31 | 8 | 21 | 2.9 s |
| 13 | rc.8 | `pass` | 22.1 s | $0.042 | 106,201 | 12 | 0 | 9 | 3.6 s |
| 13 | rc.7 | `pass` | 23.3 s | $0.047 | 127,646 | 13 | 0 | 11 | 2.9 s |
| 13 | Native | `pass` | 61.2 s | $0.153 | 446,178 | 30 | 29 | 0 | n/a |
| 16 | rc.7 | `pass` | 11.4 s | $0.025 | 36,087 | 4 | 0 | 3 | 2.8 s |
| 16 | Native | `agent_failed` | 70.4 s | $0.177 | 754,039 | 31 | 30 | 0 | n/a |
| 16 | rc.8 | `pass` | 19.8 s | $0.037 | 90,405 | 7 | 0 | 5 | 3.5 s |
| 9 | Native | `malformed_answer` | 65.3 s | $0.162 | 414,363 | 31 | 30 | 0 | n/a |
| 9 | rc.8 | `pass` | 37.2 s | $0.085 | 285,078 | 16 | 1 | 13 | 3.6 s |
| 9 | rc.7 | `pass` | 25.0 s | $0.050 | 114,720 | 14 | 0 | 13 | 2.8 s |
| 10 | rc.8 | `pass` | 29.7 s | $0.060 | 119,953 | 14 | 0 | 13 | 3.5 s |
| 10 | rc.7 | `pass` | 28.0 s | $0.053 | 100,968 | 9 | 1 | 7 | 2.8 s |
| 10 | Native | `agent_failed` | 80.3 s | $0.228 | 903,876 | 30 | 29 | 0 | n/a |
| 4 | rc.7 | `pass` | 21.8 s | $0.040 | 82,415 | 13 | 0 | 12 | 2.9 s |
| 4 | Native | `pass` | 67.7 s | $0.182 | 620,524 | 33 | 32 | 0 | n/a |
| 4 | rc.8 | `pass` | 23.2 s | $0.050 | 115,964 | 14 | 0 | 13 | 3.5 s |
| 12 | Native | `pass` | 73.8 s | $0.215 | 953,471 | 30 | 29 | 0 | n/a |
| 12 | rc.8 | `pass` | 16.4 s | $0.029 | 63,124 | 5 | 0 | 4 | 3.5 s |
| 12 | rc.7 | `pass` | 35.2 s | $0.064 | 146,176 | 22 | 7 | 14 | 2.9 s |
| 3 | rc.8 | `pass` | 18.1 s | $0.041 | 85,384 | 12 | 0 | 10 | 3.4 s |
| 3 | rc.7 | `pass` | 27.6 s | $0.056 | 165,395 | 18 | 0 | 15 | 2.9 s |
| 3 | Native | `pass` | 66.6 s | $0.171 | 643,861 | 27 | 26 | 0 | n/a |

Rows follow run order. Total input tokens include cache reads and cache writes.
