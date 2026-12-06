#!/usr/bin/env python3
"""Write the V2 pre-dispatch freeze receipt (team-lead / lead only).

This does NOT create a scoring manifest, does NOT run students or LFZ, and does
NOT emit a PASS. It only records current file hashes, fixed budgets/model and
null seed/order placeholders for the lead to inspect before dispatch.

Usage:
  python -B docs/validation/v2-agent-eval/prepare_eval.py \
    --out docs/validation/v2-agent-eval/freeze-receipt-v2.json
  # optional, after the lead draws: --seed <text> --order '["s1","s2","s3","s4"]'
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from datetime import datetime, timezone
from pathlib import Path

EVAL_DIR = Path(__file__).resolve().parent
REPO_ROOT = EVAL_DIR.parents[2]
CANDIDATE = REPO_ROOT / "dist" / "lfz.exe"
EXPECTED_CANDIDATE_SHA = "7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39"
MODEL = "deepseek/deepseek-flash"
BUDGETS = {
    "wall_seconds": 1200,
    "total_tokens": 32000,
    "output_tokens": 6000,
    "tool_calls": 12,
    "product_calls": 6,
    "agent_steps": 30,
}
SESSIONS = {"A-OLD", "A-NEW", "B-OLD", "B-NEW"}
FILES = {
    "old_skill": EVAL_DIR / "guides" / "OLD" / "SKILL.md",
    "new_skill": EVAL_DIR / "guides" / "NEW" / "SKILL.md",
    "addendum": EVAL_DIR / "GUIDE-ADDENDUM-v2.md",
    "tasks": EVAL_DIR / "TASKS-v2.md",
    "protocol": EVAL_DIR / "PROTOCOL-v2.md",
    "dispatch": EVAL_DIR / "DISPATCH-v2.md",
    "plan": EVAL_DIR / "PLAN.md",
    "verify": EVAL_DIR / "verify.py",
    "student_wrapper": EVAL_DIR / "student_wrapper.py",
    "hidden_oracle": EVAL_DIR / "hidden-v2" / "oracle.py",
    "hidden_manifest": EVAL_DIR / "hidden-v2" / "HIDDEN.sha256",
}


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def hidden_entries(hidden_dir: Path) -> dict[str, str]:
    manifest = hidden_dir / "HIDDEN.sha256"
    if not manifest.is_file():
        raise ValueError(f"missing {manifest}")
    entries: dict[str, str] = {}
    for line in manifest.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line:
            continue
        parts = line.split(None, 1)
        if len(parts) != 2:
            raise ValueError(f"bad HIDDEN.sha256 line: {line!r}")
        name, digest = parts[1].strip(), parts[0].lower()
        if Path(name).name != name:
            raise ValueError(f"bad hidden filename: {name}")
        if not (hidden_dir / name).is_file():
            raise ValueError(f"missing hidden file: {name}")
        if sha256_file(hidden_dir / name) != digest:
            raise ValueError(f"hidden hash mismatch: {name}")
        entries[name] = digest
    return entries


def main() -> int:
    parser = argparse.ArgumentParser(description="V2 freeze receipt writer (lead only; no LFZ/students)")
    parser.add_argument("--out")
    parser.add_argument("--seed", default=None)
    parser.add_argument("--order", default=None, help="JSON array of session ids; omitted means NOT_DRAWN")
    parser.add_argument("--check", action="store_true", help="validate files/hidden/order without writing a receipt")
    args = parser.parse_args()
    try:
        if not CANDIDATE.is_file():
            raise ValueError(f"candidate not found: {CANDIDATE}")
        candidate_sha = sha256_file(CANDIDATE)
        if candidate_sha.lower() != EXPECTED_CANDIDATE_SHA.lower():
            raise ValueError(f"candidate SHA mismatch: {candidate_sha}")
        files = {}
        for key, path in FILES.items():
            if not path.is_file():
                raise ValueError(f"missing file: {path}")
            files[key] = {"path": str(path.relative_to(REPO_ROOT)), "bytes": path.stat().st_size, "sha256": sha256_file(path)}
        entries = hidden_entries(EVAL_DIR / "hidden-v2")
        order = json.loads(args.order) if args.order else None
        if order is not None:
            if not isinstance(order, list) or len(order) != 4 or not all(isinstance(x, str) for x in order):
                raise ValueError("--order must be a JSON array of four session ids")
            if set(order) != SESSIONS:
                raise ValueError("--order must be a permutation of A-OLD/A-NEW/B-OLD/B-NEW")
        if args.check:
            print(json.dumps({"status": "CHECK_OK", "candidate_sha256": candidate_sha, "files": len(files), "hidden_files": len(entries), "out": None}, ensure_ascii=False, sort_keys=True))
            return 0
        receipt = {
            "schema_version": 2,
            "status": "PREPARED_NOT_FROZEN",
            "created_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
            "model": MODEL,
            "budgets": BUDGETS,
            "candidate": {"path": str(CANDIDATE.relative_to(REPO_ROOT)), "bytes": CANDIDATE.stat().st_size, "sha256": candidate_sha},
            "files": files,
            "hidden": {
                "dir": "docs/validation/v2-agent-eval/hidden-v2",
                "oracle_sha256": files["hidden_oracle"]["sha256"],
                "hidden_sha256": files["hidden_manifest"]["sha256"],
                "files": entries,
                "cases": 24,
                "csv_cases": 12,
                "function_cases": 12,
            },
            "seed": args.seed,
            "order": order,
            "order_status": "NOT_DRAWN" if order is None else "PROVIDED",
            "students_run": 0,
            "lfz_runs": 0,
            "scores": None,
            "v2_agent_eval": "NOT_RUN",
            "notes": [
                "This is a receipt, not a scoring manifest and not a PASS.",
                "Lead must review, draw seed/order, and create the separate scoring manifest.",
                "No students or LFZ were run by this script.",
            ],
        }
        text = json.dumps(receipt, ensure_ascii=False, indent=2, sort_keys=True) + "\n"
        if args.out:
            out = Path(args.out)
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_text(text, encoding="utf-8")
        print(json.dumps({"status": receipt["status"], "candidate_sha256": candidate_sha, "files": len(files), "hidden_files": len(entries), "out": args.out}, ensure_ascii=False, sort_keys=True))
        return 0
    except Exception as exc:  # noqa: BLE001
        print(json.dumps({"status": "FAIL", "error": str(exc)}, ensure_ascii=False, sort_keys=True))
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
