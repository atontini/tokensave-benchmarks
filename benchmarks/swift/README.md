# Swift corpus benchmark

The corpus pins the two Swift repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [apple/swift-nio](https://github.com/apple/swift-nio/tree/e2f141b57716e2d6204cbd2348754b39ae156a85):
  `Sources/`.
- [swiftlang/swift-package-manager](https://github.com/swiftlang/swift-package-manager/tree/e9609fef9f394d0cf0dfa1093f783ce4690bd04e):
  `Sources/`.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `swift` language
profile: coverage counts tracked `*.swift` files. The expected answers were read from the pinned
sources, not checked with the Swift compiler.

## What it checks

- **Overloads,** chosen by an argument label or by the type of an argument. A call to another
  overload must not look like recursion.
- **Extensions.** A call must reach a method in an extension of the same type, also in another file.
- **Protocols.** Conformance on the type, in an extension, from another target and with a module name
  (`SPMBuildCore.BuildSystem`), and protocols that inherit from a protocol.
- **Targets.** SwiftNIO has two nearly equal targets, `NIOFS` and `_NIOFileSystem`. A call must not be
  linked to the copy in the other one.
- **Generic superclasses.**

**Not covered:** macros, result builders, key paths, Objective-C selectors, and the choice between
code for different platforms in `#if`.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language swift \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/swift/baseline-8.0.0-rc.8.json \
  --output target/swift.json
```

Pass `--sources` with clones named `swift-nio` and `swiftpm` to run offline. CI checks both on every
pull request.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-24/8.0.0-rc.8.json`](results/2026-12-24/8.0.0-rc.8.json) is the run with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `swift-nio` | `swiftpm` |
| --- | --- | --- |
| Swift files indexed | 311 of 311 | 608 of 608 |
| Correct graph links | 8 of 12 | 8 of 12 |
| Correct symbols | 5 of 5 | 5 of 5 |
| Correct MCP answers | 3 of 3 | 2 of 3 |
| Index time, 3 builds | 2.3 to 3.3 s | 4.5 to 6.0 s |
| Peak memory | 69 to 70 MiB | 89 to 93 MiB |
| Index size | 31 MiB | 43 MiB |

The cases were chosen to test difficult code, so these shares do not describe Swift code in general.

**What goes wrong** (details that are not in the results file were read from separate indexes of the
same sources and of small examples)

- **Two valid statements make the parser lose code.** Both are in the pinned sources, but the index
  loses what is around or after them:
  - `for module in try buildPlan.buildModules { ... }` in SwiftPM. The class `BuildOperation` is
    missing from the index.
  - `catch let error as E where error.code == .x { () }` in SwiftNIO. `NIOFS/FileSystem.swift` loses
    `removeOneItem` and other functions.

  The files count as indexed, so the coverage row does not show it. With only the statement changed,
  `BuildOperation` and `removeOneItem` are in the index. This explains 3 of the 8 wrong answers about
  links and the wrong MCP answer.
- **`self.method()` is not linked when the method is in an extension in another file.**
  `writePlainHexEncodedBytes` calls `self.writeInteger(...)`, which has no link.
- **Overloads that differ only in the type** are not told apart. `emit(error: CustomStringConvertible)`
  calls the overload for `String`, but is linked to itself. The call `emit(warning: "...")` from
  another target has no link. Choosing the right one needs type information.

- **A protocol requirement is passed over for its default implementation.** In an extension of
  `EventLoop`, `scheduleCallback(in:handler:)` calls `self.scheduleCallback(at:handler:)`. Swift uses
  the requirement in the protocol, so an event loop can supply its own version. The graph links the
  call to the default implementation in the extension.

The other checked overloads chosen by a label are correct, and so are protocols in another target or
in an extension, inherited protocols and generic superclasses. The checks show two wrong links: from
`emit` to itself, and to the default `scheduleCallback`.

**Checks that cannot fail here.** 2 of the 8 checks that a link must not exist pass only because the
call gets no link: 1 of 4 in SwiftNIO (`writeInteger`) and 1 of 4 in SwiftPM (`emit(warning:)`).
Without them, the correct links are 7 of 11 in SwiftNIO and 7 of 11 in SwiftPM.

**One correction.** A [first run](results/2026-12-24/8.0.0-rc.8-first-run.json) expected the call to
`scheduleCallback(at:handler:)` to reach the default implementation, and counted that link as
correct. The source shows that this was wrong: the call uses `try`, and only the requirement in
`protocol EventLoop` throws. The expected target was corrected and Swift was measured again. The other
answers did not change.

**Timings.** The 1-minute load average was 1.9 at the start and 3.5 at the end, with 8 logical CPUs.
`git grep` was faster in all 5 queries that MCP answered correctly: 5 to 18 ms against 75 to 158 ms in
SwiftNIO, and about 4 ms against 5 to 6 ms in SwiftPM. The MCP times are not stable: in the first run
they were 5 to 7 ms in SwiftNIO and 13 to 79 ms in SwiftPM. The cause was not examined, so do not rely
on their size. The `git grep` answer was smaller for all 5. `git grep` was given the exact file and
pattern to search.
