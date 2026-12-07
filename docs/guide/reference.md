# LFZ 精简语言参考

> 每一条都标注了 **spec 章节号**（`SY` = [`docs/spec/syntax.md`](../spec/syntax.md)，`SE` = [`docs/spec/semantics.md`](../spec/semantics.md)，`IC` = [`docs/spec/interface-contract.md`](../spec/interface-contract.md)）。本参考是**导读**，权威定义以 spec 为准。
> 配套：上手 [`README.md`](README.md) ｜ 教程 [`tutorial.md`](tutorial.md) ｜ 错误 [`errors.md`](errors.md) ｜ 测试 [`testing.md`](testing.md)
> 最后更新: 2026-12-07（V2.0.1：runner 通道分离修复，语法/语义与 V2.0.0 相同） by docs-writer

---

## 1. 词法要点

| 主题 | 规则 | 出处 |
|---|---|---|
| 源文件 | 后缀 `.lfz`；编码 **UTF-8** | SY §2.1 |
| BOM | 文件**开头**的 UTF-8 BOM 静默跳过（仅一个） | SY §2.1 |
| 行终止符 | 接受 `\n` / `\r\n` / `\r`，加载器统一归一化为 `\n` | SY §2.1 |
| **`#42` 前导** | **仅 `.lfz` 文件**要求：第 1 行**恰好** `#42` + 行终止符；无变体；缺失/违规 → `CosmosAnswerError`。非 `.lfz` 文件与 REPL/stdin/`-e` **豁免** | SY §2.2、§6-B1~B12 |
| 缩进 | 纯视觉，不决定块结构（块由 `{}` 决定） | SY §2.1 |
| 行注释 | `// ...` 到行尾 | SY §2.4 |
| 块注释 | `/* ... */`，**不可嵌套**，等价一个空格；未闭合 → `SyntaxError` | SY §2.4 |
| 标识符 | `(letter \| "_") {letter \| digit \| "_"}`，**仅 ASCII**；单独 `_` 是占位符 token | SY §2.6 |
| 关键字 | `let var fn return if else while for in break continue struct true false nil self`；**V2 新增保留字** `switch enum`；`case default` 是上下文关键字（仅 switch 分支位） | SY §2.6、§32.1 |
| 保留（未启用） | `match class import from try catch rescue yield async await and or not is` | SY §2.6 |
| 整数字面量 | 十进制 / `0x..` / `0b..` / `0o..`；`1_000` 合法；越界 → `SyntaxError` | SY §2.7 |
| 浮点字面量 | 必须含小数点且点后有数字，或指数式（`1e10`）；`.5` 非法 | SY §2.7 |
| 字符串 | 双引号；转义 `\n \t \r \\ \" \e \$`；未列举转义 → `SyntaxError`；`{`/`}` 是普通字符 | SY §2.8 |
| 插值 | `"${表达式}"`（见下）；`\${` 输出字面量 `${`；`$` 后非 `{` 即普通 `$` | SY §2.8、§5-A14/A15 |
| 注释 / 字符串内的 `#` | 合法（普通字符）；CODE 模式其它位置的 `#` → `SyntaxError` | SY §2.2、§6-B6 |

---

## 2. 语句（每条语句独占一个逻辑行，换行分隔）

| 语句 | 形式 | 出处 |
|---|---|---|
| 绑定 | `let 名 = 表达式` / `var 名 = 表达式` | SY §7 |
| 记录解构 | `let {名: int\|float\|string\|bool, ...} = struct实例`（仅 `let`，尾逗号可选） | SY §7、§30 |
| 赋值 | `lvalue = 表达式`；复合：`+= -= *= /= %=` | SY §7 |
| lvalue | `IDENT` 后接若干 `.字段` / `[下标]` | SY §7 |
| 函数声明 | `fn 名(参数表) { ... }` 或 `fn 名(参数表) => 表达式` | SY §7 |
| 结构体声明 | `struct 名 { 成员表 }`；成员 = `字段: 表达式` 或 `fn ...`；逗号必填、尾逗号可选 | SY §7、§5-A7 |
| `if` | `if 条件 { ... } else { ... }`（`if` 是**表达式**） | SY §7 |
| `while` | `while 条件 { ... }` | SY §7 |
| `for` | `for 变量 in 表达式 { ... }`（只能遍历 `array` / `struct`；**enum 不可迭代**） | SY §7、SE §4.5.4、§32 |
| 跳转 | `return [表达式]` / `break` / `continue`；`return` 行尾 = 返回 `nil` | SY §7、§5-A19 |
| **调试范围** | `;`（开）与 `;`（闭）各**独占一行**；范围内语句照常执行，闭合时打印写入日志 | SY §31、SE §3.6/§31 |
| 枚举声明 | `enum 名 { 成员 [= "字符串"], ... }`（仅 Program/模块顶层） | SY §32.2、SE §32 |
| 表达式语句 | 任意表达式（含语句首 `{ ... }` = 匿名 struct 字面量；`switch` 可作表达式） | SY §7、§32.4、§5-A9 |

> **换行规则**：一条语句占一条逻辑行；**唯一**的跨行手段是括号 `( )` `[ ]`（含字面量/声明体 `{ }`）。**不允许**行尾运算符续行（SY §3.1、§5-A2）。
> **`;` 不再是语句分隔符**：它只用于调试范围，且必须独占一行（SY §31）。旧 `;;` 已废弃，会报 `SyntaxError`（迁移说明见 §3.7）。

---

## 3. 表达式

