# docs-writer 状态

## 当前（2026-12-08 14:55，README 定版核对修正后）

根 README 已按用户独立复核修正发布事实、拆分内置与记录解构，并修正 sample 输出与 PATH 用法。本轮只改 `README.md` 与本人 STATUS/JOURNAL。

### 当前 README
- `README.md`：**170 行 / 11,527 B**（行数链：重写前 460 → 152 → 165 → 166 → 170）。
- 性能：同窗口 2026-12-07 通用 6 对×3 档（v2.0.1）18/18 输出一致、整进程 **12/18 更短**、启动 11.719 vs 41.377 ms；2026-12-08 CSV→JSON（v2.0.1）**4.32×/3.94×/3.56×**，明示 native 融合 `csvGroupSum` 特定场景；R304 OPEN 标为 2026-12-06 内部门槛、非课程第 3 项通过条件。
- 交付物：8 项路径；人类指南 `submission/人类开发指南/` 两文件；PPT 29 页；submission 索引链接已删，改为「本地打包副本未纳入 Git 跟踪（仅保留两份人类指南）」。
- 测试：突出当前 v2.0.1 `841/841`、`248/248`；Windows 825 / Linux 789 降为一句 V2.0.0 历史限定。
- AG News：明确 `ag_news_train.csv`、`ag_news_12000.jsonl`、`ag_news_12000_out.*` 被 `.gitignore` 排除，新 clone 没有，按 `REAL_DATA_REPORT.md` 下载→`prepare_real_dataset.ps1`→`governance.lfz`→`verify_real_dataset.ps1` 重建；`verify_real_dataset.ps1` 需 `lfz` 在 PATH。
- 语言能力：内置（共 79 个）与检查型记录解构（语法）拆为两个 bullet，避免把解构误算进 79 个内置。
- 快速开始/AG News：删除「`sample_output.*` 随仓库提供」，改为 sample 输入/配置可直接跑、输出运行时生成；`verify_real_dataset.ps1` 前给出可复制的 `$env:PATH = (Resolve-Path ..\dist).Path + ';' + $env:PATH`（或 `scripts\install-lfz.ps1`）；快速开始注明下载的 `lfz.exe` 需移入 `dist\` 或改命令。

### 校验（证据）
1. 行数：重写前 460 → 152 → 165 → 166 → 最终 **170**（robust `\n` 计数）。
2. stale 模式 `4.47` / `14/18` / `3.7` / `SUBMISSION-README` / `未重跑性能` 命中均为 **0**。
3. 现有数字：`12/18`×1、`4.32×`×1、`3.94×`×1、`3.56×`×1、`841/841`×1、`248/248`×1。
4. 本地相对链接 **15/15** 存在；`git -c core.whitespace=cr-at-eol diff --check -- README.md` exit 0。
5. 数据源：`docs/slides/csv-v201-20261208.json`（4.3211 / 3.9369 / 3.5603）、`.opencode/team/agents/team-lead/SCORE2-3-RECHECK-20261207.md`（12/18、11.719 vs 41.377 ms）、`docs/slides/acceptance-outline.md`。
6. 本轮新增：`sample_output.*` 不再写「随仓库提供」；PATH 改为把 `dist` 目录加入（`Resolve-Path ..\dist`），并列出 `scripts\install-lfz.ps1` 备选；快速开始补 `Move-Item` 放置说明。`scripts\install-lfz.ps1` 已确认存在。

### 口径与边界
- 不混用 2026-12-06 旧窗口与 2026-12-07/08 本轮窗口；CSV 优势限定为 native 融合 `csvGroupSum` 任务级。
- 未修改 `docs/spec/`、`src/`、`tests/`、`dist/`、PPT、AI skill、其他角色文件；未 commit/push。

## 待处理 / 需 team-lead 知会
1. 未 commit/push；交 release-manager 推送 `v2-language-identity`，不动 main。
2. `submission/` 未跟踪；README 已按 release-manager 约定只说「仅保留两份人类指南」，不再链接 `SUBMISSION-README.md`。
3. `SkillTest` 大输入/输出将由 `.gitignore` 排除，README 已给重建路径。

## 历史
- 2026-12-08：修正 sample 输出表述与 PATH 用法；快速开始加 `lfz.exe` 放置说明；README 166→170 行。
- 2026-12-08：语言能力拆分「内置 79 个」与「记录解构（语法）」；README 165→166 行。
- 2026-12-08：README 发布事实冲突修正（152→165 行；性能 12/18、CSV 4.32/3.94/3.56、AG News 重建说明）。
- 2026-12-08：冻结后重写根 README（面向访客/验收，去除 T19–T30 流水账）。
- 2026-12-07：教程页白话重写（42 例未动，−30.7% 说明文字）。
- 2026-12-07：README 新增「如何获得可运行的解释器」。
- 2026-12-07：V2.0.1 口径刷新（README/guide/tutorial），教程页 42 例新 dist 复验。
- 2026-12-07：B-1 修复（输入块末尾 LF）与 O-1/O-2 口径；教程页 42 例。
- 2026-12-07：菜鸟风格单页语法教学网页交付（12 章 / 42 实例 / 79 内置）。
- 2026-12-06：README/交付清单/Linux 报告当前 V2 口径同步；架构导读 `.rs` 计数 26；PPT 13 页同步。
- 2026-12-04：V2 人类向文档绑定最终候选 02（69 次示例：66 exit0 + 3 预期失败）。
- 2026-12-03：T30 记录解构与 CSV 人类向指南（候选 01 → 02 证据）。
- 2026-12-01：T29/Linux 当前状态文档刷新。
- 2026-11-21：架构导读；2026-11-18：T27 findIndex 指南验收。

无阻塞。
