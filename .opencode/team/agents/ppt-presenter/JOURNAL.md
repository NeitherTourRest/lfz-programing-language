# ppt-presenter — 工作日志
> 只追加，最新条目在最上方。
## [2026-12-07 19:25] 全量清扫 PPT speaker notes 旧口径（第二轮）
- 来源: 独立验证指出答辩前风险 1：PPT 讲稿备注与正文仍是旧口径（P9/P10/P12/P13 具体点位），要求全量清扫不止点名处
- 完成: ① 逐页 dump 全部 shape 文本 + 全部 speaker notes + 表格单元格，定位 6 处残留。② 修正：P9 备注 4.54×/16/19 → 4.47×/重建基线 18/19（保留「历史两窗 16/19」）；P10 正文「已同步 V2（候选 02/825/248）」→ 候选 02（v2.0.0 时代）+ 教程 42 例 v2.0.1 复验一致 + 当前 Rust 841（显式断行）；P10 备注补 825 基线定语；P12 正文「Agent 未对照/Linux 未复跑」→ 对照已执行（OLD/NEW 全对、N=4 未见防错优势）+ Linux 789/789 已复跑；P12 备注 tag v2.0.1 + 841 双跑 + verifier 复跑 + Linux（825 基线）+ PDF 13/13 目检；P13 备注 V2.0.1。③ qa-prep Q20/Q24 同步改写（Q24 三处旧边界口径）。④ 重导 PDF（13 页）+ 4 张 PNG 目检。⑤ 写入断言脚本并留存日志。
- 产出: `LFZ-defense.pptx` 113,806 B `A8C70564…30601DDD`；`LFZ-defense.pdf` 404,860 B 13 页 `F966AF51…9431C5E9`；`qa-prep.md` 18,853 B `1CDA538A…3DC47624`；`visual-check.md` 增第二轮记录；`Temp/ppt-assertion-v201-sweep.txt`（FAILURES=0）；`Temp/ppt-render-v201-sweep/slide-09/10/12/13.png`
- 决策: ① 「825」保留但必须带限定语（P10 备注「v2.0.0 时代，Rust 825 基线」、P12 备注「789/789（825 基线）」），不全局替换。② 教程 42 例复验来自 docs-writer 的 `evidence.md` §7，不冒充 verifier。③ P9 第 4 卡覆盖问题仍不擅自改版式。
- 证据: assert exit 0；PDF 13 页且含 4.47/841/18/19/789/789/42 例、无旧串；P9/P13 逐像素不变；diff-check exit 0。
- 下一步: 答辩机复开 PDF；请 team-lead 决定 P9 隐藏卡去留；按 demo-script 预演计时
- 阻塞: 无
## [2026-12-07 18:53] v2.0.1 答辩材料口径同步（PPT+PDF+3 文档）
- 来源: team-lead 子任务（v2.0.1 已发布，答辩材料同步新口径，结构不变只改事实）
- 完成: PPT 13 页更新 P1/P9/P12/P13；PowerPoint COM 重导 PDF；13 张 PNG 逐页导出，改动页目检 PASS、其余页逐像素相同；demo-script/qa-prep/acceptance-outline 同步 v2.0.1；visual-check 增修订记录
- 产出: `docs/slides/LFZ-defense.pptx` 113,372 B / `6D427C84…96E6F6`；`LFZ-defense.pdf` 13 页 / 399,507 B / `9B8CDDC2…CFF121`；`demo-script.md` `49F5A438…D6A2`；`qa-prep.md` `5D6872E8…A526`；`acceptance-outline.md` `E83319DB…7CC`；`visual-check.md` `04103845…E095`；PNG `Temp/ppt-render-v201/`
- 决策: P9/P12 性能对齐当前口径（4.47×、11.354/50.711、R304 重建基线 18/19），原稿 4.54×/16/19 为历史；P10 指南锚点保留 825（指南证据仍绑候选 02/825，不能改为 841）
- 证据: dist 1,485,824 B / `E53AB450…49D2` / `lfz 2.0.1` / test 248/248；PDF 13 页；diff-check exit 0
- 遗留: P9 第 4 卡（TextBox 18）被右侧面板覆盖为 v2.0.0 起既有版式问题，本次未改版式
- 下一步: 答辩机复开 PDF；请 team-lead 决定隐藏卡去留；按脚本预演
- 阻塞: 无

