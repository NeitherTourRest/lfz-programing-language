# ai-dx-engineer — 当前状态（2026-12-06 发布后路径清理）

- 当前状态：active AI skill/AI 指南已从已删除的 `Temp/` 路径切换到发布产物 `dist/lfz.exe` / T30 历史归档 `dist/archive/lfz-v1.4.0.exe`；未改 SKILL 语义/示例逻辑；未改 src/tests/spec/需求/看板/人类指南/PPT/app；未提交/委派。
- 发布候选：`dist/lfz.exe`，`lfz 2.0.0`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`；T30 历史归档 `dist/archive/lfz-v1.4.0.exe`，1,209,344 B，SHA-256 `E7C2CD40…CEA8194`。
- 路径清理：
  - 当前候选 → `dist/lfz.exe`（SKILL/README/VERIFICATION/AI 指南头）。
  - T30 历史候选 → `dist/archive/lfz-v1.4.0.exe`，明确“历史归档”。
  - `Temp/V2/app-verify/skill-l2-repro.txt` → `app/DEV_RECORD.md` §9.7 + `docs/reports/V2-app.md`。
  - `Temp/V2-skill/transcript-candidate-02.txt` → `docs/reports/V2-skill-evidence.md`（含 §10 发布后 dist 复跑）。
  - `Temp/T30-skill-candidate-02/transcript.txt` → `docs/reports/T30-skill-evidence.md` / 标历史。
  - T30 CSV 示例的 scratch 文件 `Temp/T30-skill/orders.csv` → `Temp/lfz-skill-orders.csv`（仍为可创建的单文件，不依赖已删目录）。
- 发布后 dist 复跑（2026-12-06）：
  - 7 示例：`01`–`05`、`07` check/run 全 exit0；`06` check0、`--max-steps 10000` run exit2（`ExecutionLimitError`，设计如此）。
  - 1 负例：`#42`+`let x=1`+`;;`+`print(x)` → exit2，消息 `SyntaxError: ';;' 已废弃…`。
  - 输出与候选02 一致；`dist` SHA 前后一致。
- `git grep -n 'Temp/V2\|Temp/T30' -- .opencode/skills/lfz-programming docs/guide/ai` → **0 命中**（不再有当前命令指向已删路径）。
- 旧 `;;` 示例：`docs/guide/ai/examples/*.lfz` = 0；仅迁移说明/负例。
- diff-check：`git -c core.whitespace=cr-at-eol diff --check -- .opencode/skills/lfz-programming docs/guide/ai docs/reports/V2-skill-evidence.md` exit0。
- 未覆盖：**V2 Agent 对照仍未跑**；R304/性能/Linux 未重跑；全量测试属 test-engineer/verifier。
- 下一步：若 lead 派 V2 同题 Agent 对照，按实记录；dist 再变时同步当前路径与 §10。
