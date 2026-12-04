# LFZ 答辩 · 现场演示脚本（V2 版）

> 交付物 8（系统介绍 PPT 配套）｜ 作者：ppt-presenter ｜ 最后更新：2026-12-04（候选 02）
> 适用：LFZ 线下答辩现场演示。**本文件所有标注「真实转录」的片段，均来自 2026-12-04 在 `Temp\V2\candidate-02\lfz.exe` 上的实跑。**
> 事实源：`docs/reports/V2-candidate-02.md`、`docs/reports/V2-blackbox.md`、`docs/reports/V2-performance-final.md`、`docs/spec/syntax.md` §31–33、`docs/spec/V2-contract.md` v2.0.2；T30 性能/R304/Agent 仅作历史引用（`docs/reports/T30-*.md`）。
> **V2 候选 02**：`Temp\V2\candidate-02\lfz.exe`，**1,488,384 B**，SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`，`--version` = `lfz 2.0.0`。

---

## 0. 使用说明与总时长

- **总时长预算：8–12 分钟**（以实际答辩时限为准）。超时优先砍 §4 的步骤 3/7/10，保留 **调试范围 A1 对比**、**enum/switch**、**`lfz test` 248** 三个高光。
- **演示叙事线**：hello（这是什么）→ `; … ;` 调试范围（A1：只加日志不改程序）→ enum/switch（命名常量 + 无贯穿）→ 命名实参（减少位置错）→ `lfz test` 248（怎么证明它对）→ V2 性能口径（R304 两窗 16/19 OPEN、T25 numeric/map 修复）→ T30 历史一句带过。
- **终端编码提示（重要）**：本机 PowerShell 默认 GBK 控制台。中文输出直接 `Get-Content` 可能显示乱码，**这是终端编码问题，不是 LFZ 缺陷**。演示时优先用编辑器打开输出文件，或先 `chcp 65001`；不要把输出接 `Select-Object` 等管道。
- 全程在**仓库根目录**执行。

> 环境初始化（每场开始前一次，约 10 秒）：
> ```powershell
> $lfz = "Temp\V2\candidate-02\lfz.exe"
> Test-Path $lfz
> (Get-FileHash $lfz -Algorithm SHA256).Hash
> & $lfz --version
> ```
> 期望：`True`、`7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`、`lfz 2.0.0`。**SHA/版本不符就不要继续跑**，改用预录输出。

### 0.1 预建演示文件（约 2 分钟，答辩前做一次）

演示用的 `.lfz` 文件放在 `Temp\V2\demo\`（本地临时目录，不入库）。若现场机器没有，用编辑器按下面内容新建；**UTF-8 无 BOM**。

```powershell
New-Item -ItemType Directory -Force -Path Temp\V2\demo | Out-Null
```

**① `debug_scope_on.lfz`（A1 有范围）**
```lfz
#42
var x = 1
;
x = 2
;
print("x=${x}")
```

**② `debug_scope_off.lfz`（A1 无范围，用于对比）**
```lfz
#42
var x = 1
x = 2
print("x=${x}")
```

**③ `debug_scope_return.lfz`（早退不打印）**
```lfz
#42
fn early() {
    ;
    let y = 1
    return y
    ;
}
print("early=${early()}")
```

**④ `enum_demo.lfz`**
```lfz
#42
enum Status {
    Paid = "paid",
    Cancelled = "cancelled",
}
print(type(Status))
print(Status.Paid)
print(len(Status))
let hasPaid = has("Paid", Status)
print(hasPaid)
```

**⑤ `switch_demo.lfz`**
```lfz
#42
enum S { A = "a", B = "b" }
fn f(x) {
    switch x {
        case S.A { 1 }
        case S.B { 2 }
        default { 0 }
    }
}
let a = f("a")
let z = f("z")
print("f(a)=${a}")
print("f(z)=${z}")
```

**⑥ `named_args.lfz`**
```lfz
#42
fn greet(name, greeting) {
    "${greeting}, ${name}!"
}
print(greet("LFZ", greeting: "Hello"))
print(greet(greeting: "Hi", name: "V2"))
```

**⑦ `debug_scope_rich.lfz`（可选，展示记账边界）**
```lfz
#42
var total = 0
var tags = []
fn helper() { 1 }
;
total = 10
tags = push("paid", tags)
;
print("total=${total} tags=${len(tags)}")
```

**⑧ `switch_nomatch.lfz`（无匹配负例）**
```lfz
#42
enum S { A = "a" }
fn f(x) {
    switch x {
        case S.A { 1 }
    }
}
print(f("z"))
```

**⑨ `named_args_builtin.lfz`（内置拒绝命名）**
```lfz
#42
print(range(3, step: 1))
```

**⑩ `semi_not_alone.lfz`（`;` 不独占行负例）**
```lfz
#42
let x = 1; let y = 2
```

**⑪ `enum_missing.lfz`（enum 缺成员负例）**
```lfz
#42
enum Status { Paid = "paid" }
print(Status.Missing)
```

---

## 1. 演示步骤总表

| 步骤 | 命令 | 预期输出（摘要） | 时长 | 失败预案 |
|---|---|---|---|---|
| 0 候选核对 | `Test-Path $lfz` + `Get-FileHash` | `True` + `7088DB02…5FBD39` | 10s | 见 §5-F0 |
| 1 hello world | `& $lfz run examples\hello.lfz` | `Hello, LFZ!` / exit 0 | 15s | 见 §5-F1 |
| 2 调试范围 A1（**高光**） | `& $lfz run Temp\V2\demo\debug_scope_on.lfz` + off 版 | 日志 1 行 + `x=2`；off 版只有 `x=2` | 50s | 见 §5-F2 |
| 3 调试边界（可选） | `& $lfz run Temp\V2\demo\debug_scope_return.lfz` | `early=1`，无日志 / exit 0 | 20s | 见 §5-F3 |
| 4 enum | `& $lfz run Temp\V2\demo\enum_demo.lfz` | `enum` / `paid` / `2` / `true` | 25s | 见 §5-F4 |
| 5 switch（**高光**） | 匹配例 + 无匹配例 | `f(a)=1` / `f(z)=0`；无匹配 `ValueError` / exit 2 | 40s | 见 §5-F5 |
| 6 命名实参 | 用户函数 + 内置拒绝 | `Hello, LFZ!` / `Hi, V2!`；`TypeError` | 30s | 见 §5-F6 |
| 7 订单 CSV→JSON（可选） | `& $lfz run app\t30_orders\main.lfz -- ...` | `wrote ... (3 region(s))` / 26 B / exit 0 | 45s | 见 §5-F7 |
| 8 `lfz test` 248（**高光**） | `& $lfz test --json` | `total=248 passed=248 failed=0 errored=0` / exit 0 | 60–90s | 见 §5-F8 |
| 9 性能/R304/Agent（V2 + 历史） | 不现场重跑；口头引用 PPT | V2 R304 两窗 16/19 OPEN；T25 0.9204/0.9923；T30 仅历史 | 45s | 见 §5-F9 |
| 10 回退应用（可选） | `& $lfz run app\sortviz.lfz` | 三阶段 + 5 算法校验 / exit 0 | 60s | 见 §5-F10 |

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

**若失败**：`examples\hello.lfz` 缺失或损坏 → 改跑 `docs\guide\ai\examples\01_hello.lfz`（内容相同）；仍失败则切预录输出。

---

### 步骤 2 — 调试范围 `; … ;`（50s）★★ 高光

**操作**：
```powershell
& $lfz run Temp\V2\demo\debug_scope_on.lfz
"EXIT=$LASTEXITCODE"
& $lfz run Temp\V2\demo\debug_scope_off.lfz
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录）**：
```
debug_scope_on.lfz.(top).x: 2
x=2
EXIT=0
x=2
EXIT=0
```

