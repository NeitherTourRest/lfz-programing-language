# V2 候选 02 — R304 最终复验与 T25 最终微基准

> **2026-12-06 审计注**：本文件的 R304 A/B 与 T25 计时是 **2026-12-04 候选 02 历史窗口记录**；2026-12-06 最终审计**未重测**这些计时，不能认证历史计时，也不能据此宣称 19/19 或全面提速。R304 仍 **OPEN**（16/19 × 2 窗）。以下数字与 R304 OPEN 结论原样保留。
>
> 执行者：perf-engineer ｜ 日期：2026-12-04 ｜ 状态：**R304 OPEN；两个完整窗均为 16 PASS / 19，但无一项在两窗均 FAIL；两项重点回归已修复。**
> 作者自测，**不是独立验收**；最终 R304 由 verifier 独立复算。不改阈值、不跳过失败项。
> 旧报告 `docs/reports/V2-performance.md`（候选 01）保持原样，本文件只新增候选 02 的最终数据并可引用旧报告。

## 1. 结论摘要

| 项 | 结果 |
|---|---|
| 候选 | `Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`；`--version` = `lfz 2.0.0` |
| 协议 | `benchmarks/t13/protocol.json` SHA `74934A4EBC1F2ECA5A6EA00E8D6E1C39ED5A4DE5315A6CB8524D076D84C9F1BB`；19 项、2+7、5 s、15 s、old/t12/new 旋转、阈值不变 |
| R304 主窗 A | `final-r304`：**16 PASS / 0 ENV / 3 FAIL**；FAIL = `array_builtins 1000`、`struct_small 16`、`struct_small 64` |
| R304 确认窗 B | `final-r304b`：**16 PASS / 2 ENV / 1 FAIL**；FAIL = `numeric_loop 100000`；ENV = `numeric_loop 10000`、`string_map 8000` |
| 两窗联合 | **无任何一项在两窗均 FAIL**；A/B 的失败项互不重合，判为环境敏感的边缘项，不是稳定回归 |
| 重点 1：`struct_small 4` | 候选 01 d 19.5493 FAIL → 候选 02 A **18.1542 PASS**（+0.5920）、B **17.7606 PASS**（+0.9856）；线 18.7462 → **已修复** |
| 重点 2：`string_map 8000` | 候选 01 d 23.3136 FAIL → 候选 02 A **22.3275 PASS**（+0.1939）、B **22.7573 ENV**（超线 0.2359，但 contemporaneous old 30.8758 也超线）；→ **不再 FAIL，但仅 A 窗 PASS、余量 0.2 ms 级，不能称稳定通过** |
| `struct_ops 8000` 30% 目标 | A 25.5821 ms、B 22.1309 ms，均 ≤ 62.62186 ms（before 89.4598 × 0.7）→ **PASS**；降 71.4% / 75.3% |
| T25 无范围重点 | 候选 02：`numeric_while` **0.9204（1/7 变慢）**、`map_callback` **0.9923（4/7）**；候选 01 为 1.1125（7/7）、1.1632（7/7）→ **numeric/map 已回到 parity/更快** |
| T25 残余 | `recursion` **1.1844（6/7 变慢）**；`noop` 1.1880（5/7，启动/更大二进制）；`empty_while` 1.0978（5/7）；`for_loop` 1.0168（3/7，parity） |
| T25 有范围 | 高写入循环仍慢：`numeric_while` 1.4431（+32.027 ms，7/7）、`for_loop` 1.2224（+18.433，7/7）、`empty_while` 1.2585（+13.881，7/7）；低写入 recursion/map 在噪声内 |
| T25 O(k) | k=1000 1.1332（+2.483）、k=4000 1.6847（+28.954）、k=8000 1.7129（+83.091）；k≥4000 均 7/7，但 k=8000 仍超线性，**不能宣称严格 O(k)** |
| R304 状态 | **OPEN**；绝对门槛 19/19 未达成（两窗均 16/19），但重点回归已修复、无稳定 FAIL；作者结论 `REQUIRES_INDEPENDENT_REVIEW` |

## 2. 冻结输入、环境与 quiet

