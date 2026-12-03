# T30 CSV→JSON 性能对照报告（候选 02；正式窗口 window-04）

> 执行者：perf-engineer ｜ 状态：**正式测量完成并通过 `verify_results.py` 自检；独立复算仍待 verifier 另行执行。**
> 范围：仅 T30 CSV→JSON 同题对照，候选 02 冻结字节。**不测试 R304，不构建，不提交，不委派，不改产品/测试/规范/需求/看板。**
> 诚实声明：LFZ 侧是 native 融合 `csvGroupSum` + `jsonStringify`；Python 侧是 stdlib `csv.DictReader` + Python 循环聚合 + stdlib `json`。本报告比较的是**整任务延迟**，不能外推为“LFZ 解释器整体比 Python 快”，也不能从时间反证通用解释吞吐或任意内存行为。

## 1. 结论摘要

候选 02（1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`）在正式窗口 `T30-CSV-20261203-04` 的三档实测：

| 记录数 | LFZ 整进程中位 | Python 整进程中位 | LFZ/Python | Python/LFZ | LFZ 近似净时 | Python 近似净时 | LFZ 峰值中位 | Python 峰值中位 |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 10,000 | 14.6320 ms | 92.1202 ms | **0.1588** | **6.296×** | 5.6919 ms | 27.0859 ms | 5.633 MiB | 16.023 MiB |
| 100,000 | 57.4826 ms | 250.5119 ms | **0.2295** | **4.358×** | 48.5529 ms | 186.4890 ms | 5.719 MiB | 15.898 MiB |
| 1,000,000 | 498.9063 ms | 1844.8235 ms | **0.2704** | **3.698×** | 489.9693 ms | 1779.6129 ms | 5.746 MiB | 15.695 MiB |

- 按整进程中位数，LFZ 在本任务上快 **6.30× / 4.36× / 3.70×**；按近似净时，快 **4.76× / 3.84× / 3.63×**（净时比 0.2101 / 0.2604 / 0.2753）。
- 三档 54 个正式样本 + 6 个预热 + 54 个启动样本**全部 exit 0、stderr 0 B**；无失败轮被纳入中位数。
- `verify_results.py` 自检 **OK**；独立 verifier 复算尚未进行，本报告不宣称独立验收通过。
- 该优势来自 native CSV 融合路径相对 Python 用户层循环，**不是通用 LFZ vs Python 解释吞吐结论**。

## 2. 方法与口径

| 项 | 固定口径 |
|---|---|
| 窗口 | `T30-CSV-20261203-04`；唯一纳入数据表的有效窗口 |
| 候选 | `Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，`E7C2CD40…CEA8194` |
| freeze | `benchmarks/t30/results/window-20261203-04/freeze.json`，3,636 B，SHA-256 `7F1B8E1EAB8D330303C028DD33B7DFE48F398A50068871DB11485F0F95E1390B` |
| manifest | `benchmarks/t30/results/window-20261203-04/run/manifest.json`，160,271 B，SHA-256 `AD9BBA51A2612567E77CF9FA4432D504D93E40485CF5F22EBC8928363BDCE16A` |
| 输入 | 10,000 / 100,000 / 1,000,000 条记录，各一份冻结 CSV；SHA 见 §3 |
| 查询 | `{whereField:"status",equals:"paid",groupField:"region",sumField:"amount"}` |
| 输出 | LFZ `print(jsonStringify(result))` 产生 payload + **恰一个 LF**；Python 用 `reference.py --print-line` 追加剧中同一 LF；两侧剥 LF 后与无尾 LF oracle 逐字节比较 |
| 轮次 | 每侧每档 **1 次预热 + 9 次正式**；轮内交替 `L,P`（奇轮）/ `P,L`（偶轮） |
| 计时 | 父进程 `time.perf_counter_ns()`，`Popen` 前到 `communicate()/wait` 后；包含解释器/进程启动、读/解析、聚合、JSON、输出、退出 |
| 启动探针 | `noop.lfz` / `noop.py`，各 9 次/档/侧；只输出一个 LF，不读 CSV；`estimated_net=max(0, median(wall)-median(noop))`，**只是近似净时** |
| 内存 | 与计时组**分开**执行；每档每侧 5 轮；Windows `GetProcessMemoryInfo.PeakWorkingSetSize`（working set，不是 Linux RSS）；要求 marker 存活；另做 64 MiB 触碰/释放负控 |
| 环境 | Windows build `10.0.26200`；CPU `Intel64 Family 6 Model 183 Stepping 1, GenuineIntel`；物理内存 16,873,545,728 B（约 15.71 GiB）；Python 3.13.9（`D:\app\ANACONDA\python.exe`）；LFZ `lfz 1.4.0`；`env_overrides={}`；cwd 为仓库根 |
| 命令 | LFZ：`[候选, "run", "benchmarks/t30/driver.lfz", "--", "<input>"]`；Python：`[python, "-B", "benchmarks/t30/reference.py", "<input>", "--print-line"]` |

