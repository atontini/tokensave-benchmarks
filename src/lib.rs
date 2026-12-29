//! Standalone TokenSave benchmark harness consuming `tokensave-core` and
//! `tokensave-mcp` directly without depending on the `tokensave` CLI crate.

pub mod agent_bench;
pub mod compat;
pub mod compare;
pub mod corpus_bench;
pub mod cpu_profiles;
pub mod edge_probe;
pub mod graphify_bench;
pub mod host;
pub mod index_bench;
pub mod isolation;
mod lsp;
pub mod manifest;
pub mod mcp_bench;
pub mod mcp_calls;
pub mod mcp_footprint;
pub mod mcp_load;
pub mod mcp_probe;
pub mod mcp_startup;
pub mod plugin_hooks;
mod proc_tree;
mod process;
pub mod profile_overhead;
mod python_refs;
pub mod report;
pub mod resolution_bench;
pub mod resolver_precision;
pub mod retrieval;
pub mod retrieval_repos;
pub mod search_quality;
mod shared_mcp;
pub mod shutdown;
pub mod stats;
mod stdio_mcp;
pub mod token_savior;
pub mod weekly;
pub mod workspace_bench;
