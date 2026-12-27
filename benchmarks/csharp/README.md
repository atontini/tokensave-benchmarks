# C# corpus benchmark

The corpus pins the two C# repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [dotnet/aspnetcore](https://github.com/dotnet/aspnetcore/tree/a97abb2b2366e70de1f3d824b0cf15580ee2fe81):
  `src/Http/` and `src/Mvc/Mvc.Core/`.
- [dotnet/roslyn](https://github.com/dotnet/roslyn/tree/244bb3e494d376a6e79b555a87354ef3a4ed1138):
  `src/Compilers/Core/Portable/` and `src/Compilers/CSharp/Portable/`.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `csharp` language
profile: coverage counts tracked `*.cs` files. The expected answers were read from the pinned
sources, not checked with the C# compiler.

## What it checks

- **Partial types.** Each part must be indexed, and a call must reach a method in another file of
  the same type.
- **Overloads,** chosen by the number of arguments or by a named argument. A call to another
  overload must not look like recursion.
- **Extension methods,** where the type of the receiver decides which one is meant.
- **Local functions.** They must be indexed. A call inside a local function belongs to it, not to
  the method around it.
- **Base classes and interfaces** in another project of the solution.
- **Newer syntax.** A `record struct` and a method in an `extension` block.

**Not covered:** whether the parts of a partial type are linked to each other, and the topics of
[tokensave-cli#1310](https://github.com/tokensave-dev/tokensave-cli/issues/1310) outside symbols and
links, such as complexity and visibility.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language csharp \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/csharp/baseline-8.0.0-rc.8.json \
  --output target/csharp.json
```

Pass `--sources` with clones named `aspnetcore` and `roslyn` to run offline. CI checks ASP.NET
Core on every pull request and leaves out Roslyn to keep the job short.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-23/8.0.0-rc.8.json`](results/2026-12-23/8.0.0-rc.8.json) is the run with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `aspnetcore` | `roslyn` |
| --- | --- | --- |
| C# files indexed | 1,854 of 1,855 | 2,087 of 2,088 |
| Correct graph links | 6 of 10 | 6 of 12 |
| Correct symbols | 4 of 4 | 5 of 5 |
| Correct MCP answers | 3 of 3 | 1 of 2 |
| Index time, 3 builds | 9.3 to 10.2 s | 32.6 to 33.4 s |
| Peak memory | 245 MiB | 702 to 705 MiB |
| Index size | 151 MiB | 345 MiB |

The cases were chosen to test difficult code, so these shares do not describe C# code in general.

**What goes wrong** (details that are not in the results file were read from the index)

- **Extension methods called on an object are not linked.** `_request.EnableRewind(...)` and
  `Platform.IsValid()` have no link. A direct call, `BufferingHelper.EnableRewind(request)`, is
  linked. `tokensave_callers` also searches for calls without a link, so it still finds the caller
  in ASP.NET Core.
- **A large MCP answer can come back empty.** Roslyn has 15 indexed methods named `IsValid`. With
  the arguments of this case, the server left out all 15 matches because the answer was too large,
  and returned only `"omitted": 15`. The command-line tool, which has no such limit, does list the
  caller.
- **Overloads are mixed up.** `Map` and `BindExpression` call another overload, but the graph shows
  a call to themselves. The tracker lists this too. `BindValue` links to the wrong
  `BindExpression`.

Partial types, local functions, base classes and interfaces are correct, and so are the
`record struct` and the method in an `extension` block. Both missing files are larger than 1 MiB, the
default `max_file_size`.

**One correction.** A [first run](results/2026-12-23/8.0.0-rc.8-first-run.json) counted the nested
class `Log` and the method in the `extension` block as missing. Both were in the index, as
`inner_class` and `function`. The expected kinds were too narrow, so they were corrected and C# was
measured again. The other answers did not change.

**Timings.** The 1-minute load average was between 1.4 and 1.8 during the run, with 8 logical CPUs.
For the 3 queries in ASP.NET Core, MCP and `git grep` took about the same time, 6 to 7 ms. In
Roslyn, MCP was faster in the one query that it answered correctly. The `git grep` answer was
smaller for all 4. `git grep` was given the exact file and pattern to search.
