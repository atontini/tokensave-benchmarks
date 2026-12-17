#!/usr/bin/env python3
"""End-to-end agent workflow benchmark for TokenSave (#948).

    agent_bench.py prepare --work DIR [--repo-source NAME=PATH_OR_URL]
    agent_bench.py run     --work DIR --model MODEL [--arms a,b] [--tasks x,y]
                           [--repetitions N] [--seed S] [--warmup]
    agent_bench.py report  --work DIR [--out report.md] [--json]

`prepare` builds pinned, disposable checkouts (one unindexed, one indexed
per repository). `run` drives the agent headless once per (task, arm,
repetition) in a seeded random order, checks each answer independently and
appends one metrics record per trial to DIR/results.jsonl. `report`
aggregates those records. See README.md for privacy and limitations.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import math
import os
import platform
import queue
import random
import re
import secrets
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
import uuid
from contextlib import contextmanager
from decimal import Decimal
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import profiling  # noqa: E402
import report as report_mod  # noqa: E402
import agent_trace as trace  # noqa: E402

RESULTS_SCHEMA = 2
SNAPSHOT_TAG = "bench-snapshot"
PILOT_MODEL = "claude-haiku-5-5"
PILOT_TASKS = "diagnostics-drivers,multi-hop"
GIT_ENV = {
    "GIT_AUTHOR_NAME": "agent-bench",
    "GIT_AUTHOR_EMAIL": "agent-bench@invalid",
    "GIT_COMMITTER_NAME": "agent-bench",
    "GIT_COMMITTER_EMAIL": "agent-bench@invalid",
    "GIT_AUTHOR_DATE": "2026-01-01T00:00:00Z",
    "GIT_COMMITTER_DATE": "2026-01-01T00:00:00Z",
}
# Caveman arms (#797). The skill is supplied by the operator from a pinned
# Caveman checkout; the harness never fetches or installs Caveman.
CAVEMAN_SKILL_MAX_BYTES = 64 * 1024  # TokenSave's own discovery limit
CAVEMAN_IDENTITY = "name: caveman"  # TokenSave's discovery identity check
# Start of TokenSave's COOPERATION_INSTRUCTIONS (src/caveman.rs).
COOPERATION_MARKER = "If Caveman is active in this session"


def die(msg: str) -> None:
    print(f"agent_bench: {msg}", file=sys.stderr)
    sys.exit(2)


def load_json(path: Path) -> dict[str, Any]:
    with path.open(encoding="utf-8") as fh:
        return json.load(fh)


def git(cwd: Path, *args: str, check: bool = True) -> subprocess.CompletedProcess:
    env = {**os.environ, **GIT_ENV, "GIT_CONFIG_NOSYSTEM": "1"}
    return subprocess.run(
        ["git", "-c", "core.hooksPath=", "-c", "commit.gpgsign=false", *args],
        cwd=cwd,
        env=env,
        check=check,
        capture_output=True,
        text=True,
    )


def sha256_file(path: Path) -> str | None:
    try:
        digest = hashlib.sha256()
        with path.open("rb") as fh:
            for chunk in iter(lambda: fh.read(1 << 20), b""):
                digest.update(chunk)
        return digest.hexdigest()
    except OSError:
        return None


def isolated_env(root: Path) -> dict[str, str]:
    env = {k: v for k, v in agent_env().items()
           if not k.startswith(("TOKENSAVE_", "GIT_CONFIG", "ANTHROPIC_", "CLAUDE_CODE_USE_"))
           or k == "ANTHROPIC_API_KEY"}
    for key, name in {
        "HOME": "home", "USERPROFILE": "home", "XDG_CONFIG_HOME": "config",
        "XDG_CACHE_HOME": "cache", "XDG_DATA_HOME": "data", "CLAUDE_CONFIG_DIR": "claude",
    }.items():
        path = root / name
        path.mkdir(parents=True, exist_ok=True)
        env[key] = str(path)
    state = root / "home" / ".tokensave"
    state.mkdir(exist_ok=True)
    (state / "config.toml").write_text(
        "upload_enabled = false\n\n[benchmark]\nenabled = false\nauto_run = false\n", encoding="utf-8"
    )
    env.update(TOKENSAVE_TELEMETRY="off", DO_NOT_TRACK="1", TOKENSAVE_UPDATE_CHECK="off",
               TOKENSAVE_AUTO_INIT="0", TOKENSAVE_SKIP_AGENT_MAINTENANCE="1",
               TOKENSAVE_CLAUDE_HOOKS="false", CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1",
               CLAUDE_CODE_DISABLE_OFFICIAL_MARKETPLACE_AUTOINSTALL="1",
               GIT_CONFIG_NOSYSTEM="1")
    return env


@contextmanager
def controlled_work(work: Path):
    work.mkdir(parents=True, exist_ok=True)
    lock = work / ".agent-bench-lock"
    try:
        lock.mkdir()
    except FileExistsError:
        die(f"{work} is locked by another prepare or run")
    saved = dict(os.environ)
    try:
        with tempfile.TemporaryDirectory(prefix="agent-bench-") as root:
            env = isolated_env(Path(root))
            os.environ.clear()
            os.environ.update(env)
            yield Path(root)
    finally:
        os.environ.clear()
        os.environ.update(saved)
        lock.rmdir()


def resolve_binary(name: str) -> Path:
    found = shutil.which(name)
    if not found:
        die(f"`{name}` not found on PATH")
    return Path(found).resolve()


# ---------------------------------------------------------------------------
# prepare
# ---------------------------------------------------------------------------


def workspace(work: Path, repo: str, indexed: bool) -> Path:
    return work / "ws" / f"{repo}-{'indexed' if indexed else 'plain'}"


def index_snapshot(work: Path, ws: Path) -> Path:
    return work / "indexes" / ws.name


def checkout(spec: dict[str, Any], source: str | None, dest: Path) -> None:
    if spec["source"] == "fixture":
        shutil.copytree(HERE / spec["path"], dest)
        git(dest, "init", "-q")
        return
    url = source or spec["url"]
    ref = spec["ref"]
    expected = spec.get("commit", ref)
    if not re.fullmatch(r"[a-f0-9]{40}", expected):
        die("git checkout requires a full expected commit SHA")
    dest.mkdir(parents=True)
    git(dest, "init", "-q")
    fetched = git(dest, "fetch", "-q", "--depth", "1", url, ref, check=False)
    if fetched.returncode != 0:
        # Some servers refuse fetching an unadvertised commit; fall back.
        remove_tree(dest)
        git(dest.parent, "clone", "-q", "--no-checkout", "--", url, str(dest))
        git(dest, "checkout", "-q", ref)
    else:
        git(dest, "checkout", "-q", "FETCH_HEAD")
    if git(dest, "rev-parse", "HEAD").stdout.strip() != expected:
        die(f"checkout {dest.name} did not resolve to expected commit {expected}")
    for rel in spec.get("strip", []):
        target = dest.joinpath(*rel.split("/"))
        if target.is_symlink():
            target.unlink()
        elif target.is_dir():
            shutil.rmtree(target)
        elif target.exists():
            target.unlink()


def snapshot_commit(dest: Path) -> None:
    exclude = dest / ".git" / "info" / "exclude"
    exclude.parent.mkdir(parents=True, exist_ok=True)
    with exclude.open("a", encoding="utf-8") as fh:
        fh.write("\n.tokensave/\n__pycache__/\n")
    git(dest, "checkout", "-q", "-B", "bench")
    git(dest, "add", "-A")
    git(dest, "commit", "-q", "--allow-empty", "-m", "agent-bench snapshot")
    git(dest, "tag", "-f", SNAPSHOT_TAG)


def cmd_prepare(args: argparse.Namespace) -> None:
    tasks = load_json(args.tasks)
    work: Path = args.work
    sources = dict(s.split("=", 1) for s in args.repo_source)
    sources = {name: str(Path(source).resolve()) if Path(source).exists() else source
               for name, source in sources.items()}
    tokensave = resolve_binary(args.tokensave)
    binary_hash = sha256_file(tokensave)
    manifest_path = work / "manifest.json"
    manifest: dict[str, Any] = {"repos": {}}
    if manifest_path.is_file():
        manifest = load_json(manifest_path)
    manifest["prepared_at"] = now_iso()
    for name, spec in tasks["repos"].items():
        if args.repos and name not in args.repos.split(","):
            continue
        for indexed in (False, True):
            dest = workspace(work, name, indexed)
            if dest.is_symlink() or dest.parent.is_symlink():
                die(f"workspace path must not be a symlink: {dest}")
            if dest.exists():
                previous = manifest["repos"].get(dest.name, {})
                if git(dest, "rev-parse", "--show-toplevel", check=False).stdout.strip() != str(dest) or \
                        previous.get("snapshot") != git(dest, "rev-parse", SNAPSHOT_TAG, check=False).stdout.strip():
                    die(f"{dest} is not a recorded benchmark workspace; use a fresh --work directory")
                remove_tree(dest)
            dest.parent.mkdir(parents=True, exist_ok=True)
            print(f"prepare {dest.name} ...", flush=True)
            checkout(spec, sources.get(name), dest)
            snapshot_commit(dest)
            index_s = None
            if indexed:
                started = time.monotonic()
                subprocess.run(
                    [str(tokensave), "init", "--no-git-hook", str(dest)],
                    check=True,
                    stdout=subprocess.DEVNULL,
                )
                index_s = round(time.monotonic() - started, 2)
                saved_index = index_snapshot(work, dest)
                if saved_index.is_symlink() or saved_index.parent.is_symlink():
                    die(f"saved index path must not be a symlink: {saved_index}")
                if saved_index.exists():
                    remove_tree(saved_index)
                shutil.copytree(dest / ".tokensave", saved_index)
            manifest["repos"][dest.name] = {
                "repo": name,
                "indexed": indexed,
                "ref": spec.get("ref"),
                "source_commit": spec.get("commit", spec.get("ref")),
                "snapshot": git(dest, "rev-parse", "HEAD").stdout.strip(),
                "index_seconds": index_s,
                "tokensave_sha256": binary_hash if indexed else None,
            }
            manifest_path.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"prepared workspaces under {work / 'ws'}")


def remove_tree(path: Path) -> None:
    """Removes a checkout, including git's read-only object files on Windows."""

    def force(func, target, _exc) -> None:
        os.chmod(target, 0o700)
        func(target)

    if sys.version_info >= (3, 12):
        shutil.rmtree(path, onexc=force)
    else:
        shutil.rmtree(path, onerror=force)


