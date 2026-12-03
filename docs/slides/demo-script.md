# LFZ 答辩 · 现场演示脚本（T30 版）

> 交付物 8（系统介绍 PPT 配套）｜ 作者：ppt-presenter ｜ 最后更新：2026-12-03
> 适用：LFZ 线下答辩现场演示。**本文件命令已按 T30 候选 02 实跑核对；标注「真实转录」的片段来自 2026-12-03 本轮实测。**
> 事实源：`docs/reports/T30-performance.md`、`T30-R304-revalidation.md`、`T30-functional-candidate-02.md`、`T30-orders-review.md`、`docs/guide/records-csv.md`、`app/t30_orders/README.md`。
> **候选 02**：`Temp\T30\functional-candidate-02\lfz.exe`，1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`。

---

## 0. 使用说明与总时长

- **总时长预算：8–12 分钟**（以实际答辩时限为准；超时优先砍 §4 的步骤 2/5 讲解，保留订单 CSV→JSON 与 `lfz test` 两个高光）。
- **演示叙事线**：hello（这是什么）→ 记录解构（字段显式、错误早失败）→ 订单 CSV→JSON（T30 主高光）→ `lfz test` 229（怎么证明它对）→ 性能窗口 verify（数字与口径）→ Agent 对照负结论（诚实收尾）。
- **终端编码提示（重要）**：本机 PowerShell 默认 GBK 控制台。中文 JSON 直接 `Get-Content` 可能显示乱码，**这是终端编码问题，不是 LFZ 缺陷**。演示时优先用编辑器打开输出文件，或先 `chcp 65001`；不要把输出接 `Select-Object` 等管道。
- 全程在**仓库根目录**执行。

> 环境初始化（每场开始前一次，约 10 秒）：
> ```powershell
> $lfz = "Temp\T30\functional-candidate-02\lfz.exe"
> Test-Path $lfz
> (Get-FileHash $lfz -Algorithm SHA256).Hash
> ```
> 期望：`True` 与 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`。**SHA 不符就不要继续跑**，改用预录输出。

---

## 1. 演示步骤总表

| 步骤 | 命令 | 预期输出（摘要） | 时长 | 失败预案 |
|---|---|---|---|---|
| 0 候选核对 | `Test-Path $lfz` + `Get-FileHash` | `True` + `E7C2CD40…A8194` | 10s | 见 §5-F0 |
| 1 hello world | `& $lfz run examples\hello.lfz` | `Hello, LFZ!` / exit 0 | 15s | 见 §5-F1 |
| 2 记录解构 | `& $lfz run app\t30_orders\main.lfz -- --input app\t30_orders\sample_orders.csv --explain` | `region=<东> amount=<12> status=<paid>` + 三个 `string` / exit 0 | 30s | 见 §5-F2 |
| 3 订单 CSV→JSON（**高光**） | `& $lfz run app\t30_orders\main.lfz -- --input app\t30_orders\sample_orders.csv --output Temp\T30-demo\orders.json` | `wrote ... (3 region(s))` / 26 B `{"东":10,"南":3,"西":5}` / exit 0 | 60s | 见 §5-F3 |
| 4 `lfz test` 229（**高光**） | `& $lfz test --json` | `total=229 passed=229 failed=0 errored=0` / exit 0 | 60–90s | 见 §5-F4 |
| 5 性能窗口 verify | `python -B benchmarks/t30/verify_results.py ...` | `verify: OK` + 三档比率 0.1588/0.2295/0.2704 | 60s | 见 §5-F5 |
| 6 回退应用（可选） | `& $lfz run app\sortviz.lfz` | 三阶段 + `5 种算法全部通过正确性校验` / exit 0 | 90s | 见 §5-F6 |

---

## 2. 逐步脚本（命令 → 期望输出 → 失败备选）

### 步骤 1 — hello world（15s）

**操作**：
```powershell
& $lfz run examples\hello.lfz
```

**期望输出（真实转录）**：
```
Hello, LFZ!
```
退出码 `0`。

**旁白**：「`examples/hello.lfz` 只有两行：第一行固定是 `#42`，第二行 `print("Hello, LFZ!")`。LFZ 的所有 `.lfz` 文件都必须以 `#42` 起手。」

