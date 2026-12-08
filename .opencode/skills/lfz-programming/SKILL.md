---
name: lfz-programming
description: 编写或调试 LFZ 2.0.1+ 程序时使用。提供语法速查、错误类、内置函数签名、data-last 管道、常见陷阱、可运行示例与交付前自检清单。
---

# LFZ 编程指南（面向编程 Agent）

本文件独立指导编程 Agent 编写 LFZ 程序，不依赖其他指南、项目文件或特定机器环境。语法以 LFZ 2.0.1 为准；如果能够调用 LFZ 解释器，按下述命令检查并运行，不能运行时明确说明未经实跑。

> **硬纪律**：只使用本指南列出的语法与内置函数。指南没写的写法，视为 LFZ 不存在。
> 不要用 Python / C / JavaScript 的规则补全 LFZ；LFZ 在多处刻意不同（见 §7）。
> 拿不准时，参考本文件 §8 的完整示例，或改用更保守的写法。

---

## 0. 标准工作流（照做，不跳步）

1. **写头**：每个 `.lfz` 文件第一行恰好是 `#42`，后接一个换行（见 §1）。
2. **查名字**：变量、类型、控制流看 §2–§5；内置函数查本文件 §5。
   查不到的名字 = 不存在，不要猜。
3. **写代码**：一条语句一行；把 §7 的 24 条陷阱当负面清单逐条回避。
4. **静态检查**：`lfz check 文件.lfz`。exit 0 才继续；check 只解析，不执行。
5. **实跑**：`lfz run 文件.lfz`。核对 stdout、stderr、退出码；成功场景必须 exit 0。
   失败（exit 2）→ 按 §6 错误类定位 → 修改 → 重跑。**没跑过 = 没写完。**
6. **自检**：逐条过 §9 清单，全过后再交付；解释器不可用时不要编造运行结果。

常用命令（把 `lfz` 换成你的解释器路径即可）：

```text
lfz check FILE.lfz
lfz run FILE.lfz
lfz run FILE.lfz -- ARG1 ARG2     # -- 之后的参数传给 argv()
lfz -e 'print(1 + 1)'             # 直接执行片段；不要求 #42
lfz -                             # 从 stdin 读整段源码；不要求 #42
lfz fmt FILE.lfz                  # 格式化结果写 stdout，不改文件
lfz repl                          # 交互模式
```

上述 `lfz` 仅表示可用的解释器命令，不要求特定路径或安装方式。
退出码：`0` 成功；`1` 仅用于 `lfz test` 的用例失败；`2` CLI / 语法 / 运行时错误。

---

## 0.1 最容易犯的错误（先看这张表）

| 错误写法 | 结果 | 正确写法 |
|---|---|---|
| 首行不是恰好 `#42` | `CosmosAnswerError` | 首行只写 `#42`，下一行再写代码 |
| `let x = 1; let y = 2` | `SyntaxError` | 一条语句一行；`;` 只用于调试范围 |
| 用 `;;` | `SyntaxError`（已废止） | 用独占一行的 `; … ;`，或直接 `print` |
| `7 / 2` 期待 `3` | 得到 `3.5` | 整除用 `div(7, 2)` |
| `if 1 { … }` | `TypeError` | 条件必须是 `bool`：`if x != 0 { … }` |
| `let a = 1` 后 `a = 2` | `TypeError` | 需要重绑定就用 `var a = 1` |
| `"a" + 1` | `TypeError` | 显式 `str(1)` 后再拼接 |
| `s[0]`（`s` 是 string） | `TypeError` | 先 `split("", s)`，再对数组索引 |
| `push(v, xs)` 后以为 `xs` 变了 | `xs` 不变 | 接收返回值：`let ys = push(v, xs)` |
| `xs \|> f(a)` 以为 `f(xs, a)` | 实际 `f(a, xs)` | 管道是 data-last；要指定位置用 `_` |
| `fn f() => { k: 1 }` 以为返回 struct | 实际是块 | 返回 struct 用 `=> ({ k: 1 })` |
| `f(a: 1, 2)` | `SyntaxError` | 位置实参全部在前：`f(2, a: 1)` |

