# release-manager — 当前状态

> 更新：2026-12-07 by release-manager；子会话任务：v2.0.1 五路文档口径刷新分组提交 + push

## 当前状态：**v2.0.1 已发布**；本轮回执提交已完成并推送（分支 `v2-language-identity`）

- 分支 `v2-language-identity`，本轮起点 HEAD `322cad3`（= 远端）。
- 本轮四组原子提交：
  - `caf7368` `docs: refresh README, guides and tutorial to v2.0.1`（README + docs/guide/** + docs/tutorial 三件）
  - `cf5ea32` `docs(slides): refresh deck, PDF and QA to v2.0.1`（deck/PDF/demo-script/qa-prep/acceptance-outline/visual-check）
  - `8786ce4` `docs: v2.0.1 audit notes and requirements`（V2-final-verification + REQUIREMENTS + tests/REPORT）
  - `team: v2.0.1 refresh round records`（DECISIONS ADR + 六角色 STATUS/JOURNAL + 本文件）
- 发布身份未变：`v2.0.1` tag 对象 **`a680eec05792291c33b227350809d5148c262508`**（peel `25df254`）；`v2.0.0`、`v1.4.0` 未移动。
- 未跟踪物（如实保留，未入库）：`blobs/`、`.mineru-service.lock`（未被 `.gitignore` 忽略，与本轮交付无关）；`Temp/`、`dist/`、`__pycache__/` 已忽略。
- 抽查通过：`docs/slides/LFZ-defense.pptx` SHA-256 `6D427C84…E6F6`；`LFZ-defense.pdf` 399,507 B；`README.md` 含 `E53AB450`。

## 进行中

- 无。本轮提交 + push + 终验已闭环。

## 阻塞

- 无。

## 下一步（建议）

1. 剩余交付口径：`docs/reports/delivery-checklist.md` 中 v2.0.1 文档刷新项（如教程 42 例 §7、PPT 13/13）需在最终核对轮确认。
2. verifier 若要复核本轮文档，以 dist 冻结文件（`E53AB450…`）为准，禁止重建后比 SHA。
3. 后续发布前提醒：五路文档刷新后应同步更新 `README.md` 顶部「最后更新」与交付清单节。

## 关键经验

- **PS 5.1 提交/标签信息文件必须 UTF-8 无 BOM**：`Out-File -Encoding utf8` 会写 BOM；用 `-m` 传纯 ASCII subject 即可，正文避免 here-string 双引号（反引号会被当转义）。
- **core.autocrlf=true 不影响文本提交内容**：`LF will be replaced by CRLF` 只是 checkout 提示；本仓库以 `.gitattributes` 的 `-text` 钉住字节绑定证据目录，文档类文件仍按 LF 入库。
- **commit 汇总行的插入/删除数**在 autocrlf 环境下会显示成整个文件（如 2356/2279），以 `git show --stat` 的逐文件数（133/56）为准。
- **未跟踪物要分清**：`blobs/`、`.mineru-service.lock` 未被忽略，任何 `git add -A` 都会误入库；本轮一律按显式路径 `git add -- <paths>` 提交。
- 提交前三查：`git status --short`（只暂存预期文件）、`git diff`（无临时/密钥）、`git log --oneline -6`（顺序对齐任务书分组）。