**若失败**：`examples/hello.lfz` 缺失或损坏 → 改跑 `docs\guide\ai\examples\01_hello.lfz`（内容相同）；仍失败则切预录输出。

---

### 步骤 2 — 记录解构（30s）★

**操作**（`--explain` 是订单应用刻意保留的小数据检查路径）：
```powershell
& $lfz run app\t30_orders\main.lfz -- --input app\t30_orders\sample_orders.csv --explain
```

**期望输出（真实转录）**：
```
app\t30_orders\sample_orders.csv: first order (record destructuring; CSV values are strings)
  region=<东> amount=<12> status=<paid>
  type(region)=string type(amount)=string type(status)=string
  hint: call int(amount) explicitly; CSV never converts for you
```
退出码 `0`。

**旁白**：「`--explain` 先用 `csvRead` 读首条订单，再用 `let {region: string, amount: string, status: string} = rows[0]` 一次检查、一次绑定。CSV 字段值全是 `string`，所以金额要显式 `int(amount)`；解构不会替你做转换。」

**若现场想展示失败语义**（可选，10 秒）：
```lfz
#42
let x = 1
let {x: int, y: string} = {x: 2, y: 3}
print(x)
```
真实输出：
```
Traceback (most recent call last):
  File "...", line 3, in <module>
    let {x: int, y: string} = {x: 2, y: 3}
                 ^
TypeError: 记录解构字段 'y' 期待 string，得到 int
```
退出码 `2`。**旁白**：「失败不半发布：`x` 仍是 1，`y` 不会出现。但它不是事务，右值已发生的副作用不回滚。」

**若失败**：`--explain` 参数不被识别 → 先跑 `--help` 展示用法；仍失败则改用上面的 6 行独立脚本（写到 `Temp\T30-demo\record.lfz` 再跑）。

---

### 步骤 3 — 订单 CSV→JSON（60s）★★ 高光时刻

**操作**：
```powershell
New-Item -ItemType Directory -Force -Path Temp\T30-demo | Out-Null
& $lfz run app\t30_orders\main.lfz -- `
    --input app\t30_orders\sample_orders.csv `
    --output Temp\T30-demo\orders.json
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录）**：
```
wrote Temp\T30-demo\orders.json (3 region(s))
EXIT=0
```

**核对输出字节（26 B，无尾随换行）**：
```powershell
$bytes = [IO.File]::ReadAllBytes("Temp\T30-demo\orders.json")
"BYTES=$($bytes.Length)"
[Text.Encoding]::UTF8.GetString($bytes)
```
期望：
```
BYTES=26
{"东":10,"南":3,"西":5}
```
> 若 PowerShell 控制台把中文显示成乱码，用编辑器打开 `Temp\T30-demo\orders.json`，或先 `chcp 65001`；文件字节本身是 UTF-8。

**旁白**：「输入 5 行订单：`paid` 行按 `region` 分组求和，`void` 行跳过，负数参与求和，所以是 `东=10、南=3、西=5`。聚合由 `csvGroupSum` 单遍完成，LFZ 侧不保存全部数据行；`jsonStringify` 输出紧凑 JSON，键按 UTF-8 字节序，且**没有尾随换行**。」

**若失败**：
- 父目录不存在 → 先 `New-Item -ItemType Directory -Force -Path Temp\T30-demo`。
- 输出路径不可写 → 换到 `$env:TEMP\orders.json`（若允许）或 `Temp\T30-demo\orders-2.json`。
- 应用报 `ValueError: CSV 错误` → 说明样本被改动；重新取 `app\t30_orders\sample_orders.csv`，不要现场改 CSV。
- 候选报错/退出码非 0 → 切预录输出与截图，会后定位；**不现场改解释器**。

---

### 步骤 4 — `lfz test` 一键 229（60–90s）★★ 高光时刻

**操作**：
```powershell
$r = & $lfz test --json 2>$null | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录，汇总字段）**：
```
total=229 passed=229 failed=0 errored=0
EXIT=0
```
> `2>$null` 只抑制逐例 stderr，`--json` 的汇总 JSON 仍在 stdout；不要用 `2>&1` 把两者混在一起。

