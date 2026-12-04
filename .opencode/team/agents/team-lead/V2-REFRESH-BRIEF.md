# V2 最终证据刷新 brief（candidate-02）

> 适用于 test-engineer / docs-writer / ai-dx-engineer / app-dev / ppt-presenter。
> 目标：把**当前有效**文档/证据绑定到最终候选 02；历史报告中的 candidate-01 引用保留，不篡改历史。

## 最终候选
- 路径：`Temp/V2/candidate-02/lfz.exe`
- 字节：1,488,384
- SHA-256：`7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`
- 版本：`lfz 2.0.0`（stdout，exit 0）
- 官方计数：Rust **825/825**（串行/并行；824 + runtime 新增 fast-path 测试）、黑盒 **248/248**、旧 229 零回归（唯一 `test_dump` ERROR→PASS）。

## 通用规则
1. 只改**自己负责**的当前文档/证据；不改 `src/**`、`docs/spec/**`、需求/看板、他人文件。
2. 当前文档中的 `candidate-01`/`fa351b1d…`/`824 Rust` 更新为 candidate-02/`7088db02…`/`825`；**历史报告**（如 `V2-candidate.md`、`V2-performance.md`、`T30-*`、`tests/evidence/2026-12-04-v2/candidate-01/`）中的旧 SHA/824 保留，可加“历史”标注。
3. 在候选 02 上**实跑**自己的关键示例/校验，保存命令、stdout/exit、SHA 前后一致；不得只改数字不跑。
4. 新证据目录用 `.../candidate-02/` 或 `.../final/`，不覆盖 candidate-01 证据。
5. 不提交/不 tag/不委派；`git -c core.whitespace=cr-at-eol diff --check` 自己文件 exit 0。
6. 汇报：改了哪些文件、实跑次数/命令、剩余旧引用（应仅历史）、发现的任何不一致。

## 各角色最小清单
- test-engineer：`tests/REPORT.md`、`coverage-matrix.md`、`tests/evidence/2026-12-04-v2/README.md`、`docs/reports/V2-blackbox.md` 的当前候选段；候选02 重跑 248 两次；三 golden 字节；旧229；新证据目录。
- docs-writer：README、`docs/guide/**` 当前段、`V2-human-guide-evidence.md`；69 次示例在候选02复跑（输出应与候选01一致；记录 SHA）；life；`824→825`。
- ai-dx-engineer：`.opencode/skills/lfz-programming/**`、`docs/guide/ai/**`、`02_basics`、`07_v2_features`、`V2-skill-evidence.md`；7 示例 + 24 负例在候选02复跑；824→825。
- app-dev：`app/verify_sortviz.py` 的默认路径/FROZEN_CANDIDATE_SHA、`app/golden/v2/manifest.json` candidate_sha256、`app/README.md`、`app/DEV_RECORD.md`、`docs/reports/V2-app.md`；候选02 跑 16/16 与 150 次自检；golden 字节不变。**注意**：发布时 `dist/lfz.exe` 会从 v1.4.0 换成候选02；release-manager 会先把旧 dist 归档到 `Temp/V2/archive/lfz-v1.4.0.exe`。`--legacy-v1-exe` 的默认值/文档如仍指向 `dist/lfz.exe`，改为归档路径或明确“需显式传入 v1.4.0 二进制”，避免把 V2 当 V1 复跑。
- ppt-presenter：`docs/slides/{LFZ-defense.pptx,demo-script.md,qa-prep.md}` 的候选 SHA/版本/825；候选02 重跑演示关键命令；PPT 页数/结构检查。