## [2026-12-06] 闭合 V2-G5：PPT 13 页 PDF 导出 + 逐页 PNG 目检
- 来源: team-lead 要求用本机 PowerPoint COM 导出 PDF、逐页目检并修复排版
- 完成: ① 用 PowerPoint COM `Presentation.SaveAs(path,32)` 导出 `docs/slides/LFZ-defense.pdf`（13 页，398,277 B）。② 用 `Slides.Item(i).Export(...,"PNG",1280,720)` 导出 13 张到 `Temp/ppt-render/`。③ 逐页目检：P3 两处标题样式、P7 长处标题/正文样式、P8 证据卡长文件名右溢出；在 PPT 内修复后重导 PDF/PNG。④ 13/13 PASS；17 组文本断言/validate 仍通过。⑤ demo-script 备份表补 PDF；README 第 8 行补 PDF/acceptance/visual-check。
- 产出: `LFZ-defense.pptx` 113,344 B SHA `011BD11C…97532F2`；`LFZ-defense.pdf` 398,277 B SHA `955C0F99…8D8442`；`visual-check.md` 3,197 B SHA `F06B4324…8DA8EA2`；demo-script 8,329 B SHA `7B05EA3D…6BB4DE80`。
- 证据: PDF 13 页（PyPDF2）；PNG 13 张 1280×720；13/13 PASS；页脚 2–13 连续；`validate.py` PASS；diff-check exit 0。
- 决策: 只修排版，不改 13 页结构/口径数字；PDF 用 SaveAs(32) 规避 ExportAsFixedFormat 的 PowerShell 类型绑定问题。
- 下一步: 答辩机打开 PDF 确认字体；按 demo-script 预演。
- 阻塞: 无；R304 OPEN、825 未复跑、V2 Agent 未对照、Linux 未复跑仍保留。

## [2026-12-06] 答辩材料压缩到 10 分钟（PPT 13 页 + 验收大纲 + 演示 + 24 问）
- 来源: 用户要求把 18 页 PPT 和 15 分钟验收大纲压到 10 分钟内，并新增含设计决策原因的提问预案
- 完成: ① PPT 18→13 页：合并 enum/switch+命名实参、长处+架构、应用+GUI、交付物+边界；删独立现场演示页；P5/P6/P8/P11 页内加命令+预期输出。② acceptance-outline 重写 10 分钟（时间轴 9:00 + 缓冲），新增 5 分钟极限版、F0–F9、评分项/交付物位置。③ demo-script 改 13 页/4 组命令（debug_scope_story、state_machine、test --json、sortviz --small），GUI 可选。④ qa-prep 24 问，新增 11 条设计决策（Rust/#42/`;`/enum/switch/命名实参/树遍历/无魔法/attempt/黑盒/Python 对照），每条“现场一句话+展开+文件兜底”。
- 产出: `docs/slides/LFZ-defense.pptx` 13 页 113,341 B SHA `5A96F54D…F2EC6BC`；`demo-script.md` 8,295 B SHA `901C6BC4…94638CD`；`qa-prep.md` 17,752 B SHA `4AB5A7BF…43148950`；`acceptance-outline.md` 6,032 B SHA `024A26AF…B5D3FDF`。
- 证据: dist `lfz 2.0.0`；test 248/248；sortviz 16/16；订单 15/15；debug_scope_story/state_machine/sortviz exit0；PPT 13 页/16:9/ZIP_OK/页脚 2–13/17 组断言 true/validate PASS；diff-check exit 0。
- 决策: 10 分钟版只留 task-info 基础+亮点+现场；设计决策问答单独成节，来源 DECISIONS/spec；R304 OPEN、825 未复跑、Agent 未对照、Linux 未跑保留在 P12。
- 下一步: 答辩机目检 P6/P11/P12 并导出 PDF；按 10 分钟时间轴预演。
- 阻塞: 无硬阻塞；未视觉/PDF；R304 OPEN、825 本次未复跑、V2 Agent 未对照、Linux 未复跑。

