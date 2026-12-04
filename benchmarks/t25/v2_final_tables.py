"""Render final candidate-02 tables (R304 + T25) for V2-performance-final.md."""
import argparse
import json
from pathlib import Path


def load(path):
    return json.loads(Path(path).read_text(encoding='utf-8'))


def r304_table(window):
    rows = ['| # | item | n | old | t12 | new | new min-max | limit | margin | new/old | new/t12 | status |',
            '|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---|']
    for index, row in enumerate(window['cases'], 1):
        new = row['groups']['new']
        limit = row['original_fixed_limit_ms']
        rows.append('| {i} | {name} | {n} | {old:.4f} | {t12:.4f} | **{new:.4f}** | {lo:.4f}-{hi:.4f} | {limit:.4f} | {margin:+.4f} | {ro:.4f} | {rt:.4f} | {status} |'.format(
            i=index, name=row['name'], n=row['n'], old=row['groups']['old']['median_ms'],
            t12=row['groups']['t12']['median_ms'], new=new['median_ms'], lo=new['min_ms'], hi=new['max_ms'],
            limit=limit, margin=limit - new['median_ms'], ro=row['new_over_old'],
            rt=row['new_over_t12'], status=row['absolute_status']))
    return '\n'.join(rows)


def compare_table(t30, c01, a, b):
    t30_by = {(r['name'], r['n']): r for r in t30['cases']}
    c01_by = {(r['name'], r['n']): r for r in c01['cases']}
    a_by = {(r['name'], r['n']): r for r in a['cases']}
    b_by = {(r['name'], r['n']): r for r in b['cases']}
    rows = ['| item | n | limit | T30 cand-02 | cand-01 d | c01 status | final A | A status | final B | B status |',
            '|---|---:|---:|---:|---:|---|---:|---|---:|---|']
    for key in a_by:
        rows.append('| {name} | {n} | {limit:.4f} | {t30:.4f} | {c01:.4f} | {cs} | {a:.4f} | {as_} | {b:.4f} | {bs} |'.format(
            name=key[0], n=key[1], limit=a_by[key]['original_fixed_limit_ms'],
            t30=t30_by[key]['groups']['new']['median_ms'], c01=c01_by[key]['groups']['new']['median_ms'],
            cs=c01_by[key]['absolute_status'], a=a_by[key]['groups']['new']['median_ms'],
            as_=a_by[key]['absolute_status'], b=b_by[key]['groups']['new']['median_ms'],
            bs=b_by[key]['absolute_status']))
    return '\n'.join(rows)


def wins(pair):
    formal = {}
    for sample in pair['samples']:
        if sample['phase'] == 'formal':
            formal.setdefault(sample['pair_index'], {})[sample['side']] = sample['elapsed_ms']
    ratios = [formal[i]['b'] / formal[i]['a'] for i in sorted(formal)]
    return sum(r > 1 for r in ratios)


def t25_tables(final, c01):
    f = {p['name']: p for p in final['pairs']}
    c = {p['name']: p for p in c01['pairs']}
    old_rows = ['| workload (no range) | old | final new | final new/old | final B>A | cand-01 new/old | cand-01 B>A |',
                '|---|---:|---:|---:|---:|---:|---:|']
    for name in ('noop_plain', 'empty_while', 'numeric_while', 'for_loop', 'recursion', 'map_callback'):
        key = 'old_vs_new_' + name
        old_rows.append('| {name} | {old:.4f} | {new:.4f} | {ratio:.4f} | {w}/7 | {cr:.4f} | {cw}/7 |'.format(
            name=name, old=f[key]['side_a_median_ms'], new=f[key]['side_b_median_ms'],
            ratio=f[key]['ratio_b_over_a'], w=wins(f[key]), cr=c[key]['ratio_b_over_a'], cw=wins(c[key])))
    range_rows = ['| workload | final plain | final ranged | final ranged/plain | final delta | final B>A | cand-01 ranged/plain |',
                  '|---|---:|---:|---:|---:|---:|---:|']
    for name in ('empty_while', 'numeric_while', 'for_loop', 'recursion', 'map_callback'):
        key = 'plain_vs_ranged_' + name
        range_rows.append('| {name} | {plain:.4f} | {ranged:.4f} | {ratio:.4f} | {delta:+.4f} | {w}/7 | {cr:.4f} |'.format(
            name=name, plain=f[key]['side_a_median_ms'], ranged=f[key]['side_b_median_ms'],
            ratio=f[key]['ratio_b_over_a'], delta=f[key]['delta_b_minus_a_ms'], w=wins(f[key]),
            cr=c[key]['ratio_b_over_a']))
    ok_rows = ['| k | final plain | final ranged | final ranged/plain | final delta | final B>A | cand-01 ranged/plain |',
               '|---:|---:|---:|---:|---:|---:|---:|']
    for k in (10, 100, 1000, 4000, 8000):
        key = f'ok{k}'
        ok_rows.append('| {k} | {plain:.4f} | {ranged:.4f} | {ratio:.4f} | {delta:+.4f} | {w}/7 | {cr:.4f} |'.format(
            k=k, plain=f[key]['side_a_median_ms'], ranged=f[key]['side_b_median_ms'],
            ratio=f[key]['ratio_b_over_a'], delta=f[key]['delta_b_minus_a_ms'], w=wins(f[key]),
            cr=c[key]['ratio_b_over_a']))
    return '\n'.join(old_rows), '\n'.join(range_rows), '\n'.join(ok_rows), f


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--t30', type=Path, required=True)
    parser.add_argument('--c01', type=Path, required=True)
    parser.add_argument('--final-a', type=Path, required=True)
    parser.add_argument('--final-b', type=Path, required=True)
    parser.add_argument('--final-t25', type=Path, required=True)
    parser.add_argument('--c01-t25', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    t30 = load(args.t30)
    c01 = load(args.c01)
    a = load(args.final_a)
    b = load(args.final_b)
    final_t25 = load(args.final_t25)
    c01_t25 = load(args.c01_t25)
    old_t, range_t, ok_t, fpairs = t25_tables(final_t25, c01_t25)
    text = '\n\n'.join([
        '### R304 final window A (`final-r304`)',
        r304_table(a),
        '### R304 confirmation window B (`final-r304b`)',
        r304_table(b),
        '### Candidate-02 vs candidate-01/T30 (new median ms, protocol status)',
        compare_table(t30, c01, a, b),
        '### T25 final: no range, old vs candidate-02 (interleaved)',
        old_t,
        '### T25 final: plain vs ranged, candidate-02 (interleaved)',
        range_t,
        '### T25 final: O(k), candidate-02 (interleaved)',
        ok_t,
    ]) + '\n'
    args.out.write_text(text, encoding='utf-8', newline='\n')
    print(text)


if __name__ == '__main__':
    main()