| 构造 | 形式 | 出处 |
|---|---|---|
| 字面量 | `123` / `3.14` / `"文本"` / `true` / `false` / `nil` | SY §7 |
| 数组 | `[e1, e2, ...]`（逗号必填，尾逗号可选） | SY §7、§5-A8 |
| 结构体字面量 | `类型名 { 字段: 值, ... }`（类型名可省略；无类型名即匿名 `{ x: 1 }`；不要写字面方括号） | SY §7 |
| 调用 / 索引 / 字段 | `f(...)` / `a[i]` / `s.k`（同源：`s.k ≡ s["k"]`）；**下标 `[]` 只适用于 `array` / `struct` / `enum`（enum 键须 string）** | SY §7、SE §4.5.9、§32 |
| 命名实参调用 | `f(位置实参..., 名字: 表达式, ...)`；位置实参必须在前 | SY §33 |
| `switch` 表达式 | `switch 表达式 { case 常量 { ... } ... default { ... } }` | SY §32.4、SE §32 |
| 枚举成员 | `E.M` 或 `E["M"]`，返回成员字符串 | SY §32.3、SE §32 |
| 一元 | `-`（取负）/ `!`（逻辑非） | SY §4.1 |
| 二元 | 见优先级表 | SY §4.1 |
| `if` 表达式 | `if c { a } else { b }` 可作为值 | SY §7 |
| 函数字面量 | `fn(参数) { ... }` / `fn(参数) => 表达式` / `(参数) => 表达式` | SY §7 |
| 管道 | `L \|> R`（见 §4） | SY §4.3 |
| 字符串插值 | `"前缀 ${表达式[:格式说明符]} 后缀"` | SY §2.8 |

> ⚠️ **字符串不能下标**：`s[0]` 不是合法用法，会报 `TypeError: 运算符 '[]' 不支持 string 与 array / struct`。要按字符访问，先 `split("", s)` 拆成字符数组（见 §3.5）。
> **零参 `print()` 合法**：`print()` 打印一个空行；`print`/`eprint` 接受任意个（含 0 个）实参。

### 3.1 运算符优先级（高 → 低，均左结合）

| 级别 | 运算符 | 说明 | 出处 |
|---|---|---|---|
| 1（最紧） | `()` `[]` `.` | 调用 / 索引 / 字段（postfix） | SY §4.1 |
| 2 | `-` `!`（前缀） | 取负 / 逻辑非 | SY §4.1 |
| 3 | `*` `/` `%` | 乘 / 除 / 取模 | SY §4.1 |
| 4 | `+` `-` | 加 / 减 / 字符串连接 | SY §4.1 |
| 5 | `\|>` | 管道 | SY §4.1 |
| 6 | `<` `<=` `>` `>=` | 比较 | SY §4.1 |
| 7 | `==` `!=` | 相等 | SY §4.1 |
| 8 | `&&` | 短路与 | SY §4.1 |
| 9（最松） | `\|\|` | 短路或 | SY §4.1 |

> 直观规则：**`|>` 比 `+ - * / %` 松，比任何比较/逻辑运算符紧**（Elixir 位置，SY §4.1）。

### 3.2 类型化运算符（无隐式转换，唯一例外 `int → float`）

| 运算符 | 规则 | 出处 |
|---|---|---|
| `+` | `int+int`、`float+float`、`string+string`（连接） | SE §4.2 |
| `-` `*` | 数值；`*` 额外支持 `string * int`（重复，`"█" * 5`） | SE §4.2 |
| `/` | **恒返回 `float`**（`7 / 2 == 3.5`）；除零 → `ZeroDivisionError` | SE §4.2 |
| `div(a,b)` | 内置，整数**向下取整**，两参须 `int`（`div(7,2)==3`） | SE §4.2 |
| `%` | **Python 取模**，结果符号随除数（`-7 % 3 == 2`） | SE §4.2 |
| `==` `!=` | 标量按值；`array`/`struct` **深相等**（环安全）；`function` 按同一性 | SE §4.2、§4.5.9 |
| `&&` `\|\|` | 两侧与结果都必须 `bool`，短路 | SE §4.2 |
| `int`↔`float` | 算术时 `int` 加宽为 `float`（`\|int\| > 2^53` 可能不精确）；比较按**数学精确值** | SE §4.5.7 |

### 3.3 字符串格式说明符

```
format_spec = [ [fill] align ] [sign] [width] [ "." precision ] [type]
align = "<" | ">" | "^"      type = "d" | "x" | "X" | "o" | "b" | "f" | "e" | "s"
```
出处：SY §2.8。示例：`${n:05d}` → `00042`，`${n:x}` → `2a`，`${pi:.2f}` → `3.14`，`${n:>6}` → 右对齐宽度 6。非法说明符 → `ValueError`；类型不符 → `TypeError`（SE §8.1）。

**三种对齐可用**，且可带 fill 字符（`fill` 在 `align` 之前）：

| 写法 | 含义 | 实测示例（`s = "ab"`） |
|---|---|---|
| `${s:<5}` | 左对齐，宽度 5 | `[ab   ]` |
| `${s:>5}` | 右对齐，宽度 5 | `[   ab]` |
| `${s:^5}` | 居中，宽度 5 | `[ ab  ]` |
| `${s:*^7}` | fill `*` + 居中 | `[**ab***]` |
| `${s:*<7}` | fill `*` + 左对齐 | `[ab*****]` |
| `${42:05d}` | 补零（`0` 作 fill） | `[00042]` |

> ⚠️ **宽度必须是字面数字，不支持动态宽度**：`"${s:>w}"`（`w` 是变量）→ `ValueError: 格式说明符非法：'>w'`。需要"按变量宽度对齐"时，用`padEnd` / `padStart` 补齐（见 §3.5）。

### 3.4 引用语义与作用域（易错，务必记住）

| 规则 | 内容 | 出处 |
|---|---|---|
| 引用语义 | `array` / `struct` 赋值、传参**共享同一容器**；`a[i]=v` / `s.k=v` **原地修改** | SE §4.5.2 |
| 函数式更新 | 除上述赋值语法外，**所有容器内置返回新值、不改原容器**（`push`/`sort`/`map`...） | SE §4.5.2、IC §10.7 |
| `let` 边界 | `let` 只锁**重绑定**（`a = v` 非法）；容器内容修改合法（`a[0]=1` 合法） | SE §4.5.2 |
| 闭包 | **按 cell 引用捕获**外层变量，与定义处共享单元 | SE §4.5.3 |
| 条件 | 必须 `bool`（无 truthiness）；`if`/`while`/`&&`/`\|\|`/`filter` 谓词等 | SE §4.5.0 |
| **循环每轮新绑定** | 循环体里的 `let`/`var` **每执行一轮就产生一个新绑定**（各自新 cell），可放心在循环内声明；闭包捕获的是**当轮**那个 cell | SE §4.5.0、§4.5.3 |
| 值显示 | `print`/`str`/调试范围日志同一显示形式；字符串**顶层原样、嵌套加引号**；环 → `<cycle>`；enum → `<enum E>` | SE §3.7、§32 |
| **float 显示** | **最短往返优先**：先取能唯一还原该 `f64` 的最短数字串；**仅定点形式**的整值补 `.0`（`1.0`、`100.0`）；`\|x\| ≥ 1e16` 或 `0 < \|x\| < 1e-4` 改用**指数**形式且**不补** `.0`（`1e16`、`1e-5`） | SE §3.7 |

