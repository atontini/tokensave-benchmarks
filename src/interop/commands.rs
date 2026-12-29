//! What the optimizer's rewrite keeps of a command's output.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};

use super::hooks::Decision;
use super::output::{self, Change, Paths, Recovery};
use super::report::Accounting;
use super::{Result, Sandbox};
use crate::search_quality::responses;
use crate::search_quality::score::{self, Level, Target};
use crate::search_quality::{Query, Repo};
use crate::stdio_mcp::StdioMcp;

/// Longest wait for the server to start.
const START_DEADLINE: Duration = Duration::from_secs(120);

/// Query categories whose answer is a definition that has a name.
const NAME_CATEGORIES: [&str; 4] = ["exact", "look-alike", "partial", "qualified"];

/// Searches, reads, listings and failures, on ripgrep.
const COMMANDS: [&str; 16] = [
    "grep -rn Searcher crates",
    "grep -rn Searcher crates | wc -l",
    "grep -rc Searcher crates/printer",
    "grep -rl Searcher crates",
    "grep -rn -A2 'fn searcher' crates/core",
    "rg -n Searcher crates",
    "rg -c Searcher crates/printer",
    "rg -l Searcher crates",
    "find . -name '*.rs'",
    "cat crates/core/search.rs",
    "head -20 crates/core/search.rs",
    "grep -rn zzzqqq crates",
    "grep -rn -E '(' crates/core/main.rs",
    "grep -n x no-such-file",
    "cat no-such-file",
    "ls no-such-file",
];

/// Matches that an agent can see.
#[derive(Debug, Serialize)]
pub(super) struct Matches {
    /// Those of the command.
    pub(super) all: usize,
    /// Those in the rewritten command's output.
    pub(super) printed: usize,
    /// Those after also running the commands that its notes give.
    pub(super) recoverable: usize,
}

/// Runs the recovery commands in the notes of an output.
async fn recover(sandbox: &Sandbox, root: &Path, printed: &str) -> Result<String> {
    let mut recovered = String::new();
    for recovery in output::recoveries(printed)? {
        let done = match &recovery {
            Recovery::Tail { from, log } => {
                let log = sandbox.iso.home.join(".local/share").join(log);
                let arguments = [
                    OsString::from("-n"),
                    OsString::from(format!("+{from}")),
                    log.into_os_string(),
                ];
                sandbox.execute(root, "tail", &arguments, None).await?
            }
            Recovery::Recall(hash) => {
                sandbox
                    .execute(root, "rtk", &["recall", hash], None)
                    .await?
            }
        };
        if done.run.exit != Some(0) {
            let exit = done.run.exit;
            return Err(format!("{recovery:?} failed with exit {exit:?}").into());
        }
        recovered.push_str(&done.run.stdout);
        recovered.push('\n');
    }
    Ok(recovered)
}

#[derive(Debug, Serialize)]
pub(super) struct Comparison {
    pub(super) command: String,
    /// Absent where the optimizer leaves the command alone.
    pub(super) rewritten: Option<String>,
    pub(super) change: Change,
    pub(super) exit: Option<i32>,
    pub(super) rewritten_exit: Option<i32>,
    pub(super) lines: usize,
    pub(super) rewritten_lines: usize,
    pub(super) bytes: usize,
    pub(super) rewritten_bytes: usize,
    pub(super) says_left_out: bool,
    /// Lines of the command that the rewrite prints unchanged.
    pub(super) kept: usize,
    /// The one line of a command that prints one, when the rewrite changes it.
    pub(super) value: Option<(String, String)>,
    /// Matches as `path:line` in the output, where there are any.
    pub(super) matches: Option<Matches>,
    /// The command reported an error and the rewrite prints nothing.
    pub(super) error_lost: bool,
}

fn one_line(text: &str) -> Option<String> {
    let mut lines = text.lines();
    match (lines.next(), lines.next()) {
        (Some(line), None) => Some(line.trim().to_owned()),
        _ => None,
    }
}

