"""sortviz V2 自检：固定 golden（最终候选 02）+ 150 次属性自测 + 机器通道 + 坏参数。

v2 迁移说明
-----------
v1 的 `;;`（全量变量快照）在 v2 已废止：`;` 只记录“范围内的数据写入”，
对“打印此刻已存在的配置变量”并不等价，机械替换会静默输出零行。因此
`app/sortviz.lfz` 的配置快照改为显式 `print`（前 6 行输出**有意变化**）。
旧脚本“v1.3.0 源码 + 1.0.1 旧 exe 逐字节相同”的活体比对因此不再适用：

- V1 输出留档：`app/golden/v1/`（历史证据，V2 下不再要求相等）；
- V2 固定 golden：`app/golden/v2/`（含候选 SHA、输入 argv、stdout SHA256/字节数）。
  golden 字节在候选 01（`fa351b1d…`）与最终候选 02（`7088db02…`）上**逐字节一致**。

本脚本只读应用源码与候选二进制，输出报告必须是尚不存在的项目内新路径。
默认解释器为发布物 `dist/lfz.exe`（`lfz 2.0.0`）；V1 历史复跑默认使用
`dist/archive/lfz-v1.4.0.exe`（存在时）并校验其 SHA，绝不用 V2 冒充 V1。
`--record-golden` 只用于经评审的有意输出变更：它重写 `app/golden/v2/`。
"""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
GOLDEN_V1 = ROOT / 'app/golden/v1'
GOLDEN_V2 = ROOT / 'app/golden/v2'
FROZEN_CANDIDATE_SHA = '7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39'
# V1 遗留归档（release-manager 用旧 dist 生成）：只接受这一份 v1.4.0 二进制。
# 防止发布后 dist/ 已换成 V2，却仍被当成 V1 复跑历史 golden。
LEGACY_V1_SHA = 'e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194'
LEGACY_V1_PATH_HINT = 'dist/archive/lfz-v1.4.0.exe'
CUSTOM_FLAGS = ['--small', '4', '--big', '30', '--seed', '7', '--no-frames']
BAD_FLAGS = [['--small'], ['--small', '0'], ['--small', '101'], ['--big', '0'],
             ['--big', '2001'], ['--seed', 'bad'], ['--unknown'], ['--no-frames', '--no-frames']]


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def source_sha256(path):
    """源码哈希按 CRLF→LF 归一：仓库 blob 为 LF，Windows 工作树受 core.autocrlf 影响。"""
    return sha256(path.read_bytes().replace(b'\r\n', b'\n'))


def run(cmd, env, timeout=120):
    return subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, timeout=timeout)


def run_case(exe, args, env, timeout=120):
    return run([str(exe)] + args, env, timeout)


def load_golden(name):
    manifest = json.loads((GOLDEN_V2 / 'manifest.json').read_text(encoding='utf-8'))
    entry = next(e for e in manifest['entries'] if e['name'] == name)
    data = (GOLDEN_V2 / entry['path']).read_bytes()
    assert sha256(data) == entry['stdout_sha256'], f'golden {name}: sha256 mismatch'
    assert len(data) == entry['stdout_bytes'], f'golden {name}: byte size mismatch'
    return data, entry


