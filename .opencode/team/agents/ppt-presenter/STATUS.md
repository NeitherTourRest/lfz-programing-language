# ppt-presenter — 工作状态
> 最后更新: 2026-12-06 by ppt-presenter

## 当前状态
**答辩包已改为使用 `dist\lfz.exe`，不再依赖已清理的 `Temp/V2`。** 演示命令中的 `Temp\V2\candidate-02\lfz.exe` 全部改为 **`dist\lfz.exe`**（V2.0.0，1,488,384 B，SHA `7088db02…5fbd39`）；演示临时目录改为 **`Temp\demo`**（可由 `New-Item` 重建）；QA 中已删除的 `Temp/V2/tooling/test-json.tsv` 证据改引 `docs/reports/V2-candidate-02.md` 与 `tests/evidence/2026-12-04-v2/`（历史）。「指南已同步 V2」修正保留；R304 OPEN、V2 Agent 未对照、Linux 未跑、未视觉/PDF 等真实缺口未改。

## 进行中
- （无）

## 产出（本次）
| 文件 | 大小 | SHA-256 | 说明 |
|---|---:|---|---|
| `docs/slides/LFZ-defense.pptx` | 148,367 B | `A761A59E129EB5ABAA57A2F796CE5748EEA4C7D0BD91F0E622E72BE86A4CAE2B` | **30 页**、16:9；P12 `$lfz=dist\lfz.exe` + `Temp\demo`；P22/P28/P29 保留「指南已同步 V2」 |
| `docs/slides/demo-script.md` | 24,955 B | `5D9F349748DC9A34D1856F1CA56C93FFEE5EFD7B58E801ECECEBCF524CB17C2B` | 全部演示命令改 `dist\lfz.exe` / `Temp\demo`；18 次 dist 实跑转录 |
| `docs/slides/qa-prep.md` | 44,922 B | `3870BCA42E3E142B00CE45942B39BDC70F94F4FB56B178375D2DA13B23FDFB0A` | Q14 改 `dist\lfz.exe`；Q11 旧证据改引报告/evidence；指南同步保留 |

**PPT 页序（30 页，未变）**：
1 标题｜2 评分地图｜3 背景｜4 五大特色+#42｜5 V2 四项增量｜6 调试范围 A1｜7 调试范围边界｜8 enum+switch｜9 命名实参｜10 T30 能力仍在｜11 解释器架构｜12 现场演示（dist）｜13 T29 历史质量｜14 V2 测试 825/248｜15 V2 R304 16/19 OPEN｜16 V2 T25｜17 P6 历史性能｜18 T29 历史窗口｜19 性能根因｜20 T30 CSV 历史｜21 T30 R304 历史｜22 开发指南（已同步 V2）｜23 sortviz｜24 订单应用｜25 T30 Agent 负结论（历史）｜26 团队｜27 跨平台（T29）｜28 V2 限制与后续｜29 结论｜30 尾页。

## 本次修改点
- **PPT P12**：`$lfz = dist\lfz.exe`；`& $lfz run Temp\demo\debug_scope_on.lfz`；底注改「2026-12-06 dist\lfz.exe 实跑」；回退行改 `dist\lfz.exe`；notes 同步。
- **demo-script**：全文件路径替换 `Temp\V2\candidate-02\lfz.exe`→`dist\lfz.exe`、`Temp\V2\demo`→`Temp\demo`；头部改为 2026-12-06 dist 实跑；§0.1 `New-Item Temp\demo`；证据表 18 条命令。
- **qa-prep**：Q14 路径改 `dist\lfz.exe`；Q11 兜底话术改引 `V2-candidate-02.md` §3 与 `tests/evidence/2026-12-04-v2/`（历史），删除已删的 `Temp/V2/tooling/test-json.tsv`；Q35/Q36 保留「指南已同步 V2」。
- **未改**：R304 OPEN/16/19、V2 Agent 未对照、Linux/macOS 未跑、未视觉/PDF 均保留。

## 实测证据（2026-12-06，dist\lfz.exe）
- **dist 身份**：`dist\lfz.exe`，1,488,384 B，SHA `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`，`--version` → `lfz 2.0.0`，exit 0。
- **重跑 18 次**：version、hello、debug_scope_on/off、return、rich、enum、enum_missing、switch、switch_nomatch、named_args、named_args_builtin、semi_not_alone、check、orders、sortviz、`lfz test --json`，另 `run --json debug_scope_on`。
- **关键输出**：hello `Hello, LFZ!`；A1 on 日志 + `x=2`，off 只 `x=2`；return `early=1` 无日志；enum `enum/paid/2/true`；enum_missing `FieldError` exit2；switch `f(a)=1/f(z)=0`；switch_nomatch `ValueError` exit2；named `Hello, LFZ!/Hi, V2!`；named_builtin `TypeError` exit2；`;` 非独占行 `SyntaxError` exit2；订单 **26 B** `{"东":10,"南":3,"西":5}` exit0；sortviz exit0；`lfz test --json` **248/248** exit0；check 零输出 exit0；`--json` stdout `{"ok":true}`。
- **PPT 检查**：python-pptx `SLIDES=30`、16:9、ZIP `testzip()=None`、页脚 2–30 连续；`no_temp_v2=True`、`dist_in_slide12=True`、`no_temp_candidate=True`、`sync_v2=True`、候选 02 SHA/825/248/R304 OPEN/V2 Agent 未对照均 true；`validate.py --original 修改前PPT` → `All validations PASSED!`。
- **diff-check**：`git -c core.whitespace=cr-at-eol diff --check -- docs/slides` exit 0（仅 LF/CRLF 提示）。

## 未做 / 不能声称
- **未做视觉目检/PDF**（本机无 LibreOffice）；仅结构/文本/schema 检查。
- **V2 R304 两窗 16/19、仍 OPEN**；T25 recursion/noop 残余；V2 CSV 窗口未重跑；**V2 Agent 未对照**；候选 02 仅 Windows。
- 未改 `src`/`tests`/`spec`/需求/看板/`docs guide`/`app`；未提交/委派。

## 阻塞 / 需要支持
- （无硬阻塞）
- **需答辩机**：目检 P12/P22/P28/P29 并导出 PDF。
- **需 verifier**：R304 两窗作者自测待独立复算。

## 下一步计划
1. 答辩机打开 `.pptx` 目检，导出 PDF。
2. 按 `demo-script.md` 预演；所有命令从 `dist\lfz.exe` + `Temp\demo` 出发，现场可 `New-Item Temp\demo` 重建。
3. 等 verifier 独立复算 R304 后再决定是否把「OPEN」改为最终结论。

## 关键经验（写给未来的自己）
- **答辩命令不要依赖 Temp 下的候选副本**：`Temp/` 会被清理；固定用 `dist\lfz.exe`，演示文件放 `Temp\demo` 并允许重建。
- **证据引用要指向提交物**：已删的 `Temp/V2/tooling/*` 不能再作为现场证据；改引 `docs/reports/V2-candidate-02.md` 与 `tests/evidence/2026-12-04-v2/`（历史）。
- **指南同步状态会变**：README/docs/guide/SKILL 已同步 V2；统一话术「当前段已同步 V2；spec §31–33 仍是唯一权威」。
- **只改过期断言/路径**：R304 OPEN、V2 Agent 未对照、Linux 未跑、未视觉/PDF 不得顺手改掉。
- **PPT 改文本不改页数**：保存后 30 页、页脚连续、ZIP 无重复；`validate.py` PASS。
