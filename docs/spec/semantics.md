# LFZ v1 语义规范（semantics.md）

> 本文件是 LFZ v1 的唯一事实源（冻结于 2026-09-23）。变更须先 ADR，后改文档。
> **v2.0.0（2026-12-04）**：§3.6 重写为调试范围、§3.7 增 `enum` 显示、§4.2 增 enum 相等、§4.5.0 值类型、§4.5.1 求值顺序、§8.1 错误表；新增 §31–§33。ADR 见 `DECISIONS.md`；实施契约见 [V2-contract.md](./V2-contract.md)。
> 作者: language-architect ｜ 状态: **spec v1 = FROZEN** ｜ 冻结 ADR: `.opencode/team/DECISIONS.md` D-016「spec v1 冻结」
> 冻结基线: `.opencode/team/DRAFT-LFZ-v0.5.md`（含 3 处冻结前补钉）
> 同族文件: [syntax.md](./syntax.md) ｜ [interface-contract.md](./interface-contract.md)

本文件定义 LFZ 的**意义**：值模型与引用语义、作用域 / 闭包 / cell、求值顺序与确定性语义（§4.5）、错误语义（§8）。**形式**（词法、EBNF、语句 / 表达式 / 块、优先级、歧义审计）见 [syntax.md](./syntax.md)；**实现契约**（`Span` / 帧 / `LfzError` / 作用域标签 / 调试日志 / loader / 内置函数表）见 [interface-contract.md](./interface-contract.md)。

**本文件内容映射（保留原 DRAFT 章节编号以利交叉引用）**：§3.6、§3.7、§4.2、§4.5（§4.5.0–§4.5.11）、§8（§8.1–§8.4）；**v2.0.0 新增 §31–§33**。
**不在本文件**：§2 / §3.1–§3.5 / §4.1 / §4.3 / §4.4 / §5 / §6 / §7 / §9（→ syntax.md）；§10 / §11 / §13（→ interface-contract.md）；§8.1 的**实现枚举**（→ interface-contract.md §8.1 / §10.4）。

---

## 3.6 `; … ;` —— 调试范围（语义，v2.0.0 冻结）

> 语法（独占行 / 成对 / 嵌套 / 错误 / 位置）见 [syntax.md](./syntax.md) §31；实现契约见 [interface-contract.md](./interface-contract.md) §31 与 [V2-contract.md](./V2-contract.md) §4。本节**取代** v1 的 `;;` 语义。

**语义（规范性）**：

1. **不创建作用域（A1）**：范围体在**包围作用域**执行。加/删 `;` 不改变名字解析、绑定生命周期、闭包捕获或程序结果；唯一可见差异是日志。
2. **日志生命周期**：进入范围时创建空日志；闭合 `;` 执行时输出并丢弃；范围不产生其它副作用。
3. **只记数据变量写入**，且只记**词法上位于范围内、且不在任何 `fn` / lambda / 方法体内**的写入语句：
   - `let` / `var` 声明（含记录解构的每个绑定名）；
   - 裸名赋值、复合赋值（`+=` / `-=` / `*=` / `/=` / `%=`）；
   - 容器元素/字段写入 `a[i] = v`、`s.k = v`、`s["k"] = v`，记**根变量名** `a` / `s`。
   **不记**：`fn` / `struct` / `enum` 声明名、`import` 别名、形参/`for` 变量的**绑定事件**、`self`（方法接收者）、只读访问、范围外写入、被调用函数/闭包/方法体内的写入。
   **形参 / `for` 变量 / `self`（规范性）**：形参与 `for` 变量的**绑定事件**不是语句，不记账（**只绑定 → 不打印**）；若范围体内用赋值或复合赋值**显式改写**它们（`p = e` / `p += e`），或以它们为根的容器写入（`a[i] = e`），按普通数据写入记账（**→ 打印**，标签取该名字绑定所在作用域）；`self`（方法接收者）**永久排除**——`self.x = e` 或 `self` 重绑定都**不记账、不打印**。
4. **静态范围**：跨函数/闭包修改**不追踪**。范围体内调用的函数中发生的写入不属于该范围；范围内定义、范围外调用的闭包同理。
5. **身份**：`(文件, 作用域标签, 变量名)`。作用域标签 = **绑定所在作用域**（闭包捕获变量取 **home 作用域**，不是闭包自身），与写入点所在块无关：
   - `top`：Program/模块顶层、REPL 根、`-e`/stdin 顶层；
   - `fn <名字>`：命名函数体（含 struct 方法）；
   - `fn <anonymous>`：匿名 `fn` / lambda 体；
   - `block L:C`：`if`/`else`/`while`/`for` 的体块与 `switch` 分支体块；`L:C` 为该 `{` 的 1-based 行:列（Unicode 标量计数）。
6. **去重与顺序**：同一身份多次写入 → 原位更新（位置取**首次**、值取**最后一次**）；不同作用域同名变量 → **两行**；输出顺序 = **首次写入的执行顺序**。同一作用域内的重声明按同一身份合并。
7. **值**：标量为最后一次写入的值；`array` / `struct` 保存引用，显示**闭合时内容**（范围期间被外部函数修改的内容可见，但该修改不新增日志行）。
8. **输出**：逐行 `<file>.(<scope>).<name>: <value>\n`；ASCII 冒号 + 一个空格；值用 §3.7 显示形式；空日志**零行**；通道与 `print` 相同（stdout；`--json` 下 stderr）；写失败 → `IOError`（span = 闭合 `;`）。
9. **控制流**：`return` / `break` / `continue` 从范围内直接穿出，或运行时错误 → 闭合点未执行 → **不输出**，日志丢弃；控制流/错误语义不变。范围内**调用**的函数里的 `return` 只返回该函数，范围继续。
10. **范围语句的值** = 体块的块值（末条表达式）；放在函数体末尾时保持隐式返回，不因插入 `;` 变成 `nil`。
11. **可重入**：函数内范围按每次调用独立日志；嵌套范围各自独立，内层写入不记入外层。
12. **不扣额外步**：`DebugScope` 本身不经过 `exec_stmt` 的计步 `poll`（体内节点照常计步）；打印（含 stdout 写）不扣 LFZ 步。这保证加/删 `;` 不改变 `ExecutionLimit` 观测。
13. **struct 默认值求值 = 追踪屏障**：模板默认值在实例化时求值，但其词法位置在 struct 声明处、不属于实例化点的范围；求值期间压 `Barrier`，默认值内的写入**不进任何外层范围**。默认值内**自己开的** `; … ;` 范围照常记账（它在屏障之上）。

> `;;`（v1）已废止：`;;` 是两个 `SEMI` 同行 → `SyntaxError`（迁移消息见 [syntax.md](./syntax.md) §31.4）。

---

## 3.7 值的显示形式（供 `print` / 调试范围 / `str()` 复用）

| 类型 | 顶层 | 嵌套在 array/struct 内 |
|---|---|---|
| `nil` | `nil` | `nil` |
| `bool` | `true`/`false` | 同 |
| `int` | 十进制 | 同 |
| `float` | 最短往返（**以最短往返为准**）；**定点形式**整值补 `.0`（`1.0`）；`|x| ≥ 1e16` 或 `0 < |x| < 1e-4` → **指数形式**（`1e16`、`1e-5`，**不加** `.0`） | 同 |
| `string` | **原样，不加引号** | **加 `"`，内部按转义输出** |
| `array` | `[e1, e2, …]`（逗号+空格） | 同 |
| `struct` 实例 | `{k1: v1, k2: v2}`，**键按字节序升序**；**不含函数值字段** | 同 |
| `function` | `<fn 名字>`（匿名 `<fn>`） | 同 |
| `struct` 模板 | `<struct 名字>` | 同 |
| `enum` 命名空间（v2.0.0） | `<enum 名字>` | 同 |
| 容器自引用 | — | 路径上重复出现的容器输出 **`<cycle>`** |

> **数据面 / 环（v0.5 定稿，A5/A6）**：
> 1. **方法字段不属数据面**：函数值字段（"方法"）**不参与** `keys/values/entries/display/==/has/len`（故 struct 显示只列非函数字段）；但 `s.k ≡ s["k"]` 仍能取到该函数值并调用（`self` 绑定）。
> 2. **环安全**：`print`/`str`/调试范围 渲染时维护"**路径访问集合**"（当前递归路径上的容器身份）；若某容器**已在当前路径上**（自引用环）→ 该处输出字面量 **`<cycle>`**，**不报错、不死循环**。`==` 的环规则见 §4.5.9。

> **float 显示细则（v1.1 补钉，规范性）**：以**最短往返**为最高准则（取能唯一还原该 `f64` 的最短数字串），并随数量级选择记法：
> - **定点（decimal）**：`1e-4 ≤ |x| < 1e16`（含 `0.0`）→ 十进制记法；**整值补 `.0`**（`1.0`、`100.0`、`1000000000000000.0`、`0.0001`）。
> - **指数（scientific）**：`|x| ≥ 1e16` 或 `0 < |x| < 1e-4` → 指数记法（`1e16`、`1e20`、`1.2345678901234568e17`、`1e-5`），**不补** `.0` —— 此时指数形式才是最短往返形式。
> - `0.0` → `0.0`；`-0.0` → `-0.0`（保留符号）；`NaN` → `nan`；`+Inf` → `inf`；`-Inf` → `-inf`。
> 两条旧规则（「最短往返」「整值 `.0`」）**不再冲突**：`.0` 仅适用于定点形式；越出定点阈值时指数形式优先。阈值与 Python `repr` / Rust `{:?}` 一致。

---

## 4.2 类型化运算符（无隐式转换，特色 5；除法 / 取模 v0.5 定稿）

> 优先级 / 结合性（§4.1）、管道语义（§4.3）见 [syntax.md](./syntax.md) §4。

