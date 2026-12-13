"""Regression tests for the pinned ABAP benchmark."""

import json
import sqlite3
import sys
import tempfile
import unittest
from contextlib import closing
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import abap_corpus


class AbapCorpusTests(unittest.TestCase):
    def test_pins_are_exact_commits_and_cases_are_unique(self):
        corpus = json.loads(abap_corpus.CORPUS.read_text(encoding="utf-8"))
        for repository in corpus.values():
            self.assertRegex(repository["commit"], r"^[0-9a-f]{40}$")
            for case_type in ("queries", "edges"):
                identifiers = [case["id"] for case in repository[case_type]]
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
        client.is_error = abap_corpus.TokensaveMcp.is_error
        evidence = {"result": {"content": [{"text": "src/work.abap:3:"}]}}
        client.call_tool.side_effect = [
            evidence,  # warmup
            {"result": {"isError": True}},
            {"result": {"content": [{"text": "wrong evidence"}]}},
            evidence,
        ]
        with mock.patch.object(abap_corpus, "checked", return_value="src/work.abap:3: PERFORM routine") as grep:
            result = abap_corpus.retrieval_case(client, Path("unused"), case, {}, 1, 3)
        self.assertEqual(grep.call_args.args[0][-2:], ["--", "src/*.abap"])
        self.assertEqual(len(result["grep_samples_ms"]), 3)
        self.assertEqual(len(result["mcp_samples_ms"]), 1)
        self.assertFalse(result["mcp_correct"])
        self.assertIsNone(result["mcp_vs_grep_savings_pct"])
        self.assertEqual([failure["trial"] for failure in result["failures"]], [0, 1])

    def test_file_line_and_symbol_must_come_from_the_same_text_row(self):
        case = {"mcp_expected": [r"^src/work\.abap:3(?:-\d+)?: routine \(function\)"]}
        split = ["src/work.abap:3-8: wrong (function)\nsrc/other.abap:3-8: routine (function)"]
        self.assertEqual(abap_corpus.mcp_evidence_missing(split, case), case["mcp_expected"])
        self.assertEqual(
            abap_corpus.mcp_evidence_missing(["src/work.abap:3-8: ROUTINE (function)"], case), [],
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
        self.assertEqual(abap_corpus.mcp_evidence_missing([json.dumps(payload)], case), [expected])
        payload["matches"][0]["callers"].append(expected)
        self.assertEqual(abap_corpus.mcp_evidence_missing([json.dumps(payload)], case), [])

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
            result = abap_corpus.verify_edges(path, [case], {"source.abap", "expected.abap"})["call"]
        self.assertFalse(result["observed"])
        self.assertEqual((result["source_nodes"], result["target_nodes"]), (1, 0))
        self.assertEqual(result["same_name_targets_in_other_files"], ["other.abap"])

    def test_baseline_allows_known_semantic_misses_and_flags_new_failures(self):
        known = {"id": "old", "mcp_correct": False, "failures": [{"kind": "missing_evidence"}]}
        result = {"index_trials": [{"abap_missing_files": []}], "edge_checks": {}, "queries": [known]}
        report = {"repos": {"repository": result}}
        baseline = {"known_misses": {"repository": {"queries": ["old"]}}}
        self.assertEqual(abap_corpus.compare_baseline(report, baseline), [])
        result["queries"].append(dict(known, id="new"))
        known["failures"] = [{"kind": "tool_error"}]
        self.assertEqual(abap_corpus.compare_baseline(report, baseline), [
            "repository/old: MCP tool error", "repository/new: missing expected MCP evidence",
        ])

    def test_known_missing_endpoint_does_not_allow_a_wrong_edge(self):
        check = {"observed": True, "expected": False, "source_nodes": 1, "target_nodes": 0}
        result = {"index_trials": [{"abap_missing_files": []}], "edge_checks": {"negative": check}, "queries": []}
        report = {"repos": {"repository": result}}
        baseline = {"known_misses": {"repository": {"target_endpoints": ["negative"]}}}
        self.assertEqual(abap_corpus.compare_baseline(report, baseline), [
            "repository/negative: graph edge mismatch",
        ])


if __name__ == "__main__":
    unittest.main()
