# verifier 工作状态
> 2026-12-04 20:52 V2 最终候选02 独立验收完成：**功能/黑盒/应用/文档/数据 = GO（可交付）；性能 R304 = OPEN（未闭合）**。825/825、248/248、旧229零回归、T30 CSV 56/56、应用16/16+15/15、性能 raw 一致，均独立复现；不替 perf 宣称 R304 通过。

## 当前状态
- 交付：`docs/reports/V2-final-verification.md`（GO/NO-GO 分层 + 逐项证据 + 残余）。
- 被测：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA `7088db02…bd39`，`--version=lfz 2.0.0`；candidate-01 `fa351b…1552` 未变；dist 仍 T30 `E7C2CD40`。
- 独立复跑（Windows，cwd=仓库根）：
  - `test --json` ×2：`248/248 failed=0 errored=0 exit=0`，JSON 逐字节同(`0B3F1348…`)；构成 47(lfz)+29(csv)+172=248，175=172+3 attach；golden 581/35/24 字节一致；旧229 missing0、仅 test_dump ERROR→PASS、19新全PASS；test_enum attempt 三断言 PASS。
  - Rust：4 日志 825/0 filtered；**独立重跑** `cargo test --offline --release -- --test-threads=1` → exit0，**825 passed / 0 failed / 0 ignored / 0 filtered**（日志 SHA `02140F4B…FF02`）。
  - T30 CSV 在候选02 重跑：**56/56 FAIL0 SHA_UNCHANGED true exit0**（闭合刷新波缺口）。
  - 应用：verify_sortviz **16/16**、150次0失败、golden 4152/1654 不变、SHA 不变；t30_orders **15/15**；manifest candidate_sha256=02；V1 守卫拒绝候选02(exit2)。
  - 文档/Skill：当前段 02/825/2.0.0；可执行 `.lfz` 无 `;;`；15 示例+life 在 02 正确（06 需 --max-steps→ExecutionLimitError exit2）。
  - PPT：30 页，含 02 SHA/825/248/R304 16/19 OPEN/T30 历史。
  - 性能 raw：R304 A(16/0/3)/B(16/2/1) 逐格一致、assessment R304=OPEN；T25 16 对 ratio+胜负一致；Python 18/18 out_equal、中位一致、14/18 更快；raw SHA 全对；无虚假 19/19/全面提速。

## 关键裁定（分层！）
- **功能侧 GO（可交付）**：9 项必核通过，作者声明与实测一致（仅文字差异：V2-blackbox §9 陈旧“822”应 825；records-csv.md 主示例仍绑 T30 已披露）。
- **性能侧 R304 OPEN（未闭合）**：两窗 16/19，绝对门槛未达；无一项两窗均 FAIL，重点回归 struct_small4/string_map8000 不再 FAIL（string_map 仅一窗 PASS 余量0.2ms）。**不得宣传 19/19 或 V2 全面提速**；不替 perf 宣称通过。
- **交付前必须**：V2 实现未提交（79 M + 45 ??，HEAD `75faa0d`），无 v2.0.0 tag；须 release-manager 提交+标签，或显式标注未入库。
- 未完成项：V2 Agent 对照未跑；Linux 未跑；PPT 未目检/PDF；R304 OPEN；性能仅 Windows/同宿主/无 RSS。

## 进行中 / 阻塞
- 无阻塞。

## 下一步
- team-lead 按本报告记“功能侧 GO、性能 R304 仍 OPEN”；转 release-manager 提交 V2+打标签；如需 R304 闭合由 perf 在更安静环境独立复跑。
- 若候选03/测试/性能再改，重核 248 构成/golden/旧229/CSV56/825/应用/raw。

## 关键经验
- “GO”必须分层：功能可交付 ≠ 性能门槛通过；报告明确“不替 perf 宣称 R304 PASS”。
- 性能一致性最硬的核法：直接从 window.json/raw.json 重算中位/比值/胜负/计数并与报告逐格比对（本轮 R304 A/B、T25 16 对、Python 18 单元全部逐格一致）。
- `while true` 预算负例 06 必须加 `--max-steps` 才快速 exit2；否则长跑（本轮一度后台运行，需 taskkill 解围）。
- 交付物“存在”≠“已提交”：git 工作树有文件但 HEAD 未含 V2，属交付状态风险，要在报告中单列。
