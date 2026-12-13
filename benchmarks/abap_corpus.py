"""Measure ABAP discovery, graph quality, and stdio retrieval on pinned sources."""

import argparse
import hashlib
import json
import os
import platform
import re
import shutil
import sqlite3
import statistics
import subprocess
import sys
import tempfile
import time
from contextlib import closing
from pathlib import Path

from run_benchmarks import TokensaveMcp, isolated_tokensave_env

CORPUS = Path(__file__).with_name("abap") / "corpus.json"


def command(args, env, cwd=None):
    return subprocess.run(args, cwd=cwd, env=env, capture_output=True, text=True, timeout=600)


def checked(args, env, cwd=None):
    result = command(args, env, cwd)
    if result.returncode:
        raise RuntimeError(f"{args[0]} {args[1]} exited {result.returncode}: {result.stderr.strip()}")
    return result.stdout


def checkout(spec, directory, source, env):
    directory.mkdir()
    checked(["git", "init", "-q"], env, directory)
    checked(["git", "fetch", "-q", "--depth", "1", source, spec["commit"]], env, directory)
    checked(["git", "checkout", "-q", "--detach", "FETCH_HEAD"], env, directory)
    actual = checked(["git", "rev-parse", "HEAD"], env, directory).strip()
    if actual != spec["commit"]:
        raise ValueError(f"Expected {spec['commit']}, checked out {actual}")


def database(project):
    for base in (project / ".tokensave/beta", project / ".tokensave"):
        metadata = base / "branch-meta.json"
        if metadata.is_file():
            data = json.loads(metadata.read_text(encoding="utf-8"))
            default_branch = data["default_branch"]
            return base / data["branches"][default_branch]["db_file"]
        if (base / "tokensave.db").is_file():
            return base / "tokensave.db"
    raise FileNotFoundError(f"No TokenSave index under {project}")


def index_project(binary, project, env, tracked_abap):
    started = time.perf_counter()
    result = command([
        "/usr/bin/time", "-f", "abap_peak_rss_kib=%M", binary, "init", "--no-git-hook",
        "--cpu-usage", "balanced", str(project),
    ], env)
    seconds = time.perf_counter() - started
    if result.returncode:
        raise RuntimeError(f"Indexing failed (exit {result.returncode}): {result.stderr[-2000:]}")
    database_path = database(project)
    peak = re.search(r"abap_peak_rss_kib=(\d+)", result.stderr)
    if peak is None:
        raise RuntimeError("GNU time did not report peak RSS")
    warnings = re.findall(r"(?:warning|error):[^\n]*", result.stderr)
    with closing(sqlite3.connect(database_path.as_uri() + "?mode=ro", uri=True)) as db:
        indexed = dict(db.execute("SELECT path, node_count FROM files WHERE lower(path) LIKE '%.abap'"))
    tracked = set(tracked_abap)
    return database_path, {
        "seconds": seconds,
        "peak_process_rss_kib": int(peak.group(1)),
        "database_bytes": database_path.stat().st_size,
        "abap_tracked_files": len(tracked),
        "abap_indexed_files": len(tracked.intersection(indexed)),
        "abap_missing_files": sorted(tracked.difference(indexed)),
        "abap_files_without_nodes": sorted(path for path, count in indexed.items() if not count),
        "abap_nodes": sum(indexed.values()),
        "reported_warnings_and_errors": warnings,
    }


def verify_edges(db_path, cases, tracked_abap):
    checks = {}
    with closing(sqlite3.connect(db_path.as_uri() + "?mode=ro", uri=True)) as db:
        for case in cases:
            missing = {case["source"][0], case["target"][0]} - tracked_abap
            if missing:
                raise ValueError(f"{case['id']} refers to untracked ABAP files: {sorted(missing)}")
            observed = bool(db.execute("""
                SELECT 1 FROM edges e
                JOIN nodes s ON s.id = e.source
                JOIN nodes t ON t.id = e.target
                WHERE s.file_path = ? AND lower(s.name) = lower(?)
                  AND t.file_path = ? AND lower(t.name) = lower(?) AND e.kind = ?
                LIMIT 1
                """, [*case["source"], *case["target"], case["kind"]]).fetchone())
            endpoint_counts = []
            for path, name in (case["source"], case["target"]):
                endpoint_counts.append(db.execute(
                    "SELECT count(*) FROM nodes WHERE file_path = ? AND lower(name) = lower(?)",
                    (path, name),
                ).fetchone()[0])
            other_targets = [path for (path,) in db.execute("""
                SELECT DISTINCT t.file_path FROM edges e
                JOIN nodes s ON s.id = e.source
                JOIN nodes t ON t.id = e.target
                WHERE s.file_path = ? AND lower(s.name) = lower(?)
                  AND t.file_path != ? AND lower(t.name) = lower(?) AND e.kind = ?
                ORDER BY t.file_path
                """, [*case["source"], *case["target"], case["kind"]])]
            checks[case["id"]] = {
                "expected": case["expected"], "observed": observed,
                "source_nodes": endpoint_counts[0], "target_nodes": endpoint_counts[1],
                "same_name_targets_in_other_files": other_targets,
            }
    return checks


