# Architecture task in Helix, 20 repetitions, 2026-12-22

> **Isolation not verified** (added on 2026-12-24): agents could open files outside their checkout.
> No record shows that one did, and the records cannot rule it out. See
> [`ISOLATION.md`](../../ISOLATION.md).
>
> **Repeated on 2026-12-27** in the sandbox with rc.9: again no cost difference is shown, and 9 against 8
> of 20 trials passed. See the [new run](../2026-12-27-helix-field-impact-rc9).

The first main run of `helix-field-impact` (Refs #3, #52). The agent reads Helix without
changing it and answers an impact question. A small options struct in `helix-tui` gains a
second public field without a default, and the agent lists every function whose body would
have to be edited before the workspace compiles again. The expected answer has eight
functions, two in `helix-tui` and six in `helix-term`. An answer passes only if it matches the
set exactly.

**Guided passed 8 of 20 and baseline 3 of 20 (two-sided Fisher p = 0.16). The difference
is not significant at the 0.05 level. The run detected no cost difference: the ratio is 1.005,
with an interval of 0.85 to 1.18.**

## Result

| `helix-field-impact`, 20 repetitions | Baseline | Guided |
|---|---:|---:|
| Passed: exact set of 8 functions (deciding measure) | 3 of 20 | **8 of 20** |
| Found the 6 `helix-term` functions, missed the 2 in `helix-tui` | 8 | 6 |
| Found the 2 `helix-tui` functions, missed the 6 in `helix-term` | 8 | 4 |
| Other wrong answers | 1 (none correct) | 1 (7 of 8) |
| Stopped at the turn limit without an answer (`agent_failed`) | 0 | 1 |
| Answers with an entry not in the expected set | 9 | 3 |

| Paired by repetition | Repetitions |
|---|---:|
| Only guided passed | 6 |
| Only baseline passed | 1 |
| Both passed | 2 |
| Neither passed | 11 |

| Guided divided by baseline | Ratio | 95% interval | Repetitions below 1.00 |
|---|---:|---:|---:|
| Cost, all trials | 1.005 | 0.85 to 1.18 | 10 of 20 |
| Total input tokens, all trials | 1.07 | 0.78 to 1.47 | 10 of 20 |

Ratios are geometric means, paired by repetition, with a t interval on the log ratios.
Failed trials are not timing samples, so the planned paired wall-time comparison has
only the two repetitions in which both arms passed:

| Repetition | Baseline wall time | Guided wall time | Guided index preparation | Guided divided by baseline | Including index preparation |
|---:|---:|---:|---:|---:|---:|
| 9 | 101.9 s | 88.0 s | 3.5 s | 0.86 | 0.90 |
| 10 | 71.3 s | 117.1 s | 3.2 s | 1.64 | 1.69 |

Two pairs are too few for a reliable aggregate, so no mean ratio or interval is given. The
per-arm means in the summary below come from different sets of passed trials and cannot
replace this paired comparison.

- **Passes:** guided passed five more trials, but with p = 0.16 the run does not show
  that the rules help. A larger run would be needed to tell.
- **Paired sensitivity check:** Fisher's test, the planned primary test, uses the arm
  totals and drops the pairing. The exact two-sided McNemar test on the discordant pairs
  (6 guided only, 1 baseline only) gives p = 0.125. Both tests give the same conclusion at
  the 0.05 level.
- **Two ways to fail.** Almost every wrong answer found one of the two parts of the answer.
  The `helix-tui` sites are patterns, not struct initializers. The `helix-term` sites
  reach the struct only through a method that takes it. Each arm missed each part in some
  trials.
- **Cost:** the run detected no cost difference. The ratio is 1.005 (+0.49%), and the
  interval allows anything from a 15% saving to an 18% increase.

## TokenSave use

All 20 guided trials called TokenSave, 392 calls in all. Native retrieval calls fell from
399 to 155.

| Guided trials | Trials | Passed | Most used TokenSave tool |
|---|---:|---:|---|
| 4 to 9 TokenSave calls | 8 | 3 | `tokensave_search` |
| 22 to 35 TokenSave calls | 12 | 5 | `tokensave_read` (18 to 31 calls each) |

In the trials with many calls, `tokensave_read` replaced the native Read. The pass rates
of the two groups are similar (3 of 8 and 5 of 12), so the records do not link heavy
TokenSave use to passing. The `agent_failed` trial was in the second group.

## Context overhead

| Mean per trial | Baseline | Guided |
|---|---:|---:|
| First model call, context tokens | 6,738 | 9,618 |
| Model calls | 20.4 | 21.7 |
| Tool response bytes | 76,592 | 68,250 |
| Of which TokenSave | 0 | 42,172 |

The guided first call was 2,880 tokens larger on average (2,877 to 2,882 across the 20 pairs), as in the
[feature run](../2026-12-22-helix-short-hex-20). That is the rules and the tool definitions
loaded at start. ToolSearch was called in 15 guided trials. Tool responses were 11% smaller
in guided trials, but guided trials had more model calls, and total input tokens did not
fall. See the overhead analysis in
[#69](https://github.com/tokensave-dev/tokensave-benchmarks/pull/69) for the earlier runs.

## Summary

| | Baseline | Guided |
|---|---:|---:|
| Passed | 3 of 20 | 8 of 20 |
| Trials that called TokenSave | n/a | 20 of 20 |
| Estimated cost, all trials | $3.610 | $3.576 |
| Cost per success | $1.203 | $0.447 |
| Trial cost range | $0.085 to $0.310 | $0.098 to $0.241 |
| Mean wall time, passed trials | 83.3 s (3) | 91.5 s (8) |
| Mean index preparation, passed trials | n/a | 7.7 s (8) |
| Mean total input tokens | 598,219 | 611,540 |
| Native retrieval calls, all trials | 399 | 155 |
| TokenSave calls, all trials | n/a | 392 |
| Most turns in one call (limit 40) | 36 | 41 (`agent_failed`) |

Cost per success is lower for guided only because it passed five more trials, and that
difference is not significant. One index preparation took 28.5 s. The other seven took 3.2
to 7.5 s.

## How the run was planned

Two calibrations of two repetitions came first. Their records are
[`calibration.jsonl`](calibration.jsonl) and [`calibration-2.jsonl`](calibration-2.jsonl).

- **First calibration:** used the task's default limits of 30 turns and $0.22. One guided
  trial stopped at the turn limit, so the limits were raised to 40 turns and $0.45
  ([#3 comment](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7944069902)).
- **Second calibration:** passed 3 of 4 trials with the new limits.

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7944284840)
was posted before the main run. The run was not stopped early or extended, and all 40
trials are included. The calibrations are not pooled with the main run.

## Scope

- One model and one read-only architecture question in one Rust repository. The agents
  could not compile or run code.
- The comparison covers TokenSave and its rules together. The rules were appended to the
  system prompt. A normal installation loads them as a rules file and also installs hooks,
  which this run did not test.
- Helix is a popular project, so the model may know parts of it from training. That
  applies to both arms.
- The grader requires the exact set. A trial that found seven of eight functions fails
  like a trial that found none. The answer scores in the records show which part was
  found.

## Deviations

None from the plan.

## Environment

- **TokenSave under test:** the binary of the
  [isolated caller-search run](../2026-12-21-helix-home-path-callers-isolated-20),
  SHA-256 `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`
  (`tokensave 8.0.0-rc.6` plus a backport of tokensave-core#113), built separately
- `claude-haiku-4-5-20251001`, Claude Code 2.1.354 checked with `--expect-claude-version`,
  Rust 1.100.1, seed 948, prompt SHA-256 `0c57d80f…` as in the records
- Runner: `6d5411a` (`main`), dev profile, default `full` features, as
  `build.feature_tier` in the records shows
- Login: `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`, with an isolated `HOME`
- Limits: 40 turns and $0.45 per call. The runner counted $7.39 of $18.45, rounding each
  call up to a cent.

```sh
CLAUDE_CODE_OAUTH_TOKEN=... tokensave-bench agent run --task helix-field-impact \
  --arms baseline,tokensave_guided --repetitions 20 --max-turns 40 \
  --trial-budget-cents 45 --total-budget-cents 1845 --tokensave <binary> \
  --claude <Claude Code 2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The records hold no prompts, answers, patches, tool arguments or credentials. They hold
the expected function names that an answer missed, which are part of the task.

## Trials

| Repetition | Arm | Outcome | Correct of 8 | Extra entries | Missed | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---:|---|---:|---:|---:|---:|---:|---:|
| 19 | Baseline | `wrong_answer` | 0 | 1 | `helix-term`, `helix-tui` | 93.0 s | $0.164 | 534,509 | 22 | 21 | 0 |
| 19 | Guided | `pass` | 8 | 0 | none | 90.9 s | $0.210 | 773,774 | 36 | 4 | 30 |
| 17 | Guided | `wrong_answer` | 6 | 0 | `helix-tui` | 66.2 s | $0.144 | 407,989 | 34 | 3 | 29 |
| 17 | Baseline | `wrong_answer` | 2 | 1 | `helix-term` | 64.0 s | $0.120 | 274,756 | 12 | 11 | 0 |
| 0 | Baseline | `wrong_answer` | 6 | 0 | `helix-tui` | 93.1 s | $0.225 | 668,936 | 25 | 24 | 0 |
| 0 | Guided | `wrong_answer` | 6 | 0 | `helix-tui` | 78.9 s | $0.168 | 458,092 | 27 | 17 | 9 |
| 14 | Guided | `wrong_answer` | 2 | 1 | `helix-term` | 53.0 s | $0.123 | 409,522 | 16 | 9 | 5 |
| 14 | Baseline | `wrong_answer` | 6 | 0 | `helix-tui` | 67.2 s | $0.134 | 450,654 | 24 | 23 | 0 |
| 6 | Baseline | `wrong_answer` | 6 | 0 | `helix-tui` | 84.3 s | $0.187 | 726,119 | 25 | 24 | 0 |
| 6 | Guided | `pass` | 8 | 0 | none | 79.2 s | $0.156 | 376,912 | 34 | 2 | 30 |
| 11 | Guided | `pass` | 8 | 0 | none | 75.7 s | $0.205 | 772,743 | 31 | 25 | 5 |
| 11 | Baseline | `wrong_answer` | 2 | 1 | `helix-term` | 80.1 s | $0.145 | 379,069 | 15 | 14 | 0 |
| 8 | Baseline | `wrong_answer` | 2 | 1 | `helix-term` | 60.9 s | $0.110 | 219,023 | 11 | 10 | 0 |
| 8 | Guided | `wrong_answer` | 6 | 0 | `helix-tui` | 56.1 s | $0.104 | 248,323 | 24 | 0 | 22 |
| 1 | Guided | `wrong_answer` | 6 | 0 | `helix-tui` | 96.4 s | $0.241 | 1,116,539 | 34 | 1 | 31 |
| 1 | Baseline | `wrong_answer` | 6 | 0 | `helix-tui` | 124.9 s | $0.258 | 931,646 | 26 | 25 | 0 |
| 7 | Baseline | `wrong_answer` | 2 | 1 | `helix-term` | 96.6 s | $0.146 | 203,796 | 10 | 9 | 0 |
| 7 | Guided | `wrong_answer` | 2 | 1 | `helix-term` | 133.6 s | $0.172 | 307,756 | 14 | 9 | 4 |
| 15 | Guided | `pass` | 8 | 0 | none | 88.8 s | $0.207 | 899,673 | 32 | 1 | 29 |
| 15 | Baseline | `wrong_answer` | 2 | 1 | `helix-term` | 38.9 s | $0.085 | 158,152 | 8 | 7 | 0 |
| 5 | Baseline | `wrong_answer` | 6 | 0 | `helix-tui` | 120.5 s | $0.310 | 1,410,388 | 36 | 35 | 0 |
| 5 | Guided | `pass` | 8 | 0 | none | 100.7 s | $0.217 | 900,004 | 35 | 5 | 27 |
| 2 | Guided | `wrong_answer` | 2 | 0 | `helix-term` | 32.5 s | $0.098 | 241,515 | 14 | 4 | 8 |
| 2 | Baseline | `pass` | 8 | 0 | none | 76.8 s | $0.157 | 504,040 | 23 | 22 | 0 |
| 18 | Baseline | `wrong_answer` | 6 | 0 | `helix-tui` | 130.4 s | $0.265 | 1,107,635 | 35 | 34 | 0 |
| 18 | Guided | `wrong_answer` | 6 | 0 | `helix-tui` | 71.0 s | $0.179 | 686,178 | 37 | 0 | 35 |
| 13 | Guided | `wrong_answer` | 2 | 1 | `helix-term` | 60.4 s | $0.115 | 285,098 | 13 | 5 | 6 |
| 13 | Baseline | `wrong_answer` | 6 | 0 | `helix-tui` | 82.9 s | $0.195 | 722,414 | 25 | 24 | 0 |
| 16 | Baseline | `wrong_answer` | 2 | 1 | `helix-term` | 77.2 s | $0.166 | 515,642 | 18 | 17 | 0 |
| 16 | Guided | `pass` | 8 | 0 | none | 91.2 s | $0.202 | 773,953 | 25 | 19 | 5 |
| 9 | Guided | `pass` | 8 | 0 | none | 88.0 s | $0.188 | 516,785 | 38 | 3 | 33 |
| 9 | Baseline | `pass` | 8 | 0 | none | 101.9 s | $0.258 | 1,044,348 | 28 | 27 | 0 |
| 10 | Baseline | `pass` | 8 | 0 | none | 71.3 s | $0.186 | 735,293 | 26 | 25 | 0 |
| 10 | Guided | `pass` | 8 | 0 | none | 117.1 s | $0.222 | 714,571 | 34 | 28 | 5 |
| 4 | Guided | `wrong_answer` | 6 | 0 | `helix-tui` | 81.5 s | $0.155 | 393,663 | 27 | 2 | 23 |
| 4 | Baseline | `wrong_answer` | 2 | 1 | `helix-term` | 60.2 s | $0.143 | 443,150 | 16 | 15 | 0 |
| 12 | Baseline | `wrong_answer` | 2 | 1 | `helix-term` | 92.9 s | $0.170 | 318,931 | 15 | 14 | 0 |
| 12 | Guided | `agent_failed` | n/a | n/a | n/a (no answer) | 98.5 s | $0.237 | 1,181,158 | 41 | 5 | 34 |
| 3 | Guided | `wrong_answer` | 7 | 0 | `helix-term` | 96.3 s | $0.232 | 766,543 | 37 | 13 | 22 |
| 3 | Baseline | `wrong_answer` | 6 | 0 | `helix-tui` | 70.0 s | $0.187 | 615,886 | 19 | 18 | 0 |

Rows follow run order. "Missed" names the crates whose expected functions the answer
left out. "Native retrieval calls" counts Read, Glob and Grep. Total input tokens include
cache reads and cache writes. Wall time excludes index preparation, which is in `index_ms`
in [`trials.jsonl`](trials.jsonl).