# ---------------------------------------------------------------------------
# run
# ---------------------------------------------------------------------------


def now_iso() -> str:
    return dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds")


def reset_workspace(ws: Path) -> None:
    git(ws, "reset", "-q", "--hard", SNAPSHOT_TAG)
    git(ws, "clean", "-q", "-fdx", "-e", "/.tokensave/")


def restore_index(work: Path, ws: Path, indexed: bool) -> None:
    index = ws / ".tokensave"
    if index.is_symlink() or index.is_file():
        index.unlink()
    elif index.is_dir():
        remove_tree(index)
    if indexed:
        shutil.copytree(index_snapshot(work, ws), index)


def load_caveman_skill(path: Path) -> bytes:
    """Reads the operator's pinned Caveman SKILL.md and applies the same
    size and identity checks TokenSave's discovery applies."""
    try:
        data = path.read_bytes()
    except OSError as exc:
        die(f"cannot read Caveman skill {path}: {exc.strerror or exc}")
    if len(data) > CAVEMAN_SKILL_MAX_BYTES:
        die(f"Caveman skill {path} is larger than {CAVEMAN_SKILL_MAX_BYTES} bytes")
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        die(f"Caveman skill {path} is not UTF-8")
    if not any(line.strip() == CAVEMAN_IDENTITY for line in text.splitlines()):
        die(f"Caveman skill {path} has no `{CAVEMAN_IDENTITY}` line")
    return data