def precision_recall(checks):
    tp = sum(check["expected"] and check["observed"] for check in checks.values())
    fp = sum(not check["expected"] and check["observed"] for check in checks.values())
    fn = sum(check["expected"] and not check["observed"] for check in checks.values())
    return {"tp": tp, "fp": fp, "fn": fn, "precision": tp / (tp + fp) if tp + fp else None,
            "recall": tp / (tp + fn) if tp + fn else None}


def query_result(text, expected):
    return all(re.search(pattern, text, re.IGNORECASE | re.MULTILINE) for pattern in expected)


def mcp_evidence_missing(blocks, case):
    if "mcp_records" not in case:
        lines = [line for block in blocks for line in block.splitlines()]
        return [
            pattern for pattern in case["mcp_expected"]
            if not any(re.search(pattern, line, re.IGNORECASE) for line in lines)
        ]

    field = case["tool"].removeprefix("tokensave_")
    subject = case.get("mcp_subject", {})
    for block in blocks:
        try:
            response = json.loads(block)
        except json.JSONDecodeError:
            continue
        if isinstance(response, dict) and isinstance(response.get("matches"), list):
            records = [
                row for match in response["matches"]
                if all(match.get(key) == value for key, value in subject.items())
                for row in match.get(field, [])
            ]
            return [
                expected for expected in case["mcp_records"]
                if not any(all(row.get(key) == value for key, value in expected.items()) for row in records)
            ]
    raise ValueError(f"{case['id']}: missing structured {field} response")


def retrieval_case(client, project, case, env, warmup, repetitions):
    paths = case.get("grep_paths", ["*.abap"])
    grep = ["git", "grep", "-n", "-i", "-E", "-e", case["grep"], "--", *paths]
    grep_samples = []
    grep_sizes = []
    failures = []
    mcp_sizes = []
    samples = []

    def run_grep(trial):
        started = time.perf_counter()
        evidence = checked(grep, env, project)
        elapsed_ms = (time.perf_counter() - started) * 1000
        if not query_result(evidence, case["grep_expected"]):
            raise ValueError(f"Pinned source no longer verifies the answer for {case['id']}")
        if trial >= 0:
            grep_samples.append(elapsed_ms)
            grep_sizes.append(len(evidence.encode("utf-8")))

    def run_mcp(trial):
        started = time.perf_counter()
        try:
            response = client.call_tool(case["tool"], case["args"])
        except (RuntimeError, TimeoutError, OSError) as exc:
            failures.append({"trial": trial, "kind": "tool_error", "error": str(exc)})
            return
        elapsed_ms = (time.perf_counter() - started) * 1000
        if client.is_error(response):
            failures.append({
                "trial": trial, "kind": "tool_error",
                "error": response.get("error") or response.get("result"),
            })
            return
        blocks = [block["text"] for block in response["result"]["content"] if "text" in block]
        missing = mcp_evidence_missing(blocks, case)
        if missing:
            failures.append({"trial": trial, "kind": "missing_evidence", "missing": missing})
        elif trial >= 0:
            samples.append(elapsed_ms)
            mcp_sizes.append(len("\n".join(blocks).encode("utf-8")))

    for trial in range(-warmup, repetitions):
        first, second = (run_mcp, run_grep) if trial % 2 else (run_grep, run_mcp)
        first(trial)
        second(trial)
    grep_bytes = statistics.median(grep_sizes)
    mcp_bytes = statistics.median(mcp_sizes) if samples else None
    correct = len(samples) == repetitions
    return {
        "id": case["id"], "grep_correct": True, "mcp_correct": correct,
        "grep_samples_ms": grep_samples, "grep_median_ms": statistics.median(grep_samples),
        "mcp_samples_ms": samples, "mcp_median_ms": statistics.median(samples) if samples else None,
        "grep_bytes": grep_bytes, "mcp_bytes": mcp_bytes, "grep_tokens_est": grep_bytes / 4,
        "mcp_tokens_est": mcp_bytes / 4 if correct else None,
        "mcp_vs_grep_savings_pct": (1 - mcp_bytes / grep_bytes) * 100 if correct else None,
        "failures": failures,
    }


def run_repository(binary, spec, scratch, source, warmup, repetitions, index_repetitions):
    env = isolated_tokensave_env(scratch / "home")
    project = scratch / "source"
    checkout(spec, project, source, env)
    tracked = checked(["git", "ls-files", "-z", "--", "*.abap"], env, project)
    abap_files = set(tracked.split("\x00")) - {""}
    repeat_projects = [scratch / f"source-{trial}" for trial in range(1, index_repetitions)]
    for repeat_project in repeat_projects:
        shutil.copytree(project, repeat_project)
    db_path, index = index_project(binary, project, env, abap_files)
    index_trials = [index]
    for repeat_project in repeat_projects:
        _, measurement = index_project(binary, repeat_project, env, abap_files)
        index_trials.append(measurement)
    edge_checks = verify_edges(db_path, spec["edges"], abap_files)
    with TokensaveMcp(project, binary=binary, env=env, initialization_timeout=120) as client:
        queries = [retrieval_case(client, project, case, env, warmup, repetitions) for case in spec["queries"]]
    return {"commit": spec["commit"], "index": index, "index_trials": index_trials, "edge_checks": edge_checks,
            "edge_sample": precision_recall(edge_checks), "queries": queries}


