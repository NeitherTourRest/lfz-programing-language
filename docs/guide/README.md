# LFZ 开发者指南

> 面向**人类开发者**的 LFZ 手册。目标：让你在 **5 分钟**内装好 LFZ、跑通第一个程序、看懂常见报错。
> 权威语法/语义以 `docs/spec/` 为准；本手册只做讲解与示例，不定义新语法。
> 配套：教程 [`tutorial.md`](tutorial.md) ｜ 参考 [`reference.md`](reference.md) ｜ 错误模型 [`errors.md`](errors.md) ｜ 测试 [`testing.md`](testing.md) ｜ 语法教学网页 [`../tutorial/lfz-tutorial.html`](../tutorial/lfz-tutorial.html)（菜鸟风格单页，离线可开）
> 用 `lfz fmt` 整理文件空白与安全保存：[格式化指南](formatting.md)
> 最后更新: 2026-12-07（V2.0.1 已发布：runner 通道分离修复，语法/语义与 V2.0.0 相同） by docs-writer

---

## 1. LFZ 是什么

LFZ（读作 "elf-zee"）是一门**动态类型、表达式导向**的通用脚本语言。一句话记住它：

> **万物皆值，值皆可流；一种结构，两种面孔。**

- **万物皆值**：`if`、块、函数、数组、结构体都是值；块的值 = 最后一条表达式的值；函数体末尾表达式的值就是返回值。
- **值皆可流**：任何值都能顺 `|>` 管道流向下一个函数（见教程 Step 7）。
- **一种结构，两种面孔**：复合类型只有 `array`（有序）与 `struct`（键值）；`struct` 既能当对象用（`.字段` / 方法），也能当字典用（`["键"]`）。
- **无魔法**：条件必须是 `bool`；除了 `int → float` 加宽外无隐式转换；越界 / 缺字段 / 溢出 / 类型不符一律结构化报错。
- **仪式感**：每个 `.lfz` 文件以第一行 `#42` 起手——"宇宙的答案"，缺失即报错。

当前已实现 **79 个内置**（T30 记录解构与 CSV 候选；T29 时为 77），包括双参 range、字符串查找/补齐/子串、ord/chr、sin/cos/log/exp、contains、UTF-8 文件 IO，以及 `argv`、`jsonParse`、`jsonStringify`、`findIndex`。T27 新增 `findIndex(callback, xs)` 返回首个匹配的零基下标，未命中返回 `nil`（不是 `-1`）；T28 让独占数组的循环追加复用底层缓冲；T29 复用高阶函数回调的参数帧，减少每次调用的分配；T30 新增 `csvRead` / `csvGroupSum` 与 `let {字段: 类型} = struct` 记录解构。**V2 新增调试范围 `; … ;`、`enum`、`switch` 表达式与命名实参**（不新增内置，总数仍为 79）。签名和边界见参考 §5；相对文件路径基于进程当前工作目录。

完整形式定义见 [`docs/spec/syntax.md`](../spec/syntax.md)；语义见 [`docs/spec/semantics.md`](../spec/semantics.md)。

> **R304 口径（2026-12-05，2026-12-07 补充）**：本指南各功能页末尾的 "R304 OPEN / 仍开放" 属于该功能最后验证候选（T14–T20）的历史表述；T29 于 2026-11-21 的 19/19 也是历史基线。**V2.0.1 的 R304 仍 OPEN**（口径同 V2.0.0：两完整窗 16/19，无稳定 FAIL，绝对门槛未达；V2.0.1 只修 runner，未重跑性能），当前状态以本页与仓库根 `README.md` 顶部为准。

---

## 2. 准备环境（约 2 分钟）

