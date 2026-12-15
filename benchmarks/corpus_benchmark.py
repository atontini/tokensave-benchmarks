"""Measure discovery, graph quality, and stdio retrieval for one language on pinned sources."""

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

ROOT = Path(__file__).parent

# A profile names the corpus, the tracked files that count as coverage, and
# whether identifiers compare case-insensitively. Report keys use the profile
# name as their prefix (`abap_indexed_files`, `java_indexed_files`), so the
# recorded ABAP baseline keeps matching.
LANGUAGES = {
    "abap": {"name": "abap", "corpus": ROOT / "abap" / "corpus.json", "pathspec": ["*.abap"],
             "suffixes": [".abap"], "case_insensitive": True},
    "java": {"name": "java", "corpus": ROOT / "java" / "corpus.json", "pathspec": ["*.java"],
             "suffixes": [".java"], "case_insensitive": False},
}
ABAP = LANGUAGES["abap"]
CORPUS = ABAP["corpus"]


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


def index_project(binary, project, env, tracked_files, profile=ABAP):
    label = profile["name"]
    started = time.perf_counter()
    result = command([
        "/usr/bin/time", "-f", "corpus_peak_rss_kib=%M", binary, "init", "--no-git-hook",
        "--cpu-usage", "balanced", str(project),
    ], env)
    seconds = time.perf_counter() - started
    if result.returncode:
        raise RuntimeError(f"Indexing failed (exit {result.returncode}): {result.stderr[-2000:]}")
    database_path = database(project)
    peak = re.search(r"corpus_peak_rss_kib=(\d+)", result.stderr)
    if peak is None:
        raise RuntimeError("GNU time did not report peak RSS")
    warnings = re.findall(r"(?:warning|error):[^\n]*", result.stderr)
    suffix_filter = " OR ".join("lower(path) LIKE ?" for _ in profile["suffixes"])
    with closing(sqlite3.connect(database_path.as_uri() + "?mode=ro", uri=True)) as db:
        indexed = dict(db.execute(
            f"SELECT path, node_count FROM files WHERE {suffix_filter}",
            [f"%{suffix}" for suffix in profile["suffixes"]],
        ))
    tracked = set(tracked_files)
    return database_path, {
        "seconds": seconds,
        "peak_process_rss_kib": int(peak.group(1)),
        "database_bytes": database_path.stat().st_size,
        f"{label}_tracked_files": len(tracked),
        f"{label}_indexed_files": len(tracked.intersection(indexed)),
        f"{label}_missing_files": sorted(tracked.difference(indexed)),
        f"{label}_files_without_nodes": sorted(path for path, count in indexed.items() if not count),
        f"{label}_nodes": sum(indexed.values()),
        "reported_warnings_and_errors": warnings,
    }


def _name_match(column, case_insensitive):
    return f"lower({column}) = lower(?)" if case_insensitive else f"{column} = ?"


def _endpoint(case, endpoint, alias, case_insensitive):
    """SQL filter and parameters for one edge endpoint, pinned to a line when given."""
    path, name = case[endpoint]
    clause = f"{alias}.file_path = ? AND {_name_match(f'{alias}.name', case_insensitive)}"
    params = [path, name]
    if f"{endpoint}_line" in case:
        # Fixture lines are 1-based source lines of the declaration; the index
        # stores 0-based ranges that start at leading annotations.
        clause += f" AND {alias}.start_line <= ? AND {alias}.end_line >= ?"
        params += [case[f"{endpoint}_line"] - 1] * 2
    return clause, params