**旁白**：「`;` 必须独占一行，开/闭各一个。它不创建作用域，只是打开一个日志窗口。所以 on 版只多了一行 `debug_scope_on.lfz.(top).x: 2`，`x=2` 和退出码完全一致——这就是 A1 透明性。格式是 `文件名.(作用域).变量名: 值`，分隔符是 ASCII `: `。」

**若想展示更多记账边界**（可选，30 秒）：
```powershell
& $lfz run Temp\V2\demo\debug_scope_rich.lfz
```
真实转录：
```
debug_scope_rich.lfz.(top).total: 10
debug_scope_rich.lfz.(top).tags: ["paid"]
total=10 tags=1
```
**旁白**：「`total` 和 `tags` 是数据变量，被记录；`helper` 是函数名，不记录。格式统一、顺序按首次写入。」

**若失败**：文件不存在 → 按 §0.1 新建；`;` 与其它记号同行 → 会报 `SyntaxError: 调试分号 ';' 必须独占一行`，这本身也是一个可讲的负例；仍失败切预录。

---

### 步骤 3 — 调试边界：早退不打印（20s，可选）

**操作**：
```powershell
& $lfz run Temp\V2\demo\debug_scope_return.lfz
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录）**：
```
early=1
EXIT=0
```
**没有日志行**。

**旁白**：「`return` 从范围里直接穿出，闭合 `;` 没执行，所以日志不打印。范围不拦截控制流，也不改变返回值。」

**若失败**：同步骤 2；或跳过，口头说明「早退/错误/break/continue 都不打印」。

---

### 步骤 4 — enum（25s）

**操作**：
```powershell
& $lfz run Temp\V2\demo\enum_demo.lfz
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录）**：
```
enum
paid
2
true
EXIT=0
```

