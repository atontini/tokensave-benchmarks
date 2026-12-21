# Caller search in Helix with a fixed TokenSave, 20 repetitions, 2026-12-21

A repeat of the [2026-12-20 Helix run](../2026-12-20-helix-home-path-callers-20)
(Refs #3, #52) with one TokenSave fix,
[tokensave-core#113](https://github.com/tokensave-dev/tokensave-core/pull/113). In the
earlier run, 3 of 20 TokenSave answers each missed one of the seven callers. The fix
corrects a wrong caller link that was the likely cause.

**With the fix, TokenSave and its rules gave the full answer in 20 of 20 trials, and
cost about 49% less than native tools.** The earlier run had 17 of 20 full answers.
That improvement is consistent with the fix but does not prove it: the difference
between the runs is not statistically clear (two-sided Fisher p = 0.23), as the plan
said beforehand. Claude Code also updated itself just before this run, so the fix is
not the only difference (see [Deviations](#deviations)).

## Result

| Full answer, all seven callers | Baseline | Guided |
|---|---:|---:|
| **This run, with the fix (deciding measure)** | 19 of 20 | **20 of 20** |
| Earlier run, without the fix | 20 of 20 | 17 of 20 |

No answer in this run missed a caller. The one baseline failure (repetition 13) was
stopped at the 30-turn limit without an answer.

| Guided divided by baseline | Ratio | 95% interval | Repetitions below 1.00 |
|---|---:|---:|---:|
| Cost | 0.51 | 0.42 to 0.62 | 19 of 20 |
| Wall time, both arms passed | 0.57 | 0.48 to 0.68 | 18 of 19 |
| Total input tokens | 0.36 | 0.26 to 0.49 | 19 of 20 |

Ratios are geometric means, paired by repetition. Cost and input tokens cover all
trials, including the failure. Wall time leaves out repetition 13, because a failed
trial is not a timing sample. The intervals use a t distribution on log ratios. In the 19 repetitions where both arms
passed, the cost ratio is 0.53 (0.44 to 0.64). By the rule set for the earlier run, this
counts as a saving: the whole cost interval is below 1.00, without fewer passes.

## Summary

| | Baseline | Guided |
|---|---:|---:|
| Passed | 19 of 20 | 20 of 20 |
| Trials that called TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $1.919 | $0.973 |
| Cost per success | $0.101 | $0.049 |
| Trial cost range | $0.057 to $0.169 | $0.028 to $0.074 |
| Mean wall time, passed trials | 38.2 s (19) | 21.9 s (20) |
| Mean total input tokens | 309,607 | 106,277 |
| Native retrieval calls, all trials | 319 | 6 |
| TokenSave calls, all trials | n/a | 134 |

## Compared with the earlier run

The runs are shown side by side and are not pooled. The earlier wall time ratio is
recalculated here from its records over the 17 repetitions where both arms passed. Its
own write-up gives 0.59, which includes failed trials.

| | 2026-12-20, without the fix | 2026-12-21, with the fix |
|---|---:|---:|
| Guided, full answers | 17 of 20 | 20 of 20 |
| Guided, cost per success | $0.062 | $0.049 |
| Cost ratio, 95% interval | 0.53 (0.43 to 0.65) | 0.51 (0.42 to 0.62) |
| Wall time ratio where both arms passed, 95% interval | 0.66 (0.54 to 0.81) | 0.57 (0.48 to 0.68) |

- **The wrong link is gone.** On the task's checkout, unmodified 8.0.0-rc.6 lists six
  callers of the real function as `confirmed` and `expand` as `other`. The fixed build
  lists all seven as `confirmed`. This was checked before any trial.
- **The cause of the earlier misses is still not confirmed.** Those records do not say
  which caller was missing. The runner now records this in `answer_score.missing`, and
  the list was empty for every answer in this run.
- **The saving is about the same.** The two cost intervals almost coincide.

## Trials

| Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls |
|---|---|---|---:|---:|---:|---:|---:|
| 19 | Baseline | `pass` | 35.4 s | $0.097 | 313,776 | 14 | 0 |
| 19 | Guided | `pass` | 19.4 s | $0.065 | 90,142 | 0 | 4 |
| 17 | Guided | `pass` | 30.6 s | $0.053 | 145,457 | 6 | 5 |
| 17 | Baseline | `pass` | 52.3 s | $0.121 | 377,365 | 17 | 0 |
| 0 | Baseline | `pass` | 35.2 s | $0.084 | 294,463 | 15 | 0 |
| 0 | Guided | `pass` | 27.6 s | $0.066 | 188,758 | 0 | 14 |
| 14 | Guided | `pass` | 20.3 s | $0.043 | 86,933 | 0 | 10 |
| 14 | Baseline | `pass` | 35.2 s | $0.080 | 208,905 | 14 | 0 |
| 6 | Baseline | `pass` | 29.1 s | $0.069 | 189,185 | 11 | 0 |
| 6 | Guided | `pass` | 21.6 s | $0.046 | 70,702 | 0 | 16 |
| 11 | Guided | `pass` | 20.5 s | $0.041 | 87,895 | 0 | 3 |
| 11 | Baseline | `pass` | 41.5 s | $0.104 | 332,118 | 14 | 0 |
| 8 | Baseline | `pass` | 26.0 s | $0.060 | 118,811 | 12 | 0 |
| 8 | Guided | `pass` | 22.7 s | $0.047 | 85,771 | 0 | 4 |
| 1 | Guided | `pass` | 12.1 s | $0.028 | 37,046 | 0 | 3 |
| 1 | Baseline | `pass` | 56.3 s | $0.119 | 430,074 | 18 | 0 |
| 7 | Baseline | `pass` | 34.2 s | $0.083 | 288,283 | 15 | 0 |
| 7 | Guided | `pass` | 18.9 s | $0.041 | 86,314 | 0 | 5 |
| 15 | Guided | `pass` | 16.5 s | $0.033 | 62,343 | 0 | 3 |
| 15 | Baseline | `pass` | 33.3 s | $0.078 | 169,237 | 16 | 0 |
| 5 | Baseline | `pass` | 38.9 s | $0.090 | 298,209 | 15 | 0 |
| 5 | Guided | `pass` | 20.6 s | $0.050 | 87,465 | 0 | 4 |
| 2 | Guided | `pass` | 32.8 s | $0.074 | 255,524 | 0 | 11 |
| 2 | Baseline | `pass` | 43.2 s | $0.125 | 430,052 | 21 | 0 |
| 18 | Baseline | `pass` | 46.3 s | $0.135 | 443,177 | 19 | 0 |
| 18 | Guided | `pass` | 20.1 s | $0.041 | 80,642 | 0 | 4 |
| 13 | Guided | `pass` | 19.1 s | $0.043 | 84,844 | 0 | 4 |
| 13 | Baseline | `agent_failed` | 66.5 s | $0.169 | 757,706 | 30 | 0 |
| 16 | Baseline | `pass` | 42.6 s | $0.106 | 378,882 | 16 | 0 |
| 16 | Guided | `pass` | 20.2 s | $0.041 | 97,088 | 0 | 6 |
| 9 | Guided | `pass` | 27.7 s | $0.058 | 133,806 | 0 | 12 |
| 9 | Baseline | `pass` | 35.3 s | $0.071 | 141,509 | 12 | 0 |
| 10 | Baseline | `pass` | 39.2 s | $0.096 | 368,998 | 18 | 0 |
| 10 | Guided | `pass` | 17.3 s | $0.049 | 91,971 | 0 | 4 |
| 4 | Guided | `pass` | 32.3 s | $0.066 | 149,877 | 0 | 12 |
| 4 | Baseline | `pass` | 25.7 s | $0.057 | 117,110 | 11 | 0 |
| 12 | Baseline | `pass` | 44.7 s | $0.108 | 397,059 | 18 | 0 |
| 12 | Guided | `pass` | 19.8 s | $0.044 | 99,995 | 0 | 5 |
| 3 | Guided | `pass` | 18.6 s | $0.044 | 102,972 | 0 | 5 |
| 3 | Baseline | `pass` | 32.0 s | $0.066 | 137,240 | 13 | 0 |

Rows follow run order. Wall time excludes index preparation.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7890269601)
was posted before any trial. The task, limits, arms, seed and rules text match the
earlier run. The run was not stopped early or extended, and all 40 trials are included.

## Scope

- One model and one caller question in one Rust repository. Finding callers is what a
  code graph is built for. On the bug-fix task
  [`undecided-calls`](../2026-12-20-undecided-calls-16), no saving was shown.
- Helix is a popular project, so the model may know parts of it from training. That
  applies to both arms.
- The comparison covers TokenSave and its rules together. The rules were appended to
  the system prompt. A normal installation loads them as a rules file and also installs
  hooks, which this run did not test.

## Deviations

- **Claude Code 2.1.354 instead of 2.1.353.** The plan called for the same version as
  the earlier run. It updated itself 83 seconds before this run started. All 40 trials used
  2.1.354, so the comparison between arms is not affected, but the comparison with the
  earlier run is.
- **The Claude Code process used the operator's real `HOME`**, because the run used a
  claude.ai login instead of `ANTHROPIC_API_KEY`. This departs from isolation rule 1 in
  `AGENTS.md`, as in the earlier runs. TokenSave's installation, indexing and MCP server
  kept isolated homes.
- `--bare` was removed because it ignores claude.ai logins. Empty setting sources,
  strict MCP configuration, and disabled memory and instruction files remained. The
  preflight reported no loaded instruction files. Claude Code's built-in plugins may
  have been active in both arms.

## Environment

- **TokenSave under test:** the published `tokensave 8.0.0-rc.6` and
  `tokensave-core 0.1.9` crates, plus
  [`core-0.1.9-pr113.patch`](core-0.1.9-pr113.patch). Release profile, default features,
  dependencies from the crate's `Cargo.lock`. The binary still reports `8.0.0-rc.6`, so
  the records do too. Its SHA-256 is
  `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`.
- **The patch is a backport.** #113 does not apply cleanly to 0.1.9. Its new module is
  unchanged, and its calls were inserted at the matching places. The six tests from #113
  pass on the result.
- `claude-haiku-4-5-20251001`, Rust 1.100.1, seed 948
- Runner: `8433902` plus the `answer_score.missing` change published with this run and
  [`runner.patch`](runner.patch), dev profile, `lite` features
- Limits: 30 turns and $0.22 per call. The runner counted $3.10 of $9.02, rounding each
  call up to a cent.

```sh
tokensave-bench agent run --task helix-home-path-callers --arms baseline,tokensave_guided \
  --repetitions 20 --total-budget-cents 902 --tokensave <fixed binary> --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The records hold no prompts, answers or tool arguments.
