# test-engineer — 工作状态
> 更新：2026-12-01

## 当前状态
`tests/REPORT.md` 头部“当前状态”已刷新为 2026-12-01 实测：Windows `dist\lfz.exe test` 与 Linux（WSL2 Ubuntu 24.04.1 / rustc 1.100.1）`./target/release/lfz test` 均 **182/182 PASS，0 FAIL/ERROR，exit 0**。原 T12 快照段落整体下移并标注「历史，原文保留」；§1–§9 及 T11-13 / T14 / T15 / T16-B 历史段落一字未改。

证据已入库：`tests/evidence/2026-12-01/`（避免 `Temp/` 被 .gitignore 忽略导致证据丢失），REPORT §0 新增节内不再引用 `Temp/`。

## 产出
- `tests/REPORT.md`：新增 `# LFZ 黑盒测试集 — 当前状态（2026-12-01）` + `## 0. 2026-12-01 当前实测`（0.1 结论表 / 0.2 一条命令 `lfz test` ≡ `cargo run --quiet -- test` / 0.3 候选 SHA256 `f0d483f7…d29a4ed9`、1,137,664 B / 0.4 构成 43 正向 `.lfz` + 139 条 cases.json = 182，由 T12 的 166 + T14–T27 功能用例扩展 / 0.5 182 为本轮实跑，非历史 90/130/166/178 的替代叙述）。
- 证据（**已入库，随提交保留**）：`tests/evidence/2026-12-01/windows-dist-blackbox.txt`、`tests/evidence/2026-12-01/windows-target-blackbox.txt`、`tests/evidence/2026-12-01/README.md`（来源/编码/哈希）；Linux 侧见 `docs/reports/linux-compatibility-evidence/`；本轮独立复跑（182 PASS / 0 FAIL / 0 ERROR / exit 0）。

## 进行中
无。

## 阻塞 / 需要支持
无。注：`tests/cli_t18a.rs`、`tests/cli_t18b.rs` 的 `#![cfg(windows)]` 由他人并发修改，非本角色改动，我未触碰。

## 下一步
解释器候选若再变更，只需替换 REPORT §0.1 表格与 §0.3 SHA256；覆盖矩阵仍以 `tests/coverage-matrix.md` 为准（其顶部 T12 快照口径未变）。

## 关键经验
1. `tests/REPORT.md` 顶部只放**当前**实测，历史计数按原日期保留在各自段落；刷新时只动头部标题行，历史正文不重写。
2. Windows 控制台 GBK 代码页会让汇总行中文乱码（数字正常），判定一律以退出码 + `PASS/FAIL/ERROR` 行数为准。
3. 构成核对口径：自动发现正向 `.lfz` 文件数 + `cases.json` 条目数（含 1 条非 `.lfz` 正例 `plain_ok.txt`）= 总用例数。
