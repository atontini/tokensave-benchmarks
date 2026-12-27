# Ruby corpus benchmark

The corpus pins the two Ruby repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [rails/rails](https://github.com/rails/rails/tree/c7c03a3c608b5d773dcb07ee17fc1f8288a0415f):
  the `lib` folders of `actionpack`, `activemodel`, `activerecord` and `activesupport`.
- [discourse/discourse](https://github.com/discourse/discourse/tree/c2c903c12029f391192821f34f46abd0f69d039a):
  `app/` and `lib/`.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `ruby` language profile:
coverage counts tracked `*.rb` files. The expected answers were read from the pinned sources, not
checked by running Ruby.

## What it checks

- **Mixins.** `include`, `extend` and `prepend` must link the class to the right module, also when
  the module is in an outer namespace. A call must reach a method that comes from a module.
- **Reopened classes,** such as `String` in Active Support.
- **Class methods and instance methods with the same name,** such as `TopicCreator.create` and
  `TopicCreator#create`.
- **Inherited methods,** and a method that a subclass replaces.
- **Local variables and parameters with the name of a method.** They must not look like a call.
- **Blocks.** A call inside a block belongs to the method around it.

**Not covered:** methods that only exist at run time, through `define_method`, `method_missing`,
`delegate` or `class_attribute`, and constants that Rails loads by name.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language ruby \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/ruby/baseline-8.0.0-rc.8.json \
  --output target/ruby.json
```

Pass `--sources` with clones named `rails` and `discourse` to run offline. CI checks both on every
pull request.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-24/8.0.0-rc.8.json`](results/2026-12-24/8.0.0-rc.8.json) is the run with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `rails` | `discourse` |
| --- | --- | --- |
| Ruby files indexed | 971 of 971 | 2,497 of 2,497 |
| Correct graph links | 10 of 12 | 11 of 12 |
| Correct symbols | 5 of 5 | 5 of 5 |
| Correct MCP answers | 2 of 3 | 3 of 3 |
| Index time, 3 builds | 2.7 s | 5.2 to 5.6 s |
| Peak memory | 113 to 114 MiB | 206 to 213 MiB |
| Index size | 47 MiB | 88 MiB |

The cases were chosen to test difficult code, so these shares do not describe Ruby code in general.

**What goes wrong** (details that are not in the results file were read from separate indexes of the
same sources and of small examples)

- **Methods of a module with `extend self` are not linked.** `ActiveSupport::Inflector.constantize(...)`
  has no link. With `def self.` in the module, the same call is linked.
- **An inherited method can be missed.** `MessageVerifier` calls `encode` from its superclass `Codec`,
  and other classes have an `encode` too. The call has no link here. In a small example, it is even
  linked to the `encode` of an unrelated class.
- **`new(...).create` is not linked** to the instance method `create`. This needs the type of the new
  object. The table counts it as a miss, but it is unsupported behaviour, not a wrong link.
- **A long MCP answer leaves out callers.** `Array.wrap` has 37 callers in the graph, and the link
  from `update_columns` is correct. The MCP answer lists 5 of them and says `"truncated": true`. The
  command-line tool lists all 37, but its answer is 172 KB.

**Checks that cannot fail here.** 2 of the 6 checks that a link must not exist pass only because the
call gets no link: 1 of 3 in Rails (`constantize`) and 1 of 3 in Discourse (`new(...).create`).
Without them, the correct links are 9 of 11 in Rails and 10 of 11 in Discourse.

No checked link was wrong. Mixins, replaced methods, blocks, reopened classes, and local variables and
parameters with the name of a method are correct. Every file was indexed.

**Timings.** The 1-minute load average was 1.9 at the start and at the end, with 8 logical CPUs. In
Discourse, MCP was faster in all 3 queries: 4 to 6 ms against 7 to 9 ms for `git grep`. In Rails,
`git grep` was faster in one query, and the other shows no difference. The `git grep` answer was
smaller for all 5. `git grep` was given the exact file and pattern to search.
