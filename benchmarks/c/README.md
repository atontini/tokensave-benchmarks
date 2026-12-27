# C corpus benchmark

The corpus pins the two C repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8):

- [git/git](https://github.com/git/git/tree/effcdde351a5f37d13f21ce6d2af9c61f156cfe6), complete.
- [torvalds/linux](https://github.com/torvalds/linux/tree/e1a93c1918306748a44cba93fdb3acc0cbfc2c68):
  `mm/`, `lib/` and `include/linux/`. The whole repository has more than 42,000 C files.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `c` language profile:
coverage counts tracked `*.c` and `*.h` files.

**How the expected answers were made.** Clang 21.1.8 resolved the calls in the Git cases, with
default settings and `ETC_GITCONFIG` defined for `config.c`. There is no compilation database. The
Linux answers were read from the source. They assume `CONFIG_KSM`, `CONFIG_SLUB_DEBUG` and
`CONFIG_STACKDEPOT` are on and `CONFIG_NEED_PER_CPU_KM` is off.

## What it checks

- **Static functions with the same name.** Git has a static `get_value` in five files and a static
  `process_tree` in three. A call must link to the one in its own file.
- **Headers and sources.** A call must reach the definition in the `.c` file, not only the
  declaration in the header. This includes a call from an inline function in a header.
- **Conditional variants,** recorded separately with ids that start with `variant-` or
  `static-variant-`. All variants must be indexed. A call must link to the variant that belongs to
  the assumed configuration.
- **A source file included by another one.** `mm/percpu.c` includes `percpu-vm.c`.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language c \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/c/baseline-8.0.0-rc.8.json \
  --output target/c.json
```

Pass `--sources` with clones named `git` and `linux` to run offline. CI checks Git on every pull
request and leaves out Linux, a large download.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-23/8.0.0-rc.8.json`](results/2026-12-23/8.0.0-rc.8.json) is the first run, with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `git` | `linux` |
| --- | --- | --- |
| C files indexed | 991 of 991 | 3,816 of 3,816 |
| Correct graph links | 9 of 9 | 2 of 7 |
| Correct symbols | 3 of 3 | 4 of 5 |
| Correct MCP answers | 3 of 3 | 1 of 2 |
| Index time, 3 builds | 6.1 to 6.3 s | 18.6 to 19.2 s |
| Peak memory | 173 MiB | 549 to 553 MiB |
| Index size | 94 MiB | 267 MiB |

The cases were chosen to test difficult code, so these shares do not describe C code in general.

**What goes wrong in Linux** (details that are not in the results file were read from the index)

- **Part of a file can be missing from the index.** `mm/madvise.c` counts as indexed, but the index
  has no function after line 361 of about 2,270. `madvise_vma_behavior` is missing, so its call to
  `ksm_madvise` is too, and `tokensave_callers` does not list it.
- **A function can lose its name.** `static noinline depot_stack_handle_t set_track_prepare(void)`
  in `mm/kmemleak.c` is indexed as `<anonymous>`.
- **Some calls stop at a declaration.** `ksm_exit` links to `__ksm_exit` in the header, and
  `pcpu_alloc_noprof` to the forward declaration in `mm/percpu.c`. Neither reaches the definition.
- **Variants in one file are not told apart.** `set_track` links to the empty `set_track_prepare`
  that is used without `CONFIG_STACKDEPOT`. That is right for a kernel without this option, but
  not for the assumed configuration.

One more link is counted as wrong because it cannot be checked without the `set_track_prepare` that
lost its name. All Git cases are correct, including every tested static function.

**Timings.** The 1-minute load average was between 1.3 and 1.7 during the run, with 8 logical CPUs.
For 3 of the 4 queries that MCP answered correctly, `git grep` had the lower median time. Its
answer was smaller for all 4. `git grep` was given the exact file and pattern to search.