def verify_edges(db_path, cases, tracked_files, profile=ABAP):
    insensitive = profile["case_insensitive"]
    checks = {}
    with closing(sqlite3.connect(db_path.as_uri() + "?mode=ro", uri=True)) as db:
        for case in cases:
            missing = {case["source"][0], case["target"][0]} - tracked_files
            if missing:
                raise ValueError(f"{case['id']} refers to untracked files: {sorted(missing)}")
            source, source_params = _endpoint(case, "source", "s", insensitive)
            target, target_params = _endpoint(case, "target", "t", insensitive)
            observed = bool(db.execute(f"""
                SELECT 1 FROM edges e
                JOIN nodes s ON s.id = e.source
                JOIN nodes t ON t.id = e.target
                WHERE {source} AND {target} AND e.kind = ?
                LIMIT 1
                """, [*source_params, *target_params, case["kind"]]).fetchone())
            endpoint_counts = []
            for endpoint, alias in (("source", "n"), ("target", "n")):
                clause, params = _endpoint(case, endpoint, alias, insensitive)
                endpoint_counts.append(db.execute(
                    f"SELECT count(*) FROM nodes n WHERE {clause}", params,
                ).fetchone()[0])
            target_name = _name_match("t.name", insensitive)
            other_targets = [path for (path,) in db.execute(f"""
                SELECT DISTINCT t.file_path FROM edges e
                JOIN nodes s ON s.id = e.source
                JOIN nodes t ON t.id = e.target
                WHERE {source} AND t.file_path != ? AND {target_name} AND e.kind = ?
                ORDER BY t.file_path
                """, [*source_params, *case["target"], case["kind"]])]
            check = {
                "expected": case["expected"], "observed": observed,
                "source_nodes": endpoint_counts[0], "target_nodes": endpoint_counts[1],
                "same_name_targets_in_other_files": other_targets,
            }
            if "target_line" in case:
                # Overload controls: the same-named targets in the same file
                # that the source does reach, by declaration line.
                check["same_file_target_lines"] = [line + 1 for (line,) in db.execute(f"""
                    SELECT DISTINCT t.start_line FROM edges e
                    JOIN nodes s ON s.id = e.source
                    JOIN nodes t ON t.id = e.target
                    WHERE {source} AND t.file_path = ? AND {target_name} AND e.kind = ?
                    ORDER BY t.start_line
                    """, [*source_params, *case["target"], case["kind"]])]
            checks[case["id"]] = check
    return checks


def verify_symbols(db_path, cases, profile=ABAP):
    """Check that declared symbols exist, or that generated ones are absent."""
    insensitive = profile["case_insensitive"]
    checks = {}
    with closing(sqlite3.connect(db_path.as_uri() + "?mode=ro", uri=True)) as db:
        for case in cases:
            clauses, params = [_name_match("name", insensitive)], [case["name"]]
            for key, column in (("file", "file_path"), ("kind", "kind"), ("qualified_name", "qualified_name")):
                if key in case:
                    clauses.append(f"{column} = ?")
                    params.append(case[key])
            if "line" in case:
                clauses.append("start_line <= ? AND end_line >= ?")
                params += [case["line"] - 1] * 2
            rows = db.execute(
                f"SELECT kind, qualified_name, file_path, start_line FROM nodes WHERE {' AND '.join(clauses)} "
                "ORDER BY file_path, start_line LIMIT 20", params,
            ).fetchall()
            checks[case["id"]] = {
                "expected": case["expected"], "observed": bool(rows),
                "matches": [{"kind": kind, "qualified_name": qualified, "file": path, "line": line + 1}
                            for kind, qualified, path, line in rows],
            }
    return checks


def precision_recall(checks):
    tp = sum(check["expected"] and check["observed"] for check in checks.values())
    fp = sum(not check["expected"] and check["observed"] for check in checks.values())
    fn = sum(check["expected"] and not check["observed"] for check in checks.values())
    return {"tp": tp, "fp": fp, "fn": fn, "precision": tp / (tp + fp) if tp + fp else None,
            "recall": tp / (tp + fn) if tp + fn else None}


def _flags(profile):
    return re.IGNORECASE if profile["case_insensitive"] else 0


def query_result(text, expected, profile=ABAP):
    return all(re.search(pattern, text, _flags(profile) | re.MULTILINE) for pattern in expected)


