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
    /// The same kind of search in a repository unrelated to TokenSave.
    HelixHomePathCallers,
    /// Predict which functions a new struct field breaks. Not a call search.
    HelixFieldImpact,
    /// Find and fix a real bug from its symptom.
    JavaEnumMembers,
    /// Find and fix a real bug whose symptom does not suggest the file.
    WorktreeConfig,
    /// Fix stale call records after incremental updates and full rebuilds.
    UndecidedCalls,
    /// Implement a small feature across two files of a repository unrelated
    /// to TokenSave.
    HelixShortHex,
    /// Write a regression test for a fixed bug. Graded by reverting the fix.
    HelixUndoBranchTest,
}

pub(super) enum Check {
    /// Compile the changed file with held-out tests.
    Patch,
    /// Compare the final answer with the exact set of `path::function` entries.
    Answer(&'static [&'static str]),
    /// Run held-out and existing Cargo tests against the changed sources.
    CargoTests(CargoTests),
    /// Run the agent's new Cargo tests with and without an upstream fix.
    TestWriting(TestWriting),
}

/// A task that asks for tests of a fixed bug. The agent's tests must pass at
/// the pinned revision, which includes the fix, and at least one must fail once
/// the fix is reverted.
pub(super) struct TestWriting {
    /// Directory of the crate whose `tests/` directory receives the agent's
    /// new test files, relative to the repository root. Empty for the root crate.
    pub(super) crate_dir: &'static str,
    /// Arguments that select the package and features for every `cargo test`.
    pub(super) cargo_args: &'static [&'static str],
    /// A `git apply` patch that reverts the fix in the sources.
    pub(super) bug: &'static str,
    /// The upstream regression test, adapted as an integration test. The
    /// grader checks the revision and the patch with it before any trial. It
    /// never grades the agent.
    pub(super) reference: &'static str,
}

/// Integration tests that grade a patch to Rust sources.
pub(super) struct CargoTests {
    /// Held-out test source, written to the `tests/` directory of `crate_dir`
    /// outside the trial checkout.
    pub(super) held_out: &'static str,
    /// Directory of the crate that holds the held-out test, relative to the
    /// repository root. Empty for the root crate.
    pub(super) crate_dir: &'static str,
    /// Directories, ending in `/`, whose `.rs` files a patch may change.
    pub(super) editable: &'static [&'static str],
    /// Arguments that select the package and features for every `cargo test`.
    pub(super) cargo_args: &'static [&'static str],
    /// Existing integration tests that must keep passing.
    pub(super) regression: &'static [&'static str],
    /// Passing tests before any change. The grader verifies this first.
    pub(super) passes_before: u64,
    pub(super) passes_after: u64,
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

/// Sources and features of a `tokensave-core` checkout for the Cargo grader.
const TOKENSAVE_SOURCES: &[&str] = &["src/"];
const TOKENSAVE_LITE: &[&str] = &["--no-default-features", "--features", "lite"];

/// The server's core read-only tools. Both arms use the same built-in tools to
/// edit, and neither can run code.
const READ_ONLY_TOOLS: &[&str] = &[
    "mcp__tokensave__tokensave_body",
    "mcp__tokensave__tokensave_callees",
    "mcp__tokensave__tokensave_callers",
    "mcp__tokensave__tokensave_context",
    "mcp__tokensave__tokensave_files",
    "mcp__tokensave__tokensave_impact",
    "mcp__tokensave__tokensave_read",
    "mcp__tokensave__tokensave_search",
    "mcp__tokensave__tokensave_status",
];

/// `tokensave_more` only lists further tools. Those include tools that edit
/// files or run tests.
const OTHER_TOOLS: &[&str] = &[
    "mcp__tokensave__tokensave_more",
    "mcp__tokensave__tokensave_multi_str_replace",
    "mcp__tokensave__tokensave_str_replace",
];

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
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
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

