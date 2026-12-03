# T30 CSV→JSON 性能对照 Harness 准备（正确性 dry-run；未计时、无 measured manifest）

> 后续更新（2026-12-03）：正式 window-04 开窗前修复了启动探针换行、负控 marker 与验证器 BOM/大小写；`noop.py`、`harness.py`、`verify_results.py` 的最终字节已变化。**§1 的哈希是准备时快照**；正式窗口最终绑定、数据与失败窗口见 [T30-performance.md](./T30-performance.md) 及其 `window-20261203-04/freeze.json`。

状态（2026-12-03）：**准备完成，正式性能窗口未启动。**
本文件记录候选 02 上 driver、计时/冻结 harness、manifest v1 验证器的准备情况，以及三档输入各 1 次**正确性 dry-run** 的真实证据。本文**不含任何 LFZ/Python 时间、比值、PASS manifest 或性能结论**；dry-run 不是性能结果，不能用于评分项 3 的数据表。正式测量须等 team-lead 另行 GO（见 §6）。

- 执行者：perf-engineer
- 候选：`Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`
- 未改 `src/`、`tests/`、`docs/spec/`、需求、看板；未构建、未提交、未委派。
- 正式计时窗口：**未启动**；`benchmarks/t30/results/` 下没有 `manifest.json`（`status="measured"`）或任何 PASS 文件。

## 1. 交付物与冻结字节

| 文件 | 字节 | SHA-256 | 作用 |
|---|---:|---|---|
| `benchmarks/t30/driver.lfz` | 151 | `3377fbb74138106ef88067c993e31eaa85e27cedca1f9293b576261e79982a8e` | 唯一 LFZ 任务入口：一次 `csvGroupSum` + 一次 `print(jsonStringify(...))` |
| `benchmarks/t30/noop.lfz` | 14 | `ed788e6f045da96fcd03a2a46e7c8c8b9128224a207e23a6a4e8f2679f9bf1cc` | 启动探针（只输出一个 LF），不读 CSV |
| `benchmarks/t30/noop.py` | 287 | `3ddd4f240c2b2025789245e64abc5f057868fb24a9d5e093841278267b9ee8ce` | Python 启动探针（导入与参考实现相同模块，只输出一个 LF） |
| `benchmarks/t30/harness.py` | 30,591 | `05fe0285ce2111a09e69fe4668a4541d34c410f9159d180be0824ff7319709d4` | dry-run / freeze / 受保护 formal measure |
| `benchmarks/t30/verify_results.py` | 33,754 | `587d18dc7beef58c9227df1b464a58d5794964ffdf0f37c0984c17853824fa83` | manifest v1 验证器（§3 顺序） |
| `benchmarks/t30/results/dry-run/dryrun.json` | — | `aa1864cfe8f29e44bde5ed178329f04960e6d72a89bb2b267889f89b99ef4f67` | dry-run 汇总证据 |
| `benchmarks/t30/results/dry-run/freeze-dryrun.json` | 3,637 | `1fbd5f98e1a3ea58f051dbc2fa56d743390003d41ae842c6a5f7448c132dc8c4` | **dry-run 绑定**（不是正式 freeze） |
| `benchmarks/t30/results/dry-run/independent-check.txt` | — | `f3e652c198fbd56a38dcc15a7574902423d079291c814093a55cb04ece9e8a07` | 独立复核输出 |

driver 内容（完整）：

```lfz
#42
let result = csvGroupSum({whereField: "status", equals: "paid", groupField: "region", sumField: "amount"}, argv()[0])
print(jsonStringify(result))
```

driver 内不做其它工作。`& $cand check benchmarks/t30/driver.lfz` 实测 **exit 0**（非执行检查，不读 CSV）。Python 侧 `python -B -m py_compile benchmarks/t30/harness.py benchmarks/t30/verify_results.py benchmarks/t30/noop.py` 实测 **exit 0**。

## 2. 本 dry-run 绑定的冻结清单

`freeze-dryrun.json` 同时绑定候选、三档输入/oracle、driver、harness/verify/生成器/参考/自检、noop 和候选源码 manifest：

