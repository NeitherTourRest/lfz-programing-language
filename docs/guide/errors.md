# LFZ 错误模型

> LFZ 采用 **Python 风格**的错误模型：**类名 + 中文消息 + 位置（行/列）+ 源码行 + 插入符**，运行期错误附 `Traceback`。
> 权威定义：[`docs/spec/semantics.md`](../spec/semantics.md) §8（用户可见行为）；[`docs/spec/interface-contract.md`](../spec/interface-contract.md) §8.1（实现映射）。
> 配套：[`README.md`](README.md) ｜ [`tutorial.md`](tutorial.md) ｜ [`reference.md`](reference.md) ｜ [`testing.md`](testing.md)
> 最后更新: 2026-12-04（V2：调试范围 / enum / switch / 命名实参） by docs-writer

---

## 1. 错误类总览（12 类 + 1 基类）

基类 `LfzError` **不直接抛出**；用户可见输出只有**类名**，**没有** `E-xxx` 编号（`SE §8.1`）。

> 注：T17 起新增第 13 类 `ExecutionLimitError`（执行限额、取消、截止），本表下方未逐条展开；T30 CSV 的取消/截止也归此类。

| 错误类 | 什么时候出现 | 中文消息模板 | 阶段 |
|---|---|---|---|
| `CosmosAnswerError` | `.lfz` 文件缺少合法 `#42` 前导 | `你忘记了宇宙的答案` | 加载 |
| `SyntaxError` | 词法/语法错误（非法字符、未闭合串/注释、意外记号、`;` 未独占行/未闭合、同行两语句、`#` 位置非法、`_` 位置非法、**解析/AST 嵌套超深**等） | 见 §2 细分表 | 加载/解析 |
| `NameError` | 引用未定义的名字 | `未定义的名字 '{name}'` | 运行 |
| `TypeError` | 运算符/条件/调用/参数/格式说明符类型不符；**重绑定 `let` 变量** | 见 §2 细分表 | 运行 |
| `IndexError` | 数组下标越界（含负索引规范化后越界） | `下标 {i} 越界（长度 {n}）` | 运行 |
| `FieldError` | struct 不存在该字段；`del(k, s)` 的键不是数据字段 | `结构体没有字段 '{name}'` | 运行 |
| `ZeroDivisionError` | `/`、`%`、`div(a,b)` 除数为零（含 float） | `除以零` / `对零取模` | 运行 |
| `OverflowError` | `int` 运算超出 i64；`int(float)` 遇 `±Inf`/超界；**容器/字符串构造所需容量超出可分配上限** | `整数溢出：结果超出 i64 范围` / `容量溢出：所需容量超出可分配上限` | 运行 |
| `ValueError` | 显式转换失败；格式说明符非法；空数组取极值；randInt 区间非法；ord 非单标量、chr 非法码点、pad* 空填充串 | 见 §2 | 运行 |
| `IOError` | input() EOF；文件读写失败或内容非 UTF-8 | `输入结束（EOF）` / `无法读取：{path}` / `无法读取：{path}（不是合法的 UTF-8 编码）` / `无法写入：{path}` / `无法追加：{path}` | 运行 |
| `AssertionError` | **仅** `assert` 失败 或 `fail()`（`check` 失败**不**抛此错） | `断言失败：{msg}` / `{msg}` | 运行 |
| `RecursionError` | 求值帧深度超限（默认 10000 层） | `递归深度超限（超过 10000 层）` | 运行 |

> **运行期 = 10 类**：除 `CosmosAnswerError`、`SyntaxError`（加载/解析期）之外的全部，输出**带 `Traceback` 头**（`SE §8.2`）。
> ⚠️ **零帧例外**：`Traceback` 头**当且仅当求值帧栈非空**。若运行期错误在**任何求值帧建立之前**发生（帧栈为空，典型是 `IOError`：文件不存在 / 不可读），则**不输出** `Traceback` 头——只是**一行** `<类名>: <消息>`（详见 §3.2）。

---

## 2. 常见子消息

**`SyntaxError` 细分**（`SE §8.1`）：

