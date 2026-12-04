# V2 候选 01 — R304 全窗复验与 T25 微基准报告

> 执行者：perf-engineer ｜ 日期：2026-12-04 ｜ 状态：**R304 OPEN；主窗口 17 PASS / 0 ENV / 2 FAIL；两项失败可复现。**
> 这是作者自测，**不是独立验收**。所有 assessment 仍标记 `REQUIRES_INDEPENDENT_REVIEW`；R304 的关闭/验收由 verifier 独立复算决定。
> 范围：仅原 R304 协议 + T25 微基准；未使用 T30 CSV 窗口任何样本；未改 `src/tests/spec/需求/看板/app`；未提交、未委派。

## 1. 结论摘要

| 项 | 结果 |
|---|---|
| 候选 | `Temp/V2/candidate-01/lfz.exe`，1,484,288 B，SHA-256 `FA351B1D3F0543D5CF478E2AAD087B4070722AC9403A2E2106D55AA1619A1552` |
| 协议 | `benchmarks/t13/protocol.json`，SHA-256 `74934A4EBC1F2ECA5A6EA00E8D6E1C39ED5A4DE5315A6CB8524D076D84C9F1BB`；19 项、2 预热 + 7 正式、5 s settle、15 s timeout、old/t12/new 旋转，**阈值未改** |
| R304 主窗口 d | **17 PASS / 0 ENVIRONMENT_INDETERMINATE / 2 FAIL**；`struct_ops 8000` 目标 PASS |
| 可复现失败 | `struct_small 4`：b/c/d 三窗全超线，new 19.403 / 20.253 / 19.549 ms，线 18.7462 ms，余量 **−0.657 / −1.507 / −0.803 ms**；`string_map 8000`：c/d 两窗超线，new 24.011 / 23.314 ms，线 22.5214 ms，余量 **−1.490 / −0.792 ms**（b 窗 18.498 ms PASS） |
| 仅 b 窗失败项 | `array_builtins 10000`（24.879 vs 22.772）、`string_map 2000`（18.348 vs 17.522）、`struct_small 64`（81.909 vs 78.311）；c/d 两窗均 PASS，判为窗口波动，不判为稳定回归 |
| 最差 PASS 余量（d 窗） | `array_builtins 1000`：new 17.1125 ms，线 17.2102 ms，余量 **+0.0977 ms**（0.57%） |
| struct_ops 8000 目标 | d 窗 new **19.9600 ms**，原 before 89.4598 ms，降 **77.69%**，原 30% 目标上限 62.62186 ms → **PASS** |
| T25 无范围（V2 vs v1.4.0，逐样本交替） | `numeric_while` **+11.3%（7/7 配对变慢）**；`map_callback` **+16.3%（7/7）**；`recursion` +4.8%（6/7）；`for_loop` +4.5%（4/7）；`empty_while` −4.2%（3/7）；`noop` +15.8%（3/7，单对离群，不采信） |
| T25 有范围（同一 binary，plain vs ranged） | `numeric_while` **+41.3%（+31.195 ms，7/7）**；`for_loop` **+22.7%（+18.520 ms，7/7）**；`empty_while` **+17.6%（+9.859 ms，7/7）**；`recursion` +9.4%（5/7，写入仅 80 次，噪声内）；`map_callback` −13.5%（2/7，噪声内） |
| T25 O(k)（不同 distinct 写入数） | k=1000 **+7.112 ms（6/7）**、k=4000 **+13.963 ms（7/7）**、k=8000 **+85.615 ms（7/7）**；k=10/100 在噪声内。成本随 k 单调上升，但 **k=8000 超线性**，不能宣称严格线性 O(k) |
| 无范围零分配 | **静态源码审查 + 时间证据，不是 allocator 计数**：无活动范围时写入路径只做一次 `debug_is_active` 判定，热路径无 `format!`，标签只 `Arc::clone`；但“零分配”不等于零成本，T25 显示 numeric/map 有可测变慢（见 §8） |
| R304 状态 | **OPEN**；作者不宣称独立验收通过或 V2 性能合同达成 |

## 2. 冻结输入、环境与窗口

### 2.1 冻结输入