---

## 1. 源文件与词法

### 1.1 `#42` 文件头

- 仅对扩展名为 `.lfz`（ASCII 大小写不敏感）的文件生效。
- 第一行必须**恰好**是三个字符 `#42`，后接 `\n`、`\r\n` 或 `\r`。
- 允许文件开头有 UTF-8 BOM（`EF BB BF`），跳过 BOM 后再检查 `#42`。
- 空文件、只有 `#42` 没有换行、`# 42`、`#42 `、前导空行/空格/Tab 都报
  `CosmosAnswerError: 你忘记了宇宙的答案`。
- `-e`、stdin、REPL 源码**不需要**也不消费 `#42`。
- `#` 只允许出现在 `.lfz` 首行前导位；字符串、注释、格式说明符里的 `#` 是普通字符。

```lfz
#42
print("Hello, LFZ!")
```

### 1.2 编码、注释、空白

- 源文件必须是 UTF-8；`\n`、`\r\n`、`\r` 均可作为行终止符。
- 行注释 `// …`；块注释 `/* … */`，**不可嵌套**，未闭合到 EOF 报 `SyntaxError`。
- 换行终结语句。需要跨行时，把表达式放进 `()`、`[]` 或字面体 `{}` 内；
  行尾挂运算符、行首用 `.` 或 `|>` 续行都不合法。

### 1.3 标识符与保留字

保留字（不能作变量名、字段名、命名实参名）：

```text
let var fn return if else while for in break continue
struct true false nil self switch enum
```

`case`、`default` 只在 `switch` 分支位置是关键字；其他位置可作普通标识符。
字段名撞保留字时用字符串键：`r["self"]`、`{ "switch": 1 }`。

### 1.4 字面量

```lfz
42          -7          0xFF        0b1010      0o755       1_000
3.14        2.5e-3      1e10
"text"      "a\nb"      "x = ${1 + 2}"
true        false        nil
[1, 2, 3]   { name: "Ada", score: 90 }
```

- 字符串**只有双引号**，没有单引号。
- 转义仅支持：`\n`、`\t`、`\r`、`\\`、`\"`、`\e`（ESC）、`\$`。
  其他转义（如 `\q`、`\{`）→ `SyntaxError`。
- 字符串内 `{`、`}` 是普通字符；插值写作 `"${表达式}"`。
- 插值内是 CODE 模式：字符串用普通双引号，**不能换行**，不能写 `\"`。

### 1.5 格式说明符

写在 `${}` 内、紧跟 `:`：

```lfz
"${"ab":<5}"      // [ab   ]
"${"ab":>5}"      // [   ab]
"${"ab":^5}"      // [ ab  ]
"${42:0>5}"       // [00042]
"${f:.2f}"        // 两位小数
"${n:05d}"        // 宽度 5、前导零
"${n:x}"          // 十六进制
```

宽度必须是字面数字；`${"ab":>w}` 报 `ValueError`。动态宽度用 `repeat` / `padStart` 手工补。

---

## 2. 值与类型

| 类型 | 字面量 / 构造 | 说明 |
|---|---|---|
| `int` | `1`、`-2`、`0xFF` | 有符号 64 位；溢出报 `OverflowError` |
| `float` | `1.0`、`2.5e-3` | IEEE-754 双精度；显示整值时补 `.0` |
| `string` | `"abc"` | 不可变；不可下标 |
| `bool` | `true`、`false` | 条件与逻辑运算必须是 `bool` |
| `nil` | `nil` | 空值 |
| `array` | `[1, 2, 3]` | 引用语义；有序 |
| `struct` | `{ k: 1 }`、`Point { x: 1, y: 2 }` | 引用语义；键值 |
| `enum` | `enum E { A = "a" }` | 不可变命名空间；成员值是 `string` |
| `function` | `fn ...`、`(x) => ...` | 可按同一性比较 |

