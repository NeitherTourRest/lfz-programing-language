# 记录解构与 CSV 内置（T30）

> 面向人类开发者。本页讲两件配套的事：**记录解构**（把 struct 里的字段一次检查、一次绑定）与 **CSV 内置**（`csvRead` / `csvGroupSum`，把 CSV 读成 struct 数组或直接按条件分组求和）。
> 语法/语义权威：[`docs/spec/syntax.md`](../spec/syntax.md) §30、[`docs/spec/semantics.md`](../spec/semantics.md) §30、[`docs/spec/interface-contract.md`](../spec/interface-contract.md) §30 与 [`docs/spec/T30-contract.md`](../spec/T30-contract.md)。本页只做讲解与实跑示例，不定义新语法。
> 配套：[开发者指南](README.md) ｜ [语言参考](reference.md) ｜ [错误模型](errors.md) ｜ [示例应用](../../app/t30_orders/README.md)
> 最后更新：2026-12-07（当前发布物 V2.0.1；runner 修复，语言未变）。
>
> **当前发布物（V2.0.1）**：`dist/lfz.exe`（1,485,824 bytes，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`，`--version` → `lfz 2.0.1`）。V2 **未改 CSV 内置**；本页 REPL 迁移片段已在 V2.0.0 发布物（SHA-256 `7088DB02…FBD39`）上复跑，记录见 [`docs/reports/V2-human-guide-evidence.md`](../reports/V2-human-guide-evidence.md)；V2.0.1 只修 runner，解释语义未变。
>
> **历史基线（CSV 主示例）**：T30 固定功能候选为历史基线，归档在 `dist/archive/lfz-v1.4.0.exe`（1,209,344 bytes，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`）。本页 CSV 主示例（`csvRead` / `csvGroupSum` 及错误、边界）是 **T30 历史实跑结果**，**未在 V2 候选 02 重跑**；因 V2 未改 CSV 内置，保留为历史基线。

---

## 1. 记录解构是什么

平时从一个 struct 里取字段，得在读取处逐个写 `row.amount`、`row.status`——字段名和类型散落在各处。

**记录解构**把「取哪些字段、各是什么类型」写在**一条 `let` 语句**里，一眼就能看见依赖：

```lfz
let {amount: string, status: string} = row
```

它的价值不是省字，而是**防错**：

- 字段名和类型在源码里**显式可见**，读代码的人不用猜 `row` 里有什么。
- 缺字段、类型不符会在**声明处**立即报错，而不是等后面用错才发现。
- 一次检查、一次发布：只有**全部字段都对**，新名字才一起出现；失败不会留下半套绑定。

> 记录解构**不是**类型声明系统，也不做 schema 校验；它只检查「这一次取到的 struct 实例」的字段。struct 模板（`struct` 声明本身）不是实例，不能作为右值。

---

## 2. 语法

四条文法规则（照抄 [`syntax.md` §30](../spec/syntax.md)）：

```ebnf
decl_stmt     = ( "let" | "var" ) , IDENT , "=" , expression | record_decl ;
record_decl   = "let" , "{" , record_bindings , "}" , "=" , expression ;
record_bindings = record_binding , { "," , record_binding } , [ "," ] ;
record_binding  = IDENT , ":" , record_type ;
record_type     = "int" | "float" | "string" | "bool" ;
```

记住这几条：

- 只能以 **`let`** 开头。`var {x: int} = row` 不是记录解构：它在 `{` 处按普通声明报 `SyntaxError: 这里期待 变量名，但得到 '{'`。
- 类型标签只有四种：**`int` / `float` / `string` / `bool`**，**区分大小写**。它们是 IDENT 的上下文拼写，不是新关键字，也不是表达式。
- 字段写法是「字段名 `:` 类型」，逗号分隔，**允许末尾多一个逗号**。
- 不支持：空模式 `{}`、重复字段名、字符串键、别名、默认值、嵌套、剩余字段（`...`）。

---

## 3. 第一个例子：把订单行取成有名字的字段

CSV 读出来的每一行都是 struct，字段值全是 `string`（见 §9）。下面先把一行订单解构出来，再显式把金额转成 `int`：

```lfz
#42
let row = {region: "east", amount: "12", paid: true}
let {region: string, amount: string, paid: bool} = row
print(region)
print(int(amount) + 1)
print(paid)
```

输出（实跑）：

```console
east
13
true
```

注意 `amount` 解构出来是 `string`（`"12"`），`int(amount)` 才得到整数。记录解构**不会**替你做转换。

---

## 4. 四种精确类型，不做隐式转换

