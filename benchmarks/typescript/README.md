# TypeScript corpus benchmark

The corpus pins the two TypeScript repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [microsoft/TypeScript](https://github.com/microsoft/TypeScript/tree/9cb19ed126c7a88004cb64ef52b2ecbf26f56b42):
  `packages/` and `tools/`, a project with several packages. The other TypeScript files are almost
  all compiler test inputs.
- [microsoft/vscode](https://github.com/microsoft/vscode/tree/21c0903dad8b20a8617300fe95acf7177f085658):
  `src/vs/base/`, `src/vs/platform/` and `extensions/copilot/src/`. The extension has TSX components
  and its own copy of part of `src/vs/base/`.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `typescript` language
profile: coverage counts tracked `*.ts`, `*.tsx`, `*.mts` and `*.cts` files. The expected answers
were read from the pinned sources.

## What it checks

- **Imports between packages.** `@typescript/typescript/vscode` is defined by `exports` in a
  `package.json`. It must lead to the source file behind it. `exports` names that file only under
  the condition `@typescript/source`. The default entry is a build result.
- **Re-exports.** A call must reach the function, not the file that re-exports it.
- **Type-only imports.** A type in a signature is a use, not a call.
- **Same names.** The `sync` and `async` APIs declare the same types, and VS Code has two copies of
  `lifecycle.ts`. The import decides which one is meant.
- **Built-in types.** `Map.set` must not link to a class in the repository that has a `set` method.
- **Classes and interfaces** across files, with a class that is only an indirect parent.
- **TSX.** Positions of a component, its `render` method, a function and an arrow function.

**Not covered:** aliases from `paths` in `tsconfig.json`, which the issue also asks for. The
selected parts have two. `electron` points to generated files that are not in the repository, and
`vscode` points to a replacement that is only used to run tests. Neither has a clear right answer.
The link from `<FindMatch />` to the component is not checked either, because TokenSave has no
documented relationship for it.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language typescript \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/typescript/baseline-8.0.0-rc.8.json \
  --output target/typescript.json
```

Pass `--sources` with clones named `typescript` and `vscode` to run offline. An index of the VS Code
part takes about 0.9 GB. `--only typescript` skips it. CI does that on every pull request to keep
the job short.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-23/8.0.0-rc.8.json`](results/2026-12-23/8.0.0-rc.8.json) is the first run, with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `typescript` | `vscode` |
| --- | --- | --- |
| TypeScript files indexed | 223 of 223 | 6,758 of 6,762 |
| Correct graph links | 6 of 11 | 5 of 7 |
| Correct symbols | 4 of 4 | 5 of 5 |
| Correct MCP answers | 3 of 3 | 3 of 3 |
| Index time, 3 builds | 2.6 to 2.7 s | 111 to 118 s |
| Peak memory | 91 MiB | 1,620 MiB |
| Index size | 41 MiB | 871 MiB |

The cases were chosen to test difficult code, so these shares do not describe TypeScript code in
general.

**What goes wrong**

- **Imports through `exports` in a `package.json` are not followed.** The graph has no link from
  `createTypeScriptSDK` to `createTypeScriptModuleLoader`, or to the `TypeScriptSDK` type.
  `tokensave_callers` still lists the call, because it also searches for unresolved references.
  It marks it as `unresolved`, so the agent has to read the line.
- **Methods can link to the wrong copy of a type,** although the import is clear. `isTupleType` of
  the `sync` API links to the `async` type, besides a class of its own API. `store.add(...)` in VS Code links to the
  `DisposableStore` of the `copilot` extension.
- **Methods of built-in types link to classes in the repository.** `set` on a `Map` links to
  `SourceFileCache.set`.

Functions imported by relative path, re-exported functions, class inheritance and all TSX positions
are correct.

Three of the 4 missing files are larger than 1 MiB, the default `max_file_size`. The fourth,
`.esbuild.ts`, is a hidden file.

**Timings are not a clean reference.** The 1-minute load average was 1.9 at the start and 4.8 at the
end, with 8 logical CPUs, and a trial run shortly before indexed the VS Code part in 71 s. Compare
releases only with runs taken together. For all 6 queries MCP had the lower median time and
`git grep` the smaller answer, but `git grep` was given the exact file and pattern to search.
