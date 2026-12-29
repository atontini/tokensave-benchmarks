//! What a Claude Code configuration holds, and what an installer changed.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

/// One entry for each hook, server, permission, setting, instruction line and
/// file, with its content or count.
pub(super) type Items = BTreeMap<String, String>;

/// The entries that an install added. Entries not listed here are the user's.
pub(super) type Owners = BTreeMap<String, Owner>;

pub(super) fn items(
    settings: &Value,
    claude_json: &Value,
    instructions: &str,
    files: &BTreeMap<String, String>,
) -> Items {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut found = Items::new();
    for (key, value) in settings.as_object().into_iter().flatten() {
        match key.as_str() {
            "hooks" => hooks(value, &mut found),
            "permissions" => {
                for (list, entries) in value.as_object().into_iter().flatten() {
                    let prefix = match list.as_str() {
                        "allow" => String::new(),
                        other => format!("{other} "),
                    };
                    match entries.as_array() {
                        Some(entries) => {
                            for entry in entries.iter().filter_map(Value::as_str) {
                                *counts
                                    .entry(format!("permission: {prefix}{entry}"))
                                    .or_insert(0) += 1;
                            }
                        }
                        None => {
                            found.insert(
                                format!("setting: permissions.{list}"),
                                entries.to_string(),
                            );
                        }
                    }
                }
            }
            _ => {
                found.insert(format!("setting: {key}"), sorted(value).to_string());
            }
        }
    }
    for (key, value) in claude_json.as_object().into_iter().flatten() {
        if key == "mcpServers" {
            for (name, server) in value.as_object().into_iter().flatten() {
                found.insert(format!("server: {name}"), sorted(server).to_string());
            }
        } else {
            found.insert(
                format!("setting: .claude.json {key}"),
                sorted(value).to_string(),
            );
        }
    }
    for line in instructions.lines().filter(|line| !line.trim().is_empty()) {
        *counts.entry(format!("instruction: {line}")).or_insert(0) += 1;
    }
    for (name, content) in files {
        found.insert(format!("file: {name}"), content.clone());
    }
    found.extend(
        counts
            .into_iter()
            .map(|(name, count)| (name, count.to_string())),
    );
    found
}

/// The same value with its keys in order, so that rewriting a file is not a
/// change.
fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let ordered: BTreeMap<&String, &Value> = map.iter().collect();
            Value::Object(
                ordered
                    .into_iter()
                    .map(|(key, value)| (key.clone(), sorted(value)))
                    .collect(),
            )
        }
        Value::Array(items) => Value::Array(items.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

/// Lists each hook as `Event[matcher] program arguments`, with its whole
/// definition, on one line for each time it is installed.
fn hooks(events: &Value, found: &mut Items) {
    for (event, entries) in events.as_object().into_iter().flatten() {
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
                let name = format!("hook: {event}[{matcher}] {}", words.join(" "));
                let definitions = found.entry(name).or_default();
                if !definitions.is_empty() {
                    definitions.push('\n');
                }
                definitions.push_str(&sorted(hook).to_string());
            }
        }
    }
}

