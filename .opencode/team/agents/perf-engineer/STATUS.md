# perf-engineer — 工作状态

- 当前状态（2026-12-04 21:05）：**候选 02（lfz 2.0.0）最终性能复验 + 六对 LFZ vs Python 描述性对照均已完成（作者自测，REQUIRES_INDEPENDENT_REVIEW）**。
- 候选绑定：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`。
- R304（已在前一任务完成）：主窗 A `final-r304` 16 PASS / 0 ENV / 3 FAIL；确认窗 B `final-r304b` 16 PASS / 2 ENV / 1 FAIL；**无一项两窗均 FAIL**。`struct_small 4` A/B 18.1542/17.7606 PASS → 修复；`string_map 8000` A 22.3275 PASS / B 22.7573 ENV（超线 0.2359，old 也超线）→ 不再 FAIL 但余量 0.2 ms 级；`struct_ops 8000` A/B 25.5821/22.1309 ≤ 62.62186，30% 目标 PASS。R304 OPEN。
- **六对 LFZ vs Python（本任务）**：scratch harness `benchmarks/v2_python_scratch.py`（候选02，只写 `Temp/V2/perf/v2-python/raw.json`，不碰历史 raw）；6×3=18/18 单元 stdout 逐字节一致，候选 SHA 前后不变。启动 LFZ **11.615 ms** vs Python **52.798 ms**（4.54×）；总耗时 LFZ 更快 **14/18**；net-of-startup 纯计算多数更慢：`recursion_fib 28` **9.21×**、`function_calls 1M` **2.70×**、`numeric_loop 1M` **1.56×**、`struct_ops 40k` 2.81×、`string_ops 30k` 1.83×；原生 `array_builtins` 三档总耗时均更快（0.217–0.618），1k/10k net 也更快（0.175/0.333）。
- 与历史 P6（2026-09-27，lfz 0.1.0）：`struct_ops 40k` 1753.092→54.842 ms（31.97×）、`string_ops 30k` 1684.116→52.383 ms（32.15×）、`array_builtins 100k` 82.487→50.512 ms（1.63×）；numeric 1M 189.752→194.641（0.97×）、function 1M 423.371→518.598（0.82×）、fib28 344.261→431.135（0.80×）。T29 报告 11.7/42.3 ms、1.2–3.9×（P6 口径）且 T29 后未重跑 Python；T30 只有 CSV native 融合，不可比。V2 Python 启动 52.80 ms 比 P6 42.34 ms 高 24.7%，总耗时比值对 LFZ 更有利，net 才是计算口径。
- 产出：
  - `docs/reports/V2-python-comparison.md`（14,181 B，SHA `7D7D655E…8A2B`）。
  - `docs/reports/performance.md` 顶部“2026-12-04 V2 复核”节（只追加 13 行；T29/T30 历史原样）。
  - `benchmarks/README.md` 顶部“当前性能结论（2026-12-04，V2 候选02）”节（只追加 9 行；旧段/旧 raw 未改）。
  - `Temp/V2/perf/v2-python/raw.json`（37,590 B，SHA `C206BBEE…D2D8`）、`run.log` `2EB750DF…A19D`、`tables.md` `D3FB6222…B9EB`、`quiet-r01.json` `2BE214FF…C665`。
  - 历史 `benchmarks/results/raw.json` 未改（SHA `73AE01D4…37A6`）。
- 诚实结论：LFZ 启动快；短负载总耗时领先；纯计算/递归/高频调用仍慢；array_builtins 最好。不宣称全面领先或全面落后；描述性对照不改变 R304 OPEN。
- 阻塞：无；R304 独立验收未做。
- 下一步：verifier 复算 R304 A/B 与六对 raw；更安静机器复跑边缘 R304 项；不改阈值；不改 `src/tests/spec/需求/看板/app/docs guide/skill/PPT`；不提交/委派。
