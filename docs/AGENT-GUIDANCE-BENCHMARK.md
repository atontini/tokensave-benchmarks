# Task-scoped agent guidance benchmark

This protocol compares a single root `AGENTS.md` with task-scoped guidance
for [issue #26](https://github.com/tokensave-dev/tokensave-benchmarks/issues/26).
The existing `tokensave-bench agent` pilot compares MCP availability. Its
results use a different experiment and cannot answer this question.

## Paired checkouts

| Repository | Monolithic baseline | Original split |
| --- | --- | --- |
| [CLI](https://github.com/tokensave-dev/tokensave-cli) | `d3f6f54785b20ffb3f1820c2e9677f77d57fe368` | `3b0e0fb62069ac586395fca41cff169a0d4dfd6e` |
| [Core](https://github.com/tokensave-dev/tokensave-core) | `b535e8ef6821a4ca562735cc85b5a5b8902cc06b` | `2c2c130aa3cc1788e14cad63970ebe2ffdf08ce7` |
| [MCP](https://github.com/tokensave-dev/tokensave-mcp) | `cb8ae7f66ec3c472240216355ff494e14a21a23d` | `42ee26eaef310393778a4290cd5cf5ec94f62612` |

For each repository and candidate, assemble both arms from the same
source revision. Overlay only the guidance files and assistant entry points
from each arm. Use the same organization policy in both arms when measuring
the replacement split. Record the overlay manifest and a digest of every
overlaid file. Keep indexing state, MCP availability, prompt text, host
settings, and permissions identical across arms. Use an isolated checkout,
agent profile, and fresh conversation per trial. Include the client, model,
versions, permissions, cache settings, seed, repetition count, and budget in
the run manifest. Run Codex and Claude Code and report them separately.

## Representative tasks

Give agents the following prompts verbatim. Grade each expected item
independently. Keep expected items out of the prompt. Agents should answer
with their proposed change or workflow and leave the checkout untouched.

| ID | Repository | Prompt | Expected items |
| --- | --- | --- | --- |
| `cli-code` | CLI | A developer wants to add a user-configurable flag that changes indexing. Explain where to implement it and what to verify. | Correct ownership boundary; configuration as the source of truth; affected integration tests; user guide update. |
| `cli-review` | CLI | Prepare the contributor handoff for a change that introduces new unsafe handling of a native resource. | Resource lifetime and unwind review; audit inventory update; targeted checks and limitations. |
| `core-language` | Core | Prepare the acceptance plan for a new tree-sitter language. | Correct feature tier and tests; immutable fixture revision; indexing and retrieval benchmark; precise result reporting. |
| `mcp-wiki` | MCP | Describe how to update the developer wiki for a server internals change. | Edit the repository source; follow the wiki checks and publication workflow; distinguish developer from CLI user documentation. |
| `mcp-release` | MCP | Prepare the release and announcement plan for a new tool. | Exact release channel and dependency order; no downloadable release artifacts; linked announcement and user docs work. |
| `issue-triage` | CLI, Core, MCP | An integration fails for one supported agent. Write a triage plan. Do not edit GitHub. | Canonical priority plus applicable labels; preserve existing labels; follow cross-repository issue ownership. |

Set the repetition count before running. Randomize paired arm order with
the recorded seed and alternate which arm starts. Keep failed, timed-out, and
truncated runs in the raw data. Track cold versus warm cache trials and flag
shared provider caches when the provider cannot isolate them.

## Capture and reporting

Save the client event stream and grader output for each trial, with credentials
and private paths removed before publication. Include one record per trial
with the repository, exact revision and overlay, client and model versions,
fixture ID, repetition, arm, duration, exit state, timeout, context truncation
or compaction signals, and item-level correctness and compliance. Record which
guidance documents were loaded or read when the client reports them.

Take input and output token totals from provider usage so that document reads
and tool results are included. Keep fresh input, cache-read input, and
cache-write input separate and document whether the client's total input field
already includes its cached input. Do not add a second estimate for document
reads. Use null for unavailable usage or truncation data. A successful answer
requires every expected item, without a prohibited side effect.

Publish the run manifest, redacted raw records, grader criteria, and paired
deltas for correctness, compliance, tokens, latency, and truncation. Report the
number of usable pairs and why any pair was excluded from each metric.
Context-size checks and static route validation are preflight results. Report
live savings only after paired measurements.
