# LFZ 错误模型

## 1. 总则

- 用户可见输出只有**类名 + 中文消息**，不存在编号错误码。
- 加载 / 解析期错误：`CosmosAnswerError`、`SyntaxError`，**没有** `Traceback` 头。
- 运行期错误：帧栈非空时输出 `Traceback (most recent call last):` 头，
  逐帧显示 `File`、源码行、插入符，最后一行是 `<类名>: <消息>`。
- 运行期错误若发生在任何求值帧建立之前（典型是文件读不到），可能没有 Traceback 头。
- 退出码：`0` 成功；`1` 仅用于 `lfz test` 的用例失败；所有错误 → `2`。
- `--json` 模式仍退出 `2`，但 stdout 是单个 JSON 错误对象。

## 2. 错误类清单（13 个具体类 + 基类）

| 错误类 | 触发条件 | 消息示例 | 阶段 |
|---|---|---|---|
| `LfzError` | 基类，不直接抛出 | — | — |
| `CosmosAnswerError` | `.lfz` 文件缺少合法 `#42` 前导 | `你忘记了宇宙的答案` | 加载 |
| `SyntaxError` | 词法/语法错误 | `非法字符 '$'`；`语句之间必须有换行`；`调试分号 ';' 必须独占一行` | 加载/解析 |
| `NameError` | 引用未定义的名字 | `未定义的名字 'x'` | 运行 |
| `TypeError` | 类型/调用/参数不符；重绑定 `let`；enum 不可变；switch 非标量 | `条件必须是 bool，得到 int`；`运算符 '+' 不支持 int 与 string` | 运行 |
| `IndexError` | 数组下标越界（含负索引规范化后越界） | `下标 5 越界（长度 2）` | 运行 |
| `FieldError` | struct 缺字段；enum 缺成员；`del` 键不是数据字段 | `结构体没有字段 'missing'`；`枚举 'E' 没有成员 'M'` | 运行 |
| `ZeroDivisionError` | `/`、`%`、`div` 除数为零（含 float） | `除以零`；`对零取模` | 运行 |
| `OverflowError` | int 超出 i64；容量溢出；`int(±Inf)` | `整数溢出：结果超出 i64 范围`；`容量溢出：所需容量超出可分配上限` | 运行 |
| `ValueError` | 转换失败、格式说明符非法、空数组取极值、switch 无匹配/重复 case | `无法把 string 转换为 int（'abc'）`；`空数组没有极值（min）` | 运行 |
| `IOError` | `input()` 遇 EOF；文件读写失败 | `输入结束（EOF）`；`无法读取：{path}` | 运行 |
| `AssertionError` | `assert(cond, msg)` 失败或 `fail(msg)` | `断言失败：{msg}`；`{msg}` | 运行 |
| `RecursionError` | 求值帧深度超过 10000 层，或深结构处理超限 | `递归深度超限（超过 10000 层）` | 运行 |
| `ExecutionLimitError` | 步数预算耗尽、取消、deadline 到达 | `执行步数预算已耗尽`；`执行已取消`；`执行时间上限已到` | 运行 |

## 3. 高频 `SyntaxError` 消息

