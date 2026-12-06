# perf-engineer — 工作状态

- 当前状态（2026-12-06 23:48）：**R304 重建基线窗口已跑完：18 PASS / 0 ENV / 1 FAIL，R304 仍 OPEN**；同日 Python 六对复跑已完成（18/18）。候选全程 `dist/lfz.exe`（1,488,384 B，`7088DB02…BD39`，`lfz 2.0.0`）；未改阈值/组序/冻结输入/协议其它字段，未改 `src/tests/spec`，未动 `dist`，未提交。

## R304 2026-12-06 窗（重建基线，完成）

- 授权：用户 2026-12-06 批准重建基线；ADR `[2026-12-06 23:55] [perf-engineer] R304 基线重建授权（用户批准）`。
- 工具链：便携 rustup `1.98.1-x86_64-pc-windows-msvc`（rustc 1.98.1 / cargo 1.98.1），RUSTUP_HOME/CARGO_HOME 在 `Temp/rust-toolchain/`；worktree 只读 checkout，`cargo build --release --locked --offline`。
- 重建基线（原 SHA 不可恢复，字节不符已记录、未凑字节）：
  - old 源码 `53e6d88`（v1.3.0）：**732,672 B / `8606FBF0…35BC`**（原 766,464/`149B184E…`，−33,792）；`lfz 1.0.1`。
  - t12 源码 `9fe5e40`：**739,840 B / `547A94BD…A73A`**（原 759,808/`47ED2BFE…`，−19,968）；`lfz 1.4.0`。
  - 19 案例 × 3 标签 smoke **57/57** 输出正确。
- 协议增补 `benchmarks/t13/protocol-addendum-20261206.json`（`9C7AAC30…83F4`）：只绑定基线新路径/SHA；19 阈值/组序/输入/2+7/5 s/15 s/判定零改动。运行副本 `benchmarks/t30/r304_run_rebuilt.py`（`F751740D…6262`）仅 2 处 diff（增补覆盖 baselines、preflight 记录 addendum SHA）。
- quiet 门禁：CPU **20.5163%**、重建 old noop **15.1801 ms**（≤16.3071）→ ready。
- 窗口：单窗、无重跑；**532 正式 + 152 预热 = 684**，全部 exit 0、输出符合 oracle、源码/候选前后不变。
- 结果：**18 PASS / 0 ENV / 1 FAIL**；FAIL = `numeric_loop 10000` new **18.6215** vs 线 **17.9676**（−0.6539），old 17.4404 未超线故非 ENV；`struct_ops 8000` 22.5382 ≤ 62.62186（降 74.8063%）目标 PASS；能力组 9 项正确，dist 探针 105.814 ms。
- 与历史 A(16/0/3)/B(16/2/1) 不混算（基线不同）；历史 2026-12-03 19/19 原样保留。
- **R304 状态：OPEN**（19/19 未达成）；是否接受重建基线解释、是否再由 verifier 复算/再开窗由 team-lead/verifier 决定，我不自行重试。
- 证据：`Temp/perf-20261206/r304/{window.json 3379B44B…FA6A, summary.json, window-run.log, smoke.json, quiet/quiet-r01.json}`；重建 `Temp/r304-baselines-rebuild/`。

## 同日 Python 六对复跑（完成，摘要）

- 18/18 一致；启动 11.354/50.711 ms（4.47×）；总耗时 14/18；net fib28 9.615×、function1M 2.931×、numeric1M 1.703×；与 12-04 失败集合相同，比值中位差 +0.028，按会话噪声披露不改写历史。
- 报告 `docs/reports/V2-python-comparison-fresh.md`。

## 下一步

- 若 team-lead 要求关闭 R304：需在更安静窗口重跑（当前授权限本窗，不自行重试）或由 verifier 独立复算本窗；重建基线的接受范围需书面结论。
- 未改其它角色文件；本次新增 3 个协议/运行器文件（addendum、run_rebuilt、报告）、Temp 证据与重建目录，并更新本 STATUS/JOURNAL + ADR。

## 阻塞

- 无（窗口完成）；R304 因 1 项超线保持 OPEN。
