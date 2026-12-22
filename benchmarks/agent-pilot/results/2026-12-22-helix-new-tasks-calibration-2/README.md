# Second calibration of the two new Helix tasks, 2026-12-22

A repeat of the [first calibration](../2026-12-22-helix-new-tasks-calibration) (Refs #3,
#52) with the runner from #61. That runner records which held-out tests failed and how
many of the agent's tests passed, so each failure can be traced. The tasks, limits,
model and TokenSave binary are unchanged. The two runs are not pooled.

**No trial passed. In `helix-short-hex`, the multibyte held-out test failed in three of
four trials and was the only failure in two. In `helix-undo-branch-test`, each of the
three trials that compiled had at least one test fail on the fixed revision.**

## Result

| | `helix-short-hex` | `helix-undo-branch-test` |
|---|---:|---:|
| Baseline passed | 0 of 2 | 0 of 2 |
| Guided passed | 0 of 2 | 0 of 2 |
| Outcomes | `check_failed` (4) | `fails_on_fixed` (3), `grader_compile_failed` (1) |
| Most turns in one call (limit 40) | 17 | 36 |
| Highest trial cost (limit $0.45) | $0.158 | $0.304 |
| Charged, including the preflight | $0.62 of $2.25 | $0.97 of $2.25 |

### `helix-short-hex`: held-out tests that failed

| Repetition | Arm | Passed of 5 | Failed held-out tests |
|---:|---|---:|---|
| 0 | Baseline | 4 | `theme_colors_ignore_malformed_unicode` |
| 0 | Guided | 2 | `hex_colors_accept_three_digits`, `theme_colors_ignore_malformed_unicode`, `themes_resolve_short_colors` |
| 1 | Guided | 4 | `theme_colors_ignore_malformed_unicode` |
| 1 | Baseline | 3 | `theme_colors_accept_short_forms_and_ignore_alpha`, `themes_resolve_short_colors` |

- `theme_colors_ignore_malformed_unicode` failed in three trials. It checks that a theme
  ignores a malformed color such as `#abé`, whose fourth byte falls inside a character.
  The upstream Helix commit fails this test too: it slices the string at byte 4 and panics.
  The prompt asks that "a theme must keep ignoring a malformed color", but it does not
  mention multibyte characters.
- Two trials failed only that test. Without it they would have passed.
- The other failures were in the shorthand feature itself.

### `helix-undo-branch-test`: the agent's tests at the fixed revision

| Repetition | Arm | Outcome | Passed with the fix | Failed with the fix |
|---:|---|---|---:|---:|
| 0 | Baseline | `fails_on_fixed` | 6 | 3 |
| 0 | Guided | `fails_on_fixed` | 3 | 1 |
| 1 | Guided | `fails_on_fixed` | 5 | 4 |
| 1 | Baseline | `grader_compile_failed` | n/a | n/a |

Each trial that compiled had at least one test fail on the fixed revision. The records
hold counts only, so they do not say whether an assertion was wrong or a test panicked
during setup, and the agent's test names are not kept. The tests were not run without the fix,
because the grader stops at the first failure.

## Limits

No call reached a limit. The highest, 36 turns of 40 and $0.304 of $0.45, were in the
same `helix-undo-branch-test` baseline trial, which then did not compile.

## TokenSave use

One of the four guided trials called TokenSave: four calls, in `helix-short-hex`. The
other three guided trials made no TokenSave call.

## Trials

| Task | Repetition | Arm | Outcome | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls | Index preparation |
|---|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| `helix-short-hex` | 0 | Baseline | `check_failed` | 70.4 s | $0.158 | 467,984 | 17 | 14 | 0 | n/a |
| `helix-short-hex` | 0 | Guided | `check_failed` | 111.4 s | $0.155 | 339,701 | 16 | 9 | 4 | 5.9 s |
| `helix-short-hex` | 1 | Guided | `check_failed` | 47.1 s | $0.121 | 385,008 | 14 | 11 | 0 | 12.8 s |
| `helix-short-hex` | 1 | Baseline | `check_failed` | 62.4 s | $0.153 | 517,288 | 17 | 11 | 0 | n/a |
| `helix-undo-branch-test` | 0 | Baseline | `fails_on_fixed` | 141.2 s | $0.209 | 439,792 | 16 | 13 | 0 | n/a |
| `helix-undo-branch-test` | 0 | Guided | `fails_on_fixed` | 147.8 s | $0.227 | 537,773 | 17 | 13 | 0 | 8.2 s |
| `helix-undo-branch-test` | 1 | Guided | `fails_on_fixed` | 114.3 s | $0.200 | 578,254 | 22 | 19 | 0 | 6.2 s |
| `helix-undo-branch-test` | 1 | Baseline | `grader_compile_failed` | 127.1 s | $0.304 | 1,233,591 | 36 | 33 | 0 | n/a |

Rows follow run order. "Native retrieval calls" counts Read, Glob and Grep; edits and
writes are not included. Total input tokens include cache reads and cache writes.

## Across both calibrations

| | First calibration | Second calibration |
|---|---:|---:|
| `helix-short-hex` passed | 0 of 4 | 0 of 4 |
| `helix-undo-branch-test` passed | 1 of 4 | 0 of 4 |

These calibrations provide too few passing trials to assess a difference between the
arms. The one pass, a guided `helix-undo-branch-test` trial in the first calibration,
made no TokenSave call. Any change to a task, such as dropping or announcing the
multibyte requirement, needs a new calibration.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7935772041)
was posted before any trial. The run followed it: no trial was repeated, dropped or added.

## Environment

- **TokenSave under test:** the binary of the
  [isolated caller-search run](../2026-12-21-helix-home-path-callers-isolated-20),
  SHA-256 `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`
  (`tokensave 8.0.0-rc.6` plus a backport of tokensave-core#113), built separately
- `claude-haiku-4-5-20251001`, Claude Code 2.1.354 checked with `--expect-claude-version`,
  Rust 1.100.1, seed 948
- Runner: `d30b255` (`main`), dev profile, default `full` features, as
  `build.feature_tier` in the records shows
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