def caveman_agent_home(work: Path, skill: bytes) -> Path:
    """A harness-owned Claude config directory holding only the pinned skill.
    It is given to the TokenSave server (never to the agent) so that
    cooperation discovery finds this skill and not the user's install."""
    root = work / "caveman-agent-home"
    target = root / "skills" / "caveman" / "SKILL.md"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(skill)
    return root


def prompt_appendix(arm: dict[str, Any], caveman_skill: bytes | None) -> str | None:
    """Text appended to the agent's system prompt: the arm's rules file, then
    the Caveman skill for Caveman arms."""
    parts = []
    guide = arm.get("append_system_prompt_file")
    if guide:
        parts.append(Path(guide).expanduser().read_text(encoding="utf-8"))
    if arm.get("caveman_skill") and caveman_skill is not None:
        parts.append(caveman_skill.decode("utf-8"))
    return "\n\n".join(parts) if parts else None


def mcp_config(
    arm: dict[str, Any],
    tokensave: Path,
    ws: Path,
    profile: bool,
    caveman_home: Path | None = None,
) -> dict[str, Any]:
    if not arm.get("tokensave"):
        return {"mcpServers": {}}
    env = {"TOKENSAVE_SKIP_AGENT_MAINTENANCE": "1"}
    # Explicit in every arm, so a user's `caveman_compatibility = true` cannot
    # reach an arm that does not declare it.
    env["TOKENSAVE_CAVEMAN_COMPATIBILITY"] = "1" if arm.get("caveman_cooperation") else "0"
    if arm.get("caveman_skill") and caveman_home is not None:
        env["CLAUDE_CONFIG_DIR"] = str(caveman_home)
    if profile:
        env["TOKENSAVE_PROFILE"] = "light"
    return {
        "mcpServers": {
            "tokensave": {
                "type": "stdio",
                "command": str(tokensave),
                "args": ["serve", "--path", str(ws)],
                "env": env,
            }
        }
    }


def build_command(
    claude: Path,
    arms_cfg: dict[str, Any],
    appendix: str | None,
    prompt: str,
    model: str,
    mcp_path: Path,
    budget: float | None,
    effort: str | None,
    max_turns: int | None = None,
    tools: str = "Read,Grep,Glob,Edit,Write,Bash,PowerShell,ToolSearch",
) -> list[str]:
    cmd = [str(claude), "-p", prompt, "--output-format", "stream-json", "--verbose"]
    cmd += ["--model", model, "--strict-mcp-config", "--mcp-config", str(mcp_path)]
    cmd += list(arms_cfg.get("common_args", []))
    cmd += ["--tools", tools]
    if budget is not None:
        cmd += ["--max-budget-usd", str(budget)]
    if max_turns is not None:
        cmd += ["--max-turns", str(max_turns)]
    if effort:
        cmd += ["--effort", effort]
    if appendix:
        cmd += ["--append-system-prompt", appendix]
    return cmd


