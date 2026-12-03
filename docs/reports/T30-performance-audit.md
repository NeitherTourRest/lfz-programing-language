# T30 CSV→JSON 性能窗口 `T30-CSV-20261203-04` 独立复算审计

> 审计者：verifier（独立，只验证不修复）｜日期：2026-12-03
> 对象：`docs/reports/T30-performance.md` 及其绑定的 `benchmarks/t30/results/window-20261203-04/` 原始工件。
> 方式：**不复用** `harness.py` / `verify_results.py` 的判定函数，另写独立脚本
> `Temp/T30-audit-04/audit.py`（一次性 Temp 工件）从 manifest 原始样本与输入 CSV 重算。
> 未重跑正式计时、未开新窗口、未改 `benchmarks/` `src/` `tests/` `docs/spec/` 需求/看板。

## 0. 结论

**GO（限“数据完整性 / 统计复算 / oracle 一致 / 样本完整 / 内存证据与报告一致”）。**

- 报告三档全部统计量、比率、净时、启动占比、峰值中位数与 min–max 由我从原始样本**独立重算，逐项与报告表一致**（0 处数值不符）。
- 54 正式 + 6 预热 + 54 启动共 114 个进程样本**全部 exit 0、stderr 0 B、raw stdout 仅多一个 LF 后与“我从 CSV 独立重算的 oracle”逐字节相同**；30 个内存样本全部 marker 存活；负控 `touched=64 MiB`、`peak>current`。
- 失败窗口 01–03 **未被 window-04 引用或混入**；window-04 为独立完整窗口。
- 报告口径诚实：明确 native `csvGroupSum`+`jsonStringify` vs Python stdlib 循环，未冒充通用解释吞吐；未混入 R304；明确“作者自检≠独立验收”，未冒称 verifier。
- 唯一非阻塞观察（低危，见 §8）：`peak==current` 的披露只具体列了 10k，实际 100k/1M 的 LFZ 也各有 3/5 相等；不影响“峰值为 OS `PeakWorkingSetSize`”的口径，建议补全措辞。
- 固有限制（报告已自行披露，非缺陷）：离线 manifest 不能自证时钟真实，本窗口无外部独立见证者；本 GO 只覆盖“绑定字节/记录/样本内部一致性 + 独立复算”，不把它升级为“时钟真实性认证”。

## 1. 绑定与哈希（候选 / freeze / manifest / 输入 / driver / 源码 / 工具）

命令：`Get-FileHash -Algorithm SHA256`；`python audit.py`（读取 28 项 source-manifest）。

| 对象 | 实测字节 | 实测 SHA-256 | 与 freeze/报告 |
|---|---:|---|---|
| `Temp/T30/functional-candidate-02/lfz.exe` | 1,209,344 | `e7c2cd40…cea8194` | 一致（报告 §1/§2） |
| `freeze.json` | 3,636 | `7f1b8e1e…e1390b` | 一致（报告 §2） |
| `run/manifest.json` | 160,271 | `ad9bba51…ce16a` | 一致（报告 §2） |
| `driver.lfz` | 151 | `3377fbb7…982a8e` | 一致（报告 §3） |
| `orders-10000.csv` | 196,578 | `2d6d12d2…badebb` | 一致 |
| `orders-100000.csv` | 1,965,709 | `5a7dd39d…48216a` | 一致 |
| `orders-1000000.csv` | 19,655,763 | `4838160a…d0878` | 一致 |
| `harness.py` | 30,651 | `196f5861…6e7bb2` | = freeze §sources |
| `verify_results.py` | 33,766 | `d287f7e1…f236d8` | = freeze §sources |
| `noop.py` | 445 | `49aac767…a463ba` | = freeze §sources |
| `source-manifest.json` | 6,949 | `603c2ec5…539fc9` | = freeze/candidate |

