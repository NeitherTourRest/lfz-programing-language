# T30 CSV→JSON 性能对照协议（准备版；未取得 LFZ 计时 GO）

状态（2026-12-03）：**仅完成输入生成和 Python stdlib oracle 自检；未启动 LFZ，未编译，未测 LFZ/Python 的正式性能窗口，未创建 `verify_results.py` 或 PASS manifest。** 本文不冒充 `T30-performance.md`，也不将旧 `string_ops`/T28/T29 数字外推为 CSV 收益。R-306 与 R-144 均待同一冻结候选的实际测量/独立复验。

## 1. 冻结任务、可复现输入与 oracle

| 项 | 固定口径 |
|---|---|
| 规模 | 分别为 **10,000 / 100,000 / 1,000,000 条数据记录**，另有一条标题；各只存一份 CSV，不为每轮复制 |
| 种子/生成 | 整数 `20261203`，行索引 `i=0..n-1`；`group=(17*i+seed)%64`；`status="paid"` 当 `(i+seed)%7<5`，否则 `"void"`，目标匹配约 5/7；`amount=((1103515245*i+12345*seed)%10001)-5000` |
| 文本/分布 | 64 个组近似均匀；0 组 `华"东,区`，1 组 `北\n区`（引号内换行），2 组 `西\u00a0区`，其它 `地区NN`；每 11 行非负金额加 `+`，每 31 行金额两侧加 NBSP；未匹配且 `i%17==0` 的金额为 `not-an-int`，用以验证先筛后解析 |
| CSV | `region,amount,status` 三列；Python stdlib `csv.writer`、`newline=""`、UTF-8 BOM 恰一次、`\n` 行终止、最少必要引号/`""` 转义；不创建空行、不故意产生非法 CSV；这些数据远低于 16MiB/记录 |
| 查询 | `{whereField:"status",equals:"paid",groupField:"region",sumField:"amount"}`，与 `csvGroupSum(config,path)` 对应；仅合法输入进入计时窗口 |
| 输出 | `jsonStringify(totals)` 的原始 UTF-8 bytes：按 UTF-8 字节键序、紧凑无空格、原样 Unicode、无尾 LF；Python `json.dumps(...,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode("utf-8")`；有效 Unicode 标量的 Python 字符序和 UTF-8 字节序相同；stdout **只**包含 JSON bytes |
| 整数 | `str::trim` 列举的 White_Space、可选单个符号、至少一个 ASCII `0..9`，必须属于 i64 区间；从 0 开始逐条 `checked_add`，任一中间溢出立即失败，不能先用 Python 无界总和再截断；不匹配行仍经 CSV/宽度校验，但不转金额 |

输入生成器 `benchmarks/t30/generate.py`，参考实现 `benchmarks/t30/reference.py` 使用标准库 `csv.DictReader(strict=True, newline="")` 和普通 `dict` 一次遍历；它**不是**故意慢的 Python 逐字节 parser。LFZ 侧拟用 native `csvGroupSum` + `jsonStringify`，Python 侧是 stdlib CSV 解码 + Python 循环聚合 + stdlib JSON 编码：比较的是**专用融合 native API 相对 stdlib 用户层循环的整任务延迟**，不代表一般 LFZ vs Python 解释吞吐，也不能从时间反证单遍内存行为。两侧不凭错误输入互为 oracle：Python `csv` 对某些格式更宽松、DictReader 对空行/重复标题有自身规则；非法输入一致性归测试工程师单独功能轨，R-142/R-143 按权威状态机判定，不拿 Python 默认解析当所有非法输入真理。

运行的**非计时**自检：

```powershell
python -B benchmarks/t30/selftest.py
# 可单独再生成同一三份（覆盖仅本目录生成的输入；不要在正式窗口执行）
python -B benchmarks/t30/generate.py
# 无尾换行的 Python oracle，示例；输出重定向只到 benchmarks/t30/results/
python -B benchmarks/t30/reference.py benchmarks/t30/results/inputs/orders-10000.csv
```

`selftest.py` 生成各规模输入到 `benchmarks/t30/results/inputs/`，用**索引公式独立于 CSV 解析**逐条构造应有合计，与 DictReader oracle 比较；还检查首 BOM、引号/换行、标题/每条列数、未匹配坏金额跳过、64 组、i64 边界/非法格式、紧凑 JSON 和 CLI stdout 逐字节一致。自检不是 LFZ 功能或计时证明。当前实际运行：`python -B benchmarks/t30/selftest.py` exit **0**，Python 3.13.9；未启动 LFZ。输入一份/规模，输出仅存 digest（正式窗须留每轮 stdout 原字节并校验）；产物如下：

