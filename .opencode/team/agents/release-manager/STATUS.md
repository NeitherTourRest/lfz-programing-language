# release-manager — 工作状态

> 最后更新：2026-12-07 18:34 by release-manager（子会话任务：runner 通道分离修复 4 组提交 + push）

## 当前状态：runner 修复提交完成并 push `v2-language-identity`

- 分支：`v2-language-identity`；本次 base HEAD **`42a3172`**（`team: tutorial round records`），远端当时同为 `42a3172`。
- 组 1 `fix(test-runner): separate stdout/stderr channels for expect capture` → **`90a5275`**
  - `src/builtins.rs`、`src/test_runner.rs`、`src/cli.rs`、`tests/test_runner.rs`、`tests/cli.rs`、`docs/tooling/runner-contract.md`（6 文件 +744/−97）
- 组 2 `test(blackbox): migrate attach goldens to stderr, add msg_contains and IO output oracles` → **`23ea3e1`**
  - `tests/cases.json`、`tests/lfz/test_builtins_io.lfz`、`tests/lfz/test_enum.lfz`、`tests/lfz/test_named_args.lfz`、`tests/REPORT.md`、`tests/coverage-matrix.md`、`tests/evidence/2026-12-07-runner-fix/**`（16 文件 +614/−46）
- 组 3 `docs: independent review of runner channel fix` → **`6546d14`**
  - `docs/reports/runner-fix-independent-review.md`（279 行）
- 组 4 `team: runner fix round records` → 见最终回执
  - `.opencode/team/DECISIONS.md`（3 条本轮 ADR：runtime 三态 sink / tooling capture-child+schema / test-engineer golden 迁移与负例口径）、runtime-dev/tooling-dev/test-engineer/verifier 的 `STATUS.md`+`JOURNAL.md`，另并入本人 `STATUS.md`/`JOURNAL.md`
- 版本锚点未动：annotated tag **`v2.0.0`** 仍 `2a74af32bd9a32b76ed2a4156ea61ab85943c9de`；未推 tag、未 merge main、非 force-push。

## 提交前核对（逐项 `git status --short`）

| 项 | 结果 |
|---|---|
| 已跟踪修改 | 21 项，与任务书 4 组文件一一对应，无多无少 |
| 未跟踪（入库） | `docs/reports/runner-fix-independent-review.md`、`tests/evidence/2026-12-07-runner-fix/`（10 文件，含 3 个 0 字节 `.err` 反证文件） |
| 未跟踪（不入库、未触碰） | `.mineru-service.lock`（0 B）、`.mineru-service.lock.baiduyun.uploading.cfg`（472 B）、`blobs/`（2 blob 文件）——与本任务无关的外部工具/缓存产物，按任务书要求保持未跟踪并如实报告 |
| 禁止项 | `Temp/`、`dist/` 被 `.gitignore` 忽略；`__pycache__/`、`target/` 无入库项 |

## 进行中

- 无。4 组提交、push、终验在本任务内闭环。

## 阻塞

- 无。

## 下一步（建议）

1. 本轮为 `v2.0.0` tag 之后的普通提交追加；tag 是否移动由 team-lead 明确授权，我默认不动。
2. 无关未跟踪物（`.mineru-service.lock*`、`blobs/`）建议由 team-lead 决定是否加入 `.gitignore` 或清理，我不擅自处理。
3. `docs/reports/delivery-checklist.md` 是否体现本轮 runner 修复，由 docs-writer/team-lead 决定。

## 关键经验

- **分组提交按任务书路径显式 `git add`**：禁止 `git add .`；每组提交前 `git diff --cached --stat` 核对条目与任务书一致。
- **0 字节证据文件也是证据**：`tests/evidence/.../run-*.err` 为空正是「stderr 无输出」的反证，应原样入库。
- **无关未跟踪物不臆断**：`.mineru-service.lock*`、`blobs/` 不与任务书相关，保持未跟踪、不修改、在汇报中列明。
- **PowerShell 5.1 不支持 `&&`**：多命令用 `;` 分句。
- **收工记录并入末组提交**：本人 STATUS/JOURNAL 在组 4 前更新并一并提交，既满足收工协议又保证终态 `git status --short` 为空。
