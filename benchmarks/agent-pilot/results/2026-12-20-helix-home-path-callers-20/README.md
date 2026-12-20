# Caller search in Helix, 20 repetitions, 2026-12-20

Twenty live repetitions of `helix-home-path-callers` (Refs #3) with Claude Haiku
4.5, in a repository unrelated to TokenSave. The baseline has native tools only. The
guided arm adds TokenSave and the rules text that `tokensave install` writes for
Claude Code.

**TokenSave with its rules cost about 47% less, but missed one caller in 3 of 20
trials.** The guided arm cost 0.53 times as much as the baseline, with a 95% interval
from 0.43 to 0.65. The baseline gave the full answer in 20 of 20 trials and the
guided arm in 17.

The rule set before the run required the whole cost interval to be below 1.00,
without clearly fewer passes. The cost part is met. The difference in passes is not
statistically clear (two-sided Fisher p = 0.23), but a likely cause is known, so it
should not be dismissed as chance.

## Result

| Guided divided by baseline | Ratio | 95% interval | Repetitions below 1.00 |
|---|---:|---:|---:|
| **Cost (deciding measure)** | 0.53 | 0.43 to 0.65 | 18 of 20 |
| Wall time | 0.59 | 0.48 to 0.74 | 18 of 20 |
| Total input tokens | 0.37 | 0.27 to 0.49 | 20 of 20 |

Ratios are geometric means, paired by repetition, over all trials including
failures. The intervals use a t distribution on log ratios. In the 17 repetitions
where both arms passed, the cost ratio is 0.57 (0.46 to 0.71). This check was added
after the run.

## Summary

| | Baseline | Guided |
|---|---:|---:|
| Passed | 20 of 20 | 17 of 20 |
| Trials that called TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $2.017 | $1.060 |
| Cost per success | $0.101 | $0.062 |
| Trial cost range | $0.064 to $0.184 | $0.027 to $0.081 |
| Mean wall time | 42.9 s | 25.7 s |
| Mean total input tokens | 297,746 | 113,234 |
| Native retrieval calls, all trials | 303 | 3 |
| TokenSave calls, all trials | n/a | 132 |

## The three incomplete answers

Each listed six of the seven callers and nothing wrong. The records do not say which
caller was missing.

The likely cause was [reported before the run](https://github.com/tokensave-dev/tokensave-benchmarks/pull/50).
Helix has a test with the same name as the function, and TokenSave 8.0.0-rc.6 links
the production caller `expand` to that test. Under the real function it lists six
callers as `confirmed` and `expand` as `other`. These three trials made two to six
TokenSave calls and no native calls to check the result.

## Compared with the first caller search

| Task | Repository | Cost ratio, 95% interval | Baseline passed | Guided passed |
|---|---|---:|---:|---:|
| [`source-reader-callers`](../2026-12-20-source-reader-callers-20) | `tokensave-core` | 0.28 (0.24 to 0.33) | 12 of 20 | 20 of 20 |
| `helix-home-path-callers` | Helix | 0.53 (0.43 to 0.65) | 20 of 20 | 17 of 20 |

The saving holds in a second repository but is smaller. This question was also easier
for native tools: the baseline never failed, at a mean of $0.10 per trial against
$0.17.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7889105234)
was posted before any live trial of this task. One calibration repetition
([`calibration.jsonl`](calibration.jsonl)) checked the turn and cost limits. Both arms
passed and neither came near a limit, so the full run used the same settings. The
calibration is not included above. The run was not stopped early or extended, and all
40 trials finished.

## Trials

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|
| 19 | Baseline | `pass` | 48.1 s | $0.111 | 233,318 | 16 | 0 |
| 19 | Guided | `pass` | 24.0 s | $0.045 | 95,960 | 2 | 4 |
| 17 | Guided | `pass` | 30.5 s | $0.081 | 202,456 | 0 | 12 |
| 17 | Baseline | `pass` | 36.0 s | $0.081 | 250,978 | 13 | 0 |
| 0 | Baseline | `pass` | 41.8 s | $0.090 | 303,929 | 16 | 0 |
| 0 | Guided | `pass` | 12.1 s | $0.027 | 36,991 | 0 | 2 |
| 14 | Guided | `pass` | 28.3 s | $0.060 | 196,804 | 0 | 10 |
| 14 | Baseline | `pass` | 59.8 s | $0.132 | 450,929 | 19 | 0 |
| 6 | Baseline | `pass` | 36.7 s | $0.087 | 274,228 | 14 | 0 |
| 6 | Guided | `pass` | 33.4 s | $0.071 | 198,162 | 0 | 13 |
| 11 | Guided | `pass` | 36.6 s | $0.056 | 84,903 | 0 | 5 |
| 11 | Baseline | `pass` | 26.1 s | $0.064 | 141,989 | 12 | 0 |
| 8 | Baseline | `pass` | 36.8 s | $0.077 | 148,619 | 14 | 0 |
| 8 | Guided | `pass` | 22.9 s | $0.051 | 112,426 | 0 | 5 |
| 1 | Guided | `pass` | 28.4 s | $0.053 | 91,383 | 0 | 6 |
| 1 | Baseline | `pass` | 34.8 s | $0.076 | 193,355 | 14 | 0 |
| 7 | Baseline | `pass` | 40.9 s | $0.088 | 299,833 | 15 | 0 |
| 7 | Guided | `pass` | 24.3 s | $0.070 | 149,213 | 0 | 11 |
| 15 | Guided | `wrong_answer` | 28.0 s | $0.054 | 101,099 | 0 | 6 |
| 15 | Baseline | `pass` | 60.6 s | $0.149 | 576,414 | 21 | 0 |
| 5 | Baseline | `pass` | 42.2 s | $0.085 | 221,776 | 15 | 0 |
| 5 | Guided | `pass` | 23.0 s | $0.049 | 89,392 | 0 | 5 |
| 2 | Guided | `wrong_answer` | 13.1 s | $0.027 | 49,780 | 0 | 2 |
| 2 | Baseline | `pass` | 36.2 s | $0.090 | 267,342 | 13 | 0 |
| 18 | Baseline | `pass` | 49.1 s | $0.155 | 479,491 | 16 | 0 |
| 18 | Guided | `pass` | 19.7 s | $0.046 | 70,634 | 0 | 3 |
| 13 | Guided | `pass` | 28.9 s | $0.057 | 141,710 | 0 | 7 |
| 13 | Baseline | `pass` | 36.7 s | $0.083 | 276,309 | 14 | 0 |
| 16 | Baseline | `pass` | 41.2 s | $0.184 | 453,615 | 13 | 0 |
| 16 | Guided | `pass` | 22.2 s | $0.050 | 112,636 | 0 | 6 |
| 9 | Guided | `pass` | 35.9 s | $0.079 | 208,307 | 1 | 15 |
| 9 | Baseline | `pass` | 29.0 s | $0.071 | 211,295 | 11 | 0 |
| 10 | Baseline | `pass` | 30.8 s | $0.072 | 167,201 | 14 | 0 |
| 10 | Guided | `pass` | 24.7 s | $0.044 | 80,367 | 0 | 5 |
| 4 | Guided | `pass` | 34.7 s | $0.058 | 104,149 | 0 | 5 |
| 4 | Baseline | `pass` | 57.1 s | $0.129 | 456,750 | 20 | 0 |
| 12 | Baseline | `pass` | 70.1 s | $0.094 | 223,712 | 17 | 0 |
| 12 | Guided | `wrong_answer` | 14.0 s | $0.030 | 37,657 | 0 | 2 |
| 3 | Guided | `pass` | 29.0 s | $0.053 | 100,642 | 0 | 8 |
| 3 | Baseline | `pass` | 43.0 s | $0.100 | 323,837 | 16 | 0 |

Rows follow run order. Wall time excludes index preparation.

## Scope

- One model and two caller questions, both in Rust. Finding callers is what a code
  graph is built for. On the bug-fix task
  [`undecided-calls`](../2026-12-20-undecided-calls-16), no saving was shown.
- Helix is a popular project, so the model may know parts of it from training. That
  applies to both arms.
- The comparison covers TokenSave and its rules together. It does not separate
  them.
- The rules were appended to the system prompt. A normal installation loads them
  as a rules file and also installs hooks, which this run did not test.

## Deviations from the documented runner

The run used a Claude Code claude.ai login instead of `ANTHROPIC_API_KEY`.

- **The Claude Code process used the operator's real `HOME`.** This departs from
  isolation rule 1 in `AGENTS.md`. TokenSave's installation, indexing and MCP
  server kept isolated homes.
- `--bare` was removed because it ignores claude.ai logins. Empty setting
  sources, strict MCP configuration, and disabled memory and instruction files
  remained. The preflight reported no loaded instruction files. Claude Code's
  built-in plugins may have been active in both arms.

## Environment

- TokenSave under test: `tokensave 8.0.0-rc.6`
- Claude Code 2.1.353, `claude-haiku-4-5-20251001`, Rust 1.100.1, seed 948
- Runner: `3803e71` (#50) plus [`runner.patch`](runner.patch), dev profile,
  `lite` features
- Limits: 30 turns and $0.22 per call. The runner counted $3.29 of $9.02 for the full
  run and $0.16 of $0.66 for the calibration, rounding each call up to a cent.

```sh
tokensave-bench agent run --task helix-home-path-callers --arms baseline,tokensave_guided \
  --repetitions 20 --total-budget-cents 902 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The records hold no prompts, answers or tool arguments.
