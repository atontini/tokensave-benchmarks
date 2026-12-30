//! The interoperability report.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Serialize;
use serde_json::Value;

use super::commands::{Answer, Arm, Comparison};
use super::hooks::{self, Decision};
use super::install;
use super::output::Change;
use super::settings::{Action, Owner};
use crate::manifest::RunManifest;

/// What each tool recorded of what ran.
#[derive(Debug, Default, Serialize)]
pub(super) struct Accounting {
    pub(super) repo: String,
    pub(super) optimizer_ran: usize,
    pub(super) optimizer_recorded: u64,
    /// Outputs that the optimizer leaves out of its count for their size.
    pub(super) optimizer_oversized: u64,
    pub(super) tokensave_called: usize,
    pub(super) tokensave_recorded: u64,
}

#[derive(Debug, Serialize)]
pub(super) struct Measured {
    pub(super) versions: Value,
    pub(super) hooks: Vec<hooks::Row>,
    pub(super) install: Vec<install::Row>,
    pub(super) commands: Vec<Comparison>,
    pub(super) answers: Vec<Answer>,
    pub(super) accounting: Vec<Accounting>,
}

impl Measured {
    /// Installation preserves configuration, hooks rewrite once, and exit codes agree.
    pub(super) fn passed(&self) -> bool {
        self.install.iter().all(|row| row.violations.is_empty())
            && self.hooks.iter().all(|row| !row.wraps_twice)
            && self
                .commands
                .iter()
                .all(|row| row.exit == row.rewritten_exit)
    }
}

pub(super) fn disclosures() -> Vec<String> {
    [
        "No agent or model runs. The hook events and commands are the ones written in the benchmark, so this says nothing about how often an agent produces them, how it reacts, or what a task costs.",
        "The combined result of two hooks assumes what the Claude Code documentation states: hooks of one event run in parallel and a denial wins over other decisions. It was not observed in a live session.",
        "Codex is only partly checked: TokenSave's Codex hook is asked, but not the optimizer's Codex hook or either Codex installation, and no rule for combining them is assumed. Installation and removal are checked for Claude Code.",
        "Each tool is checked with its default settings. The optimizer's proxy daemon and custom filters are not used.",
        "A definition counts as named when the output has its path and line, or when a search result covers it.",
        "The optimizer shortens long paths to `.../`. An agent cannot open such a path, so it counts only in the column that says so, which matches the line and the parts of the path that are left.",
        "`proxy` and `bypass` are the optimizer's ways to run a command without filtering. A user may want TokenSave to leave those alone too; the run does not judge that.",
        "The command missing from the optimizer's count for ripgrep is the read of a file that does not exist. RTK 0.43.0 and 1.4.0 do not record it, which was checked by hand.",
        "The lookups are the exact, look-alike, partial and qualified name queries of search quality. Those limited to a directory or a file are left out.",
        "For a qualified name grep and the rewritten grep get the bare name, and tokensave_search gets the qualified one, so their sizes for these queries are not for the same request.",
        "grep ignores case and reads only files of the repository's language. tokensave_search also returns documentation and configuration files, and at most ten results.",
        "The combined lookup is a fixed rule, not an agent: tokensave_search, then also the rewritten grep if the search returns nothing or says that more matches exist. The rule first waited for an empty result only, which never happened, and was changed after that.",
        "Sizes are bytes of standard output or of the response text, without what the recovery commands print. No tokens were measured.",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn cell(text: &str) -> String {
    format!("`{}`", text.replace('|', "\\|"))
}

fn decision(decision: &Decision) -> String {
    match decision {
        Decision::Silent => "—".to_owned(),
        Decision::Advise => "advises".to_owned(),
        Decision::Deny => "denies".to_owned(),
        Decision::Rewrite(command) => format!("rewrites to {}", cell(command)),
    }
}

fn together(row: &hooks::Row) -> String {
    if !row.runs {
        return "does not run".to_owned();
    }
    if row.composed.denied {
        return "denied".to_owned();
    }
    let command = match &row.composed.rewritten {
        Some(command) => format!("runs {}", cell(command)),
        None => "runs as asked".to_owned(),
    };
    if row.composed.advised {
        format!("{command}, with advice")
    } else {
        command
    }
}

fn hook_tables(out: &mut String, rows: &[hooks::Row]) {
    out.push_str("## Hooks\n\n| Tool | Call | TokenSave (Claude) | TokenSave (Codex) | Optimizer | Both |\n|---|---|---|---|---|---|\n");
    for row in rows {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} |",
            row.tool,
            cell(&row.call),
            decision(&row.tokensave),
            decision(&row.codex),
            decision(&row.optimizer),
            together(row),
        );
    }
    let missed = hooks::missed_in_a_wrapper(rows);
    let not_run: Vec<&hooks::Row> = rows.iter().filter(|row| !row.runs).collect();
    let _ = writeln!(
        out,
        "\nWrapped forms that this optimizer version does not run, not counted below: {}",
        not_run.len()
    );
    for row in not_run {
        let _ = writeln!(out, "- {}", cell(&row.call));
    }
    let _ = writeln!(
        out,
        "\nWrapped commands that TokenSave treats differently from the command inside: {}",
        missed.len()
    );
    for row in missed {
        let _ = writeln!(out, "- {}", cell(&row.call));
    }
    let twice = rows.iter().filter(|row| row.wraps_twice).count();
    let changed: Vec<&hooks::Row> = rows
        .iter()
        .filter(|row| {
            row.tokensave_after_rewrite
                .as_ref()
                .is_some_and(|after| *after != row.tokensave)
        })
        .collect();
    let _ = writeln!(out, "\nRewrites that the optimizer rewrites again: {twice}");
    let _ = writeln!(
        out,
        "\nCalls where TokenSave decides differently on the optimizer's rewrite: {}",
        changed.len()
    );
    for row in changed {
        let _ = writeln!(out, "- {}", cell(&row.call));
    }
}

