use super::*;

#[test]
fn embedded_fixtures_have_exact_pins_unique_cases_and_valid_patterns() {
    for language in [Language::Abap, Language::Java] {
        let corpus: Map<String, Value> = serde_json::from_slice(language.corpus()).unwrap();
        for repository in corpus.values() {
            let spec: Repository = serde_json::from_value(repository.clone()).unwrap();
            assert_eq!(spec.commit.len(), 40);
            assert!(spec.commit.bytes().all(|b| b.is_ascii_hexdigit()));
            for kind in ["queries", "edges", "symbols"] {
                let cases: Vec<_> = entries(&repository[kind]).collect();
                let ids: BTreeSet<_> = cases
                    .iter()
                    .map(|case| case["id"].as_str().unwrap())
                    .collect();
                assert_eq!(ids.len(), cases.len());
            }
            for case in entries(&repository["queries"]) {
                for field in ["grep_expected", "mcp_expected"] {
                    let values: Vec<_> = strings(&case[field]).map(str::to_owned).collect();
                    query::patterns(&values, language).unwrap();
                }
            }
        }
    }
}

#[test]
fn stdio_evidence_requires_a_record_from_the_right_subject() {
    let case = serde_json::from_value(json!({
        "id":"call","tool":"tokensave_callers","args":{},"grep":"call","grep_expected":[],
        "mcp_subject":{"qualified_name":"routine"},
        "mcp_records":[{"file":"work.abap","line":3}],
        "mcp_forbidden":[{"file":"other.abap","line":3}]
    }))
    .unwrap();
    let expected = json!({"file":"work.abap","line":3});
    let mut payload = json!({
        "matches":[
            {"qualified_name":"routine","callers":[{"file":"work.abap","line":4},{"file":"other.abap","line":3}]},
            {"qualified_name":"unrelated","callers":[expected]}
        ],
        "suggestions":[expected]
    });
    let response =
        |payload: &Value| Ok(json!({"result":{"content":[{"text":payload.to_string()}]}}));
    let error = query::evaluate_response(response(&payload), &case, &[], 0).unwrap_err();
    assert_eq!(
        error["missing"],
        json!([expected, {"unexpected":{"file":"other.abap","line":3}}])
    );
    payload["matches"][0]["callers"] = json!([expected]);
    assert!(query::evaluate_response(response(&payload), &case, &[], 1).is_ok());
    for response in [
        json!({"error":{"message":"failed"}}),
        json!({"result":{"isError":true}}),
        json!({"result":{"content":[]}}),
    ] {
        let failure = query::evaluate_response(Ok(response), &case, &[], -1).unwrap_err();
        assert_eq!(failure["kind"], "tool_error");
        assert_eq!(failure["trial"], -1);
    }
}

#[test]
fn text_evidence_matches_case_insensitively_on_one_result_line() {
    let pattern = r"^src/work\.abap:3(?:-\d+)?: routine \(function\)".to_owned();
    let case = serde_json::from_value(json!({
        "id":"search","tool":"tokensave_search","args":{},"grep":"routine",
        "grep_expected":[],"mcp_expected":[pattern]
    }))
    .unwrap();
    let patterns = query::patterns(&[pattern], Language::Abap).unwrap();
    let response = |text| Ok(json!({"result":{"content":[{"text":text}]}}));
    assert!(query::evaluate_response(
        response("src/work.abap:3-8: ROUTINE (function)"),
        &case,
        &patterns,
        0
    )
    .is_ok());
    assert!(query::evaluate_response(
        response("src/work.abap:3-8: wrong (function)\nsrc/other.abap:3-8: routine (function)"),
        &case,
        &patterns,
        0,
    )
    .is_err());
}

#[tokio::test]
async fn graph_checks_distinguish_overloads_and_similar_targets() {
    let db = libsql::Builder::new_local(":memory:")
        .build()
        .await
        .unwrap();
    let db = db.connect().unwrap();
    db.execute_batch(
        "
        CREATE TABLE nodes(id INTEGER, kind TEXT, name TEXT, qualified_name TEXT, file_path TEXT,
                           start_line INTEGER, end_line INTEGER);
        CREATE TABLE edges(source INTEGER, target INTEGER, kind TEXT);
        INSERT INTO nodes VALUES
            (1, 'method', 'trim', 'U::trim', 'U.java', 9, 12),
            (2, 'method', 'hasLength', 'U::hasLength', 'U.java', 19, 22),
            (3, 'method', 'hasLength', 'U::hasLength', 'U.java', 29, 32),
            (4, 'method', 'hasLength', 'Other::hasLength', 'Other.java', 1, 3);
        INSERT INTO edges VALUES (1, 3, 'calls'), (1, 4, 'calls');
    ",
    )
    .await
    .unwrap();
    let cases: Vec<graph::Edge> = serde_json::from_value(json!([
        {"id":"right","source":["U.java","trim"],"target":["U.java","hasLength"],"target_line":31,"kind":"calls","expected":true},
        {"id":"wrong","source":["U.java","trim"],"target":["U.java","hasLength"],"target_line":21,"kind":"calls","expected":false},
        {"id":"case","source":["U.java","TRIM"],"target":["U.java","hasLength"],"kind":"calls","expected":false}
    ])).unwrap();
    let checks = graph::verify_edges(&db, &cases, &BTreeSet::from(["U.java"]), Language::Java)
        .await
        .unwrap();
    assert_eq!(checks["right"]["observed"], true);
    assert_eq!(checks["wrong"]["observed"], false);
    assert_eq!(checks["wrong"]["same_file_target_lines"], json!([30]));
    assert_eq!(
        checks["wrong"]["same_name_targets_in_other_files"],
        json!(["Other.java"])
    );
    assert_eq!(checks["case"]["source_nodes"], 0);

    let cases: Vec<graph::Symbol> = serde_json::from_value(json!([
        {"id":"present","name":"hasLength","file":"U.java","line":21,"expected":true},
        {"id":"generated","name":"FetchRequestData","kind":"class","expected":false}
    ]))
    .unwrap();
    let checks = graph::verify_symbols(&db, &cases, Language::Java)
        .await
        .unwrap();
    assert_eq!(checks["present"]["matches"][0]["line"], 20);
    assert_eq!(checks["generated"]["observed"], false);
}

#[test]
fn baseline_allows_known_misses_but_reports_new_misses_and_tool_errors() {
    let repos = json!({"repo":{
        "index_trials":[{"java_missing_files":["Known.java","New.java"]}],
        "edge_checks":{"edge":{"observed":true,"expected":false,"source_nodes":1,"target_nodes":0}},
        "symbol_checks":{"symbol":{"observed":false,"expected":true}},
        "queries":[
            {"id":"known", "mcp_correct":false, "failures":[{"kind":"missing_evidence"}]},
            {"id":"broken", "mcp_correct":false, "failures":[{"kind":"tool_error"}]},
            {"id":"new", "mcp_correct":false, "failures":[{"kind":"missing_evidence"}]}
        ]
    }});
    let known = json!({"repo":{"missing_files":["Known.java"],"target_endpoints":["edge"],"queries":["known","broken"]}});
    assert_eq!(
        compare_baseline(repos.as_object().unwrap(), &known, "java"),
        [
            "repo: missing indexed files: New.java",
            "repo/edge: graph edge mismatch",
            "repo/symbol: symbol mismatch",
            "repo/broken: MCP tool error",
            "repo/new: missing expected MCP evidence",
        ]
    );
}