def compare_baseline(report, baseline):
    regressions = []
    for name, result in report["repos"].items():
        if "error" in result:
            regressions.append(f"{name}: repository error: {result['error']}")
            continue
        known = baseline["known_misses"].get(name, {})
        for index in result["index_trials"]:
            if index["abap_missing_files"]:
                regressions.append(f"{name}: missing indexed files: {', '.join(index['abap_missing_files'])}")
        for case, check in result["edge_checks"].items():
            if check["observed"] != check["expected"] and case not in known.get("edges", []):
                regressions.append(f"{name}/{case}: graph edge mismatch")
            for endpoint in ("source", "target"):
                if not check[f"{endpoint}_nodes"] and case not in known.get(f"{endpoint}_endpoints", []):
                    regressions.append(f"{name}/{case}: missing {endpoint} node")
        for query in result["queries"]:
            identifier = f"{name}/{query['id']}"
            if any(failure["kind"] == "tool_error" for failure in query["failures"]):
                regressions.append(f"{identifier}: MCP tool error")
            elif not query["mcp_correct"] and query["id"] not in known.get("queries", []):
                regressions.append(f"{identifier}: missing expected MCP evidence")
    return regressions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--sources", type=Path, help="use local clones named after the corpus keys")
    parser.add_argument("--corpus", type=Path, default=CORPUS)
    parser.add_argument("--only", nargs="+", help="run a subset of the corpus keys")
    parser.add_argument("--warmup", type=int, default=1)
    parser.add_argument("--repetitions", type=int, default=5)
    parser.add_argument("--index-repetitions", type=int, default=1)
    parser.add_argument("--baseline", type=Path, help="fail on correctness regressions from this baseline")
    parser.add_argument("--features", required=True, help="feature tier and language overrides of the binary")
    parser.add_argument("--db-backend", required=True)
    parser.add_argument("--extraction-mode", required=True)
    parser.add_argument("--lockfile", type=Path, required=True)
    parser.add_argument("--rustc-version", required=True, help="compiler version used to build the binary")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.warmup < 0 or args.repetitions < 1 or args.index_repetitions < 1:
        parser.error("--warmup must be nonnegative and repetition counts must be positive")
    corpus_bytes = args.corpus.read_bytes()
    corpus = json.loads(corpus_bytes)
    corpus_digest = hashlib.sha256(corpus_bytes).hexdigest()
    baseline = None
    if args.baseline:
        baseline = json.loads(args.baseline.read_text(encoding="utf-8"))
        if baseline["corpus_sha256"] != corpus_digest:
            parser.error("--baseline was recorded for a different corpus")
    if args.only and set(args.only).difference(corpus):
        parser.error("--only contains an unknown corpus key")
    binary = str(args.binary.resolve(strict=True))
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="tokensave-abap-") as temporary:
        root = Path(temporary)
        env = isolated_tokensave_env(root / "probe")
        with open(binary, "rb") as artifact:
            binary_sha256 = hashlib.file_digest(artifact, "sha256").hexdigest()
        report = {
            "schema": 2,
            "binary": checked([binary, "--version"], env).strip(),
            "binary_sha256": binary_sha256,
            "lock_sha256": hashlib.sha256(args.lockfile.read_bytes()).hexdigest(),
            "build_features": args.features, "db_backend": args.db_backend,
            "extraction_mode": args.extraction_mode, "rustc": args.rustc_version,
            "hardware": {"os": platform.platform(), "cpu": platform.processor(),
                         "logical_cpus": os.cpu_count()},
            "corpus_sha256": corpus_digest,
            "cpu_usage": "balanced", "index_repetitions": args.index_repetitions, "query_warmup": args.warmup,
            "query_repetitions": args.repetitions, "repos": {},
        }
        for name, spec in corpus.items():
            if args.only and name not in args.only:
                continue
            scratch = root / name
            print(f"Benchmarking {name} at {spec['commit']}", flush=True)
            try:
                source = str((args.sources / name).resolve(strict=True)) if args.sources else spec["url"]
                report["repos"][name] = run_repository(
                    binary, spec, scratch, source, args.warmup, args.repetitions, args.index_repetitions,
                )
            except (subprocess.SubprocessError, OSError, RuntimeError, sqlite3.Error, ValueError) as exc:
                report["repos"][name] = {"commit": spec["commit"], "error": str(exc)}
    regressions = compare_baseline(report, baseline) if baseline else []
    if baseline:
        report["regressions"] = regressions
        for regression in regressions:
            print(f"ABAP regression: {regression}", file=sys.stderr)
    args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    return 1 if regressions or any("error" in record for record in report["repos"].values()) else 0


if __name__ == "__main__":
    raise SystemExit(main())
