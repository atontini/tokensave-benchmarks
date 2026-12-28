# TokenSave 8.0.0-rc.9 on all language corpora, 2026-12-27

Does rc.9 give more correct answers than the earlier builds, and did it break any? This runs the
[correctness checks](../README.md) of all 18 languages with the published Linux x86-64 build and compares
them with the recorded baselines (Refs #8). No model was used.

## Result

**Compared with rc.8, rc.9 fixes 32 of 168 wrong answers in 16 languages. One new answer is wrong,** in the
source of the Rust standard library.

A check asks for one link in the graph, one symbol or one MCP answer. The expected answers were read from the
pinned sources before.

| Language | Checks | Wrong with rc.8 | Wrong with rc.9 | Fixed | Newly wrong |
|---|---:|---:|---:|---:|---:|
| [Bash](bash/) | 36 | 1 | 1 | 0 | 0 |
| [C](c/) | 29 | 7 | 3 | 4 | 0 |
| [C#](csharp/) | 36 | 11 | 10 | 1 | 0 |
| [C++](cpp/) | 38 | 16 | 6 | 10 | 0 |
| [Dart](dart/) | 38 | 12 | 12 | 0 | 0 |
| [Go](go/) | 29 | 7 | 7 | 0 | 0 |
| [JavaScript](javascript/) | 31 | 6 | 4 | 2 | 0 |
| [Kotlin](kotlin/) | 41 | 13 | 13 | 0 | 0 |
| [Lua](lua/) | 38 | 13 | 13 | 0 | 0 |
| [PHP](php/) | 40 | 19 | 19 | 0 | 0 |
| [Python](python/) | 33 | 13 | 3 | 10 | 0 |
| [Ruby](ruby/) | 40 | 4 | 4 | 0 | 0 |
| [Rust](rust/) | 47 | 14 | 10 | 5 | 1 |
| [Scala](scala/) | 40 | 16 | 16 | 0 | 0 |
| [Swift](swift/) | 40 | 9 | 9 | 0 | 0 |
| [TypeScript](typescript/) | 33 | 7 | 7 | 0 | 0 |
| **Total** | **589** | **168** | **137** | **32** | **1** |

ABAP and Java have no rc.8 baseline. They are compared with the build that was measured last: ABAP with
8.0.0-rc.6, and Java with a development build on `tokensave-core` `4210d8e`. The fixes can come from any
version since then.

| Language | Checks | Wrong before | Wrong with rc.9 | Fixed | Newly wrong |
|---|---:|---:|---:|---:|---:|
| [ABAP](abap/) | 22 | 8 | 0 | 8 | 0 |
| [Java](java/) | 34 | 5 | 0 | 5 | 0 |

- **The checks test difficult code.** They were chosen for that, so these shares do not describe ordinary code or
  rank the languages.
- **A link counts as wrong** if it does not match the source, or if its caller or target is missing from the graph.
  One missing function can therefore make several checks wrong.
- **Rust has three more checks** on Tokio's `sleep` functions, with their own report and baseline. rc.9 passes them.
- **Files:** rc.9 leaves out no file that the baselines had indexed. Files that were already missing, such as a very
  large test file in Kafka, are listed in the baselines. In Spring, it also indexes the 60 files under
  directories such as `target` and `vendor` that the older build skipped.

## What rc.9 fixes

- **C++:** calls to overloads and to functions in a namespace, a header or another class (9 checks in OpenCV), and
  one answer about templates in LLVM.
- **Python:** functions, modules and base classes imported under another name, a function that a package exports
  again, and one call to the standard library that was linked to a local method.
- **Rust:** items declared inside a macro call, and an iterator method that was linked to an unrelated type.
- **C:** functions in the Linux kernel whose definition uses a macro.
- **JavaScript:** class expressions and a base class loaded with `require`.
- **C#:** one answer about the callers of an extension method.

Lua, PHP, Ruby, Scala, Swift, Dart, Go, Kotlin, TypeScript and Bash: the same checks are right and wrong as with rc.8.

## The new wrong answer

Reported as [core#159](https://github.com/tokensave-dev/tokensave-core/issues/159), with a small example that shows the
same difference between rc.8 and rc.9.

`exec_cargo_with_args` in `library/compiler-builtins/crates/symcheck/src/main.rs` calls
`Command::new`, imported from `std::process`. rc.8 links the call to `library/std/src/process.rs`, and rc.9 has no link.

The cause is the fix that keeps calls to the standard library from linking to unrelated crates
([core#136](https://github.com/tokensave-dev/tokensave-core/issues/136)). Since then, a call can only link to another
crate if `Cargo.toml` names it as a dependency. Every crate can use `std` without naming it, so the link is lost where
`std` is part of the repository. In the small example, the link comes back when the dependency is declared. This effect
should be limited to repositories that contain the standard library. The same fix also removes a wrong link in this
corpus, from `any` on an iterator to a method of a SIMD type.

## What is still wrong

The remaining 137 wrong answers in the 16 languages follow some common patterns:

- **Functions with the same name:** overloads chosen by argument count, type or label in C#, C++, Kotlin, Scala and Swift
- **Interfaces, traits, mixins and extensions,** for example in Go, Dart, Kotlin, PHP, Scala and Swift
- **Names that are renamed or passed on** by an import or an export, in Kotlin, PHP, Rust, Scala and TypeScript
- **Calls to outside code that link to a local function with the same name,** such as `append` on a Python list or `Map`
  in TypeScript: 7 checks in Python, Go, TypeScript, Rust and Kotlin
- **`require` with destructuring** in JavaScript, macros in Rust, and named constructors in Dart
- **Methods on `self`** and on tables in Lua, and static and parent calls in PHP

The README of each language explains its cases.

## Speed compared with rc.8

**Indexing is not slower with rc.9.** For the Rust standard library it was about 15% faster in two rounds and needed about
a quarter less memory. This was measured on 2026-12-28, and no other benchmarks or builds were started. The order was rc.8, rc.9, then rc.9, rc.8.

| Project | Time to index, rc.8 | rc.9 | Peak memory, rc.8 | rc.9 | Index size, rc.8 | rc.9 |
|---|---:|---:|---:|---:|---:|---:|
| Rust standard library | 34.3 and 31.8 s | 27.9 and 28.2 s | 837 and 844 MiB | 613 and 655 MiB | 426 MB | 385 MB |
| Spring Framework | 94.9 and 112.8 s | 93.1 and 92.5 s | 1,148 and 1,148 MiB | 1,153 and 1,143 MiB | 1,012 MB | 1,012 MB |
| Kubernetes, the indexed part | 11.2 and 12.1 s | 11.3 and 11.7 s | 505 and 489 MiB | 502 and 504 MiB | 262 MB | 262 MB |

The 112.8 s for Spring with rc.8 is an outlier: four more index builds for the searches below took 93.0 and 94.5 s with
rc.8, and 92.8 and 92.0 s with rc.9.

**One tested search is slower with rc.9:** in Spring, `tokensave_search` restricted to a single file takes about 17 ms
instead of about 8 ms. The tested search in a directory is about 7% faster, and the one without a path takes about the
same time.

| `tokensave_search` in Spring, median of 200 calls per round | rc.8 | rc.9 |
|---|---:|---:|
| `SearchStrategy`, only `core/annotation/MergedAnnotations.java` | 7.3 and 8.3 ms | 16.7 and 17.2 ms |
| `annotation attribute`, only `spring-core/src/main` | 97.9 and 97.9 ms | 90.5 and 90.8 ms |
| `SearchStrategy`, no path | 9.3 and 8.2 ms | 8.6 and 8.1 ms |

- **Possible cause of the slower search:** rc.9 first lists all indexed files, keeps the allowed ones and searches only in
  them (MCP 0.2.12 with core `72006cd`), so that a restricted search no longer misses matches. This was not tested
  separately. The directory search does the same work and is still faster.
- **Two rounds show only large differences.** The query times inside the indexing reports come from 5 calls and vary
  between 6 and 49 ms for the same call and version. Do not compare them.
- **A first measurement of the searches is not used.** Other programs loaded the computer, and the same search varied up
  to twofold. It also showed the slower search in a single file, but in one round rc.9 was much slower in
  the directory search (198 instead of 104 ms). Its reports are included and end with `-disturbed`.

## What CI checks now

The `corpus-regression` job uses rc.9 and the new `baseline-8.0.0-rc.9.json` files, also for ABAP. The job fails
if an answer that is right today becomes wrong in a repository that CI runs. Those hold 18 of the 32 fixes and all 8 of
ABAP. Django, Linux, Roslyn, LLVM, the Rust standard library and Java hold the others and are too large for every pull
request. The job tests a published binary, so a change
in `tokensave-core` is only caught when that binary is updated or when somebody runs the corpora on a development
build ([core#138](https://github.com/tokensave-dev/tokensave-core/issues/138)). The older baselines stay in place.

## Limits

- Each result of the correctness checks is one run on one computer. The checks gave no tool errors.
- Several corpora ran at the same time on 27 December, so the times in those reports must not be compared with older
  ones. Each repository was indexed once. The times above come from separate runs.
- The two baselines in the second table come from other builds, so do not add the two tables.

## Setup

- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP `00c8d692`), SHA-256
  `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`, with its release lockfile
- **TokenSave rc.8,** only for the speed comparison: the published Linux x86-64 program (Core 0.1.11, MCP 0.2.10), SHA-256
  `332de0b0c3114fd54bdcadef960e2486693f9b3e1fab6c5e1995f594f5e75cc8`
- **Runner:** debug build of `21acb43`. The corpus definitions are unchanged since the baselines
- **Reports:** `results/2026-12-27/8.0.0-rc.9*.json` in the directory of each language. If a language ran one
  repository at a time, the file name ends with the repository's key. The timing runs are in
  `results/2026-12-28/timing-*.json` for Rust, Java and Go, and those of the searches in
  `java/results/2026-12-28/search-scope-*.json`

```sh
tokensave-bench corpus --language <language> --external-bin <rc.9> --features full --db-backend patched \
  --extraction-mode subprocess --lockfile <Cargo.lock of rc.9> --rustc-version 1.100.1 \
  --baseline benchmarks/<language>/baseline-8.0.0-rc.8.json --output report.json
```

The searches used `--corpus benchmarks/java/search-scope.json --warmup 10 --repetitions 200`, without a baseline.

ABAP and Java used their older baselines. Large repositories ran alone with `--only <key>`, and the `sleep` checks need
`--corpus benchmarks/rust/tokio-sleep.json`.
