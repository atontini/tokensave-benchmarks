//! Compares ranked results with known answers.

use std::collections::HashSet;
use std::str::FromStr;

use serde::Serialize;

/// Results after this position are not scored.
pub(crate) const CUT: usize = 10;

/// Lines that attributes, decorators or comments can put between the line that
/// a tool reports and the line of the definition, when it reports no end.
const HEADER_LINES: u32 = 20;

/// One result of a tool.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Found {
    pub(crate) path: String,
    pub(crate) name: Option<String>,
    pub(crate) line: Option<u32>,
    pub(crate) end: Option<u32>,
}

/// One answer: a definition with every line that declares it, or a file.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Target {
    pub(crate) path: String,
    pub(crate) name: Option<String>,
    pub(crate) lines: Vec<u32>,
}

impl FromStr for Target {
    type Err = String;

    /// Reads `path`, or `path:line:name` where `line` can be `67|68`.
    fn from_str(text: &str) -> Result<Self, String> {
        let mut parts = text.splitn(3, ':');
        let path = parts.next().unwrap_or_default().to_owned();
        if path.is_empty() {
            return Err(format!("answer without a path: {text}"));
        }
        let Some(lines) = parts.next() else {
            return Ok(Self {
                path,
                name: None,
                lines: Vec::new(),
            });
        };
        let name = parts
            .next()
            .ok_or_else(|| format!("answer without a name: {text}"))?;
        let lines = lines
            .split('|')
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(|error| format!("answer with a bad line: {text}: {error}"))?;
        Ok(Self {
            path,
            name: Some(name.to_owned()),
            lines,
        })
    }
}

impl Target {
    /// How far the result is from this definition, when it names it.
    fn distance(&self, found: &Found, level: Level) -> Option<u32> {
        if found.path != self.path {
            return None;
        }
        if level == Level::File || self.name.is_none() {
            return Some(0);
        }
        if found.name != self.name {
            return None;
        }
        let start = found.line?;
        self.lines
            .iter()
            .filter(|&&line| match found.end {
                Some(end) => (start..=end).contains(&line),
                None => line >= start && line - start <= HEADER_LINES,
            })
            .map(|&line| line - start)
            .min()
    }
}

/// The closest target that the result names, and how far it is.
fn closest(targets: &[Target], found: &Found, level: Level) -> Option<(u32, usize)> {
    targets
        .iter()
        .enumerate()
        .filter_map(|(index, target)| Some((target.distance(found, level)?, index)))
        .min()
}

