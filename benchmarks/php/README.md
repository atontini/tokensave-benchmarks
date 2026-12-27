# PHP corpus benchmark

The corpus pins the two PHP repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [laravel/framework](https://github.com/laravel/framework/tree/a88bd96f84806f635c9838da4237c4e5550d6d53):
  `src/Illuminate/`.
- [symfony/symfony](https://github.com/symfony/symfony/tree/53336f9d72d3bc4a960d0d7b28d24de4474885ae):
  the components `Console`, `DependencyInjection`, `EventDispatcher`, `HttpFoundation` and
  `HttpKernel` under `src/Symfony/Component/`.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `php` language profile:
coverage counts tracked `*.php` files. The expected answers were read from the pinned sources, not
checked by running PHP.

## What it checks

- **Traits.** A class must be linked to the trait it uses, and a call through a renamed trait
  method (`sole as baseSole`) must reach the trait.
- **Namespaces with aliases.** Classes and interfaces with the same name live in several
  namespaces, and `use ... as` decides which one is meant.
- **Static calls** to a class, through an alias and to a method that comes from a trait.
- **Calls to a parent method,** also when the parent inherits it.
- **Method calls on typed properties** and on an enum value that a method returns.
- **Functions and methods with the same name,** such as `value()`.
- **Symbols.** Enums, enum cases, trait methods, and functions declared inside an `if`.

**Not covered:** calls that only exist at run time, such as `__call`, `$object->$name()`, container
lookups and Laravel facades.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language php \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/php/baseline-8.0.0-rc.8.json \
  --output target/php.json
```

Pass `--sources` with clones named `laravel` and `symfony` to run offline. CI checks both on every
pull request.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-24/8.0.0-rc.8.json`](results/2026-12-24/8.0.0-rc.8.json) is the run with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `laravel` | `symfony` |
| --- | --- | --- |
| PHP files indexed | 1,762 of 1,762 | 1,843 of 1,843 |
| Correct graph links | 5 of 12 | 4 of 12 |
| Correct symbols | 5 of 5 | 5 of 5 |
| Correct MCP answers | 1 of 3 | 1 of 3 |
| Index time, 3 builds | 3.4 to 3.7 s | 2.9 to 3.9 s |
| Peak memory | 130 MiB | 74 MiB |
| Index size | 103 MiB | 42 MiB |

The cases were chosen to test difficult code, so these shares do not describe PHP code in general.

**What goes wrong** (details that are not in the results file were read from separate indexes of the
same sources and from the engine's source code)

- **Method calls are not recorded.** No call with `->`, `?->` or `::` gets a link. The PHP reader
  looks for `method_call_expression` and `static_call_expression`, but the PHP grammar names them
  `member_call_expression` and `scoped_call_expression`. This explains 12 of the 15 missing links
  and both wrong caller answers.
- **`implements` is not recorded** for the same reason: the reader looks for `class_implements`,
  and the grammar names it `class_interface_clause`. This explains one missing link and both
  wrong answers about implementations.
- **Aliases are not followed.** `extends BaseCollection` after
  `use Illuminate\Support\Collection as BaseCollection` has no link. This explains the other 2.
- **Built-in functions are linked to unrelated methods.** No check covers this. In the Symfony
  index, all 586 calls that end at a method come from plain function calls: 258 calls to PHP's
  `substr()` are linked to a private method `OutputFormatter::substr`, for example.

**Checks that cannot fail here.** 4 of the 6 checks that a link must not exist pass only because
method calls and `implements` are never recorded: 2 of 3 in Laravel and 2 of 3 in Symfony. Without
them, the correct links are 3 of 10 in Laravel and 2 of 10 in Symfony.

Every file was indexed. All symbols are correct, and so are the checked call to a global function,
trait use and parent class in the same namespace.

**Timings.** The 1-minute load average was 1.6 at the start and 1.8 at the end, with 8 logical CPUs.
Each repository has one query that MCP answered correctly, and its times varied a lot. In Laravel,
`git grep` was faster: 3 to 13 ms against 30 to 41 ms. In Symfony, no difference is shown: 11 to
23 ms against 8 to 95 ms. `git grep` was given the exact file and pattern to search.
