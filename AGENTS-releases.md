# TokenSave Benchmarks — releases guidance

Read with [AGENTS.md](AGENTS.md). All rules below remain mandatory within their scope.

## Changelog and Releases

- Record every notable change to benchmark suites, methodology, schemas or
  runner behavior in [`CHANGELOG.md`](CHANGELOG.md) under `## [Unreleased]`, in
  the same pull request as the change.
- When tagging a release (`vX.Y.Z`), move the entries under `## [Unreleased]`
  into a new `## [X.Y.Z] - YYYY-MM-DD` section before tagging.
- In the same release, update the latest benchmarks changelog on
  [tokensave.dev/changelog](https://tokensave.dev/changelog/): open a pull
  request in [tokensave-dev/tokensave-dev.github.io](https://github.com/tokensave-dev/tokensave-dev.github.io)
  that replaces `src/content/changelog/benchmarks.md` with the new section,
  sets its `version`, `date` and `releaseUrl` front matter, and makes relative
  links absolute. Follow the "Changelog" section of that repository's
  `AGENTS.md`.