## [2026-12-06] 答辩 PPT 重构为 18 页验收稿 + 演示/QA 同步
- 来源: 用户要求减少形式化内容，验收主要展示 task-info 基础要求 + 亮点，尽量现场演示
- 完成: 30→18 页；删除 T30 历史/R304-T25 深挖/Agent 历史/14 角色/跨平台/重复性能。新结构：封面/验收地图/LFZ 是什么/解释器 5 项/调试范围/enum-switch/命名实参/语言长处/架构/测试 248/性能 4.54×+R304 OPEN/指南/应用/6 demo+GUI 截图/现场 6 条命令/8 项×5 项/边界/结尾。demo-script 与 QA 重写；QA 21 问。
- 产出: `docs/slides/LFZ-defense.pptx` 18 页 131,570 B SHA `02013D43…E1C59378`；`demo-script.md` 11,390 B SHA `40B0371C…FBF4C16A`；`qa-prep.md` 17,644 B SHA `0075D478…3AB699D`。
- 证据: dist `lfz 2.0.0`；test 248/248；sortviz 16/16；订单 15/15；debug_scope_story/state_machine/tic_tac_toe/sortviz exit0；GUI 截图 1040×720；PPT 18 页/16:9/ZIP_OK/页脚 2–18/14 组断言 true/validate PASS；diff-check exit 0。
- 决策: 验收稿只留 task-info 基础 + V2 亮点 + 现场；T30 历史/R304 深挖不再单页；边界集中 P17，不夸大。
- 下一步: 答辩机目检 P14 截图/P15 命令/P16 表格并导出 PDF；按 demo-script 预演。
- 阻塞: 无硬阻塞；未视觉/PDF；R304 OPEN、825 本次未复跑、V2 Agent 未对照、Linux 未跑。

## [2026-12-06] 答辩包改用 dist\lfz.exe（Temp 清理后路径刷新）
- 来源: team-lead 补充任务；Temp/ 已清理，答辩包仍用已删除的 Temp\V2\candidate-02 与 Temp\V2\demo
- 完成: ① demo-script 全部演示命令 `Temp\V2\candidate-02\lfz.exe`→`dist\lfz.exe`、`Temp\V2\demo`→`Temp\demo`；头部改为 2026-12-06 dist 实跑；18 条命令重跑。② QA Q14 改 dist，Q11 旧证据改引 `V2-candidate-02.md` §3 与 `tests/evidence/2026-12-04-v2/`（历史）。③ PPT P12 `$lfz=dist\lfz.exe` + `Temp\demo`；保留 P22/P28/P29 的「指南已同步 V2」。
- 产出: `docs/slides/LFZ-defense.pptx` 30 页 148,367 B SHA `A761A59E…CAE2B`；`demo-script.md` 24,955 B SHA `5D9F3497…17C2B`；`qa-prep.md` 44,922 B SHA `3870BCA4…DFB0A`。
- 证据: dist SHA `7088DB02…5FBD39`、`lfz 2.0.0`；18 次实跑（version/hello/A1 on-off/return/rich/enum/缺失/switch/无匹配/named/内置拒绝/`;` 非独占行/check/orders 26 B/sortviz/test 248/`--json`）；PPT 30 页/16:9/ZIP_OK/页脚 2–30/`no_temp_v2=True`/`dist_in_slide12=True`；validate.py PASS；diff-check exit 0。
- 决策: 现场固定用 dist；演示文件 Temp\demo 可重建；已删 Temp 证据改引提交物，不保留失效路径。
- 下一步: 答辩机目检 P12/P22/P28/P29 并导出 PDF；预演从 dist 出发。
- 阻塞: 无硬阻塞；未视觉/PDF；R304 待独立复算。