/// Which tool a step installs or removes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(super) enum Owner {
    TokenSave,
    Optimizer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(super) enum Action {
    Install,
    Remove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(super) struct Step {
    pub(super) owner: Owner,
    pub(super) action: Action,
}

/// What a step did wrong. Records the entries that an install added.
pub(super) fn violations(
    step: Step,
    before: &Items,
    after: &Items,
    owners: &mut Owners,
) -> Vec<String> {
    let mut found = Vec::new();
    let installed = owners.values().any(|&owner| owner == step.owner);
    let reinstall = installed && step.action == Action::Install;
    for (name, value) in before {
        if after.get(name) == Some(value) {
            continue;
        }
        if owners.get(name) != Some(&step.owner) {
            found.push(format!("changed or removed, though not its own: {name}"));
        } else if reinstall {
            found.push(format!("changed by a reinstall: {name}"));
        }
    }
    for name in after.keys().filter(|name| !before.contains_key(*name)) {
        match step.action {
            Action::Install => {
                if reinstall {
                    found.push(format!("added by a reinstall: {name}"));
                }
                owners.insert(name.clone(), step.owner);
            }
            Action::Remove => found.push(format!("added while removing: {name}")),
        }
    }
    let own = |name: &String| owners.get(name) == Some(&step.owner);
    match step.action {
        Action::Install => {
            let kinds: &[&str] = match step.owner {
                Owner::TokenSave => &["hook: ", "file: ", "server: "],
                Owner::Optimizer => &["hook: ", "file: "],
            };
            for kind in kinds {
                if !after.keys().any(|name| name.starts_with(kind) && own(name)) {
                    found.push(format!(
                        "the install left no {}",
                        kind.trim_end_matches(": ")
                    ));
                }
            }
            for (name, value) in after {
                let times = if name.starts_with("hook: ") {
                    value.lines().count()
                } else if name.starts_with("permission: ") {
                    value.parse().unwrap_or(1)
                } else {
                    1
                };
                if times > 1 {
                    found.push(format!("installed {times} times: {name}"));
                }
            }
        }
        Action::Remove => {
            for name in after.keys().filter(|name| own(name)) {
                found.push(format!("left behind: {name}"));
            }
            owners.retain(|_, owner| *owner != step.owner);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const INSTALL_TS: Step = Step {
        owner: Owner::TokenSave,
        action: Action::Install,
    };
    const REMOVE_TS: Step = Step {
        owner: Owner::TokenSave,
        action: Action::Remove,
    };
    const INSTALL_OPT: Step = Step {
        owner: Owner::Optimizer,
        action: Action::Install,
    };
    const REMOVE_OPT: Step = Step {
        owner: Owner::Optimizer,
        action: Action::Remove,
    };

    fn config(entries: &[(&str, &str)]) -> Items {
        entries
            .iter()
            .map(|&(name, value)| (name.to_owned(), value.to_owned()))
            .collect()
    }

    const USER: [(&str, &str); 2] = [("hook: Write mine", "1"), ("instruction: keep", "1")];
    const TS: [(&str, &str); 3] = [
        ("hook: Stop tokensave", "1"),
        ("server: tokensave", "{}"),
        ("file: rules/tokensave.md", "r"),
    ];
    const OPT: [(&str, &str); 2] = [("hook: Bash rtk", "1"), ("file: RTK.md", "m")];

    fn joined(parts: &[&[(&str, &str)]]) -> Items {
        config(&parts.concat())
    }

    fn owned(entries: &[(&str, &str)], owner: Owner) -> Owners {
        entries
            .iter()
            .map(|&(name, _)| (name.to_owned(), owner))
            .collect()
    }

    #[test]
    fn lists_every_part_of_the_configuration() {
        let settings = json!({
            "hooks": {"Stop": [{"hooks": [{"command": "/tmp/bin/tokensave", "args": ["hook-stop"]}]}],
                      "PreToolUse": [{"matcher": "Bash", "hooks": [{"command": "rtk hook claude"}, {"command": "rtk hook claude"}]}]},
            "permissions": {"allow": ["Bash(ls:*)"]},
            "model": "x",
        });
        let server = json!({"mcpServers": {"tokensave": {"command": "t"}}});
        let files = BTreeMap::from([("RTK.md".to_owned(), "m".to_owned())]);

        assert_eq!(
            items(&settings, &server, "# mine\n\n@RTK.md\n", &files),
            config(&[
                ("file: RTK.md", "m"),
                (
                    "hook: PreToolUse[Bash] rtk hook claude",
                    "{\"command\":\"rtk hook claude\"}\n{\"command\":\"rtk hook claude\"}"
                ),
                (
                    "hook: Stop[] tokensave hook-stop",
                    r#"{"args":["hook-stop"],"command":"/tmp/bin/tokensave"}"#
                ),
                ("instruction: # mine", "1"),
                ("instruction: @RTK.md", "1"),
                ("permission: Bash(ls:*)", "1"),
                ("server: tokensave", r#"{"command":"t"}"#),
                ("setting: model", r#""x""#),
            ])
        );
    }

    #[test]
    fn accepts_an_install_and_a_removal_of_its_own_entries() {
        let mut owners = Owners::new();
        let user = config(&USER);
        let both = joined(&[&USER, &TS]);

        assert!(violations(INSTALL_TS, &user, &both, &mut owners).is_empty());
        assert_eq!(owners, owned(&TS, Owner::TokenSave));
        assert!(violations(REMOVE_TS, &both, &user, &mut owners).is_empty());
        assert!(owners.is_empty());
    }

    #[test]
    fn reports_an_install_that_adds_nothing() {
        let user = config(&USER);

        assert_eq!(
            violations(INSTALL_OPT, &user, &user, &mut Owners::new()).len(),
            2
        );
        assert_eq!(
            violations(INSTALL_TS, &user, &user, &mut Owners::new()).len(),
            3
        );
    }

    #[test]
    fn reports_damage_to_what_the_step_does_not_own() {
        let mut owners = owned(&TS, Owner::TokenSave);
        owners.extend(owned(&OPT, Owner::Optimizer));
        let all = joined(&[&USER, &TS, &OPT]);
        // Removing the optimizer also takes TokenSave's rules and empties its server.
        let mut after = joined(&[&USER, &TS]);
        after.remove("file: rules/tokensave.md");
        after.insert("server: tokensave".to_owned(), "null".to_owned());
        after.remove("instruction: keep");

        assert_eq!(violations(REMOVE_OPT, &all, &after, &mut owners).len(), 3);
    }

    #[test]
    fn reports_duplicated_and_left_behind_entries() {
        let mut owners = owned(&OPT, Owner::Optimizer);
        let before = joined(&[&USER, &OPT]);
        let mut twice = before.clone();
        twice.insert("hook: Bash rtk".to_owned(), "1\n1".to_owned());

        assert_eq!(
            violations(INSTALL_OPT, &before, &twice, &mut owners).len(),
            2
        );
        assert_eq!(
            violations(REMOVE_OPT, &before, &before, &mut owners).len(),
            2
        );
    }

    #[test]
    fn tells_a_repointed_hook_from_the_installed_one() {
        let hooks = |program: &str, timeout: u32| {
            let settings = json!({"hooks": {"Stop": [{"hooks": [
                {"command": program, "timeout": timeout}
            ]}]}});
            items(&settings, &json!({}), "", &BTreeMap::new())
        };

        assert_ne!(hooks("/a/tokensave", 5), hooks("/b/tokensave", 5));
        assert_ne!(hooks("/a/tokensave", 5), hooks("/a/tokensave", 1));
    }

    #[test]
    fn reports_a_reinstall_that_changes_anything() {
        let mut owners = owned(&OPT, Owner::Optimizer);
        let before = joined(&[&USER, &OPT, &[("instruction: @M.md", "1")]]);
        owners.insert("instruction: @M.md".to_owned(), Owner::Optimizer);
        let mut after = before.clone();
        after.insert("instruction: @M.md".to_owned(), "2".to_owned());
        after.insert("permission: Bash(x)".to_owned(), "1".to_owned());

        assert!(violations(INSTALL_OPT, &before, &before, &mut owners.clone()).is_empty());
        assert_eq!(
            violations(INSTALL_OPT, &before, &after, &mut owners).len(),
            2
        );
    }
}
