//! Reads ranked results from TokenSave tool responses.

use serde_json::Value;

use super::score::Found;

/// The results of `tokensave_context`.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Context {
    /// Ranked by the tool.
    pub(super) entry_points: Vec<Found>,
    /// Grouped by file in path order, without test files.
    pub(super) related: Vec<Found>,
}

/// The text blocks of a tool response. A failed call is an error.
pub(crate) fn text_blocks(response: &Value) -> Result<Vec<String>, String> {
    if let Some(error) = response.get("error") {
        return Err(format!("tool call failed: {error}"));
    }
    let blocks: Vec<String> = response["result"]["content"]
        .as_array()
        .ok_or("tool response without content")?
        .iter()
        .filter_map(|block| block["text"].as_str().map(str::to_owned))
        .collect();
    if response["result"]["isError"].as_bool() == Some(true) {
        return Err(format!("tool call failed: {}", blocks.join(" ")));
    }
    Ok(blocks)
}

/// The results of `tokensave_search` with `format` set to `json`.
pub(crate) fn search(blocks: &[String]) -> Result<Vec<Found>, String> {
    // The list is inside `results` when the response also carries a hint.
    let items = blocks
        .iter()
        .find_map(|block| match serde_json::from_str(block) {
            Ok(Value::Array(items)) => Some(items),
            Ok(Value::Object(mut object)) => match object.remove("results") {
                Some(Value::Array(items)) => Some(items),
                _ => None,
            },
            _ => None,
        })
        .ok_or_else(|| format!("search response without a list: {}", blocks.join(" ")))?;
    items.iter().map(search_item).collect()
}

fn search_item(item: &Value) -> Result<Found, String> {
    let line = |key: &str| item[key].as_u64().and_then(|line| u32::try_from(line).ok());
    Ok(Found {
        path: item["file"]
            .as_str()
            .ok_or_else(|| format!("search result without a file: {item}"))?
            .to_owned(),
        name: item["name"].as_str().map(str::to_owned),
        line: line("line"),
        end: line("end_line"),
    })
}

pub(super) fn context(blocks: &[String]) -> Result<Context, String> {
    let text = blocks
        .iter()
        .find(|block| block.contains("### Entry Points"))
        .ok_or_else(|| {
            format!(
                "context response without entry points: {}",
                blocks.join(" ")
            )
        })?;
    let mut context = Context::default();
    let mut section = "";
    for line in text.lines() {
        if line.starts_with("### ") {
            section = line;
            continue;
        }
        let Some(item) = line.strip_prefix("- ") else {
            continue;
        };
        match section {
            "### Entry Points" => context
                .entry_points
                .push(entry_point(item).ok_or_else(|| format!("unreadable entry point: {item}"))?),
            "### Related Symbols" => related(item, &mut context.related),
            _ => {}
        }
    }
    Ok(context)
}

/// Reads `**name** (kind) - path:line`.
fn entry_point(item: &str) -> Option<Found> {
    let (name, rest) = item.strip_prefix("**")?.split_once("** (")?;
    let (_, place) = rest.split_once(") - ")?;
    let (path, line) = place.rsplit_once(':')?;
    Some(Found {
        path: path.to_owned(),
        name: Some(name.to_owned()),
        line: Some(line.trim().parse().ok()?),
        end: None,
    })
}

/// Reads `path: name:line, name:line`. A name can contain `, ` or `:`, so an
/// entry ends at the first `:line` that is followed by `, ` or the end.
fn related(item: &str, found: &mut Vec<Found>) {
    let Some((path, symbols)) = item.split_once(": ") else {
        return;
    };
    let mut start = 0;
    for (index, _) in symbols.match_indices(':') {
        if index < start {
            continue;
        }
        let digits = symbols[index + 1..]
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(symbols.len() - index - 1);
        let after = index + 1 + digits;
        if digits == 0 || !(after == symbols.len() || symbols[after..].starts_with(", ")) {
            continue;
        }
        if let Ok(line) = symbols[index + 1..after].parse() {
            found.push(Found {
                path: path.to_owned(),
                name: Some(symbols[start..index].to_owned()),
                line: Some(line),
                end: None,
            });
        }
        start = (after + 2).min(symbols.len());
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn found(path: &str, name: &str, line: u32, end: Option<u32>) -> Found {
        Found {
            path: path.into(),
            name: Some(name.into()),
            line: Some(line),
            end,
        }
    }

    #[test]
    fn rejects_failed_calls() {
        let error = json!({"error": {"code": -32000, "message": "no index"}});
        let failed =
            json!({"result": {"isError": true, "content": [{"type": "text", "text": "x"}]}});

        assert!(text_blocks(&error).is_err());
        assert!(text_blocks(&failed).is_err());
        assert!(text_blocks(&json!({"result": {}})).is_err());
    }

    #[test]
    fn reads_search_results_in_rank_order() {
        let list = r#"[{"name":"alpha","kind":"function","file":"lib.rs","line":3,"end_line":5,"score":14.0}]"#;
        let response = json!({"result": {"content": [
            {"type": "text", "text": "WARNING: Index last synced 2 minutes ago"},
            {"type": "text", "text": list},
        ]}});
        let blocks = text_blocks(&response).unwrap_or_default();

        assert_eq!(
            search(&blocks),
            Ok(vec![found("lib.rs", "alpha", 3, Some(5))])
        );
        assert_eq!(search(&["[]".to_owned()]), Ok(vec![]));
        let hinted = r#"{"results": [], "hint": "Other projects sit beside this one."}"#;
        assert_eq!(search(&[hinted.to_owned()]), Ok(vec![]));
        assert!(search(&["Unknown argument".to_owned()]).is_err());
    }

    #[test]
    fn reads_entry_points_and_related_symbols() {
        let text = "## Code Context\n**Query:** q\n\n### Entry Points\n\
            - **alpha** (function) - src/a.rs:1\n  `pub fn alpha()`\n\
            - **LineBuffer::fill** (method) - src/b.rs:40\n\n\
            ### Related Symbols\n- src/a.rs: alpha:1, beta:2\n- src/b.rs: impl<A, B> Foo:7\n\
            - test/fixture files: 3 symbols across 1 files (tokensave_callers on an entry point)\n\n\
            ### Code\n```rust\n- not: a_symbol:9\n```\n";

        let context = context(&[text.to_owned()]).unwrap_or_default();

        assert_eq!(
            context.entry_points,
            vec![
                found("src/a.rs", "alpha", 1, None),
                found("src/b.rs", "LineBuffer::fill", 40, None),
            ]
        );
        assert_eq!(
            context.related,
            vec![
                found("src/a.rs", "alpha", 1, None),
                found("src/a.rs", "beta", 2, None),
                found("src/b.rs", "impl<A, B> Foo", 7, None),
            ]
        );
    }

    #[test]
    fn reads_an_empty_context_and_rejects_other_text() {
        let text = "## Code Context\n\n### Entry Points\n_No entry points found._\n\n\
            ### Related Symbols\n_No related symbols._\n\n### Code\n";

        assert_eq!(context(&[text.to_owned()]), Ok(Context::default()));
        assert!(context(&["index not found".to_owned()]).is_err());
        let changed = "### Entry Points\n- alpha in src/a.rs\n";
        assert!(context(&[changed.to_owned()]).is_err());
    }
}