| 行数 | 输入字节 | 输入 SHA-256 | paid / void / 跳过坏金额 | JSON 字节 | JSON SHA-256 |
|---:|---:|---|---|---:|---|
| 10000 | 196578 | `2d6d12d2346d3f5e1416b998c070405b7258c83dfd8dd8fec666224673badebb` | 7142 / 2858 / 168 | 1106 | `a35f9e98ae80b97d071b53ee1af4f46940262059ec4d04e93b68faf9e78b2fae` |
| 100000 | 1965709 | `5a7dd39da143480df5fd1d0bf24cf11494e9a97a4a8cc48784d861f4f748216a` | 71428 / 28572 / 1680 | 1109 | `0e604f1196234ee287c24fac6cec047bc3a9efc4d4badc1c2d9b102e8da210bd` |
| 1000000 | 19655763 | `4838160a10a644e0ca60e800c316783e5281223fa0bc06e91ae8a3ad5e4d0878` | 714286 / 285714 / 16806 | 1114 | `a7d488b120a51a3332252b000e3778c5b81caf7997a79a3fd57bcbfc8af808f3` |

输入变更、查询变更或候选源码变化都要先宣布新窗口和新基线，不静默“修正”已冻表。生成器 CLI 禁止其它规模；重复执行只会覆盖本三份输入，不触碰历史目录。

## 2. 正式测量：仅待团队另行 GO

前置：runtime 真正接完两个内置和记录声明、测试/独立功能与资源验收完成；tooling 构建并冻结实际 release 候选（显式二进制绝对路径、byte size/SHA-256、构建源码递归 manifest + Cargo.toml/Cargo.lock hashes），团队宣布**源码停写、编译停止、无并发重负载**，team-lead 另行 GO 唯一性能窗口。**本轮没有创建 LFZ driver**；未来 driver 仅调用一次 `csvGroupSum({四键配置}, argv[0])` 和 `print(jsonStringify(result))`。LFZ `print` 传输另加**恰一 LF**；冻结的**JSON payload 本身无尾 LF**，Python 计时进程使用 `reference.py INPUT --print-line` 追加恰一 LF，以确保双方**raw stdout 也逐字节相同**；两侧仅剥离一次传输 LF 后与上表无尾 LF oracle payload 对照，同时保存 raw stdout 和 payload 的 SHA。`--print-line` 仅改变传输，非聚合算法/JSON payload。若未来证明 LFZ 可用不加 LF 的标准 stdout 路径，须在正式窗**之前**经团队裁定重新冻结两侧输出方案和源 hash；不得看过计时结果后改口径或把文件写入当免费 stdout。

记录每组同一输入的 LFZ/Python 都用同一工作目录、同一文件缓存环境与相同 stdout 捕获方式；**1–2 次预热/侧/规模后 ≥7 次正式/侧/规模**，先固定规模顺序、轮次内交替 `L,P` / `P,L` 以减小顺序偏差。所有命令为显式 argv（不用 shell 管道影响计时）；记录每次命令、exit、raw stdout/stderr bytes SHA、归一 payload SHA 与按 oracle bytes 比较的结果，失败不得纳入中位数、不可静默跳过或只保留成功轮。用父进程 `time.perf_counter_ns()` 在 `Popen` 前与 `wait` 后计整进程 wall（启动、读/解析、聚合、JSON/输出、退出全部包含）；统计每个规模两侧的全部正式样本、中位数/min/max及 LFZ/Python 比率。不在冷启动与常驻模式之间偷换。

单独同命令环境做 LFZ noop / Python noop 启动样本（同 stdout 路径和加载行为要注明是否确可比），用正式轮中位数计算 `estimated_net=max(0, median(whole)-median(noop))`，**只是近似净时**，不是纯内置执行：缓存、不同 driver 导入、输出/进程创建/调度和启动占比均无法完美扣掉；当净时不稳定、≤5ms 或启动占比≥50%，只报告不可分辨，不发布纯执行吞吐。可以另加受支持的进程内多次任务重复作诊断，但须保算法/文件重读次数和内存释放等价，不能替代整进程数据。若单次超 60s，停该档并如实记录，不事后改变冻结档位后声称三档均完成。

峰值是**真实 OS 进程峰值**，不是 `tracemalloc` 或当前时刻内存：Windows 同宿主在子进程仍存活时调用 `GetProcessMemoryInfo` 的 `PeakWorkingSetSize`（Windows working-set，并非 Linux RSS）；Linux 读 `/proc/<pid>/status` 的 `VmHWM` 或进程退出后的 `resource.getrusage(RUSAGE_CHILDREN).ru_maxrss` 但后者累计所有子进程，须隔离单个新测量进程，不混算。采样线程不能仅在退出后查 PID；短进程用进程内结束前同步 marker/hold 协议并从父侧读取 OS 峰值，**marker/hold 会改变整进程 wall，计时组与内存组分别跑、命令分别标记**。Windows 先做 64MiB 页面触碰并释放的负控，证明 peak 大于即时工作集；记录 marker 时存活、OS API/单位/返回码、轮次、误差；内存测量也两侧交替、保真实原始值。32/64位进程、Python 系统内存基线与工作集口径如实附环境。不得把 CSV 分组64键的稳定内存推广到任意高基数组/任意 callback。

报告环境必须包括 OS build、CPU、物理内存、Python/解释器版本、候选二进制 SHA/bytes、环境变量与具体命令；保留每轮记录与 stdout/stderr 原始字节（小输出），输入 CSV 只留各一份。原 R-304 **仍需使用原 `benchmarks/t12` 冻结19项、双基线和旧绝对线单独复验**，不重设阈值、不用本新任务取代旧门槛，旧失败/环境不确定如实保留。