fn install_table(out: &mut String, rows: &[install::Row]) {
    out.push_str("\n## Install and removal\n\n| Order | Step | Configuration entries afterwards | Problems |\n|--:|---|--:|---|\n");
    for row in rows {
        let tool = match row.step.owner {
            Owner::TokenSave => "TokenSave",
            Owner::Optimizer => "optimizer",
        };
        let action = match row.step.action {
            Action::Install => "install",
            Action::Remove => "remove",
        };
        let problems = if row.violations.is_empty() {
            "none".to_owned()
        } else {
            row.violations.join("; ")
        };
        let count = row.entries.len();
        let _ = writeln!(
            out,
            "| {} | {action} {tool} | {count} | {problems} |",
            row.sequence
        );
    }
}

fn command_table(out: &mut String, rows: &[Comparison]) {
    if rows.is_empty() {
        return;
    }
    out.push_str("\n## Commands as rewritten\n\n| Command | Runs as | Output | Lines | Lines printed unchanged | Matches printed, of all | With the recovery notes | Bytes | Exit | Says lines were left out | Error lost |\n|---|---|---|--:|--:|--:|--:|--:|--:|---|---|\n");
    let yes = |value: bool| if value { "yes" } else { "no" };
    let code = |exit: Option<i32>| exit.map_or("?".to_owned(), |exit| exit.to_string());
    for row in rows {
        let runs = row
            .rewritten
            .as_deref()
            .map_or("unchanged".to_owned(), cell);
        let change = match (&row.value, row.change) {
            (Some((bare, after)), _) => format!("{} becomes {}", cell(bare), cell(after)),
            (None, Change::Identical) => "same".to_owned(),
            (None, Change::Reordered) => "same lines, other order".to_owned(),
            (None, Change::Different) => "different".to_owned(),
        };
        let (printed, recoverable) = row.matches.as_ref().map_or_else(
            || ("—".to_owned(), "—".to_owned()),
            |matches| {
                (
                    format!("{} of {}", matches.printed, matches.all),
                    matches.recoverable.to_string(),
                )
            },
        );
        let _ = writeln!(
            out,
            "| {} | {runs} | {change} | {} → {} | {} | {printed} | {recoverable} | {} → {} | {} → {} | {} | {} |",
            cell(&row.command),
            row.lines,
            row.rewritten_lines,
            row.kept,
            row.bytes,
            row.rewritten_bytes,
            code(row.exit),
            code(row.rewritten_exit),
            yes(row.says_left_out),
            yes(row.error_lost),
        );
    }
}

#[derive(Default)]
struct Total {
    queries: usize,
    answers: usize,
    named: usize,
    complete: usize,
    bytes: usize,
    left_out: usize,
    after_notes: usize,
    with_shortened: usize,
    fell_back: usize,
}

fn totals<'a>(rows: impl Iterator<Item = &'a Answer>) -> BTreeMap<Arm, Total> {
    let mut totals: BTreeMap<Arm, Total> = BTreeMap::new();
    for row in rows {
        let total = totals.entry(row.arm).or_default();
        total.queries += 1;
        total.answers += row.answers;
        total.named += row.named;
        total.complete += usize::from(row.named == row.answers);
        total.bytes += row.bytes;
        total.left_out += usize::from(row.says_left_out);
        total.after_notes += row.named_after_notes;
        total.with_shortened += row.named_with_shortened;
        total.fell_back += usize::from(row.fell_back);
    }
    totals
}