def record_golden(exe, candidate_sha, source_sha, outputs):
    GOLDEN_V2.mkdir(parents=True, exist_ok=True)
    entries = []
    for name, argv, data in outputs:
        path = f'{name}.stdout'
        (GOLDEN_V2 / path).write_bytes(data)
        entries.append({'name': name, 'argv': argv, 'path': path,
                        'stdout_sha256': sha256(data), 'stdout_bytes': len(data)})
    manifest = {
        'schema': 'LFZ-V2-sortviz-golden-v1',
        'language': 'LFZ v2.0.0',
        'candidate_sha256': candidate_sha,
        'source_sha256': source_sha,
        'source_hash_normalization': 'CRLF->LF (repo blob is LF; Windows worktree may be CRLF)',
        'source_path': 'app/sortviz.lfz',
        'v1_history': 'app/golden/v1/（v1 `;;` 输出留档，V2 不要求相等）',
        'entries': entries,
    }
    (GOLDEN_V2 / 'manifest.json').write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print(json.dumps({'golden': str(GOLDEN_V2), 'entries': [e['name'] for e in entries]},
                     ensure_ascii=False))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--lfz', default='dist/lfz.exe',
                        help='V2 解释器（默认发布物 dist/lfz.exe，lfz 2.0.0）')
    parser.add_argument('--expected-sha', default=FROZEN_CANDIDATE_SHA,
                        help='要求的发布物 SHA256（换候选时显式传入）')
    parser.add_argument('--output', default='Temp/app-verify/sortviz-check-v2.json',
                        help='自检报告路径，必须是尚不存在的项目内路径')
    parser.add_argument('--record-golden', action='store_true',
                        help='重建 app/golden/v2/（仅用于经评审的有意输出变更）')
    default_legacy = LEGACY_V1_PATH_HINT if (ROOT / LEGACY_V1_PATH_HINT).is_file() else None
    parser.add_argument('--legacy-v1-exe', default=default_legacy,
                        help=f'可选：v1.4.0 归档（默认自动使用存在的 {LEGACY_V1_PATH_HINT}），'
                             '复跑 app/golden/v1/ 历史留档；SHA 必须为 v1.4.0，不能用 V2 候选冒充')
    parser.add_argument('--no-legacy-v1', action='store_true',
                        help='跳过 V1 历史复跑（默认在归档存在时自动包含；无归档时本来就跳过）')
    args = parser.parse_args()
    if args.no_legacy_v1:
        args.legacy_v1_exe = None

    exe = (ROOT / args.lfz).resolve()
    report_path = (ROOT / args.output).resolve()
    if not exe.is_file():
        parser.error(f'lfz binary not found: {exe}')
    if not report_path.is_relative_to(ROOT):
        parser.error('output must be inside the project')
    if report_path.exists():
        parser.error('output must be a new path (evidence is never overwritten)')

    candidate_before = sha256(exe.read_bytes())
    assert candidate_before == args.expected_sha.lower(), (
        f'candidate sha256 {candidate_before} != expected {args.expected_sha}')
    source_path = ROOT / 'app/sortviz.lfz'
    source_sha = source_sha256(source_path)

    tmp_root = ROOT / 'Temp/app-verify'
    tmp_root.mkdir(parents=True, exist_ok=True)
    checks = []
    with tempfile.TemporaryDirectory(prefix='sortviz-v2-', dir=tmp_root) as folder:
        env = dict(os.environ, TEMP=folder, TMP=folder)

        # ---- 0. 主运行（golden 比对与可复现性共用；记录模式下先重写 golden） ----
        default = run_case(exe, ['run', 'app/sortviz.lfz'], env)
        assert default.returncode == 0 and not default.stderr, default.stderr.decode('utf-8', 'replace')
        custom = run_case(exe, ['run', 'app/sortviz.lfz', '--'] + CUSTOM_FLAGS, env)
        repeated = run_case(exe, ['run', 'app/sortviz.lfz', '--'] + CUSTOM_FLAGS, env)
        assert custom.returncode == repeated.returncode == 0
        assert not custom.stderr and not repeated.stderr
        assert custom.stdout == repeated.stdout, 'custom stdout not reproducible'
        if args.record_golden:
            record_golden(exe, candidate_before, source_sha,
                          [('default', [], default.stdout),
                           ('custom', CUSTOM_FLAGS, custom.stdout)])

        # ---- 1. 默认运行：固定 golden 字节比对 + 结构/自测断言 ----
        default_text = default.stdout.decode('utf-8')
        default_golden, default_entry = load_golden('default')
        assert default.stdout == default_golden, 'default stdout differs from V2 golden'
        checks.append({'name': 'default_matches_v2_golden', 'pass': True,
                       'golden_sha256': default_entry['stdout_sha256'],
                       'stdout_sha256': sha256(default.stdout), 'stdout_bytes': len(default.stdout)})
        assert '自测 150 次排序，失败 0 次' in default_text
        checks.append({'name': 'default_150_selfchecks_zero_failures', 'pass': True,
                       'assertion': '自测 150 次排序，失败 0 次'})
        for marker in ('阶段 1', '阶段 2', '阶段 3', '完成：5 种算法全部通过正确性校验'):
            assert marker in default_text, marker
        assert default_text.count('[校验通过]') == 10, default_text.count('[校验通过]')
        checks.append({'name': 'default_structure_5_algorithms_3_stages', 'pass': True,
                       'algorithms_verified': 10, 'markers': 4})

        # ---- 2. 自定义参数：与 golden 一致 + 可复现（上面已跑两遍） + 参数真的生效 ----
        custom_text = custom.stdout.decode('utf-8')
        custom_golden, custom_entry = load_golden('custom')
        assert custom.stdout == custom_golden, 'custom stdout differs from V2 golden'
        checks.append({'name': 'custom_matches_v2_golden_and_reproducible', 'pass': True,
                       'golden_sha256': custom_entry['stdout_sha256'],
                       'stdout_sha256': sha256(custom.stdout), 'stdout_bytes': len(custom.stdout)})
        assert 'N_SMALL=4  N_BIG=30  SEED=7' in custom_text
        assert 'SHOW_FRAMES=false' in custom_text and 'bubble t=0' not in custom_text
        assert '自测 150 次排序，失败 0 次' in custom_text
        checks.append({'name': 'custom_flags_effective_no_frames_150_selfchecks', 'pass': True,
                       'command': [args.lfz, 'run', 'app/sortviz.lfz', '--'] + CUSTOM_FLAGS})

        # ---- 3. 机器通道：stdout 只状态 JSON，业务输出进 stderr ----
        machine = run_case(exe, ['--json', 'run', 'app/sortviz.lfz', '--'] + CUSTOM_FLAGS, env)
        assert machine.returncode == 0 and machine.stdout == b'{"ok":true}\n'
        assert machine.stderr == custom.stdout
        checks.append({'name': 'machine_channels', 'pass': True,
                       'stdout': machine.stdout.decode('utf-8')})

        # ---- 4. 坏参数：exit 2、stdout 空、stderr 有诊断 ----
        for flags in BAD_FLAGS:
            result = run_case(exe, ['run', 'app/sortviz.lfz', '--'] + flags, env, timeout=30)
            assert result.returncode == 2 and not result.stdout, flags
            assert result.stderr, flags
            checks.append({'name': 'reject_' + '_'.join(flags), 'pass': True,
                           'exit': result.returncode,
                           'stderr_tail': result.stderr.decode('utf-8', 'replace').strip().splitlines()[-1]})

        # ---- 5. V1 历史留档（可选）：v1 源码 + v1.4.0 归档 vs app/golden/v1/ ----
        if args.legacy_v1_exe:
            before = (ROOT / args.legacy_v1_exe).resolve()
            if not before.is_file():
                parser.error(f'--legacy-v1-exe not found: {before}（归档提示：{LEGACY_V1_PATH_HINT}）')
            legacy_sha = sha256(before.read_bytes())
            if legacy_sha != LEGACY_V1_SHA:
                parser.error(
                    f'--legacy-v1-exe 必须是 v1.4.0（SHA {LEGACY_V1_SHA}），实际 {legacy_sha}；'
                    '发布后 dist/lfz.exe 已是 V2，不能拿来复跑 V1 历史 golden。'
                    f'请用 release-manager 归档的 {LEGACY_V1_PATH_HINT} 或省略该参数。')
            legacy_source = Path(folder) / 'sortviz-v1.3.0.lfz'
            legacy_source.write_bytes(subprocess.run(
                ['git', 'show', 'v1.3.0:app/sortviz.lfz'], cwd=ROOT,
                capture_output=True, check=True).stdout)
            legacy = run([str(before), 'run', str(legacy_source)], env, timeout=60)
            legacy_golden = (GOLDEN_V1 / 'default.stdout').read_bytes()
            legacy_manifest = json.loads((GOLDEN_V1 / 'manifest.json').read_text(encoding='utf-8'))
            assert legacy.returncode == 0 and not legacy.stderr
            assert legacy.stdout == legacy_golden, 'V1 historical golden not reproduced'
            assert sha256(legacy.stdout) == legacy_manifest['stdout_sha256']
            checks.append({'name': 'v1_history_golden_reproduced', 'pass': True,
                           'note': 'historical only; V2 output is intentionally different',
                           'legacy_exe_sha256': legacy_sha,
                           'stdout_sha256': sha256(legacy.stdout)})

    candidate_after = sha256(exe.read_bytes())
    assert candidate_after == candidate_before, 'candidate binary changed during self-check'
    checks.append({'name': 'candidate_sha_unchanged_before_after', 'pass': True,
                   'sha256': candidate_after})

    payload = {
        'schema': 'LFZ-V2-sortviz-check-v1',
        'language': 'LFZ v2.0.0',
        'date': datetime.date.today().isoformat(),
        'lfz_path': args.lfz,
        'lfz_sha256_before': candidate_before,
        'lfz_sha256_after': candidate_after,
        'source_sha256': source_sha,
        'golden_v2_manifest_sha256': sha256((GOLDEN_V2 / 'manifest.json').read_bytes()),
        'passed': len(checks),
        'checks': checks,
    }
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text(json.dumps(payload, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print(json.dumps({'passed': len(checks), 'report': str(report_path)}, ensure_ascii=False))


if __name__ == '__main__':
    main()
