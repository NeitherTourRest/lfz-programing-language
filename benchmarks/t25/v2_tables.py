"""Render markdown tables from the V2 R304 window and T25 window JSON files.

Read-only: it never launches an interpreter.
"""
import argparse
import json
from pathlib import Path


def load(path):
    return json.loads(Path(path).read_text(encoding='utf-8'))


def r304_table(window):
    rows = ['| # | item | n | old | t12 | new | new min–max | fixed limit | margin | new/old | new/t12 | status |',
            '|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---|']
    for index, row in enumerate(window['cases'], 1):
        groups = row['groups']
        new = groups['new']
        limit = row['original_fixed_limit_ms']
        rows.append('| {index} | {name} | {n} | {old:.4f} | {t12:.4f} | **{new:.4f}** | {lo:.4f}–{hi:.4f} | {limit:.4f} | {margin:.4f} | {ratio_old:.4f} | {ratio_t12:.4f} | {status} |'.format(
            index=index, name=row['name'], n=row['n'], old=groups['old']['median_ms'],
            t12=groups['t12']['median_ms'], new=new['median_ms'], lo=new['min_ms'], hi=new['max_ms'],
            limit=limit, margin=limit - new['median_ms'], ratio_old=row['new_over_old'],
            ratio_t12=row['new_over_t12'], status=row['absolute_status']))
    return '\n'.join(rows)


def capability_table(window):
    rows = ['| capability | n | t12 | new | new/t12 |', '|---|---:|---:|---:|---:|']
    for row in window['capabilities']:
        groups = row['groups']
        rows.append('| {name} | {n} | {t12:.4f} | {new:.4f} | {ratio:.4f} |'.format(
            name=row['name'], n=row['n'], t12=groups['t12']['median_ms'],
            new=groups['new']['median_ms'], ratio=row['new_over_t12']))
    probe = window['dist_path_probe']
    rows.append('| dist_numeric_loop | 500000 | — | {new:.4f} | — |'.format(new=probe['median_ms']))
    return '\n'.join(rows)


def t25_tables(window):
    core = ['| workload | old (v1.4.0) | new plain | new ranged | new plain/old | ranged/plain | ranged delta |',
            '|---|---:|---:|---:|---:|---:|---:|']
    for row in window['core_comparisons']:
        core.append('| {plain} | {old:.4f} | {plain_ms:.4f} | {ranged:.4f} | {ratio_old:.4f} | {ratio_ranged:.4f} | {delta:.4f} |'.format(
            plain=row['plain'], old=row['old_ms'], plain_ms=row['new_plain_ms'], ranged=row['new_ranged_ms'],
            ratio_old=row['new_over_old_plain'], ratio_ranged=row['ranged_over_plain'], delta=row['ranged_delta_ms']))
    curve = ['| k (logged writes) | plain | ranged | delta | delta/k |',
             '|---:|---:|---:|---:|---:|']
    for row in window['ok_curve']:
        curve.append('| {k} | {plain:.4f} | {ranged:.4f} | {delta:.4f} | {per:.6f} |'.format(
            k=row['k'], plain=row['plain_ms'], ranged=row['ranged_ms'], delta=row['delta_ms'], per=row['delta_per_k_ms']))
    fit = window['ok_linear_fit']
    curve.append('')
    curve.append('Linear fit: slope = {slope:.6f} ms/write, intercept = {intercept:.4f} ms, R² = {r2:.6f}.'.format(
        slope=fit['slope_ms_per_write'], intercept=fit['intercept_ms'], r2=fit['r_squared']))
    return '\n'.join(core), '\n'.join(curve)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--r304', type=Path, required=True)
    parser.add_argument('--t25', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    r304 = load(args.r304)
    t25 = load(args.t25)
    core, curve = t25_tables(t25)
    text = '\n\n'.join([
        '### R304 19 items (wall median ms)',
        r304_table(r304),
        '### Capability groups (descriptive, not part of the 19-item gate)',
        capability_table(r304),
        '### T25 core (wall median ms)',
        core,
        '### T25 O(k) curve',
        curve,
    ]) + '\n'
    args.out.write_text(text, encoding='utf-8', newline='\n')
    print(text)


if __name__ == '__main__':
    main()
