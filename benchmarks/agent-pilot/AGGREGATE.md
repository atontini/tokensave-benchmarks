# A mix of tasks: does TokenSave save cost overall?

This page combines the main sandbox runs of 2026-12-27 with Haiku 4.5 into one mix, in which each task counts
once (Refs #107). It compares native tools with TokenSave and its rules.

**In this mix of eight tasks, TokenSave cost 25% less and the cost per correct answer was about 20% lower. The
second result depends on single tasks, and neither shows a saving for coding work in general.**

| One pass over the 8 tasks | Native tools | TokenSave | Ratio or difference (95% interval) |
|---|---:|---:|---:|
| **Cost** | $1.32 | $1.00 | **0.75** (0.70 to 0.81) |
| Expected correct answers | 5.0 of 8 | 4.7 of 8 | −0.3 (−1.0 to +0.4) |
| **Cost per correct answer** | $0.26 | $0.21 | **0.80** (0.68 to 0.96) |
| Agent time, without building the index | 570 s | 504 s | not tested |

## The tasks

| Task | Kind | TokenSave | Pairs | Cost ratio (95% interval) | Passed, native | Passed, TokenSave |
|---|---|---|---:|---:|---:|---:|
| [`source-reader-callers`](results/2026-12-27-source-reader-rc9) | Find callers | rc.9 | 20 | 0.31 (0.25 to 0.40) | 14 | 18 |
| [`helix-home-path-callers`](results/2026-12-27-helix-rc9) | Find callers | rc.9 | 20 | 0.46 (0.40 to 0.53) | 19 | 19 |
| [`worktree-config`](results/2026-12-27-worktree-config-rc9) | Bug fix, place not named | rc.9 | 20 | 0.62 (0.53 to 0.73) | 20 | 20 |
| [`undecided-calls`](results/2026-12-27-undecided-calls-isolated-rc8) | Bug fix, place not named | rc.8 | 16 | 0.75 (0.58 to 0.97) | 10 | 9 |
| [`helix-short-hex`](results/2026-12-27-helix-short-hex-isolated-rc8) | Feature | rc.8 | 20 | 0.95 (0.77 to 1.16) | 5 | 3 |
| [`helix-field-impact`](results/2026-12-27-helix-field-impact-rc9) | Impact of a change | rc.9 | 20 | 0.99 (0.83 to 1.18) | 8 | 9 |
| [`build-lock-package-fields`](results/2026-12-27-connected-unused-rc9) | Bug fix, place named | rc.9 | 20 | 0.99 (0.83 to 1.19) | 5 | 4 |
| [`ripgrep-loop-error-impact`](results/2026-12-27-ripgrep-impact-rc9) | Impact of a change | rc.9 | 20 | 1.02 (0.88 to 1.18) | 17 | 10 |

- **The saving comes from four tasks:** the two caller searches, and the two bug fixes in which the agent has to find
  the place first. The saving on `undecided-calls` is fragile, as its report explains. The other four show no cost difference.
- **On the ripgrep impact question, fewer answers were correct** with TokenSave (p 0.065). A
  [later run with 40 pairs](results/2026-12-28-ripgrep-impact-rc9) points the same way, with 25 against 34 passes (p 0.064), and
  TokenSave cost 13% more there (ratio 1.13, 1.01 to 1.26). It is not part of the mix.

## How much depends on the mix

| Mix | Cost ratio (95% interval) | Cost per correct answer (95% interval) |
|---|---:|---:|
| All 8 tasks | 0.75 (0.70 to 0.81) | 0.80 (0.68 to 0.96) |
| Without `worktree-config`, the task added last | 0.78 (0.72 to 0.84) | 0.85 (0.68 to 1.05) |
| Without the 2 caller searches | 0.85 (0.78 to 0.92) | 1.00 (0.79 to 1.26) |

- **Without the caller searches, a cost saving remains, but none per correct answer.** Fewer answers were correct
  with TokenSave in those six tasks (2.9 instead of 3.4), a difference that is within chance.
- **The lower cost per correct answer became visible only with the eighth task.** Leaving out `worktree-config` or one
  caller search is enough for its interval to include 1.00.

## Why this is not a general result

- **Eight tasks are few.** The intervals above cover only the variation between repetitions of these tasks. If the
  tasks are treated as a sample of possible tasks, the geometric mean cost ratio is 0.71 with an interval of
  0.49 to 1.02, which includes 1.00.
- **The tasks were not drawn at random.** The first seven were chosen for other questions, and their results were known
  before they were combined. `worktree-config` was added before its new run, and the plan said that it would join the mix
  whatever the result was. A small earlier run and the calibration had already pointed to a lower cost.
- **Real work has other shares.** Each task counts once here. A mix with more caller searches saves more, and one
  with none saves less.
- **A later task gave mixed results.** With Haiku 4.5, in a [caller search in Go](results/2026-12-28-gh-clone-address-callers-rc9)
  planned as a separate test, TokenSave cost 72% less, but only 6 of 20 answers were correct, against 13 of 20 with native tools.
  A [second run](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) does not confirm the difference: 14 of 30 with
  rc.9 and 16 of 30 with native tools.
- **A caller search in TypeScript depended on the model.** With Haiku 4.5, in a [separate test](results/2026-12-29-excalidraw-json-copy-callers-rc9) with a
  function drawn at random, TokenSave cost 63% less, and 20 of 20 answers were correct, against 9 of 20 with native tools.
  All 11 wrong answers missed the same call. **With Sonnet 5.6, the same task [cost 35% more](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9)
  with TokenSave** (1.35, 1.25 to 1.45), and all answers were correct in both setups.
- **No saving is shown for a refactoring.** In a [refactoring in Helix](results/2026-12-28-helix-terminal-config-rc9), also planned as a
  separate test, the cost ratio is 1.01 (0.90 to 1.12), with 14 of 20 passes against 17 of 20 with native tools.
- Four of the eight tasks use TokenSave's own repositories, all eight are in Rust, and two ran with rc.8.
- **One model, Haiku 4.5.** For Sonnet 5.6, the sandbox has only five tasks with this comparison. The caller search in
  Helix was cheaper with TokenSave, with rc.8 (0.63, 0.58 to 0.69) and [with rc.9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) (0.58, 0.55 to 0.61). The feature was
  dearer, with rc.8 (1.14, 1.01 to 1.28).
  [`worktree-config`](results/2026-12-28-worktree-config-sonnet-rc9), which gave a clear saving with Haiku, shows none
  with Sonnet and rc.9 (0.93, 0.82 to 1.06). The caller search in TypeScript was dearer (see above),
  and so was the [one in Go](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) (1.13, 1.02 to 1.26). So no general saving is shown for Sonnet.
- **Missing from #107:** writing tests and reviews, languages other than Rust, Go and TypeScript, and the other configurations, such as
  a connected but unused TokenSave. For that one see the
  [separate run](results/2026-12-27-connected-unused-rc9).

## Method

For each task and arm, take the mean cost and the pass rate of all usable pairs. The cost of one pass over the mix is
the sum of the mean costs, and the expected correct answers are the sum of the pass rates. The cost per correct
answer divides the two. Failed trials count with their cost. No trials are pooled, so a task with fewer pairs has the
same weight.

The intervals come from a bootstrap: 10,000 times, draw the pairs of each task again with replacement and repeat the
calculation, then take the 2.5% and 97.5% points. The interval over tasks is a t interval on the eight mean logarithms
of the cost ratio. All of it is descriptive. The comparisons are not corrected for their number, and apart
from adding the eighth task, no rule was fixed in advance for the mix.

This page was calculated from the listed records with a one-off script. No command generates it and no test checks it.
