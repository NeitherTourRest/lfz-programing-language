# release-manager — 当前状态

> 更新：2026-12-07 22:1x by release-manager；子会话任务：教程页白话重写**两组提交 + push** `v2-language-identity`

## 当前状态：**两组授权提交已落地并 push，终验 4 项通过；工作树仅剩 ai-dx skill 4 个文件（并发任务，非本次授权范围）**

分支 `v2-language-identity`（base HEAD `1334981`，远端同 SHA）。按任务书顺序两组原子提交（显式 `git add -- <路径>`）：

| 组 | 提交 | 内容 | 文件 |
|---|---|---|---|
| 1 | **`14287ab`** `docs(tutorial): rewrite prose in plain language` | 说明文字白话重写；42 例冻结 | `docs/tutorial/{lfz-tutorial.html,evidence.md,README.md}`（页面 86,501 B / SHA-256 `9FD7D511…96F8`；原 96,448 B / `4FEB3383…1EF34`）|
| 2 | **`3fabf10`** `team: tutorial rewrite records` | ADR + 两角色记录 | `.opencode/team/DECISIONS.md`、`agents/{docs-writer,team-lead}/{STATUS,JOURNAL}.md` |
| 3 | 本条记录提交 `team: release-manager records (tutorial rewrite)` | 按收工协议并入本人 STATUS/JOURNAL | `.opencode/team/agents/release-manager/{STATUS,JOURNAL}.md` |

- push：`git push origin v2-language-identity`（普通推送，**非 force**）；`git ls-remote --heads origin` 的 `v2-language-identity` = 本地 HEAD。
- 未动 tag：`v2.0.1` 对象 `a680eec05792291c33b227350809d5148c262508`（peel `25df254…`）提交前后均一致；未 merge `main`。
- 入库字节校验：`git hash-object docs/tutorial/lfz-tutorial.html` = `git rev-parse :docs/tutorial/lfz-tutorial.html` = `ccfb0528…`，即提交入库的 blob 与 86,501 B / `9FD7D511…96F8` 的工作区文件逐字节相同（`docs/tutorial/` 无 `.gitattributes` 条目，checkout 时 autocrlf 会转 CRLF，比对哈希请以 **blob / 本机 LF 工作区** 为准）。

## 终验（本次实测）

| 检查 | 命令 | 结果 |
|---|---|---|
| 交付面清洁 | `git status --short` | 仅剩 `.opencode/skills/lfz-programming/{README,SKILL,VERIFICATION,prompt-template}.md` 4 项（**并发 ai-dx 任务在写，未授权给我，未提交**）；`docs/tutorial/`、`.opencode/team/` 均已清空 |
| tag 未动 | `git rev-parse v2.0.1` / `v2.0.1^{commit}` | `a680eec0…` / `25df254…`，与提交前相同 |
| 远端对齐 | `git ls-remote --heads origin v2-language-identity` | 推送后 = 本地 HEAD |
| 页面 SHA 抽查 | `Get-FileHash docs/tutorial/lfz-tutorial.html` | `9FD7D5117370EAA1A3C0F348189D380E6B5FBDE6521BAF3C8EC0A61D183396F8`，86,501 B |
| 空白/行尾 | `git -c core.whitespace=cr-at-eol diff --check` | **exit 0**（提交前整仓通过，team-lead STATUS 末尾空行已不复现） |

## 阻塞 / 风险（需 team-lead 知会）

1. **工作树非空**：`.opencode/skills/lfz-programming/` 4 个文件在本次任务期间被并发改写（`-text` 属性、bytes 受 T20 收据绑定）。它们**不属于**任务书两组，主题也不是教程重写，我按红线未提交、未暂存。任务书「`git status --short` 空」的终验口径因此未达成，缺口 = 这 4 个文件，需 ai-dx-engineer 收口后由其轮次的 release-manager 提交。
2. **verifier 旧报告绑旧字节**：`docs/reports/tutorial-independent-review.md` 结论对应旧页面 `4FEB3383…`；新页面 `9FD7D511…` 仅有 docs-writer 自测。若答辩前要独立背书，需 verifier 以新 SHA 复跑。
3. 未推 tag、未 merge `main`、未碰 `docs/spec/`、`src/`、`tests/`、`dist/`。

## 下一步（建议）

1. ai-dx skill 收口后单独一轮 `docs(skill): align package to lfz 2.0.1`，避免与本轮教程提交混组。
2. 答辩前用 `git log --oneline -6` + `git status` 截图作为「交付物 7 Git 历史」现场证据。

## 关键经验

- **PowerShell 写提交信息会带 BOM，subject 被污染**：`Out-File -Encoding utf8`（PS 5.1）加 BOM，`git commit -F` 会把 `﻿` 写进 subject（本次首版 `[v2-language-identity 85664d3] ﻿docs(tutorial): …`）。正确做法：`[System.IO.File]::WriteAllText($p,$msg,(New-Object System.Text.UTF8Encoding($false)))`，或事后 `git commit --amend -F` 并 `git log -1 --format=%s | ToCharArray()[0]` 校验首字符码点（`100` = `d`）。amend 只在本轮未 push 时使用，已共享历史不 rebase。
- **`-text` 路径不要顺手提交**：`.opencode/skills/lfz-programming/**` 属于 T20 收据绑定的字节面，且本次被并发改写；`git add -A` 会把它混进教程提交。
- **入库字节 ≠ checkout 字节**：`docs/tutorial/` 无 `.gitattributes` 条目，`core.autocrlf=true` 下 blob 存 LF、新克隆出 CRLF；核对页面 SHA 用 `git hash-object` 对比 index/blob，不要用 `git show` 管道重算（文本化会改字节）。
