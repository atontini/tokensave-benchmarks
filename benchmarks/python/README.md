# Python corpus benchmark

The corpus pins the two Python repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8), both complete:

- [django/django](https://github.com/django/django/tree/56b3b1bf02099ec86c6a4ef7ed17dd674689cedd)
- [numpy/numpy](https://github.com/numpy/numpy/tree/6f2fae69dd88e47ca3488dbf5ef19d8379820b73)

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `python` language
profile: coverage counts tracked `*.py` files. The expected answers were read from the pinned
sources.

## What it checks

- **Import aliases.** `from ... import import_string as import_dotted_path` and
  `from . import polyutils as pu` must lead to the original function. So must an alias that
  only avoids a clash, as in `setup_databases as _setup_databases`.
- **Methods with common names.** `list.append`, `select.select` and `pool.terminate` must not link
  to methods in the repository that share the name.
- **Classes.** A base class imported under another name, a class that is only an indirect parent,
  and a `super()` call.
- **Functions passed as arguments** and **functions re-exported by a package** (`np.median`).
- **Decorated and nested definitions.** The expected position is the line with `def`, not the
  decorator.

`get_placeholder_sql` is a nested function that Django attaches to a class with `setattr`. The
corpus checks only that the function is indexed. It does not expect a method on that class, because
that exists only at run time.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language python \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/python/baseline-8.0.0-rc.8.json \
  --output target/python.json
```

Pass `--sources` with clones named `django` and `numpy` to run offline. CI checks NumPy on every pull
request and leaves out Django to keep the job short.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-23/8.0.0-rc.8.json`](results/2026-12-23/8.0.0-rc.8.json) is the first run, with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `django` | `numpy` |
| --- | --- | --- |
| Python files indexed | 2,941 of 2,943 | 497 of 498 |
| Correct graph links | 4 of 12 | 4 of 7 |
| Correct symbols | 5 of 5 | 3 of 3 |
| Correct MCP answers | 1 of 3 | 3 of 3 |
| Index time, 3 builds | 15.9 to 16.3 s | 8.5 to 9.5 s |
| Peak memory | 433 MiB | 241 to 242 MiB |
| Index size | 234 MiB | 139 MiB |

The cases were chosen to test difficult code, so these shares do not describe Python code in general.

**What goes wrong**

- **Calls through an import alias are often not linked.** `get_namespace` calls `import_string`
  under the name `import_dotted_path`. `tokensave_callers` does not list this call. The link is also
  missing for `_setup_databases`, `tz_now`, and `pu._add` and `pu._fromroots` in NumPy. For
  `pu._fromroots`, `tokensave_callers` still finds the caller.
- **A base class imported under another name is not linked.** `Serializer` in `json.py` has no
  `extends` link to `PythonSerializer`. The `super()` call in `Deserializer.__init__`, whose base
  class is also imported under another name, is not linked either.
- **Methods of built-in types and the standard library link to methods in the repository.**
  `append` on a list links to the runner's own `append`, `select.select` to a method of the MySQL
  GIS backend, and `pool.terminate` to a method in `testcases.py`.
- **`np.median` is not linked** to the function that NumPy re-exports.

Module calls such as `timezone.now()`, calls on `self`, a function passed as an argument, the alias
`fnb._ureduce` and all symbol positions are correct. The 3 missing files are in hidden directories
or are hidden files.

**Timings.** The 1-minute load average was between 1.0 and 1.7 during the run, with 8 logical CPUs.
For all 4 queries that MCP answered correctly, `git grep` had the lower median time and the smaller
answer. `git grep` was given the exact file and pattern to search.
