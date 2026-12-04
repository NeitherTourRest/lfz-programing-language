"""T25 V2 micro-benchmark: no-range vs ranged writes on candidate-01.

Cases: empty hot loop, ranged hot loop, recursion, for/while, map callback,
and an O(k) curve over the number k of distinct logged writes.

Protocol constants are fixed here: 2 warmup + 7 formal runs per label/case,
2 s settle after each subject copy, 15 s timeout, whole-process wall clock.
Old baseline = v1.4.0 candidate-02. Ranged cases run only on the V2 candidate,
because v1.4.0 rejects single `;`. Outputs are checked byte-for-byte.
"""
import argparse
import ctypes
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
WORK = Path(os.environ.get('V2_T25_WORK', str(ROOT / 'Temp/V2/perf/T25-20261204'))).resolve()
NEW = ROOT / 'Temp/V2/candidate-01/lfz.exe'
NEW_SHA = 'fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552'
OLD = ROOT / 'Temp/T30/functional-candidate-02/lfz.exe'
OLD_SHA = 'e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194'
WARMUP = 2
FORMAL = 7
SETTLE_SECONDS = 2.0
TIMEOUT_SECONDS = 15

N_LOOP = 300000
REC_DEPTH = 1000
REC_REPEATS = 40
MAP_N = 5000
MAP_REPEATS = 20
OK_KS = [10, 100, 1000, 4000, 8000]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def source_hashes():
    return {p.relative_to(ROOT).as_posix(): sha(p)
            for p in sorted((ROOT / 'src').glob('*.rs')) + [ROOT / 'Cargo.toml', ROOT / 'Cargo.lock']}


def current_affinity():
    if os.name != 'nt':
        return None
    api = ctypes.WinDLL('kernel32', use_last_error=True)
    api.GetCurrentProcess.restype = ctypes.c_void_p
    api.GetProcessAffinityMask.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.POINTER(ctypes.c_size_t)]
    process, system = ctypes.c_size_t(), ctypes.c_size_t()
    if not api.GetProcessAffinityMask(api.GetCurrentProcess(), ctypes.byref(process), ctypes.byref(system)):
        raise ctypes.WinError(ctypes.get_last_error())
    return {'process_mask': process.value, 'system_mask': system.value, 'modified': False}


def debug_line(filename, label, name, value):
    return f'{filename}.({label}).{name}: {value}\n'