当前人类向指南对应 **V2.0.1 已发布物**：`dist/lfz.exe`（1,485,824 bytes，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`，`--version` → `lfz 2.0.1`；由候选 04 冻结文件同字节复制）。annotated tag `v2.0.1`（tag 对象 `a680eec05792291c33b227350809d5148c262508`，peel `25df254`）。V2.0.1 只修测试 runner（`print`/`eprint` 分道、`expect.stderr`/`expect.msg_contains`），**解释器语法/语义未变**。`dist/lfz.exe test` 为 248/248，官方回归 Rust **841/841**（V2.0.0 为 825；见 [v2.0.1 release evidence](../reports/V2-release-evidence/v2.0.1/README.md) 与 [runner 修复独立复核](../reports/runner-fix-independent-review.md)）。**R304 OPEN**：两完整窗均 **16/19**，没有一项在两窗同时 FAIL，但绝对门槛未达；**不宣称 19/19 或“全面提速”**；V2.0.1 未重跑性能（见 [V2 最终验收](../reports/V2-final-verification.md) 与 [R304 最终复验](../reports/V2-performance-final.md)）。平台支持说明来自 **T30 历史候选**实测（2026-12-01）：**Windows 完整支持并已验收**；**Linux（WSL2 Ubuntu 24.04）已实测核心语言与黑盒**（构建成功、693 项 Rust 测试、182/182 黑盒；2026-12-06 在 V2.0.0 上复跑为 789/789 Rust、248 黑盒），`exec` / `httpRequest` 在 Linux 返回 Unsupported 诊断。仓库内已有 `dist/lfz.exe` 时，可直接使用它，不必先构建；不要误用尚未更新的全局安装。自行构建时，LFZ 解释器用 **Rust** 实现，**无第三方依赖**，需要 Rust 工具链。

- 安装 Rust：见 <https://www.rust-lang.org/tools/install>（安装后重启终端，确保 `cargo` 在 PATH）。
- 验证：`cargo --version` 能输出版本号即可。

在仓库根目录构建：

```console
$ cargo build
```

成功即得到可运行的 `lfz`（`cargo build` 输出 `Finished` 且无 error）。

> Windows 提示：若 `cargo` 找不到，把 `%USERPROFILE%\.cargo\bin` 加进 `PATH`。

---

## 3. 第一个程序（约 1 分钟）

**Step 1**：新建一个文件 `hello.lfz`，内容**恰好**两行：

```lfz
#42
print("Hello, LFZ!")
```

**Step 2**：运行它。

```console
$ cargo run --quiet -- run hello.lfz
Hello, LFZ!
```

第一行 `#42` 是文件前导，**必须**是文件第 1 行的三个字符，其后紧跟换行（详见 [`reference.md` §1](reference.md)）。
`print` 把参数按显示形式拼接后写入 stdout（`docs/spec/interface-contract.md` §10.7）。

> 仓库里已经有一个同样的样例，可以直接运行：
> ```console
> $ cargo run --quiet -- run examples/hello.lfz
> Hello, LFZ!
> ```

---

## 4. 再走一步：一个稍大的程序

把下面内容写进 `greeting.lfz`：

```lfz
#42
let name = "LFZ"
var visits = 0
visits += 1
print("你好，${name}！")
print("这是第 ${visits} 次问候。")
```

运行：

```console
$ cargo run --quiet -- run greeting.lfz
你好，LFZ！
这是第 1 次问候。
```

- `let` 声明**不可重绑定**的变量；`var` 声明**可重绑定**的变量（`docs/spec/syntax.md` §7；`docs/spec/semantics.md` §4.5.2）。
- `+=` 是复合赋值（`docs/spec/syntax.md` §7 `assign_op`）。
- `"${...}"` 是**富字符串插值**（`docs/spec/syntax.md` §2.8）。

---

## 5. 常用命令一览

| 命令 | 作用 |
|---|---|
| `cargo build` | 构建解释器 |
| `cargo run --quiet -- run <file>` | 运行一个 LFZ 脚本（`.lfz` 文件首行须 `#42`） |
| `cargo run --quiet -- run --json <file>` | 运行并以**一行 JSON** 输出执行状态/错误（机器可读） |
| `cargo run --quiet -- check <file>` | 仅检查源码语法，不执行脚本；详见§9 |
| `cargo run --quiet -- test` | 运行测试集（默认发现 `tests/**/*.lfz`，排除 `tests/fixtures`） |
| `cargo run --quiet -- test --json` | 测试的机器可读输出 |
| `cargo run --quiet -- --help` | 查看 CLI 帮助 |

> `--json` 是执行选项，可放在源码参数和脚本参数区域以外的选项位置；合法执行命令开启后 **stdout 只写 JSON**，程序输出改到 stderr（`docs/tooling/runner-contract.md` §9.3）。详见 [`errors.md` §6](errors.md)。

---

## 6. 常见错误一眼看懂

出错不会静默：LFZ 会给**类名 + 中文消息 + 位置**。下表是最容易踩的坑（完整清单见 [`errors.md`](errors.md)）。

