#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""R-144 independent resource witness for the T30 CSV builtins.

Interface (R-144):
    python -B docs/reports/T30-independent-evidence/verify_resources.py \
        --binary Temp/T30/functional-candidate-02/lfz.exe

What it does (all results are produced by *this* script, never by an author
harness):
  1. Verifies the candidate binary path / byte length / SHA-256 against the
     expected identity (default: functional-candidate-02).
  2. Verifies every ``sources[]`` entry of the candidate's
     ``source-manifest.json`` hash-matches the *current* project source, so the
     cached Rust tests really compile from the same source that produced the
     candidate. (Full match, not a spot check.)
  3. Locates the in-project real Rust toolchain (1.90.0, writable cache/logs
     are confined to ``Temp/T30-resource-witness/``), then compiles and runs the
     ``t30_csv_builtin_tests`` suite (14 tests: functional guards + the 6
     runtime-resource tests: mid-file cancel, final-object internal cancel,
     pre-construction negative control, deadline, cancel-priority, Windows live
     release). Parses raw output: any 0-test / compile error / failed assertion
     makes the script exit non-zero. Never an empty PASS.
  4. Optional discriminative check (default on): in a Temp-only copy of the
     source it deletes the internal poll inside
     ``StructObj::try_from_fields_with_poll`` and asserts the internal-construction
     cancel test then FAILS (proving the shipped test really catches a missing
     internal poll). The negative control must still pass on the mutant.
     ``--skip-mutation`` skips this and records it as skipped (never claimed as
     done).

Exit codes: 0 = PASS, 2 = verification failure, 3 = missing file / cannot verify.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

# --------------------------------------------------------------------------
# Fixed identities / required tests
# --------------------------------------------------------------------------
DEFAULT_EXPECTED_SHA = "E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194"
DEFAULT_EXPECTED_BYTES = 1209344
EXPECTED_TOOLCHAIN = "1.90.0-x86_64-pc-windows-msvc"
TEST_FILTER = "t30_csv_builtin_tests"

# The six runtime-resource tests (05D resource supplement). The Windows live
# release test is cfg(windows); it is only required on nt.
RESOURCE_TESTS = [
    "csv_group_sum_cancel_inside_final_index_construction_stops_at_internal_poll",
    "csv_group_sum_cancel_at_last_aggregation_copy_never_enters_construction",
    "csv_read_cancel_mid_record_decode_after_open_terminates_before_publish",
    "csv_group_sum_deadline_inside_final_index_construction",
    "csv_group_sum_cancel_precedes_deadline_at_the_same_construction_event",
    "csv_group_sum_cancel_holds_and_releases_real_host_file_during_same_call",
]
WINDOWS_ONLY_TESTS = {
    "csv_group_sum_cancel_holds_and_releases_real_host_file_during_same_call",
}
BUILDING_TEST = "csv_group_sum_cancel_inside_final_index_construction_stops_at_internal_poll"
NEGATIVE_CONTROL_TEST = "csv_group_sum_cancel_at_last_aggregation_copy_never_enters_construction"

ROOT = Path(__file__).resolve().parents[3]
TEMP_ROOT = ROOT / "Temp"


# --------------------------------------------------------------------------
# Helpers
# --------------------------------------------------------------------------
class Log:
    def __init__(self, path: Path):
        self.path = path
        self._lines: list[str] = []
        path.parent.mkdir(parents=True, exist_ok=True)

    def section(self, title: str) -> None:
        line = f"\n===== {title} ====="
        self._lines.append(line)
        print(line)

    def info(self, msg: str) -> None:
        self._lines.append(msg)
        print(msg)

    def cmd(self, argv: list[str], cwd: Path) -> None:
        self._lines.append(f"$ (cwd={cwd}) {' '.join(argv)}")

    def output(self, text: str) -> None:
        self._lines.append(text)

    def flush(self) -> None:
        self.path.write_text("\n".join(self._lines) + "\n", encoding="utf-8")


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def find_toolchain(explicit: str | None) -> tuple[Path | None, str]:
    """Return (bin_dir, location_note). Prefers the in-project toolchain."""
    if explicit:
        p = Path(explicit)
        return (p, "explicit --toolchain-bin") if (p / "cargo.exe").exists() else (None, "explicit path missing cargo.exe")
    candidates = [
        ROOT.parent / "toolchain" / "rustup" / "toolchains" / EXPECTED_TOOLCHAIN / "bin",
        TEMP_ROOT / "toolchain" / "cargo" / "bin",
    ]
    for c in candidates:
        if (c / "cargo.exe").exists() and (c / "rustc.exe").exists():
            return c, str(c)
    # Fallback: search the project Temp tree (read-only use).
    for cargo in TEMP_ROOT.rglob("cargo.exe"):
        d = cargo.parent
        if (d / "rustc.exe").exists():
            return d, f"found via rglob: {d}"
    return None, "no cargo.exe/rustc.exe found in project Temp/toolchain"