> 实测：`1.0`→`1.0`、`100.0`→`100.0`、`1.5`→`1.5`、`1e16`→`1e16`、`1e-5`→`1e-5`。两条旧读法（"最短往返""整值补 `.0`"）**不再冲突**：`.0` 只管定点形式，越出定点阈值时指数形式就是最短往返形式（SE §3.7 v1.1 补钉）。

### 3.5 字符串处理惯用法（按字符访问 / 长度 / O(n) 构建）

LFZ 的 `string` 是**不可变**的 UTF-8 字符串，**不能下标**。下面三条是日常写法（全部实测）。

**① 按字符访问 → `split("", s)`（O(n) 一次）**

`split("", s)` 把字符串按字符切成 `array[string]`，之后用**数组下标**（O(1)）即可：

```lfz
#42
let s = "abc"
let cs = split("", s)          // ["a", "b", "c"]，一次 O(n)
print(cs[0])                   // a
for c in cs { print(c) }       // 顺序遍历，总 O(n)
```

> **为什么这样而不是 `s[i]`**：LFZ 的 string 是不可变 UTF-8，按标量取第 `i` 个字符只能 `chars().nth(i)` = **O(i)**；若支持 `s[i]`，一个 `for i in range(len(s))` 的遍历就会退化 **O(n²)**。所以语言**不提供** `s[i]`（`s[0]` 直接报 `TypeError`），统一用 `split("", s)`（**一次 O(n)**，之后 O(1)/次）。

**② `len(s)` 合法，按 Unicode 标量计数**

`len` 对 string 求的是 **Unicode 标量个数**（不是字节数）：`len("abc")==3`、`len("你好")==2`、`len("a你b")==3`。注意 `len(s)` 本身是 **O(n)**；别在循环里反复对同一长串求 `len`——先 `split("", s)` 得到数组后，对数组 `len` 是 **O(1)**。

**③ 逐字符构建字符串 → `map` 一次构造数组，再 `join`**

循环内 `s = s + c` 每轮复制前缀，是 O(n²)。循环 `parts = push(c, parts)` 也会复制数组前缀，同样是 O(n²)。用 map 一次构造数组，或预分配数组后下标写入，再一次 join：

```lfz
#42
let cs = split("", "abc")
let parts = map((c) => upper(c), cs)
print(join("", parts))             // ABC
let out = map((c) => "", cs)
for i in range(len(cs)) {
    out[i] = upper(cs[i])
}
print(join("", out))               // ABC
```

若每个片段处理成本为 O(1)，以上构建为 O(片段数 + 总输出大小)。push 返回新数组，不适合长循环累积。

**按变量宽度补齐**：已实现 padEnd / padStart，宽度按 Unicode 标量计数。

```lfz
#42
let width = 5
print("[" + padEnd(width, " ", "ab") + "]")  // [ab   ]
print("[" + padStart(width, " ", "ab") + "]") // [   ab]
```

### 3.6 容易"以为不支持、其实支持"的语法（正面示例）

下面这些构造 **v1 全部可用**，但常被漏写，导致读者主动绕开：

| 构造 | 写法 | 实测结果 |
|---|---|---|
| **链式下标赋值** | `t[1][0] = 7` | `[[0, 0], [7, 0]]`（逐层定位后原地写） |
| **`else if` 链** | `if a { ... } else if b { ... } else { ... }` | 命中分支正常执行 |
| **一条串多个 `${}`** | `"${a}+${b}=${a + b}，再来一个 ${b}"` | `1+2=3，再来一个 2` |
| **零参 `print()`** | `print()` | 输出一个空行 |
| **`&&` / `\|\|` 短路** | `len(xs) > 0 && xs[0] == 1` | 左侧为假即不评估右侧（不越界）；`\|\|` 同理 |

```lfz
#42
let t = [[0, 0], [0, 0]]
t[1][0] = 7                       // 链式下标赋值
let xs = []
print(len(xs) > 0 && xs[0] == 1)  // false，短路不越界
print(len(xs) == 0 || xs[0] == 1) // true
print()                           // 空行
```

> `&&` / `||` 两侧与结果都必须是 `bool` 且**短路**（SE §4.2）。

### 3.7 调试范围 `; … ;`（V2）

**概念**：`;` 不是语句分隔符，而是**调试范围**的开/关标记。范围内的数据写入会在闭合时汇总打印；加/删 `;` 除日志外不改变程序。

**语法骨架**（照抄 SY §31.2）：

```ebnf
debug_scope = ";" , { NEWLINE | statement } , ";" ;
```

规则：

- 开、闭两个 `;` 都必须**独占逻辑行**。`; // 注释` 合法；`; x`、`let x = 1 ;`、`;;` 都非法。
- 同一层下一个 `;` 即闭合；同层两个 `;`（两行）= 一个空范围。嵌套要放进内层块（`if`/`while`/`for`/`fn`/`switch` 分支体）。
- 范围**不创建作用域**：体内的 `let`/`var` 落在包围作用域，闭合后仍可见。
- 只记录**数据变量**：`let`/`var`/解构、裸名重绑定、复合赋值、容器写入（根名）。`fn`/`struct`/`enum`/`import` 名、形参、`for` 变量、`self` 不记录。跨函数/闭包/方法体的写入不记到调用者的范围。
- 闭合时按**首次写入顺序**输出；同一 `(file, scope, name)` 只一行，值取最后一次。空日志零行。
- `return`/`break`/`continue` 或运行时错误从范围内穿出 → **不打印**，控制流/错误不变。

**输出格式**（SY §31.5、SE §3.6）：

```text
<file>.(<scope>).<name>: <value>
```

- `<file>`：源文件 basename；`-e` → `<command>`，stdin → `<stdin>`，REPL → `<repl>`。
- `<scope>`：`top`、`fn <名字>`、`fn <anonymous>`、`block L:C`（`{` 的 1-based 行列）。
- `: ` 是 ASCII 冒号 + 一个空格。
- `<value>` 与 `print` 同一显示形式。

