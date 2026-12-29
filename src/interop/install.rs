//! Installing and removing both tools in either order.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Serialize;
use serde_json::{json, Value};

use super::settings::{self, Action, Items, Owner, Owners, Step};
use super::{InteropArgs, Result, Sandbox};

const fn add(owner: Owner) -> Step {
    Step {
        owner,
        action: Action::Install,
    }
}

const fn remove(owner: Owner) -> Step {
    Step {
        owner,
        action: Action::Remove,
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
    /// Entries of the configuration after the step.
    pub(super) entries: Vec<String>,
    pub(super) violations: Vec<String>,
}

/// The files under `directory`, apart from the two that are read entry by
/// entry and the backups that installers write.
fn files(directory: &Path, root: &Path, found: &mut BTreeMap<String, String>) -> Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, root, found)?;
            continue;
        }
        let name = path.strip_prefix(root)?.to_string_lossy().into_owned();
        let backup = path.extension().is_some_and(|extension| extension == "bak");
        if name != "settings.json" && name != "CLAUDE.md" && !backup {
            found.insert(
                name,
                String::from_utf8_lossy(&fs::read(&path)?).into_owned(),
            );
        }
    }
    Ok(())
}

/// A JSON file, or null when there is none.
fn read_json(path: &Path) -> Result<Value> {
    if !path.exists() {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
}

fn entries(sandbox: &Sandbox) -> Result<Items> {
    let claude = sandbox.iso.home.join(".claude");
    let mut found = BTreeMap::new();
    files(&claude, &claude, &mut found)?;
    let instructions = claude.join("CLAUDE.md");
    Ok(settings::items(
        &read_json(&claude.join("settings.json"))?,
        &read_json(&sandbox.iso.home.join(".claude.json"))?,
        &if instructions.exists() {
            fs::read_to_string(instructions)?
        } else {
            String::new()
        },
        &found,
    ))
}

/// What the user had before either tool.
fn user_configuration(claude: &Path) -> Result<()> {
    fs::create_dir_all(claude.join("rules"))?;
    let settings = json!({
        "hooks": {"PreToolUse": [
            {"matcher": "Write", "hooks": [{"type": "command", "command": "my-own-hook"}]},
        ]},
        "permissions": {"allow": ["Bash(ls:*)"]},
    });
    fs::write(claude.join("settings.json"), settings.to_string())?;
    fs::write(claude.join("CLAUDE.md"), "# mine\nkeep this line\n")?;
    fs::write(claude.join("rules/mine.md"), "my rule\n")?;
    Ok(())
}

pub(super) async fn run(args: &InteropArgs) -> Result<Vec<Row>> {
    let mut rows = Vec::new();
    for (sequence, steps) in SEQUENCES.iter().enumerate() {
        let sandbox = Sandbox::new(args)?;
        user_configuration(&sandbox.iso.home.join(".claude"))?;
        let work = sandbox.iso.root().join("work");
        fs::create_dir(&work)?;

        let mut owners = Owners::new();
        for &step in *steps {
            let (program, arguments): (&str, &[&str]) = match (step.owner, step.action) {
                (Owner::Optimizer, Action::Install) => ("rtk", &["init", "-g", "--auto-patch"]),
                (Owner::Optimizer, Action::Remove) => ("rtk", &["init", "-g", "--uninstall"]),
                (Owner::TokenSave, Action::Install) => (
                    "tokensave",
                    &["install", "--agent", "claude", "--git-hook", "no"],
                ),
                (Owner::TokenSave, Action::Remove) => {
                    ("tokensave", &["uninstall", "--agent", "claude"])
                }
            };
            let before = entries(&sandbox)?;
            sandbox.step(&work, program, arguments).await?;
            let after = entries(&sandbox)?;
            rows.push(Row {
                sequence: sequence + 1,
                step,
                violations: settings::violations(step, &before, &after, &mut owners),
                entries: after.into_keys().collect(),
            });
        }
    }
    Ok(rows)
}
