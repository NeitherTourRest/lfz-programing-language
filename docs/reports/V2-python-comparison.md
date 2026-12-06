# V2 LFZ vs Python 六对基准（候选 02，描述性）

> **2026-12-06 审计注**：本文件的 LFZ vs Python 计时是 **2026-12-04 历史对照**；2026-12-06 最终审计**未重测**，不能认证历史计时。结论限当时环境（候选 02、Python 3.13.9、本机），**不作通用吞吐承诺**；以下数字原样保留。
>
> 执行者：perf-engineer ｜ 日期：2026-12-04 ｜ 性质：**描述性对照，不套 R304 绝对门槛**。
> 候选：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`，`--version` = `lfz 2.0.0`。
> Python：本机 3.13.9（Anaconda，`D:\app\ANACONDA\python.exe`）。原始数据：`Temp/V2/perf/v2-python/raw.json`（SHA `C206BBEE…D2D8`）。历史 `benchmarks/results/raw.json` 未被覆盖。

## 1. 结论摘要

| 项 | 结果 |
|---|---|
| 单元 | 6 基准 × 3 规模 = **18/18 单元 `ok`**；每轮 LFZ/Python stdout 逐字节一致（CRLF 归一），exit 0；候选 SHA 前后不变 |
| 启动基线 | LFZ noop **11.615 ms** vs Python noop **52.798 ms**；LFZ 启动快 **4.54×**（ratio 0.220） |
| 总耗时（含启动） | LFZ 更快 **14/18**；仅在 4 个计算最重的单元更慢：`numeric_loop 1M` 1.146、`function_calls 1M` 2.153、`recursion_fib 24` 1.273、`recursion_fib 28` 4.384 |
| net-of-startup | 多数纯计算 LFZ 更慢：`recursion_fib 28` **9.21×**、`function_calls 1M` **2.70×**、`numeric_loop 1M` **1.56×**、`struct_ops 40k` **2.81×**、`string_ops 30k` **1.83×**；原生数组内建在 1k/10k 反而 LFZ net 更快（0.175/0.333），100k 慢 1.34× |
| 最好项 | `array_builtins` 总耗时 0.217–0.618；`string_ops` 0.239–0.697；`struct_ops` 0.394–0.804（启动优势主导，net 仍慢） |
| 最差项 | `recursion_fib 28` 总 4.38×/net 9.21×；`function_calls 1M` 总 2.15×/net 2.70× |
| 与历史 P6（2026-09-27，lfz 0.1.0） | `struct_ops 40k` 1753.092 → **54.842 ms**（P6/V2 31.97×）；`string_ops 30k` 1684.116 → **52.383 ms**（32.15×）；`array_builtins 100k` 82.487 → **50.512 ms**（1.63×）；numeric 1M 189.752 → 194.641（0.97×）；function 1M 423.371 → 518.598（0.82×）；fib 28 344.261 → 431.135（0.80×） |
| 与 T29/T30 口径 | T29 报告引用启动 11.7/42.3 ms、中等计算 1.2–3.9×（P6 口径），且 **T29 后未重跑完整 Python 套件**；T30 只有 CSV native 融合路径，不可与通用六对比较。V2 本轮 Python 启动 52.80 ms 比 P6 的 42.34 ms 高 24.7%，总耗时比值对 LFZ 更有利，**不能把总耗时比值当作纯计算吞吐** |
| 诚实结论 | LFZ **启动显著更快**，因此短负载总耗时领先；**纯计算/递归/高频调用仍慢**，递归最差；原生数组内建最好。**不宣称全面领先，也不宣称全面落后** |

## 2. 方法与口径

- 使用 `benchmarks/run_all.py` 的**同一 6 对基准、同一 3 规模**；新增 scratch harness `benchmarks/v2_python_scratch.py`（复制并加 `--lfz/--expected-sha/--output`），**不写** `benchmarks/results/raw.json`，只写 `Temp/V2/perf/v2-python/raw.json`。
- 每单元：LFZ 与 Python 各 **2 预热 + 5 正式**；noop 启动基线各 **2 预热 + 7 正式**（沿用原 harness 的 `max(runs,7)`）。
- 计时：`time.perf_counter()` 包住整个子进程（启动 + 加载 + 解析 + 求值 + 输出 + 退出），即**整进程 wall**；median 为头条，min/max 同时记录。
- stdout：每次预热与正式运行都做 LFZ/Python 逐字节比较（只把 `\r\n` 归一为 `\n`，避免 Windows 管道换行差异）；18/18 `ok`。
- 候选 SHA 运行前后均核为 `7088DB02…BD39`；quiet 探针 old noop **12.019 ms**（阈值 16.3071）通过；affinity 默认 mask `16777215`，未绑核。
- 环境：Windows 11 `10.0.26200`；`Intel64 Family 6 Model 183`；24 逻辑 CPU；Python 3.13.9；measurement 时 `rustc/cargo` 不在 PATH（记录为 unavailable，本轮不需要构建，候选已冻结）。
- 本报告是**描述性对照**：不把 R304 的绝对线套到 6 对基准上；总耗时与 net 值并列，避免用启动优势夸大计算性能。

## 3. 启动基线

| 项 | LFZ | Python | LFZ/Python |
|---|---:|---:|---:|
| noop median | **11.615 ms** | **52.798 ms** | **0.220（LFZ 快 4.54×）** |
| noop 运行 | 2 预热 + 7 正式 | 2 预热 + 7 正式 | — |

说明：Python noop 中位 52.80 ms，高于 2026-09-27 P6 的 42.34 ms（+24.7%）；LFZ noop 11.62 ms 与 P6 的 11.67 ms 基本一致。故本轮总耗时比值比 P6 更偏向 LFZ，net 值才是更接近“纯计算”的口径。

## 4. 逐项 18 单元（ms）

`LFZ/Python` 为总耗时中位比值；`net` = 该侧中位 − 该侧 noop 中位（下限 0）；`net ratio` = LFZ net / Python net。Python net 为 0 的单元记 `-`。

| benchmark | N | LFZ med | LFZ min-max | Python med | Python min-max | LFZ/Python | LFZ net | Python net | net ratio |
|---|---:|---:|---|---:|---|---:|---:|---:|---:|
| numeric_loop | 10000 | 14.073 | 12.886-20.080 | 49.090 | 48.514-55.020 | 0.287 | 2.458 | 0.000 | - |
| numeric_loop | 100000 | 33.931 | 31.352-39.632 | 63.529 | 58.448-74.225 | 0.534 | 22.316 | 10.732 | 2.079 |
| numeric_loop | 1000000 | 194.641 | 190.382-207.833 | 169.854 | 167.195-194.893 | 1.146 | 183.025 | 117.056 | 1.564 |
| function_calls | 10000 | 16.352 | 16.026-17.314 | 53.412 | 48.288-59.013 | 0.306 | 4.737 | 0.614 | 7.709 |
| function_calls | 100000 | 67.257 | 59.643-81.729 | 70.996 | 70.370-85.160 | 0.947 | 55.642 | 18.198 | 3.058 |
| function_calls | 1000000 | 518.598 | 506.698-548.210 | 240.878 | 238.631-261.306 | 2.153 | 506.983 | 188.080 | 2.696 |
| recursion_fib | 20 | 22.905 | 20.453-33.661 | 57.313 | 48.664-63.571 | 0.400 | 11.289 | 4.516 | 2.500 |
| recursion_fib | 24 | 79.751 | 71.544-85.345 | 62.633 | 58.203-63.304 | 1.273 | 68.136 | 9.835 | 6.928 |
| recursion_fib | 28 | 431.135 | 420.056-503.920 | 98.349 | 90.411-114.673 | 4.384 | 419.519 | 45.551 | 9.210 |
| array_builtins | 1000 | 12.371 | 11.030-23.731 | 57.122 | 53.687-60.061 | 0.217 | 0.755 | 4.325 | 0.175 |
| array_builtins | 10000 | 14.662 | 13.246-18.509 | 61.959 | 54.891-72.509 | 0.237 | 3.047 | 9.161 | 0.333 |
| array_builtins | 100000 | 50.512 | 45.936-72.248 | 81.797 | 73.897-89.081 | 0.618 | 38.896 | 28.999 | 1.341 |
| struct_ops | 5000 | 21.187 | 18.369-24.467 | 53.824 | 50.441-60.977 | 0.394 | 9.572 | 1.027 | 9.324 |
| struct_ops | 15000 | 31.871 | 27.582-32.889 | 57.099 | 54.728-63.469 | 0.558 | 20.255 | 4.302 | 4.709 |
| struct_ops | 40000 | 54.842 | 53.272-67.658 | 68.171 | 66.022-77.603 | 0.804 | 43.227 | 15.373 | 2.812 |
| string_ops | 3000 | 14.492 | 14.046-20.585 | 60.612 | 57.404-63.768 | 0.239 | 2.877 | 7.814 | 0.368 |
| string_ops | 10000 | 36.540 | 27.970-39.720 | 61.633 | 55.894-71.055 | 0.593 | 24.925 | 8.835 | 2.821 |
| string_ops | 30000 | 52.383 | 46.691-61.332 | 75.131 | 69.531-81.233 | 0.697 | 40.768 | 22.333 | 1.825 |

## 5. 分析

### 5.1 总耗时 vs net

- **总耗时**：LFZ 在 14/18 单元更快，主要因为启动 11.6 ms vs 52.8 ms。短负载（1k–10k）几乎都由启动差主导，不能据此说 LFZ 计算更快。
- **net 值**：扣除各自启动后，纯计算多数 LFZ 更慢；只有 `array_builtins 1k/10k` 与 `string_ops 3k` 的 LFZ net 更小（0.175/0.333/0.368）。`numeric_loop 10k` 的 Python net 被 clamp 到 0（Python 总 49.09 < noop 52.80），该单元 net ratio 不可用，只能看总耗时。
- 因而本报告的诚实口径是：**“短负载 LFZ 总耗时更快”成立；“纯计算 LFZ 更快”不成立**。

### 5.2 分项

- `numeric_loop`：总耗时 0.287/0.534/1.146；net 在 100k/1M 为 2.08×/1.56×。规模越大 LFZ 的相对劣势越明显，但 1M 总耗时只慢 14.6%，因为 Python 启动占比下降。
- `function_calls`：总耗时 0.306/0.947/2.153；net 7.71×/3.06×/2.70×。高频用户函数调用是 LFZ 的主要弱项之一；10k 的 net 比虽高，但绝对差只有约 4.1 ms。
- `recursion_fib`：总 0.400/1.273/4.384；net 2.50×/6.93×/9.21×。**递归是最大弱项**；fib(28) LFZ 431 ms vs Python 98 ms（总），net 419.5 vs 45.6 ms。
- `array_builtins`：总 0.217/0.237/0.618（LFZ 三档都更快）；net 0.175/0.333/1.341。原生 `map/filter/sort/reduce` 在 1k/10k 的 net 也更快，100k 才略慢；这是 LFZ 表现最好的负载。
- `struct_ops`：总 0.394/0.558/0.804（LFZ 三档总耗时更快）；net 9.32×/4.71×/2.81×。总耗时优势完全来自启动；纯 struct 写/keys/求和仍明显慢于 Python，但绝对量小（40k net 43.2 vs 15.4 ms）。
- `string_ops`：总 0.239/0.593/0.697（LFZ 三档总耗时更快）；net 0.368/2.82×/1.83×。3k 的 LFZ net 更快，10k/30k 变慢；T28/T29 的数组追加/字符串优化把历史 O(N²) 明显压低，但大规模仍慢于 Python。

### 5.3 与 P6 / T29 / T30 历史口径

| 负载 | P6 2026-09-27（lfz 0.1.0） | V2 2026-12-04（候选02） | P6/V2 绝对耗时 | 说明 |
|---|---:|---:|---:|---|
| `struct_ops 40k` | 1753.092 ms（ratio 28.80） | **54.842 ms（ratio 0.804）** | **31.97×** | T28/T29 修复后不再 O(N²) 灾难 |
| `string_ops 30k` | 1684.116 ms（ratio 31.17） | **52.383 ms（ratio 0.697）** | **32.15×** | 同上；总耗时已低于 Python |
| `array_builtins 100k` | 82.487 ms（ratio 1.199） | **50.512 ms（ratio 0.618）** | 1.63× | 原生内建改善 |
| `numeric_loop 1M` | 189.752 ms（ratio 1.240） | 194.641 ms（ratio 1.146） | 0.97× | 基本持平，V2 略慢 |
| `function_calls 1M` | 423.371 ms（ratio 1.839） | 518.598 ms（ratio 2.153） | 0.82× | V2 更慢，需 runtime 关注 |
| `recursion_fib 28` | 344.261 ms（ratio 3.870） | 431.135 ms（ratio 4.384） | 0.80× | V2 更慢，递归仍是最大弱项 |

- **P6 raw 是历史 18 单元**（`benchmarks/results/raw.json`，`lfz 0.1.0`，2026-09-27），本轮未改；上表 P6 数字逐项可复核。
- **T29**：报告仅引用启动 11.7/42.3 ms 与“中等计算 1.2–3.9×”（P6 口径），并明确“T29 后未重跑完整 Python 对照套件”。V2 本轮启动 11.62/52.80 ms；net 范围约 1.3–9.2×（递归最差）。两者**不能直接比较**：Python 启动基线、候选版本、机器状态和规模口径不同。
- **T30**：只有 CSV→JSON native 融合路径 vs Python stdlib 循环的窗口（10k/100k/1M），**没有重跑六对通用基准**；CSV 结果不能当作通用解释吞吐，也不进入本报告。
- **V2 的可比结论**：相对 P6，struct/string 的 O(N²) 灾难已消除（约 32× 改善），array 内建改善；numeric/function/fib 没有改善甚至略慢，递归/高频调用是当前主要弱项。

## 6. 诚实结论

1. **启动**：LFZ 11.62 ms vs Python 52.80 ms，LFZ 快 4.54×；短负载总耗时 LFZ 领先主要来自这里。
2. **纯计算**：扣除启动后，numeric/function/recursion/struct/string（除少数小规模）LFZ 更慢；递归 fib(28) net 9.21×、function 1M net 2.70×，是最大弱项。
3. **最佳负载**：原生 `array_builtins` 三档总耗时均更快（0.217–0.618），1k/10k 的 net 也更快；`string_ops 3k` net 也更快。
4. **相对历史**：struct/string 从 P6 的 O(N²)（28.8×/31.2×）降到总耗时 <1×（绝对耗时约 1/32）；但 numeric/function/fib 未改善，V2 反而略慢于 P6（可能含机器/Python 状态差异）。
5. **不宣称全面领先**：LFZ 的优势是启动与原生内建；劣势是树遍历求值、递归调用与按名字查链。**也不宣称全面落后**：多档总耗时 LFZ 更快。
6. 本报告是描述性对照，不改变 R304 结论；R304 仍以 `V2-performance-final.md` 的两窗结果为准（OPEN，16/19 两窗，无稳定 FAIL）。

## 7. 未覆盖与边界

- 仅 Windows 同宿主；默认 affinity、未绑核；整进程 wall，含启动/解析/IO/执行；无 RSS、无 allocator 计数。
- 仅 2 预热 + 5 正式，单窗口；未做多窗口复现（与 R304 不同，本套为描述性）。
- Python 3.13.9（Anaconda）本机；不同 Python 发行版/版本会改变启动与计算比值。
- `rustc/cargo` 在 measurement 时不在 PATH；候选已冻结，本轮不需要构建。
- 背景仍有 javaw/MinerU 等系统进程；quiet 探针 old noop 12.019 ms 通过，但未做 CPU 隔离；短任务计时可能受调度噪声影响，min/max 已给出。
- 6 对基准是原有 P6 套件，未新增负载；未测试 V2 特有语法（`;`/enum/switch/命名实参）的性能，本轮只测通用执行。

## 8. 证据与复现

| 文件 | 字节 | SHA-256 |
|---|---:|---|
| `Temp/V2/perf/v2-python/raw.json` | 37,590 | `C206BBEE050CD71BEDBE6693386EBB6D160DD8B504AE996C9F44B3592522D2D8` |
| `Temp/V2/perf/v2-python/run.log` | 6,228 | `2EB750DF8F75942C673551E1BE589C808B9BBB042F5FEB5CC948D84EFE43A19D` |
| `Temp/V2/perf/v2-python/quiet-r01.json` | 1,316 | `2BE214FFF5E44CCA4DCF8D37C0D6404D9BD9BAF54605037CBA70909C1564C665` |
| `Temp/V2/perf/v2-python/tables.md` | 2,130 | `D3FB6222C62D3BE9FBCB9214411F00799CE29D2AF54380001607FC2BF8A0B9EB` |
| `benchmarks/v2_python_scratch.py` | 8,860 | `6DCA43D91FFA22C298C372144566CA27F644D3B63EC184582F2C0CCD2E067382` |
| 历史 `benchmarks/results/raw.json`（未改） | 19,068 | `73AE01D4D86899CDCD3E3921051BCE5D715FF7724D9DF878C01539FB514037A6` |

```powershell
# quiet（输出路径必须不存在）
python -B benchmarks/t25/v2_quiet.py --output Temp/V2/perf/v2-python/quiet-r02.json --settle-seconds 5

# 六对基准（只写指定 output，不碰 benchmarks/results/raw.json）
python -B benchmarks/v2_python_scratch.py `
  --lfz Temp/V2/candidate-02/lfz.exe `
  --expected-sha 7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39 `
  --output Temp/V2/perf/v2-python/raw.json
```

## 9. 变更与边界

- 新增：`benchmarks/v2_python_scratch.py`；`Temp/V2/perf/v2-python/{raw.json,run.log,quiet-r01.json,tables.md}`；本报告。
- 修改：`docs/reports/performance.md` 顶部只追加“2026-12-04 V2 复核”节（链接本报告；T29/T30 历史原样保留）；`benchmarks/README.md` 顶部只新增 V2 行/链接，旧段与旧 raw 未改。
- 未改：`src/`、`tests/`、`docs/spec/`、需求、看板、`app/`、docs guide/skill/PPT；历史 `benchmarks/results/raw.json` 未覆盖；未提交、未委派。
- 行尾：`git -c core.whitespace=cr-at-eol diff --check` exit 0；本轮新增文件 0 CRLF、0 行尾空白、0 U+FFFD。
