# Go corpus benchmark

The corpus pins the two Go repositories selected in
[issue #8](https://github.com/tokensave-dev/tokensave-benchmarks/issues/8):

- [kubernetes/kubernetes](https://github.com/kubernetes/kubernetes/tree/b63bb470f728d1215ebf2aa9c11c91ca3cdcd210):
  `pkg/kubelet/` and `staging/src/k8s.io/apimachinery/`, which is a separate module, with the root
  `go.mod` and `go.work`. The whole repository has about 18,400 Go files.
- [prometheus/prometheus](https://github.com/prometheus/prometheus/tree/d1b193ef81573662daefb7d03f52f08eb9f25d11),
  complete.

It uses the same runner as the [ABAP benchmark](../abap/README.md) with the `go` language profile:
coverage counts tracked `*.go` files. The expected answers were read from the pinned sources, not
checked with the Go compiler.

## What it checks

- **Package aliases.** `apierrors.IsNotFound` must lead to the package behind the alias, also in
  another module.
- **Same names in different packages.** `prompb.FromIntHistogram` and `writev2.FromIntHistogram`
  are two functions. Each caller must link to one of them.
- **Standard library.** `reflect.DeepEqual` and `errors.Is` must not link to functions in the
  repository with the same name.
- **Interfaces.** An embedded interface, a type that implements an interface without naming it in
  its declaration, and a call through an interface. `storage/noop.go` also states the tested
  implementation explicitly, with `var _ Searcher = noopQuerier{}`.
- **Build variants.** `cadvisor_linux.go` and `cadvisor_windows.go` both define `New`. Both must be
  indexed.

The issue also asks for the evidence behind interface calls. The corpus does not check it, because
the link itself is missing.

## Run it

```bash
cargo run --locked --no-default-features --features lite --bin tokensave-bench -- corpus --language go \
  --external-bin /path/to/tokensave \
  --features full --db-backend patched --extraction-mode subprocess \
  --lockfile /path/to/cli/Cargo.lock --rustc-version "1.100.1" \
  --warmup 1 --repetitions 5 --index-repetitions 3 \
  --baseline benchmarks/go/baseline-8.0.0-rc.8.json \
  --output target/go.json
```

Pass `--sources` with clones named `kubernetes` and `prometheus` to run offline. CI checks Prometheus on every
pull request and leaves out Kubernetes, a large download.

**Newer results:** [8.0.0-rc.9 on all corpora](../corpora-rc9.md), with [`baseline-8.0.0-rc.9.json`](baseline-8.0.0-rc.9.json).

## Results for 8.0.0-rc.8

[`results/2026-12-23/8.0.0-rc.8.json`](results/2026-12-23/8.0.0-rc.8.json) is the first run, with
the published Linux x86-64 build. [`baseline-8.0.0-rc.8.json`](baseline-8.0.0-rc.8.json) records
its misses. Pass it with `--baseline` to fail only on new ones.

| | `kubernetes` | `prometheus` |
| --- | --- | --- |
| Go files indexed | 1,292 of 1,292 | 784 of 784 |
| Correct graph links | 5 of 7 | 8 of 11 |
| Correct symbols | 3 of 3 | 1 of 2 |
| Correct MCP answers | 3 of 3 | 2 of 3 |
| Index time, 3 builds | 11.5 to 12.0 s | 11.0 to 11.6 s |
| Peak memory | 503 to 504 MiB | 511 to 512 MiB |
| Index size | 250 MiB | 228 MiB |

The cases were chosen to test difficult code, so these shares do not describe Go code in general.

**What goes wrong**

- **Methods declared in an interface are not indexed.** `Select` in `storage.Querier` is missing,
  so `querier.Select(...)` in the PromQL engine has no link. This one gap causes three of the
  misses: the symbol, the link, and the link that must not exist, which cannot be checked without
  its target.
- **Types are not linked to the interfaces they implement.** `noopQuerier` has no link to
  `Searcher`, and `tokensave_type_hierarchy` does not show it.
- **Standard library calls link to functions in the repository.** `reflect.DeepEqual` links to a
  copy in `third_party/`, and `errors.Is` to a method of the checkpoint manager.

Package aliases, functions with the same name in different packages, embedded interfaces and build
variants are correct.

**Timings.** The 1-minute load average was between 1.5 and 1.7 during the run, with 8 logical CPUs.
For 4 of the 5 queries that MCP answered correctly, `git grep` had the lower median time. Its
answer was smaller for all 5. `git grep` was given the exact file and pattern to search.
