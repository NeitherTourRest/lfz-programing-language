# LFZ 开发指南（面向人类）

这份指南帮助第一次接触 LFZ 的读者**写出、运行、检查一个 `.lfz` 程序**。想跟着网页一步一步学习，可在浏览器中双击同目录的 [LFZ 交互式图文教程](lfz-tutorial.html)；它可离线打开。这里的命令以 Windows PowerShell、**仓库根目录**为当前工作目录，使用 LFZ 2.0.1 解释器为例（使用本地独立打包副本时则进入 `submission/` 根目录）。其他平台可从源程序构建；语言规则以 [`docs/spec/`](../../docs/spec/) 为准。

## 1. 五分钟上手

在仓库根目录打开 PowerShell，先确认解释器能运行（新克隆请先按仓库 `README.md` 下载解释器或构建）：

```powershell
& .\dist\lfz.exe --version
```

新建 UTF-8 文本文件 `hello.lfz`，内容如下（**首行必须恰好是 `#42`，后面要有换行**）：

```lfz
#42
print("Hello, LFZ!")
```

先检查语法，再运行：

```powershell
& .\dist\lfz.exe check .\hello.lfz
& .\dist\lfz.exe run .\hello.lfz
```

第二条输出 `Hello, LFZ!`。`.lfz` 文件要求首行 `#42`；直接用 `lfz -e 'print(1 + 1)'`、从 stdin 输入或 REPL 时不用写它。语句通常一行一条，块靠花括号 `{}`，**不要用分号隔开语句**。`//` 是行注释，`/* ... */` 是不可嵌套的块注释。

命令备忘：

| 命令 | 用途 |
|---|---|
| `lfz check FILE.lfz` | 只检查加载和语法，不执行程序 |
| `lfz run FILE.lfz` | 执行文件 |
| `lfz run FILE.lfz -- A B` | `--` 之后的 `A B` 供程序里的 `argv()` 读取 |
| `lfz -e 'print(1 + 1)'` | 运行一段短代码 |
| `lfz repl` | 交互输入 |
| `lfz fmt FILE.lfz` | 将格式化内容写到终端，不直接修改文件 |

以下各节的 LFZ 代码块都是**独立程序**；复制时请连同第一行 `#42` 一起保存成 `.lfz` 再运行。

## 2. 类型、变量与表达式

LFZ 有 `int`（整数）、`float`（浮点）、`string`（字符串）、`bool`（布尔）和 `nil`（空值）；有序数据用 `array`，键值数据用 `struct`。`let` 不能重新绑定变量名，`var` 可以；但 `let` 绑定的数组、结构体仍可修改内部元素。

```lfz
#42
let name = "LFZ"
var visits = 0
visits += 1
let nums = [10, 20]
let person = { name: name, visits: visits }
print("${person.name} 第 ${person["visits"]} 次访问")
print(nums[0])
```

输出：

```text
LFZ 第 1 次访问
10
```

`person.name` 和 `person["name"]` 访问**同一字段**。`array` 通过整数下标取值；字符串不能用下标，按字符处理时可先用 `split("", text)`。条件必须是 `bool`，例如 `if visits > 0`；`if visits` 会报 `TypeError`。也不会把 `"a" + 1` 自动转成 `"a1"`，需要写 `"a" + str(1)`。`7 / 2` 是 `3.5`，整数向下取整请用 `div(7, 2)`。

## 3. 分支、循环与函数

`if` 和函数体都可以产生值；函数体最后一条表达式可直接作为返回值。`while`、`for` 用于重复执行；`break` / `continue` 只用在循环内。

```lfz
#42
fn grade(score) {
    if score >= 60 { "及格" } else { "待提高" }
}
let scores = [75, 48, 90]
var passed = 0
for score in scores {
    print("${score}: ${grade(score)}")
    if score >= 60 { passed += 1 }
}
print("及格人数：${passed}")
```

输出：

```text
75: 及格
48: 待提高
90: 及格
及格人数：2
```

函数还可以作为值保存或传给其他函数，例如 `let double = (x) => x * 2`。内部函数可捕获外层变量：外层函数结束后，闭包依然能访问它捕获的绑定。

## 4. 管道：让数据从左向右流动

LFZ 的 `|>` 把左侧值传入右侧函数调用的**最后一个参数**。例如 `xs |> map(f)` 相当于 `map(f, xs)`，不是 `map(xs, f)`。数组与字符串的常用内置遵循这种 data-last 约定；要明确指定参数位置，可用 `_`。

```lfz
#42
let xs = [1, 2, 3, 4, 5]
let squares = xs |> filter((x) => x % 2 == 0) |> map((x) => x * x)
print(squares)
print(squares |> sum())
print(10 |> push(_, [1, 2]))
```

输出：

```text
[4, 16]
20
[1, 2, 10]
```

`push(值, 数组)`、`sort(数组)` 等内置通常**返回新数组**，不原地修改传入的数组；需要后续使用时接住返回值。管道在解析时转换为普通调用，不需要学习另一套求值语法。

