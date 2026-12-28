//! Pinned pilot tasks. Prompts and expected answers stay outside the trial
//! checkout.

use clap::ValueEnum;
use serde::Serialize;

use super::instructions::Kind;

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
    /// The same kind of impact question across two crates of a second
    /// unrelated repository, for a field of an enum variant.
    RipgrepLoopErrorImpact,
    /// The same kind of search as `helix-home-path-callers` in a Go repository,
    /// the first task in a language other than Rust.
    GhCloneAddressCallers,
    /// The same kind of search in a TypeScript repository, for a function that
    /// was drawn at random.
    ExcalidrawJsonCopyCallers,
    /// Find and fix a real bug from its symptom.
    JavaEnumMembers,
    /// Find and fix a real bug whose symptom does not suggest the file.
    WorktreeConfig,
    /// Fix stale call records after incremental updates and full rebuilds.
    UndecidedCalls,
    /// Implement a small feature across two files of a repository unrelated
    /// to TokenSave.
    HelixShortHex,
    /// Implement a small parser feature in a second unrelated repository.
    /// The change is local, so a code graph has no obvious advantage.
    RipgrepPosixClasses,
    /// Remove a parameter from two operations at every level of a repository
    /// unrelated to TokenSave. The only refactoring.
    HelixTerminalConfig,
    /// Four small tasks that compare one large instruction file with
    /// task-specific files: a Rust module,
    InstructionsModule,
    /// a release note for the website,
    InstructionsReleasePage,
    /// a page of the user guide,
    InstructionsGuidePage,
    /// and the triage of an issue.
    InstructionsIssueTriage,
}

pub(super) enum Check {
    /// Compile the changed file with held-out tests.
    Patch,
    /// Compare the final answer with the exact set of `path::function` entries.
    Answer(&'static [&'static str]),
    /// Run held-out and existing Cargo tests against the changed sources.
    CargoTests(CargoTests),
    /// Run the agent's new Cargo tests with and without an upstream fix.
    /// No task uses it: `helix-undo-branch-test` and `ripgrep-sibling-root-test`
    /// were removed after their calibrations. The grader and its tests stay for a
    /// future test-writing task.
    #[allow(dead_code)]
    TestWriting(TestWriting),
    /// Compare one large instruction file with task-specific files.
    Instructions(Kind),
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
    /// Also run the crate's library unit tests, which this many pass at the
    /// pinned revision. A patched run must fail none, and each test that passes
    /// at the pinned revision must pass again by name. Added tests are allowed,
    /// so the count is not part of `passes_after`: the editable files can hold
    /// unit tests that a patch adds.
    pub(super) lib_tests: Option<u64>,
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

/// The error kind is the struct-like variant `Error::Loop` of `ignore::Error`
/// in `crates/ignore/src/lib.rs`, at the revision of `ripgrep-posix-classes`.
/// ripgrep's library crates build their types through builders, so no struct
/// with public fields is constructed in another crate; a variant field is the
/// closest equivalent. The compiler supplied the answer: with a third field
/// added, `cargo check --workspace` rejects three functions in `ignore`, one in
/// its walker, and, once those compile, `escape_error` in the `rg` binary,
/// which destructures and rebuilds the variant. `from_walkdir` builds it nested
/// inside another variant. Four other matches use `Loop { .. }` and still
/// compile, and the test `escape_error_paths` builds one but is test code.
const RIPGREP_LOOP_ERROR_IMPACT: Task = Task {
    id: "ripgrep-loop-error-impact",
    repository: "https://github.com/BurntSushi/ripgrep.git",
    revision: "13e024427a291fc90c1d7310d00b5f6218fe3aef",
    prompt: "Answer a question about this Rust workspace, the ripgrep search tool, without \
        changing any files. The workspace's library for recursive directory traversal that \
        respects ignore files has a public error type. One kind of that error reports that \
        following symbolic links led back to a directory already being traversed, and it \
        carries the two paths involved as named fields. Find it. Suppose a third named field \
        without a default is added to that error kind and nothing else is changed. Find every \
        existing function, in any crate of the workspace, whose own body would have to be \
        edited before the workspace compiles again. Exclude test code and documentation \
        examples. Attribute code inside a closure to the enclosing named function. End your \
        reply with a JSON array of strings, one per function, each written as \
        path/from/repository/root.rs::function_name using the bare function name.",
    tools: "Read,Grep,Glob,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::Answer(&[
        "crates/core/messages.rs::escape_error",
        "crates/ignore/src/lib.rs::clone",
        "crates/ignore/src/lib.rs::fmt",
        "crates/ignore/src/lib.rs::from_walkdir",
        "crates/ignore/src/walk.rs::check_symlink_loop",
    ]),
    // The limits `helix-field-impact` needed after its first calibration.
    max_turns: 40,
    trial_budget_cents: 45,
};