- `+`：`int+int`、`float+float`、`string+string`（连接）。
- `-`：数值（`int` / `float`）。
- `*`：`int*int`、`float*float`，额外支持 `string * int`（重复，`"█" * 5`；`n <= 0` → 空串）。
- **`/`（真除法，A3）**：**永远返回 `float`**（`int / int` 亦得 `float`）。`7 / 2 == 3.5`、`-7 / 2 == -3.5`；除数为零 → `ZeroDivisionError`（**含 float**）。若要**整数向下取整**，用内置 `div(a, b)`（= Python `//`）。
- **`%`（Python 取模，A3）**：`a % b = a - b * floor(a / b)`，**结果符号随除数**；`7 % 3 == 1`、`-7 % 3 == 2`、`7 % -3 == -2`；`b == 0` → `ZeroDivisionError`；`int` / `float` 均适用（混合时先按加宽规则）。
- **`div(a, b)`（内置，整数向下取整）**：两参必须为 `int`，结果 `int`（`div(-7, 2) == -4`）；`b == 0` → `ZeroDivisionError`；非 `int` 参 → `TypeError`。
- 比较：数值之间、`string` 之间（UTF-8 字节序）；`bool` 仅 `== !=`；`nil` 仅 `== !=`。
- `==`/`!=`：标量按值；`array`/`struct` **深结构相等**（**含环安全**，见 §4.5.9）；`function` **同一性**；**`enum` 命名空间（v2.0.0）同一性**（成员值本身是 `string`，按字符串比较）。
- `&& ||`：两侧与结果都必须 `bool`，短路求值。
- **`[]`（索引）仅适用于 `array` 与 `struct`（v1.1 补钉，规范性）**：`a[i]` 要求 `a` 为 `array`（`i` 须 `int`，支持负索引，越界 → `IndexError`）；`s[k]` 要求 `s` 为 struct 实例（键须 `string`，缺失 → `FieldError`）。**对其余任何类型（含 `string`）取下标 → `TypeError`**，消息 **`运算符 '[]' 不支持 {容器类型} 与 array / struct`**（`array` 收到非 `int` 下标 → `运算符 '[]' 不支持 {下标类型} 与 int`；struct 收到非 `string` 键 → `运算符 '[]' 不支持 {键类型} 与 string`）。**读写两个方向同源**（`s[0] = v` 与 `s[0]` 报同一条）。对 `string` 即逐字符 **`运算符 '[]' 不支持 string 与 array / struct`**（实测既有实现；本补钉把既有行为**固化为规范**，实现**无需改动**）。**`string` 不可下标是刻意的**：LFZ 的 `string` 是不可变 UTF-8 `Rc<String>`（§4.5.11），按标量下标取字符只能是 `chars().nth(i)` = **O(i)**，放进 `for i in range(len(s))` 即 **O(n²)**。**正解**：先 `split("", s)` **一次 O(n)** 得到单字符数组 `cs`，之后 `cs[i]` / `for c in cs` 均 **O(1)** / 次，整段遍历 **O(n)**（复杂度论证见 [interface-contract.md](./interface-contract.md) §10.7 `split` 行）。
- **`int`/`float` 混合（v0.5 精确定稿，B13）**：
  - **算术**（`+ - * / %`）：`int` 按 IEEE-754 加宽为 `float`，结果 `float`。加宽在 `|int| > 2^53` 时**可能不精确**（**不再称"无损"**）；这是唯一允许的隐式转换。
  - **比较**（`== != < <= > >=`）：**按两数的数学精确值比较**，**不先加宽**（避免大整数误判）。算法见 §4.5.7。
- **复合类型是引用语义**（A1，详见 §4.5.2）：`array` / `struct` 赋值与传参**共享同一容器**；`a[i] = v` / `s.k = v` **原地修改**；其余内置函数**返回新值、不改原容器**。

---

## 4.5 求值语义规范（v0.5 新增 · 规范性）

> 本节把 v0.4 评审中"按直觉写必翻车"的语义**全部钉死**；实现（core/runtime）不得自行发挥。A1/A2/A4/A5/A6 与 B1–B7/B13 在此集中定义。

#### 4.5.0 值模型与作用域总览（规范性综述，不引入新规则）

> 本节仅**汇总**本文件其它条款已钉死的结论，便于独立阅读；如与下方具体条款冲突，以具体条款为准（无冲突）。

- **值类型（value / 标量）**：`int`（有符号 64 位，`i64`）、`float`（IEEE-754 `f64`）、`bool`、`nil`、`string`（**不可变**，§4.5.11）。标量赋值 / 传参**按值**。
- **引用类型**：`array`、`struct`（实例）。赋值 / 传参**共享同一容器**（§4.5.2）。
- **可调用值**：`function`（含闭包 / λ）；相等仅按**同一性**（§4.2）。
- **模板**：`struct` 模板（非实例），`type(x)` 报 `"struct"`；模板名是绑定。
- **枚举（v2.0.0）**：`enum` 命名空间，`type(x)` 报 `"enum"`；不可变；成员值是 `string`；`==` 按同一性（§4.2）。
- **条件必须 `bool`**：无 truthiness；`if`/`while`/`&&`/`||`/`filter` 谓词等一律要求 `bool`，否则 `TypeError`（§8.1）。
- **隐式转换**：**唯一**允许的是 `int → float` 加宽（§4.5.7）；除此以外任何类型不符 → `TypeError`。**无** `string → int`、无 `nil` 参与算术等。
- **作用域 = 词法作用域**：名字解析沿**词法可见链**（块 → 函数局部 → 闭包捕获 → 模块顶层）。闭包**按 cell 引用捕获**被捕获局部（§4.5.3）；全局变量不走 cell（直接 global 访问）。循环中每次迭代的块级 `let`/`var` 是**新绑定**（各自新 cell）。**调试范围 `; … ;` 不创建作用域**（§3.6，A1）。

#### 4.5.1 求值顺序（B1）

**一律从左到右**（除非另有说明）：

- **二元运算**：先左操作数，再右操作数。
- **函数调用**：先求被调表达式（callee），再从左到右求实参。
- **数组字面量**：元素按书写序从左到右。
- **struct 字面量 / 实例化**：字段按书写序从左到右（模板默认值按**声明序**先行求值，再按字面**书写序**求值覆盖值；见 §4.5.8）。
- **索引 `a[i]`**：先 `a`，后 `i`。
- **赋值 `lvalue = rhs`**：先对 `lvalue` 求"基对象与下标 / 键"（`a`、`i` / `s`、`k`，从左到右），**再求 `rhs`**，最后写入。
- **复合赋值 `a[i] += rhs` 等**：等价于「先读 `a[i]` → 求 `rhs` → 写回」；`a` 与 `i` **只求值一次**。
- **管道 `L |> F(…)`**：parser 脱糖为普通 `Call`（[syntax.md](./syntax.md) §4.3），故按调用规则求值（`L` 求值后注入到对应实参位；实参仍左→右）。
- **`&&` / `||`**：**短路**，只在必要时求右操作数。
- **字符串插值**：各插值段从左到右求值。
- **`if`**：只求被选中分支；**`while c`**：每次迭代求值 `c`。
- **`switch`（v2.0.0）**：先求被匹配表达式**一次**，再按源码顺序求**全部** `case` 值（字面量/枚举成员，只做 enum 查名、不执行用户代码、不扣步），随后重复检查、首匹配、只执行选中块。
- **调用（含命名实参，v2.0.0）**：先求被调者，再按**书写顺序**从左到右求全部实参；管道注入的求值位置是**显式位置实参之后、命名实参之前**（有 `_` 时随占位位置）。最后按名/位绑定。
- **调试范围（v2.0.0）**：体按语句顺序执行；`DebugScope` 自身不扣步；闭合时按**首次写入序**输出日志（§3.6）。

#### 4.5.2 复合类型语义 = 引用语义（A1）

- `array` 与 `struct` 是**引用类型**：`let b = a` 后 `b` 与 `a` 指向**同一容器**；`b[i]=v` / `b.k=v` 对 `a` 可见；**传参亦按引用**（容器共享）。
- 标量（`int` / `float` / `string` / `bool` / `nil`）是**值类型**（`string` 不可变，赋值即共享底层但语义上等同值）。
- **赋值语法原地修改**：`a[i] = v`、`s.k = v`、`s["k"] = v` **修改容器本身**（引用共享可见）。索引写入**不自动扩容**，越界 → `IndexError`。
- **`let` 只锁重绑定，不锁内容**：`let a = [1]; a[0] = 2` **合法**；`a = []` 对 `let` **非法**（重绑定）。
- **重绑定的错误类与可变性边界（v1 补钉，规范性；见 §8.1 `TypeError` 行）**：**仅经显式 `let` 声明的绑定不可重绑定**——对其重绑定（`a = v` 或复合赋值 `a += v` 等，且 lvalue 基为**裸 `IDENT`**）→ **`TypeError`**，消息 **`不能重新赋值 let 变量 '{name}'；let 只锁重绑定，不锁内容`**（`{name}` = 被重绑定的名字），`span` = 赋值目标变量名首字符。**`var` 绑定、函数 / λ 形参、`for` 循环变量、`fn` 名、`struct` 模板名一律可变**（非 `let`；与现有实现一致：`src/ast.rs:90` `let→mutable:false / var→mutable:true`，`src/evaluator.rs:1110` 形参、`:596` `for` 变量、`:612/:625` `fn`/`struct` 名均 `mutable:true`）。**容器原地修改 `a[i] = v` / `s.k = v` 即使 `a`/`s` 为 `let` 亦合法**（A1）——本规则**只**约束对**裸变量名**的重绑定。
- **其余内置函数一律"返回新值、不改原容器"**（A1）：包括 `push` / `pop` / `removeAt` / `insert` / `swap` / `sort` / `sortBy` / `slice` / `map` / `filter` / `take` / `drop` / `del` 等。即**函数式更新**。例：`xs = push(v, xs)`（**不能**依赖 `push` 原地改 `xs`）；`ys = sort(xs)` **不**改 `xs`。
  - **唯一例外**：`a[i] = v` 与 `s.k = v` 两类**赋值语法**（原地）。

#### 4.5.3 闭包捕获（A2）

- 闭包**按 cell 引用捕获**被捕获变量：被捕获的局部升级为共享可变单元；闭包与定义作用域**共享该单元**——外部后续修改对闭包可见，闭包内修改对外部也可见。
- 例：`fn counter() { var n = 0; fn inc() { n += 1; n }; inc }` → 每次调用 `inc` 递增**同一个** `n`。
- 全局变量不参与 cell 捕获（直接按 global 访问）。
- 循环中每次迭代的块级 `let` / `var` 是**新绑定**（各自新的 cell），闭包**各自捕获当次 cell**。
- （实现自由：未被任何闭包捕获的局部无需装箱，但语义如上。）