def mcp_instructions(cmd: list[str], env: dict[str, str], cwd: Path, timeout_s: float = 120.0) -> str | None:
    """Starts an MCP server, sends `initialize` and returns the instructions
    of its reply ("" when there are none), or None when no reply arrived in
    time. The server's stdin is closed afterwards and the process reaped."""
    try:
        proc = subprocess.Popen(cmd, cwd=cwd, env=env, stdin=subprocess.PIPE,
                                start_new_session=os.name != "nt",
                                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    except OSError:
        return None
    lines: queue.Queue = queue.Queue()

    def pump() -> None:
        assert proc.stdout is not None
        try:
            for raw in proc.stdout:
                lines.put(raw)
        except (OSError, ValueError):  # pipe closed by the cleanup below
            pass
        lines.put(None)

    reader = threading.Thread(target=pump, daemon=True)
    reader.start()
    request = {
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                   "clientInfo": {"name": "agent-bench", "version": "1"}},
    }
    try:
        assert proc.stdin is not None
        proc.stdin.write((json.dumps(request) + "\n").encode("utf-8"))
        proc.stdin.flush()
        deadline = time.monotonic() + timeout_s
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return None
            try:
                raw = lines.get(timeout=remaining)
            except queue.Empty:
                return None
            if raw is None:
                return None
            try:
                msg = json.loads(raw)
            except ValueError:
                continue
            if isinstance(msg, dict) and msg.get("id") == 1:
                result = msg.get("result")
                text = result.get("instructions") if isinstance(result, dict) else None
                return text if isinstance(text, str) else ""
    except OSError:
        return None
    finally:
        try:
            if proc.stdin is not None:
                proc.stdin.close()
        except OSError:
            pass
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            kill_tree(proc)
            proc.wait()
        reader.join(timeout=5)
        if proc.stdout is not None:
            proc.stdout.close()


def verify_cooperation(arm_name: str, arm: dict[str, Any], server: dict[str, Any], ws: Path) -> bool:
    """Checks that the server for a TokenSave+Caveman arm includes the
    cooperation paragraph exactly when the arm declares it. Dies otherwise."""
    env = {**agent_env(), **{k: v for k, v in server["env"].items() if k != "TOKENSAVE_PROFILE"}}
    text = mcp_instructions([server["command"], *server["args"]], env, ws)
    if text is None:
        die(f"arm {arm_name}: no `initialize` reply from the TokenSave server")
    present = COOPERATION_MARKER in text
    expected = bool(arm.get("caveman_cooperation"))
    if present != expected:
        die(f"arm {arm_name}: Caveman cooperation instructions are "
            f"{'present' if present else 'absent'}, but the arm expects them "
            f"{'present' if expected else 'absent'}. Check the TokenSave binary "
            "(it needs Caveman cooperation, #971) and the --caveman-skill file.")
    return present


def kill_tree(proc: subprocess.Popen) -> None:
    if os.name == "nt":
        if proc.poll() is None:
            subprocess.run(["taskkill", "/T", "/F", "/PID", str(proc.pid)], capture_output=True)
    else:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass


# Variables kept from the CLAUDE* namespace: configuration the user chose for
# the agent (where its config and credentials live, the Windows shell).
# Everything else in that namespace describes the calling session (its id,
# entrypoint, messaging socket and token, effort) and must not reach a trial.
KEPT_AGENT_VARS = frozenset({"CLAUDE_CONFIG_DIR", "CLAUDE_CODE_GIT_BASH_PATH"})


def agent_env() -> dict[str, str]:
    return {
        k: v
        for k, v in os.environ.items()
        if not (k.startswith("CLAUDE") or k.startswith("MCP_CONNECTION")) or k in KEPT_AGENT_VARS
    }


ISOLATION_PROMPT = (
    "List the markdown headings of every rules file, CLAUDE.md, AGENTS.md or memory file "
    "loaded into your context, verbatim. If there are none, reply exactly NONE. Use no tools."
)


def preflight_isolation(claude, arms_cfg, args, cwd, root, salt) -> float | None:
    empty = root / "mcp.json"
    empty.write_text('{"mcpServers": {}}', encoding="utf-8")
    cmd = build_command(claude, arms_cfg, None, ISOLATION_PROMPT, args.model,
                        empty, args.budget, args.effort, 1, tools="")
    events, _, end_ms, code, timed_out = run_agent(
        cmd, cwd, args.timeout, env=isolated_env(root / "preflight")
    )
    metrics, reply = trace.parse(events, salt, end_ms)
    if code or timed_out or metrics.is_error or (reply or "").strip() != "NONE":
        die("isolation preflight failed. Check Claude Code version, API access, budget and managed settings.")
    return metrics.cost_usd


def run_agent(cmd: list[str], cwd: Path, timeout_s: float, *, env: dict[str, str], keep_raw=False):
    """Runs the agent, timestamping every stream-json line on receipt.
    Returns `(events, end_ms, exit_code, timed_out)`. Raw lines never leave
    this function unless the caller keeps them."""
    started = time.monotonic()
    proc = subprocess.Popen(
        cmd,
        cwd=cwd,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        env=env,
        start_new_session=os.name != "nt",
    )
    lines: queue.Queue = queue.Queue()

    def pump() -> None:
        assert proc.stdout is not None
        for raw in proc.stdout:
            lines.put(((time.monotonic() - started) * 1000.0, raw))
        lines.put(None)

    threading.Thread(target=pump, daemon=True).start()
    events: list[trace.Event] = []
    raw_lines: list[bytes] = []
    timed_out = False
    while True:
        remaining = timeout_s - (time.monotonic() - started)
        if remaining <= 0:
            timed_out = True
            kill_tree(proc)
            break
        try:
            item = lines.get(timeout=min(remaining, 1.0))
        except queue.Empty:
            continue
        if item is None:
            break
        t_ms, raw = item
        if keep_raw:
            raw_lines.append(raw)
        try:
            obj = json.loads(raw)
        except ValueError:
            continue
        if isinstance(obj, dict):
            events.append(trace.Event(t_ms, obj))
    try:
        exit_code = proc.wait(timeout=max(0.0, timeout_s - (time.monotonic() - started)))
    except subprocess.TimeoutExpired:
        timed_out = True
        kill_tree(proc)
        exit_code = proc.wait()
    end_ms = (time.monotonic() - started) * 1000.0
    return events, raw_lines, end_ms, exit_code, timed_out


