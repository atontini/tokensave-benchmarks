# Claude rules comparison, 2026-12-20

Five live repetitions of `undecided-calls` (Refs #3) with Claude Haiku 4.5. Two
arms differ only in the rules text:

- **Installed:** the text that `tokensave install --agent claude` writes
  (1,514 bytes).
- **Candidate:** the text proposed in tokensave-dev/tokensave-cli#1485
  (1,507 bytes), in [`candidate-rules.md`](candidate-rules.md).

**The candidate rules led to TokenSave use in 5 of 5 trials, against 4 of 5 for
the installed rules. This misses the target set before the run,** which was 4 or 5
of 5 against 1 or 2. The run does not show that the new text increases use.

## Summary

| | Installed | Candidate |
|---|---:|---:|
| Trials that called TokenSave | 4 of 5 | 5 of 5 |
| Trials that started with TokenSave or `ToolSearch` | 3 of 5 | 5 of 5 |
| TokenSave calls per trial | 0 to 18 | 6 to 13 |
| Native retrieval calls, all trials | 40 | 61 |
| Calls to a short tool name | 0 | 0 |
| Passed | 1 of 5 | 3 of 5 |
| Estimated cost, all trials | $0.998 | $0.932 |
| Mean wall time | 84.1 s | 86.8 s |

The number of trials that called TokenSave was chosen as the deciding measure
before the run. Passes and cost were set aside in advance because five trials per
arm are too few to judge them.

## The installed rules vary between runs

On this task, the same installed text led to TokenSave use in:

| Run | Trials with a TokenSave call |
|---|---:|
| [`2026-12-20-undecided-calls`](../2026-12-20-undecided-calls), calibration | 2 of 2 |
| [`2026-12-20-undecided-calls`](../2026-12-20-undecided-calls), five repetitions | 1 of 5 |
| This run | 4 of 5 |

The prompt, model, Claude Code version, TokenSave version and limits were the
same. The earlier 1 of 5 probably overstated the problem. Five trials are too few to
measure use reliably.

The candidate trials all started with TokenSave and made at least 6 calls to it.
That is consistent with the change working, but it is not enough to show it. No
trial called a short tool name, so this run did not test that fix.

## Trials

| Repetition | Rules | Outcome | First tool call | Wall time | Estimated cost | Total input tokens | Native retrieval calls | TokenSave calls |
|---|---|---|---|---:|---:|---:|---:|---:|
| 2 | Installed | `check_failed` | `ToolSearch` | 40.5 s | $0.097 | 267,085 | 2 | 8 |
| 2 | Candidate | `pass` | `tokensave_context` | 87.3 s | $0.162 | 581,204 | 8 | 13 |
| 0 | Candidate | `pass` | `tokensave_context` | 59.8 s | $0.131 | 490,036 | 5 | 12 |
| 0 | Installed | `check_failed` | `tokensave_status` | 167.8 s | $0.296 | 1,042,495 | 8 | 18 |
| 1 | Installed | `check_failed` | `Glob` | 62.9 s | $0.196 | 595,014 | 13 | 0 |
| 1 | Candidate | `check_failed` | `tokensave_status` | 110.6 s | $0.299 | 1,333,895 | 23 | 9 |
| 4 | Candidate | `pass` | `tokensave_context` | 112.7 s | $0.223 | 889,851 | 21 | 6 |
| 4 | Installed | `pass` | `ToolSearch` | 69.6 s | $0.200 | 821,891 | 7 | 16 |
| 3 | Installed | `check_failed` | `Read` | 79.7 s | $0.210 | 640,011 | 10 | 2 |
| 3 | Candidate | `check_failed` | `tokensave_context` | 63.5 s | $0.116 | 360,900 | 4 | 11 |

Rows follow run order. Tool names omit the `mcp__tokensave__` prefix. Wall time
excludes index preparation.

## Scope

- One model, one repository and one task. There is no baseline arm, so this run
  cannot show whether TokenSave helps.
- The held-out tests are stricter than in the earlier run, which used the first
  version of the task (`19a2d92`). Do not compare pass rates between the two.
- This run kept temporary files on disk. The earlier runs used a RAM disk, so do
  not compare timings.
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
- Runner: `778b9b6` (#44) plus [`runner.patch`](runner.patch), dev profile,
  `lite` features
- Limits: 40 turns and $0.45 per call. The runner counted $1.98 of $4.95,
  rounding each call up to a cent.

```sh
tokensave-bench agent run --task undecided-calls --compare-rules candidate-rules.md \
  --repetitions 5 --total-budget-cents 495 --out trials.jsonl
tokensave-bench agent report --input trials.jsonl > report.json
```

The records hold no prompts, answers or tool arguments.