所有命令为显式 argv，同一 cwd；不使用 shell 管道。每个样本的 raw stdout/stderr、exit、wall 与 hash 均落盘；任何失败样本不进入中位数，也不择优保留。

## 3. 基准、输入与 oracle

driver（151 B，SHA-256 `3377FBB7…2A8E`）：

```lfz
#42
let result = csvGroupSum({whereField: "status", equals: "paid", groupField: "region", sumField: "amount"}, argv()[0])
print(jsonStringify(result))
```

| 文件/输入 | 字节 | SHA-256 | oracle payload |
|---|---:|---|---:|
| `benchmarks/t30/driver.lfz` | 151 | `3377FBB74138106EF88067C993E31EAA85E27CEDCA1F9293B576261E79982A8E` | — |
| `benchmarks/t30/reference.py` | 3,018 | `0F94BE2A64D761938DE0B9A78BAE6B2D284A74342590D9028D14B1589E626C1E` | — |
| `orders-10000.csv` | 196,578 | `2D6D12D2346D3F5E1416B998C070405B7258C83DFD8DD8FEC666224673BADEBB` | 1,106 B，`A35F9E98…B2FAE` |
| `orders-100000.csv` | 1,965,709 | `5A7DD39DA143480DF5FD1D0BF24CF11494E9A97A4A8CC48784D861F4F748216A` | 1,109 B，`0E604F11…D210BD` |
| `orders-1000000.csv` | 19,655,763 | `4838160A10A644E0CA60E800C316783E5281223FA0BC06E91AE8A3AD5E4D0878` | 1,114 B，`A7D488B1…808F3` |

`verify_results.py` 独立重算：从 CSV 按行公式逐行重算 paid/void/跳过金额、64 组、i64 中间值；检查恰一个 BOM、标题、记录数；三档均通过。原始证据在 `benchmarks/t30/results/window-20261203-04/run/`（261 个文件，242,816 B），每档目录含 raw `stdout.bin`/`stderr.bin`、内存证据 JSON 与 manifest 引用；自检输出另存 `verify-selfcheck.txt`。

## 4. 数据表

### 4.1 整进程 wall、启动与峰值（中位 / min–max）

| 记录数 | 侧 | 正式样本 | wall 中位 | wall min | wall max | 启动中位 | 启动 min–max | 近似净时 | 峰值中位 | 峰值 min–max |
|---:|---|---:|---:|---:|---:|---:|---|---:|---:|---|
| 10,000 | LFZ | 9 | 14.6320 ms | 13.9092 | 15.0055 | 8.9401 ms | 8.3289–10.9427 | 5.6919 ms | 5.633 MiB | 5.625–5.973 |
| 10,000 | Python | 9 | 92.1202 ms | 90.4867 | 93.7219 | 65.0343 ms | 63.0381–66.4056 | 27.0859 ms | 16.023 MiB | 15.949–16.035 |
| 100,000 | LFZ | 9 | 57.4826 ms | 56.7824 | 60.0738 | 8.9297 ms | 8.3986–10.3915 | 48.5529 ms | 5.719 MiB | 5.621–5.965 |
| 100,000 | Python | 9 | 250.5119 ms | 246.8911 | 255.4352 | 64.0229 ms | 63.2883–66.7738 | 186.4890 ms | 15.898 MiB | 15.738–15.953 |
| 1,000,000 | LFZ | 9 | 498.9063 ms | 488.0066 | 504.9084 | 8.9370 ms | 8.4819–9.5454 | 489.9693 ms | 5.746 MiB | 5.617–5.969 |
| 1,000,000 | Python | 9 | 1844.8235 ms | 1796.6843 | 1879.0098 | 65.2106 ms | 63.3698–66.7352 | 1779.6129 ms | 15.695 MiB | 15.574–16.012 |

### 4.2 比率