/// Helix 25.07.1. The function is `expand_tilde` in `helix-stdx/src/path.rs`,
/// with one call site in each of seven functions across three crates. The
/// compiler confirmed the set: marking the function deprecated in a workspace
/// check reports exactly these uses. The only other call is in a test.
const HELIX_HOME_PATH_CALLERS: Task = Task {
    id: "helix-home-path-callers",
    repository: "https://github.com/helix-editor/helix.git",
    revision: "a05c151bb6e8e9c65ec390b0ae2afe7a5efd619b",
    prompt: "Answer a question about this Rust workspace without changing any files. One \
        shared function takes a path and returns it with a leading `~` component replaced by \
        the user's home directory. It returns any other path unchanged and does not \
        substitute environment variables. Find that function. Then find every function in the \
        workspace that calls it directly, excluding test code. Attribute a call inside a \
        closure to the enclosing named function. End your reply with a JSON array of strings, \
        one per calling function, each written as path/from/repository/root.rs::function_name \
        using the bare function name.",
    tools: "Read,Grep,Glob,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::Answer(&[
        "helix-loader/src/lib.rs::prioritize_runtime_dirs",
        "helix-stdx/src/path.rs::canonicalize",
        "helix-stdx/src/path.rs::expand",
        "helix-term/src/commands/typed.rs::change_current_directory",
        "helix-term/src/commands/typed.rs::open",
        "helix-term/src/commands/typed.rs::read",
        "helix-term/src/ui/mod.rs::filename_impl",
    ]),
    // The limits of the other search task. No live trial has tested them here.
    max_turns: 30,
    trial_budget_cents: 22,
};

/// The struct is `Wrap` in `helix-tui/src/widgets/paragraph.rs`. The compiler
/// supplied the answer: with a second field added, a workspace check rejects
/// nine sites in eight functions. Both sites in `helix-tui` are patterns, not
/// initializers, and had to be repaired before `helix-term` was checked. No site
/// is itself a call, but the six `helix-term` functions also call the method that
/// takes the struct, so a call graph leads to them indirectly.
const HELIX_FIELD_IMPACT: Task = Task {
    id: "helix-field-impact",
    repository: "https://github.com/helix-editor/helix.git",
    revision: "a05c151bb6e8e9c65ec390b0ae2afe7a5efd619b",
    prompt: "Answer a question about this Rust workspace without changing any files. The \
        terminal UI code has a small options struct that controls how long text is broken over \
        several lines. Its only field says whether spaces at the start of a line are removed. \
        Find that struct. Suppose a second public field without a default is added to it and \
        nothing else is changed. Find every existing function, in any crate of the workspace, \
        whose own body would have to be edited before the workspace compiles again. Exclude \
        test code and documentation examples. Attribute code inside a closure to the enclosing \
        named function. End your reply with a JSON array of strings, one per function, each \
        written as path/from/repository/root.rs::function_name using the bare function name.",
    tools: "Read,Grep,Glob,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::Answer(&[
        "helix-term/src/ui/editor.rs::render_diagnostics",
        "helix-term/src/ui/lsp/hover.rs::render",
        "helix-term/src/ui/lsp/signature_help.rs::render",
        "helix-term/src/ui/lsp/signature_help.rs::required_size",
        "helix-term/src/ui/markdown.rs::render",
        "helix-term/src/ui/text.rs::render",
        "helix-tui/src/widgets/paragraph.rs::render",
        "helix-tui/src/widgets/paragraph.rs::required_size",
    ]),
    // The limits of the search tasks. No live trial has tested them here.
    max_turns: 30,
    trial_budget_cents: 22,
};

