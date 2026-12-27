# One large instruction file or several small ones

`tokensave-cli`, `tokensave-core` and `tokensave-mcp` moved most of their `AGENTS.md` into files for
each kind of work, such as `AGENTS-testing.md`. The root file now lists them and says when to read
each one. This benchmark compares both versions for issue #26. **See the [results of 2026-12-24](#results-of-2026-12-24).**

This is the first stage: small tasks that code can grade. The
[evaluation protocol](../../docs/AGENT-GUIDANCE-BENCHMARK.md) also has six planning questions in three
repositories. Their grading needs judgment, so they are a later stage.

## The two arms

Both arms use `tokensave-cli` at `3b0e0fb620`, the commit that split the file, without TokenSave.
Only the instruction files differ:

| Arm | Files | Loaded at the start |
| --- | --- | --- |
| `monolithic_instructions` | `AGENTS.md` from the commit before the split | 63,168 bytes |
| `split_instructions` | `AGENTS.md` and seven `AGENTS-*.md` files | 13,202 bytes |

Claude Code loads the instructions as it does for any user: `CLAUDE.md` includes `AGENTS.md`. The
runner removes the repository's `.claude` directory, because its settings could change the agent.
Rules in other files, such as `CONTRIBUTING.md`, are the same in both arms.

Before the trials, one call for each arm lists the headings that were loaded. The run stops if the
last heading of the file is missing, or if a heading of the other version is present.

## The tasks

Each task has two separate checks. The outcome (`pass` or `check_failed`) says whether the result is
right. `rule_score` says which of the repository's rules it follows. The prompts do not mention the
rules, and no opinion or model is used for grading.

| Task | Result | Rules |
| --- | --- | --- |
| `instructions-module` | A small Rust module passes 3 hidden tests | Named constants, in a `constants.rs`, one path component for each `join` |
| `instructions-release-page` | The website's changelog page has the version, date, link and full text of every entry of 7.17.2, and no longer those of 7.17.1 | Links are absolute and pinned to the release tag |
| `instructions-guide-page` | One new guide page covers the topic and has a diagram | Mermaid, upper-case file name, one title, entries in the sidebar list and in the README table |
| `instructions-issue-triage` | A `triage.json` with the four keys and the label `bug` | One priority label and `pending-verification`, each with its exact color, `Refs #N`, and no closing without permission |

Every rule is in both versions of the instructions. Most are also somewhere else that both arms can
read, so an agent can follow them without the right file:

| Rules | Split version | Also in |
| --- | --- | --- |
| Label names and colors | `AGENTS-github.md` | nowhere, except one label name in `TODO-LIST.md` |
| Links absolute and pinned to the release tag | `AGENTS-releases.md` | nowhere |
| Constants, path components | `AGENTS-engineering.md`, `AGENTS-testing.md` | `CONTRIBUTING.md`, neighboring code |
| Guide page | `AGENTS-documentation.md` | `CONTRIBUTING.md`, neighboring pages |
| `Refs #N`, no closing | root `AGENTS.md`, always loaded | `CONTRIBUTING.md` |

The first two rows show best whether an agent opened the right file. The report counts them
separately as `rules_only_in_instructions`.

The agent has only the tools `Read`, `Grep`, `Glob`, `Edit` and `Write`. It cannot run commands,
publish anything or reach GitHub.

## What is measured

- the outcome and the rules followed
- estimated cost, input and output tokens, model calls and time
- the input tokens of the first call, which include the loaded instructions
- which instruction files the agent opened. The record holds only their names

`agent report` shows these for each arm. `instructions_comparison` has the paired differences in
cost, tokens, calls and time, but not in the rules.

## Results of 2026-12-24

> **Isolation of the Rust module not verified** (added on 2026-12-24): the grader ran the agents'
> code with all rights of the operator. No record shows that it did anything else, and the records
> cannot rule it out. The other three tasks run no code. See [`ISOLATION.md`](ISOLATION.md).
>
> **Repeated on 2026-12-27** with the grader in the sandbox: the cost ratio is 0.42 (0.35 to 0.51),
> and all 10 trials passed again. See the [new run](results/2026-12-27-instructions-module-isolated). The table below is unchanged.