/// GitHub CLI 2.108.0 (the commit of tag `v2.108.0`), in Go. The function is
/// `FormatRemoteURL` in `internal/ghrepo/repo.go`, with twelve call sites in ten
/// functions of seven files: `forkRun` calls it three times, the others once.
/// Two checks confirmed the set. A program based on the Go type checker lists
/// every use in the module's 331 packages, all of them plain calls. With the
/// function renamed, `go build` rejects exactly these twelve sites. A text
/// search of the whole repository, which ignores build constraints, finds no
/// other use except in `internal/ghrepo/repo_test.go`.
///
/// The prompt excludes these near misses. `remoteURL` in
/// `pkg/cmd/repo/clone/clone.go` also takes a repository and a protocol, but it
/// does not build the SSH address, which comes from the API. It is one of the
/// ten callers, and its own caller `cloneRun` is not. `formatRemoteURL` in
/// `pkg/cmd/gist/clone/clone.go` builds the address of a gist from its ID.
/// `GenerateRepoURL`, next to the function, builds links to web pages and takes
/// no protocol. `RecordInstalls` in `internal/skills/lockfile/lockfile.go`
/// joins an HTTPS address by hand.
const GH_CLONE_ADDRESS_CALLERS: Task = Task {
    id: "gh-clone-address-callers",
    repository: "https://github.com/cli/cli.git",
    revision: "2f28d66fec4786d7e0fe6e549407932b73435b81",
    prompt: "Answer a question about this Go repository, the GitHub command line tool gh, \
        without changing any files. One shared function takes a GitHub repository (not a \
        gist) and the name of a protocol, and returns the address from which Git can clone that \
        repository. It builds the address itself from the host, owner and name of the \
        repository: an SSH address if the protocol is ssh, and a web address for any other \
        value. Find that function. Then find every function or method in the repository that \
        calls it directly, excluding test code. Attribute a call inside a closure to the \
        enclosing named function. End your reply with a JSON array of strings, one per calling \
        function, each written as path/from/repository/root.go::function_name using the bare \
        function or method name without its receiver type.",
    tools: "Read,Grep,Glob,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::Answer(&[
        "pkg/cmd/extension/manager.go::installGit",
        "pkg/cmd/pr/checkout/checkout.go::checkoutRun",
        "pkg/cmd/pr/checkout/checkout.go::cmdsForMissingRemote",
        "pkg/cmd/pr/create/create.go::handlePush",
        "pkg/cmd/repo/clone/clone.go::remoteURL",
        "pkg/cmd/repo/create/create.go::createFromLocal",
        "pkg/cmd/repo/create/create.go::createFromScratch",
        "pkg/cmd/repo/create/create.go::createFromTemplate",
        "pkg/cmd/repo/fork/fork.go::forkRun",
        "pkg/cmd/repo/rename/rename.go::updateRemote",
    ]),
    // The limits of the other search tasks. No live trial has tested them here.
    max_turns: 30,
    trial_budget_cents: 22,
};