```lfz
#42
let row = {i: 7, f: 1.5, s: "ok", b: false}
let {i: int, f: float, s: string, b: bool} = row
print(i + 1)
print(f)
print(s)
print(b)
```

输出（实跑）：

```console
8
1.5
ok
false
```

类型是**精确匹配**的：`int` 标签只接受 `int`，`float` 只接受 `float`，`bool` 不是 `int`，也不会把 `"12"` 自动变成 `12`。把 `float` 解构成 `int`：

```lfz
#42
let {f: int} = {f: 1.5}
```

报错（实跑，`^` 指向字段名 `f`）：

```text
  File "dist/rec_nowiden.lfz", line 2, in <module>
    let {f: int} = {f: 1.5}
         ^
TypeError: 记录解构字段 'f' 期待 int，得到 float
```

---

## 5. 单次求值、失败不半发布

### 5.1 右值只算一次

右值表达式在**旧环境**里只求值一次，然后才按模式检查字段：

```lfz
#42
var calls = 0
fn makeRow() {
    calls += 1
    {amount: "12"}
}
let {amount: string} = makeRow()
print(calls)
print(int(amount))
```

输出（实跑）：

```console
1
12
```

`calls` 是 `1`，说明右值没有被重复求值。

### 5.2 缺字段与类型错，都定位到字段名

缺字段用原 `FieldError`，位置在**字段名**：

```lfz
#42
let {note: string} = {amount: "12"}
```

```text
FieldError: 结构体没有字段 'note'
```

类型错用 `TypeError`，位置同样在**字段名**（§4 已示）。右值根本不是 struct 实例时：

```lfz
#42
let {amount: string} = [1, 2]
```

```text
TypeError: 记录解构需要 struct 实例，得到 array
```

### 5.3 失败不留下半套绑定

一次解构里只要有一个字段失败，**所有**新名字都不会发布；旧绑定和旧闭包 cell 也不变。在 REPL 里可以直接看到。输入（逐行）：

```text
let x = 1
let {x: int, y: string} = {x: 2, y: 3}
print(x)
:quit
```

实际结果（stdout / stderr 分开）：

```text
# stdout
1

# stderr
TypeError: 记录解构字段 'y' 期待 string，得到 int
```

`x` 仍是 `1`，`y` 也没有出现。失败前右值已经发生的副作用**不会回滚**——这保证的是「绑定发布的原子性」，不是事务。

> REPL 会话曾出错，退出码为 `2`；这是 REPL 的既有行为。

---

## 6. 闭包捕获边界：全局动态查名，局部保留旧 cell

解构成功会新增不可重绑定槽，并遮蔽同层/外层同名绑定。但闭包捕获规则的既有边界不变：

- **入口顶层 / 模块 globals / REPL 根环境**的函数按 home 动态查**当前**全局绑定，所以旧函数会看到解构后的新值。
- **函数内实际捕获的局部**仍保留旧 cell，不会被解构的新槽替换。

下面同一段逻辑在两处得到不同结果（实跑）：

```lfz
#42
let x = 1
fn old() => x
let {x: int} = {x: 2}
print(old())
fn localCase() {
    let x = 1
    fn oldLocal() => x
    let {x: int} = {x: 2}
    oldLocal()
}
print(localCase())
```

```console
2
1
```

第一行 `2` 是全局动态查名；第二行 `1` 是局部捕获旧 cell。不要用一个「全局快照」的直觉去理解它。

---

## 7. 常见写法错误

| 写法 | 结果（实跑） | 正确写法 |
|---|---|---|
| `let {x: int, x: int} = {x: 1}` | `SyntaxError: 记录解构重复绑定：x`（第二个名字处） | 每个字段名只写一次 |
| `let {x: array} = {x: []}` | `SyntaxError: 记录解构不支持类型标签：array` | 只用 `int/float/string/bool` |
| `let {} = {}` | `SyntaxError: 这里期待 记录字段，但得到 '}'` | 至少写一个字段 |
| `let {amount: int} = {amount: "12"}` | `TypeError: 记录解构字段 'amount' 期待 int，得到 string` | 先 `amount: string`，再 `int(amount)` |
| `var {x: int} = row` | `SyntaxError: 这里期待 变量名，但得到 '{'` | 记录解构只能用 `let` |
| `let {"name": string} = row` | `SyntaxError: 这里期待 记录字段，但得到 '"'` | 用裸 IDENT：`name: string` |
| `let {x: int = 1} = row` | `SyntaxError: 这里期待 '}'，但得到 '='` | 不支持默认值；先取字段再自行补值 |

末尾逗号是合法的，可以逐行写：