| 现象 | 你会看到 | 正确写法 |
|---|---|---|
| 文件忘了 `#42` | `CosmosAnswerError: 你忘记了宇宙的答案` | 第 1 行写 `#42` |
| 写了单个 `;` 但与别的代码同行 | `SyntaxError: 调试分号 ';' 必须独占一行` | `;` 必须单独一行；不想调试就删掉 |
| 还在用旧 `;;` | `SyntaxError: ';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` | 改用独占行的 `;` 开、闭；或直接删除 |
| 开了 `;` 没闭合 | `SyntaxError: 调试范围未闭合：缺少配对的 ';'` | 在同一语句序列补上独占行的 `;` |
| 一行写两条语句 | `SyntaxError: 语句之间必须有换行` | 每条语句独占一行 |
| 条件不是 `bool` | `TypeError: 条件必须是 bool，得到 int` | 比较后得到 `bool`，如 `if n > 0 { ... }` |
| `let` 变量被重新赋值 | `TypeError: 不能重新赋值 let 变量 'x'；let 只锁重绑定，不锁内容` | 该变量声明处改用 `var` |
| 除以零 | `ZeroDivisionError: 除以零` | 先判除数；整数向下取整用 `div(a, b)` |
| 下标越界 | `IndexError: 下标 10 越界（长度 3）` | 检查下标范围 `[0, len-1]` |
| 函数外写 `return` | `SyntaxError: 'return' 只能出现在函数体内` | 把 `return` 放进 `fn` 体 |
| 整数溢出 | `OverflowError: 整数溢出：结果超出 i64 范围` | 用 `float` 或控制数值范围 |
| **字符串取下标** | `TypeError: 运算符 '[]' 不支持 string 与 array / struct` | 字符串**不能** `s[0]`；用 `split("", s)` 拆成字符数组 |
| 容器构造过大 | `OverflowError: 容量溢出：所需容量超出可分配上限` | 别构造超大数组/字符串；超大循环改用 `while` |
| 嵌套太深 | `SyntaxError: 嵌套深度超限（超过 1000 层）` | 拆小表达式、减少嵌套 |
| 格式宽度写了变量 | `ValueError: 格式说明符非法：'>w'` | 宽度只支持字面数字；按变量宽度用 `padEnd` / `padStart` |

关于除法：`/` **永远**返回 `float`（`7 / 2 == 3.5`）；需要整数向下取整用内置 `div(a, b)`（`div(7, 2) == 3`）；`%` 是 Python 式取模（`-7 % 3 == 2`）（`docs/spec/semantics.md` §4.2）。

> **两个最常问的点**：
> 1. **字符串不能下标**：`s[0]` 非法。按字符处理先 `split("", s)`（一次 O(n)），之后用数组下标（O(1)）。逐字符**别**用 `s = s + c`（循环里是 O(n²)），改用 map 一次构造数组或预分配后下标写入，再 join；循环 push 也是 O(n²)。详见 [`reference.md` §3.5](reference.md)、教程 Step 13。
> 2. **`assert` 的退出码看语境**：`lfz run` 下 `assert` 失败 → 错误类 → 退出 **2**；`lfz test` 下用例失败 → 退出 **1**。详见 [`errors.md` §3.4](errors.md)。

---

## 7. 接下来读什么

| 想做的事 | 读 |
|---|---|
| 跟着例子从零写一个完整小程序 | [`tutorial.md`](tutorial.md) |
| 调试范围 `; … ;`、`enum`/`switch`、命名实参 | 本页 V2 小节；[`reference.md` §3.7–§3.9](reference.md) |
| 查语法、运算符优先级、79 个内置函数 | [`reference.md`](reference.md) |
| 记录解构、读 CSV、按条件分组求和 | [`records-csv.md`](records-csv.md) |
| 搞懂 12 类错误、`Traceback`、退出码、`--json` | [`errors.md`](errors.md) |
| 写测试、跑测试、覆盖矩阵 | [`testing.md`](testing.md) |
| 权威语法 / 语义 / 接口契约 | [`../spec/`](../spec/) |

## 8. 用参数和 JSON 写可复用脚本（1.4.0）

从仓库根目录执行。`-e` 直接运行一项源码，不需要 `#42`，也不会自动打印最后表达式；要显示结果就调用 `print`：

```powershell
./dist/lfz.exe -e 'print(jsonStringify(argv()))' -- '中文' '--json' ''
```

stdout：`["中文","--json",""]`。`--` 之后每项原样交给脚本，数字和 JSON 也先是字符串；由脚本按需调用 `int` 或 `jsonParse`。文件入口同样支持 `lfz run file.lfz -- ARG...`。没有 `--` 的额外参数仍报错。

标准输入也能提供整段源码：

```powershell
'print(1 + 2)' | ./dist/lfz.exe -
```

