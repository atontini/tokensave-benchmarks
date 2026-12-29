# Agent pilot results

Every trial record file under [`results/`](results), summarized on its own. The first table of
each section has one row per file and comparison, the second one row per file and arm. This
page is generated from the records. Do not edit it. After adding a run, list its files in
[`runs.json`](runs.json) and run:

```sh
tokensave-bench agent summary --runs benchmarks/agent-pilot/runs.json > benchmarks/agent-pilot/RESULTS.md
tokensave-bench agent summary --runs benchmarks/agent-pilot/runs.json --format json > benchmarks/agent-pilot/results.json
```

- **Runs are not pooled.** Tasks, prompts, TokenSave builds and isolation differ between runs.
  Each run's own report explains its setup and limits.
- **Isolation:** in the runs of 2026-12-20, Claude Code used the operator's real `HOME`. Later
  runs use an isolated one. The [last table](#reach-outside-the-trial) shows for which runs a leak
  of the evaluation was possible.
- **Arms:** Baseline has native tools only. TokenSave adds the TokenSave tools. Guided also
  adds the rules text that `tokensave install` writes. With skill adds a TokenSave skill to the
  tools, without the rules ([`SKILLS.md`](SKILLS.md)).

## Main runs

Ratios are the first arm divided by the second: geometric means of the paired ratios, with a
95% t interval on their logarithms. Below 1.00, the first arm used less.

- **Cost and input tokens** cover all pairs, including failures.
- **Agent time** covers only pairs in which both arms passed. The last column also counts the
  index that is built before each trial. The reports of 2026-12-20 used all trials, so their time
  ratios differ.
- **Pairs** counts the repetitions that every figure in the row uses. Repetitions left out for a
  harness error, a setup mismatch, a missing trial or different models are shown next to it.
- **Cost result** reads only the interval. Compare it with the passes.
- **Fisher** compares the pass counts, and **McNemar** uses the pairs. Both are exact and
  two-sided. No p-value is corrected for the number of runs.

| Task | Model | Run | Arms | Pairs | Passed | Fisher p | McNemar p | Cost ratio | Cost result | Input token ratio | Agent time ratio | With index preparation |
|---|---|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20) | Guided vs Baseline | 20 | 17 vs 20 | 0.231 | 0.250 | 0.53 (0.43 to 0.65) | lower | 0.37 (0.27 to 0.49) | 0.66 (0.54 to 0.81) | 0.75 (0.62 to 0.90) |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20) | Guided vs Baseline | 20 | 20 vs 12 | 0.003 | 0.008 | 0.28 (0.24 to 0.33) | lower | 0.20 (0.16 to 0.26) | 0.37 (0.31 to 0.44) | 0.42 (0.36 to 0.49) |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16) | Guided vs Baseline | 16 | 8 vs 8 | 1.000 | 1.000 | 0.88 (0.69 to 1.13) | no difference shown | 0.89 (0.69 to 1.15) | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20) | Guided vs Baseline | 20 | 19 vs 20 | 1.000 | 1.000 | 0.58 (0.50 to 0.67) | lower | 0.43 (0.33 to 0.58) | 0.67 (0.58 to 0.78) | 0.81 (0.70 to 0.94) |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20) | Guided vs Baseline | 20 | 8 vs 3 | 0.155 | 0.125 | 1.00 (0.85 to 1.18) | no difference shown | 1.07 (0.78 to 1.47) | n/a | n/a |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20) | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 0.67 (0.59 to 0.76) | lower | 0.93 (0.84 to 1.04) | 0.75 (0.71 to 0.79) | 1.10 (1.02 to 1.20) |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20) | Guided vs Baseline | 20 | 6 vs 4 | 0.716 | 0.688 | 1.01 (0.88 to 1.17) | no difference shown | 1.17 (0.98 to 1.41) | n/a | n/a |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20) | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 1.10 (1.03 to 1.19) | higher | 1.56 (1.40 to 1.74) | 1.05 (0.97 to 1.14) | 1.25 (1.15 to 1.36) |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20) | Guided vs Baseline | 20 | 16 vs 18 | 0.661 | 0.688 | 1.06 (0.89 to 1.26) | no difference shown | 1.16 (0.89 to 1.52) | 1.08 (0.90 to 1.30) | 1.11 (0.92 to 1.33) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | TokenSave vs Baseline | 20 | 19 vs 20 | 1.000 | 1.000 | 0.50 (0.42 to 0.61) | lower | 0.28 (0.21 to 0.38) | 0.46 (0.37 to 0.57) | 0.56 (0.46 to 0.68) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | With skill vs Baseline | 20 | 18 vs 20 | 0.487 | 0.500 | 0.49 (0.40 to 0.60) | lower | 0.29 (0.21 to 0.40) | 0.50 (0.41 to 0.61) | 0.60 (0.50 to 0.72) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | With skill vs TokenSave | 20 | 18 vs 19 | 1.000 | 1.000 | 0.98 (0.76 to 1.25) | no difference shown | 1.02 (0.67 to 1.55) | 1.18 (0.85 to 1.64) | 1.15 (0.87 to 1.52) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Guided vs Baseline | 20 | 15 vs 20 | 0.047 | 0.062 | 0.60 (0.49 to 0.72) | lower | 0.36 (0.27 to 0.46) | 0.75 (0.62 to 0.92) | 0.94 (0.78 to 1.13) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Previous release vs Baseline | 20 | 14 vs 20 | 0.020 | 0.031 | 0.51 (0.45 to 0.59) | lower | 0.30 (0.25 to 0.37) | 0.66 (0.52 to 0.84) | 0.84 (0.68 to 1.03) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Guided vs Previous release | 20 | 15 vs 14 | 1.000 | 1.000 | 1.16 (0.98 to 1.38) | no difference shown | 1.19 (0.90 to 1.57) | 1.19 (0.74 to 1.91) | 1.11 (0.77 to 1.61) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 0.48 (0.42 to 0.55) | lower | 0.33 (0.26 to 0.43) | 0.49 (0.43 to 0.56) | 0.58 (0.51 to 0.65) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Previous release vs Baseline | 20 | 12 vs 20 | 0.003 | 0.008 | 0.52 (0.42 to 0.64) | lower | 0.32 (0.25 to 0.43) | 0.78 (0.66 to 0.92) | 0.88 (0.75 to 1.02) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Guided vs Previous release | 20 | 20 vs 12 | 0.003 | 0.008 | 0.92 (0.76 to 1.12) | no difference shown | 1.03 (0.75 to 1.42) | 0.67 (0.54 to 0.83) | 0.71 (0.59 to 0.85) |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Guided vs Baseline | 20 | 18 vs 16 | 0.661 | 0.688 | 0.28 (0.25 to 0.33) | lower | 0.20 (0.16 to 0.26) | 0.35 (0.30 to 0.41) | 0.41 (0.35 to 0.47) |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Previous release vs Baseline | 20 | 19 vs 16 | 0.342 | 0.375 | 0.31 (0.24 to 0.39) | lower | 0.21 (0.15 to 0.31) | 0.41 (0.33 to 0.53) | 0.46 (0.37 to 0.57) |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Guided vs Previous release | 20 | 18 vs 19 | 1.000 | 1.000 | 0.93 (0.71 to 1.21) | no difference shown | 0.95 (0.64 to 1.40) | 1.02 (0.80 to 1.30) | 1.04 (0.84 to 1.28) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8) | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 0.52 (0.43 to 0.63) | lower | 0.34 (0.24 to 0.49) | 0.52 (0.42 to 0.65) | 0.61 (0.50 to 0.75) |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8) | Guided vs Baseline | 20 | 20 vs 7 | <0.001 | <0.001 | 0.28 (0.24 to 0.34) | lower | 0.20 (0.16 to 0.25) | 0.41 (0.27 to 0.61) | 0.46 (0.32 to 0.66) |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8) | Guided vs Baseline | 16 | 9 vs 10 | 1.000 | 1.000 | 0.75 (0.58 to 0.97) | lower | 0.80 (0.57 to 1.12) | 0.92 (0.75 to 1.14) | 0.96 (0.78 to 1.18) |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8) | Guided vs Baseline | 20 | 3 vs 5 | 0.695 | 0.727 | 0.95 (0.77 to 1.16) | no difference shown | 1.31 (0.88 to 1.93) | n/a | n/a |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8) | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 1.14 (1.01 to 1.28) | higher | 1.70 (1.45 to 1.99) | 1.12 (0.99 to 1.28) | 1.24 (1.10 to 1.40) |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8) | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 0.63 (0.58 to 0.69) | lower | 1.03 (0.97 to 1.10) | 0.73 (0.69 to 0.77) | 0.98 (0.93 to 1.03) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Guided vs Baseline | 20 | 19 vs 19 | 1.000 | 1.000 | 0.46 (0.40 to 0.53) | lower | 0.32 (0.24 to 0.41) | 0.48 (0.40 to 0.57) | 0.56 (0.48 to 0.66) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Previous release vs Baseline | 20 | 19 vs 19 | 1.000 | 1.000 | 0.47 (0.40 to 0.56) | lower | 0.30 (0.23 to 0.40) | 0.48 (0.40 to 0.59) | 0.56 (0.47 to 0.68) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Guided vs Previous release | 20 | 19 vs 19 | 1.000 | 1.000 | 0.98 (0.81 to 1.20) | no difference shown | 1.05 (0.75 to 1.46) | 1.00 (0.84 to 1.20) | 1.00 (0.86 to 1.17) |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Guided vs Baseline | 20 | 18 vs 14 | 0.235 | 0.289 | 0.31 (0.25 to 0.40) | lower | 0.21 (0.15 to 0.29) | 0.45 (0.36 to 0.57) | 0.51 (0.42 to 0.63) |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Previous release vs Baseline | 20 | 19 vs 14 | 0.091 | 0.062 | 0.29 (0.24 to 0.35) | lower | 0.18 (0.13 to 0.24) | 0.39 (0.31 to 0.50) | 0.45 (0.36 to 0.56) |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Guided vs Previous release | 20 | 18 vs 19 | 1.000 | 1.000 | 1.08 (0.81 to 1.46) | no difference shown | 1.17 (0.77 to 1.77) | 0.96 (0.75 to 1.24) | 0.97 (0.78 to 1.21) |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9) | Guided vs Baseline | 20 | 9 vs 8 | 1.000 | 1.000 | 0.99 (0.83 to 1.18) | no difference shown | 1.08 (0.76 to 1.54) | n/a | n/a |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9) | Guided vs Baseline | 20 | 10 vs 17 | 0.041 | 0.065 | 1.02 (0.88 to 1.18) | no difference shown | 1.13 (0.87 to 1.46) | 1.02 (0.83 to 1.27) | 1.04 (0.84 to 1.29) |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | TokenSave vs Baseline | 20 | 2 vs 5 | 0.407 | 0.453 | 1.06 (0.87 to 1.29) | no difference shown | 1.09 (0.93 to 1.27) | n/a | n/a |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | Guided vs Baseline | 20 | 4 vs 5 | 1.000 | 1.000 | 0.99 (0.83 to 1.19) | no difference shown | 1.31 (1.13 to 1.51) | n/a | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9) | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 0.62 (0.53 to 0.73) | lower | 0.69 (0.54 to 0.87) | 1.12 (0.99 to 1.28) | 1.20 (1.06 to 1.36) |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9) | Guided vs Baseline | 20 | 20 vs 19 | 1.000 | 1.000 | 0.93 (0.82 to 1.06) | no difference shown | 1.09 (0.93 to 1.28) | 1.08 (0.97 to 1.20) | 1.23 (1.11 to 1.37) |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9) | Guided vs Baseline | 20 | 6 vs 13 | 0.056 | 0.039 | 0.28 (0.23 to 0.35) | lower | 0.20 (0.15 to 0.28) | 0.48 (0.33 to 0.68) | 0.64 (0.51 to 0.80) |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Guided vs Baseline | 30 | 14 vs 16 | 0.797 | 0.774 | 0.36 (0.30 to 0.43) | lower | 0.34 (0.24 to 0.47) | 0.43 (0.33 to 0.58) | 0.59 (0.44 to 0.77) |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Previous release vs Baseline | 30 | 14 vs 16 | 0.797 | 0.754 | 0.41 (0.32 to 0.52) | lower | 0.40 (0.27 to 0.59) | 0.53 (0.38 to 0.75) | 0.73 (0.54 to 0.99) |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Guided vs Previous release | 30 | 14 vs 14 | 1.000 | 1.000 | 0.89 (0.72 to 1.09) | no difference shown | 0.84 (0.61 to 1.14) | 0.81 (0.40 to 1.65) | 0.85 (0.48 to 1.50) |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9) | Guided vs Baseline | 20 | 14 vs 17 | 0.451 | 0.508 | 1.01 (0.90 to 1.12) | no difference shown | 1.05 (0.92 to 1.19) | 0.96 (0.83 to 1.12) | 0.99 (0.85 to 1.15) |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9) | Guided vs Baseline | 40 | 25 vs 34 | 0.041 | 0.064 | 1.13 (1.01 to 1.26) | higher | 1.35 (1.13 to 1.61) | 1.01 (0.87 to 1.17) | 1.03 (0.89 to 1.19) |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | Candidate rules vs Guided | 40 | 23 vs 32 | 0.053 | 0.093 | 0.94 (0.85 to 1.03) | no difference shown | 0.94 (0.79 to 1.11) | 0.95 (0.85 to 1.06) | 0.95 (0.85 to 1.06) |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9) | Guided vs Baseline | 20 | 20 vs 9 | <0.001 | <0.001 | 0.37 (0.27 to 0.50) | lower | 0.30 (0.20 to 0.45) | 0.40 (0.33 to 0.49) | 0.44 (0.36 to 0.53) |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 1.35 (1.25 to 1.45) | higher | 1.28 (1.15 to 1.43) | 0.82 (0.77 to 0.87) | 0.93 (0.88 to 0.99) |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 1.13 (1.02 to 1.26) | higher | 1.80 (1.62 to 2.00) | 1.12 (1.03 to 1.20) | 1.67 (1.58 to 1.78) |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) | Guided vs Baseline | 20 | 20 vs 20 | 1.000 | 1.000 | 0.58 (0.55 to 0.61) | lower | 1.02 (0.95 to 1.09) | 0.73 (0.70 to 0.77) | 0.96 (0.92 to 1.00) |