fn answer_tables(out: &mut String, rows: &[Answer]) {
    if rows.is_empty() {
        return;
    }
    out.push_str("\n## Looking up a name\n\n| Queries | Way | n | Definitions named | After the recovery notes | Also counting shortened paths | Queries with all named | Mean bytes | Says it is partial | Ran grep too |\n|---|---|--:|--:|--:|--:|--:|--:|--:|--:|\n");
    let mut groups: Vec<(String, Vec<&Answer>)> = vec![("all".to_owned(), rows.iter().collect())];
    let mut categories: Vec<&str> = rows.iter().map(|row| row.category.as_str()).collect();
    categories.sort_unstable();
    categories.dedup();
    for category in categories {
        groups.push((
            category.to_owned(),
            rows.iter().filter(|row| row.category == category).collect(),
        ));
    }
    for (group, rows) in groups {
        for (arm, total) in totals(rows.into_iter()) {
            let way = match arm {
                Arm::Native => "grep",
                Arm::Optimizer => "optimizer",
                Arm::TokenSave => "TokenSave",
                Arm::Combined => "both",
            };
            let share = total.named as f64 / total.answers.max(1) as f64;
            let after = total.after_notes as f64 / total.answers.max(1) as f64;
            let shortened = total.with_shortened as f64 / total.answers.max(1) as f64;
            let _ = writeln!(
                out,
                "| {group} | {way} | {} | {share:.2} | {after:.2} | {shortened:.2} | {} | {} | {} | {} |",
                total.queries,
                total.complete,
                total.bytes / total.queries.max(1),
                total.left_out,
                total.fell_back,
            );
        }
    }
}

pub(super) fn markdown(run: &RunManifest, measured: &Measured) -> String {
    let mut out = String::from("# Interoperability\n\n");
    let version = |name: &str| {
        measured.versions[name]
            .as_str()
            .unwrap_or("unknown")
            .to_owned()
    };
    let _ = writeln!(
        out,
        "- TokenSave: `{}`\n- Optimizer: `{}`\n- Date: {}\n",
        version("tokensave"),
        version("optimizer"),
        run.timestamp_utc,
    );
    hook_tables(&mut out, &measured.hooks);
    install_table(&mut out, &measured.install);
    command_table(&mut out, &measured.commands);
    answer_tables(&mut out, &measured.answers);
    out.push_str("\n## What each savings record holds\n\nThe optimizer counts commands that it ran and TokenSave counts MCP calls, so neither can count the other's work. The run reads these counts and no savings figures.\n\n| Repository | Commands run through the optimizer | It recorded | Set apart as oversized | MCP calls | TokenSave recorded |\n|---|--:|--:|--:|--:|--:|\n");
    for row in &measured.accounting {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} |",
            row.repo,
            row.optimizer_ran,
            row.optimizer_recorded,
            row.optimizer_oversized,
            row.tokensave_called,
            row.tokensave_recorded,
        );
    }
    out.push_str("\n## Method and limits\n\n");
    for disclosure in &run.methodology_disclosures {
        let _ = writeln!(out, "- {disclosure}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fails_on_repeated_rewrites_and_changed_exits() {
        let silent = Decision::Silent;
        let rewrite = Decision::Rewrite("rtk grep x".to_owned());
        let mut measured = Measured {
            versions: Value::Null,
            hooks: vec![hooks::Row {
                tool: "Bash".to_owned(),
                call: "grep x".to_owned(),
                wraps: None,
                runs: true,
                composed: hooks::composed(&silent, &rewrite),
                tokensave: silent.clone(),
                codex: silent.clone(),
                optimizer: rewrite,
                tokensave_after_rewrite: Some(silent),
                wraps_twice: false,
            }],
            install: Vec::new(),
            commands: vec![Comparison {
                command: "grep x".to_owned(),
                rewritten: Some("rtk grep x".to_owned()),
                change: Change::Different,
                exit: Some(1),
                rewritten_exit: Some(1),
                lines: 2,
                rewritten_lines: 1,
                bytes: 32,
                rewritten_bytes: 16,
                says_left_out: true,
                kept: 1,
                value: None,
                matches: None,
                error_lost: false,
            }],
            answers: Vec::new(),
            accounting: Vec::new(),
        };
        assert!(measured.passed(), "shorter output alone is allowed");

        measured.hooks[0].wraps_twice = true;
        assert!(!measured.passed(), "a second rewrite must fail the run");

        measured.hooks[0].wraps_twice = false;
        measured.commands[0].rewritten_exit = Some(0);
        assert!(!measured.passed(), "a changed exit code must fail the run");
    }

    #[test]
    fn says_that_a_form_the_optimizer_lacks_does_not_run() {
        let silent = Decision::Silent;
        let row = hooks::Row {
            tool: "Bash".to_owned(),
            call: "rtk bypass grep x".to_owned(),
            wraps: Some("grep x"),
            runs: false,
            composed: hooks::composed(&silent, &silent),
            tokensave: silent.clone(),
            codex: silent.clone(),
            optimizer: silent,
            tokensave_after_rewrite: None,
            wraps_twice: false,
        };

        assert_eq!(together(&row), "does not run");
    }
}