```lfz
#42
let row = {region: "east", amount: "12"}
let {
    region: string,
    amount: string,
} = row
print(region)
```

输出（实跑）：`east`。

---

## 8. CSV 内置一览

T30 新增两个内置（内置总数 77 → **79**），都只接受**普通直接调用**或**管道脱糖**，**不能**当作一等函数值传来传去：

| 内置 | 签名 | 返回 |
|---|---|---|
| `csvRead` | `csvRead(path) -> array[struct]` | 每条数据记录一个匿名 struct，字段顺序=标题顺序，**值全是 `string`** |
| `csvGroupSum` | `csvGroupSum(config, path) -> struct` | 按 `config` 筛选、分组、求和，键是分组原文字符串，值是 `i64` |

两个都是 data-last，可写管道：`"orders.csv" |> csvRead`、`"orders.csv" |> csvGroupSum(config)`。管道写法已用实际路径实跑（§9/§10，证据报告 #20）。

但裸名不能取值：`let f = csvRead` 报 `NameError`（已实跑）。按契约，把它们经非直接路径当回调调用，也会在 arity 检查前以 `TypeError` 拒绝。

### 8.1 `csvGroupSum` 的 config

`config` 是一个**普通 struct 表达式**，必须恰好有四个 `string` 字段：

| 键 | 含义 |
|---|---|
| `whereField` | 用哪一列做筛选 |
| `equals` | 筛选列的精确匹配值（区分大小写，不 trim） |
| `groupField` | 按哪一列分组 |
| `sumField` | 对哪一列求和（i64 十进制） |

预检在打开文件**之前**按固定顺序进行：参数个数 → `config` 是 struct 实例、`path` 是 string → 四个必需键是否存在（按上面顺序）→ 是否有多余字段 → 四个值是否都是 `string` → 路径是否含 NUL。所以**配置错永远不会先碰文件**：

```lfz
#42
csvGroupSum({}, "dist/does-not-exist.csv")
```

```text
ValueError: CSV 配置缺少字段：whereField
```

```lfz
#42
csvGroupSum(
    {whereField: "status", equals: "paid", groupField: "region", sumField: "amount", debug: true},
    "dist/orders.csv"
)
```

```text
ValueError: CSV 配置含多余字段：debug
```

```lfz
#42
csvGroupSum(
    {whereField: 1, equals: "paid", groupField: "region", sumField: "amount"},
    "dist/orders.csv"
)
```

```text
TypeError: CSV 配置字段 'whereField' 必须是 string，得到 int
```

> 配置是已有 struct，字面量重复键仍按原「末次覆盖」规则；预检只看最终对象。选择器不要求互异，也不要求非空。

---

## 9. `csvRead`：全量 struct 数组，值全是 string

准备一份 CSV（`dist/orders.csv`）：

```csv
region,amount,status
东,12,paid
西,not-an-int,void
东,-2,paid
南,3,paid
```

```lfz
#42
let rows = csvRead("dist/orders.csv")
print(type(rows))
print(len(rows))
let {region: string, amount: string, status: string} = rows[0]
print(region)
print(type(amount))
print(int(amount) + 1)
print(status)
```

输出（实跑）：

```console
array
4
东
string
13
paid
```

要点：

- 返回 **array**，按输入记录顺序；每条记录一个**全新匿名 struct**，字段顺序=标题顺序。
- 所有值都是 `string`，包括 `"12"`、`"true"`、空串。**不推断**数字/bool/nil。
- 只有标题、没有数据记录 → `[]`（实跑：`csvRead` 对仅标题文件返回 `[]`）。空文件不是 `[]`，而是缺标题的 `ValueError: CSV 错误（记录 1，行 1，字节列 1，字段 1，字节偏移 0）：缺少标题记录`。
- **全量物化**：整个文件的结果都在内存里，空间随文件增长。**不要**把 `csvRead` 用在大文件上做流式处理——它不是流式 API。

---

## 10. `csvGroupSum`：先筛后解析，分组返回 struct

同样的 `orders.csv`，按 `status == "paid"` 筛选、按 `region` 分组、对 `amount` 求和：

```lfz
#42
let totals = csvGroupSum(
    {whereField: "status", equals: "paid", groupField: "region", sumField: "amount"},
    "dist/orders.csv"
)
print(jsonStringify(totals))
```

输出（实跑）：

```console
{"东":10,"南":3}
```

为什么 `西` 那行（`not-an-int`）没有让程序失败？因为它的 `status` 是 `void`，**不匹配** `paid`；`csvGroupSum` **先比较 where，只有匹配行才解析金额**。未匹配行的金额不转换，但它的 CSV 格式/列数仍然必须合法。

