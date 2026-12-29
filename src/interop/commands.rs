//! What the optimizer's rewrite keeps of a command's output.

use std::process::Stdio;
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};

use super::hooks::Decision;
use super::output::{self, Change};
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
    /// The command reported an error and the rewrite prints nothing.
    pub(super) error_lost: bool,
}

async fn rewrite(
    sandbox: &Sandbox,
    root: &std::path::Path,
    command: &str,
) -> Result<Option<String>> {
    let input = json!({"command": command});
    let decision = sandbox
        .hook(root, "rtk", &["hook", "claude"], "Bash", &input)
        .await?;
    Ok(match decision {
        Decision::Rewrite(rewritten) => Some(rewritten),
        _ => None,
    })
}

pub(super) async fn compare(
    sandbox: &Sandbox,
    root: &std::path::Path,
    repo: &str,
) -> Result<Vec<Comparison>> {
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
        comparisons.push(Comparison {
            command: command.to_owned(),
            change: output::change(&bare.run.stdout, &after.run.stdout),
            exit: bare.run.exit,
            rewritten_exit: after.run.exit,
            lines: bare.run.stdout.lines().count(),
            rewritten_lines: after.run.stdout.lines().count(),
            bytes: bare.run.stdout.len(),
            rewritten_bytes: after.run.stdout.len(),
            says_left_out: rewritten.is_some() && output::says_it_left_lines_out(&after.run.stdout),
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
    pub(super) bytes: usize,
    pub(super) says_left_out: bool,
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

fn grep(name: &str, extensions: &[String]) -> String {
    let includes: Vec<String> = extensions
        .iter()
        .map(|extension| format!("--include={}", quoted(&format!("*{extension}"))))
        .collect();
    format!("grep -rnF {} -e {} .", includes.join(" "), quoted(name))
}

struct Search {
    named: usize,
    bytes: usize,
    results: usize,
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
    let known = score::Answers {
        relevant: answers.to_vec(),
        ..score::Answers::default()
    };
    let share = score::coverage(&found, &known, Level::Symbol);
    Ok(Search {
        named: (share * answers.len() as f64).round() as usize,
        bytes: responses::text_blocks(&text)?.iter().map(String::len).sum(),
        results: found.len(),
    })
}

pub(super) async fn answers(
    sandbox: &Sandbox,
    root: &std::path::Path,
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

        let of = |arm, named, bytes, says_left_out| Answer {
            repo: repo.name.clone(),
            id: query.id.clone(),
            category: query.category.clone(),
            arm,
            answers: relevant.len(),
            named,
            bytes,
            says_left_out,
        };
        let native_named = output::named(&relevant, &output::locations(&native.run.stdout));
        let optimized_found = output::locations(&optimized.run.stdout);
        let optimized_named = output::named(&relevant, &optimized_found);
        let left_out = output::says_it_left_lines_out(&optimized.run.stdout);
        rows.push(of(
            Arm::Native,
            native_named,
            native.run.stdout.len(),
            false,
        ));
        rows.push(of(
            Arm::Optimizer,
            optimized_named,
            optimized.run.stdout.len(),
            left_out,
        ));
        rows.push(of(Arm::TokenSave, tokensave.named, tokensave.bytes, false));
        // An agent sees an empty answer. It cannot see a wrong one.
        rows.push(if tokensave.results == 0 {
            of(
                Arm::Combined,
                optimized_named,
                tokensave.bytes + optimized.run.stdout.len(),
                left_out,
            )
        } else {
            of(Arm::Combined, tokensave.named, tokensave.bytes, false)
        });
    }
    server.close().await;
    Ok((rows, accounting))
}

/// Commands in the optimizer's own savings record.
pub(super) async fn optimizer_recorded(sandbox: &Sandbox, root: &std::path::Path) -> Result<u64> {
    let text = sandbox
        .step(root, "rtk", &["gain", "--format", "json"])
        .await?;
    let gain: Value = serde_json::from_str(&text)?;
    gain["summary"]["total_commands"]
        .as_u64()
        .ok_or_else(|| format!("no command count in: {text}").into())
}

/// Calls in TokenSave's own savings ledger.
pub(super) async fn tokensave_recorded(sandbox: &Sandbox, root: &std::path::Path) -> Result<u64> {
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
            r"grep -rnF --include='*.rs' -e 'it'\''s' ."
        );
    }
}