#### 4.5.4 `for` 迭代快照（B2）与键序（B3）

- `for v in xs`（**array**）：迭代开始时对元素**取快照**（浅拷贝元素序列）。迭代中改 `xs` 的**长度**（增删）**不影响本次迭代次数**；元素若为可变容器，其内部改动**仍可见**（共享引用）。
- `for k in s`（**struct**）：迭代开始时对**数据字段**（非方法）的**键取快照**，按**键的 UTF-8 字节序升序**迭代。
- `for x in range(n)`：`range` 产生普通 array，按 array 快照规则。
- **可迭代类型**：仅 `array` 与 `struct`；对其它类型（含 `string`）`for` → `TypeError`。
- **键序确定性（B3）**：`for k in s`、`keys(s)`、`values(s)`、`entries(s)`、struct display、struct 深相等的键集比较，**一律按键的 UTF-8 字节序升序**；与插入顺序、哈希种子无关。

#### 4.5.5 函数调用、递归深度与 `RecursionError`（B4 / A7）

- 每次函数 / 闭包 / λ 调用产生一个**求值帧**。
- **递归深度上限 = 10000**（默认，含顶层帧）。超过 → **`RecursionError`**（消息 `递归深度超限（超过 10000 层）`），**不是** `OverflowError`。
- **表达式 / 语句的“结构深度”不进入本运行期计数（v1.1 补钉，规范性）**：本上限**只计函数 / 闭包 / λ 调用帧**。表达式 / 语句的**结构嵌套深度**——即左结合链（`1+1+…`、`a[0][0]…`、`f(a)(b)…`、`a.b.c…`、`x |> f |> g…`）产生的**深左偏 AST**——由**解析期**上限 `AST_DEPTH_LIMIT = 10000` 约束：超限在**加载 / 解析期**即报 **`SyntaxError: 表达式嵌套过深（超过 10000 层）`**（[syntax.md](./syntax.md) §3.9），**不**消耗、**不**触发本节的 `RecursionError`。两上限数值同为 `10000`，但**度量不同**（AST 节点深度 vs 函数调用帧深度），**互不换算**。
- **深结构处理**（`==`、display、`str`）使用显式迭代栈，其深度同样受 10000 上限约束，超限 → `RecursionError`。
- 该上限对树遍历器与字节码 VM **一致**。

#### 4.5.6 `float` IEEE 规则（B5）

- `float` 为 IEEE-754 双精度（f64）。
- **NaN / Inf 产地**：`sqrt(x)` 当 `x < 0` → `NaN`；`pow(a, b)` 或算术溢出为无穷 → `±Inf`；**`log(x)` 当 `x < 0` → `NaN`、`log(0)` → `-Inf`（超越函数极限，**不属**下句「除零」故**不报** `ZeroDivisionError`）、`exp(x)` 溢出 → `+Inf`、`sin`/`cos` 遇 `±Inf`/`NaN` → `NaN`（v1.1 补钉，同 IEEE 口径）**；显式构造 `float("inf")` / `float("-inf")` / `float("nan")` **支持**。**除零不产 Inf**：`a / 0.0`、`a % 0.0`（含 `div` 的 `b == 0`）→ `ZeroDivisionError`。
- **比较规则（IEEE）**：`NaN == NaN` → `false`；`NaN != NaN` → `true`；任何 `< <= > >=` 涉及 `NaN` → `false`。`Inf == Inf` → `true`；`+Inf` 大于任何有限值。
- **显示**：`NaN` → `nan`，`±Inf` → `inf` / `-inf`（最短往返，§3.7）。
- **排序 / `min` / `max` 的确定性全序**（仅用于 `sort` / `sortBy` / `min` / `max` / `minBy` / `maxBy`）：规定 `-Inf < 任何有限值 < +Inf < NaN`（NaN 排最后）。此全序与 `==` 的 IEEE 语义**并存**（`==` 仍 `NaN != NaN`，但排序结果确定）。

#### 4.5.7 `int` / `float` 混合：加宽与精确比较（B13）

- **加宽**：`int → float` 为 IEEE 最近偶数舍入；`|int| > 2^53` 时**可能不精确**（故不称"无损"）。混合**算术**结果为 `float`。
- **精确比较算法**（`int i` vs `float f`，用于 `== != < <= > >=`）：
  1. 若 `f` 为 `NaN` → `==` false、`!=` true，`< <= > >=` 均 false。
  2. 若 `f == +Inf` → `i < f` true、`i == f` false、`i > f` false（其余类推）。
  3. 若 `f == -Inf` → `i > f` true，`i < f` false，`i == f` false。
  4. 若 `f >= 2^63` → 任何 i64 `i < f`。若 `f < -2^63` → 任何 i64 `i > f`。
  5. 否则（`f` 在 `(-2^63, 2^63)` 内）：令 `t = trunc(f)`（向零取整，可表示为 i64），`r = f - (float)t`（**精确**）。
     - `i < t` → `i < f`；`i > t` → `i > f`；
     - `i == t` → 比较 `0` 与 `r`：`r > 0` → `i < f`；`r < 0` → `i > f`；`r == 0` → `i == f`。
- 该算法给出**数学精确**结果。反例：`9007199254740993 == 9007199254740992.0` → **false**（右值加宽丢精度，精确比较判不等）。
- **显式转换 `int(x)` 的极窄边界（v1 冻结，规范性；冻结前补钉）**：当 `x` 为 `float` 时——
  1. `x` 为 `NaN` → **`ValueError`**（不是 `OverflowError`）；
  2. `x` 为 `+Inf` / `-Inf` → **`OverflowError`**；
  3. `x` 有限 → **向零截断**（trunc）；截断结果**超出 `[i64::MIN, i64::MAX]`** → **`OverflowError`**。
  - 例：`int(2.9) == 2`、`int(-2.9) == -2`（向零，非向下取整）；`int(1e30)` → `OverflowError`；`int(float("nan"))` → `ValueError`；`int(float("inf"))` → `OverflowError`。
  - 与 [interface-contract.md](./interface-contract.md) §10.7 `int` 行、§8.1 `ValueError`/`OverflowError` 行口径一致；`string`/`bool` 实参不涉及本条。
- **数值内置形参加宽（v1 冻结，规范性；与 §1「唯一隐式转换」同源；冻结前补钉；v1.1 补钉扩列）**：`floor` / `ceil` / `round` / `sqrt` / `pow` / **`sin` / `cos` / `log` / `exp`（v1.1 补钉新增）** 的 `int` 实参**先加宽为 `float`**；`abs` **同型不加宽**。逐条全文见 [interface-contract.md](./interface-contract.md) §10.7「数值内置形参加宽」。
- **`floor` / `ceil` / `round` 的 `NaN` / `±Inf` / 超界边界（v1 冻结，规范性；v1 补钉）**：三者返回 `int`，其边界**完全复用上条 `int(x)` 口径**——`NaN` → **`ValueError`**（经 `ValueMsg::Convert`：`src="float"`、`dst="int"`、`text="nan"`，消息 `无法把 float 转换为 int（'nan'）`）；`±Inf` → **`OverflowError`**；有限浮点**取整（floor/ceil/round）后结果超出 `[i64::MIN, i64::MAX]`** → **`OverflowError`**（消息 `整数溢出：结果超出 i64 范围`）。例：`floor(float("nan"))` → `ValueError`；`ceil(float("inf"))` → `OverflowError`；`round(1e30)` → `OverflowError`。实参为 `int` 时先按上条加宽为 `float`（不会落入本边界）；`abs` **不受本条约束**（同型：`float` 的 `NaN` 原样返回）。口径与 [interface-contract.md](./interface-contract.md) §10.7 `floor`/`ceil`/`round` 行一致。

#### 4.5.8 struct 模板实例化 = 平拷贝（B7）

- `Name { f1: e1, … }`：从模板**平拷贝**——先按模板字段**声明序**求值各**默认值表达式**（**每次实例化重新求值**，故可变默认值如 `[]` 每实例各一份、**不共享**），再按字面**书写序**求值覆盖值并覆盖。
- 模板的**方法**（函数值字段）随实例可用（访问时绑定 `self`），但**不属数据面**（A5）。
- 实例可**动态加字段**：`x.z = v` 在**实例**上新增字段（模板不变）。
- 覆盖提供模板中**不存在**的字段名 → 作为动态字段**新增**（不报错）。
- **无原型链**：改模板**不影响**既有实例。
- 匿名 struct `{}` / `{ "k": v }`：无模板，字段即书写内容。

#### 4.5.9 相等与显示：环安全（A6）与方法字段（A5）

- **`==` 算法**：
  1. 标量（`int`/`float`/`bool`/`nil`/`string`/`function`）按 §4.2、§4.5.6、§4.5.7（`function` 仅**同一性**；`string` 按内容）。
  2. **类型不同**（如 `array` vs `struct`）→ `false`。
  3. 容器（`array` / `struct`）：维护「**已访问有序对集合**」。
     a. 若 `a` 与 `b` **是同一引用** → `true`（身份优先）。
     b. 若 `(a, b)` **已在访问对集合中** → `true`（**重访即视为相等**，环安全）。
     c. 否则把 `(a, b)` 加入集合；比较**形状**（array 长度；struct **数据字段**键集）与逐元素 / 逐字段 `==`；全等 → `true`。
     d. **不报错、不死循环**。
  4. struct 相等**忽略函数值字段**（A5）。
- **显示**（`print` / `str` / 调试范围）：递归渲染时维护「**路径访问集合**」（当前路径上的容器身份）；容器**已在路径上** → 输出字面量 **`<cycle>`**；离开时从集合移除。**不报错、不死循环**。
- **`del` 与数据面（A5 扩展补钉，v1 补钉）**：`del(k, s)`（[interface-contract.md](./interface-contract.md) §10.7）**同属数据面操作，仅作用于数据字段**——字段集合与 `keys` / `has` / `len` **完全一致**；`k` 为**方法字段**（函数值字段）时**视为缺失** → **`FieldError`**（消息 `结构体没有字段 '{name}'`）。不变量：**`del(k, s)` 成功 ⟺ `has(k, s) == true`**。字段是否为数据字段**只看值的类型**（函数值字段即方法字段，不论来自模板还是动态添加）。