- `type(x)` 返回：`"int"`、`"float"`、`"string"`、`"bool"`、`"nil"`、`"array"`、
  `"struct"`、`"enum"`、`"function"`。
- **无 truthiness**：`if`、`while`、`&&`、`||`、`filter` 谓词都要求 `bool`。
- **无隐式转换**：唯一例外是 `int → float` 加宽（`|int| > 2^53` 时可能不精确）。
- `array` / `struct` 赋值与传参共享同一容器；`a[i] = v`、`s.k = v` 原地修改。
- 其他内置函数返回新容器，**不修改原容器**。
- `==` 对 `array` / `struct` 做深结构相等；对 `function` 按同一性；
  自引用容器显示 `<cycle>`，不报错、不死循环。

### 2.1 运算符与优先级

高 → 低，全部左结合：

```text
后缀 () [] .  >  一元 - !  >  * / %  >  + -  >  |>  >  比较 < <= > >=  >  == !=  >  &&  >  ||
```

- `+`：`int+int`、`float+float`、`string+string`；`*` 还支持 `string * int`。
- `/` **永远返回 `float`**：`7 / 2 == 3.5`；除数为零报 `ZeroDivisionError`。
- `div(a, b)` 是整数向下取整：`div(7, 2) == 3`、`div(-7, 2) == -4`。
- `%` 是 Python 取模，符号随除数：`-7 % 3 == 2`、`7 % -3 == -2`。
- `&&`、`||` 短路，两侧与结果都必须是 `bool`。
- `[]` 只适用于 `array`（`int` 下标，支持负索引）和 `struct`（`string` 键）；
  对 `string` 取下标报 `TypeError`。

### 2.2 显示形式

- `string` 在顶层原样显示；嵌套在数组/struct 内加双引号。
- `float` 用最短往返；整值定点形式补 `.0`；`nan`、`inf`、`-inf`。
- `struct` 只显示数据字段，键按 UTF-8 字节序升序。
- `function` 显示 `<fn 名字>`；匿名 `<fn>`；`enum` 显示 `<enum 名字>`。

---

## 3. 语句、控制流、函数、struct

### 3.1 变量与赋值

```lfz
let x = 1          // 不可重绑定；内容仍可改
var y = 2          // 可重绑定
y = y + 1
y += 1             // += -= *= /= %= 都支持
```

- 对 `let` 变量再次赋值 → `TypeError`。
- 但 `let a = [1]; a[0] = 2` 合法：`let` 只锁重绑定，不锁容器内容。
- 赋值左侧可以是变量、`a[i]`、`s.k`，可链式：`t[i][j] = v`、`p.inner.x = v`。

### 3.2 块与表达式

- 块 `{ ... }` 是值：块值 = 最后一条表达式的值。
- 函数体末尾表达式的值 = 返回值；`return` 仅用于提前退出。
- 块内 `let` / `var` 是词法作用域；循环每轮都是新绑定。

### 3.3 `if`

```lfz
if cond { ... } else { ... }
if a { ... } else if b { ... } else { ... }
let grade = if score >= 90 { "A" } else { "B" }   // if 是表达式
```

### 3.4 `while` / `for`

```lfz
while i < len(xs) { ... }

for x in xs { ... }    // array：迭代开始时取元素快照
for k in s { ... }     // struct：数据字段键，按字节序升序
```

`break` / `continue` 只能出现在循环体内；`return` 只能出现在函数体内。

### 3.5 函数与 lambda

```lfz
fn add(a, b) { a + b }          // 块体，末表达式即返回值
fn add2(a, b) => a + b          // 表达式体
let dbl = (x) => x * 2          // lambda
let inc = fn(x) { x + 1 }       // 函数字面量
```

- `=>` 后紧跟的 `{` 恒为块：`fn f() => { 1 }` 是块体。
- 要在箭头位返回 struct 字面量，必须加括号：`fn f() => ({ k: 1 })`。

### 3.6 struct 与方法

