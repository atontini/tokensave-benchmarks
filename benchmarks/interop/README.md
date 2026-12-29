# Interoperability with command-output optimizers

This benchmark checks that TokenSave and a command-output optimizer work side
by side. [RTK](https://github.com/rtk-ai/rtk) is the reference optimizer. It is
not a dependency: pass the program that you want to check.

```bash
cargo source-bench -- interop \
  --external-bin /path/to/tokensave \
  --optimizer-bin /path/to/rtk \
  --markdown interop.md --json interop.json
```

`--external-bin` needs the `tokensave` CLI, because the run uses `install` and
the hook commands. `--sources` takes the same local clones as
[search quality](../search-quality/), and `--only` limits the repositories.
Everything runs in isolated homes. The run fails if a command of either tool
fails, or if an install or removal breaks what the user or the other tool had.
It runs on Unix.

## What is checked

| Part | Question |
|---|---|
| Hooks | What do TokenSave's hook and the optimizer's hook answer for the same call, and what happens when both apply? Does TokenSave still know a command that the agent wraps itself, such as `rtk proxy grep`? |
| Install and removal | In either order, does each tool change only its own hooks and leave the user's settings and instructions? |
| Commands | For searches, reads, listings and failures on ripgrep: does the rewritten command print the same, and keep the exit status? |
| Looking up a name | For the name queries of search quality: how many of the defining lines are still named by `grep`, by the rewritten `grep`, by `tokensave_search`, and by search with a fallback? |
| Accounting | Does either tool's savings record count what the other did? |

The benchmark reports differences. Most of them are not failures: an optimizer
is meant to change output. Read the tables.

## Limits

No agent or model runs, so the benchmark says nothing about tokens, cost or
task success. The controlled study of those with agents is
[issue 120](https://github.com/tokensave-dev/tokensave-benchmarks/issues/120).
The combined result of two hooks follows the Claude Code documentation and was
not observed in a session. Only the definition line of an answer is looked for.
