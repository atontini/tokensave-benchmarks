# ABAP corpus benchmark

The corpus pins five public ABAP repositories to exact commits. The runner
creates a disposable checkout and TokenSave configuration for each repository.
It measures one cold index build, checks a small set of expected and excluded
graph edges, and compares answer evidence and latency for stdio MCP and
`git grep`.

Run on Linux with Python 3.11+, Git, GNU time and a full TokenSave build with
ABAP enabled. Supply the lockfile and compiler version used to build the
binary.

```bash
python3 benchmarks/abap_corpus.py \
  --binary /path/to/tokensave \
  --features full \
  --db-backend patched \
  --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock \
  --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 \
  --output target/abap.json
```

By default the runner fetches the pinned revisions. To run offline, pass
`--sources` with a directory containing clones named after the keys in
[`corpus.json`](corpus.json). Use `--only` to run a subset of those keys.
To compare releases, run the same corpus and repetitions with both binaries on
the same machine and record any differences in build configuration.

The edge checks describe the sampled relationships. They do not estimate
precision or recall for the entire corpus. Only correct responses contribute
latency samples. Byte counts cover the returned evidence text, and the token
estimate divides bytes by four. End-to-end task accuracy, model token
consumption and cost are measured by the
[agent workflow benchmark](../../scripts/agent-bench/).