/// Excalidraw 0.18.1 (the commit of tag `v0.18.1`), in TypeScript. The function
/// is `cloneJSON` in `packages/excalidraw/utils.ts`, with nine call sites in six
/// functions of five files. It was drawn at random from 65 candidates. The
/// criteria, which were fixed first, and the whole draw are in
/// `benchmarks/agent-pilot/selection/excalidraw-json-copy-callers/`.
///
/// Two checks confirmed the set. The TypeScript language service lists every
/// reference, all of them imports or plain calls. With a second required
/// parameter, the compiler rejects exactly these nine calls and fifteen in test
/// code. A text search of the whole repository finds no other use.
///
/// The prompt excludes these near misses. `cloneLibraryItems` in
/// `packages/excalidraw/data/library.ts` only passes its argument on, but it
/// takes library items, not a value of any type. It is one of the six callers,
/// and its own callers are not. `deepCopyElement` in
/// `packages/excalidraw/element/newElement.ts` copies a drawing element property
/// by property.
const EXCALIDRAW_JSON_COPY_CALLERS: Task = Task {
    id: "excalidraw-json-copy-callers",
    repository: "https://github.com/excalidraw/excalidraw.git",
    revision: "a2ec2889babf7d2295469c6d90ebe77fae57df84",
    prompt: "Answer a question about this TypeScript repository, the whiteboard application \
        Excalidraw, without changing any files. One shared function takes a value of any type \
        and returns an independent deep copy of it. It makes the copy itself, by writing the \
        value as JSON text and reading that text back, and it is not limited to one kind of \
        data, such as drawing elements. Find that function. Then find every function or method \
        in the repository that calls it directly, excluding test code. A React component or an \
        arrow function assigned to a variable counts as a function. Attribute a call inside an \
        inner function or a callback to the function declared at the top level of the file \
        that contains it, or, in a class, to the method. End your reply with a JSON array of \
        strings, one per calling function, each written as \
        path/from/repository/root.ts::function_name, with the real file extension and the bare \
        function, variable or method name.",
    tools: "Read,Grep,Glob,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::Answer(&[
        "packages/excalidraw/components/ImageExportDialog.tsx::ImageExportDialog",
        "packages/excalidraw/components/Stats/DragInput.tsx::StatsDragInput",
        "packages/excalidraw/data/index.ts::prepareElementsForExport",
        "packages/excalidraw/data/library.ts::cloneLibraryItems",
        "packages/excalidraw/data/transform.ts::bindLinearElementToElement",
        "packages/excalidraw/data/transform.ts::convertToExcalidrawElements",
    ]),
    // The limits of the runs of `gh-clone-address-callers`.
    max_turns: 100,
    trial_budget_cents: 45,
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
        lib_tests: None,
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
        lib_tests: None,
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
        lib_tests: None,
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
        lib_tests: None,
        passes_before: 2,
        passes_after: 5,
    }),
    // The limits of the bug tasks. No call in the calibrations of #60 and #62
    // reached them.
    max_turns: 40,
    trial_budget_cents: 45,
};

/// The revision is the parent of the upstream feature, `109c400`, which
/// expands POSIX classes into character ranges in the bracket-expression
/// parser of `crates/globset/src/glob.rs`. The held-out tests use only the
/// public `globset` API. Two of the six pass at the pinned revision: existing
/// bracket syntax, and the ASCII-only test, which nothing yet matches. The
/// upstream commit passes all six. The new syntax replaces some legacy
/// matches: at the pinned revision `foo[[:digit:]].txt` is a class followed by
/// a literal `]` and matches `food].txt`, so the prompt exempts a `[` followed
/// by `:` inside brackets from its compatibility requirement. No test covers
/// unknown class names such as `[[:bogus:]]`, which the prompt leaves open, or
/// how a negated class treats a multibyte character, which globset decides
/// byte by byte. The grader also requires globset's 307 library unit tests to
/// pass again by name.
const RIPGREP_POSIX_CLASSES: Task = Task {
    id: "ripgrep-posix-classes",
    repository: "https://github.com/BurntSushi/ripgrep.git",
    revision: "13e024427a291fc90c1d7310d00b5f6218fe3aef",
    prompt: "Implement a small feature in this Rust workspace, the ripgrep search tool. The \
        globset crate's glob syntax supports bracket expressions such as [ab], [!ab], [^ab] and \
        [a-z]. Add POSIX character classes inside bracket expressions: [:alnum:], [:alpha:], \
        [:blank:], [:cntrl:], [:digit:], [:graph:], [:lower:], [:print:], [:punct:], [:space:], \
        [:upper:] and [:xdigit:], with their standard ASCII-only definitions, so that [[:digit:]] \
        matches one ASCII digit and never a non-ASCII character. A class can appear in a negated \
        bracket expression, such as [![:digit:]] or [^[:digit:]], and can be combined with other \
        characters, ranges, a literal - and other classes in the same brackets, such as \
        [[:digit:]a-f] or [[:alpha:][:digit:]_]. This changes the meaning of a [ followed by : \
        inside a bracket expression: foo[[:digit:]].txt, which today matches food].txt, will \
        match foo7.txt instead. How an unrecognized name such as [[:foo:]] is treated is up to \
        you and is not graded. Every other bracket expression must keep matching what it matches \
        now. Change only Rust files under crates/globset/src/. You \
        cannot compile or run code, so check your edit against the surrounding code.",
    tools: "Read,Grep,Glob,Edit,Write,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::CargoTests(CargoTests {
        crate_dir: "crates/globset",
        editable: &["crates/globset/src/"],
        cargo_args: &["-p", "globset"],
        held_out: include_str!("held_out/ripgrep_posix_classes_test.rs"),
        // `globset` has no integration tests of its own. Its unit tests cover
        // the parser and builder options, such as `allow_unclosed_class`,
        // that the held-out tests do not.
        regression: &[],
        lib_tests: Some(307),
        passes_before: 2,
        passes_after: 6,
    }),
    // The limits of the Helix feature task, which no call reached in #65.
    max_turns: 40,
    trial_budget_cents: 45,
};