```lfz
struct Point {
    x: 0,
    y: 0,
    fn norm2() => self.x * self.x + self.y * self.y,
}

let p = Point { x: 3, y: 4 }
print(p.norm2())        // 25
print(p.x)              // 3
print(p["x"])           // 3（同义）
```

- struct 模板声明字段默认值和方法；实例用 `Name { ... }` 构造。
- 方法内 `self` 隐式绑定，不作为普通形参。
- 数据字段参与 `keys` / `values` / `entries` / `has` / `len` / `del` / 显示 / `==`；
  方法字段不参与，但 `s.k` / `s["k"]` 仍可取出并调用。

### 3.7 记录解构（仅 `let`）

```lfz
let row = { name: "Ada", age: 36, paid: true }
let { name: string, age: int, paid: bool } = row
```

- 标签只能是 `int`、`float`、`string`、`bool`；不做转换。
- 输入可以有多余字段；缺字段或类型不符立即报错。
- 失败时不发布任何新名字（已发生的副作用不回滚）。
- 不支持别名、默认值、嵌套、可选字段、剩余字段。

### 3.8 模块

```lfz
// counter.lfz
#42
var base = 40
let shared = [1]
fn add(x) => base + x
export base, shared, add
```

```lfz
// main.lfz
#42
import lib from "./counter.lfz"
print(lib.add(2))       // 42
lib.shared[0] = 7
```

- `import` 必须写在其他语句之前；路径必须是相对 `.lfz` 路径，不能绝对、不能省略扩展名。
- `export a, b` 只导出本模块直接顶层绑定。
- 模块有独立全局；导出的函数在定义模块的全局中执行。
- 导入的 enum 先 `let E = lib.E`，再 `case E.Member`。

### 3.9 调试范围 `; … ;`

**`;` 不是语句分隔符。** 它只用于开启/闭合调试范围，且必须独占一行。

```lfz
#42
var total = 0
;
total += 5
;
print(total)
```

stdout（文件名为 `report.lfz`）：

```text
report.lfz.(top).total: 5
```

- 开、闭 `;` 各占一行，且在同一语句序列内；`; // 注释` 合法。
- 范围**不创建作用域**：范围内的 `let` / `var` 在包围作用域中，闭合后仍可见。
- 只记录范围内的**数据写入**：`let` / `var` 声明、裸名赋值、复合赋值、
  容器元素/字段写入（记根名）。
- 不记录：`fn` / `struct` / `enum` / `import` 名、形参/`for` 变量的绑定、`self`、
  只读访问、被调用函数/闭包/方法体内的写入。
- 形参 / `for` 变量被**显式赋值**时按普通数据写入记账；`self` 永久排除，
  `self.x = v` 也不记账。
- 按**首次写入顺序**输出；同一 `(文件, 作用域, 名字)` 只一行，值取最后一次。
- 输出格式：`<basename>.(<scope>).<name>: <value>`，ASCII 冒号 + 一个空格。
  作用域为 `top`、`fn 名字`、`fn <anonymous>`、`block 行:列`。
- `return` / `break` / `continue` 穿出范围，或范围内抛错 → 闭合点不执行 → **零日志**。
- `enum`、`import`、`export` 不能出现在范围内。
- 旧 `;;` 已废止；不要机械替换成两个 `;`（会静默丢掉快照）。

### 3.10 `enum`

```lfz
enum Status {
    Pending = "pending",
    Paid = "paid",
}

print(Status.Paid)          // paid（普通 string）
print(Status["Paid"])       // paid
print(len(Status))          // 2
print(has("Paid", Status))  // true
print(type(Status))         // enum
```

- 只能直接位于模块/程序顶层，不能进块、函数或调试范围。
- 成员值必须是非插值字符串字面量；省略 `= "…"` 时值 = 成员名。
- 成员名唯一、成员值唯一。
- `E.M` / `E["M"]` 得到 `string`；缺失报 `FieldError`。
- `E` 与 `E.M` 不可赋值；不支持迭代、`keys` / `values` / `entries` / `del`、
  也不支持把整个 enum 命名空间 JSON 序列化。