| 项 | 值 |
|---|---|
| 新候选 | `Temp/V2/candidate-01/lfz.exe`，1,484,288 B，`FA351B1D…A1552` |
| 基线 old（v1.4.0 候选 02） | `Temp/t12-perf/lfz-before.exe`，766,464 B，`149B184E…D5AB` |
| 基线 t12 | `Temp/t13-perf/lfz-t12.exe`，759,808 B，`47ED2BFE…261F` |
| protocol | `benchmarks/t13/protocol.json`，15,857 B，`74934A4E…F1BB` |
| 冻结 t12 输入 | `Temp/T30-r304/frozen/benchmarks/t12/{process_measure.py,results/before.json,results/before-small.json}`，SHA 与协议 `original_baseline_files` / `supporting_scripts` 一致（`ce7eacd7…`/`ee650be0…`/`b85707fe…`） |
| 运行器副本 | `benchmarks/t30/r304_run_v2b.py` SHA `44DF7A39…5A85`；`r304_run_v2c.py` SHA `B26DA268…D615`；`r304_run_v2d.py` SHA `24C0DC2E…537F`。三者均为冻结 `r304_run_frozen.py` 的逐字副本，**仅改 scratch 临时目录一行**（`git diff --no-index` 已核） |
| 窗口 | b = `Temp/V2/perf/R304-20261204b/`；c = `…-20261204c/`；d = `…-20261204d/`（主窗口） |
| 作废窗口 | `Temp/V2/perf/R304-20261204/`：attempt-01/02 在并发全盘扫描期间启动，已中止并**原样保留**，不参与判定 |

当前 worktree 的 `benchmarks/t12/process_measure.py` 等字节与协议冻结 SHA 不一致；本轮**没有修改历史文件**，而是沿用 T30 的 `Temp/T30-r304/frozen/` 原字节，并由路径改写副本运行。

### 2.2 环境

- OS：Windows 11 `10.0.26200`；CPU：`Intel64 Family 6 Model 183 Stepping 1, GenuineIntel`；24 逻辑 CPU。
- Python：3.13.9（Anaconda，`D:\app\ANACONDA\python.exe`）；时钟 `perf_counter_ns`，整进程 wall。
- affinity：默认继承 mask `16777215`（0xFFFFFF），**未绑核/未改系统设置**；每窗口 preflight 记录。
- 源码完整性：每个窗口前后 `src/*.rs`（24 个）+ `Cargo.toml` + `Cargo.lock` = 26 项哈希一致；候选 SHA 前后一致；`window.json` 内 `start_source_hashes == end_source_hashes`。
- 环境基线：T30 R304 窗口 old noop 中位 9.2892 ms；本轮干净安静探针 11.80–12.41 ms，窗口 d old noop 11.1822 ms。**本机启动开销比 T30 高约 20–35%**，这是绝对线余量偏小的背景因素，已在 §7 如实披露。

### 2.3 quiet-window 记录（全部留存）

| 窗口 | quiet 探针 | CPU% | old noop 中位 | ready | 处理 |
|---|---|---:|---:|---|---|
| R304-20261204 r01–r06 | 6 次 | 13–27% | 17.62–22.75 ms | 失败 | 归因于其它 agent 的 `cmd /c dir D:\cargo.exe /s /b` 全盘扫描（PID 35016/40352 等）；用户随后清除；attempt-01/02 中止保留 |
| b r01 | 2026-12-04 11:20 | 16.3% | 16.5411 ms | 失败 | 重试 |
| b r02 | 2026-12-04 11:21 | 6.6% | 11.7977 ms | **通过** | 运行窗口 b |
| c r01 | 2026-12-04 11:29 | 6.4% | 12.4050 ms | **通过** | 运行窗口 c |
| d r01 | 2026-12-04 11:36 | 12.7% | 11.4686 ms | **通过** | 运行窗口 d（主窗口） |
| T25 block r01/r02/r03 | 11:43–11:44 | 10.4/10.3/8.1% | 16.83/17.14/11.89 ms | 前两次失败、第三次通过 | 运行 T25 block |
| T25b block r01 | 11:46 | 10.1% | 15.3836 ms | **通过** | 运行 T25 block 2 |
| T25 interleaved r01/r02 | 11:48 | 6.9/8.8% | 16.76/12.20 ms | 第一次失败、第二次通过 | 运行交替窗 |

## 3. 方法与口径

