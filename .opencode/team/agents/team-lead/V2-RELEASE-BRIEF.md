# V2.0.0 发布 brief（branch `v2-language-identity`，不 push/merge）

> 派发对象：release-manager。**前置**：verifier 对 candidate-02 出 GO；刷新波与 Python 对照完成；team-lead 明确授权（本任务即授权）。
> 候选：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`，`--version=lfz 2.0.0`。

## 任务
1. **预检**：`git status --short`、`git diff --stat`；确认 `Temp/`、`dist/`、`__pycache__/`、`benchmarks/t30/results/inputs/` 等为忽略项；确认 `.gitattributes` 对 `src/**`、`Cargo.toml/lock`、`app/golden/**` 的 `-text` 策略仍生效；不得 `git add .`。
2. **归档旧 dist**：旧 `dist/lfz.exe` = v1.4.0，1,209,344 B，SHA `e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194`。发布前把它归档到 `Temp/V2/archive/lfz-v1.4.0.exe`（app-dev 已预放同字节；以 SHA 核验，不可用 V2 冒充）。若 dist 已是别的字节，保留现状并报告。
3. **原子提交**（在 `v2-language-identity` 上；按关注点分组，具体路径以 `git status` 与 diff 为准）：
   - core 前端（ast/lexer/parser/error/modules + 前端单测）；
   - runtime（evaluator/env/value/builtins/json_codec + runtime 单测 + 热路径修复）；
   - tooling（cli/test_runner/formatter + runner contract + CLI 迁移测试）；
   - 黑盒测试（tests/lfz、tests/csv、tests/cases.json、fixtures、REPORT/覆盖矩阵、tests/evidence）；
   - 应用（app/**，含 golden/.gitattributes；不含 t30_orders 业务 oracle 变化）；
   - 人类文档与 AI skill（README、docs/guide、.opencode/skills、examples）；
   - 报告与证据（docs/reports/V2-*、benchmarks 新 harness、Python 对照、verifier 报告）；
   - 版本与发布（Cargo.toml/lock 2.0.0、V2-candidate-02、delivery checklist）；
   - 答辩包（docs/slides/**）；
   - 团队记录（.opencode/team/**、DECISIONS 追加）。
4. **tag**：annotated `v2.0.0`，指向包含交付清单与最终验收记录的提交；**不得移动/覆盖 `v1.4.0`**。tag message 摘要 V2 四项、825/248、候选02 SHA、R304 OPEN 口径。tag 对象 SHA 记录在 release-manager STATUS/JOURNAL（不要写进被 tag 的提交自身）。
5. **dist 发布物**：复制候选02 → `dist/lfz.exe`；跑 `dist\lfz.exe --version`（`lfz 2.0.0`）、`dist\lfz.exe test --json`（248/248）、`python -B app/verify_sortviz.py --lfz dist\lfz.exe --expected-sha 7088db…`（16/16）、`python -B app\t30_orders\verify.py --binary dist\lfz.exe`（15/15）。证据写入新目录 `docs/reports/V2-release-evidence/`，不覆盖 T30 证据。
6. **交付清单**：`docs/reports/delivery-checklist.md` 顶部新增「2026-12-04 V2.0.0 最终交付」节：8 项提交物位置/命令/状态、tag `v2.0.0`（说明对象 SHA 由 `git rev-parse` 复核）、候选02/ dist SHA、825/248、R304 两窗16/19/OPEN、T25 残余、Agent对照未跑、Linux/PPT目检/PDF 缺口、提交分组。历史 T30 节保留。
7. **收尾**：release-manager STATUS/JOURNAL；DECISIONS ADR（V2.0.0 发布/版本对齐/candidate-02）；`git diff-check`；不 push、不 merge `main`、不改项目外文件。简报：commit 数/最终 commit/tag 对象、dist SHA、dist 三命令结果、清单路径、未完成项。
