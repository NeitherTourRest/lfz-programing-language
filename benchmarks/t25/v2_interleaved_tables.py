"""Render markdown tables from v2_interleaved.py and v2_bench.py windows."""
import argparse
import json
from pathlib import Path


def load(path):
    return json.loads(Path(path).read_text(encoding='utf-8'))


def wins(pair):
    formal = {}
    for sample in pair['samples']:
        if sample['phase'] == 'formal':
            formal.setdefault(sample['pair_index'], {})[sample['side']] = sample['elapsed_ms']
    ratios = [formal[i]['b'] / formal[i]['a'] for i in sorted(formal)]
    return sum(r > 1 for r in ratios), ratios


def interleaved_tables(window):
    old_rows = ['| workload (no range) | v1.4.0 old | V2 candidate | new/old | paired B>A |',
                '|---|---:|---:|---:|---:|']
    range_rows = ['| workload | plain | ranged | ranged/plain | delta | paired B>A |',
                  '|---|---:|---:|---:|---:|---:|']
    ok_rows = ['| k distinct writes | plain | ranged | ranged/plain | delta | paired B>A |',
               '|---:|---:|---:|---:|---:|---:|']
    for pair in window['pairs']:
        count, _ = wins(pair)
        family = pair['family']
        if family == 'old_vs_new':
            old_rows.append('| {name} | {old:.4f} | {new:.4f} | {ratio:.4f} | {wins}/7 |'.format(
                name=pair['name'].replace('old_vs_new_', ''), old=pair['side_a_median_ms'],
                new=pair['side_b_median_ms'], ratio=pair['ratio_b_over_a'], wins=count))
        elif family == 'plain_vs_ranged':
            range_rows.append('| {name} | {plain:.4f} | {ranged:.4f} | {ratio:.4f} | {delta:+.4f} | {wins}/7 |'.format(
                name=pair['name'].replace('plain_vs_ranged_', ''), plain=pair['side_a_median_ms'],
                ranged=pair['side_b_median_ms'], ratio=pair['ratio_b_over_a'],
                delta=pair['delta_b_minus_a_ms'], wins=count))
        elif family == 'ok':
            ok_rows.append('| {k} | {plain:.4f} | {ranged:.4f} | {ratio:.4f} | {delta:+.4f} | {wins}/7 |'.format(
                k=pair['name'][2:], plain=pair['side_a_median_ms'], ranged=pair['side_b_median_ms'],
                ratio=pair['ratio_b_over_a'], delta=pair['delta_b_minus_a_ms'], wins=count))
    return '\n'.join(old_rows), '\n'.join(range_rows), '\n'.join(ok_rows)


def r304_table(window):
    rows = ['| # | item | n | old | t12 | new | new min–max | limit | margin | new/old | new/t12 | status |',
            '|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---|']
    for index, row in enumerate(window['cases'], 1):
        new = row['groups']['new']
        limit = row['original_fixed_limit_ms']
        rows.append('| {index} | {name} | {n} | {old:.4f} | {t12:.4f} | **{new:.4f}** | {lo:.4f}–{hi:.4f} | {limit:.4f} | {margin:+.4f} | {ro:.4f} | {rt:.4f} | {status} |'.format(
            index=index, name=row['name'], n=row['n'], old=row['groups']['old']['median_ms'],
            t12=row['groups']['t12']['median_ms'], new=new['median_ms'], lo=new['min_ms'], hi=new['max_ms'],
            limit=limit, margin=limit - new['median_ms'], ro=row['new_over_old'],
            rt=row['new_over_t12'], status=row['absolute_status']))
    return '\n'.join(rows)


def capability_table(window):
    rows = ['| capability | n | t12 | new | new/t12 |', '|---|---:|---:|---:|---:|']
    for row in window['capabilities']:
        rows.append('| {name} | {n} | {t12:.4f} | {new:.4f} | {ratio:.4f} |'.format(
            name=row['name'], n=row['n'], t12=row['groups']['t12']['median_ms'],
            new=row['groups']['new']['median_ms'], ratio=row['new_over_t12']))
    rows.append('| dist numeric_loop 500000 (probe) | 500000 | — | {new:.4f} | — |'.format(new=window['dist_path_probe']['median_ms']))
    return '\n'.join(rows)


def stability_table(windows):
    rows = ['| item | n | limit | b new | b | c new | c | d new | d |',
            '|---|---:|---:|---:|---|---:|---|---:|---|']
    by = {w: {(r['name'], r['n']): r for r in window['cases']} for w, window in windows.items()}
    for key in by['b']:
        row = ['| {name} | {n} | {limit:.4f} |'.format(name=key[0], n=key[1], limit=by['b'][key]['original_fixed_limit_ms'])]
        for w in ('b', 'c', 'd'):
            entry = by[w][key]
            row.append(' {new:.4f} | {status} |'.format(new=entry['groups']['new']['median_ms'], status=entry['absolute_status']))
        rows.append(''.join(row))
    return '\n'.join(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--r304', type=Path, required=True)
    parser.add_argument('--interleaved', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    r304 = load(args.r304)
    inter = load(args.interleaved)
    old_t, range_t, ok_t = interleaved_tables(inter)
    base = args.r304.parent.parent
    windows = {letter: load(base / f'R304-20261204{letter}' / 'window.json') for letter in ('b', 'c', 'd')}
    text = '\n\n'.join([
        '### R304 primary window d — 19 items (wall median ms)',
        r304_table(r304),
        '### R304 reproducibility across windows b/c/d (new median ms / protocol status)',
        stability_table(windows),
        '### Capability groups (descriptive; not part of the 19-item gate)',
        capability_table(r304),
        '### T25 no-range: v1.4.0 old vs V2 candidate (interleaved, 7 formal pairs)',
        old_t,
        '### T25 active range: plain vs ranged, V2 candidate (interleaved)',
        range_t,
        '### T25 O(k): k distinct logged writes (interleaved)',
        ok_t,
    ]) + '\n'
    args.out.write_text(text, encoding='utf-8', newline='\n')
    print(text)


if __name__ == '__main__':
    main()