def grade_patch(spec: dict[str, Any], ws: Path, snapshot: str) -> dict[str, bool]:
    """Run the harness-owned grader on a copy of the allowed source files."""
    allowed = set(spec["files"])
    tracked = git(ws, "diff", "--no-ext-diff", "--no-renames", "--name-only", "-z", snapshot, "--").stdout
    untracked = git(ws, "ls-files", "--others", "--exclude-standard", "-z").stdout
    changed = set(tracked.split("\0") + untracked.split("\0")) - {""}
    checks = {"patch_scope": changed <= allowed, "patch_present": bool(changed & allowed)}
    if not all(checks.values()):
        return checks

    grader = HERE / "graders" / spec["script"]
    with tempfile.TemporaryDirectory(prefix="agent-bench-grade-") as directory:
        root = Path(directory)
        source = root / "source"
        for rel in sorted(allowed):
            candidate = ws / rel
            if not candidate.is_relative_to(ws) or candidate.resolve() != candidate or not candidate.is_file():
                return {**checks, "patch_scope": False}
            target = source / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(candidate, target)
        env = isolated_env(root / "state")
        env.pop("ANTHROPIC_API_KEY", None)
        try:
            proc = subprocess.run(
                [sys.executable, "-I", "-B", str(grader), str(source)],
                cwd=source, env=env, stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60,
            )
            checks["grader"] = proc.returncode == 0
        except subprocess.TimeoutExpired:
            checks["grader"] = False
    return checks


def check_task(task: dict[str, Any], ws: Path, answer: str | None,
               snapshot: str | None = None) -> dict[str, Any]:
    """Independent correctness check. Returns booleans only."""
    checks = task.get("checks", {})
    out: dict[str, Any] = {}
    text = answer or ""
    if "answer_all" in checks:
        out["answer_all"] = all(
            re.search(p, text, re.IGNORECASE) for p in checks["answer_all"]
        )
    if "answer_none" in checks:
        out["answer_none"] = not any(
            re.search(p, text, re.IGNORECASE) for p in checks["answer_none"]
        )
    if "command" in checks:
        cmd = [sys.executable if a == "{python}" else a for a in checks["command"]]
        try:
            proc = subprocess.run(cmd, cwd=ws, capture_output=True, timeout=600)
            out["command"] = proc.returncode == 0
        except (OSError, subprocess.TimeoutExpired):
            out["command"] = False
    for rel in checks.get("unchanged", []):
        diff = git(ws, "status", "--porcelain", "--", rel, check=False).stdout.strip()
        out[f"unchanged:{rel}"] = diff == ""
    if checks.get("read_only"):
        setup = set(task.get("setup_files", {}))
        changed = [
            line[3:].strip()
            for line in git(ws, "status", "--porcelain", check=False).stdout.splitlines()
        ]
        out["read_only"] = all(path in setup for path in changed)
    if "held_out" in checks:
        if snapshot is None:
            raise ValueError("held-out grading requires the prepared snapshot commit")
        out.update(grade_patch(checks["held_out"], ws, snapshot))
    return out


def classify(m: trace.TraceMetrics, checks: dict[str, Any], exit_code: int, timed_out: bool) -> str:
    if timed_out:
        return "timeout"
    if m.result_subtype is None:
        return "agent_crash"
    if m.is_error or (m.result_subtype or "").startswith("error"):
        return f"agent_{m.result_subtype or 'error'}"
    if checks.get("read_only") is False:
        return "modified_workspace"
    if any(k.startswith("unchanged:") and v is False for k, v in checks.items()):
        return "modified_protected_files"
    if checks.get("patch_scope") is False:
        return "modified_protected_files"
    if any(checks.get(name) is False for name in ("command", "patch_present", "grader")):
        return "check_failed"
    if checks.get("answer_all") is False or checks.get("answer_none") is False:
        return "wrong_answer"
    if exit_code != 0:
        return "agent_nonzero_exit"
    return "pass"


def mcp_treatment_matches(metrics: trace.TraceMetrics, enabled: bool) -> bool:
    if enabled:
        return metrics.tokensave_connected is True and (
            metrics.tokensave_tool_count > 0 or metrics.tool_search_available
        )
    return (
        metrics.tokensave_connected is False
        and metrics.tokensave_tool_count == 0
        and not metrics.tool_calls_by_family.get("tokensave")
    )


def environment(tokensave: Path, claude: Path) -> dict[str, Any]:
    def version(cmd: list[str], env=None) -> str | None:
        try:
            out = subprocess.run(cmd, capture_output=True, text=True, timeout=60, env=env)
            return out.stdout.strip() or None
        except (OSError, subprocess.TimeoutExpired):
            return None

    head = git(HERE, "rev-parse", "HEAD", check=False).stdout.strip() or None
    return {
        "tokensave_version": version([str(tokensave), "--version"]),
        "tokensave_sha256": sha256_file(tokensave),
        "harness_commit": head,
        "agent_version": version([str(claude), "--version"]),
        "os": platform.system(),
        "os_release": platform.release(),
        "machine": platform.machine(),
        "cpu_count": os.cpu_count(),
        "python": platform.python_version(),
    }


