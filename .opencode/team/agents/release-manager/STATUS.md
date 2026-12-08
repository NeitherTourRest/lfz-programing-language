# release-manager — 当前状态

> 更新：2026-12-08 01:15 by release-manager；子会话任务：**发布前清单调查 + `.gitignore`/`.gitattributes` 规则 + 分批 stage**（staged 完成，**未 commit / 未 push**，待 team-lead 审查）

## ✅ 暂停点已解除（2026-12-08 01:10 按恢复流程完成）

- **暂停原因（已由用户修复）**：`submission/人类开发指南/` 两份文件内链原为 `../docs/…`，只在完整本地 submission clone 下成立；远程新 clone 仅保留两文件时会断链。用户已点改为**仓库根 `../../docs/`** 并独立验证（HTML 8/8、Markdown 6/6 解析到根 `docs/`；示例 check+run 8/8）。
- **复核**：md 8,907 B / 211 LF / 0 CRLF / SHA-256 `F962B3AB…6E97`；html 86,094 B / 1,761 LF / 0 CRLF / SHA-256 `29399F34…366A`；7 个内链目标（`../../docs/spec/{syntax,semantics,interface-contract}.md`、`../../docs/guide/records-csv.md`、`../../docs/spec/`）全部存在；已无单层 `../docs/`。
- **重新引导**：`git hash-object -w --no-filters --stdin-paths` → `cff83c8b…9a84`（md）/ `638596da…70b1`（html）；`git update-index --add --index-info` → 两条 **100644**；工作区字节与 index blob 一致（`git hash-object --no-filters` 复核相同）。

## 当前状态：**65 个文件 / 66 个操作已 stage（+2,084,160 B），四项校验通过；等 team-lead 核对清单后才 commit/push**

分支 `v2-language-identity`，HEAD `9a6b82d`（未变）。用户已定：**只推本分支、不动 `main`、不强推**；README 归 docs-writer；root `docs/slides` PPT 为**用户已编辑版，严禁重新生成**（本轮只 stage 原样，未重生成：pptx `9EEC96DD…`/658,227 B 入库 blob=190,147 B、pdf `777B85D0…`/658,227 B 入库 blob）。

### 本次 staged 清单（按组，bytes = index blob 大小）

| 组 | ops | bytes | 内容 |
|---|---|---|---|
| 1 ignore/attr | 2 | 6,597 | `.gitignore`、`.gitattributes` |
| 2 skills | 11 | 58,755 | `examples/` 4、`references/` 3、README/SKILL/prompt-template 改；**删除 `VERIFICATION.md`（内容迁至 `docs/guide/ai/VERIFICATION-history.md`，相似度 75%）** |
| 3 team records | 13 | 912,590 | DECISIONS（含本轮 2 条 ADR）、TEAM_BOARD、ai-dx/app-dev/docs-writer/release-manager/team-lead 的 STATUS/JOURNAL、`SCORE2-3-RECHECK-20261207.md` |
| 4 README+ai docs | 3 | 63,290 | `README.md`（docs-writer 终版）、`docs/guide/ai/README.md`、`VERIFICATION-history.md` |
| 5 slides（用户版） | 4 | 858,148 | `LFZ-defense.pptx`、`LFZ-defense.pdf`、`acceptance-outline.md`、`csv-v201-20261208.json` |
| 6 SkillTest | 17 | 51,438 | `governance.lfz` + 记录/配置/样例输入/脚本（**无** CSV、JSONL、`*_out.*`、`sample_output.*`） |
| 7 vscode plugin | 14 | 38,341 | 源码 + 配置 + 测试（**无** `node_modules`、`.vsix`） |
| 8 submission guides | 2 | 95,001 | 两人类指南，**100644** |

### 四项强制校验（本轮实测）

