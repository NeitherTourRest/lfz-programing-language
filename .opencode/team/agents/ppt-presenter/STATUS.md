# ppt-presenter — 工作状态
> 最后更新: 2026-12-04 by ppt-presenter

## 当前状态
**V2 最终候选 02 答辩包刷新完成（交付物 8）。** `docs/slides/LFZ-defense.pptx` 已从 28 页扩到 **30 页**，绑定 `Temp/V2/candidate-02/lfz.exe`（1,488,384 B，SHA `7088db02…5fbd39`，`lfz 2.0.0`）：候选路径/SHA/版本、824→**825** 全量替换；新增 **V2 R304** 与 **V2 T25** 两页；T30 CSV/R304/Agent 继续标注为历史证据。演示脚本与 QA 同步更新，并在候选 02 上重跑关键命令。

## 进行中
- （无）

## 产出（本次）
| 文件 | 大小 | SHA-256 | 说明 |
|---|---:|---|---|
| `docs/slides/LFZ-defense.pptx` | 148,158 B | `07E737720B119CBB0EBB560505B7130F47A88B78E96872AF48B0F105886A80AA` | **30 页**、16:9；新增 P15 V2 R304、P16 V2 T25；候选 02 / lfz 2.0.0 / 825 |
| `docs/slides/demo-script.md` | 24,859 B | `EC187846073F7CF69EE970B829098DCE4F2FE7C7F468F537195A5C84B7D71B09` | 候选 02 现场脚本；步骤 9 更新为 V2 R304/T25 + T30 历史；18 条命令本轮实跑 |
| `docs/slides/qa-prep.md` | 44,071 B | `7A9F0D708C77B53761E4A921D3CBFE5D7B87B87A831B68639CB0819011DDE063` | **37 问**；新增 Q12 R304 两窗、Q12B T25；T30 历史重标 |

**PPT 最终页序（30 页）**：
1 标题（V2 候选 02）｜2 评分地图｜3 背景｜4 五大特色+#42｜5 V2 四项增量｜6 调试范围 A1｜7 调试范围边界｜8 enum+switch｜9 命名实参｜10 T30 能力仍在｜11 解释器架构｜12 现场演示｜13 T29 历史质量｜14 V2 测试 825/248｜**15 V2 R304 两窗 16/19 OPEN**｜**16 V2 T25 numeric/map/residual**｜17 P6 历史性能｜18 T29 历史窗口｜19 性能根因｜20 T30 CSV 历史｜21 T30 R304 历史｜22 开发指南｜23 sortviz｜24 订单应用｜25 T30 Agent 负结论（历史）｜26 团队｜27 跨平台（T29）｜28 V2 限制与后续｜29 结论｜30 尾页。