| 场景 | 消息 |
|---|---|
| 非法字符 | `非法字符 '{c}'` |
| `#` 位置非法 | `'#' 只能出现在文件首行的前导位；(字符串 / 注释 / 格式说明符内的 '#' 除外)` |
| 字符串未闭合 | `字符串字面量在此处未闭合` |
| 块注释未闭合 | `块注释在此处未闭合（缺少 '*/'）` |
| 意外记号 | `这里期待 {expected}，但得到 {got}` |
| 表达式未结束 | `表达式未结束：行尾不能终止表达式；请用括号跨行` |
| `;` 与其它记号同行 | `调试分号 ';' 必须独占一行` |
| 相邻（同行、列 +1）两个 `;`（旧写法） | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` |
| EOF 或块 `}` 前仍未闭合范围 | `调试范围未闭合：缺少配对的 ';'` |
| 枚举不在模块顶层 | `枚举声明只能出现在模块顶层` |
| 枚举成员名/值重复或值不是字符串 | `枚举成员名重复：'{name}'` / `枚举成员值重复：'{value}'` / `枚举成员值必须是字符串字面量` |
| `switch` 的 `default` 不在最后/多于一个 | `switch 的 default 必须位于最后且至多一个` |
| `switch` 分支里写 `break` | `switch 不会贯穿，不需要 break` |
| `case` 值不是常量 | `case 值必须是常量` |
| 命名实参写在位置实参前 | `命名实参必须写在位置实参之后` |
| 同一调用命名重复 / 形参重名 | `命名实参名重复：'{name}'` / `参数名重复：'{name}'` |
| `self:` 或命名值为 `_` | `'self' 不能作为命名实参名` / `占位符 '_' 不能作为命名实参的值` |
| 同一逻辑行两语句 | `语句之间必须有换行` |
| 赋值目标非法 | `赋值左侧必须是变量、字段或下标` |
| `_` 位置非法 | `占位符 '_' 只能出现在管道右侧的调用实参中` |
| 管道多 `_` | `管道右侧调用最多只能有一个 '_'` |
| break/continue 在循环外 | `'{kw}' 只能出现在循环体内` |
| return 在函数外 | `'return' 只能出现在函数体内` |
| 非 UTF-8 编码 | `文件不是合法的 UTF-8 编码（首个非法字节位于字节偏移 {off}）` |
| 未列举的转义 | `字符串中不支持的转义 '\{c}'` |
| 插值内裸换行 | `插值表达式不能跨行；请把表达式写在一行内` |
| 整数字面量越界 | `整数字面量超出 i64 范围` |
| **解析嵌套超深**（`(`/`[`/`{`/`if`/`while`/`for`/`fn`/`${` 嵌套 > 1000 层） | `嵌套深度超限（超过 1000 层）` |
| **AST / 结构嵌套过深**（左结合长链如 `1+1+…` > 10000 层） | `表达式嵌套过深（超过 10000 层）` |

**`TypeError` 细分**（`SE §8.1`）：

| 场景 | 消息 |
|---|---|
| 运算符类型不符 | `运算符 '{op}' 不支持 {lt} 与 {rt}` |
| 条件非 bool | `条件必须是 bool，得到 {t}` |
| 调用非函数 | `不可调用：{t} 不是函数` |
| 管道右侧非函数 | `管道右侧必须是函数，得到 {t}` |
| 参数个数不符 | `函数 {name} 期待 {n} 个参数，得到 {m}` |
| 格式说明符与值类型不符 | `格式说明符 '{spec}' 不适用于 {t}` |
| 重绑定 `let` 变量 | `不能重新赋值 let 变量 '{name}'；let 只锁重绑定，不锁内容` |
| `switch` 被匹配值不是标量 | `switch 的被匹配值必须是 int / string / bool / nil，得到 {t}` |
| `case` 基名不是 enum | `case 值必须是字面量或枚举成员（'{name}' 不是枚举）` |
| 修改 enum / 重绑定 enum | `枚举 '{enum}' 的成员不可修改` / `不能重新赋值枚举 '{name}'` |
| 重绑定 import 名 | `不能重新赋值导入名 '{name}'` |
| enum 下标键非 string | `运算符 '[]' 不支持 {t} 与 string` |
| 内置函数收到命名实参 | `内置函数 {name} 不支持命名参数` |
| 未知命名参数 | `函数 {func} 没有名为 '{arg}' 的参数` |
| 同一形参被重复指定 | `参数 '{name}' 被重复指定` |
| 管道注入的参数已被显式指定 | `管道注入的参数 '{name}' 已被显式指定` |
| 使用命名实参但仍有未绑定形参 | `函数 {name} 期待 {n} 个参数，得到 {m}；缺少：{names}` |

**`OverflowError` 细分**（`SE §8.1`、`IC §10.7`）：

| 场景 | 消息 |
|---|---|
| `int` 运算 / 转换越界 | `整数溢出：结果超出 i64 范围` |
| **容器/字符串构造容量超限**（`range` 超大 `n`、`repeat` 结果过长） | `容量溢出：所需容量超出可分配上限` |

**`ValueError` 细分**（`SE §8.1`）：

| 场景 | 消息 |
|---|---|
| 转换失败 | `无法把 {src} 转换为 {dst}（'{text}'）` |
| 格式说明符非法 | `格式说明符非法：'{spec}'` |
| 空数组取极值 | `空数组没有极值（{func}）` |
| `randInt` 区间非法 | `区间非法：{lo} >= {hi}` |
| ord 字符串不恰含一个标量 | `ord 的参数必须是单个字符（Unicode 标量数 {n}）` |
| chr 越界或代理区码点 | `chr 的参数不是合法的 Unicode 码点：{n}` |
| padEnd / padStart 填充串为空（即使无需补齐） | `填充串不能为空` |
| JSON 解析失败 | `JSON 解析失败（字节偏移 {offset}）：{reason}` |
| JSON 编码失败 | `JSON 编码失败：{reason}` |
| `switch` 无匹配且无 `default` | `switch 没有匹配的 case，且缺少 default（值：{v}）` |
| `switch` 的 case 值重复 | `switch 的 case 值重复：{v}` |

文件 IO 的参数类型错误是 TypeError（path / contents 须 string）；系统读写失败是 IOError。readFile 非法 UTF-8 是 IOError，源代码加载非法 UTF-8 是 SyntaxError。文件 IO 在求值期执行，帧非空时带 Traceback。log(0) 是 -Inf，log(-1) / sin(float("inf")) 是 NaN，均不抛异常（SE §4.5.6）。

**`FieldError`（V2 enum 成员缺失）**：`枚举 '{enum}' 没有成员 '{name}'`。它仍归既有 `FieldError` 类，不新增错误类。

**`ValueError`（V2 switch 运行期）**：`switch 没有匹配的 case，且缺少 default（值：{v}）`、`switch 的 case 值重复：{v}`。

> v1 明确**不输出** `hint` / `提示：` 行（保证输出逐字符稳定，`SE §8.1` 末尾）。

---

## 3. 输出格式

### 3.1 通用帧格式（每帧三行）

```text
  File "<path>", line <N>[, in <func>]
    <源码行原文>
    <插入符行>
```

- 源码行原文前固定缩进 **4 个空格**。
- `<func>`：顶层帧为 `<module>`，命名函数为函数名，匿名函数为 `<fn>`。
- 插入符行 = 4 个空格 + `(列号 - 1)` 个空格 + `^`；`^` 指向引发错误的**最小 AST 节点的首字符**（`SE §8.2`）。
- 行号 / 列号均 **1-based**，列按 **Unicode 标量值**计数。

### 3.2 三种结构

- **加载/解析期**（`CosmosAnswerError`、`SyntaxError`）：**无** `Traceback` 头。
  - `SyntaxError`：`File` 帧（含源码行 + 插入符）→ 末行 `SyntaxError: <消息>`。
  - `CosmosAnswerError`：**仅** `File "<path>", line 1` → 末行 `CosmosAnswerError: 你忘记了宇宙的答案`（**无源码行、无插入符、无 hint**）。
- **运行期（帧栈非空）**（其余 10 类）：先 `Traceback (most recent call last):`，逐帧**最外层在前、最内层在后**，末行 `<类名>: <消息>`。
- **运行期（零帧）**（`Traceback` 头**当且仅当帧栈非空**）：错误在**任何求值帧建立之前**发生（帧栈为空，典型 `IOError`：文件不存在/不可读）→ **不输出** `Traceback` 头：
  - 有 `span` → `File` 帧 + 末行；**无 `span`** → **仅**一行 `<类名>: <消息>`（无 `File` 帧、无插入符）。
  - 例：`lfz run nope.lfz` → 仅一行 `IOError: 无法读取：nope.lfz`；`--json` 时 `traceback` 为 `[]`（`SE §8.2` v1.1 补钉）。

### 3.3 深栈折叠（仅人类可读输出）

设帧总数 `T`：`T ≤ 40` 原样输出；`T > 40` → **首 10 帧** → 一行 `  ... 省略 {T−40} 帧 ...` → **尾 30 帧**。`--json` 的 `traceback` 数组**不折叠**（`SE §8.2`、`IC §10.3`）。

### 3.4 退出码

| 退出码 | 条件 |
|---|---|
| `0` | 成功（含 `check` 失败——它不是错误） |
| `1` | 测试有用例失败（`assert`/`fail`，仅 `lfz test`） |
| `2` | **所有错误类**（含 `RecursionError`）；CLI 参数错误；`--json` 错误仍为 `2` |

出处：`SE §8.2`、`IC §8.1`（D-008）。

> **`assert` / `fail` 的退出码看语境**（常见困惑）：
> - 用 **`lfz run`** 直接跑脚本时，`assert` 失败 / `fail()` 抛 `AssertionError`（一个**错误类**）→ 退出码 **`2`**。
> - 用 **`lfz test`** 跑测试时，`assert` 失败的**用例**记为 `FAIL` → 退出码 **`1`**。
> 两者不矛盾：**`1` 专属测试运行器的"用例失败"**，其余任何错误（包括 `run` 下的 `AssertionError`）一律 `2`。

---

## 4. 实测示例（真实运行结果）

> 以下输出用 `cargo run --quiet -- run <file>` 实际运行得到；`<file>` 为演示取的短文件名。

**示例 1 — 语法错（`SyntaxError`，无 Traceback 头）**

`e1_syntax.lfz`：
```lfz
#42
let x = 1 $ 2
```
输出（`$` 在第 2 行第 11 列）：
```text
  File "e1_syntax.lfz", line 2
    let x = 1 $ 2
              ^
SyntaxError: 非法字符 '$'
```
退出码 `2`。

**示例 2 — 运行期错（含调用栈，`ZeroDivisionError`）**

`e2_calc.lfz`：
```lfz
#42
fn half(n) {
    n / 0
}
let r = half(10)
print(r)
```
输出（外层 `half(10)` 在 line 5、第 9 列；内层 `n` 在 line 3、第 5 列）：
```text
Traceback (most recent call last):
  File "e2_calc.lfz", line 5, in <module>
    let r = half(10)
            ^
  File "e2_calc.lfz", line 3, in half
        n / 0
        ^
ZeroDivisionError: 除以零
```
退出码 `2`。

**示例 3 — 缺前导（`CosmosAnswerError`，无 Traceback / 无源码行 / 无插入符）**

`e3_forgot.lfz`（**故意不写 `#42`**，专门演示 `CosmosAnswerError`；这是唯一一种"代码块不以 `#42` 开头"的合法场景）：
```lfz
print("hello")
```
输出：
```text
File "e3_forgot.lfz", line 1
CosmosAnswerError: 你忘记了宇宙的答案
```
退出码 `2`。

**示例 4 — `assert` 致命**

`e4_assert.lfz`：
```lfz
#42
assert(1 == 2, "一比二大？")
print("这行不会执行")
```
输出：
```text
Traceback (most recent call last):
  File "e4_assert.lfz", line 2, in <module>
    assert(1 == 2, "一比二大？")
    ^
AssertionError: 断言失败：一比二大？
```
退出码 `2`。

**示例 5 — `check` 非致命（A4）**

`e5_check.lfz`：
```lfz
#42
check(1 == 2, "软断言示例")
print("继续运行")
```
stdout：
```text
继续运行
```
stderr（一行警告）：
```text
check 失败：软断言示例
```
退出码 `0`（`check` 失败不影响退出码，也不产生 `--json` 错误）。

**示例 6 — 其余错误类**（同一格式，均为运行期 → 带 `Traceback`）

| 代码 | 错误 | 末行消息 |
|---|---|---|
| `print(undefinedName)` | `NameError` | `未定义的名字 'undefinedName'` |
| `print(1 + "a")` | `TypeError` | `运算符 '+' 不支持 int 与 string` |
| `let s = "abc"` + `print(s[0])` | `TypeError` | `运算符 '[]' 不支持 string 与 array / struct` |
| `let xs = [1,2,3]` + `print(xs[10])` | `IndexError` | `下标 10 越界（长度 3）` |
| `let s = { "a": 1 }` + `print(s["b"])` | `FieldError` | `结构体没有字段 'b'` |
| `let x = 1` + `x = 2` | `TypeError` | `不能重新赋值 let 变量 'x'；let 只锁重绑定，不锁内容` |
| `repeat(4611686018427387904, "ab")` | `OverflowError` | `容量溢出：所需容量超出可分配上限` |

**示例 7 — 零帧运行期错误（`IOError`，**无** `Traceback` 头）**

`lfz run nope.lfz`（文件不存在）：
```text
IOError: 无法读取：nope.lfz
```
退出码 `2`。注意：**只有一行**——因为错误发生在任何求值帧建立**之前**，帧栈为空（§3.2「运行期（零帧）」）。

**示例 8 — 解析嵌套超深（`SyntaxError`，加载/解析期 → 无 `Traceback` 头）**

构造：`#42` 之后写 `(` 重复 **1001** 次、中间一个 `1`、再 `)` 重复 1001 次。末行：
```text
SyntaxError: 嵌套深度超限（超过 1000 层）
```
退出码 `2`。同类还有左结合长链 `1+1+…`（> 10000 层，共 10000 项）→ `SyntaxError: 表达式嵌套过深（超过 10000 层）`（两者均为 `SyntaxError`，**不新增错误类**）。

---

## 5. 常见错误 → 怎么改

| 你会看到 | 原因 | 改法 |
|---|---|---|
| `CosmosAnswerError: 你忘记了宇宙的答案` | `.lfz` 文件第 1 行不是 `#42` | 第 1 行写 `#42`（三字符，后紧跟换行） |
| `SyntaxError: 调试分号 ';' 必须独占一行` | `;` 与其它代码写在同一行 | `;` 单独一行；不用调试就删掉 |
| `SyntaxError: ';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` | 还在用 v1 的 `;;` | 改用独占行的 `;` 开/闭，或删除 |
| `SyntaxError: 调试范围未闭合：缺少配对的 ';'` | 开了 `;` 没闭合 | 在同一语句序列补闭合 `;` |
| `SyntaxError: 语句之间必须有换行` | 一行写了多条语句 | 一条语句一行 |
| `SyntaxError: 表达式未结束：行尾不能终止表达式；请用括号跨行` | 行尾有未完成运算符 | 把整个表达式放进括号 `( ... )` |
| `SyntaxError: 赋值左侧必须是变量、字段或下标` | 对非 lvalue 赋值（如 `f() = 1`） | 只对变量/字段/下标赋值 |
| `TypeError: 条件必须是 bool，得到 ...` | 无 truthiness | 写比较得到 `bool` |
| `TypeError: 不能重新赋值 let 变量 '...'` | 给 `let` 变量重新赋值 | 声明处改用 `var` |
| `IndexError: 下标 i 越界（长度 n）` | 下标超出范围 | 用 `[0, len-1]`；负索引规范化后同样不得越界 |
| `FieldError: 结构体没有字段 '...'` | 访问不存在的键/字段 | 先 `has(k, s)` 判断，或用 `keys(s)` 查看 |
| `ZeroDivisionError: 除以零` | 除数为 0 | 先判除数；整数除法用 `div(a,b)` |
| `OverflowError: 整数溢出：结果超出 i64 范围` | `int` 运算越界 | 改用 `float` 或限制数值范围 |
| `OverflowError: 容量溢出：所需容量超出可分配上限` | `range` / `repeat` 要构造的容器太大 | 别构造超大数组/字符串；超大循环改用 `while` 迭代 |
| `TypeError: 运算符 '[]' 不支持 string 与 array / struct` | 对**字符串**取下标 `s[0]` | 字符串不能下标；用 `split("", s)` 拆成字符数组（见 [`reference.md` §3.5](reference.md)） |
| `ValueError: 格式说明符非法：'>w'` | 格式宽度写了变量（动态宽度） | 宽度只支持字面数字；按变量宽度用 `repeat` 手工补齐 |
| `SyntaxError: 嵌套深度超限（超过 1000 层）` | 括号/块嵌套超过 1000 层 | 拆小表达式、减少嵌套 |
| `SyntaxError: 表达式嵌套过深（超过 10000 层）` | 左结合长链过长（如超长 `1+1+…`） | 拆成多条语句、或循环累加 |
| `ValueError: 空数组没有极值（min）` | 对空数组取 `min/max/minBy/maxBy` | 先判 `len(xs) > 0` |
| `RecursionError: 递归深度超限（超过 10000 层）` | 递归太深 | 改迭代，或检查递归是否有终止条件 |

---

## 6. `--json` 机器可读输出

`--json` 是执行选项（可放子命令前后，但不解析 `-e` 后的源码和 `--` 后的脚本参数）。开启后 **stdout 只写一行 JSON**，人类可读诊断（含程序 `print` 输出）改到 stderr（`runner-contract.md §9.3`）。

字段（`SE §8.3` 示例 4 / §8.4）：`ok`(bool) / `error`(类名，仅失败时) / `message`(中文) / `file` / `line` / `col` / `traceback`(数组，元素 `{file,line,func}`，**不折叠**)。

**成功**（`run --json greeting.lfz`，程序输出 2 行到 stderr）：
```json
{"ok":true}
```

**失败 — 缺前导**（`run --json forgot.lfz`）：
```json
{"ok":false,"error":"CosmosAnswerError","message":"你忘记了宇宙的答案","file":"forgot.lfz","line":1,"col":1,"traceback":[{"file":"forgot.lfz","line":1,"func":"<module>"}]}
```

**失败 — 运行期错**（`run --json calc.lfz`，`half(10)` 在 line 5、内层 `n` 在 line 3）：
```json
{"ok":false,"error":"ZeroDivisionError","message":"除以零","file":"calc.lfz","line":3,"col":5,"traceback":[{"file":"calc.lfz","line":5,"func":"<module>"},{"file":"calc.lfz","line":3,"func":"half"}]}
```

- `error` 取值恒为 §1 的 **12 个类名之一**；`check` 失败**不**产生 `error`。
- `line`/`col` 为 `null` 当错误无位置（如 `IOError` 的部分情形）。
- 退出码仍按 §3.4。

---

## 7. 设计原则（为什么这样设计）

- **无魔法**：条件必须 `bool`，除 `int → float` 加宽外无隐式转换；越界/缺字段/溢出/类型不符一律结构化报错（`SE §4.5.0`）。
- **可定位**：每个错误带 `类名 + 中文消息 + 行/列 + 源码行 + 插入符`，运行期还带完整调用栈，`--json` 提供机器可读版本（特色 4，`SE §8`）。
- **可测试**：v1 输出**逐字符稳定**（无 hint 行），黑盒测试可依赖（`SE §8.1` 末尾、`IC §11.2`）。

## 8. JSON 与代码入口错误（1.4.0）

JSON 两内置的类型或参数个数错误沿用 `TypeError`；内容非法为 `ValueError`，不新增错误类。解析错误的 offset 是 UTF-8 **字节**偏移，从0开始，EOF可以等于总字节数；LFZ traceback的行/列仍指向内置调用点，二者不能混用。

| jsonParse reason | 条件 |
| -- | -- |
| `不是合法的 JSON` | 语法、转义、代理对、尾随内容或BOM等非法 |
| `对象键重复` | 解码后键相同，偏移指第二个键的开启双引号 |
| `整数超出 i64 范围` | 整数词法越界，偏移指数字起点 |
| `浮点数超出有限范围` | 小数/指数词法转换为非有限值，偏移指数字起点 |
| `嵌套深度超过 128 层` | 偏移指第129个容器开启符 |

jsonStringify reason为 `不支持函数或结构体定义`、`浮点数必须有限`、`循环引用`、`嵌套深度超过 128 层`。按数组顺序或struct已排序数据字段深度优先检查，先遇者报错；方法函数字段被数据面过滤。失败不会输出截断的JSON。

可直接复制的机器诊断例：

```powershell
./dist/lfz.exe --json -e 'jsonParse(argv()[0])' -- '{"中":1,"中":2}'
```

退出2；stdout的错误对象含 `error:"ValueError"`、`message:"JSON 解析失败（字节偏移 9）：对象键重复"`、`file:"<command>"`、`line:1`、`col:1`，stderr为空。完整原始JSON见 [本轮实跑证据](../reports/T12-guide-evidence.md)。请修复输入数据，不要把重复键 静默覆盖成最后值。

`lfz -e CODE` 和stdin源码诊断分别使用 `<command>` 与 `<stdin>`。非法UTF-8标准输入或读取失败为加载期 `IOError: 无法读取标准输入`，无源码span，机器 `line/col` 为null、`traceback`为空；加载源文件中的非法UTF-8仍为SyntaxError。stdin源码已经读到EOF，后续 `input()` 读EOF沿既有IOError处理。正常业务JSON输出用 `print(jsonStringify(value))`；CLI `--json` 成功只给状态对象，不把业务JSON包进结果字段。

## 9. check的语法诊断与参数错误

`lfz check`成功只代表前端检查通过。正常模式双流空、退出0；错误写stderr、stdout空、退出2。与运行时内置 `check(false)`不同，CLI check不执行断言，也不用测试失败退出码1。

```powershell
./dist/lfz.exe check --json -e 'return 1'
```

顶层return仍被现有parser拒绝：stdout是一个`ok:false`、`mode:"check"`、`executed:false`的SyntaxError对象，含`file:"<command>"`及原1-based位置，stderr空。带位置的前端traceback只是一条`<module>`定位记录，不是执行调用栈。成功JSON恰为 `{"ok":true,"mode":"check","executed":false}`。

`lfz check -e 'print(1 / 0)'`检查成功，因为没有求值；随后正常执行仍报ZeroDivisionError。这同样适用于未知名、类型、arity、let重绑定和缺失运行时IO路径，不能把语法成功当成已验证这些行为。

参数错误走既有usage通道：`lfz check --json`、`lfz check --json --help`、`lfz check x.lfz --`都退出2，stdout空，stderr是用法文本，不是LFZ JSON错误对象。自动化调用必须先确认命令参数合法，再按stdout是否为结果对象处理；不能给usage错误臆造某个LFZ类名。

文件加载沿原UTF8/BOM/换行/前导规则；-e/stdin不要求前导且从line1起。stdin非法UTF8/读取失败仍为无位置IOError，JSON的line/col为null、traceback空。新命令不改变run/test已有诊断和输出协议；精确约定见 [三spec §17](../spec/interface-contract.md#17-t14-前端检查cli契约2026-10-27-冻结)。

## T15：恢复边界与副作用

attempt回调内部的NameError、TypeError、IndexError、FieldError、ZeroDivisionError、ValueError、IOError、AssertionError及整数结果越界OverflowError可变成失败记录。assert/fail在边界外仍按原方式终止；check(false)只是警告并返回false，不是可捕获错误。

SyntaxError、CosmosAnswerError、RecursionError和容量溢出OverflowError不捕获；宿主panic、abort、分配失败不是业务结果。IOError仍是原OS IO错误类别，不能据此区分所有底层资源故障。未来预算/取消也不能作为普通业务失败吞掉。

恢复的是求值深度与完整调用trace/span；失败记录保存清理前完整调用者链，不虚构attempt帧。后续错误不应带有旧失败帧。全局/闭包cell、容器、文件写入、输出、随机状态及已经创建的闭包都不回滚：attempt不是事务，也不是沙箱。外层参数校验错误可以由更外层attempt捕获，但本次尚未进入回调的调用不会自行变成Result。

## T16-C 本地模块

模块图循环/缺导出绑定等在任何初始化前报错，依赖运行错误则带真实来源停止session；读取未导出namespace字段是读取点FieldError。attempt仍不带file，而未捕获CLI错误逐帧文件定位；宿主GraphExecutionError不伪造LFZ错误。详见[模块错误边界](modules.md)。

## T17 执行限额

T17新增ExecutionLimitError（第13类）：执行步数预算已耗尽/执行已取消/执行时间上限已到。原12类字段/行为不变。attempt不能捕获或恢复资源终止，模块与闭包共享限额，真实fault来源沿C；CLI仍exit2和原错误JSON。协作边界与Ctrl-C不作承诺见[限额边界](execution-limits.md)。

## T18-A 受控子进程

子进程局部timeout/输出超量/禁用/UTF8等为约定ValueError，可attempt；全局deadline/取消ExecutionLimitError不能吞。回收diagnostics可能使原result Ok的CLI变宿主完整性失败，stdout空/exit2；--json宿主例外详见[子进程边界](subprocess.md)。

## T18-B HTTP

HTTP局部timeout/大小/UTF8等ValueError可attempt，全局取消/deadline不可吞；HTTP/子进程两个diagnostics均参与宿主完整性门禁，result Ok不充分。精确例外见[HTTP边界](http.md)。
## T19 有界逐行与JSONL

新逐行接口超长/坏UTF8为ValueError，非普通文件或读失败为IOError；回调内attempt可跳坏JSON，不能跳过未交付的超长/坏UTF8行。全局ExecutionLimitError不可吞，既有副作用不回滚；旧readFile错误不变。见[恢复边界](line-processing.md#错误恢复与资源边界)。

## T20 持久 REPL

`lfz repl` 的多行、错误恢复、真实 cell 来源、共享 stdin、命令/限额与容量边界见 [REPL 教程](repl.md)。本轮 formatter 有依据暂缓，check 不新增未冻结规则；最终候选验证见 [T20 人类指南证据](../reports/T20-guide-evidence.md)。

## T30 记录解构与 CSV

T30 **不新增错误类**，复用既有类；`attempt` 白名单仅为整数越界并列增加 `CsvSum`。

| 场景 | 错误类 | 真实消息（候选 02 / V2.0.0 实跑；语义同 V2.0.1） |
|---|---|---|
| 解构 RHS 不是 struct 实例 | `TypeError` | `记录解构需要 struct 实例，得到 array`（位置=语句 `let`） |
| 解构缺字段 | `FieldError` | `结构体没有字段 'note'`（位置=字段名） |
| 解构字段类型不符 | `TypeError` | `记录解构字段 'f' 期待 int，得到 float`（位置=字段名；无 int/float 加宽、无 string 转换） |
| 模式重复字段名 | `SyntaxError` | `记录解构重复绑定：x`（第二个名字处） |
| 不支持的标签 | `SyntaxError` | `记录解构不支持类型标签：array`（标签处） |
| 空模式 | `SyntaxError` | `这里期待 记录字段，但得到 '}'` |
| CSV 配置缺/多键 | `ValueError` | `CSV 配置缺少字段：whereField` / `CSV 配置含多余字段：debug` |
| CSV 配置值非 string | `TypeError` | `CSV 配置字段 'whereField' 必须是 string，得到 int` |
| CSV 格式/标题/列数/UTF-8/金额 | `ValueError` | `CSV 错误（记录 2，行 2，字节列 1，字段 1，字节偏移 4）：字段数不匹配：期待 2，得到 1` |
| 求和中间溢出 | `OverflowError` | `CSV 求和超出 i64 范围（记录 3，行 3，字节列 3，字段 2，字节偏移 50）` |
| 路径含 NUL | `ValueError` | `CSV 路径不能包含 NUL` |
| CSV 文件不可读（不存在等） | `IOError` | `无法读取 CSV：<path>` |

- 取消 / 截止仍是 `ExecutionLimitError`，不可被 `attempt` 捕获（契约行为，本轮未在指南示例中触发）。
- CSV 数据位置（record/line/字节列/field/字节偏移）**只嵌入 message**；脚本错误的 `source`/`span`/`traceback` 仍是 LFZ 调用点，不把 CSV 文件当脚本 source，也不新增 attempt 数据位置字段。
- 配置预检在打开文件**之前**完成，所以 `csvGroupSum({}, "missing.csv")` 报 `CSV 配置缺少字段：whereField`，而不是 IO 错误。
- 解构失败**不半发布**：目标环境不新增槽、不改旧绑定/旧 cell；右值已发生的副作用不回滚（绑定发布原子性，不是事务）。
- 普通 CSV/解构错误可被 `attempt` 捕获；取消/截止不可。`check` 完整解析模式，但不验证 RHS 值、不执行 CSV/IO。完整边界见 [记录解构与 CSV 指南](records-csv.md) 与 [T30 契约](../spec/T30-contract.md)。

## V2 语言身份：新增错误与迁移

V2 **不新增错误类**，仍为 13 个具体类（含 `ExecutionLimitError`）；以下消息分别归入既有 `SyntaxError` / `TypeError` / `ValueError` / `FieldError`。

| 场景 | 错误类 | 消息 |
|---|---|---|
| `;` 未独占一行 | `SyntaxError` | `调试分号 ';' 必须独占一行` |
| 旧 `;;` | `SyntaxError` | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` |
| 范围未闭合 | `SyntaxError` | `调试范围未闭合：缺少配对的 ';'` |
| enum 不在顶层 / 成员重复 | `SyntaxError` | `枚举声明只能出现在模块顶层` / `枚举成员名重复：'{name}'` / `枚举成员值重复：'{value}'` |
| switch 的 default 位置 / break / case 常量 | `SyntaxError` | `switch 的 default 必须位于最后且至多一个` / `switch 不会贯穿，不需要 break` / `case 值必须是常量` |
| 命名实参顺序/重复/`self:`/`_` | `SyntaxError` | 见 §2 |
| switch 无匹配且无 default | `ValueError` | `switch 没有匹配的 case，且缺少 default（值：{v}）` |
| switch case 值重复 | `ValueError` | `switch 的 case 值重复：{v}` |
| switch 被匹配值非标量 | `TypeError` | `switch 的被匹配值必须是 int / string / bool / nil，得到 {t}` |
| enum 成员缺失 | `FieldError` | `枚举 '{enum}' 没有成员 '{name}'` |
| enum 重赋值/成员赋值 | `TypeError` | `不能重新赋值枚举 '{name}'` / `枚举 '{enum}' 的成员不可修改` |
| 命名实参未知/重复/内置 | `TypeError` | 见 §2 |

迁移要点：

- 旧 `;;` 不是“换个分号”那么简单：它打印**当前可见变量快照**，而 `; … ;` 只打印**范围内发生的写入**。多数情况下删除 `;;`；需要观察时，把 `;` 放到目标数据写入的前后。
- `switch` 分支不要写 `break`（无贯穿）；`default` 必须最后。
- 内置函数暂不接受命名实参；需要命名实参时用用户函数或 lambda 包装。
- 调试范围不创建作用域，也不拦截 `return`/`break`/`continue`；早退时日志不打印。

权威规范见 [V2 契约](../spec/V2-contract.md) 与 `syntax.md` / `semantics.md` §31–§33。
