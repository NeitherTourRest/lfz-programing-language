#!/usr/bin/env python3
"""The only entry point a V2 student session may invoke.

It seals the first solution.lfz, runs the frozen dist/lfz.exe with fixed cwd,
records raw streams and a ledger, and enforces 6 product calls / 20 minutes.

Usage:
  python -B docs/validation/v2-agent-eval/student_wrapper.py \
    --session A-OLD --dir <student-dir> check solution.lfz
  python -B docs/validation/v2-agent-eval/student_wrapper.py \
    --session A-OLD --dir <student-dir> run solution.lfz -- input.csv
"""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

EVAL_DIR = Path(__file__).resolve().parent
REPO_ROOT = EVAL_DIR.parents[2]
EVAL_ROOT = REPO_ROOT / "Temp" / "V2-agent-eval"
HIDDEN_DIR = EVAL_DIR / "hidden-v2"
CANDIDATE = REPO_ROOT / "dist" / "lfz.exe"
EXPECTED_CANDIDATE_SHA = "7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39"
MAX_PRODUCT_CALLS = 6
WALL_SECONDS = 1200
AGENT_STEPS = 30
SESSIONS = {"A-OLD", "A-NEW", "B-OLD", "B-NEW"}


class WrapperError(Exception):
    pass


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def now_iso() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def write_json_atomic(path: Path, data: dict) -> None:
    tmp = path.with_suffix(path.suffix + ".tmp")
    tmp.write_text(json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    os.replace(tmp, path)


def usage() -> str:
    return (
        "usage: student_wrapper.py --session <A-OLD|A-NEW|B-OLD|B-NEW> --dir <student-dir> "
        "check solution.lfz | run solution.lfz -- <input.csv>"
    )


def parse_options(argv: list[str]) -> tuple[str | None, str | None, list[str]]:
    session = None
    student_dir = None
    rest: list[str] = []
    i = 0
    while i < len(argv):
        arg = argv[i]
        if arg in ("-h", "--help"):
            print(usage())
            raise SystemExit(0)
        if arg == "--session":
            if i + 1 >= len(argv):
                raise WrapperError("--session needs a value")
            session = argv[i + 1]
            i += 2
        elif arg.startswith("--session="):
            session = arg.split("=", 1)[1]
            i += 1
        elif arg == "--dir":
            if i + 1 >= len(argv):
                raise WrapperError("--dir needs a value")
            student_dir = argv[i + 1]
            i += 2
        elif arg.startswith("--dir="):
            student_dir = arg.split("=", 1)[1]
            i += 1
        else:
            rest = argv[i:]
            break
    return session, student_dir, rest


def validate_student_dir(raw: str) -> Path:
    path = Path(raw).resolve()
    if not path.is_dir():
        raise WrapperError(f"student dir is not a directory: {path}")
    try:
        path.relative_to(EVAL_ROOT)
    except ValueError as exc:
        raise WrapperError(f"student dir is outside {EVAL_ROOT}: {path}") from exc
    if path == EVAL_ROOT:
        raise WrapperError("student dir must not be the eval root")
    try:
        HIDDEN_DIR.relative_to(path)
    except ValueError:
        pass
    else:
        raise WrapperError("student dir must not contain the hidden oracle directory")
    try:
        path.relative_to(HIDDEN_DIR)
    except ValueError:
        pass
    else:
        raise WrapperError("student dir must not be inside hidden-v2/")
    return path


def parse_command(rest: list[str]) -> tuple[str, str, str | None]:
    if not rest:
        raise WrapperError("missing check/run command")
    for token in rest:
        if "lfz.exe" in token.lower() or "candidate" in token.lower():
            raise WrapperError("do not invoke the candidate directly; use this wrapper")
    kind = rest[0]
    if kind == "check":
        if len(rest) != 2:
            raise WrapperError("check usage: check solution.lfz")
        solution = rest[1]
        if solution != "solution.lfz":
            raise WrapperError("the only allowed solution path is solution.lfz")
        return kind, solution, None
    if kind == "run":
        if len(rest) != 4 or rest[2] != "--":
            raise WrapperError("run usage: run solution.lfz -- <input.csv>")
        solution = rest[1]
        input_path = rest[3]
        if solution != "solution.lfz":
            raise WrapperError("the only allowed solution path is solution.lfz")
        if not input_path:
            raise WrapperError("input path is empty")
        return kind, solution, input_path
    raise WrapperError(f"unknown command: {kind}")


def validate_input(student_dir: Path, raw: str) -> str:
    p = Path(raw)
    if p.is_absolute():
        raise WrapperError("input path must be relative to the student dir")
    if ".." in p.parts:
        raise WrapperError("input path must not contain '..'")
    resolved = (student_dir / p).resolve()
    try:
        resolved.relative_to(student_dir)
    except ValueError as exc:
        raise WrapperError("input path escapes the student dir") from exc
    if not resolved.is_file():
        raise WrapperError(f"input file not found: {raw}")
    return p.as_posix()


def new_ledger(session: str, student_dir: Path) -> dict:
    return {
        "schema_version": 2,
        "session": session,
        "student_dir": str(student_dir),
        "candidate": {"path": str(CANDIDATE), "sha256": EXPECTED_CANDIDATE_SHA},
        "limits": {"product_calls": MAX_PRODUCT_CALLS, "wall_seconds": WALL_SECONDS, "agent_steps": AGENT_STEPS},
        "started_at": now_iso(),
        "started_at_epoch": time.time(),
        "product_calls": 0,
        "sealed": None,
        "updated_at": now_iso(),
        "events": [],
        "rejects": [],
    }


def load_or_create_ledger(path: Path, session: str, student_dir: Path) -> dict:
    if not path.exists():
        ledger = new_ledger(session, student_dir)
        write_json_atomic(path, ledger)
        return ledger
    try:
        data = json.loads(path.read_text(encoding="utf-8-sig"))
    except Exception as exc:  # noqa: BLE001
        raise WrapperError(f"ledger is not valid JSON: {exc}") from exc
    if not isinstance(data, dict):
        raise WrapperError("ledger root must be an object")
    data.setdefault("events", [])
    if not isinstance(data["events"], list):
        raise WrapperError("ledger.events must be an array")
    data.setdefault("rejects", [])
    if not isinstance(data["rejects"], list):
        raise WrapperError("ledger.rejects must be an array")
    data.setdefault("product_calls", 0)
    if "started_at_epoch" not in data:
        data["started_at_epoch"] = time.time()
        data.setdefault("started_at", now_iso())
    return data


def append_reject(ledger: dict, ledger_path: Path, reason: str, requested: list[str]) -> None:
    seq = len(ledger["rejects"]) + 1
    event = {
        "seq": seq,
        "at": now_iso(),
        "kind": "reject",
        "accepted": False,
        "requested": requested,
        "reason": reason,
        "product_calls": ledger.get("product_calls", 0),
    }
    ledger["rejects"].append(event)
    ledger["updated_at"] = now_iso()
    write_json_atomic(ledger_path, ledger)
    print(f"wrapper: rejected: {reason}", file=sys.stderr)
    print("wrapper: " + json.dumps({"seq": seq, "accepted": False, "reason": reason}, ensure_ascii=False, sort_keys=True), file=sys.stderr)


def check_candidate() -> None:
    if not CANDIDATE.is_file():
        raise WrapperError(f"candidate not found: {CANDIDATE}")
    actual = sha256_file(CANDIDATE)
    if actual.lower() != EXPECTED_CANDIDATE_SHA.lower():
        raise WrapperError(f"candidate SHA mismatch: {actual}")


def ensure_sealed(student_dir: Path, solution: Path, ledger: dict, ledger_path: Path) -> tuple[str, bool, str]:
    student_dir = student_dir.resolve()
    if not solution.is_file():
        raise WrapperError("solution.lfz not found")
    try:
        solution.resolve().relative_to(student_dir)
    except ValueError as exc:
        raise WrapperError("solution.lfz escapes the student dir") from exc
    sealed_dir = student_dir / "sealed"
    sealed_dir.mkdir(parents=True, exist_ok=True)
    try:
        sealed_dir.resolve().relative_to(student_dir)
    except ValueError as exc:
        raise WrapperError("sealed/ escapes the student dir") from exc
    sealed = sealed_dir / "first.lfz"
    if sealed.is_symlink():
        try:
            sealed.resolve().relative_to(student_dir)
        except ValueError as exc:
            raise WrapperError("sealed/first.lfz escapes the student dir") from exc
    if sealed.exists():
        try:
            sealed.resolve().relative_to(student_dir)
        except ValueError as exc:
            raise WrapperError("sealed/first.lfz escapes the student dir") from exc
        sealed_sha = sha256_file(sealed)
        recorded = ledger.get("sealed") or {}
        if recorded.get("sha256") and str(recorded["sha256"]).lower() != sealed_sha:
            raise WrapperError("sealed/first.lfz was modified after sealing")
        if not recorded:
            ledger["sealed"] = {"path": "sealed/first.lfz", "sha256": sealed_sha, "bytes": sealed.stat().st_size, "at": now_iso()}
        return "sealed/first.lfz", False, sealed_sha
    data = solution.read_bytes()
    sealed.write_bytes(data)
    try:
        sealed.resolve().relative_to(student_dir)
    except ValueError as exc:
        raise WrapperError("sealed/first.lfz escapes the student dir") from exc
    sealed_sha = sha256_file(sealed)
    ledger["sealed"] = {"path": "sealed/first.lfz", "sha256": sealed_sha, "bytes": len(data), "at": now_iso()}
    return "sealed/first.lfz", True, sealed_sha


def write_event_streams(events_dir: Path, seq: int, stdout: bytes, stderr: bytes) -> tuple[str, str]:
    events_dir.mkdir(parents=True, exist_ok=True)
    stdout_name = f"events/{seq:04d}.stdout.bin"
    stderr_name = f"events/{seq:04d}.stderr.bin"
    (events_dir / f"{seq:04d}.stdout.bin").write_bytes(stdout)
    (events_dir / f"{seq:04d}.stderr.bin").write_bytes(stderr)
    return stdout_name, stderr_name


def run_command(
    ledger: dict,
    ledger_path: Path,
    student_dir: Path,
    kind: str,
    input_rel: str | None,
    requested: list[str],
) -> int:
    solution = student_dir / "solution.lfz"
    if not solution.is_file():
        append_reject(ledger, ledger_path, "solution.lfz not found", requested)
        return 2
    product_calls = int(ledger.get("product_calls", 0))
    if product_calls >= MAX_PRODUCT_CALLS:
        append_reject(ledger, ledger_path, "product call limit reached (6)", requested)
        return 2
    elapsed = time.time() - float(ledger.get("started_at_epoch", time.time()))
    if elapsed >= WALL_SECONDS:
        append_reject(ledger, ledger_path, "wall clock limit reached (1200s)", requested)
        return 2
    remaining = WALL_SECONDS - elapsed
    if remaining < 0.1:
        append_reject(ledger, ledger_path, "wall clock has no usable time left", requested)
        return 2
    try:
        script_rel, sealed_created, sealed_sha = ensure_sealed(student_dir, solution, ledger, ledger_path)
    except WrapperError as exc:
        append_reject(ledger, ledger_path, str(exc), requested)
        return 2

    has_run = any(e.get("kind") == "run" for e in ledger["events"])
    has_product = bool(ledger["events"])
    if kind == "check":
        use_sealed = not has_product
    else:
        use_sealed = not has_run
    script_to_run = "sealed/first.lfz" if use_sealed else "solution.lfz"
    candidate_argv = [str(CANDIDATE), kind, script_to_run]
    if kind == "run" and input_rel is not None:
        candidate_argv += ["--", input_rel]

    started = time.time()
    stdout = b""
    stderr = b""
    timed_out = False
    exit_code: int | None = None
    try:
        cp = subprocess.run(
            candidate_argv,
            cwd=student_dir,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=remaining,
        )
        stdout, stderr, exit_code = cp.stdout, cp.stderr, cp.returncode
    except subprocess.TimeoutExpired as exc:
        stdout = exc.stdout or b""
        stderr = exc.stderr or b""
        timed_out = True
        exit_code = 124
    except OSError as exc:
        append_reject(ledger, ledger_path, f"failed to start candidate: {exc}", requested)
        return 2
    duration = time.time() - started
    seq = len(ledger["events"]) + 1
    stdout_file, stderr_file = write_event_streams(student_dir / "events", seq, stdout, stderr)
    product_calls_after = product_calls + 1
    ledger["product_calls"] = product_calls_after
    event = {
        "seq": seq,
        "at": now_iso(),
        "kind": kind,
        "accepted": True,
        "requested": requested,
        "candidate_argv": candidate_argv,
        "script": script_to_run,
        "input": input_rel,
        "sealed": script_to_run.startswith("sealed/"),
        "sealed_created_now": sealed_created,
        "sealed_sha256": sealed_sha,
        "solution_sha256": sha256_file(solution),
        "exit": exit_code,
        "timeout": timed_out,
        "duration_seconds": round(duration, 6),
        "stdout_file": stdout_file,
        "stderr_file": stderr_file,
        "stdout_sha256": sha256_bytes(stdout),
        "stderr_sha256": sha256_bytes(stderr),
        "stdout_bytes": len(stdout),
        "stderr_bytes": len(stderr),
        "product_calls_before": product_calls,
        "product_calls_after": product_calls_after,
        "wall_elapsed_seconds": round(time.time() - float(ledger["started_at_epoch"]), 6),
    }
    ledger["events"].append(event)
    ledger["updated_at"] = now_iso()
    write_json_atomic(ledger_path, ledger)

    if stdout:
        sys.stdout.buffer.write(stdout)
        sys.stdout.buffer.flush()
    if stderr:
        sys.stderr.buffer.write(stderr)
        sys.stderr.buffer.flush()
    summary = {
        "seq": seq,
        "kind": kind,
        "accepted": True,
        "exit": exit_code,
        "timeout": timed_out,
        "sealed": event["sealed"],
        "product_calls": product_calls_after,
        "wall_remaining_seconds": round(max(0.0, WALL_SECONDS - event["wall_elapsed_seconds"]), 1),
        "ledger": str(ledger_path.relative_to(student_dir)),
    }
    print("wrapper: " + json.dumps(summary, ensure_ascii=False, sort_keys=True), file=sys.stderr)
    if timed_out:
        return 124
    return exit_code if isinstance(exit_code, int) and exit_code >= 0 else 2


def main() -> int:
    try:
        session, raw_dir, rest = parse_options(sys.argv[1:])
        if not session or not raw_dir:
            raise WrapperError(usage())
        if session not in SESSIONS:
            raise WrapperError(f"unknown session: {session}")
        student_dir = validate_student_dir(raw_dir)
        ledger_path = student_dir / "ledger.json"
        ledger = load_or_create_ledger(ledger_path, session, student_dir)
        if ledger.get("session") != session:
            append_reject(ledger, ledger_path, f"session mismatch: ledger={ledger.get('session')} requested={session}", rest)
            return 2
        try:
            check_candidate()
            kind, _solution, input_raw = parse_command(rest)
            input_rel = validate_input(student_dir, input_raw) if input_raw is not None else None
        except WrapperError as exc:
            append_reject(ledger, ledger_path, str(exc), rest)
            return 2
        return run_command(ledger, ledger_path, student_dir, kind, input_rel, rest)
    except WrapperError as exc:
        print(f"wrapper: rejected: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