/// The known answers of one query.
#[derive(Debug, Clone, Default)]
pub(crate) struct Answers {
    pub(crate) relevant: Vec<Target>,
    pub(crate) neutral: Vec<Target>,
    pub(crate) wrapper: Vec<Target>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    /// A result must name the definition.
    Symbol,
    /// A result must name the file.
    File,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(crate) struct Score {
    /// Results that count, after neutral and repeated ones are removed.
    pub(crate) returned: usize,
    pub(crate) relevant: usize,
    pub(crate) hits: usize,
    pub(crate) precision: f64,
    pub(crate) recall_at_1: f64,
    pub(crate) recall_at_5: f64,
    pub(crate) recall_at_10: f64,
    pub(crate) f1: f64,
    pub(crate) reciprocal_rank: f64,
    pub(crate) top1: bool,
    /// A function that only forwards to the answer ranks before it.
    pub(crate) wrapper_above: bool,
}

/// Scores the first [`CUT`] results that count.
pub(crate) fn score(found: &[Found], answers: &Answers, level: Level) -> Score {
    let mut relevant = answers.relevant.clone();
    if level == Level::File {
        relevant.sort_by(|left, right| left.path.cmp(&right.path));
        relevant.dedup_by(|left, right| left.path == right.path);
    }
    let mut hit = vec![false; relevant.len()];
    let mut seen_files = HashSet::new();
    let mut score = Score {
        relevant: relevant.len(),
        ..Score::default()
    };
    for result in found {
        if score.returned == CUT {
            break;
        }
        if level == Level::File && seen_files.contains(result.path.as_str()) {
            continue;
        }
        let answer = closest(&relevant, result, level);
        // A neutral entry is one definition, also when files are counted.
        let neutral = closest(&answers.neutral, result, Level::Symbol);
        if neutral.is_some_and(|(far, _)| answer.is_none_or(|(near, _)| far < near)) {
            continue;
        }
        if level == Level::File {
            seen_files.insert(result.path.as_str());
        }
        if let Some((_, index)) = answer {
            if hit[index] {
                continue;
            }
            hit[index] = true;
            score.returned += 1;
            score.hits += 1;
            if score.hits == 1 {
                score.reciprocal_rank = 1.0 / score.returned as f64;
            }
        } else if closest(&answers.wrapper, result, level).is_some() {
            score.wrapper_above |= score.hits == 0;
            score.returned += 1;
        } else {
            score.returned += 1;
        }
        let recall = ratio(score.hits, score.relevant);
        if score.returned <= 1 {
            score.recall_at_1 = recall;
        }
        if score.returned <= 5 {
            score.recall_at_5 = recall;
        }
        score.recall_at_10 = recall;
    }
    score.top1 = score.reciprocal_rank == 1.0;
    score.precision = ratio(score.hits, score.returned);
    if score.hits > 0 {
        score.f1 =
            2.0 * score.precision * score.recall_at_10 / (score.precision + score.recall_at_10);
    }
    score
}

/// Share of the answers that any result names, however far down.
pub(crate) fn coverage(found: &[Found], answers: &Answers, level: Level) -> f64 {
    let mut relevant = answers.relevant.clone();
    if level == Level::File {
        relevant.sort_by(|left, right| left.path.cmp(&right.path));
        relevant.dedup_by(|left, right| left.path == right.path);
    }
    let hits: HashSet<usize> = found
        .iter()
        .filter_map(|result| closest(&relevant, result, level))
        .map(|(_, index)| index)
        .collect();
    ratio(hits.len(), relevant.len())
}

fn ratio(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 / whole as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn targets(texts: &[&str]) -> Vec<Target> {
        texts.iter().filter_map(|text| text.parse().ok()).collect()
    }

    fn answers(relevant: &[&str]) -> Answers {
        Answers {
            relevant: targets(relevant),
            ..Answers::default()
        }
    }

    fn symbol(path: &str, name: &str, line: u32, end: u32) -> Found {
        Found {
            path: path.into(),
            name: Some(name.into()),
            line: Some(line),
            end: Some(end),
        }
    }

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-9
    }

    #[test]
    fn reads_overload_lines_and_file_paths() {
        assert_eq!(
            "a/b.ts:67|68:nextTick".parse::<Target>(),
            Ok(Target {
                path: "a/b.ts".into(),
                name: Some("nextTick".into()),
                lines: vec![67, 68],
            })
        );
        assert_eq!(
            "a/b.ts".parse::<Target>(),
            Ok(Target {
                path: "a/b.ts".into(),
                name: None,
                lines: vec![],
            })
        );
        assert!("a/b.ts:x:name".parse::<Target>().is_err());
        assert!("a/b.ts:3".parse::<Target>().is_err());
    }

    #[test]
    fn measures_precision_recall_and_reciprocal_rank() {
        let answers = answers(&["a.rs:5:run", "b.rs:9:run", "c.rs:2:run"]);
        let found = [
            symbol("z.rs", "run", 1, 3),
            symbol("a.rs", "run", 5, 8),
            symbol("b.rs", "run", 9, 9),
        ];

        let score = score(&found, &answers, Level::Symbol);

        assert_eq!((score.returned, score.hits, score.relevant), (3, 2, 3));
        assert!(close(score.precision, 2.0 / 3.0));
        assert!(close(score.recall_at_1, 0.0));
        assert!(close(score.recall_at_5, 2.0 / 3.0));
        assert!(close(score.f1, 2.0 / 3.0));
        assert!(close(score.reciprocal_rank, 0.5));
        assert!(!score.top1);
    }

    #[test]
    fn ignores_neutral_results_and_repeats_of_a_hit() {
        let mut answers = answers(&["a.ts:5|6:pick"]);
        answers.neutral = targets(&["a.ts:1:pick"]);
        let found = [
            symbol("a.ts", "pick", 1, 1),
            symbol("a.ts", "pick", 5, 5),
            symbol("a.ts", "pick", 6, 9),
        ];

        let score = score(&found, &answers, Level::Symbol);

        assert_eq!((score.returned, score.hits), (1, 1));
        assert!(score.top1);
    }