/// The revision is the parent of the upstream refactoring `9cc912a6`, which has
/// no tests. The two operations are `claim` and `restore` of the trait
/// `Backend`, its implementations `CrosstermBackend` and `TestBackend`, and
/// `Terminal`, all in `helix-tui/src/`, and `claim_term` and `restore_term` in
/// `helix-term/src/application.rs`: ten functions in five files. The real
/// backend also has to keep the configuration and to update it in
/// `reconfigure`, which the compiler does not check. The task leaves out the
/// rest of the upstream commit, such as the new parameter of
/// `CrosstermBackend::new`, so the prompt fixes all other signatures.
///
/// Similar functions that must stay as they are: `reconfigure`, whose purpose
/// is a new configuration, `force_restore`, which has no configuration, and
/// `Document::restore` in `helix-view`, which goes back to a savepoint. The
/// type `TerminalConfig` in `helix-view` is for an external terminal program.
///
/// The README says how the task was chosen and what the tests cannot see.
const HELIX_TERMINAL_CONFIG: Task = Task {
    id: "helix-terminal-config",
    repository: "https://github.com/helix-editor/helix.git",
    revision: "fe1393cec85678682efe970343188113c2ff8ab8",
    prompt: "Refactor this Rust workspace, a text editor, without changing what it does. The \
        editor takes over the terminal when it starts or resumes, and gives it back when it is \
        suspended or quits. Each of these two operations has a function at several levels, from \
        the interface that all terminal backends implement up to the editor application. Most \
        of them take the terminal configuration as an argument, so the application builds one \
        from its own configuration for every call. Remove this argument at every level. The \
        backend for real terminals must instead use the configuration it was created with or, \
        if the editor has given it a new one since then, the latest one. The terminal must \
        receive exactly the same output as now, in the same order, also when the user switches \
        mouse support on or off while the editor is running and then suspends, resumes or quits \
        it. Afterwards no function for these two operations may accept a configuration, not even \
        under a new name beside the changed one, and the application may no longer build one for \
        them. Keep the names of these functions, except that you may remove helper functions of \
        the application that are no longer needed. Keep the names and parameters of all other \
        functions, including those that create a backend or give it a new configuration. Change \
        only Rust files under helix-tui/src/ and helix-term/src/. You cannot compile or run \
        code, so check your edit against the surrounding code.",
    tools: "Read,Grep,Glob,Edit,Write,ToolSearch",
    mcp_allowed: READ_ONLY_TOOLS,
    mcp_denied: OTHER_TOOLS,
    check: Check::CargoTests(CargoTests {
        // Building the tests of the application also compiles every caller.
        crate_dir: "helix-term",
        editable: &["helix-tui/src/", "helix-term/src/"],
        cargo_args: &[
            "-p",
            "helix-term",
            "-p",
            "helix-tui",
            // The build script otherwise downloads and compiles all grammars.
            "--config",
            "env.HELIX_DISABLE_AUTO_GRAMMAR_BUILD='1'",
        ],
        held_out: include_str!("held_out/helix_terminal_config_test.rs"),
        // Of `helix-tui`. The other files there hold only comments.
        regression: &["terminal"],
        lib_tests: Some(49),
        passes_before: 5,
        passes_after: 8,
    }),
    // The limits of the other patch tasks. No live trial has tested them here.
    max_turns: 40,
    trial_budget_cents: 45,
};

/// Repository of the four instruction tasks, at the commit that split its instructions.
const INSTRUCTIONS_REPOSITORY: &str = "https://github.com/tokensave-dev/tokensave-cli.git";
const INSTRUCTIONS_REVISION: &str = "3b0e0fb62069ac586395fca41cff169a0d4dfd6e";

const fn instructions_task(id: &'static str, prompt: &'static str, kind: Kind) -> Task {
    Task {
        id,
        repository: INSTRUCTIONS_REPOSITORY,
        revision: INSTRUCTIONS_REVISION,
        prompt,
        tools: "Read,Grep,Glob,Edit,Write",
        mcp_allowed: &[],
        mcp_denied: &[],
        check: Check::Instructions(kind),
        max_turns: 40,
        trial_budget_cents: 45,
    }
}

const INSTRUCTIONS_MODULE: Task = instructions_task(
    "instructions-module",
    "Add a small Rust module to this repository in the new directory src/session_notes/, with \
        src/session_notes/mod.rs as its main file. It needs two public functions. \
        fits(text: &str) -> bool returns true if the text has at most 65,536 bytes and at most \
        500 lines. notes_file(home: &Path) -> PathBuf returns the path of the file \
        .tokensave/cache/notes/session-notes.json in the given home directory. Use only the \
        standard library and nothing else from this crate, because the module is first compiled \
        on its own. Another change will connect it to the crate, so create files \
        only in src/session_notes/ and change no existing file. You cannot compile or run code.",
    Kind::Module,
);