- freeze 的 `mode="formal"`、`created_utc=2026-12-03T14:51:09Z`；候选 SHA 在 freeze、manifest、`verify-selfcheck.txt` 三处一致。
- **候选源码 28 项**：`audit.py` 逐项重算当前 `Cargo.lock/Cargo.toml/src/**` 的字节数与 SHA，`entries=28 mismatches=0` —— 即候选 02 与当前源码字节一致，候选未被换。
- 报告 `T30-performance-harness.md` §1 记录的 `harness/verify/noop` 哈希是“准备时快照”，与最终窗口不同；该文首段已声明“最终字节已变化，以 window-04 freeze 为准”。实核最终 freeze 绑定的是现存文件，**不是缺陷**。

## 2. 样本完整性（真实计数；澄清“56”）

从 manifest 解析（`audit.py` 输出）：

```
[COUNTS] formal=54 warmup=6 startup=54 mem=30
[STREAMS] 114/114 streams exit0+err0+raw==payload+LF
```

- **真实正式样本 = 54（3 档 × 2 侧 × 9）**，另 6 预热、54 启动、30 内存。**不存在“56 正式”**；任务中“56/56?”按真实取 54 —— 与报告 §1/§4.3 的“54 正式 + 6 预热 + 54 启动”完全一致。
- 每档每侧正式轮次 `round ∈ {1..9}` 连续、无缺轮、无重复轮；`samples` 的正式执行顺序逐轮交替（奇轮 `L,P`、偶轮 `P,L`），`alternating-order-ok=True`。
- 原始文件路径唯一（无重复覆盖），run 目录共 **261 文件 / 242,816 B**，与报告 §3 完全一致；目录中无“被丢弃的失败样本”残留（因此不存在偷偷择优后丢弃失败样本的迹象）。
- 全部样本 `exit_code=0`；全部正式样本 `oracle_equal=true`。

## 3. 独立重算统计 vs 报告表

`audit.py` 只读 manifest 的 `wall_ns`/`startup_samples`，用 `statistics.median` 重算（不调用 harness 判定），单位 ms：

| 档 | 侧 | wall 中位 | wall min–max | 启动中位 | 启动占比 | 净时 | 峰值中位 |
|---|---:|---:|---|---:|---:|---:|---:|
| 10k | LFZ | 14.6320 | 13.9092–15.0055 | 8.9401 | 61.1% | 5.6919 | 5.633 MiB |
| 10k | Python | 92.1202 | 90.4867–93.7219 | 65.0343 | 70.6% | 27.0859 | 16.023 MiB |
| 100k | LFZ | 57.4826 | 56.7824–60.0738 | 8.9297 | 15.5% | 48.5529 | 5.719 MiB |
| 100k | Python | 250.5119 | 246.8911–255.4352 | 64.0229 | 25.6% | 186.4890 | 15.898 MiB |
| 1M | LFZ | 498.9063 | 488.0066–504.9084 | 8.9370 | 1.8% | 489.9693 | 5.746 MiB |
| 1M | Python | 1844.8235 | 1796.6843–1879.0098 | 65.2106 | 3.5% | 1779.6129 | 15.695 MiB |

- 比率：LFZ/Python = **0.1588 / 0.2295 / 0.2704**；Python/LFZ = **6.296× / 4.358× / 3.698×**；净时比 = **0.2101 / 0.2604 / 0.2753**。全部与报告 §1/§4.1/§4.2 一致。
- 三档 `summary` 的 6 个字段（两侧 wall/startup/estimated_net 中位）逐项由样本重算后与 manifest 完全相同（无一处不符）。

## 4. 独立 oracle 与每轮 raw stdout / stderr / exit

- **独立重算 oracle**：`audit.py` 不导入 `reference.py`，用 `csv.reader` 读 BOM CSV、按“`status=="paid"` → 取 `region`/`amount`”、按 Rust `str::trim` White_Space 集解析 i64、`checked_add` 上溢检查，再 `json.dumps(sort_keys,separators,ensure_ascii=False)` 编码。三档重算 payload 的字节数与 SHA **等于**冻结 oracle（1,106 / 1,109 / 1,114 B 与 `a35f9e98…` / `0e604f11…` / `a7d488b1…`）。
- **输入侧核对**（独立计数）：三档均“恰一个 BOM、标题 `region,amount,status`、记录数 10k/100k/1M、paid=7142/71428/714286、void=2858/28572/285714、未匹配坏金额跳过=168/1680/16806、64 组”，与 plan 冻结值逐项一致。
- **每轮 raw**：对 54 正式 + 6 预热，检查 `raw_stdout == 重算oracle + b"\n"`（只多一个传输 LF，无 CRLF、无额外日志），并在 `raw[:-1]` 上做 UTF-8 解码 + JSON 解析 + 紧凑重编码等于 oracle；54 启动样本 `raw_stdout == b"\n"`（恰一个 LF）。结果 **114/114 通过**，`stderr` 全 0 B 且 SHA 与 manifest 一致，exit 全 0。