    #[test]
    fn matches_a_reported_line_above_the_definition_only_when_close() {
        let answers = answers(&["a.py:30:view"]);
        let mut found = symbol("a.py", "view", 27, 0);
        found.end = None;
        assert_eq!(score(&[found.clone()], &answers, Level::Symbol).hits, 1);

        found.line = Some(5);
        assert_eq!(score(&[found.clone()], &answers, Level::Symbol).hits, 0);

        found.line = Some(31);
        assert_eq!(score(&[found], &answers, Level::Symbol).hits, 0);
    }

    #[test]
    fn scores_only_the_first_ten_results() {
        let answers = answers(&["a.rs:100:run"]);
        let mut found: Vec<Found> = (1..=10)
            .map(|line| symbol("z.rs", "run", line, line))
            .collect();
        found.push(symbol("a.rs", "run", 100, 101));

        let score = score(&found, &answers, Level::Symbol);

        assert_eq!((score.returned, score.hits), (10, 0));
        assert!(close(score.reciprocal_rank, 0.0));
    }

    #[test]
    fn reports_a_wrapper_that_ranks_before_the_answer() {
        let mut answers = answers(&["url.go:95:Format"]);
        answers.wrapper = targets(&["clone.go:245:remote"]);
        let wrapper = symbol("clone.go", "remote", 245, 260);
        let answer = symbol("url.go", "Format", 95, 110);

        assert!(score(&[wrapper.clone(), answer.clone()], &answers, Level::Symbol).wrapper_above);
        assert!(score(std::slice::from_ref(&wrapper), &answers, Level::Symbol).wrapper_above);
        assert!(!score(&[answer, wrapper], &answers, Level::Symbol).wrapper_above);
    }

    #[test]
    fn counts_each_file_once_at_file_level() {
        let answers = answers(&["a.rs:5:run", "a.rs:50:stop"]);
        let found = [
            symbol("z.rs", "x", 1, 1),
            symbol("z.rs", "y", 2, 2),
            symbol("a.rs", "other", 70, 80),
        ];

        let score = score(&found, &answers, Level::File);

        assert_eq!((score.returned, score.hits, score.relevant), (2, 1, 1));
        assert!(close(score.reciprocal_rank, 0.5));
        assert!(close(score.recall_at_10, 1.0));
    }

    #[test]
    fn measures_coverage_over_every_result() {
        let answers = answers(&["a.rs:100:run", "b.rs:1:run"]);
        let mut found: Vec<Found> = (1..=10)
            .map(|line| symbol("z.rs", "run", line, line))
            .collect();
        found.push(symbol("a.rs", "run", 100, 101));

        assert!(close(coverage(&found, &answers, Level::Symbol), 0.5));
        assert!(close(coverage(&found, &answers, Level::File), 0.5));
        assert!(close(coverage(&[], &answers, Level::File), 0.0));
    }

    #[test]
    fn ignores_a_neutral_definition_but_not_its_file() {
        let mut answers = answers(&["a.ts:5:pick"]);
        answers.neutral = targets(&["b.ts:1:pick"]);
        let neutral = symbol("b.ts", "pick", 1, 1);
        let other = symbol("b.ts", "unrelated", 30, 40);
        let answer = symbol("a.ts", "pick", 5, 9);

        let found = [neutral.clone(), other, answer.clone()];
        let at_file_level = score(&found, &answers, Level::File);
        assert_eq!((at_file_level.returned, at_file_level.hits), (2, 1));

        let at_file_level = score(&[neutral, answer], &answers, Level::File);
        assert_eq!((at_file_level.returned, at_file_level.hits), (1, 1));
    }

    #[test]
    fn prefers_the_definition_on_the_reported_line() {
        let mut answers = answers(&["a.py:20:view"]);
        answers.neutral = targets(&["a.py:4:view"]);
        let mut found = symbol("a.py", "view", 4, 0);
        found.end = None;

        let score = score(&[found], &answers, Level::Symbol);

        assert_eq!((score.returned, score.hits), (0, 0));
    }

    #[test]
    fn scores_no_results_as_zero() {
        let score = score(&[], &answers(&["a.rs:5:run"]), Level::Symbol);

        assert!(close(score.precision, 0.0) && close(score.f1, 0.0));
        assert!(close(score.reciprocal_rank, 0.0));
    }
}
