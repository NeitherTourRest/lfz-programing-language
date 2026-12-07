# ppt-presenter — 工作状态
> 最后更新: 2026-12-07 19:25 by ppt-presenter

## 当前状态
**v2.0.1 答辩材料「讲稿备注全量清扫」完成。** 独立验证指出首轮只改正文、speaker notes 仍是旧口径（P9 备注 4.54×/16/19、P12 备注 tag v2.0.0 且「825 未复跑/Agent 未对照/Linux 未跑」、P13 备注 V2.0.0），本轮逐页检查**全部 shape 文本 + 全部 speaker notes + 表格单元格**并修正 6 处（P9/P10/P12/P13，其中 P10 正文与备注、P12 正文与备注）。结构、页数、版式、配色、页脚未动。已用 PowerPoint COM 重导 PDF（13 页）与 4 张 PNG，改动页目检 PASS；python-pptx 全量断言 `FAILURES = 0`。qa-prep Q20/Q24 同步修正。未提交、未委派。

## 进行中
- （无）

## 产出（本次）
| 文件 | 大小 | SHA-256 | 说明 |
|---|---:|---|---|
| `docs/slides/LFZ-defense.pptx` | 113,806 B | `A8C70564E533E6B2278146720EB7CDEB731EC2A3DA537EAD508ABD6830601DDD` | 13 页；正文 P10/P12 + 备注 P9/P10/P12/P13 更新 |
| `docs/slides/LFZ-defense.pdf` | 404,860 B | `F966AF510CB3432BDBBC7C39BFE2144FB0F34E5F9D2255C1C9736FF39431C5E9` | **13 页**；COM 重导（同内容重复导出字节不同：含 `/CreationDate`） |
| `docs/slides/qa-prep.md` | 18,853 B | `1CDA538AF267C245C9381C06D2FFB6590762982E941FBC84E855854A3DC47624` | Q20 指南口径、Q24 边界 3 条改写 |
| `docs/slides/visual-check.md` | — | — | 新增第二轮清扫记录、更新文件 SHA、说明 PDF 字节非确定性 |
| `docs/slides/demo-script.md` | 8,457 B | `49F5A438…4407D6A2` | **未改**（扫描无残留） |
| `docs/slides/acceptance-outline.md` | 6,182 B | `E83319DB…237E67CC` | **未改**（扫描无残留） |

**证据文件**：`Temp/ppt-assertion-v201-sweep.txt`（断言日志）、`Temp/assert_ppt_final.py`（断言脚本）、`Temp/ppt-render-v201-sweep/slide-09/10/12/13.png`（1280×720）。

## 本次改动摘要
- **P9 备注**：`4.47×`；`R304 OPEN（重建基线 18/19，历史两窗 16/19）`。
- **P10 正文**（AI 栏末行）：`示例证据锚定候选 02（v2.0.0 时代）；教程 42 例已在 v2.0.1 复验一致；`⏎`当前 Rust 计数 841`（显式断行，避免「当前」被拆行）。
- **P10 备注**：示例证据锚定候选 02（v2.0.0 时代，Rust 825 基线）+ 教程 42 例 v2.0.1 复验一致。
- **P12 正文**：`841 并行+串行双跑 + verifier 复跑；V2 Agent 对照已执行（OLD/NEW 均全对，N=4 未观察到防错优势）；Linux 789/789 已复跑（verifier 独立重跑一致）`。
- **P12 备注**：tag v2.0.1 / SHA E53AB450…49D2；Agent 对照已执行；Linux 789/789（825 基线）已复跑（verifier 一致；841 未在 Linux 实测）；PPT 已导出 PDF 并 13/13 目检。
- **P13 备注**：`V2.0.1 已发布`。
- **未改**：P1–P8、P11 文字；页数/结构/版式/配色/页脚。

