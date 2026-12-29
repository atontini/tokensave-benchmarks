//! The hooks installed in a Claude Code `settings.json`.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

/// Installed hook commands, as `Event[matcher] command`, with their count.
pub(super) fn hooks(settings: &Value) -> BTreeMap<String, usize> {
    let mut installed = BTreeMap::new();
    let events = settings["hooks"].as_object().into_iter().flatten();
    for (event, entries) in events {
        for entry in entries.as_array().into_iter().flatten() {
            let matcher = entry["matcher"].as_str().unwrap_or_default();
            for hook in entry["hooks"].as_array().into_iter().flatten() {
                // The arguments are in the command line or in `args`.
                let command = hook["command"].as_str().unwrap_or_default();
                let (program, inline) = command.split_once(' ').unwrap_or((command, ""));
                let mut words = vec![program.rsplit('/').next().unwrap_or(program), inline];
                words.extend(
                    hook["args"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str),
                );
                words.retain(|word| !word.is_empty());
                let name = format!("{event}[{matcher}] {}", words.join(" "));
                *installed.entry(name).or_insert(0) += 1;
            }
        }
    }
    installed
}

/// What the two installers must leave as it was.
#[derive(Debug, Clone, Default, Serialize)]
pub(super) struct State {
    pub(super) hooks: BTreeMap<String, usize>,
    pub(super) user_permission: bool,
    pub(super) user_instructions: bool,
}

/// Which tool a step installs or removes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(super) enum Owner {
    TokenSave,
    Optimizer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(super) struct Step {
    pub(super) owner: Owner,
    pub(super) install: bool,
}

/// What a step broke. `user` is the hook that was there before both tools.
pub(super) fn violations(step: Step, before: &State, after: &State, user: &str) -> Vec<String> {
    let owner = |hook: &str| {
        // TokenSave's subcommands are all `hook-<event>`.
        if hook.contains(" hook-") {
            Owner::TokenSave
        } else {
            Owner::Optimizer
        }
    };
    let mut found = Vec::new();
    if !after.hooks.contains_key(user) {
        found.push(format!("the user's hook is gone: {user}"));
    }
    for (hook, &count) in &before.hooks {
        if hook != user && owner(hook) != step.owner && after.hooks.get(hook) != Some(&count) {
            found.push(format!("a hook of the other tool changed: {hook}"));
        }
    }
    for (hook, &count) in &after.hooks {
        if count > 1 {
            found.push(format!("installed {count} times: {hook}"));
        }
        if !step.install && hook != user && owner(hook) == step.owner {
            found.push(format!("left behind: {hook}"));
        }
    }
    if before.user_permission && !after.user_permission {
        found.push("the user's permission is gone".to_owned());
    }
    if before.user_instructions && !after.user_instructions {
        found.push("the user's instructions are gone".to_owned());
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const USER: &str = "PreToolUse[Write] my-own-hook";
    const RTK: &str = "PreToolUse[Bash] rtk hook claude";
    const TS: &str = "Stop[] tokensave hook-stop";

    fn state(hooks: &[(&str, usize)]) -> State {
        State {
            hooks: hooks
                .iter()
                .map(|&(name, count)| (name.to_owned(), count))
                .collect(),
            user_permission: true,
            user_instructions: true,
        }
    }

    #[test]
    fn lists_hooks_with_the_program_name_only() {
        let settings = json!({"hooks": {"PreToolUse": [
            {"matcher": "Bash", "hooks": [{"command": "/tmp/x/bin/tokensave hook-pre-tool-use"}]},
            {"matcher": "Bash", "hooks": [{"command": "rtk hook claude"}, {"command": "rtk hook claude"}]},
        ]}});

        assert_eq!(
            hooks(&settings),
            BTreeMap::from([
                ("PreToolUse[Bash] tokensave hook-pre-tool-use".to_owned(), 1),
                (RTK.to_owned(), 2),
            ])
        );
    }

    #[test]
    fn reads_arguments_given_apart_from_the_program() {
        let settings = json!({"hooks": {"Stop": [
            {"hooks": [{"command": "/tmp/bin/tokensave", "args": ["hook-stop"]}]},
        ]}});

        assert_eq!(hooks(&settings), BTreeMap::from([(TS.to_owned(), 1)]));
    }

    #[test]
    fn accepts_a_step_that_changes_only_its_own_hooks() {
        let step = Step {
            owner: Owner::TokenSave,
            install: true,
        };

        assert!(violations(
            step,
            &state(&[(USER, 1), (RTK, 1)]),
            &state(&[(USER, 1), (RTK, 1), (TS, 1)]),
            USER
        )
        .is_empty());
    }

    #[test]
    fn reports_lost_duplicated_and_left_behind_hooks() {
        let install = Step {
            owner: Owner::TokenSave,
            install: true,
        };
        let remove = Step {
            owner: Owner::TokenSave,
            install: false,
        };
        let before = state(&[(USER, 1), (RTK, 1)]);

        assert_eq!(
            violations(install, &before, &state(&[(RTK, 1), (TS, 1)]), USER).len(),
            1
        );
        assert_eq!(
            violations(install, &before, &state(&[(USER, 1), (TS, 1)]), USER).len(),
            1
        );
        assert_eq!(
            violations(
                install,
                &before,
                &state(&[(USER, 1), (RTK, 1), (TS, 2)]),
                USER
            )
            .len(),
            1
        );
        assert_eq!(
            violations(
                remove,
                &before,
                &state(&[(USER, 1), (RTK, 1), (TS, 1)]),
                USER
            )
            .len(),
            1
        );

        let mut lost = state(&[(USER, 1), (RTK, 1)]);
        lost.user_permission = false;
        lost.user_instructions = false;
        assert_eq!(violations(install, &before, &lost, USER).len(), 2);
    }
}
