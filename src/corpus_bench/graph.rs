use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use libsql::{Connection, OpenFlags, Value as SqlValue};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use super::{Language, Result};

const EDGE_JOIN: &str =
    "FROM edges e JOIN nodes s ON s.id = e.source JOIN nodes t ON t.id = e.target";

#[derive(Deserialize)]
pub(super) struct Edge {
    id: String,
    source: (String, String),
    target: (String, String),
    source_line: Option<NonZeroU32>,
    target_line: Option<NonZeroU32>,
    kind: String,
    expected: bool,
}

#[derive(Deserialize)]
pub(super) struct Symbol {
    id: String,
    name: String,
    file: Option<String>,
    kind: Option<String>,
    qualified_name: Option<String>,
    line: Option<NonZeroU32>,
    expected: bool,
}

pub(super) fn database(project: &Path) -> Result<PathBuf> {
    for base in [project.join(".tokensave/beta"), project.join(".tokensave")] {
        let metadata = base.join("branch-meta.json");
        if metadata.is_file() {
            let data: Value = serde_json::from_slice(&fs::read(metadata)?)?;
            let branch = data["default_branch"]
                .as_str()
                .ok_or("missing default branch")?;
            let path = data["branches"][branch]["db_file"]
                .as_str()
                .ok_or("missing branch db_file")?;
            let path = base.join(path).canonicalize()?;
            if !path.starts_with(base.canonicalize()?) {
                return Err("branch database is outside the index directory".into());
            }
            return Ok(path);
        }
        let path = base.join("tokensave.db");
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(format!("no TokenSave index under {}", project.display()).into())
}

pub(super) async fn open(path: &Path) -> Result<Connection> {
    let db = libsql::Builder::new_local(path)
        .flags(OpenFlags::SQLITE_OPEN_READ_ONLY)
        .build()
        .await?;
    Ok(db.connect()?)
}

pub(super) async fn indexed_files(
    db: &Connection,
    language: Language,
) -> Result<BTreeMap<String, i64>> {
    let pattern = format!("%{}", &language.pathspec()[1..]);
    let mut rows = db
        .query(
            "SELECT path, node_count FROM files WHERE lower(path) LIKE ?",
            [pattern],
        )
        .await?;
    let mut files = BTreeMap::new();
    while let Some(row) = rows.next().await? {
        files.insert(row.get(0)?, row.get(1)?);
    }
    Ok(files)
}

fn name_filter(column: &str, language: Language) -> String {
    if language.insensitive() {
        format!("lower({column}) = lower(?)")
    } else {
        format!("{column} = ?")
    }
}

fn line_filter(alias: &str, line: Option<NonZeroU32>, params: &mut Vec<SqlValue>) -> String {
    if let Some(line) = line {
        let line = i64::from(line.get() - 1);
        params.extend([SqlValue::Integer(line), SqlValue::Integer(line)]);
        format!(" AND {alias}start_line <= ? AND {alias}end_line >= ?")
    } else {
        String::new()
    }
}

fn endpoint(
    alias: &str,
    (file, name): &(String, String),
    line: Option<NonZeroU32>,
    language: Language,
) -> (String, Vec<SqlValue>) {
    let mut params = vec![file.clone().into(), name.clone().into()];
    let name = name_filter(&format!("{alias}.name"), language);
    let range = line_filter(&format!("{alias}."), line, &mut params);
    (format!("{alias}.file_path = ? AND {name}{range}"), params)
}

pub(super) async fn verify_edges(
    db: &Connection,
    cases: &[Edge],
    tracked: &BTreeSet<&str>,
    language: Language,
) -> Result<Map<String, Value>> {
    let mut checks = Map::new();
    for case in cases {
        for file in [&case.source.0, &case.target.0] {
            if !tracked.contains(file.as_str()) {
                return Err(format!("{} refers to untracked file {file}", case.id).into());
            }
        }
        let (source, source_params) = endpoint("s", &case.source, case.source_line, language);
        let (target, target_params) = endpoint("t", &case.target, case.target_line, language);
        let mut params = source_params.clone();
        params.extend(target_params.clone());
        params.push(case.kind.clone().into());
        let observed = db
            .query(
                &format!("SELECT 1 {EDGE_JOIN} WHERE {source} AND {target} AND e.kind = ? LIMIT 1"),
                params,
            )
            .await?
            .next()
            .await?
            .is_some();
        let source_nodes = count_nodes(db, "s", &source, source_params.clone()).await?;
        let target_nodes = count_nodes(db, "t", &target, target_params).await?;
        let target_name = name_filter("t.name", language);
        let mut loose_params = source_params;
        loose_params.extend([
            case.target.0.clone().into(),
            case.target.1.clone().into(),
            case.kind.clone().into(),
        ]);
        let mut rows = db
            .query(
                &format!(
                    "SELECT DISTINCT t.file_path {EDGE_JOIN}
                     WHERE {source} AND t.file_path != ? AND {target_name} AND e.kind = ?
                     ORDER BY t.file_path"
                ),
                loose_params.clone(),
            )
            .await?;
        let mut other_targets = Vec::<String>::new();
        while let Some(row) = rows.next().await? {
            other_targets.push(row.get(0)?);
        }
        let mut check = json!({
            "expected": case.expected,
            "observed": observed,
            "source_nodes": source_nodes,
            "target_nodes": target_nodes,
            "same_name_targets_in_other_files": other_targets,
        });
        if case.target_line.is_some() {
            let mut rows = db
                .query(
                    &format!(
                        "SELECT DISTINCT t.start_line {EDGE_JOIN}
                         WHERE {source} AND t.file_path = ? AND {target_name} AND e.kind = ?
                         ORDER BY t.start_line"
                    ),
                    loose_params,
                )
                .await?;
            let mut lines = Vec::new();
            while let Some(row) = rows.next().await? {
                lines.push(row.get::<i64>(0)? + 1);
            }
            check["same_file_target_lines"] = json!(lines);
        }
        if checks.insert(case.id.clone(), check).is_some() {
            return Err(format!("duplicate edge case {}", case.id).into());
        }
    }
    Ok(checks)
}

async fn count_nodes(
    db: &Connection,
    alias: &str,
    filter: &str,
    params: Vec<SqlValue>,
) -> Result<i64> {
    let mut rows = db
        .query(
            &format!("SELECT count(*) FROM nodes {alias} WHERE {filter}"),
            params,
        )
        .await?;
    Ok(rows.next().await?.ok_or("missing endpoint count")?.get(0)?)
}

pub(super) async fn verify_symbols(
    db: &Connection,
    cases: &[Symbol],
    language: Language,
) -> Result<Map<String, Value>> {
    let mut checks = Map::new();
    for case in cases {
        let mut filter = name_filter("name", language);
        let mut params = vec![case.name.clone().into()];
        for (column, field) in [
            ("file_path", &case.file),
            ("kind", &case.kind),
            ("qualified_name", &case.qualified_name),
        ] {
            if let Some(value) = field {
                filter.push_str(&format!(" AND {column} = ?"));
                params.push(value.clone().into());
            }
        }
        filter.push_str(&line_filter("", case.line, &mut params));
        let mut rows = db
            .query(
                &format!(
                    "SELECT kind, qualified_name, file_path, start_line FROM nodes WHERE {filter}
                      ORDER BY file_path, start_line LIMIT 20"
                ),
                params,
            )
            .await?;
        let mut matches = Vec::new();
        while let Some(row) = rows.next().await? {
            matches.push(json!({
                "kind": row.get::<String>(0)?,
                "qualified_name": row.get::<Option<String>>(1)?,
                "file": row.get::<String>(2)?,
                "line": row.get::<i64>(3)? + 1,
            }));
        }
        let check =
            json!({"expected": case.expected, "observed": !matches.is_empty(), "matches": matches});
        if checks.insert(case.id.clone(), check).is_some() {
            return Err(format!("duplicate symbol case {}", case.id).into());
        }
    }
    Ok(checks)
}

pub(super) fn precision_recall(checks: &Map<String, Value>) -> Value {
    let (mut tp, mut fp, mut missed) = (0, 0, 0);
    for check in checks.values() {
        match (check["expected"] == true, check["observed"] == true) {
            (true, true) => tp += 1,
            (false, true) => fp += 1,
            (true, false) => missed += 1,
            (false, false) => {}
        }
    }
    json!({
        "tp": tp, "fp": fp, "fn": missed,
        "precision": (tp + fp > 0).then(|| f64::from(tp) / f64::from(tp + fp)),
        "recall": (tp + missed > 0).then(|| f64::from(tp) / f64::from(tp + missed)),
    })
}
