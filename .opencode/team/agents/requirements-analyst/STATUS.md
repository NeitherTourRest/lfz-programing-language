# requirements-analyst — 工作状态
> 2026-12-06 性能收尾轮：R-304 重建基线窗 18/19 仍 OPEN（写入新节，不改历史）；R-306 补 12-06 六对 Python 对照描述性复跑；未提交/未委派

## 当前状态
- **REQUIREMENTS.md v19（2026-12-06）**：文首新增「2026-12-06 性能收尾轮增量」节（8–41 行）。
  - **R-304 = 进行中（重建基线窗 18/19，仍 OPEN；未通过）**：用户授权重建原不可恢复基线（old `53e6d88a` / t12 `9fe5e401`，rustc/cargo 1.98.1），增补 `benchmarks/t13/protocol-addendum-20261206.json`（4,927 B / `9C7AAC30…83F4`）；窗口 **18 PASS / 0 ENV / 1 FAIL**，684 样本（532 正式 + 152 预热）全部 exit0/oracle；唯一 FAIL `numeric_loop 10000` 18.6215 ms > 17.9676 ms（7 个正式样本全超线、contemporaneous old 17.4404 未超线 → 按规则 FAIL 非 ENV）；`struct_ops 8000` 22.5382 ms ≤ 62.62186、降 74.8063%；与历史 A(16/0/3)/B(16/2/1) 不混算；verifier 独立复算一致（`R304-window-20261206-independent-review.md`）。
  - **R-306 = 通过（限候选02；补 2026-12-06 描述性复跑）**：原 T30 CSV→JSON 窗口 `T30-CSV-20261203-04` 结论不变；新增六对语言基准新鲜复跑（`V2-python-comparison-fresh.md`，15,137 B / `5A609849…27EAF`）：18/18 输出逐字节一致；启动 LFZ 11.354 vs Python 50.711 ms（4.47×，历史 4.54×）；总耗时 LFZ 更快 14/18，慢的 4 项与历史同集合；纯计算 fib28 9.615×、fib24 8.303×、function 1M 2.931×、numeric 1M 1.703×；两轮候选字节相同、小规模 net 差异判会话噪声。
  - 指针：T12 行 R-304 状态改为「进行中（2026-12-06 重建基线窗 18/19，仍 OPEN；见文首…）」；T30 行 R-306 证据尾加「2026-12-06 补充」指针。历史原文、阈值、评分矩阵、旧失败记录保留。
- **未动**：R-417/R-144/R-141–R-143/R-512、V2 补录条目、全部历史条目与评分矩阵。
- 本轮**未提交、未委派、未改其他文件**；`git -c core.whitespace=cr-at-eol diff --check` → **exit 0**；REQUIREMENTS.md 608 行全 CRLF（149,258 B）。
- 证据 SHA 均用 `Get-FileHash` 实算：R304 报告 `B8E69F15…F369`；独立复核 `6DD48F5B…D8370`；协议增补 `9C7AAC30…83F4`；Python 对照 `5A609849…27EAF`。

## 进行中
无。

## 阻塞
无。

## 下一步
- 等 team-lead 更新看板/PROJECT_STATE（性能收尾轮结论）。
- R-304 最终关闭仍需新的可复现 19/19 窗口与独立复算；本条不因 18/19 提前改状态。

## 关键经验
- 重建基线（字节/SHA 不等于原基线）只能作本窗内部对照；不得把重建 old/t12 数值冒充原基线，也不得与历史 A/B 混算。
- 判定 ENV 必须看 contemporaneous old 是否超线；old 未超线时即使“像噪声”也按规则记 FAIL。
- 描述性复跑（六对语言基准）与原正式门禁（T30 CSV 窗口 / R304 绝对线）必须分开写，避免把描述性数据升级为通过依据。
- 权限边界：作为 subagent 只改 REQUIREMENTS.md 与自己 STATUS/JOURNAL；未提交、未委派。
