"""Regression tests for the pinned ABAP benchmark."""

import json
import sys
import unittest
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


if __name__ == "__main__":
    unittest.main()
