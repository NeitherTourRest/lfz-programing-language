"""T30 CSV->JSON performance harness (preparation + guarded formal window).

Modes
-----
dry-run : correctness-only. Runs the frozen candidate once per input, strips the
          single LF produced by LFZ ``print``, and byte-compares the payload with
          the frozen Python oracle. It records NO wall-clock timing and cannot
          produce a ``measured`` manifest.
freeze  : writes the pre-window binding (candidate / inputs / oracle / driver /
          all harness sources). Non-timing.
measure : formal window. Requires ``--allow-formal-window`` AND a formal freeze
          that still matches every byte on disk. Writes manifest v1 only when
          every formal sample is valid.

The formal protocol (manifest schema ``t30-csv-performance-v1``) follows
``docs/reports/T30-performance-plan.md`` section 2-3. Preparation only:
this file was exercised for dry-run correctness and for refusing an unauthorised
measurement; no formal sample has been taken.
"""
import argparse
import ctypes
import ctypes.wintypes as wt
import hashlib
import json
import os
import platform
import statistics
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

from generate import SEED, SIZES, row
from reference import aggregate, encode, parse_i64

ROOT = Path(__file__).resolve().parent.parent.parent
T30 = ROOT / "benchmarks" / "t30"
INPUTS_DIR = T30 / "results" / "inputs"
DRIVER = T30 / "driver.lfz"
NOOP_LFZ = T30 / "noop.lfz"
NOOP_PY = T30 / "noop.py"

SCHEMA_FREEZE = "t30-csv-performance-freeze-v1"
SCHEMA_MANIFEST = "t30-csv-performance-v1"
SCHEMA_DRYRUN = "t30-csv-performance-dryrun-v1"
CONFIG = {
    "whereField": "status",
    "equals": "paid",
    "groupField": "region",
    "sumField": "amount",
}
OUTPUT_TRANSPORT = "print-one-lf"

# Frozen by docs/reports/T30-performance-plan.md (re-derived in selftest.py).
# Keeping them here makes a silent input/oracle swap fail before any run.
FROZEN_CASES = (
    {
        "records": 10000,
        "input_bytes": 196578,
        "input_sha256": "2d6d12d2346d3f5e1416b998c070405b7258c83dfd8dd8fec666224673badebb",
        "payload_bytes": 1106,
        "payload_sha256": "a35f9e98ae80b97d071b53ee1af4f46940262059ec4d04e93b68faf9e78b2fae",
        "paid": 7142,
        "void": 2858,
        "skipped_bad_amount": 168,
    },
    {
        "records": 100000,
        "input_bytes": 1965709,
        "input_sha256": "5a7dd39da143480df5fd1d0bf24cf11494e9a97a4a8cc48784d861f4f748216a",
        "payload_bytes": 1109,
        "payload_sha256": "0e604f1196234ee287c24fac6cec047bc3a9efc4d4badc1c2d9b102e8da210bd",
        "paid": 71428,
        "void": 28572,
        "skipped_bad_amount": 1680,
    },
    {
        "records": 1000000,
        "input_bytes": 19655763,
        "input_sha256": "4838160a10a644e0ca60e800c316783e5281223fa0bc06e91ae8a3ad5e4d0878",
        "payload_bytes": 1114,
        "payload_sha256": "a7d488b120a51a3332252b000e3778c5b81caf7997a79a3fd57bcbfc8af808f3",
        "paid": 714286,
        "void": 285714,
        "skipped_bad_amount": 16806,
    },
)


def utc_now() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def repo_relative(path: Path) -> str:
    """Return a forward-slash path relative to ROOT; reject escaping paths."""
    resolved = path.resolve()
    try:
        relative = resolved.relative_to(ROOT)
    except ValueError as error:
        raise ValueError(f"path outside repository root: {path}") from error
    return relative.as_posix()


def under_root(relative: str) -> Path:
    if not isinstance(relative, str) or not relative:
        raise ValueError("empty manifest path")
    candidate = Path(relative)
    if candidate.is_absolute() or ".." in candidate.parts:
        raise ValueError(f"illegal manifest path: {relative!r}")
    resolved = (ROOT / candidate).resolve()
    try:
        resolved.relative_to(ROOT)
    except ValueError as error:
        raise ValueError(f"manifest path escapes root: {relative!r}") from error
    return resolved