#### 4.5.10 非致命 `check` 与致命 `assert`（A4）

- `assert(cond, msg?)`：`cond` 必须 `bool`（否则 `TypeError`）；为 `false` → 抛 **`AssertionError`**（**致命**，终止）；消息 `断言失败：{msg}`（`msg` 省略时 `断言失败`）。
- `check(cond, msg?)`：`cond` 必须 `bool`（否则 `TypeError`）；为 `true` → 返回 `true`；为 `false` → 向 **stderr** 写**一行警告**并返回 `false`，**不中断、不抛错、不改变控制流**。警告行格式：`check 失败：{msg}`（`msg` 省略时 `check 失败`）。
- `fail(msg?)`：抛 `AssertionError`（致命）；消息为 `{msg}`（省略时 `fail()`）。
- `check` **不产生任何 `LfzError`**，故不进入 `--json` 的 `error` 集合，也**不改变退出码**。

#### 4.5.11 字符串不可变

- `string` **不可变**；一切"修改"（`+`、`upper`、`replace` …）**返回新字符串**。这利于 `Rc` 廉价 clone 与去别名（与 A1 引用语义配合：字符串按值语义）。

---

## 8. 错误模型（v0.3 全量改写 · Python 风格）

### 8.1 错误类清单（规范，共 13 类 + 1 基类；v0.5 增 `RecursionError`，T17 增 `ExecutionLimitError`）

> **取消 `E-xxx` 编号**：用户可见输出**不再**出现编号；`--json` 的机器可读字段使用**类名**。基类 `LfzError` 不被直接抛出。
> **实现侧同源清单**（Rust `enum LfzError` 变体映射）见 [interface-contract.md](./interface-contract.md) §8.1 / §10.4。

| 错误类（class） | 触发条件（充分必要） | 中文消息模板 | 阶段 |
|---|---|---|---|
| `LfzError`（基类） | 不直接抛出 | — | — |
| `CosmosAnswerError` | **`.lfz`** 文件缺少合法 `#42` 前导（[syntax.md](./syntax.md) §2.2.2 `is_lfz` 分支 a–c 任一失败） | **`你忘记了宇宙的答案`**（固定，无参数） | 加载 |
| `SyntaxError` | 词法/语法错误：非法字符、字符串未闭合（含插值内裸换行）、块注释未闭合（`/*` 至 EOF 无 `*/` 匹配）、**未列举的转义**、**整数字面量超出 i64 范围**、意外记号、表达式未结束、**调试分号独占行/调试范围未闭合/旧 `;;`**、**枚举与 switch 的语法限制**、**命名实参顺序/重复**、同行两语句、赋值目标非法、`#` 位置非法、`_` 位置非法、管道多 `_`、break/continue 在循环外、return 在函数外、非 UTF-8 编码、**解析嵌套过深**（超过 `PARSE_DEPTH_LIMIT = 1000` 层，v1.1 补钉，见 [syntax.md](./syntax.md) §3.8）、**AST / 结构嵌套过深**（AST 节点深度超过 `AST_DEPTH_LIMIT = 10000` 层，v1.1 补钉，见 [syntax.md](./syntax.md) §3.9） | 见下表（细分消息） | 加载/解析 |
| `NameError` | 引用未定义的名字 | `未定义的名字 '{name}'` | 运行 |
| `TypeError` | 运算符/条件/调用/参数/格式说明符的**类型**不符；调用非函数；管道右侧非函数；参数个数不符；**重绑定 `let` 变量**（v1 补钉，见 §4.5.2）；**对 `string` 取下标** / 索引键类型不符（v1.1 补钉，见 §4.2）；**v2.0.0**：命名实参未知/重复/内置拒绝/管道注入冲突、枚举成员或枚举名不可修改、`switch` 被匹配值非标量、`case` 的基名不是枚举 | 见下表 | 运行 |
| `IndexError` | 数组下标越界（含负索引规范化后越界） | `下标 {i} 越界（长度 {n}）` | 运行 |
| `FieldError` | struct 不存在该字段（`.字段` 或 `["键"]` 读取缺失键）；**`del(k, s)` 的键不是数据字段**（方法字段视为缺失，v1 补钉）；**v2.0.0**：枚举没有该成员 | `结构体没有字段 '{name}'` / **`枚举 '{enum}' 没有成员 '{name}'`** | 运行 |
| `ZeroDivisionError` | 整数/浮点 `/`、`%` 或 `div(a,b)` 的除数为零（**含 float**，B5） | `除以零` / `对零取模` | 运行 |
| `OverflowError` | `int` 运算结果超出 i64 范围；`int(float)` 遇 `±Inf` 或有限浮点截断后超 i64 范围（§4.5.7）；**容器 / 字符串构造所需容量超出可分配上限**（`range` 超大 `n` / `repeat` 结果过长，v1.1 补钉） | `整数溢出：结果超出 i64 范围` / **`容量溢出：所需容量超出可分配上限`** | 运行 |
| `ValueError` | 显式转换失败（`int("abc")`、`int(NaN)` 等）；格式说明符语法非法；**空数组取极值**（`min`/`max`/`minBy`/`maxBy`）；**`randInt` 区间非法**（`lo >= hi`）；**`ord` 实参标量数 ≠ 1**；**`chr` 实参不是合法 Unicode 码点**；**`padEnd`/`padStart` 的 `fill` 为空串**（后三条 v1.1 补钉，见 [interface-contract.md](./interface-contract.md) §10.7）；**v2.0.0**：`switch` 无匹配且无 `default`、`case` 值重复 | `无法把 {src} 转换为 {dst}（'{text}'）` / `格式说明符非法：'{spec}'` / **`空数组没有极值（{func}）`** / **`区间非法：{lo} >= {hi}`** / **`ord 的参数必须是单个字符（Unicode 标量数 {n}）`** / **`chr 的参数不是合法的 Unicode 码点：{n}`** / **`填充串不能为空`** / **`switch 没有匹配的 case，且缺少 default（值：{v}）`** / **`switch 的 case 值重复：{v}`** | 运行 |
| `IOError` | `input()` 遇 EOF；不可读文件等；**文件 IO（v1.1 补钉，见 [interface-contract.md](./interface-contract.md) §10.7）**：`readFile` 读失败 / 读到非法 UTF-8、`writeFile` / `appendFile` 写失败 | `输入结束（EOF）` / `无法读取：{path}` / **`无法读取：{path}（不是合法的 UTF-8 编码）`** / **`无法写入：{path}`** / **`无法追加：{path}`** | 运行 |
| `AssertionError` | **仅** `assert(cond, msg)` 失败 或 `fail(msg)`（`check` 失败**不**抛此错，A4） | `断言失败：{msg}`（省略时 `断言失败`）/ `{msg}`（`fail` 省略时 `fail()`） | 运行 |
| `RecursionError` | 求值帧深度超限（默认 10000 层）或深结构处理超限（A7/B4） | `递归深度超限（超过 10000 层）` | 运行 |

> **`check` 不抛错（A4，v0.5 定稿）**：`check` 失败**不是** `AssertionError`；它向 **stderr** 写一行警告（格式 `check 失败：{msg}`，省略 `msg` 时 `check 失败`）并返回 `false`，程序继续。故 `check` **不**出现在 `--json` 的 `error` 集合中，也**不改变退出码**。（这消除了 v0.4 §8.1 把 check 列为 `AssertionError` 的自相矛盾。）

**`SyntaxError` 细分消息（中文）**：