### 10.1 返回的是分组 struct

`totals` 是一个匿名 struct：键是分组原文，值是 `i64`。`jsonStringify` 按 **UTF-8 字节序**输出键，所以 JSON 顺序与「首次出现顺序」无关。下面故意让首次出现顺序为 `西,东,南`；把下面的 CSV 保存为 `dist/order2.csv`：

```csv
region,amount,status
西,1,paid
东,2,paid
南,3,paid
```

```lfz
#42
let totals = csvGroupSum(
    {whereField: "status", equals: "paid", groupField: "region", sumField: "amount"},
    "dist/order2.csv"
)
print(jsonStringify(totals))
```

输出（实跑）：

```console
{"东":2,"南":3,"西":1}
```

JSON 仍是 `东 < 南 < 西` 的字节序。**不要**依赖 JSON 的键顺序去表达业务顺序。

### 10.2 空结果、零和组

- 无匹配或只有标题 → `{}`。
- 零和组**保留**，不会因为合计为 `0` 被删掉。

把下面的 CSV 保存为 `dist/zero.csv`：

```csv
region,amount,status
north,5,paid
north,-5,paid
```

```lfz
#42
let totals = csvGroupSum(
    {whereField: "status", equals: "paid", groupField: "region", sumField: "amount"},
    "dist/zero.csv"
)
print(jsonStringify(totals))
```

输出（实跑）：`{"north":0}`。

仅标题文件的实跑结果：

```console
[]
{}
```

（第一行是 `csvRead` 的 `[]`，第二行是 `csvGroupSum` 的 `{}`。）

### 10.3 金额的 i64 规则

`sumField` 的原文按下列规则转成 `i64`：

1. 先做 Unicode `trim`（去掉两端空白）。
2. 可选一个 `+` 或 `-`，只能出现一次。
3. 至少一个 ASCII `0..9`。
4. **禁止**下划线、小数点、指数、十六进制、非 ASCII 数字和内部空白。
5. 范围 `-9223372036854775808 .. 9223372036854775807`。

非法/空/转换越界 → `ValueError`（`CSV 错误 ... 字段不是合法 i64 十进制整数`）：

```text
ValueError: CSV 错误（记录 3，行 3，字节列 6，字段 2，字节偏移 39）：字段不是合法 i64 十进制整数
```

求和按输入顺序 `checked_add`，**任何中间溢出立即失败**，不会等最后抵消：

```csv
region,amount,status
a,9223372036854775807,paid
a,1,paid
```

```text
OverflowError: CSV 求和超出 i64 范围（记录 3，行 3，字节列 3，字段 2，字节偏移 50）
```

---

## 11. 错误与资源边界

### 11.1 错误类不新增

T30 **不新增错误类**，CSV 错误落到既有类：

| 场景 | 错误类 | 例子（实跑消息） |
|---|---|---|
| 配置缺键 / 多键 | `ValueError` | `CSV 配置缺少字段：whereField` / `CSV 配置含多余字段：debug` |
| 配置值非 string | `TypeError` | `CSV 配置字段 'whereField' 必须是 string，得到 int` |
| CSV 数据格式/标题/列数/UTF-8 | `ValueError` | `CSV 错误（记录 2，行 2，字节列 1，字段 1，字节偏移 4）：字段数不匹配：期待 2，得到 1` |
| 缺少选择列 | `ValueError` | `CSV 错误（记录 1，行 1，...）：标题缺少字段：total` |
| 金额非法 | `ValueError` | `CSV 错误（...）：字段不是合法 i64 十进制整数` |
| 求和中间溢出 | `OverflowError` | `CSV 求和超出 i64 范围（...）` |
| 路径含 NUL | `ValueError` | `CSV 路径不能包含 NUL` |
| 文件不存在/不可读/非普通文件 | `IOError` | `无法读取 CSV：<path>` |
| 裸名当一等值 | `NameError` | `未定义的名字 'csvRead'` |

> 取消 / 截止仍是 `ExecutionLimitError`，不能被 `attempt` 捕获（契约 §6/§8）。两个 CSV 名称不是一等内置值：`let f = csvRead` 报 `NameError`；把它们经非直接路径当回调调用时，按契约在 arity 检查前以原 `BadOperands(op=名称, lt="function", rt="evaluator context")` 拒绝。

几条容易误解的：

- 数据位置（记录/行/字节列/字段/字节偏移）只出现在 **message** 里；脚本错误的 **source/span 仍是 LFZ 调用点**，不会把 CSV 文件当脚本来报。
- 列是**字节列**，不是 Unicode 字符列；这和源码列号是两套口径。
- 两个内置对同一个 CSV 缺陷，在「消费到同一位置」时给同一条 `CsvData`；但聚合会在很早的业务错误处停下，不保证和 `csvRead` 的尾部错误相同。