## 实测证据（2026-12-07 19:2x）
- **断言**：`python Temp\assert_ppt_final.py` → `[1] slides=13 ratio=1.77773`，18 条禁用串全部 **0**，`16/19`/`825` 仅出现在带限定语的备注中，必需值 4.47/11.354/50.711/18/19/841/789/789/E53AB450/V2.0.1 均在，页脚 `LFZ · 2`…`13` 连续，`FAILURES = 0`，exit 0。
- **PDF**：PyPDF2 **13 页**；文本含 `4.47/841/18/19/789/789/V2.0.1/v2.0.0 时代/42 例`；无 `V2.0.0 已发布/未对照/未复跑/4.54/16/19`。
- **PNG**：P9/P13 与首轮渲染**逐像素相同**（PIL bbox=None，仅备注变化）；P10 新行 2 行在深色卡内，不压 `docs/spec/` 行；P12 边界行 2 行位于表格（bottom 5.69 in）与 Git 行（top 6.72 in）之间。
- **结构**：`ZIP.testzip()=None`；16,9（12,191,695 × 6,858,000）。
- **diff-check**：`git -c core.whitespace=cr-at-eol diff --check` exit 0（仅 LF→CRLF 提示）。

## 事实核对（本轮逐条回溯）
- **841 双跑 + verifier 复跑**：`delivery-checklist.md` §B item 2 / §C.2（841 并行 + 841 串行）；`runner-fix-independent-review.md` V9/V10（verifier 独立 841/841 并行+串行）。
- **Linux 789/789**：`V2-rebuild-independent-review.md` §B（独立重跑 789/0）；789 对应 **825 基线**，`delivery-checklist.md` §D V2-G4 明确 841 未在 Linux 实测 → 已在 P12 备注标注基线，避免误读。
- **Agent 对照已执行**：`delivery-checklist.md` §D V2-G3（4/4 会话、48/48 hidden、OLD/NEW 均全对、N=4 未见防错优势）。
- **教程 42 例 v2.0.1 复验**：`docs/tutorial/evidence.md` §7（`E53AB450…` 上 exit/SHA 与 v2.0.0 逐项一致）；由 docs-writer 复验，**未称 verifier**。
- **4.47× / 18/19**：`V2-python-comparison-fresh.md`、`R304-window-20261206.md`。

## 已知既有问题（非本次引入）
- P9 第 4 张统计卡（`TextBox 18`「4 重计算更慢」）被右侧「LFZ/Python 总耗时」面板覆盖，v2.0.0 渲染即不可见；本次按「版式不动」未重排。建议 team-lead 决定删除冗余 shape 或重排（需授权改版式）。

## 未做 / 不能声称
- 未改结构/页数/配色/页脚；未改 `src`/`tests`/`spec`/`app`/`docs/guide`。
- 未重跑 Rust 841 / Linux 789 / 性能窗（均引用既有报告与 verifier 证据）；未自行复验 42 例（引用 `evidence.md` §7）。
- 未提交、未委派。

## 阻塞 / 需要支持
- （无）

## 下一步计划
1. 答辩机打开新 PDF 确认字体/数字；必要时用同一 COM 方法重导。
2. 决定 P9 第 4 卡（隐藏 shape）去留 —— 需 team-lead 授权改版式。
3. 按 demo-script 用 v2.0.1 预演 4 组命令，计时 8.5–9.5 min。

## 关键经验（写给未来的自己）
- **notes 与正文是同一份口径**：首轮只扫 `shape.text` 漏掉 speaker notes，导致「正文 4.47× / 备注 4.54×」。断言必须遍历 `shape.text_frame`、`table.cells` **和** `notes_slide`。
- **`825` 不都是一回事**：解释器计数 841；指南证据锚点 825（v2.0.0 时代）；Linux 789 对应 825 基线。任何 `825`/`16/19` 出现都必须带限定语。
- **自动换行会拆词**：P10 用显式 `<a:br/>`（`run.text` 中的 `\n`）在「；」后断行，比让 PowerPoint 自由换行更稳。
- **PDF 字节非确定**：同一 pptx 重复导出大小相同但 SHA 不同（`/CreationDate`），交付以页数 + 文本断言为准。
