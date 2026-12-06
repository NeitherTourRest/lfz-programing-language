# verifier 工作状态

> 2026-12-06 完整任务（最新）：独立复核 **R304 重建基线窗（2026-12-06）**（只验证不修复）。结论：**独立复算一致（CONSISTENT）**，**0 缺陷**，5 项非阻塞观察；**R304 仍 OPEN（18/19）**。产出 `docs/reports/R304-window-20261206-independent-review.md`。
>
> 关键数字（独立从 `window.json` 原始样本重算，未复制作者 summary）：19 项每组 7 formal+2 warmup；**18 PASS / 0 ENV / 1 FAIL**；FAIL = `numeric_loop 10000` new **18.6215** vs 线 **17.9676**，contemporaneous old **17.4404** ≤ 线 → 按原规则 **FAIL 非 ENV**（规则应用正确）；**532 正式 + 152 预热 = 684**，exit≠0=0、stdout≠oracle=0；`struct_ops 8000` new 22.5382 ≤ 62.62186 → 目标 PASS 降 74.8063%；能力组 126+36、dist 探针 7+2 median 105.8144。
>
> 协议不变性：运行副本 vs 冻结运行器**仅 2 处 diff**（baseline 覆盖 + preflight addendum 记录；9 insertions/1 deletion）；`window.json.protocol` vs `protocol.json` 递归 diff **仅 baselines 4 字段**（19 项阈值/2+7/5s/15s/组序/判定/冻结输入全同）。addendum 的 thresholds/decision 为文字改写（无功能影响，观察 O-2）。
>
> 基线重建：old=`lfz 1.0.1`/732,672/`8606FBF0…35BC`，源码 `53e6d88`（v1.3.0，tag 注解自证原 SHA `149B184E…D5AB`）；t12=`lfz 1.4.0`/739,840/`547A94BD…A73A`，源码 `9fe5e40`；rustc/cargo 1.98.1；worktree detached+clean；smoke 57/57 all_ok；独立实跑 `numeric_loop 10000` 三枚均正确。原 SHA 不可恢复：协议路径不存在、项目与 `D:\XUE` 精确大小 0 命中、21 ref 可达对象 `.exe`=0、archive 仅 T29/v1.4.0。
>
> quiet：CPU 20.5163%<30%、重建 old noop median 15.1801≤16.3071（口径为重建 old，已披露）。
>
> 口径合规：报告明确「重建基线窗、不与历史 A/B 混算、R304 OPEN、不写本窗 PASS」；单窗 `window.json`、`out.exists()` 拒覆盖、BLOCKED preflight 为计时前（timing_samples=0），无重跑/挑样本迹象。`git -c core.whitespace=cr-at-eol diff --check` exit 0。
>
> **O-1（需 team-lead 处理）**：任务书给的作者报告 SHA `8BADE1A1…24AF` ≠ 当前文件实算 `B8E69F15…8F369`；perf JOURNAL 显示该文件曾为「19/19 NOT_RUN」中间版，23:48 更新为 18/19 完成版。建议以 `B8E69F15…8F369` 重钉。其余 O-2…O-5 为文字精度/历史完整性/路径差异，非缺陷。
>
> 2026-12-06 前序：V2 Agent 对照评分独立复核 PASS（`V2-agent-eval-independent-review.md`）；Windows 825 / Linux 789 证据审计 PASS（`V2-rebuild-independent-review.md`）。
>
> 2026-12-04：V2 最终候选02 独立验收——功能/黑盒/应用/文档/数据 GO（可交付）；性能 R304 OPEN。

## 当前状态
- 交付（本任务）：`docs/reports/R304-window-20261206-independent-review.md`（§0 摘要、§1 方法、§2 协议不变性、§3 基线重建、§4 独立复算表、§5 quiet、§6 口径合规、§7 观察 O-1…O-5、§8 缺陷单=0、§9 回归、§10 结论、§11 证据、§12 未改声明）。
- 一次性复核物（Temp，不入交付物）：`Temp/verifier-r304-20261206/recompute.py`。
- 未改任何输入：protocol/addendum/运行副本/window.json/作者报告复核前后 SHA 不变；未重跑窗口；未提交/委派。

## 关键裁定
- **独立复算一致**：19 项中位、判定、684 样本、目标、quiet 全部可独立复现。
- `numeric_loop 10000`：old 未超线 → FAIL 而非 ENV，作者规则应用正确。
- 重建基线可作为**本窗内部对照**；原字节不可得，绝对值不得冒充 2026-10 原基线；历史 A/B 不混算。
- **R304 仍 OPEN（18/19）**，不得据此关闭。

## 进行中 / 阻塞
- 无阻塞。
- 待 team-lead 决策：O-1 报告 SHA 重钉；是否接受「重建基线 + 18/19」的解释、是否再开新窗。

## 下一步
- team-lead 收「R304 重建基线窗独立复算一致，18/19，R304 OPEN；报告 SHA 实际 `B8E69F15…8F369`，请据此重钉」。
- 若 addendum/运行副本/窗口数据/重建基线字节再变，需重新复核。

## 关键经验
- 独立复算必须从 `window.json` 的 `runs[].elapsed_ms` 重算，不要复制 `summary.json`（其键为 `median` 而非 `median_ms`）。
- 协议不变性最稳的验证：递归 diff `window.json.protocol` vs `protocol.json`，确认只有 baseline 绑定字段变化。
- 判断 FAIL/ENV 必须看 contemporaneous old 的分组**中位**是否超线，不看单样本。
- v1.3.0 tag 注解自带原 old SHA `149B184E…D5AB`，是重建源码对应性的强证据。
- 重建二进制未强凑字节：LF 版 old 仍 732,672/`7CF7C138…`，可作「未凑字节」的反证。