| 子场景 | 消息模板 |
|---|---|
| 非法字符 | `非法字符 '{c}'` |
| `#` 位置非法 | `'#' 只能出现在文件首行的前导位；(字符串 / 注释 / 格式说明符内的 '#' 除外)` |
| 字符串未闭合（EOF 或裸换行） | `字符串字面量在此处未闭合` |
| 块注释未闭合（`/*` 至 EOF 无 `*/` 匹配） | `块注释在此处未闭合（缺少 '*/'）` |
| 意外记号 | `这里期待 {expected}，但得到 {got}` |
| 表达式未结束 | `表达式未结束：行尾不能终止表达式；请用括号跨行` |
| `;` 与其它记号同行（v2.0.0） | `调试分号 ';' 必须独占一行` |
| `;;` 旧写法（v2.0.0） | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` |
| 调试范围未闭合（v2.0.0） | `调试范围未闭合：缺少配对的 ';'` |
| 枚举声明不在模块顶层（v2.0.0） | `枚举声明只能出现在模块顶层` |
| 枚举成员名/值重复（v2.0.0） | `枚举成员名重复：'{name}'` / `枚举成员值重复：'{value}'` |
| 枚举成员值不是字符串字面量（v2.0.0） | `枚举成员值必须是字符串字面量` |
| `switch` 的 `default` 位置/数量（v2.0.0） | `switch 的 default 必须位于最后且至多一个` |
| `switch` 分支内的 `break`（v2.0.0） | `switch 不会贯穿，不需要 break` |
| `case` 值不是常量（v2.0.0） | `case 值必须是常量` |
| 命名实参顺序（v2.0.0） | `命名实参必须写在位置实参之后` |
| 命名实参重复（v2.0.0） | `命名实参名重复：'{name}'` |
| 形参重名（v2.0.0） | `参数名重复：'{name}'` |
| `self:`（v2.0.0） | `'self' 不能作为命名实参名` |
| 命名实参的值是 `_`（v2.0.0） | `占位符 '_' 不能作为命名实参的值` |
| 同一逻辑行两语句 | `语句之间必须有换行` |
| 赋值目标非法 | `赋值左侧必须是变量、字段或下标` |
| `_` 位置非法 | `占位符 '_' 只能出现在管道右侧的调用实参中` |
| 管道多 `_` | `管道右侧调用最多只能有一个 '_'` |
| break/continue 在循环外 | `'{kw}' 只能出现在循环体内` |
| return 在函数外 | `'return' 只能出现在函数体内` |
| 非 UTF-8 编码 | `文件不是合法的 UTF-8 编码（首个非法字节位于字节偏移 {off}）` |
| 未列举的转义 | `字符串中不支持的转义 '\{c}'` |
| 插值表达式内裸换行 | `插值表达式不能跨行；请把表达式写在一行内` |
| 整数字面量超出 i64 范围 | `整数字面量超出 i64 范围` |
| 解析嵌套深度超限（v1.1 补钉） | `嵌套深度超限（超过 1000 层）` |
| AST / 结构嵌套过深（v1.1 补钉） | `表达式嵌套过深（超过 10000 层）` |

> **解析嵌套深度上限（v1.1 补钉，规范性）**：深度达到 `PARSE_DEPTH_LIMIT + 1`（= 1001）时立即抛 **`SyntaxError`**，子消息 `嵌套深度超限（超过 1000 层）`；定义与正反例见 [syntax.md](./syntax.md) §3.8。属**加载 / 解析期**错误，**无** `Traceback` 头（§8.2）；**不新增错误类**（不新增错误类（现 13 类 + 基类））。实现栈要求见 [interface-contract.md](./interface-contract.md) §10.9。

> **AST 深度上限（v1.1 补钉，规范性；两度量的分工见 [syntax.md](./syntax.md) §3.9）**：AST 节点深度达到 `AST_DEPTH_LIMIT + 1`（= 10001）时立即抛 **`SyntaxError`**，子消息 `表达式嵌套过深（超过 10000 层）`；定义与正反例见 [syntax.md](./syntax.md) §3.9。本条收口 §3.8 **未覆盖**的**左结合长链**（`1+1+…`、`a[0][0]…` 等）所产出的深左偏 AST（其求值递归会耗尽求值栈）。属**加载 / 解析期**错误，**无** `Traceback` 头（§8.2）；**不新增错误类**（不新增错误类（现 13 类 + 基类））。实现要求见 [interface-contract.md](./interface-contract.md) §10.9 **R-S3**。

**`TypeError` 细分消息（中文）**：

| 子场景 | 消息模板 |
|---|---|
| 运算符类型不符 | `运算符 '{op}' 不支持 {lt} 与 {rt}` |
| 条件非 bool | `条件必须是 bool，得到 {t}` |
| 调用非函数 | `不可调用：{t} 不是函数` |
| 管道右侧非函数 | `管道右侧必须是函数，得到 {t}` |
| 参数个数不符 | `函数 {name} 期待 {n} 个参数，得到 {m}` |
| 格式说明符与值类型不符 | `格式说明符 '{spec}' 不适用于 {t}` |
| 重绑定 `let` 变量（v1 补钉） | `不能重新赋值 let 变量 '{name}'；let 只锁重绑定，不锁内容` |
| `switch` 被匹配值非标量（v2.0.0） | `switch 的被匹配值必须是 int / string / bool / nil，得到 {t}` |
| `case` 的基名不是枚举（v2.0.0） | `case 值必须是字面量或枚举成员（'{name}' 不是枚举）` |
| 枚举成员不可修改（v2.0.0） | `枚举 '{enum}' 的成员不可修改` |
| 枚举名不可重绑定（v2.0.0） | `不能重新赋值枚举 '{name}'` |
| 导入名不可重绑定（v2.0.0） | `不能重新赋值导入名 '{name}'` |
| 枚举下标键非 string（v2.0.0） | `运算符 '[]' 不支持 {t} 与 string` |
| 内置函数收到命名实参（v2.0.0） | `内置函数 {name} 不支持命名参数` |
| 未知命名参数（v2.0.0） | `函数 {func} 没有名为 '{arg}' 的参数` |
| 同一形参被重复指定（v2.0.0） | `参数 '{name}' 被重复指定` |
| 管道注入参数冲突（v2.0.0） | `管道注入的参数 '{name}' 已被显式指定` |
| 命名实参缺参（v2.0.0） | `函数 {name} 期待 {n} 个参数，得到 {m}；缺少：{names}` |

**`ValueError` 新增子场景（v2.0.0）**：

| 子场景 | 消息模板 | 触发 |
|---|---|---|
| `switch` 无匹配且无 `default` | `switch 没有匹配的 case，且缺少 default（值：{v}）` | 被匹配值不匹配任何 `case` 且无 `default`（[syntax.md](./syntax.md) §32） |
| `switch` 的 `case` 值重复 | `switch 的 case 值重复：{v}` | 两个标签求值后相等（含 `"paid"` 与 `OrderStatus.Paid` 别名） |

> **实现约束（v2.0.1）**：`SwitchNoMatch` / `DuplicateCaseValue` 在**构造错误时**用 §3.7 把值渲染成 `String` 保存（`Value` 未实现 `Eq`，不得存 `Value`）；消息模板不变。
> **`case` 基名**：`E` 未定义 → `NameError`（沿普通查名）；`E` 已定义但不是 `enum` → `CaseBaseNotEnum`；成员缺失 → `FieldError: 枚举 'E' 没有成员 'M'`。

**`ValueError` 新增子场景（v1 补钉，规范性；冻结前补钉的延续，不新增错误类）**：

| 子场景 | 消息模板 | 触发 |
|---|---|---|
| 空数组取极值 | `空数组没有极值（{func}）` | `min` / `max` / `minBy` / `maxBy` 收到空 `array`（[interface-contract.md](./interface-contract.md) §10.7） |
| 随机区间非法 | `区间非法：{lo} >= {hi}` | `randInt(lo, hi)` 且 `lo >= hi`（[interface-contract.md](./interface-contract.md) §10.7） |
| `ord` 实参不是单字符（v1.1 补钉） | `ord 的参数必须是单个字符（Unicode 标量数 {n}）` | `ord(c)` 且 `c` 的 Unicode 标量数 ≠ 1（[interface-contract.md](./interface-contract.md) §10.7） |
| `chr` 实参非法码点（v1.1 补钉） | `chr 的参数不是合法的 Unicode 码点：{n}` | `chr(n)` 且 `n` 越出 `0..=0x10FFFF` 或落在代理区 `0xD800..=0xDFFF`（[interface-contract.md](./interface-contract.md) §10.7） |
| `pad*` 填充串为空（v1.1 补钉） | `填充串不能为空` | `padEnd` / `padStart` 的 `fill` 为空串（[interface-contract.md](./interface-contract.md) §10.7） |

> 前二者与本表后三条**均为 `ValueError`**（不新增错误类）；消息经 `ValueMsg` 承载（实现变体 `EmptyExtremum { func }` / `BadRange { lo, hi }` / **`NotSingleScalar { n }` / `BadCodepoint { n }` / `EmptyFill`** 见 [interface-contract.md](./interface-contract.md) §10.8）。`{func}` = 内置名（`min`/`max`/`minBy`/`maxBy`）；`{lo}`/`{hi}` = 实参十进制原文；`{n}`（`ord`）= **标量数**（`usize`）、`{n}`（`chr`）= **整数原值**（`i64`）。

**`IndexError` 的 `idx` / `len` 取值（v1 补钉，规范性）**：`LfzError::Index { idx, len }`（[interface-contract.md](./interface-contract.md) §10.4）两字段取值钉死如下（消息恒为 `下标 {i} 越界（长度 {n}）`，其中 `i = idx`、`n = len`）：

| 触发 | `idx` | `len` |
|---|---|---|
| `pop([])`（无实参） | `-1`（隐含末元素下标） | `0`（容器长度） |
| 支持负索引的内置（`removeAt` / `swap`）越界 | 触发越界的**实参原值** | 越界时容器长度 |
| `insert(i, v, xs)` 且 `i < 0` 或 `i > len(xs)`（**不支持负索引**） | 实参 `i` | `len(xs)` |

> **通用规则**：`idx` = 触发越界的下标（**有实参者用实参原值**；`pop` 无实参 → 隐含末元素下标 `-1`）；`len` = **越界时**容器长度。

> **hint 行策略（v0.4 定案）**：v1 用户可见输出**明确不输出**任何 `hint`/`提示：` 行（保证黑盒测试逐字符稳定）；`CosmosAnswerError` 亦**禁止**任何 hint。原 v0.3 §14-4 的"是否附可选提示行"议题**已关闭（已定）**；可选 hint 能力**列入 v1.1 backlog**（不在 v1 输出契约内）。结构化错误（特色 4）由「类名 + 中文消息 + 位置 + traceback + `--json` 字段」满足。

### 8.2 输出格式（精确规范）

**通用帧格式**（每帧三行）：

```
  File "<path>", line <N>[, in <func>]
    <源码行原文>
    <插入符行>