| 检查 | 命令 | 结果 |
|---|---|---|
| 空白/行尾 | `git -c core.whitespace=cr-at-eol diff --cached --check` | **exit 0** |
| 无 gitlink | `git ls-files -s \| grep ^160000`；`git diff --cached --raw \| grep 160000` | 两条均 **NONE** |
| 两指南 mode | `git ls-files -s -- submission` | `100644 cff83c8b…` / `100644 638596da…` |
| 禁入项 | staged 清单扫 `ag_news_train.csv/ag_news_12000.jsonl/ag_news_12000_out./sample_output./demo_out./*.vsix/Temp//node_modules//dist/` | **NONE** |
| 无残留未暂存改动 | `git status --short` | 65 行全部为 staged；**0 行未暂存**；`?? submission/` 噪声已消失 |

### 待办 / 提示

- **`.gitattributes` L4 已陈旧**：`/.opencode/skills/lfz-programming/VERIFICATION.md -text` 指向已删除文件；建议后续单独一条删除该行（本轮未擅自改内容行）。
- **`.gitignore` 注释**已按用户要求去掉易失效的具体数字（`7,538 文件 / 182.5 MB` → 「嵌套 .git，重复大量文件」）；`.gitattributes` 注释同样去掉旧字节数。

### 本轮唯一代码改动：`.gitignore`（+34/−2）

| 目标 | 规则 | 依据 |
|---|---|---|
| `submission/`（本仓库独立 clone，嵌套 `.git`，7,538 文件 / **182.5 MB**） | `submission/*` + `!submission/人类开发指南/{LFZ-开发指南.md,lfz-tutorial.html}` | PPT `docs/slides/acceptance-outline.md` P21 路径依赖；其余全为同源重复 |
| `SkillTest/`（29 文件 / 37.2 MB） | `ag_news_train.csv`（28.11 MB）、`ag_news_12000.jsonl`（3.91 MB）、`ag_news_12000_out.*`（train/validation/test/report/audit，共 5 个） | 大数据 + 生成结果不入库，可由 `prepare_real_dataset.ps1` / `governance.lfz` 重建（SHA、行数见 `REAL_DATA_REPORT.md`） |
| `LFZ_VSCode_Plugin/`（34 文件 / 1.4 MB） | `LFZ_VSCode_Plugin/*.vsix` | 打包产物；`node_modules/`（1.36 MB）由既有全局规则覆盖 |

**SkillTest 应用开发记录属课程交付物，必须入库（已写入 `.gitignore` 注释，防后人误删）**：`DESIGN.md`、`IMPLEMENTATION_PLAN.md`、`OUTPUT_DESIGN.md`、`OUTPUT_PLAN.md`、`CLEANUP_DESIGN.md`、`CLEANUP_PLAN.md`、`README.md`、`REAL_DATA_REPORT.md` —— 实测**均未被忽略**。
**SkillTest 忽略集合实测恰为 7 个文件**（8 份记录/文档 + 源码 + 样例 + 配置 + 4 个脚本全部保留）。

### 候选暂存范围（等授权后按组提交，本轮**未**执行）

| 建议提交组 | 提交信息草稿 | 文件 | 规模 |
|---|---|---|---|
| 1 | `chore(git): scope ignore rules for delivery copies and large data` | `.gitignore` | +34/−2 |
| 2 | `feat(app): add AG News governance SkillTest app and records` | `SkillTest/` 保留的 **22** 文件 | 53,209 B |
| 3 | `feat(dx): add LFZ VS Code extension` | `LFZ_VSCode_Plugin/` **14** 文件 | 38,341 B |

**不在我职权内、需各自 owner 提交**：`.opencode/skills/lfz-programming/**`（ai-dx，含 4 改 + `examples/`、`references/` 新增）、`.opencode/team/agents/team-lead/SCORE2-3-RECHECK-20261207.md`、`docs/guide/ai/VERIFICATION-history.md`、`docs/slides/csv-v201-20261208.json`、以及并发中的 `DECISIONS.md` / 各 STATUS/JOURNAL / `docs/slides/LFZ-defense.{pptx,pdf}`。

## 验证证据（本轮实测）