async fn rewrite(sandbox: &Sandbox, root: &Path, command: &str) -> Result<Option<String>> {
    let input = json!({"command": command});
    let decision = sandbox
        .hook(root, "rtk", &["hook", "claude"], "Bash", &input)
        .await?;
    Ok(match decision {
        Decision::Rewrite(rewritten) => Some(rewritten),
        _ => None,
    })
}

pub(super) async fn compare(sandbox: &Sandbox, root: &Path, repo: &str) -> Result<Vec<Comparison>> {
    let mut comparisons = Vec::new();
    if repo != "ripgrep" {
        return Ok(comparisons);
    }
    for command in COMMANDS {
        let rewritten = rewrite(sandbox, root, command).await?;
        let bare = sandbox.shell(root, command).await?;
        let other = match &rewritten {
            Some(rewritten) => Some(sandbox.shell(root, rewritten).await?),
            None => None,
        };
        let after = other.as_ref().unwrap_or(&bare);
        let change = output::change(&bare.run.stdout, &after.run.stdout);
        let left_out = rewritten.is_some()
            && change != Change::Identical
            && output::says_it_left_lines_out(&after.run.stdout);
        let all = output::locations(&bare.run.stdout);
        let matches = if all.is_empty() {
            None
        } else {
            let printed = output::locations(&after.run.stdout);
            let recovered = recover(sandbox, root, &after.run.stdout).await?;
            let recoverable: BTreeSet<_> = printed
                .union(&output::locations(&recovered))
                .cloned()
                .collect();
            Some(Matches {
                all: all.len(),
                printed: all.intersection(&printed).count(),
                recoverable: all.intersection(&recoverable).count(),
            })
        };
        let value = match (one_line(&bare.run.stdout), one_line(&after.run.stdout)) {
            (Some(bare), Some(after)) if bare != after => Some((bare, after)),
            _ => None,
        };
        comparisons.push(Comparison {
            command: command.to_owned(),
            change,
            kept: output::kept(&bare.run.stdout, &after.run.stdout),
            value,
            matches,
            exit: bare.run.exit,
            rewritten_exit: after.run.exit,
            lines: bare.run.stdout.lines().count(),
            rewritten_lines: after.run.stdout.lines().count(),
            bytes: bare.run.stdout.len(),
            rewritten_bytes: after.run.stdout.len(),
            says_left_out: left_out,
            error_lost: !bare.stderr.is_empty()
                && after.stderr.is_empty()
                && after.run.stdout.is_empty(),
            rewritten,
        });
    }
    Ok(comparisons)
}

/// Ways to look up one name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Arm {
    /// `grep`.
    Native,
    /// The optimizer's rewrite of that `grep`.
    Optimizer,
    /// `tokensave_search`.
    TokenSave,
    /// `tokensave_search`, then the rewritten `grep` if it returns nothing.
    Combined,
}