| 场景 | 消息 |
|---|---|
| 非法字符 | `非法字符 '{c}'` |
| `#` 位置非法 | `'#' 只能出现在文件首行的前导位；(字符串 / 注释 / 格式说明符内的 '#' 除外)` |
| 字符串未闭合 | `字符串字面量在此处未闭合` |
| 块注释未闭合 | `块注释在此处未闭合（缺少 '*/'）` |
| 同一逻辑行两条语句 | `语句之间必须有换行` |
| `;` 与其它记号同行 | `调试分号 ';' 必须独占一行` |
| 旧 `;;` | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` |
| 调试范围未闭合 | `调试范围未闭合：缺少配对的 ';'` |
| 枚举不在顶层 | `枚举声明只能出现在模块顶层` |
| 枚举值不是字符串 | `枚举成员值必须是字符串字面量` |
| `switch` 的 `default` 位置错误 | `switch 的 default 必须位于最后且至多一个` |
| `switch` 分支里写 `break` | `switch 不会贯穿，不需要 break` |
| `case` 值不是常量 | `case 值必须是常量` |
| 命名实参顺序错误 | `命名实参必须写在位置实参之后` |
| 命名实参重复 | `命名实参名重复：'{name}'` |
| 形参重复 | `参数名重复：'{name}'` |
| `self:` | `'self' 不能作为命名实参名` |
| 命名实参的值是 `_` | `占位符 '_' 不能作为命名实参的值` |
| 跨行位置错误 | `表达式未结束：行尾不能终止表达式；请用括号跨行` |
| 换行缺失 | `语句之间必须有换行` |
| 非法赋值目标 | `赋值左侧必须是变量、字段或下标` |
| `_` 位置非法 | `占位符 '_' 只能出现在管道右侧的调用实参中` |
| 管道多个 `_` | `管道右侧调用最多只能有一个 '_'` |
| `break` / `continue` 在循环外 | `'{kw}' 只能出现在循环体内` |
| `return` 在函数外 | `'return' 只能出现在函数体内` |
| 未列举转义 | `字符串中不支持的转义 '\{c}'` |
| 插值内换行 | `插值表达式不能跨行；请把表达式写在一行内` |
| 整数字面量越界 | `整数字面量超出 i64 范围` |
| 嵌套过深 | `嵌套深度超限（超过 1000 层）`；`表达式嵌套过深（超过 10000 层）` |
| 非 UTF-8 | `文件不是合法的 UTF-8 编码（首个非法字节位于字节偏移 {off}）` |

## 4. 高频 `TypeError` 消息

| 场景 | 消息 |
|---|---|
| 运算符类型不符 | `运算符 '{op}' 不支持 {lt} 与 {rt}` |
| 条件非 bool | `条件必须是 bool，得到 {t}` |
| 调用非函数 | `不可调用：{t} 不是函数` |
| 管道右侧非函数 | `管道右侧必须是函数，得到 {t}` |
| 参数个数不符 | `函数 {name} 期待 {n} 个参数，得到 {m}` |
| 格式说明符类型不符 | `格式说明符 '{spec}' 不适用于 {t}` |
| 重绑定 `let` | `不能重新赋值 let 变量 '{name}'；let 只锁重绑定，不锁内容` |
| switch 非标量 | `switch 的被匹配值必须是 int / string / bool / nil，得到 {t}` |
| case 基名不是 enum | `case 值必须是字面量或枚举成员（'{name}' 不是枚举）` |
| 改 enum 成员 | `枚举 '{enum}' 的成员不可修改` |
| 重绑定 enum | `不能重新赋值枚举 '{name}'` |
| 重绑定 import | `不能重新赋值导入名 '{name}'` |
| 内置收到命名实参 | `内置函数 {name} 不支持命名参数` |
| 未知命名参数 | `函数 {func} 没有名为 '{arg}' 的参数` |
| 同一形参重复指定 | `参数 '{name}' 被重复指定` |
| 管道注入冲突 | `管道注入的参数 '{name}' 已被显式指定` |
| 命名实参缺参 | `函数 {name} 期待 {n} 个参数，得到 {m}；缺少：{names}` |

## 5. 高频 `ValueError` 消息

| 场景 | 消息 |
|---|---|
| 转换失败 | `无法把 {src} 转换为 {dst}（'{text}'）` |
| 格式说明符非法 | `格式说明符非法：'{spec}'` |
| 空数组取极值 | `空数组没有极值（{func}）` |
| 随机区间非法 | `区间非法：{lo} >= {hi}` |
| `ord` 非单字符 | `ord 的参数必须是单个字符（Unicode 标量数 {n}）` |
| `chr` 非法码点 | `chr 的参数不是合法的 Unicode 码点：{n}` |
| 填充串为空 | `填充串不能为空` |
| switch 无匹配 | `switch 没有匹配的 case，且缺少 default（值：{v}）` |
| switch case 重复 | `switch 的 case 值重复：{v}` |

## 6. `check` 与 `assert` / `fail`

| 调用 | 失败行为 |
|---|---|
| `assert(cond, msg?)` | 抛 `AssertionError`（致命），进程 exit 2 |
| `check(cond, msg?)` | 向 stderr 写 `check 失败：{msg}`，返回 `false`，继续运行，exit 码不变 |
| `fail(msg?)` | 抛 `AssertionError`（致命） |

`lfz test` 把断言失败记为用例失败，退出码是 `1`；`lfz run` 是运行期错误，退出码是 `2`。
不要把两个语境的退出码混为一谈。

## 7. `attempt` 的捕获边界

`attempt(f)` 的 `f` 必须是可零参调用的函数；只调用一次。

返回字段固定为：

```text
成功：{ ok: true,  value: v, error: nil }
失败：{ ok: false, value: nil, error: { class, message, line, col, traceback } }
```

`error` 的字段插入序是 `class, message, line, col, traceback`。位置是 1-based 整数，
未知位置为 `nil`；`traceback` 是外→内的帧数组，每帧字段为 `func, line, col`。
`error` 里没有 `file` 字段。

### 可恢复（会被 `attempt` 捕获）

- `NameError`
- `TypeError`
- `IndexError`
- `FieldError`
- `ZeroDivisionError`
- `ValueError`
- `IOError`
- `AssertionError`
- `OverflowError` 中仅“整数运算超出 i64 范围”这一类

### 不可恢复（不会被 `attempt` 捕获）

- `CosmosAnswerError`
- `SyntaxError`
- `RecursionError`
- `OverflowError` 中的容量溢出
- `ExecutionLimitError`（步数、取消、deadline）
- 宿主 panic、abort、栈溢出、分配失败

`attempt` 不是事务：已发生的容器修改、全局/闭包写入、文件写入、`print`/`eprint`、
随机状态和闭包分配都保留。`check(false)` 仍只警告并返回 `false`，不是失败。

`class` 是保留字，读取错误类必须用字符串键：

```lfz
print(r.error["class"])
```

## 8. 常见错误 → 修法

| 现象 | 修法 |
|---|---|
| `CosmosAnswerError` | 首行只写 `#42`，后接换行；不要有空格、前导空行或尾随字符 |
| `SyntaxError: 语句之间必须有换行` | 一条语句一行 |
| `SyntaxError: 调试分号 ';' 必须独占一行` | 删掉行内 `;`；开/闭各占一行 |
| `SyntaxError: ';;' 已废弃…` | 改用 `;` … `;`，或直接 `print` |
| `SyntaxError: 调试范围未闭合…` | 在同一语句序列补闭合 `;` |
| `SyntaxError: 枚举声明只能出现在模块顶层` | 把 `enum` 移到文件顶层 |
| `SyntaxError: switch 不会贯穿，不需要 break` | 删掉分支里的 `break` |
| `SyntaxError: 命名实参必须写在位置实参之后` | 位置实参全部放前 |
| `TypeError: 内置函数 … 不支持命名参数` | 内置只用位置实参 |
| `TypeError: 不能重新赋值 let 变量` | 需要重绑定改用 `var` |
| `TypeError: 条件必须是 bool` | 写显式比较：`x != 0`、`len(xs) > 0` |
| `TypeError: 运算符 '+' 不支持 …` | 用 `str(...)` 显式转换 |
| `IndexError` | 用 `len` 判界；`insert` 合法域 `[0, len]` |
| `FieldError` | 先 `has(k, s)` 判断，或检查 enum 成员名 |
| `ZeroDivisionError` | 先判零；整除用 `div` |
| `OverflowError` | 收窄数值或改用 float |
| `ValueError: 无法把 string 转换为 int` | 只对数字串调用 `int` |
| `ValueError: 空数组没有极值` | 先判 `len(xs) > 0` |
| `IOError: 输入结束（EOF）` | 提供实际输入；stdin 源码模式不能再用同一 stdin 读数据 |
| `RecursionError` | 补终止条件，或改写为循环 |
