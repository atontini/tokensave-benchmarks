# Java corpus benchmark

The corpus pins [apache/kafka](https://github.com/apache/kafka/tree/9d0410b774e04eec82bcb159b97581b17ffaf2c4)
and [spring-projects/spring-framework](https://github.com/spring-projects/spring-framework/tree/301377487bac66c8549065561c6571ad9446748b),
the two Java repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8#issuecomment-7679610275).
It uses the same runner as the [ABAP benchmark](../abap/README.md) with the
`java` language profile: coverage counts tracked `*.java` files, and symbol
names compare case-sensitively.

The cases exercise the Java checks in the issue:

- **Overloads.** Edges and MCP callee records are pinned to a declaration line,
  so `trimAllWhitespace(String)` and `trimAllWhitespace(CharSequence)` are
  separate targets. Each expected overload has a negative control for its
  same-named sibling.
- **Inherited methods.** A `ProducerConfig` receiver must reach
  `AbstractConfig.getInt`, not the same-named `Struct.getInt`. An anonymous
  `AbstractIterator` subclass must reach the inherited `allDone`, not
  `CleanerStats.allDone`.
- **Nested and enum members.** Methods declared after enum constants, methods in
  enum constant bodies, a nested enum and a nested static factory method.
- **Generated sources.** Kafka generates its message classes at build time.
  `FetchRequestData` and `ApiMessageType` are not tracked sources, so the index
  must not contain declarations for them.

Fixture lines are 1-based source lines of the declaration. TokenSave stores
0-based ranges that begin at leading annotations, so a pinned line matches the
node whose range contains it. MCP search and callee output reports the range
start, which can be an `@Override` line.

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language java \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --output target/java.json
```

Pass `--sources` with clones named `kafka` and `spring-framework` to run
offline. A Kafka index is 1.2 to 1.6 GB, so repeated index builds need space
for two indexes and the source copies under `TMPDIR`. A build peaks at 1.6 to
3.5 GiB RSS. Set `TMPDIR` to a disk-backed directory when `/tmp` is a small
tmpfs. The corpus is too heavy for the per-pull-request CI job.

## Correctness baseline

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with
[`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

[`baseline-core-4210d8e.json`](baseline-core-4210d8e.json) records the misses
of a `tokensave-cli` `6498278b` build with `tokensave-core` `4210d8e` patched
in. Pass it with `--baseline` to fail on new misses. Known misses can list
`missing_files` that the build leaves out by configuration: Kafka's
2.0 MB `GroupMetadataManagerTest.java` exceeds the 1 MiB `max_file_size`, and
Spring's `buildSrc/**/build/**`, `**/target/**` and `**/vendor/**` package
directories match default excludes.

## Results

[`results/2026-12-14/`](results/2026-12-14/) holds the reports of the first
run: one for a CLI build with the published `tokensave-core` 0.1.9 and one with
core main `4210d8e`. [`results/2026-12-15/`](results/2026-12-15/) holds a
rerun of the same CLI with `tokensave-core` main `18263d3` and
`tokensave-mcp` main `789b449` patched in. The summary and findings are in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8#issuecomment-7679610275).