| 检查 | 命令 | 结果 |
|---|---|---|
| 忽略命中 | `git check-ignore -v --stdin < UTF-8+LF pathspec 文件>` | `submission/*`(L67) 命中 README/src/.git/docs 副本；两人类指南文件被 `!…`(L70/71) 判为**不忽略**；`SkillTest` 3 条命中；`LFZ_VSCode_Plugin/*.vsix`(L88) 命中 |
| 不误伤已跟踪 | `git ls-files -ci --exclude-standard` | **0**（源码/文档/测试零影响） |
| 不误伤记录 | check-ignore 对 8 份 SkillTest 记录/文档 | 全部未命中（= 会入库） |
| 保留文件不忽略 | check-ignore 对 `tests/README.md`、`src/main.rs`、`extension.js`、`governance.lfz`、脚本等 | 全部未命中 |
| 空白/行尾 | `git -c core.whitespace=cr-at-eol diff --check -- .gitignore` | **exit 0**；文件 CRLF 88 行 / 裸 LF 0 |
| Git 未动 | `git log --oneline -1`、`git diff --cached --name-only` | `9a6b82d`；staged = 0 |

## 冲突 / 风险（需 team-lead 裁决）

1. **`submission/` 两文件：普通 `git add` 被静默阻断，但可用低层引导以 100644 入库**（详见下节「追加验证」）。两文件在 **submission clone 自身也未被跟踪**（`??`）→ 目前只存在于工作区；若交付时 `submission/` 被重新 clone 或打包排除未跟踪文件，P21 引用路径将失效。**可选修法（需 team-lead 决定）**：① 低层引导（`hash-object -w --no-filters` + `update-index --cacheinfo`，两条 100644 entry）**+ 建议同步加 `-text` 钉字节**；② 纯忽略 + 清单注明「本地交付」；③ 移走 `submission/.git` 后正常 `git add`（最干净但改变 clone 性质）。
2. **`git add -A` 会把 `submission/` 暂存为 gitlink（mode 160000）**：实测 `git add -A -n` 输出 `add 'submission/'` 并警告 embedded repo。已把纪律写进 `.gitignore` 注释 + ADR：一律显式路径 + 提交前 `git diff --cached --raw | findstr 160000` 必须为空。
3. **SkillTest 两套变体**：本轮调查发现 `DECISIONS.md` 2026-12-07 22:24/22:26 的 app-dev ADR 描述 `SkillTest/{scheduler.lfz,verify.lfz,sample.csv,fixtures/large_es.csv}`，但这些文件**只存在于 `Temp/skilltest-retest-20261207/`（gitignored）**，根 `SkillTest/` 实为 AG News `governance.lfz` 变体（215 行）。**若答辩要求的是「排期 CLI」应用，当前可交付区没有它**；请 team-lead 裁定交付哪一个（我不移动/删除文件）。
4. **`SkillTest/*_out.*` 含 `report.json`（1.1 KB）已按「生成结果不入库」忽略**：`REAL_DATA_REPORT.md` 保留行数/SHA + 重建脚本，机器可核对性依赖重跑。若要以 `report.json` 作证据锚点，加一行 `!SkillTest/ag_news_12000_out.report.json` 即可（1.1 KB）。
5. **工作树非空**：并发会话仍在改 `.opencode/team/**`、`docs/guide/ai/README.md`、`docs/slides/*`；本轮 end-state 不可能是「干净工作树」，缺口来自并发写入而非本轮遗漏。

## 追加验证（2026-12-08 00:40）：`submission/` 两文件能否以 mode 100644 入库

全部在**独立 `GIT_INDEX_FILE` 临时 index** 内做，主 index 与 HEAD 全程未动（`main_staged=0`、HEAD `9a6b82d`）。

