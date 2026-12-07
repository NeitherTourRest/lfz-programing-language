# release-manager — 当前状态

> 更新：2026-12-07 19:5x by release-manager；子会话任务：答辩前清扫轮**分组提交 + push** `v2-language-identity`

## 当前状态：**答辩前清扫轮已四组提交并 push，终验通过**

分支 `v2-language-identity`（base HEAD `b6f6de7`）。四组原子提交（按任务书顺序）：

| 组 | 提交 | 内容 | 文件 |
|---|---|---|---|
| 1 | **`9028613`** `docs(slides): sweep stale claims from deck and QA` | 讲稿备注/正文旧口径清扫 | `docs/slides/{LFZ-defense.pptx,LFZ-defense.pdf,qa-prep.md,visual-check.md}`（PPTX 113,806 B `A8C70564…1DDD`；PDF 404,860 B `F966AF51…C5E9`）|
| 2 | **`d83af88`** `docs: README binary acquisition guide` | 新克隆如何拿到解释器（三条途径 + 诚实注记）；并删除「如未上传，见构建途径 ②」半句（Release 资产已上传并端到端验证）| `README.md` |
| 3 | **`286d787`** `docs(reports): note GitHub release asset availability` | 交付清单 C.3 增一行「发布资产可获取」：Release URL + 服务端 digest `e53ab450…349d2` + 端到端回拉 | `docs/reports/delivery-checklist.md` |
| 4 | 本轮收口提交 `team: pre-defense polish round records` | 团队看板/状态 + 四角色记录 + 本人 STATUS/JOURNAL | `.opencode/team/{TEAM_BOARD.md,PROJECT_STATE.md}`、`agents/{ppt-presenter,docs-writer,release-manager,team-lead}/{STATUS,JOURNAL}.md` |

- push：`git push origin v2-language-identity`（普通推送，**非 force**）；`git ls-remote --heads origin` 的 `v2-language-identity` = 本地 HEAD。
- 未动 tag：`v2.0.1` / `v2.0.0` / `v1.4.0` 对象未变；未 merge `main`；未提交 `Temp/`、`dist/`、`__pycache__/`。
- 终验：`git status --short` 空；`git log --oneline -6` 见上表；PPTX/PDF SHA 抽查与 ppt-presenter 记录一致。

## 前序成果（同日，仍有效）

- GitHub Release **v2.0.1** 已创建，资产 `lfz.exe` 1,485,824 B、`state=uploaded`、服务端 digest `sha256:e53ab45077573630e371fbc21ca70caf47ceb4a5ead80c9a1091ed2e477349d2`、端到端下载回验 `--version` = `lfz 2.0.1`。
- tag `v2.0.1` 对象 `a680eec05792291c33b227350809d5148c262508`（peel `25df254`）未移动。

## 进行中

- 无。

## 阻塞

- 无。

## 待 team-lead 决策 / 遗留小项

1. `docs/reports/delivery-checklist.md` 的 v2.0.1 节 §B 第 8 行仍写「本轮未改 PPT；113,344 B / 398,277 B / 825/248」——本轮 PPTX/PDF 已换为 `A8C70564…`/`F966AF51…`。因本轮第 3 组提交口径限定为「发布资产」一行，**未擅自扩范围**；建议下一轮单独一条 `docs(reports): refresh deck figures in v2.0.1 checklist`。
2. 同节 §D `v2.1-G1`（docs/PPT 指标未刷新）随本轮清扫已部分闭合，可一并改写。

## 下一步（建议）

1. 答辩前用 `git log --oneline -6` 与 `git status` 各截一张图，作为「交付物 7 Git 历史」的现场证据。
2. release 资产与 tag 已对齐，后续任何 tag 推送后立即跟一次 `gh release create/upload`（固定动作）。

## 关键经验

- **分组前先只读 diff**：本轮 15 个改动文件分属 4 组，其中 `.opencode/team/` 8 个文件属第 4 组；`git add -- <显式路径>` 逐组暂存，避免 `git add -A` 把跨组文件混进同一提交。
- **任务书授权范围内的「顺手删句」要留痕**：README 删「如未上传，见构建途径 ②」写入第 2 组提交正文，避免历史看起来像无声改范围。
- **PPTX/PDF 属二进制**：`git diff --stat` 只给 `Bin A -> B bytes`，SHA 必须 `Get-FileHash` 单独取证；同内容 COM 重导 PDF 字节仍不同（`/CreationDate`），交付以页数 + 文本断言 + 记录 SHA 为准。
- **PowerShell 输出中文会花**：`chcp 65001` + `[Console]::OutputEncoding` 才能正确看 diff；写文件仍统一 UTF-8 无 BOM。