```

- 源码行原文前固定缩进 **4 个空格**。
- `<func>`：函数名；**顶层帧**显示 `<module>`。
- `<path>`：命令行给定路径原样；非文件模式用伪路径 `<stdin>` / `<repl>` / `<command>`。
- **插入符行** = 4 个空格 + `(列号 - 1)` 个空格 + `^`；`^` 指向**引发错误的最小 AST 节点的首字符**（1-based 列）。词法/记号错误指向**该记号首字符**。
- **列号定义**：**1-based**，按 **Unicode 标量值**计数。含 CJK 宽字符时插入符**可能视觉错位**——这是显示层已知限制，**不影响** `--json` 的 `col`（同为标量计数，可回归测试）。

**两类输出结构**：

- **加载 / 解析期错误**（`CosmosAnswerError`、`SyntaxError`）：**无** `Traceback` 头。
  - `SyntaxError`：`File` 帧（含源码行 + 插入符）→ 末行 `<类名>: <消息>`。
  - `CosmosAnswerError`：**仅** `File "<path>", line 1` → 末行 `CosmosAnswerError: 你忘记了宇宙的答案`（**无源码行、无插入符**）。
- **运行期错误**（其余 **10** 类）：**有** `Traceback (most recent call last):` 头 → 逐帧（**最外层在前、最内层在后**）→ 末行 `<类名>: <消息>`。
  - **零帧情形（v1.1 补钉，规范性）**：`Traceback` 头**当且仅当帧栈非空**。若运行期错误在**任何求值帧建立之前**发生（帧栈为空，典型为 `IOError`：文件不存在 / 不可读），则**不输出** `Traceback` 头——**有 `span`** → 输出 `File` 帧 + 末行，**无 `span`** → **仅**输出末行 `<类名>: <消息>`（无 `File` 帧、无插入符）。例：`lfz run nope.lfz` → 仅一行 `IOError: 无法读取：nope.lfz`。`--json` 时该错误 `traceback` 为 `[]`。

**traceback 折叠（v1 补钉，规范性；深栈保护）**：渲染运行期 traceback 时，设帧总数 `T`：

- `T ≤ 40` → **原样逐帧输出**（浅栈行为**逐字节不变**）。
- `T > 40` → **首 10 帧**（最外层）→ **一行省略行** → **尾 30 帧**（最内层）→ 末行。
- **省略行格式（逐字符）**：`  ... 省略 {N} 帧 ...`（前缀 **2 空格**，与 `File` 行缩进对齐；`N = T − 40`，十进制）。
- **仅作用于人类可读 stderr 渲染**；`--json` 的 `traceback` 数组**不折叠**（§8.4）；退出码不变（仍 `2`）。
- 常量：`TRACEBACK_HEAD = 10`、`TRACEBACK_TAIL = 30`、阈值 `= 40`（实现落点见 [interface-contract.md](./interface-contract.md) §10.3；由 **tooling-dev** 在 CLI `render_error` 落地，**不**改 `LfzError` / `TracedRun`）。

**退出码（沿用 D-008）**：`0` 成功；`1` 测试失败；**所有错误类（含 `RecursionError`）→ `2`**。`--json` 时错误仍退出 `2`。**`check` 失败不是错误**，不影响退出码（A4）。

### 8.3 报错输出示例（≥3，逐字符精确）

**示例 1 — 语法错（`SyntaxError`，加载/解析期，无 Traceback 头）**

文件 `demo.lfz`（line 1 = `#42`）：
```
#42
let x = 1 $ 2
```
输出（`$` 位于第 2 行第 11 列，1-based）：
```
  File "demo.lfz", line 2
    let x = 1 $ 2
              ^
SyntaxError: 非法字符 '$'
```

**示例 2 — 运行时错（含调用栈，`ZeroDivisionError`）**

文件 `calc.lfz`：
```
#42
fn half(n) {
    n / 0
}
let r = half(10)
print(r)
```
输出（外层 `half(10)` 在 line 5、第 9 列；内层 `n` 在 line 3、第 5 列）：
```
Traceback (most recent call last):
  File "calc.lfz", line 5, in <module>
    let r = half(10)
            ^
  File "calc.lfz", line 3, in half
    n / 0
    ^
ZeroDivisionError: 除以零
```

**示例 3 — 缺前导（`CosmosAnswerError`，无 Traceback 头、无源码行/插入符）**

文件 `forgot.lfz`：
```
print("hello")
```
输出：
```
File "forgot.lfz", line 1
CosmosAnswerError: 你忘记了宇宙的答案
```

**示例 4 — `--json`（内部用类名；用于机器可读 / 黑盒测试）**

```
lfz run --json forgot.lfz
```
输出（单行 JSON；`ok:false`）：
```json
{"ok":false,"error":"CosmosAnswerError","message":"你忘记了宇宙的答案","file":"forgot.lfz","line":1,"col":1,"traceback":[{"file":"forgot.lfz","line":1,"func":"<module>"}]}
```

错误类不同则 `error` 字段不同，例如示例 2：
```json
{"ok":false,"error":"ZeroDivisionError","message":"除以零","file":"calc.lfz","line":3,"col":5,"traceback":[{"file":"calc.lfz","line":5,"func":"<module>"},{"file":"calc.lfz","line":3,"func":"half"}]}
```

> **`--json` 的 `error` 字段取值集合（v0.5）**：`CosmosAnswerError` | `SyntaxError` | `NameError` | `TypeError` | `IndexError` | `FieldError` | `ZeroDivisionError` | `OverflowError` | `ValueError` | `IOError` | `AssertionError` | **`RecursionError`**（共 **12** 个）。`check` 失败**不**产生 `error`（见 §8.1）。

**示例 5 — `check` 非致命（A4）**

文件 `chk.lfz`：
```
#42
check(1 == 2, "软断言示例")
print("继续运行")
```
stdout：
```
继续运行
```
stderr（一行）：
```
check 失败：软断言示例
```
退出码：`0`（`check` 失败不影响退出码，也不产生 `--json` 错误）。

### 8.4 `--json` 字段与实现枚举（指针）

- `--json` 单行对象字段：`ok`(bool) / `error`(类名，仅 `ok:false`) / `message`(中文消息) / `file` / `line`(1-based) / `col`(1-based，Unicode 标量) / `traceback`(数组，元素 `{file,line,func}`)。
- **`traceback` 数组完整、不折叠（v1 补钉）**：机器可读的 `traceback` 恒为**自最外层到最内层完整帧表**（**不**受 §8.2 人类输出折叠影响）；深递归时元素数可达递归上限量级（~10000），渲染方自行折叠。schema 与元素 `{file,line,func}` **不变**。
- `func` 取值：顶层 `<module>`、命名函数为函数名、匿名函数 `<fn>`；闭包保留其**定义名**供 traceback。
- **类名 → Rust 变体映射**与 `class_name()` / `message()` / `span()` 契约见 [interface-contract.md](./interface-contract.md) §8.1 / §10.4。

---

*（本文件为 LFZ v1 语义规范，冻结于 2026-09-23；与 [syntax.md](./syntax.md)、[interface-contract.md](./interface-contract.md) 同族。任何语法/语义/契约变更须先写 ADR，再由 language-architect 改 `docs/spec`。）*

## 16. T12 显式环境参数与 JSON 语义（2026-10-25 冻结）

本节为现有确定性、A1引用、A5数据面和错误模型的扩展，不改变求值顺序或语法。

- `argv()` 是每次模块执行的显式外部输入快照；相同程序和相同参数产生相同参数值。既有库执行入口/测试runner默认参数为空；不同执行间不共享可变参数状态。每次返回新数组，别名/闭包调用仍取当前模块参数；用户修改数组不改变上下文。
- `jsonParse` 消费完整、严格 JSON，`null` 映射 `nil`；整数 i64 保真，浮点有限 f64，重复解码键拒绝。`jsonStringify` 使用现有struct数据面（方法字段不参与），按UTF-8键序输出紧凑JSON；不执行用户函数、不修改输入、不将非法值静默转null。共享子树允许重复输出，当前路径环拒绝。
- 这两个操作均是普通一参data-last内置，故 `readFile(path) |> jsonParse |> ... |> jsonStringify` 合法，管道按既有按名内置调用规则派发；这不使两JSON内置独立取值成为函数。仅argv本轮新增一等内置取值能力（契约§16.6）；不新增 JSON 字面量语法。
- JSON 字符串与 LFZ 源码字符串不同：JSON 内 `$` 原样保留，`\$` 是非法JSON；若把 JSON 文本写入LFZ源码字符串，仍须按LFZ插值规则处理 `$`。codec 直接接收运行时字符串，不进行LFZ插值。
- JSON容器深度限制128，与源码解析1000、AST10000、函数递归10000等限制独立。JSON的第129层是 `ValueError`，不是源码 `SyntaxError` 或 `RecursionError`。
- 错误扩展为 `ValueMsg::JsonParse { offset, reason }` / `JsonStringify { reason }`，消息、offset口径、reason集合和检查先后顺序精确见 [interface-contract.md](./interface-contract.md) §16.3。类型/参数个数错误仍TypeError，所有运行期错误取调用span；错误类总数仍12。
- CLI无文件入口用真实源码行号与 `<command>` / `<stdin>`，JSON错误对象中的file亦使用该伪路径；stdin读取失败无源码位置。`--json`通道规则不变。CLI文法及兼容边界见 [syntax.md](./syntax.md) §16。
- `jsonParse(jsonStringify(x))` 对支持且无环的数据保留数据内容；float保留类型和负零，struct方法按A5被省略。对象/数组重新分配，不保留原引用同一性或共享拓扑；因此不得把此式解释为任意LFZ值或引用图的完整深拷贝。
- argv词法优先：用户变量/形参/函数名可遮蔽；未遮蔽的重复取值共享本执行中一个函数对象，type为function、str为<fn argv>，不新增保留名。历史其它内置独立取值能力不变。

## 17. T14 check 的非执行保证与边界（2026-10-27 冻结）

- CLI `check`只运行既有前端：loader→lexer→parser及其AST结构深度检查。成功代表该输入通过这些检查，不代表可以成功求值。源码中的 `check(condition)`仍是既有软断言内置，名字和运行行为不变。
- 检查模式不得进入LFZ求值器，不产生用户求值帧，也不执行 `print`/`eprint`/调试范围、`input`、`writeFile`/`appendFile`/`readFile`、随机状态操作、函数调用、条件分支或循环。源码可含这些语法，但其参数也不能被求值。先有文件写语句、后有语法错时仍必须无程序写入。可无限循环的语法有效程序也只解析，不能运行。
- 名称是否存在、运算类型、函数arity、条件是否bool、let是否被重绑定、方法self、文件IO路径是否可用、程序是否会终止，均不属于本命令的静态验证范围。例如 `unknownName`、`1 + true`、`print(1/0)`、`assert(false)`、`readFile("不存在的文件")`只要前端接受就可检查成功，实际执行仍可能报错。
- 函数体与分支内容仍完整解析，现parser的顶层return、循环外break/continue、管道占位符和非法lvalue等上下文限制继续适用。本命令不额外改变作用域规则，不声称完整静态语义/控制流/安全分析。
- 文件和源码加载规则、行号偏移、错误类与消息沿既有loader/lexer/parser。CLI语法详见 [syntax.md](./syntax.md) §17；正常成功双流空exit0，前端失败stderr诊断exit2；exit1仍只用于test失败，不因check输入含assert/fail/check语法而触发。
- 合法check命令的JSON成功明确 `mode:"check"`、`executed:false`，它与run的运行成功协议有区别。前端失败的既有JSON位置记录不表示真实执行栈；本模式不构造运行期TracedRun。精确字段/顺序及usage错误例外见 [interface-contract.md](./interface-contract.md) §17。
- 读取待检查源码或stdin属于宿主加载IO；本命令承诺不执行LFZ程序及其IO，不承诺零IO、任意输入的资源隔离或安全沙箱。stdin等待EOF/特殊源路径等待沿既有宿主行为，不作终止时间保证。对有限普通输入不应因源码含无限循环而执行或挂起。

