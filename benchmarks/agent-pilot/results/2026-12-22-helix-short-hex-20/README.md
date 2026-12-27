# Feature task in Helix, 20 repetitions, 2026-12-22

> **Isolation not verified** (added on 2026-12-24): agents could open files outside their checkout,
> including the held-out tests. No record shows that one did, and the records cannot rule it out.
> See [`ISOLATION.md`](../../ISOLATION.md).
>
> **Repeated in the sandbox on 2026-12-27** with
> [8.0.0-rc.8](../2026-12-27-helix-short-hex-isolated-rc8): no difference shown there either, cost
> ratio 0.95 (0.77 to 1.16).

The first main run of `helix-short-hex` (Refs #3, #52), with the prompt from #63. The agent
adds the CSS shorthand hex colors `#RGB` and `#RGBA` to Helix's themes. Five held-out tests
grade the patch. One of them, the multibyte test, checks that a theme ignores a malformed
color such as `#abé` without panicking.

**No difference between the arms was shown. Guided passed 6 of 20 and baseline 4 of 20
(two-sided Fisher p = 0.72), and the run detected no cost difference. Of the 30 failures,
29 failed only the multibyte test.**

## Result

| `helix-short-hex`, 20 repetitions | Baseline | Guided |
|---|---:|---:|
| Passed: all five held-out tests (deciding measure) | 4 of 20 | **6 of 20** |
| Failed only the multibyte test | 16 | 13 |
| Failed other held-out tests too | 0 | 1 |

| Guided divided by baseline | Ratio | 95% interval | Repetitions below 1.00 |
|---|---:|---:|---:|
| Cost, all trials | 1.01 | 0.88 to 1.17 | 7 of 20 |
| Total input tokens, all trials | 1.17 | 0.98 to 1.41 | 7 of 20 |

Ratios are geometric means, paired by repetition, with a t interval on the log ratios.
Both arms passed in only two repetitions (0 and 3), too few for a wall-time ratio, so
none is given. Failed trials are not timing samples.

- **Passes:** the difference of two passes is well within chance. The run cannot tell
  whether the rules help on this task.
- **Cost:** the run detected no cost difference. The ratio is 1.01, and its interval,
  0.88 to 1.17, allows anything from a 12% saving to a 17% increase.
- **The multibyte test decides the task.** In 39 of 40 trials, the patch passed the four
  tests of the shorthand feature itself. The upstream Helix commit fails the multibyte
  test too.

## TokenSave use

| Guided trials | Called TokenSave | Did not |
|---|---:|---:|
| Passed | 3 | 3 |
| Failed | 9 | 5 |
| All | 12 of 20 (29 calls) | 8 of 20 |

More guided trials called TokenSave than in the calibrations, where 2 of 12 did. Passes
were split evenly between trials that called it and trials that did not, so the records
do not link TokenSave calls to passing.

## Summary

| | Baseline | Guided |
|---|---:|---:|
| Passed | 4 of 20 | 6 of 20 |
| Trials that called TokenSave | n/a | 12 of 20 |
| Estimated cost, all trials | $3.317 | $3.313 |
| Cost per success | $0.829 | $0.552 |
| Trial cost range | $0.072 to $0.237 | $0.106 to $0.228 |
| Mean wall time, passed trials | 107.7 s (4) | 101.0 s (6) |
| Mean index preparation, passed trials | n/a | 3.7 s (6) |
| Mean total input tokens | 452,509 | 507,520 |
| Native retrieval calls, all trials | 226 | 232 |
| TokenSave calls, all trials | n/a | 29 |
| Most turns in one call (limit 40) | 25 | 26 |

Cost per success is lower for guided only because it passed two more trials; the
difference in passes is not significant.

## How the run was planned

The [plan on #3](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7937196066)
was posted before any trial, after the third calibration (#64) passed 1 of 4 trials.
The run was not stopped early or extended, and all 40 trials are included. No call
reached the turn or cost limit.

## Scope

- One model and one feature task in one Rust repository. The agents could not compile
  or run code.
- The comparison covers TokenSave and its rules together. The rules were appended to the
  system prompt. A normal installation loads them as a rules file and also installs hooks,
  which this run did not test.
- Helix is a popular project, so the model may know parts of it from training. That
  applies to both arms.
- Pass rates near 25% mostly reflect one held-out test. A task where several requirements
  differ between trials would measure correctness more finely.

## Deviations

None from the plan.

## Environment

- **TokenSave under test:** the binary of the
  [isolated caller-search run](../2026-12-21-helix-home-path-callers-isolated-20),
  SHA-256 `5b270c273338e34dfbe0e25fa7df57fee3f64feaae7ffe9611e6b0203843d53c`
  (`tokensave 8.0.0-rc.6` plus a backport of tokensave-core#113), built separately
- `claude-haiku-4-5-20251001`, Claude Code 2.1.354 checked with `--expect-claude-version`,
  Rust 1.100.1, seed 948, prompt SHA-256 `03c22371…` as in the records
- Runner: `133bdcf` (`main`), dev profile, default `full` features, as
  `build.feature_tier` in the records shows
- Login: `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`, with an isolated `HOME`
- Limits: 40 turns and $0.45 per call. The runner counted $6.84 of $18.45, rounding each
  call up to a cent.

```sh
CLAUDE_CODE_OAUTH_TOKEN=... tokensave-bench agent run --task helix-short-hex \
  --arms baseline,tokensave_guided --repetitions 20 --total-budget-cents 1845 \
  --tokensave <binary> --expect-claude-version 2.1.354 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The records hold no prompts, answers, patches, tool arguments or credentials.

## Trials

| Repetition | Arm | Outcome | Held-out tests passed of 5 | Failed held-out tests | Wall time | Estimated cost | Total input tokens | Turns | Native retrieval calls | TokenSave calls |
|---:|---|---|---:|---|---:|---:|---:|---:|---:|---:|
| 19 | Baseline | `check_failed` | 4 | multibyte | 80.6 s | $0.166 | 438,607 | 15 | 10 | 0 |
| 19 | Guided | `check_failed` | 4 | multibyte | 69.7 s | $0.150 | 439,093 | 15 | 10 | 0 |
| 17 | Guided | `pass` | 5 | none | 131.9 s | $0.228 | 691,849 | 26 | 9 | 10 |
| 17 | Baseline | `check_failed` | 4 | multibyte | 103.0 s | $0.201 | 550,460 | 16 | 11 | 0 |
| 0 | Baseline | `pass` | 5 | none | 92.9 s | $0.177 | 396,605 | 12 | 8 | 0 |
| 0 | Guided | `pass` | 5 | none | 121.1 s | $0.186 | 478,707 | 17 | 10 | 1 |
| 14 | Guided | `pass` | 5 | none | 90.1 s | $0.190 | 570,948 | 16 | 11 | 0 |
| 14 | Baseline | `check_failed` | 4 | multibyte | 65.8 s | $0.118 | 209,471 | 9 | 6 | 0 |
| 6 | Baseline | `check_failed` | 4 | multibyte | 88.5 s | $0.193 | 579,333 | 17 | 11 | 0 |
| 6 | Guided | `pass` | 5 | none | 68.9 s | $0.139 | 451,055 | 17 | 11 | 1 |
| 11 | Guided | `check_failed` | 4 | multibyte | 74.8 s | $0.136 | 460,779 | 22 | 14 | 4 |
| 11 | Baseline | `pass` | 5 | none | 128.4 s | $0.228 | 725,154 | 25 | 20 | 0 |
| 8 | Baseline | `check_failed` | 4 | multibyte | 59.4 s | $0.116 | 341,682 | 16 | 12 | 0 |
| 8 | Guided | `check_failed` | 4 | multibyte | 67.2 s | $0.124 | 343,420 | 14 | 8 | 1 |
| 1 | Guided | `check_failed` | 4 | multibyte | 85.3 s | $0.185 | 557,909 | 19 | 14 | 0 |
| 1 | Baseline | `check_failed` | 4 | multibyte | 100.4 s | $0.201 | 588,168 | 17 | 11 | 0 |
| 7 | Baseline | `check_failed` | 4 | multibyte | 71.3 s | $0.155 | 486,334 | 16 | 13 | 0 |
| 7 | Guided | `check_failed` | 4 | multibyte | 89.1 s | $0.163 | 602,604 | 22 | 12 | 5 |
| 15 | Guided | `check_failed` | 4 | multibyte | 76.0 s | $0.160 | 561,136 | 19 | 13 | 1 |
| 15 | Baseline | `check_failed` | 4 | multibyte | 80.0 s | $0.144 | 240,977 | 9 | 6 | 0 |
| 5 | Baseline | `check_failed` | 4 | multibyte | 80.0 s | $0.122 | 366,593 | 17 | 13 | 0 |
| 5 | Guided | `check_failed` | 0 | `hex_colors_accept_three_digits`, `hex_colors_reject_other_forms`, `theme_colors_accept_short_forms_and_ignore_alpha`, multibyte, `themes_resolve_short_colors` | 101.9 s | $0.203 | 504,478 | 15 | 9 | 0 |
| 2 | Guided | `check_failed` | 4 | multibyte | 45.8 s | $0.106 | 327,429 | 13 | 9 | 0 |
| 2 | Baseline | `pass` | 5 | none | 101.6 s | $0.190 | 470,295 | 14 | 11 | 0 |
| 18 | Baseline | `check_failed` | 4 | multibyte | 115.3 s | $0.237 | 774,949 | 22 | 16 | 0 |
| 18 | Guided | `check_failed` | 4 | multibyte | 85.0 s | $0.179 | 634,313 | 20 | 14 | 1 |
| 13 | Guided | `check_failed` | 4 | multibyte | 82.0 s | $0.124 | 355,046 | 18 | 14 | 1 |
| 13 | Baseline | `check_failed` | 4 | multibyte | 47.6 s | $0.072 | 194,008 | 16 | 13 | 0 |
| 16 | Baseline | `check_failed` | 4 | multibyte | 58.2 s | $0.134 | 372,930 | 13 | 9 | 0 |
| 16 | Guided | `check_failed` | 4 | multibyte | 108.6 s | $0.164 | 478,304 | 26 | 22 | 1 |
| 9 | Guided | `pass` | 5 | none | 98.3 s | $0.223 | 755,881 | 19 | 13 | 0 |
| 9 | Baseline | `check_failed` | 4 | multibyte | 88.4 s | $0.188 | 552,576 | 17 | 11 | 0 |
| 10 | Baseline | `check_failed` | 4 | multibyte | 73.8 s | $0.144 | 341,495 | 12 | 7 | 0 |
| 10 | Guided | `check_failed` | 4 | multibyte | 62.5 s | $0.148 | 447,397 | 14 | 9 | 0 |
| 4 | Guided | `check_failed` | 4 | multibyte | 78.6 s | $0.158 | 437,770 | 14 | 8 | 2 |
| 4 | Baseline | `check_failed` | 4 | multibyte | 72.0 s | $0.150 | 501,240 | 21 | 16 | 0 |
| 12 | Baseline | `check_failed` | 4 | multibyte | 86.5 s | $0.199 | 613,941 | 19 | 14 | 0 |
| 12 | Guided | `check_failed` | 4 | multibyte | 76.1 s | $0.152 | 504,002 | 18 | 12 | 1 |
| 3 | Guided | `pass` | 5 | none | 95.8 s | $0.195 | 548,275 | 16 | 10 | 0 |
| 3 | Baseline | `pass` | 5 | none | 108.0 s | $0.182 | 305,357 | 11 | 8 | 0 |

Rows follow run order. "Multibyte" is `theme_colors_ignore_malformed_unicode`. "Native
retrieval calls" counts Read, Glob and Grep. Total input tokens include cache reads and
cache writes. Wall time excludes index preparation, which is in `index_ms` in
[`trials.jsonl`](trials.jsonl).
