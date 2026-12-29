//! The search an agent can do without TokenSave: `git grep` over the source
//! files of the repository.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::score::{Found, CUT};
use crate::isolation::IsolatedEnv;
use crate::plugin_hooks::isolated;
use crate::process;

/// What the commands returned, in rank order, and the size of that text.
#[derive(Debug, Default)]
pub(super) struct Native {
    pub(super) results: Vec<Found>,
    /// Size of what the commands printed.
    pub(super) bytes: usize,
    /// Size of the lines that make the results, which a single command that
    /// filtered and ranked by itself would print.
    pub(super) kept_bytes: usize,
}

/// Where to search.
pub(super) struct Checkout<'a> {
    pub(super) iso: &'a IsolatedEnv,
    pub(super) root: &'a Path,
    /// File extensions of the language, with the dot.
    pub(super) extensions: &'a [String],
    /// Keep paths containing any of these. Empty keeps every path.
    pub(super) scope: &'a [String],
}

/// One name to look up, and what the agent knows about it.
#[derive(Debug, Default)]
pub(super) struct Lookup {
    pub(super) name: String,
    /// The name is a fragment.
    pub(super) partial: bool,
    /// The type or class that a qualified name gives.
    pub(super) owner: Option<String>,
}

/// Looks up one identifier: its definitions; failing that, definitions whose
/// name contains it; failing that, every line that mentions it.
pub(super) async fn identifier(checkout: &Checkout<'_>, lookup: &Lookup) -> Result<Native, String> {
    let name = lookup.name.as_str();
    let output = grep(checkout, &["-n"], name).await?;
    let printed = output.len();
    let lines: Vec<(Found, &str)> = output
        .lines()
        .filter_map(|row| mention(checkout, row))
        .collect();
    let wanted = name.to_lowercase();
    let exact = |found: &Found| found.name.as_deref() == Some(name);
    let partial = |found: &Found| {
        found
            .name
            .as_deref()
            .is_some_and(|defined| defined.to_lowercase().contains(&wanted))
    };
    let mut chosen: Vec<&(Found, &str)> = if lookup.partial {
        lines.iter().filter(|line| partial(&line.0)).collect()
    } else {
        lines.iter().filter(|line| exact(&line.0)).collect()
    };
    if lookup.partial {
        chosen.sort_by_key(|line| !exact(&line.0));
    }
    if chosen.is_empty() {
        chosen = lines.iter().filter(|line| partial(&line.0)).collect();
    }
    if chosen.is_empty() {
        chosen = lines.iter().collect();
    }
    let mut bytes = printed;
    let mut kept_bytes = chosen.iter().map(|line| line.1.len() + 1).sum();
    if let Some(owner) = &lookup.owner {
        let owners = defining_files(checkout, owner).await?;
        chosen.sort_by_key(|line| !owners.files.contains(&line.0.path));
        bytes += owners.bytes;
        kept_bytes += owners.kept_bytes;
    }
    Ok(Native {
        bytes,
        kept_bytes,
        results: chosen.iter().map(|line| line.0.clone()).collect(),
    })
}

/// The files that define a type or class.
#[derive(Default)]
struct Owners {
    files: BTreeSet<String>,
    bytes: usize,
    kept_bytes: usize,
}

async fn defining_files(checkout: &Checkout<'_>, owner: &str) -> Result<Owners, String> {
    let output = grep(checkout, &["-n"], owner).await?;
    let mut owners = Owners {
        bytes: output.len(),
        ..Owners::default()
    };
    for row in output.lines() {
        let Some((found, _)) = mention(checkout, row) else {
            continue;
        };
        let text = row.splitn(3, ':').nth(2).unwrap_or_default().trim_start();
        let implements = text.starts_with("impl") && text.contains(owner);
        if found.name.as_deref() == Some(owner) || implements {
            owners.kept_bytes += row.len() + 1;
            owners.files.insert(found.path);
        }
    }
    Ok(owners)
}

/// One `path:line:text` row, with the name that the line defines.
fn mention<'a>(checkout: &Checkout<'_>, row: &'a str) -> Option<(Found, &'a str)> {
    let (path, rest) = row.split_once(':')?;
    let (line, text) = rest.split_once(':')?;
    let extension = checkout
        .extensions
        .iter()
        .find(|extension| path.ends_with(extension.as_str()))?;
    checkout.keeps(path).then(|| {
        let found = Found {
            path: path.to_owned(),
            name: defined_name(extension, text).map(str::to_owned),
            line: line.parse().ok(),
            end: None,
        };
        (found, row)
    })
}

/// What one file matched.
#[derive(Default)]
struct FileMatch {
    /// Sum of the weights of the words in its text, and again of those in its
    /// path. A rare word weighs more.
    score: f64,
    lines: u64,
}