```lfz
#42
var total = 0
;
total = 10
;
print(total)
```

文件 `ref_debug.lfz` 的 stdout：

```text
ref_debug.lfz.(top).total: 10
10
```

**常见错误**：

| 写法 | 结果 |
|---|---|
| `let x = 1 ; let y = 2` | `SyntaxError: 调试分号 ';' 必须独占一行` |
| `;;` | `SyntaxError: ';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` |
| 只开不闭 | `SyntaxError: 调试范围未闭合：缺少配对的 ';'` |

> 两个 A1 已知例外：`enum` 只能直接位于 Program（不能放进范围）；顶层 `DebugScope` 算普通语句，若写在 `import` 之前，后续 `import` 会报 `ImportOrder`（SY §31.2）。

### 3.8 `enum` 与 `switch`（V2）

**`enum` 概念**：把一组字符串常量收进一个不可变的命名空间，避免魔法字符串散落。

```ebnf
enum_decl = "enum" , IDENT , "{" , [ enum_member_list ] , "}" ;
enum_member = IDENT , [ "=" , STRING ] ;
```

- 只能直接位于 Program / 模块顶层；成员值必须是非插值字符串，省略时值 = 成员名原文。
- 成员名唯一、成员值唯一；`enum E { }` 合法。
- `E.M` / `E["M"]` 返回成员字符串；缺失 → `FieldError: 枚举 'E' 没有成员 'M'`。
- `type(E) == "enum"`；`str(E)` / `print(E)` → `<enum E>`；`len(E)` = 成员数；`has("M", E)` 查成员名。
- 枚举绑定不可重赋值（`TypeError: 不能重新赋值枚举 'E'`），成员不可修改；不支持 `for x in E`、`keys/values/entries/del` 和整表 JSON 序列化。成员本身是普通 string，可比较、拼接、进 CSV/JSON。
- 导入的枚举不能直接 `case m.E.M`（三段）；先 `let E = m.E`，再 `case E.Member`。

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

stdout：`paid`、`enum`、`2`、`true`。

**`switch` 概念**：按一个标量值选择分支的**表达式**，首匹配、无贯穿。

```ebnf
switch_expr  = "switch" , expression , "{" , { NEWLINE | case_arm }
               , [ default_arm , { NEWLINE } ] , "}" ;
case_arm     = "case" , case_const , block ;
default_arm  = "default" , block ;
case_const   = ( [ "-" ] , INT ) | STRING | "true" | "false" | "nil"
             | IDENT "." IDENT ;
```

- 被匹配值只求一次，必须是 `int`/`string`/`bool`/`nil`，否则 `TypeError`。
- `case` 值只能是 int 字面量、非插值字符串、`true`/`false`/`nil` 或 `枚举名.成员名`；重复 case 值 → `ValueError`。
- 首匹配执行，**不贯穿**，所以分支里不能写指向该 `switch` 的 `break`（`SyntaxError: switch 不会贯穿，不需要 break`）。
- `default` 可选、至多一个、必须最后。无匹配且无 `default` → `ValueError: switch 没有匹配的 case，且缺少 default（值：...）`。
- 每个分支体是块，各自新作用域；`switch` 的值 = 选中块的块值（空块 → `nil`）。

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

stdout：`已付款`、`未知`。

### 3.9 命名实参（V2）

**概念**：调用时用 `名字: 值` 指定形参，顺序无关。

```ebnf
call_args = [ positional , { "," , positional } , [ "," ] ]
          , [ named , { "," , named } , [ "," ] ] ;
named     = IDENT , ":" , expression ;
```

- **位置实参必须全部在前**；命名之后又写位置 → `SyntaxError: 命名实参必须写在位置实参之后`。
- 同一调用命名重复、形参重名、`self:`、命名值是 `_` → `SyntaxError`。
- 用户函数 / lambda / 方法支持；**内置函数暂不支持**（`len(x: xs)` → `TypeError: 内置函数 len 不支持命名参数`）。
- 未知名字、同一形参被位置+命名或两次命名、缺参 → `TypeError`；缺参消息带 `缺少：{names}`。
- 求值顺序：被调者 → 位置实参（左→右）→ 管道表达式 → 命名实参（左→右）；绑定失败发生在调用点，实参副作用不回滚。
- 管道：无 `_` 时注入**最后一个形参**（已被显式指定 → `管道注入的参数 '...' 已被显式指定`）；`_` 可指定位置，`_` 与命名撞同一形参 → `参数 '...' 被重复指定`。

```lfz
#42
fn area(width, height) => width * height
print(area(height: 3, width: 4))
fn clamp(lo, hi, x) => if x < lo { lo } else if x > hi { hi } else { x }
print(clamp(x: 42, hi: 10, lo: 0))
```

stdout：`12`、`10`。

---

## 4. 管道 `|>`（特色）

- 语法：`L |> R`，其中 `R` 是调用、函数名、方法或 lambda；解析期脱糖（运行时零开销，SY §4.3）。
- **data-last**：`L |> F(a1,...,an)` 把 `L` **追加为末参**；**无 `_`** 时如此。V2 中若调用含命名实参，管道注入目标是**最后一个形参**（不是追加到命名列表末尾）；该形参已被显式指定 → `TypeError`（SY §33.2、SE §33）。
- **`_` 占位**：右侧调用中**恰有一个** `_` → `L` 替换该位；**≥2 个 `_`** → `SyntaxError`。`_` 只能作位置实参，不能作命名实参的值。
- `L |> R`（`R` 非调用）→ `R(L)`；`R` 不是函数 → `TypeError: 管道右侧必须是函数，得到 ...`。
- `_` **只绑定词法上直接包含它的最近管道的 RHS**，且**不得出现在 lambda 体内**（SY §4.3 规则 6、§5-A24）。
- 左结合：`L |> R1 |> R2` = `R2(R1(L))`。

> 示例：`xs |> sum()` ≡ `sum(xs)`；`xs |> map((x) => x * 2)` ≡ `map((x) => x * 2, xs)`；`8 |> div(_, 2)` ≡ `div(8, 2)`。

---

## 5. 内置函数速查（79 个，全部 **data-last**）