## 5. 内存（30 样本 / marker / 负控）与 `peak==current` 披露

重算（读 `memory-rNN-*.json` 原始证据，交叉核 `raw_evidence_sha256`）：

| 档 | 侧 | n | 峰值中位 (B) | min–max (B) | `peak==current` | marker | 证据 SHA |
|---|---:|---:|---:|---|---:|---|---|
| 10k | LFZ | 5 | 5,906,432 | 5,898,240–6,262,784 | **4/5** | 全 true | 全对 |
| 10k | Python | 5 | 16,801,792 | 16,723,968–16,814,080 | 0/5 | 全 true | 全对 |
| 100k | LFZ | 5 | 5,996,544 | 5,894,144–6,254,592 | **3/5** | 全 true | 全对 |
| 100k | Python | 5 | 16,670,720 | 16,502,784–16,728,064 | 0/5 | 全 true | 全对 |
| 1M | LFZ | 5 | 6,025,216 | 5,890,048–6,258,688 | **3/5** | 全 true | 全对 |
| 1M | Python | 5 | 16,457,728 | 16,330,752–16,789,504 | 0/5 | 全 true | 全对 |

- 峰值中位换算 MiB 与报告 §1/§4.1 完全一致（5.633/5.719/5.746；16.023/15.898/15.695）。
- 负控 `negative-control.json`：`touched_bytes=67,108,864`、`peak=79,892,480`、`current=12,394,496`、`peak>current` 成立、`marker_seen_while_alive=true`、证据 SHA 与 manifest 一致 —— 与报告 §4.3 一致。该负控同时证明采样器能区分“历史峰值”和“即时工作集”（如 100k LFZ r1：`peak=6,246,400` vs `current=32,768`）。
- **`peak==current` 披露核对**：报告 §4.3 仅具体写“LFZ 10k … 5 个中 1 个 peak>current”（即 4/5 相等）——**该句准确**。但实测 **100k/1M 的 LFZ 也各为 3/5 相等**（且 10k 峰值中位 5,906,432 B 恰取自一个 `peak==current` 样本）。报告已声明“不使用 `peak==current` 样本推导‘峰值高于当前’”这一总原则，故不构成伪造；但举例范围不全，列为低危观察 O-1（§8）。

## 6. 口径与“冒称”核查（报告诚实性）

- **口径**：报告 §1/§5.2/§9 明确“LFZ 侧是 native 融合 `csvGroupSum`+`jsonStringify`，Python 侧是 stdlib `csv.DictReader`+Python 循环+stdlib `json`”，并反复声明“不能外推为 LFZ 解释器整体比 Python 快 / 不是通用解释吞吐”。**未发现把 native 融合当通用解释吞吐的表述。**
- **R304**：报告 §5 第 5 条“不要用本窗口关闭 R304”、§9“未测 R304”，并单列 `T30-R304-revalidation.md` 为另一窗口。**未混入 R304 数据。**
- **独立/verifier 冒称**：报告 §1“独立 verifier 复算尚未进行，本报告不宣称独立验收通过”、§7.1“这是作者自检，不是独立验收”。`verify-selfcheck.txt` 本身也写明“不能证明时钟真实”。**未把作者自检冒称独立验收。** 与 `PROJECT_STATE/TEAM_BOARD` 的“CSV 结果待 verifier 独立复算”一致。

## 7. 失败窗口隔离（01–03）

