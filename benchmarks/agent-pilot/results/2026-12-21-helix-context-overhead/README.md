# Fixed context overhead in Helix, one repetition, 2026-12-21

One live repetition of `helix-home-path-callers` with all three arms (Refs #52). It
measures what TokenSave adds to the context before any tool is used.

**TokenSave with its rules added 2,880 tokens to the first model call:** 2,464 for the
server's instructions and tool schemas, and 416 for the rules.

| First model call | Context tokens | Added |
|---|---:|---:|
| Baseline, native tools | 6,788 | |
| TokenSave | 9,252 | 2,464 |
| TokenSave with rules | 9,668 | 416 |

These are the provider's token counts for the first call, before any tool result. The
prompt and the built-in tools are the same in every arm. Later calls pay the same
amount again, mostly at the lower cache-read price.

## Size of what the server offers

| Part | Tools | Bytes |
|---|---:|---:|
| Server instructions | | 2,033 |
| Schemas always loaded (`search`, `context`, `callers`) | 3 | 4,646 |
| Schemas left for tool search | 6 | 10,127 |
| Rules text | | 1,514 |

Schema bytes cover the name, description and input schema. The always-loaded parts and
the rules come to 8,193 bytes for 2,880 tokens, or about 2.8 bytes per token. That
token count also includes anything Claude Code adds around them, such as the names of
the deferred tools. The common estimate of four bytes per token would understate this
overhead by about 30%.

## Compared with TokenSave 7.19.1

[tokensave-cli#1367](https://github.com/tokensave-dev/tokensave-cli/issues/1367) reported
about 4,900 added tokens per call for the TokenSave arm and 7,300 with the rules. It used
another model, other tasks, and smallest context per call instead of the first call, so
the figures are not directly comparable. Two of its proposals are in place in this
build: `callers` is always loaded in place of `callees`, `impact` and `status`, and the
rules file is 1.5 KB instead of 7.1 KB.

## The trials

| | Baseline | TokenSave | TokenSave with rules |
|---|---:|---:|---:|
| Outcome | `pass` | `pass` | `pass` |
| Model calls | 15 | 16 | 6 |
| Context on the last call | 30,293 | 31,679 | 23,743 |
| Tool result bytes | 47,900 | 42,800 | 35,515 |
| Estimated cost | $0.110 | $0.121 | $0.049 |
| Wall time | 59.6 s | 49.3 s | 18.3 s |

**One repetition does not support a comparison of cost, time or success.** Those rows
only describe these three trials. The TokenSave arm made 14 `tokensave_read` calls and
cost more than the baseline here. Whether that is typical without the rules needs a
planned run.

## Limits

- First-call context is expected to vary little between repetitions, but this run does
  not measure that variation.
- One model, one Claude Code version and one task. Another client may load schemas
  differently.
- Costs are Claude Code's estimates, not billed costs.

## Environment

- Claude Code 2.1.354, enforced with `--expect-claude-version`, and
  `claude-haiku-4-5-20251001`
- TokenSave: the same build as the
  [fixed Helix run](../2026-12-21-helix-home-path-callers-fixed-20), 8.0.0-rc.6 with core
  0.1.9 and a backport of tokensave-core#113. Its rules text has the same hash.
- Runner: this branch plus [`runner.patch`](runner.patch), dev profile, `lite` features
- **Isolation exception:** the run used a claude.ai login, so Claude Code ran with the
  operator's real `HOME` and without `--bare`. This departs from isolation rule 1 in
  `AGENTS.md`, as in the earlier runs, and may add context to every arm equally.
- The runner counted $0.30 of the $0.88 cap, rounding each call up to a cent.

```sh
tokensave-bench agent run --task helix-home-path-callers \
  --arms baseline,tokensave,tokensave_guided --repetitions 1 --total-budget-cents 88 \
  --expect-claude-version 2.1.354 --tokensave <fixed binary> --out trials.jsonl
```

The records hold no prompts, answers or tool arguments.