| 项 | 值 |
|---|---|
| 新候选 | 1,488,384 B，`7088DB02…BD39`，`lfz 2.0.0` |
| old（v1.4.0 候选 02） | `Temp/t12-perf/lfz-before.exe`，766,464 B，`149B184E…D5AB` |
| t12 | `Temp/t13-perf/lfz-t12.exe`，759,808 B，`47ED2BFE…261F` |
| protocol | 15,857 B，`74934A4E…F1BB` |
| 冻结 t12 输入 | `Temp/T30-r304/frozen/benchmarks/t12/` 原字节（SHA 与协议一致） |
| R304 运行器 | `r304_run_v2e.py` SHA `3AB919F3…511D`（A 窗 scratch `final-r304`）；`r304_run_v2f.py` SHA `9679B4AC…CE9A`（B 窗 scratch `final-r304b`）；均为冻结运行器的单行 scratch 路径副本 |
| T25 运行器 | `v2_interleaved_final.py` SHA `5E99CFC4…F68D`（候选 02、`final-t25`） |
| T25 表生成 | `v2_final_tables.py` SHA `DCBDBB34…B368` |

环境：Windows 11 `10.0.26200`；`Intel64 Family 6 Model 183`；24 逻辑 CPU；Python 3.13.9（Anaconda）；affinity 默认 mask `0xFFFFFF`，未绑核；整进程 wall；无 RSS/无 allocator 计数。

quiet 记录：

| 窗口 | 探针 | CPU% | old noop 中位 | 结果 |
|---|---|---:|---:|---|
| final-r304 r01 | 12:17:37 | 11.9% | 18.3667 ms | 失败 |
| final-r304 r02 | 12:18:00 | 9.0% | 11.8171 ms | **通过** → A 窗 |
| final-r304b r01 | 12:25:16 | 7.6% | 11.4512 ms | **通过** → B 窗（因 A 窗内 old noop 16.535 偏高而开确认窗） |
| final-t25 r01 | 12:32:24 | 11.8% | 11.4090 ms | **通过** → T25 final |

A/B 两窗的源码（24 `src/*.rs` + `Cargo.toml` + `Cargo.lock` = 26 项）前后哈希一致；候选 SHA 前后一致；`window.json` 内 `start_source_hashes == end_source_hashes`。

## 3. 方法

- R304 原协议完全未改：19 项原顺序；每项每 label 2 预热 + 7 正式；5 s settle；15 s timeout；label 块按 case index mod 3 旋转；判定 `new <= original_fixed_limit_ms` → PASS，否则 contemporaneous `old` 也超线 → ENV，否则 FAIL；`struct_ops 8000` 仍要求 `new <= before × 0.7`。
- 运行器只改 scratch 临时目录一行，`git diff --no-index` 已核；19 项、阈值、轮次、settle、timeout、旋转、能力组、dist 探针均未改。
- **两窗披露**：A 为首次通过 quiet 的完整窗；因 A 窗内 old noop 16.5355 ms 高于原 noop 线 16.3070（说明窗口中出现负载），按更严 quiet（old noop 11.4512）重开 B 作为确认窗。两窗全部保留，未删除/替换任何样本；A 为主窗、B 为确认窗，不互相替换，不按结果择优。该做法是对“一候选一窗口”协议的偏离，需独立复核。
- T25 使用逐样本交替：old/new、plain/ranged、O(k) 在同一循环内交替，2 预热对 + 7 正式对；候选 02 与 old 同窗，避免组间漂移。

## 4. R304 主窗 A（`final-r304`）

