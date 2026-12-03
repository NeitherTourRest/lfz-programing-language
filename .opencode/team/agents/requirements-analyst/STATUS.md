# requirements-analyst — 工作状态
> 2026-12-04 R-417 按独立审计记录为“对照已执行（未证实收益）”；其余条目不动

## 当前状态
- **R-417 = 对照已执行（未证实收益）**：依据 `docs/reports/T30-agent-eval-results.md`（14,378 B，SHA-256 `184DD6035CF69B737DEB9C17644DBA948A3D37A3502F1953D014A42D837956DA`）与独立审计 `docs/reports/T30-agent-eval-audit.md`（SHA-256 `3AAAFA934A45960896D9897884A053CC6BCFD3F0548575C321492D31FEC2E177`）§13 报告完整性 GO。实测 4/4 会话、每会话 21/21（10 CSV + 11 function）、字段误用 0、首跑 4/4；OLD 2/2 与 NEW 2/2 均全对。结论“新增语法，未证实 Agent 防错收益”；N=4 个案，不作统计/因果/普遍提升。限制：input tokens 39,140/36,077/38,112/39,419 均超 32k，累计 40,078–44,227；实际并发、产品调用顺序未受控；transcript 为 raw export 非法 JSON；manifest usage 为配置上限且 `budget_ok` 恒 true；实际评分 verify SHA `B6564A4C…`。**不记预算/顺序 PASS，不认证收益**。
- **R-512 = 通过（限候选02）**：候选02 独立复跑 15/15、exit 0、SHA 前后一致；仅 docstring/默认目录/EXPECTED_SHA/注释变化。候选01 历史与 O1/O2/O3 保留。
- **R-306 = 通过（限候选02）**：窗口 `T30-CSV-20261203-04`，54/54 正式+6 预热+54 启动+30 内存；三档中位 14.6320/92.1202、57.4826/250.5119、498.9063/1844.8235 ms；独立复算 GO。
- **R-144 = 通过（限候选02）**：`verify_resources.py` exit 0（28/28 源、14/14、变异 demonstrated、负控 exit2/3）；R304 独立复算 GO（19 PASS、struct8k 17.9315 ms、降 79.9558%）。
- **R-141/142/143 = 通过（限候选02）**，未改动；历史、阈值、评分矩阵、旧失败记录保留。
- 文末已追加 2026-12-04 注记；R-306/R-144/R-512/R-141/R-142/R-143 及其余条目未动。

## 进行中
无。

## 阻塞
无。

## 下一步
- 等 team-lead 更新看板/PROJECT_STATE。
- 正式发布前仍须 tooling 重建候选并复验；R-304 门槛不变。

## 关键经验
- 采纳独立审计建议措辞时必须原样保留限制条件，避免把“对照已执行”写成“收益/预算/顺序 PASS”。
- 证据写“报告/审计路径 + SHA + 数字 + 限制 + 未覆盖范围”，并区分实测与配置上限。
- 小修也保留历史：旧状态与旧结论原文不动，只追加新注记。
- `git diff --check -- REQUIREMENTS.md` exit 0；全仓默认仍可能因历史 `-text` CRLF 报 exit 2，`git -c core.whitespace=cr-at-eol diff --check` 用于全仓核对。
