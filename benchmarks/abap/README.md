# ABAP corpus benchmark

The corpus pins five public ABAP repositories to exact commits. The runner
creates a disposable checkout and TokenSave configuration for each repository.
It measures fresh index builds, checks a small set of expected and excluded
graph edges, and compares answer evidence and latency for stdio MCP and
`git grep`. Textual assertions bind file, line, and symbol on a result line.
Call assertions match fields on individual JSON caller or callee records.

Run on Linux with Rust, Git, GNU coreutils, GNU time and a full TokenSave build with
ABAP enabled. Supply the lockfile and compiler version used to build the
binary.

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus \
  --external-bin /path/to/tokensave \
  --features full \
  --db-backend patched \
  --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock \
  --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --output target/abap.json
```

By default the runner fetches the pinned revisions. To run offline, pass
`--sources` with a directory containing clones named after the keys in
[`corpus.json`](corpus.json). Use `--only` to run a subset of those keys.
To compare releases, run the same corpus and repetitions with both binaries on
the same machine and record any differences in build configuration.

Each graph check reports endpoint node counts and any same-named targets in
other files. Graph precision and recall describe the sampled relationships.
Index trials use unindexed copies of the same checkout. The report retains the
first index measurement in `index` and every measurement in `index_trials`.
MCP and grep alternate order between trials, and successful checks supply the
latency samples. Evidence bytes count returned text and the estimate divides by
four. The [agent benchmark](../agent-pilot/RESULTS.md) measures
end-to-end task accuracy, model token consumption and cost.

## Correctness baseline

Pass `--baseline benchmarks/abap/baseline-8.0.0-rc.9.json` to fail on newly
missing indexed files, graph mismatches, or missing MCP evidence. Repository and
tool errors fail even for cases with recorded semantic misses. The baseline
pins the corpus hash, so changes to the fixtures require reviewing the baseline.
You can compare another CLI build to this baseline using the same flag.

[8.0.0-rc.9 on all corpora](../corpora-rc9.md) compares it with the older `baseline-8.0.0-rc.6.json`.

CI checks the harness with the checksum-verified rc.9 Linux archive and uploads
the result JSON as the `corpus-abap-rc9` artifact. The `corpus-regression` job
in `.github/workflows/ci.yml` has one matrix entry per language; add an entry to
check another corpus against its baseline. The job compares correctness, with timing and memory recorded
for inspection.