| # | item | n | old | t12 | new | new min-max | limit | margin | new/old | new/t12 | status |
|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---|
| 1 | noop | 0 | 16.5355 | 12.0613 | **13.6424** | 11.7719-20.4037 | 16.3070 | +2.6646 | 0.8250 | 1.1311 | PASS |
| 2 | numeric_loop | 10000 | 13.0112 | 14.3932 | **13.9460** | 12.3765-19.6627 | 17.9676 | +4.0216 | 1.0718 | 0.9689 | PASS |
| 3 | numeric_loop | 100000 | 34.3769 | 32.4223 | **32.9800** | 28.7266-39.0434 | 38.7785 | +5.7985 | 0.9594 | 1.0172 | PASS |
| 4 | numeric_loop | 500000 | 114.3681 | 107.5869 | **112.4995** | 103.1858-119.0448 | 131.4968 | +18.9973 | 0.9837 | 1.0457 | PASS |
| 5 | array_builtins | 1000 | 15.7885 | 12.8568 | **20.1522** | 16.6739-27.8400 | 17.2102 | **-2.9420** | 1.2764 | 1.5674 | **FAIL** |
| 6 | array_builtins | 10000 | 20.4964 | 17.9365 | **15.2564** | 13.5071-27.2289 | 22.7717 | +7.5153 | 0.7443 | 0.8506 | PASS |
| 7 | array_builtins | 50000 | 42.0475 | 46.7960 | **27.8388** | 24.9224-35.8831 | 52.3058 | +24.4670 | 0.6621 | 0.5949 | PASS |
| 8 | struct_ops | 2000 | 16.2412 | 15.7210 | **13.9887** | 12.7943-18.8936 | 22.4452 | +8.4565 | 0.8613 | 0.8898 | PASS |
| 9 | struct_ops | 4000 | 31.5549 | 17.7361 | **16.5489** | 15.3483-28.0670 | 37.8704 | +21.3215 | 0.5244 | 0.9331 | PASS |
| 10 | struct_ops | 8000 | 115.0602 | 26.1573 | **25.5821** | 17.9926-30.1988 | 107.3518 | +81.7697 | 0.2223 | 0.9780 | PASS |
| 11 | string_ops | 2000 | 27.7395 | 39.3003 | **14.2335** | 12.3302-21.3918 | 28.9022 | +14.6687 | 0.5131 | 0.3622 | PASS |
| 12 | string_ops | 4000 | 67.7865 | 73.1811 | **14.4323** | 13.8750-19.9832 | 101.9045 | +87.4722 | 0.2129 | 0.1972 | PASS |
| 13 | string_ops | 8000 | 173.8783 | 203.3078 | **28.3290** | 24.3316-32.7499 | 236.3527 | +208.0237 | 0.1629 | 0.1393 | PASS |
| 14 | string_map | 2000 | 15.0045 | 12.5557 | **13.8816** | 13.0323-20.4782 | 17.5219 | +3.6403 | 0.9252 | 1.1056 | PASS |
| 15 | string_map | 4000 | 20.4714 | 16.8326 | **19.6312** | 14.9339-26.0959 | 23.0626 | +3.4314 | 0.9590 | 1.1663 | PASS |
| 16 | string_map | 8000 | 25.4253 | 22.3600 | **22.3275** | 17.9894-27.0224 | 22.5214 | +0.1939 | 0.8782 | 0.9985 | PASS |
| 17 | struct_small | 4 | 14.9818 | 21.3213 | **18.1542** | 16.0450-23.3498 | 18.7462 | +0.5920 | 1.2118 | 0.8515 | PASS |
| 18 | struct_small | 16 | 32.3094 | 37.8743 | **36.3810** | 27.3669-42.9964 | 34.6339 | **-1.7471** | 1.1260 | 0.9606 | **FAIL** |
| 19 | struct_small | 64 | 77.4817 | 101.3057 | **78.7474** | 70.6028-90.5926 | 78.3107 | **-0.4367** | 1.0163 | 0.7773 | **FAIL** |

A 窗 `struct_ops 8000`：25.5821 ms ≤ 62.62186 ms，降 71.40%，目标 PASS。

## 5. R304 确认窗 B（`final-r304b`）

