# docs-writer 状态

## 当前（2026-12-04，V2 人类向文档绑定最终候选 02）

人类向文档、示例与证据已从 candidate-01 刷新到**最终候选 02**；candidate-01 运行记录保留为历史，未覆盖。

### 本轮改动
- `README.md`：V2 章节标题/示例证据改为候选 02（1,488,384 B，SHA-256 `7088DB02…FBD39`，`lfz 2.0.0`）；补官方 Rust **825/825**、黑盒 **248/248** 与候选 02 报告链接；证据表改候选 02。
- `docs/guide/README.md`：当前候选段、V2 示例证据、测试口径改候选 02 与 825/248。
- `docs/guide/reference.md`、`docs/guide/tutorial.md`：页头候选 01→02；tutorial 示例 SHA/版本改候选 02。
- `docs/guide/lfz-tutorial.html`：侧栏注与页脚候选 01→02。
- `docs/reports/V2-human-guide-evidence.md`：当前值全部改候选 02；新增 §0 候选历史（candidate-01 保留）；新增 §3.1 与 candidate-01 的 200 文件逐字节比较（0 diff）。
- 未改 `docs/guide/ai/**`（ai-dx 领地）。

### 证据（候选 02）
- 候选：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`；跑前跑后一致；`--version` → `lfz 2.0.0`。
- `lfz test`：**248/248，exit 0**，输出与候选 01 逐字节一致（`Temp/V2-docs/candidate-02/test-summary.out`）。
- 69 次核心示例：**66×exit 0，3 次预期失败**（HTML 记录解构类型错、教程 assert 失败、REPL 解构失败）。
  - HTML 27、教程 23、guide README 6、reference 8、README 1、life 1、REPL 1、A1 2。
  - 新证据目录：`Temp/V2-docs/candidate-02/`。
- 额外：10 个精确命名示例、9 个 `check`、11 条负例探针复跑；日志同目录。
- 比较：`Temp/V2-docs/compare-candidate-01-02.py` → `compared 200 files; diffs 0`（`Temp/V2-docs/candidate-02/compare.txt`）。
- `examples/life.lfz` exit0，末尾 `life.lfz.(top).expected: 5` / `actual: 5`。
- `;;` 残留仍仅迁移说明/负例/历史；当前可执行示例不用旧语法。

### 行尾/空白
- 本轮 10 个文件逐行真实行尾空格/TAB = 0。
- `git -c core.whitespace=cr-at-eol diff --check`（本轮文件）exit 0。
- 默认 `git diff --check` 仅对 `.gitattributes` 中 `-text` 的 CRLF 指南报 CR-at-EOL；未做换行转换。

### 范围
- 未改 `src/`、`tests/`、`docs/spec/`、需求/看板、AI skill、PPT、`app/`、`dist/`。
- 未提交、未委派、未测性能、未宣称 Agent 收益。

## 待处理 / 需 team-lead 知会
1. 本证据绑定最终候选 02；`dist/lfz.exe` 仍为 T30 候选 02，发布时由 release-manager 切换/归档。
2. `docs/guide/ai/**` 由 ai-dx-engineer 同步。
3. candidate-01 历史证据保留在 `Temp/V2-docs/{readme,guidereadme,reference,tutorial,html,examples,probe}/` 与根日志，未覆盖。

## 历史
- 2026-12-04，V2 人类向文档首版（candidate-01）。
- 2026-12-03，T30 记录解构与 CSV 人类向指南（候选 01 → 02 证据）。
- 2026-12-01，T29/Linux 当前状态文档刷新。
- 2026-11-21，架构导读；2026-11-18，T27 findIndex 指南验收。

无阻塞。

2026-12-04：删除 `JOURNAL.md` 末尾多余空行（保留单换行），`git -c core.whitespace=cr-at-eol diff --check -- .opencode/team/agents/docs-writer/JOURNAL.md` exit 0。
2026-12-04：`records-csv.md` 页头已分开标注 V2 候选 02 与 T30 历史基线，明确 CSV 主示例未在候选 02 重跑；`git diff --check` 该文件 exit 0。
2026-12-05：`README.md` 与 `docs/guide/README.md` 当前状态改为 V2.0.0 已发布（本地 tag `v2.0.0`、`dist/lfz.exe`=候选02、825/248、R304 OPEN 16/19），T30/T29/T14/T12 历史 dist 标历史；两文件 diff-check exit 0。
2026-12-06：`README.md` 与 `docs/guide/README.md` 的 V2 状态改为已推送 GitHub（4 分支 + v1.4.0/v2.0.0 tags），删除“未 push”；两文件 diff-check exit 0。
2026-12-06：`V2-human-guide-evidence.md` 加发布后补记，并把 §7 的 dist 表述改为“证据快照时为 T30、发布后已替换为 V2 候选02”；该文件 diff-check exit 0。
2026-12-06：当前人类向文档的候选路径改为 `dist/lfz.exe` / `dist/archive/lfz-v1.4.0.exe`，records-csv 示例路径由 `Temp/T30-docs` 改为 `dist/`；所列文件 `git grep Temp/V2|Temp/T30` 为 0，diff-check exit 0。
2026-12-06：`docs/guide/architecture.md` 的 `.rs` 计数由 25 改 26（2026-12-06 实测），并补 `csv.rs` 职责行；该文件 diff-check exit 0。
2026-12-06：README 交付索引/当前计数同步（src 26、tests 248、sortviz 370、PPT 30 页）；补 V2 审计口径与“趣味 Demo”；testing.md 改 248/2026-12-06；reference.md 修正结构体字面量写法；diff-check exit 0。
2026-12-06：README“趣味 Demo”节补 Tkinter GUI 入口 `python app\gui\lfz_studio.py`；README diff-check exit 0。
2026-12-06：README PPT 交付物页数 30→18（验收稿），并补验收大纲 `docs/slides/acceptance-outline.md`；README diff-check exit 0。
2026-12-06：PPT 再优化到 13 页（10 分钟版）后同步当前 V2 引用：README L253 `18 页（验收稿）`→`13 页（10 分钟版）`、L393 `15 分钟时间轴`→`10 分钟时间轴（含 5 分钟极限版）`；`docs/reports/delivery-checklist.md` L47 `18 页（验收稿），131,570 B`→`13 页（10 分钟版），113,341 B`、`qa-prep.md`（21 问→24 问），L87 V2-G5 `18 页结构/文本断言`→`13 页`。仅改当前 V2 引用，历史快照行（25/30 页）未动；实测 PPT 113,341 B / SHA-256 `5A96F54D…2EC6BC`；`git -c core.whitespace=cr-at-eol diff --check` exit 0（仅 LF→CRLF 提示，无空白错误）。无提交、无委派。
2026-12-06：收尾轮同步当前 V2 口径（历史快照保留）。README：825 改为便携 rustc/cargo 1.100.1 复跑（并行/串行各 825、新 exe `57F0163C…20CA6` 功能等价、248/248、sortviz 16/16）并补 Linux 789/789；性能改启动 4.47×（历史 4.54×）、14/18 更快、R304 OPEN（重建基线窗 18/19、独立复算一致）；新增「诚实边界」四条闭合（825/Linux/Agent 对照/PPT 目检），删除旧的“未复跑/未跑/未目检”表述；交付索引补 PDF 与新报告，验收表补 6 行。delivery-checklist：B 表 #2/#4/#8、C 节、E 表 V2-G1/G3/G4/G5、F 节同步；G3/G4/G5 标 ✅ 闭合，R304 保持 OPEN。linux-compatibility：末尾追加 9. 2026-12-06 V2 Linux 复跑（789/789、248 golden 0 差异、36=27+6+3、WSL 全 M 行尾假象）。三文件 `git -c core.whitespace=cr-at-eol diff --check` exit 0；未提交/未委派，未改 src/tests/spec/PPT/app/dist。
