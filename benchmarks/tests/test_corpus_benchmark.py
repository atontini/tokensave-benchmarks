"""Regression tests for the pinned language corpus benchmarks."""

import json
import sqlite3
import sys
import tempfile
import unittest
from contextlib import closing
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import corpus_benchmark


class AbapCorpusTests(unittest.TestCase):
    def test_pins_are_exact_commits_and_cases_are_unique(self):
        for profile in corpus_benchmark.LANGUAGES.values():
            corpus = json.loads(profile["corpus"].read_text(encoding="utf-8"))
            for repository in corpus.values():
                self.assertRegex(repository["commit"], r"^[0-9a-f]{40}$")
                for case_type in ("queries", "edges", "symbols"):
                    identifiers = [case["id"] for case in repository.get(case_type, [])]
                    self.assertEqual(len(identifiers), len(set(identifiers)))

    def test_only_correct_responses_contribute_samples(self):
        case = {
            "id": "test-subroutine",
            "tool": "tokensave_callers",
            "args": {"symbol": "routine"},
            "grep": "PERFORM routine",
            "grep_paths": ["src/*.abap"],
            "grep_expected": [r"src/work\.abap:3:"],
            "mcp_expected": [r"src/work\.abap:3:"],
        }
        client = mock.Mock()
        client.is_error = corpus_benchmark.TokensaveMcp.is_error
        evidence = {"result": {"content": [{"text": "src/work.abap:3:"}]}}
        client.call_tool.side_effect = [
            evidence,  # warmup
            {"result": {"isError": True}},
            {"result": {"content": [{"text": "wrong evidence"}]}},
            evidence,
        ]
        with mock.patch.object(corpus_benchmark, "checked", return_value="src/work.abap:3: PERFORM routine") as grep:
            result = corpus_benchmark.retrieval_case(client, Path("unused"), case, {}, 1, 3)
        self.assertEqual(grep.call_args.args[0][-2:], ["--", "src/*.abap"])
        self.assertEqual(len(result["grep_samples_ms"]), 3)
        self.assertEqual(len(result["mcp_samples_ms"]), 1)
        self.assertFalse(result["mcp_correct"])
        self.assertIsNone(result["mcp_vs_grep_savings_pct"])
        self.assertEqual([failure["trial"] for failure in result["failures"]], [0, 1])

    def test_file_line_and_symbol_must_come_from_the_same_text_row(self):
        case = {"mcp_expected": [r"^src/work\.abap:3(?:-\d+)?: routine \(function\)"]}
        split = ["src/work.abap:3-8: wrong (function)\nsrc/other.abap:3-8: routine (function)"]
        self.assertEqual(corpus_benchmark.mcp_evidence_missing(split, case), case["mcp_expected"])
        self.assertEqual(
            corpus_benchmark.mcp_evidence_missing(["src/work.abap:3-8: ROUTINE (function)"], case), [],
        )

    def test_call_records_exclude_suggestions_and_combine_fields(self):
        expected = {"file": "src/work.abap", "line": 3}
        case = {
            "id": "call", "tool": "tokensave_callers", "mcp_records": [expected],
            "mcp_subject": {"qualified_name": "routine"},
        }
        payload = {
            "matches": [
                {"qualified_name": "routine", "callers": [{"file": "src/work.abap", "line": 4}, {"file": "other", "line": 3}]},
                {"qualified_name": "another_routine", "callers": [expected]},
            ],
            "suggestions": [expected],
        }
        self.assertEqual(corpus_benchmark.mcp_evidence_missing([json.dumps(payload)], case), [expected])
        payload["matches"][0]["callers"].append(expected)
        self.assertEqual(corpus_benchmark.mcp_evidence_missing([json.dumps(payload)], case), [])

    def test_edge_miss_distinguishes_indexed_endpoint_from_wrong_file(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "index.db"
            with closing(sqlite3.connect(path)) as db:
                db.executescript("""
                    CREATE TABLE nodes(id INTEGER, file_path TEXT, name TEXT);
                    CREATE TABLE edges(source INTEGER, target INTEGER, kind TEXT);
                    INSERT INTO nodes VALUES (1, 'source.abap', 'run'), (2, 'other.abap', 'create');
                    INSERT INTO edges VALUES (1, 2, 'calls');
                """)
            case = {"id": "call", "source": ["source.abap", "RUN"], "target": ["expected.abap", "CREATE"],
                    "kind": "calls", "expected": True}
            result = corpus_benchmark.verify_edges(path, [case], {"source.abap", "expected.abap"})["call"]
        self.assertFalse(result["observed"])
        self.assertEqual((result["source_nodes"], result["target_nodes"]), (1, 0))
        self.assertEqual(result["same_name_targets_in_other_files"], ["other.abap"])

    def test_baseline_allows_known_semantic_misses_and_flags_new_failures(self):
        known = {"id": "old", "mcp_correct": False, "failures": [{"kind": "missing_evidence"}]}
        result = {"index_trials": [{"abap_missing_files": []}], "edge_checks": {}, "queries": [known]}
        report = {"repos": {"repository": result}}
        baseline = {"known_misses": {"repository": {"queries": ["old"]}}}
        self.assertEqual(corpus_benchmark.compare_baseline(report, baseline), [])
        result["queries"].append(dict(known, id="new"))
        known["failures"] = [{"kind": "tool_error"}]
        self.assertEqual(corpus_benchmark.compare_baseline(report, baseline), [
            "repository/old: MCP tool error", "repository/new: missing expected MCP evidence",
        ])

    def test_known_missing_endpoint_does_not_allow_a_wrong_edge(self):
        check = {"observed": True, "expected": False, "source_nodes": 1, "target_nodes": 0}
        result = {"index_trials": [{"abap_missing_files": []}], "edge_checks": {"negative": check}, "queries": []}
        report = {"repos": {"repository": result}}
        baseline = {"known_misses": {"repository": {"target_endpoints": ["negative"]}}}
        self.assertEqual(corpus_benchmark.compare_baseline(report, baseline), [
            "repository/negative: graph edge mismatch",
        ])



class JavaProfileTests(unittest.TestCase):
    JAVA = corpus_benchmark.LANGUAGES["java"]

    def index(self, directory):
        path = Path(directory) / "index.db"
        with closing(sqlite3.connect(path)) as db:
            # Lines are 0-based, as TokenSave stores them; the overloads start
            # at an annotation one line above the declaration.
            db.executescript("""
                CREATE TABLE nodes(id INTEGER, kind TEXT, name TEXT, qualified_name TEXT, file_path TEXT,
                                   start_line INTEGER, end_line INTEGER);
                CREATE TABLE edges(source INTEGER, target INTEGER, kind TEXT);
                INSERT INTO nodes VALUES
                    (1, 'method', 'trim', 'U::trim', 'U.java', 9, 12),
                    (2, 'method', 'hasLength', 'U::hasLength', 'U.java', 19, 22),
                    (3, 'method', 'hasLength', 'U::hasLength', 'U.java', 29, 32);
                INSERT INTO edges VALUES (1, 3, 'calls');
            """)
        return path

    def test_line_pinned_edges_tell_overloads_apart(self):
        with tempfile.TemporaryDirectory() as directory:
            path = self.index(directory)
            cases = [
                {"id": "right", "source": ["U.java", "trim"], "target": ["U.java", "hasLength"],
                 "target_line": 31, "kind": "calls", "expected": True},
                {"id": "wrong", "source": ["U.java", "trim"], "target": ["U.java", "hasLength"],
                 "target_line": 21, "kind": "calls", "expected": False},
                {"id": "case", "source": ["U.java", "TRIM"], "target": ["U.java", "hasLength"],
                 "kind": "calls", "expected": False},
            ]
            checks = corpus_benchmark.verify_edges(path, cases, {"U.java"}, self.JAVA)
        self.assertTrue(checks["right"]["observed"])
        self.assertFalse(checks["wrong"]["observed"])
        self.assertEqual(checks["wrong"]["same_file_target_lines"], [30])
        self.assertEqual(checks["case"]["source_nodes"], 0)

    def test_symbol_checks_report_presence_and_absence(self):
        with tempfile.TemporaryDirectory() as directory:
            path = self.index(directory)
            checks = corpus_benchmark.verify_symbols(path, [
                {"id": "present", "name": "hasLength", "file": "U.java", "line": 21, "expected": True},
                {"id": "generated", "name": "FetchRequestData", "kind": "class", "expected": False},
            ], self.JAVA)
        self.assertEqual(checks["present"]["matches"][0]["line"], 20)
        self.assertFalse(checks["generated"]["observed"])
        report = {"repos": {"r": {"index_trials": [{"java_missing_files": []}], "edge_checks": {},
                                  "symbol_checks": dict(checks, absent={"expected": True, "observed": False}),
                                  "queries": []}}}
        self.assertEqual(corpus_benchmark.compare_baseline(report, {"known_misses": {}}, self.JAVA),
                         ["r/absent: symbol mismatch"])

    def test_baseline_lists_files_left_out_by_configuration(self):
        trial = {"java_missing_files": ["Huge.java", "target/New.java"]}
        report = {"repos": {"r": {"index_trials": [trial], "edge_checks": {}, "queries": []}}}
        baseline = {"known_misses": {"r": {"missing_files": ["Huge.java"]}}}
        self.assertEqual(corpus_benchmark.compare_baseline(report, baseline, self.JAVA),
                         ["r: missing indexed files: target/New.java"])

    def test_forbidden_records_fail_the_evidence_check(self):
        case = {"id": "overload", "tool": "tokensave_callees", "mcp_records": [{"name": "trim", "line": 279}],
                "mcp_forbidden": [{"name": "trim", "line": 255}]}
        payload = {"matches": [{"file": "F.java", "callees": [{"name": "trim", "line": 279}]}]}
        self.assertEqual(corpus_benchmark.mcp_evidence_missing([json.dumps(payload)], case, self.JAVA), [])
        payload["matches"][0]["callees"].append({"name": "trim", "line": 255})
        self.assertEqual(corpus_benchmark.mcp_evidence_missing([json.dumps(payload)], case, self.JAVA),
                         [{"unexpected": {"name": "trim", "line": 255}}])


if __name__ == "__main__":
    unittest.main()