stdout 为 `3`。stdin 源码先读到 EOF，再执行；此模式不能同时从同一 stdin 向 `input()` 提供数据。文件/`-e` 模式仍可使用 `input()`。REPL 需显式运行 `lfz repl`，见 [REPL 教程](repl.md)；无参数运行不会等待输入。

普通模式的 `print(jsonStringify(value))` 用于输出业务 JSON；CLI 的 `--json` 输出执行状态，成功时 stdout 为 `{"ok":true}`，程序的 `print` 转到 stderr。把 `--json` 放在脚本参数 `--` 之后，只会传给 `argv()`。

真实应用见 [jsonflow](../../app/README.md)：

```powershell
New-Item -ItemType Directory -Force Temp | Out-Null
./dist/lfz.exe run app/jsonflow.lfz -- app/fixtures/t12/config.json app/fixtures/t12/input.json Temp/guide-result.json
```

它读取配置和记录数组，筛选并投影字段，将结果写入指定文件。换配置和路径即可复用。另一个应用 [sortviz](../../app/README.md) 支持 `--small`、`--big`、`--seed` 和 `--no-frames`，不再需要改源码常量。

## 9. 先检查语法，再运行

`lfz check` 只加载、词法分析、解析源码并做现有AST深度检查；不执行LFZ程序。可从文件、单项代码或stdin检查：

```powershell
./dist/lfz.exe check examples/hello.lfz
./dist/lfz.exe check -e 'print(1 / 0)'
'print("中文")' | ./dist/lfz.exe check -
./dist/lfz.exe check --json examples/hello.lfz
```

前三条成功时双流均空、退出0；第二条不会触发除零，也不会打印。最后一条stdout恰一行 `{"ok":true,"mode":"check","executed":false}`，stderr空。`check`通过只说明语法有效，不保证名称、类型、数据或文件路径在运行时正确。它不会执行源码里的输出、输入、文件写入或无限循环；读取待检查源码及stdin仍是宿主IO，不是安全沙箱或零IO保证。

可按退出码显式衔接运行：

```powershell
./dist/lfz.exe check examples/hello.lfz
if ($LASTEXITCODE -eq 0) { ./dist/lfz.exe run examples/hello.lfz }
```