| 记录数 | LFZ/Python 中位 wall | Python/LFZ 中位 wall | LFZ/Python 近似净时 | 启动占比 LFZ | 启动占比 Python |
|---:|---:|---:|---:|---:|---:|
| 10,000 | 0.1588 | 6.296× | 0.2101 | 61.1% | 70.6% |
| 100,000 | 0.2295 | 4.358× | 0.2604 | 15.5% | 25.6% |
| 1,000,000 | 0.2704 | 3.698× | 0.2753 | 1.8% | 3.5% |

### 4.3 样本完整性

- 计时：54 个正式（3 档 × 2 侧 × 9）+ 6 个预热（3 × 2 × 1）；启动：54 个（3 × 2 × 9）；内存：30 个（3 × 2 × 5）。
- 全部 114 个计时/启动样本 **exit 0**；全部 **stderr 0 B**；无失败轮。
- 内存样本全部 `marker_seen_while_alive=true`、`peak_bytes` 非空；负控 `touched=67,108,864 B`，`peak=79,892,480 B`，`current=12,394,496 B`，`peak>current` 成立，marker 存活。
- 说明：LFZ 10k 短进程的部分内存样本在最后一次存活读取时 `current==peak`（5 个中 1 个 `peak>current`）；这是短进程采样时序，不是伪造。峰值来自 OS 的 `PeakWorkingSetSize`，负控证明采样器能区分“历史峰值”和“即时工作集”。本报告不使用 `peak==current` 的样本推导任何“峰值高于当前”的结论。

## 5. 结论与分析

### 5.1 规模趋势

- LFZ 近似净时：5.6919 → 48.5529 → 489.9693 ms；Python：27.0859 → 186.4890 → 1779.6129 ms。
- 从 10k 到 100k，LFZ 每记录增量约 **0.476 µs**，Python 约 **1.760 µs**；从 100k 到 1M，LFZ 约 **0.490 µs/记录**，Python 约 **1.771 µs/记录**。LFZ 的每记录成本在 100k 后基本稳定，**没有随规模恶化的证据**。
- LFZ/Python 中位 wall 从 0.1588 升到 0.2704，是因为启动开销被摊薄后，比较逐渐接近每记录增量比（约 0.275）；这是**启动占比变化**，不是 LFZ 随规模变慢。10k 时 LFZ 启动占比 61.1%，1M 时仅 1.8%。

### 5.2 为什么 LFZ 在本任务上更快

LFZ 侧调用一次 native `csvGroupSum`，在原生 reader 内完成 CSV 状态机、where 筛选、金额解析、分组 `checked_add`，再由 `jsonStringify` 输出；Python 侧是 `csv.DictReader` 逐行产生 dict、Python 层比较/转换/累加、再 `json.dumps`。因此本窗口的差距主要反映**专用融合 native API 相对 stdlib 用户层循环**的整任务差异，不能解释为“LFZ 解释器整体吞吐优于 CPython”。同一份数据若改用 LFZ 手写 `csvRead` + 循环 + `int()`，结论可能不同；本窗口未测该写法。

### 5.3 内存

- LFZ 峰值中位约 **5.63–5.75 MiB**，在 10k→1M（输入增长 100×）几乎不变；与 `csvGroupSum` 不保留历史行、只保留标题/当前记录/分组键与合计的行为一致。
- Python 峰值中位约 **15.70–16.02 MiB**，主要来自解释器、`DictReader`/dict 与对象开销；同样随规模基本稳定。
- **边界**：本数据只有 64 个不同分组，不能推广为“任意高基数组/任意 callback 恒定内存”。若要声明高基数行为，需另设输入另开窗口。

## 6. 瓶颈分析与优化建议（给 runtime-dev，仅建议，本任务未改代码）

1. **没有发现每记录性能退化**：两段规模区间的 LFZ 每记录成本约 0.48–0.49 µs，近似线性；当前窗口没有支持“必须优化 CSV 主循环”的证据。若要做优化，应先另立单变量诊断，不基于本窗口的整任务数据直接改实现。
2. **小任务的主要成本是启动**：10k 时 LFZ 启动中位 8.94 ms，占整进程 wall 61.1%，而 net 只有 5.69 ms。若目标是降低 10k 级延迟，优先分析 CLI/loader/interpreter 启动路径，而不是 CSV 聚合本身；但当前 LFZ 启动已明显低于 Python（约 8.9 ms vs 65 ms），不要为追小收益引入语义风险。
3. **大任务**：1M 时启动占比仅 1.8%，LFZ 净时 489.97 ms；若要继续提高 CSV 吞吐，需对 native reader 的逐字节状态机、字段解码和 JSON 编码做分段诊断。本窗口没有拆分这些阶段，不能把总时间归因到某一段。
4. **内存**：当前 64 组下 LFZ 峰值稳定约 5.7 MiB；不要据此承诺高基数组/任意 callback 的恒定内存。若产品需要高基数保证，先补相应输入与资源测试。
5. **不要用本窗口关闭 R304**：R304 有原冻结 19 项、双基线和旧绝对线，须按原协议另窗复验；本窗口的 CSV 结果不能替代。

