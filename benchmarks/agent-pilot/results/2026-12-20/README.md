# Live agent pilot, 2026-12-20

First live run of `tokensave-bench agent` (Refs #3): three matched pairs on
`build-lock-package-fields` with Claude Haiku 4.5.

**This run does not show a TokenSave effect.** The agent never called a
TokenSave tool in any trial. Every trial made one `Read` and one `Edit`, so the
difference in pass counts cannot come from TokenSave retrieval.

## Results

| Arm | Passed | TokenSave calls | Estimated cost, all trials | Cost per success |
|---|---:|---:|---:|---:|
| Baseline | 0 of 3 | 0 | $0.179 | n/a |
| TokenSave | 2 of 3 | 0 | $0.154 | $0.077 |

| Repetition | Arm | Outcome | Wall time | Total input tokens | Output tokens | Estimated cost |
|---|---|---|---:|---:|---:|---:|
| 2 | Baseline | `grader_compile_failed` | 42.7 s | 35,233 | 6,552 | $0.068 |
| 2 | TokenSave | `pass` | 37.2 s | 42,152 | 5,976 | $0.070 |
| 1 | TokenSave | `pass` | 25.3 s | 39,711 | 3,482 | $0.037 |
| 1 | Baseline | `check_failed` | 35.0 s | 33,839 | 5,205 | $0.047 |
| 0 | Baseline | `check_failed` | 45.3 s | 36,210 | 7,559 | $0.063 |
| 0 | TokenSave | `check_failed` | 32.9 s | 41,138 | 4,963 | $0.047 |

Rows follow run order. Total input combines uncached, cache-read and
cache-write tokens.

- With TokenSave connected, total input was 4,928 to 6,919 tokens higher per
  pair, with the same tool calls and turns. Tool definitions and server
  instructions are the likely source; this run did not measure them separately.
- No pair passed in both arms, so there is no paired timing comparison.
- Index preparation took 0.8 to 1.3 s and is excluded from wall time.
- All three pairs were usable for token and cost differences.

The prompt names the file and the function to change, so the task needs no code
search. Measuring retrieval needs a task where the agent must find the code.

## Deviations from the documented runner

The run used a Claude Code claude.ai login instead of `ANTHROPIC_API_KEY`.
[`runner.patch`](runner.patch) is the complete change against
`937363b`.

- **The Claude Code process used the operator's real `HOME`.** This departs from
  isolation rule 1 in `AGENTS.md`. TokenSave indexing, the MCP server and the
  grader kept isolated homes.
- `--bare` was removed because it ignores claude.ai logins. Empty setting
  sources, strict MCP configuration, and disabled memory and instruction files
  remained. The preflight reported no loaded instruction files. Claude Code's
  built-in plugins may have been active in both arms.

Do not pool these trials with runs of the unmodified runner.

## Environment

- Runner: `937363b` plus the patch, dev profile, `lite` features. The
  `build` section of the manifest describes the runner.
- TokenSave under test: `tokensave 8.0.0-rc.6`, binary SHA-256
  `de68c6237ddb41bbe52045ab50e65992c522c49579e3dafd66f8c2242e38db7b`
- Claude Code 2.1.353, `claude-haiku-4-5-20251001`, Rust 1.100.1, seed 948
- Limits: $0.15 per call and $1.05 in total. The runner counted $0.36 of
  estimated spend, rounding each call up to a cent.

```sh
cargo build --locked --no-default-features --features lite
target/debug/tokensave-bench agent run --out trials.jsonl
target/debug/tokensave-bench agent report --input trials.jsonl > report.json
```

[`trials.jsonl`](trials.jsonl) holds the manifest and the records, without
prompts, answers or tool arguments. [`report.json`](report.json) is the runner's
summary. The grading criteria are in `src/agent_bench/grader.rs`.