| 窗口 | freeze 实测 SHA | 实测状态 | 与报告 §7.2 |
|---|---|---|---|
| window-01 | `a2a07bcb…b99e8` | 无 manifest，`measurement-failed.json`（27 条 python startup 失败） | 一致（noop 换行缺陷） |
| window-02 | `e7122eb1…d14a90` | manifest `status=measured`、候选同 SHA | 一致（当时自检 FAIL，BOM） |
| window-03 | `d8392438…07dc07` | manifest `status=measured`、候选同 SHA | 一致（当时自检 FAIL，大小写） |
| window-04 | `7f1b8e1e…e1390b` | 唯一纳入、`verify: OK` | 一致 |

- `manifest.json` 全文检索无 `window-20261203-01/02/03` 引用；window-04 的 raw 文件仅位于自身目录，freeze 创建时间晚于 01–03。**失败窗口样本未进入正式统计。**
- 残余：window-02/03 的 `verify_results.py` 事后字节已变（自哈希绑定变化），无法用现工具复跑其“当时的自检 FAIL”；但其数据未被 window-04 消费，故不影响本窗口结论。列为低危观察 O-2。

## 8. 发现（无阻塞；均为低危观察）

**O-1（低）`peak==current` 披露举例不全**
- 文件/位置：`docs/reports/T30-performance.md` §4.3（第 88 行）。
- 现状：只写“LFZ 10k … 5 个中 1 个 peak>current”；实测 100k、1M 的 LFZ 也各为 3/5 `peak==current`（6 个 LFZ 组中 4 组存在相等样本）。
- 影响：不影响“峰值取 OS `PeakWorkingSetSize`”“不使用相等样本推导峰值高于当前”的既有口径；仅完整性。
- owner：perf-engineer。通过条件：补一句“100k/1M LFZ 亦有 3/5 相等”，或改为“各 LFZ 档均存在部分 `peak==current`”。**非阻塞。**

**O-2（低）失败窗口的历史验证器不可复跑**
- 位置：`benchmarks/t30/results/window-20261203-02|03/`。
- 现状：两窗留有 `status=measured` 的 manifest，但当时自检 FAIL 的记录未落盘为文件，且验证器字节已变，现无法复跑历史判定。
- 影响：其数据未被 window-04 使用；仅 provenance 完整性。owner：perf-engineer（下次窗口可把 verify 日志落盘）。**非阻塞。**

（除上述两项外，未发现统计、哈希、样本、oracle、内存、口径层面的缺陷。）

## 9. 未覆盖 / 固有限制

- **未重跑正式计时**（遵守指令，未开新窗口）；本审计验证的是落盘数据的一致性与可复算性，不复测机器时钟。
- 离线 manifest 无法自证时钟真实；本窗口无外部独立见证者保存 OS 原始日志（报告 §7.1 已如实披露）。本 GO 不把“内部自洽 + 独立复算”升级为“时钟真实性认证”。
- 仅 Windows 同宿主；峰值是 Windows working set，非 Linux RSS；仅 64 分组、仅合法 CSV、仅 native 融合写法（报告 §9 已披露）。

## 10. 复现命令（本审计）

```powershell
# 绑定哈希（略，见 §1 表）
# 独立复算（不调用 harness/verify 判定）
python -B Temp/T30-audit-04/audit.py            # 输出存 Temp/T30-audit-04/audit-output.txt
# 独立跑作者验证器（只读，exit 0）
python -B benchmarks/t30/verify_results.py `
  --manifest benchmarks/t30/results/window-20261203-04/run/manifest.json `
  --binary Temp/T30/functional-candidate-02/lfz.exe `
  --freeze benchmarks/t30/results/window-20261203-04/freeze.json   # 输出存 Temp/T30-audit-04/verify-results-log.txt
```

`verify_results.py` 实跑输出（exit 0）：

```
verify: OK  window=T30-CSV-20261203-04  candidate=e7c2cd40…cea8194
  records=10000 lfz_median_ns=14632000 python_median_ns=92120200 ratio=0.1588
  records=100000 lfz_median_ns=57482600 python_median_ns=250511900 ratio=0.2295
  records=1000000 lfz_median_ns=498906300 python_median_ns=1844823500 ratio=0.2704
```
