#!/usr/bin/env python3
"""V2 LFZ vs Python six-pair benchmark (descriptive, scratch harness).

This is a copy of benchmarks/run_all.py with three changes:
  * LFZ binary and expected SHA are explicit (candidate-02 by default);
  * only the requested --output is written (never benchmarks/results/raw.json);
  * every warmup/formal stdout is compared byte-for-byte (CRLF normalized)
    between LFZ and Python, not just the last run.

Same 6 pairs, 3 sizes, 2 warmup + 5 formal, whole-process wall time, noop
startup baseline, net-of-startup values. No file outside --output is written.
"""
from __future__ import annotations

import argparse
import ctypes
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

ROOT = Path(__file__).resolve().parent.parent
BENCH_DIR = ROOT / "benchmarks"
DEFAULT_LFZ = ROOT / "Temp/V2/candidate-02/lfz.exe"
DEFAULT_SHA = "7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39"

BENCHMARKS: dict[str, tuple[str, list[int]]] = {
    "numeric_loop": ("while-loop sum 1..N (no builtins)", [10_000, 100_000, 1_000_000]),
    "function_calls": ("N calls to a small pure function", [10_000, 100_000, 1_000_000]),
    "recursion_fib": ("naive recursive fib(n)", [20, 24, 28]),
    "array_builtins": ("range|>map|>filter|>sort|>reduce", [1_000, 10_000, 100_000]),
    "struct_ops": ("struct/dict: N writes + keys() + sum", [5_000, 15_000, 40_000]),
    "string_ops": ("build/trim/join/replace/split strings", [3_000, 10_000, 30_000]),
}


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def affinity():
    if os.name != "nt":
        return None
    api = ctypes.WinDLL("kernel32", use_last_error=True)
    api.GetCurrentProcess.restype = ctypes.c_void_p
    api.GetProcessAffinityMask.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.POINTER(ctypes.c_size_t)]
    process, system = ctypes.c_size_t(), ctypes.c_size_t()
    if not api.GetProcessAffinityMask(api.GetCurrentProcess(), ctypes.byref(process), ctypes.byref(system)):
        raise ctypes.WinError(ctypes.get_last_error())
    return {"process_mask": process.value, "system_mask": system.value, "modified": False}


def run_once(cmd: list[str], size: int) -> tuple[float, bytes, bytes, int]:
    start = time.perf_counter()
    process = subprocess.run(cmd, input=f"{size}\n".encode(), capture_output=True, cwd=str(ROOT))
    elapsed = time.perf_counter() - start
    return elapsed, process.stdout, process.stderr, process.returncode


def normalize(raw: bytes) -> bytes:
    return raw.replace(b"\r\n", b"\n")


def measure(cmd: list[str], size: int, warmup: int, runs: int) -> dict:
    all_stdout: list[bytes] = []
    all_rc: list[int] = []
    for _ in range(warmup):
        _, out, _, rc = run_once(cmd, size)
        all_stdout.append(normalize(out))
        all_rc.append(rc)
    times: list[float] = []
    for _ in range(runs):
        elapsed, out, _, rc = run_once(cmd, size)
        times.append(elapsed)
        all_stdout.append(normalize(out))
        all_rc.append(rc)
    return {
        "median": statistics.median(times),
        "min": min(times),
        "max": max(times),
        "runs": [round(t, 6) for t in times],
        "stdout": all_stdout[-1].decode("utf-8", "replace").strip(),
        "stdout_all": [text.decode("utf-8", "replace") for text in all_stdout],
        "stdout_sha256": hashlib.sha256(b"".join(all_stdout)).hexdigest(),
        "rc_all": all_rc,
    }


def tool_version(cmd: list[str]) -> str:
    try:
        process = subprocess.run(cmd, capture_output=True, text=True, cwd=str(ROOT))
        return (process.stdout or process.stderr).strip().splitlines()[0]
    except Exception as exc:  # best effort
        return f"<unavailable: {exc}>"