/// Ranks files by the words of the query in their text and path.
pub(super) async fn words(checkout: &Checkout<'_>, query: &str) -> Result<Native, String> {
    let listed = git(checkout, &["ls-files"], None).await?;
    let paths: Vec<(&str, String)> = listed
        .lines()
        .filter(|path| checkout.keeps(path))
        .map(|path| (path, path.to_lowercase().replace(['_', '-'], "")))
        .collect();
    let mut files: BTreeMap<String, FileMatch> = BTreeMap::new();
    let mut bytes = 0;
    for word in keywords(query) {
        let rows = grep(checkout, &["-c"], &word).await?;
        let in_text: Vec<(&str, u64)> = rows
            .lines()
            .filter_map(|row| row.rsplit_once(':'))
            .filter(|(path, _)| checkout.keeps(path))
            .map(|(path, count)| (path, count.parse().unwrap_or(0)))
            .collect();
        let in_path: Vec<&str> = paths
            .iter()
            .filter(|(_, plain)| plain.contains(word.as_str()))
            .map(|(path, _)| *path)
            .collect();
        bytes += rows.len() + in_path.iter().map(|path| path.len() + 1).sum::<usize>();
        let containing: BTreeSet<&str> = in_text
            .iter()
            .map(|(path, _)| *path)
            .chain(in_path.iter().copied())
            .collect();
        if containing.is_empty() {
            continue;
        }
        let weight = (1.0 + paths.len() as f64 / containing.len() as f64).ln();
        for (path, count) in in_text {
            let file = files.entry(path.to_owned()).or_default();
            file.score += weight;
            file.lines += count;
        }
        for path in in_path {
            files.entry(path.to_owned()).or_default().score += weight;
        }
    }
    let mut ranked: Vec<(String, FileMatch)> = files.into_iter().collect();
    ranked.sort_by(|(_, left), (_, right)| {
        right
            .score
            .total_cmp(&left.score)
            .then(right.lines.cmp(&left.lines))
    });
    ranked.truncate(CUT);
    Ok(Native {
        bytes,
        kept_bytes: ranked
            .iter()
            .map(|(path, file)| format!("{path}:{}\n", file.lines).len())
            .sum(),
        results: ranked
            .into_iter()
            .map(|(path, _)| Found {
                path,
                ..Found::default()
            })
            .collect(),
    })
}

impl Checkout<'_> {
    fn keeps(&self, path: &str) -> bool {
        self.extensions
            .iter()
            .any(|extension| path.ends_with(extension.as_str()))
            && (self.scope.is_empty() || self.scope.iter().any(|part| path.contains(part.as_str())))
    }
}

/// Case-insensitive fixed-string `git grep`.
async fn grep(checkout: &Checkout<'_>, options: &[&str], text: &str) -> Result<String, String> {
    let mut args = vec!["grep", "--no-color", "-I", "-i", "-F"];
    args.extend(options);
    git(checkout, &args, Some(text)).await
}

