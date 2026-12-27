# Dart corpus benchmark

The corpus pins the two Dart repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [flutter/flutter](https://github.com/flutter/flutter/tree/aa090e4d941d6ecd8a74682b62516b6df3e1366c):
  `packages/flutter/lib/`.
- [dart-lang/sdk](https://github.com/dart-lang/sdk/tree/d7c53fc06ae53719b2fc9aad61f7ecf720297107):
  `sdk/lib/`, the core libraries.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `dart` language
profile: coverage counts tracked `*.dart` files. The expected answers were read from the pinned
sources, not checked with the Dart analyzer.

## What it checks

- **Mixins.** They must be symbols, and a class must be linked to the mixins that it uses.
- **Base classes and interfaces.**
- **Constructors.** Named, factory and redirecting constructors must be symbols, and calls must
  reach the constructor of the right class.
- **Part files.** The parts of a library share their private names, so calls between them must be
  linked.
- **Private names in other libraries.** Two libraries can use the same private name without any
  relation.
- **Extensions and extension types.**

**Not covered:** operators, extension methods called on an object, and types that the code leaves
out.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language dart \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/dart/baseline-8.0.0-rc.8.json \
  --output target/dart.json
```

Pass `--sources` with clones named `flutter` and `dart-sdk` to run offline. CI checks the Dart SDK on
every pull request and leaves out Flutter to keep the job short.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-24/8.0.0-rc.8.json`](results/2026-12-24/8.0.0-rc.8.json) is the run with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `flutter` | `dart-sdk` |
| --- | --- | --- |
| Dart files indexed | 694 of 695 | 481 of 482 |
| Correct graph links | 5 of 11 | 7 of 11 |
| Correct symbols | 4 of 5 | 5 of 5 |
| Correct MCP answers | 2 of 3 | 3 of 3 |
| Index time, 3 builds | 9.1 to 10.7 s | 4.6 to 5.3 s |
| Peak memory | 223 to 233 MiB | 118 to 124 MiB |
| Index size | 119 MiB | 59 MiB |

The cases were chosen to test difficult code, so these shares do not describe Dart code in general.

**What goes wrong** (causes were checked with small examples)

- **`with` and `implements` give no link.** `ProxyAnimation` is linked to `Animation` but not to its
  three mixins, and `SetBase` is not linked to `Set`. The type hierarchy of a mixin therefore does
  not show the classes that use it, which is the wrong MCP answer for Flutter.
- **Calls to named constructors are not linked,** such as `EdgeInsets.fromLTRB(...)` and
  `_HttpParser.requestParser()`. In a small example, only the class was linked, as a use. A call to
  an unnamed constructor is linked.
- **Redirecting constructors** (`this.all(...)`) are not linked.
- **Extension types are not indexed,** and neither are their methods. `_AxisSize` in `flex.dart` is
  one. The two cases about its methods fail because of that.
- **A call to the same method of another object looks like recursion.** `parent.addListener(...)` in
  `AnimationWithParentMixin` is linked to the method that contains the call.

Links between part files are correct, also for private names, and so are links to a base class. Both
missing files are larger than 1 MiB, the default `max_file_size`.

**Checks that cannot fail here.** 3 of the 7 checks that a link must not exist pass only because
calls to named constructors never get a link: 2 of 4 in Flutter and 1 of 3 in the Dart SDK. In a
separate index of both repositories, no call is linked to a named constructor. Without them, the
correct links are 3 of 9 in Flutter and 6 of 10 in the Dart SDK.

**Timings.** The 1-minute load average was 1.9 before and 2.4 after the run, with 8 logical CPUs.
Only the 5 queries with a correct MCP answer are compared. In Flutter, no difference is shown: both
took about 6 ms. In the Dart SDK, `git grep` was faster in all 3, with medians of 16 to 22 ms
against 50 to 89 ms. Both were much slower there than in Flutter and varied more, with `git grep`
between 13 and 43 ms. The reason was not examined, so do not read much into these three. The
`git grep` answer was smaller for all 5. `git grep` was given the exact file and pattern to search.