## 7. 验证状态与失败窗口（如实披露）

### 7.1 最终窗口自检

```text
verify: OK  window=T30-CSV-20261203-04  candidate=e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194
  records=10000 lfz_median_ns=14632000 python_median_ns=92120200 ratio=0.1588
  records=100000 lfz_median_ns=57482600 python_median_ns=250511900 ratio=0.2295
  records=1000000 lfz_median_ns=498906300 python_median_ns=1844823500 ratio=0.2704
```

这是作者自检，**不是独立验收**。最终独立复算由 verifier 另做；离线 manifest 也不能自证时钟真实，需独立见证者保存 freeze 回执与原始 OS 证据。

### 7.2 被中止的窗口（全部原始证据保留，未用于本报告数据）

| 窗口 | freeze SHA | 结果 | 中止原因 |
|---|---|---|---|
| `window-20261203-01` | `A2A07BCB…99E8` | measure exit 1，无 manifest | `noop.py` 文本模式把 LF 转成 CRLF，Python 启动探针不匹配；修正为 `sys.stdout.buffer` 后重开 |
| `window-20261203-02` | `E7122EB1…4A90` | measure exit 0，manifest 生成；自检 FAIL | 验证器未兼容候选源码 manifest 的 UTF-8 BOM；修复后验证器自哈希变化，不能验证旧窗口 |
| `window-20261203-03` | `D8392438…DC07` | measure exit 0，manifest 生成；自检 FAIL | 验证器对 source-manifest 大写 SHA 做大小写敏感比较；修复后再次因自哈希变化失效 |
| `window-20261203-04` | `7F1B8E1E…390B` | measure exit 0；`verify: OK` | **唯一纳入数据表的有效窗口** |

- window-01/02/03 的样本没有被挑选、拼接或重标为 window-04；window-04 是独立完整窗口。
- 该过程暴露并修复的是**测量工具**（启动探针换行、验证器 BOM/大小写），不是产品/候选；候选 SHA 在所有窗口前后均为 `E7C2CD40…CEA8194`。

## 8. 复现命令

```powershell
$cand = 'Temp/T30/functional-candidate-02/lfz.exe'

# 1) 生成正式 freeze（全部文件停写后；本报告使用 window-04）
python -B benchmarks/t30/harness.py freeze `
  --binary $cand --freeze-mode formal --warmups 1 --formal-samples 9 `
  --out benchmarks/t30/results/window-20261203-04/freeze.json

# 2) 正式测量（需 team-lead GO；--allow-formal-window 为显式开关）
python -B benchmarks/t30/harness.py measure `
  --binary $cand `
  --freeze benchmarks/t30/results/window-20261203-04/freeze.json `
  --window-id T30-CSV-20261203-04 --warmups 1 --formal-samples 9 `
  --memory-rounds 5 --allow-formal-window `
  --out benchmarks/t30/results/window-20261203-04/run

# 3) 自检
python -B benchmarks/t30/verify_results.py `
  --manifest benchmarks/t30/results/window-20261203-04/run/manifest.json `
  --binary $cand `
  --freeze benchmarks/t30/results/window-20261203-04/freeze.json
```

## 9. 边界与未覆盖

- 仅 Windows 同宿主；峰值是 Windows working set，不是 Linux RSS，也未在 Linux/macOS 验证。
- 只测合法 CSV 的整任务延迟；非法输入一致性归功能测试，不用 Python `csv` 宽松行为当 oracle。
- 只有 64 个分组；高基数组/任意 callback 内存未测。
- 只覆盖 native 融合写法；未测 LFZ 手写 `csvRead`+循环、未测不同并发/文件缓存状态、未测网络盘。
- 未测 R304；未构建、未提交、未改 `src/tests/spec/需求/看板`；未覆盖历史证据。
- 结论限本候选、本机器、本窗口；换候选/机器/输入/工具版本须重新 freeze 并宣布新窗口。
- R304 原协议为**另一独立窗口**，其结果见 [T30-R304-revalidation.md](./T30-R304-revalidation.md)；本文 CSV 数据不替代 R304。
