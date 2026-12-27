# Rust corpus benchmark

The corpus pins the two Rust repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8):

- [tokio-rs/tokio](https://github.com/tokio-rs/tokio/tree/c0187b1b035d88c25f42d1fc3e60011791ad8196),
  a workspace of several crates.
- [rust-lang/rust](https://github.com/rust-lang/rust/tree/d86925bfe1319e9ebbc307d00853e12f38dd7103),
  only its `library/` directory. The whole repository has about 40,000 Rust files, most of them
  compiler tests. The corpus key is `rust-library`, and `paths` in [`corpus.json`](corpus.json)
  limits the checkout.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `rust` language
profile: coverage counts tracked `*.rs` files, and names compare case-sensitively. The expected
answers were read from the pinned sources.

## What it checks

- **Imports and re-exports between crates.** `tokio::spawn` in `tokio-util` must reach the
  function in `tokio/src/task/spawn.rs`, not the `spawn` of `tokio-test`. `mem::replace` and
  `mem::take` in `std` must reach `core::mem`, although `std` only re-exports that module.
- **Same names.** `ptr::replace` and `mem::replace`, `poison::Mutex` and `nonpoison::Mutex`,
  a function and a test with the same name.
- **Methods.** Inherent methods, a trait method that calls an inherent one, and methods of standard
  types such as `usize::checked_add` that must not link to another type in the repository.
- **Trait implementations,** each with a trait that the type does not implement.
- **Binaries.** A `main` function, and a call from a binary into a library.

**Macros are separate cases.** Three situations are tested, and each case name says which one:

| Case | Source | Expected |
| --- | --- | --- |
| `*-in-item-macro` | an item written inside `cfg_rt! { ... }`, `cfg_time! { ... }` or `pin_project! { ... }` | the item is a symbol |
| `macro-call-is-not-method-call` | `trace!(...)` | no call to a method named `trace` |
| `macro-quoted-tokens-are-not-calls` | `quote_spanned! { Builder::new_multi_thread() }` | no call: the macro produces this code for another crate |

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language rust \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/rust/baseline-8.0.0-rc.8.json \
  --output target/rust.json
```

Pass `--sources` with clones named `tokio` and `rust-library` to run offline. `--only tokio` skips
the standard library. CI does that on every pull request to keep the job short.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-23/8.0.0-rc.8.json`](results/2026-12-23/8.0.0-rc.8.json) is the first run, with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

CI also runs [`tokio-sleep.json`](tokio-sleep.json), three checks on the calls of Tokio's `sleep`
functions, with `--corpus` and its own
[baseline](tokio-sleep-baseline-8.0.0-rc.9.json).

| | `tokio` | `rust-library` |
| --- | --- | --- |
| Rust files indexed | 816 of 816 | 2,092 of 2,098 |
| Correct graph links | 8 of 13 | 12 of 16 |
| Correct symbols | 3 of 6 | 5 of 5 |
| Correct MCP answers | 3 of 4 | 2 of 3 |
| Index time, 3 builds | 4.9 to 5.4 s | 32 to 35 s |
| Peak memory | 173 MiB | 843 MiB |
| Index size | 69 MiB | 406 MiB |

The cases were chosen to test difficult code, so these shares do not describe Rust code in general.

**What goes wrong**

- **Items inside macros are missing.** `tokio::spawn` is not in the index, because it is written
  inside `cfg_rt! { ... }`. Calls to it cannot be linked. Structs inside `pin_project! { ... }`
  are missing too.
- **Some calls through `std`'s re-exports are not linked:** `mem::take(...)`, and `replace(...)`
  after `use crate::mem::replace`. `mem::replace(...)` is linked correctly.
- **Methods link to unrelated types with the same method name.** `checked_add` on a `usize` links
  to `tokio::time::Instant`, `any` on an iterator links to a SIMD mask, and `poison::Mutex::set`
  links to `replace` of both `Mutex` types.
- **Macros count as calls.** `trace!(...)` links to a method named `trace`, and code quoted in
  `quote_spanned!` links to the functions it names.

The 6 missing files are larger than 1 MiB, the default `max_file_size`. They are configuration, not
errors.

**Timings are not a clean reference.** Other programs used the same machine: the 1-minute load
average was 3.3 at the start and 2.1 at the end, with 8 logical CPUs. Compare releases only with
runs taken together on a quiet machine.

MCP answered 5 of the 7 queries correctly. For the 3 in Tokio, `git grep` had the lower median
time. For the 2 in the much larger standard library, MCP did. The answer of `git grep` was always
smaller, but it was given the exact file and pattern to search.