**旁白**：「一条命令跑完整套黑盒：229 = 旧 182 + T30 新增 47。新增 47 是 29 个 `tests/csv/*.lfz` 脚本 + 18 条 `cases.json` 负例；旧 182 逐条保留，没有被删改。扩展 CSV runner 另有 56/56，REPL 37/37，fmt 27/27。」

**评测要点**：这是评分项 2「一个命令执行所有测试」的直接证据。不要逐条滚 229 个 PASS，只念汇总与构成。

**若失败**：某用例 FAIL/ERROR → 记下用例名，**切预录截图/汇总**，诚实说明「现场环境与该用例相关，会后定位」，继续演示；**不要现场改解释器，不要重跑全量碰运气**。

---

### 步骤 5 — CSV 性能窗口 verify（60s）★

**说明**：正式窗口已冻结，**现场不重跑正式计时**（重跑会引入新窗口，不能与报告数字混用）。这里只运行验证器，复核已保存的窗口 04 数据。

**操作**：
```powershell
$cand = "Temp\T30\functional-candidate-02\lfz.exe"
python -B benchmarks/t30/verify_results.py `
  --manifest benchmarks/t30/results/window-20261203-04/run/manifest.json `
  --binary $cand `
  --freeze benchmarks/t30/results/window-20261203-04/freeze.json
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录）**：
```
verify: OK  window=T30-CSV-20261203-04  candidate=e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194
  records=10000 lfz_median_ns=14632000 python_median_ns=92120200 ratio=0.1588
  records=100000 lfz_median_ns=57482600 python_median_ns=250511900 ratio=0.2295
  records=1000000 lfz_median_ns=498906300 python_median_ns=1844823500 ratio=0.2704
note: verification proves bound bytes/records are internally consistent; it cannot prove the clock was observed on trusted hardware without the independent supervisor's raw OS logs.
```
退出码 `0`。

**口头数字（窗口 04 正式结果）**：

| 记录数 | LFZ 整进程 | Python 整进程 | L/P |
|---:|---:|---:|---:|
| 10,000 | 14.632 ms | 92.120 ms | 0.1588（快 6.30×） |
| 100,000 | 57.483 ms | 250.512 ms | 0.2295（快 4.36×） |
| 1,000,000 | 498.906 ms | 1844.824 ms | 0.2704（快 3.70×） |

- 启动 `noop`：LFZ 8.94 ms vs Python 65.03 ms；峰值内存 5.63–5.75 MiB vs 15.70–16.02 MiB。
- 样本：54/54 正式、6 预热、54 启动，全部 exit 0 / stderr 0 B；失败窗口 01–03 是测量工具问题，未纳入数据，04 独立重开。
- **必须同时讲口径**：LFZ 侧是 native `csvGroupSum` + `jsonStringify`；Python 侧是 stdlib `csv.DictReader` + 用户层循环 + `json`。这是**整任务延迟**，不是 LFZ 解释器通用吞吐；只有 64 个分组，高基数/任意 callback 内存未测；仅 Windows 同宿主。

**若失败**：`verify` 非 OK / Python 缺失 → 不现场排查，切 PPT 第 15 页表格与 `T30-performance.md`，说明「数据已冻结、验证器自检记录在报告 §7」；**不要现场重跑正式窗口或改数字**。

---

### 步骤 6 — 回退应用：sortviz（90s，可选）

**何时用**：订单候选/文件缺失、终端异常、或评审想再看一个既有应用时。

**操作**：
```powershell
& $lfz run app\sortviz.lfz
```

**期望输出（真实转录，节选）**：
```
数据摘要: min=8  max=91  sum=371  n=8
  bubble     比较=179510  交换= 93045  步数=179510  [校验通过]
  quick      比较=  6473  交换=  2433  步数=  6473  [校验通过]
  自测 150 次排序，失败 0 次（check 非致命）
== 完成：5 种算法全部通过正确性校验 ==
```
退出码 `0`。

**旁白**：「这是既有课程应用 sortviz，362 行、5 种排序、字符画可视化；T30 订单示范没有替换它，200 行应用要求仍由它承担。」

