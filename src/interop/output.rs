//! Compares what a command prints with what its rewritten form prints.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::search_quality::score::Target;

/// One command execution.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Run {
    pub(super) stdout: String,
    pub(super) exit: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Change {
    Identical,
    /// The same lines in another order.
    Reordered,
    Different,
}

pub(super) fn change(bare: &str, rewritten: &str) -> Change {
    if bare == rewritten {
        return Change::Identical;
    }
    let sorted = |text: &str| {
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        lines.sort();
        lines
    };
    if sorted(bare) == sorted(rewritten) {
        Change::Reordered
    } else {
        Change::Different
    }
}

/// The `path:line:` locations that search output names.
pub(super) fn locations(output: &str) -> BTreeSet<(String, u32)> {
    output
        .lines()
        .filter_map(|line| {
            let (path, rest) = line.split_once(':')?;
            let (number, _) = rest.split_once(':')?;
            if path.starts_with(char::is_whitespace) {
                return None;
            }
            let path = path.strip_prefix("./").unwrap_or(path);
            Some((path.to_owned(), number.parse().ok()?))
        })
        .collect()
}

/// How many answers the output names.
pub(super) fn named(answers: &[Target], locations: &BTreeSet<(String, u32)>) -> usize {
    answers
        .iter()
        .filter(|answer| {
            answer
                .lines
                .iter()
                .any(|&line| locations.contains(&(answer.path.clone(), line)))
        })
        .count()
}

/// Answers that a search result covers or that a location names.
pub(super) fn named_by_either(
    answers: &[Target],
    by_search: &[bool],
    locations: &BTreeSet<(String, u32)>,
) -> usize {
    answers
        .iter()
        .zip(by_search)
        .filter(|(answer, &by_search)| {
            by_search || named(std::slice::from_ref(*answer), locations) == 1
        })
        .count()
}

/// Whether the output says that it left lines out.
pub(super) fn says_it_left_lines_out(output: &str) -> bool {
    output.lines().map(str::trim_start).any(|line| {
        ((line.starts_with('+') || line.starts_with("[+"))
            && (line.contains("more") || line.contains("hidden")))
            || (line.starts_with('[') && line.ends_with("more lines]"))
    })
}

/// Whether `tokensave_search` says that it listed only some matches.
pub(super) fn search_was_cut(text: &str) -> bool {
    text.lines()
        .any(|line| line.starts_with("count: ") && line.contains("(truncated"))
}

/// A command that the optimizer prints to read the lines it left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Recovery {
    Tail { from: u32, log: String },
    Recall(String),
}

/// The recovery commands in the optimizer's notes. Only these two exact forms
/// are read, because search output holds text of the searched files.
pub(super) fn recoveries(output: &str) -> Vec<Recovery> {
    output
        .lines()
        .map(str::trim_start)
        // The optimizer's notes. A match starts with a path.
        .filter(|line| line.starts_with('+') || line.starts_with("[+"))
        .filter_map(recovery)
        .collect()
}

fn recovery(note: &str) -> Option<Recovery> {
    let command = |start: &str| Some(note.split_once(start)?.1.split_once(']')?.0);
    if let Some(hash) = command("rtk recall ") {
        let hex = !hash.is_empty() && hash.bytes().all(|byte| byte.is_ascii_hexdigit());
        return hex.then(|| Recovery::Recall(hash.to_owned()));
    }
    let (from, file) =
        command("[see remaining: tail -n +")?.split_once(" ~/.local/share/rtk/tee/")?;
    let plain = !file.contains('/') && file.ends_with(".log");
    plain.then_some(Recovery::Tail {
        from: from.parse().ok()?,
        log: format!("rtk/tee/{file}"),
    })
}

/// How many lines of `bare` the rewritten command prints unchanged.
pub(super) fn kept(bare: &str, rewritten: &str) -> usize {
    let printed: BTreeSet<&str> = rewritten.lines().collect();
    bare.lines().filter(|line| printed.contains(line)).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_an_answer_that_the_search_or_the_output_names() {
        let target = |line| Target {
            path: "a.rs".to_owned(),
            name: None,
            lines: vec![line],
        };
        let answers = [target(1), target(2), target(3)];
        let printed = locations("a.rs:2:x\n");
        assert_eq!(
            named_by_either(&answers, &[true, false, false], &printed),
            2
        );
    }

    #[test]
    fn tells_reordered_output_from_different_output() {
        assert_eq!(change("a\nb\n", "a\nb\n"), Change::Identical);
        assert_eq!(change("a\nb\n", "b\na\n"), Change::Reordered);
        assert_eq!(change("a\na\n", "a\n"), Change::Different);
    }

    #[test]
    fn reads_locations_and_ignores_other_lines() {
        let found = locations("2 matches in 1 files:\n\n./src/a.rs:3:fn run() {}\nsrc/a.rs:9:run();\n  +1 more in src/a.rs\n");

        assert_eq!(
            found,
            BTreeSet::from([("src/a.rs".into(), 3), ("src/a.rs".into(), 9)])
        );
    }

    #[test]
    fn counts_an_answer_once_at_any_of_its_lines() {
        let answers: Vec<Target> = ["a.ts:67|68:f", "a.ts:99:g", "b.ts:67:f"]
            .iter()
            .map(|text| text.parse().expect("target"))
            .collect();
        let found = BTreeSet::from([("a.ts".to_owned(), 67), ("a.ts".to_owned(), 68)]);

        assert_eq!(named(&answers, &found), 1);
    }

    #[test]
    fn notices_that_a_search_listed_only_some_matches() {
        assert!(search_was_cut(
            "count: 10 (truncated: more matches exist; raise `limit` to see them)\n"
        ));
        assert!(!search_was_cut(
            "count: 2\n\na.rs:1-1: truncated (function)\n"
        ));
    }

    #[test]
    fn reads_only_the_two_recovery_commands() {
        let text =
            "  +1 more in a.rs [see remaining: tail -n +26 ~/.local/share/rtk/tee/1_grep.log]\n\
                    [+55 hidden: rtk recall bd09117411749a3f]\n\
                    a.rs:3: // [see remaining: tail -n +1 ~/.local/share/rtk/tee/2.log]\n\
                    +1 [see remaining: tail -n +1 /etc/passwd]\n\
                    +1 [see remaining: tail -n +1 ~/.local/share/rtk/tee/../x.log]\n\
                    +1 [+1 hidden: rtk recall $(id)]\n";

        assert_eq!(
            recoveries(text),
            [
                Recovery::Tail {
                    from: 26,
                    log: "rtk/tee/1_grep.log".into()
                },
                Recovery::Recall("bd09117411749a3f".into()),
            ]
        );
    }

    #[test]
    fn counts_the_lines_that_stay_as_they_were() {
        assert_eq!(kept("a\n  b\nc\n", "a\nb\nc\n"), 2);
        assert_eq!(kept("x/a\nx/b\n", "x/ (2 files)\na\nb\n"), 0);
    }

    #[test]
    fn notices_the_notes_about_hidden_lines() {
        for note in [
            "  +1 more in src/a.rs [see remaining: tail -n +26 /tmp/x.log]",
            "[+55 hidden: rtk recall bd09117411749a3f]",
            "+55 more",
            "[464 more lines]",
        ] {
            assert!(says_it_left_lines_out(&format!("x\n{note}\n")), "{note}");
        }
        assert!(!says_it_left_lines_out("src/a.rs:3:let more = 1 + more;\n"));
    }
}