| 项 | 值 |
|---|---|
| 候选 | `Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，`e7c2cd40…cea8194` |
| 候选源码 manifest | `Temp/T30/functional-candidate-02/source-manifest.json`，6,949 B，`603c2ec5a66473e59733a8f2e7f97e49bf42d0e7fe3a606ca0a743d07c539fc9`（28 文件，报告 §2.2） |
| 协议 | seed `20261203`；sizes `[10000,100000,1000000]`；四键 config；`output_transport="print-one-lf"`；warmup 1/侧；formal 7/侧；`perf_counter_ns`；`alternating-balanced` |
| 10000 | 输入 196,578 B `2d6d12d2…3badebb`；payload 1,106 B `a35f9e98…b2fae` |
| 100000 | 输入 1,965,709 B `5a7dd39d…48216a`；payload 1,109 B `0e604f11…d210bd` |
| 1000000 | 输入 19,655,763 B `4838160a…d0878`；payload 1,114 B `a7d488b1…808f3` |

`freeze-dryrun.json` 的 `mode` 明确为 `"dry-run"`。它不能当作正式测前回执；正式窗口必须在全部文件停写后重新生成 `mode="formal"` 的 freeze，并由 team-lead/独立见证者在窗口外记录其 SHA。

## 3. dry-run 实测（每档仅 1 次；非计时）

命令（仓库根目录，PowerShell）：

```powershell
python -B benchmarks/t30/harness.py dry-run `
  --binary Temp/T30/functional-candidate-02/lfz.exe `
  --out benchmarks/t30/results/dry-run
```

实测 `exit 0`；三档各执行 1 次，**没有预热/多轮/计时**（另有 `lfz check` 与一次 `lfz --version` 环境读取，均不读 CSV）：

| 记录数 | exit | raw stdout | stderr | 剥离恰一 LF 后 payload | 与 oracle |
|---:|---:|---:|---:|---|---|
| 10,000 | 0 | 1,107 B，`a1279887…e94ba40` | 0 B，`e3b0c442…b855` | 1,106 B，`a35f9e98…b2fae` | 逐字节相同 |
| 100,000 | 0 | 1,110 B，`8d42772b…649826` | 0 B（同上空 SHA） | 1,109 B，`0e604f11…d210bd` | 逐字节相同 |
| 1,000,000 | 0 | 1,115 B，`5f2f68f7…54567` | 0 B（同上空 SHA） | 1,114 B，`a7d488b1…808f3` | 逐字节相同 |

每个 payload 的 SHA-256 与 `T30-performance-plan.md` 的冻结值一致。命令、exit、stdout/stderr 路径与哈希、payload 路径与哈希均保存在 `dryrun.json`；原始 `stdout.bin`/`stderr.bin`/`payload.bin` 按档保存在 `benchmarks/t30/results/dry-run/orders-<N>/`。

独立复核（不调用 harness 的判定函数；直接读原始字节并重跑 Python 参考）：

```text
orders-10000: raw_stdout=1107B payload=1106B tail=b'76}\n' payload_sha256=a35f...fae oracle_bytes_equal=True PASS=True
orders-100000: raw_stdout=1110B payload=1109B tail=b'05}\n' payload_sha256=0e60...0bd oracle_bytes_equal=True PASS=True
orders-1000000: raw_stdout=1115B payload=1114B tail=b'49}\n' payload_sha256=a7d4...8f3 oracle_bytes_equal=True PASS=True
```

完整输出见 `independent-check.txt`。候选 SHA 在 dry-run 前后一致（`dryrun.json` 的 `sha256_before`=`sha256_after`=`e7c2cd40…cea8194`），没有把 dry-run 写成成功性能样本：`mode="dry-run"`、`formal_window=false`、`not_a_performance_measurement=true`、`timing="not_measured"`；无 `status="measured"` 字段。

## 4. driver 已检查的限制（如实记录）

| 检查项 | 实测/结论 |
|---|---|
| 文件前导 | driver 第一行恰为 `#42`；`lfz check` exit 0 |
| `print` 输出目标 | 正常模式写 **stdout**；实测 stdout 只含 JSON payload + **恰一个 LF**，无 CR、无额外日志 |
| Windows 管道换行 | 未出现 `\r\n`：三档 raw tail 均为 `}<0x0A>`，`raw == payload + b"\n"`；因此冻结的 `print-one-lf` 传输成立 |
| `argv` | `argv()[0]` 收到 harness 传入的路径字符串本身；harness 同时设 `cwd=仓库根` 并传仓库相对路径，执行成功 |
| 路径基准 | CSV 路径相对**进程 CWD**（不是脚本目录）；dry-run 以仓库根为 CWD，三档均成功。正式窗口须保持同一 CWD/同一 argv 字符串 |
| `--json` | **未使用**。按规范 `--json` 下 `print` 走 stderr、stdout 只留状态 JSON；那会破坏本协议的 stdout 传输，故 harness 明确不传 `--json` |
| 其它工作 | driver 只有一次 `csvGroupSum` 与一次 `print`；无 `writeFile`、无额外 IO、无循环 |
| 无参数调用 | 未测；`argv()[0]` 缺参数会失败。harness 每条样本都显式传输入路径 |
| Unicode/NBSP/引号换行 | payload 含 `华\"东,区`、`北\n区`、`西\u00a0区` 的 JSON 转义；与 Python oracle 逐字节相同，证明 UTF-8 传输未被控制台代码页改写 |