- R304 原协议**未改**：19 项原顺序；每项每 label 2 预热 + 7 正式；每次复制 subject 后 5 s；15 s timeout；label 块按 case index mod 3 旋转；判定 `new <= original_fixed_limit_ms` → PASS，否则 contemporaneous `old` 也超线 → ENVIRONMENT_INDETERMINATE，否则 FAIL；`struct_ops 8000` 仍要求 `new <= before × 0.7`。
- 运行器只改 scratch 路径一行；19 项、阈值、轮次、settle、timeout、旋转、能力组、dist 探针均未改。
- **多窗口处理（必须披露）**：b/c/d 三个窗口都通过运行前 quiet 门槛，全部保留；d 被定为主窗口，依据是**运行前** old noop 最低（11.4686 ms，最接近 T30）且窗口内 old 基线膨胀最小（old noop 11.1822 ms），不是依据结果择优。b/c 作为复现性检查。没有删除、替换或重试任何单个样本；没有“取最快一轮”作结论。该多窗口做法是对原“一候选一窗口”协议的偏离，按用户“宁可重跑、要一份干净窗口”的指示执行，需独立复核。
- T25：先跑两个“标签块”窗口（`v2_bench.py`），发现组间漂移会使 ranged 反而快于 plain（低写入场景），故新增**逐样本交替** `v2_interleaved.py`：每个 pair 内 A/B 交替、每对顺序再按奇偶翻转，2 预热对 + 7 正式对；报告以交替窗为主，块窗口仅作留存对照。
- 所有输出逐字节校验；任何 exit≠0、stdout 不符 oracle 或 stderr 非空都会中止并保留部分证据。

## 4. R304 主窗口 d — 19 项数据

wall 中位 ms；`margin = limit − new`；new min–max 为 7 个正式样本。

| # | item | n | old | t12 | new | new min-max | limit | margin | new/old | new/t12 | status |
|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---|
| 1 | noop | 0 | 11.1822 | 16.2223 | **12.7781** | 10.5550-18.8786 | 16.3070 | +3.5289 | 1.1427 | 0.7877 | PASS |
| 2 | numeric_loop | 10000 | 17.2778 | 13.2677 | **13.8582** | 13.3071-18.7541 | 17.9676 | +4.1094 | 0.8021 | 1.0445 | PASS |
| 3 | numeric_loop | 100000 | 33.2506 | 28.8580 | **33.3288** | 29.1777-36.4525 | 38.7785 | +5.4497 | 1.0024 | 1.1549 | PASS |
| 4 | numeric_loop | 500000 | 107.7318 | 95.3799 | **106.3877** | 99.7198-119.3748 | 131.4968 | +25.1091 | 0.9875 | 1.1154 | PASS |
| 5 | array_builtins | 1000 | 12.1620 | 19.1015 | **17.1125** | 15.4865-17.9251 | 17.2102 | **+0.0977** | 1.4070 | 0.8959 | PASS |
| 6 | array_builtins | 10000 | 23.4340 | 19.4921 | **19.0003** | 14.7159-20.5425 | 22.7717 | +3.7714 | 0.8108 | 0.9748 | PASS |
| 7 | array_builtins | 50000 | 43.6175 | 53.4520 | **26.7882** | 26.0436-32.5455 | 52.3058 | +25.5176 | 0.6142 | 0.5012 | PASS |
| 8 | struct_ops | 2000 | 17.0274 | 13.8272 | **20.1422** | 14.1473-21.1953 | 22.4452 | +2.3030 | 1.1829 | 1.4567 | PASS |
| 9 | struct_ops | 4000 | 43.1083 | 16.2360 | **21.8289** | 15.7074-26.8090 | 37.8704 | +16.0415 | 0.5064 | 1.3445 | PASS |
| 10 | struct_ops | 8000 | 97.6669 | 32.4942 | **19.9600** | 19.3485-26.0236 | 107.3518 | +87.3918 | 0.2044 | 0.6143 | PASS |
| 11 | string_ops | 2000 | 32.0642 | 30.0977 | **17.6828** | 13.9050-24.9202 | 28.9022 | +11.2194 | 0.5515 | 0.5875 | PASS |
| 12 | string_ops | 4000 | 96.3125 | 91.8583 | **16.1951** | 15.6728-17.0255 | 101.9045 | +85.7094 | 0.1682 | 0.1763 | PASS |
| 13 | string_ops | 8000 | 239.8313 | 223.0153 | **23.4850** | 19.7985-25.5878 | 236.3527 | +212.8677 | 0.0979 | 0.1053 | PASS |
| 14 | string_map | 2000 | 14.4266 | 19.3492 | **16.4859** | 13.9203-21.6142 | 17.5219 | +1.0360 | 1.1427 | 0.8520 | PASS |
| 15 | string_map | 4000 | 17.9883 | 21.0972 | **19.7770** | 14.9540-23.2555 | 23.0626 | +3.2856 | 1.0994 | 0.9374 | PASS |
| 16 | string_map | 8000 | 21.5101 | 24.7113 | **23.3136** | 18.3493-26.0214 | 22.5214 | **−0.7922** | 1.0838 | 0.9434 | **FAIL** |
| 17 | struct_small | 4 | 16.3509 | 18.2610 | **19.5493** | 14.7050-24.1415 | 18.7462 | **−0.8031** | 1.1956 | 1.0705 | **FAIL** |
| 18 | struct_small | 16 | 27.7661 | 33.8678 | **28.1563** | 27.2171-30.6122 | 34.6339 | +6.4776 | 1.0141 | 0.8314 | PASS |
| 19 | struct_small | 64 | 74.9740 | 104.5358 | **77.3847** | 70.8643-87.5848 | 78.3107 | +0.9260 | 1.0322 | 0.7403 | PASS |