## 3. 待交付 `verify_results.py` 的精确 manifest v1 接口

**目前不存在该脚本/manifest，下面是未来验收接口，不是假 PASS。** 调用形式遵 R-306：`python -B benchmarks/t30/verify_results.py --manifest benchmarks/t30/results/manifest.json --binary <冻结release候选>`；`--binary` 必须与 manifest 的真实路径和当前字节 SHA 一致，任何缺字段/未知版本/失败输出/文件被换均 exit 非零。为防“仅重算攻击者改写的 manifest 自洽哈希”，独立验收者从**测前外部冻结回执**取得输入+oracle+driver+源码+候选的可信 SHA 清单（报告中固定上述输入/output hash，后续签收候选 hash），与 manifest 比较；普通 SHA 只能证明已绑定文件未变，不能单凭一个同目录自述 JSON 证明历史未篡改。

v1 JSON 键（无暗含默认值）：

```text
schema="t30-csv-performance-v1"
window_id: nonempty string (唯一窗口名)
status="measured"  # 仅真实成功测窗后写入；准备阶段不创建
environment: {os,os_build,cpu,ram_bytes,python_version,lfz_version,cwd,env_overrides}
sources: [{path,bytes,sha256}, ...]  # 生成器/参考/自检/正式LFZ driver/计时runner/源码递归清单/Cargo文件
candidate: {path,bytes,sha256,source_manifest_sha256}
protocol: {seed:20261203,sizes:[10000,100000,1000000],
           config:{whereField:"status",equals:"paid",groupField:"region",sumField:"amount"},
           output_transport:"print-one-lf",warmups_per_side:1|2,
           formal_per_side:integer>=7,clock:"perf_counter_ns",
           ordering:"alternating-balanced"}
cases: [{records,input:{path,bytes,sha256},
         oracle:{payload_bytes,payload_sha256},
         samples:[{round,phase:"warmup"|"formal",side:"lfz"|"python",
                   argv:[...],cwd,exit_code,wall_ns,
                   stdout:{path,bytes,sha256},stderr:{path,bytes,sha256},
                   normalized_payload_sha256,oracle_equal}],
         startup_samples:[...same sample shape with phase "startup"...],
         memory_samples:[{side,round,argv,exit_code,os_api,unit:"bytes",
                          peak_bytes,marker_seen_while_alive,raw_evidence_path,
                          raw_evidence_sha256}],
         summary:{lfz_wall_median_ns,python_wall_median_ns,
                  lfz_startup_median_ns,python_startup_median_ns,
                  lfz_estimated_net_ns,python_estimated_net_ns,
                  lfz_peak_median_bytes,python_peak_median_bytes}}]
negative_control: {os_api,unit:"bytes",touched_bytes:67108864,
                   peak_bytes,current_bytes,marker_seen_while_alive,
                   raw_evidence_path,raw_evidence_sha256}
```

验证顺序：① schema/精确3组/样本数+轮次+交替顺序与唯一文件路径/禁止 `..` 越界；② 输入与候选/每个源码及报告测前回执 SHA/大小重算，样本前后两次冻结文件核 hash；③ 从 CSV **独立按输入公式**重算 paid 数、组及 i64 中间值、oracle payload，确认 BOM/行数与规定 hash；④ 对每个真实 stdout 原始 bytes 仅按绑定的 transport 去掉**恰一个**终止 LF 或直接不处理，严格 UTF-8 解码再 JSON 解析、重编码应与 payload 完全相同，且 raw stdout/stderr hash、exit0、`oracle_equal` 均现场重算，不信 manifest 的布尔位；⑤ wall/RSS 非负与 OS 日志真实性/marker/负控核查，`statistics.median` 由样本重算和 summary 对照，拒绝漏轮/重复轮/只留成功的择优样本；⑥ candidate SHA 再次复核未在核验期间改变。无法仅凭离线 JSON 证明时间是真实的，须独立监督窗口/原始 OS 日志；`verify_results.py` 不得伪造计时或把静态 hash 正确称作性能认证。

下一步仅在团队通知候选冻结和源码停写、并收到正式测窗 GO 后制作 driver、计时 harness、verify_results.py 和 `T30-performance.md`，实际量测并交独立复算；本阶段所有数据都是 **Python oracle 准备证据**。

## 4. 准备进展（2026-12-03，仍未计时）

driver、dry-run/freeze/受保护 measure harness 与 manifest v1 验证器已落盘；候选 02 上三档输入各 1 次**正确性 dry-run** 的 payload 与冻结 oracle 逐字节一致。该 dry-run 明确不是性能数据，未生成 `status="measured"` manifest/PASS。接口、证据、限制与正式窗口 GO 条件见 [T30-performance-harness.md](./T30-performance-harness.md)。

正式窗口 `T30-CSV-20261203-04` 已按本协议完成：1 预热 + 9 正式/侧/档，三档 54 个正式样本全部 exit 0、stderr 0 B；`verify_results.py` 自检 OK。数据、失败窗口与边界见 [T30-performance.md](./T30-performance.md)。