未发现需要改 CLI/产品的阻塞。若正式窗口改为绝对路径 argv，需重新宣布协议并生成新 freeze，不能看过计时结果再改。

## 5. Harness 与 manifest v1 接口

### 5.1 命令

```powershell
# 1) 正确性 dry-run（本次已做；非计时，不生成 manifest）
python -B benchmarks/t30/harness.py dry-run `
  --binary Temp/T30/functional-candidate-02/lfz.exe `
  --out benchmarks/t30/results/dry-run

# 2) 正式窗口前绑定（全部文件停写后；非计时）
python -B benchmarks/t30/harness.py freeze `
  --binary Temp/T30/functional-candidate-02/lfz.exe `
  --freeze-mode formal --warmups 1 --formal-samples 7 `
  --out benchmarks/t30/results/<window>/freeze.json

# 3) 正式测量（只有 team-lead GO 后才可执行；缺 --allow-formal-window 会拒绝）
python -B benchmarks/t30/harness.py measure `
  --binary Temp/T30/functional-candidate-02/lfz.exe `
  --freeze benchmarks/t30/results/<window>/freeze.json `
  --window-id <unique-window-id> --warmups 1 --formal-samples 7 `
  --allow-formal-window --out benchmarks/t30/results/<window>

# 4) 独立验证（正式窗口后）
python -B benchmarks/t30/verify_results.py `
  --manifest benchmarks/t30/results/<window>/manifest.json `
  --binary Temp/T30/functional-candidate-02/lfz.exe `
  --freeze benchmarks/t30/results/<window>/freeze.json
```

已实测的**负向保护**：

- `harness.py measure` 不带 `--allow-formal-window` → exit 1，输出 `refusing formal measurement: team-lead GO has not been supplied`，且不创建输出目录。
- 带 `--allow-formal-window` 但 freeze 为 `mode="dry-run"` → exit 1，输出 `measurement requires a formal freeze (not dry-run)`，且不创建输出目录。
- `verify_results.py` 指向 dry-run 结果 → exit 1，`manifest keys differ`（拒绝把 dry-run 当 measured manifest）。

### 5.2 正式 measure 的记录口径

- 每档每侧 1 次预热 + ≥7 次正式；轮次内交替 `L,P` / `P,L`（奇数轮 L 先、偶数轮 P 先），manifest 样本数组按真实执行顺序写入。
- 用父进程 `time.perf_counter_ns()` 在 `Popen` 前到 `wait` 后计整进程 wall（含启动、读/解析、聚合、JSON、退出）。
- 两侧命令固定为显式 argv：
  - LFZ：`[候选, "run", "benchmarks/t30/driver.lfz", "--", "<input>"]`
  - Python：`[sys.executable, "-B", "benchmarks/t30/reference.py", "<input>", "--print-line"]`
- 每样本保存 raw stdout/stderr 原始字节、字节数、SHA-256、exit code、wall_ns；统一剥**恰一个**传输 LF 后与冻结 payload 比对，并重新 JSON 解析/紧凑重编码比对。
- 启动探针同 stdout 路径分别跑 LFZ noop / Python noop；`estimated_net=max(0, median(wall)-median(noop))` 只作近似。
- 内存峰值用 Windows `GetProcessMemoryInfo` 的 `PeakWorkingSetSize`（工作集，非 Linux RSS）；正式窗口另做 64 MiB 触碰/释放负控，要求 marker 存活时被观察且 peak > current。**该内存采样路径本次未实跑**（不额外执行候选），属于正式窗口必须现场验证的项；若观察不到存活样本，harness 会判失败而不是填假数。
- 任何失败样本记录后不纳入中位数；有失败则写 `measurement-failed.json` 并 exit 1，不写 `status="measured"` manifest。

### 5.3 manifest v1 与验证顺序

manifest 严格使用 `T30-performance-plan.md` §3 的 `t30-csv-performance-v1` 键集（无默认值）：`schema/window_id/status/environment/sources/candidate/protocol/cases/negative_control`；每个 case 含 `input/oracle/samples/startup_samples/memory_samples/summary`。`verify_results.py` 顺序：

