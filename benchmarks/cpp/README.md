# C++ corpus benchmark

The corpus pins the two C++ repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [opencv/opencv](https://github.com/opencv/opencv/tree/6d24c76749657d234964e39dd9a0bee852177e31):
  `modules/core/`.
- [llvm/llvm-project](https://github.com/llvm/llvm-project/tree/f08b8b0ace1f902eb6e5dc6f967ea221910ea027):
  `llvm/lib/Support/`, `llvm/include/llvm/Support/` and `llvm/include/llvm/ADT/`.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `cpp` language profile:
coverage counts tracked `*.cpp`, `*.cc`, `*.cxx`, `*.hpp`, `*.hh`, `*.hxx` and `*.h` files.

**How the expected answers were made.** They were read from the pinned sources. For 7 OpenCV calls,
Clang 21.1.8 confirmed the target. It used empty files in place of the generated headers. There is
no compilation database, because the selected parts cannot be configured alone.

## What it checks

- **Overloads.** In OpenCV, 12 functions named `makeExpr` belong to nine classes. Class name,
  argument types and argument count decide which one is meant. A call to another overload must not
  look like recursion.
- **Qualified calls.** `MatOp::multiply(...)` in a derived class must reach the base class, and
  `cv::transpose(...)` the function in the namespace.
- **Headers and sources.** A call must reach the definition in the `.cpp` file, not only the
  declaration in the header.
- **Templates.** Calls to function templates in a header.
- **Classes.** A base class, and a class that is only an indirect parent.
- **Static functions** with the same name in two files.
- **Conditional variants,** recorded separately with ids that start with `variant-`.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language cpp \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/cpp/baseline-8.0.0-rc.8.json \
  --output target/cpp.json
```

Pass `--sources` with clones named `opencv` and `llvm` to run offline. CI checks OpenCV
on every pull request and leaves out LLVM, a large download.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-23/8.0.0-rc.8.json`](results/2026-12-23/8.0.0-rc.8.json) is the first run, with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `opencv` | `llvm` |
| --- | --- | --- |
| C++ files indexed | 477 of 477 | 543 of 544 |
| Correct graph links | 6 of 18 | 5 of 8 |
| Correct symbols | 3 of 3 | 5 of 5 |
| Correct MCP answers | 2 of 2 | 1 of 2 |
| Index time, 3 builds | 4.7 to 5.1 s | 3.6 to 4.1 s |
| Peak memory | 184 to 185 MiB | 104 to 105 MiB |
| Index size | 74 MiB | 38 MiB |

The cases were chosen to test difficult code, so these shares do not describe C++ code in general.

**What goes wrong** (details that are not in the results file were read from the index)

- **Definitions outside a class lose the class name.** All 12 `makeExpr` functions are indexed as
  `cv::makeExpr`. A call such as `MatOp_T::makeExpr(...)` then has no link, or a link to the
  wrong one.
- **Overloads are mixed up.** `merge` and `sortMatrixColumnsByIndices` call another overload, but
  the graph shows a call to themselves.
- **Calls stop at the declaration.** `cv::invert`, `cv::transpose` and `MatOp::multiply` link to the
  header, not to the definition.
- **Function templates are not linked.** `edit_distance` has no link to `ComputeEditDistance`.
- **A function can lose its name.** `unsigned llvm::StringRef::edit_distance_insensitive(...)` is
  indexed as `<anonymous>`, so `tokensave_callers` does not list it.

Base classes, static functions, a method called on a local variable and all variants are correct.
The missing file is larger than 1 MiB, the default `max_file_size`.

**Timings.** The 1-minute load average was between 1.0 and 1.4 during the run, with 8 logical CPUs.
For 2 of the 3 queries that MCP answered correctly, `git grep` had the lower median time. Its
answer was smaller for all 3. `git grep` was given the exact file and pattern to search.