**旁白**：「`enum Status { Paid = "paid" }` 是 string-backed：成员值就是普通 `string`，可以和 CSV 字段直接比较、拼接、序列化。`type` 是 `enum`，`len` 是成员数，`has` 查成员名。它不是类型系统，也不创建新类型。」

**可选负例**（10 秒）：
```lfz
#42
enum Status { Paid = "paid" }
print(Status.Missing)
```
真实转录：
```
Traceback (most recent call last):
  File "...", line 3, in <module>
    print(Status.Missing)
          ^
FieldError: 枚举 'Status' 没有成员 'Missing'
```
退出码 `2`。**旁白**：「缺失成员是 `FieldError`；枚举绑定不可变，重绑定是 `TypeError`。」

**若失败**：文件缺 `#42` 或 `enum` 不在顶层 → `SyntaxError`，按 §0.1 新建；仍失败切预录。

---

### 步骤 5 — switch（40s）★★ 高光

**操作**：
```powershell
& $lfz run Temp\V2\demo\switch_demo.lfz
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录）**：
```
f(a)=1
f(z)=0
EXIT=0
```

**旁白**：「`switch` 是表达式，按源码顺序首匹配，**没有贯穿**，所以不需要 `break`；`default` 可选、必须最后。`f("a")` 命中 `S.A` 返回 1，`f("z")` 走 `default` 返回 0。」

**无匹配负例**（可选，15 秒）：
```lfz
#42
enum S { A = "a" }
fn f(x) {
    switch x {
        case S.A { 1 }
    }
}
print(f("z"))
```
真实转录：
```
Traceback (most recent call last):
  File "...", line 8, in <module>
    print(f("z"))
          ^
  File "...", line 4, in f
        switch x {
        ^
ValueError: switch 没有匹配的 case，且缺少 default（值：z）
```
退出码 `2`。**旁白**：「无匹配且无 `default` 不是静默 `nil`，而是 `ValueError`——漏分支会立刻暴露。」

**若失败**：分支之间缺换行 → `SyntaxError`；按 §0.1 的多行写法重写；仍失败切预录。

---

### 步骤 6 — 命名实参（30s）

**操作**：
```powershell
& $lfz run Temp\V2\demo\named_args.lfz
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录）**：
```
Hello, LFZ!
Hi, V2!
EXIT=0
```

**旁白**：「位置实参必须全部在前，命名实参按精确名字绑定。`greet("LFZ", greeting: "Hello")` 和全命名调用都合法。命名实参只服务用户函数/lambda/方法；内置暂不支持。」

**内置拒绝负例**（可选，10 秒）：
```powershell
& $lfz run Temp\V2\demo\named_args_builtin.lfz
```
真实错误：
```
TypeError: 内置函数 range 不支持命名参数
```
退出码 `2`。

**若失败**：命名写成 `greeting = "Hello"` → 语法错；`self:` → `SyntaxError`；按 §0.1 修正；仍失败切预录。

---

### 步骤 7 — 订单 CSV→JSON（45s，可选）

**说明**：这是 T30 能力，仍在 V2 基线里；用于证明 V2 没有破坏既有应用。

**操作**：
```powershell
New-Item -ItemType Directory -Force -Path Temp\V2\demo | Out-Null
& $lfz run app\t30_orders\main.lfz -- `
    --input app\t30_orders\sample_orders.csv `
    --output Temp\V2\demo\orders.json
"EXIT=$LASTEXITCODE"
$bytes = [IO.File]::ReadAllBytes("Temp\V2\demo\orders.json")
"BYTES=$($bytes.Length)"
[Text.Encoding]::UTF8.GetString($bytes)
```

**期望输出（真实转录）**：
```
wrote Temp\V2\demo\orders.json (3 region(s))
EXIT=0
BYTES=26
{"东":10,"南":3,"西":5}
```

**旁白**：「输入 5 行订单：`paid` 行按 `region` 分组求和，`void` 行跳过，负数参与求和，所以是 `东=10、南=3、西=5`。聚合由 `csvGroupSum` 单遍完成，`jsonStringify` 输出紧凑 JSON、无尾随换行。」

**若失败**：父目录不存在 → 先 `New-Item`；样本被改 → 重新取 `app\t30_orders\sample_orders.csv`；候选报错 → 切预录 26 B 输出；**不现场改解释器/CSV**。

---

### 步骤 8 — `lfz test` 一键 248（60–90s）★★ 高光

**操作**：
```powershell
$r = & $lfz test --json 2>$null | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录，汇总字段）**：
```
total=248 passed=248 failed=0 errored=0
EXIT=0
```
> `2>$null` 只抑制逐例 stderr，`--json` 的汇总 JSON 仍在 stdout；不要用 `2>&1` 把两者混在一起。

**旁白**：「一条命令跑完整套黑盒：248 = 47 个自动发现 `.lfz` + 29 个 CSV 脚本 + 172 条 `cases.json`。旧 229 个 path 全部还在；唯一变化是 `test_dump` 从旧 `;;` 的 ERROR 变为 V2 PASS。Rust 侧另有两轮 825/825。」

**评测要点**：这是评分项 2「一个命令执行所有测试」的直接证据。不要逐条滚 248 个 PASS，只念汇总与构成。

**若失败**：某用例 FAIL/ERROR → 记下用例名，**切预录截图/汇总**，诚实说明「现场环境与该用例相关，会后定位」，继续演示；**不要现场改解释器，不要重跑全量碰运气**。

---

### 步骤 9 — 性能 / R304 / Agent（V2 结果 + T30 历史，45s）

**说明**：V2 候选 02 已跑 **R304 两窗 + T25 微基准**；CSV 窗口未重跑；Agent 仍只有 T30。这一节**只口头引用 PPT 第 15/16/20/21/25 页**，不在现场重跑正式窗口。

**V2 候选 02（作者自测，不是独立验收）**：
- **R304 两窗均为 16 PASS / 19**：A 窗 3 FAIL（`array_builtins 1000`、`struct_small 16`、`struct_small 64`）；B 窗 2 ENV + 1 FAIL（`numeric_loop 100000`）；**无任何一项在两窗均 FAIL**。
- **重点修复**：`struct_small 4` 候选 01 FAIL → 候选 02 A 18.1542 / B 17.7606 PASS；`string_map 8000` 候选 01 FAIL → 候选 02 A 22.3275 PASS / B 22.7573 ENV（余量 0.2 ms 级）。
- **R304 仍 OPEN**：两窗均 16/19，**不能宣称 19/19 或 V2 全面提速**；`struct_ops 8000` A/B 25.5821/22.1309 ms，30% 目标 PASS。
- **T25**：`numeric_while` **0.9204**（1/7）、`map_callback` **0.9923**（4/7）回到 parity/更快；`recursion` **1.1844**（6/7）、`noop` **1.1880**（5/7）仍有残余；有范围高写入 1.22–1.44；`k=8000` 1.7129，不能宣称严格 O(k)。

**T30 历史（仅引用，不冒充 V2）**：
- CSV 窗口 `T30-CSV-20261203-04`：1M 记录 **498.906 ms vs Python 1844.824 ms**（L/P 0.2704，快 3.70×）；峰值内存约 **5.7 vs 15.7 MiB**。
- T30 R304：**19/19 达标**；`struct_ops 8000` **17.9315 ms**（**-79.9558%**）。
- Agent：T30 **4/4、21/21、误用 0、首跑 4/4**；OLD/NEW 全对 → **未证实收益**；V2 新语法尚未做 Agent 对照。

**必须同时讲口径**：「V2 的 R304 是两窗 16/19、仍 OPEN；T25 numeric/map 已修复，recursion/noop 有残余；T30 的 19/19、498.9/1844.8 ms、Agent 4/4 只是历史证据，不是 V2 收益。」

**若评审追问“V2 到底快多少”**：如实回答「V2 R304 两窗 16/19、仍 OPEN；T25 主要回归已修复，但 recursion/noop 还有 18% 级残余；不能说全面提速」。**不要拿 T30 数字冒充 V2。**

---

### 步骤 10 — 回退应用：sortviz（60s，可选）

**何时用**：V2 演示文件缺失、终端异常、或评审想再看一个既有应用时。

**操作**：
```powershell
& $lfz run app\sortviz.lfz
"EXIT=$LASTEXITCODE"
```

**期望输出（真实转录，节选；末行中文可能受 GBK 控制台影响）**：
```
数据摘要: min=8  max=91  sum=371  n=8
  insertion  比较= 93640  交换= 93045  步数= 93640  [校验通过]
  merge      比较=  4803  交换=     0  步数=  5576  [校验通过]
  quick      比较=  6473  交换=  2433  步数=  6473  [校验通过]
== 阶段 3：属性自测（随机数组 × 5 算法，check 非致命） ==
  自测 150 次排序，失败 0 次（check 非致命）
EXIT=0
```

**旁白**：「这是既有课程应用 sortviz，362 行、5 种排序、字符画可视化；V2 候选 02 实跑 exit 0。它承担课程的 ≥200 行应用要求，T30 订单示范没有替换它。」

---

## 3. 关键命令速查（可整段复制）

```powershell
$lfz = "Temp\V2\candidate-02\lfz.exe"

# 0 候选核对
Test-Path $lfz
(Get-FileHash $lfz -Algorithm SHA256).Hash

# 1 hello
& $lfz run examples\hello.lfz

# 2 调试范围 A1（on/off 对比）
& $lfz run Temp\V2\demo\debug_scope_on.lfz
& $lfz run Temp\V2\demo\debug_scope_off.lfz

# 3 早退不打印
& $lfz run Temp\V2\demo\debug_scope_return.lfz

# 4 enum
& $lfz run Temp\V2\demo\enum_demo.lfz

# 5 switch
& $lfz run Temp\V2\demo\switch_demo.lfz

# 6 命名实参
& $lfz run Temp\V2\demo\named_args.lfz

# 7 订单 CSV→JSON（仍可用）
New-Item -ItemType Directory -Force -Path Temp\V2\demo | Out-Null
& $lfz run app\t30_orders\main.lfz -- --input app\t30_orders\sample_orders.csv --output Temp\V2\demo\orders.json

# 8 一键测试（2>$null 抑制逐例 stderr，只留汇总 JSON）
$r = & $lfz test --json 2>$null | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"

# 10 回退应用
& $lfz run app\sortviz.lfz
```

---

## 4. 时间分配与压缩策略

| 章节 | 用时 | 超时压缩 |
|---|---|---|
| 开场 + PPT 背景/语言/V2 四项增量 | 2.5 min | 语言 5 特色压成一句话；V2 只讲“调试范围 + enum/switch” |
| 演示步骤 1–2（hello / A1 对比） | 1 min | 步骤 2 必留；off 版可只念 `x=2` |
| 演示步骤 3–6（边界 / enum / switch / 命名） | 1.5 min | 步骤 3 可跳；enum 与命名可只讲一例 |
| **演示步骤 8（`lfz test` 248）** | **1.5 min** | **必留**；只念汇总行 |
| 演示步骤 7（订单） | 45s | 可跳；T30 能力已并入 V2 |
| 演示步骤 9（V2 性能 + T30 历史） | 45s | 只念 R304 两窗 16/19 OPEN、T25 0.9204/0.9923、recursion/noop 残余；T30 只作历史 |
| PPT 测试/Agent/限制/结论 | 2 min | Agent 只讲负结论与 N=4；限制页快速带过 |
| **合计** | **≈9–10 min** | 压缩后 ≈7–8 min |

**永远不砍**：步骤 2（A1 对比）、步骤 5（switch）、步骤 8（248）、V2 性能口径一句话（R304 16/19 OPEN）、Agent 负结论、收尾 30 秒总结。
**可砍顺序**：步骤 3 → 步骤 7 → 步骤 10 → 步骤 4 的负例 → 步骤 6 的内置负例 → 团队页细节。

---

## 5. 失败预案（写实，逐条可执行）

- **F0 候选缺失 / SHA 不符**：`Test-Path` 为 False 或哈希不是 `7088DB02…5FBD39` → **停止运行**。检查是否误用 `target\release\lfz.exe`（可能被重编）或 T30 候选。改用 U 盘备份的候选 02；或直接切预录输出。**不要用旧 T30 候选跑 V2 语法演示**。
- **F1 hello 为空/乱码**：确认直接运行、未接管道；换 `docs\guide\ai\examples\01_hello.lfz`；仍失败切预录。
- **F2 A1 对比失败**：文件不存在 → 按 §0.1 新建；`;` 不独占行 → 现场展示 `SyntaxError: 调试分号 ';' 必须独占一行`（这是正例，不是故障）；仍失败只讲 PPT 第 6 页。
- **F3 早退示例失败**：确认 `return` 在 `fn` 内、`;` 独占行；仍失败跳至 enum。
- **F4 enum 失败**：检查 `enum` 在顶层、成员值是非插值字符串；`E.M` 缺成员是 `FieldError`，可现场展示；仍失败切 PPT 第 8 页。
- **F5 switch 失败**：检查分支之间是否有换行、`default` 是否最后；无匹配负例报 `ValueError` 是预期；仍失败切预录。
- **F6 命名实参失败**：确认被调者是用户函数；内置报 `TypeError` 是预期；仍失败切 PPT 第 9 页。
- **F7 订单失败**：先建 `Temp\V2\demo`；检查 `sample_orders.csv` 是否存在且未被改；输出路径换 `orders-2.json`；仍失败切预录 26 B。**不现场改 CSV/解释器。**
- **F8 测试非全绿**：概率低（候选 02 基线 248/248）。记下 FAIL/ERROR 用例名，切预录截图，诚实说明「现场环境相关，会后定位」，继续。**不重跑碰运气、不改解释器。**
- **F9 被问 V2 性能/R304/Agent**：如实说「V2 R304 两窗 16/19、仍 OPEN；T25 numeric/map 已修复，recursion/noop 有残余；V2 Agent 尚未对照」；T30 的 19/19、498.9/1844.8 ms、Agent 4/4 只作历史引用。**不把 T30 数字说成 V2。**
- **F10 sortviz 失败**：同 F8，切预录；sortviz 只是回退，不是 V2 主证据。
- **F11 中文乱码**：`chcp 65001` 后重跑；或直接用编辑器打开 UTF-8 文件；仍乱码用预录。**不要以为是 JSON 算错。**
- **F12 终端卡死/无响应**：`Ctrl+C` 中断，切预录，继续下一节；绝不现场调试解释器。

---

## 6. 备份方案（答辩前必备齐）

| 备份 | 内容 | 位置建议 |
|---|---|---|
| ① PPT 备份 | `LFZ-defense.pptx` 的 **PDF 版**（防字体/排版差异；本轮未生成 PDF，需在答辩机导出） | U 盘 + 本机 |
| ② 候选备份 | 候选 02 的 `lfz.exe` 副本（1,488,384 B，SHA `7088DB02…5FBD39`） | U 盘 |
| ③ 演示源码 | `Temp\V2\demo\` 的 6 个 `.lfz` + 负例文件 | U 盘 |
| ④ 命令备份 | 本文件 §3 的可复制命令块 | 打印稿 + 记事本 |
| ⑤ 输出备份 | 步骤 2/4/5/6/8 的真实输出**预录文本 + 截图**；订单 JSON 26 B 原件 | 本机 `docs/slides/` 或 U 盘 |
| ⑥ 回退应用 | `sortviz` 预跑输出 | 临时副本 |
| ⑦ 兜底话术 | 「这点我们记录在 <对应文件> 中，会后可补充」 | `qa-prep.md` 末尾 |

**答辩前 5 分钟环境核对清单**：
- [ ] `$lfz` 指向候选 02，SHA 为 `7088DB02…5FBD39`。
- [ ] `examples\hello.lfz`、`Temp\V2\demo\*.lfz`、`app\t30_orders\sample_orders.csv`、`app\sortviz.lfz` 均存在。
- [ ] `Temp\V2\demo` 可写。
- [ ] `& $lfz test --json` 已预跑，汇总为 248/248。
- [ ] 调试范围 on/off 对比已预跑，输出与 §2 一致。
- [ ] PPT 打开确认字体/排版正常（无乱码/无溢出）；PDF 备份在答辩机导出并确认。
- [ ] 预录输出、候选 U 盘、命令打印稿就位。

---

## 7. 可核证据（2026-12-04 本轮实测 / 报告口径）

| 命令 | 实测结果 | 退出码 | 来源 |
|---|---|---|---|
| `& $lfz --version` | `lfz 2.0.0` | 0 | 本轮亲跑 |
| `& $lfz run examples\hello.lfz` | `Hello, LFZ!` | 0 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\debug_scope_on.lfz` | `debug_scope_on.lfz.(top).x: 2` + `x=2` | 0 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\debug_scope_off.lfz` | `x=2`（无日志） | 0 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\debug_scope_rich.lfz` | `total: 10` / `tags: ["paid"]` / `total=10 tags=1` | 0 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\debug_scope_return.lfz` | `early=1`（无日志） | 0 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\enum_demo.lfz` | `enum` / `paid` / `2` / `true` | 0 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\enum_missing.lfz` | `FieldError: 枚举 'Status' 没有成员 'Missing'` | 2 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\switch_demo.lfz` | `f(a)=1` / `f(z)=0` | 0 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\switch_nomatch.lfz` | `ValueError: switch 没有匹配的 case，且缺少 default（值：z）` | 2 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\named_args.lfz` | `Hello, LFZ!` / `Hi, V2!` | 0 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\named_args_builtin.lfz` | `TypeError: 内置函数 range 不支持命名参数` | 2 | 本轮亲跑 |
| `& $lfz run Temp\V2\demo\semi_not_alone.lfz` | `SyntaxError: 调试分号 ';' 必须独占一行` | 2 | 本轮亲跑 |
| `& $lfz run app\t30_orders\main.lfz -- ... --output ...` | `wrote ... (3 region(s))`；26 B；`{"东":10,"南":3,"西":5}` | 0 | 本轮亲跑（字节核对） |
| `& $lfz test --json` | `total=248 passed=248 failed=0 errored=0` | 0 | 本轮亲跑 |
| `& $lfz check Temp\V2\demo\debug_scope_on.lfz` | 零输出 | 0 | 本轮亲跑 |
| `& $lfz run --json Temp\V2\demo\debug_scope_on.lfz` | stdout `{"ok":true}`；调试日志/print 在 stderr | 0 | 本轮亲跑 |
| `& $lfz run app\sortviz.lfz` | 5 算法校验通过 | 0 | 本轮亲跑 |
| Rust `cargo test` 串行/并行 | `825 passed / 0 failed / 0 ignored`（两次） | 0 | `V2-candidate-02.md` §2 |
| 旧 229 对比 | 229 path 全在；1 条 `test_dump` ERROR→PASS；新增 19 | — | `V2-candidate-02.md` §4 |
| V2 R304 两窗 | A/B 均 16 PASS/19；无一项两窗均 FAIL；R304 OPEN | — | `V2-performance-final.md` §4–§6/§8（作者自测） |
| V2 T25 | numeric 0.9204 / map 0.9923；recursion 1.1844 / noop 1.1880 残余 | — | `V2-performance-final.md` §7（作者自测） |
| T30 CSV / R304 / Agent | 历史数字，未在 V2 重跑 | — | `T30-performance.md` / `T30-R304-revalidation.md` / `T30-agent-eval-results.md` |

> V2 性能数字来自候选 02 的 R304 两窗与 T25 微基准（作者自测，不是独立验收）；T30 数字只作历史引用。**本脚本不把 T30 数字包装成 V2 性能，也不把现场单次运行包装成中位数。**
