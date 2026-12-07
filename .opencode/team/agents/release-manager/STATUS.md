# release-manager — 工作状态

> 最后更新：2026-12-07 by release-manager（子会话任务：发布 v2.0.1 = runner 通道分离修复 + 黑盒 oracle 增强）

## 当前状态：**v2.0.1 已发布**（tag 已建并 push；dist 与全局 PATH 已切候选 04）

- 分支 `v2-language-identity`；本轮 base HEAD `002dc2c`（与远端一致）。
- 发布提交（tag 前）：
  - `1a7a1a3 chore(release): bump version to 2.0.1` — `Cargo.toml`/`Cargo.lock` 仅 version 行（2.0.0→2.0.1）+ tooling-dev STATUS/JOURNAL + DECISIONS（tooling 两条候选冻结 ADR）。
  - `25df254 docs(reports): add v2.0.1 delivery checklist and release evidence` — 交付清单新增 v2.0.1 节（A–G）、`docs/reports/V2-release-evidence/v2.0.1/`（README + `dist-test.json` 25,269 B + 0 B stderr）、`.gitattributes` 钉住该目录与 runner-fix `run-0*.json` 为 `-text`（autocrlf 不得改字节）。
- **annotated tag `v2.0.1`**：对象 **`a680eec05792291c33b227350809d5148c262508`**，peel **`25df254`**；已 `git push origin v2.0.1`，`git ls-remote --tags origin v2.0.1` 与本地一致。
- 版本锚点未动：`v2.0.0` 对象 `2a74af32…`（peel `e9b4519`）、`v1.4.0` 对象 `8e100317…`（peel `448e6ba`）均未移动；**非 force-push、未 merge main**。
- 发布物（本地，dist 为 gitignore）：
  - `dist/lfz.exe` = 候选 04 冻结文件同字节，**1,485,824 B**，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`，`--version=lfz 2.0.1`。
  - `dist\lfz.exe test --json` → **248/248**、25,269 B、SHA `98884AC4…33ABF` 与 golden `tests/evidence/2026-12-07-runner-fix/run-01.json` 逐字节同、stderr 0 B。
  - 旧 v2.0.0 归档 `dist/archive/lfz-v2.0.0.exe`（1,488,384 B，`7088DB02…FBD39`）。
  - 全局 `lfz` = `C:\Users\19170\AppData\Local\Programs\lfz\lfz.exe`：覆盖前 `7088DB02…`（v2.0.0）→ 覆盖后 `E53AB450…49D2`；`lfz --version=lfz 2.0.1`。

## 进行中

- 无。版本提交 → dist/全局切换 → tag/push → 清单 → 回执提交在本任务内闭环。

## 阻塞

- 无。

## 下一步（建议）

1. docs-writer 刷新 README/guide/PPT 的计数与候选口径（v2.0.1 语言语义未变，现有示例仍绑候选 02/825/248；清单 §D 已列 `v2.1-G1`）。
2. verifier 独立复核 v2.0.1：用冻结文件（不重建），抓字节用 `cmd /c` 或字节写入（PS 5.1 `>` 写 UTF-16LE）。
3. R304 仍 OPEN（重建基线窗 18/19）；不得对外宣称 19/19。

## 关键经验

- **PS 5.1 提交/标签消息文件必须 UTF-8 无 BOM**：`Out-File -Encoding utf8` 会写 BOM，导致 `chore(release): …` 变成 `﻿chore(release)`；用 `[IO.File]::WriteAllText(path, text, New-Object System.Text.UTF8Encoding($false))` + `git commit -F/-amend -F`、`git tag -a -F`。
- **core.autocrlf=true 会破坏字节证据**：`LF will be replaced by CRLF` 警告意味着新 clone 的 golden 会多字节；字节绑定的证据目录必须在 `.gitattributes` 钉 `-text`（本轮 `docs/reports/V2-release-evidence/v2.0.1/**` 与 `tests/evidence/2026-12-07-runner-fix/run-0*.json`）。钉之前先核「工作区字节 == 索引字节」，否则会把既有文件变 dirty。
- **冻结产物优先于重建**：MSVC 链接器 PE 时间戳/调试 GUID 使 clean 构建 SHA 不可复现；发布/验收只用冻结文件，绝不「重建后比 SHA」。
- **清单先于 tag**：交付清单的发布节必须在打 tag 前提交，tag 对象 SHA 只能在 post-tag 回执提交里补记（tag 不移动）。
- **PowerShell 5.1 不支持 `&&`**：多命令用 `;`；抓 stdout 字节用 `cmd /c "... > file"`。