| # | item | n | old | t12 | new | new min-max | limit | margin | new/old | new/t12 | status |
|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---|
| 1 | noop | 0 | 16.4923 | 13.0149 | **12.2767** | 11.6744-19.7476 | 16.3070 | +4.0303 | 0.7444 | 0.9433 | PASS |
| 2 | numeric_loop | 10000 | 18.2043 | 16.1754 | **19.8397** | 13.9239-25.2053 | 17.9676 | -1.8721 | 1.0898 | 1.2265 | ENV |
| 3 | numeric_loop | 100000 | 37.6829 | 32.7266 | **40.0778** | 35.7572-47.1226 | 38.7785 | **-1.2993** | 1.0636 | 1.2246 | **FAIL** |
| 4 | numeric_loop | 500000 | 113.3930 | 98.0805 | **103.4586** | 100.3883-124.4828 | 131.4968 | +28.0382 | 0.9124 | 1.0548 | PASS |
| 5 | array_builtins | 1000 | 11.6655 | 11.9102 | **11.7817** | 11.2384-22.1516 | 17.2102 | +5.4285 | 1.0100 | 0.9892 | PASS |
| 6 | array_builtins | 10000 | 18.0487 | 20.1478 | **15.3071** | 14.5729-19.0290 | 22.7717 | +7.4646 | 0.8481 | 0.7597 | PASS |
| 7 | array_builtins | 50000 | 45.8229 | 44.7372 | **27.4091** | 24.9113-34.8263 | 52.3058 | +24.8967 | 0.5982 | 0.6127 | PASS |
| 8 | struct_ops | 2000 | 20.4022 | 17.0990 | **14.3731** | 14.0906-18.4932 | 22.4452 | +8.0721 | 0.7045 | 0.8406 | PASS |
| 9 | struct_ops | 4000 | 38.2412 | 20.6956 | **24.6360** | 21.4796-34.4447 | 37.8704 | +13.2344 | 0.6442 | 1.1904 | PASS |
| 10 | struct_ops | 8000 | 105.1052 | 24.5685 | **22.1309** | 19.4374-36.1240 | 107.3518 | +85.2209 | 0.2106 | 0.9008 | PASS |
| 11 | string_ops | 2000 | 30.5460 | 42.9397 | **15.2719** | 14.6362-21.4290 | 28.9022 | +13.6303 | 0.5000 | 0.3557 | PASS |
| 12 | string_ops | 4000 | 69.7537 | 93.7393 | **19.6237** | 16.6336-29.9513 | 101.9045 | +82.2808 | 0.2813 | 0.2093 | PASS |
| 13 | string_ops | 8000 | 206.4771 | 219.5831 | **21.3954** | 19.2332-29.4111 | 236.3527 | +214.9573 | 0.1036 | 0.0974 | PASS |
| 14 | string_map | 2000 | 14.5776 | 16.0920 | **14.2772** | 12.4504-22.9607 | 17.5219 | +3.2447 | 0.9794 | 0.8872 | PASS |
| 15 | string_map | 4000 | 16.1911 | 21.0017 | **15.9409** | 14.5382-16.8915 | 23.0626 | +7.1217 | 0.9845 | 0.7590 | PASS |
| 16 | string_map | 8000 | 30.8758 | 29.0388 | **22.7573** | 17.5836-29.9545 | 22.5214 | -0.2359 | 0.7371 | 0.7837 | ENV |
| 17 | struct_small | 4 | 15.9397 | 17.6051 | **17.7606** | 16.6246-22.9799 | 18.7462 | +0.9856 | 1.1142 | 1.0088 | PASS |
| 18 | struct_small | 16 | 29.5113 | 35.0881 | **32.6331** | 29.5243-39.9020 | 34.6339 | +2.0008 | 1.1058 | 0.9300 | PASS |
| 19 | struct_small | 64 | 81.0467 | 96.3056 | **72.5659** | 70.7719-82.5216 | 78.3107 | +5.7448 | 0.8954 | 0.7535 | PASS |

B 窗 `struct_ops 8000`：22.1309 ms ≤ 62.62186 ms，降 75.26%，目标 PASS。

## 6. 与候选 01 / T30 的差异

