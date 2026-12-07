# release-manager — 工作状态

> 最后更新：2026-12-07 09:54 by release-manager（子会话任务：教程网页轮 2 组提交 + push）

## 当前状态：教程网页交付提交完成、已 push `v2-language-identity`

- 分支：`v2-language-identity`；本次 base HEAD `d2cc473`（`team: closure round records`），远端当时同为 `d2cc473`。
- 组 1 `docs(tutorial): add runoob-style LFZ tutorial website` → **`a607c46`**
  - `docs/tutorial/lfz-tutorial.html`（96,450 B / SHA-256 `490b51c6…f3de`）、`docs/tutorial/evidence.md`（10,358 B / `7f6cd74c…b76c`）、`docs/tutorial/README.md`（5,581 B / `2d61e5b7…ef17`）、`docs/reports/tutorial-independent-review.md`（18,465 B / `6cd5c089…e6cb`）、`README.md`、`docs/guide/README.md`（均为链接行）
- 组 2 `team: tutorial round records` → 见最终回执
  - `.opencode/team/PROJECT_STATE.md`（+6 行本轮记录）、`TEAM_BOARD.md`（V2-43 新增一行）、`agents/docs-writer/{STATUS,JOURNAL}.md`、`agents/verifier/{STATUS,JOURNAL}.md`，另按收工协议并入本人 `STATUS.md`/`JOURNAL.md`
- 版本锚点未动：annotated tag **`v2.0.0`** 仍 `2a74af32bd9a32b76ed2a4156ea61ab85943c9de`；未推 tag、未 merge main、非 force-push。

## 提交物抽查（提交前）

| 项 | 结果 |
|---|---|
| `lfz-tutorial.html` | 96,450 B，SHA-256 **`490B51C6…91F3DE`**（与任务书一致） |
| `tutorial-independent-review.md` | 18,465 B，SHA-256 **`6CD5C089…FAE6CB`**（与任务书一致） |
| 口径扫描（提交前工作区） | `ZS` / `19/19 全面提速` **0 命中**；`19/19` 在 `docs/tutorial` 内亦 **0 命中** |
| 未跟踪清单 | 仅任务书 4 个文件 + `docs/tutorial/`，无 `Temp/`、`dist/`、`__pycache__`、`target/` |

## 进行中

- 无。2 组提交、push、终验在本任务内闭环。

## 阻塞

- 无。

## 下一步（建议）

1. `v2.0.0` tag 仍指 `e9b4519`（早于教程网页提交）——是否移动 tag 由 team-lead 明确授权，我默认不动。
2. 答辩前建议浏览器目检一次新教程页（提示行/复制按钮/深色代码块显示）。
3. 交付清单（交付物 4，开发指南）如需体现教程网页，由 docs-writer 决定是否更新 `docs/reports/delivery-checklist.md`（README 已列入交付物 5 行）。

## 关键经验

- **分组提交按任务书路径显式 `git add`**：禁止 `git add .`；提交后 `git show --stat` 复核条目与任务书一致。
- **提交前先算工作区 SHA 并逐项对任务书**：本次两个关键文件字节数与 SHA-256 均与任务书完全一致，再入库。
- **`git grep` 只能查已跟踪内容**：入库前的口径扫描用 `Get-ChildItem | Select-String`，入库后再用 `git grep` 复验，两段证据都留。
- **PowerShell 5.1 不支持 `&&`**：多命令用 `;` 分句。
- **收工记录并入末组提交**：本人 STATUS/JOURNAL 在组 2 前更新并一并提交，既满足收工协议又保证终态 `git status --short` 为空。