> 出处：IC §10.7。约定：**被操作数据恒为最后一个参数**；`xs |> f(...)` 把 `xs` 注入末参。**除赋值语法外一律"返回新值、不改原容器"**（A1，SE §4.5.2）。参数类型/数量不符 → `TypeError`。

### 5.1 核心 / 数组（23）

| 内置 | 签名 | 返回 | 说明 |
|---|---|---|---|
| `len` | `len(x) -> int` | `int` | array 元素数 / struct **数据字段**数 / **string 的 Unicode 标量数** / **enum 成员数**（`len("abc")==3`、`len("你好")==2`）；对 string 是 **O(n)** |
| `range` | `range(n) -> array[int]` / `range(lo, hi) -> array[int]` | `array[int]` | `[0,n)` / `[lo,hi)`；n<=0 / hi<=lo → 空；须 int，只有 1/2 参，无 step。物化数组，时间/内存 O(结果长度)，超容量 → OverflowError |
| `push` | `push(v, xs) -> array` | `array` | 追加（新数组） |
| `pop` | `pop(xs) -> array` | `array` | 去掉末元素；空 → `IndexError` |
| `removeAt` | `removeAt(i, xs) -> array` | `array` | 去下标 `i`（支持负索引）；越界 → `IndexError` |
| `insert` | `insert(i, v, xs) -> array` | `array` | 在 `i` 插入；`i ∈ [0,len]`（不支持负索引） |
| `swap` | `swap(i, j, xs) -> array` | `array` | 交换（支持负索引） |
| `slice` | `slice(from, to, xs) -> array` | `array` | `xs[from..to]`；越界夹取 |
| `min` `max` | `min(xs)` / `max(xs)` | 元素 | 全序；空 → `ValueError` |
| `sum` | `sum(xs) -> number` | `int`/`float` | 全 int → int（溢出 → `OverflowError`）；空 → `0` |
| `minBy` `maxBy` | `minBy(keyFn, xs)` / `maxBy(keyFn, xs)` | 元素 | 以 `keyFn` 结果为准；空 → `ValueError` |
| `sort` | `sort(xs) -> array` | `array` | 升序（稳定）；元素须同型可比 |
| `sortBy` | `sortBy(keyFn, xs) -> array` | `array` | 按 key 升序（稳定） |
| `map` | `map(f, xs) -> array` | `array` | 逐元素 `f` |
| `filter` | `filter(pred, xs) -> array` | `array` | `pred` 须返回 `bool` |
| `findIndex` | `findIndex(callback, xs) -> int \| nil` | `int`/`nil` | 从左到右对浅快照调用单参回调，首次返回 `true` 的元素给出零基下标；无匹配返回 `nil`（不是 `-1`）。回调须返回 `bool`；命中即停。见 [findIndex 指南](find-index.md)、规范 §28 |
| `reduce` | `reduce(f, init, xs) -> value` | 任意 | `f(acc, x)` 左折叠 |
| `take` `drop` | `take(n, xs)` / `drop(n, xs)` | `array` | 前 `n` 个 / 去前 `n` 个 |
| `each` | `each(f, xs) -> nil` | `nil` | 仅副作用遍历 |
| `contains` | `contains(v, xs) -> bool` | `bool` | 仅 array；用深相等、环安全的 == 查找。O(n) 线性扫描；容器元素比较另计成本。避免循环内反复扫描长数组；struct 键用 has |

### 5.2 struct / 字典（5）

| 内置 | 签名 | 返回 | 说明 |
|---|---|---|---|
| `keys` | `keys(s) -> array[string]` | `array` | **数据字段**键，**字节序升序** |
| `values` | `values(s) -> array` | `array` | 与 `keys` 同序 |
| `entries` | `entries(s) -> array` | `array[[k,v]]` | 元素 `[key, value]`，按 `keys` 序 |
| `has` | `has(k, s) -> bool` | `bool` | struct 数据字段（方法 → `false`）；**enum 成员名**（V2） |
| `del` | `del(k, s) -> struct` | `struct` | 去 `k`（新 struct）；缺失/方法 → `FieldError` |

> **数据面**：方法（函数值字段）**不参与** `keys`/`values`/`entries`/`has`/`len`/`del`/`==`/display（A5，SE §3.7、§4.5.9）。`enum` 只支持 `len`/`has`/`E.M`/`E["M"]`；`for`、`keys`/`values`/`entries`/`del` 与整表 JSON 序列化不支持。

### 5.3 字符串（13）

| 内置 | 签名 | 说明 |
|---|---|---|
| `split` | `split(sep, s) -> array[string]` | `sep` 空串 → 按字符切分 |
| `join` | `join(sep, xs) -> string` | 元素须为 string |
| `trim` | `trim(s) -> string` | 去首尾空白 |
| `upper` `lower` | `upper(s)` / `lower(s)` | ASCII 大小写 |
| `replace` | `replace(old, new, s) -> string` | 全部替换 |
| `repeat` | `repeat(n, s) -> string` | `n<=0` → 空串 |
| `startsWith` | `startsWith(prefix, s) -> bool` | 前缀判断 |
| `endsWith` | `endsWith(suffix, s) -> bool` | 空 suffix → true；O(m)，m 为后缀长度 |
| `indexOf` | `indexOf(sub, s) -> int` | 首次匹配的 Unicode 标量下标；无匹配 → -1；空 sub → 0。最坏 O(n·m) |
| `substring` | `substring(from, to, s) -> string` | 标量半开区间；两端夹取至 [0,len(s)]，负数夹至 0；from>=to → 空串。非空结果 O(min(to,len(s)))，须扫描 UTF-8 前缀；空区间可直接返回 |
| `padEnd` | `padEnd(width, fill, s) -> string` | 右侧重复 fill，按标量截断至 width；width<=len(s) 返回原串；fill 空 → ValueError |
| `padStart` | `padStart(width, fill, s) -> string` | 左侧补齐，其余同 padEnd |

> 新增字符串内置全 data-last；width/from/to 须 int，其余参数须 string。pad* 复杂度 O(n+m+输出宽度)，包含 s、fill 的标量计数。Unicode 标量不是字节或用户感知字形（组合字符、表情序列可能含多个标量）。

### 5.4 数学 / 随机 / 转换 / IO / 断言（29）

