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

## What CI checks now

The `corpus-regression` job uses rc.9 and the new `baseline-8.0.0-rc.9.json` files, also for ABAP. The job fails
if an answer that is right today becomes wrong in a repository that CI runs. Those hold 18 of the 32 fixes and all 8 of
ABAP. Django, Linux, Roslyn, LLVM, the Rust standard library and Java hold the others and are too large for every pull
request. The job tests a published binary, so a change
in `tokensave-core` is only caught when that binary is updated or when somebody runs the corpora on a development
build ([core#138](https://github.com/tokensave-dev/tokensave-core/issues/138)). The older baselines stay in place.

## Limits

- Each result is one run on one computer. The checks gave no tool errors.
- Several corpora ran at the same time, so the times in the new reports must not be compared with older ones. Each
  repository was indexed once.
- The two baselines in the second table come from other builds, so do not add the two tables.

## Setup

- **TokenSave rc.9:** the published Linux x86-64 program (CLI `c4131b1c`, Core `72006cd`, MCP `00c8d692`), SHA-256
  `f4aa122d1467d42dc4da1f895e863e0c6bce7f3d71670df62ad820db726cc046`, with its release lockfile
- **Runner:** debug build of `21acb43`. The corpus definitions are unchanged since the baselines
- **Reports:** `results/2026-12-27/8.0.0-rc.9*.json` in the directory of each language. If a language ran one
  repository at a time, the file name ends with the repository's key

```sh
tokensave-bench corpus --language <language> --external-bin <rc.9> --features full --db-backend patched \
  --extraction-mode subprocess --lockfile <Cargo.lock of rc.9> --rustc-version 1.100.1 \
  --baseline benchmarks/<language>/baseline-8.0.0-rc.8.json --output report.json
```

ABAP and Java used their older baselines. Large repositories ran alone with `--only <key>`, and the `sleep` checks need
`--corpus benchmarks/rust/tokio-sleep.json`.
