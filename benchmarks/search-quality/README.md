# Search quality

This benchmark checks whether search returns the right code, not only whether
it returns less text. `queries.toml` holds queries over five pinned
repositories (ripgrep, FastAPI, Vue core, GitHub CLI and Django) with the
definitions or files that answer each one.

```bash
cargo source-bench -- search-quality \
  --external-bin /path/to/tokensave \
  --markdown search-quality.md --json search-quality.json
```

`--sources` takes a directory with local clones named `ripgrep`, `fastapi`,
`vue-core`, `gh-cli` and `django`. `--only` limits the run to some of them.
Each run builds new indexes in an isolated home, and fails if any call fails.

## What is compared

| Name in the report | What runs |
|---|---|
| `search` | `tokensave_search` with `limit` 10 |
| `context` | `tokensave_context` with its defaults |
| `native` | `git grep` over the source files of the repository's language |

For one name, `native` returns the lines that define it, then, if there are
none, the definitions whose name contains it, then any line that mentions it.
It is told which queries are fragments, and the type that a qualified name
belongs to. For a description it ranks files by the query's words in their
text and path, and rare words weigh more.

## Metrics

A result is relevant when it names an expected definition (path, name and
line) or, at file level, an expected file. Only the first ten results are
ranked. Precision, recall at 1, 5 and 10, F1, reciprocal rank and top-result
accuracy are averages over queries. Coverage is the share of answers named
anywhere in a response. Queries without an answer count how many results each
tool returns anyway.

`neutral` entries are other definitions with the same name, such as fields and
re-exports. They are removed before scoring. `wrapper` entries only forward to
the answer. They count as wrong, and the report says how often one ranks first.

## Limits

- Exact, partial, qualified and scoped queries have answers that a definition
  search finds by construction. They show what TokenSave loses against grep,
  not what it gains.
- The descriptions, multi-word, path and wrapper queries were written by
  reading the source, by one author. A small number of queries in a category
  makes its average coarse.
- `tokensave_context` ranks only its entry points. Its related symbols are
  grouped by file and leave out test files.
- Token counts are estimates (bytes divided by four). No model ran, so this
  says nothing about task success.