## [2026-12-06] 答辩包指南同步断言修正（PPT P22/P28/P29 + QA Q35/Q36）
- 来源: team-lead 指出父项目 README/docs/guide/SKILL 已同步 V2，答辩包仍有「指南未同步」过期断言，削弱 20 分指南项
- 完成: 删除 PPT P22/P28/P29 与 QA Q35/Q36 的「未同步/待同步」断言；改为 docs/guide/、README、.opencode/skills/lfz-programming/** 当前段已同步 V2（调试范围/enum/switch/命名实参，绑候选 02/825/248）；统一保留「spec §31–33 仍是唯一权威」。demo-script §0 新增指南口径。R304 OPEN、V2 Agent 未对照、Linux 未跑、未视觉/PDF 等真实缺口未改。
- 产出: `docs/slides/LFZ-defense.pptx` 30 页 148,307 B SHA `69868C4E…5FD688D5`；`demo-script.md` 25,675 B SHA `ACD14CB4…544E3BC`；`qa-prep.md` 44,832 B SHA `FD38301E…27E43A7`。
- 证据: python-pptx `SLIDES=30`、16:9、ZIP_OK、页脚 2–30 连续；`未同步=False`、`已同步 V2=True`、`spec 仍是唯一权威=True`、候选 02 SHA/825/248/R304 OPEN/V2 Agent 未对照均 true；P22/P28/P29 同步断言 true；validate.py PASS；`git -c core.whitespace=cr-at-eol diff --check -- docs/slides` exit 0。
- 决策: 只改过期断言，不把「已同步」写成「指南定义语法」；保留 spec 唯一权威。
- 下一步: 答辩机目检 P22/P28/P29 并导出 PDF；预演时引用「指南已同步 V2，spec 仍是唯一权威」。
- 阻塞: 无硬阻塞；未做视觉/PDF；R304 待独立复算。

## [2026-12-04] V2 最终候选 02 答辩包刷新（PPT 30 页 / 演示 / 37 问）
- 来源: team-lead V2-REFRESH-BRIEF；最终候选 02 冻结（lfz 2.0.0）
- 完成: ① `LFZ-defense.pptx` 28→30 页：候选 01→02、824→825；新增 P15 V2 R304（两窗 16/19、无一项两窗均 FAIL、struct_small4/string_map8000 修复、R304 OPEN）与 P16 V2 T25（numeric 0.9204/map 0.9923、recursion 1.1844/noop 1.1880 残余、有范围 1.22–1.44、k=8000 1.7129）；T30 CSV/R304/Agent 重标历史。② `demo-script.md` 步骤 9 改为 V2 性能 + T30 历史；候选 02 路径/SHA/版本；18 条命令重跑。③ `qa-prep.md` 新增 Q12 R304、Q12B T25，更新 825/候选 02/版本，共 37 问。
- 产出: `docs/slides/LFZ-defense.pptx` 30 页 148,158 B SHA `07E73772…6A80AA`；`demo-script.md` 24,859 B SHA `EC187846…D71B09`；`qa-prep.md` 44,071 B SHA `7A9F0D70…11DDE063`。
- 证据: 候选 02 `Temp\V2\candidate-02\lfz.exe` 1,488,384 B SHA `7088DB02…5FBD39`，`--version=lfz 2.0.0`；重跑 hello、A1 on/off、return、rich、enum/缺失、switch/无匹配、named/内置拒绝、`;` 非独占行、check、订单 26 B、sortviz、test --json 248/248、`--json` stdout `{"ok":true}`（17 harness + 1 extra）；PPT python-pptx 30 页/16:9/ZIP_OK/页脚 2–30/18 组断言 true；validate.py PASS；clean+rezip 后无重复 ZIP 条目。
- 决策: V2 R304 只报「两窗 16/19、OPEN、无一项两窗均 FAIL」，不报 19/19；T25 numeric/map 修复与 recursion/noop 残余并列；T30 数字仍只作历史。
- 下一步: 答辩机目检/PDF；完整预演；等 verifier 独立复算 R304。
- 阻塞: 无硬阻塞；本机无 LibreOffice，未做视觉渲染/PDF；R304 作者自测待独立复算。

## [2026-12-04] V2 答辩材料更新（PPT 28 页 / 演示脚本 / 36 问答）
- 来源: team-lead V2 任务书（V2 候选 01 冻结；更新 PPT/演示稿/QA；保留 T30 性能/R304/Agent 为历史证据）
- 完成: ① `LFZ-defense.pptx` 25→28 页：新增 V2 总览、调试范围 A1、记账边界、enum+switch、命名实参 5 页；T30 性能/R304/Agent 页改为历史口径；测试页更新为 824/248/旧 229；标题与全篇候选 SHA 改 `fa351b1d…9a1552`。② `demo-script.md` 重写为 V2 现场脚本：候选核对 → A1 on/off 对比 → 早退边界 → enum → switch → 命名实参 → 订单 → 248 → T30 历史口头引用 → sortviz 回退；每步含真实转录与失败预案。③ `qa-prep.md` 重写为 36 问（V2 24 + T30 历史 6 + 通用 6），含 5 条尖锐题与统一兜底话术。
- 产出: `docs/slides/LFZ-defense.pptx` 28 页 148,443 B SHA `94807563…16E1D5`；`demo-script.md` 23,211 B SHA `6FBB6261…12406AC`；`qa-prep.md` 41,833 B SHA `3456A0A6…78D23D`。
- 证据: 候选 01 `Temp\V2\candidate-01\lfz.exe` 1,484,288 B SHA `FA351B1D…9A1552`；实跑 hello、A1 on/off、rich、早退、enum/缺失、switch/无匹配、命名/内置拒绝、`;` 不独占行、订单 26 B、`test --json` 248/248、check 零输出、`--json` stdout `{"ok":true}`、sortviz exit 0；python-pptx `SLIDES=28`、ZIP_OK、页脚 2–28 连续、13 组文本断言 true；`validate.py`（`--original T30 备份`）全部 PASS。
- 决策: T30 数字不冒充 V2：CSV 1M 498.906/1844.824 ms、峰值约 5.7/15.7 MiB、R304 19/19、struct 8k 17.9315 ms、Agent 4/4 均标注「T30 候选 02 历史；V2 未重跑/未对照」；V2 只声明 824/248 与四项语法实跑。
- 下一步: 答辩机目检/导出 PDF；完整预演计时；等 V2 性能/R304/Agent 结果后再升级对应页。
- 阻塞: 无硬阻塞；本机无 LibreOffice，未做视觉渲染/PDF；需 team-lead 确认答辩时限与是否重跑 V2 性能/Agent。

## [2026-12-03 23:55] T30 答辩材料更新（PPT 25 页 / 演示脚本 / 30 问）
- 来源: 子会话任务书「更新答辩 PPT 与演示脚本/问答预案，纳入 T30 真实结果」。
- 完成: ① 在原 16 页 T29 PPT 上保留历史内容，新增/整合 9 页 T30：故事页、记录解构、CSV 内置、T30 测试与回归、CSV 性能窗口 04、R304、订单应用、Agent 对照负结论、限制与未来工作；更新封面/目录/结论/页脚。② 重写 `demo-script.md` 为 T30 流程（候选核对 → 记录解构 → 订单 CSV→JSON → 229 测试 → 性能 verify → sortviz 回退），每步含失败预案。③ `qa-prep.md` 新增 Q20–Q30 T30 专项问答，并同步旧答案的 789/229/79 口径。
- 产出: `docs/slides/LFZ-defense.pptx` 25 页 127,424 B SHA `B04667B7…F8CA670`；`demo-script.md` 17,447 B SHA `73AC0869…4395F39`；`qa-prep.md` 37,774 B SHA `054DE874…2D72E7`。
- 证据: python-pptx 打开/保存 25 页、13.33×7.50、ZIP_OK；关键文本 25 项断言全 true；页脚 2–25 连续。亲跑候选 02（SHA `E7C2CD40…A8194`）：hello→`Hello, LFZ!`；`--explain`→首条订单 + 三个 string；订单→26 B `{"东":10,"南":3,"西":5}`；`test --json`→229/229；`verify_results.py`→OK 0.1588/0.2295/0.2704。
- 决策: T29 页保留并标注“历史”；T30 数字一律绑定候选 02/窗口；Agent 4/4 全对按协议写“未证实防错收益”，不包装；订单错误数按 verifier 报告修正为 9 个错误用例（6+9=15）。
- 下一步: 答辩机目检字体/排版并导 PDF；按脚本预演；待 team-lead 确认时限。
- 阻塞: 无（本机无 LibreOffice，未生成 PDF）。

## [2026-09-27] P9 口径对齐（PPT P13 + qa-prep Q13）
- 来源: 发现 verifier 并发产出 `docs/reports/P9-verification.md`（总评 CONCERNS），按角色要求「最终 PPT 以 verifier P9 结论为口径基准」对齐。
- 完成: ① 用 python-pptx 就地补丁 S13 结论页，加入「P9 独立验收：8 项中 7 项达标；总评 CONCERNS——无阻塞，2 项待闭合（bug-01 + PPT 入库）」并更新数据来源；② `qa-prep.md` Q13 增补 bug-01/bug-02 与 P9 结论行。
- 产出: `docs/slides/LFZ-defense.pptx`(84304B, 14 页) / `docs/slides/qa-prep.md`(20450B)
- 决策: PPT 入库（git add/commit）超出 ppt-presenter 权限（禁 commit），归 release-manager；已列为交付缺口。
- 下一步: 待 team-lead 确认答辩时限；答辩前排练。
- 阻塞: 无。

## [2026-09-27] P10 答辩材料三件套（交付物 8）
- 来源: 任务书「P10 — 答辩材料」（team-lead 派发，含 OMO_INTERNAL_INITIATOR）
- 完成: ① 读齐素材（PROJECT_STATE/TEAM_BOARD/STATUS + spec + tests/REPORT + performance.md + app README/DEV_RECORD + guide + SKILL + DECISIONS + task-info）；② 用 python-pptx 生成 14 页 PPT（封面/评分对照/背景/5特色+#42/架构图/演示/质量/性能/性能根因/指南/应用/团队/结论/致谢）；③ 写 demo-script.md（6 步 + 失败预案）；④ 写 qa-prep.md（17 问，7 条★）；⑤ 亲跑全部关键命令取真实转录。
- 产出: `docs/slides/{LFZ-defense.pptx(84152B,14页), demo-script.md(13860B), qa-prep.md(19847B)}`
- 证据: `cargo test`→431 passed；`cargo run -- test`→82/82；`run app/sortviz.lfz`→exit 0；缺#42→CosmosAnswerError exit 2；`--json`→{"ok":true}；PPT 读回 SLIDE_COUNT=14。
- 决策: PPT 质量页采用「431（P5 实测）」并在 qa-prep Q16 说明与 README 377（P3 基线）的口径差异——以最新实测为准、主动标注，不掩盖。
- 下一步: 待 team-lead 确认答辩时限；答辩前排练全流程。
- 阻塞: 无（仅待确认时限与是否需 PDF 备份）。

## [2026-09-22] 角色初始化
- 来源: 团队初始化（系统构建）
- 完成: 角色定义与活文档建立
- 产出: `.opencode/agents/ppt-presenter.md`
- 下一步: 等待 team-lead 调度
