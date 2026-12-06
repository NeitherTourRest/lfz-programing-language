# ppt-presenter — 工作状态
> 最后更新: 2026-12-06 by ppt-presenter

## 当前状态
**答辩材料已压缩到 10 分钟版。** `LFZ-defense.pptx` 从 18 页合并为 **13 页**；`acceptance-outline.md` 重写为 **10 分钟版（8.5–9.5 min）** 并新增 **5 分钟极限压缩版**；`demo-script.md` 改为 13 页/4 组现场命令；`qa-prep.md` 改为 **24 问**，新增 **11 条设计决策问答**（为什么 Rust/#42/`;`/enum/switch/命名实参/树遍历/无魔法/attempt/测试/Python 对照），每条含“现场一句话 + 展开 + 文件兜底”。R304 OPEN、825 未复跑、V2 Agent 未对照、Linux 未复跑等真实缺口保留。

## 进行中
- （无）

## 产出（本次）
| 文件 | 大小 | SHA-256 | 说明 |
|---|---:|---|---|
| `docs/slides/LFZ-defense.pptx` | 113,341 B | `5A96F54DF8FF26A281A6CCC49145D39E0AFCD056334B155067386E196F2EC6BC` | **13 页**、16:9；P5/P6/P8/P11 带现场命令；P11 GUI 截图 |
| `docs/slides/demo-script.md` | 8,295 B | `901C6BC4E73CA7549071E5BB034BA8ABEE480888956E616B4F34C9BF694638CD` | 13 页时间表；4 组现场命令；F0–F9 |
| `docs/slides/qa-prep.md` | 17,752 B | `4AB5A7BF029DFEB54CEE6A3C8E93C930C0B900A4236D30F6000D69D043148950` | **24 问**，含 11 条设计决策 |
| `docs/slides/acceptance-outline.md` | 6,032 B | `024A26AFF5F24AF1865BC8EED5FC557972347B602A882BC06D9B0BC83B5D3FDF` | 10 分钟时间轴 + 5 分钟极限版 + F0–F9 |

**13 页结构**：
1 封面｜2 验收地图（5 评分项+8 提交物）｜3 LFZ 是什么（#42+代码）｜4 解释器 5 项基本功能｜5 调试范围（现场 debug_scope_story）｜6 enum+switch+命名实参（现场 state_machine）｜7 语言长处+架构一行｜8 测试 248（现场 lfz test --json）｜9 性能 4.54×/R304 OPEN｜10 指南人+AI｜11 Agent 应用 sortviz+GUI（现场 sortviz --small）｜12 8 提交物×5 评分项+边界｜13 结尾。

## 本次修改点
- **PPT 18→13**：合并 enum/switch 与命名实参（P6）、语言长处与架构（P7）、Agent 应用与 GUI（P11）、交付物与边界（P12）；删除独立现场演示页/多余历史页；P5/P6/P8/P11 页内加命令与预期输出。
- **acceptance-outline**：15 分钟→10 分钟；时间轴 9:00 + 缓冲；新增 5 分钟极限版；F0–F9；评分项/交付物位置。
- **demo-script**：13 页时间表；4 组命令（debug_scope_story、state_machine、test --json、sortviz --small）；GUI 可选；F0–F9/备份/核对。
- **qa-prep**：24 问；11 条设计决策（Rust/#42/`;`/enum/switch/命名实参/树遍历/无魔法/attempt/黑盒/Python 对照）；保留准确数字。

## 实测证据（2026-12-06）
- **dist**：`dist\lfz.exe` 1,488,384 B，SHA `7088DB02…5FBD39`，`lfz 2.0.0`。
- **测试**：`dist\lfz.exe test --json` → **248/248**，exit 0。
- **应用**：`verify_sortviz.py` → **16/16**；`t30_orders\verify.py` → **15/15**；sortviz 150 次 0 失败。
- **demo**：`debug_scope_story`、`state_machine`、`sortviz` 均 exit 0；GUI 截图 1040×720。
- **PPT 检查**：python-pptx `SLIDES=13`、16:9、ZIP `testzip()=None`、页脚 2–13 连续、1 张截图；17 组断言 true（无 Temp/V2、无 ZS、无 19/19 全面、无 30/18 页、R304 OPEN、SHA、248、825、指南同步、GUI、8 项/5 项、P5/P6/P8/P11 命令）；`validate.py` PASS。
- **diff-check**：`git -c core.whitespace=cr-at-eol diff --check -- docs/slides` exit 0（仅 LF/CRLF 提示）。

## 未做 / 不能声称
- **未做视觉目检/PDF**（本机无 LibreOffice）；只做结构/文本/schema 检查。
- R304 OPEN（两窗 16/19）；**825 为 2026-12-04 verifier 重跑，本次无 Rust 未复跑**；V2 Agent 未对照；Linux/macOS 未复跑。
- 未改 `src`/`tests`/`spec`/需求/看板/`docs guide`/`app`；未提交/委派。

## 阻塞 / 需要支持
- （无硬阻塞）
- **需答辩机**：目检 13 页（P6 合并页、P11 截图、P12 表格）并导出 PDF。

## 下一步计划
1. 答辩机打开 `.pptx` 目检字体/排版，导出 PDF。
2. 按 demo-script 预演 4 组命令，计时 8.5–9.5 min；超时按 5 分钟极限版。
3. 若 verifier 独立复算 R304，再更新 P9/P12；否则保持 OPEN。

## 关键经验（写给未来的自己）
- **10 分钟版必须合并**：enum/switch+命名、长处+架构、应用+GUI、交付+边界；不要保留独立现场演示页。
- **现场命令放页内**：P5/P6/P8/P11 各一行命令+预期输出，评审一眼能看到。
- **设计决策问答是新增重点**：每条给“为什么”原因链 + 文件兜底，不只是罗列特性。
- **极限压缩版**：只保留验收地图一句 → debug_scope_story → test 248 → sortviz → 交付物收口。
- **诚实边界不合并掉**：R304 OPEN、825 未复跑、V2 Agent 未对照、Linux 未跑必须留在 P12。
