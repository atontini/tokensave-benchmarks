# Lua corpus benchmark

The corpus pins the two Lua repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [Kong/kong](https://github.com/Kong/kong/tree/e329db8a35cce33dd88c74ca08dcd9bc8b8ed137): `kong/`.
- [neovim/neovim](https://github.com/neovim/neovim/tree/37e2ee4b26875d3327f0e232ac91d86fefa9b70e):
  `runtime/lua/`.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `lua` language
profile: coverage counts tracked `*.lua` files. The expected answers were read from the pinned
sources. No program was run.

## What it checks

- **Module tables.** `function M.name()`, `M.name = function()` and a function inside a `do` block
  must all be indexed. Calls through `M` and through a local that holds `require(...)` must reach
  the function.
- **Methods with `:`.** `self:name()` must reach the method of the same table.
- **Metatables.** An object made with `setmetatable` gets the methods of its class, and metamethods
  such as `__lt` are methods.
- **The same name in other modules.** `new`, `enable` and `refresh` exist in many tables. Calling
  the function of another module with the same name is not recursion.
- **Methods of strings and library objects** must not be linked to functions of the project.
- **Comments.** A function in a comment is not a symbol.

**Not covered:** type annotations, coroutines and calls from C code.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language lua \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/lua/baseline-8.0.0-rc.8.json \
  --output target/lua.json
```

Pass `--sources` with clones named `kong` and `neovim` to run offline. CI checks Kong on every pull
request and leaves out Neovim to keep the job short.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-24/8.0.0-rc.8.json`](results/2026-12-24/8.0.0-rc.8.json) is the run with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `kong` | `neovim` |
| --- | --- | --- |
| Lua files indexed | 606 of 606 | 167 of 167 |
| Correct graph links | 7 of 10 | 5 of 11 |
| Correct symbols | 4 of 6 | 5 of 5 |
| Correct MCP answers | 2 of 3 | 2 of 3 |
| Index time, 3 builds | 1.1 to 1.3 s | 0.7 s |
| Peak memory | 41 to 42 MiB | 38 to 39 MiB |
| Index size | 12 MiB | 10 MiB |

The cases were chosen to test difficult code, so these shares do not describe Lua code in general.

**What goes wrong** (causes were checked with small examples, unless stated otherwise)

- **`self:name()` is not linked,** even when the method is in the same table and the name exists only
  once in the project. A method called on an object from `setmetatable` is not linked either. This
  explains `method-on-self`, `method-of-metatable` and `call-in-one-line-method`, and the MCP answer
  that is wrong for Kong.
- **Some functions are not indexed:** `_M.check_https = function(...)`, and every function inside a
  `do` block, such as `_M.get_default_exit_body`.
- **Some calls to a function of a module are not linked.** In Neovim, these are `Capability.new`,
  `Capability.enable`, `M.parse` and `vim.version.parse`. The wrong MCP answer for Neovim needs the
  link of `Capability.enable`. Several modules define functions with these names, but that alone
  does not explain it: in Kong, `balancers.getAddressPeer` is linked correctly although two modules
  define `getAddressPeer`. The cause is open.
- **A wrong link in a small example.** A call to `Cap.enable` was linked to the function `enable` of
  the calling file, not to the one of the required module. The cases of the two repositories do not
  show this.
- **Recursion through the module table is not linked,** as in `M.range`. A recursive local function
  is linked.

The calls to local functions, the call from a metamethod, and both calls to a function of a required
module in Kong are linked.

**Checks that cannot fail here.** 5 of the 7 checks that a link must not exist pass only because
calls with `:` never get a link: all 3 in Kong and 2 of 4 in Neovim. In a separate index of both
repositories, no call with `:` is linked. The other 2 found no wrong link. Without the 5, the
correct links are 4 of 7 in Kong and 3 of 9 in Neovim.

**Timings.** The 1-minute load average was 1.5 before and 1.6 after the run, with 8 logical CPUs.
Only the 4 queries with a correct MCP answer are compared. `git grep` was faster in 3 of them, with
medians of about 3 ms against 5 ms. In the search in Kong, the medians were 5.9 ms for MCP and 3.7
ms for `git grep`, and MCP was slower in all 5 pairs, but the ranges overlap. The `git grep` answer
was smaller for all 4. `git grep` was given the exact file and pattern to search.