/// The revision is the parent of the upstream fix, `0b16a24`. The held-out file
/// is that commit's regression test.
const JAVA_ENUM_MEMBERS: Task = Task {
    id: "java-enum-members",
    repository: "https://github.com/tokensave-dev/tokensave-core.git",
    revision: "ec68b890f7b5f89735e67ce4ea1171a0f1028fab",
    prompt: "Fix a bug in this Rust repository, which indexes source code into a graph of \
        symbols and calls. After indexing a Java project, an enum and its constants are in the \
        graph, but whatever the enum declares after its constants is missing: fields, \
        constructors, methods and nested types. A method that is called only from an enum's \
        method therefore shows no callers. The interfaces that an enum implements are not \
        recorded either. Enum members and implemented interfaces must be recorded the same \
        way as those of a Java class, with the enum as the parent, including for enums nested \
        in other types. Find the cause and fix it. Change only Rust files under src/. You \
        cannot compile or run code, so check your edit against the surrounding code.",
    tools: "Read,Grep,Glob,Edit,Write,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::CargoTests(CargoTests {
        crate_dir: "",
        editable: TOKENSAVE_SOURCES,
        cargo_args: TOKENSAVE_LITE,
        held_out: include_str!("held_out/java_enum_members_test.rs"),
        regression: &["java_nested_class_test", "qualified_name_test"],
        passes_before: 10,
        passes_after: 12,
    }),
    max_turns: 40,
    // One of three Haiku 4.5 calibration trials exceeded 30 cents.
    trial_budget_cents: 45,
};

/// The revision is the parent of the upstream fix, `b831f43`, a few lines in
/// `src/tokensave/lifecycle.rs`.
const WORKTREE_CONFIG: Task = Task {
    id: "worktree-config",
    repository: "https://github.com/tokensave-dev/tokensave-core.git",
    revision: "5b7945afc671f7196b757046e88e4d5b7ce87a55",
    prompt: "Fix a bug in this Rust repository, which indexes source code into a local graph. \
        A linked Git worktree can have its own TokenSave configuration before it has an index. \
        When its index is then created automatically for the first time, and the main checkout \
        is already indexed, the worktree's settings are lost: its exclude patterns and other \
        options are replaced by those of the main checkout, so files that the worktree excludes \
        are indexed. A worktree that already has a configuration must keep it. A worktree \
        without one must still get the main checkout's settings. Find the cause and fix it. \
        Change only Rust files under src/. You cannot compile or run code, so check your edit \
        against the surrounding code.",
    tools: "Read,Grep,Glob,Edit,Write,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::CargoTests(CargoTests {
        crate_dir: "",
        editable: TOKENSAVE_SOURCES,
        cargo_args: TOKENSAVE_LITE,
        held_out: include_str!("held_out/worktree_config_test.rs"),
        regression: &["worktree_concurrency_test", "worktree_lifecycle_test"],
        passes_before: 7,
        passes_after: 8,
    }),
    max_turns: 40,
    trial_budget_cents: 45,
};

/// The revision is the parent of the upstream fix, `662e133`. The two affected
/// paths run through `src/db/queries/nodes.rs` for incremental updates and
/// `src/db/queries/clear.rs` for a full rebuild.
const UNDECIDED_CALLS: Task = Task {
    id: "undecided-calls",
    repository: "https://github.com/tokensave-dev/tokensave-core.git",
    revision: "5b7945afc671f7196b757046e88e4d5b7ce87a55",
    prompt: "Fix a bug in this Rust repository, which indexes source code into a local graph. \
        When a call could refer to several definitions and the indexer cannot decide between \
        them, it stores a record of the call and its possible targets. These records outlive the \
        code they came from. After a source file is deleted or renamed, or the calling function \
        is removed, the index still lists the old calls, and the integrity check reports errors. \
        This happens both when the index is updated incrementally and when it is rebuilt in full. \
        After either operation, the index must hold no records for callers that no longer exist \
        and must keep the records for callers that do. Find the cause and fix it. Change only \
        Rust files under src/. You cannot compile or run code, so check your edit against the \
        surrounding code.",
    tools: "Read,Grep,Glob,Edit,Write,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::CargoTests(CargoTests {
        crate_dir: "",
        editable: TOKENSAVE_SOURCES,
        cargo_args: TOKENSAVE_LITE,
        held_out: include_str!("held_out/undecided_calls_test.rs"),
        regression: &["csharp_overload_partial_test", "qualified_name_test"],
        passes_before: 7,
        passes_after: 12,
    }),
    max_turns: 40,
    trial_budget_cents: 45,
};

