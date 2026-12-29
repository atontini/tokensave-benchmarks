# Release comparison

Compares a candidate TokenSave release with the previous one on pinned tasks. This page is
generated from the published records. Do not edit it. After adding a run, list its files in
[`runs.json`](runs.json) and run:

```sh
tokensave-bench agent releases --runs benchmarks/agent-pilot/runs.json > benchmarks/agent-pilot/RELEASES.md
tokensave-bench agent releases --runs benchmarks/agent-pilot/runs.json --format json > benchmarks/agent-pilot/releases.json
```

`agent run --previous-tokensave BINARY` makes the records. It runs native tools and both
releases, each with the rules text that it installs. It calls a paid model, so a person starts
it after its budget is approved. CI only builds this page from committed records and has no
login. The results are for information and never fail a check.

## Results

| Task | Model | Run | Previous | Candidate | Pairs | Passed, candidate vs previous | McNemar p | Pass result | Cost ratio | Threshold | Cost result |
|---|---|---|---|---|---:|---:|---:|---|---:|---:|---|
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | tokensave 8.0.0-rc.5 | tokensave 8.0.0-rc.7 | 20 | 15 vs 14 | 1.000 | no regression shown | 1.16 (0.98 to 1.38) | 1.32 | inconclusive |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | tokensave 8.0.0-rc.7 | tokensave 8.0.0-rc.8 | 6 | 6 vs 4 | 0.500 | no regression shown | 0.96 (0.52 to 1.75) | 1.80 | no regression shown |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | tokensave 8.0.0-rc.7 | tokensave 8.0.0-rc.8 | 20 | 20 vs 12 | 0.008 | no regression shown | 0.92 (0.76 to 1.12) | 1.32 | no regression shown |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | tokensave 8.0.0-rc.7 | tokensave 8.0.0-rc.8 | 20 | 18 vs 19 | 1.000 | no regression shown | 0.93 (0.71 to 1.21) | 1.32 | no regression shown |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | tokensave 8.0.0-rc.8 | tokensave 8.0.0-rc.9 | 1 (1 left out) | 1 vs 1 | 1.000 | no regression shown | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | tokensave 8.0.0-rc.8 | tokensave 8.0.0-rc.9 | 20 | 19 vs 19 | 1.000 | no regression shown | 0.98 (0.81 to 1.20) | 1.32 | no regression shown |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | tokensave 8.0.0-rc.8 | tokensave 8.0.0-rc.9 | 20 | 18 vs 19 | 1.000 | no regression shown | 1.08 (0.81 to 1.46) | 1.32 | inconclusive |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | tokensave 8.0.0-rc.9 | tokensave 8.0.0-rc.9 | 30 | 14 vs 14 | 1.000 | no regression shown | 0.89 (0.72 to 1.09) | 1.36 | no regression shown |

- **Cost ratio:** the candidate divided by the previous release, over all pairs, with a 95%
  interval. Below 1.00, the candidate cost less.
- **Regression** in cost: the whole interval is above 1.00 and the ratio reaches the threshold.
- **Inconclusive:** the interval includes 1.00 but also reaches the threshold, so the run cannot
  rule out a regression of that size.
- **Regression** in passes: the candidate passed less often, with an exact McNemar p below 0.05.
  With 20 pairs this needs at least 6 pairs that only the previous release passed.
- No result is corrected for the number of tasks.
- [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20): Uses published release builds. The other runs since 2026-12-21 use rc.6 with a backport of tokensave-core#113, which changes the callers this task asks for.
- [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted`: Stopped at trial 19 of 60 by the account's usage limit. Not pooled with the complete run.
- [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted`: Stopped at trial 5 of 60 by the account's usage limit. Not pooled with the complete run.
- [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d): The candidate is a test build of Core 15a4b6d that also reports 8.0.0-rc.9. The previous release is the published rc.9.

## Cost thresholds

The threshold is the smallest increase that a run finds in four of five cases. It comes from how
much the cost of the TokenSave arm with rules varied between trials of the same task and model in
the main runs. A task and model without such a run have no threshold. Release runs do not set
thresholds.

| Task | Model | Trials | Spread of log cost | Threshold with 20 pairs |
|---|---|---:|---:|---:|
| `build-lock-package-fields` | Haiku 4.5 | 20 | 0.28 | 1.29 |
| `excalidraw-json-copy-callers` | Haiku 4.5 | 20 | 0.33 | 1.36 |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | 20 | 0.04 | 1.04 |
| `gh-clone-address-callers` | Haiku 4.5 | 20 | 0.41 | 1.47 |
| `gh-clone-address-callers` | Sonnet 5.6 | 20 | 0.16 | 1.15 |
| `helix-field-impact` | Haiku 4.5 | 40 | 0.31 | 1.34 |
| `helix-home-path-callers` | Haiku 4.5 | 60 | 0.30 | 1.32 |
| `helix-home-path-callers` | Sonnet 5.6 | 60 | 0.17 | 1.17 |
| `helix-short-hex` | Haiku 4.5 | 40 | 0.28 | 1.30 |
| `helix-short-hex` | Sonnet 5.6 | 40 | 0.14 | 1.13 |
| `helix-terminal-config` | Haiku 4.5 | 20 | 0.21 | 1.22 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | 120 | 0.23 | 1.24 |
| `source-reader-callers` | Haiku 4.5 | 40 | 0.30 | 1.32 |
| `undecided-calls` | Haiku 4.5 | 32 | 0.25 | 1.26 |
| `worktree-config` | Haiku 4.5 | 20 | 0.27 | 1.28 |
| `worktree-config` | Sonnet 5.6 | 20 | 0.16 | 1.16 |