`struct_ops 8000`：new 19.9600 ms ≤ 62.62186 ms（before 89.4598 × 0.7），降 77.69%，**PASS**。

### 4.1 能力组（描述性，不进入 19 项门禁）

| capability | n | t12 | new | new/t12 |
|---|---:|---:|---:|---:|
| json_parse | 2000 | 26.9430 | 32.1051 | 1.1916 |
| json_stringify | 2000 | 19.3592 | 17.3259 | 0.8950 |
| json_parse | 4000 | 42.7971 | 45.3556 | 1.0598 |
| json_stringify | 4000 | 22.4995 | 20.7327 | 0.9215 |
| json_parse | 8000 | 70.1457 | 68.6299 | 0.9784 |
| json_stringify | 8000 | 29.7136 | 26.9958 | 0.9085 |
| cli_eval | 0 | 17.7166 | 16.8145 | 0.9491 |
| cli_stdin | 0 | 13.0860 | 17.9306 | 1.3702 |
| cli_argv | 0 | 12.4388 | 12.6062 | 1.0135 |
| dist numeric_loop 500000（探针） | 500000 | — | 107.6281 | — |

## 5. R304 复现性（b / c / d 三窗对照）

| item | n | limit | b new | b | c new | c | d new | d |
|---|---:|---:|---:|---|---:|---|---:|---|
| noop | 0 | 16.3070 | 15.0814 | PASS | 15.7904 | PASS | 12.7781 | PASS |
| numeric_loop | 10000 | 17.9676 | 14.1920 | PASS | 14.2178 | PASS | 13.8582 | PASS |
| numeric_loop | 100000 | 38.7785 | 33.2981 | PASS | 30.7173 | PASS | 33.3288 | PASS |
| numeric_loop | 500000 | 131.4968 | 117.6303 | PASS | 113.0026 | PASS | 106.3877 | PASS |
| array_builtins | 1000 | 17.2102 | 14.8678 | PASS | 12.9112 | PASS | 17.1125 | PASS |
| array_builtins | 10000 | 22.7717 | 24.8792 | **FAIL** | 16.1458 | PASS | 19.0003 | PASS |
| array_builtins | 50000 | 52.3058 | 35.1871 | PASS | 28.1500 | PASS | 26.7882 | PASS |
| struct_ops | 2000 | 22.4452 | 16.3872 | PASS | 14.2458 | PASS | 20.1422 | PASS |
| struct_ops | 4000 | 37.8704 | 23.1466 | PASS | 16.2113 | PASS | 21.8289 | PASS |
| struct_ops | 8000 | 107.3518 | 21.5908 | PASS | 21.7844 | PASS | 19.9600 | PASS |
| string_ops | 2000 | 28.9022 | 18.8789 | PASS | 20.9112 | PASS | 17.6828 | PASS |
| string_ops | 4000 | 101.9045 | 20.2542 | PASS | 15.6843 | PASS | 16.1951 | PASS |
| string_ops | 8000 | 236.3527 | 24.3284 | PASS | 25.2846 | PASS | 23.4850 | PASS |
| string_map | 2000 | 17.5219 | 18.3484 | **FAIL** | 16.6037 | PASS | 16.4859 | PASS |
| string_map | 4000 | 23.0626 | 16.5358 | PASS | 19.3526 | PASS | 19.7770 | PASS |
| string_map | 8000 | 22.5214 | 18.4985 | PASS | 24.0107 | **FAIL** | 23.3136 | **FAIL** |
| struct_small | 4 | 18.7462 | 19.4029 | **FAIL** | 20.2530 | **FAIL** | 19.5493 | **FAIL** |
| struct_small | 16 | 34.6339 | 28.9487 | PASS | 29.6299 | PASS | 28.1563 | PASS |
| struct_small | 64 | 78.3107 | 81.9089 | **FAIL** | 74.8543 | PASS | 77.3847 | PASS |

