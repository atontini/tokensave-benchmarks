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

/// Whether the output says that it left lines out.
pub(super) fn says_it_left_lines_out(output: &str) -> bool {
    output.lines().map(str::trim_start).any(|line| {
        (line.starts_with('+') || line.starts_with("[+"))
            && (line.contains("more") || line.contains("hidden"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn notices_the_notes_about_hidden_lines() {
        for note in [
            "  +1 more in src/a.rs [see remaining: tail -n +26 /tmp/x.log]",
            "[+55 hidden: rtk recall bd09117411749a3f]",
            "+55 more",
        ] {
            assert!(says_it_left_lines_out(&format!("x\n{note}\n")), "{note}");
        }
        assert!(!says_it_left_lines_out("src/a.rs:3:let more = 1 + more;\n"));
    }
}
