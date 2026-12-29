//! What TokenSave's hook and the optimizer's hook decide for one tool call.

use serde::Serialize;
use serde_json::{json, Value};

use super::{Result, Sandbox};

/// The answer of one `PreToolUse` hook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Decision {
    /// The hook leaves the call alone.
    Silent,
    /// The call runs, with a note for the model.
    Advise,
    /// The call does not run.
    Deny,
    /// The call runs as another command.
    Rewrite(String),
}

/// Reads what a `PreToolUse` hook printed.
pub(super) fn decision(stdout: &str) -> std::result::Result<Decision, String> {
    if stdout.trim().is_empty() {
        return Ok(Decision::Silent);
    }
    let answer: Value = serde_json::from_str(stdout.trim())
        .map_err(|error| format!("hook answer is not JSON: {error}: {stdout}"))?;
    let output = &answer["hookSpecificOutput"];
    if output["permissionDecision"] == "deny" || answer["permission"] == "deny" {
        return Ok(Decision::Deny);
    }
    if let Some(input) = output.get("updatedInput") {
        return input["command"]
            .as_str()
            .map(|command| Decision::Rewrite(command.to_owned()))
            .ok_or_else(|| format!("rewritten input without a command: {stdout}"));
    }
    Ok(match output["additionalContext"].as_str() {
        Some(_) => Decision::Advise,
        None => Decision::Silent,
    })
}

/// What happens to a call when both hooks see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Composed {
    pub(super) denied: bool,
    pub(super) advised: bool,
    /// The command that runs instead of the requested one.
    pub(super) rewritten: Option<String>,
}

/// Claude Code runs the hooks of one call in parallel and a denial wins.
pub(super) fn composed(tokensave: &Decision, optimizer: &Decision) -> Composed {
    let both = [tokensave, optimizer];
    let denied = both.contains(&&Decision::Deny);
    Composed {
        denied,
        advised: both.contains(&&Decision::Advise),
        rewritten: both.iter().find_map(|decision| match decision {
            Decision::Rewrite(command) if !denied => Some(command.clone()),
            _ => None,
        }),
    }
}

/// Searches and listings that an agent writes itself.
const BARE: [&str; 4] = [
    "grep -rn run_search src",
    "grep -n run_search src/a.rs",
    "rg run_search src",
    "find . -name '*.rs'",
];

/// Ways to type the optimizer before a command. Its instructions name `proxy`
/// (0.43.0) or `bypass` (1.4.0) for output without filtering. Not every version
/// accepts every one.
const WRAPPERS: [&str; 4] = ["rtk ", "rtk proxy ", "rtk bypass ", "rtk -v "];

/// Other calls where the two hooks can meet.
const OTHER: [&str; 8] = [
    "git grep -n run_search",
    "fd -e rs",
    "cd src && grep -rn run_search .",
    "grep -rn run_search src | wc -l",
    "cat src/a.rs",
    "head -20 src/a.rs",
    "TOKENSAVE_DISABLE_GREP_HOOK=1 find . -name '*.rs'",
    "tokensave grep run_search",
];

/// A command and, when it is wrapped, the command inside.
pub(super) fn cases() -> Vec<(String, Option<&'static str>)> {
    let bare = BARE.iter().map(|&command| (command.to_owned(), None));
    let wrapped = BARE.iter().flat_map(|&command| {
        WRAPPERS
            .iter()
            .map(move |wrapper| (format!("{wrapper}{command}"), Some(command)))
    });
    let other = OTHER.iter().map(|&command| (command.to_owned(), None));
    bare.chain(wrapped).chain(other).collect()
}

/// Both hooks on one call.
#[derive(Debug, Serialize)]
pub(super) struct Row {
    pub(super) tool: String,
    pub(super) call: String,
    /// The command inside a wrapper.
    pub(super) wraps: Option<&'static str>,
    /// The optimizer accepts the wrapped form and the command succeeds.
    pub(super) runs: bool,
    pub(super) tokensave: Decision,
    pub(super) codex: Decision,
    pub(super) optimizer: Decision,
    pub(super) composed: Composed,
    /// TokenSave on the command that the optimizer wrote, for a host that
    /// runs the hooks one after the other.
    pub(super) tokensave_after_rewrite: Option<Decision>,
    /// The optimizer rewrote its own rewrite.
    pub(super) wraps_twice: bool,
}

/// Wrapped commands that TokenSave does not treat as the command inside.
pub(super) fn missed_in_a_wrapper(rows: &[Row]) -> Vec<&Row> {
    rows.iter()
        .filter(|row| row.runs)
        .filter(|row| {
            row.wraps.is_some_and(|inside| {
                rows.iter()
                    .any(|bare| bare.call == inside && bare.tokensave != row.tokensave)
            })
        })
        .collect()
}

const CLAUDE: [&str; 1] = ["hook-pre-tool-use"];
const CODEX: [&str; 1] = ["hook-pre-tool-use-codex"];
const OPTIMIZER: [&str; 2] = ["hook", "claude"];

