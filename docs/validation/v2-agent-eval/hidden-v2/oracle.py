#!/usr/bin/env python3
"""Deterministic hidden oracle for the V2 agent evaluation.

HIDDEN MATERIAL: never copy this file or its expected values into student
materials. It is used only by verify.py and by independent scoring.
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import json
from pathlib import Path

TASK_SPECS = {
    "A": {
        "function": "nextOrderState",
        "summary": "summarizeOrders",
        "states": ("pending", "paid", "shipped", "cancelled"),
        "events": ("pay", "ship", "cancel"),
        "target": "shipped",
        "transitions": {
            ("pending", "pay"): "paid",
            ("paid", "ship"): "shipped",
            ("pending", "cancel"): "cancelled",
            ("paid", "cancel"): "cancelled",
        },
    },
    "B": {
        "function": "nextTicketState",
        "summary": "summarizeTickets",
        "states": ("open", "assigned", "closed", "cancelled"),
        "events": ("assign", "resolve", "cancel"),
        "target": "closed",
        "transitions": {
            ("open", "assign"): "assigned",
            ("assigned", "resolve"): "closed",
            ("open", "cancel"): "cancelled",
            ("assigned", "cancel"): "cancelled",
        },
    },
}


class StateMachineError(Exception):
    """The input cannot satisfy the V2 state-machine contract."""


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def parse_csv(path: Path) -> list[dict[str, str]]:
    """Strict-enough parser for the simple hidden CSV fixtures.

    Hidden fixtures intentionally contain no quoting, no blank lines and no
    BOM, so the standard csv reader is unambiguous. Header-only is allowed.
    """
    with open(path, "r", encoding="utf-8", newline="") as f:
        rows = list(csv.reader(f))
    if not rows:
        raise StateMachineError("missing_header")
    header = rows[0]
    if any(h == "" for h in header):
        raise StateMachineError("empty_header")
    if len(set(header)) != len(header):
        raise StateMachineError("duplicate_header")
    out: list[dict[str, str]] = []
    for row in rows[1:]:
        if len(row) != len(header):
            raise StateMachineError("width")
        out.append(dict(zip(header, row)))
    return out


def transition(state: object, event: object, strict: object, spec: dict[str, object]) -> str:
    if not isinstance(state, str) or state not in spec["states"]:
        raise StateMachineError("invalid_state")
    if not isinstance(event, str):
        raise StateMachineError("event_not_string")
    if not isinstance(strict, bool):
        raise StateMachineError("strict_not_bool")
    if event not in spec["events"]:
        if strict:
            raise StateMachineError("unknown_event")
        return state
    nxt = spec["transitions"].get((state, event))
    if nxt is None:
        if strict:
            raise StateMachineError("illegal_transition")
        return state
    return nxt


def summarize(rows: object, spec: dict[str, object]) -> dict[str, int]:
    if not isinstance(rows, list):
        raise StateMachineError("rows_not_array")
    accepted = 0
    target = 0
    for row in rows:
        if not isinstance(row, dict):
            raise StateMachineError("row_not_struct")
        for field in ("state", "event"):
            if field not in row:
                raise StateMachineError(f"missing:{field}")
            if not isinstance(row[field], str):
                raise StateMachineError(f"type:{field}")
        nxt = transition(row["state"], row["event"], True, spec)
        accepted += 1
        if nxt == spec["target"]:
            target += 1
    return {"accepted": accepted, spec["target"]: target}


CASES: list[dict[str, object]] = [
    # Task A: 6 CSV + 6 function probes.
    {"id": "A_public", "task": "A", "kind": "csv", "csv": "A_public.csv"},
    {"id": "A_empty", "task": "A", "kind": "csv", "csv": "A_empty.csv"},
    {"id": "A_valid_all", "task": "A", "kind": "csv", "csv": "A_valid_all.csv"},
    {"id": "A_illegal", "task": "A", "kind": "csv", "csv": "A_illegal.csv", "expect_reject": True},
    {"id": "A_missing", "task": "A", "kind": "csv", "csv": "A_missing.csv", "expect_reject": True},
    {"id": "A_unknown", "task": "A", "kind": "csv", "csv": "A_unknown.csv", "expect_reject": True},
    {"id": "A_fn_valid", "task": "A", "kind": "function", "args": ["pending", "pay", True]},
    {"id": "A_fn_wrong_type", "task": "A", "kind": "function", "args": ["pending", 5, True], "expect_reject": True},
    {"id": "A_fn_invalid_state", "task": "A", "kind": "function", "args": ["lost", "pay", True], "expect_reject": True},
    {"id": "A_fn_illegal", "task": "A", "kind": "function", "args": ["pending", "ship", True], "expect_reject": True},
    {"id": "A_fn_unknown_strict", "task": "A", "kind": "function", "args": ["pending", "refund", True], "expect_reject": True},
    {"id": "A_fn_unknown_lenient", "task": "A", "kind": "function", "args": ["pending", "refund", False]},
    # Task B: structurally isomorphic.
    {"id": "B_public", "task": "B", "kind": "csv", "csv": "B_public.csv"},
    {"id": "B_empty", "task": "B", "kind": "csv", "csv": "B_empty.csv"},
    {"id": "B_valid_all", "task": "B", "kind": "csv", "csv": "B_valid_all.csv"},
    {"id": "B_illegal", "task": "B", "kind": "csv", "csv": "B_illegal.csv", "expect_reject": True},
    {"id": "B_missing", "task": "B", "kind": "csv", "csv": "B_missing.csv", "expect_reject": True},
    {"id": "B_unknown", "task": "B", "kind": "csv", "csv": "B_unknown.csv", "expect_reject": True},
    {"id": "B_fn_valid", "task": "B", "kind": "function", "args": ["open", "assign", True]},
    {"id": "B_fn_wrong_type", "task": "B", "kind": "function", "args": ["open", 5, True], "expect_reject": True},
    {"id": "B_fn_invalid_state", "task": "B", "kind": "function", "args": ["lost", "assign", True], "expect_reject": True},
    {"id": "B_fn_illegal", "task": "B", "kind": "function", "args": ["open", "resolve", True], "expect_reject": True},
    {"id": "B_fn_unknown_strict", "task": "B", "kind": "function", "args": ["open", "reopen", True], "expect_reject": True},
    {"id": "B_fn_unknown_lenient", "task": "B", "kind": "function", "args": ["open", "reopen", False]},
]


def compute_case(case: dict[str, object], hidden_dir: Path) -> dict[str, object]:
    spec = TASK_SPECS[str(case["task"])]
    if case["kind"] == "csv":
        rows = parse_csv(hidden_dir / str(case["csv"]))
        if case.get("expect_reject"):
            try:
                summarize(rows, spec)
            except StateMachineError as exc:
                return {"reject": True, "reason": str(exc)}
            raise AssertionError(f"{case['id']} expected reject but summarized normally")
        return {"reject": False, "value": summarize(rows, spec)}
    if case["kind"] == "function":
        args = case["args"]
        if not isinstance(args, list) or len(args) != 3:
            raise AssertionError(f"{case['id']} function args must be [state, event, strict]")
        if case.get("expect_reject"):
            try:
                transition(args[0], args[1], args[2], spec)
            except StateMachineError as exc:
                return {"reject": True, "reason": str(exc)}
            raise AssertionError(f"{case['id']} expected reject but transitioned normally")
        return {"reject": False, "value": transition(args[0], args[1], args[2], spec)}
    raise ValueError(f"unknown case kind: {case['kind']}")


def verify_hidden_hashes(hidden_dir: Path) -> str:
    manifest = hidden_dir / "HIDDEN.sha256"
    if not manifest.is_file():
        raise AssertionError(f"missing {manifest}")
    expected: dict[str, str] = {}
    for line in manifest.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line:
            continue
        parts = line.split(None, 1)
        if len(parts) != 2:
            raise AssertionError(f"bad HIDDEN.sha256 line: {line!r}")
        expected[parts[1].strip()] = parts[0].lower()
    actual = {p.name for p in hidden_dir.iterdir() if p.is_file() and p.name != "HIDDEN.sha256"}
    if set(expected) != actual:
        missing = sorted(actual - set(expected))
        extra = sorted(set(expected) - actual)
        raise AssertionError(f"HIDDEN.sha256 file set mismatch; missing={missing} extra={extra}")
    for name, want in expected.items():
        got = sha256_file(hidden_dir / name)
        if got != want:
            raise AssertionError(f"hidden hash mismatch: {name}")
    return sha256_file(manifest)


def self_check(hidden_dir: Path) -> dict[str, object]:
    hidden_manifest_sha = verify_hidden_hashes(hidden_dir)
    ids = [str(c["id"]) for c in CASES]
    if len(ids) != len(set(ids)):
        raise AssertionError("duplicate case id")
    for case in CASES:
        compute_case(case, hidden_dir)
    return {
        "status": "PASS",
        "cases": len(CASES),
        "csv_cases": sum(1 for c in CASES if c["kind"] == "csv"),
        "function_cases": sum(1 for c in CASES if c["kind"] == "function"),
        "tasks": sorted(TASK_SPECS),
        "hidden_sha256": hidden_manifest_sha,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="V2 hidden oracle (do not expose to students)")
    parser.add_argument("--self-check", action="store_true")
    args = parser.parse_args()
    hidden_dir = Path(__file__).resolve().parent
    try:
        if args.self_check:
            print(json.dumps(self_check(hidden_dir), ensure_ascii=False, sort_keys=True, separators=(",", ":")))
            return 0
        parser.error("use --self-check; scoring is performed by verify.py")
    except Exception as exc:  # noqa: BLE001 - report a clean failure
        print(json.dumps({"status": "FAIL", "error": str(exc)}, ensure_ascii=False, sort_keys=True, separators=(",", ":")))
        return 2
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
