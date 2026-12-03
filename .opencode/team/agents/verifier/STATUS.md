# verifier 工作状态
> 2026-12-03 23:34 T30 Agent 修订复核完成：D1–D7 已关闭，报告完整性 GO；评分/数据 GO；收益结论成立。

## 当前状态
- 交付：`docs/reports/T30-agent-eval-audit.md`（首次审计 + §13 修订复核）。
- 独立重跑（首次审计）：`python -B docs/validation/t30-agent-eval/verify.py --manifest Temp/T30-agent-eval/manifest.json --binary Temp/T30/functional-candidate-02/lfz.exe --work-root Temp/T30-verifier-audit/work` → **exit 0**，4/4 会话、每会话 21/21（10 CSV+11 function）、field_misuse 0、first_run 4/4、product_calls 2、debug 0。
- 首次审计日志：`Temp/T30-verifier-audit/verify-run-audit.log`（11,961 B，SHA `6c2ddef7…`）；解析后与作者 `verify-run-02.log`（23,918 B，SHA `b525d335…`）完全相同。
- 修订复核（轻量，未重跑学生/评分）：
  - results 修订版 14,378 B / `184dd603…56da`；harness 修订版 11,617 B / `4de7fafa…3b05`。
  - **D1** 并发/实际顺序（B-OLD 最先）已披露；**D2** token 39,140/36,077/38,112/39,419 >32k、合计 40,078–44,227、不称预算 PASS；**D3** transcript 非合法 JSON、仅 raw export/hash；**D4** usage 为上限、`budget_ok` 恒 true、PASS 仅功能；**D5** 实际评分 verify SHA `B6564A4C…`，冻结 `BAA924F2…`；**D6** wrapper 2/2/2/9 vs 会话 22.63/22.33/19.05/29.31 s；**D7** 42 个不同 case、四会话 84 runs。
  - 数据文件哈希与首次审计一致（manifest `1CAD78A2…`、run01 `18A90CCA…`、run02 `B525D335…`、候选 `E7C2CD40…`）；`hash_audit.py` 无 MISMATCH；run02 解析仍 4/4、21/21、误用 0、首跑 4/4。
  - 负结论未改：“新增语法，未证实 Agent 防错收益”；无新夸大。
- 评分器 bug：run01（210 B，`18A90CCA…`）exit 2 无成绩；当前 verify.py 25,649 B / `b6564a4c…` 逆向应用修复 patch 精确还原冻结 25,557 B / `BAA924F2…`，diff 仅 marker bytes + decode。
- 封存/首跑：每会话首次 accepted 产品调用 `sealed_created_now=true`，首 run 绑定 `sealed/first.lfz`，first==final；无绕过/补跑/改源码；A-NEW reject 已披露。

## 关键裁定
- **评分/数据完整性：GO**。
- **报告完整性：GO（修订后）**；首次审计 NO-GO 的 D1–D7 已在修订版结果报告/harness 准确披露，详见 audit §13。首次 NO-GO 保留为历史。
- **收益结论：成立**：“OLD/NEW 均全对 → 新增语法，未证实 Agent 防错收益”；N=4，无统计/因果/普遍提升。
- **R-417 建议措辞**：“对照已执行（4/4 会话、每会话 21/21、字段误用 0、首跑 4/4）；结论：新增语法，未证实 Agent 防错收益；N=4 个案，不作统计/因果/普遍提升；token 累计超 32k、执行顺序未受控，不记预算/顺序 PASS。”

## 进行中 / 阻塞
- 无阻塞；无产品代码/评分逻辑篡改发现。
- 残余（不阻塞）：manifest `usage_note` 仍为旧措辞；未提供 normalized transcript；`verify.py` 仍输出 `budget_ok=True`（已限定含义）；harness 头部历史状态行；`variant null` vs `default` 措辞；results §5 的 output/reasoning 范围标签串位（表格正确，建议更正）。详见 audit §13.4。

## 下一步
- team-lead 可按修订版记录 R-417；建议采用上面措辞，不记预算/顺序 PASS。
- 若后续修改 manifest/transcript/verify，需重新核对 §13.4 残余并复验相应项。

## 关键经验
- 先复跑再信任何 PASS；首次新日志与作者 run02 canonical JSON 完全相同，说明评分可复现。
- 逆向 patch 还原冻结 SHA 是证明“评分器 diff 仅修复点”的强手段（25,557 B / `BAA924F2…` 精确命中）。
- 会话导出 SHA 一致 ≠ 合法 JSON；必须实际 `json.loads` 抽查。
- manifest usage 若是 caps 拷贝，`budget_ok` 无意义；token 要查 transcript `info.tokens`/DB `tokens_input`。
- 抽签真实不代表执行顺序受控；并发 subagent 会打乱实际产品调用顺序。
- 修订复核要逐项对回原缺陷单，并同时核关键数字/负结论是否被改；只看“已修订”声明不够。
