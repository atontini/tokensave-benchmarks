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

For one name, `native` takes the lines that define it, then, if there are
none, the definitions whose name contains it, then any line that mentions it.
It is told which queries are fragments, and the type that a qualified name
belongs to. For a description it ranks files by the query's words in their
text and path, and rare words weigh more. The filtering and ranking happen
outside the `git grep` commands, so this baseline is stronger than plain grep.

`search` is ranked from its JSON form, and its size is that of the default
text form.

## Metrics

A result is relevant when it names an expected definition (path, name and
line) or, at file level, an expected file. Where a tool reports only a first
line, the definition can be up to 20 lines below it. Only the first ten results
are ranked. Precision, recall at 1, 5 and 10, F1, reciprocal rank and
top-result accuracy are averages over queries. Coverage is the share of answers
named anywhere in a response. Queries without an answer count how many results
each tool returns anyway. A failed call counts as no results.

The report gives two sizes. `Mean bytes` is the whole response, or everything
the native commands printed. `Kept bytes` is, for the native search, only the
lines that make its results.

`neutral` entries count neither for nor against a tool: other definitions with
the same name, such as fields and re-exports, and answers that are debatable.
`wrapper` entries only forward to the answer. In queries of the `wrapper`
category they count as wrong, and the report says how often one ranks first.
Elsewhere a forwarder and the function it calls can both be answers.

In TypeScript, the declarations of an overloaded function are one answer
(`path:67|68:name`).

## Limits

- Most exact, partial, qualified and scoped answers are definitions that a
  text search for definitions finds. These categories mostly show what
  TokenSave loses against grep, not what it gains.
- The descriptions, multi-word, path and wrapper queries were written by
  reading the source, by one author, and checked by one reviewer. A small
  number of queries in a category makes its average coarse.
- Answers were corrected after the first run, following that review. The
  history of `queries.toml` shows each change.
- `tokensave_context` ranks only its entry points, at most three with its
  defaults. Its related symbols are grouped by file and leave out test files.
- At file level, `search` returns ten symbols, often in fewer than ten files,
  while `native` returns ten files and looks only at files of the repository's
  language.
- Token counts are estimates (bytes divided by four). No model ran, so this
  says nothing about task success.