async fn git(
    checkout: &Checkout<'_>,
    args: &[&str],
    pattern: Option<&str>,
) -> Result<String, String> {
    let mut command = isolated(checkout.iso, checkout.root, Path::new("git"));
    command.args(["-c", "core.quotepath=off"]).args(args);
    if let Some(pattern) = pattern {
        command.arg("-e").arg(pattern);
    }
    command.arg("--");
    command.args(
        checkout
            .extensions
            .iter()
            .map(|extension| format!("*{extension}")),
    );
    let output = process::output(command, process::STEP_DEADLINE).await?;
    // `git grep` exits with 1 when nothing matches.
    if !output.status.success() && output.status.code() != Some(1) {
        return Err(format!(
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Words of three or more letters, without the most common English ones.
fn keywords(query: &str) -> Vec<String> {
    const COMMON: [&str; 36] = [
        "the",
        "and",
        "for",
        "that",
        "this",
        "with",
        "from",
        "its",
        "not",
        "does",
        "how",
        "when",
        "into",
        "can",
        "any",
        "all",
        "has",
        "have",
        "been",
        "after",
        "before",
        "without",
        "are",
        "one",
        "out",
        "way",
        "something",
        "else",
        "being",
        "them",
        "than",
        "then",
        "their",
        "which",
        "whether",
        "also",
    ];
    let mut words = Vec::new();
    for word in query.split(|c: char| !c.is_alphanumeric()) {
        let word = word.to_lowercase();
        if word.len() > 2 && !COMMON.contains(&word.as_str()) && !words.contains(&word) {
            words.push(word);
        }
    }
    words
}

/// The name that a line defines.
fn defined_name<'a>(extension: &str, line: &'a str) -> Option<&'a str> {
    static PATTERNS: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
        [
            (
                ".rs",
                r#"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:default|const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*(?:fn|struct|enum|trait|type|union|mod|macro_rules!|const|static)\s+(?:mut\s+)?([A-Za-z_]\w*)"#,
            ),
            (".py", r"^\s*(?:async\s+)?(?:def|class)\s+([A-Za-z_]\w*)"),
            (
                ".ts",
                r"^\s*(?:export\s+)?(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|class|interface|const\s+enum|enum|type|const|let|var)\s+([A-Za-z_$][\w$]*)\s*(?:[=<({:]|extends|implements|$)",
            ),
            (
                ".go",
                r"^(?:func\s+(?:\([^)]*\)\s*)?|type\s+|(?:const|var)\s+)([A-Za-z_]\w*)",
            ),
            // A method of an interface: a result type follows the parameters.
            (".go", r"^\t([A-Za-z_]\w*)\([^()]*\)\s+[\w*\[(]"),
        ]
        .into_iter()
        .filter_map(|(extension, pattern)| Some((extension, Regex::new(pattern).ok()?)))
        .collect()
    });
    PATTERNS
        .iter()
        .filter(|(known, _)| *known == extension)
        .find_map(|(_, pattern)| Some(pattern.captures(line)?.get(1)?.as_str()))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;

    use tempfile::TempDir;

    use super::*;

    fn repository(files: &[(&str, &str)]) -> TempDir {
        let directory = TempDir::new().expect("temporary directory");
        for (path, text) in files {
            let path = directory.path().join(path);
            fs::create_dir_all(path.parent().expect("parent")).expect("directories");
            fs::write(path, text).expect("source file");
        }
        for args in [["init", "-q"], ["add", "."]] {
            let status = Command::new("git")
                .args(args)
                .current_dir(directory.path())
                .status()
                .expect("git");
            assert!(status.success());
        }
        directory
    }

    fn places(native: &Native) -> Vec<(String, Option<u32>, Option<String>)> {
        native
            .results
            .iter()
            .map(|found| (found.path.clone(), found.line, found.name.clone()))
            .collect()
    }

    fn place(path: &str, line: u32, name: &str) -> (String, Option<u32>, Option<String>) {
        (path.into(), Some(line), Some(name.into()))
    }

    const FILES: [(&str, &str); 4] = [
        (
            "src/a.rs",
            "fn caller() { trim(); }\npub(crate) fn trim() {}\n",
        ),
        ("src/b.rs", "pub fn trim_prefix() {}\n"),
        ("src/line_buffer.rs", "// fill the buffer\nstruct Holder;\n"),
        ("notes.md", "fn trim() in the documentation, buffer line\n"),
    ];

    #[test]
    fn reads_the_name_that_a_line_defines() {
        for (extension, line, name) in [
            (".rs", "pub(crate) async unsafe fn run<T>(x: T) {", "run"),
            (".rs", "macro_rules! err {", "err"),
            (".py", "    async def solve(request):", "solve"),
            (
                ".ts",
                "export default async function queueJob(job) {",
                "queueJob",
            ),
            (
                ".ts",
                "export const computed: typeof _computed = (",
                "computed",
            ),
            (
                ".go",
                "func (c *Client) Clone(ctx context.Context) {",
                "Clone",
            ),
            (".go", "type Options struct {", "Options"),
            (
                ".go",
                "\tGitProtocol(hostname string) ConfigEntry",
                "GitProtocol",
            ),
            (
                ".go",
                "\tListRepos(context.Context) ([]*Repo, error)",
                "ListRepos",
            ),
        ] {
            assert_eq!(defined_name(extension, line), Some(name), "{line}");
        }
        assert_eq!(defined_name(".rs", "    run(1);"), None);
        assert_eq!(defined_name(".go", "\tfmt.Println(name)"), None);
        assert_eq!(defined_name(".go", "\trun(name) // done"), None);
        assert_eq!(defined_name(".go", "\tif ready(name) {"), None);
        assert_eq!(defined_name(".ts", "  type Error,"), None);
    }

    #[test]
    fn takes_the_meaningful_words_of_a_query() {
        assert_eq!(
            keywords("Decide how many threads to use when the user does not say: threads!"),
            ["decide", "many", "threads", "use", "user", "say"]
        );
    }

    #[tokio::test]
    async fn prefers_exact_definitions_then_partial_ones() {
        let directory = repository(&FILES);
        let iso = IsolatedEnv::new("balanced").expect("isolation");
        let extensions = [".rs".to_owned()];
        let checkout = Checkout {
            iso: &iso,
            root: directory.path(),
            extensions: &extensions,
            scope: &[],
        };

        let lookup = |name: &str| Lookup {
            name: name.to_owned(),
            ..Lookup::default()
        };
        let exact = identifier(&checkout, &lookup("trim"))
            .await
            .expect("search");
        assert_eq!(places(&exact), [place("src/a.rs", 2, "trim")]);
        let kept = "src/a.rs:2:pub(crate) fn trim() {}\n";
        assert_eq!(exact.kept_bytes, kept.len());
        // The command printed every line that mentions the name.
        let printed = "src/a.rs:1:fn caller() { trim(); }\n\
                       src/a.rs:2:pub(crate) fn trim() {}\n\
                       src/b.rs:1:pub fn trim_prefix() {}\n";
        assert_eq!(exact.bytes, printed.len());

        let partial = identifier(&checkout, &lookup("trim_pre"))
            .await
            .expect("search");
        assert_eq!(places(&partial), [place("src/b.rs", 1, "trim_prefix")]);

        let mention = identifier(&checkout, &lookup("fill"))
            .await
            .expect("search");
        assert_eq!(
            places(&mention),
            [("src/line_buffer.rs".to_owned(), Some(1), None)]
        );

        let none = identifier(&checkout, &lookup("absent"))
            .await
            .expect("search");
        assert!(none.results.is_empty() && none.bytes == 0);
    }

    #[tokio::test]
    async fn lists_exact_then_partial_definitions_for_a_fragment() {
        let directory = repository(&FILES);
        let iso = IsolatedEnv::new("balanced").expect("isolation");
        let extensions = [".rs".to_owned()];
        let checkout = Checkout {
            iso: &iso,
            root: directory.path(),
            extensions: &extensions,
            scope: &[],
        };
        let fragment = Lookup {
            name: "trim".into(),
            partial: true,
            owner: None,
        };

        let found = identifier(&checkout, &fragment).await.expect("search");

        assert_eq!(
            places(&found),
            [
                place("src/a.rs", 2, "trim"),
                place("src/b.rs", 1, "trim_prefix")
            ]
        );
    }

    #[tokio::test]
    async fn puts_the_file_of_the_owner_first() {
        let directory = repository(&[
            ("src/a.rs", "fn fill() {}\n"),
            (
                "src/b.rs",
                "struct Buffer;\nimpl Buffer {\n    fn fill(&self) {}\n}\n",
            ),
        ]);
        let iso = IsolatedEnv::new("balanced").expect("isolation");
        let extensions = [".rs".to_owned()];
        let checkout = Checkout {
            iso: &iso,
            root: directory.path(),
            extensions: &extensions,
            scope: &[],
        };
        let qualified = Lookup {
            name: "fill".into(),
            partial: false,
            owner: Some("Buffer".into()),
        };

        let found = identifier(&checkout, &qualified).await.expect("search");

        assert_eq!(
            places(&found),
            [place("src/b.rs", 3, "fill"), place("src/a.rs", 1, "fill")]
        );
    }

    #[tokio::test]
    async fn weighs_a_rare_word_above_common_ones() {
        let directory = repository(&[
            (
                "src/a.rs",
                "// read the value, store the value\n// read store value\n",
            ),
            ("src/b.rs", "// read value\n"),
            ("src/c.rs", "// read store\n"),
            ("src/d.rs", "// hyperlink\n"),
        ]);
        let iso = IsolatedEnv::new("balanced").expect("isolation");
        let extensions = [".rs".to_owned()];
        let checkout = Checkout {
            iso: &iso,
            root: directory.path(),
            extensions: &extensions,
            scope: &[],
        };

        let ranked = words(&checkout, "read hyperlink").await.expect("search");

        assert_eq!(ranked.results[0].path, "src/d.rs");
    }

    #[tokio::test]
    async fn ranks_files_by_words_in_their_text_and_path() {
        let directory = repository(&FILES);
        let iso = IsolatedEnv::new("balanced").expect("isolation");
        let extensions = [".rs".to_owned()];
        let mut checkout = Checkout {
            iso: &iso,
            root: directory.path(),
            extensions: &extensions,
            scope: &[],
        };

        let ranked = words(&checkout, "line buffer trim").await.expect("search");
        assert!(ranked.bytes > ranked.kept_bytes && ranked.kept_bytes > 0);
        let paths: Vec<&str> = ranked
            .results
            .iter()
            .map(|found| found.path.as_str())
            .collect();
        assert_eq!(paths, ["src/line_buffer.rs", "src/a.rs", "src/b.rs"]);

        let scope = ["src/b".to_owned()];
        checkout.scope = &scope;
        let scoped = words(&checkout, "line buffer trim").await.expect("search");
        assert_eq!(scoped.results.len(), 1);
    }
}
