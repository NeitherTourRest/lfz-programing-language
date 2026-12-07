# docs-writer 状态

## 当前（2026-12-07 18:55，V2.0.1 口径刷新完成）

team-lead 发布 v2.0.1（runner 通道分离修复）。本轮把 README / `docs/guide` / `docs/tutorial` 中**当前口径**的旧引用刷新为 v2.0.1，历史段落保留并显式标注；同时用新 dist 复跑教程网页全部 42 例。

### 本轮产出
- `README.md`：
  - 顶部新增「V2.0.1 已发布（2026-12-07，tag v2.0.1）」节：`dist/lfz.exe` **1,485,824 B**，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`，`--version` → `lfz 2.0.1`；tag 对象 `a680eec05792291c33b227350809d5148c262508`，peel `25df254`。
  - Rust 当前口径 **841/841**（并行/串行；V2.0.0 为 825，+16 runner 回归；构成 lib 621 / main 74 / cli 32 / test_runner 22 / cli_t12 12 / cli_t14 12 / cli_t16b 7 / cli_t16c 5 / cli_t17 9 / cli_t18a 6 / cli_t18b 3 / cli_t20 7 / cli_t21 5 / unit 26），黑盒 248/248（两轮逐字节一致），旧 229 零回归。
  - 「当前 V2.0.0 发布物验证」→ V2.0.1（版本/dist/Rust/黑盒/标签行）；快速开始 `cargo test` 注释 825→841；Linux 保留 V2.0.0 789/789 并注明 V2.0.1 未重跑；demo 版本标注改 V2.0.1。
  - V2.0.0 段落改为历史：`7088db02…` 标为「v2.0.0 历史，见 `dist/archive/lfz-v2.0.0.exe`」；性能段注明「V2.0.0 窗口，V2.0.1 未重跑」。
  - 证据表新增：v2.0.1 发布复跑、runner 修复独立复核（`docs/reports/runner-fix-independent-review.md`）、教程 42 例 V2.0.1 复验；交付物索引教程行仍 42 例。
- `docs/guide/`：
  - `README.md`：当前发布物改 V2.0.1/E53AB450/`lfz 2.0.1`，Rust 841/841，tag `v2.0.1`；R304 口径注明同 V2.0.0、未重跑性能；示例实跑说明标为 V2.0.0 并注明 V2.0.1 语义未变。
  - `reference.md`、`tutorial.md`、`testing.md`：更新日期/版本标注为 V2.0.1，示例实跑标为 V2.0.0 + 语义未变。
  - `records-csv.md`：当前发布物改 V2.0.1；REPL 迁移片段仍标 V2.0.0 实跑。
  - `errors.md`：「候选 02 实跑」→「候选 02 / V2.0.0 实跑；语义同 V2.0.1」。
  - `lfz-tutorial.html`：brand/侧注/footer 三处 v2.0.0（候选 02）→ v2.0.1。
- `docs/tutorial/`：
  - `lfz-tutorial.html`：title、顶栏 ver、侧注、meta、安装段 `--version`、页脚版本与「所有示例在 dist\lfz.exe (SHA …) 上实测」全部改 V2.0.1 / `E53AB450…49D2`；**42 个代码块与结果框未改**。页面 **96,448 B**，SHA-256 `4FEB33835BB36B036749E33D085A9405D06160492987FB4A6A0461677871EF34`。
  - `README.md`：顶栏版本 `V2.0.1`，发布物字节/SHA/版本改新值，新增「42 例已在新 dist 复验」说明，页脚 SHA 更新。
  - `evidence.md`：环境表改 `lfz 2.0.1` / 1,485,824 / `e53ab450…` / 页面 96,448 / `4feb3383…`；新增 **§7 V2.0.1 复验**（方法、汇总、42 行逐例 exit/SHA/页面一致表、输入文件与结论）。

### 验证（证据）
- 解释器：`dist/lfz.exe` 1,485,824 B，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`，`lfz --version` → `lfz 2.0.1`。
- 42 例复验（`Temp/tutorial-gen/verify_v201.py`，从页面解析代码块与 2 个输入文件后实跑）：
  - `total=42`，`exit0=28`，`exit2=14`，`unexpected=[]`；
  - 与 V2.0.0 基线逐例比较：exit + stdout/stderr 原始字节 SHA-256 **42/42 相同**（`sha_all_same=true`）；
  - 页面结果框（去末尾换行口径）与实跑输出 **42/42 相同**（`page_all_same=true`）。
  - 原始结果：`Temp/tutorial-gen/results-v201.json`（Temp，不入库）。
- 文档一致性：`rg` 复查 README/guide/tutorial，剩余 `V2.0.0`/`7088db02`/`825` 均为显式历史或「当时」口径。
- `git -c core.whitespace=cr-at-eol diff --check` **exit 0**（仅既有 LF→CRLF 警告）。
- 改动文件 11 个：`README.md`；`docs/guide/{README,reference,tutorial,testing,records-csv,errors}.md`；`docs/guide/lfz-tutorial.html`；`docs/tutorial/{lfz-tutorial.html,README.md,evidence.md}`。

### 范围
- 未改 `docs/spec/`、`src/`、`tests/`、`app/`、`dist/`、AI skill、PPT、团队看板/状态。
- 未提交、未委派。

## 待处理 / 需 team-lead 知会
1. guide 内多数示例的历史实跑记录仍绑定 V2.0.0（本轮只复跑教程网页 42 例）；文案已显式标注「语义同 V2.0.1」，未伪称重跑。
2. `docs/tutorial/` 整体仍未纳入 git（`?? docs/tutorial/`），提交由 release-manager/team-lead 统一处理。
3. `Temp/tutorial-gen/gen.py` 仍按旧逻辑生成页面；若将来重跑生成器会覆盖本轮版本号/SHA 修改，须先同步生成器/part 文件。
4. 答辩前建议浏览器目检页面顶栏版本与页脚 SHA 显示。

## 历史
- 2026-12-07：B-1 修复（输入块末尾 LF）与 O-1/O-2 口径；教程页 42 例。
- 2026-12-07：菜鸟风格单页语法教学网页交付（12 章 / 42 实例 / 79 内置）。
- 2026-12-06：README/交付清单/Linux 报告当前 V2 口径同步；架构导读 `.rs` 计数 26；PPT 13 页同步。
- 2026-12-04：V2 人类向文档绑定最终候选 02（69 次示例：66 exit0 + 3 预期失败）。
- 2026-12-03：T30 记录解构与 CSV 人类向指南（候选 01 → 02 证据）。
- 2026-12-01：T29/Linux 当前状态文档刷新。
- 2026-11-21：架构导读；2026-11-18：T27 findIndex 指南验收。

无阻塞。
