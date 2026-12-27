# Checking the effect of a change

How to show what a change in Core, MCP or the CLI does to speed and correctness.
[`benchmarks/change-examples/`](../benchmarks/change-examples/README.md) has three worked examples.

## Steps

1. **Write down the expected effect first,** in the issue or pull request: what improves, by how
   much, and what must stay the same.
2. **Choose the check** from the table below. If none fits, add a case to an existing suite or
   explain why there is nothing to measure.
3. **Try a new case on both versions first.** It must fail or differ on the old one.
4. **Build the commit before and the commit after** with the same benchmark code and settings.
5. **Run both in turns,** for example before, after, after, before. Do not build or test anything
   else meanwhile. Two runs at different times of the day are not a comparison.
6. **Compare correctness together with speed.** A failed or wrong answer is never a time.
7. **Report everything,** also an expected effect that did not appear. If the ranges of both
   versions overlap, say "no difference shown".

## Which check fits

| The change affects | Command | What it shows | How it gets the version |
| --- | --- | --- | --- |
| Symbols, calls and other links | `corpus` | Known symbols and links on pinned repositories, and the answers of the MCP tools | `--external-bin` |
| Index or sync time, memory, index size | `index`, `resolution` | Full build, sync without changes, sync after edits | Built in: run the command with each build |
| Search and context answers | `retrieval` | Tokens with and without TokenSave, and questions without a result | Built in, or `--external-bin` |
| MCP tools: time or size of an answer | `corpus`, `mcp-calls` | A complete call, the first call, several projects | `--external-bin` |
| MCP tools: time of the handler alone | `mcp` | The time without the transport | Built in |
| MCP servers under load | `mcp-load` | Parallel clients, syncs meanwhile, a client that reads slowly | `--external-bin` |
| Tool descriptions | `mcp-footprint` | Bytes that a client has to load | `--external-bin` |
| Start of the server | `mcp-startup` (Linux) | Time and memory | `--before`, `--after` and `--build-metadata` |
| Hooks | `plugin-hooks` | Answers, time and added text | `--external-bin`, only the real CLI |
| Several projects in one folder | `workspace` | Separation, links between projects, sync | `--external-bin`, only the real CLI |
| Rules, tool descriptions, anything that changes what an agent does | `agent run` | Correct answers, cost and time of real sessions. **Every trial costs money** | `--tokensave` |
| The statement or the indexes that remove stale edges | [`edge-invalidation`](../benchmarks/edge-invalidation/README.md) | Query plans, time and remaining edges | Copied SQL: see its README |
| Database queries | `cargo bench --bench db_workloads` | Time and number of statements | Built in: run it in each prepared folder |

"Built in" means the Core and MCP that `tokensave-bench` was built with. These commands cannot test
a CLI binary.

`tokensave-bench <command> --help` lists the options.

## Build both versions

For Core and MCP, `cargo source-bench` puts exact commits under the benchmark code of this
repository. Change only the commit that you want to check:

```bash
MCP=<full MCP commit>
for side in before:<full parent commit> after:<your full commit>; do
  cargo source-bench --output "target/change-${side%%:*}" --patched \
    --core-ref "${side#*:}" --mcp-ref "$MCP" -- info
done
```

This builds `target/change-before/tokensave-bench` and `target/change-after/tokensave-bench`. `info`
prints both commits of each build. Without the two `--…-ref` options, you get the latest `main`.

- **Local commits:** add `--core-source ../tokensave-core` or `--mcp-source ../tokensave-mcp`, and
  name the commit. Without a ref, you get the local `main`, which can be older than the published one.
  `refs/remotes/origin/main` is the `main` of your last fetch.
- `tokensave-bench` also works as the binary under test. It has the `init`, `sync` and `serve`
  commands of TokenSave, so most checks need no build of the CLI. The table names the exceptions.

For the CLI, build both commits in `tokensave-cli` with `cargo build --release --locked`, and pass
each binary with `--external-bin`.

## Run both versions

This is the Core example. `tokensave-bench` runs the check, and `--external-bin` is the version
under test:

```bash
for run in 1:before 1:after 2:after 2:before 3:before 3:after; do
  target/change-before/tokensave-bench corpus --language rust \
    --corpus benchmarks/change-examples/core-helix.json \
    --external-bin "target/change-${run#*:}/tokensave-bench" \
    --lockfile "target/change-${run#*:}/Cargo.lock" \
    --features full --db-backend patched --extraction-mode in-process \
    --rustc-version "$(rustc --version | cut -d' ' -f2)" \
    --repetitions 20 --output "target/${run#*:}-${run%%:*}.json"
done
```

To check only one version, `cargo source-bench -- corpus …` tests its new build and fills in the
options from `--external-bin` to `--rustc-version`.

`binary` in the report names the commits under test, and `runner_build` those of the program that ran
the check. The report has the answers in `edge_checks`, `symbol_checks` and `mcp_correct`, and the times in
`index` and `mcp_median_ms`. A query with a wrong answer has no time. The command itself fails only
on errors. Compare these fields of the reports. `corpus --baseline` does not accept a report: it
needs a list of known wrong answers, such as `benchmarks/rust/baseline-8.0.0-rc.9.json`.

## Agent sessions

Use `agent run` only if the change can alter what an agent does, and first look for a cheaper check
that shows the direct effect. Before the first trial, post the plan, the highest cost and the one
result that decides. `agent plan` prints the plan without calling a model. Do not add trials because
of a result. [Rust agent pilot](../README.md#rust-agent-pilot) describes the options.
