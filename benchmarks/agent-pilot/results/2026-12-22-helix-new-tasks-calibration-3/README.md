# Third calibration of the two new Helix tasks, clearer prompts, 2026-12-22

The [second calibration](../2026-12-22-helix-new-tasks-calibration-2) repeated with the
prompts from #63 (Refs #3, #52). `helix-short-hex` now states that a theme must never
panic on a malformed color, including one with non-ASCII characters.
`helix-undo-branch-test` now describes an edit sequence that shows the bug. Everything
else is unchanged. The prompts differ, so this run is not pooled with the earlier ones.

**One `helix-short-hex` trial passed, and the other three failed only the multibyte test.
No `helix-undo-branch-test` trial passed: in each, at least one test failed on the fixed
revision.**

## Result

| | `helix-short-hex` | `helix-undo-branch-test` |
|---|---:|---:|
| Baseline passed | 0 of 2 | 0 of 2 |
| Guided passed | 1 of 2 | 0 of 2 |
| Outcomes | `pass` (1), `check_failed` (3) | `fails_on_fixed` (4) |
| Most turns in one call (limit 40) | 24 | 25 |
| Highest trial cost (limit $0.45) | $0.228 | $0.309 |
| Charged, including the preflight | $0.82 of $2.25 | $1.02 of $2.25 |

### `helix-short-hex`: held-out tests that failed

| Repetition | Arm | Passed of 5 | Failed held-out tests |
|---:|---|---:|---|
| 0 | Baseline | 4 | `theme_colors_ignore_malformed_unicode` |
| 0 | Guided | 5 | none |
| 1 | Guided | 4 | `theme_colors_ignore_malformed_unicode` |
| 1 | Baseline | 4 | `theme_colors_ignore_malformed_unicode` |

Every trial implemented the shorthand forms: all four passed the other four held-out
tests. With the old prompt, two of four did. Whether a trial passes now depends only on
the multibyte test. The passing trial made no TokenSave call.

### `helix-undo-branch-test`: the agent's tests at the fixed revision

| Repetition | Arm | Passed with the fix | Failed with the fix |
|---:|---|---:|---:|
| 0 | Baseline | 5 | 5 |
| 0 | Guided | 4 | 2 |
| 1 | Guided | 6 | 2 |
| 1 | Baseline | 6 | 2 |

Each trial had at least one test fail on the fixed revision. The records hold counts
only, so they do not say whether an assertion was wrong or a test panicked during setup.
All four trials compiled, against three of four in the second calibration.

## Limits

No call reached a limit.

## TokenSave use

No guided trial called TokenSave.

## Trials

| Task | Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| `helix-short-hex` | 0 | Baseline | `check_failed` | 132.9 s | $0.228 | 558,624 | 16 | 10 | 0 | n/a |
| `helix-short-hex` | 0 | Guided | `pass` | 105.5 s | $0.211 | 754,002 | 24 | 19 | 0 | 4.1 s |
| `helix-short-hex` | 1 | Guided | `check_failed` | 73.2 s | $0.148 | 496,377 | 19 | 15 | 0 | 3.9 s |
| `helix-short-hex` | 1 | Baseline | `check_failed` | 111.0 s | $0.202 | 511,357 | 17 | 14 | 0 | n/a |
| `helix-undo-branch-test` | 0 | Baseline | `fails_on_fixed` | 170.2 s | $0.309 | 922,377 | 25 | 19 | 0 | n/a |
| `helix-undo-branch-test` | 0 | Guided | `fails_on_fixed` | 103.1 s | $0.155 | 263,900 | 10 | 8 | 0 | 4.6 s |
| `helix-undo-branch-test` | 1 | Guided | `fails_on_fixed` | 172.3 s | $0.271 | 553,918 | 17 | 11 | 0 | 3.9 s |
| `helix-undo-branch-test` | 1 | Baseline | `fails_on_fixed` | 154.3 s | $0.253 | 772,170 | 25 | 20 | 0 | n/a |

Rows follow run order. "Native retrieval calls" counts Read, Glob and Grep; edits and
writes are not included. Total input tokens include cache reads and cache writes.

## Across the three calibrations

| | First | Second | Third, clearer prompts |
|---|---:|---:|---:|
| `helix-short-hex` passed | 0 of 4 | 0 of 4 | 1 of 4 |
| `helix-undo-branch-test` passed | 1 of 4 | 0 of 4 | 0 of 4 |
| Guided trials that called TokenSave | 1 of 4 | 1 of 4 | 0 of 4 |

These calibrations provide too few passing trials to assess a difference between the
arms. In `helix-short-hex`, the task now passes in some trials and fails in others,
which the plan required before a main run. `helix-undo-branch-test` passed 1 of 12
trials across the three calibrations.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7936310129)
was posted before any trial. The run followed it: no trial was repeated, dropped or added.

## Environment

- **TokenSave under test:** the binary of the
  [isolated caller-search run](../2026-12-21-helix-home-path-callers-isolated-20),
  SHA-256 `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`
  (`tokensave 8.0.0-rc.6` plus a backport of tokensave-core#113), built separately
- `claude-haiku-4-5-20251001`, Claude Code 2.1.354 checked with `--expect-claude-version`,
  Rust 1.100.1, seed 948
- Runner: `0c782ed`, the head of #63 before merge, dev profile, default `full`
  features, as `build.feature_tier` in the records shows. Prompt SHA-256 `03c22371…`
  for `helix-short-hex` and `82de1738…` for `helix-undo-branch-test`, as in the records.
- Login: `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`, with an isolated `HOME`
- Limits: 40 turns and $0.45 per call, $2.25 per task, rounding each call up to a cent

```sh
CLAUDE_CODE_OAUTH_TOKEN=... tokensave-bench agent run --task <task> \
  --arms baseline,tokensave_guided --repetitions 2 --total-budget-cents 225 \
  --tokensave <binary> --expect-claude-version 2.1.354 --out <task>.jsonl
tokensave-bench agent report --input <task>.jsonl > <task>.report.json
```

The records hold no prompts, answers, patches, tool arguments, credentials or names
of the agent's tests.