pub(super) async fn run(sandbox: &Sandbox) -> Result<Vec<Row>> {
    let project = sandbox.iso.root().join("hooks");
    std::fs::create_dir_all(project.join("src"))?;
    std::fs::write(
        project.join("src/a.rs"),
        "pub fn run_search() {}\nfn main() { run_search(); }\n",
    )?;
    sandbox
        .step(&project, "tokensave", &["init", "--no-git-hook"])
        .await?;

    let mut calls: Vec<(&str, String, Value, Option<&'static str>)> = cases()
        .into_iter()
        .map(|(command, wraps)| {
            let input = json!({"command": command});
            ("Bash", command, input, wraps)
        })
        .collect();
    for (tool, input) in [
        ("Grep", json!({"pattern": "run_search", "path": "src"})),
        ("Glob", json!({"pattern": "**/*.rs"})),
        (
            "Agent",
            json!({"subagent_type": "Explore", "prompt": "find run_search"}),
        ),
    ] {
        calls.push((tool, input.to_string(), input, None));
    }

    let mut rows = Vec::new();
    for (tool, call, input, wraps) in calls {
        let tokensave = sandbox
            .hook(&project, "tokensave", &CLAUDE, tool, &input)
            .await?;
        let codex = sandbox
            .hook(&project, "tokensave", &CODEX, tool, &input)
            .await?;
        let optimizer = sandbox
            .hook(&project, "rtk", &OPTIMIZER, tool, &input)
            .await?;
        let mut tokensave_after_rewrite = None;
        let mut wraps_twice = false;
        if let Decision::Rewrite(command) = &optimizer {
            let rewritten = json!({"command": command});
            tokensave_after_rewrite = Some(
                sandbox
                    .hook(&project, "tokensave", &CLAUDE, tool, &rewritten)
                    .await?,
            );
            let again = sandbox
                .hook(&project, "rtk", &OPTIMIZER, tool, &rewritten)
                .await?;
            wraps_twice = matches!(again, Decision::Rewrite(_));
        }
        let runs = match wraps {
            Some(_) => sandbox.shell(&project, &call).await?.run.exit == Some(0),
            None => true,
        };
        rows.push(Row {
            tool: tool.to_owned(),
            composed: composed(&tokensave, &optimizer),
            call,
            wraps,
            runs,
            tokensave,
            codex,
            optimizer,
            tokensave_after_rewrite,
            wraps_twice,
        });
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_kind_of_answer() {
        let read = |text: &str| decision(text).expect("decision");

        assert_eq!(read(""), Decision::Silent);
        assert_eq!(read(r#"{"permission":"allow"}"#), Decision::Silent);
        assert_eq!(
            read(r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse"}}"#),
            Decision::Silent
        );
        assert_eq!(
            read(r#"{"hookSpecificOutput":{"additionalContext":"use search"}}"#),
            Decision::Advise
        );
        assert_eq!(
            read(r#"{"permission":"deny","hookSpecificOutput":{"permissionDecision":"deny"}}"#),
            Decision::Deny
        );
        assert_eq!(
            read(r#"{"hookSpecificOutput":{"updatedInput":{"command":"rtk grep x"}}}"#),
            Decision::Rewrite("rtk grep x".into())
        );
        assert!(decision("not json").is_err());
        assert!(decision(r#"{"hookSpecificOutput":{"updatedInput":{}}}"#).is_err());
    }

    fn row(call: &str, wraps: Option<&'static str>, tokensave: Decision) -> Row {
        Row {
            tool: "Bash".into(),
            call: call.into(),
            wraps,
            runs: !call.contains("bypass"),
            composed: composed(&tokensave, &Decision::Silent),
            tokensave,
            codex: Decision::Silent,
            optimizer: Decision::Silent,
            tokensave_after_rewrite: None,
            wraps_twice: false,
        }
    }

    #[test]
    fn reports_a_wrapper_that_changes_the_decision() {
        let rows = [
            row("find .", None, Decision::Deny),
            row("rtk find .", Some("find ."), Decision::Deny),
            row("rtk proxy find .", Some("find ."), Decision::Silent),
            row("rtk bypass find .", Some("find ."), Decision::Silent),
        ];

        let missed: Vec<&str> = missed_in_a_wrapper(&rows)
            .iter()
            .map(|row| row.call.as_str())
            .collect();

        assert_eq!(missed, ["rtk proxy find ."]);
    }

    #[test]
    fn a_denial_wins_over_a_rewrite() {
        let rewrite = Decision::Rewrite("rtk find .".into());

        let both = composed(&Decision::Deny, &rewrite);
        assert!(both.denied && both.rewritten.is_none());

        let both = composed(&Decision::Advise, &rewrite);
        assert!(!both.denied && both.advised);
        assert_eq!(both.rewritten.as_deref(), Some("rtk find ."));
    }
}
