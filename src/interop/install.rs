//! Installing and removing both tools in either order.

use std::collections::BTreeMap;
use std::fs;

use serde::Serialize;
use serde_json::{json, Value};

use super::settings::{self, Owner, State, Step};
use super::{InteropArgs, Result, Sandbox};

const USER_HOOK: &str = "PreToolUse[Write] my-own-hook";
const USER_PERMISSION: &str = "Bash(ls:*)";
const USER_INSTRUCTION: &str = "keep this line";

const fn add(owner: Owner) -> Step {
    Step {
        owner,
        install: true,
    }
}

const fn remove(owner: Owner) -> Step {
    Step {
        owner,
        install: false,
    }
}

/// Each tool first, with a repeated install of both in the first order.
const SEQUENCES: [&[Step]; 2] = [
    &[
        add(Owner::Optimizer),
        add(Owner::TokenSave),
        add(Owner::TokenSave),
        add(Owner::Optimizer),
        remove(Owner::TokenSave),
        remove(Owner::Optimizer),
    ],
    &[
        add(Owner::TokenSave),
        add(Owner::Optimizer),
        remove(Owner::Optimizer),
        remove(Owner::TokenSave),
    ],
];

#[derive(Debug, Serialize)]
pub(super) struct Row {
    pub(super) sequence: usize,
    pub(super) step: Step,
    pub(super) hooks: BTreeMap<String, usize>,
    pub(super) violations: Vec<String>,
}

fn state(sandbox: &Sandbox) -> Result<State> {
    let claude = sandbox.iso.home.join(".claude");
    let settings: Value = serde_json::from_str(&fs::read_to_string(claude.join("settings.json"))?)?;
    let instructions = fs::read_to_string(claude.join("CLAUDE.md")).unwrap_or_default();
    Ok(State {
        hooks: settings::hooks(&settings),
        user_permission: settings["permissions"]["allow"]
            .as_array()
            .is_some_and(|allowed| allowed.iter().any(|entry| entry == USER_PERMISSION)),
        user_instructions: instructions.contains(USER_INSTRUCTION),
    })
}

pub(super) async fn run(args: &InteropArgs) -> Result<Vec<Row>> {
    let mut rows = Vec::new();
    for (sequence, steps) in SEQUENCES.iter().enumerate() {
        let sandbox = Sandbox::new(args)?;
        let claude = sandbox.iso.home.join(".claude");
        fs::create_dir_all(&claude)?;
        let settings = json!({
            "hooks": {"PreToolUse": [
                {"matcher": "Write", "hooks": [{"type": "command", "command": "my-own-hook"}]},
            ]},
            "permissions": {"allow": [USER_PERMISSION]},
        });
        fs::write(claude.join("settings.json"), settings.to_string())?;
        fs::write(
            claude.join("CLAUDE.md"),
            format!("# mine\n{USER_INSTRUCTION}\n"),
        )?;
        let work = sandbox.iso.root().join("work");
        fs::create_dir(&work)?;

        for &step in *steps {
            let (program, arguments): (&str, &[&str]) = match (step.owner, step.install) {
                (Owner::Optimizer, true) => ("rtk", &["init", "-g", "--auto-patch"]),
                (Owner::Optimizer, false) => ("rtk", &["init", "-g", "--uninstall"]),
                (Owner::TokenSave, true) => (
                    "tokensave",
                    &["install", "--agent", "claude", "--git-hook", "no"],
                ),
                (Owner::TokenSave, false) => ("tokensave", &["uninstall", "--agent", "claude"]),
            };
            let before = state(&sandbox)?;
            sandbox.step(&work, program, arguments).await?;
            let after = state(&sandbox)?;
            rows.push(Row {
                sequence: sequence + 1,
                step,
                violations: settings::violations(step, &before, &after, USER_HOOK),
                hooks: after.hooks,
            });
        }
    }
    Ok(rows)
}
