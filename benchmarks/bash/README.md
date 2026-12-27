# Bash corpus benchmark

The corpus pins the two Bash repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [kubernetes/kubernetes](https://github.com/kubernetes/kubernetes/tree/b63bb470f728d1215ebf2aa9c11c91ca3cdcd210):
  `hack/`, `cluster/` and `test/cmd/`.
- [Homebrew/brew](https://github.com/Homebrew/brew/tree/386b59f4a673057c7c34b4b6fa139b48d4720ef0):
  `bin/` and `Library/Homebrew/`. Most of it is Ruby, which is indexed but not checked.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `bash` language
profile: coverage counts tracked `*.sh` and `*.bash` files. Scripts without an extension, such as
`bin/brew`, are not counted. The expected answers were read from the pinned sources. No script was
run.

## What it checks

- **Functions in sourced files.** A call must reach the function in the other file.
- **Functions that hide commands.** Homebrew defines functions named `git`, `brew` and `realpath`.
  A call must reach the one that is defined where the script runs.
- **The same name in other scripts.** `cleanup`, `setup` and `main` exist in many scripts that do
  not source each other.
- **Names in strings, heredocs and arguments** are not calls. Command substitutions inside strings
  are.
- **Ways to define a function:** with the `function` keyword, with a subshell as body, with the
  brace on the next line, and inside another function.

**Not covered:** variables, aliases, traps, and links to programs in other languages.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language bash \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/bash/baseline-8.0.0-rc.8.json \
  --output target/bash.json
```

Pass `--sources` with clones named `kubernetes` and `brew` to run offline. CI checks Kubernetes on
every pull request and leaves out Homebrew to keep the job short.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-24/8.0.0-rc.8.json`](results/2026-12-24/8.0.0-rc.8.json) is the run with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `kubernetes` | `brew` |
| --- | --- | --- |
| Bash files indexed | 206 of 206 | 45 of 45 |
| Correct graph links | 10 of 10 | 11 of 11 |
| Correct symbols | 4 of 5 | 4 of 4 |
| Correct MCP answers | 3 of 3 | 3 of 3 |
| Index time, 3 builds | 1.1 s | 6.5 to 7.3 s |
| Peak memory | 47 MiB | 279 to 280 MiB |
| Index size | 13 MiB | 94 MiB |

The cases were chosen to test difficult code, so these shares do not describe Bash code in general.

**What goes wrong**

- **A function inside a function is not indexed.** `cleanup` in `cluster/gce/upgrade.sh` is defined
  inside `update-coredns-config` and has no symbol. In a small example, a function inside an `if`
  block was missing too, and so were the calls from both.

All links are correct, including the functions that hide `git` and `brew`, the scripts with
functions of the same name, and the names in strings and heredocs. Of the 8 checks that a link must
not exist, 5 are about real calls, and the right function is linked in each. The other 3 are about
words that are not calls.

**Timings.** The 1-minute load average was 2.0 before and 1.5 after the run, with 8 logical CPUs. In
Kubernetes, MCP was faster than `git grep` in all 3 queries, with medians of 5 to 7 ms against 8 to
10 ms. In Homebrew, `git grep` was faster in the two graph queries. In the search, the medians were
17 ms for MCP and 4 ms for `git grep`, and MCP was slower in all 5 pairs. The ranges overlap, and
one MCP call took 125 ms. The `git grep` answer was smaller for all 6. `git grep` was given the
exact file and pattern to search.