| item | n | limit | T30 cand-02 | cand-01 d | c01 | final A | A | final B | B |
|---|---:|---:|---:|---:|---|---:|---|---:|---|
| noop | 0 | 16.3070 | 10.9574 | 12.7781 | PASS | 13.6424 | PASS | 12.2767 | PASS |
| numeric_loop | 10000 | 17.9676 | 12.9629 | 13.8582 | PASS | 13.9460 | PASS | 19.8397 | ENV |
| numeric_loop | 100000 | 38.7785 | 35.3770 | 33.3288 | PASS | 32.9800 | PASS | 40.0778 | FAIL |
| numeric_loop | 500000 | 131.4968 | 97.3698 | 106.3877 | PASS | 112.4995 | PASS | 103.4586 | PASS |
| array_builtins | 1000 | 17.2102 | 11.1328 | 17.1125 | PASS | 20.1522 | FAIL | 11.7817 | PASS |
| array_builtins | 10000 | 22.7717 | 14.5649 | 19.0003 | PASS | 15.2564 | PASS | 15.3071 | PASS |
| array_builtins | 50000 | 52.3058 | 24.8696 | 26.7882 | PASS | 27.8388 | PASS | 27.4091 | PASS |
| struct_ops | 2000 | 22.4452 | 12.6448 | 20.1422 | PASS | 13.9887 | PASS | 14.3731 | PASS |
| struct_ops | 4000 | 37.8704 | 14.3739 | 21.8289 | PASS | 16.5489 | PASS | 24.6360 | PASS |
| struct_ops | 8000 | 107.3518 | 17.9315 | 19.9600 | PASS | 25.5821 | PASS | 22.1309 | PASS |
| string_ops | 2000 | 28.9022 | 12.6561 | 17.6828 | PASS | 14.2335 | PASS | 15.2719 | PASS |
| string_ops | 4000 | 101.9045 | 16.0418 | 16.1951 | PASS | 14.4323 | PASS | 19.6237 | PASS |
| string_ops | 8000 | 236.3527 | 25.0898 | 23.4850 | PASS | 28.3290 | PASS | 21.3954 | PASS |
| string_map | 2000 | 17.5219 | 12.7534 | 16.4859 | PASS | 13.8816 | PASS | 14.2772 | PASS |
| string_map | 4000 | 23.0626 | 13.0105 | 19.7770 | PASS | 19.6312 | PASS | 15.9409 | PASS |
| string_map | 8000 | 22.5214 | 16.5756 | 23.3136 | FAIL | 22.3275 | PASS | 22.7573 | ENV |
| struct_small | 4 | 18.7462 | 16.3449 | 19.5493 | FAIL | 18.1542 | PASS | 17.7606 | PASS |
| struct_small | 16 | 34.6339 | 25.4867 | 28.1563 | PASS | 36.3810 | FAIL | 32.6331 | PASS |
| struct_small | 64 | 78.3107 | 62.6897 | 77.3847 | PASS | 78.7474 | FAIL | 72.5659 | PASS |

**重点判断（数据 vs 推断）**：

- 数据：`struct_small 4` 候选 01 d 为 19.5493 FAIL，候选 02 A/B 为 18.1542/17.7606 均 PASS（余量 +0.592/+0.986 ms）。**修复成立**。
- 数据：`string_map 8000` 候选 01 d 23.3136 FAIL；候选 02 A 22.3275 PASS（+0.194）、B 22.7573 ENV（超线 0.236 ms，但 old 30.8758 也超线）。**不再出现 FAIL，但仅一窗 PASS、余量 0.2 ms 级；不能称稳定通过**。
- 数据：A 的 3 个 FAIL（`array_builtins 1000`、`struct_small 16`、`struct_small 64`）在 B 全部 PASS；B 的 1 个 FAIL（`numeric_loop 100000`）在 A PASS。**没有一项在两窗均 FAIL**。
- 推断：A/B 的单个失败更像窗口内负载/启动波动（A 窗内 old noop 16.535、B 窗 16.492，均高于原 noop 线 16.307），不是候选 02 的稳定回归；但绝对门槛仍按原规则判 FAIL/ENV，不能放宽。
- 数据：`struct_ops 8000` A/B 25.5821/22.1309，均远低于 62.62186；但比候选 01 d 的 19.9600 略慢，仍比 T30 的 17.9315 慢；30% 目标 PASS，不宣称回到 T30 水平。

## 7. T25 最终（候选 02，逐样本交替）

### 7.1 无范围：old v1.4.0 vs 候选 02

