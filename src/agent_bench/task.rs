//! Pinned pilot tasks. Prompts and expected answers stay outside the trial
//! checkout.

use clap::ValueEnum;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub(super) enum TaskId {
    /// Patch a named function. Needs no code search.
    BuildLockPackageFields,
    /// Find a function from its behavior, then every production caller.
    SourceReaderCallers,
}

pub(super) enum Check {
    /// Compile the changed file with held-out tests.
    Patch,
    /// Compare the final answer with the exact set of `path::function` entries.
    Answer(&'static [&'static str]),
}

pub(super) struct Task {
    pub(super) id: &'static str,
    pub(super) repository: &'static str,
    pub(super) revision: &'static str,
    pub(super) prompt: &'static str,
    /// Built-in tools available to the agent.
    pub(super) tools: &'static str,
    /// Permission rules for TokenSave MCP tools. Headless runs deny the rest.
    pub(super) mcp_allowed: &'static [&'static str],
    /// TokenSave MCP tools removed from the agent's context.
    pub(super) mcp_denied: &'static [&'static str],
    pub(super) check: Check,
    pub(super) max_turns: u64,
    pub(super) trial_budget_cents: u64,
}

const BUILD_LOCK_PACKAGE_FIELDS: Task = Task {
    id: "build-lock-package-fields",
    repository: "https://github.com/tokensave-dev/tokensave-benchmarks.git",
    revision: "9074e37852f1a09d30a39d2ef88f1ac27f96c709",
    prompt: "Fix inspect_lock_package in build.rs. Cargo.lock entries with \
        different whitespace around equals must yield the same package name, version and \
        registry source as ordinary Cargo-generated entries. Match the exact requested name \
        and only read top-level fields within its package table. Preserve the current return \
        values for a missing package and for absent version/source fields, and keep the \
        build script dependency-free. Change only build.rs.",
    tools: "Read,Grep,Glob,Edit,Write,ToolSearch",
    mcp_allowed: &["mcp__tokensave"],
    mcp_denied: &[],
    check: Check::Patch,
    max_turns: 12,
    trial_budget_cents: 15,
};

/// The prompt describes behavior and names no file or symbol. The expected set
/// was read from the pinned source: the reader is `read_source_file` in
/// `src/sync.rs`, with ten call sites in eight functions and none in test code.
const SOURCE_READER_CALLERS: Task = Task {
    id: "source-reader-callers",
    repository: "https://github.com/tokensave-dev/tokensave-core.git",
    revision: "18263d38f92176f2c8f388a3238df0e37f401d6f",
    prompt: "Answer a question about this Rust repository without changing any files. One \
        shared function takes the path of a source file, reads it from disk and returns its \
        text, decoding UTF-16 files that start with a byte order mark and replacing invalid \
        UTF-8. Find that function. Then find every function under src/ that calls it \
        directly, excluding test code. Attribute a call inside a closure to the enclosing \
        named function. End your reply with a JSON array of strings, one per calling \
        function, each written as path/from/repository/root.rs::function_name using the bare \
        function name.",
    tools: "Read,Grep,Glob,ToolSearch",
    mcp_allowed: &[
        "mcp__tokensave__tokensave_body",
        "mcp__tokensave__tokensave_callees",
        "mcp__tokensave__tokensave_callers",
        "mcp__tokensave__tokensave_context",
        "mcp__tokensave__tokensave_files",
        "mcp__tokensave__tokensave_impact",
        "mcp__tokensave__tokensave_read",
        "mcp__tokensave__tokensave_search",
        "mcp__tokensave__tokensave_status",
    ],
    // `tokensave_more` only lists further tools, which include edit tools.
    mcp_denied: &[
        "mcp__tokensave__tokensave_more",
        "mcp__tokensave__tokensave_multi_str_replace",
        "mcp__tokensave__tokensave_str_replace",
    ],
    check: Check::Answer(&[
        "src/context/builder.rs::find_exact_source_candidates",
        "src/extraction_worker.rs::process_request",
        "src/grep_annotate/index.rs::decoded_size",
        "src/tokensave/extract.rs::extract_files_in_process",
        "src/tokensave/indexing.rs::artifact_file_record",
        "src/tokensave/indexing.rs::index_all_with_lock",
        "src/tokensave/indexing.rs::sync_single_files",
        "src/tokensave/indexing.rs::sync_with_lock",
    ]),
    // Haiku 4.5 ran out of 12 turns in both arms and needed up to 27 to answer.
    max_turns: 30,
    trial_budget_cents: 22,
};

impl TaskId {
    pub(super) fn task(self) -> &'static Task {
        match self {
            Self::BuildLockPackageFields => &BUILD_LOCK_PACKAGE_FIELDS,
            Self::SourceReaderCallers => &SOURCE_READER_CALLERS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_names_match_task_ids_and_search_prompt_hides_the_answer() {
        for id in TaskId::value_variants() {
            assert_eq!(id.to_possible_value().unwrap().get_name(), id.task().id);
        }
        let task = TaskId::SourceReaderCallers.task();
        let Check::Answer(expected) = task.check else {
            panic!("search task must grade the answer");
        };
        // A server-wide rule would also allow the edit tools.
        for rule in task.mcp_allowed {
            assert!(rule.starts_with("mcp__tokensave__tokensave_"));
            assert!(!task.mcp_denied.contains(rule));
        }
        assert!(!task.prompt.contains("read_source_file"));
        assert!(!task.prompt.contains("sync.rs"));
        for entry in expected {
            let (path, function) = entry.split_once("::").unwrap();
            assert!(!task.prompt.contains(path) && !task.prompt.contains(function));
        }
    }
}
