# JavaScript corpus benchmark

The corpus pins the two JavaScript repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [webpack/webpack](https://github.com/webpack/webpack/tree/9d255a25500af0f0744be3af100287a9ed051ef2):
  `lib/`, which uses CommonJS, and `examples/`, which also uses ES modules and JSX.
- [nodejs/node](https://github.com/nodejs/node/tree/c98ddb89d1ea72c6b2d5bfdaf1af3183125dbe34):
  `lib/`.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `javascript` language
profile: coverage counts tracked `*.js`, `*.mjs`, `*.cjs` and `*.jsx` files. The expected answers
were read from the pinned sources.

## What it checks

- **CommonJS.** Functions taken from `require(...)` with destructuring, and functions called on a
  module object.
- **ES modules.** A named import, and a dynamic `import("./counter")` with a fixed path.
- **Same names.** A local function must win over one with the same name in another module, in the
  public API (`copyFile`) or in the language (`isArray`).
- **Classes.** A required base class, and a class that is only an indirect parent.
- **Symbols.** JSX components, an async function, a class expression and a named function
  expression.
- **Computed imports,** recorded separately. `loadC` in `code-splitting-harmony` imports
  `"c/" + name`. Only the function must be indexed. No link is expected.

**Not covered:** the link from `<Button />` to the component, because TokenSave has no documented
relationship for it, and re-exports. The examples use them for components or outside a function, so
there is no function whose link could be checked.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language javascript \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/javascript/baseline-8.0.0-rc.8.json \
  --output target/javascript.json
```

Pass `--sources` with clones named `webpack` and `node` to run offline. CI checks webpack
on every pull request and leaves out Node.js, a large download.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-23/8.0.0-rc.8.json`](results/2026-12-23/8.0.0-rc.8.json) is the first run, with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `webpack` | `node` |
| --- | --- | --- |
| JavaScript files indexed | 1,382 of 1,432 | 443 of 443 |
| Correct graph links | 10 of 13 | 5 of 7 |
| Correct symbols | 4 of 5 | 2 of 2 |
| Correct MCP answers | 2 of 2 | 2 of 2 |
| Index time, 3 builds | 5.5 to 6.1 s | 2.4 to 2.5 s |
| Peak memory | 149 MiB | 72 to 75 MiB |
| Index size | 65 MiB | 31 MiB |

The cases were chosen to test difficult code, so these shares do not describe JavaScript code in general.

**What goes wrong** (details that are not in the results file were read from the index)

- **Functions from `require(...)` are often not linked.** Of the 5 tested calls to a function from
  another CommonJS module, the graph has 1. `tokensave_callers` still lists the caller in both
  tested cases.
- **Base classes are not linked.** `ConstDependency` has no link to `NullDependency`. The whole
  webpack index has only `calls` and `uses` links, so the check that an indirect base class has no
  direct link passes for this reason alone.
- **A class expression loses its own name.** `NullDependencyTemplate` is not indexed.
- **A named function expression counts as found through its constant.** `createHook` is indexed
  only as the `const` that holds the function.

ES module imports, the dynamic import, local functions and all JSX components are correct. Of the
50 missing files, 48 are in `node_modules` directories of the examples. The others are a minified
file and `syntax-printer.js`, which is larger than 1 MiB, the default `max_file_size`.

**Timings.** The 1-minute load average was between 1.3 and 1.4 during the run, with 8 logical CPUs.
For 2 of the 4 queries, `git grep` had the lower median time, and for 2 MCP had. The `git grep`
answer was smaller for all 4. `git grep` was given the exact file and pattern to search.
