# Rust module of the instruction benchmark in the sandbox, 5 repetitions, 2026-12-27

Does the result of `instructions-module` hold when the agents' code is graded in the sandbox? This repeats
the [run of 2026-12-24](../2026-12-24-instructions), whose grader ran that code with all rights of the
operator (Refs #104, #26). The
[plan](https://github.com/tokensave-dev/tokensave-benchmarks/issues/104#issuecomment-8124129854) was posted
before this run.

The agent writes a small Rust module in `tokensave-cli`. One arm gets the repository's instructions as a
single `AGENTS.md`, the other a short `AGENTS.md` with seven files for each kind of work. No arm uses
TokenSave.

## Result

**The result holds. Split files cost less, and all modules were right.**

- **Cost: lower.** Split files cost 0.42 times as much as the single file (95% interval 0.35 to 0.51).
  Before, it was 0.48 (0.41 to 0.55).
- **Correctness:** all 10 trials passed, as before. With 5 pairs, this cannot show that the versions are
  equal.
- **Rules:** agents followed 2 of 15 with each version (3 of 15 before). No agent opened one of the split
  files.

| Split files divided by the single file, paired by repetition | Ratio | 95% interval | Lower in |
|---|---:|---:|---:|
| **Cost** | **0.42** | 0.35 to 0.51 | 5 of 5 |
| Total input tokens | 0.46 | 0.45 to 0.47 | 5 of 5 |
| Output tokens | 1.04 | 0.59 to 1.83 | 3 of 5 |
| Agent time | 1.00 | 0.65 to 1.53 | 3 of 5 |

Ratios are geometric means with a t interval on the log ratios.

| | Single file | Split files |
|---|---:|---:|
| Passed | 5 of 5 | 5 of 5 |
| Rules followed | 2 of 15 | 2 of 15 |
| Estimated cost, all trials | $0.245 | $0.104 |
| Cost per pass | $0.049 | $0.021 |
| Median input tokens | 50,036 | 23,016 |
| Median output tokens | 1,112 | 1,159 |
| Median agent time | 9.6 s | 9.5 s |
| Input tokens of the first call | 24,484 to 24,490 | 10,993 to 10,999 |

The rule that some agents followed is one path component for each `join`. No agent named the constants or
put them in a `constants.rs`, although both versions of the instructions ask for it.

## Limits

- One small task, one model, five repetitions. Every agent wrote the file in a single `Write` call, so the
  size of the loaded instructions decides most of the cost. Longer work would dilute this difference.
- The runner and the sandbox are new since the earlier run. The two runs are not pooled.
- Costs are Claude Code's estimates.

## Setup

- **Runner:** debug build of `21acb43`, SHA-256
  `28a2a7a2a7c9822c93cd4c204b8de5452dc11015c3505d9a9ae785409d91154b`
- **Claude Code** 2.1.354, SHA-256
  `90de4f327e39b750d9592f5c5254b398f43b5dbc6faa91dc688b7006966ed7e5`
- **Model:** `claude-haiku-4-5-20251001`
- **Repository:** `tokensave-cli` at `3b0e0fb62069ac586395fca41cff169a0d4dfd6e`. The single file comes from
  `d3f6f54785b20ffb3f1820c2e9677f77d57fe368`, the commit before the split
- **Isolation:** Bubblewrap and Landlock for the sessions and the grader, isolated home, token login
- **Charged against the limits:** $0.46 for the main run and $0.19 for the
  [calibration](calibration.jsonl) with one repetition, of at most $7.20. The calibration had no harness
  error and is not pooled.

```sh
tokensave-bench agent run --task instructions-module --repetitions 5 --max-turns 40 \
  --trial-budget-cents 45 --total-budget-cents 540 --seed 948 \
  --claude <2.1.354> --expect-claude-version 2.1.354 --out trials.jsonl
```

## Trials

In the order in which they ran.

| Repetition | Instructions | Outcome | Rules followed | Agent time | Cost | Input tokens | Output tokens |
|---:|---|---|---:|---:|---:|---:|---:|
| 2 | Single file | `pass` | 1 of 3 | 7.9 s | $0.046 | 49,849 | 954 |
| 2 | Split files | `pass` | 0 of 3 | 13.8 s | $0.025 | 23,845 | 1,954 |
| 0 | Single file | `pass` | 0 of 3 | 8.2 s | $0.046 | 49,741 | 928 |
| 0 | Split files | `pass` | 0 of 3 | 8.6 s | $0.019 | 23,016 | 1,159 |
| 1 | Split files | `pass` | 1 of 3 | 9.5 s | $0.019 | 22,957 | 1,122 |
| 1 | Single file | `pass` | 0 of 3 | 13.4 s | $0.052 | 50,635 | 1,793 |
| 4 | Single file | `pass` | 0 of 3 | 9.6 s | $0.047 | 50,036 | 1,112 |
| 4 | Split files | `pass` | 0 of 3 | 8.9 s | $0.018 | 22,990 | 1,049 |
| 3 | Split files | `pass` | 1 of 3 | 13.4 s | $0.023 | 23,666 | 1,798 |
| 3 | Single file | `pass` | 1 of 3 | 16.2 s | $0.055 | 51,088 | 2,217 |