---

## 3. 关键命令速查（可整段复制）

```powershell
$lfz = "Temp\T30\functional-candidate-02\lfz.exe"

# 0 候选核对
Test-Path $lfz
(Get-FileHash $lfz -Algorithm SHA256).Hash

# 1 hello
& $lfz run examples\hello.lfz

# 2 记录解构
& $lfz run app\t30_orders\main.lfz -- --input app\t30_orders\sample_orders.csv --explain

# 3 订单 CSV→JSON
New-Item -ItemType Directory -Force -Path Temp\T30-demo | Out-Null
& $lfz run app\t30_orders\main.lfz -- --input app\t30_orders\sample_orders.csv --output Temp\T30-demo\orders.json
$bytes = [IO.File]::ReadAllBytes("Temp\T30-demo\orders.json")
"BYTES=$($bytes.Length)"
[Text.Encoding]::UTF8.GetString($bytes)

# 4 一键测试（2>$null 抑制逐例 stderr，只留汇总 JSON）
$r = & $lfz test --json 2>$null | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"

# 5 性能窗口 verify（不重跑正式计时）
python -B benchmarks/t30/verify_results.py `
  --manifest benchmarks/t30/results/window-20261203-04/run/manifest.json `
  --binary $lfz `
  --freeze benchmarks/t30/results/window-20261203-04/freeze.json