## 18. T15 attempt 的恢复语义（2026-10-29 冻结）

`attempt(f)`恰一参；先完整求参，再校验函数值与零参数可调用性，然后进入恢复边界并调用一次f。返回新struct，字段插入序固定 `ok,value,error`：成功为 `{ok:true,value:v,error:nil}`，v是原返回值（含nil/数组/struct/函数），不深复制；可恢复失败为 `{ok:false,value:nil,error:e}`。e为新struct，字段序 `class,message,line,col,traceback`；类名/消息直接沿既有LzError，位置是1-based整数，无位置为nil。traceback是失败发生时完整外→内帧数组，每帧新struct序 `func,line,col`，func按现func_id命名规则为命名函数、`<fn>`或`<module>`。包括原调用者链，不加虚构attempt用户帧、不折叠。Interp没有文件路径，错误及帧不提供file。记录在清栈前形成；它是普通可变数据，修改不会反向修改解释器。普通jsonStringify沿A5等原规则，不能保证含函数/环的成功value可完整JSON编码。

边界之外的校验：attempt参数数目错沿`函数 attempt 期待 1 个参数，得到 {m}`；非函数沿`不可调用：{t} 不是函数`；用户回调需要非零参数时沿`函数 {name} 期待 {n} 个参数，得到 0`。name沿原规则匿名为`<fn>`。这些TypeError直接传播，不作为本次失败Result，也不调用f。既有一等argv可作为零参数函数，返回当前argv快照。placeholder函数值缺用户体且非argv时沿原NotCallable(function)。外层另一个attempt仍可捕获其内部发生的上述TypeError。

捕获白名单：NameError、TypeError、IndexError、FieldError、ZeroDivisionError、ValueError、IOError、AssertionError，以及OverflowError的IntegerOutOfRange。assert/fail在边界内成为失败值，边界外仍致命。check(false)仍打印原警告并返回false，不是错误。JSON128层输入验证仍是ValueError，可恢复。

不捕获：CosmosAnswerError、SyntaxError、RecursionError、OverflowError::Capacity；保留原错误与帧/深度状态继续传播。宿主panic、abort、栈溢出、分配失败不是业务错误，禁止catch_unwind来伪装Result。本版IOError仍是原运行时IO错误类别，不能宣称可区分所有底层OS资源故障；未来预算/取消终止必须走不可捕获路径。

边界快照在求参/校验后、回调调用前取得。成功及可恢复失败都恢复调用前depth和完整trace（包括调用者原span）；仅truncate帧不足以恢复被改写的调用者span。嵌套attempt各保存自己的边界，内部恢复不破坏外部。不可捕获错误不恢复后继续执行，沿原异常通路保留最内错误帧。恢复不回滚可见副作用：全局/捕获cell、容器修改、IO、输出、随机状态以及闭包分配都保留；不提供事务。func_names和next_func_id不可回滚，否则失败回调写出的逃逸闭包会在后续trace中错配。

## 19. T16-A 身份基础与兼容（2026-10-29 冻结）
SourceId/ModuleId分域，legacy分别ENTRY；A函数home_module与active_module均ENTRY，globals/查名/self/cell行为不变。来源可无Loaded，不得假造其它文件文本。TracedRun sidecar仅宿主诊断载荷，legacy None，坏metadata结构化拒绝且保留旧载荷。Span/LzError/TraceFrame和T15 Result三/五/三字段保持；attempt不序列化来源，不回滚用户状态/函数ID。UserFn新增字段的Rust构造迁移及精确sidecar校验见interface-contract.md §19。本批不代表模块或效率验收，R304仍OPEN。

## 20. T16-B 非执行图检查（2026-10-29 冻结）
check对静态相对.lfz依赖按书写序迭代DFS构图，身份canonical去重、Visiting循环拒绝、显式导出/别名检查，不初始化、不执行LFZ IO/input/循环。图1024节点/128层含root/2MiB单文件/16MiB原始总bytes；仅成功parse并有模块声明的root admission启用，普通legacy大root规则不变，根先加载/parse不是内存沙箱。依赖limit+1限读、每身份一次快照，错误用真实来源且无Loaded不借其它文件文本；前端JSON不伪装运行栈。C前run/旧eval整Program先拒绝模块，已发生副作用不能用回滚伪装。T15Result字段不变、B图错误在任何求值前。所有精确类型/检查次序/消息/owner见interface-contract §20。

## 21. T16-C 初始化、home与恢复（2026-10-30 冻结）
单session消费完整已检查快照，依赖后序串行单次初始化、独立globals、显式namespace，导出标量快照/容器共享且无live binding。函数按定义模块globals执行，self/捕获cell规则保持，成功/Err均恢复调用者active/globals但故障trace/source保留。graph模板默认值用定义module+captured/self，每实例重新求值，显式覆盖用caller；legacy模板None保持原caller scope与原trace。默认值独立诊断帧受递归限制且不吞旧Flow。attempt同步来源/active恢复，Result三/五/三字段不增file、不回滚用户状态或函数ID。CLI真实逐帧文件定位，图宿主错误结构化拒绝不作业务失败。精确顺序、API、owner和兼容见interface-contract §21；R304仍OPEN。

## 22. T17 单调执行预算与终止（2026-10-30 冻结）
新增第13真实错误ExecutionLimitError：StepBudget“执行步数预算已耗尽”、Cancelled“执行已取消”、Deadline“执行时间上限已到”；旧12类及T15 Result键不改。每实际stmt/expr入口在该节点副作用前poll，cancel→deadline→steps，预算N允许N次节点进入；空程序无poll。模块/闭包/高阶回调/模板默认共享一个会话余量，attempt不恢复余量、不吞终止；真实source与active清理沿C。旧入口默认unlimited，资源终止前副作用不回滚。deadline/token只在节点边界协作观测，native/阻塞IO与前端不承诺硬中断，末个原生调用后无节点可成功。精确API/CLI/错误消息/验收见interface-contract §22。默认分支效率须测最终hash，R304仍OPEN。

§22 CLI兼容补钉：仅两新flag的等号形式在选项区按扫描顺序立即usage拒绝，优先于非执行命令适用性判断；不改变其它旧help/version额外token行为，不把CODE/argv内同文识别为选项。详见interface-contract §22.5。

§22计步澄清：空for只扣实际进入的语句/来源表达式节点，不为未执行body或Rust迭代控制虚构步数。help/version的不适用规则仅针对--help/-h与--version/-V，裸词仍为文件路径。精确边界见interface-contract §22.5；无计步范围变更。

## 23. T18-A 进程能力与终止（2026-10-30 冻结）
exec三参四键，非零退出正常值、严格UTF8；局部timeout/合并输出超量ValueError可恢复，全局取消/deadline保持不可吞ExecutionLimitError。单次上下文能力默认禁用不泄漏，旧EvalLimits shape不变。纳管后才执行，双pipe有界公平drain/结束受控后代/kill-wait-reader回收，cleanup独立诊断不可伪成功。不是恶意沙箱/硬实时；Windows须实测，Linux未验返回Unsupported。完整契约及owner见interface-contract §23；R304OPEN。

§22与T18-A混合选项适用性：非执行命令同时带能力与限额时，按选项区首次出现类别报对应既有文案；全部扫描错误仍先于最终适用性，CODE/argv和无新flag旧行为保持。精确例子见interface-contract §23.5。

## 24. T18-B HTTP能力与回收（2026-10-30 冻结）
HTTP非2xx普通响应；严格UTF8 body，禁redirect/autoauth/cookie/proxy/PAC/应用重试/自动解压，TLS系统验证。限额合并API头文本UTF8（含statusline/末CRLF、无终止NUL）与body rawbytes，明确非wire。局部失败可attempt，全局资源不可吞；async取消安全等closing和callback退出，不承诺硬返回时界。独立http诊断sidecar保旧进程文案/双门禁；精确API、消息、owner和限额见interface-contract §24。

## 25. T19 有界读取（2026-11-03 冻结）
LF分行、CRLF去一CR、EOF孤CR/BOM保留；LF前rawbytes含CR计1..16MiB，8KiB有界块，坏UTF8/超长回调前ValueError，JSON坏行callback内attempt恢复。共享预算/home/source，native仅cancel/deadline协作poll；普通文件pre/open metadata不能消灭TOCTOU/阻塞。RAII统一关闭不报告std close错误，不加FFI/diagnostic；原readFile不变。精确契约及实测门禁见interface-contract §25。

## 26. T20 持久会话（2026-11-04 冻结）
单Interp共享globals仅执行新cell，定义home/source每cell独立，旧函数/模板default真实来源；错后恢复执行栈不回滚用户效果。每cellsteps/相对timeout重建，hosttoken/deadline不reset；容量第4原因ReplCapacity仍ExecutionLimitError不可吞，midcell触限/cleanup污染锁至reset。元数据限制/双diag/非nil echo/累计exit2/stdio详见interface-contract §26。

## 27. T21 保真空白格式化（2026-11-13 冻结）
fmt在输出前检查原稿及结果均可解析，所有token kind与行号一致，除Newline/EOF外列一致。attempt可观察错误及帧位置保留。字节保护和失败行为见interface-contract §27。

## 28. T27 findIndex（2026-11-18 冻结）

findIndex 按数组浅快照从左至右调用单参数谓词。首次 true 返回从 0 开始的快照索引。空数组或无匹配返回 nil。布尔类型、回调错误和资源终止沿 filter 的规则。接口见 interface-contract §28。

## 30. T30 记录与 CSV 求值（2026-12-03 定稿）

以下增量与 [T30-contract.md](./T30-contract.md) 共同规范；数据位置、错误模板、状态机和宿主 ABI 以该契约的明确条款为准。