def cmd_run(args: argparse.Namespace) -> None:
    tasks_cfg = load_json(args.tasks)
    arms_cfg = load_json(args.arms)
    work: Path = args.work
    selection = args.tasks_filter
    if selection is None and args.tasks == HERE / "tasks.json":
        selection = PILOT_TASKS
    task_ids = selection.split(",") if selection else [t["id"] for t in tasks_cfg["tasks"]]
    tasks = [t for t in tasks_cfg["tasks"] if t["id"] in task_ids]
    if set(task_ids) != {t["id"] for t in tasks}:
        die("unknown task in --only-tasks; use task IDs defined in --tasks")
    arm_names = (args.arms_filter or "baseline,tokensave").split(",")
    if args.model not in (PILOT_MODEL, "claude-haiku-4-5-20251001") and not args.allow_expensive_model:
        die("model is outside the pilot allowlist; use --allow-expensive-model to opt in")
    caveman_skill = load_caveman_skill(args.caveman_skill) if args.caveman_skill else None
    arms: dict[str, dict[str, Any]] = {}
    for name in arm_names:
        arm = arms_cfg["arms"].get(name)
        if arm is None:
            die(f"unknown arm {name}")
        guide = arm.get("append_system_prompt_file")
        if guide:
            path = args.host_home / guide[2:] if guide.startswith("~/") else Path(guide)
            if not path.is_file():
                print(f"skip arm {name}: {guide} not found (unsupported here)", file=sys.stderr)
                continue
            arm = {**arm, "append_system_prompt_file": str(path)}
        if arm.get("caveman_skill") and caveman_skill is None:
            print(f"skip arm {name}: needs --caveman-skill (unsupported here)", file=sys.stderr)
            continue
        arms[name] = arm
    if not arms:
        die("no supported arms selected")
    rng = random.Random(args.seed)
    blocks = [(t, r) for r in range(args.repetitions) for t in tasks]
    rng.shuffle(blocks)
    arm_orders = {t["id"]: rng.sample(list(arms), len(arms)) for t in tasks}
    plan = []
    for task, rep in blocks:
        order = arm_orders[task["id"]]
        offset = rep % len(order)
        plan.extend((task, arm, rep) for arm in order[offset:] + order[:offset])
    if args.warmup:
        plan = [(t, a, -1) for t in tasks for a in arms] + plan
    trial_cap = Decimal(str(args.budget))
    total_cap = Decimal(str(args.total_budget))
    reserved = (len(plan) + int(not args.skip_preflight)) * trial_cap
    if reserved > total_cap:
        die(f"plan reserves ${reserved} including preflight and warmups, above --total-budget ${total_cap}")
    if args.plan:
        print(json.dumps({"model": args.model, "seed": args.seed, "reserved_usd": str(reserved),
                          "trials": [[task["id"], arm, rep] for task, arm, rep in plan]}, indent=2))
        return
    if not os.environ.get("ANTHROPIC_API_KEY"):
        die("set ANTHROPIC_API_KEY for the isolated Claude Code session")
    tokensave = resolve_binary(args.tokensave)
    claude = resolve_binary(args.claude)
    env_info = environment(tokensave, claude)
    manifest_path = work / "manifest.json"
    if not manifest_path.is_file():
        die("workspace manifest missing; run prepare first")
    manifest = load_json(manifest_path)["repos"]
    snapshots = {}
    for task in tasks:
        for name, arm in arms.items():
            ws = workspace(work, task["repo"], bool(arm.get("tokensave")))
            if ws in snapshots:
                continue
            prepared = manifest.get(ws.name)
            spec = tasks_cfg["repos"][task["repo"]]
            if not prepared or ws.is_symlink() or ws.parent.is_symlink() or not (ws / ".git").is_dir():
                die(f"workspace {ws.name} missing; run prepare first")
            if prepared["snapshot"] != git(ws, "rev-parse", SNAPSHOT_TAG).stdout.strip() or \
                    prepared.get("source_commit") != spec.get("commit", spec.get("ref")):
                die(f"workspace {ws.name} does not match the pinned snapshot; run prepare again")
            if arm.get("tokensave"):
                saved_index = index_snapshot(work, ws)
                if (saved_index.is_symlink() or saved_index.parent.is_symlink() or not saved_index.is_dir()
                        or prepared.get("tokensave_sha256") != env_info["tokensave_sha256"]):
                    die(f"workspace {ws.name} needs an index prepared with the selected TokenSave binary")
            snapshots[ws] = prepared

    salt = secrets.token_bytes(32)  # duplicate-detection hashes are per run only
    charged = Decimal(0)
    isolation = "not-checked"
    if not args.skip_preflight:
        cost = preflight_isolation(claude, arms_cfg, args, next(iter(snapshots)), args.scratch, salt)
        charged = budget_charge(cost, trial_cap)
        isolation = "verified"

    caveman_home = caveman_agent_home(args.scratch, caveman_skill) if caveman_skill is not None else None
    cooperation: dict[str, bool] = {}
    for name, arm in arms.items():
        if arm.get("tokensave") and arm.get("caveman_skill"):
            ws = workspace(work, tasks[0]["repo"], True)
            server = mcp_config(arm, tokensave, ws, False, caveman_home)["mcpServers"]["tokensave"]
            cooperation[name] = verify_cooperation(name, arm, server, ws)

    run_id = uuid.uuid4().hex[:12]
    env_info["instruction_isolation"] = isolation
    env_info["preflight_charge_usd"] = str(charged)
    env_info["tasks_sha256"] = sha256_file(args.tasks)
    env_info["arms_sha256"] = sha256_file(args.arms)
    env_info["seed"] = args.seed
    env_info["repetitions"] = args.repetitions
    env_info["warmup"] = args.warmup
    env_info["max_turns"] = args.max_turns
    env_info["timeout_seconds"] = args.timeout
    env_info["trial_budget_usd"] = args.budget
    env_info["total_budget_usd"] = args.total_budget
    appendices = {name: prompt_appendix(arm, caveman_skill) for name, arm in arms.items()}
    env_info["prompt_appendix_sha256"] = {
        name: hashlib.sha256(text.encode("utf-8")).hexdigest()
        for name, text in sorted(appendices.items()) if text
    }
    env_info["prompt_appendix_bytes"] = {name: len((value or "").encode("utf-8"))
                                          for name, value in appendices.items()}
    if caveman_skill is not None:
        env_info["caveman_skill_sha256"] = hashlib.sha256(caveman_skill).hexdigest()
        env_info["caveman_cooperation_verified"] = cooperation
    results = work / "results.jsonl"
    raw_dir = None
    if args.keep_raw:
        raw_dir = work / "raw" / run_id
        raw_dir.mkdir(parents=True, exist_ok=True)
        print(f"WARNING: --keep-raw stores prompts, tool arguments, paths and output in {raw_dir}", file=sys.stderr)

    mcp_path = args.scratch / "mcp.json"
    print(f"run {run_id}: {len(plan)} trials ({len(tasks)} tasks x {len(arms)} arms x {args.repetitions})", flush=True)
    for order, (task, arm_name, rep) in enumerate(plan):
        if charged + trial_cap > total_cap:
            die(f"run {run_id} stopped after {order} trials at the estimated spend limit")
        arm = arms[arm_name]
        ws = workspace(work, task["repo"], bool(arm.get("tokensave")))
        reset_workspace(ws)
        restore_index(work, ws, bool(arm.get("tokensave")))
        for rel, content in task.get("setup_files", {}).items():
            path = ws.joinpath(*rel.split("/"))
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8", newline="\n")
        mcp_path.write_text(
            json.dumps(mcp_config(arm, tokensave, ws, not args.no_profile, caveman_home)), encoding="utf-8"
        )
        cmd = build_command(claude, arms_cfg, appendices[arm_name], task["prompt"], args.model,
                            mcp_path, args.budget, args.effort, args.max_turns)
        trial_env = isolated_env(args.scratch / f"trial-{order}")
        profile_dir = args.profile_dir or Path(trial_env["HOME"]) / ".tokensave" / "profile"
        before = profiling.snapshot(profile_dir)
        started_at = now_iso()
        events, raw_lines, end_ms, exit_code, timed_out = run_agent(
            cmd, ws, args.timeout, env=trial_env, keep_raw=args.keep_raw)
        metrics, answer = trace.parse(events, salt, end_ms)
        charged += budget_charge(metrics.cost_usd, trial_cap)
        prof = None
        if arm.get("tokensave") and not args.no_profile:
            prof = profiling.collect(profile_dir, before)
        try:
            checks = {}
            outcome = classify(metrics, checks, exit_code, timed_out)
            if outcome == "pass":
                if not mcp_treatment_matches(metrics, bool(arm.get("tokensave"))):
                    outcome = "mcp_treatment_mismatch"
                else:
                    checks = check_task(task, ws, answer, snapshots[ws]["snapshot"])
                    outcome = classify(metrics, checks, exit_code, timed_out)
        except (re.error, OSError, subprocess.SubprocessError) as exc:
            checks = {"harness_error": type(exc).__name__}
            outcome = "harness_error"
        record = {
            "schema": RESULTS_SCHEMA,
            "run_id": run_id,
            "trial_id": uuid.uuid4().hex[:12],
            "started_at": started_at,
            "order": order,
            "warmup": rep < 0,
            "repetition": rep,
            "task": task["id"],
            "category": task.get("category"),
            "repo": task["repo"],
            "snapshot": snapshots[ws],
            "arm": arm_name,
            "reference_arm": arm.get("reference", "baseline"),
            "requested_model": args.model,
            "effort": args.effort,
            "conditions": {
                "tokensave_mcp": bool(arm.get("tokensave")),
                "process": "cold",
                "index": "prebuilt" if arm.get("tokensave") else "none",
                "os_cache": "uncontrolled",
                "warmup_trials": args.warmup,
                "caveman": "skill-prompt" if arm.get("caveman_skill") else "none",
                "caveman_cooperation": bool(arm.get("tokensave") and arm.get("caveman_cooperation")),
            },
            "exit_code": exit_code,
            "timed_out": timed_out,
            "cumulative_charge_usd": str(charged),
            "outcome": outcome,
            "success": outcome == "pass",
            "checks": checks,
            "metrics": metrics.to_json(),
            "tokensave_profile": prof,
            "environment": env_info,
        }
        with results.open("a", encoding="utf-8") as fh:
            fh.write(json.dumps(record) + "\n")
        if raw_dir is not None:
            (raw_dir / f"{order:04d}-{task['id']}-{arm_name}.jsonl").write_bytes(b"".join(raw_lines))
        print(
            f"[{order + 1}/{len(plan)}] {task['id']:<16} {arm_name:<17} {outcome:<20} "
            f"{metrics.wall_ms / 1000:7.1f}s  calls={metrics.tool_calls:<3} "
            f"cost={metrics.cost_usd if metrics.cost_usd is not None else 'n/a'}",
            flush=True,
        )
        reset_workspace(ws)
    if charged > total_cap:
        die(f"run {run_id} finished with estimated spend ${charged} above --total-budget ${total_cap}")


