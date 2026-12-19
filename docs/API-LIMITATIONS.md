# Upstream API Limitations & Proposed Minimal Changes

During migration of the standalone `tokensave-bench` harness directly onto
`tokensave-core 0.1.5` and `tokensave-mcp 0.2.1` (with zero dependency on
`tokensave-cli`), the following API limitations were identified. Rather than
duplicating production logic inside `tokensave-benchmarks`, we document each
gap and propose minimal upstream changes.

---

## 1. `tokensave-core`: Subprocess Extraction Gated on Executable Stem `"tokensave"`

- **Location:** `tokensave-core/src/tokensave/extract.rs` (`should_use_subprocess()`)
- **Current behavior:**
  ```rust
  matches!(path.file_stem().and_then(|s| s.to_str()), Some("tokensave"))
  ```
- **Impact on benchmarking:**
  A standalone binary named `tokensave-bench` always falls back to in-process
  Rayon extraction even though it wires up the `extract-worker` hidden
  subcommand (`tokensave_core::extraction_worker::run_worker()`). As a result,
  standalone `tokensave-bench` cannot benchmark production subprocess-worker
  indexing overhead or worker-crash isolation without copying/symlinking the
  binary to a filename stem of `tokensave`.
- **Current mitigation:**
  `tokensave-bench` records `build.extraction_mode` (`"in-process"` vs
  `"subprocess"`) in every `RunManifest`, discloses this automatically in
  `methodology_disclosures`, and supports comparing against the production
  `tokensave` binary via `--external-bin`.
- **Proposed minimal upstream change (`tokensave-core`):**
  Add a one-time host capability toggle in `tokensave_core::host`:
  ```rust
  pub fn set_subprocess_worker_supported(supported: bool) -> bool;
  ```
  and check it inside `should_use_subprocess()` (falling back to the existing
  `"tokensave"` stem check when unset for backward compatibility).

---

## 2. `tokensave-core`: `format_rfc3339` Visibility

- **Location:** `tokensave-core/src/blame_engine.rs:640` (`pub(crate) fn format_rfc3339`)
- **Impact:** Minor — `tokensave-benchmarks` implements a 15-line UTC civil-date
  helper in `src/manifest.rs` instead of reusing the core utility.
- **Proposed minimal upstream change:** Not urgent; optionally expose
  `pub fn format_rfc3339(unix_secs: i64) -> String` if other embedders need it.

---

## 3. `tokensave-mcp`: In-Memory Transport Behind `test-transport` Feature

- **Location:** `tokensave-mcp/src/mcp/transport.rs` (`ChannelTransport`) and
  `tokensave-mcp/src/mcp/server.rs` (`McpServer::new_with_global_db_path`)
- **Current behavior:** `ChannelTransport` is gated behind `feature = "test-transport"`.
- **Impact:** `tokensave-benchmarks` enables `tokensave-mcp = { version = "=0.2.1", features = ["test-transport"] }`
  to benchmark full in-process MCP JSON-RPC round-trips without duplicating
  JSON-RPC framing or server dispatch. This works cleanly today, though naming
  the feature `"in-memory-transport"` (or re-exporting it under a non-test
  feature) would better reflect benchmark and embedded-plugin usage.

---

## 4. `tokensave-core`: `db::migrations::CURRENT_SCHEMA_VERSION` Constant

- **Location:** `tokensave-core/src/db/migrations.rs`
- **Current behavior:** `read_schema_version(conn)` is public (so we can read
  the schema version of an opened database), while the compiled maximum schema
  constant is not directly exported at the top of `db::migrations`.
- **Impact:** `tokensave-bench info` (which runs without opening a project DB)
  reports `db_schema_version` once a database is opened during a suite run,
  rather than statically in `info`.
- **Proposed minimal upstream change:** Export
  `pub const CURRENT_SCHEMA_VERSION: u32` from `tokensave_core::db::migrations`.

---

## 5. `benchmarks/db-compat`: Pinned `turso_core 0.8.3` on Rust `1.100.0`

- **Observation:** The migrated standalone `benchmarks/db-compat` crate pins
  `turso = "=0.8.3"` (matching `tokensave-cli`). Under `rustc 1.100.0`,
  upstream `turso_core-0.8.3/index_method/fts/directory.rs:345` fails with
  `E0308` (`DynVec::new_in` allocator type mismatch).
- **Mitigation:** `benchmarks/db-compat` is isolated as its own `[workspace]`
  so it does not affect `tokensave-bench`, Criterion suites, or CI. Turso 0.8.4
  still produced the same error under `rustc 1.100.1`. Evaluating Turso
  compatibility on `rustc 1.100+` requires an upstream fix. The historical
  Turso 0.8.3 probes used an older toolchain.

---

## 6. `tokensave-cli` Compatibility Commands Not Applicable to Standalone Core/MCP

The following CLI commands are intentionally out of scope for `tokensave-bench`
and should be benchmarked via `--external-bin "$(which tokensave)"`:
- `tokensave config benchmark` (CLI machine-level hardware benchmark UX; core
  `hardware` and `global_benchmark` modules are already tested in `tokensave-core`).
- `tokensave install` / `uninstall` / agent hook installation UX.
- `tokensave upgrade` / interactive terminal spinners.