1. **schema/结构**：精确 3 档、样本数/轮次连续、正式样本按交替顺序、路径唯一、禁止绝对路径与 `..`、`status` 必须是 `measured`。
2. **绑定重算**：候选、每个 source、候选源码 manifest 的 28 个文件、三档输入、样本 stdout/stderr/内存证据逐字节重算 SHA；与外部 `freeze.json` 比较；验证末尾再次检查候选/输入未变。
3. **独立 oracle**：从 CSV 按输入公式（`generate.row`/`parse_i64`）逐行重算 paid/void/跳过、64 组、i64 中间值；检查恰一个 BOM、标题、记录数；重编码 payload 必须等于 manifest oracle 与冻结 SHA。
4. **样本现场重算**：不信 manifest 的 `oracle_equal`；对每个 raw stdout 仅剥一个 LF（CRLF 直接失败），严格 UTF-8 解码、JSON 解析、紧凑重编码，必须等于 oracle；raw stdout/stderr 字节与 SHA、exit 0 均现场核对。
5. **统计与内存**：用样本重算 wall/startup/peak 中位数、`estimated_net`，与 summary 对照；拒绝缺轮/重复轮/只留成功样本；检查负控 `touched=67108864`、`peak > current`、marker 存活、证据 SHA。
6. **收尾**：再次核对候选 SHA 与输入 SHA 未在核验期间改变。

诚实边界：离线 JSON 无法证明时钟真实；正式窗口必须有独立见证者保存外部 freeze 回执与原始 OS 证据。验证器只证明“绑定字节/记录/样本内部一致”，不把静态哈希正确称作性能认证。

## 6. 正式窗口 GO 条件（未满足前不得开窗）

1. **源码停写、编译停止**；候选 02 保持冻结字节 `E7C2CD40…CEA8194`（源码再改必须建 03，不能在本窗口混用）。
2. **无并发重负载**：docs/ai 轻任务结束；不并行构建、Rust 测试、其它 LFZ 多轮测量或应用验证。R304 原协议**另窗**复验，不混入本窗口。
3. **全部输入/oracle/driver/noop/harness/verify/源码 manifest 冻结**：用 `freeze --freeze-mode formal` 生成并核对；之后任何文件改动（包括 harness 自身）都会使 freeze 失效。
4. **team-lead 明确 GO**；harness 还要求 `--allow-formal-window` 与唯一 `--window-id`，防止误启动。
5. **独立见证**：外部记录 freeze SHA、机器/OS/Python/候选环境、原始 OS 证据；正式窗口后由独立 verifier 跑 `verify_results.py`。
6. **正式窗口必须先验证内存采样**（负控 + marker 存活）；本次未实跑该项，不得在正式窗口中跳过或填占位值。
7. 若任一轮失败或单轮超 60 秒：按计划停该档、保留失败、如实报告；不事后改档位或只看成功轮。

## 7. 当前未完成 / 未覆盖（如实披露）

- **没有正式计时**：无预热/多轮/中位数/启动/净时/RSS 数据；本文所有字节数都不是性能数据。
- **没有 measured manifest / PASS**：`verify_results.py` 的完整成功路径尚未用真实窗口 manifest 跑过；本次只验证了拒绝 dry-run 和内存中篡改样本被拒。另用**内存合成结构**做了 schema 正例与缺 `negative_control`/`status="dry-run"`/缺样本三个负例，均按预期拒绝；合成结构未落盘，不生成 measured 文件。
- **内存采样未实跑**：ctypes `GetProcessMemoryInfo` 轮询代码已写，但未在候选进程上执行；正式窗口必须用 64 MiB 负控证明可用。
- **独立见证/外部 freeze 回执未建立**；正式窗口才产生。
- **R304 未测**：属于另一任务窗口，本文不涉及。
- 仅 Windows；未在 Linux/macOS 验证。

## 8. 复现命令（只读复核 dry-run）

```powershell
$cand = 'Temp/T30/functional-candidate-02/lfz.exe'
$sha  = 'e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194'
(Get-FileHash -Algorithm SHA256 $cand).Hash.ToLower() -eq $sha

# 重新做三档各 1 次的非计时 dry-run（会拒绝覆盖已有目录；先换 --out）
python -B benchmarks/t30/harness.py dry-run --binary $cand --out benchmarks/t30/results/dry-run-recheck

# 独立读回原始字节（不启动 LFZ）
Get-Content benchmarks/t30/results/dry-run/independent-check.txt
```

正式窗口开始前，不得把上述 dry-run 命令改成多轮/计时并对外称“已测性能”；正式测量只能走 §5.1 的 `freeze` + `measure` + `verify_results.py`。