def build_env(bin_dir: Path) -> dict[str, str]:
    env = dict(os.environ)
    env["CARGO_HOME"] = str(TEMP_ROOT / "cargo-home")
    env["RUSTUP_HOME"] = str(TEMP_ROOT / "rustup-home")
    env["RUSTUP_TOOLCHAIN"] = EXPECTED_TOOLCHAIN
    env["CARGO_TARGET_DIR"] = str(TEMP_ROOT / "target")
    tmp = TEMP_ROOT / "tmp"
    tmp.mkdir(parents=True, exist_ok=True)
    env["TEMP"] = str(tmp)
    env["TMP"] = str(tmp)
    env["RUSTC"] = str(bin_dir / "rustc.exe")
    env["PATH"] = str(bin_dir) + os.pathsep + env.get("PATH", "")
    return env


def run(argv: list[str], cwd: Path, env: dict[str, str], log: Log) -> subprocess.CompletedProcess:
    log.cmd(argv, cwd)
    proc = subprocess.run(
        argv, cwd=str(cwd), env=env,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        text=True, encoding="utf-8", errors="replace",
    )
    log.output(proc.stdout)
    log.output(f"[exit={proc.returncode}]")
    return proc


def parse_test_report(text: str) -> dict:
    running = re.search(r"running (\d+) tests", text)
    summary = re.search(
        r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out",
        text,
    )
    # With --nocapture the test's own stdout is interleaved into the "test name ..."
    # line, so the trailing "ok" may be displaced. Collect names from the line
    # prefix and detect failures by the FAILED marker anywhere on that line; the
    # authoritative pass/fail counts come from the summary line.
    statuses: dict[str, str] = {}
    for line in text.splitlines():
        m = re.match(r"^test (\S+)", line)
        if not m:
            continue
        name = m.group(1)
        if "FAILED" in line:
            statuses[name] = "FAILED"
        elif re.search(r"\bignored\b", line):
            statuses[name] = "ignored"
        else:
            statuses[name] = "ok"
    return {
        "running": int(running.group(1)) if running else None,
        "summary_raw": summary.group(0) if summary else None,
        "result_ok": (summary.group(1) == "ok") if summary else False,
        "passed": int(summary.group(2)) if summary else None,
        "failed": int(summary.group(3)) if summary else None,
        "ignored": int(summary.group(4)) if summary else None,
        "filtered": int(summary.group(6)) if summary else None,
        "statuses": statuses,
        # short test name -> status (drops the module path prefix)
        "by_short": {name.split("::")[-1]: status for name, status in statuses.items()},
    }


def control_reports(text: str) -> dict:
    def one(pattern: str) -> re.Match | None:
        return re.search(pattern, text)
    construct = one(r"\[05D-construct\] groups=(\d+) prefix=(\d+) copies=(\d+) total=(\d+) construction_copies=(\d+)")
    lastagg = one(r"\[05D-last-agg\] groups=(\d+) prefix=(\d+) copies=(\d+) construction_copies=(\d+)")
    deadline = one(r"\[05D-deadline\] groups=(\d+) prefix=(\d+) copies=(\d+) construction_copies=(\d+)")
    priority = one(r"\[05D-priority\] groups=(\d+) prefix=(\d+) copies=(\d+) reason=(\w+)")
    live = one(r"\[05D-live\] groups=(\d+) prefix=(\d+) mid_call_exclusive_open_ok=(Some\([^)]*\))")
    read = one(r"\[05D-read\] key_len=(\d+) copies=(\d+)")
    return {
        "construct": construct.groups() if construct else None,
        "lastagg": lastagg.groups() if lastagg else None,
        "deadline": deadline.groups() if deadline else None,
        "priority": priority.groups() if priority else None,
        "live": live.groups() if live else None,
        "read": read.groups() if read else None,
    }