### 11.2 `check` 不执行 IO

`lfz check` 只做加载/词法/语法/AST 深度检查，**不会执行** `csvRead`/`csvGroupSum`，所以检查一个读取不存在文件的脚本也会成功：

```lfz
#42
let rows = csvRead("dist/does-not-exist.csv")
print(rows)
```

```console
$ lfz check dist/csv_check_noio.lfz
(无输出，退出 0)

$ lfz check --json dist/csv_check_noio.lfz
{"ok":true,"mode":"check","executed":false}
```

（把上面的代码保存为 `dist/csv_check_noio.lfz`。）

检查通过只说明语法有效，不保证文件存在、CSV 合法或金额可转换。`check` 自己也仍要读取**待检查源码**，这不是安全沙箱。

### 11.3 内存、取消与硬实时：如实说明

- `csvRead` **全量物化**，结果数组随文件增长。
- `csvGroupSum` **不保存历史记录/行数组**，但也不是「任意输入恒定内存」：它需要标题、当前记录、不同分组键与合计、8 KiB 缓冲；内存随**不同分组数**增长。
- CSV 解析只协作检查**取消 / 截止（deadline）**，不按字节或记录扣 AST 步。同步的 OS `open`/`read`、单次哈希/分配、单次字符串比较**不能被强制中断**。
- 不承诺**硬实时**或固定时限；不提供锁、快照、事务或沙箱。
- 只处理**普通文件**；路径相对进程当前工作目录，不相对模块；与 `forEachLine`/`readFile` 一样存在 TOCTOU（检查与打开之间文件可能被换掉）与读中变更边界。
- 失败时整次调用不返回部分数组/合计；但右值或此前语句已发生的副作用**不回滚**。取消不向脚本发布部分成功值。

> 本页不提供、也不暗示任何 CSV 性能优势结论；T30 的性能与 Agent 收益需独立测量，未在本页声明。

---

## 12. 一个完整的小脚本：筛选后写 JSON

把 §10 的汇总写成文件并读回（沿用 §9 的 `dist/orders.csv`；JSON 本身无尾换行）：

```lfz
#42
let totals = csvGroupSum(
    {whereField: "status", equals: "paid", groupField: "region", sumField: "amount"},
    "dist/orders.csv"
)
writeFile("dist/totals.json", jsonStringify(totals))
print(readFile("dist/totals.json"))
```

输出（实跑）：`{"东":10,"南":3}`，写入的文件内容为 `{"东":10,"南":3}`（18 字节，无尾换行）。

想要命令行版本、参数解析和独立 Python oracle，见示范应用 [`app/t30_orders/README.md`](../../app/t30_orders/README.md)。

---

## 13. 常见问题

**Q：为什么 `csvRead` 读出来的数字是字符串？**
A：契约规定 CSV 字段**一律 string**，不做类型推断。需要算术就显式 `int(amount)` 或 `float(amount)`。

**Q：为什么 `let {amount: int} = rows[0]` 报错？**
A：`rows[0].amount` 是 `"12"`（string），精确类型不匹配。改成 `amount: string`，再 `int(amount)`。

**Q：筛选值能忽略大小写或空格吗？**
A：不能。`equals` 是**完全相等**，无 trim、无大小写折叠、无 Unicode 归一化。需要宽松匹配请自己在 LFZ 侧预处理（例如先 `trim` 再比较）。

**Q：`csvGroupSum` 会把整张表读进内存吗？**
A：不会保存全部行，但它会保留不同分组键与合计，内存随分组数增长；不是流式恒定内存，也不是把文件「零拷贝」映射。

**Q：CSV 里的错误能被 `attempt` 捕获吗？**
A：普通的配置/数据/IO/类型错误可以。取消与截止（`ExecutionLimitError`）不能。

**Q：能用 `csvRead` 处理几十 GB 的文件吗？**
A：不建议。它全量物化。大文件应改用 `csvGroupSum` 做聚合，或 `forEachLine` 自己逐行处理（受其行字节上限约束）。

---

## 14. 下一步

- 想系统查语法与全部内置：[语言参考](reference.md)。
- 想搞懂错误格式、退出码与 `--json`：[错误模型](errors.md)。
- 想看一个带参数解析、独立 oracle、错误分支的真实应用：[t30_orders](../../app/t30_orders/README.md)。
- 权威细节：[T30 契约](../spec/T30-contract.md)。
