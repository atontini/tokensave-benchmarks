# Scala corpus benchmark

The corpus pins the two Scala repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8). Both are limited to some
directories with `paths` in [`corpus.json`](corpus.json):

- [apache/spark](https://github.com/apache/spark/tree/9cdb531421c5b6ce34f863d4445cf932cef7b1fa):
  `core/src/main/scala/` and `common/utils/src/main/scala/`. This is Scala 2.
- [scala/scala3](https://github.com/scala/scala3/tree/e658a8724eb847b3b490cbe459f7550ba0490923):
  `compiler/src/` and `library/src/`. This is Scala 3.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `scala` language
profile: coverage counts tracked `*.scala` and `*.sc` files. The expected answers were read from
the pinned sources, not checked with the Scala compiler.

## What it checks

- **Objects and companion objects.** A class and its companion have the same name but are two
  symbols. A call to `Name.method` must reach the object.
- **Traits and base classes,** also when the parent is written with its package.
- **Overloads,** chosen by the number or type of the arguments. A call to another overload must not
  look like recursion.
- **Implicit conversions and extension methods,** where the type of the receiver decides which
  method is meant.
- **Renamed imports.**
- **Scala 3 syntax.** Objects without braces, `extension`, `inline` and `given`.

**Not covered:** which implicit argument or given the compiler picks, macros, and Java files in the
same directories, which are indexed but not checked.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language scala \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/scala/baseline-8.0.0-rc.8.json \
  --output target/scala.json
```

Pass `--sources` with clones named `spark` and `scala3` to run offline. CI checks Spark on every pull
request and leaves out Scala 3 to keep the job short.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-24/8.0.0-rc.8.json`](results/2026-12-24/8.0.0-rc.8.json) is the run with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `spark` | `scala3` |
| --- | --- | --- |
| Scala files indexed | 671 of 671 | 1,205 of 1,205 |
| Correct graph links | 6 of 11 | 3 of 12 |
| Correct symbols | 5 of 5 | 5 of 6 |
| Correct MCP answers | 3 of 3 | 2 of 3 |
| Index time, 3 builds | 3.7 to 4.5 s | 9.4 to 9.9 s |
| Peak memory | 110 to 115 MiB | 251 to 252 MiB |
| Index size | 58 MiB | 123 MiB |

The cases were chosen to test difficult code, so these shares do not describe Scala code in general.

**What goes wrong** (causes were checked with small examples)

- **A call that is the whole body of a method is not linked,** as in
  `def name: String = FileUtils.stripSourceExtension(file.name)`. With braces around the body, the
  same call is linked. This is the usual way to write short Scala methods. The wrong MCP answer for
  Scala 3 has this cause.
- **Calls without parentheses are not linked,** such as `f.isPackage`. Extension methods called on
  an object are not linked with parentheses either.
- **Overloads are mixed up.** `escapedChar(b, ch)` calls the overload with two parameters, but the
  graph shows a call to itself. `isSpecial(c)` with a `Char` is linked to the overload for code
  points. In Spark, one overload of `withScope` calls the next one. The call on line 112 has no link,
  and the one on line 133 is linked to the overload that contains it.
- **A parent written with its package is not linked,** as in `extends printing.Showable` without
  an import. With an import, it is linked.
- **A `given` is not indexed.**
- **A call to an object with the caller's own name is not linked.** `XORShiftRandom.hashSeed(s)`
  calls the companion object from inside the class `XORShiftRandom`. `CUtils.toMap` calls another
  object named `Utils` from inside an object named `Utils`. With different names, both forms are
  linked in small examples, also with a renamed import. The query `companion-object-callers` is
  still correct, because `tokensave_callers` also searches the text for calls without a link. It
  returns `setSeed` with the status `unresolved` and asks the agent to read that line.
- `reduceByKey`, which Spark reaches through an implicit conversion, is not linked. This needs the
  types of the program, so it is a limit rather than a bug.

Classes, companion objects, traits, extension methods and inline methods are all indexed, and the
other class links are correct.

**Checks that cannot fail here.** 3 of the 7 checks that a link must not exist pass only because
that form of call gets no link: 1 of 3 in Spark (`receiver-type-decides`, where the call is the
whole body) and 2 of 4 in Scala 3 (the two about `f.isPackage`). Without them, the correct links are
5 of 10 in Spark and 1 of 10 in Scala 3.

**One correction.** In the first trial, `overload-by-argument-count` for Scala 3 passed for the wrong
reason. The first `escapedChar` ends in the index on line 146, where the second one starts, so the
wrong link matched both. The case now uses line 148, which only the second one contains. The
expected answer is the same, and it fails now.

**Timings.** The 1-minute load average was 1.8 before and after the run, with 8 logical CPUs. Only
the 5 queries with a correct MCP answer are compared. In Spark, MCP was faster than `git grep` in
all 3, with medians of 4 to 6 ms against 8 ms. In Scala 3, `git grep` was faster in both, with 24 ms
against 37 and 51 ms, but its times varied between 8 and 26 ms. The `git grep` answer was smaller
for all 5. `git grep` was given the exact file and pattern to search.