**解读（数据 vs 推断分开）**：

- 数据：只有 `struct_small 4` 在 3 个窗口全部超线；`string_map 8000` 在 3 个窗口中 2 个超线；其余 3 个失败项只在 b 窗出现，c/d 均 PASS。
- 数据：d 窗有 4 项 PASS 余量 < 1 ms（`array_builtins 1000` +0.0977、`struct_small 64` +0.926、`string_map 2000` +1.036、`string_map 8000` −0.792）；原绝对线对当前机器已经很紧。
- 推断：`struct_small 4` 是最稳定的候选侧回归；`string_map 8000` 很可能也是真实回归（两窗同向），但 b 窗反向，故标记“可能真实、需独立复跑”。其余 3 项不应判为候选回归。
- 推断：R304 的 19 项绝对门槛**未达成**（主窗口 17/19）；不能以“b 窗波动”或“环境慢”为由放宽阈值。

## 6. T25 微基准（V2 候选 01）

T25 用 5 类典型负载覆盖：空热循环、有范围热循环、递归、`for`/`while`、`map` 回调；另有 `noop` 启动地板与 O(k) 曲线。下表为**逐样本交替**窗口（`T25-interleaved`，quiet old noop 12.2028 ms），2 预热对 + 7 正式对，配对顺序交替。

### 6.1 无范围：V2 候选 vs v1.4.0 old（同一交替窗口）

| workload（无范围） | v1.4.0 old | V2 candidate | new/old | 7 对中 new 更慢 |
|---|---:|---:|---:|---:|
| noop（启动地板） | 15.9919 | 18.5160 | 1.1578 | 3/7 |
| empty_while | 51.2476 | 49.0798 | 0.9577 | 3/7 |
| numeric_while（300k 次 `total += i`） | 67.2166 | 74.7792 | **1.1125** | **7/7** |
| for_loop（300k 次） | 78.8557 | 82.4316 | 1.0453 | 4/7 |
| recursion（40k 次用户函数调用） | 45.9177 | 48.1144 | 1.0478 | 6/7 |
| map_callback（100k 次回调） | 35.1514 | 40.8898 | **1.1632** | **7/7** |

- **可复现**：`numeric_while` +11.3%、`map_callback` +16.3%，都是 7/7 配对变慢；`recursion` +4.8%（6/7）方向一致但幅度小。
- **不可复现/噪声内**：`noop`、`empty_while`、`for_loop` 的配对胜负接近 50%，不据此下结论。
- 这条数据与 R304 的失败项方向一致：`struct_small 4` 是 while/小对象写入密集，`string_map 8000`/`array_builtins` 是 map/回调密集。**推断**：V2 的运行时在循环写入与回调调用上有可测成本，可能是 R304 边缘超线的主因；需 runtime-dev 用 profiler 归因，不能仅凭本表断言具体代码行。

### 6.2 有范围：plain vs ranged（V2 同一 binary）