# --------------------------------------------------------------------------
# Mutation: delete the internal poll in try_from_fields_with_poll
# --------------------------------------------------------------------------
MUTANT_BODY = [
    "    pub(crate) fn try_from_fields_with_poll<E, F>(",
    "        fields: Vec<(String, Value)>, poll: &mut F,",
    "    ) -> Result<Self, E>",
    "    where",
    "        F: FnMut() -> Result<(), E>,",
    "    {",
    "        let _ = poll; // MUTANT: internal polls intentionally removed",
    "        let mut index = HashMap::with_capacity(fields.len());",
    "        for (i, (key, _)) in fields.iter().enumerate() {",
    "            index.entry(key.clone()).or_insert(i);",
    "        }",
    "        Ok(Self { fields, index })",
    "    }",
]


def write_nopoll_mutant(value_rs: Path) -> dict:
    data = value_rs.read_bytes()
    has_bom = data.startswith(b"\xef\xbb\xbf")
    text = data.decode("utf-8-sig")
    nl = "\r\n" if "\r\n" in text else "\n"
    lines = text.splitlines()  # drops endings
    start = None
    for i, line in enumerate(lines):
        if line.strip().startswith("pub(crate) fn try_from_fields_with_poll"):
            start = i
            break
    if start is None:
        raise RuntimeError("mutant target function not found")
    ok = None
    for i in range(start, len(lines)):
        if lines[i].strip() == "Ok(Self { fields, index })":
            ok = i
            break
    if ok is None:
        raise RuntimeError("mutant Ok(Self { fields, index }) not found")
    close = ok + 1
    if lines[close].strip() != "}":
        raise RuntimeError(f"unexpected function close line: {lines[close]!r}")
    new_lines = lines[:start] + MUTANT_BODY + lines[close + 1:]
    new_text = nl.join(new_lines)
    if not text.endswith(("\n", "\r")):
        pass  # last-line newline is not required for compilation
    value_rs.write_bytes((b"\xef\xbb\xbf" if has_bom else b"") + new_text.encode("utf-8"))
    return {"mutated_file": str(value_rs), "start_line": start + 1, "close_line": close + 1}