- 执行记录解构 → 先按原节点计步，RHS 在旧环境仅求值一次；RHS 错误或控制流 → 原样传播，不发布任何新名字。
- RHS 不是 struct 实例（模板也不是实例）→ 声明 `let` 位置 TypeError。RHS 是实例 → 按模式书写序逐字段取值、精确检查四种标签、暂存值；字段缺失 → 该字段名字位置 FieldError；类型不符 → 该字段名字位置 TypeError。`int` 不匹配 `float` 标签，bool 不是 int，无转换。
- 全部字段检查成功 → 当前词法环境一次发布不可重绑定的新槽，顺序为模式书写序，语句值 nil；失败 → 目标环境不新增槽、不改旧绑定/旧 cell。RHS 已发生的 IO、容器或变量修改不回滚。这是“绑定发布原子性”，不是通用事务。
- 同层或外层已有同名绑定 → 成功后新槽遮蔽旧槽，沿现声明语义；旧cell保证仅限实际捕获的局部或继承捕获。入口顶层、模块globals及REPL根环境不捕获为cell，未被局部/继承捕获遮蔽的名字仍按原home在调用时动态查当前全局绑定。判据：全局先x=1/定义old再解构x=2，old返回2；相同顺序在函数局部则旧闭包返回1，完整例见T30-contract §2。所有新名字在 RHS 中均不可提前引用（存在旧同名则读旧值）。闭包捕获、模块 home、let 锁重绑定而不锁容器内容均沿原规则。
- CSV 合法记录 → 每个字段始终为 string，包括 `"12"`、空串、`"true"`；`csvRead` 物化为全新匿名 struct 数组，记录顺序不变。声明 `amount: int` 不会把金额转换，需先 `amount: string` 再显式 `int(amount)`。
- `csvGroupSum` → 先完整校验配置和路径，再读同一严格 CSV 状态机的标题与记录；每条记录先验证格式/UTF-8/列数，再精确匹配 where 字段，只有匹配者转换 sum 字段并 checked_add。未匹配金额不转换；未匹配记录的 CSV 格式仍必须合法。
- 分组成功 → 返回匿名 struct，键为原始 group 字符串，值为 i64（允许负值/零）；标题后无数据或无匹配 → `{}`。`jsonStringify` 沿 §16 按 UTF-8 字节键序输出紧凑 JSON、无尾换行；不隐式写文件。
- CSV 数据/配置/IO/整数求和错误 → 整次调用失败，不返回部分数组或合计；原已有副作用不回滚。普通错误可 attempt；取消/截止仍不可捕获。不改变原 readFile、forEachLine 及旧错误文案。

- CSV native → 只协作检查 cancel/deadline，不按字节或记录扣 AST 步；参数与解构 RHS 真实节点继续共享会话预算。每条记录对象/最终合计须用T30-contract §5.1新增内部可失败批构造ABI `Value::try_object_with_poll`，在键复制/索引多字段循环内部按8192字节或字段分批poll，失败丢弃私有部分对象且不发布；无poll旧Value::object不能替代。同步单次哈希/分配及OS IO不保证硬中断，旧构造入口及旧调用者行为不改，内存随记录或分组数增长，不是沙箱。
---

## 31. 调试范围求值（v2.0.0 冻结）

> 语义主体见 §3.6；本节钉死“静态范围”与日志归属，供实现无猜测落地。接口见 [interface-contract.md](./interface-contract.md) §31、[V2-contract.md](./V2-contract.md) §4。

1. **范围不建作用域**：`DebugScope` 的体以当前 `Env` 执行；范围内的 `let`/`var` 落在当前作用域，闭合后照常可见。
2. **静态归属**：每条写入语句在**解析期**就知道它属于哪个（最内层）调试范围；函数/lambda/方法体是**追踪边界**——边界内的写入不属于外层的任何范围。
3. **运行时判定（等价实现）**：维护一个“当前可追踪范围”栈；进入范围压入，闭合/异常弹出；进入任意函数/lambda/方法体时压入**屏障**，返回时弹出。写入只记到**最近屏障之上**的最内层范围；没有则为不记。**空栈优化（v2.0.1）**：`debug` 栈为空时不压/不弹屏障（没有 Region 需要保护，语义等价且保热路径）。屏障保证“范围里调用的函数不记账”，同时允许被调用函数**自己**开的范围正常记账。
4. **日志内容**：键 `(file, label, name)` → 最后一次写入的值；`file` = 写入语句所在源文件的 basename（伪名见 §3.6）；`label` = 绑定所在作用域的标签（§3.6 第 5 条）。同名但作用域不同 → 两条。
5. **闭合输出**：按首次写入序输出；空日志零行；只输出一次（重复执行同一范围每次独立）。
6. **早退/错误**：体返回 `Return`/`Break`/`Continue` 或抛错 → 不输出，日志随栈帧丢弃；无部分输出。
7. **值**：输出时读取日志中保存的值；容器按引用渲染（§3.7），不做深拷贝。
8. **不改变求值顺序、步数、取消/截止、attempt 边界**；日志写入不计 LFZ 步。
9. **标签与 BindingKind（v2.0.1）**：Block/Closure/UserFn 在解析或闭包创建时预计算 `label: Arc<str>`（`block L:C` / `fn 名` / `fn <anonymous>`），`top` 为静态常量；运行期只 `Arc::clone`（原子计数、不分配），热路径不 `format!`。`for` 每轮 `child_labeled(body_block.label)`；struct 默认值临时 scope 取所在 env 标签（globals→`top`）。每个绑定携带 `BindingKind`（Let/Var/Param/For/Fn/Struct/Enum/Import/Self）；写日志只记 **Let/Var/Param/For 的显式写入**，排除 Fn/Struct/Enum/Import/Self；`Enum` 重绑定 → `EnumRebind`，`Import` → `ImportRebind`，`Let` → 旧 let 消息。捕获项携带 kind 与 `home_label: Arc<str>`；`Self` 不占 Env 槽。
10. **struct 默认值 / 模块（v2.0.1）**：默认值求值压屏障（§3.6 #13）；顶层 `DebugScope` 对声明扫描**透明**（`modules`/`graph`/`check` 递归 `body` 并收 `EnumDecl`），但 `enum`/`import`/`export` 不能出现在范围内。

## 32. `enum` 与 `switch` 求值（v2.0.0 冻结）

> 语法见 [syntax.md](./syntax.md) §32；接口见 [interface-contract.md](./interface-contract.md) §32。

- **enum 值**：不可变命名空间，保存 `(成员名 → 字符串)` 的**声明序**表。`E.M` / `E["M"]` 返回该字符串；缺失 → `FieldError`（`枚举 'E' 没有成员 'M'`）。`len` = 成员数；`has` 查成员名；`type` 为 `"enum"`；显示 `<enum E>`；`==` 为同一性。对 `E` / `E.M` 赋值 → `TypeError`；不支持迭代/`keys`/`values`/`entries`/`del`/JSON 命名空间。enum 是普通模块级绑定，可 `export`/`import`，可被同层后声明遮蔽；**导入的枚举需先 `let E = m.E` 再 `case E.Member`**（`case m.E.M` 的基名是命名空间 struct → `CaseBaseNotEnum`）。`E[非 string]` → `TypeError`（沿用 `[]` 文案）。
- **switch 求值顺序**：被匹配表达式一次 → 全部 `case` 值按源码序（字面量或 enum 成员；无用户代码、不扣步）→ 重复检查（`HashSet`，平均 **O(k)**）→ 首匹配 → 执行选中块。任一前置步骤失败则不执行任何分支。`switch x { }` 合法，视作“无匹配无 default”。
- **匹配**：用 `==`（§4.5.9）；类型不同为 false，不报错。被匹配值必须是 `int`/`string`/`bool`/`nil`，否则 `TypeError`（在标签求值前检查）。
- **作用域**：每个分支体是块，各自新作用域；分支内声明不泄漏；`default` 同。
- **控制流**：`break` 到最近循环的路径先遇 `switch` → `SyntaxError`（解析期）；`continue` 仍指向最近循环；`return` 正常穿出。分支体内自建循环的 `break` 合法。**函数/lambda/方法体是 `break`/`continue` 的屏障**（其内不能指向外层循环）。
- **值**：表达式值 = 选中块的块值；空块 → `nil`；无匹配且无 `default` → `ValueError`。
- **资源/错误**：不新增错误类；`switch` 不吞 `attempt`/取消/截止；分支体错误原样传播。

## 33. 命名实参绑定（v2.0.0 冻结）

> 语法见 [syntax.md](./syntax.md) §33；接口见 [interface-contract.md](./interface-contract.md) §33。

1. **求值**：先被调者 → 显式位置实参（左→右）→ **管道表达式** → 命名实参（左→右），再做绑定；绑定失败发生在**调用点**，实参副作用已发生（不回滚）。
2. **用户函数 / lambda / 方法**：位置实参依次绑定形参 `0..k`；命名实参按精确名字绑定；`self` 隐式绑定、不计入形参；`self:` 是 `SyntaxError`（不是 TypeError）。形参重名在解析期报 `参数名重复`。
3. **错误**：未知名字 → `TypeError`；同一形参被位置+命名或两次命名指定 → `TypeError`；有未绑定形参 → `TypeError`（带 `缺少：{names}`，`{names}` 用 `、`、按声明序、匿名名 `<fn>`；`m` = 位置+管道+命名）；内置 → `TypeError: 内置函数 {name} 不支持命名参数`。
4. **管道注入（v2.0.1）**：
   - **有 `_`**：`_` 只在位置实参位，parser 把左值替换到该位置（`pipe=None`）；`_` 与命名实参撞同一形参 → `DuplicateParam`。
   - **无 `_`**：`CallNamed.pipe = Some(LastParam(x))`，目标 = **最后一个形参**；已被位置/命名占用 → `PipeArgConflict`；零形参 → `ArgCount`（期待 0，得到 1）。
   - **纯位置 `Call`（无命名实参）**：沿用 v1 追加到 `args`；完整 data-last 调用中追加位即最后形参；欠参报 `ArgCount`。
   - **内置**：等同 v1 追加为最后位置实参（命名实参先报 `BuiltinNoNamedArgs`）。
   - **方法/lambda**：同用户函数，`self` 不计入形参。
5. **默认参数**：v2 不引入；缺参仍按参数个数错误处理。
6. **插值**：`${…}` 内的 `:` 仅在**花括号 depth==1 且 `(`/`[` 深度为 0** 时是格式分隔符（§2.8 补钉），故命名实参可在插值内使用。
