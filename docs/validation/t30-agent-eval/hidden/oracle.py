#!/usr/bin/env python3
"""Deterministic hidden oracle for the T30 agent evaluation.

HIDDEN MATERIAL: never copy this file or its expected values into student
materials. It is used only by verify.py and by independent scoring.
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import json
import re
import sys
from pathlib import Path

I64_MIN = -(2**63)
I64_MAX = 2**63 - 1

TASK_SPECS = {
    "A": {
        "function": "summarizePaid",
        "filter_field": "status",
        "match_value": "paid",
        "value_field": "amount",
    },
    "B": {
        "function": "summarizeShipped",
        "filter_field": "fulfillment",
        "match_value": "shipped",
        "value_field": "units",
    },
}


class FieldMisuse(Exception):
    """The student result cannot satisfy the TASKS field/type contract."""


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
        raise FieldMisuse("missing_header")
    header = rows[0]
    if any(h == "" for h in header):
        raise FieldMisuse("empty_header")
    if len(set(header)) != len(header):
        raise FieldMisuse("duplicate_header")
    out: list[dict[str, str]] = []
    for row in rows[1:]:
        if len(row) != len(header):
            raise FieldMisuse("width")
        out.append(dict(zip(header, row)))
    return out


def parse_i64(text: object) -> int:
    if not isinstance(text, str):
        raise FieldMisuse("value_type")
    s = text.strip()
    if not re.fullmatch(r"[+-]?[0-9]+", s):
        raise FieldMisuse("not_integer")
    n = int(s, 10)
    if n < I64_MIN or n > I64_MAX:
        raise FieldMisuse("i64_range")
    return n


def summarize(rows: object, spec: dict[str, str]) -> dict[str, int]:
    if not isinstance(rows, list):
        raise FieldMisuse("rows_not_array")
    ff = spec["filter_field"]
    vf = spec["value_field"]
    match = spec["match_value"]
    count = 0
    total = 0
    for row in rows:
        if not isinstance(row, dict):
            raise FieldMisuse("row_not_struct")
        for field in (ff, vf):
            if field not in row:
                raise FieldMisuse(f"missing:{field}")
            if not isinstance(row[field], str):
                raise FieldMisuse(f"type:{field}")
        if row[ff] == match:
            value = parse_i64(row[vf])
            new_total = total + value
            if new_total < I64_MIN or new_total > I64_MAX:
                raise FieldMisuse("sum_overflow")
            total = new_total
            count += 1
    return {"count": count, "total": total}


# CSV cases: hidden files under this directory.
CASES: list[dict[str, object]] = [
    {"id": "A_public", "task": "A", "kind": "csv", "csv": "A_public.csv"},
    {"id": "A_empty", "task": "A", "kind": "csv", "csv": "A_empty.csv"},
    {"id": "A_extra", "task": "A", "kind": "csv", "csv": "A_extra.csv"},
    {"id": "A_i64", "task": "A", "kind": "csv", "csv": "A_i64.csv"},
    {"id": "A_missing", "task": "A", "kind": "csv", "csv": "A_missing.csv", "expect_reject": True},
    {"id": "A_nonmatch_bad", "task": "A", "kind": "csv", "csv": "A_nonmatch_bad.csv"},
    {"id": "A_negative", "task": "A", "kind": "csv", "csv": "A_negative.csv"},
    {"id": "A_empty_filter", "task": "A", "kind": "csv", "csv": "A_empty_filter.csv"},
    {"id": "A_match_bad", "task": "A", "kind": "csv", "csv": "A_match_bad.csv", "expect_reject": True},
    {"id": "A_sum_overflow", "task": "A", "kind": "csv", "csv": "A_sum_overflow.csv", "expect_reject": True},
    {"id": "B_public", "task": "B", "kind": "csv", "csv": "B_public.csv"},
    {"id": "B_empty", "task": "B", "kind": "csv", "csv": "B_empty.csv"},
    {"id": "B_extra", "task": "B", "kind": "csv", "csv": "B_extra.csv"},
    {"id": "B_i64", "task": "B", "kind": "csv", "csv": "B_i64.csv"},
    {"id": "B_missing", "task": "B", "kind": "csv", "csv": "B_missing.csv", "expect_reject": True},
    {"id": "B_nonmatch_bad", "task": "B", "kind": "csv", "csv": "B_nonmatch_bad.csv"},
    {"id": "B_negative", "task": "B", "kind": "csv", "csv": "B_negative.csv"},
    {"id": "B_empty_filter", "task": "B", "kind": "csv", "csv": "B_empty_filter.csv"},
    {"id": "B_match_bad", "task": "B", "kind": "csv", "csv": "B_match_bad.csv", "expect_reject": True},
    {"id": "B_sum_overflow", "task": "B", "kind": "csv", "csv": "B_sum_overflow.csv", "expect_reject": True},
    # Function-level probes: synthetic values are injected after the student
    # program; CSV values alone cannot create non-string fields.
    {"id": "A_fn_empty", "task": "A", "kind": "function", "rows": []},
    {"id": "A_fn_extra", "task": "A", "kind": "function", "rows": [{"status": "paid", "amount": "2", "note": "x"}]},
    {"id": "A_fn_missing_field", "task": "A", "kind": "function", "rows": [{"status": "paid"}], "expect_reject": True},
    {"id": "A_fn_filter_type", "task": "A", "kind": "function", "rows": [{"status": 5, "amount": "1"}], "expect_reject": True},
    {"id": "A_fn_value_type", "task": "A", "kind": "function", "rows": [{"status": "paid", "amount": 12}], "expect_reject": True},
    {"id": "A_fn_row_not_struct", "task": "A", "kind": "function", "rows": ["not-a-row"], "expect_reject": True},
    {"id": "A_fn_match_bad_int", "task": "A", "kind": "function", "rows": [{"status": "paid", "amount": "1.5"}], "expect_reject": True},
    {"id": "A_fn_nonmatch_bad_int", "task": "A", "kind": "function", "rows": [{"status": "void", "amount": "bad"}]},
    {"id": "A_fn_empty_filter", "task": "A", "kind": "function", "rows": [{"status": "", "amount": "5"}]},
    {"id": "A_fn_zero_negative", "task": "A", "kind": "function", "rows": [{"status": "paid", "amount": "0"}, {"status": "paid", "amount": "-3"}]},
    {"id": "A_fn_missing_both", "task": "A", "kind": "function", "rows": [{"other": "x"}], "expect_reject": True},
    {"id": "B_fn_empty", "task": "B", "kind": "function", "rows": []},
    {"id": "B_fn_extra", "task": "B", "kind": "function", "rows": [{"fulfillment": "shipped", "units": "2", "note": "x"}]},
    {"id": "B_fn_missing_field", "task": "B", "kind": "function", "rows": [{"fulfillment": "shipped"}], "expect_reject": True},
    {"id": "B_fn_filter_type", "task": "B", "kind": "function", "rows": [{"fulfillment": 5, "units": "1"}], "expect_reject": True},
    {"id": "B_fn_value_type", "task": "B", "kind": "function", "rows": [{"fulfillment": "shipped", "units": 12}], "expect_reject": True},
    {"id": "B_fn_row_not_struct", "task": "B", "kind": "function", "rows": ["not-a-row"], "expect_reject": True},
    {"id": "B_fn_match_bad_int", "task": "B", "kind": "function", "rows": [{"fulfillment": "shipped", "units": "1.5"}], "expect_reject": True},
    {"id": "B_fn_nonmatch_bad_int", "task": "B", "kind": "function", "rows": [{"fulfillment": "cancelled", "units": "bad"}]},
    {"id": "B_fn_empty_filter", "task": "B", "kind": "function", "rows": [{"fulfillment": "", "units": "5"}]},
    {"id": "B_fn_zero_negative", "task": "B", "kind": "function", "rows": [{"fulfillment": "shipped", "units": "0"}, {"fulfillment": "shipped", "units": "-3"}]},
    {"id": "B_fn_missing_both", "task": "B", "kind": "function", "rows": [{"other": "x"}], "expect_reject": True},
]


def compute_case(case: dict[str, object], hidden_dir: Path) -> dict[str, object]:
    spec = TASK_SPECS[str(case["task"])]
    if case["kind"] == "csv":
        rows = parse_csv(hidden_dir / str(case["csv"]))
    elif case["kind"] == "function":
        rows = case["rows"]
    else:
        raise ValueError(f"unknown case kind: {case['kind']}")
    if case.get("expect_reject"):
        try:
            summarize(rows, spec)
        except FieldMisuse as exc:
            return {"reject": True, "reason": str(exc)}
        raise AssertionError(f"{case['id']} expected reject but summarized normally")
    return {"reject": False, "value": summarize(rows, spec)}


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
    parser = argparse.ArgumentParser(description="T30 hidden oracle (do not expose to students)")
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
    sys.exit(main())
