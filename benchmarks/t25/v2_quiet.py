"""V2 T25 quiet-window probe: system CPU plus old-baseline noop readiness.

Read-only probe. It never modifies the interpreters and refuses to overwrite
an existing evidence file. A failed window must be retried with a new path.
"""
import argparse
import ctypes
import ctypes.wintypes
import datetime
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
OLD = ROOT / 'Temp/T30/functional-candidate-02/lfz.exe'
OLD_SHA = 'e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194'
NOOP = 'RESULT ok=1\n'
NOOP_LIMIT_MS = 16.3071


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def system_cpu_percent(sample_seconds=0.5):
    values = [ctypes.wintypes.FILETIME() for _ in range(3)]
    if not ctypes.windll.kernel32.GetSystemTimes(*[ctypes.byref(v) for v in values]):
        raise ctypes.WinError(ctypes.get_last_error())
    before = [(v.dwHighDateTime << 32) + v.dwLowDateTime for v in values]
    time.sleep(sample_seconds)
    values = [ctypes.wintypes.FILETIME() for _ in range(3)]
    if not ctypes.windll.kernel32.GetSystemTimes(*[ctypes.byref(v) for v in values]):
        raise ctypes.WinError(ctypes.get_last_error())
    after = [(v.dwHighDateTime << 32) + v.dwLowDateTime for v in values]
    delta = [b - a for a, b in zip(before, after)]
    return 100.0 * (1.0 - delta[0] / (delta[1] + delta[2]))


def current_affinity():
    api = ctypes.WinDLL('kernel32', use_last_error=True)
    api.GetCurrentProcess.restype = ctypes.c_void_p
    api.GetProcessAffinityMask.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.POINTER(ctypes.c_size_t)]
    process, system = ctypes.c_size_t(), ctypes.c_size_t()
    if not api.GetProcessAffinityMask(api.GetCurrentProcess(), ctypes.byref(process), ctypes.byref(system)):
        raise ctypes.WinError(ctypes.get_last_error())
    return {'process_mask': process.value, 'system_mask': system.value, 'modified': False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--settle-seconds', type=float, default=2.0)
    args = parser.parse_args()
    out = args.output.resolve()
    assert out.is_relative_to(ROOT) and not out.exists()
    assert sha(OLD) == OLD_SHA, 'old baseline changed'
    work = ROOT / 'Temp/V2/perf/T25-20261204'
    work.mkdir(parents=True, exist_ok=True)
    noop = work / 'quiet-noop.lfz'
    noop.write_text('#42\nprint("RESULT ok=1")\n', encoding='utf-8', newline='\n')
    cpu = system_cpu_percent()
    env = os.environ.copy()
    env.update(TEMP=str(work), TMP=str(work), PYTHONDONTWRITEBYTECODE='1')
    time.sleep(args.settle_seconds)
    runs = []
    for index in range(9):
        assert sha(OLD) == OLD_SHA
        start = time.perf_counter_ns()
        process = subprocess.run([str(OLD), 'run', str(noop)], input=b'', capture_output=True, timeout=15, cwd=ROOT, env=env)
        elapsed_ms = (time.perf_counter_ns() - start) / 1e6
        stdout = process.stdout.decode('utf-8').replace('\r\n', '\n')
        assert process.returncode == 0 and stdout == NOOP, (process.returncode, stdout, process.stderr)
        runs.append({'phase': 'warmup' if index < 2 else 'formal', 'index': index, 'elapsed_ms': elapsed_ms})
    formal = [row['elapsed_ms'] for row in runs if row['phase'] == 'formal']
    median = statistics.median(formal)
    result = {
        'timestamp_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'system_cpu_percent_over_500ms': cpu,
        'old_sha256': sha(OLD),
        'old_noop_no_range_median_ms': median,
        'old_noop_runs_ms': runs,
        'original_noop_limit_ms': NOOP_LIMIT_MS,
        'affinity': current_affinity(),
        'settle_after_copy_seconds': args.settle_seconds,
        'thresholds': {'system_cpu_percent_below': 30, 'old_noop_median_at_or_below_ms': NOOP_LIMIT_MS},
        'ready': cpu < 30 and median <= NOOP_LIMIT_MS,
    }
    out.write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n', encoding='utf-8', newline='\n')
    print(json.dumps({key: value for key, value in result.items() if key != 'old_noop_runs_ms'}, ensure_ascii=False))
    raise SystemExit(0 if result['ready'] else 1)


if __name__ == '__main__':
    main()