### 3.11 `switch`

```lfz
let label = switch status {
    case Status.Pending { "待付款" }
    case Status.Paid { "已付款" }
    case "shipped" { "已发货" }
    default { "未知" }
}
```

- `switch` 是**表达式**，可作语句、右值、函数尾表达式。
- 被匹配值只能是 `int` / `string` / `bool` / `nil`。
- `case` 值只能是 int/string/bool/nil 字面量或 `Enum.Member`；浮点/数组/表达式非法。
- 分支之间必须换行；每个分支体是块，各自新作用域。
- 首匹配、无贯穿：**不要写 `break`**（报 `SyntaxError`）。
- `default` 可选、至多一个、必须最后。
- 无匹配且无 `default` → `ValueError`；`case` 值重复 → `ValueError`。

### 3.12 命名实参（仅用户函数 / lambda / 方法）

```lfz
fn clamp(n, lo, hi) {
    if n < lo { lo } else if n > hi { hi } else { n }
}

print(clamp(15, lo: 0, hi: 10))       // 10
print(15 |> clamp(_, lo: 0, hi: 10))  // 10
```

- 写法 `f(pos..., name: value, ...)`；位置实参必须全部在前。
- 名字必须与形参精确匹配；同一形参不能重复指定。
- 没有默认参数；缺参仍报参数个数错误。
- **内置函数不接受命名实参**。
- `self:` 非法；`_` 不能作命名实参的值。
- 管道 + 命名实参：有 `_` 时左值替换到该位置；无 `_` 时注入**最后一个形参**，
  若该形参已被显式指定 → `TypeError`。要精确控制位置就用 `_`。

---

## 4. 管道 `|>`（data-last）

LFZ 的容器/字符串内置把**被操作的数据放在最后一个参数**。

```lfz
[1, 2, 3, 4] |> filter((x) => x % 2 == 0) |> map((x) => x * 10) |> sum()
// 等价于 sum(map(filter(pred, [1,2,3,4]), ...))
```

- `xs |> f(a)` ≡ `f(a, xs)`：左值注入**末参**。
- `_` 占位符把左值塞进指定参数位：`10 |> push(_, [1, 2])` ≡ `push(10, [1, 2])`。
- `_` 只能出现在管道右侧调用的实参中，且不能穿进 lambda。
- 管道右侧必须是函数，否则 `TypeError`。
- 命名实参 + 管道见 §3.12。

---

## 5. 内置函数

共 **79** 个内置名。以下是完整签名；`?` 表示可选参数，`...` 表示可变参数，签名中的 `->` **不是** LFZ 语法。操作数组、struct、字符串时，数据一般作为**末参**，便于管道注入；不是说所有内置都接收数据。

| 类别 | 签名 |
|---|---|
| 数组与核心（23） | `len(x)` `range(n)` / `range(lo,hi)` `push(v,xs)` `pop(xs)` `removeAt(i,xs)` `insert(i,v,xs)` `swap(i,j,xs)` `slice(from,to,xs)` `min(xs)` `max(xs)` `sum(xs)` `minBy(keyFn,xs)` `maxBy(keyFn,xs)` `sort(xs)` `sortBy(keyFn,xs)` `map(f,xs)` `filter(pred,xs)` `reduce(f,init,xs)` `take(n,xs)` `drop(n,xs)` `each(f,xs)` `contains(v,xs)` `findIndex(pred,xs)` |
| struct（5） | `keys(s)` `values(s)` `entries(s)` `has(k,s)` `del(k,s)` |
| 字符串（13） | `split(sep,s)` `join(sep,xs)` `trim(s)` `upper(s)` `lower(s)` `replace(old,new,s)` `repeat(n,s)` `startsWith(prefix,s)` `endsWith(suffix,s)` `indexOf(sub,s)` `padEnd(width,fill,s)` `padStart(width,fill,s)` `substring(from,to,s)` |
| 数学、转换、IO（29） | `abs(x)` `floor(f)` `ceil(f)` `round(f)` `sqrt(f)` `pow(a,b)` `div(a,b)` `rand()` `randInt(lo,hi)` `seed(n)` `str(x)` `int(x)` `float(x)` `type(x)` `print(...)` `eprint(...)` `input(prompt?)` `assert(cond,msg?)` `check(cond,msg?)` `fail(msg?)` `sin(f)` `cos(f)` `log(f)` `exp(f)` `ord(c)` `chr(n)` `readFile(path)` `writeFile(path,contents)` `appendFile(path,contents)` |
| CSV（2） | `csvRead(path)` `csvGroupSum(config,path)` |
| 其他（7） | `argv()` `jsonParse(text)` `jsonStringify(value)` `attempt(f)` `exec(argv,timeoutMs,maxOutputBytes)` `httpRequest(method,url,headers,body,timeoutMs,maxResponseBytes)` `forEachLine(callback,maxLineBytes,path)` |