## 5. 结构、枚举、状态分支与命名实参

`struct` 可以声明字段默认值和方法；方法中用 `self` 访问当前实例。`enum` 给状态起稳定的名字，成员的值是字符串；`switch` 匹配值并返回对应分支的结果。命名实参方便阅读多参数调用，但**只支持用户定义的函数、lambda 和方法**，不用于内置函数。

```lfz
#42
enum State { Draft = "draft", Paid = "paid" }
struct Order {
    id: 0,
    state: State.Draft,
    fn label() => switch self.state {
        case State.Draft { "待付款" }
        case State.Paid { "已付款" }
        default { "其他" }
    },
}
fn makeOrder(id, state) => Order { id: id, state: state }
let order = makeOrder(state: State.Paid, id: 7)
print("${order.id}: ${order.label()}")
```

输出 `7: 已付款`。`switch` 不会像 C 的 `switch` 那样贯穿到下一分支，**不写 `break`**。`enum` 必须定义在顶层；命名实参中的位置参数须写在所有命名参数前面。

## 6. 从命令行读取数据、处理文件

`argv()` 返回 `--` 后传入的程序参数；`readFile` / `writeFile` 使用**运行时当前工作目录**作为相对路径基准，不自动创建父目录。`jsonParse` 将 JSON 字符串解析成 LFZ 值，`jsonStringify` 执行反向转换。

```lfz
#42
let args = argv()
if len(args) == 0 {
    print("请在 -- 后传入名字")
} else {
    let result = { greeting: "你好，${args[0]}" }
    print(jsonStringify(result))
}
```

在仓库根目录执行 `& .\dist\lfz.exe run .\greet.lfz -- Ada`（先将上例保存为 `greet.lfz`），输出 `{"greeting":"你好，Ada"}`。

要处理 CSV，可以调用 `csvRead("data.csv")`：返回一组 `struct`，**每个字段仍是字符串**，数字需要显式转换。大量数据若只需“按条件分组求和”，可使用 `csvGroupSum(config, path)`，配置包含 `whereField`、`equals`、`groupField`、`sumField` 四个字符串字段；示例：

```lfz
#42
writeFile("guide-sales.csv", "region,status,amount\nEast,paid,12\nWest,unpaid,9\nEast,paid,3\n")
let totals = csvGroupSum({
    whereField: "status",
    equals: "paid",
    groupField: "region",
    sumField: "amount"
}, "guide-sales.csv")
print(jsonStringify(totals))
```

此例会在**当前工作目录新建或覆盖** `guide-sales.csv`，运行前请确认没有同名重要文件。更完整的 CSV 使用说明可从仓库中的 [`docs/guide/records-csv.md`](../../docs/guide/records-csv.md) 查阅。

## 7. 错误与调试

出错时先看错误类和源文件行列，再看调用链。常见问题：

| 现象 | 常见原因及处理 |
|---|---|
| `CosmosAnswerError` | `.lfz` 文件第一行缺少准确的 `#42` 和行结束符 |
| `SyntaxError` | 语句没有按换行分开、旧 `;;`、括号或语法不匹配 |
| `NameError` | 变量名未定义；检查拼写与作用域 |
| `TypeError` | 条件不是 `bool`、参数类型不符、给 `let` 变量重赋值 |
| `IndexError` / `FieldError` | 数组下标越界 / 结构体字段不存在 |
| `ZeroDivisionError` / `OverflowError` | 除以零 / 整数超范围 |
| `IOError` | 文件路径错误、无读取权限等 |

`assert(条件, 消息)` 不满足时中止；`check(条件, 消息)` 写警告但继续；`attempt(() => ...)` 可以把普通业务运行错误变成结果对象 `{ok, value, error}`，**不能用来吞掉执行时间、步数或递归上限**。

要观察某一段代码对变量的写入，可在同一语句序列中用**独占一行的一对单分号**包围：

```lfz
#42
var count = 0
;
count += 1
count += 1
;
print(count)
```

调试日志写到 **stderr**，`print(count)` 写到 **stdout**；同一变量只报告范围内的最终值。旧版 `;;` 已废弃，不能当作语句分隔符。此范围用于观察写入，不创建新作用域；若提前退出导致闭合分号未执行，不会打印日志。

## 8. 写完后的检查

1. 把每个 `.lfz` 文件的首行写成 `#42`，后接换行；每行一条语句。
2. 用 `lfz check 文件.lfz` 检查语法，用 `lfz run 文件.lfz` 检查实际输出、错误和退出码。
3. 记住 `if` 要求 `bool`，管道是 **data-last**，`push` 等返回新值，字符串不能下标。
4. 文件输入/输出路径以运行时工作目录为准，避免覆盖现有文件；处理外部数据时先验证字段。

想系统看实例，请打开同目录的 [LFZ 教学网页](lfz-tutorial.html)；想核对精确定义，请查阅 [`docs/spec/syntax.md`](../../docs/spec/syntax.md) 和 [`docs/spec/semantics.md`](../../docs/spec/semantics.md)。