| 内置 | 签名 | 说明 |
|---|---|---|
| `abs` | `abs(x) -> number` | **同型、绝不加宽**；`i64::MIN` → `OverflowError` |
| `floor` `ceil` | `floor(f)` / `ceil(f) -> int` | 向下 / 向上取整（int 实参先加宽） |
| `round` | `round(f) -> int` | 四舍六入五成双（banker's rounding） |
| `sqrt` | `sqrt(f) -> float` | `f<0` → `NaN` |
| `pow` | `pow(a, b) -> float` | 溢出 → `±Inf` |
| `div` | `div(a, b) -> int` | 两参须 int；向下取整；`b==0` → `ZeroDivisionError` |
| `rand` | `rand() -> float` | `[0.0, 1.0)` |
| `randInt` | `randInt(lo, hi) -> int` | `[lo, hi)`；`lo>=hi` → `ValueError` |
| `seed` | `seed(n) -> nil` | 固定随机序列 |
| `str` | `str(x) -> string` | 显示形式（SE §3.7） |
| `int` | `int(x) -> int` | 向零截断；`NaN` → `ValueError`；`±Inf`/超 i64 → `OverflowError` |
| `float` | `float(x) -> float` | 支持 `"inf"`/`"-inf"`/`"nan"` |
| `type` | `type(x) -> string` | `"int"/"float"/"string"/"bool"/"nil"/"array"/"struct"/"function"/"enum"` |
| `print` `eprint` | `print(...)` / `eprint(...) -> nil` | 显示形式拼接、空格连接、末尾换行（stdout / stderr） |
| `input` | `input(prompt?) -> string` | 先打印 prompt；EOF → `IOError`；去行尾换行 |
| `assert` | `assert(cond, msg?) -> nil` | 失败 → `AssertionError`（致命） |
| `check` | `check(cond, msg?) -> bool` | 失败 → stderr 警告 + 返回 `false`，**不中断** |
| `fail` | `fail(msg?) -> never` | 抛 `AssertionError`（致命） |
| `sin` / `cos` | `sin(f) -> float` / `cos(f) -> float` | 弧度；O(1)；±Inf/NaN → NaN |
| `log` | `log(f) -> float` | 自然对数；O(1)；负数 → NaN，0 → -Inf（不抛除零错误） |
| `exp` | `exp(f) -> float` | e 的 f 次幂；O(1)；溢出 → +Inf |
| `ord` | `ord(c) -> int` | c 须恰一个 Unicode 标量的 string；成功 O(1)；非法串 ValueError 需报告完整标量数，O(n)；非 string → TypeError，O(1) |
| `chr` | `chr(n) -> string` | n 须 int，合法范围 0..0x10FFFF，排除代理区 0xD800..0xDFFF；非法 → ValueError；O(1) |
| `readFile` | `readFile(path) -> string` | 整文件 UTF-8 读取；非法 UTF-8 / 读取失败 → IOError |
| `writeFile` | `writeFile(path, contents) -> nil` | UTF-8 覆盖写，创建/截断文件；失败 → IOError |
| `appendFile` | `appendFile(path, contents) -> nil` | UTF-8 追加；不存在则创建；失败 → IOError |

> 文件 IO 的 path / contents 须 string，不隐式转换；写数字先 str(42)。相对路径基于解释器进程当前工作目录，与脚本所在目录无关。路径原样交给 OS，不展开 ~，不自动创建父目录，不做规范化或沙箱；二进制/目录 API 不提供。读返回 string，写/追加返回 nil；时间及内存按文件大小计；结果依赖文件系统与 cwd。多片段拼接用 map 或预分配数组后 join，循环 push 也会复制前缀。
> sin/cos/log/exp 接受 int 并加宽为 float；大于 2^53 的整数加宽可能失精度。NaN/Inf 遵 IEEE-754；`/ 0` 和 `% 0` 仍抛 ZeroDivisionError。
> `seed` 未调用时用时间种子；文件 IO 还依赖文件系统与 cwd。需要可复现时，固定种子、输入内容及显式参数（IC §10.7、§16）。
> 数值内置加宽口径：`floor`/`ceil`/`round`/`sqrt`/`pow`/`sin`/`cos`/`log`/`exp` 接受 `int` 并加宽为 `float`；`abs` 同型不加宽（IC §10.7「数值内置形参加宽」）。

### 5.5 参数与 JSON（3；1.4.0，IC §16）

| 内置 | 签名 | 说明 |
| -- | -- | -- |
| `argv` | `argv() -> array[string]` | 本次执行 `--` 后参数，不含解释器/脚本名；每次返回新数组，无参数为 `[]` |
| `jsonParse` | `jsonParse(text) -> value` | 严格单个 JSON 文本；null/bool/string/array/object → nil/bool/string/array/匿名 struct |
| `jsonStringify` | `jsonStringify(value) -> string` | 紧凑 JSON，无尾换行；struct 数据字段按 UTF-8 字节序排列 |

- JSON 整数词法必须在 i64 范围，超出即 `ValueError`，不退化成浮点。带 `.`/`e`/`E` 的词法为有限 f64；有限舍入和下溢遵 IEEE-754，保留浮点负零。序列化 float 保留类型，例如 `1.0` 和 `-0.0`，不等同于通用 `str` 的格式规则。
- 禁止 BOM、注释、尾逗号、单引号、裸键、前导 `+`/非法零、NaN/Infinity、裸控制字符；空白仅空格/TAB/LF/CR。正确解码 UTF-16 代理对，拒孤立代理。解码后重复键拒绝，如 `"a"` 和 `"\u0061"`。
- 解析内容里的 `$`、`${...}` 是普通数据。序列化不转义 `$`、`/` 和其它 Unicode；控制字符、双引号和反斜杠按 JSON 转义。
- 同时打开的 array/object 容器最多128层；标量为0层，空容器为1层，解析与编码同口径。循环引用拒绝；共享但无环子树可重复编码。
- struct 使用数据面，忽略函数值方法字段；根函数、数组中的函数和结构体模板拒绝，NaN/Inf拒绝；不执行方法、不修改输入、不返回部分结果。**enum 命名空间本身**与 `function` 同档拒绝；`jsonStringify(E.M)`（成员是 string）正常。错误和精确偏移见 [errors.md §8](errors.md)。
- `argv` 是一等函数值，`type(argv)=="function"`、`str(argv)=="<fn argv>"`，同次执行身份稳定；词法变量仍优先，可遮蔽。只有该内置在本轮新增取值能力；其它内置作回调须用 lambda 包裹，例如 `map((s) => jsonParse(s), texts)`。
- 解析时间 O(n + Σk log k)，n为输入字节数、k为各对象键数，键比较成本另计；空间O(n)，递归128有界。编码时间按展开输出字节数与各对象键排序计，共享子树每次出现都计入输出。struct字段索引为平均查找优化，不能称最坏O(1)；不暴露哈希迭代顺序。

