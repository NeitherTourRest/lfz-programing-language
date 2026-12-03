#!/usr/bin/env python3
"""T30 agent-evaluation scorer.

Usage:
  python verify.py --manifest <manifest.json> --binary <candidate-02.exe>
  python verify.py --self-check

This script actually runs the frozen candidate against hidden inputs. It never
uses a student's self-reported pass/fail instead of running the product.
Hidden expected values stay in hidden/oracle.py and are not copied into the
student work directory; each case gets only its own CSV.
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
HIDDEN_DIR = EVAL_DIR / "hidden"
DEFAULT_WORK_ROOT = REPO_ROOT / "Temp" / "T30-agent-eval-work"

EXPECTED_CANDIDATE_SHA = "E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194"
EXPECTED_BUDGETS = {
    "wall_seconds": 1200,
    "total_tokens": 32000,
    "output_tokens": 6000,
    "tool_calls": 12,
    "product_calls": 6,
}
EXPECTED_MODEL = "deepseek/deepseek-flash"
MATERIALS = {
    "skill_sha256": REPO_ROOT / ".opencode" / "skills" / "lfz-programming" / "SKILL.md",
    "addendum_sha256": EVAL_DIR / "T30-GUIDE-ADDENDUM.md",
    "tasks_sha256": EVAL_DIR / "TASKS.md",
    "dispatch_sha256": EVAL_DIR / "DISPATCH.md",
    "protocol_sha256": EVAL_DIR / "PROTOCOL.md",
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
    spec = importlib.util.spec_from_file_location("t30_hidden_oracle", path)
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
    require(manifest.is_file(), "hidden/HIDDEN.sha256 missing", "hidden")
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
    require(oracle_path.is_file(), "hidden/oracle.py missing", "hidden")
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
        for prefix in ("first_solution", "final_solution"):
            raw = session.get(f"{prefix}_path")
            require(isinstance(raw, str) and raw, f"{sid}: missing {prefix}_path", "schema")
            p = resolve_path(manifest_path.parent, raw)
            ensure_in_repo(p, f"{sid}:{prefix}")
            require(p.is_file(), f"{sid}: {prefix} not found: {p}", "schema")
            want = str(session.get(f"{prefix}_sha256", "")).lower()
            actual = sha256_file(p)
            require(want == actual, f"{sid}: {prefix}_sha256 mismatch", "schema")
            session[f"_{prefix}"] = p
        transcript_raw = session.get("transcript_path")
        require(isinstance(transcript_raw, str) and transcript_raw, f"{sid}: missing transcript_path", "schema")
        transcript = resolve_path(manifest_path.parent, transcript_raw)
        ensure_in_repo(transcript, f"{sid}:transcript")
        require(transcript.is_file(), f"{sid}: transcript not found: {transcript}", "schema")
        require(str(session.get("transcript_sha256", "")).lower() == sha256_file(transcript), f"{sid}: transcript_sha256 mismatch", "schema")
        session["_transcript"] = transcript
        usage = session.get("usage")
        require(isinstance(usage, dict), f"{sid}: usage must be an object", "schema")
        for key in EXPECTED_BUDGETS:
            require(isinstance(usage.get(key), int) and usage[key] >= 0, f"{sid}: usage.{key} must be a non-negative int", "schema")
        events = session.get("events")
        require(isinstance(events, list) and events, f"{sid}: events must be a non-empty array", "schema")
        product_events = 0
        versions = set()
        for event in events:
            require(isinstance(event, dict), f"{sid}: event must be an object", "schema")
            require(event.get("kind") in {"check", "run"}, f"{sid}: bad event kind", "schema")
            require(isinstance(event.get("version"), str), f"{sid}: event.version must be a string", "schema")
            require(isinstance(event.get("argv"), list) and all(isinstance(x, str) for x in event["argv"]), f"{sid}: event.argv must be a string array", "schema")
            require(isinstance(event.get("exit"), int), f"{sid}: event.exit must be an int", "schema")
            for key in ("stdout_sha256", "stderr_sha256"):
                require(isinstance(event.get(key), str), f"{sid}: event.{key} missing", "schema")
            product_events += 1
            versions.add(event["version"])
        require(usage["product_calls"] == product_events, f"{sid}: usage.product_calls does not match events", "schema")
        normalized.append(
            {
                "id": sid,
                "task": task,
                "condition": condition,
                "first_solution": session["_first_solution"],
                "final_solution": session["_final_solution"],
                "transcript": session["_transcript"],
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
    if isinstance(value, list):
        return "[" + ", ".join(lfz_literal(x) for x in value) + "]"
    if isinstance(value, dict):
        parts = []
        for key, item in value.items():
            if not isinstance(key, str) or not key.isidentifier():
                raise VerifyError(f"bad LFZ struct key in hidden probe: {key!r}", "hidden")
            parts.append(f"{key}: {lfz_literal(item)}")
        return "{" + ", ".join(parts) + "}"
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


def score_csv_cases(cases: list[dict], final_solution: Path, binary: Path, work_root: Path, oracle, timeout: float) -> tuple[list[dict], int]:
    results = []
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
                if not passed and (run["exit"] == 0 or run["stdout"] != b""):
                    field_misuse += 1
            else:
                expected_bytes = (canonical_json(expected["value"]) + "\n").encode("utf-8")
                passed = run["exit"] == 0 and run["stderr"] == b"" and run["stdout"] == expected_bytes
                reason = "expected exact business JSON + LF, exit 0, empty stderr"
            results.append(case_result(case, bool(passed), reason, None if passed else run))
        finally:
            shutil.rmtree(workdir, ignore_errors=True)
    return results, field_misuse


def score_function_cases(cases: list[dict], final_solution: Path, binary: Path, work_root: Path, oracle, task: str, public_csv: str, timeout: float) -> tuple[list[dict], int]:
    if not cases:
        return [], 0
    workdir = Path(tempfile.mkdtemp(dir=work_root, prefix=f"fn-{task}-"))
    marker = "__T30PROBE_" + secrets.token_hex(8) + "_"
    try:
        shutil.copyfile(HIDDEN_DIR / public_csv, workdir / "input.csv")
        probe_name = "probe_" + secrets.token_hex(8) + ".lfz"
        fn = oracle.TASK_SPECS[task]["function"]
        source = final_solution.read_bytes() + b"\n\n"
        lines = []
        for case in cases:
            lines.append(f"print({lfz_string(marker + str(case['id']) + '__')} + jsonStringify(attempt(() => {fn}({lfz_literal(case['rows'])}))))")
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
    workdir = Path(tempfile.mkdtemp(dir=work_root, prefix=f"first-{session['id']}-"))
    try:
        shutil.copyfile(session["first_solution"], workdir / "solution.lfz")
        shutil.copyfile(HIDDEN_DIR / str(public["csv"]), workdir / "input.csv")
        run = run_product(binary, workdir, "solution.lfz", timeout)
        ok = run["exit"] == 0 and run["stderr"] == b"" and run["stdout"] == expected_bytes
        return {
            "ok": bool(ok),
            "exit": run["exit"],
            "timeout": run["timeout"],
            "stdout_sha256": sha256_bytes(run["stdout"]),
            "stderr_sha256": sha256_bytes(run["stderr"]),
            "reason": "first sealed solution: exact public JSON + LF, exit 0, empty stderr",
        }
    finally:
        shutil.rmtree(workdir, ignore_errors=True)


def score_session(session: dict, binary: Path, work_root: Path, oracle, timeout: float) -> dict:
    task = session["task"]
    cases = [c for c in oracle.CASES if c["task"] == task]
    csv_cases = [c for c in cases if c["kind"] == "csv"]
    fn_cases = [c for c in cases if c["kind"] == "function"]
    csv_results, csv_field_misuse = score_csv_cases(csv_cases, session["final_solution"], binary, work_root, oracle, timeout)
    fn_results, fn_field_misuse = score_function_cases(
        fn_cases, session["final_solution"], binary, work_root, oracle, task, f"{task}_public.csv", timeout
    )
    first_run = score_first_run(session, binary, work_root, oracle, timeout)
    results = csv_results + fn_results
    passed = sum(1 for r in results if r["pass"])
    functional_ok = passed == len(results) and len(results) > 0
    usage = session["usage"]
    budget_ok = all(usage[k] <= EXPECTED_BUDGETS[k] for k in EXPECTED_BUDGETS)
    status = "PASS" if functional_ok and budget_ok else "FAIL"
    return {
        "id": session["id"],
        "task": task,
        "condition": session["condition"],
        "final_solution_sha256": sha256_file(session["final_solution"]),
        "first_solution_sha256": sha256_file(session["first_solution"]),
        "first_run": first_run,
        "functional": {
            "total": len(results),
            "passed": passed,
            "failed": len(results) - passed,
            "cases": results,
        },
        "field_misuse": {
            "count": csv_field_misuse + fn_field_misuse,
            "csv_rejections": csv_field_misuse,
            "function_rejections": fn_field_misuse,
        },
        "usage_from_manifest": usage,
        "product_calls_from_events": len(session["events"]),
        "debug_iterations_from_events": session["debug_iterations"],
        "budget_ok": budget_ok,
        "status": status,
        "warnings": [] if first_run["ok"] else ["first run failed; final functionality is scored separately"],
    }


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
        ],
    }
    return output, 0 if status == "PASS" else 1


def main() -> int:
    parser = argparse.ArgumentParser(description="T30 agent-evaluation scorer (hidden oracle)")
    parser.add_argument("--manifest")
    parser.add_argument("--binary")
    parser.add_argument("--work-root", default=str(DEFAULT_WORK_ROOT))
    parser.add_argument("--timeout", type=float, default=30.0)
    parser.add_argument("--self-check", action="store_true")
    args = parser.parse_args()
    if args.self_check:
        try:
            oracle = load_oracle()
            summary = oracle.self_check(HIDDEN_DIR)
            print(json.dumps(summary, ensure_ascii=False, sort_keys=True, separators=(",", ":")))
            return 0
        except Exception as exc:  # noqa: BLE001
            print(json.dumps({"status": "FAIL", "error": str(exc)}, ensure_ascii=False, sort_keys=True, separators=(",", ":")))
            return 2
    if not args.manifest or not args.binary:
        parser.error("--manifest and --binary are required unless --self-check is used")
    try:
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
    sys.exit(main())
