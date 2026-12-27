# A mix of tasks: does TokenSave save cost overall?

This page combines the main sandbox runs of 2026-12-27 with Haiku 4.5 into one mix, in which each task counts
once (Refs #107). It compares native tools with TokenSave and its rules.

**In this mix of eight tasks, TokenSave cost 25% less and the cost per correct answer was about 20% lower. This does
not show a saving for coding work in general.**

| One pass over the 8 tasks | Native tools | TokenSave | Ratio or difference (95% interval) |
|---|---:|---:|---:|
| **Cost** | $1.32 | $1.00 | **0.75** (0.70 to 0.81) |
| Expected correct answers | 5.0 of 8 | 4.7 of 8 | −0.3 (−1.0 to +0.4) |
| **Cost per correct answer** | $0.26 | $0.21 | **0.80** (0.68 to 0.96) |
| Agent time | 570 s | 504 s | not tested |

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

- **The saving comes from four tasks:** the two caller searches and the two bug fixes in which the agent has to find the
  place first. The other four show no cost difference.
- **On the ripgrep impact question, fewer answers were correct** with TokenSave.

## How much depends on the mix

| Mix | Cost ratio (95% interval) | Cost per correct answer (95% interval) |
|---|---:|---:|
| All 8 tasks | 0.75 (0.70 to 0.81) | 0.80 (0.68 to 0.96) |
| Without the 2 caller searches | 0.85 (0.78 to 0.92) | 1.00 (0.79 to 1.26) |

- **Without the caller searches, a cost saving remains, but none per correct answer.** Fewer answers were correct
  with TokenSave in those six tasks (2.9 instead of 3.4), a difference that is within chance.
- **Leaving out only one caller search is enough** for the interval of the cost per correct answer to include 1.00.

## Why this is not a general result

- **Eight tasks are few.** The intervals above cover only the variation between repetitions of these tasks. If the
  tasks are treated as a sample of possible tasks, the geometric mean cost ratio is 0.71 with an interval of
  0.49 to 1.02, which includes 1.00.
- **The tasks were not drawn at random.** The first seven were chosen for other questions, and their results were known
  before they were combined. Only `worktree-config` was added to the mix before its result was known.
- **Real work has other shares.** Each task counts once here. A mix with more caller searches saves more, and one
  with none saves less.
- Four of the eight tasks use TokenSave's own repositories, all eight are in Rust, and two ran with rc.8.
- One model, Haiku 4.5. For Sonnet, the sandbox has only two tasks with this comparison: the caller search in Helix
  was cheaper with TokenSave (0.63) and the feature dearer (1.14).
- Tests and reviews, two of the kinds named in #107, are missing.

## Method

For each task and arm, take the mean cost and the pass rate of all usable pairs. The cost of one pass over the mix is
the sum of the mean costs, and the expected correct answers are the sum of the pass rates. The cost per correct
answer divides the two. Failed trials count with their cost. No trials are pooled, so a task with fewer pairs has the
same weight.

The intervals come from a bootstrap: 10,000 times, draw the pairs of each task again with replacement and repeat the
calculation, then take the 2.5% and 97.5% points. The interval over tasks is a t interval on the eight mean logarithms
of the cost ratio. All of it is descriptive. The comparisons are not corrected for their number, and no rule was fixed
in advance for the mix.
