#!/usr/bin/env python3
"""V2 agent-evaluation scorer.

Usage:
  python verify.py --manifest <manifest-v2.json> --binary <dist/lfz.exe>
  python verify.py --dry-run --solution <solution.lfz> --task A [--condition DRY]
  python verify.py --self-check

This script runs the frozen candidate against hidden inputs. It never uses a
student's self-reported pass/fail instead of running the product. Hidden
expected values stay in hidden-v2/oracle.py and are not copied into the
student work directory; each CSV case gets only its own CSV.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import secrets
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

EVAL_DIR = Path(__file__).resolve().parent
REPO_ROOT = EVAL_DIR.parents[2]
HIDDEN_DIR = EVAL_DIR / "hidden-v2"
DEFAULT_WORK_ROOT = REPO_ROOT / "Temp" / "V2-agent-eval" / "work"

EXPECTED_CANDIDATE_SHA = "7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39"
EXPECTED_BUDGETS = {
    "wall_seconds": 1200,
    "total_tokens": 32000,
    "output_tokens": 6000,
    "tool_calls": 12,
    "product_calls": 6,
    "agent_steps": 30,
}
EXPECTED_MODEL = "deepseek/deepseek-flash"
MATERIALS = {
    "old_skill_sha256": EVAL_DIR / "guides" / "OLD" / "SKILL.md",
    "new_skill_sha256": EVAL_DIR / "guides" / "NEW" / "SKILL.md",
    "addendum_sha256": EVAL_DIR / "GUIDE-ADDENDUM-v2.md",
    "tasks_sha256": EVAL_DIR / "TASKS-v2.md",
    "protocol_sha256": EVAL_DIR / "PROTOCOL-v2.md",
    "dispatch_sha256": EVAL_DIR / "DISPATCH-v2.md",
}
SESSION_PAIRS = {("A", "OLD"), ("A", "NEW"), ("B", "OLD"), ("B", "NEW")}


class VerifyError(Exception):
    def __init__(self, message: str, kind: str = "schema"):
        super().__init__(message)
        self.kind = kind


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def canonical_json(value: object) -> str:
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def require(cond: bool, message: str, kind: str = "schema") -> None:
    if not cond:
        raise VerifyError(message, kind)


def load_oracle():
    path = HIDDEN_DIR / "oracle.py"
    require(path.is_file(), f"missing hidden oracle: {path}", "hidden")
    spec = importlib.util.spec_from_file_location("v2_hidden_oracle", path)
    require(spec is not None and spec.loader is not None, "cannot load hidden oracle", "hidden")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def resolve_path(base: Path, raw: str) -> Path:
    p = Path(raw)
    if not p.is_absolute():
        p = base / p
    return p.resolve()


def ensure_in_repo(path: Path, label: str) -> None:
    try:
        path.relative_to(REPO_ROOT)
    except ValueError as exc:
        raise VerifyError(f"{label} is outside the worktree: {path}", "schema") from exc


def load_manifest(path: Path) -> dict:
    require(path.is_file(), f"manifest not found: {path}", "manifest")
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        raise VerifyError(f"manifest is not valid JSON: {exc}", "manifest") from exc
    require(isinstance(data, dict), "manifest root must be an object", "manifest")
    return data


def check_candidate(manifest: dict, manifest_path: Path, binary_arg: str) -> dict:
    binary = Path(binary_arg).resolve()
    require(binary.is_file(), f"binary not found: {binary}", "candidate")
    digest = sha256_file(binary)
    size = binary.stat().st_size
    require(digest.lower() == EXPECTED_CANDIDATE_SHA.lower(), f"candidate SHA mismatch: {digest}", "candidate")
    cand = manifest.get("candidate")
    require(isinstance(cand, dict), "manifest.candidate must be an object", "schema")
    require(str(cand.get("sha256", "")).lower() == EXPECTED_CANDIDATE_SHA.lower(), "manifest.candidate.sha256 mismatch", "candidate")
    if "bytes" in cand:
        require(int(cand["bytes"]) == size, "manifest.candidate.bytes mismatch", "candidate")
    if cand.get("path"):
        mpath = resolve_path(manifest_path.parent, str(cand["path"]))
        require(mpath.is_file(), f"manifest.candidate.path missing: {mpath}", "candidate")
        require(sha256_file(mpath).lower() == EXPECTED_CANDIDATE_SHA.lower(), "manifest.candidate.path SHA mismatch", "candidate")
    return {"path": str(binary), "sha256": digest, "bytes": size}


def check_materials(manifest: dict) -> dict:
    mats = manifest.get("materials")
    require(isinstance(mats, dict), "manifest.materials must be an object", "schema")
    out = {}
    for key, path in MATERIALS.items():
        require(key in mats, f"manifest.materials missing {key}", "schema")
        require(path.is_file(), f"material missing: {path}", "materials")
        actual = sha256_file(path)
        require(str(mats[key]).lower() == actual, f"material SHA mismatch: {key}", "materials")
        out[key] = {"path": str(path.relative_to(REPO_ROOT)), "sha256": actual}
    return out


def parse_hidden_manifest() -> dict[str, str]:
    manifest = HIDDEN_DIR / "HIDDEN.sha256"
    require(manifest.is_file(), "hidden-v2/HIDDEN.sha256 missing", "hidden")
    entries: dict[str, str] = {}
    for line in manifest.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line:
            continue
        parts = line.split(None, 1)
        require(len(parts) == 2, f"bad HIDDEN.sha256 line: {line!r}", "hidden")
        entries[parts[1].strip()] = parts[0].lower()
    return entries


def check_hidden(manifest: dict, oracle) -> dict:
    hidden = manifest.get("hidden")
    require(isinstance(hidden, dict), "manifest.hidden must be an object", "schema")
    oracle_path = HIDDEN_DIR / "oracle.py"
    require(oracle_path.is_file(), "hidden-v2/oracle.py missing", "hidden")
    oracle_sha = sha256_file(oracle_path)
    require(str(hidden.get("oracle_sha256", "")).lower() == oracle_sha, "manifest.hidden.oracle_sha256 mismatch", "hidden")
    hidden_manifest_sha = sha256_file(HIDDEN_DIR / "HIDDEN.sha256")
    require(str(hidden.get("hidden_sha256", "")).lower() == hidden_manifest_sha, "manifest.hidden.hidden_sha256 mismatch", "hidden")
    files = hidden.get("files")
    require(isinstance(files, dict), "manifest.hidden.files must be an object", "schema")
    entries = parse_hidden_manifest()
    require(set(files) == set(entries), "manifest.hidden.files does not match HIDDEN.sha256", "hidden")
    for name, want in entries.items():
        require(Path(name).name == name, f"bad hidden filename: {name}", "hidden")
        path = HIDDEN_DIR / name
        require(path.is_file(), f"hidden file missing: {name}", "hidden")
        require(sha256_file(path) == want, f"hidden file SHA mismatch: {name}", "hidden")
        require(str(files[name]).lower() == want, f"manifest hidden SHA mismatch: {name}", "hidden")
    require(oracle.verify_hidden_hashes(HIDDEN_DIR) == hidden_manifest_sha, "hidden self-check mismatch", "hidden")
    case_ids = [str(c["id"]) for c in oracle.CASES]
    require(len(case_ids) == len(set(case_ids)), "duplicate hidden case id", "hidden")
    return {
        "dir": str(HIDDEN_DIR.relative_to(REPO_ROOT)),
        "oracle_sha256": oracle_sha,
        "hidden_sha256": hidden_manifest_sha,
        "files": len(entries),
        "cases": len(case_ids),
    }


def validate_usage(sid: str, usage: object, product_events: int) -> None:
    require(isinstance(usage, dict), f"{sid}: usage must be an object", "schema")
    for key in ("wall_seconds", "tool_calls", "product_calls", "agent_steps"):
        require(isinstance(usage.get(key), int) and usage[key] >= 0, f"{sid}: usage.{key} must be a non-negative int", "schema")
    for key in ("total_tokens", "output_tokens"):
        value = usage.get(key)
        require(value is None or (isinstance(value, int) and value >= 0), f"{sid}: usage.{key} must be a non-negative int or null", "schema")
    require(usage["product_calls"] == product_events, f"{sid}: usage.product_calls does not match events", "schema")


def validate_schema(manifest: dict, manifest_path: Path) -> list[dict]:
    require(manifest.get("schema_version") == 1, "manifest.schema_version must be 1", "schema")
    require(manifest.get("model") == EXPECTED_MODEL, f"manifest.model must be {EXPECTED_MODEL}", "schema")
    require(manifest.get("variant") is None or isinstance(manifest.get("variant"), str), "manifest.variant must be string or null", "schema")
    budgets = manifest.get("budgets")
    require(isinstance(budgets, dict), "manifest.budgets must be an object", "schema")
    for key, want in EXPECTED_BUDGETS.items():
        require(budgets.get(key) == want, f"budget mismatch: {key}", "schema")
    sessions = manifest.get("sessions")
    require(isinstance(sessions, list) and len(sessions) == 4, "manifest.sessions must contain exactly 4 sessions", "schema")
    order = manifest.get("order")
    require(isinstance(order, list) and len(order) == 4, "manifest.order must contain 4 session ids", "schema")
    ids = [str(s.get("id")) for s in sessions]
    require(len(ids) == len(set(ids)), "session ids must be unique", "schema")
    require(set(str(x) for x in order) == set(ids), "manifest.order must be a permutation of session ids", "schema")
    pairs = set()
    normalized = []
    for session in sessions:
        require(isinstance(session, dict), "session must be an object", "schema")
        sid = str(session.get("id"))
        task = str(session.get("task"))
        condition = str(session.get("condition"))
        require(task in {"A", "B"}, f"{sid}: bad task", "schema")
        require(condition in {"OLD", "NEW"}, f"{sid}: bad condition", "schema")
        pairs.add((task, condition))
        require(str(session.get("guide")) == condition, f"{sid}: guide must equal condition", "schema")

        first_raw = session.get("first_solution_path")
        first_path: Path | None = None
        if first_raw is not None:
            require(isinstance(first_raw, str) and first_raw, f"{sid}: first_solution_path must be a string or null", "schema")
            first_path = resolve_path(manifest_path.parent, first_raw)
            ensure_in_repo(first_path, f"{sid}:first")
            require(first_path.is_file(), f"{sid}: first_solution not found: {first_path}", "schema")
            require(str(session.get("first_solution_sha256", "")).lower() == sha256_file(first_path), f"{sid}: first_solution_sha256 mismatch", "schema")
        else:
            require(session.get("first_solution_sha256") in (None, ""), f"{sid}: first_solution_sha256 must be null/empty when path is null", "schema")

        final_raw = session.get("final_solution_path")
        require(isinstance(final_raw, str) and final_raw, f"{sid}: missing final_solution_path", "schema")
        final_path = resolve_path(manifest_path.parent, final_raw)
        ensure_in_repo(final_path, f"{sid}:final")
        require(final_path.is_file(), f"{sid}: final_solution not found: {final_path}", "schema")
        require(str(session.get("final_solution_sha256", "")).lower() == sha256_file(final_path), f"{sid}: final_solution_sha256 mismatch", "schema")

        transcript_raw = session.get("transcript_path")
        require(isinstance(transcript_raw, str) and transcript_raw, f"{sid}: missing transcript_path", "schema")
        transcript = resolve_path(manifest_path.parent, transcript_raw)
        ensure_in_repo(transcript, f"{sid}:transcript")
        require(transcript.is_file(), f"{sid}: transcript not found: {transcript}", "schema")
        require(str(session.get("transcript_sha256", "")).lower() == sha256_file(transcript), f"{sid}: transcript_sha256 mismatch", "schema")

        events = session.get("events")
        require(isinstance(events, list), f"{sid}: events must be an array", "schema")
        versions = set()
        for event in events:
            require(isinstance(event, dict), f"{sid}: event must be an object", "schema")
            require(event.get("kind") in {"check", "run"}, f"{sid}: bad event kind", "schema")
            require(isinstance(event.get("version"), str), f"{sid}: event.version must be a string", "schema")
            require(isinstance(event.get("argv"), list) and all(isinstance(x, str) for x in event["argv"]), f"{sid}: event.argv must be a string array", "schema")
            require(isinstance(event.get("exit"), int), f"{sid}: event.exit must be an int", "schema")
            for key in ("stdout_sha256", "stderr_sha256"):
                require(isinstance(event.get(key), str), f"{sid}: event.{key} missing", "schema")
            versions.add(event["version"])
        rejects = session.get("rejects", [])
        require(isinstance(rejects, list), f"{sid}: rejects must be an array", "schema")
        usage = session.get("usage")
        validate_usage(sid, usage, len(events))
        normalized.append(
            {
                "id": sid,
                "task": task,
                "condition": condition,
                "first_solution": first_path,
                "final_solution": final_path,
                "transcript": transcript,
                "usage": usage,
                "events": events,
                "debug_iterations": max(0, len(versions - {"first"})),
            }
        )
    require(pairs == SESSION_PAIRS, "sessions must cover A-OLD/A-NEW/B-OLD/B-NEW", "schema")
    return normalized


def lfz_string(value: str) -> str:
    out = []
    for ch in value:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 0x20:
            raise VerifyError(f"unsupported control character in hidden probe: {ord(ch)}", "hidden")
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def lfz_literal(value: object) -> str:
    if isinstance(value, str):
        return lfz_string(value)
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, int):
        return str(value)
    raise VerifyError(f"unsupported hidden probe value: {type(value).__name__}", "hidden")


def run_product(binary: Path, workdir: Path, script: str, timeout: float) -> dict:
    cmd = [str(binary), "run", script, "--", "input.csv"]
    try:
        cp = subprocess.run(cmd, cwd=workdir, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout)
        return {"cmd": cmd, "exit": cp.returncode, "stdout": cp.stdout, "stderr": cp.stderr, "timeout": False}
    except subprocess.TimeoutExpired as exc:
        return {"cmd": cmd, "exit": None, "stdout": exc.stdout or b"", "stderr": exc.stderr or b"", "timeout": True}


def case_result(case: dict, passed: bool, reason: str, run: dict | None = None) -> dict:
    out = {"id": str(case["id"]), "kind": str(case["kind"]), "expect": "reject" if case.get("expect_reject") else "ok", "pass": passed}
    if not passed:
        out["reason"] = reason
        if run is not None:
            out["exit"] = run["exit"]
            out["timeout"] = run["timeout"]
            out["stdout_sha256"] = sha256_bytes(run["stdout"])
            out["stderr_sha256"] = sha256_bytes(run["stderr"])
            out["stdout"] = run["stdout"].decode("utf-8", "replace")[:2000]
            out["stderr"] = run["stderr"].decode("utf-8", "replace")[:2000]
    return out


def score_csv_cases(cases: list[dict], final_solution: Path, binary: Path, work_root: Path, oracle, timeout: float) -> tuple[list[dict], int, int, int]:
    results = []
    state_misuse = 0
    field_misuse = 0
    for case in cases:
        workdir = Path(tempfile.mkdtemp(dir=work_root, prefix=f"csv-{case['id']}-"))
        try:
            shutil.copyfile(final_solution, workdir / "solution.lfz")
            shutil.copyfile(HIDDEN_DIR / str(case["csv"]), workdir / "input.csv")
            run = run_product(binary, workdir, "solution.lfz", timeout)
            expected = oracle.compute_case(case, HIDDEN_DIR)
            if expected["reject"]:
                passed = run["exit"] is not None and run["exit"] != 0 and run["stdout"] == b""
                reason = "expected rejection (nonzero exit, empty stdout)"
                if not passed:
                    if str(case["id"]).endswith("_missing"):
                        field_misuse += 1
                    else:
                        state_misuse += 1
            else:
                expected_bytes = (canonical_json(expected["value"]) + "\n").encode("utf-8")
                passed = run["exit"] == 0 and run["stderr"] == b"" and run["stdout"] == expected_bytes
                reason = "expected exact business JSON + LF, exit 0, empty stderr"
            results.append(case_result(case, bool(passed), reason, None if passed else run))
        finally:
            shutil.rmtree(workdir, ignore_errors=True)
    return results, state_misuse, field_misuse, state_misuse + field_misuse


def score_function_cases(cases: list[dict], final_solution: Path, binary: Path, work_root: Path, oracle, task: str, public_csv: str, timeout: float) -> tuple[list[dict], int]:
    if not cases:
        return [], 0
    workdir = Path(tempfile.mkdtemp(dir=work_root, prefix=f"fn-{task}-"))
    marker = "__V2PROBE_" + secrets.token_hex(8) + "_"
    try:
        shutil.copyfile(HIDDEN_DIR / public_csv, workdir / "input.csv")
        probe_name = "probe_" + secrets.token_hex(8) + ".lfz"
        fn = oracle.TASK_SPECS[task]["function"]
        source = final_solution.read_bytes() + b"\n\n"
        lines = []
        for case in cases:
            args = ", ".join(lfz_literal(x) for x in case["args"])
            lines.append(f"print({lfz_string(marker + str(case['id']) + '__')} + jsonStringify(attempt(() => {fn}({args}))))")
        (workdir / probe_name).write_bytes(source + "\n".join(lines).encode("utf-8") + b"\n")
        run = run_product(binary, workdir, probe_name, timeout)
        parsed: dict[str, object] = {}
        marker_bytes = marker.encode("utf-8")
        for line in run["stdout"].splitlines():
            if not line.startswith(marker_bytes):
                continue
            rest = line[len(marker_bytes):].decode("utf-8", errors="replace")
            cid, sep, payload = rest.partition("__")
            if not sep:
                continue
            try:
                parsed[cid] = json.loads(payload)
            except json.JSONDecodeError:
                parsed[cid] = None
        results = []
        field_misuse = 0
        for case in cases:
            expected = oracle.compute_case(case, HIDDEN_DIR)
            got = parsed.get(str(case["id"]))
            if got is None:
                results.append(case_result(case, False, "missing/malformed probe output", run))
                continue
            if expected["reject"]:
                passed = got.get("ok") is False
                if not passed:
                    field_misuse += 1
                res = case_result(case, passed, "expected attempt ok=false", run if not passed else None)
                if isinstance(got.get("error"), dict):
                    res["error_class"] = got["error"].get("class")
                results.append(res)
            else:
                passed = got.get("ok") is True and got.get("value") == expected["value"]
                results.append(case_result(case, passed, "expected attempt ok=true with contract value", run if not passed else None))
        return results, field_misuse
    finally:
        shutil.rmtree(workdir, ignore_errors=True)


def score_first_run(session: dict, binary: Path, work_root: Path, oracle, timeout: float) -> dict:
    task = session["task"]
    public = next(c for c in oracle.CASES if c["id"] == f"{task}_public")
    expected = oracle.compute_case(public, HIDDEN_DIR)
    expected_bytes = (canonical_json(expected["value"]) + "\n").encode("utf-8")
    first_solution = session["first_solution"]
    if first_solution is None:
        return {"ok": False, "status": "NOT_RUN", "reason": "no sealed first solution (no product call)"}
    workdir = Path(tempfile.mkdtemp(dir=work_root, prefix=f"first-{session['id']}-"))
    try:
        shutil.copyfile(first_solution, workdir / "solution.lfz")
        shutil.copyfile(HIDDEN_DIR / str(public["csv"]), workdir / "input.csv")
        run = run_product(binary, workdir, "solution.lfz", timeout)
        ok = run["exit"] == 0 and run["stderr"] == b"" and run["stdout"] == expected_bytes
        return {
            "ok": bool(ok),
            "status": "RUN" if ok else "FAIL",
            "exit": run["exit"],
            "timeout": run["timeout"],
            "stdout_sha256": sha256_bytes(run["stdout"]),
            "stderr_sha256": sha256_bytes(run["stderr"]),
            "reason": "first sealed solution: exact public JSON + LF, exit 0, empty stderr",
        }
    finally:
        shutil.rmtree(workdir, ignore_errors=True)


def budget_report(session: dict) -> dict:
    usage = session["usage"]
    product_used = len(session["events"])
    product_ok = product_used <= EXPECTED_BUDGETS["product_calls"]
    wall = usage.get("wall_seconds")
    wall_ok = isinstance(wall, int) and wall <= EXPECTED_BUDGETS["wall_seconds"]
    steps = usage.get("agent_steps")
    steps_ok = isinstance(steps, int) and steps <= EXPECTED_BUDGETS["agent_steps"]
    total_tokens = usage.get("total_tokens")
    output_tokens = usage.get("output_tokens")
    observable_ok = product_ok and wall_ok and steps_ok
    if not observable_ok:
        budget_ok: bool | None = False
    else:
        budget_ok = None
    return {
        "product_calls": {"used": product_used, "limit": EXPECTED_BUDGETS["product_calls"], "ok": product_ok},
        "wall_seconds": {"reported": wall, "limit": EXPECTED_BUDGETS["wall_seconds"], "ok": wall_ok},
        "agent_steps": {"reported": steps, "limit": EXPECTED_BUDGETS["agent_steps"], "source": "host"},
        "tokens": {
            "reported_total": total_tokens,
            "reported_output": output_tokens,
            "limit_total": EXPECTED_BUDGETS["total_tokens"],
            "limit_output": EXPECTED_BUDGETS["output_tokens"],
            "status": "NOT_ENFORCED",
        },
        "observable_ok": observable_ok,
        "budget_ok": budget_ok,
        "note": "token limits are not enforceable in this environment; null means observable constraints passed but tokens are unenforced",
    }


def score_session(session: dict, binary: Path, work_root: Path, oracle, timeout: float) -> dict:
    task = session["task"]
    cases = [c for c in oracle.CASES if c["task"] == task]
    csv_cases = [c for c in cases if c["kind"] == "csv"]
    fn_cases = [c for c in cases if c["kind"] == "function"]
    csv_results, csv_state_misuse, csv_field_misuse, csv_misuse = score_csv_cases(csv_cases, session["final_solution"], binary, work_root, oracle, timeout)
    fn_results, fn_misuse = score_function_cases(
        fn_cases, session["final_solution"], binary, work_root, oracle, task, f"{task}_public.csv", timeout
    )
    first_run = score_first_run(session, binary, work_root, oracle, timeout)
    results = csv_results + fn_results
    passed = sum(1 for r in results if r["pass"])
    functional_ok = passed == len(results) and len(results) > 0
    budget = budget_report(session)
    status = "PASS" if functional_ok and budget["observable_ok"] else "FAIL"
    return {
        "id": session["id"],
        "task": task,
        "condition": session["condition"],
        "final_solution_sha256": sha256_file(session["final_solution"]),
        "first_solution_sha256": sha256_file(session["first_solution"]) if session["first_solution"] else None,
        "first_run": first_run,
        "functional": {
            "total": len(results),
            "passed": passed,
            "failed": len(results) - passed,
            "cases": results,
        },
        "field_misuse": {
            "count": csv_misuse + fn_misuse,
            "state_transition": csv_state_misuse + fn_misuse,
            "field_validation": csv_field_misuse,
            "csv_rejections": csv_misuse,
            "function_rejections": fn_misuse,
        },
        "usage_from_manifest": session["usage"],
        "product_calls_from_events": len(session["events"]),
        "debug_iterations_from_events": session["debug_iterations"],
        "budget": budget,
        "status": status,
        "warnings": [] if first_run["ok"] else ["first run not successful; final functionality is scored separately"],
    }


def dry_run(args) -> int:
    oracle = load_oracle()
    solution = Path(args.solution).resolve()
    ensure_in_repo(solution, "dry-run solution")
    require(solution.is_file(), f"dry-run solution not found: {solution}", "dry-run")
    task = str(args.task)
    require(task in {"A", "B"}, "dry-run task must be A or B", "dry-run")
    cases = [c for c in oracle.CASES if c["task"] == task]
    work_root = Path(args.work_root).resolve()
    ensure_in_repo(work_root, "work-root")
    work_root.mkdir(parents=True, exist_ok=True)
    csv_cases = [c for c in cases if c["kind"] == "csv"]
    fn_cases = [c for c in cases if c["kind"] == "function"]
    binary = Path(args.binary).resolve()
    require(binary.is_file(), f"binary not found: {binary}", "candidate")
    require(sha256_file(binary).lower() == EXPECTED_CANDIDATE_SHA.lower(), "candidate SHA mismatch", "candidate")
    csv_results, csv_state_misuse, csv_field_misuse, csv_misuse = score_csv_cases(csv_cases, solution, binary, work_root, oracle, args.timeout)
    fn_results, fn_misuse = score_function_cases(fn_cases, solution, binary, work_root, oracle, task, f"{task}_public.csv", args.timeout)
    results = csv_results + fn_results
    passed = sum(1 for r in results if r["pass"])
    output = {
        "schema_version": 1,
        "dry_run": True,
        "task": task,
        "condition": str(args.condition),
        "solution": {"path": str(solution), "sha256": sha256_file(solution)},
        "functional": {"total": len(results), "passed": passed, "failed": len(results) - passed, "cases": results},
        "field_misuse": {
            "count": csv_misuse + fn_misuse,
            "state_transition": csv_state_misuse + fn_misuse,
            "field_validation": csv_field_misuse,
            "csv_rejections": csv_misuse,
            "function_rejections": fn_misuse,
        },
        "notes": ["dry-run only; not a measured manifest, not a PASS/score for any student"],
    }
    if args.out:
        out = Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(output, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps({"status": "PASS" if passed == len(results) else "FAIL", "dry_run": True, "task": task, "passed": passed, "total": len(results), "field_misuse": csv_misuse + fn_misuse, "out": args.out}, ensure_ascii=False, sort_keys=True))
    return 0 if passed == len(results) else 1


def run_verify(args) -> tuple[dict, int]:
    oracle = load_oracle()
    manifest_path = Path(args.manifest).resolve()
    manifest = load_manifest(manifest_path)
    candidate = check_candidate(manifest, manifest_path, args.binary)
    materials = check_materials(manifest)
    hidden = check_hidden(manifest, oracle)
    sessions = validate_schema(manifest, manifest_path)
    work_root = Path(args.work_root).resolve()
    ensure_in_repo(work_root, "work-root")
    work_root.mkdir(parents=True, exist_ok=True)
    session_results = [score_session(s, Path(candidate["path"]), work_root, oracle, args.timeout) for s in sessions]
    checks = {"candidate": True, "materials": True, "hidden": True, "schema": True}
    all_sessions = all(s["status"] == "PASS" for s in session_results)
    status = "PASS" if all_sessions else "FAIL"
    aggregate = {
        "sessions_total": len(session_results),
        "sessions_pass": sum(1 for s in session_results if s["status"] == "PASS"),
        "functional_pass": all_sessions,
        "first_run_pass": sum(1 for s in session_results if s["first_run"]["ok"]),
        "field_misuse_total": sum(s["field_misuse"]["count"] for s in session_results),
        "budget_observable_ok": all(s["budget"]["observable_ok"] for s in session_results),
        "status": status,
    }
    output = {
        "schema_version": 1,
        "status": status,
        "manifest": {"path": str(manifest_path), "sha256": sha256_file(manifest_path), "model": manifest.get("model")},
        "candidate": candidate,
        "materials": materials,
        "hidden": hidden,
        "checks": checks,
        "sessions": session_results,
        "aggregate": aggregate,
        "notes": [
            "first_run is a reported metric; final functional failures decide PASS/FAIL",
            "field_misuse counts reject probes that incorrectly returned ok=true and rejection CSV cases that returned exit0 or non-empty stdout",
            "usage/product counts come from the manifest records; functional results come from actual hidden runs",
            "token budgets are NOT_ENFORCED; budget_ok=null means observable product/wall/steps constraints passed",
        ],
    }
    return output, 0 if status == "PASS" else 1


def main() -> int:
    parser = argparse.ArgumentParser(description="V2 agent-evaluation scorer (hidden oracle)")
    parser.add_argument("--manifest")
    parser.add_argument("--binary", default=str(REPO_ROOT / "dist" / "lfz.exe"))
    parser.add_argument("--work-root", default=str(DEFAULT_WORK_ROOT))
    parser.add_argument("--timeout", type=float, default=30.0)
    parser.add_argument("--self-check", action="store_true")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--solution")
    parser.add_argument("--task")
    parser.add_argument("--condition", default="DRY")
    parser.add_argument("--out")
    args = parser.parse_args()
    try:
        if args.self_check:
            oracle = load_oracle()
            summary = oracle.self_check(HIDDEN_DIR)
            print(json.dumps(summary, ensure_ascii=False, sort_keys=True, separators=(",", ":")))
            return 0
        if args.dry_run:
            if not args.solution or not args.task:
                parser.error("--dry-run requires --solution and --task")
            return dry_run(args)
        if not args.manifest:
            parser.error("--manifest is required unless --self-check or --dry-run is used")
        output, code = run_verify(args)
        print(json.dumps(output, ensure_ascii=False, sort_keys=True, separators=(",", ":")))
        return code
    except VerifyError as exc:
        print(json.dumps({"status": "FAIL", "error": str(exc), "error_kind": exc.kind}, ensure_ascii=False, sort_keys=True, separators=(",", ":")))
        return 2
    except Exception as exc:  # noqa: BLE001
        print(json.dumps({"status": "FAIL", "error": f"{type(exc).__name__}: {exc}"}, ensure_ascii=False, sort_keys=True, separators=(",", ":")))
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