| workload | old | final new | final new/old | final 7 对中更慢 | cand-01 new/old | cand-01 7 对中更慢 |
|---|---:|---:|---:|---:|---:|---:|
| noop | 13.8147 | 16.4119 | 1.1880 | 5/7 | 1.1578 | 3/7 |
| empty_while | 57.9689 | 63.6376 | 1.0978 | 5/7 | 0.9577 | 3/7 |
| numeric_while | 76.7571 | 70.6497 | **0.9204** | **1/7** | 1.1125 | 7/7 |
| for_loop | 84.1060 | 85.5150 | 1.0168 | 3/7 | 1.0453 | 4/7 |
| recursion | 45.6620 | 54.0824 | **1.1844** | **6/7** | 1.0478 | 6/7 |
| map_callback | 38.3339 | 38.0398 | **0.9923** | **4/7** | 1.1632 | 7/7 |

- `numeric_while` 从候选 01 的 +11.3%（7/7 变慢）变为 **0.9204（仅 1/7 变慢，实际更快）**；`map_callback` 从 +16.3%（7/7）变为 **0.9923（4/7，parity）**。**两项修复成立**。
- `recursion` 仍 **1.1844（6/7 变慢）**，是明确残余；`noop` 1.1880（5/7）与 `empty_while` 1.0978（5/7）方向偏慢，可能含更大二进制的启动/取指成本，但样本胜负未到 7/7，不能单独定性。
- `for_loop` 1.0168（3/7）parity。

### 7.2 有范围：plain vs ranged（候选 02）

| workload | plain | ranged | ranged/plain | delta | 7 对中更慢 | cand-01 ranged/plain |
|---|---:|---:|---:|---:|---:|---:|
| empty_while | 53.7058 | 67.5865 | 1.2585 | +13.8807 | 7/7 | 1.1760 |
| numeric_while | 72.2842 | 104.3110 | 1.4431 | +32.0268 | 7/7 | 1.4134 |
| for_loop | 82.8790 | 101.3116 | 1.2224 | +18.4326 | 7/7 | 1.2271 |
| recursion | 51.5437 | 47.6327 | 0.9241 | -3.9110 | 2/7 | 1.0941 |
| map_callback | 49.4950 | 39.9241 | 0.8066 | -9.5709 | 1/7 | 0.8648 |

- 高写入循环的 active-range 成本与候选 01 基本一致（1.26/1.44/1.22，7/7），说明本轮修复没有改变“每次写入一次键查找 + 一次值 clone”的日志成本；这与合同 §4.6 的描述一致。
- 低写入 recursion/map 的 ranged 反而更快（2/7、1/7），是组内噪声，不能解释为范围负成本。

### 7.3 O(k)：k 个不同写入

| k | plain | ranged | ranged/plain | delta | 7 对中更慢 | cand-01 ranged/plain |
|---:|---:|---:|---:|---:|---:|---:|
| 10 | 12.0317 | 12.5917 | 1.0465 | +0.5600 | 5/7 | 1.0395 |
| 100 | 15.1493 | 14.1027 | 0.9309 | -1.0466 | 6/7 | 0.9930 |
| 1000 | 18.6465 | 21.1293 | 1.1332 | +2.4828 | 5/7 | 1.4796 |
| 4000 | 42.2847 | 71.2385 | 1.6847 | +28.9538 | 7/7 | 1.3215 |
| 8000 | 116.5533 | 199.6443 | 1.7129 | +83.0910 | 7/7 | 1.7487 |

- k=10/100 的 delta 在噪声内；k≥4000 两档 7/7，成本随 k 上升。
- k=8000 仍明显超线性（k 从 4000 翻倍，delta 从 28.95 跳到 83.09 ms）；候选 02 的 k=4000 比候选 01 更慢（1.685 vs 1.322），k=8000 相近。**只能说“成本随 distinct 写入数增长”，不能宣称严格线性 O(k)**。

## 8. 诚实结论

1. **两项重点回归已修复**：`struct_small 4` 两窗 PASS；`string_map 8000` 不再 FAIL（A PASS、B ENV，余量 0.2 ms 级）。
2. **R304 绝对门槛仍未达成**：两窗均 16/19；A 3 FAIL、B 2 ENV+1 FAIL；没有任何一项在两窗均 FAIL。故**没有可复现的候选 02 稳定 FAIL**，但也不能宣称 19/19 或“无超阈值回归”已完全达成。
3. **环境限制**：两窗 old noop 中位 16.49–16.54 ms，仍高于原 noop 线 16.307，且明显高于 T30 的 9.289；两窗失败项互不重合，说明边缘项对负载敏感。**不得因此放宽阈值**；建议 verifier 在更安静机器/时段独立复跑。
4. **T25 残余**：numeric/map 无范围已回到 parity/更快；`recursion` 仍 +18.4%（6/7），`noop`/`empty_while` 方向偏慢（5/7，未到 7/7）；active-range 高写入成本与 O(k) 超线性仍在。候选 02 修复了主要回归，但未消除所有可测成本。
5. R304 作者结论：`REQUIRES_INDEPENDENT_REVIEW`；`assessment` 的 `R304` 仍为 `OPEN`。

