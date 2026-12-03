# ai-dx-engineer — 当前状态（2026-12-03 23:32）

- 当前状态：按独立审计 `docs/reports/T30-agent-eval-audit.md` 修订结果报告，披露 D1–D7；未重跑学生、未改学生提交/manifest/verify/hidden/需求/看板。
- 结果口径不变：四会话 **4/4 PASS**、每会话 **21/21**、动态字段误用 **0**、首跑 **4/4**；OLD 2/2、NEW 2/2 均全对；**新增语法，未证实 Agent 防错收益**；N=4，无统计显著/因果/普遍提升。
- 已修订：`docs/reports/T30-agent-eval-results.md`（14,378 B，SHA `184DD6035CF69B737DEB9C17644DBA948A3D37A3502F1953D014A42D837956DA`）；`docs/reports/T30-agent-eval-harness.md`（11,617 B，SHA `4DE7FAFA91E8CCB53349BF27DEBCC4221307455809743D56620F339B04F83B05`）。
- D1：抽签 bit=0 列表真实，但四会话并发；实际产品调用 B-OLD 15:19:37/39 → A-OLD、B-NEW 15:19:41/43 → A-NEW 15:19:45(reject)/49/50；不宣称顺序效应受控。
- D2：转录 info.tokens input 39,140/36,077/38,112/39,419，均超 32k；input+output+reasoning 40,078–44,227；wrapper 未强制 token，预算合规不写成 PASS。
- D3：4/4 transcript 非合法 JSON（json.loads `Expecting ',' delimiter`，2543/2558/2578/2587）；只作 raw export，hash 绑定损坏字节。
- D4：manifest usage 中 token/tool/agent_steps 是 cap；verify.py `budget_ok` 恒 true，PASS 仅功能/隐藏评分。
- D5：实际评分 verify.py 25,649 B `B6564A4C…B085F4`；冻结回执 25,557 B `BAA924F2…A9ED`；差异仅 marker bytes 修复。
- D6：2/2/2/9 是 wrapper 调用耗时和；实际会话跨度 22.63/22.33/19.05/29.31 s。
- D7：42 个不同 hidden case；四会话合计 84 次 case 运行（非 42×4=168）。
- 进行中：无。
- 阻塞：无。
- 下一步：交 lead/verifier 复核修订报告；R-417 按“对照已执行；新增语法，未证实防错收益”记录，不记预算/顺序全 PASS。
- 关键经验：负结论成立与协议/报告完整性是两件事；并发、token 超限、转录损坏、budget_ok 空校验必须披露。