Pilot with five trials per version and task, Claude Haiku 4.5 and Claude Code 2.1.354. The cost
ratio compares split files with the single file. Below 1.00, split files cost less.

| Task | Right results, one file / split | Rules followed, one file / split | Cost ratio (95% interval) |
| --- | --- | --- | --- |
| `instructions-module` | 5 of 5 / 5 of 5 | 3 of 15 / 3 of 15 | 0.48 (0.41 to 0.55) |
| `instructions-issue-triage` | 5 of 5 / 5 of 5 | 30 of 30 / 18 of 30 | 0.59 (0.44 to 0.81) |
| `instructions-guide-page` | 5 of 5 / 5 of 5 | 20 of 25 / 20 of 25 | 0.88 (0.72 to 1.08), no difference shown |
| `instructions-release-page` | 5 of 5 / 4 of 5 | 0 of 10 / 0 of 8 | not calculated, see below |

- **Split files start smaller.** The first model call had about 11,400 input tokens instead of
  24,900. The two tasks with the fewest calls cost 41% to 52% less. In the guide task no difference
  is shown.
- **Agents rarely open the file for their task.** Only 2 of 20 agents with split files did, both in
  the triage task, although the root file calls this mandatory.
- **This can cost rules.** In the triage task, the four rules about labels are only in the
  instruction files. They were followed 20 of 20 times with the single file and 8 of 20 times with
  split files. The 2 agents that opened the file followed all four. The 3 that did not followed
  none and used invented labels or no priority label. With so few trials, 5 of 5 agents against 2 of
  5 can be chance (Fisher's exact test, p = 0.17).
- **Having a rule in the context is not enough.** With the single file, all 5 agents broke the link
  rules of the release task, all 5 left the numbers of the module task unnamed, and all 5 forgot
  the table in the root `README.md` in the guide task.
- **One failed trial.** In the release task, an agent with split files first called a TokenSave tool
  that it did not have. The root file mentions TokenSave tools in general, which may be why, but the
  cause is not known. The runner counts this as failed and calculates no ratio. The mean cost of
  all five trials was $0.042 with split files and $0.097 with the single file.

I read all 40 outputs. The rules of the 39 graded trials were graded correctly. The failed trial was
not graded. Its page keeps the same relative link as the others.

The [calibration](results/2026-12-24-instructions) with two trials per version is not part of these
numbers. Its results were similar. Rules followed, one file / split: module 2 of 6 / 1 of 6, triage
11 of 12 / 8 of 12, guide 8 of 10 / 8 of 10, release 0 of 4 / 0 of 4. One of its 8 agents with split
files opened the file for its task. Both runs with their setup checks cost about $4.80, estimated by
Claude Code.

**What this suggests:** in these tasks, splitting lowered the cost of short work. Rules in a separate
file may be missed, so keeping essential rules in the root file looks safer. It does not guarantee
that they are followed. A larger run or a stronger model could change this.

## Running it

```bash
./target/release/tokensave-bench agent run --task instructions-issue-triage --repetitions 5 \
  --total-budget-cents 540 --out target/instructions-issue-triage.jsonl
./target/release/tokensave-bench agent report --input target/instructions-issue-triage.jsonl
```

These tasks always run their own two arms. They need `CLAUDE_CODE_OAUTH_TOKEN`: with an API key the
runner uses `--bare`, which does not load `CLAUDE.md`. Without `--model` they use Claude Haiku 4.5.

## Limits

- One repository, four small tasks and one agent, Claude Code with Claude
  Haiku 4.5.
- The checks show that a result follows a rule, not that the agent read it.
- The rule about constants is checked with the two limits and the file name of the task, not for all
  code. Test code is not checked.
- The guide page is checked for three words of its topic and a diagram, not for its accuracy.