def file_entry(path: Path) -> dict:
    data = path.read_bytes()
    return {
        "path": repo_relative(path),
        "bytes": len(data),
        "sha256": sha256_bytes(data),
    }


def run_capture(argv: list, cwd: Path) -> tuple:
    completed = subprocess.run(argv, cwd=str(cwd), capture_output=True, check=False)
    return completed.returncode, completed.stdout, completed.stderr


def lfz_version(binary: Path) -> str:
    code, out, err = run_capture([repo_relative(binary), "--version"], ROOT)
    text = (out or err).decode("utf-8", "replace").strip().splitlines()
    if code != 0 or not text:
        raise RuntimeError(f"cannot read LFZ version (exit {code})")
    return text[0]


def ram_bytes() -> int:
    class MEMORYSTATUSEX(ctypes.Structure):
        _fields_ = [
            ("dwLength", wt.DWORD),
            ("dwMemoryLoad", wt.DWORD),
            ("ullTotalPhys", ctypes.c_ulonglong),
            ("ullAvailPhys", ctypes.c_ulonglong),
            ("ullTotalPageFile", ctypes.c_ulonglong),
            ("ullAvailPageFile", ctypes.c_ulonglong),
            ("ullTotalVirtual", ctypes.c_ulonglong),
            ("ullAvailVirtual", ctypes.c_ulonglong),
            ("ullAvailExtendedVirtual", ctypes.c_ulonglong),
        ]

    status = MEMORYSTATUSEX()
    status.dwLength = ctypes.sizeof(MEMORYSTATUSEX)
    if not ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)):
        return 0
    return int(status.ullTotalPhys)


def environment(binary: Path) -> dict:
    return {
        "os": platform.system(),
        "os_build": platform.version(),
        "cpu": platform.processor() or os.environ.get("PROCESSOR_IDENTIFIER", ""),
        "ram_bytes": ram_bytes(),
        "python_version": sys.version.split()[0],
        "lfz_version": lfz_version(binary),
        "cwd": str(ROOT),
        "env_overrides": {},
    }


def protocols(warmups: int = 1, formal: int = 7) -> dict:
    return {
        "seed": SEED,
        "sizes": list(SIZES),
        "config": dict(CONFIG),
        "output_transport": OUTPUT_TRANSPORT,
        "warmups_per_side": warmups,
        "formal_per_side": formal,
        "clock": "perf_counter_ns",
        "ordering": "alternating-balanced",
    }


def check_inputs() -> list:
    cases = []
    for frozen in FROZEN_CASES:
        path = INPUTS_DIR / f"orders-{frozen['records']}.csv"
        if not path.is_file():
            raise SystemExit(
                f"missing frozen input {path}; run `python -B benchmarks/t30/selftest.py` "
                "outside any formal window"
            )
        data = path.read_bytes()
        actual_sha = sha256_bytes(data)
        if len(data) != frozen["input_bytes"] or actual_sha != frozen["input_sha256"]:
            raise SystemExit(
                f"frozen input changed: {path} bytes={len(data)} sha={actual_sha}"
            )
        oracle = encode(aggregate(path))
        if (
            len(oracle) != frozen["payload_bytes"]
            or sha256_bytes(oracle) != frozen["payload_sha256"]
        ):
            raise SystemExit(f"oracle drifted for {path}")
        if oracle.endswith(b"\n"):
            raise SystemExit("frozen oracle payload must not end with LF")
        cases.append(
            {
                "records": frozen["records"],
                "input": file_entry(path),
                "oracle": {
                    "payload_bytes": len(oracle),
                    "payload_sha256": sha256_bytes(oracle),
                },
                "_path": path,
                "_payload": oracle,
            }
        )
    return cases


def source_entries(binary: Path) -> list:
    paths = [
        DRIVER,
        NOOP_LFZ,
        NOOP_PY,
        T30 / "generate.py",
        T30 / "reference.py",
        T30 / "selftest.py",
        T30 / "harness.py",
        T30 / "verify_results.py",
    ]
    entries = [file_entry(path) for path in paths]
    # Candidate source manifest (28 files: src/**/*.rs + Cargo.toml/lock).
    manifest = ROOT / "Temp" / "T30" / "functional-candidate-02" / "source-manifest.json"
    entries.append(file_entry(manifest))
    return entries