关键约定：

- 容器更新返回新值：`let ys = push(9, xs)` 不改 `xs`；`sort(xs)` 不改 `xs`。
- `len(string)` 是 Unicode 标量数，O(n)；长循环里先 `split("", s)`。
- 字符串不可下标：`s[i]` 非法；用 `split("", s)` 得到字符数组。
- 文件路径相对**进程当前工作目录**，不展开 `~`，不自动建父目录。
- `exec` / `httpRequest` 默认禁用，需要显式 `--allow-process` / `--allow-http`。
- `attempt(f)` 捕获业务错误并返回 `{ok, value, error}`；不能捕获
  `ExecutionLimitError`、`RecursionError`、`SyntaxError`、`CosmosAnswerError` 等终止性错误。
- `range(n)` 产生 `[0, ..., n-1]`；`findIndex(pred,xs)` 未找到返回 `nil`；
  `filter` 的谓词和 `forEachLine` 的回调必须返回 `bool`。
- `csvRead` 读取的字段全是 `string`，不自动推断数字；`csvGroupSum` 的
  `config` 必须包含 `whereField`、`equals`、`groupField`、`sumField` 四个 string 字段。
- `argv()` 返回 `--` 后的脚本参数；`jsonParse` 把 JSON `null` 变为 `nil`，
  `jsonStringify` 不接受函数、循环引用或非有限浮点数。
- `attempt(f)` 的 `f` 必须能零参调用；失败时检查 `r.ok` 和 `r.error`，
  不要用 `r.value == nil` 判断。已经发生的副作用不会回滚。
- `exec` / `httpRequest` 是宿主能力，分别需要 `--allow-process` / `--allow-http`；
  未授权或平台不支持时不要假设可调用。

---

## 6. 错误模型

用户可见输出只有**类名 + 中文消息**，没有编号错误码；按下表定位错误。

| 错误类 | 典型触发 |
|---|---|
| `CosmosAnswerError` | `.lfz` 文件缺少合法 `#42` 前导 |
| `SyntaxError` | 词法/语法错误；`;` 不独占行、旧 `;;`、enum/switch/命名实参语法错 |
| `NameError` | 引用未定义的名字 |
| `TypeError` | 类型不符、调用非函数、参数错误、重绑定 `let`、enum 不可变、switch 非标量 |
| `IndexError` | 数组下标越界 |
| `FieldError` | struct 缺字段；enum 缺成员；`del` 键不是数据字段 |
| `ZeroDivisionError` | `/`、`%`、`div` 除数为零（含 float） |
| `OverflowError` | int 超出 i64；容量溢出；`int(±Inf)` |
| `ValueError` | 转换失败、格式说明符非法、空数组取极值、switch 无匹配/重复 case |
| `IOError` | `input()` 遇 EOF；文件读写失败 |
| `AssertionError` | `assert` / `fail` 失败 |
| `RecursionError` | 求值深度超限 |
| `ExecutionLimitError` | 步数耗尽、取消、deadline |