# 6 回退应用
& $lfz run app\sortviz.lfz
```

---

## 4. 时间分配与压缩策略

| 章节 | 用时 | 超时压缩 |
|---|---|---|
| 开场 + PPT 背景/语言/T30 故事 | 2.5 min | 语言 5 特色压成一句话；T30 故事只讲“显式字段 + 单遍汇总” |
| 演示步骤 1–2（hello / 记录解构） | 1 min | 步骤 2 失败示例可跳过 |
| **演示步骤 3（订单 CSV→JSON）** | **1.5 min** | **必留**；输出只看 26 B 与 `EXIT=0` |
| **演示步骤 4（`lfz test` 229）** | **1.5 min** | 只念汇总行，不逐条滚 PASS |
| 演示步骤 5（性能 verify） | 1 min | 只念三档比率 + 口径一句话；不展开内存 |
| PPT 测试/Agent/限制/结论 | 2.5 min | Agent 页只讲负结论与 N=4；限制页可快速带过 |
| **合计** | **≈10 min** | 压缩后 ≈8 min |

**永远不砍**：步骤 3、步骤 4、性能口径一句话、Agent 负结论、收尾 30 秒总结。
**可砍顺序**：步骤 2 失败示例 → 步骤 6 → 步骤 5 的 verify 现场运行（改念表格）→ 团队页细节。

---

## 5. 失败预案（写实，逐条可执行）

- **F0 候选缺失 / SHA 不符**：`Test-Path` 为 False 或哈希不是 `E7C2CD40…A8194` → **停止运行**。检查是否误用 `Temp\T30\target\release\lfz.exe`（可能被重编）。改用候选 01 `Temp\T30\functional-candidate-01\lfz.exe`（SHA `F95889A6…BEEA374`）跑功能演示，但性能/评分数字仍只引用候选 02 窗口；或直接切预录输出。
- **F1 hello 为空/乱码**：确认直接运行、未接管道；换 `docs\guide\ai\examples\01_hello.lfz`；仍失败切预录。
- **F2 `--explain` 失败**：先 `--help` 看参数；改用 6 行独立记录解构脚本（`Temp\T30-demo\record.lfz`）；再失败则只讲 PPT 第 6 页错误示例。
- **F3 订单输出失败**：先建 `Temp\T30-demo`；检查 `sample_orders.csv` 是否存在且未被改；输出路径换 `Temp\T30-demo\orders-2.json`；仍失败切预录 26 B 输出与截图。**不现场改 CSV/解释器。**
- **F4 测试非全绿**：概率低（候选 02 基线 229/229）。记下 FAIL/ERROR 用例名，切预录截图，诚实说明「现场环境相关，会后定位」，继续。**不重跑碰运气、不改解释器。**
- **F5 性能 verify 失败 / Python 缺失**：不现场排查；切 PPT 第 15 页表格与 `T30-performance.md` §4/§7；说明数据已冻结、验证器自检在报告里。**不重跑正式窗口、不混用失败窗口 01–03。**
- **F6 sortviz 失败**：同 F4，切预录；sortviz 只是回退，不是 T30 主证据。
- **F7 中文乱码**：`chcp 65001` 后重跑；或直接用编辑器打开 UTF-8 文件；仍乱码用预录。**不要以为是 JSON 算错。**
- **F8 终端卡死/无响应**：`Ctrl+C` 中断，切预录，继续下一节；绝不现场调试解释器。

---

## 6. 备份方案（答辩前必备齐）

| 备份 | 内容 | 位置建议 |
|---|---|---|
| ① PPT 备份 | `LFZ-defense.pptx` 的 **PDF 版**（防字体/排版差异） | U 盘 + 本机 |
| ② 候选备份 | 候选 02 的 `lfz.exe` 副本（1,209,344 B，SHA `E7C2CD40…A8194`） | U 盘 |
| ③ 命令备份 | 本文件 §3 的可复制命令块 | 打印稿 + 记事本 |
| ④ 输出备份 | 步骤 2/3/4/5 的真实输出**预录文本 + 截图**；订单 JSON 26 B 原件 | 本机 `docs/slides/` 或 U 盘 |
| ⑤ 回退应用 | `sortviz` 预跑输出（`SHOW_FRAMES=false` 快速版） | 临时副本 |
| ⑥ 兜底话术 | 「这点我们记录在 <对应文件> 中，会后可补充」 | `qa-prep.md` 末尾 |

**答辩前 5 分钟环境核对清单**：
- [ ] `$lfz` 指向候选 02，SHA 为 `E7C2CD40…A8194`。
- [ ] `examples\hello.lfz`、`app\t30_orders\sample_orders.csv`、`app\sortviz.lfz` 均存在。
- [ ] `Temp\T30-demo` 可创建/可写。
- [ ] `& $lfz test --json` 已预跑，汇总为 229/229。
- [ ] `verify_results.py` 已预跑，输出 `verify: OK`。
- [ ] PPT 打开确认字体/排版正常（无乱码/无溢出）；PDF 备份就位。
- [ ] 预录输出、候选 U 盘、命令打印稿就位。

---

## 7. 可核证据（2026-12-03 本轮实测 / 报告口径）

| 命令 | 实测结果 | 退出码 | 来源 |
|---|---|---|---|
| `& $lfz run examples\hello.lfz` | `Hello, LFZ!` | 0 | 本轮亲跑 |
| `& $lfz run app\t30_orders\main.lfz -- ... --explain` | 首条订单 + 三个 `string` + hint | 0 | 本轮亲跑 |
| 记录解构独立脚本 | `东 12 paid` / `13` | 0 | 本轮亲跑 |
| 记录解构失败脚本 | `TypeError: 记录解构字段 'y' 期待 string，得到 int` | 2 | 本轮亲跑 |
| `& $lfz run app\t30_orders\main.lfz -- ... --output ...` | `wrote ... (3 region(s))`；26 B；`{"东":10,"南":3,"西":5}` | 0 | 本轮亲跑（字节核对） |
| `& $lfz test --json` | `total=229 passed=229 failed=0 errored=0` | 0 | 本轮亲跑 |
| `python -B benchmarks/t30/verify_results.py ...` | `verify: OK`；0.1588 / 0.2295 / 0.2704 | 0 | 本轮亲跑 |
| Rust `cargo test` 串行/并行 | `789 passed / 0 failed / 0 ignored`（两次） | 0 | `T30-functional-candidate-02.md` §4 |
| 扩展 CSV runner / REPL / fmt | 56/56、37/37、27/27 | 0 | 同上 §6.2–6.3 |
| 应用 10 套 + 订单 | 202/202 + 15/15 | 0 | 同上 §6.4/6.6 |

> 性能数字只来自冻结窗口 `T30-CSV-20261203-04` 与报告；**本脚本不把现场单次运行包装成中位数**。