| workload | plain | ranged | ranged/plain | delta | 7 对中 ranged 更慢 |
|---|---:|---:|---:|---:|---:|
| empty_while（300k 次写 `i`） | 56.0224 | 65.8814 | 1.1760 | +9.8590 | 7/7 |
| numeric_while（600k 次写） | 75.4538 | 106.6489 | 1.4134 | +31.1951 | 7/7 |
| for_loop（300k 次写 `total`） | 81.5409 | 100.0606 | 1.2271 | +18.5197 | 7/7 |
| recursion（仅约 80 次写，40k 次调用） | 46.9076 | 51.3199 | 1.0941 | +4.4123 | 5/7 |
| map_callback（仅约 40 次写，100k 次回调） | 41.1178 | 35.5603 | 0.8648 | −5.5575 | 2/7 |

- 高写入循环的 active-range 成本稳定：约 **33–62 ns/写**（empty_while 9.859 ms/300k ≈ 32.9 ns；for 18.520/300k ≈ 61.7 ns；numeric 31.195/600k ≈ 52.0 ns），并伴随同键重复写只保留 1 条日志。
- 低写入的 recursion/map_callback 的 ranged 差异（+9.4%/−13.5%）在 2 s settle + 进程启动噪声内，不能解释为范围成本；这两项只用于确认“范围本身不改变算法结果”。
- 与合同 §4.6 一致：有范围时每次写入一次键查找 + 一次值 clone；日志项数 = 不同 `(file,label,name)` 数。T25 实测的是这条路径的代价，不是无范围路径。

### 6.3 O(k)：k 个不同写入（V2 同一 binary）

| k distinct writes | plain | ranged | ranged/plain | delta | 7 对中 ranged 更慢 |
|---:|---:|---:|---:|---:|---:|
| 10 | 14.4328 | 15.0034 | 1.0395 | +0.5706 | 4/7 |
| 100 | 12.0480 | 11.9640 | 0.9930 | −0.0840 | 3/7 |
| 1000 | 14.8288 | 21.9408 | 1.4796 | +7.1120 | 6/7 |
| 4000 | 43.4297 | 57.3929 | 1.3215 | +13.9632 | 7/7 |
| 8000 | 114.3453 | 199.9601 | 1.7487 | +85.6148 | 7/7 |

- k=10/100 的 delta 在噪声内（plain 与 ranged 源只差 2 行 `;`，解析/启动占主导）。
- k≥1000 起 ranged 稳定更慢（6/7、7/7、7/7），delta 随 k 单调上升；**但 k=8000 明显超线性**（k 翻倍，delta 从 13.96 跳到 85.61 ms）。可能来源：`entries()` 复制 k 个 `(Rc<str>, Arc<str>, Rc<str>, Value)`、`render_debug` 构建 k 行 String、以及向管道写约 240 KB 输出；也可能是 HashMap/分配器在高 k 下的行为。**结论只能写到“成本随 distinct 写入数增长，未证明严格线性 O(k)”**，不得写成“已验证 O(k)”。
- 首窗/第二块窗（`T25-20261204`、`T25-20261204b`）也留存；块窗中低 k 出现 ranged 快于 plain（组间漂移），这正是改用逐样本交替的原因。

## 7. 无范围零分配：静态证据 + 时间证据（不是 allocator 计数）

**必须明确的限制**：本轮没有分配器计数/堆采样，以下只能证明“无活动范围时日志路径不分配”，不能证明整个解释器零分配，也不能证明具体分配次数为 0。分类：**静态证据 + 时间证据，非 allocator 计数**。

| 证据 | 位置 | 内容 |
|---|---|---|
| 块标签预计算 | `src/ast.rs:331` | `Arc::from(format!("block {}:{}", ...))` 只在 parser 生成 `Block.label` 时执行 |
| 函数标签预计算 | `src/value.rs:824-842` | `Closure.label` 在创建时由 `closure_label` 生成；`fn <anonymous>` 用 `OnceLock` 静态 |
| `top` 静态标签 | `src/env.rs:62-66` | `OnceLock<Arc<str>>`，运行期只 `Arc::clone` |
| 子作用域只搬 Arc | `src/env.rs:119-133`、`src/evaluator.rs:1433-1435`、`1500-1502`、`2943/2946` | `child_labeled`/`exec_block`/`exec_for`/`call_user` 传 `Arc::clone(label)`，无 `format!` |
| 空栈判定 | `src/evaluator.rs:978-980` | `debug_is_active` = `matches!(self.debug.last(), Some(Region(_)))`，一次 Vec 末尾判断 |
| 无范围提前返回 | `src/evaluator.rs:982-986` | `debug_write` 在栈顶不是 Region 时立即 `return`，不建 Journal |
| 写入路径门控 | `src/evaluator.rs:1307-1312`、`1352-1358`、`1611-1619`、`1693-1698` | 声明/记录解构/名字赋值/容器根写都先 `debug_is_active()`；不活跃时直接跳过 `resolve_binding`/`lookup`/clone |
| Journal 只在活跃时分配 | `src/evaluator.rs:736-783` | `Journal::new` 在 `DebugScope` 进入时创建；`write` 首次写入才 `Rc::from(name)`；`render_debug` 只对 `entries()` 渲染 |
| 热路径无 `format!` | `src/env.rs` 0 处；`src/evaluator.rs` 非测试/非字符串格式化处只有 `382`（REPL cell 伪名）与 `1555`（struct 默认值声明） | 循环/赋值/调用热路径不构造标签字符串 |