check不接收脚本参数，CODE外的 `--`（即使空尾）会报参数错误；运行时参数放到后续run。`check --help`同样拒绝，帮助用 `lfz --help`。合法输入加 `--json` 才保证一个结果对象；参数错误仍写stderr用法文本、stdout空、退出2。文件前导及完整边界见 [参考§8](reference.md#8-非执行语法检查命令) 与 [错误§9](errors.md#9-check的语法诊断与参数错误)。

## T15：把可恢复错误变成结果

T15 时为 73 内置（T30 起总计 79），新增 `attempt(f)`，不新增try/catch文法。常用写法 `attempt(() => jsonParse(text))`；先用 `lfz check` 检查语法，再运行脚本。检查通过不保证回调可成功运行。[错误恢复教程](error-recovery.md)演示混合好坏JSON批处理，精确语义以[规范§18](../spec/semantics.md)为准。T15 时 R304 仍开放（项目级 R304 已由 T29 通过）；不由新增功能推断性能提升。

## T16-C 本地模块

本地相对import/export、先check完整依赖图再执行及三文件例子见[模块教程](modules.md)。C候选按单session初始化和home globals执行；最终实跑证据另列，不能用旧B二进制声称模块运行完成。

## T17 执行限额

Agent脚本可先check再用--max-steps N/--timeout-ms N运行，默认unlimited；第13类ExecutionLimitError不会被attempt吞掉。语法、零边界、协作式时间与host取消规则见[执行限额指南](execution-limits.md)。

## T18-A 受控子进程

T18-A 时为 74 内置（T30 起总计 79），新增exec(argv,timeoutMs,maxOutputBytes)，默认禁用，需要run显式--allow-process；Windows已验，非WindowsUnsupported。先check再授权run，见[受控子进程](subprocess.md)。

## T18-B HTTP

HTTP使用独立--allow-http显式授权，六参httpRequest返回status/headers/body三字段，T18-B 时为 75 内置（T30 起总计 79）。先check再run，见[HTTP指南](http.md)，不继承--allow-process权限。
## T19 有界逐行与JSONL

T19提供有界forEachLine(callback,maxLineBytes,path)，支持data-last管道与JSONL组合，T19 时为 76 内置（T30 起总计 79）、13 错误类。先check再run，见[逐行教程](line-processing.md)；新增示例已在最终候选实跑，旧readFile不变。

## T20 持久 REPL

`lfz repl` 的多行、错误恢复、真实 cell 来源、共享 stdin、命令/限额与容量边界见 [REPL 教程](repl.md)。T20 当时暂缓实现 formatter。T21 的空白格式化见 [格式化指南](formatting.md)。T20 最终候选验证见 [T20 人类指南证据](../reports/T20-guide-evidence.md)。

## V2 语言身份：`; … ;`、`enum`/`switch`、命名实参

V2 是人类向指南当前对应的语言版本。四件事先记住：

1. **`;` 只用于调试范围**，开、闭都独占一行；它不是语句分隔符。
2. 旧 `;;`（全量变量快照）已删除，只剩迁移报错。
3. `enum` 的成员值是 `string`；`switch` 是表达式，首匹配、无贯穿。
4. 命名实参只支持用户函数 / lambda / 方法，内置函数暂不支持。

### 调试范围 `; … ;`

```lfz
#42
var total = 0
;
total = 10
;
print(total)
```

保存为 `v2_guide.lfz` 后运行，stdout：

```console
v2_guide.lfz.(top).total: 10
10
```

- 第一行是**写入日志**：`<文件名>.(<作用域>).<变量名>: <值>`，ASCII 冒号加一个空格。
- 第二行才是 `print(total)`。
- 范围**不创建作用域**；`total` 在闭合后仍然可用。加/删 `;` 除日志外不改变程序结果。
- 只记录数据变量；函数名、结构体名、枚举名、`import` 别名、形参、`for` 变量、`self` 不记录。
- `return` / `break` / `continue` 或运行时错误从范围内直接穿出时，**不打印日志**。
- 空日志输出零行；同一变量多次写只一行，值取最后一次。

### `enum`

```lfz
#42
enum Status {
    Paid = "paid",
    Void = "void",
}
print(Status.Paid)
print(type(Status))
print(len(Status))
print(has("Void", Status))
```

stdout：`paid`、`enum`、`2`、`true`。成员值就是普通字符串：`Status.Paid == "paid"`。枚举不可重赋值，成员不可修改；`for x in E`、`keys/values/entries`、`del` 与 `jsonStringify(E)` 都不支持（成员本身可以序列化）。

### `switch`

```lfz
#42
enum Status {
    Paid = "paid",
    Void = "void",
}
fn label(s) {
    switch s {
        case Status.Paid { "已付款" }
        case Status.Void { "已作废" }
        default { "未知" }
    }
}
print(label("paid"))
print(label("other"))
```

stdout：`已付款`、`未知`。`switch` 是表达式，可作为 `let` 右值或函数尾表达式；首匹配后**不贯穿**，所以分支里**不要写 `break`**。无匹配且无 `default` → `ValueError`；`default` 必须最后且至多一个。

### 命名实参

```lfz
#42
fn area(width, height) => width * height
print(area(height: 3, width: 4))
```

stdout：`12`。位置实参必须全部写在命名实参之前；未知名字、重复指定、缺参都是 `TypeError`。内置函数暂不支持命名实参（`len(x: xs)` → `TypeError: 内置函数 len 不支持命名参数`）。

> 以上示例已在 V2.0.0 发布物（SHA-256 `7088DB02…FBD39`）上实跑，完整命令与输出见 [V2 人类向指南证据](../reports/V2-human-guide-evidence.md)；V2.0.1 未改语言语义（`docs/spec/` 零改动，当前 dist 为 `E53AB450…`）。权威规则见 [V2 契约](../spec/V2-contract.md)、`syntax.md` §31–§33、`semantics.md` §31–§33。

## T30 记录解构与 CSV

T30 新增**检查型记录解构** `let {字段: 类型} = structExpr`：右值单次求值，只接受 `int`/`float`/`string`/`bool` 四种精确类型，不做隐式转换；缺字段/类型错在字段名处报错；全部通过才一次发布，失败不半发布。另新增两个 CSV 内置：`csvRead(path)` 全量返回 struct 数组（值全部是 `string`），`csvGroupSum(config, path)` 在配置预检后用 where 筛选、只解析匹配行的 `i64` 金额并分组求和，返回分组 struct。完整语法、边界、错误与可运行示例见 [记录解构与 CSV 指南](records-csv.md)；权威细则见 [T30 契约](../spec/T30-contract.md)。示例已在固定功能候选 02 实跑，证据见 [T30 人类指南证据](../reports/T30-human-guide-evidence.md)。