# --------------------------------------------------------------------------
# Main
# --------------------------------------------------------------------------
def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="R-144 independent T30 CSV resource witness")
    ap.add_argument("--binary", required=True, help="path to the candidate lfz.exe")
    ap.add_argument("--expected-sha", default=DEFAULT_EXPECTED_SHA)
    ap.add_argument("--expected-bytes", type=int, default=DEFAULT_EXPECTED_BYTES)
    ap.add_argument("--toolchain-bin", default=None)
    ap.add_argument("--skip-mutation", action="store_true")
    args = ap.parse_args(argv)

    stamp = time.strftime("%Y%m%d-%H%M%S")
    out_root = TEMP_ROOT / "T30-resource-witness"
    run_dir = out_root / f"run-{stamp}"
    suffix = 0
    while run_dir.exists():
        suffix += 1
        run_dir = out_root / f"run-{stamp}-{suffix:02d}"
    run_dir.mkdir(parents=True, exist_ok=False)
    log = Log(run_dir / "verify.log")
    results: dict = {
        "schema": "T30-resource-witness-1",
        "timestamp": stamp,
        "candidate": {"path": str(Path(args.binary).resolve()), "expected_sha": args.expected_sha,
                      "expected_bytes": args.expected_bytes},
        "checks": {},
        "mutation": {"status": "not_attempted"},
        "verdict": "FAIL",
    }

    def finish(code: int, verdict: str, reason: str) -> int:
        results["verdict"] = verdict
        results["exit_code"] = code
        results["reason"] = reason
        results["run_dir"] = str(run_dir)
        (run_dir / "results.json").write_text(json.dumps(results, ensure_ascii=False, indent=2), encoding="utf-8")
        with open(out_root / "run-index.jsonl", "a", encoding="utf-8") as f:
            f.write(json.dumps({"timestamp": stamp, "verdict": verdict, "exit_code": code,
                                "binary": results["candidate"]["path"], "run_dir": str(run_dir)},
                               ensure_ascii=False) + "\n")
        log.info(f"VERDICT: {verdict} (exit {code}) - {reason}")
        log.info(f"RUN_DIR: {run_dir}")
        log.flush()
        print(f"RESULT: {verdict} exit={code} run_dir={run_dir}")
        return code

    log.section("R-144 independent resource witness")
    log.info(f"project_root={ROOT}")
    log.info(f"candidate={results['candidate']['path']}")

    # ---- 1. Verify candidate binary identity ----
    log.section("1. Candidate binary identity")
    binary = Path(args.binary)
    if not binary.is_file():
        results["checks"]["binary_exists"] = False
        return finish(3, "CANNOT_VERIFY", f"binary not found: {binary}")
    actual_bytes = binary.stat().st_size
    actual_sha = sha256_file(binary)
    results["candidate"].update({"actual_bytes": actual_bytes, "actual_sha": actual_sha})
    results["checks"]["binary_exists"] = True
    results["checks"]["binary_bytes_match"] = actual_bytes == args.expected_bytes
    results["checks"]["binary_sha_match"] = actual_sha.lower() == args.expected_sha.lower()
    log.info(f"bytes actual={actual_bytes} expected={args.expected_bytes} match={results['checks']['binary_bytes_match']}")
    log.info(f"sha256 actual={actual_sha}")
    log.info(f"sha256 expected={args.expected_sha} match={results['checks']['binary_sha_match']}")
    if not results["checks"]["binary_bytes_match"] or not results["checks"]["binary_sha_match"]:
        log.info("NOTE: binary differs from default expected identity; pass --expected-sha/--expected-bytes "
                 "to verify a different candidate. Failing to avoid a false PASS.")
        return finish(2, "FAIL", "candidate binary bytes/sha mismatch")

    # ---- 2. Verify source manifests against current source ----
    log.section("2. Source manifest consistency (candidate source == current source)")
    manifest_path = binary.parent / "source-manifest.json"
    if not manifest_path.is_file():
        results["checks"]["source_manifest"] = {"present": False}
        return finish(3, "CANNOT_VERIFY", f"source-manifest.json missing next to binary: {manifest_path}")
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8-sig"))
    except (OSError, ValueError) as exc:
        results["checks"]["source_manifest"] = {"present": True, "path": str(manifest_path), "error": repr(exc)}
        return finish(3, "CANNOT_VERIFY", f"cannot parse source-manifest.json: {exc!r}")
    mismatches = []
    checked = 0
    for entry in manifest.get("sources", []):
        rel = entry["path"]
        cur = ROOT / rel
        checked += 1
        if not cur.is_file():
            mismatches.append({"path": rel, "reason": "missing"})
            continue
        cur_sha = sha256_file(cur)
        cur_bytes = cur.stat().st_size
        if cur_sha.lower() != str(entry["sha256"]).lower() or cur_bytes != int(entry["bytes"]):
            mismatches.append({"path": rel, "expected_sha": entry["sha256"], "actual_sha": cur_sha,
                               "expected_bytes": entry["bytes"], "actual_bytes": cur_bytes})
    results["checks"]["source_manifest"] = {
        "present": True, "path": str(manifest_path), "checked": checked,
        "mismatches": mismatches, "match": len(mismatches) == 0 and checked > 0,
    }
    log.info(f"manifest={manifest_path}")
    log.info(f"checked={checked} mismatches={len(mismatches)}")
    if checked == 0:
        return finish(3, "CANNOT_VERIFY", "source manifest had no source entries")
    if mismatches:
        for m in mismatches:
            log.info(f"  MISMATCH {m}")
        log.info("Current source has drifted from the candidate manifest; the compiled tests would not "
                 "correspond to the candidate binary.")
        return finish(2, "FAIL", "current source does not match candidate-02 source-manifest")

    # ---- 3. Toolchain ----
    log.section("3. Rust toolchain")
    bin_dir, note = find_toolchain(args.toolchain_bin)
    if bin_dir is None:
        results["checks"]["toolchain"] = {"found": False, "note": note}
        return finish(3, "CANNOT_VERIFY", f"Rust toolchain not found: {note}")
    env = build_env(bin_dir)
    cargo = str(bin_dir / "cargo.exe")
    results["checks"]["toolchain"] = {"found": True, "bin": str(bin_dir), "note": note,
                                      "cargo": cargo, "rustc": str(bin_dir / "rustc.exe")}
    log.info(f"toolchain_bin={bin_dir} ({note})")
    v = run([cargo, "--version"], ROOT, env, log)
    results["checks"]["cargo_version"] = (v.stdout or "").strip()
    rv = run([str(bin_dir / "rustc.exe"), "--version"], ROOT, env, log)
    results["checks"]["rustc_version"] = (rv.stdout or "").strip()
    if v.returncode != 0 or rv.returncode != 0:
        return finish(3, "CANNOT_VERIFY", "cargo/rustc --version failed")

    # ---- 4. Run the real resource test suite ----
    log.section("4. Compile + run t30_csv_builtin_tests (real cargo, parsed raw output)")
    cmd = [cargo, "test", "--offline", "--release", "--lib", TEST_FILTER,
           "--", "--test-threads=1", "--nocapture"]
    proc = run(cmd, ROOT, env, log)
    report = parse_test_report(proc.stdout or "")
    results["checks"]["tests"] = report
    log.info(f"parsed running={report['running']} passed={report['passed']} failed={report['failed']} "
             f"filtered={report['filtered']} result_ok={report['result_ok']}")

    required = list(RESOURCE_TESTS)
    if os.name != "nt":
        required = [t for t in required if t not in WINDOWS_ONLY_TESTS]
        log.info("non-Windows host: cfg(windows) live-release test not required")
    results["checks"]["required_tests"] = required
    by_short = report["by_short"]
    missing_required = [t for t in required if t not in by_short]
    non_ok = [t for t in required if by_short.get(t) != "ok"]
    results["checks"]["missing_required"] = missing_required
    results["checks"]["required_not_ok"] = non_ok

    problems = []
    if proc.returncode != 0:
        problems.append(f"cargo test exit={proc.returncode}")
    if report["running"] is None or report["running"] == 0:
        problems.append("0 tests ran (empty PASS rejected)")
    if report["summary_raw"] is None:
        problems.append("no 'test result' summary parsed")
    if report["failed"] is None or report["failed"] != 0:
        problems.append(f"failed={report['failed']}")
    if report["result_ok"] is not True:
        problems.append("test result not ok")
    if report["passed"] is not None and report["running"] is not None and report["passed"] != report["running"]:
        problems.append(f"passed({report['passed']}) != running({report['running']})")
    if report["running"] is not None and report["running"] < len(RESOURCE_TESTS):
        problems.append(f"only {report['running']} tests ran, expected at least {len(RESOURCE_TESTS)} resource tests")
    if missing_required:
        problems.append(f"missing required tests: {missing_required}")
    if non_ok:
        problems.append(f"required tests not ok: {non_ok}")

    # Parse and assert the deterministic witness positive controls.
    ctrl = control_reports(proc.stdout or "")
    results["checks"]["controls"] = ctrl
    log.info(f"controls={json.dumps(ctrl, ensure_ascii=False)}")
    if ctrl["construct"] is None:
        problems.append("missing [05D-construct] positive-control line")
    else:
        g, prefix, copies, total, cons = map(int, ctrl["construct"])
        if not (cons > 0 and copies < total and copies > prefix):
            problems.append(f"[05D-construct] invalid: prefix={prefix} copies={copies} total={total} construction_copies={cons}")
    if ctrl["lastagg"] is None:
        problems.append("missing [05D-last-agg] negative-control line")
    else:
        g, prefix, copies, cons = map(int, ctrl["lastagg"])
        if cons != 0:
            problems.append(f"[05D-last-agg] must enter construction 0 times, got {cons}")
    if ctrl["deadline"] is None:
        problems.append("missing [05D-deadline] line")
    else:
        g, prefix, copies, cons = map(int, ctrl["deadline"])
        if cons <= 0:
            problems.append("[05D-deadline] construction_copies must be > 0")
    if ctrl["priority"] is None:
        problems.append("missing [05D-priority] line")
    elif ctrl["priority"][3] != "Cancelled":
        problems.append(f"[05D-priority] reason={ctrl['priority'][3]}, expected Cancelled")
    if os.name == "nt":
        if ctrl["live"] is None:
            problems.append("missing [05D-live] Windows release line")
        elif ctrl["live"][2] != "Some(false)":
            problems.append(f"[05D-live] mid_call_exclusive_open_ok={ctrl['live'][2]}, expected Some(false)")
    if ctrl["read"] is None:
        problems.append("missing [05D-read] line")
    else:
        keylen, copies = map(int, ctrl["read"])
        if copies < 1:
            problems.append("[05D-read] copies must be >= 1 (fired mid-decode)")

    if problems:
        results["checks"]["test_problems"] = problems
        for p in problems:
            log.info(f"TEST PROBLEM: {p}")
        return finish(2, "FAIL", "; ".join(problems))
    log.info("resource test suite PASSED with all positive/negative controls")

    # ---- 5. Mutation discriminative check ----
    log.section("5. Mutation: delete internal poll, assert the construction test fails")
    if args.skip_mutation:
        results["mutation"] = {"status": "skipped", "note": "--skip-mutation; not claimed as demonstrated"}
        log.info("mutation skipped by request; internal-construction positive control above still holds")
    else:
        try:
            mut_dir = run_dir / "mutation"
            mut_dir.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / "Cargo.toml", mut_dir / "Cargo.toml")
            if (ROOT / "Cargo.lock").is_file():
                shutil.copy2(ROOT / "Cargo.lock", mut_dir / "Cargo.lock")
            shutil.copytree(ROOT / "src", mut_dir / "src")
            (mut_dir / "Temp" / "T30").mkdir(parents=True, exist_ok=True)
            mutation_info = write_nopoll_mutant(mut_dir / "src" / "value.rs")
            results["mutation"] = {"status": "mutant_built_pending", "detail": mutation_info}

            mut_env = dict(env)
            mut_env["CARGO_TARGET_DIR"] = str(run_dir / "mutation-target")
            log.info(f"mutant source copied to {mut_dir} (real src untouched)")
            log.info(f"mutation: {mutation_info}")

            mc_build = [cargo, "test", "--offline", "--release", "--lib", BUILDING_TEST,
                        "--", "--test-threads=1", "--nocapture"]
            mproc = run(mc_build, mut_dir, mut_env, log)
            mreport = parse_test_report(mproc.stdout or "")
            results["mutation"]["build_test"] = mreport
            failure_seen = (mproc.returncode != 0 and mreport["result_ok"] is False
                            and mreport["failed"] is not None and mreport["failed"] >= 1)
            internal_window_msg = "construction key copies exceed" in (mproc.stdout or "")
            results["mutation"]["construction_test_failed_as_expected"] = failure_seen
            results["mutation"]["internal_poll_message_seen"] = internal_window_msg
            log.info(f"mutant construction test: exit={mproc.returncode} "
                     f"passed={mreport['passed']} failed={mreport['failed']} expected_failure={failure_seen}")
            if not failure_seen:
                results["mutation"]["status"] = "not_discriminating"
                return finish(2, "FAIL",
                              "mutant without internal poll did not make the construction test fail "
                              "(test lacks discriminative power)")

            # Negative control must still pass on the mutant (specificity).
            nc_build = [cargo, "test", "--offline", "--release", "--lib", NEGATIVE_CONTROL_TEST,
                        "--", "--test-threads=1", "--nocapture"]
            nproc = run(nc_build, mut_dir, mut_env, log)
            nreport = parse_test_report(nproc.stdout or "")
            results["mutation"]["negative_control"] = nreport
            nc_ok = (nproc.returncode == 0 and nreport["result_ok"] is True
                     and nreport["passed"] is not None and nreport["passed"] >= 1
                     and nreport["failed"] == 0)
            results["mutation"]["negative_control_passed"] = nc_ok
            log.info(f"mutant negative control: exit={nproc.returncode} "
                     f"passed={nreport['passed']} failed={nreport['failed']} ok={nc_ok}")
            if not nc_ok:
                results["mutation"]["status"] = "negative_control_failed"
                return finish(2, "FAIL", "mutation negative control failed (cannot localize discrimination)")
            results["mutation"]["status"] = "demonstrated"
        except Exception as exc:  # noqa: BLE001 - surface any mutation infra problem
            results["mutation"] = {"status": "error", "error": repr(exc)}
            log.info(f"MUTATION ERROR: {exc!r}")
            return finish(2, "FAIL", f"mutation check could not complete: {exc!r}")

    return finish(0, "PASS",
                  "binary identity+source manifest+14 resource tests+internal poll positive/negative "
                  "controls" + ("+mutation discrimination" if results["mutation"]["status"] == "demonstrated" else ""))


if __name__ == "__main__":
    try:
        _code = main(sys.argv[1:])
    except Exception as exc:  # noqa: BLE001 - fail closed, never a fake PASS
        print(f"FATAL: unhandled error, cannot verify: {exc!r}", file=sys.stderr)
        _code = 3
    sys.exit(_code)