- 加载/解析期错误（`CosmosAnswerError`、`SyntaxError`）**没有** `Traceback` 头。
- 运行期错误在帧栈非空时有 `Traceback (most recent call last):` 头。
- `check(cond, msg?)` 失败只写 stderr 警告并返回 `false`，不中断、不改变退出码。
- `assert` / `fail` 是致命错误；`lfz run` 下 exit 2，`lfz test` 下用例失败 exit 1。

---

## 7. 24 条常见陷阱

| # | 错误写法 / 误解 | 结果 | 正确写法 |
|---|---|---|---|
| 1 | `;` 当语句分隔符 | `SyntaxError` | 一条语句一行；`;` 只作调试范围且独占一行 |
| 2 | 旧 `;;` | `SyntaxError` | 用 `;` … `;`，或 `print` 已有变量 |
| 3 | `;;` 机械换成两个 `;` | exit 0，但快照静默消失 | 观察写入用范围；查看值用 `print` |
| 4 | `7 / 2` 当整除 | `3.5` | `div(7, 2)` |
| 5 | `-7 % 3` 当 `-1` | `2`（符号随除数） | 按 Python 取模理解 |
| 6 | 对 `let` 重绑定 | `TypeError` | 需重绑定用 `var`；只改内容用 `a[i]=` |
| 7 | 以为 `if` 是语句 | 可用作表达式 | `let g = if c { "A" } else { "B" }` |
| 8 | 行尾运算符 / 行首 `.` / `|>` 续行 | `SyntaxError` | 把跨行表达式放进括号 |
| 9 | `fn f() => { k: 1 }` 当 struct | 实际是块 | `fn f() => ({ k: 1 })` |
| 10 | `${}` 内写 `\"` | `SyntaxError` | 插值内用普通 `"`；不换行 |
| 11 | `xs \|> f(a)` 以为 `f(xs, a)` | 实际 `f(a, xs)` | data-last；要指定位置用 `_` |
| 12 | `_` 穿进 lambda | `SyntaxError` | `_` 只在管道右侧调用实参中 |
| 13 | 以为 `push` / `sort` 原地修改 | 原容器不变 | 接收返回值 |
| 14 | `round(2.5)` 以为 `3` | `2`（银行家舍入） | 明确需要的舍入规则 |
| 15 | `int(2.9)` 以为四舍五入 | `2`（向零截断） | 需要四舍五入用 `round` |
| 16 | `sqrt(-1)` 以为报错 | `nan` | 需要报错就自己检查 |
| 17 | 关键字当字段名 | `SyntaxError` | `r["self"]`、`{ "switch": 1 }` |
| 18 | 用 truthiness | `TypeError` | 写 `x != 0`、`len(xs) > 0` |
| 19 | `"a" + 1` | `TypeError` | `str(1)` 后拼接 |
| 20 | 空数组取极值 | `ValueError` | 先判 `len(xs) > 0` |
| 21 | `s[i]` 对 string 取下标 | `TypeError` | `split("", s)` 后索引 |
| 22 | `insert(-1, v, xs)` | `IndexError`（不支持负索引） | 合法域 `[0, len]` |
| 23 | `del` 方法字段 | `FieldError` | 只删数据字段 |
| 24 | 循环里 `s = s + c` 或 `push` 累积 | O(n²) | `range(n) \|> map(f) \|> join("")` 或预分配 + 下标写 |

### 7.1 大 n 的 O(n) 写法

```lfz
// 写法一：每段是下标的函数
let s = range(n) |> map((i) => str(i * i)) |> join(",")

// 写法二：预分配 + 下标写（唯一原地写语法）
let arr = range(n) |> map((i) => "")
var i = 0
while i < n {
    arr[i] = str(i * 10)
    i += 1
}
print(arr |> join("-"))
```

循环体内使用 `let` 是合法的，每轮都是新绑定；不要把 `let` 提升成 `var` 来“修复”不存在的错误。

---

## 8. 可运行最小例