**时间证据与解释**：

- 无范围 `numeric_while` 仍比 v1.4.0 慢 11.3%（7/7），`map_callback` 慢 16.3%（7/7）。因此“零分配”不等于“零成本”：每次赋值仍有一次 `debug_is_active` 分支，每次块/`for`/用户函数调用仍有一次 `Arc` 引用计数操作，V2 二进制也更大（1,484,288 B vs 1,209,344 B），启动/取指成本更高。
- 无范围 `empty_while`/`for_loop` 的 old/new 差异在噪声内（0.958/1.045，3/7、4/7），说明并非所有循环都同幅度变慢；numeric/map 的 7/7 结果才可采信。
- 若 runtime-dev 要关闭“零分配”证据，建议加 `#[global_allocator]` 计数回归测试或 `dhat` 类工具，直接测无范围热循环的分配次数；本轮未做，不能冒充。

## 8. 瓶颈分析与优化建议（给 runtime-dev，仅建议）

**证据链**：

1. R304 d 窗 17/19；两项可复现失败都在“循环/回调密集 + 启动占比高”的负载上：`struct_small 4`（1000 次 while 内建 4 键结构体）、`string_map 8000`（8000 元素两次 map + 字符串后处理）。
2. T25 交替窗：无范围 `numeric_while` +11.3%（7/7）、`map_callback` +16.3%（7/7）；有范围高写入循环 +17.6%~+41.3%（7/7）。方向一致。
3. 静态审查显示无范围写入路径确实跳过日志，但仍保留 `debug_is_active` 分支与标签 `Arc` 操作；函数调用路径 `call_user` 每次 `Arc::clone(&cl.label)` 并写 `frame.prepare_call`。

**建议（按优先级）**：

- P1：用 profiler（Windows ETW/perf 或 `cargo flamegraph` 的等价物）对 `numeric_while`、`map_callback`、`struct_small 4`、`string_map 8000` 做单变量归因，确认是 `Arc` 原子计数、`RefCell` 借用、`prepare_call` 重置、还是二进制启动/取指。不要仅凭本报告猜代码行。
- P2：评估用户函数/回调调用帧是否可避免每次 `Arc::clone(label)`（例如帧复用期间保留 label、匿名回调共用静态标签），以及 `exec_for` 每轮构造子 Env 是否可用“复用帧 + 清槽”替代；须保持 T26 回调语义与 A2 cell 升级正确。
- P3：若 profiler 指向 `debug_is_active`，可把“是否处于 Region”缓存为解释器字段（进入/退出时更新），避免每次赋值走 Vec 末尾判断；注意 Barrier/嵌套语义。
- P4：R304 阈值不得改。修复后必须在**安静窗口**重新跑完整 19 项，并由 verifier 独立复算；当前 4 项 PASS 余量 <1 ms，任何优化/回归都需重测。
- P5：`string_map 8000` 与 `struct_small 4` 建议单独做定向 A/B（同路径、同输入、6+ 轮），确认候选侧差值，而不是只看绝对线。

## 9. 未覆盖与边界

