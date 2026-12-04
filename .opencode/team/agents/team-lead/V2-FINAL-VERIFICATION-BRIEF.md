# V2 最终独立验收 brief（candidate-02）

> 派发对象：verifier。**只验证、不修复**。启动档位：完整启动（读 PROJECT_STATE/TEAM_BOARD/自己 STATUS）。
> 最终候选：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`，`--version=lfz 2.0.0`；candidate-01 未覆盖（`fa351b1d…a1552`）。
> 已声明：Rust **825/825**、黑盒 **248/248**、旧229零回归；R304 **OPEN**（两窗16/19、无一项两窗均FAIL）；V2 Agent对照未跑；Linux未跑；PPT未目检/PDF。

## 必核项（逐项给证据）
1. **候选身份**：SHA/字节/版本；跑前跑后 SHA 一致；candidate-01 未变。`--version` stdout/exit。
2. **黑盒**：候选02 `lfz test --json` 两次 → 248/248、failed/errored=0、exit0、逐例 path/verdict 稳定；构成 47+29+172、3 attach 不计数。三个 `expect.stdout` golden 字节 **581/35/24**；故意错 golden 的失败路径/offset 可复现（可选）。旧229 path 全在、唯一 `test_dump` ERROR→PASS、其余228不变、19新增全PASS。`test_enum` 的 `attempt(Status["Missing"])` 三断言仍在。
3. **Rust**：读 `docs/reports/V2-candidate-02.md`、`V2-performance-fix.md`、`V2-runtime-implementation.md` 的 825 日志；如可行，独立重跑 `cargo test --offline --release -- --test-threads=1`（825/825）并核对无 filtered/ignored 异常；至少核日志未被过滤、目标/计数一致。
4. **T30 CSV 回归**：候选02 跑 `python -B tests/t30_csv_cli.py --binary Temp/V2/candidate-02/lfz.exe` → 56/56、FAIL 0、SHA_UNCHANGED true、exit0（这是刷新波未在候选02重跑的唯一关键项）。
5. **应用**：候选02 跑 `python -B app/verify_sortviz.py --output <新路径>` → 16/16、150次0失败、golden 4152/1654 SHA 不变；`app/t30_orders` 15/15；`app/golden/v2/manifest.json` candidate_sha256=02；legacy V1 守卫拒绝候选02。
6. **文档/Skill**：`README.md`、`docs/guide/**`、`.opencode/skills/lfz-programming/**`、`docs/guide/ai/**` 当前段均为候选02/825/2.0.0；历史 candidate-01 仅历史段；可执行示例无旧 `;;`（只迁移说明/负例/历史）；抽查 5–10 个示例与 `life.lfz` 在候选02实跑。
7. **PPT**：30 页、候选02 SHA、825/248、R304 两窗16/19/OPEN、T30 性能/Agent 标历史；python-pptx 结构/文本断言；不要求视觉/PDF。
8. **性能报告一致性**：`V2-performance-final.md` 的 R304 A/B 与 `Temp/V2/perf/final-r304*` raw/assessment 一致；T25 final ratio 与 raw 一致；不得出现“19/19 PASS”或“V2 全面提速”的虚假表述；`V2-python-comparison.md`（如已生成）与 raw 一致。
9. **交付完整性**：8 项提交物在当前分支均存在（语法文档/解释器源码/黑盒/性能报告/开发指南/应用+记录/git历史/PPT）；不要求本次 release tag 已建；记录尚未完成项（Agent对照/Linux/PPT目检/PDF/R304 OPEN）。

## 产出
- `docs/reports/V2-final-verification.md`：GO/NO-GO、逐项证据（命令/数字）、残余/风险、与作者声明的差异；如发现缺陷，给最小复现/owner/通过条件，不修复。
- 自己 STATUS/JOURNAL；只读+项目内新 Temp 工件；不改 src/tests/spec/需求/看板/app/docs/slides；不提交/委派。
- 结论必须区分“**可交付**”与“**性能/R304 未闭合**”；不得替 perf 宣称 R304 通过。
