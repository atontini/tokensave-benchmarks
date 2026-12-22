# Calibration of the two new Helix tasks, 2026-12-22

Two paired repetitions of each new task (Refs #3, #52): the feature task
`helix-short-hex` (#57) and the test-writing task `helix-undo-branch-test` (#58).
The run checks the turn and cost limits and how hard each task is. It is not a
comparison of the arms, and it should not be pooled with later runs.

**The limits are adequate, but neither task can yet show a difference between the arms.
No `helix-short-hex` trial passed, and one of four `helix-undo-branch-test` trials passed.**

## Result

| | `helix-short-hex` | `helix-undo-branch-test` |
|---|---:|---:|
| Baseline passed | 0 of 2 | 0 of 2 |
| Guided passed | 0 of 2 | 1 of 2 |
| Outcomes of the failures | `check_failed` (4) | `fails_on_fixed` (3) |
| Most turns in one call (limit 40) | 16 | 30 |
| Highest trial cost (limit $0.45) | $0.211 | $0.332 |
| Charged, including the preflight | $0.67 of $2.25 | $1.03 of $2.25 |

- **Limits:** no call reached the turn or cost limit, so the limits stay as they are.
- **`helix-short-hex`:** every patch built, but some held-out test failed. The records
  keep only the outcome, not which of the five tests failed. One candidate is
  `theme_colors_ignore_malformed_unicode`, the multibyte case added in review of #57,
  which the upstream fix also fails. It is not known whether that test or another one
  caused these failures.
- **`helix-undo-branch-test`:** in three trials the agent's new test already failed with
  the upstream fix in place, so it does not describe the fixed behavior. The one pass was
  a guided trial that made no TokenSave call.
- **TokenSave use:** one of the four guided trials called TokenSave, twice, in
  `helix-short-hex`. The other three guided trials made no TokenSave call.

## Trials

| Task | Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| `helix-short-hex` | 0 | Baseline | `check_failed` | 64.0 s | $0.128 | 276,494 | 13 | 10 | 0 | n/a |
| `helix-short-hex` | 0 | Guided | `check_failed` | 69.0 s | $0.171 | 469,732 | 15 | 10 | 0 | 3.8 s |
| `helix-short-hex` | 1 | Guided | `check_failed` | 57.0 s | $0.124 | 404,977 | 15 | 9 | 2 | 3.7 s |
| `helix-short-hex` | 1 | Baseline | `check_failed` | 114.4 s | $0.211 | 528,599 | 16 | 11 | 0 | n/a |
| `helix-undo-branch-test` | 0 | Baseline | `fails_on_fixed` | 181.0 s | $0.332 | 1,049,882 | 30 | 21 | 0 | n/a |
| `helix-undo-branch-test` | 0 | Guided | `fails_on_fixed` | 111.0 s | $0.164 | 278,634 | 11 | 9 | 0 | 4.1 s |
| `helix-undo-branch-test` | 1 | Guided | `pass` | 167.9 s | $0.304 | 908,558 | 25 | 19 | 0 | 4.0 s |
| `helix-undo-branch-test` | 1 | Baseline | `fails_on_fixed` | 119.4 s | $0.199 | 630,420 | 22 | 17 | 0 | n/a |

Rows follow run order. "Native retrieval calls" counts Read, Glob and Grep; edits and
writes are not included. Total input tokens include cache reads and cache writes.

## Next steps

1. Record, for each graded trial, which held-out tests passed and failed, so a failure
   of `helix-short-hex` can be traced to a test. Until then, a main run would report
   failures without a reason.
2. Then decide whether `helix-short-hex` keeps the multibyte test as a requirement, and
   whether the prompt of `helix-undo-branch-test` should say more about the fixed behavior.
3. Calibrate again before any main run.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7934955975)
was posted before any trial. The run followed it: no trial was repeated, dropped or added.

## Environment

- **TokenSave under test:** the binary of the
  [isolated caller-search run](../2026-12-21-helix-home-path-callers-isolated-20),
  SHA-256 `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`
  (`tokensave 8.0.0-rc.6` plus a backport of tokensave-core#113)
- `claude-haiku-4-5-20251001`, Claude Code 2.1.354 checked with `--expect-claude-version`,
  Rust 1.100.1, seed 948
- Runner: `3227810` (`main`), dev profile, default `full` features, as `build.feature_tier`
  in the records shows. The feature tier applies to the runner; the TokenSave binary under
  test was built separately with its own default features.
- Login: `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`, with an isolated `HOME`
- Limits: 40 turns and $0.45 per call, $2.25 per task, rounding each call up to a cent

```sh
CLAUDE_CODE_OAUTH_TOKEN=... tokensave-bench agent run --task <task> \
  --arms baseline,tokensave_guided --repetitions 2 --total-budget-cents 225 \
  --tokensave <binary> --expect-claude-version 2.1.354 --out <task>.jsonl
tokensave-bench agent report --input <task>.jsonl > <task>.report.json
```

The records hold no prompts, answers, patches, tool arguments or credentials.