| 实验 | 命令 | 结果 |
|---|---|---|
| 机制对照 | `git add -- SkillTest/governance.lfz`（临时 index） | `100644` 入库成功 → 临时 index 机制有效 |
| 机制对照 2 | `--pathspec-from-file`（UTF-8+LF，ASCII 路径） | `100644` 成功 |
| **正题（普通写法）** | `git add -- submission/人类开发指南/LFZ-开发指南.md` | **exit 0 但 index 无任何 entry（静默 no-op）** |
| **正题（`-f`）** | `git add -f --paths-from-file …/lfz-tutorial.html` | exit 0，仍无 entry → force 无效 |
| 负控（排除编码假象） | 不存在的 `submission/人类开发指南/NOPE-不存在.md` | **`fatal: pathspec … did not match`，exit 128** → 路径解析正常，是嵌入仓库边界阻断 |
| 唯一"普通"结果 | `git add -- submission` | 写入 gitlink **`160000 9a6b82d…`**（无 `.gitmodules`，悬空 submodule 引用）→ 不可用 |
| **低层引导（可行）** | `git hash-object -w --no-filters -- <file>` + `git update-index --add --cacheinfo 100644,<blob>,<path>` | 两条 entry 均 **mode 100644**，blob 与工作区字节一致 |
| 引导后 status | `git status --porcelain -uall`（临时 index） | 仅 2 行 `A  submission/人类开发指南/…`；**无 `?? submission/` 噪声、无 gitlink** |
| 引导后幂等 | 对同一路径再 `git add` | 正常、entry 不变 |
| 引导后 `git add -A -n` | — | **不再指向 gitlink**，只列尚未入库的另一文件 → gitlink 风险随首个 tracked 文件消失 |

**字节事实**：两文件均为纯 LF（`LFZ-开发指南.md` 8,769 B / 211 LF / 0 CRLF / SHA-256 `5E23D650…5866`；`lfz-tutorial.html` 86,076 B / 1,761 LF / 0 CRLF / SHA-256 `959001EE…9816`）。`git check-attr -a` 对两路径**无属性** → `core.autocrlf=true` 检出时会 LF→CRLF，**字节漂移**；若要逐字节保真，需在 `.gitattributes` 加 `submission/人类开发指南/** -text`（第三条被改文件，**待批准**）。
**副作用披露**：引导用 `hash-object -w` 会写入 2 个 loose object（不影响 index/ref/commit）；全新 clone 后 `submission/` 只会出现这两个文件（无 `.git`、无其余内容），P21 路径存在但目录不是完整交付副本，需在清单注明。

## 下一步（建议，按序）

1. team-lead 裁决风险 1 的修法（推荐：低层引导 + `-text` 钉字节）与风险 3（SkillTest 交付哪个变体）。
2. docs-writer README 完成后，我按组 1→2→3 做原子提交（显式路径），提交前跑 gitlink 守卫；随后 `git push origin v2-language-identity`（普通推送，非 force），并做 `git log --oneline -5` + `git status` 回执。
3. 交付清单 `docs/reports/delivery-checklist.md` 增补「SkillTest / VSCode 插件 / submission 边界」三行说明（**归 docs-writer 改，我不越界**）。

## 关键经验

- **`git check-ignore` 的路径必须用 UTF-8 无 BOM + **LF** 行尾的 pathspec 文件**：`[System.IO.File]::WriteAllLines` 写 `\r\n` 会让中文路径带 `\r`，导致精确 negation 不匹配、只有通配规则命中（本轮第一次探测就踩到，误以为 negation 失效）。
- **嵌套仓库 = 目录边界**：只要目录内有 `.git`，父仓库既不追踪内部文件、也不理会其中的 negation；`git add -A` 还会静默把整目录当 gitlink 暂存。忽略文件只能「限制」，不能「取子集」。
- **PS 5.1 控制台按 GBK 显示中文**：`Get-ChildItem` 输出里中文目录名显示为 `���࿪��ָ��`，但文件本身是 UTF-8；判定编码要看字节/用 Read 工具，不要凭控制台乱码下结论。
- **`.gitignore` 也要 CRLF 一致**：追加时若 `WriteAllText` 只补 LF，会出现「87 CRLF + 1 LF」混合并触发 `LF will be replaced by CRLF` 警告；统一转换后 `diff --check` 才干净。