#[derive(Debug, Serialize)]
pub(super) struct Answer {
    pub(super) repo: String,
    pub(super) id: String,
    pub(super) category: String,
    pub(super) arm: Arm,
    /// Definitions that answer the query.
    pub(super) answers: usize,
    /// How many of them the output names with their line.
    pub(super) named: usize,
    /// As `named`, after also running the commands that the optimizer's notes
    /// give. Sizes do not include what those commands print.
    pub(super) named_after_notes: usize,
    /// As `named_after_notes`, also counting shortened paths.
    pub(super) named_with_shortened: usize,
    pub(super) bytes: usize,
    /// The response says that it holds only part of the matches.
    pub(super) says_left_out: bool,
    /// The combined lookup also ran the `grep`.
    pub(super) fell_back: bool,
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

fn grep(name: &str, extensions: &[String]) -> String {
    let includes: Vec<String> = extensions
        .iter()
        .map(|extension| format!("--include={}", quoted(&format!("*{extension}"))))
        .collect();
    // Without case, as the search quality baseline does.
    format!("grep -rniF {} -e {} .", includes.join(" "), quoted(name))
}

struct Search {
    /// Whether the results cover each answer.
    named: Vec<bool>,
    bytes: usize,
    results: usize,
    cut: bool,
}

/// What the rewritten `grep` shows for one query.
struct Grep {
    printed: BTreeSet<(String, u32)>,
    /// With what the recovery commands print.
    recoverable: BTreeSet<(String, u32)>,
    bytes: usize,
    left_out: bool,
}

/// The lookup that also ran `grep`, for a search that is empty or partial.
fn combined(base: Answer, relevant: &[Target], search: &Search, grep: &Grep) -> Answer {
    let either = |found, paths| output::named_by_either(relevant, &search.named, found, paths);
    Answer {
        named: either(&grep.printed, Paths::Full),
        named_after_notes: either(&grep.recoverable, Paths::Full),
        named_with_shortened: either(&grep.recoverable, Paths::OrShortened),
        bytes: search.bytes + grep.bytes,
        says_left_out: search.cut || grep.left_out,
        fell_back: true,
        ..base
    }
}

async fn search(server: &mut StdioMcp, query: &str, answers: &[Target]) -> Result<Search> {
    let limit = score::CUT;
    let ranked = server
        .call(
            "tokensave_search",
            &json!({"query": query, "limit": limit, "format": "json"}),
        )
        .await?;
    let found = responses::search(&responses::text_blocks(&ranked)?)?;
    let text: Value = server
        .call("tokensave_search", &json!({"query": query, "limit": limit}))
        .await?;
    let named = answers
        .iter()
        .map(|answer| {
            let one = score::Answers {
                relevant: vec![answer.clone()],
                ..score::Answers::default()
            };
            score::coverage(&found, &one, Level::Symbol) > 0.0
        })
        .collect();
    let text = responses::text_blocks(&text)?.concat();
    Ok(Search {
        named,
        bytes: text.len(),
        results: found.len(),
        cut: output::search_was_cut(&text),
    })
}

pub(super) async fn answers(
    sandbox: &Sandbox,
    root: &Path,
    repo: &Repo,
    queries: &[&Query],
) -> Result<(Vec<Answer>, Accounting)> {
    let mut command = sandbox.command(root, "tokensave");
    command.stderr(Stdio::null());
    let mut server = StdioMcp::spawn(command, root, false)?;
    server
        .initialize(
            "2025-03-26",
            "tokensave-bench",
            env!("CARGO_PKG_VERSION"),
            START_DEADLINE,
        )
        .await?;

    let mut rows = Vec::new();
    let mut accounting = Accounting {
        repo: repo.name.clone(),
        ..Accounting::default()
    };
    for query in queries {
        let Some(name) = query.identifier() else {
            continue;
        };
        if !NAME_CATEGORIES.contains(&query.category.as_str()) {
            continue;
        }
        let relevant = query.answers()?.relevant;
        let command = grep(name, &repo.extensions);
        let native = sandbox.shell(root, &command).await?;
        let rewritten = rewrite(sandbox, root, &command)
            .await?
            .ok_or_else(|| format!("the optimizer did not rewrite: {command}"))?;
        let optimized = sandbox.shell(root, &rewritten).await?;
        accounting.optimizer_ran += 1;
        let tokensave = search(&mut server, &query.query, &relevant).await?;
        accounting.tokensave_called += 2;

        let native_found = output::locations(&native.run.stdout);
        let printed = output::locations(&optimized.run.stdout);
        let recovered = recover(sandbox, root, &optimized.run.stdout).await?;
        let recoverable: BTreeSet<_> = printed
            .union(&output::locations(&recovered))
            .cloned()
            .collect();
        let left_out = output::says_it_left_lines_out(&optimized.run.stdout);
        let of = |arm, named, bytes| Answer {
            repo: repo.name.clone(),
            id: query.id.clone(),
            category: query.category.clone(),
            arm,
            answers: relevant.len(),
            named,
            named_after_notes: named,
            named_with_shortened: named,
            bytes,
            says_left_out: false,
            fell_back: false,
        };
        let by_search = tokensave.named.iter().filter(|&&named| named).count();
        rows.push(of(
            Arm::Native,
            output::named(&relevant, &native_found, Paths::Full),
            native.run.stdout.len(),
        ));
        rows.push(Answer {
            named_after_notes: output::named(&relevant, &recoverable, Paths::Full),
            named_with_shortened: output::named(&relevant, &recoverable, Paths::OrShortened),
            says_left_out: left_out,
            ..of(
                Arm::Optimizer,
                output::named(&relevant, &printed, Paths::Full),
                optimized.run.stdout.len(),
            )
        });
        rows.push(Answer {
            says_left_out: tokensave.cut,
            ..of(Arm::TokenSave, by_search, tokensave.bytes)
        });
        // An agent sees that a search is empty or incomplete. It cannot see
        // that it is wrong.
        let grep = Grep {
            bytes: optimized.run.stdout.len(),
            left_out,
            printed,
            recoverable,
        };
        let by_both = of(Arm::Combined, by_search, tokensave.bytes);
        rows.push(if tokensave.results == 0 || tokensave.cut {
            combined(by_both, &relevant, &tokensave, &grep)
        } else {
            by_both
        });
    }
    server.close().await;
    Ok((rows, accounting))
}

/// Commands in the optimizer's own savings record.
pub(super) async fn optimizer_recorded(
    sandbox: &Sandbox,
    root: &Path,
    accounting: &mut Accounting,
) -> Result<()> {
    let text = sandbox
        .step(root, "rtk", &["gain", "--format", "json"])
        .await?;
    let gain: Value = serde_json::from_str(&text)?;
    accounting.optimizer_recorded = gain["summary"]["total_commands"]
        .as_u64()
        .ok_or_else(|| format!("no command count in: {text}"))?;
    // Absent before the optimizer counted these apart.
    accounting.optimizer_oversized = gain["summary"]["oversized_excluded"]
        .as_u64()
        .unwrap_or_default();
    Ok(())
}

/// Calls in TokenSave's own savings ledger.
pub(super) async fn tokensave_recorded(sandbox: &Sandbox, root: &Path) -> Result<u64> {
    let text = sandbox
        .step(root, "tokensave", &["gain", "--all", "--json"])
        .await?;
    let gain: Value = serde_json::from_str(&text)?;
    gain["calls"]
        .as_u64()
        .ok_or_else(|| format!("no call count in: {text}").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_a_name_and_keeps_to_the_language() {
        assert_eq!(
            grep("it's", &[".rs".to_owned()]),
            r"grep -rniF --include='*.rs' -e 'it'\''s' ."
        );
    }

    #[test]
    fn says_partial_when_the_search_was_cut_and_the_grep_was_not() {
        let relevant = ["a.rs:1:f".parse::<Target>().expect("target")];
        let search = Search {
            named: vec![false],
            bytes: 10,
            results: 10,
            cut: true,
        };
        let grep = Grep {
            printed: output::locations("a.rs:1:x"),
            recoverable: output::locations("a.rs:1:x"),
            bytes: 5,
            left_out: false,
        };
        let base = Answer {
            repo: String::new(),
            id: String::new(),
            category: String::new(),
            arm: Arm::Combined,
            answers: 1,
            named: 0,
            named_after_notes: 0,
            named_with_shortened: 0,
            bytes: 10,
            says_left_out: false,
            fell_back: false,
        };

        let row = combined(base, &relevant, &search, &grep);

        assert!(row.says_left_out);
        assert_eq!((row.named, row.bytes), (1, 15));
    }
}