/// The revision is the parent of the upstream feature, `e3fd0b17`, which
/// changes `Color::from_hex` in `helix-view/src/graphics.rs` and
/// `ThemePalette::string_to_rgb` in `helix-view/src/theme.rs`. The held-out
/// tests are adapted from that commit's unit tests and use only the public API.
/// Two of the five pass at the pinned revision, and three when only the first
/// file is changed. The upstream commit passes four: it slices `#RGBA` at byte
/// 4 before checking the digits, so a malformed color with a multibyte
/// character there panics instead of being ignored. Slicing with `str::get`
/// passes all five.
const HELIX_SHORT_HEX: Task = Task {
    id: "helix-short-hex",
    repository: "https://github.com/helix-editor/helix.git",
    revision: "0e4677bcafd587e33c6f9db1617a587a40dd5fb6",
    prompt: "Implement a small feature in this Rust workspace, a text editor. Color themes \
        accept hexadecimal colors written as #RRGGBB, and as #RRGGBBAA with the alpha digits \
        ignored. Add the CSS shorthand forms: #RGB, where each digit is repeated, so that #abc \
        means #aabbcc, and #RGBA, which is #RGB with an alpha digit that is also ignored. Both \
        work wherever a theme accepts a hexadecimal color, including palette entries, in upper \
        or lower case. The public function that turns a hexadecimal string into a color must \
        accept #RGB as well as #RRGGBB, and still return nothing for every other length, \
        including #RGBA, and for any character that is not a hexadecimal digit. A theme must \
        keep ignoring a malformed color and must never panic on one, including a color that \
        contains non-ASCII characters. Change only Rust files under helix-view/src/. You \
        cannot compile or run code, so check your edit against the surrounding code.",
    tools: "Read,Grep,Glob,Edit,Write,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::CargoTests(CargoTests {
        crate_dir: "helix-view",
        editable: &["helix-view/src/"],
        cargo_args: &["-p", "helix-view"],
        held_out: include_str!("held_out/helix_short_hex_test.rs"),
        // `helix-view` has no integration tests of its own.
        regression: &[],
        passes_before: 2,
        passes_after: 5,
    }),
    // The limits of the bug tasks. No call in the calibrations of #60 and #62
    // reached them.
    max_turns: 40,
    trial_budget_cents: 45,
};

/// The revision is the upstream fix `199fb1bd`, four lines in
/// `History::undo` in `helix-core/src/history.rs`. Its parent has the bug. The
/// reference test is that commit's unit test, rewritten for the public API.
const HELIX_UNDO_BRANCH_TEST: Task = Task {
    id: "helix-undo-branch-test",
    repository: "https://github.com/helix-editor/helix.git",
    revision: "199fb1bd8a5dd5248989f6d3459cfcb8abcca71a",
    prompt: "Write a regression test for a bug that is already fixed in this Rust workspace, a \
        text editor. The editor keeps each document's undo history as a tree: undoing and then \
        making a new edit starts a new branch, and the :earlier and :later commands move back \
        and forward in time across branches. The bug was this: after :earlier moved the document \
        back onto an older branch, an undo followed by a redo did not return to the state before \
        the undo but jumped to the newest branch. One sequence that shows it: starting from a \
        document, make an edit, make a second edit, undo it, and make a third edit, which starts \
        a new branch. Going one step earlier now shows the document after the second edit. An \
        undo followed by a redo must show that document again; with the bug, the redo showed the \
        document after the third edit. Write tests in one or more new files directly \
        in helix-core/tests/ that use only the public API of the helix-core crate. They must \
        pass with the current code and at least one must fail if the bug came back. Do not \
        change any existing file. You cannot compile or run code, so check your tests against \
        the code they call.",
    tools: "Read,Grep,Glob,Edit,Write,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::TestWriting(TestWriting {
        crate_dir: "helix-core",
        cargo_args: &["-p", "helix-core"],
        bug: include_str!("held_out/helix_undo_branch_bug.patch"),
        reference: include_str!("held_out/helix_undo_branch_reference.rs"),
    }),
    // The limits of the bug tasks. No call in the calibrations of #60 and #62
    // reached them.
    max_turns: 40,
    trial_budget_cents: 45,
};