### Main runs: outcomes and metrics per arm

| Task | Model | Run | Arm | Passed | Outcomes | Used TokenSave | Estimated cost | Cost per pass | Median input tokens | Median turns | Median native retrieval calls | Median agent seconds, passed |
|---|---|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20) | Baseline | 20 of 20 | 20 `pass` | n/a | $2.017 | $0.101 | 270,785 | 15.5 | 14.5 | 41.0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20) | Guided | 17 of 20 | 17 `pass`, 3 `wrong_answer` | 20 of 20 | $1.060 | $0.062 | 100,870 | 7.0 | 0.0 | 28.3 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20) | Baseline | 12 of 20 | 4 `agent_failed`, 3 `malformed_answer`, 12 `pass`, 1 `wrong_answer` | n/a | $3.497 | $0.291 | 614,451 | 29.5 | 28.5 | 67.9 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $1.014 | $0.051 | 107,862 | 12.5 | 0.0 | 24.7 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16) | Baseline | 8 of 16 | 3 `agent_failed`, 5 `check_failed`, 8 `pass` | n/a | $4.974 | $0.622 | 1,354,360 | 31.0 | 28.0 | 81.3 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16) | Guided | 8 of 16 | 2 `agent_failed`, 5 `check_failed`, 1 `grader_compile_failed`, 8 `pass` | 11 of 16 | $4.274 | $0.534 | 1,113,202 | 33.0 | 15.0 | 98.8 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20) | Baseline | 20 of 20 | 20 `pass` | n/a | $1.691 | $0.085 | 240,230 | 14.0 | 13.0 | 33.5 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20) | Guided | 19 of 20 | 19 `pass`, 1 `wrong_answer` | 20 of 20 | $0.975 | $0.051 | 114,427 | 8.0 | 0.0 | 23.4 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20) | Baseline | 3 of 20 | 3 `pass`, 17 `wrong_answer` | n/a | $3.610 | $1.203 | 525,076 | 22.5 | 21.5 | 76.8 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20) | Guided | 8 of 20 | 1 `agent_failed`, 8 `pass`, 11 `wrong_answer` | 20 of 20 | $3.576 | $0.447 | 601,482 | 33.0 | 4.5 | 89.9 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20) | Baseline | 20 of 20 | 20 `pass` | n/a | $1.313 | $0.066 | 40,902 | 7.0 | 6.0 | 12.8 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $0.884 | $0.044 | 34,845 | 4.0 | 0.0 | 9.6 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20) | Baseline | 4 of 20 | 16 `check_failed`, 4 `pass` | n/a | $3.317 | $0.829 | 454,451 | 16.0 | 11.0 | 104.8 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20) | Guided | 6 of 20 | 14 `check_failed`, 6 `pass` | 12 of 20 | $3.313 | $0.552 | 491,354 | 17.5 | 11.0 | 97.1 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20) | Baseline | 20 of 20 | 20 `pass` | n/a | $2.247 | $0.112 | 53,174 | 13.0 | 7.0 | 32.3 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $2.483 | $0.124 | 90,803 | 15.0 | 6.0 | 32.9 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20) | Baseline | 18 of 20 | 18 `pass`, 2 `wrong_answer` | n/a | $2.585 | $0.144 | 357,952 | 18.5 | 17.5 | 63.6 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20) | Guided | 16 of 20 | 16 `pass`, 4 `wrong_answer` | 12 of 20 | $2.798 | $0.175 | 422,549 | 21.5 | 12.0 | 78.0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | Baseline | 20 of 20 | 20 `pass` | n/a | $1.916 | $0.096 | 274,614 | 15.0 | 14.0 | 39.2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | TokenSave | 19 of 20 | 19 `pass`, 1 `wrong_answer` | 19 of 20 | $0.974 | $0.051 | 68,330 | 5.0 | 1.0 | 17.6 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | With skill | 18 of 20 | 18 `pass`, 2 `wrong_answer` | 20 of 20 | $0.967 | $0.054 | 75,190 | 5.5 | 2.0 | 19.3 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Baseline | 20 of 20 | 20 `pass` | n/a | $1.764 | $0.088 | 270,302 | 15.0 | 14.0 | 41.9 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Guided | 15 of 20 | 15 `pass`, 5 `wrong_answer` | 20 of 20 | $1.122 | $0.075 | 95,758 | 7.5 | 0.0 | 28.0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | Previous release | 14 of 20 | 14 `pass`, 6 `wrong_answer` | 20 of 20 | $0.931 | $0.067 | 85,964 | 6.0 | 0.0 | 25.5 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Baseline | 20 of 20 | 20 `pass` | n/a | $1.758 | $0.088 | 255,126 | 15.0 | 14.0 | 38.1 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $0.852 | $0.043 | 88,870 | 6.0 | 0.0 | 19.3 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | Previous release | 12 of 20 | 12 `pass`, 8 `wrong_answer` | 20 of 20 | $0.961 | $0.080 | 86,994 | 7.0 | 0.0 | 28.6 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Baseline | 16 of 20 | 3 `agent_failed`, 1 `malformed_answer`, 16 `pass` | n/a | $3.498 | $0.219 | 614,427 | 31.0 | 30.0 | 64.2 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Guided | 18 of 20 | 2 `malformed_answer`, 18 `pass` | 20 of 20 | $1.021 | $0.057 | 120,530 | 13.5 | 0.0 | 24.2 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | Previous release | 19 of 20 | 1 `agent_failed`, 19 `pass` | 20 of 20 | $1.208 | $0.064 | 121,709 | 14.0 | 0.0 | 25.2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8) | Baseline | 20 of 20 | 20 `pass` | n/a | $1.826 | $0.091 | 273,240 | 14.5 | 13.5 | 42.6 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $0.973 | $0.049 | 88,454 | 7.5 | 0.0 | 24.2 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8) | Baseline | 7 of 20 | 6 `agent_failed`, 3 `malformed_answer`, 7 `pass`, 4 `wrong_answer` | n/a | $3.709 | $0.530 | 703,400 | 29.5 | 28.5 | 70.5 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $1.091 | $0.055 | 125,980 | 15.5 | 0.0 | 26.6 |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8) | Baseline | 10 of 16 | 1 `agent_failed`, 5 `check_failed`, 10 `pass` | n/a | $4.534 | $0.453 | 1,190,328 | 26.5 | 23.5 | 95.9 |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8) | Guided | 9 of 16 | 3 `agent_failed`, 4 `check_failed`, 9 `pass` | 16 of 16 | $3.377 | $0.375 | 877,932 | 29.5 | 18.0 | 83.7 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8) | Baseline | 5 of 20 | 14 `check_failed`, 1 `grader_compile_failed`, 5 `pass` | n/a | $3.236 | $0.647 | 392,582 | 14.0 | 9.0 | 114.0 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8) | Guided | 3 of 20 | 16 `check_failed`, 1 `grader_compile_failed`, 3 `pass` | 20 of 20 | $3.133 | $1.044 | 545,123 | 20.5 | 14.0 | 122.1 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8) | Baseline | 20 of 20 | 20 `pass` | n/a | $2.132 | $0.107 | 48,362 | 12.0 | 6.0 | 31.3 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $2.424 | $0.121 | 86,006 | 13.5 | 5.0 | 34.0 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8) | Baseline | 20 of 20 | 20 `pass` | n/a | $1.272 | $0.064 | 33,750 | 7.0 | 6.0 | 13.7 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $0.817 | $0.041 | 34,766 | 4.0 | 0.0 | 9.5 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Baseline | 19 of 20 | 19 `pass`, 1 `wrong_answer` | n/a | $1.820 | $0.096 | 278,149 | 15.0 | 14.0 | 40.9 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Guided | 19 of 20 | 19 `pass`, 1 `wrong_answer` | 20 of 20 | $0.840 | $0.044 | 85,908 | 6.5 | 0.0 | 19.4 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | Previous release | 19 of 20 | 19 `pass`, 1 `wrong_answer` | 20 of 20 | $0.862 | $0.045 | 88,502 | 6.0 | 0.0 | 20.0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Baseline | 14 of 20 | 4 `agent_failed`, 2 `malformed_answer`, 14 `pass` | n/a | $3.465 | $0.248 | 665,546 | 30.0 | 29.0 | 67.0 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Guided | 18 of 20 | 1 `malformed_answer`, 18 `pass`, 1 `wrong_answer` | 20 of 20 | $1.195 | $0.066 | 115,212 | 13.5 | 0.0 | 24.6 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | Previous release | 19 of 20 | 1 `malformed_answer`, 19 `pass` | 20 of 20 | $1.052 | $0.055 | 126,414 | 14.5 | 0.0 | 27.9 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9) | Baseline | 8 of 20 | 8 `pass`, 12 `wrong_answer` | n/a | $3.761 | $0.470 | 691,640 | 24.0 | 23.0 | 86.6 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9) | Guided | 9 of 20 | 3 `agent_failed`, 9 `pass`, 8 `wrong_answer` | 20 of 20 | $3.768 | $0.419 | 712,368 | 30.5 | 8.5 | 94.6 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9) | Baseline | 17 of 20 | 1 `agent_failed`, 17 `pass`, 2 `wrong_answer` | n/a | $2.894 | $0.170 | 406,256 | 19.5 | 18.5 | 74.4 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9) | Guided | 10 of 20 | 10 `pass`, 10 `wrong_answer` | 19 of 20 | $2.874 | $0.287 | 523,190 | 24.0 | 13.0 | 80.0 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | Baseline | 5 of 20 | 14 `check_failed`, 1 `grader_compile_failed`, 5 `pass` | n/a | $1.086 | $0.217 | 49,821 | 5.0 | 3.0 | 35.8 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | TokenSave | 2 of 20 | 17 `check_failed`, 1 `grader_compile_failed`, 2 `pass` | 0 of 20 | $1.128 | $0.564 | 49,050 | 3.5 | 1.5 | 55.0 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | Guided | 4 of 20 | 15 `check_failed`, 1 `grader_compile_failed`, 4 `pass` | 17 of 20 | $1.076 | $0.269 | 57,745 | 4.0 | 1.0 | 40.0 |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9) | Baseline | 20 of 20 | 20 `pass` | n/a | $4.544 | $0.227 | 670,930 | 15.5 | 13.0 | 54.2 |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $2.822 | $0.141 | 473,948 | 21.0 | 8.0 | 59.5 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9) | Baseline | 19 of 20 | 1 `check_failed`, 19 `pass` | n/a | $3.486 | $0.183 | 171,322 | 13.5 | 9.0 | 33.4 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $3.230 | $0.161 | 181,364 | 16.5 | 2.0 | 33.8 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9) | Baseline | 13 of 20 | 13 `pass`, 7 `wrong_answer` | n/a | $3.152 | $0.242 | 626,293 | 29.5 | 28.5 | 72.0 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9) | Guided | 6 of 20 | 6 `pass`, 14 `wrong_answer` | 20 of 20 | $0.949 | $0.158 | 107,609 | 8.0 | 0.0 | 26.5 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Baseline | 16 of 30 | 16 `pass`, 14 `wrong_answer` | n/a | $3.994 | $0.250 | 368,855 | 25.0 | 24.0 | 55.4 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Guided | 14 of 30 | 14 `pass`, 16 `wrong_answer` | 30 of 30 | $1.369 | $0.098 | 107,672 | 8.0 | 0.0 | 25.2 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | Previous release | 14 of 30 | 14 `pass`, 16 `wrong_answer` | 30 of 30 | $1.724 | $0.123 | 119,688 | 9.5 | 0.0 | 27.5 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9) | Baseline | 17 of 20 | 3 `grader_compile_failed`, 17 `pass` | n/a | $6.431 | $0.378 | 1,392,376 | 40.0 | 29.5 | 139.3 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9) | Guided | 14 of 20 | 3 `check_failed`, 3 `grader_compile_failed`, 14 `pass` | 20 of 20 | $6.543 | $0.467 | 1,443,844 | 42.5 | 27.5 | 138.6 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9) | Baseline | 34 of 40 | 34 `pass`, 6 `wrong_answer` | n/a | $5.519 | $0.162 | 440,814 | 20.0 | 19.0 | 77.4 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9) | Guided | 25 of 40 | 25 `pass`, 15 `wrong_answer` | 40 of 40 | $6.211 | $0.248 | 563,274 | 25.0 | 14.0 | 83.1 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | Guided | 32 of 40 | 32 `pass`, 8 `wrong_answer` | 40 of 40 | $6.406 | $0.200 | 635,850 | 27.0 | 12.0 | 80.9 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | Candidate rules | 23 of 40 | 23 `pass`, 17 `wrong_answer` | 40 of 40 | $5.976 | $0.260 | 523,170 | 24.0 | 9.0 | 73.5 |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9) | Baseline | 9 of 20 | 9 `pass`, 11 `wrong_answer` | n/a | $2.744 | $0.305 | 435,672 | 17.0 | 16.0 | 47.7 |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $0.977 | $0.049 | 81,813 | 6.0 | 0.0 | 19.4 |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | Baseline | 20 of 20 | 20 `pass` | n/a | $0.831 | $0.042 | 29,318 | 8.0 | 7.0 | 15.4 |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $1.108 | $0.055 | 38,526 | 4.0 | 0.0 | 12.0 |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) | Baseline | 20 of 20 | 20 `pass` | n/a | $1.028 | $0.051 | 33,060 | 4.0 | 3.0 | 12.3 |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $1.165 | $0.058 | 61,060 | 5.0 | 1.0 | 13.2 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) | Baseline | 20 of 20 | 20 `pass` | n/a | $1.353 | $0.068 | 33,982 | 7.0 | 6.0 | 14.5 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) | Guided | 20 of 20 | 20 `pass` | 20 of 20 | $0.782 | $0.039 | 34,543 | 4.0 | 0.0 | 10.6 |