def build_freeze(binary: Path, mode: str, warmups: int = 1, formal: int = 7) -> dict:
    if mode not in ("dry-run", "formal"):
        raise ValueError("freeze mode must be dry-run or formal")
    cases = check_inputs()
    candidate = file_entry(binary)
    source_manifest = ROOT / "Temp" / "T30" / "functional-candidate-02" / "source-manifest.json"
    freeze = {
        "schema": SCHEMA_FREEZE,
        "created_utc": utc_now(),
        "mode": mode,
        "candidate": {
            "path": candidate["path"],
            "bytes": candidate["bytes"],
            "sha256": candidate["sha256"],
            "source_manifest_sha256": sha256_file(source_manifest),
        },
        "inputs": [
            {
                "records": case["records"],
                "input": case["input"],
                "oracle": case["oracle"],
            }
            for case in cases
        ],
        "driver": file_entry(DRIVER),
        "sources": source_entries(binary),
        "protocol": protocols(warmups, formal),
    }
    return freeze


def write_json(path: Path, payload: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps(payload, ensure_ascii=False, sort_keys=True, indent=2) + "\n"
    path.write_text(text, encoding="utf-8", newline="\n")


def split_transport(raw: bytes) -> tuple:
    """Strip exactly one LF; CRLF is a transport failure, never silently fixed."""
    if raw.endswith(b"\r\n"):
        raise ValueError("stdout ends with CRLF, expected LF-only print transport")
    if not raw.endswith(b"\n"):
        raise ValueError("stdout does not end with exactly one LF")
    return raw[:-1]


def validate_payload(payload: bytes, oracle: bytes) -> None:
    if payload != oracle:
        raise ValueError("payload differs from frozen oracle")
    text = payload.decode("utf-8")  # strict
    parsed = json.loads(text)
    reencoded = json.dumps(
        parsed, ensure_ascii=False, sort_keys=True, separators=(",", ":")
    ).encode("utf-8")
    if reencoded != payload:
        raise ValueError("payload JSON re-encode differs from raw payload")


def cmd_freeze(args) -> int:
    binary = Path(args.binary).resolve()
    freeze = build_freeze(binary, args.freeze_mode, args.warmups, args.formal_samples)
    write_json(Path(args.out), freeze)
    print(f"freeze mode={args.freeze_mode} -> {args.out}")
    print(json.dumps(freeze["candidate"], ensure_ascii=False, sort_keys=True))
    return 0


def cmd_dry_run(args) -> int:
    binary = Path(args.binary).resolve()
    out_dir = Path(args.out).resolve()
    if out_dir.exists():
        raise SystemExit(f"refusing to overwrite existing dry-run directory {out_dir}")
    out_dir.mkdir(parents=True)
    freeze = build_freeze(binary, "dry-run")
    freeze_path = out_dir / "freeze-dryrun.json"
    write_json(freeze_path, freeze)
    sha_before = sha256_file(binary)
    records = []
    failures = []
    for frozen, case in zip(FROZEN_CASES, freeze["inputs"]):
        input_path = under_root(case["input"]["path"])
        oracle = encode(aggregate(input_path))
        case_dir = out_dir / f"orders-{frozen['records']}"
        case_dir.mkdir()
        argv = [
            repo_relative(binary),
            "run",
            repo_relative(DRIVER),
            "--",
            case["input"]["path"],
        ]
        code, stdout, stderr = run_capture(argv, ROOT)
        (case_dir / "stdout.bin").write_bytes(stdout)
        (case_dir / "stderr.bin").write_bytes(stderr)
        record = {
            "records": frozen["records"],
            "argv": argv,
            "cwd": str(ROOT),
            "exit_code": code,
            "stdout": {
                "path": repo_relative(case_dir / "stdout.bin"),
                "bytes": len(stdout),
                "sha256": sha256_bytes(stdout),
            },
            "stderr": {
                "path": repo_relative(case_dir / "stderr.bin"),
                "bytes": len(stderr),
                "sha256": sha256_bytes(stderr),
            },
            "input": case["input"],
            "oracle": case["oracle"],
        }
        try:
            if code != 0:
                raise ValueError(f"exit_code={code}")
            payload = split_transport(stdout)
            (case_dir / "payload.bin").write_bytes(payload)
            record["payload"] = {
                "path": repo_relative(case_dir / "payload.bin"),
                "bytes": len(payload),
                "sha256": sha256_bytes(payload),
            }
            if len(payload) != frozen["payload_bytes"]:
                raise ValueError("payload byte count differs from frozen value")
            if sha256_bytes(payload) != frozen["payload_sha256"]:
                raise ValueError("payload SHA-256 differs from frozen value")
            validate_payload(payload, oracle)
            record["transport"] = "one-lf-stripped"
            record["oracle_equal"] = True
            record["json_reencode_equal"] = True
            record["passed"] = True
        except Exception as error:  # keep the failure as evidence
            record["passed"] = False
            record["error"] = str(error)
            failures.append(f"orders-{frozen['records']}: {error}")
        records.append(record)
    sha_after = sha256_file(binary)
    binary_unchanged = sha_before == sha_after
    if not binary_unchanged:
        failures.append("candidate binary changed during dry-run")
    result = {
        "schema": SCHEMA_DRYRUN,
        "mode": "dry-run",
        "formal_window": False,
        "not_a_performance_measurement": True,
        "timing": "not_measured",
        "created_utc": utc_now(),
        "environment": environment(binary),
        "candidate": {
            "path": repo_relative(binary),
            "bytes": binary.stat().st_size,
            "sha256_before": sha_before,
            "sha256_after": sha_after,
            "unchanged": binary_unchanged,
        },
        "freeze": file_entry(freeze_path),
        "cases": records,
        "all_passed": not failures,
        "failures": failures,
    }
    write_json(out_dir / "dryrun.json", result)
    print(f"dry-run -> {out_dir / 'dryrun.json'}")
    for record in records:
        print(
            f"records={record['records']} exit={record['exit_code']} "
            f"stdout_bytes={record['stdout']['bytes']} "
            f"payload_sha256={record.get('payload', {}).get('sha256')} "
            f"passed={record['passed']}"
        )
    if failures:
        print("FAILED: " + "; ".join(failures), file=sys.stderr)
        return 1
    print("dry-run OK: three payloads byte-identical to the frozen oracle (not performance data)")
    return 0


def validate_freeze_for_measure(freeze_path: Path, binary: Path) -> dict:
    freeze = json.loads(freeze_path.read_text(encoding="utf-8"))
    if freeze.get("schema") != SCHEMA_FREEZE:
        raise SystemExit("freeze schema mismatch")
    if freeze.get("mode") != "formal":
        raise SystemExit("measurement requires a formal freeze (not dry-run)")
    candidate = freeze["candidate"]
    if candidate["path"] != repo_relative(binary):
        raise SystemExit("freeze candidate path differs from --binary")
    if candidate["bytes"] != binary.stat().st_size or candidate["sha256"] != sha256_file(binary):
        raise SystemExit("freeze candidate bytes/SHA differ from --binary")
    for entry in freeze["sources"]:
        path = under_root(entry["path"])
        if path.stat().st_size != entry["bytes"] or sha256_file(path) != entry["sha256"]:
            raise SystemExit(f"frozen source changed: {entry['path']}")
    for case in freeze["inputs"]:
        path = under_root(case["input"]["path"])
        if path.stat().st_size != case["input"]["bytes"] or sha256_file(path) != case["input"]["sha256"]:
            raise SystemExit(f"frozen input changed: {case['input']['path']}")
        oracle = encode(aggregate(path))
        if sha256_bytes(oracle) != case["oracle"]["payload_sha256"]:
            raise SystemExit(f"frozen oracle changed: {case['input']['path']}")
    expected = protocols(freeze["protocol"].get("warmups_per_side"), freeze["protocol"].get("formal_per_side"))
    if freeze["protocol"] != expected:
        raise SystemExit("freeze protocol differs from harness protocol")
    return freeze


def _windows_memory(pid: int):
    class PROCESS_MEMORY_COUNTERS(ctypes.Structure):
        _fields_ = [
            ("cb", wt.DWORD),
            ("PageFaultCount", wt.DWORD),
            ("PeakWorkingSetSize", ctypes.c_size_t),
            ("WorkingSetSize", ctypes.c_size_t),
            ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
            ("QuotaPagedPoolUsage", ctypes.c_size_t),
            ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
            ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
            ("PagefileUsage", ctypes.c_size_t),
            ("PeakPagefileUsage", ctypes.c_size_t),
        ]

    handle = ctypes.windll.kernel32.OpenProcess(0x0400 | 0x0010, False, pid)
    if not handle:
        return None
    try:
        counters = PROCESS_MEMORY_COUNTERS()
        counters.cb = ctypes.sizeof(PROCESS_MEMORY_COUNTERS)
        if not ctypes.windll.psapi.GetProcessMemoryInfo(
            handle, ctypes.byref(counters), counters.cb
        ):
            return None
        return int(counters.PeakWorkingSetSize), int(counters.WorkingSetSize)
    finally:
        ctypes.windll.kernel32.CloseHandle(handle)


def memory_sample(argv: list, evidence_path: Path) -> dict:
    peak = None
    current = None
    seen = False
    process = subprocess.Popen(
        argv, cwd=str(ROOT), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
    )
    while process.poll() is None:
        reading = _windows_memory(process.pid)
        if reading is not None:
            seen = True
            peak = reading[0] if peak is None else max(peak, reading[0])
            current = reading[1]
        time.sleep(0.002)
    code = process.wait()
    evidence = {
        "argv": argv,
        "cwd": str(ROOT),
        "exit_code": code,
        "peak_bytes": peak,
        "current_bytes": current,
        "marker_seen_while_alive": seen,
        "os_api": "GetProcessMemoryInfo.PeakWorkingSetSize",
        "unit": "bytes",
    }
    write_json(evidence_path, evidence)
    return {
        "argv": argv,
        "exit_code": code,
        "os_api": evidence["os_api"],
        "unit": "bytes",
        "peak_bytes": peak,
        "marker_seen_while_alive": seen,
        "raw_evidence_path": repo_relative(evidence_path),
        "raw_evidence_sha256": sha256_file(evidence_path),
    }


def negative_control(evidence_path: Path) -> dict:
    code = (
        "import mmap, time\n"
        "size = 64 * 1024 * 1024\n"
        "m = mmap.mmap(-1, size)\n"
        "for i in range(0, size, 4096):\n"
        "    m[i] = 1\n"
        "print('READY', flush=True)\n"
        "m.close()\n"
        "time.sleep(0.75)\n"
    )
    process = subprocess.Popen(
        [sys.executable, "-B", "-c", code],
        cwd=str(ROOT),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    assert process.stdout is not None
    marker = process.stdout.readline()
    peak = current = None
    seen = False
    if marker.strip() == b"READY":
        while process.poll() is None:
            reading = _windows_memory(process.pid)
            if reading is not None:
                seen = True
                peak = reading[0] if peak is None else max(peak, reading[0])
                current = reading[1]
            time.sleep(0.002)
    process.wait()
    evidence = {
        "argv": [sys.executable, "-B", "-c", "<64MiB touch + READY + 0.75s hold>"],
        "touched_bytes": 67108864,
        "peak_bytes": peak,
        "current_bytes": current,
        "marker_seen_while_alive": seen,
        "os_api": "GetProcessMemoryInfo.PeakWorkingSetSize",
        "unit": "bytes",
    }
    write_json(evidence_path, evidence)
    return {
        "os_api": evidence["os_api"],
        "unit": "bytes",
        "touched_bytes": 67108864,
        "peak_bytes": peak,
        "current_bytes": current,
        "marker_seen_while_alive": seen,
        "raw_evidence_path": repo_relative(evidence_path),
        "raw_evidence_sha256": sha256_file(evidence_path),
    }


def measure_one(argv: list, case_dir: Path, tag: str, oracle: bytes, expect_transport: bool):
    wall_start = time.perf_counter_ns()
    process = subprocess.Popen(argv, cwd=str(ROOT), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    stdout, stderr = process.communicate()
    wall_ns = time.perf_counter_ns() - wall_start
    stdout_path = case_dir / f"{tag}.stdout.bin"
    stderr_path = case_dir / f"{tag}.stderr.bin"
    stdout_path.write_bytes(stdout)
    stderr_path.write_bytes(stderr)
    sample = {
        "argv": argv,
        "cwd": str(ROOT),
        "exit_code": process.returncode,
        "wall_ns": wall_ns,
        "stdout": {
            "path": repo_relative(stdout_path),
            "bytes": len(stdout),
            "sha256": sha256_bytes(stdout),
        },
        "stderr": {
            "path": repo_relative(stderr_path),
            "bytes": len(stderr),
            "sha256": sha256_bytes(stderr),
        },
    }
    if expect_transport:
        try:
            payload = split_transport(stdout)
            sample["normalized_payload_sha256"] = sha256_bytes(payload)
            sample["oracle_equal"] = payload == oracle
        except ValueError:
            sample["normalized_payload_sha256"] = None
            sample["oracle_equal"] = False
    else:
        sample["normalized_payload_sha256"] = sha256_bytes(b"")
        sample["oracle_equal"] = stdout == b"\n"
    return sample


def cmd_measure(args) -> int:
    if not args.allow_formal_window:
        raise SystemExit(
            "refusing formal measurement: team-lead GO has not been supplied "
            "(`--allow-formal-window` missing)"
        )
    if not args.window_id:
        raise SystemExit("formal measurement requires a nonempty --window-id")
    binary = Path(args.binary).resolve()
    freeze_path = Path(args.freeze).resolve()
    freeze = validate_freeze_for_measure(freeze_path, binary)
    out_dir = Path(args.out).resolve()
    if out_dir.exists():
        raise SystemExit(f"refusing to overwrite existing window directory {out_dir}")
    out_dir.mkdir(parents=True)
    protocol = dict(freeze["protocol"])
    if args.warmups != protocol["warmups_per_side"] or args.formal_samples != protocol["formal_per_side"]:
        raise SystemExit("measurement arguments differ from the formal freeze protocol")
    sha_before = sha256_file(binary)
    cases = []
    failures = []
    for index, frozen_case in enumerate(freeze["inputs"]):
        records = frozen_case["records"]
        input_path = under_root(frozen_case["input"]["path"])
        oracle = encode(aggregate(input_path))
        case_dir = out_dir / f"orders-{records}"
        case_dir.mkdir()
        samples = []
        startup_samples = []
        sides = ["lfz", "python"]
        for phase, count in (("warmup", protocol["warmups_per_side"]), ("formal", protocol["formal_per_side"])):
            for round_no in range(1, count + 1):
                order = sides if round_no % 2 == 1 else list(reversed(sides))
                for side in order:
                    if side == "lfz":
                        argv = [repo_relative(binary), "run", repo_relative(DRIVER), "--", frozen_case["input"]["path"]]
                    else:
                        argv = [sys.executable, "-B", str(T30 / "reference.py"), frozen_case["input"]["path"], "--print-line"]
                    tag = f"{phase}-r{round_no:02d}-{side}"
                    sample = measure_one(argv, case_dir, tag, oracle, expect_transport=True)
                    sample.update({"round": round_no, "phase": phase, "side": side, "order": order})
                    samples.append(sample)
        for side in sides:
            for round_no in range(1, protocol["formal_per_side"] + 1):
                if side == "lfz":
                    argv = [repo_relative(binary), "run", repo_relative(NOOP_LFZ)]
                else:
                    argv = [sys.executable, "-B", str(NOOP_PY)]
                tag = f"startup-r{round_no:02d}-{side}"
                sample = measure_one(argv, case_dir, tag, b"", expect_transport=False)
                sample.update({"round": round_no, "phase": "startup", "side": side})
                startup_samples.append(sample)
        memory_samples = []
        for side in sides:
            for round_no in range(1, args.memory_rounds + 1):
                if side == "lfz":
                    argv = [repo_relative(binary), "run", repo_relative(DRIVER), "--", frozen_case["input"]["path"]]
                else:
                    argv = [sys.executable, "-B", str(T30 / "reference.py"), frozen_case["input"]["path"]]
                evidence_path = case_dir / f"memory-r{round_no:02d}-{side}.json"
                entry = memory_sample(argv, evidence_path)
                entry.update({"side": side, "round": round_no})
                memory_samples.append(entry)
        for sample in samples + startup_samples:
            if sample["exit_code"] != 0 or not sample["oracle_equal"]:
                failures.append(f"orders-{records} {sample.get('side')} r{sample.get('round')} {sample.get('phase')}")
        for entry in memory_samples:
            if entry["peak_bytes"] is None or not entry["marker_seen_while_alive"]:
                failures.append(f"orders-{records} {entry['side']} r{entry['round']} memory unresolved")
        formal = {
            side: [s for s in samples if s["phase"] == "formal" and s["side"] == side]
            for side in sides
        }
        startup = {
            side: [s for s in startup_samples if s["side"] == side]
            for side in sides
        }
        peaks = {
            side: [entry["peak_bytes"] for entry in memory_samples if entry["side"] == side and entry["peak_bytes"] is not None]
            for side in sides
        }
        summary = {
            "lfz_wall_median_ns": int(statistics.median([s["wall_ns"] for s in formal["lfz"]])),
            "python_wall_median_ns": int(statistics.median([s["wall_ns"] for s in formal["python"]])),
            "lfz_startup_median_ns": int(statistics.median([s["wall_ns"] for s in startup["lfz"]])),
            "python_startup_median_ns": int(statistics.median([s["wall_ns"] for s in startup["python"]])),
            "lfz_estimated_net_ns": 0,
            "python_estimated_net_ns": 0,
            "lfz_peak_median_bytes": int(statistics.median(peaks["lfz"])),
            "python_peak_median_bytes": int(statistics.median(peaks["python"])),
        }
        summary["lfz_estimated_net_ns"] = max(
            0, summary["lfz_wall_median_ns"] - summary["lfz_startup_median_ns"]
        )
        summary["python_estimated_net_ns"] = max(
            0, summary["python_wall_median_ns"] - summary["python_startup_median_ns"]
        )
        cases.append(
            {
                "records": records,
                "input": frozen_case["input"],
                "oracle": frozen_case["oracle"],
                "samples": [
                    {key: value for key, value in sample.items() if key != "order"}
                    for sample in samples
                ],
                "startup_samples": startup_samples,
                "memory_samples": memory_samples,
                "summary": summary,
            }
        )
    control = negative_control(out_dir / "negative-control.json")
    sha_after = sha256_file(binary)
    if sha_before != sha_after:
        failures.append("candidate binary changed during measurement")
    if failures:
        write_json(out_dir / "measurement-failed.json", {"failures": failures, "created_utc": utc_now()})
        print("measurement failed; no manifest written: " + "; ".join(failures), file=sys.stderr)
        return 1
    manifest = {
        "schema": SCHEMA_MANIFEST,
        "window_id": args.window_id,
        "status": "measured",
        "environment": environment(binary),
        "sources": source_entries(binary),
        "candidate": {
            "path": repo_relative(binary),
            "bytes": binary.stat().st_size,
            "sha256": sha_after,
            "source_manifest_sha256": sha256_file(
                ROOT / "Temp" / "T30" / "functional-candidate-02" / "source-manifest.json"
            ),
        },
        "protocol": protocol,
        "cases": cases,
        "negative_control": control,
    }
    write_json(out_dir / "manifest.json", manifest)
    print(f"manifest -> {out_dir / 'manifest.json'}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["dry-run", "freeze", "measure"])
    parser.add_argument("--binary", required=True, help="frozen release candidate .exe")
    parser.add_argument("--out", required=True, help="output directory or freeze JSON path")
    parser.add_argument("--freeze-mode", default="dry-run", choices=["dry-run", "formal"], help="freeze mode")
    parser.add_argument("--freeze", help="formal freeze JSON (measure only)")
    parser.add_argument("--window-id", help="unique formal window name (measure only)")
    parser.add_argument("--warmups", type=int, default=1, choices=[1, 2])
    parser.add_argument("--formal-samples", type=int, default=7)
    parser.add_argument("--memory-rounds", type=int, default=3)
    parser.add_argument("--allow-formal-window", action="store_true", help="explicit team-lead GO")
    args = parser.parse_args()
    if args.formal_samples < 7:
        raise SystemExit("formal samples per side must be >= 7")
    if args.mode == "freeze" and not args.out.endswith(".json"):
        raise SystemExit("freeze --out must name a .json file")
    if args.mode == "dry-run":
        return cmd_dry_run(args)
    if args.mode == "freeze":
        return cmd_freeze(args)
    return cmd_measure(args)


if __name__ == "__main__":
    raise SystemExit(main())