impl TaskId {
    pub(super) fn task(self) -> &'static Task {
        match self {
            Self::BuildLockPackageFields => &BUILD_LOCK_PACKAGE_FIELDS,
            Self::SourceReaderCallers => &SOURCE_READER_CALLERS,
            Self::HelixHomePathCallers => &HELIX_HOME_PATH_CALLERS,
            Self::HelixFieldImpact => &HELIX_FIELD_IMPACT,
            Self::JavaEnumMembers => &JAVA_ENUM_MEMBERS,
            Self::WorktreeConfig => &WORKTREE_CONFIG,
            Self::UndecidedCalls => &UNDECIDED_CALLS,
            Self::HelixShortHex => &HELIX_SHORT_HEX,
            Self::HelixUndoBranchTest => &HELIX_UNDO_BRANCH_TEST,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_names_match_task_ids_and_search_prompts_hide_the_answer() {
        for id in TaskId::value_variants() {
            assert_eq!(id.to_possible_value().unwrap().get_name(), id.task().id);
        }
        let cases = [
            (
                TaskId::SourceReaderCallers,
                ["read_source_file", "sync.rs"],
                8,
                8,
            ),
            (TaskId::HelixHomePathCallers, ["tilde", "path.rs"], 7, 7),
            (TaskId::HelixFieldImpact, ["rap", "trim"], 8, 3),
        ];
        for (id, hints, callers, distinct_names) in cases {
            let task = id.task();
            let Check::Answer(expected) = task.check else {
                panic!("search task must grade the answer");
            };
            assert_eq!(expected.len(), callers);
            let names: std::collections::BTreeSet<_> = expected
                .iter()
                .filter_map(|entry| entry.rsplit_once("::"))
                .map(|(_, name)| name)
                .collect();
            assert_eq!(names.len(), distinct_names, "{}", task.id);
            // A server-wide rule would also allow the edit tools.
            for rule in task.mcp_allowed {
                assert!(rule.starts_with("mcp__tokensave__tokensave_"));
                assert!(!task.mcp_denied.contains(rule));
            }
            for hint in hints {
                assert!(!task.prompt.contains(hint), "{}: {hint}", task.id);
            }
            for entry in expected {
                let (path, function) = entry.split_once("::").unwrap();
                assert!(!task.prompt.contains(path) && !task.prompt.contains(function));
            }
        }
    }

    #[test]
    fn bug_prompts_describe_the_symptom_without_locating_it() {
        let cases: [(TaskId, &[&str]); 5] = [
            (
                TaskId::JavaEnumMembers,
                &["java_extractor", "extract", "enum_body", ".rs"],
            ),
            (
                TaskId::WorktreeConfig,
                &[
                    "lifecycle",
                    "seed",
                    "ensure_initialized",
                    "save_config",
                    ".rs",
                ],
            ),
            (
                TaskId::UndecidedCalls,
                &["mbigu", "ORPHAN", "clear", "delete_", "queries", ".rs"],
            ),
            (
                TaskId::HelixShortHex,
                &[
                    "graphics",
                    "theme.rs",
                    "from_hex",
                    "string_to_rgb",
                    "nibble",
                    "Palette",
                ],
            ),
            (
                TaskId::HelixUndoBranchTest,
                &[
                    "history.rs",
                    "last_child",
                    "UndoKind",
                    "commit_revision",
                    "History",
                ],
            ),
        ];
        for (id, hints) in cases {
            let task = id.task();
            for hint in hints {
                assert!(!task.prompt.contains(hint), "{}: {hint}", task.id);
            }
            assert_eq!(task.mcp_allowed, READ_ONLY_TOOLS);
        }
    }
}
