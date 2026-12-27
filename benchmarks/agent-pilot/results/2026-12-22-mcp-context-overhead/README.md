# MCP and context overhead in four agent runs, 2026-12-22

> **Confirmed since** (added on 2026-12-27): later model calls do carry the added text again, read from the
> cache. See the [run without code search](../2026-12-27-connected-unused-rc9#is-the-overhead-paid-once-or-in-every-call).

An analysis of the P0 overhead item in #52, using four existing 20-pair runs. No new
trials were run. Every number comes from the runs' `report.json` files, which the Rust
report command computed from the trial records. The measures are defined in the
[runner README](../../../../README.md): `context` comes from the provider's usage for
each model call, `response_sizes` from the bytes of tool results in Claude Code's event
stream, and `tokensave_footprint` from the server's own tool list.

| Run | Task | Model | Cost ratio, guided divided by baseline |
|---|---|---|---:|
| [Callers, Haiku](../2026-12-21-helix-home-path-callers-isolated-20) (#59) | Caller search | Haiku 4.5 | 0.58 (0.50 to 0.67) |
| [Callers, Sonnet](../2026-12-22-helix-home-path-callers-sonnet-20) (#68) | Caller search | Sonnet 5.6 | 0.67 (0.59 to 0.76) |
| [Feature, Haiku](../2026-12-22-helix-short-hex-20) (#65) | Feature | Haiku 4.5 | 1.01 (0.88 to 1.17) |
| [Feature, Sonnet](../2026-12-22-helix-short-hex-sonnet-20) | Feature | Sonnet 5.6 | 1.10 (1.03 to 1.19) |

**TokenSave and its rules add a fixed 2,880 (Haiku) or 3,910 (Sonnet) tokens to the
first model call. If that prefix is carried into later calls, guided saves money only
when its answers replace enough native reading and model calls. In the caller search
they did. In the feature task they did not, because the agent still read and edited the
same files.**

## Fixed cost per model call

The first model call holds the prompt, the instructions and the loaded tool schemas,
before any tool result. Its paired difference is the fixed cost of the guided arm.

| Run | First call, baseline | First call, guided | Paired difference | Range of the difference |
|---|---:|---:|---:|---:|
| Callers, Haiku | 6,703 | 9,583 | +2,880 | 2,878 to 2,882 |
| Callers, Sonnet | 5,439 | 9,349 | +3,910 | 3,908 to 3,912 |
| Feature, Haiku | 7,523 | 10,403 | +2,880 | 2,878 to 2,881 |
| Feature, Sonnet | 6,171 | 10,082 | +3,910 | 3,909 to 3,912 |

Values are mean input tokens, cached and uncached.

- The difference is almost constant within a model, so it is a property of the setup,
  not of the task.
- With Haiku it is about 1,030 tokens smaller than with Sonnet. Haiku's guided trials
  called `ToolSearch`, 20 times in the Haiku caller search, and Sonnet's never did. The
  records do not show which tool schemas each model had loaded in its first call, so
  this analysis cannot explain the difference.
- The first call is the only one where this difference is measured. Later calls
  record only aggregate input and cache usage. They cannot show whether the same prefix
  stayed intact, how many of its tokens were carried forward, or how those tokens were
  billed. The likely case is that later calls carry the prefix again, mostly at the
  cache-read price, but the records do not confirm it.

What the server offers, from `tokensave_footprint` (the same in all four runs):

| Part | Tools | Bytes the model sees (name, description, input schema) |
|---|---:|---:|
| Server instructions | n/a | 2,033 |
| Tools offered to the agent | 9 | 14,773 |
| Of those, marked always loaded | 3 | 4,646 |
| Of those, left for tool search | 6 | 10,127 |

The largest definitions are `tokensave_read` (2,979 bytes), `tokensave_callees` (2,387)
and `tokensave_context` (2,086). These are sizes of what the server offers, not of what
reached the model.

## Model calls and context per call

| Run | Model calls, baseline | Model calls, guided | Mean context per call, baseline | Mean context per call, guided |
|---|---:|---:|---:|---:|
| Callers, Haiku | 13.05 | 7.05 | 18,398 | 14,748 |
| Callers, Sonnet | 4.05 | 3.05 | 9,616 | 11,851 |
| Feature, Haiku | 15.5 | 17.5 | 28,929 | 29,197 |
| Feature, Sonnet | 4.45 | 5.2 | 13,181 | 17,648 |

Values are means per trial. A model call is one assistant message with its own usage.

- **Caller search:** guided needed fewer model calls with both models: 6 fewer with
  Haiku and 1 fewer with Sonnet. Fewer calls each paying the full context is where the
  saving comes from. With Haiku, smaller tool results also kept each call smaller.
- **Feature task:** guided needed more model calls with both models, 2 more with Haiku
  and 0.75 more with Sonnet. With Sonnet, guided had 56% more total input tokens and
  cost 10% more. How much of that comes from the first-call prefix carried into later
  calls cannot be separated in the records.

## Tool results

| Run | Arm | Retrieval tool results | Other tool results | Total bytes per trial | TokenSave bytes | Native retrieval bytes | Other tool bytes | Largest result |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Callers, Haiku | Baseline | 280 native | 0 | 43,536 | n/a | 43,536 | 0 | 17,471 |
| Callers, Haiku | Guided | 120 TokenSave, 9 native | 20 | 23,208 | 22,152 | 975 | 81 | 17,471 |
| Callers, Sonnet | Baseline | 128 native | 0 | 20,990 | n/a | 20,990 | 0 | 17,471 |
| Callers, Sonnet | Guided | 60 TokenSave, 1 native | 0 | 11,992 | 11,116 | 876 | 0 | 17,510 |
| Feature, Haiku | Baseline | 226 native | 68 | 60,532 | n/a | 59,933 | 599 | 29,325 |
| Feature, Haiku | Guided | 29 TokenSave, 232 native | 79 | 51,270 | 2,359 | 48,312 | 600 | 29,325 |
| Feature, Sonnet | Baseline | 137 native | 98 | 22,882 | n/a | 21,320 | 1,562 | 14,969 |
| Feature, Sonnet | Guided | 63 TokenSave, 121 native | 90 | 22,385 | 6,394 | 14,843 | 1,149 | 12,671 |

Result counts are totals over 20 trials. Retrieval tool results are Read, Glob, Grep and
TokenSave. Other tool results are every other tool, such as Edit in the feature task and
ToolSearch. The total bytes include them. Bytes are means per trial of the response content
(text plus non-text blocks) that Claude Code's event stream shows. For example, the 81
other bytes in the guided Haiku caller row are `other_bytes` of ToolSearch results. The largest result in each run was a native call: a
`Read` in three runs and a guided `Grep` in the Sonnet caller search. The largest TokenSave
result was 15,032 bytes, with Haiku in the caller search.

- In the caller search, TokenSave halved the bytes of tool results with both models,
  and native reading almost stopped.
- In the feature task, native reading stayed. With Sonnet, TokenSave's 6,394 bytes per
  trial were added to native results that fell by only 6,477, so the total barely moved.

Mean bytes per TokenSave call, where the tool was used in at least 10 trials:

| Tool | Callers, Haiku | Callers, Sonnet | Feature, Haiku | Feature, Sonnet |
|---|---:|---:|---:|---:|
| `tokensave_callers` | 13,127 | 5,887 | n/a | n/a |
| `tokensave_context` | 3,771 | 3,632 | n/a | 3,441 |
| `tokensave_search` | 2,073 | 1,597 | 1,091 | 1,652 |
| `tokensave_read` | 2,614 | n/a | n/a | n/a |

`tokensave_callers` returned more than twice as many bytes per call with Haiku as with
Sonnet. Its input arguments are not recorded, so the records do not say why.

## Errors and retries

| Run | Failed tool calls, baseline | Failed tool calls, guided | Retries after an error, baseline | Retries after an error, guided |
|---|---:|---:|---:|---:|
| Callers, Haiku | 21 native | 1 native, 2 TokenSave | 20 | 3 |
| Callers, Sonnet | 0 | 0 | 0 | 0 |
| Feature, Haiku | 25 native, 4 other | 19 native, 2 other | 28 | 21 |
| Feature, Sonnet | 0 | 0 | 0 | 0 |

Totals over 20 trials. A retry counts how often the agent called the same tool again
after it failed.
Sonnet made no failed tool calls in either task. The records do not hold error texts.

## Fewer retrieval calls without a lower cost

The report flags pairs where guided made fewer retrieval calls than baseline but did
not cost less.

| Run | Pairs flagged | Pairs with fewer retrieval calls but more input tokens |
|---|---:|---:|
| Callers, Haiku | 0 | 2 |
| Callers, Sonnet | 1 | 7 |
| Feature, Haiku | 3 | 2 |
| Feature, Sonnet | 1 | 1 |

In the Sonnet caller search, 7 of 20 pairs had fewer retrieval calls but more input
tokens. A first-call prefix of about 3,900 tokens, if carried into later calls, could
outweigh one or two fewer `Grep` and `Read` results. Cost still fell in 6 of those 7 pairs, because guided wrote
fewer tokens to the cache and produced fewer output tokens. In both feature runs, no
pair with fewer retrieval calls but more input tokens was cheaper.

## What this suggests for TokenSave

These are hypotheses from four runs, not measured effects of a change:

- **Schema and instruction size matter most when the agent needs few calls.** With
  Sonnet, a trial took 3 to 5 model calls, so a first-call prefix of 3,900 tokens is a
  large share of the input if later calls carry it too. Smaller tool descriptions or fewer always-loaded tools would reduce it. #52
  names tokensave-dev/tokensave-mcp#58 as a related MCP optimization issue.
- **The rules push TokenSave use even when it adds little.** In the Sonnet feature task,
  every guided trial called TokenSave, yet native reading barely fell. Rules that leave
  tasks like editing a known file to native tools might avoid the added cost.
- **`tokensave_callers` results vary widely in size**, 5,887 to 13,127 bytes on average,
  on the same question. Capping or paging its output could help with the smaller models.

## Missing measurements

- **Billed cost:** all costs are Claude Code's estimates. Runs with
  `CLAUDE_CODE_OAUTH_TOKEN` do not show billed costs.
- **Delivered schemas:** the records do not show which tool definitions reached the
  model in each call, only the first call's total input tokens.
- **Token counts of tool results:** results are measured in bytes. The runner does not
  tokenize them, and these bytes should not be added to the provider's input tokens.
- **Error texts and tool arguments** are not recorded, by design.

## Reproduce

```sh
tokensave-bench agent report --input <run>/trials.jsonl > <run>/report.json
```

The tables use `guided_comparisons.against_baseline` in each report:
`paired_summary` for paired differences, and the `trajectory` of each arm for means and
totals.