- 仅 Windows 同宿主；默认 affinity（mask 0xFFFFFF），未绑核；整进程 wall 含启动/解析/IO/执行；原协议不测峰值 RSS；CPU user/kernel 对短任务可能量化到 0。
- 环境不是 T30 时的完全静默：本轮启动基线比 T30 高约 20–35%，且 quiet 门槛多次在 16.3 ms 线附近波动；b 窗 old noop 14.28 ms、c 窗 19.98 ms、d 窗 11.18 ms。多窗口结果不完全一致，**R304 绝对结论需在更安静机器/时段独立复跑**。
- T25 低 k（10/100）与低写入 ranged（recursion/map）差异在噪声内；O(k) 只证明“随 k 增长”，未证明严格线性；无 allocator 计数。
- 能力组 9 项与 dist 探针是描述性，不是 19 项门禁；`json_parse 2000`/`cli_stdin` 的 new/t12 比值偏高，但不在 R304 判定内。
- 未跑 Linux；未跑学生/CSV 窗口；未改解释器；未提交/未委派。

## 10. 复现命令（项目根目录）

```powershell
$cand = 'Temp/V2/candidate-01/lfz.exe'
$sha  = 'FA351B1D3F0543D5CF478E2AAD087B4070722AC9403A2E2106D55AA1619A1552'

# quiet（输出路径必须不存在）
python -B benchmarks/t25/v2_quiet.py --output Temp/V2/perf/R304-20261204d/quiet-r02.json --settle-seconds 5

# 预检（零启动；输出路径必须不存在）
python -B benchmarks/t30/r304_run_v2d.py --new-binary $cand --expected-new-sha $sha `
  --output Temp/V2/perf/R304-20261204d/window.json --preflight

# 唯一完整窗口（新目录/新文件名；已存在的 output 会被拒绝）
python -B benchmarks/t30/r304_run_v2d.py --new-binary $cand --expected-new-sha $sha `
  --output Temp/V2/perf/R304-20261204d/window.json

# 只读复算（不启动 LFZ；assessment 必须为新路径）
python -B -c "import importlib.util,sys; from pathlib import Path; root=Path('.').resolve(); spec=importlib.util.spec_from_file_location('a',root/'benchmarks/t13/assess.py'); a=importlib.util.module_from_spec(spec); spec.loader.exec_module(a); a.RAW=root/'Temp/V2/perf/R304-20261204d/window.json'; sys.argv=['assess.py','--output',str(root/'Temp/V2/perf/R304-20261204d/assessment.json')]; a.main()"

# T25 逐样本交替（新目录）
$env:V2_T25_WORK='Temp/V2/perf/T25-interleaved2'
python -B benchmarks/t25/v2_interleaved.py --output Temp/V2/perf/T25-interleaved2/window.json

# 生成报告表
python -B benchmarks/t25/v2_interleaved_tables.py `
  --r304 Temp/V2/perf/R304-20261204d/window.json `
  --interleaved Temp/V2/perf/T25-interleaved/window.json `
  --out Temp/V2/perf/final-tables.md
```

## 11. 变更清单

- 新增（benchmarks）：`benchmarks/t30/r304_run_v2.py`（早期失败窗用）、`r304_run_v2b.py`、`r304_run_v2c.py`、`r304_run_v2d.py`（均为冻结运行器的单行 scratch 路径副本）；`benchmarks/t25/v2_quiet.py`、`v2_bench.py`、`v2_interleaved.py`、`v2_tables.py`、`v2_interleaved_tables.py`。
- 新增（证据）：`Temp/V2/perf/R304-20261204/`（作废 attempt + quiet r01–r06）、`R304-20261204b/c/d/`（完整窗口、preflight、assessment、run.log、quiet）、`T25-20261204/`、`T25-20261204b/`（块窗）、`T25-interleaved/`（交替窗）、`Temp/V2/perf/final-tables.md`、`Temp/V2/perf/R304-stability.json`。
- 新增（报告）：本文件 `docs/reports/V2-performance.md`；证据索引 `Temp/V2/perf/README.md`。
- 未改：`src/`、`tests/`、`docs/spec/`、需求、看板、`app/`、其它 docs；未修改历史 `benchmarks/t12`/`t13`/`t25` 文件；未提交、未委派。

## 12. 行尾/差异检查

- `git -c core.whitespace=cr-at-eol diff --check` → exit 0（全仓）。
- 默认 `git diff --check` → exit 2，来自 **既有的** `src/test_runner.rs` 等未提交 V2 改动的 CRLF/行尾空白，不是本任务新增文件；本轮未改这些文件。
- 本任务新增文件：0 个 CRLF、0 行行尾空白、0 行 TAB 缩进（逐个字节扫描）。