代码入口为 `lfz [run] -e CODE [-- ARG...]` 和 `lfz [run] - [-- ARG...]`，分别显示伪路径 `<command>` / `<stdin>`，源码行从1开始且无需文件 `#42` 前导。stdin读取UTF-8到EOF，随后 `input()` 读EOF报IOError。文件入口原前导规则不变。CLI `--json` 为状态协议，不自动返回最后表达式；`-e` 下一项及 `--` 之后均不解析选项。

### 5.6 CSV（2；T30，三 spec §30）

| 内置 | 签名 | 说明 |
| -- | -- | -- |
| `csvRead` | `csvRead(path) -> array[struct]` | 全量读取普通文件 CSV；每条记录一个匿名 struct，字段序=标题序，**值全是 `string`** |
| `csvGroupSum` | `csvGroupSum(config, path) -> struct` | `config` 恰四键 `{whereField, equals, groupField, sumField}`（全 `string`）；先筛后解析金额，分组原文为键、`i64` 为值 |

- 两者都只能**直接调用/管道脱糖**，不是一等函数值；裸名 `csvRead` 是 `NameError`。支持 `"x.csv" |> csvRead` 和 `"x.csv" |> csvGroupSum(cfg)`。
- **预检先于 IO**：`csvRead` 检查 arity/path 类型/NUL；`csvGroupSum` 再按 `whereField,equals,groupField,sumField` 查缺键、按 UTF-8 字节序查多余键、查四值类型，配置错不会先打开文件。
- CSV 值**不推断类型**：`"12"`、`"true"`、空串都是 `string`，需显式 `int()`/`float()`。
- `csvGroupSum` 只对 **where 完全相等**的行解析金额（无 trim、无大小写折叠）；金额先 Rust `str::trim`，可选一次 `+/-`，至少一个 ASCII 数字，禁下划线/小数点/指数/十六进制/非 ASCII 数字，范围 `i64`；按输入顺序 `checked_add`，**中间溢出即失败**。无匹配/仅标题 → `{}`；零和组保留。
- 返回 struct 的分组首次出现顺序只影响内部插入序；`jsonStringify` 仍按 **UTF-8 字节键序**输出，紧凑、无尾换行。
- 错误不新增类：配置/数据/标题/列数/UTF-8/金额 → `ValueError`；配置值类型 → `TypeError`；求和溢出 → `OverflowError`；文件不可读 → `IOError`；取消/截止 → `ExecutionLimitError`（不可 `attempt`）。数据位置只在 message，脚本 span 仍是调用点。
- `csvRead` 全量物化，内存随文件增长；`csvGroupSum` 不保存历史行，但内存随**不同分组数**增长，**不是**流式恒定内存。同步 OS IO 与单次哈希/分配不可硬中断，不承诺硬实时/沙箱；`check` 不执行 IO。详见 [记录解构与 CSV 指南](records-csv.md)。

---

## 6. 一页纸自检清单

- [ ] 文件第 1 行是 `#42`（且仅 `.lfz` 文件需要）。
- [ ] 用**换行**分隔语句；`;` 只用于调试范围且独占一行，旧 `;;` 已废弃。
- [ ] 调试范围只观察**数据写入**；形参、`for` 变量、`self`、函数/结构体/枚举名不会出现在日志里。
- [ ] `enum` 只在 Program/模块顶层；成员值是 string；不要 `for x in E`。
- [ ] `switch` 无贯穿，不要写 `break`；无 `default` 时必须保证有匹配，否则 `ValueError`。
- [ ] 命名实参只用于用户函数/lambda/方法；内置函数不接受命名实参。
- [ ] `if`/`while` 条件一定是 `bool`。
- [ ] 不会重绑定的用 `let`，要改值用 `var`。
- [ ] `array`/`struct` 是引用；想"复制"需自己构造新容器。
- [ ] 容器内置返回**新值**：`xs = push(v, xs)`。
- [ ] 除法语义：`/` → float；整数除法用 `div`；`%` 是 Python 取模。
- [ ] 管道 data-last：`xs |> f(a)` = `f(a, xs)`。
- [ ] 跨行只靠括号；字符串/插值内**不能**换行。
- [ ] 字符串**不能下标** `s[0]`；按字符访问用 `split("", s)`（§3.5）。
- [ ] 循环体里的 `let`/`var` **每轮都是新绑定**，可放心在循环内声明。
- [ ] 逐字符**别**用 `s = s + c`（O(n²)）；改用 map 或预分配后下标写入，再 join（§3.5）；循环 push 同样是 O(n²)。
- [ ] 格式对齐用 `<`/`>`/`^`（可带 fill）；**动态宽度不支持**，用 `repeat` 手工补。
- [ ] `range` 接受 1 或 2 个 int 参数；无 step 参数。
- [ ] 对齐/退出码等细节：退出码 `0` 成功 / `1` **测试用例失败** / `2` **任何错误**；`assert` 在 `run` 下走错误类 → 退出 **2**（见 [`errors.md` §3.4](errors.md)、[`testing.md` §5](testing.md)）。

---

## 7. spec 章节索引