## 9. 证据与复现

关键文件：

| 文件 | 字节 | SHA-256 |
|---|---:|---|
| `Temp/V2/perf/final-r304/window.json` | 401,736 | `098A7D51…9B4B` |
| `Temp/V2/perf/final-r304/assessment.json` | 9,840 | `22A3563D…D296` |
| `Temp/V2/perf/final-r304b/window.json` | 401,874 | `CB74E5AA…CD72` |
| `Temp/V2/perf/final-r304b/assessment.json` | 9,901 | `B15DF357…69E0` |
| `Temp/V2/perf/final-t25/window.json` | 576,891 | `26FD7DEE…3E48` |
| `Temp/V2/perf/final-tables.md` | 8,918 | `65BA7DD6…82E8` |

```powershell
$cand = 'Temp/V2/candidate-02/lfz.exe'
$sha  = '7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39'

# quiet（输出路径必须不存在）
python -B benchmarks/t25/v2_quiet.py --output Temp/V2/perf/final-r304/quiet-r03.json --settle-seconds 5

# 预检 + 完整窗（新目录/新文件名）
python -B benchmarks/t30/r304_run_v2e.py --new-binary $cand --expected-new-sha $sha `
  --output Temp/V2/perf/final-r304/window.json --preflight
python -B benchmarks/t30/r304_run_v2e.py --new-binary $cand --expected-new-sha $sha `
  --output Temp/V2/perf/final-r304/window.json

# 只读 assessment
python -B -c "import importlib.util,sys; from pathlib import Path; root=Path('.').resolve(); spec=importlib.util.spec_from_file_location('a',root/'benchmarks/t13/assess.py'); a=importlib.util.module_from_spec(spec); spec.loader.exec_module(a); a.RAW=root/'Temp/V2/perf/final-r304/window.json'; sys.argv=['assess.py','--output',str(root/'Temp/V2/perf/final-r304/assessment.json')]; a.main()"

# T25 final（逐样本交替）
python -B benchmarks/t25/v2_interleaved_final.py --output Temp/V2/perf/final-t25/window.json

# 最终表
python -B benchmarks/t25/v2_final_tables.py `
  --t30 benchmarks/t30/results/R304-20261203/window.json `
  --c01 Temp/V2/perf/R304-20261204d/window.json `
  --final-a Temp/V2/perf/final-r304/window.json `
  --final-b Temp/V2/perf/final-r304b/window.json `
  --final-t25 Temp/V2/perf/final-t25/window.json `
  --c01-t25 Temp/V2/perf/T25-interleaved/window.json `
  --out Temp/V2/perf/final-tables.md
```

## 10. 变更与边界

- 新增：`benchmarks/t30/r304_run_v2e.py`、`r304_run_v2f.py`（冻结运行器单行 scratch 路径副本）；`benchmarks/t25/v2_interleaved_final.py`、`v2_final_tables.py`；`Temp/V2/perf/{final-r304,final-r304b,final-t25}/**`、`final-tables.md`；本报告。
- 未改：旧 `docs/reports/V2-performance.md`、候选 01 证据、`src/`、`tests/`、`docs/spec/`、需求、看板、`app/`、其它 docs；未提交、未委派。
- 仅 Windows 同宿主；默认 affinity；整进程 wall；无 RSS/allocator 计数；两窗均在同一天同一机器；环境启动基线高于 T30，绝对线结论需独立复跑。
- 行尾：`git -c core.whitespace=cr-at-eol diff --check` exit 0；默认 `git diff --check` 的历史 CRLF 提示非本轮文件；本轮新增文件 0 CRLF、0 行尾空白、0 U+FFFD。