def mcp_evidence_missing(blocks, case, profile=ABAP):
    if "mcp_records" not in case:
        lines = [line for block in blocks for line in block.splitlines()]
        return [
            pattern for pattern in case["mcp_expected"]
            if not any(re.search(pattern, line, _flags(profile)) for line in lines)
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
            missing = [
                expected for expected in case["mcp_records"]
                if not any(all(row.get(key) == value for key, value in expected.items()) for row in records)
            ]
            # Negative controls: records that must not be reported, such as a
            # same-named method in an unrelated class or the wrong overload.
            missing += [
                {"unexpected": forbidden} for forbidden in case.get("mcp_forbidden", [])
                if any(all(row.get(key) == value for key, value in forbidden.items()) for row in records)
            ]
            return missing
    raise ValueError(f"{case['id']}: missing structured {field} response")


def retrieval_case(client, project, case, env, warmup, repetitions, profile=ABAP):
    paths = case.get("grep_paths", profile["pathspec"])
    case_flag = ["-i"] if profile["case_insensitive"] else []
    grep = ["git", "grep", "-n", *case_flag, "-E", "-e", case["grep"], "--", *paths]
    grep_samples = []
    grep_sizes = []
    failures = []
    mcp_sizes = []
    samples = []

    def run_grep(trial):
        started = time.perf_counter()
        evidence = checked(grep, env, project)
        elapsed_ms = (time.perf_counter() - started) * 1000
        if not query_result(evidence, case["grep_expected"], profile):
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
        missing = mcp_evidence_missing(blocks, case, profile)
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


def run_repository(binary, spec, scratch, source, warmup, repetitions, index_repetitions, profile=ABAP):
    env = isolated_tokensave_env(scratch / "home")
    project = scratch / "source"
    checkout(spec, project, source, env)
    tracked = checked(["git", "ls-files", "-z", "--", *profile["pathspec"]], env, project)
    tracked_files = set(tracked.split("\x00")) - {""}
    repeat_projects = [scratch / f"source-{trial}" for trial in range(1, index_repetitions)]
    for repeat_project in repeat_projects:
        shutil.copytree(project, repeat_project)
    db_path, index = index_project(binary, project, env, tracked_files, profile)
    index_trials = [index]
    for repeat_project in repeat_projects:
        _, measurement = index_project(binary, repeat_project, env, tracked_files, profile)
        index_trials.append(measurement)
        shutil.rmtree(repeat_project)
    edge_checks = verify_edges(db_path, spec["edges"], tracked_files, profile)
    result = {"commit": spec["commit"], "index": index, "index_trials": index_trials, "edge_checks": edge_checks,
              "edge_sample": precision_recall(edge_checks)}
    if spec.get("symbols"):
        result["symbol_checks"] = verify_symbols(db_path, spec["symbols"], profile)
    with TokensaveMcp(project, binary=binary, env=env, initialization_timeout=600) as client:
        result["queries"] = [
            retrieval_case(client, project, case, env, warmup, repetitions, profile) for case in spec["queries"]
        ]
    return result


def compare_baseline(report, baseline, profile=ABAP):
    label = profile["name"]
    regressions = []
    for name, result in report["repos"].items():
        if "error" in result:
            regressions.append(f"{name}: repository error: {result['error']}")
            continue
        known = baseline["known_misses"].get(name, {})
        for index in result["index_trials"]:
            # A baseline can list files the build leaves out by configuration,
            # such as the size limit or a default exclude.
            missing = sorted(set(index[f"{label}_missing_files"]).difference(known.get("missing_files", [])))
            if missing:
                regressions.append(f"{name}: missing indexed files: {', '.join(missing)}")
        for case, check in result["edge_checks"].items():
            if check["observed"] != check["expected"] and case not in known.get("edges", []):
                regressions.append(f"{name}/{case}: graph edge mismatch")
            for endpoint in ("source", "target"):
                if not check[f"{endpoint}_nodes"] and case not in known.get(f"{endpoint}_endpoints", []):
                    regressions.append(f"{name}/{case}: missing {endpoint} node")
        for case, check in result.get("symbol_checks", {}).items():
            if check["observed"] != check["expected"] and case not in known.get("symbols", []):
                regressions.append(f"{name}/{case}: symbol mismatch")
        for query in result["queries"]:
            identifier = f"{name}/{query['id']}"
            if any(failure["kind"] == "tool_error" for failure in query["failures"]):
                regressions.append(f"{identifier}: MCP tool error")
            elif not query["mcp_correct"] and query["id"] not in known.get("queries", []):
                regressions.append(f"{identifier}: missing expected MCP evidence")
    return regressions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--language", choices=sorted(LANGUAGES), default="abap")
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--sources", type=Path, help="use local clones named after the corpus keys")
    parser.add_argument("--corpus", type=Path, help="defaults to the language's corpus.json")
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
    profile = LANGUAGES[args.language]
    corpus_bytes = (args.corpus or profile["corpus"]).read_bytes()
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
    with tempfile.TemporaryDirectory(prefix=f"tokensave-{profile['name']}-") as temporary:
        root = Path(temporary)
        env = isolated_tokensave_env(root / "probe")
        with open(binary, "rb") as artifact:
            binary_sha256 = hashlib.file_digest(artifact, "sha256").hexdigest()
        report = {
            "schema": 3,
            "language": profile["name"],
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
                    binary, spec, scratch, source, args.warmup, args.repetitions, args.index_repetitions, profile,
                )
            except (subprocess.SubprocessError, OSError, RuntimeError, sqlite3.Error, ValueError) as exc:
                report["repos"][name] = {"commit": spec["commit"], "error": str(exc)}
            shutil.rmtree(scratch, ignore_errors=True)
    regressions = compare_baseline(report, baseline, profile) if baseline else []
    if baseline:
        report["regressions"] = regressions
        for regression in regressions:
            print(f"{profile['name'].upper()} regression: {regression}", file=sys.stderr)
    args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    return 1 if regressions or any("error" in record for record in report["repos"].values()) else 0


if __name__ == "__main__":
    raise SystemExit(main())
