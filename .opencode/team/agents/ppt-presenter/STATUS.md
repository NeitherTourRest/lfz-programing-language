# ppt-presenter — 工作状态
> 最后更新: 2026-12-06 by ppt-presenter

## 当前状态
**答辩 PPT 已从 30 页流程稿重构为 18 页验收稿。** 删除 T30 历史页、R304/T25 深挖、Agent 评测历史、14 角色流程、跨平台、重复性能页；保留现有视觉主题/16:9，重点改为「task-info 基础要求 + V2 亮点 + 现场演示」。新增 P14 GUI Studio 截图页、P15 现场演示页；P2/P16 覆盖 5 个评分项 + 8 项提交物；P17 保留真实边界（R304 OPEN、825 未复跑、V2 Agent 未对照、Linux 未跑、未目检/PDF）。同步重写 demo-script（18 页地图 + 7 条现场命令）与 QA（21 问，聚焦基础/亮点/测试/性能/应用/指南/Git）。

## 进行中
- （无）

## 产出（本次）
| 文件 | 大小 | SHA-256 | 说明 |
|---|---:|---|---|
| `docs/slides/LFZ-defense.pptx` | 131,570 B | `02013D43BDCBA6813AD4574C04B36E689A5A0E191CC2745B8E5F6512E1C59378` | **18 页**、16:9；含 GUI 截图；页脚 2–18 连续 |
| `docs/slides/demo-script.md` | 11,390 B | `40B0371C232931142BDA33DFBC76AC52790BDA18F79BB2D24A5D9A3CFBF4C16A` | 18 页地图 + 7 条 dist 命令；每步真实输出/回退 |
| `docs/slides/qa-prep.md` | 17,644 B | `0075D478A380D6AF52E15B639CF91B28BFB0846A8DC85CC738B2BB7023AB699D` | **21 问**；基础/V2/测试/性能/应用/指南/Git；少团队流程 |

**18 页结构**：
1 封面｜2 验收地图（5 评分项+8 提交物）｜3 LFZ 是什么（#42+代码）｜4 解释器 5 项基本功能｜5 调试范围（行车记录仪/A1）｜6 enum+switch 状态机｜7 命名实参+管道｜8 语言长处四词｜9 架构｜10 测试 248/248｜11 性能 4.54×/R304 OPEN｜12 指南人+AI｜13 Agent 应用 sortviz+订单｜14 更多 demo+GUI 截图｜**15 现场演示 6 条命令**｜16 8 提交物×5 评分项｜17 诚实边界｜18 结尾。

## 本次修改点
- **PPT 18 页重建**：从 30 页选择/克隆模板，删除 15 页流程/历史内容；P2 表改为 5 评分项 + 8 提交物 + 现场看什么；P14 加入 `app/gui/screenshot.png`；P15 为现场演示重点页；P16 一页收口 8 项/5 项。
- **demo-script 重写**：18 页地图；7 条命令（version、test 248、debug_scope_story、state_machine、tic_tac_toe、sortviz、GUI）；真实输出与失败回退；全部 `dist\lfz.exe`。
- **qa-prep 重写**：21 问；Q1–Q4 基础要求、Q5–Q9 V2 亮点、Q10–Q14 测试/性能、Q15–Q18 指南/应用/Git、Q19–Q21 现场/边界/GUI。
- **保留真实缺口**：R304 OPEN 16/19；825 为 2026-12-04 verifier 重跑、本次无 Rust 未复跑；V2 Agent 未对照；Linux/macOS 未复跑；未视觉/PDF。

## 实测证据（2026-12-06）
- **dist**：`dist\lfz.exe` 1,488,384 B，SHA `7088DB02…5FBD39`，`lfz 2.0.0`。
- **测试**：`dist\lfz.exe test --json` → **248/248**，exit 0。
- **应用**：`verify_sortviz.py` → **16/16**；`t30_orders\verify.py` → **15/15**；sortviz 150 次 0 失败。
- **demo**：`debug_scope_story`、`state_machine`、`tic_tac_toe`（1/4/2/5/3）、`sortviz` 均 exit 0；GUI 截图存在（1040×720）。
- **PPT 检查**：python-pptx `SLIDES=18`、16:9、ZIP `testzip()=None`、无重复 ZIP 条目、页脚 2–18 连续；14 组断言 true（无 Temp/V2、无 ZS、无 19/19 全面提速、R304 OPEN、SHA、248、825、指南同步、GUI 图、8 项/5 项、现场演示）；`validate.py` PASS。
- **diff-check**：`git -c core.whitespace=cr-at-eol diff --check -- docs/slides` exit 0（仅 LF/CRLF 提示）。

## 未做 / 不能声称
- **未做视觉目检/PDF**（本机无 LibreOffice）；只做结构/文本/schema 检查。
- **R304 OPEN**（两窗 16/19）；**825 未在本次环境复跑**；**V2 Agent 未对照**；**Linux/macOS 未复跑**。
- 未改 `src`/`tests`/`spec`/需求/看板/`docs guide`/`app`；未提交/委派。

## 阻塞 / 需要支持
- （无硬阻塞）
- **需答辩机**：目检 18 页（尤其 P14 截图、P15 命令、P16 表格）并导出 PDF。

## 下一步计划
1. 答辩机打开 `.pptx` 目检字体/截图/表格，导出 PDF。
2. 按 demo-script P15 预演 7 条命令，记录耗时；超时按 §4 压缩。
3. 若 verifier 独立复算 R304，再更新 P11/P17；否则保持 OPEN。

## 关键经验（写给未来的自己）
- **验收稿不是流程稿**：18 页优先 task-info 基础要求 + 亮点 + 现场演示；团队/历史/T30 深挖删掉。
- **现场页必须可执行**：全部 `dist\lfz.exe`，7 条命令，真实输出/回退；不依赖 Temp 候选。
- **8 项/5 项一页收口**：P16 用左右两栏，不写流水账。
- **诚实边界单独一页**：R304 OPEN、825 未复跑、Agent 未对照、Linux 未跑、未 PDF；不要混进“全部完成”。
- **GUI 只是宿主**：P14 用截图 + 一句话说明业务逻辑仍在 LFZ；不宣称原生 GUI。