def make_cases():
    cases = []

    def add(name, n, filename, source, stdin, expected, labels):
        cases.append({'name': name, 'n': n, 'filename': filename, 'source': source,
                      'stdin': stdin, 'expected_stdout': expected, 'labels': list(labels)})

    n = N_LOOP
    add('noop_plain', 0, 'noop_plain.lfz',
        '#42\nprint("RESULT ok=1")\n', '', 'RESULT ok=1\n', ('old', 'new'))
    add('empty_while', n, 'empty_while.lfz',
        '#42\nlet n = int(input())\nvar i = 0\nwhile i < n {\n i += 1\n}\nprint("RESULT total=${i}")\n',
        f'{n}\n', f'RESULT total={n}\n', ('old', 'new'))
    add('numeric_while', n, 'numeric_while.lfz',
        '#42\nlet n = int(input())\nvar i = 1\nvar total = 0\nwhile i <= n {\n total += i\n i += 1\n}\nprint("RESULT total=${total}")\n',
        f'{n}\n', f'RESULT total={n*(n+1)//2}\n', ('old', 'new'))
    add('for_loop', n, 'for_loop.lfz',
        '#42\nlet n = int(input())\nvar total = 0\nfor x in range(n) {\n total += x\n}\nprint("RESULT total=${total}")\n',
        f'{n}\n', f'RESULT total={n*(n-1)//2}\n', ('old', 'new'))
    rec = f'#42\nfn rec(n) {{\n if n <= 0 {{\n  return 0\n }}\n return n + rec(n - 1)\n}}\nvar total = 0\nvar r = 0\nwhile r < {REC_REPEATS} {{\n total += rec({REC_DEPTH})\n r += 1\n}}\nprint("RESULT total=${{total}}")\n'
    add('recursion', REC_DEPTH, 'recursion.lfz', rec, '',
        f'RESULT total={REC_REPEATS*REC_DEPTH*(REC_DEPTH+1)//2}\n', ('old', 'new'))
    add('map_callback', MAP_N, 'map_callback.lfz',
        f'#42\nlet n = int(input())\nvar total = 0\nvar r = 0\nwhile r < {MAP_REPEATS} {{\n total += range(n) |> map((x) => x * 2 + 1) |> reduce((a, b) => a + b, 0)\n r += 1\n}}\nprint("RESULT total=${{total}}")\n',
        f'{MAP_N}\n', f'RESULT total={MAP_REPEATS*MAP_N*MAP_N}\n', ('old', 'new'))

    # Ranged core cases (new only; v1.4.0 rejects single `;`).
    add('empty_range', 0, 'empty_range.lfz',
        '#42\n;\n;\nprint("RESULT ok=1")\n', '', 'RESULT ok=1\n', ('new',))
    add('empty_while_ranged', n, 'empty_while_ranged.lfz',
        '#42\nlet n = int(input())\nvar i = 0\n;\nwhile i < n {\n i += 1\n}\n;\nprint("RESULT total=${i}")\n',
        f'{n}\n', debug_line('empty_while_ranged.lfz', 'top', 'i', n) + f'RESULT total={n}\n', ('new',))
    add('numeric_while_ranged', n, 'numeric_while_ranged.lfz',
        '#42\nlet n = int(input())\nvar i = 1\nvar total = 0\n;\nwhile i <= n {\n total += i\n i += 1\n}\n;\nprint("RESULT total=${total}")\n',
        f'{n}\n', debug_line('numeric_while_ranged.lfz', 'top', 'total', n*(n+1)//2)
        + debug_line('numeric_while_ranged.lfz', 'top', 'i', n+1) + f'RESULT total={n*(n+1)//2}\n', ('new',))
    add('for_loop_ranged', n, 'for_loop_ranged.lfz',
        '#42\nlet n = int(input())\nvar total = 0\n;\nfor x in range(n) {\n total += x\n}\n;\nprint("RESULT total=${total}")\n',
        f'{n}\n', debug_line('for_loop_ranged.lfz', 'top', 'total', n*(n-1)//2)
        + f'RESULT total={n*(n-1)//2}\n', ('new',))
    add('recursion_ranged', REC_DEPTH, 'recursion_ranged.lfz',
        f'#42\nfn rec(n) {{\n if n <= 0 {{\n  return 0\n }}\n return n + rec(n - 1)\n}}\nvar total = 0\nvar r = 0\n;\nwhile r < {REC_REPEATS} {{\n total += rec({REC_DEPTH})\n r += 1\n}}\n;\nprint("RESULT total=${{total}}")\n',
        '', debug_line('recursion_ranged.lfz', 'top', 'total', REC_REPEATS*REC_DEPTH*(REC_DEPTH+1)//2)
        + debug_line('recursion_ranged.lfz', 'top', 'r', REC_REPEATS)
        + f'RESULT total={REC_REPEATS*REC_DEPTH*(REC_DEPTH+1)//2}\n', ('new',))
    add('map_callback_ranged', MAP_N, 'map_callback_ranged.lfz',
        f'#42\nlet n = int(input())\nvar total = 0\nvar r = 0\n;\nwhile r < {MAP_REPEATS} {{\n total += range(n) |> map((x) => x * 2 + 1) |> reduce((a, b) => a + b, 0)\n r += 1\n}}\n;\nprint("RESULT total=${{total}}")\n',
        f'{MAP_N}\n', debug_line('map_callback_ranged.lfz', 'top', 'total', MAP_REPEATS*MAP_N*MAP_N)
        + debug_line('map_callback_ranged.lfz', 'top', 'r', MAP_REPEATS)
        + f'RESULT total={MAP_REPEATS*MAP_N*MAP_N}\n', ('new',))

    # O(k): k distinct variables each written exactly once, plain vs ranged.
    for k in OK_KS:
        decls = ''.join(f'var v{i} = 0\n' for i in range(k))
        body = ''.join(f'v{i} = 0\n' for i in range(k))
        add(f'ok{k}_plain', k, f'ok{k}_plain.lfz',
            '#42\n' + decls + body + 'print("RESULT ok=1")\n', '', 'RESULT ok=1\n', ('new',))
        expected = ''.join(debug_line(f'ok{k}_ranged.lfz', 'top', f'v{i}', 0) for i in range(k)) + 'RESULT ok=1\n'
        add(f'ok{k}_ranged', k, f'ok{k}_ranged.lfz',
            '#42\n' + decls + ';\n' + body + ';\nprint("RESULT ok=1")\n', '', expected, ('new',))
    return cases


def summary(samples):
    formal = [row for row in samples if row['phase'] == 'formal']
    assert len(formal) == FORMAL
    values = [row['elapsed_ms'] for row in formal]
    return {'median_ms': statistics.median(values), 'min_ms': min(values), 'max_ms': max(values),
            'runs': formal, 'warmup_runs': [row for row in samples if row['phase'] == 'warmup']}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    out = args.output.resolve()
    assert out.is_relative_to(ROOT) and not out.exists()
    assert sha(NEW) == NEW_SHA and sha(OLD) == OLD_SHA
    assert WORK.is_relative_to(ROOT / 'Temp') and WORK != ROOT / 'Temp'
    binaries = {'old': OLD, 'new': NEW}
    hashes = {'old': OLD_SHA, 'new': NEW_SHA}
    WORK.mkdir(parents=True, exist_ok=True)
    cases = make_cases()
    for case in cases:
        path = WORK / case['filename']
        path.write_text(case['source'], encoding='utf-8', newline='\n')
    subject = WORK / 'subject.exe'
    if subject.exists():
        subject.unlink()
    env = os.environ.copy()
    env.update(TEMP=str(WORK), TMP=str(WORK), PYTHONDONTWRITEBYTECODE='1')
    start_sources = source_hashes()
    record = {
        'status': 'running',
        'timestamp_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'protocol': {'name': 'V2-T25-microbench-v1', 'warmup_runs': WARMUP, 'formal_runs': FORMAL,
                     'settle_seconds': SETTLE_SECONDS, 'timeout_seconds': TIMEOUT_SECONDS,
                     'clock': 'perf_counter_ns whole-process wall'},
        'environment': {'os': platform.platform(), 'cpu': platform.processor(), 'logical_cpus': os.cpu_count(),
                        'python': sys.version, 'python_exe': sys.executable},
        'binaries': {label: {'path': path.relative_to(ROOT).as_posix(), 'sha256': hashes[label],
                             'bytes': path.stat().st_size} for label, path in binaries.items()},
        'affinity': current_affinity(),
        'start_source_hashes': start_sources,
        'cases': {case['name']: {**case, 'source_sha256': sha(WORK / case['filename']), 'groups': {}, 'label_order': None}
                  for case in cases},
        'scratch_dir': WORK.relative_to(ROOT).as_posix(),
    }

    def save():
        out.write_text(json.dumps(record, ensure_ascii=False, indent=2) + '\n', encoding='utf-8', newline='\n')

    def measure(label, case):
        path = binaries[label]
        assert sha(path) == hashes[label]
        shutil.copyfile(path, subject)
        assert sha(subject) == hashes[label]
        time.sleep(SETTLE_SECONDS)
        samples = []
        entry = record['cases'][case['name']]
        entry['in_progress_label'] = label
        entry['in_progress_samples'] = samples
        save()
        fixture = WORK / case['filename']
        for index in range(WARMUP + FORMAL):
            assert sha(subject) == hashes[label]
            start = time.perf_counter_ns()
            process = subprocess.run([str(subject), 'run', str(fixture)], input=case['stdin'].encode('utf-8'),
                                     capture_output=True, timeout=TIMEOUT_SECONDS, cwd=ROOT, env=env)
            elapsed_ms = (time.perf_counter_ns() - start) / 1e6
            stdout = process.stdout.decode('utf-8').replace('\r\n', '\n')
            sample = {'phase': 'warmup' if index < WARMUP else 'formal', 'index': index,
                      'sha256': hashes[label], 'elapsed_ms': elapsed_ms, 'exit': process.returncode,
                      'stdout': stdout, 'stderr': process.stderr.decode('utf-8', 'replace')}
            samples.append(sample)
            save()
            if process.returncode != 0 or stdout != case['expected_stdout'] or process.stderr:
                raise AssertionError(('oracle mismatch', label, case['name'], sample))
        entry['groups'][label] = summary(samples)
        entry.pop('in_progress_label', None)
        entry.pop('in_progress_samples', None)
        save()

    try:
        save()
        for index, case in enumerate(cases):
            entry = record['cases'][case['name']]
            labels = case['labels']
            if labels == ['old', 'new']:
                order = ['old', 'new'] if index % 2 == 0 else ['new', 'old']
            else:
                order = labels
            entry['label_order'] = order
            save()
            for label in order:
                measure(label, case)
            print(case['name'], case['n'], *(f"{label}={entry['groups'][label]['median_ms']:.4f}"
                                              for label in order), flush=True)
        source_end = source_hashes()
        assert source_end == start_sources, 'source/Cargo changed during window'
        assert sha(NEW) == NEW_SHA and sha(OLD) == OLD_SHA
        record['end_source_hashes'] = source_end
        record['status'] = 'completed'
        record['finished_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()

        core_pairs = [('empty_while', 'empty_while_ranged'), ('numeric_while', 'numeric_while_ranged'),
                      ('for_loop', 'for_loop_ranged'), ('recursion', 'recursion_ranged'),
                      ('map_callback', 'map_callback_ranged')]
        comparisons = []
        for plain, ranged in core_pairs:
            plain_groups = record['cases'][plain]['groups']
            ranged_group = record['cases'][ranged]['groups']['new']
            comparisons.append({
                'plain': plain, 'ranged': ranged,
                'old_ms': plain_groups['old']['median_ms'],
                'new_plain_ms': plain_groups['new']['median_ms'],
                'new_ranged_ms': ranged_group['median_ms'],
                'new_over_old_plain': plain_groups['new']['median_ms'] / plain_groups['old']['median_ms'],
                'ranged_over_plain': ranged_group['median_ms'] / plain_groups['new']['median_ms'],
                'ranged_delta_ms': ranged_group['median_ms'] - plain_groups['new']['median_ms'],
            })
        record['core_comparisons'] = comparisons
        curve = []
        for k in OK_KS:
            plain = record['cases'][f'ok{k}_plain']['groups']['new']['median_ms']
            ranged = record['cases'][f'ok{k}_ranged']['groups']['new']['median_ms']
            curve.append({'k': k, 'plain_ms': plain, 'ranged_ms': ranged, 'delta_ms': ranged - plain,
                          'delta_per_k_ms': (ranged - plain) / k})
        record['ok_curve'] = curve
        record['ok_linear_fit'] = linear_fit([(row['k'], row['delta_ms']) for row in curve])
        save()
        print(json.dumps({'status': 'completed', 'core': comparisons, 'ok_curve': curve,
                          'ok_fit': record['ok_linear_fit']}, ensure_ascii=False, indent=2), flush=True)
    except BaseException as error:
        record['status'] = 'aborted'
        record['error'] = repr(error)
        record['finished_utc'] = datetime.datetime.now(datetime.timezone.utc).isoformat()
        save()
        raise


def linear_fit(points):
    n = len(points)
    mean_x = sum(x for x, _ in points) / n
    mean_y = sum(y for _, y in points) / n
    sxx = sum((x - mean_x) ** 2 for x, _ in points)
    sxy = sum((x - mean_x) * (y - mean_y) for x, y in points)
    slope = sxy / sxx
    intercept = mean_y - slope * mean_x
    ss_tot = sum((y - mean_y) ** 2 for _, y in points)
    ss_res = sum((y - (slope * x + intercept)) ** 2 for x, y in points)
    r2 = 1 - ss_res / ss_tot if ss_tot else 1.0
    return {'slope_ms_per_write': slope, 'intercept_ms': intercept, 'r_squared': r2}


if __name__ == '__main__':
    main()