## 实测证据（2026-12-04，候选 02）
- **候选 02**：`Temp\V2\candidate-02\lfz.exe`，1,488,384 B，SHA `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`；`--version` → `lfz 2.0.0`，exit 0。
- **重跑命令（17 个 harness 用例 + 1 个 `--json` = 18 次）**：version、hello、debug_on/off、debug_return、debug_rich、enum、enum_missing、switch、switch_nomatch、named、named_builtin、semi_not_alone、check、orders、sortviz、test_json；另 `run --json debug_scope_on`。
- **结果**：hello `Hello, LFZ!`；A1 on 输出日志 + `x=2`，off 只 `x=2`；return `early=1` 无日志；enum `enum/paid/2/true`；enum 缺失 `FieldError` exit2；switch `f(a)=1/f(z)=0`；无匹配 `ValueError` exit2；named `Hello, LFZ!/Hi, V2!`；内置命名 `TypeError` exit2；`;` 非独占行 `SyntaxError` exit2；订单 26 B `{"东":10,"南":3,"西":5}` exit0；sortviz exit0；`lfz test --json` **248/248** exit0；check 零输出 exit0；`--json` stdout `{"ok":true}`。
- **Rust/旧 229**：825 Rust 串行/并行引用 `V2-candidate-02.md` §2 的 cargo 日志（本轮未重跑 cargo）；旧 229 对比引用同报告 §3（missing=0，唯一 `test_dump` ERROR→PASS，新增 19）。
- **V2 性能**：R304 主窗 A/确认窗 B 均 **16 PASS/19**；A 3 FAIL、B 2 ENV+1 FAIL；**无一项两窗均 FAIL**；`struct_small 4` 18.1542/17.7606 PASS；`string_map 8000` A 22.3275 PASS / B 22.7573 ENV；R304 **OPEN**。T25 `numeric_while` 0.9204、`map_callback` 0.9923、`recursion` 1.1844、`noop` 1.1880、`for_loop` 1.0168、`empty_while` 1.0978；有范围高写入 1.22–1.44；k=8000 1.7129。均为作者自测，不是独立验收。
- **PPT 结构/文本检查**：python-pptx 打开成功，`SLIDES=30`、`12191695x6858000`、ZIP `testzip()=None`、无重复 ZIP 条目；页脚 `LFZ · 2`…`LFZ · 30` 连续；18 组关键文本断言全 true（候选 02 SHA、lfz 2.0.0、825、248、旧 229、R304 16/19、0 两窗均 FAIL、struct_small4/string_map 修复、T25 0.9204/0.9923/1.1844/1.1880、T30 历史、V2 Agent 未对照、无 824/无 candidate-01、无 TODO）。
- **PPT schema**：`validate.py --original Temp/V2/ppt/LFZ-defense-T30-backup.pptx` → `All validations PASSED!`。
- **diff-check**：`git -c core.whitespace=cr-at-eol diff --check -- docs/slides` exit 0（仅 LF/CRLF 提示）。

## 未做 / 不能声称
- **未做 PowerPoint/LibreOffice 视觉渲染与逐页目检**；**未生成 PDF**。只声明结构/文本/schema 检查通过，不声明视觉排版/PDF 完成。
- **V2 Agent 未对照**；**V2 CSV 窗口未重跑**；R304 仍 **OPEN**，不能宣称 19/19 或 V2 全面提速。
- 未改 `src`/`tests`/`spec`/需求/看板/`docs/guide`/`app`；未提交、未委派。

## 阻塞 / 需要支持
- （无硬阻塞）
- **需 team-lead/verifier**：R304 两窗为作者自测，需独立复算；T25 残余（recursion/noop）与有范围高写入成本仍需后续优化/披露。
- **需答辩机**：目检 PPT 并导出 PDF 备份。

## 下一步计划
1. 答辩机打开 `.pptx` 目检字体/排版（P15/P16 新页、P28 限制页），并导出 PDF。
2. 按 `demo-script.md` 完整预演计时（目标 8–12 分钟；V2 性能口径一句话必留）。
3. 等 verifier 独立复算 R304 后，再决定是否把「OPEN」改成最终结论；不提前宣称 19/19。

## 关键经验（写给未来的自己）
- **候选 02 数字必须带版本**：`lfz 2.0.0`、SHA `7088db02…5fbd39`、1,488,384 B；T30 候选 02 是另一个二进制，不能混。
- **R304 两窗 16/19 不是 19/19**：要同时讲「无一项两窗均 FAIL」和「R304 OPEN」；两项重点修复不等于全面达标。
- **T25 只讲比值与残余**：numeric 0.9204/map 0.9923 已修复；recursion 1.1844/noop 1.1880 仍在；k=8000 不能称严格 O(k)。
- **T30 只作历史**：CSV 498.9/1844.8 ms、R304 19/19、Agent 4/4 都绑定 T30 候选 02，不能包装成 V2。
- **PPT 生成**：从现有 28 页克隆 P14 做两页性能页；保存后必须 clean + rezip，否则 python-pptx 会留下重复 ZIP 条目；最后跑 validate.py 与文本断言。
- **无 LibreOffice 不声称视觉/PDF**：本轮只做结构/文本/schema 检查。