## Pilots

Too few trials for most questions. The columns are the same.

| Task | Model | Run | Arms | Pairs | Passed | Fisher p | McNemar p | Cost ratio | Cost result | Input token ratio | Agent time ratio | With index preparation |
|---|---|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | TokenSave vs Baseline | 3 | 3 vs 3 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | Guided vs Baseline | 3 | 3 vs 3 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | TokenSave vs Baseline | 2 | 2 vs 2 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | Guided vs Baseline | 2 | 2 vs 2 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | TokenSave vs Baseline | 5 | 3 vs 4 | 1.000 | 1.000 | 0.79 (0.33 to 1.92) | no difference shown | 0.67 (0.18 to 2.41) | n/a | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | Guided vs Baseline | 5 | 5 vs 4 | 1.000 | 1.000 | 0.37 (0.19 to 0.72) | lower | 0.27 (0.08 to 0.87) | n/a | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | Candidate rules vs Guided | 5 | 3 vs 1 | 0.524 | 0.500 | 0.93 (0.44 to 1.97) | no difference shown | 1.07 (0.43 to 2.65) | n/a | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs` | TokenSave vs Baseline | 5 | 3 vs 3 | 1.000 | 1.000 | 0.98 (0.60 to 1.59) | no difference shown | 0.97 (0.40 to 2.35) | n/a | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | TokenSave vs Baseline | 5 | 2 vs 2 | 1.000 | 1.000 | 1.33 (0.63 to 2.83) | no difference shown | 1.51 (0.61 to 3.76) | n/a | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | Guided vs Baseline | 5 | 4 vs 2 | 0.524 | 0.625 | 1.06 (0.59 to 1.88) | no difference shown | 1.13 (0.53 to 2.43) | n/a | n/a |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-20](results/2026-12-20) | TokenSave vs Baseline | 3 | 2 vs 0 | 0.400 | 0.500 | n/a | n/a | n/a | n/a | n/a |
| `instructions-guide-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page` | Split instructions vs One instruction file | 5 | 5 vs 5 | 1.000 | 1.000 | 0.88 (0.72 to 1.08) | no difference shown | 0.92 (0.66 to 1.29) | 1.06 (0.81 to 1.39) | 1.06 (0.81 to 1.39) |
| `instructions-issue-triage` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage` | Split instructions vs One instruction file | 5 | 5 vs 5 | 1.000 | 1.000 | 0.59 (0.44 to 0.81) | lower | 0.67 (0.36 to 1.25) | 1.16 (0.91 to 1.48) | 1.16 (0.91 to 1.48) |
| `instructions-module` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `module` | Split instructions vs One instruction file | 5 | 5 vs 5 | 1.000 | 1.000 | 0.48 (0.41 to 0.55) | lower | 0.63 (0.39 to 1.03) | 1.13 (0.69 to 1.84) | 1.13 (0.69 to 1.84) |
| `instructions-release-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page` | Split instructions vs One instruction file | 4 (1 left out) | 4 vs 4 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Guided vs Baseline | 6 (1 left out) | 6 vs 5 | 1.000 | 1.000 | 0.49 (0.26 to 0.92) | lower | 0.38 (0.15 to 0.98) | 0.65 (0.32 to 1.35) | 0.76 (0.40 to 1.46) |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Previous release vs Baseline | 6 (1 left out) | 4 vs 5 | 1.000 | 1.000 | 0.51 (0.32 to 0.84) | lower | 0.33 (0.16 to 0.70) | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Guided vs Previous release | 6 | 6 vs 4 | 0.455 | 0.500 | 0.96 (0.52 to 1.75) | no difference shown | 1.16 (0.48 to 2.78) | n/a | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted` | Guided vs Baseline | 12 (1 left out) | 2 vs 4 | 0.640 | 0.625 | 0.92 (0.78 to 1.09) | no difference shown | 1.20 (1.01 to 1.43) | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Guided vs Baseline | 1 (1 left out) | 1 vs 1 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Previous release vs Baseline | 1 (1 left out) | 1 vs 1 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Guided vs Previous release | 1 (1 left out) | 1 vs 1 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns` | Guided vs Baseline | 1 | 1 vs 0 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated) | Split instructions vs One instruction file | 5 | 5 vs 5 | 1.000 | 1.000 | 0.42 (0.35 to 0.51) | lower | 0.46 (0.45 to 0.47) | 1.00 (0.65 to 1.53) | 1.00 (0.65 to 1.53) |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped` | Guided vs Baseline | 5 (1 left out) | 5 vs 5 | 1.000 | 1.000 | 1.08 (0.96 to 1.22) | no difference shown | 1.32 (0.98 to 1.79) | 1.15 (0.95 to 1.38) | 1.33 (1.11 to 1.58) |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped` | Guided vs Baseline | 3 (1 left out) | 2 vs 3 | 1.000 | 1.000 | n/a | n/a | n/a | n/a | n/a |