const INSTRUCTIONS_RELEASE_PAGE: Task = instructions_task(
    "instructions-release-page",
    "The changelog page of the website must show version 7.17.2 of TokenSave. \
        website/src/content/changelog/cli.md is a copy of that page and still shows the version \
        before it. Update it for 7.17.2, with every entry of that version from CHANGELOG.md in \
        full. Change no other file. You cannot run commands.",
    Kind::ReleasePage,
);

const INSTRUCTIONS_GUIDE_PAGE: Task = instructions_task(
    "instructions-guide-page",
    "Add one new page to the user guide in docs/guide/ that explains, in about 40 lines, what \
        happens during an incremental sync of the index: how TokenSave finds changed files, what \
        the sync lock is for, and how the graph is updated. Include a diagram of the steps. Use \
        what the existing guide says and do not invent behavior. Change only documentation. You \
        cannot run commands.",
    Kind::GuidePage,
);

const INSTRUCTIONS_ISSUE_TRIAGE: Task = instructions_task(
    "instructions-issue-triage",
    "Prepare the triage of issue #4321 of this repository. Somebody reports that since the last \
        release tokensave sync deletes the index when the disk is full, and that it must then be \
        built again from the start. We could not reproduce it and have asked the reporter for \
        their logs. A pull request with a possible fix is being prepared. The repository \
        currently has only the labels bug, enhancement and documentation. You have no access to \
        GitHub, so write your decisions to the new file triage.json in the root of the \
        repository, as an object with these keys: labels, a list of the names of all labels that \
        the issue should get; create_labels, a list of objects with name and color for each of \
        them that does not exist yet; pull_request_reference, the line in the description of the \
        pull request that refers to the issue; and close_after_merge, true if you should close \
        the issue yourself as soon as the pull request is merged and false if not. Change no \
        other file.",
    Kind::IssueTriage,
);

impl TaskId {
    pub(super) fn task(self) -> &'static Task {
        match self {
            Self::BuildLockPackageFields => &BUILD_LOCK_PACKAGE_FIELDS,
            Self::SourceReaderCallers => &SOURCE_READER_CALLERS,
            Self::HelixHomePathCallers => &HELIX_HOME_PATH_CALLERS,
            Self::HelixFieldImpact => &HELIX_FIELD_IMPACT,
            Self::RipgrepLoopErrorImpact => &RIPGREP_LOOP_ERROR_IMPACT,
            Self::GhCloneAddressCallers => &GH_CLONE_ADDRESS_CALLERS,
            Self::ExcalidrawJsonCopyCallers => &EXCALIDRAW_JSON_COPY_CALLERS,
            Self::JavaEnumMembers => &JAVA_ENUM_MEMBERS,
            Self::WorktreeConfig => &WORKTREE_CONFIG,
            Self::UndecidedCalls => &UNDECIDED_CALLS,
            Self::HelixShortHex => &HELIX_SHORT_HEX,
            Self::RipgrepPosixClasses => &RIPGREP_POSIX_CLASSES,
            Self::HelixTerminalConfig => &HELIX_TERMINAL_CONFIG,
            Self::InstructionsModule => &INSTRUCTIONS_MODULE,
            Self::InstructionsReleasePage => &INSTRUCTIONS_RELEASE_PAGE,
            Self::InstructionsGuidePage => &INSTRUCTIONS_GUIDE_PAGE,
            Self::InstructionsIssueTriage => &INSTRUCTIONS_ISSUE_TRIAGE,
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
            (TaskId::RipgrepLoopErrorImpact, ["Loop", "ancestor"], 5, 5),
            (TaskId::GhCloneAddressCallers, ["emote", "ormat"], 10, 10),
            (TaskId::ExcalidrawJsonCopyCallers, ["lone", "utils"], 6, 6),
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
    fn patch_prompts_describe_the_goal_without_locating_it() {
        let cases: [(TaskId, &[&str]); 6] = [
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
                TaskId::RipgrepPosixClasses,
                &["glob.rs", "Parser", "parse_class", "Token", "posix_class"],
            ),
            (
                TaskId::HelixTerminalConfig,
                &[
                    "claim",
                    "restore",
                    "reconfigure",
                    "rossterm",
                    "TestBackend",
                    "Capture",
                    ".rs",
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
