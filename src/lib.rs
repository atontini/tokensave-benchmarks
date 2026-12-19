//! Standalone TokenSave benchmark harness consuming `tokensave-core` and
//! `tokensave-mcp` directly without depending on the `tokensave` CLI crate.

pub mod agent_bench;
pub mod compat;
pub mod compare;
pub mod host;
pub mod index_bench;
pub mod isolation;
pub mod manifest;
pub mod mcp_bench;
pub mod report;
pub mod resolution_bench;
pub mod retrieval;
pub mod stats;
pub mod weekly;
