"""T25 interleaved fair comparison for V2 candidate-01.

Unlike v2_bench.py (label blocks), this harness alternates the two sides
sample by sample inside one loop, so slow periods affect both sides equally.
Three pair families:
  * old (v1.4.0 candidate-02) vs new candidate-01, no-range workloads;
  * new plain vs new ranged, same workload;
  * O(k): new plain vs new ranged for k distinct logged writes.

2 warmup pairs + 7 formal pairs, 2 s settle once after copying both subjects,
15 s timeout, whole-process wall clock, byte-exact stdout checks.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
WORK = Path(os.environ.get('V2_T25_WORK', str(ROOT / 'Temp/V2/perf/T25-interleaved'))).resolve()
NEW = ROOT / 'Temp/V2/candidate-01/lfz.exe'
NEW_SHA = 'fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552'
OLD = ROOT / 'Temp/T30/functional-candidate-02/lfz.exe'
OLD_SHA = 'e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194'
WARMUP = 2
FORMAL = 7
SETTLE_SECONDS = 2.0
TIMEOUT_SECONDS = 15
OK_KS = [10, 100, 1000, 4000, 8000]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load_cases():
    sys.path.insert(0, str(ROOT / 'benchmarks/t25'))
    import v2_bench
    return {case['name']: case for case in v2_bench.make_cases()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    out = args.output.resolve()
    assert out.is_relative_to(ROOT) and WORK.is_relative_to(ROOT / 'Temp') and not out.exists()
    assert sha(NEW) == NEW_SHA and sha(OLD) == OLD_SHA
    WORK.mkdir(parents=True, exist_ok=True)
    cases = load_cases()
    for case in cases.values():
        (WORK / case['filename']).write_text(case['source'], encoding='utf-8', newline='\n')
    subjects = {'old': WORK / 'subject-old.exe', 'new': WORK / 'subject-new.exe'}
    shutil.copyfile(OLD, subjects['old'])
    shutil.copyfile(NEW, subjects['new'])
    time.sleep(SETTLE_SECONDS)

    pairs = []
    for name in ('noop_plain', 'empty_while', 'numeric_while', 'for_loop', 'recursion', 'map_callback'):
        pairs.append({'name': 'old_vs_new_' + name, 'family': 'old_vs_new', 'side_a': ('old', name), 'side_b': ('new', name),
                      'expected_a': cases[name]['expected_stdout'], 'expected_b': cases[name]['expected_stdout'],
                      'stdin_a': cases[name]['stdin'], 'stdin_b': cases[name]['stdin']})
    for plain, ranged in (('empty_while', 'empty_while_ranged'), ('numeric_while', 'numeric_while_ranged'),
                          ('for_loop', 'for_loop_ranged'), ('recursion', 'recursion_ranged'),
                          ('map_callback', 'map_callback_ranged')):
        pairs.append({'name': 'plain_vs_ranged_' + plain, 'family': 'plain_vs_ranged', 'side_a': ('new', plain), 'side_b': ('new', ranged),
                      'expected_a': cases[plain]['expected_stdout'], 'expected_b': cases[ranged]['expected_stdout'],
                      'stdin_a': cases[plain]['stdin'], 'stdin_b': cases[ranged]['stdin']})
    for k in OK_KS:
        plain, ranged = f'ok{k}_plain', f'ok{k}_ranged'
        pairs.append({'name': f'ok{k}', 'family': 'ok', 'side_a': ('new', plain), 'side_b': ('new', ranged),
                      'expected_a': cases[plain]['expected_stdout'], 'expected_b': cases[ranged]['expected_stdout'],
                      'stdin_a': cases[plain]['stdin'], 'stdin_b': cases[ranged]['stdin']})

    env = os.environ.copy()
    env.update(TEMP=str(WORK), TMP=str(WORK), PYTHONDONTWRITEBYTECODE='1')
    hashes = {'old': OLD_SHA, 'new': NEW_SHA}
    record = {'status': 'running', 'protocol': {'name': 'V2-T25-interleaved-v1', 'warmup_pairs': WARMUP,
              'formal_pairs': FORMAL, 'settle_seconds': SETTLE_SECONDS, 'timeout_seconds': TIMEOUT_SECONDS,
              'clock': 'perf_counter_ns whole-process wall'}, 'affinity_modified': False,
              'binaries': {'old': {'sha256': OLD_SHA, 'bytes': OLD.stat().st_size},
                           'new': {'sha256': NEW_SHA, 'bytes': NEW.stat().st_size}},
              'pairs': []}

    def save():
        out.write_text(json.dumps(record, ensure_ascii=False, indent=2) + '\n', encoding='utf-8', newline='\n')

    def run(side, expected, stdin):
        label, case_name = side
        subject = subjects[label]
        assert sha(subject) == hashes[label]
        fixture = WORK / cases[case_name]['filename']
        start = time.perf_counter_ns()
        process = subprocess.run([str(subject), 'run', str(fixture)], input=stdin.encode('utf-8'),
                                 capture_output=True, timeout=TIMEOUT_SECONDS, cwd=ROOT, env=env)
        elapsed_ms = (time.perf_counter_ns() - start) / 1e6
        stdout = process.stdout.decode('utf-8').replace('\r\n', '\n')
        if process.returncode != 0 or stdout != expected or process.stderr:
            raise AssertionError(('oracle mismatch', label, case_name, process.returncode, stdout, process.stderr))
        return {'label': label, 'case': case_name, 'elapsed_ms': elapsed_ms, 'exit': process.returncode}

    try:
        save()
        for pair in pairs:
            entry = {**pair, 'samples': [], 'a': [], 'b': []}
            record['pairs'].append(entry)
            for index in range(WARMUP + FORMAL):
                phase = 'warmup' if index < WARMUP else 'formal'
                order = ('a', 'b') if index % 2 == 0 else ('b', 'a')
                for side_key in order:
                    side = pair['side_a'] if side_key == 'a' else pair['side_b']
                    expected = pair['expected_a'] if side_key == 'a' else pair['expected_b']
                    stdin = pair['stdin_a'] if side_key == 'a' else pair['stdin_b']
                    sample = run(side, expected, stdin)
                    sample.update(phase=phase, pair_index=index, side=side_key)
                    entry['samples'].append(sample)
                    entry[side_key].append(sample)
                    save()
            for side_key, side_name in (('a', 'side_a'), ('b', 'side_b')):
                values = [row['elapsed_ms'] for row in entry[side_key] if row['phase'] == 'formal']
                assert len(values) == FORMAL
                entry[side_name + '_median_ms'] = statistics.median(values)
                entry[side_name + '_min_ms'] = min(values)
                entry[side_name + '_max_ms'] = max(values)
            entry['ratio_b_over_a'] = entry['side_b_median_ms'] / entry['side_a_median_ms']
            entry['delta_b_minus_a_ms'] = entry['side_b_median_ms'] - entry['side_a_median_ms']
            save()
            print(pair['name'], f"{entry['side_a_median_ms']:.4f} {entry['side_b_median_ms']:.4f} ratio={entry['ratio_b_over_a']:.4f}", flush=True)
        assert sha(NEW) == NEW_SHA and sha(OLD) == OLD_SHA
        record['status'] = 'completed'
        save()
    except BaseException as error:
        record['status'] = 'aborted'
        record['error'] = repr(error)
        save()
        raise


if __name__ == '__main__':
    main()