| 你想查 | 看 |
|---|---|
| 词法、`#42`、注释、字面量、字符串插值 | `syntax.md` §2、§6 |
| EBNF 文法 | `syntax.md` §7 |
| 语句 / 块 / 换行模式 | `syntax.md` §3 |
| 优先级、管道脱糖 | `syntax.md` §4 |
| 歧义消解（A1–A28，含 v2 增补） | `syntax.md` §5 |
| 调试范围、enum/switch、命名实参 | `syntax.md` §31–§33、`semantics.md` §31–§33、`V2-contract.md` |
| 值显示、求值语义、错误模型 | `semantics.md` §3.6、§3.7、§4.5、§8 |
| 79 个内置函数表 | `interface-contract.md` §10.7、§16、§18、§25、§28、§30 |
| 记录解构文法/语义、CSV 内置 | `syntax.md` §30、`semantics.md` §30、`T30-contract.md` |
| 错误类实现映射、loader、`Span`、帧 | `interface-contract.md` §8.1、§10 |
| 非执行check命令、JSON标记及限制 | 三spec §17 |
| 下游硬性要求（含 docs / runner 契约） | `interface-contract.md` §11 |

## 8. 非执行语法检查命令

| 形式 | 输入规则 |
| -- | -- |
| `lfz check FILE` | 按显式run加载任意路径；`.lfz`/`.LFZ`首行仍须精确`#42`及换行，其它扩展名豁免 |
| `lfz check -e CODE` | CODE是紧随`-e`的完整单项字符串，无需`#42`；空CODE合法 |
| `lfz check -` | 从stdin读UTF-8源码至EOF，无需`#42` |

命令只复用现有加载/词法/语法/AST深度检查，不新增LFZ语法或内置。即使在未执行分支或函数体内，语法错误仍会拒绝；名称解析、类型、arity、let重绑定、运行时IO路径、终止性均不在检查范围。`print(1 / 0)`、`unknownName`等语法有效源码可以检查成功。语言内置 `check(condition)`仍是运行时非致命断言，与CLI子命令不同。

成功正常模式双流空、退出0；前端错误stderr诊断、stdout空、退出2。合法check的JSON成功为 `{"ok":true,"mode":"check","executed":false}`；失败在这三个字段后按既有顺序接 `error/message/file/line/col/traceback`。这里的前端定位条目不表示实际执行过的调用栈。旧run/test的JSON不变。

CODE原样保护，即使等于`--json`、`--`、`--help`或空字符串也按源码解析；CODE外`--json`可前后放置、重复幂等。CODE外任何`--`、多源、缺源、缺CODE、未知选项及`check --help`均是CLI参数错误：即使有`--json`也只写stderr文本、stdout空、退出2。以`-`开头的文件路径写成`./-name`或完整路径。

`-e`错误伪路径为`<command>`，stdin为`<stdin>`，行列从1开始。文件的前导消费与偏移沿既有loader。读取/解码stdin失败沿用无位置的 `IOError: 无法读取标准输入`。正式契约见三spec §17；check并不承诺检查宿主读取设备不会等待，也不是安全沙箱。

## T15：attempt(f) 受控调用

| 接口 | 结果 | 边界 |
| -- | -- | -- |
| `attempt(f)` | 恰一参，调用零参数函数一次；新struct字段顺序为ok/value/error | f不是函数或需要非零参数，直接TypeError；求实参期间错误也在边界外 |

成功 `{ok:true,value:v,error:nil}`；失败 `{ok:false,value:nil,error:e}`。成功nil也必须看ok区分。value保留原引用，不深复制。error字段按class/message/line/col/traceback插入；traceback完整外到内，帧为func/line/col，没有file。位置1-based，无位置为nil。字段class是保留字，用 `r.error["class"]`。jsonStringify仍按原规则排序键；若成功value含函数或环，不能保证整个结果可JSON编码。

仅argv保持既有一等内置函数值；attempt自己和普通内置仍不能独立取值。请用闭包包装 `attempt(() => readFile(path))`，不能写 `attempt(readFile)`。管道 `f |> attempt` 等价于attempt(f)。名称可被用户绑定遮蔽。lambda要返回空struct后取字段时写 `() => ({}).missing`，避免把{}解析成函数块。

可恢复和传播规则见[错误指南](errors.md)与[完整教程](error-recovery.md)。规范为syntax/semantics/interface-contract §18，内置总数73包含特殊Interp入口attempt；不改变普通/HOF ABI。

## T16-C 本地模块

模块接口不新增内置：`import lib from "./lib.lfz"`与`export x, f`仅直接顶层；先import再其它语句。namespace快照/共享、函数home globals、graph模板与legacy默认值区别、RustAPI迁移详见[模块教程](modules.md)，规范三spec §20–21。

## T17 执行限额

新增执行CLI两token限额与EvalLimits三个owned入口，不新增内置或LFZ文法。73内置不变，错误类扩为13；旧12类及JSON键保持。精确usage/CODE与argv保护见[执行限额](execution-limits.md)，以三spec §22为准。

## T18-A 受控子进程

exec恰三参，返回stdout/stderr/exitCode/signal，非零exit正常；绝对.exe/CRTargv/raw合并bytes及UTF8、局部timeout与全局终止区别见[子进程指南](subprocess.md)，精确规范§23。内置74，错误类仍13。

## T18-B HTTP

新增httpRequest(method,url,headers,body,timeoutMs,maxResponseBytes)：headers为重复pairs、4xx正常值、strictUTF8，限额按API头文本+body而非wire。精确契约§24与[HTTP参考](http.md)。
## T19 有界逐行与JSONL

forEachLine(callback,maxLineBytes,path)为特殊内置，回调恰2参返回严格bool；结果lines/stopped，cap为LF前raw字节含CR，1..16MiB。逐行/UTF8/共享预算及文件边界见[完整参考](line-processing.md)，规范三spec §25；共76内置、13错误类，无新CLI。

## T20 持久 REPL

`lfz repl` 的多行、错误恢复、真实 cell 来源、共享 stdin、命令/限额与容量边界见 [REPL 教程](repl.md)。本轮 formatter 有依据暂缓，check 不新增未冻结规则；最终候选验证见 [T20 人类指南证据](../reports/T20-guide-evidence.md)。

## T30 记录解构与 CSV

`let {name: int|float|string|bool} = structExpr` 一次检查、一次绑定，单次求值、四精确类型、无隐式转换；失败不半发布。`csvRead` 全量返回 struct 数组且值全为 `string`；`csvGroupSum(config, path)` 先预检配置、再按 where 筛选、只解析匹配行的 i64 金额并分组求和。完整讲解、边界与实跑示例见 [记录解构与 CSV 指南](records-csv.md)，权威细则见 [T30 契约](../spec/T30-contract.md)。
