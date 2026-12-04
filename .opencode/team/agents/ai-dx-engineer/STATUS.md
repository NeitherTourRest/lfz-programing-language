# ai-dx-engineer — 当前状态（2026-12-04 候选02 刷新）

- 当前状态：当前 AI skill/AI 指南/示例/证据已绑定最终候选02；历史 candidate-01 证据保留。未改 src/tests/spec/需求/看板/人类指南/PPT/app；未提交/委派。
- 最终候选：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，`lfz 2.0.0`，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`（刷新前后一致）。官方计数 Rust **825/825**、黑盒 **248/248**。
- 已更新：
  - `SKILL.md`：版本对齐/§0 入口/§4.7/§6.10/§9/§10 绑定候选02；2.0.0、825/248；历史 candidate-01 指向证据报告 §9。
  - `README.md`、`VERIFICATION.md`、`prompt-template.md`：候选02 SHA/大小/版本；§12 标题与命令改 02；V2 最小基线/负例说明复跑。
  - `docs/guide/ai/README.md`：与 SKILL 正文同步（候选02 页头）。
  - `docs/reports/V2-skill-evidence.md`：当前段全部改候选02；新增 §9 candidate-01 历史（旧 SHA/大小/1.4.0 保留）。
- 候选02 实跑：
  - 7 个示例：`01`–`05`、`07` check/run 全 exit0；`06` check0、run 在 `--max-steps 10000` 下按设计 `ExecutionLimitError` exit2。
  - 24 条负例全部 exit2，消息逐字符匹配 spec（与候选01 一致）。
  - 正例：`probe_features`、`a1_plain`/`a1_scoped`（A1 透明）、`early_return`、`v2_baseline`、`demo`、`--json` 通道、`check` 零输出全部通过。
  - app-dev 机械替换反例：check/run exit0，但 name/count/grade 快照静默消失（红线仍在 §4.7-A0、§6.10.2、§8）。
- 旧 `;;` 残留：`git grep -n ';;' -- .opencode/skills/lfz-programming docs/guide/ai` = 55 处，全部迁移说明/负例；`docs/guide/ai/examples/*.lfz` = 0。示例无旧 `;;`。
- 证据：`Temp/V2-skill/transcript-candidate-02.txt`（候选02 全部命令/stdout/exit）；历史 `Temp/V2-skill/transcript.txt` 保留。
- diff-check：`git -c core.whitespace=cr-at-eol diff --check` exit0。
- 未覆盖：**V2 Agent 对照仍未跑**；R304/性能/Linux 未重跑；全量测试属 test-engineer/verifier。
- 下一步：若 lead 派新 Agent 做 V2 同题对照，按实记录卡点并回填 §4.7/§12；spec/候选再变则同步当前段并保留历史。