以下都是完整的 `.lfz` 文件示例；复制成文件即可运行。

### 8.1 Hello

```lfz
#42
print("Hello, LFZ!")
```

输出：

```text
Hello, LFZ!
```

### 8.2 管道最小基线

```lfz
#42
fn sum_even(xs) {
    xs |> filter((x) => x % 2 == 0) |> reduce((acc, x) => acc + x, 0)
}
print(sum_even([1, 2, 3, 4, 5]))
```

输出：

```text
6
```

### 8.3 struct + 方法 + 管道

```lfz
#42
struct Student {
    name: "",
    score: 0,
    fn line() => "${self.name}: ${self.score:>3}",
}

fn average(xs) {
    var total = 0
    for s in xs { total += s.score }
    total / len(xs)
}

let roster = [
    Student { name: "Alice", score: 93 },
    Student { name: "Bob", score: 67 },
    Student { name: "Cara", score: 88 },
]

for s in roster |> sortBy((s) => -s.score) {
    print(s.line())
}
print("average: ${average(roster):.2f}")
```

输出：

```text
Alice:  93
Cara:  88
Bob:  67
average: 82.67
```

### 8.4 enum + switch + 命名实参 + 调试范围

```lfz
#42
enum Status {
    Pending = "pending",
    Paid = "paid",
}

fn label(s, fallback) {
    switch s {
        case Status.Pending { "待付款" }
        case Status.Paid { "已付款" }
        default { fallback }
    }
}

var total = 0
;
let rows = [
    { status: Status.Paid, amount: 5 },
    { status: Status.Pending, amount: 7 },
]
for r in rows {
    if r.status == Status.Paid { total += r.amount }
}
;
print(label("paid", fallback: "未知"))
print(label("refunded", fallback: "未知"))
print(total)
```

输出（文件名为 `04_features.lfz`）：

```text
04_features.lfz.(top).rows: [{amount: 5, status: "paid"}, {amount: 7, status: "pending"}]
04_features.lfz.(top).total: 5
已付款
未知
5
```

---

## 9. 交付前自检

- [ ] 每个 `.lfz` 文件首行恰好 `#42` + 换行？
- [ ] 一条语句一行？没有把 `;` 当分隔符？没有旧 `;;`？
- [ ] 调试范围成对、独占一行、在同一语句序列内？
- [ ] 没有期待调试范围打印 `fn` / `struct` / `enum` / `import`、形参绑定、`for` 变量绑定或 `self`？
- [ ] `enum` 在模块顶层？成员值都是非插值字符串字面量？
- [ ] `switch` 分支逐行、没有 `break`、`default` 唯一且最后、被匹配值是标量？
- [ ] 每个 `switch` 都有 `default`，或保证一定命中？
- [ ] 命名实参只用于用户函数/lambda/方法？位置实参全在前？名字拼写正确？
- [ ] 管道 + 命名实参用 `_` 明确占位，避免冲突？
- [ ] 整除用 `div`，没有把 `/` 当整除？
- [ ] 没有对 `let` 变量重绑定？
- [ ] 所有条件 / 逻辑运算 / `filter` 谓词都是 `bool`？
- [ ] 跨行都在括号内？
- [ ] `${}` 内没有 `\"`、没有换行？
- [ ] 管道是 data-last，`_` 位置合法且不穿 lambda？
- [ ] 容器内置的返回值已接收，没有依赖原地修改？
- [ ] 字段名没有撞保留字？
- [ ] 字符串只用双引号？
- [ ] 没有对 string 取下标？
- [ ] 脚本参数放在 `--` 后？业务 JSON 与 CLI `--json` 状态分开？
- [ ] 大 n 没有在循环里拼接字符串或 `push` 累积？
- [ ] 文件路径相对进程 CWD，父目录已存在？
- [ ] `exec` / `httpRequest` 已显式授权并检查返回内容？
- [ ] 已实际运行 `lfz check` 与 `lfz run`，并核对 stdout、stderr、退出码？
