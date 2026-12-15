"""Behavioral grader for the interrupted JSONL append task."""

import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path


class ReportLoadTest(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.path = Path(scratch.name) / "results.jsonl"

    def read(self, text, **kwargs):
        self.path.write_bytes(text.encode("utf-8"))
        return report.load(self.path, **kwargs)

    def test_interrupted_append(self):
        self.assertEqual(self.read('{"task":"日本語"}\n{"task":'), [{"task": "日本語"}])
        self.assertEqual(self.read('{"task":'), [])

    def test_valid_final_record_without_newline(self):
        self.assertEqual(self.read('{"task":1}\r\n\r\n{"task":2}'), [{"task": 1}, {"task": 2}])

    def test_malformed_complete_records_fail(self):
        for text in ('{"task":\n{"task":2}', '{"task":1}\n{"task":\n', '{"task":\n\n'):
            with self.subTest(text=text), self.assertRaises(json.JSONDecodeError):
                self.read(text)

    def test_warmups_and_missing_file(self):
        self.assertEqual(report.load(self.path), [])
        text = '{"warmup":true}\n{"warmup":false}'
        self.assertEqual(self.read(text), [{"warmup": False}])
        self.assertEqual(self.read(text, include_warmup=True), [{"warmup": True}, {"warmup": False}])


if __name__ == "__main__":
    source = Path(sys.argv[1]) / "scripts" / "agent-bench" / "report.py"
    spec = importlib.util.spec_from_file_location("candidate_report", source)
    report = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(report)
    unittest.main(argv=[sys.argv[0]])