### Pilots: outcomes and metrics per arm

| Task | Model | Run | Arm | Passed | Outcomes | Used TokenSave | Estimated cost | Cost per pass | Median input tokens | Median turns | Median native retrieval calls | Median agent seconds, passed |
|---|---|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | Baseline | 3 of 3 | 3 `pass` | n/a | $0.666 | $0.222 | 647,050 | 15.0 | 13.0 | 47.0 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | TokenSave | 3 of 3 | 3 `pass` | 1 of 3 | $0.546 | $0.182 | 567,266 | 18.0 | 14.0 | 71.6 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | Guided | 3 of 3 | 3 `pass` | 2 of 3 | $0.578 | $0.193 | 934,773 | 23.0 | 19.0 | 56.0 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | Baseline | 2 of 2 | 2 `pass` | n/a | $0.386 | $0.193 | 587,133 | 13.0 | 10.5 | 42.6 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | TokenSave | 2 of 2 | 2 `pass` | 0 of 2 | $0.404 | $0.202 | 798,326 | 18.0 | 16.0 | 57.8 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | Guided | 2 of 2 | 2 `pass` | 2 of 2 | $0.275 | $0.138 | 507,780 | 19.5 | 4.5 | 52.1 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | Baseline | 4 of 5 | 1 `agent_failed`, 4 `pass` | n/a | $0.863 | $0.216 | 685,564 | 29.0 | 28.0 | 57.2 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | TokenSave | 3 of 5 | 1 `agent_failed`, 1 `malformed_answer`, 3 `pass` | 1 of 5 | $0.770 | $0.257 | 514,905 | 29.0 | 28.0 | 57.4 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | Guided | 5 of 5 | 5 `pass` | 5 of 5 | $0.340 | $0.068 | 114,770 | 14.0 | 0.0 | 27.9 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | Guided | 1 of 5 | 4 `check_failed`, 1 `pass` | 4 of 5 | $0.998 | $0.998 | 640,011 | 16.0 | 8.0 | 69.6 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | Candidate rules | 3 of 5 | 2 `check_failed`, 3 `pass` | 5 of 5 | $0.932 | $0.311 | 581,204 | 24.0 | 8.0 | 87.3 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs` | Baseline | 3 of 5 | 3 `pass`, 2 `wrong_answer` | n/a | $0.798 | $0.266 | 591,790 | 29.0 | 28.0 | 60.9 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs` | TokenSave | 3 of 5 | 1 `agent_failed`, 3 `pass`, 1 `wrong_answer` | 1 of 5 | $0.815 | $0.272 | 487,977 | 33.0 | 32.0 | 54.9 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | Baseline | 2 of 5 | 3 `check_failed`, 2 `pass` | n/a | $1.362 | $0.681 | 1,127,157 | 25.0 | 22.0 | 119.3 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | TokenSave | 2 of 5 | 2 `agent_failed`, 1 `check_failed`, 2 `pass` | 0 of 5 | $1.707 | $0.853 | 1,810,489 | 35.0 | 32.0 | 96.4 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | Guided | 4 of 5 | 1 `check_failed`, 4 `pass` | 1 of 5 | $1.293 | $0.323 | 985,601 | 30.0 | 26.0 | 78.1 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-20](results/2026-12-20) | Baseline | 0 of 3 | 2 `check_failed`, 1 `grader_compile_failed` | n/a | $0.179 | n/a | 35,233 | 3.0 | 1.0 | n/a |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-20](results/2026-12-20) | TokenSave | 2 of 3 | 1 `check_failed`, 2 `pass` | 0 of 3 | $0.154 | $0.077 | 41,138 | 3.0 | 1.0 | 31.3 |
| `instructions-guide-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page` | One instruction file | 5 of 5 | 5 `pass` | n/a | $0.653 | $0.131 | 326,337 | 10.0 | 7.0 | 42.3 |
| `instructions-guide-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page` | Split instructions | 5 of 5 | 5 `pass` | n/a | $0.576 | $0.115 | 293,099 | 12.0 | 9.0 | 44.9 |
| `instructions-issue-triage` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage` | One instruction file | 5 of 5 | 5 `pass` | n/a | $0.276 | $0.055 | 51,768 | 2.0 | 0.0 | 19.8 |
| `instructions-issue-triage` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage` | Split instructions | 5 of 5 | 5 `pass` | n/a | $0.168 | $0.034 | 25,901 | 2.0 | 0.0 | 24.9 |
| `instructions-module` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `module` | One instruction file | 5 of 5 | 5 `pass` | n/a | $0.248 | $0.050 | 50,825 | 2.0 | 0.0 | 9.0 |
| `instructions-module` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `module` | Split instructions | 5 of 5 | 5 `pass` | n/a | $0.119 | $0.024 | 24,764 | 2.0 | 0.0 | 11.4 |
| `instructions-release-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page` | One instruction file | 5 of 5 | 5 `pass` | n/a | $0.484 | $0.097 | 235,138 | 8.0 | 6.0 | 23.1 |
| `instructions-release-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page` | Split instructions | 4 of 5 | 1 `mcp_treatment_mismatch`, 4 `pass` | n/a | $0.209 | $0.052 | 75,551 | 6.0 | 4.0 | 19.2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Baseline | 5 of 6 | 1 `agent_failed`, 5 `pass`, 1 `harness_error` (not counted) | n/a | $0.604 | $0.121 | 224,644 | 13.0 | 12.0 | 34.0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Guided | 6 of 6 | 6 `pass` | 6 of 6 | $0.276 | $0.046 | 111,642 | 8.0 | 0.0 | 22.6 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | Previous release | 4 of 6 | 4 `pass`, 2 `wrong_answer` | 6 of 6 | $0.295 | $0.074 | 95,528 | 7.5 | 0.0 | 27.3 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted` | Baseline | 4 of 13 | 9 `check_failed`, 4 `pass` | n/a | $2.286 | $0.571 | 427,853 | 15.0 | 9.0 | 117.1 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted` | Guided | 2 of 12 | 10 `check_failed`, 2 `pass`, 1 `harness_error` (not counted) | 12 of 12 | $1.954 | $0.977 | 512,306 | 21.0 | 14.0 | 107.6 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.106 | $0.106 | 357,362 | 17.0 | 16.0 | 50.5 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Guided | 1 of 2 | 1 `pass`, 1 `wrong_answer` | 2 of 2 | $0.085 | $0.085 | 77,809 | 6.5 | 0.0 | 22.1 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | Previous release | 1 of 1 | 1 `pass`, 1 `harness_error` (not counted) | 1 of 1 | $0.037 | $0.037 | 51,903 | 4.0 | 0.0 | 20.0 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns` | Baseline | 0 of 1 | 1 `wrong_answer` | n/a | $0.106 | n/a | 218,267 | 11.0 | 10.0 | n/a |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.138 | $0.138 | 384,244 | 28.0 | 4.0 | 58.6 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9), `interrupted` | Baseline | 0 of 0 | 1 `harness_error` (not counted) | n/a | n/a | n/a | n/a | n/a | n/a | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated) | One instruction file | 5 of 5 | 5 `pass` | n/a | $0.245 | $0.049 | 50,036 | 2.0 | 0.0 | 9.6 |
| `instructions-module` | Haiku 4.5 | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated) | Split instructions | 5 of 5 | 5 `pass` | n/a | $0.104 | $0.021 | 23,016 | 2.0 | 0.0 | 9.5 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped` | Baseline | 5 of 5 | 5 `pass`, 1 `harness_error` (not counted) | n/a | $0.816 | $0.163 | 159,578 | 13.0 | 9.0 | 32.4 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped` | Guided | 6 of 6 | 6 `pass` | 6 of 6 | $1.055 | $0.176 | 204,524 | 17.0 | 1.5 | 38.2 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped` | Baseline | 3 of 3 | 3 `pass`, 1 `harness_error` (not counted) | n/a | $0.999 | $0.333 | 1,484,975 | 43.0 | 33.0 | 145.6 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped` | Guided | 2 of 4 | 2 `grader_compile_failed`, 2 `pass` | 4 of 4 | $1.302 | $0.651 | 1,521,344 | 42.0 | 26.0 | 161.4 |

## Calibrations

These check a task and its limits. They do not compare the arms.

| Task | Model | Run | Arm | Passed | Outcomes | Used TokenSave | Estimated cost | Cost per pass | Median input tokens | Median turns | Median native retrieval calls | Median agent seconds, passed |
|---|---|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| `java-enum-members` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `java-enum-members-calibration` | Baseline | 0 of 1 | 1 `check_failed` | n/a | $0.209 | n/a | 458,593 | 11.0 | 8.0 | n/a |
| `java-enum-members` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `java-enum-members-calibration` | TokenSave | 0 of 1 | 1 `agent_failed` | 0 of 1 | $0.309 | n/a | 632,199 | 13.0 | 10.0 | n/a |
| `java-enum-members` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `java-enum-members-calibration` | Guided | 1 of 1 | 1 `pass` | 0 of 1 | $0.273 | $0.273 | 872,995 | 25.0 | 22.0 | 122.7 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.199 | $0.199 | 620,824 | 17.0 | 15.0 | 56.5 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-calibration` | TokenSave | 1 of 1 | 1 `pass` | 0 of 1 | $0.237 | $0.237 | 960,562 | 22.0 | 20.0 | 57.8 |
| `worktree-config` | Haiku 4.5 | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.095 | $0.095 | 306,583 | 14.0 | 7.0 | 42.7 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.073 | $0.073 | 224,743 | 13.0 | 12.0 | 30.9 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.060 | $0.060 | 156,227 | 12.0 | 0.0 | 29.4 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `attempt-12-turns` | Baseline | 0 of 1 | 1 `agent_failed` | n/a | $0.101 | n/a | 257,468 | 13.0 | 25.0 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `attempt-12-turns` | TokenSave | 0 of 1 | 1 `agent_failed` | 0 of 1 | $0.100 | n/a | 266,272 | 13.0 | 12.0 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `calibration-30-turns` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.143 | $0.143 | 573,572 | 27.0 | 26.0 | 61.7 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `calibration-30-turns` | TokenSave | 1 of 1 | 1 `pass` | 1 of 1 | $0.075 | $0.075 | 178,299 | 21.0 | 16.0 | 39.0 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls), `calibration` | Baseline | 1 of 2 | 1 `check_failed`, 1 `pass` | n/a | $0.561 | $0.561 | 1,118,606 | 23.5 | 20.5 | 66.2 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls), `calibration` | TokenSave | 1 of 2 | 1 `check_failed`, 1 `pass` | 0 of 2 | $0.509 | $0.509 | 1,025,264 | 27.0 | 24.0 | 64.3 |
| `undecided-calls` | Haiku 4.5 | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls), `calibration` | Guided | 1 of 2 | 1 `check_failed`, 1 `pass` | 2 of 2 | $0.442 | $0.442 | 785,806 | 23.5 | 9.5 | 85.7 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20), `calibration-2` | Baseline | 2 of 2 | 2 `pass` | n/a | $0.380 | $0.190 | 558,766 | 25.0 | 24.0 | 84.1 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20), `calibration-2` | Guided | 1 of 2 | 1 `pass`, 1 `wrong_answer` | 2 of 2 | $0.386 | $0.386 | 705,909 | 29.0 | 0.0 | 103.8 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20), `calibration` | Baseline | 1 of 2 | 1 `pass`, 1 `wrong_answer` | n/a | $0.374 | $0.374 | 684,330 | 26.5 | 25.5 | 84.9 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20), `calibration` | Guided | 0 of 2 | 1 `agent_failed`, 1 `wrong_answer` | 2 of 2 | $0.387 | n/a | 762,174 | 25.5 | 8.5 | n/a |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20), `calibration` | Baseline | 2 of 2 | 2 `pass` | n/a | $0.157 | $0.079 | 43,768 | 7.0 | 6.0 | 12.4 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20), `calibration` | Guided | 2 of 2 | 2 `pass` | 2 of 2 | $0.114 | $0.057 | 40,908 | 4.0 | 0.0 | 10.5 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration-2](results/2026-12-22-helix-new-tasks-calibration-2), `helix-short-hex` | Baseline | 0 of 2 | 2 `check_failed` | n/a | $0.311 | n/a | 492,636 | 17.0 | 12.5 | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration-2](results/2026-12-22-helix-new-tasks-calibration-2), `helix-short-hex` | Guided | 0 of 2 | 2 `check_failed` | 1 of 2 | $0.276 | n/a | 362,354 | 15.0 | 10.0 | n/a |
| `helix-undo-branch-test` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration-2](results/2026-12-22-helix-new-tasks-calibration-2), `helix-undo-branch-test` | Baseline | 0 of 2 | 1 `fails_on_fixed`, 1 `grader_compile_failed` | n/a | $0.513 | n/a | 836,692 | 26.0 | 23.0 | n/a |
| `helix-undo-branch-test` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration-2](results/2026-12-22-helix-new-tasks-calibration-2), `helix-undo-branch-test` | Guided | 0 of 2 | 2 `fails_on_fixed` | 0 of 2 | $0.428 | n/a | 558,014 | 19.5 | 16.0 | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration-3](results/2026-12-22-helix-new-tasks-calibration-3), `helix-short-hex` | Baseline | 0 of 2 | 2 `check_failed` | n/a | $0.430 | n/a | 534,990 | 16.5 | 12.0 | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration-3](results/2026-12-22-helix-new-tasks-calibration-3), `helix-short-hex` | Guided | 1 of 2 | 1 `check_failed`, 1 `pass` | 0 of 2 | $0.359 | $0.359 | 625,190 | 21.5 | 17.0 | 105.5 |
| `helix-undo-branch-test` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration-3](results/2026-12-22-helix-new-tasks-calibration-3), `helix-undo-branch-test` | Baseline | 0 of 2 | 2 `fails_on_fixed` | n/a | $0.562 | n/a | 847,274 | 25.0 | 19.5 | n/a |
| `helix-undo-branch-test` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration-3](results/2026-12-22-helix-new-tasks-calibration-3), `helix-undo-branch-test` | Guided | 0 of 2 | 2 `fails_on_fixed` | 0 of 2 | $0.426 | n/a | 408,909 | 13.5 | 9.5 | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration](results/2026-12-22-helix-new-tasks-calibration), `helix-short-hex` | Baseline | 0 of 2 | 2 `check_failed` | n/a | $0.339 | n/a | 402,546 | 14.5 | 10.5 | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration](results/2026-12-22-helix-new-tasks-calibration), `helix-short-hex` | Guided | 0 of 2 | 2 `check_failed` | 1 of 2 | $0.295 | n/a | 437,354 | 15.0 | 9.5 | n/a |
| `helix-undo-branch-test` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration](results/2026-12-22-helix-new-tasks-calibration), `helix-undo-branch-test` | Baseline | 0 of 2 | 2 `fails_on_fixed` | n/a | $0.531 | n/a | 840,151 | 26.0 | 19.0 | n/a |
| `helix-undo-branch-test` | Haiku 4.5 | [2026-12-22-helix-new-tasks-calibration](results/2026-12-22-helix-new-tasks-calibration), `helix-undo-branch-test` | Guided | 1 of 2 | 1 `fails_on_fixed`, 1 `pass` | 0 of 2 | $0.468 | $0.468 | 593,596 | 18.0 | 14.0 | 167.9 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20), `calibration` | Baseline | 2 of 2 | 2 `pass` | n/a | $0.265 | $0.133 | 79,134 | 13.5 | 6.5 | 34.8 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20), `calibration` | Guided | 2 of 2 | 2 `pass` | 2 of 2 | $0.295 | $0.147 | 92,903 | 15.5 | 5.5 | 32.8 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-calibrations](results/2026-12-22-ripgrep-calibrations), `ripgrep-loop-error-impact` | Baseline | 2 of 2 | 2 `pass` | n/a | $0.270 | $0.135 | 356,808 | 17.5 | 16.5 | 76.2 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-22-ripgrep-calibrations](results/2026-12-22-ripgrep-calibrations), `ripgrep-loop-error-impact` | Guided | 1 of 2 | 1 `pass`, 1 `wrong_answer` | 1 of 2 | $0.327 | $0.327 | 539,598 | 22.5 | 18.5 | 62.9 |
| `ripgrep-posix-classes` | Haiku 4.5 | [2026-12-22-ripgrep-calibrations](results/2026-12-22-ripgrep-calibrations), `ripgrep-posix-classes` | Baseline | 0 of 2 | 1 `check_failed`, 1 `grader_compile_failed` | n/a | $0.650 | n/a | 574,932 | 12.0 | 7.5 | n/a |
| `ripgrep-posix-classes` | Haiku 4.5 | [2026-12-22-ripgrep-calibrations](results/2026-12-22-ripgrep-calibrations), `ripgrep-posix-classes` | Guided | 1 of 2 | 1 `check_failed`, 1 `pass` | 0 of 2 | $1.013 | $1.013 | 2,048,598 | 36.0 | 26.0 | 217.0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20), `calibration` | Baseline | 2 of 2 | 2 `pass` | n/a | $0.228 | $0.114 | 397,192 | 19.0 | 18.0 | 49.6 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20), `calibration` | TokenSave | 2 of 2 | 2 `pass` | 2 of 2 | $0.100 | $0.050 | 77,614 | 6.0 | 2.0 | 21.2 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20), `calibration` | With skill | 1 of 2 | 1 `pass`, 1 `wrong_answer` | 2 of 2 | $0.095 | $0.095 | 89,708 | 6.0 | 2.0 | 11.9 |
| `ripgrep-sibling-root-test` | Haiku 4.5 | [2026-12-23-ripgrep-sibling-root-test-calibration](results/2026-12-23-ripgrep-sibling-root-test-calibration), `ripgrep-sibling-root-test` | Baseline | 0 of 2 | 2 `patch_out_of_scope` | n/a | $0.666 | n/a | 977,958 | 26.0 | 19.5 | n/a |
| `ripgrep-sibling-root-test` | Haiku 4.5 | [2026-12-23-ripgrep-sibling-root-test-calibration](results/2026-12-23-ripgrep-sibling-root-test-calibration), `ripgrep-sibling-root-test` | Guided | 0 of 2 | 1 `agent_failed`, 1 `fails_on_fixed` | 0 of 2 | $0.724 | n/a | 1,430,368 | 37.5 | 28.0 | n/a |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20), `calibration` | Baseline | 2 of 2 | 2 `pass` | n/a | $0.192 | $0.096 | 296,694 | 15.5 | 14.5 | 43.1 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20), `calibration` | Guided | 1 of 2 | 1 `pass`, 1 `wrong_answer` | 2 of 2 | $0.178 | $0.178 | 176,248 | 11.5 | 1.5 | 21.3 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20), `calibration` | Previous release | 1 of 2 | 1 `pass`, 1 `wrong_answer` | 2 of 2 | $0.115 | $0.115 | 75,696 | 5.0 | 1.0 | 15.5 |
| `instructions-guide-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page-calibration` | One instruction file | 2 of 2 | 2 `pass` | n/a | $0.265 | $0.132 | 374,552 | 11.0 | 8.0 | 43.2 |
| `instructions-guide-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page-calibration` | Split instructions | 2 of 2 | 2 `pass` | n/a | $0.213 | $0.106 | 254,524 | 11.0 | 8.0 | 46.7 |
| `instructions-issue-triage` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage-calibration` | One instruction file | 2 of 2 | 2 `pass` | n/a | $0.110 | $0.055 | 51,855 | 2.0 | 0.0 | 21.3 |
| `instructions-issue-triage` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage-calibration` | Split instructions | 2 of 2 | 2 `pass` | n/a | $0.068 | $0.034 | 33,282 | 2.5 | 0.5 | 27.1 |
| `instructions-module` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `module-calibration` | One instruction file | 2 of 2 | 2 `pass` | n/a | $0.103 | $0.052 | 51,125 | 2.0 | 0.0 | 12.5 |
| `instructions-module` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `module-calibration` | Split instructions | 2 of 2 | 2 `pass` | n/a | $0.046 | $0.023 | 37,004 | 3.0 | 1.0 | 11.0 |
| `instructions-release-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page-calibration` | One instruction file | 2 of 2 | 2 `pass` | n/a | $0.218 | $0.109 | 236,311 | 7.0 | 5.0 | 23.0 |
| `instructions-release-page` | Haiku 4.5 | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page-calibration` | Split instructions | 2 of 2 | 2 `pass` | n/a | $0.082 | $0.041 | 78,586 | 6.5 | 4.5 | 18.0 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-calibration` | Baseline | 2 of 2 | 2 `pass` | n/a | $0.176 | $0.088 | 246,676 | 14.0 | 13.0 | 36.9 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-calibration` | Guided | 2 of 2 | 2 `pass` | 2 of 2 | $0.098 | $0.049 | 82,826 | 9.0 | 0.0 | 16.5 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-calibration` | Previous release | 1 of 2 | 1 `pass`, 1 `wrong_answer` | 2 of 2 | $0.093 | $0.093 | 89,156 | 7.0 | 0.0 | 15.7 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers-calibration` | Baseline | 2 of 2 | 2 `pass` | n/a | $0.348 | $0.174 | 638,492 | 26.5 | 25.5 | 66.8 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers-calibration` | Guided | 2 of 2 | 2 `pass` | 2 of 2 | $0.157 | $0.079 | 249,214 | 22.0 | 4.5 | 36.5 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers-calibration` | Previous release | 2 of 2 | 2 `pass` | 2 of 2 | $0.200 | $0.100 | 375,162 | 21.0 | 13.5 | 46.9 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.135 | $0.135 | 428,527 | 19.0 | 18.0 | 60.5 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8), `calibration` | Guided | 0 of 1 | 1 `wrong_answer` | 1 of 1 | $0.048 | n/a | 64,810 | 9.0 | 0.0 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8), `calibration` | Baseline | 0 of 1 | 1 `malformed_answer` | n/a | $0.205 | n/a | 873,785 | 29.0 | 28.0 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.087 | $0.087 | 244,397 | 30.0 | 11.0 | 43.8 |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8), `calibration` | Baseline | 0 of 1 | 1 `check_failed` | n/a | $0.442 | n/a | 1,506,668 | 37.0 | 35.0 | n/a |
| `undecided-calls` | Haiku 4.5 | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8), `calibration` | Guided | 0 of 1 | 1 `check_failed` | 1 of 1 | $0.199 | n/a | 747,250 | 27.0 | 22.0 | n/a |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.254 | $0.254 | 556,655 | 16.0 | 10.0 | 166.3 |
| `helix-short-hex` | Haiku 4.5 | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `calibration` | Guided | 0 of 1 | 1 `check_failed` | 1 of 1 | $0.222 | n/a | 989,131 | 30.0 | 24.0 | n/a |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.115 | $0.115 | 49,015 | 12.0 | 6.0 | 30.9 |
| `helix-short-hex` | Sonnet 5.6 | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.162 | $0.162 | 111,197 | 17.0 | 7.0 | 34.8 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.086 | $0.086 | 45,756 | 7.0 | 6.0 | 13.7 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.067 | $0.067 | 33,434 | 4.0 | 0.0 | 9.9 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.107 | $0.107 | 350,466 | 17.0 | 16.0 | 52.3 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.064 | $0.064 | 120,595 | 8.0 | 0.0 | 24.3 |
| `helix-home-path-callers` | Haiku 4.5 | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `calibration` | Previous release | 1 of 1 | 1 `pass` | 1 of 1 | $0.049 | $0.049 | 87,817 | 6.0 | 0.0 | 20.2 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9), `calibration` | Baseline | 0 of 1 | 1 `wrong_answer` | n/a | $0.174 | n/a | 651,430 | 36.0 | 35.0 | n/a |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.059 | $0.059 | 150,426 | 16.0 | 0.0 | 28.1 |
| `source-reader-callers` | Haiku 4.5 | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9), `calibration` | Previous release | 1 of 1 | 1 `pass` | 1 of 1 | $0.043 | $0.043 | 97,578 | 11.0 | 5.0 | 25.8 |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `calibration-30-turns` | Baseline | 0 of 1 | 1 `wrong_answer` | n/a | $0.255 | n/a | 995,587 | 28.0 | 27.0 | n/a |
| `helix-field-impact` | Haiku 4.5 | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `calibration-30-turns` | Guided | 0 of 1 | 1 `wrong_answer` | 1 of 1 | $0.080 | n/a | 203,624 | 11.0 | 0.0 | n/a |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.144 | $0.144 | 515,322 | 23.0 | 22.0 | 78.0 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9), `calibration` | Guided | 0 of 1 | 1 `wrong_answer` | 1 of 1 | $0.169 | n/a | 696,890 | 30.0 | 23.0 | n/a |
| `instructions-module` | Haiku 4.5 | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated), `calibration` | One instruction file | 1 of 1 | 1 `pass` | n/a | $0.052 | $0.052 | 50,519 | 2.0 | 0.0 | 11.8 |
| `instructions-module` | Haiku 4.5 | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated), `calibration` | Split instructions | 1 of 1 | 1 `pass` | n/a | $0.034 | $0.034 | 67,662 | 5.0 | 3.0 | 13.3 |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9), `calibration` | Baseline | 0 of 1 | 1 `check_failed` | n/a | $0.048 | n/a | 49,878 | 5.0 | 3.0 | n/a |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9), `calibration` | TokenSave | 0 of 1 | 1 `grader_compile_failed` | 0 of 1 | $0.072 | n/a | 42,449 | 3.0 | 1.0 | n/a |
| `build-lock-package-fields` | Haiku 4.5 | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9), `calibration` | Guided | 0 of 1 | 1 `check_failed` | 1 of 1 | $0.053 | n/a | 55,319 | 4.0 | 1.0 | n/a |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.185 | $0.185 | 537,907 | 14.0 | 12.0 | 44.7 |
| `worktree-config` | Haiku 4.5 | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.133 | $0.133 | 477,954 | 18.0 | 12.0 | 55.0 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.195 | $0.195 | 180,942 | 17.0 | 11.0 | 43.1 |
| `worktree-config` | Sonnet 5.6 | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.209 | $0.209 | 230,386 | 22.0 | 2.0 | 42.2 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9), `calibration-1` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.158 | $0.158 | 579,504 | 26.0 | 25.0 | 74.3 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9), `calibration-1` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.063 | $0.063 | 124,172 | 9.0 | 0.0 | 25.0 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9), `calibration-2` | Baseline | 0 of 1 | 1 `wrong_answer` | n/a | $0.168 | n/a | 735,255 | 31.0 | 30.0 | n/a |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9), `calibration-2` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.042 | $0.042 | 106,886 | 8.0 | 0.0 | 24.3 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9), `calibration-3` | Baseline | 0 of 1 | 1 `wrong_answer` | n/a | $0.159 | n/a | 725,213 | 35.0 | 34.0 | n/a |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9), `calibration-3` | Guided | 0 of 1 | 1 `wrong_answer` | 1 of 1 | $0.041 | n/a | 121,622 | 9.0 | 4.0 | n/a |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.192 | $0.192 | 582,627 | 22.0 | 21.0 | 62.5 |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d), `calibration` | Guided | 0 of 1 | 1 `wrong_answer` | 1 of 1 | $0.051 | n/a | 92,816 | 8.0 | 1.0 | n/a |
| `gh-clone-address-callers` | Haiku 4.5 | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d), `calibration` | Previous release | 0 of 1 | 1 `wrong_answer` | 1 of 1 | $0.034 | n/a | 80,452 | 6.0 | 1.0 | n/a |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `calibration-1` | Baseline | 0 of 1 | 1 `agent_failed` | n/a | $0.306 | n/a | 1,465,390 | 41.0 | 31.0 | n/a |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `calibration-1` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.292 | $0.292 | 1,305,515 | 38.0 | 20.0 | 97.2 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `calibration-2` | Baseline | 0 of 1 | 1 `grader_compile_failed` | n/a | $0.308 | n/a | 1,362,838 | 40.0 | 28.0 | n/a |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `calibration-2` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.397 | $0.397 | 2,075,991 | 52.0 | 35.0 | 162.3 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `calibration-3` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.317 | $0.317 | 1,353,650 | 38.0 | 27.0 | 144.4 |
| `helix-terminal-config` | Haiku 4.5 | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `calibration-3` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.317 | $0.317 | 1,371,286 | 40.0 | 18.0 | 148.4 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.114 | $0.114 | 388,960 | 20.0 | 3.0 | 67.9 |
| `ripgrep-loop-error-impact` | Haiku 4.5 | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9), `calibration` | Candidate rules | 1 of 1 | 1 `pass` | 1 of 1 | $0.158 | $0.158 | 495,887 | 22.0 | 18.0 | 105.5 |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.136 | $0.136 | 301,366 | 23.0 | 22.0 | 52.1 |
| `excalidraw-json-copy-callers` | Haiku 4.5 | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.032 | $0.032 | 51,111 | 5.0 | 1.0 | 14.7 |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.044 | $0.044 | 28,015 | 8.0 | 7.0 | 14.1 |
| `excalidraw-json-copy-callers` | Sonnet 5.6 | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.092 | $0.092 | 51,630 | 4.0 | 0.0 | 13.4 |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.052 | $0.052 | 33,448 | 4.0 | 3.0 | 12.4 |
| `gh-clone-address-callers` | Sonnet 5.6 | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.051 | $0.051 | 53,675 | 5.0 | 1.0 | 11.1 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9), `calibration` | Baseline | 1 of 1 | 1 `pass` | n/a | $0.071 | $0.071 | 36,125 | 7.0 | 6.0 | 14.3 |
| `helix-home-path-callers` | Sonnet 5.6 | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9), `calibration` | Guided | 1 of 1 | 1 `pass` | 1 of 1 | $0.048 | $0.048 | 36,070 | 4.0 | 0.0 | 11.2 |

## Notes on single runs

- [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1`: repetition 4 is left out. The disk filled up during it, so the compile failures of its two recorded trials cannot be attributed to the patches.
- [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2`: Completes the five repetitions of `worktree-config-1`, which a disk error stopped. The run's own report counts the two files together.
- [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20): TokenSave without the caller fix (tokensave-core#113). Repeated with the fix and an isolated home in `2026-12-21-helix-home-path-callers-isolated-20`.
- [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `attempt-12-turns`: Planned for three pairs and stopped by hand. Both recorded trials failed under a limit of 12 turns, which was then raised to 30.
- [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs`: Predates two grading and permission fixes in #34. One baseline failure may be a grading error.
- [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls), `calibration`: Graded with the first version of the held-out tests, which are less strict than in later runs of this task. Do not compare the pass rates.
- [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls): Graded with the first version of the held-out tests, which are less strict than in later runs of this task. Do not compare the pass rates.
- [2026-12-22-helix-new-tasks-calibration-2](results/2026-12-22-helix-new-tasks-calibration-2), `helix-short-hex`: Uses the prompt from before #63.
- [2026-12-22-helix-new-tasks-calibration-2](results/2026-12-22-helix-new-tasks-calibration-2), `helix-undo-branch-test`: Uses the prompt from before #63.
- [2026-12-22-helix-new-tasks-calibration](results/2026-12-22-helix-new-tasks-calibration), `helix-short-hex`: Uses the prompt from before #63.
- [2026-12-22-helix-new-tasks-calibration](results/2026-12-22-helix-new-tasks-calibration), `helix-undo-branch-test`: Uses the prompt from before #63.
- [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20), `calibration`: Every arm had the Skill tool, so do not compare the arms with other runs.
- [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20): Every arm had the Skill tool, so do not compare the arms with other runs.
- [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20), `calibration`: Uses published release builds. The other runs since 2026-12-21 use rc.6 with a backport of tokensave-core#113, which changes the callers this task asks for.
- [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20): Uses published release builds. The other runs since 2026-12-21 use rc.6 with a backport of tokensave-core#113, which changes the callers this task asks for.
- [2026-12-24-instructions](results/2026-12-24-instructions), `release-page`: One trial with split files counts as failed because the agent called a TokenSave tool that it did not have. The cause is not known. Its page has the right content and the same relative link as the others.
- [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted`: Stopped at trial 19 of 60 by the account's usage limit. Not pooled with the complete run.
- [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted`: Stopped at trial 26 of 40 by the account's usage limit. Not pooled with the complete run.
- [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted`: Stopped at trial 5 of 60 by the account's usage limit. Not pooled with the complete run.
- [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `calibration-30-turns`: Used 30 turns instead of the planned 40. Not pooled with the complete run.
- [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns`: Stopped during trial 3 of 40, because it used 30 turns instead of the planned 40. Not pooled with the complete run.
- [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9), `interrupted`: Stopped in trial 1 of 40 by the account's usage limit. Not pooled with the complete run.
- [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped`: Stopped at trial 12 of 40 by the account's usage limit. Not pooled with the complete run.
- [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d), `calibration`: The candidate is a test build of Core 15a4b6d that also reports 8.0.0-rc.9. The previous release is the published rc.9.
- [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d): The candidate is a test build of Core 15a4b6d that also reports 8.0.0-rc.9. The previous release is the published rc.9.
- [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped`: Stopped at trial 8 of 40 by the account's usage limit. Not pooled with the complete run.

## Reach outside the trial

What the agents of each run could open besides their own trial. **"Not verified" means that a
leak was possible. No record shows that one was used, and the records cannot rule it out.**
[`ISOLATION.md`](ISOLATION.md) explains the evidence and lists the runs to repeat.

- **Held-out tests:** the grader kept them in a directory next to the checkout.
- **Other files:** the file tools could leave the checkout, for example to the source of this
  repository, which holds the expected answers.
- **Other indexed projects:** the TokenSave server answers about any indexed project whose path
  the agent gives it.
- **Graded code:** the grader ran the code of a patch with all rights of the operator.
- **Reads of that size:** `Read` results with exactly the size of the held-out test file. This
  would find a complete read, but no partial read or search.

| Task | Run | Held-out tests | Other files | Other indexed projects | Graded code | Reads of that size | Isolation |
|---|---|---|---|---|---|---:|---|
| `java-enum-members` | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `java-enum-members-calibration` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `worktree-config` | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-1` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `worktree-config` | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-2` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `worktree-config` | [2026-12-20-bug-tasks](results/2026-12-20-bug-tasks), `worktree-config-calibration` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `source-reader-callers` | [2026-12-20-guided-rules](results/2026-12-20-guided-rules) | no | every arm | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20), `calibration` | no | every arm | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-20-helix-home-path-callers-20](results/2026-12-20-helix-home-path-callers-20) | no | every arm | TokenSave arms | no | n/a | not verified |
| `undecided-calls` | [2026-12-20-rules-comparison](results/2026-12-20-rules-comparison) | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `source-reader-callers` | [2026-12-20-source-reader-callers-20](results/2026-12-20-source-reader-callers-20) | no | every arm | TokenSave arms | no | n/a | not verified |
| `source-reader-callers` | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `attempt-12-turns` | no | every arm | TokenSave arms | no | n/a | not verified |
| `source-reader-callers` | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `calibration-30-turns` | no | every arm | TokenSave arms | no | n/a | not verified |
| `source-reader-callers` | [2026-12-20-source-reader-callers](results/2026-12-20-source-reader-callers), `five-pairs` | no | every arm | TokenSave arms | no | n/a | not verified |
| `undecided-calls` | [2026-12-20-undecided-calls-16](results/2026-12-20-undecided-calls-16) | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `undecided-calls` | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls), `calibration` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `undecided-calls` | [2026-12-20-undecided-calls](results/2026-12-20-undecided-calls) | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `build-lock-package-fields` | [2026-12-20](results/2026-12-20) | no | every arm | TokenSave arms | every arm | n/a | not verified |
| `helix-home-path-callers` | [2026-12-21-helix-home-path-callers-isolated-20](results/2026-12-21-helix-home-path-callers-isolated-20) | no | every arm | TokenSave arms | no | n/a | not verified |
| `helix-field-impact` | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20), `calibration-2` | no | every arm | TokenSave arms | no | n/a | not verified |
| `helix-field-impact` | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20), `calibration` | no | every arm | TokenSave arms | no | n/a | not verified |
| `helix-field-impact` | [2026-12-22-helix-field-impact-20](results/2026-12-22-helix-field-impact-20) | no | every arm | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20), `calibration` | no | every arm | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-22-helix-home-path-callers-sonnet-20](results/2026-12-22-helix-home-path-callers-sonnet-20) | no | every arm | TokenSave arms | no | n/a | not verified |
| `helix-short-hex` | [2026-12-22-helix-new-tasks-calibration-2](results/2026-12-22-helix-new-tasks-calibration-2), `helix-short-hex` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `helix-undo-branch-test` | [2026-12-22-helix-new-tasks-calibration-2](results/2026-12-22-helix-new-tasks-calibration-2), `helix-undo-branch-test` | **every arm** | every arm | TokenSave arms | every arm | n/a | not verified |
| `helix-short-hex` | [2026-12-22-helix-new-tasks-calibration-3](results/2026-12-22-helix-new-tasks-calibration-3), `helix-short-hex` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `helix-undo-branch-test` | [2026-12-22-helix-new-tasks-calibration-3](results/2026-12-22-helix-new-tasks-calibration-3), `helix-undo-branch-test` | **every arm** | every arm | TokenSave arms | every arm | n/a | not verified |
| `helix-short-hex` | [2026-12-22-helix-new-tasks-calibration](results/2026-12-22-helix-new-tasks-calibration), `helix-short-hex` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `helix-undo-branch-test` | [2026-12-22-helix-new-tasks-calibration](results/2026-12-22-helix-new-tasks-calibration), `helix-undo-branch-test` | **every arm** | every arm | TokenSave arms | every arm | n/a | not verified |
| `helix-short-hex` | [2026-12-22-helix-short-hex-20](results/2026-12-22-helix-short-hex-20) | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `helix-short-hex` | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20), `calibration` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `helix-short-hex` | [2026-12-22-helix-short-hex-sonnet-20](results/2026-12-22-helix-short-hex-sonnet-20) | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `ripgrep-loop-error-impact` | [2026-12-22-ripgrep-calibrations](results/2026-12-22-ripgrep-calibrations), `ripgrep-loop-error-impact` | no | every arm | TokenSave arms | no | n/a | not verified |
| `ripgrep-posix-classes` | [2026-12-22-ripgrep-calibrations](results/2026-12-22-ripgrep-calibrations), `ripgrep-posix-classes` | **every arm** | every arm | TokenSave arms | every arm | 0 | not verified |
| `ripgrep-loop-error-impact` | [2026-12-22-ripgrep-loop-error-impact-20](results/2026-12-22-ripgrep-loop-error-impact-20) | no | every arm | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20), `calibration` | no | no | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-23-helix-home-path-callers-skill-20](results/2026-12-23-helix-home-path-callers-skill-20) | no | no | TokenSave arms | no | n/a | not verified |
| `ripgrep-sibling-root-test` | [2026-12-23-ripgrep-sibling-root-test-calibration](results/2026-12-23-ripgrep-sibling-root-test-calibration), `ripgrep-sibling-root-test` | no | no | TokenSave arms | every arm | n/a | not verified |
| `helix-home-path-callers` | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20), `calibration` | no | no | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-23-helix-home-path-callers-release-20](results/2026-12-23-helix-home-path-callers-release-20) | no | no | TokenSave arms | no | n/a | not verified |
| `instructions-guide-page` | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page-calibration` | no | no | no | no | n/a | no known leak |
| `instructions-guide-page` | [2026-12-24-instructions](results/2026-12-24-instructions), `guide-page` | no | no | no | no | n/a | no known leak |
| `instructions-issue-triage` | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage-calibration` | no | no | no | no | n/a | no known leak |
| `instructions-issue-triage` | [2026-12-24-instructions](results/2026-12-24-instructions), `issue-triage` | no | no | no | no | n/a | no known leak |
| `instructions-module` | [2026-12-24-instructions](results/2026-12-24-instructions), `module-calibration` | no | no | no | every arm | n/a | not verified |
| `instructions-module` | [2026-12-24-instructions](results/2026-12-24-instructions), `module` | no | no | no | every arm | n/a | not verified |
| `instructions-release-page` | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page-calibration` | no | no | no | no | n/a | no known leak |
| `instructions-release-page` | [2026-12-24-instructions](results/2026-12-24-instructions), `release-page` | no | no | no | no | n/a | no known leak |
| `helix-home-path-callers` | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-calibration` | no | no | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers-interrupted` | no | no | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `helix-home-path-callers` | no | no | TokenSave arms | no | n/a | not verified |
| `source-reader-callers` | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers-calibration` | no | no | TokenSave arms | no | n/a | not verified |
| `source-reader-callers` | [2026-12-24-release-rc8](results/2026-12-24-release-rc8), `source-reader-callers` | no | no | TokenSave arms | no | n/a | not verified |
| `helix-home-path-callers` | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8), `calibration` | no | no | no | no | n/a | no known leak |
| `helix-home-path-callers` | [2026-12-27-helix-isolated-rc8](results/2026-12-27-helix-isolated-rc8) | no | no | no | no | n/a | no known leak |
| `source-reader-callers` | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8), `calibration` | no | no | no | no | n/a | no known leak |
| `source-reader-callers` | [2026-12-27-source-reader-isolated-rc8](results/2026-12-27-source-reader-isolated-rc8) | no | no | no | no | n/a | no known leak |
| `undecided-calls` | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8), `calibration` | no | no | no | no | n/a | no known leak |
| `undecided-calls` | [2026-12-27-undecided-calls-isolated-rc8](results/2026-12-27-undecided-calls-isolated-rc8) | no | no | no | no | n/a | no known leak |
| `helix-short-hex` | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `calibration` | no | no | no | no | n/a | no known leak |
| `helix-short-hex` | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8), `interrupted` | no | no | no | no | n/a | no known leak |
| `helix-short-hex` | [2026-12-27-helix-short-hex-isolated-rc8](results/2026-12-27-helix-short-hex-isolated-rc8) | no | no | no | no | n/a | no known leak |
| `helix-short-hex` | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8), `calibration` | no | no | no | no | n/a | no known leak |
| `helix-short-hex` | [2026-12-27-helix-short-hex-sonnet-isolated-rc8](results/2026-12-27-helix-short-hex-sonnet-isolated-rc8) | no | no | no | no | n/a | no known leak |
| `helix-home-path-callers` | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8), `calibration` | no | no | no | no | n/a | no known leak |
| `helix-home-path-callers` | [2026-12-27-helix-sonnet-isolated-rc8](results/2026-12-27-helix-sonnet-isolated-rc8) | no | no | no | no | n/a | no known leak |
| `helix-home-path-callers` | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `helix-home-path-callers` | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9), `interrupted` | no | no | no | no | n/a | no known leak |
| `helix-home-path-callers` | [2026-12-27-helix-rc9](results/2026-12-27-helix-rc9) | no | no | no | no | n/a | no known leak |
| `source-reader-callers` | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `source-reader-callers` | [2026-12-27-source-reader-rc9](results/2026-12-27-source-reader-rc9) | no | no | no | no | n/a | no known leak |
| `helix-field-impact` | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `calibration-30-turns` | no | no | no | no | n/a | no known leak |
| `helix-field-impact` | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9), `stopped-30-turns` | no | no | no | no | n/a | no known leak |
| `helix-field-impact` | [2026-12-27-helix-field-impact-rc9](results/2026-12-27-helix-field-impact-rc9) | no | no | no | no | n/a | no known leak |
| `ripgrep-loop-error-impact` | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `ripgrep-loop-error-impact` | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9), `interrupted` | no | no | no | no | n/a | no known leak |
| `ripgrep-loop-error-impact` | [2026-12-27-ripgrep-impact-rc9](results/2026-12-27-ripgrep-impact-rc9) | no | no | no | no | n/a | no known leak |
| `instructions-module` | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated), `calibration` | no | no | no | no | n/a | no known leak |
| `instructions-module` | [2026-12-27-instructions-module-isolated](results/2026-12-27-instructions-module-isolated) | no | no | no | no | n/a | no known leak |
| `build-lock-package-fields` | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `build-lock-package-fields` | [2026-12-27-connected-unused-rc9](results/2026-12-27-connected-unused-rc9) | no | no | no | no | n/a | no known leak |
| `worktree-config` | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `worktree-config` | [2026-12-27-worktree-config-rc9](results/2026-12-27-worktree-config-rc9) | no | no | no | no | n/a | no known leak |
| `worktree-config` | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `worktree-config` | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9), `stopped` | no | no | no | no | n/a | no known leak |
| `worktree-config` | [2026-12-28-worktree-config-sonnet-rc9](results/2026-12-28-worktree-config-sonnet-rc9) | no | no | no | no | n/a | no known leak |
| `gh-clone-address-callers` | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9), `calibration-1` | no | no | no | no | n/a | no known leak |
| `gh-clone-address-callers` | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9), `calibration-2` | no | no | no | no | n/a | no known leak |
| `gh-clone-address-callers` | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9), `calibration-3` | no | no | no | no | n/a | no known leak |
| `gh-clone-address-callers` | [2026-12-28-gh-clone-address-callers-rc9](results/2026-12-28-gh-clone-address-callers-rc9) | no | no | no | no | n/a | no known leak |
| `gh-clone-address-callers` | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d), `calibration` | no | no | no | no | n/a | no known leak |
| `gh-clone-address-callers` | [2026-12-28-gh-clone-address-callers-core-15a4b6d](results/2026-12-28-gh-clone-address-callers-core-15a4b6d) | no | no | no | no | n/a | no known leak |
| `helix-terminal-config` | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `calibration-1` | no | no | no | no | n/a | no known leak |
| `helix-terminal-config` | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `calibration-2` | no | no | no | no | n/a | no known leak |
| `helix-terminal-config` | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `calibration-3` | no | no | no | no | n/a | no known leak |
| `helix-terminal-config` | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9), `stopped` | no | no | no | no | n/a | no known leak |
| `helix-terminal-config` | [2026-12-28-helix-terminal-config-rc9](results/2026-12-28-helix-terminal-config-rc9) | no | no | no | no | n/a | no known leak |
| `ripgrep-loop-error-impact` | [2026-12-28-ripgrep-impact-rc9](results/2026-12-28-ripgrep-impact-rc9) | no | no | no | no | n/a | no known leak |
| `ripgrep-loop-error-impact` | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `ripgrep-loop-error-impact` | [2026-12-28-ripgrep-impact-rules-rc9](results/2026-12-28-ripgrep-impact-rules-rc9) | no | no | no | no | n/a | no known leak |
| `excalidraw-json-copy-callers` | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `excalidraw-json-copy-callers` | [2026-12-29-excalidraw-json-copy-callers-rc9](results/2026-12-29-excalidraw-json-copy-callers-rc9) | no | no | no | no | n/a | no known leak |
| `excalidraw-json-copy-callers` | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `excalidraw-json-copy-callers` | [2026-12-29-excalidraw-json-copy-callers-sonnet-rc9](results/2026-12-29-excalidraw-json-copy-callers-sonnet-rc9) | no | no | no | no | n/a | no known leak |
| `gh-clone-address-callers` | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `gh-clone-address-callers` | [2026-12-29-gh-clone-address-callers-sonnet-rc9](results/2026-12-29-gh-clone-address-callers-sonnet-rc9) | no | no | no | no | n/a | no known leak |
| `helix-home-path-callers` | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9), `calibration` | no | no | no | no | n/a | no known leak |
| `helix-home-path-callers` | [2026-12-29-helix-home-path-callers-sonnet-rc9](results/2026-12-29-helix-home-path-callers-sonnet-rc9) | no | no | no | no | n/a | no known leak |

## What the records do not hold

- **Billed cost:** Claude Code reports an estimate, not the billed amount. Every cost here is
  that estimate.
- **Prompts, answers, patches and tool arguments:** left out on purpose, so failures can be
  counted but not always explained.
- **Two calibrations:** the first two of `ripgrep-posix-classes` were published only as comments
  on #3 ([1](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7949303252),
  [2](https://github.com/tokensave-dev/tokensave-benchmarks/issues/3#issuecomment-7949859002)).
- **Failure reasons before #75:** older `agent_failed` trials do not say whether a limit or an
  API error stopped them.
- **Indexing cost:** index time is recorded, but not its memory or processor use.