def main() -> int:
    parser = argparse.ArgumentParser(description="V2 LFZ vs Python six-pair benchmark")
    parser.add_argument("--lfz", type=Path, default=DEFAULT_LFZ)
    parser.add_argument("--expected-sha", default=DEFAULT_SHA)
    parser.add_argument("--output", type=Path, default=ROOT / "Temp/V2/perf/v2-python/raw.json")
    parser.add_argument("--warmup", type=int, default=2)
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--quick", action="store_true", help="first size of each benchmark only")
    args = parser.parse_args()

    lfz_bin = args.lfz.resolve()
    output = args.output.resolve()
    assert lfz_bin.is_relative_to(ROOT), lfz_bin
    assert output.is_relative_to(ROOT) and not output.exists(), "output must be new and inside project"
    expected_sha = args.expected_sha.lower()
    assert lfz_bin.exists(), f"LFZ binary not found: {lfz_bin}"
    assert sha(lfz_bin) == expected_sha, "LFZ binary SHA mismatch"
    output.parent.mkdir(parents=True, exist_ok=True)

    env = {
        "timestamp_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "os": platform.platform(),
        "cpu": platform.processor() or platform.machine(),
        "cpu_count": os.cpu_count(),
        "python": sys.version.split()[0],
        "python_exe": sys.executable,
        "lfz": tool_version([str(lfz_bin), "--version"]),
        "rustc": tool_version(["rustc", "--version"]),
        "cargo": tool_version(["cargo", "--version"]),
        "warmup": args.warmup,
        "runs": args.runs,
        "lfz_binary": lfz_bin.relative_to(ROOT).as_posix(),
        "lfz_sha256_before": expected_sha,
        "affinity": affinity(),
        "clock": "time.perf_counter whole-process wall",
        "stdout_check": "byte-exact after CRLF normalization, every warmup and formal run",
    }

    print("=" * 78)
    print("V2 LFZ vs Python six-pair benchmark (scratch)")
    print("=" * 78)
    for key, value in env.items():
        print(f"  {key:18}: {value}")
    print()

    print("Measuring startup baseline (noop) ...")
    lfz_start = measure([str(lfz_bin), "run", str(BENCH_DIR / "fixtures" / "noop.lfz")], 0, args.warmup, max(args.runs, 7))
    py_start = measure([sys.executable, str(BENCH_DIR / "fixtures" / "noop.py")], 0, args.warmup, max(args.runs, 7))
    env["startup"] = {"lfz_median": lfz_start["median"], "python_median": py_start["median"]}
    print(f"  LFZ    noop median = {lfz_start['median'] * 1000:.2f} ms")
    print(f"  Python noop median = {py_start['median'] * 1000:.2f} ms")
    print()

    results: list[dict] = []
    header = (f"{'benchmark':<16}{'N':>10}{'LFZ med(ms)':>13}{'PY med(ms)':>12}"
              f"{'ratio':>9}{'LFZ net':>10}{'PY net':>10}{'status':>9}")
    print(header)
    print("-" * len(header))

    for name, (desc, sizes) in BENCHMARKS.items():
        picked = sizes[:1] if args.quick else sizes
        for n in picked:
            lfz = measure([str(lfz_bin), "run", str(BENCH_DIR / "lfz" / f"{name}.lfz")], n, args.warmup, args.runs)
            py = measure([sys.executable, str(BENCH_DIR / "python" / f"{name}.py")], n, args.warmup, args.runs)
            expected = py["stdout_all"][0] if py["stdout_all"] else ""
            same = (all(text == expected for text in lfz["stdout_all"])
                    and all(text == expected for text in py["stdout_all"])
                    and all(rc == 0 for rc in lfz["rc_all"] + py["rc_all"]))
            ratio = (lfz["median"] / py["median"]) if py["median"] > 0 else float("inf")
            lfz_net = max(lfz["median"] - lfz_start["median"], 0.0)
            py_net = max(py["median"] - py_start["median"], 0.0)
            status = "ok" if same else "INVALID"
            print(f"{name:<16}{n:>10}{lfz['median']*1000:>13.3f}{py['median']*1000:>12.3f}"
                  f"{ratio:>9.2f}{lfz_net*1000:>10.3f}{py_net*1000:>10.3f}{status:>9}")
            results.append({
                "benchmark": name, "description": desc, "size": n,
                "lfz": lfz, "python": py, "out_equal": same, "ratio_median": ratio,
                "lfz_net_median": lfz_net, "python_net_median": py_net,
                "net_ratio": (lfz_net / py_net) if py_net > 0 else None,
            })
            if not same:
                print(f"    !! output mismatch at {name} N={n}", file=sys.stderr)

    ok = all(row["out_equal"] for row in results)
    after = sha(lfz_bin)
    env["lfz_sha256_after"] = after
    env["lfz_sha256_unchanged"] = after == expected_sha
    print()
    print(f"All outputs matched: {ok}")
    print(f"LFZ SHA unchanged: {env['lfz_sha256_unchanged']}")

    doc = {"environment": env, "results": results}
    output.write_text(json.dumps(doc, indent=2, ensure_ascii=False), encoding="utf-8", newline="\n")
    print(f"Raw data written to {output.relative_to(ROOT).as_posix()}")
    return 0 if (ok and env["lfz_sha256_unchanged"]) else 1


if __name__ == "__main__":
    raise SystemExit(main())
