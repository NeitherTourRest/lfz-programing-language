# perf-engineer — 工作状态

- 当前状态（2026-12-03 23:04）：**T30 候选 02 原 R304 复验窗口 `R304-20261203` 完成**。原 19 项绝对门槛 **19 PASS / 0 FAIL / 0 ENVIRONMENT_INDETERMINATE**；`struct_ops 8000` 17.9315 ms vs 原 before 89.4598 ms，降 **79.9558%**，原 30% 目标 PASS。532 正式 + 152 预热样本全部 exit 0、stdout 符合 oracle、stderr 0 B；源码/候选前后不变。作者自测，**R304 assessment 仍为 `REQUIRES_INDEPENDENT_REVIEW`，不宣称独立验收通过或 R304 关闭**。
- 窗口绑定：
  - 候选 `Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，SHA `E7C2CD40…CEA8194`。
  - protocol `benchmarks/t13/protocol.json` SHA `74934A4EBC1F2ECA5A6EA00E8D6E1C39ED5A4DE5315A6CB8524D076D84C9F1BB`；原协议 2 预热 + 7 正式、5s settle、15s timeout、19 项、old/t12/new 旋转。
  - 基线 old `Temp/t12-perf/lfz-before.exe` SHA `149B184E…D5AB`；t12 `Temp/t13-perf/lfz-t12.exe` SHA `47ED2BFE…261F`。
  - 当前 worktree 的 `benchmarks/t12/process_measure.py`/`before*.json` 与协议冻结 SHA 不一致；未改历史文件，改从父项目只读复制原字节到 `Temp/T30-r304/frozen/`，并由 `benchmarks/t30/r304_run_frozen.py`（原 run.py 逐字副本，仅改三处路径，SHA `fceef2ba…ef64`）运行。
  - 原始证据 `benchmarks/t30/results/R304-20261203/window.json`，401,437 B，SHA `9d9318943e221a0e83baacc657b6f3bbf7c63d940fb70fdcbe9e00a7d247131a`；assessment `assessment.json` SHA `97ffb42ed9dcb63b51175b83ffb24f68339c655f3ee4fc61ee5c4845ac571955`，状态 `RECOMPUTATION_PASS`。
  - 报告 `docs/reports/T30-R304-revalidation.md`。
- 诚实比较：19 项均在原绝对线内，但并非每项都快于 old/t12。`noop` new 10.9574 vs old 9.2892/t12 10.4964；`numeric_loop 100000` new 35.3770 vs old 28.3187/t12 25.9397（仍低于上限 38.7785）；`struct_small 4` 也慢于两者；逐项 new/old、new/t12 已列报告。显著改善：string_ops 三档、struct_ops 4k/8k、array_builtins 50k 等。
- 未覆盖/边界：仅 Windows 同宿主；默认 affinity 未绑核；整进程 wall 含启动；原协议不测 RSS；CPU user/kernel 可能量化；能力组 9 项与 dist 探针不是 19 门禁。R304 最终独立复算由 verifier 另做。
- 与 CSV 窗口关系：`T30-CSV-20261203-04` 数据未混入本 R304 窗口；两者独立。
- 阻塞：无。下一步：把 window/assessment/报告交 team-lead 与 verifier 独立复算；不再改被测文件；不跑学生/CSV 窗口；不自行宣称独立验收。