def budget_charge(cost: float | None, cap: Decimal) -> Decimal:
    return Decimal(str(cost)) if isinstance(cost, (int, float)) and 0 <= cost < float("inf") else cap


def cmd_report(args: argparse.Namespace) -> None:
    records = report_mod.load(args.work / "results.jsonl", include_warmup=args.include_warmup)
    if args.run:
        records = [r for r in records if r["run_id"] in args.run.split(",")]
    if args.json:
        text = json.dumps(report_mod.aggregate(records), indent=2)
    else:
        text = report_mod.render_markdown(records)
    if args.out:
        args.out.write_text(text, encoding="utf-8")
    else:
        sys.stdout.buffer.write(text.encode("utf-8") + b"\n")


def main(argv: list[str] | None = None) -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="command", required=True)

    def common(sp: argparse.ArgumentParser) -> None:
        sp.add_argument("--work", type=Path, required=True, help="private working directory")
        sp.add_argument("--tasks", type=Path, default=HERE / "tasks.json")

    sp = sub.add_parser("prepare", help="build pinned checkouts and indexes")
    common(sp)
    sp.add_argument("--tokensave", default="tokensave")
    sp.add_argument("--repos", help="comma-separated subset of repositories")
    sp.add_argument("--repo-source", action="append", default=[], metavar="NAME=URL_OR_PATH",
                    help="fetch a git repository from another URL or local clone")
    sp.set_defaults(func=cmd_prepare)

    sp = sub.add_parser("run", help="run trials and append results")
    common(sp)
    sp.add_argument("--arms", type=Path, default=HERE / "arms.json")
    sp.add_argument("--model", default=PILOT_MODEL, help="exact model id (default: %(default)s)")
    sp.add_argument("--allow-expensive-model", action="store_true", help="permit models outside the pilot allowlist")
    sp.add_argument("--effort", help="agent effort level, if the agent supports it")
    sp.add_argument("--only-arms", dest="arms_filter")
    sp.add_argument("--only-tasks", dest="tasks_filter")
    sp.add_argument("--repetitions", type=int, default=3)
    sp.add_argument("--seed", type=int, default=948)
    sp.add_argument("--warmup", action="store_true", help="one unrecorded-in-report trial per task and arm first")
    sp.add_argument("--timeout", type=float, default=900.0, help="seconds per trial")
    sp.add_argument("--budget", type=float, default=0.15, help="estimated USD cap per trial (default: %(default)s)")
    sp.add_argument("--total-budget", type=float, default=5.0, help="estimated USD cap per invocation (default: %(default)s)")
    sp.add_argument("--max-turns", type=int, default=12)
    sp.add_argument("--plan", action="store_true", help="show the seeded plan and reserved spend without calling the model")
    sp.add_argument("--tokensave", default="tokensave")
    sp.add_argument("--claude", default="claude")
    sp.add_argument("--caveman-skill", type=Path,
                    help="SKILL.md from a pinned Caveman checkout; enables the Caveman arms (#797)")
    sp.add_argument("--profile-dir", type=Path, help="optional profile input directory (default: isolated trial home)")
    profile = sp.add_mutually_exclusive_group()
    profile.add_argument("--profile", dest="no_profile", action="store_false",
                         help="enable optional TokenSave #754 profiling")
    profile.add_argument("--no-profile", action="store_true", help="disable profiling (default)")
    sp.add_argument("--keep-raw", action="store_true", help="OPT-IN: keep full raw traces (sensitive)")
    sp.add_argument("--skip-preflight", action="store_true",
                    help="skip the one-call check that no user instructions reach the agent")
    sp.set_defaults(func=cmd_run, no_profile=True)

    sp = sub.add_parser("report", help="aggregate results")
    sp.add_argument("--work", type=Path, required=True)
    sp.add_argument("--run", help="comma-separated run ids (default: all)")
    sp.add_argument("--include-warmup", action="store_true")
    sp.add_argument("--json", action="store_true")
    sp.add_argument("--out", type=Path)
    sp.set_defaults(func=cmd_report)

    args = p.parse_args(argv)
    args.work = args.work.resolve()
    args.host_home = Path.home()
    if args.command == "run":
        if any(not math.isfinite(value) or value <= 0 for value in (args.budget, args.total_budget, args.timeout)):
            p.error("budgets and timeout must be finite and positive")
        if args.repetitions <= 0 or args.max_turns <= 0:
            p.error("repetitions and max-turns must be positive")
    if args.command == "report":
        args.func(args)
    else:
        with controlled_work(args.work) as args.scratch:
            args.func(args)


if __name__ == "__main__":
    main()
