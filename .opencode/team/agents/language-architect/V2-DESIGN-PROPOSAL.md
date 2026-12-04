# LFZ v2 语言设计提案（A 单分号调试范围 · B 跨语言缝合）

> **状态**：提案，**已由用户拍板（2026-12-04 11:25）**；**2026-12-04 11:48 双评审闭合（v2.0.1）**，逐项修订见第四部分 D；**12:00 最终规范补钉**见 D.5。决策与冻结文本以 `DECISIONS.md` ADR（11:25 / 11:48 / 12:00）及 `docs/spec/` §31–§33 / `V2-contract.md` 为准。本文件保留提案论述与两方案对比，作为设计记录。
> **本轮边界**：只写本文件（及本人 STATUS/JOURNAL）。**未改** `docs/spec/`、`src/`、`tests/`、`REQUIREMENTS.md`、`TEAM_BOARD.md`。
> **基线**：分支 `v2-language-identity`，HEAD `2f91ce9`，父版本 v1.4.0（tag 不动）。
> **读者**：team-lead（拍板）；core-dev / runtime-dev（可实现性评审）；test-engineer / docs-writer / ai-dx-engineer / ppt-presenter（影响面）。

---

## 0. 结论摘要（先看这一页）

### A. 单分号调试范围（替换 `;;`）

- **语法**：`;` 独占一行时是**成对开关**：`;` 开、下一个同层 `;` 关；中间是普通语句序列。`;` **只**用于此，不作文本分隔符，故 `for(;;)` 从文法上不存在。
- **作用域**：范围**不创建作用域**（A1，已拍板）——体内语句在包围作用域执行。理由：**加 `;` 不改变程序**（名字解析/生命周期/捕获都不变），调试工具不能反噬被调试的代码；标签也就等于“变量本来住哪”。
- **记账**：只记录**数据变量的写入**——`let`/`var`/解构声明、裸名重绑定、复合赋值、容器元素写入（记**根变量名**）。**排除** `fn`/`struct`/`enum` 名、`import` 别名、形参/`for` 变量的**绑定事件**、`self`；只追踪**词法上位于范围内、且不在任何函数/闭包体内**的写入（跨函数/闭包修改不追踪）。
- **去重/顺序**：键 = `(文件, 作用域标签, 变量名)`，即打印出来的三元组本身；同一键**原位更新**，按**首次写入的执行顺序**输出；不同作用域的同名变量输出**两行**，靠作用域标签区分。
- **打印**：闭合 `;` 执行时，逐行 `<file>.(<scope>).<name>: <value>`（ASCII 冒号 + 一个空格），值复用 `print`/`str` 的显示形式（§3.7）。
- **控制流**：`return`/`break`/`continue` 或运行时错误**穿过**范围 → 闭合点没执行 → **不打印**；打印失败按 `print` 的 `IOError` 处理；`--json` 下与 `print` 同走 stderr。
- **兼容**：`;;` **不保留**，直接报带迁移提示的 `SyntaxError`。

### B. 第一波缝合：`enum` + `switch` + 命名实参（仅用户函数）

统一故事：**把「订单/CSV 里的隐性假设」变成可检查的显式结构**。

1. **`enum`**：string-backed 命名常量组（`OrderStatus.Paid == "paid"`），与 CSV/JSON 零转换互通；只允许字符串值，禁止魔法数字。
2. **`switch`**：**表达式**，`case <常量> { … }`，**无贯穿**、**无 break**（需要 break 跳出外层循环直接报错），`default` 可选且必须最后，无匹配 → `ValueError`。
3. **命名实参**：`makeOrder(id: …, amount: …)`，位置实参在前、命名实参在后，顺序无关，参数名写错立即报错；**内置函数暂不支持**（明确 `TypeError`），避开 79 个内置的参数名冻结与重载歧义。

三者的分工：**enum 命名状态 → switch 显式分支 → kwargs 显式实参**，分别消灭「魔法字符串 / 漏分支与贯穿 / 参数顺序颠倒」三类 Agent 高频错误。若预算只够两项，砍 kwargs（它与前两项无耦合，砍件线见 §B.2）。

### C. 迁移

- 版本 **v2.0.0**（破坏性：删 `;;` 与 `Dump`、`switch`/`enum` 转为保留字、`;` 语义重定义）。
- spec 新增 §31（调试范围）/ §32（enum 与 switch）/ §33（命名实参），并改 §2.3/§2.6/§2.8/§5/§7/§9/§14 与 semantics §3.6/§3.7/§4.5/§8.1。
- 源码 8 个文件；测试「重写不删除」：文件名与用例名保留，逐条映射，旧负例升级而不是删除。
- **必须重跑 R-304 性能基线**（写路径多一次分支）与一次新的 Agent 对照（T30/R-417 已证明「未证实收益」，v2 不得默认宣称收益）。

---

# 第一部分 A：单分号调试范围

## A.1 一句话定义

> `;` 单独占一行 = 一个**调试范围**的开关。范围执行期间记录**写过的变量**；范围闭合时，按写入顺序把 `<文件>.(<作用域>).<变量>: <值>` 打到与 `print` 相同的通道。

与 v1 `;;` 的根本差异：v1 打印**当前所有可见绑定**（快照）；v2 打印**这一段代码碰过的东西**（日志）。这解决了 v1 的两个真实痛点：全局变量刷屏、以及输出没有位置信息。

## A.2 词法

### A.2.1 记号

- `;` 仍是单字符记号 `SEMI`（`syntax.md` §2.3 现有条目）。**删除** `;;` 的最大匹配规则与 `DUMP` 记号：`;;` 恒为**两个** `SEMI`。
- `;` 出现在字符串/注释里仍是普通字符。
- 记号表其余条目不变；**新增保留字** `switch`、`enum`（若采纳 B 部分）。

### A.2.2 独占逻辑行（规范性）

一个 `;` 合法，当且仅当它所在逻辑行**除它之外只有**：行首/行尾空白、一个行注释 `// …`。即：

- 合法：`;`、`  ;  `、`  ; // 打开`、行尾无换行的文件最后一个 `;`。
- 非法：`let x = 1;`、`x = 1 ; y = 2`、`;;`（同一行两个）、`; ;`、`;[1]`。

违反 → `SyntaxError`，消息 `调试分号 ';' 必须独占一行`（span 指向该 `;`）。若下一个有效记号是**紧邻（同一行、列号 +1）**的 `;`，改用迁移消息 `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合`。**没有“空语句”**，`;` 也永远不是语句分隔符。

> 与用户约束的一致性：文法里**只有** `debug_scope` 产生式含 `;`。`for_stmt`、`struct`、`call` 等都不含 `;`，所以 `for (let i = 0; i < n; i = i + 1)` 在第一个 `;` 处就报“必须独占一行”，`for(;;)` 不是“被禁止”，而是**无法被写出**。

### A.2.3 文法（ISO EBNF）

```ebnf
statement   = decl_stmt | assign_stmt | fn_decl | struct_decl | enum_decl
            | while_stmt | for_stmt
            | return_stmt | break_stmt | continue_stmt
            | debug_scope | expr_stmt ;

debug_scope = ";" , { NEWLINE | statement } , ";" ;
(* 规范性：
   - 开/闭两个 ";" 各自独占逻辑行（§A.2.2）；
   - 范围体是一个语句序列，可含任意语句；
   - 范围**不创建作用域**：体内语句在**包围作用域**执行（§A.3，A1）；
   - 解析时：范围内**同层**遇到的第一个 ";" 即为闭合，不按 debug_scope 递归
     （要嵌套必须放进内层块，见下文第 3 条）；闭合 ";" 必须与开启 ";" 处于
     同一个语句序列（同一 Program 顶层或同一 block）；先遇到 "}" 或 EOF →
     SyntaxError（§A.2.4）；
   - import/export 仍只允许 Program 直接顶层，不能放进范围内（既有规则）。 *)
```

**配对与嵌套（规范性）**：

1. `;` 在语句位出现即**开启**范围；它的范围体解析到**同层**的下一个 `;` 为止——该 `;` 就是**闭合**。
2. 因此**同一层不能直接写两个范围**：`;` `;` 两行 = 一个空范围（合法，零输出），不是嵌套。
3. **嵌套只能经由嵌套块**：`if`/`while`/`for`/`fn` 的体里再写 `; … ;` 是另一个独立范围。解析器按“语句序列”天然分层，无需额外状态。
4. 范围**不能跨块闭合**：在 A 块开的范围必须在 A 块内闭合；遇到 `}` 即报错。
5. **多余的 `;`**：语法上，任何语句位的 `;` 都先被当作“开启”；因此一个没有对应开启的“多余”闭合会在文件末尾（或所在块末尾）以“未闭合”报错——**不会被静默忽略**。

### A.2.4 错误（全部 `SyntaxError`，无异步/无警告）

| 触发 | 消息（逐字符） | span |
|---|---|---|
| `;` 与其它记号同行 | `调试分号 ';' 必须独占一行` | 该 `;` |
| 相邻（同行、列 +1）两个 `;`（旧写法） | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` | 第一个 `;` |
| EOF 时仍有未闭合范围 | `调试范围未闭合：缺少配对的 ';'` | 开启的 `;` |
| 所在块 `}` 先于闭合 `;` | `调试范围未闭合：缺少配对的 ';'`（同一消息；块越界不另立文案） | 开启的 `;` |
| `;` 出现在非语句位（实参/数组/成员表） | 沿既有“意外记号”消息 `这里期待 {expected}，但得到 ';'` | 该 `;` |

### A.2.5 位置合法性

| 位置 | 允许 | 说明 |
|---|---|---|
| Program 顶层 / 模块顶层 | ✅ | 最常用 |
| `fn` / lambda 体块内 | ✅ | 打印该次执行的写入 |
| `if`/`else`/`while`/`for` 体块内 | ✅ | 含 switch 的 case 体块 |
| `-e` / stdin 整个程序 | ✅ | 伪文件名见 §A.5 |
| REPL cell | ✅ | 见 §A.7 |
| `struct` 成员表、实参表、数组字面量、索引 | ❌ | 那里没有语句；`;` 落为“意外记号” |
| `import`/`export` 之前/之间 | ❌ | 模块声明必须是最顶层且 import 最先 |

## A.3 作用域：A1 非作用域（推荐） vs A2 块作用域

| 维度 | **A1 非作用域（推荐）** | A2 块作用域 |
|---|---|---|
| 加/删 `;` 是否改变程序 | **完全不改变**：名字解析、生命周期、闭包捕获都不变 | 包住声明时改变：声明随范围结束而消失，之后使用 → `NameError` |
| 日志标签 | 只有 `(top)` / `(fn …)` / `(block L:C)`；标签 = “变量本来住哪” | 多一个 `(debug L:C)`，能标出“调试新增”，但函数/块上下文丢失 |
| 调试专用名字 | 落在包围作用域（与不加 `;` 时一致） | 关在范围内，不污染 |
| 与 LFZ 现有构造一致性 | `;` 成为**唯一的“非块括号对”**，需要一条新规则 | 与所有 `{}` 体一致 |
| 实现 | `exec_stmts(body, scope)`；要求既有“块是否建作用域”的分析**递归进范围**（否则范围内的 `let` 会落错一层） | `scope.child()`，复用 `exec_block`；分析零改动 |

**推荐 A1**，理由按重要性排序：

1. **调试工具的第一性原理：加 `;` 不改变程序。** 用户可以把任意一段代码包起来（包括声明），程序行为与包之前逐字节一致——只有 stdout 多了几行。这是 Agent 敢用、敢删的前提。
2. **标签直接回答“这个变量本来住哪”**，不需要再解释 `(debug …)` 这一层；规范也更短（范围不是作用域，没有新的作用域 id/生命周期规则）。
3. **代价与前一种写法同源**：范围内的 `let` 落在包围作用域，和“不加 `;` 直接写”完全一样，不是新风险；删掉 `;` 时这些声明照常存在。

透明性的直接证据：

```lfz
;
let t = 1
;
print(t)   // 1：`;` 不建作用域，t 本来就在顶层
```

若把范围改成块作用域（A2），同一个程序会在 `print(t)` 处报 `NameError` —— 调试工具反过来改坏了被调试的程序。这就是不推荐 A2 的原因。

**标签规则（A1 的直接推论）**：标签 = **去掉 `;` 之后变量所在的作用域**。范围里声明的变量也按这个规则落到 `(top)` / `(fn …)` / `(block L:C)`；范围只影响“记不记账”，不影响“住在哪”。

**“闭合时变量是否仍在作用域？”** 是。范围不建作用域，范围内声明的 `let`/`var` 属于包围作用域，闭合后照常可见——例 3 的 `doubled` 在闭合后被 `out = doubled` 使用，`print(out)` 得到 10。

> 这一条是**需要用户拍板**的第 1 项（推荐 A1；若更看重“调试专用名字不外泄”，可选 A2，但要接受上面的 `NameError`）。

## A.4 记账模型（“哪些算被赋值”）

### A.4.1 原则

> **只记录数据变量的写入，且只追踪词法上位于范围内、非函数/闭包体的写入语句。** 函数名、模板名、枚举名、`import` 别名不是数据变量；形参/`for` 变量的**绑定事件**不是语句写入（之后用赋值语句改写仍记账）。

### A.4.2 判定表（规范性）

| 构造 | 记账 | 记什么名字 | 说明 |
|---|---|---|---|
| `let x = e` / `var x = e` | ✅ | `x` | 数据变量；绑定即一次写入 |
| `let {a: int, b: int} = e`（记录解构） | ✅ | `a`、`b` | 按绑定书写序；**失败不记**（与 T30 的原子发布一致） |
| `x = e`（裸名重绑定） | ✅ | `x` | 写入它解析到的那个绑定 |
| `x += e` / `-=` / `*=` / `/=` / `%=` | ✅ | `x` | |
| `a[i] = e` / `s.k = e` / `s["k"] = e` | ✅ | **根名** `a` / `s` | 不试图格式化 lvalue；容器是引用，打印时看到的是闭合时的内容 |
| `a[i].k = e` / 复合元素赋值 | ✅ | 根名 `a` | 同上 |
| `fn f(...)` 声明 | ❌ | — | **函数名不是数据变量** |
| `struct S { ... }` 声明 | ❌ | — | 模板名不是数据变量 |
| `enum E { ... }` 声明 | ❌ | — | 枚举名不是数据变量 |
| `import X from "..."` 别名 | ❌ | — | 模块别名不是数据变量（且 import 只能位于顶层最前） |
| 函数/方法/lambda **形参**（绑定事件） | ❌ | — | 调用协议；入口不打印（之后用赋值语句改写仍按数据写入记账） |
| `self`（方法接收者） | ❌ | — | 不是数据变量名；方法内的 `self.x = …` 不产生日志行 |
| `for x in xs` 的 `x`（绑定事件） | ❌ | — | 迭代协议；入口不打印（同上） |
| 只读访问 | ❌ | — | |
| 被调用函数 / 闭包 / 方法体内的写入 | ❌ | — | **跨函数不追踪**（静态范围，见 §A.4.3） |
| 内置函数内部状态 | ❌ | — | 内置不创建 LFZ 绑定 |

> **补充**：`形参`/`for` 变量是**数据**，只是“绑定事件”不是语句，所以入口处不记账；若范围体内再用赋值语句改写它们（或 `a[i]=` 以其为根），按普通数据写入记账。

### A.4.3 静态范围（不追踪跨函数/闭包）

- **只追踪词法上位于范围体内、且不在任何 `fn` / lambda / 方法体内的写入语句。** 这包括范围内的嵌套 `if`/`while`/`for` 体块，但不包括：
  - 范围体内**调用**的函数/闭包中发生的写入（写语句不在范围内）；
  - 范围内**定义**、范围外调用的闭包中的写入；
  - struct 方法体、模板默认值表达式内的写入。
- 若同时有**嵌套范围**打开，写入只记到**最内层**那个范围（解析期最内层），避免同一次写入在内层、外层报告里各出现一次。
- 若写入执行时其所属范围已经结束（不可能由词法位置产生；列此仅为排除“延迟闭包”），不记。
- **引用值说明**：日志保存的是值本身。标量显示最后一次写入的值；`array`/`struct` 保存的是引用，闭合时显示**当时内容**——因此范围期间被外部函数修改的内容也会被看到，但这次修改**不新增日志行**（“不追踪写入” ≠ “冻结快照”）。

### A.4.4 身份、去重、顺序

- 一条记录的**身份** = `(文件, 作用域标签, 变量名)` —— 就是打印出来的三元组。
- **同一作用域内的重声明**（LFZ 允许同层后声明遮蔽前声明）按**同一身份**合并：它是“这个名字在这个作用域里的最新值”，不拆成两行。
- 同一身份**再次写入** → 原位更新值，**不移动、不新增行**（“最后一次写入”语义；容器因引用语义显示闭合时的内容）。
- **不同作用域**的同名变量 → **两行**，靠标签区分（这是 v1 `;;` 做不到的）。
- 输出顺序 = **首次写入的执行顺序**（稳定、可复现、读起来像 trace）。

## A.5 打印

### A.5.1 行格式（逐字符）

```
<file> "." "(" <scope> ")" "." <name> ": " <value> "\n"
```

- 分隔符：ASCII `.`、ASCII `(` `)`、**ASCII 冒号 + 一个空格**（`U+003A U+0020`）。v1 的全角冒号 `U+FF1A` 废止。
- 值：**复用 §3.7 显示形式**（与 `print`/`str` 完全一致：顶层字符串不加引号，容器内字符串加引号，环 → `<cycle>`）。
- 一行一条，行尾 `\n`；**空日志输出零行**，不打印表头/表尾。

### A.5.2 `<file>`

- 有文件：**basename**，含扩展名，原样大小写（`orders.lfz`、`T30_Orders.lfz`）。
- `-e`：`<command>`；stdin：`<stdin>`；REPL：`<repl>`（与 §8.3 既有伪路径一致）。
- 模块：取**该绑定被写入时所在活动模块**的文件 basename。因为名字解析保证“写入点与被写绑定同属一个模块”（局部/捕获/本模块 globals），等价于“绑定声明文件”。

### A.5.3 `<scope>`（稳定、可读、可定位）

| 绑定所在作用域 | 标签 | 例 |
|---|---|---|
| 文件/模块顶层、REPL 根、`-e`/stdin 顶层 | `top` | `(top)` |
| 命名函数体（含 struct 方法） | `fn <名字>` | `(fn parseRow)`、`(fn isTop)` |
| 匿名 `fn(...)` / lambda 体 | `fn <anonymous>` | `(fn <anonymous>)` |
| `if`/`else`/`while`/`for` 的体块 | `block L:C` | `(block 12:5)` |

- `L:C` = 该 `{` 的 **1-based 行:列**，列按 Unicode 标量计数（与 `Span` 同口径）。范围**没有**自己的标签（A1：它不是作用域）。
- **标签取“绑定所在的作用域”，不是“写入语句所在的作用域”**。所以 `if` 体里给外层变量赋值，标签仍是外层的 `(top)` / `(fn f)`。这条不变量让标签**不受实现里“无局部声明就省掉子作用域”的优化影响**。
- 方法体用方法名（与 traceback 的 `<fn 名字>` 一致）；不同 struct 的同名方法共享标签，但文件字段仍可区分，且同一范围同时写两个同名方法局部变量的概率可忽略。

### A.5.4 精确例子（字节级）

**例 1 — 顶层，只打印写入过的名字**（文件 `report.lfz`）

```lfz
#42
var total = 0
var path = "orders.csv"
;
total = 10
path = "archive.csv"
;
print(total)
```

stdout（第 4 行开、第 7 行闭）：

```text
report.lfz.(top).total: 10
report.lfz.(top).path: archive.csv
```

顺序 = 首次写入序（`total` 先）。`path` 的第一次写入发生在范围**之前**，本来不该出现——它出现在这里是因为第 6 行又写了一次。

**例 2 — 函数：范围内声明的局部变量**（文件 `main.lfz`）

```lfz
#42
fn clamp(raw) {
    ;
    var s = raw
    if s > 100 { s = 100 }
    ;
    s
}
print(clamp(120))
```

```text
main.lfz.(fn clamp).s: 100
```

`raw` 是形参 → 不出现。`s` 虽然写在范围里，但 A1 下它属于**函数体块** → 标签 `(fn clamp)`；闭合后 `s` 仍然可用（函数末行靠它返回，输出 100），这就是“加 `;` 不改变程序”。

**例 3 — 块作用域：范围内声明、闭合后继续用**（文件 `main.lfz`）

```lfz
#42
var out = 0
if true {
    ;
    let bonus = 5
    let doubled = bonus * 2
    ;
    out = doubled
}
print(out)
```

```text
main.lfz.(block 3:9).bonus: 5
main.lfz.(block 3:9).doubled: 10
```

`bonus`/`doubled` 属于 if 体块（范围不建作用域）→ `(block 3:9)`。`out = doubled` 在闭合之后，因此不计入本次报告；但 `doubled` 在闭合后仍可读，`print(out)` 输出 10。

**例 4 — 循环，循环变量不记账**

```lfz
#42
var total = 0
;
for r in [10, 20, 30] {
    total += r
}
;
print(total)
```

```text
main.lfz.(top).total: 60
```

`r` 不出现（§A.4.2）；这正是不刷屏的关键。

**例 5 — 遮蔽 + 嵌套范围（内层优先）**

```lfz
#42
var x = 1
;
x = 2
if true {
    ;
    let x = 9
    ;
}
;
```

```text
main.lfz.(block 5:9).x: 9
main.lfz.(top).x: 2
```

内层先执行先打印；外层**不含**内层那次写入（最内层优先）；同名两行靠标签区分（`(block 5:9)` 的 `x` 遮蔽了 `(top)` 的 `x`）。

**例 6 — 容器元素写入记根名**

```lfz
#42
let rows = [{ id: "A", total: 0 }, { id: "B", total: 0 }]
;
rows[0].total = 5
;
```

```text
main.lfz.(top).rows: [{id: "A", total: 5}, {id: "B", total: 0}]
```

**例 7 — 同一绑定多次写入只一行**

```lfz
#42
var a = 0
;
a = 1
a = 2
;
```

```text
main.lfz.(top).a: 2
```

同一身份（文件、`(top)`、`a`）的两次写入合并为一行，位置取**首次写入**，值取**最后一次**。

## A.6 控制流、错误、通道、性能

| 情形 | 行为 |
|---|---|
| 正常走到闭合 `;` | 打印日志；**范围语句的值 = 范围体的块值**（体末是表达式时保持函数隐式返回，不因插入 `;` 变成 `nil`） |
| `return` / `break` / `continue` 从范围内**直接**穿出 | 闭合点未执行 → **不打印**，控制流原样传播。范围不是函数/循环边界，不拦截流 |
| 范围内调用的函数里 `return` | 只返回该函数，范围继续执行并正常打印（不要混淆两者） |
| 运行时错误 | **不打印**；错误类/消息/span/traceback 完全不变；日志丢弃，不输出半截 |
| 打印本身失败（stdout 断开） | 与 `print` 同：`IOError`，span = 闭合 `;`，程序按既有退出码结束 |
| `--json` | 与 `print` 同通道：调试行走 **stderr**，stdout 仍是单行纯 JSON |
| `lfz check` | 只解析不求值：零输出，不记录 |
| 性能 | **无范围打开时**：每次声明/写入只多一次“日志栈是否为空”的判断，**无分配**。范围打开时：每次写入一次按身份的小表更新（label 为预计算 `Arc<str>`，键无需 `format!`），闭合 O(k) 打印。开销严格限制在范围内的执行期（**不含被调用函数体**，那里不追踪） |

## A.7 REPL / stdin / `-e`

- `-e` / stdin：整段文本是一个程序；范围可跨物理行；未闭合 → `SyntaxError`。
- REPL：把“有一个未闭合的 `;`”并入现有的 `probe_repl_input` 判定（与未闭合 `{` 同档），继续显示 `...>` 续行；**一个范围不能跨 cell**（每个 cell 独立解析）。EOF 时仍有未闭合范围 → `SyntaxError`，**不执行**该 cell。
- `:reset` 丢弃 pending 缓冲（既有行为），不打印。
- 伪文件名 `<repl>` / `<stdin>` / `<command>`；顶层标签 `(top)`。

## A.8 与 v1 `;;` 的行为差异（迁移者必读）

| 场景 | v1 `;;` | v2 `; … ;` |
|---|---|---|
| 打印内容 | 所有可见绑定 | **范围内被写入的数据变量** |
| 非数据变量（`fn`/`struct`/`enum` 名、`import` 别名） | 会打印 | **不打印** |
| 跨函数/闭包修改 | 不涉及（无范围） | **不追踪**：被调用函数/闭包里的写入不产生日志行 |
| 触发 | 单条语句，立即 | 成对范围，闭合时 |
| 顺序 | 作用域内→外、slot 升序 | 首次写入序 |
| 位置信息 | 无 | 文件 + 作用域 + 名字 |
| 同名遮蔽 | 去重，只留最内层 | 两行（不同绑定不同行） |
| 循环变量/形参 | 会打印 | 不打印 |
| 嵌套 | 同行 `;;;;` 非法 | 块内嵌套合法；内层写入只记内层 |
| 早退/错误 | 已经打印过（在语句处） | 不打印 |
| 通道 | stdout（`--json`→stderr） | 相同 |
| 作用域影响 | — | **无**：`;` 不改变名字解析（A1）；范围内声明在闭合后照常可见 |

## A.9 测试影响

### A.9.1 必须重写的旧资产（逐条）

| 资产 | 处理 |
|---|---|
| `tests/lfz/test_dump.lfz` | **原文件重写**（文件名保留），覆盖面从“不报错”升级为“精确输出” |
| `tests/fixtures/single_semi.lfz`（`#42\n;\n`） | **保留**：v2 下仍是 `SyntaxError`（原因变为“未闭合”），用例名/期望类不变 |
| `tests/cases.json` `syntax_single_semicolon` | 保留；新增 `debug_semi_shared_line` / `syntax_double_semicolon` / `debug_unclosed_in_block` |
| `tests/coverage-matrix.md` | 改行 336 的描述；新增 v2 行 |
| Rust 单测：`lexer.rs` 953–956（`;;`→`Dump`）、`parser.rs` 4919–4992/5747、`ast.rs` 1064–1144、`evaluator.rs` 4273–4337/4651/6358、`env.rs` 602–659（若退役 `ScopeDebug`） | 全部按 v2 重写；旧断言逐条映射 |
| `examples/life.lfz` 137 行、`app/sortviz.lfz` 47 行、`docs/guide/ai/examples/02_basics.lfz` 19 行 | 改为 `;` 范围（只包住要观察的赋值）；sortviz 输出会变，需同步其自检/证据 |
| `docs/guide/{tutorial,reference,errors,README}.md`、`docs/guide/ai/README.md`、`docs/guide/records-csv.md`（REPL 例子 171–185 行） | 全部改写；错误消息表替换 |
| `docs/spec/{syntax,semantics,interface-contract}.md` | 按 C.2 清单改 |
| `docs/slides/qa-prep.md`（“`;;` dump 的文本不可断言”）、`demo-script.md` | 更新；v2 的调试行**可以**逐字节断言，这是加分项 |
| `docs/reports/conformance-*.md`、`T30-*` 历史报告 | **不改写**（历史证据），在迁移报告里标注“v1 语义，已被 v2 取代” |

### A.9.2 新测试矩阵（不是代码）

| # | 维度 | 断言 |
|---|---|---|
| A-T1 | 顶层基本 | 例 1 输出逐字节相等；未写入的名字不出现 |
| A-T2 | 空范围 | 零输出 |
| A-T3 | 函数 | 例 2；形参不出现；标签 `(fn …)` |
| A-T4 | 块内变量 | 例 3；`(block L:C)` 行列精确 |
| A-T5 | 循环 | 例 4；循环变量不出现；累加器只一行 |
| A-T6 | 遮蔽/嵌套 | 例 5；内层优先；两行不同标签 |
| A-T7 | 容器写入 | 例 6；根名 + 闭合时内容 |
| A-T8 | 同键多次写 | 例 7；一行、原位更新 |
| A-T18 | A1 透明性 | 同一程序加/删 `;`：除调试行外 stdout/stderr/exit 逐字节一致；范围声明闭合后仍可用；`if` 块内范围声明不落到外层 |
| A-T19 | 非数据变量 | `fn`/`struct`/`enum` 声明、`import` 别名、形参、`for` 变量的**绑定事件**均不出现在日志；之后用赋值语句改写形参/循环变量会记账 |
| A-T20 | 跨函数/闭包不追踪 | 范围内调用“写全局”的函数 → 该全局不出现；范围内定义并调用的闭包改捕获变量 → 不出现；但已记账容器的内容变化可见 |
| A-T9 | 解构 | 多名字按书写序；失败不记账（半套不出现） |
| A-T10 | 早退 | `return`/`break`/`continue` 穿出 → 零输出；控制流结果不变 |
| A-T11 | 错误 | 范围内 `1/0` → 不输出调试行；错误类/span 与无范围时一致 |
| A-T12 | 语法负例 | 同行 `;`、`;;`、未闭合（EOF / `}`）、范围跨块 → 四条消息与 span |
| A-T13 | 入口 | `-e`/stdin 伪名；REPL 续行、EOF 报错、cell 不跨范围 |
| A-T14 | 通道 | `--json`：stdout 单行 JSON，调试行在 stderr；与 `print` 相对顺序保持 |
| A-T15 | check | 不执行、零输出、含范围的文件仍 exit 0 |
| A-T16 | 模块 | 跨模块调用产生的写入，`<file>` 是活动模块的 basename |
| A-T17 | 开销 | 无范围时写路径零分配（计数/基准）；范围内 O(k) |

## A.10 拍板结果（A 部分，2026-12-04）

1. **A1 非作用域**：**已采纳**（`;` 不改变程序）。
2. **早退不打印**：**已采纳**（穿出/错误 → 不输出）。

---

# 第二部分 B：跨语言缝合

## B.1 评估矩阵

### B.1.1 C / C++ / Java 家族

| 候选 | 来源 | 语法示例 | 语义要点 | Agent 友好 | 订单/CSV 场景 | 成本/风险 | 与现有冲突 | 结论 |
|---|---|---|---|---|---|---|---|---|
| `switch/case/default` | C/C++/Java | `switch s { case "paid" { … } default { … } }` | 首匹配、无贯穿 | 分支显式，漏分支可见 | 状态分派、阶梯计价、错误码映射 | M；break/贯穿语义要重定义 | 无（`switch` 未占用） | **推荐**（改造版） |
| `enum` | C/C++/Java | `enum OrderStatus { Paid = "paid" }` | 命名常量组 | 消灭魔法字符串 | CSV 字符串直通 | M；新值类型 + 不可变 | 无 | **推荐**（string-backed） |
| `for(;;)` | C | `for (i = 0; i < n; i = i + 1)` | 三段式循环 | 熟悉 | 下标遍历 | — | **与 `;` 约束直接冲突** | **排除**（`for x in` / `while` 已覆盖） |
| `class` / `new` | Java/C++ | `class Order { … }` / `new Order()` | 类、构造、继承 | 熟悉 | 订单实体 | L；与 `struct` 重复，继承成本高 | 与 `struct`+方法重复 | 不做 |
| `try/catch` | Java/C++ | `try { … } catch (e) { … }` | 异常捕获 | 熟悉 | CSV 解析失败 | L；与 `attempt` 双轨 | 与 `attempt(f)` 语义重叠 | 不做（`attempt` 已是答案） |
| `do/while` | C/Java | `do { … } while c` | 至少执行一次 | 一般 | 重试一次 | S；`while true { … if !c { break } }` 可替代 | 头/块换行规则要加例外 | 不做 |
| `const` / `static` | C/C++/Java | `const x = 1` | 不可变/静态存储 | 一般 | 配置常量 | S；与 `let` 重复 | 与 `let` 语义重叠 | 不做（`let` 即不可重绑定） |

### B.1.2 Python 家族

| 候选 | 语法示例 | 语义要点 | Agent 友好 | 订单/CSV 场景 | 成本/风险 | 冲突 | 结论 |
|---|---|---|---|---|---|---|---|
| 命名实参 | `makeOrder(id: …, amount: …)` | 按名绑定、顺序无关 | **高**（消灭参数顺序错误） | 构造订单、调用多参函数 | M；内置参数名冻结问题 | **与插值 `${}` 的 `:` 词法冲突**（见 B.5.4） | **推荐**（仅用户函数） |
| `with` | `with open(p) as f { … }` | 上下文管理/自动关闭 | 中 | 读 CSV | L；需要一等句柄 | 现有 IO 是“一次性内置”，无句柄 | 不做 |
| 列表推导 | `[x * 2 for x in xs if x > 0]` | 惰性/紧凑变换 | 中 | 行变换 | M；与数组字面量文法纠缠 | 与 `map`/`filter`/`|>` 重复 | 不做（管道就是卖点） |
| `elif` | `elif c { … }` | `else if` 的别名 | 低（多一种写法） | 状态阶梯 | S | 与 `else if` 重复 | 不做 |
| `def` | `def f(x) { … }` | `fn` 的别名 | 低 | — | S | 与 `fn` 重复 | 不做 |

### B.1.3 已存在的 Rust / Elixir 元素（基线，不再新增）

`fn` / `let` / `struct`+方法 / `=>` 表达式体（Rust 风）；`|>` 管道 + data-last（Elixir 风）；`attempt(f)` 值式错误恢复（Rust `Result` 风）；`#42` 前导（本项目特色）。**v2 的缝合必须和这些同向**：表达式优先、值式错误、管道友好——所以 `try/catch`、`with` 这类“语句式控制流”反而不合适。

## B.2 推荐第一波与统一故事

**推荐：`enum` + `switch` + 命名实参（仅用户函数）**。

> **故事**：LFZ v2 是“订单/CSV 数据管道的显式状态机语言”。
> `enum` 给状态命名（string-backed，CSV 直通）→ `switch` 把分派写成穷举式显式结构（无贯穿、无 break、缺省即报错）→ 命名实参让调用点自带文档（顺序无关、名字写错立刻失败）。
> 三者共同服务于一句话：**把 Agent 脑中的隐性假设，变成编译器/运行时能检查的显式结构。**

为什么是这三个（而不是别的）：

- 它们各自对准一类**已在 T30 实测中暴露**的错误面：字段名/魔法字符串、分支遗漏、参数错位。前两类在 CSV 里是字符串比较，第三类是多参构造函数。
- 三个都能被现有机制低成本承载：enum 复用 struct 的字段访问与显示、switch 复用块求值、kwargs 复用参数绑定。
- 三个都不引入新的运行时模型（没有惰性、没有句柄、没有继承、没有栈展开）。

**砍件线**：若只做两项，保留 `enum + switch`（耦合紧、场景故事完整），把 kwargs 推到 v2.1。kwargs 与另两项**零耦合**，可以安全后置。

## B.3 `enum` 草案

### B.3.1 语法

```ebnf
enum_decl        = "enum" , IDENT , "{" , [ enum_member_list ] , "}" ;
enum_member_list = enum_member , { "," , enum_member } , [ "," ] ;
enum_member      = IDENT , [ "=" , STRING ] ;
```

- 只允许 **Program / 模块顶层**（含 REPL cell 顶层）；在块内 → `SyntaxError` `枚举声明只能出现在模块顶层`。
- 成员值**必须是字符串字面量**（不允许表达式、整数、插值字符串）。省略 `= "…"` 时，值 = **成员名原文**。
- 成员名唯一；成员值唯一（静态检查，值是字面量所以可判定）。

### B.3.2 语义

- `enum` 声明创建一个**不可变**的模块级绑定，类型名 `"enum"`。
- `E.M` → 该成员的字符串值；`E["M"]` 同义；缺失成员 → `FieldError` `枚举 'E' 没有成员 'M'`。
- `type(E) == "enum"`；`str(E) == "<enum E>"`；`len(E)` = 成员数；`has("M", E)` = 成员是否存在。
- 对 `E` 或 `E.M` 赋值 → `TypeError`（`E.M = …` → `枚举 'E' 的成员不可修改`；`E = …` → `不能重新赋值枚举 'E'`）；对 `E` 重绑定不允许，与 `let` 同级不可变。
- `E == E` 为真（同一性）；与 struct/array 比较 → false（§4.5.9）。
- **不支持**：迭代、`keys/values/entries`、`del`、JSON 序列化命名空间本身（成员值本身是 string，可正常序列化）。

### B.3.3 表

```lfz
enum OrderStatus {
    Pending = "pending",
    Paid = "paid",
    Shipped = "shipped",
    Cancelled = "cancelled",
}
```

`OrderStatus.Paid == "paid"`、`len(OrderStatus) == 4`、`print(OrderStatus)` → `<enum OrderStatus>`。

### B.3.4 取舍（明确写进 ADR）

| 选项 | 优点 | 缺点 | 结论 |
|---|---|---|---|
| **string-backed**（本提案） | CSV/JSON/`==` 零转换；无魔法数字；实现最轻 | 没有类型隔离（`"paid"` 与 `E.Paid` 相等）；不做穷举检查 | **采纳** |
| 整数枚举（C 风） | 熟悉、省内存 | CSV 必须映射；魔法数字回来 | 否 |
| 独立不可比类型 + 转换函数 | 类型隔离 | 每次 CSV 都要 `enumOf(...)`；与动态语言风格冲突 | 否 |

> 诚实结论：这是“命名常量 + 可达性”，不是类型安全。LFZ 本来就没有静态类型，收益在**可读性、拼写检查、发现性**，不要对外宣称“类型安全”。

## B.4 `switch` 草案

### B.4.1 语法

```ebnf
switch_expr  = "switch" , expression , "{" , { NEWLINE | case_arm }
               , [ default_arm , { NEWLINE } ] , "}" ;
case_arm     = "case" , case_const , block ;
default_arm  = "default" , block ;
case_const   = [ "-" ] , INT | STRING | "true" | "false" | "nil"
             | IDENT "." IDENT ;
```

规范性：

- `switch` 是**表达式**，放在与 `if_expr` 同一层（`unary`）；可作语句（值丢弃），可作 `let` 右值、函数尾表达式。不能作后缀基（A26 扩展）。
- 被匹配表达式位进入 **NO_BRACE_LITERAL**（同 `if`），`{` 归 switch 的分支表。
- 分支之间必须有 **≥1 个 NEWLINE**（与语句一致）；`}` 前允许换行。
- `default` **可选、至多一个、必须最后**；否则 `SyntaxError`。
- `case` 值只能是：int 字面量（可带负号、可十六/二/八进制）、**非插值**字符串字面量、`true`/`false`/`nil`、或 `枚举名.成员名`。浮点、数组、struct、表达式一律不允许（`case 值必须是常量`）。
- 每个分支体是**块**，各自新作用域。

### B.4.2 语义（规范性，按顺序）

1. 求被匹配表达式一次；**必须是 `int`/`string`/`bool`/`nil`**，否则 `TypeError` `switch 的被匹配值必须是 int / string / bool / nil，得到 {t}`。
2. 按源码顺序求每个 `case` 值（字面量，或 `IDENT "." IDENT` 且该 `IDENT` 解析为 enum）。标签求值**无副作用**；若 `IDENT` 不是 enum → `TypeError` `case 值必须是字面量或枚举成员（'{name}' 不是枚举）`。
3. **全部标签求值完、重复检查完，才开始匹配**：标签求值或重复检查失败 → 在进入任何分支之前失败（`NameError`/`TypeError`/`ValueError`），不执行任何分支体。两个相等值 → `ValueError` `switch 的 case 值重复：{v}`（含 `"paid"` 与 `OrderStatus.Paid` 这种别名重复）。
4. 按源码顺序用 `==` 比较（§4.5.9：类型不同 → false，不报错）；**首个相等**的分支执行，**无贯穿**。
5. 都不匹配：有 `default` → 执行 `default`；没有 → `ValueError` `switch 没有匹配的 case，且缺少 default（值：{v}）`。
6. 表达式的值 = 选中块的块值（空块 → `nil`）。
7. `break`：若从 `break` 到最近循环的路径上先遇到 `switch` → `SyntaxError` `switch 不会贯穿，不需要 break`。`continue` 不受影响（目标仍是最近循环）。`return` 正常。
8. 分支体里的声明不泄漏（块作用域）。

### B.4.3 例子

```lfz
#42
enum OrderStatus {
    Pending = "pending",
    Paid = "paid",
    Shipped = "shipped",
    Cancelled = "cancelled",
}

fn statusLabel(s) {
    switch s {
        case OrderStatus.Pending { "待付款" }
        case OrderStatus.Paid { "已付款" }
        case OrderStatus.Shipped { "已发货" }
        case OrderStatus.Cancelled { "已取消" }
        default { "未知(" + s + ")" }
    }
}

print(statusLabel("paid"))     // 已付款
print(statusLabel("refunded")) // 未知(refunded)
```

- 无 `break`、无贯穿：C 程序员最常犯的两个错误在语法层消失。
- 四个状态都列出来，是“可读的穷举”；漏了某个状态时，若没写 `default`，运行到该值会立刻 `ValueError`。

### B.4.4 为什么不是 C 的 switch

| C/Java 语义 | LFZ v2 | 理由 |
|---|---|---|
| 贯穿（fallthrough） | 禁止 | 贯穿是 bug 源；块即分支，天然隔离 |
| `break` 退出 switch | `break` 指向外层循环时**报错** | 防止“习惯性 break”静默跳出循环 |
| 语句 | 表达式 | 与 `if` 一致，可直接产出值 |
| 无匹配静默跳过 | `ValueError`（无 default 时） | 让漏分支在测试里立刻暴露 |
| `default` 任意位置 | 必须最后 | 顺序可预测，避免“中间的 default 被忽略” |

## B.5 命名实参草案

### B.5.1 语法

```ebnf
call        = "(" , [ arg_list ] , ")" ;
arg_list    = [ positional , { "," , positional } , [ "," ] ]
              , [ named , { "," , named } , [ "," ] ] ;
positional  = expression ;
named       = IDENT , ":" , expression ;
```

- 位置实参必须**全部在前**；命名实参之后出现位置实参 → `SyntaxError` `命名实参必须写在位置实参之后`。
- 同一调用内命名重复 → `SyntaxError` `命名实参名重复：'{name}'`。

### B.5.2 语义

1. 先求被调者，再按**书写顺序**从左到右求全部实参（与 §4.5.1 一致）。
2. **用户函数 / lambda / 方法**：位置实参依次绑定形参 0..k；命名实参按**精确名字**绑定。
   - 未知名字 → `TypeError` `函数 {name} 没有名为 '{name}' 的参数`。
   - 同一形参被位置+命名（或两次命名）指定 → `TypeError` `参数 '{name}' 被重复指定`。
   - 有未绑定的形参 → 既有 `ArgCount` 错误；用命名实参时消息追加 `；缺少：{names}`。
3. **内置函数**：一律 `TypeError` `内置函数 {name} 不支持命名参数`（v2）。理由见 B.5.4。
4. 方法的 `self` 隐式绑定；写 `self:` → 未知参数。
5. 管道 `x |> f(a: 1)`：注入目标是**最后一个形参**；若该形参已被显式给出 → `TypeError` `管道注入的参数 '{name}' 已被显式指定`。
6. **不加默认参数**（`fn f(a, b = 0)`）：缺参仍报 `ArgCount`。默认参数会引入“按名重载”的歧义与诊断变化，另立话题。

### B.5.3 例子

```lfz
#42
fn makeOrder(id, customer, amount, status) {
    { id: id, customer: customer, amount: amount, status: status }
}

let o = makeOrder(status: "paid", amount: 99, customer: "C-001", id: "A-7")
print(o.id)   // A-7
```

顺序无关；若写成 `amout: 99` → `TypeError: 函数 makeOrder 没有名为 'amout' 的参数`，**在调用点**失败，而不是在报表里出现一列空值。

### B.5.4 两个必须写进规范的冲突

1. **内置函数不支持命名参数**。原因：79 个内置的参数名要一次性冻结；`range` 有 1/2 参重载、`abs/round` 等有同型规则，命名参数会让“参数名 → 重载选择”成为第二套派发逻辑。v2 不做，错误消息明确，文档写清。
2. **插值 `${}` 里不能直接用命名实参**。现有词法在 `INTERP` 深度 1 见到第一个 `:` 就切成格式说明符（`syntax.md` §2.8、A15/M6），`"${f(x: 1)}"` 会被误切。
   - **解法（推荐）**：在 `INTERP` 内同时跟踪 `(`/`[` 深度，只有**括号深度 0** 的 `:` 才是格式分隔点。对现有程序零影响（今天深度 1 的 `:` 只可能是格式分隔符），但 kwargs 必须依赖它。
   - 备选：禁止插值内用命名实参，报 `SyntaxError` 并提示先赋值给变量。**推荐前者**，因为 Agent 很爱写 `"${…}"`。
   - 这一改动必须写进 `syntax.md` §2.8 / A15，并补 `"${f(a: 1)}"` 的正例与 `"${x:>5}"` 的回归。

## B.6 三者合起来的订单场景（设计用示例，未实跑）

```lfz
#42
enum OrderStatus {
    Pending = "pending",
    Paid = "paid",
    Refunded = "refunded",
}

fn classify(row) {
    switch row.status {
        case OrderStatus.Paid { "revenue" }
        case OrderStatus.Refunded { "contra" }
        case OrderStatus.Pending { "backlog" }
        default { "unknown" }
    }
}

let rows = csvRead("orders.csv")
var revenue = 0
var backlog = 0
;
for row in rows {
    if classify(row) == "revenue" {
        revenue += int(row.amount)
    }
    if classify(row) == "backlog" {
        backlog += 1
    }
}
;
print(revenue)
print(backlog)
```

调试范围输出（`orders.lfz`，`;` 在第 20 行、闭合在第 29 行）：

```text
orders.lfz.(top).revenue: 128400
orders.lfz.(top).backlog: 17
```

## B.7 为什么不是其它组合

| 被否组合 | 一句话理由 |
|---|---|
| `class/new` + `try/catch` | 会把 LFZ 变成“半吊子 Java”：`struct`+方法已经覆盖数据+行为，`attempt(f)` 已经覆盖可恢复错误；两者成本最高、与现有 5 特色（管道/值式错误）方向相反。 |
| `do/while` + `elif` | 纯糖，制造第二种写法；`while true`+`break`、`else if` 已够；不解决任何场景痛点。 |
| `with` + 列表推导 | 都需要新的运行时模型（一等句柄、惰性序列），与“array 是唯一序列、内置一次性 IO”的既有契约冲突；收益被现成 IO 与 `map/filter/|>` 覆盖。 |
| `const/static` + `def` | 与 `let`/`fn` 语义重复，只增加学习面。 |
| `switch` 单独（无 enum） | 能用，但魔法字符串回来了，故事弱一半；两者必须同批。 |
| `enum` 单独（无 switch） | 只能当常量表用，收益不足以撑一个版本。 |

## B.8 明确“暂不做”（避免范围膨胀）

| 项 | 理由 |
|---|---|
| `try/catch`、`match`、标签 `break` | 既有审计已 OUT；`attempt` + `switch` 覆盖大部分诉求 |
| 生成器 / 惰性序列 / 列表推导 | 颠覆“array 是唯一序列”的模型 |
| `class`/`new`/继承 / 接口 / 泛型 | 与 `struct` 重复，成本 L |
| `with` / 一等文件句柄 | 现有 IO 内置自带关闭，无句柄模型 |
| `const`/`static` / 类型注解 | `let` 已覆盖不可重绑定；类型注解是另一个方向 |
| `do/while`、`elif`、`def`、C 三元 `?:` | 纯别名/纯糖，制造第二写法 |
| 默认参数、`*args`/`**kwargs` | 与命名实参分开评估；先看 v2 的采用情况 |
| switch 的模式匹配 / 区间 case / guard | 那是 `match`，明确 OUT |
| switch 穷举的**编译期**检查 | 需要静态类型或 enum 感知的解析器；v2 用运行时报错 |
| enum 的迭代 / `keys/values` / JSON 命名空间 | 保持最小面；成员值是 string，可直接进数组/JSON |
| 内置函数的命名参数 | 见 B.5.4 |
| 在 switch 分支里 `break` 跳出外层循环 | 刻意禁止；需要时用 `if` 重构或把循环移进分支 |

## B.9 拍板结果（B 部分，2026-12-04）

3. **`switch` 无匹配且无 `default` → `ValueError`**：**已采纳**。
4. **第一波三项全做**（enum + switch + 命名实参）：**已采纳**。

---

# 第三部分 C：迁移与证据

## C.1 版本与兼容性

> **2026-12-04 11:25 状态**：ADR 已追加，三份 spec §31–§33 与 `V2-contract.md` 已冻结；以下为**实现阶段**的迁移计划，`src/`/`tests/` 尚未改动。

- **v2.0.0**（major）。破坏点：
  1. `;;` 不再是合法写法（两个 `SEMI` 同行 → `SyntaxError`）。
  2. `;` 从“永远非法”变成“成对开关”。
  3. `switch`、`enum` 成为保留字（`case`/`default` 是上下文关键字，`s.default` 仍合法）。代价：`s.switch` / `s.enum` 这类**裸字段访问**要改用 `s["switch"]` / `s["enum"]`（§2.6 既有规则）；`default` 不受影响。
  4. 删除 `Dump` 记号/AST；`ScopeDebug` 相关接口退役或改形。
- 不做兼容开关（用户明确：不保留旧 `;;` 语义）。旧程序迁移面很小：仓库内只有 `test_dump.lfz`、`examples/life.lfz`、`app/sortviz.lfz`、`docs/guide/ai/examples/02_basics.lfz` 和文档示例。

## C.2 spec 章节清单

### `docs/spec/syntax.md`

| 章节 | 改动 |
|---|---|
| §2.3 记号表 | 删 `;;` 条目；注明 `;` 单记号、`;;` = 两个；新增 `switch`/`enum` 关键字说明 |
| §2.6 关键字 | +`switch`、`enum`；注明 `case`/`default` 仅在 switch 分支位是关键字，`r.default`/`{ "default": 1 }` 不受影响 |
| §2.8 / A15 | 插值 `:` 判定加“括号/方括号深度为 0”条件（B.5.4） |
| §3.1 / §3.3 | `switch` 的分支表位置、`enum` 只允许顶层 |
| §4.1 / §4.4 / §7 | `switch_expr` 进 `unary` 层；后缀规则同 A26 |
| §5 A10–A13 | 重写为调试范围（独占行/成对/嵌套/输出） |
| §5 新增 A28–A33 | `;` 同行、未闭合、跨块、enum 重复、switch break、kwargs 顺序各自的消解 |
| §7 EBNF | 增 `debug_scope`、`enum_decl`、`switch_expr`、`named`；删 `dump_stmt` |
| §9 | 样例 A/B 的 `;;` 改写；新增订单状态示例（§9.5） |
| §14 | 遗留 1/2/4 条改写为 v2 口径 |
| §15 #3 | `;` 记号化结论更新 |
| 新增 §31/§32/§33 | 调试范围 / enum 与 switch / 命名实参（规范性摘要 + 指向 semantics/contract） |

### `docs/spec/semantics.md`

| 章节 | 改动 |
|---|---|
| §3.6 | 整体重写（本提案 A.3–A.6） |
| §3.7 | 增 `enum` 显示行；注明调试行复用同一显示形式 |
| §4.2 / §4.5.9 | enum 命名空间的 `==` = 同一性；成员值是 string |
| §4.5.0 | 值类型表 + `enum` |
| §4.5.1 | 求值顺序：switch（被匹配值 → 标签 → 选中块）、调用（被调者 → 实参书写序，位置在前） |
| §8.1 | 删旧 `;` 行；新增 SyntaxError（≥6 条：同行/未闭合/跨块/`;;` 迁移/枚举重复/switch break）、TypeError（未知/重复命名参数、内置拒绝、管道冲突、非枚举 case、非标量被匹配值）、ValueError（case 重复、无匹配）、FieldError（枚举成员缺失） |
| 新增 §31/§32/§33 | 求值细节与边界 |

### `docs/spec/interface-contract.md`

| 章节 | 改动 |
|---|---|
| §10.4 | 错误枚举新增 `SyntaxMsg` / `TypeMsg` / `ValueMsg` / `FieldMsg` 变体 |
| §10.5 | `ScopeDebug`/`ScopeChain` → 作用域 `label`（或保留表并加 label）；`Dump { scope }` → `DebugScope { body, span, close_span }` |
| §10.6 | parser：独占行/成对/嵌套、`enum` 顶层、`switch` 分支、kwargs 顺序、REPL probe |
| §10.7 | `len`/`has` 支持 enum；注明内置不支持命名参数 |
| 新增 §31/§32/§33 | AST 节点、`Value::EnumNs`、`Env.label`、日志 ABI、验收锚点 |
| `docs/spec/T30-contract.md` | **不改**（历史冻结）；在 §31 注明其 `;;` 相关句被 v2 取代 |

## C.3 源码文件清单（按 owner）

| owner | 文件 | 改动 |
|---|---|---|
| core-dev | `src/lexer.rs` | 删 `Dump` 记号与 `;;` 规则；`switch`/`enum` 关键字；`SEMI` 保留 |
| core-dev | `src/ast.rs` | 删 `StmtKind::Dump`；增 `DebugScope`、`EnumDecl`、`SwitchExpr`、`NamedArg`（或 `CallNamed`） |
| core-dev | `src/parser.rs` | 调试范围（独占行/成对/嵌套/错误）、enum 声明、switch 分支、命名实参、`probe_repl_input` 的未闭合 `;` |
| core-dev | `src/error.rs` | Syntax 变体（单一写者）；与 runtime 对齐 Type/Value 变体 |
| runtime-dev | `src/evaluator.rs` | 范围执行 + 日志 + `render_debug`；删 `visible_entries`/`render_dump`；switch 求值；命名实参绑定；写路径挂钩 |
| runtime-dev | `src/value.rs` | `Value::EnumNs`（显示、type_name、字段/下标、len/has、不可变） |
| runtime-dev | `src/env.rs` | `Env.label: Arc<str>`；评估 `ScopeDebug`/`NameInterner` 是否可整体退役 |
| runtime-dev | `src/builtins.rs` | `len`/`has` 的 enum 分支；内置命名实参的明确拒绝；调试写通道（复用 `write_dump` 改名） |
| tooling-dev | `src/cli.rs` / `src/fmt`（若有） | 令牌 kind 同步；错误渲染无需改（类名不变）；REPL 交互提示 |
| test-engineer | `tests/lfz/*`、`tests/cases.json`、`tests/coverage-matrix.md` | 见 C.4 |
| docs-writer / ai-dx / ppt | `docs/guide/**`、`.opencode/skills/lfz-programming/**`、`docs/slides/**` | 见 C.4 |

> 实现建议（非规范）：`ExprKind::CallNamed { callee, args, named }` 比给现有 `Call` 加字段更省改动——现有几十处 `Call { callee, args }` 构造点不用动，parser 只在出现命名实参时才产 `CallNamed`。同理，`Env.label` 比保留 `ScopeDebugTable` 更省内存（后者为**每个**作用域建名字表，却只服务旧 `;;`）。
>
> **A1 的实现前提（必须写进契约）**：既有“块是否创建子作用域”的分析（`exec_while`/`exec_for` 里的 `binds_locals` 一类）必须**递归进调试范围体**。否则 `if c { ; let t = 1 ; }` 会因为块被判定为“无局部”而把 `t` 定义到外层——违反“加 `;` 不改变程序”。这是 A1 唯一的新实现约束。

## C.4 测试 / 证据 / 文档 / 性能 / Agent

| 面 | 要做的事 |
|---|---|
| Rust 单测 | lexer（`;`/`;;`/关键字）、parser（6 类负例 + 3 类正例 + REPL probe）、ast、evaluator（日志/顺序/遮蔽/早退/错误/switch/kwargs）、env（label） |
| 黑盒 | 重写 `test_dump.lfz`；新增 `test_debug_scope.lfz`、`test_switch_enum.lfz`、`test_kwargs.lfz`；`cases.json` 增负例（≤10 条）；**调试输出首次可逐字节断言**（脚本型 case 抓 stdout） |
| 扩展 runner | 56 条既有用例不改；新增项进默认集合，保持“两次运行逐例稳定” |
| 文档 | `docs/guide/{tutorial,reference,errors,README}.md`、`ai/README.md`、`records-csv.md` 的 `;;` 段全部重写；错误消息表替换；新增 switch/enum/kwargs 章节 |
| AI skill | `.opencode/skills/lfz-programming/SKILL.md` 增三节 + 迁移提示（`;;` → `;`）；用真实 `lfz` 实跑并记录 |
| PPT / 演示 | `qa-prep.md` 的“`;;` 文本不可断言”改为“可断言”；`demo-script.md` 加一段 20 秒现场演示（开范围 → 改数据 → 闭合看日志） |
| 性能 | **必须**在 v2 候选上重跑 R-304 全窗（写路径多一次分支）；追加一个微基准：无范围 vs 有范围的同循环，证明“区域外零分配、区域内 O(写入数)” |
| Agent 证据 | T30/R-417 已证明旧 guard“未证实收益”。v2 必须重做一次受控对照（订单状态分派 + CSV 汇总），沿用 N/预算披露纪律；**未跑出显著差异就写“未证实”**，不得复用旧结论 |

## C.5 “重写不删除”的具体边界

1. **文件名/用例名保留下沉**：`tests/lfz/test_dump.lfz` 内容重写但文件名不变；`cases.json` 的 `syntax_single_semicolon` 保留（v2 仍是 `SyntaxError`，理由变为“未闭合”）；`coverage-matrix.md` 只改描述、不删行。
2. **一一映射**：旧文件里每一条 `;;` 断言，必须在新文件里有对应的 v2 断言；映射表写入 `docs/reports/v2-debug-scope-migration.md`（旧用例 → 新用例 → 证据）。
3. **负例升级不删除**：`single_semi` 保留；新增 `double_semi`、`semi_shared_line`、`semi_unclosed_block`。旧的“单 `;` 非法”语义不再成立，但用例仍以“SyntaxError”通过，不删。
4. **历史证据不动**：`docs/reports/conformance-*`、`docs/reports/T30-*`、`tests/evidence/*` 是 v1 的历史记录，不改写；迁移报告里统一加“v1 语义，已被 v2 取代”的说明。
5. **数量不下降**：默认 `lfz test` 的用例数只增不减；`cargo test` 同理（删掉的旧 `Dump` 测试必须有替代）。
6. **应用迁移**：`app/sortviz.lfz`、`examples/life.lfz`、`02_basics.lfz` 改成范围写法；若 sortviz 的 stdout 变化，必须同步其自检与证据，不能“改期望追绿”。

## C.6 验收标准（可勾选）

- [ ] ADR 已追加（A 语义、B 三项、优先级/作用域/类型/错误码各一条），spec 三件套 §31–§33 冻结。
- [ ] `grep -R ";;" src tests app examples` = 0；`docs/guide`、`docs/spec`、`docs/slides` 内 `;;` 与旧消息 “单独的 ';'” 为 0（`docs/reports/**` 历史报告除外）。
- [ ] 4 条非法形式（同行 `;`、`;;`、EOF 未闭合、块内未闭合）各有 unit + 黑盒证据，消息与 span 精确。
- [ ] A.5 的 7 个例子中至少 4 个有**逐字节** stdout 断言（含函数/块/循环/嵌套）。
- [ ] A1 透明性：同一程序加/删 `;` 行，除调试输出外 stdout/stderr/exit 逐字节一致；`if` 块内的范围声明不会落到外层（`binds_locals` 递归测试）。
- [ ] `--json`：stdout 恰一行 JSON，调试行在 stderr，顺序与 `print` 一致。
- [ ] REPL：未闭合 `;` 续行、EOF 报错、范围不跨 cell；`-e`/stdin 伪名正确。
- [ ] `check` 对含范围/switch/enum 的文件 exit 0 且零输出。
- [ ] 回归：`cargo test` 全绿、`lfz test` 全绿、扩展 runner 56、REPL 37、fmt 27、10 应用、订单 15/15。
- [ ] 性能：无范围时写路径零分配（证明）；R-304 全窗在 v2 候选上重跑，无超阈值回归。
- [ ] 文档/skill/PPT 更新并**实跑**验证；旧 `;;` 示例零残留（历史报告除外）。
- [ ] Agent 对照：新协议执行并如实记录（含“未证实”的可能）。

## C.7 规模与风险（粗估）

| 块 | 规模 | 主要风险 |
|---|---|---|
| A 调试范围 | L | 作用域语义（A1/A2）与“标签=绑定所在作用域”的不变量；块作用域省略分析要递归进范围；REPL probe；`Env.label` 改造 |
| B1 enum | M | 新值类型要过所有 `Value` 匹配分支；不可变性与字段访问错误 |
| B2 switch | M | 表达式层集成、NO_BRACE_LITERAL、`break` 静态规则、分支换行 |
| B3 kwargs | M | 插值 `:` 词法冲突（必改 §2.8）；`|>` 注入与命名冲突；内置拒绝 |
| 测试/文档/证据 | L | “重写不删除”的映射与逐字节断言；性能窗口必须独占 |

---

## 附录 1：本轮自查（读了什么、依据在哪）

| 依据 | 位置 |
|---|---|
| 旧 `;;` 语法与歧义 | `docs/spec/syntax.md` §2.3（156–170）、§5 A10–A13（413–416）、§7（583）、§9（650+）、§14（915–926）、§15 #3（938） |
| 旧 `;;` 语义 | `docs/spec/semantics.md` §3.6（15–31）、§3.7（35–58）、§8.1 消息表（249） |
| 旧契约 | `docs/spec/interface-contract.md` §10.5（108–121）、§10.6（126） |
| 旧实现 | `src/ast.rs` `StmtKind::Dump`（153–160）；`src/parser.rs`（578–583）；`src/evaluator.rs` `render_dump`（417–433）、`visible_entries`（884–935）、`Dump` 执行（1127–1137）；`src/lexer.rs`（651/694/953–956）；`src/env.rs` `ScopeDebug`（310–500） |
| 旧测试 | `tests/lfz/test_dump.lfz`；`tests/fixtures/single_semi.lfz`；`tests/cases.json:9`；`tests/coverage-matrix.md:336` |
| 既有拒绝项 | `.opencode/team/FEATURE-AUDIT.md` §4（try/catch、match、生成器、动态宽度等）、§5（字符串下标补钉） |
| 既有语言事实 | `let` 不可重绑定（semantics §4.5.2）、`attempt`（§18）、`for`/`if` 体作用域（evaluator `exec_for`/`exec_block`）、`==` 类型不同 → false（§4.5.9） |
| 关键冲突 | 插值 `:` 在 `INTERP` 深度 1 切格式说明符（syntax §2.8/A15/M6）→ 与 kwargs 冲突，B.5.4 给解法 |

## 附录 2：拍板结果（4 条，2026-12-04 均已采纳）

1. **范围作用域**：A1 非作用域（`;` 不改变程序）。
2. **早退打印**：穿出不打印。
3. **switch 无匹配**：`ValueError`。
4. **第一波范围**：`enum + switch + kwargs` 三项全做。

> 另外两点按推荐执行：调试值**沿用 §3.7**（顶层字符串不加引号）；`case`/`default` 用**上下文关键字**（保住 `s.default`）。

---

# 第四部分 D：双评审闭合表（v2.0.1）

> 输入：`core-dev/V2-SPEC-REVIEW.md`（B1 P0；B2–B5 P1）与 `runtime-dev/V2-SPEC-REVIEW.md`（P0-1；P1-1–P1-8；P2-1–P2-18）。逐项关闭；“有理由不做”单列。最终语义以 spec/v2-contract 为准。

## D.1 P0（必须关闭）

| 编号 | 问题 | 修订位置 | 最终语义 / 测试 |
|---|---|---|---|
| B1 / P0-1 | 管道 + 命名实参 AST 无注入位，绑定算法漏管道步骤 | syntax §33.1/§33.2/§33.4；semantics §33；interface §33.1；V2 §7.1/§7.2；ADR 11:48 | `CallNamed.pipe: Option<PipeInjection>`，`LastParam(Box<Expr>)`；无 `_` 注入**最后形参**，有 `_` parser 替换到占位位置；`x |> f(a:1)` → 末参；冲突 `PipeArgConflict`；占位撞命名 `DuplicateParam`；零参/缺参 `ArgCount`；内置追加；求值序 callee→位置→pipe→命名。T30 |

## D.2 P1（关闭或明确不做）

| 编号 | 问题 | 修订位置 | 最终语义 / 测试 |
|---|---|---|---|
| P1-1 | Env 只有 mutable，无法实现只记数据变量/枚举重绑定 | interface §10.5/§31.2；V2 §4.1/§4.3；semantics §31.9；ADR | `BindingKind` 九种；mutable 派生；写日志只记 Let/Var/Param/For；Enum→EnumRebind、Import→ImportRebind、Let→旧消息；`CapturedVar{kind,home_label}`。T31 |
| P1-2 | label `format!` 与每次调用 Barrier 威胁 R-304 | V2 §4.1/§4.2/§4.6；semantics §31.3/§31.9 | label 预计算 `Arc<str>`、热路径只 clone；`debug` 栈空时不压 Barrier；T25/T36 |
| P1-3 | struct 默认值延迟求值破坏静态范围 | semantics §3.6 #13、§31.10；V2 §4.2；interface §31.3 | 默认值求值压 Barrier；外层范围不记；默认值内自开范围照常。T32 |
| P1-4 | modules/graph/check 未递归 DebugScope、缺 EnumDecl | V2 §9；interface §31.5；semantics §31.10；syntax §31.2 #6 | 递归 `body`、收 `EnumDecl`；`export` 可见顶层范围声明；import 冲突递归；顶层范围算普通语句。T33 |
| P1-5 | DebugScope 自身多扣 1 步 | semantics §3.6 #12；V2 §3.3/§4.6 | `exec_stmt` 对 `DebugScope` 跳过 `poll`；打印不扣步。T36 |
| P1-6 | REPL file 为 `<repl:N>` | syntax §31.5；V2 §4.3 | 统一 `<repl>`。T13 |
| P1-7 | 导入枚举直接 `case m.E.M` 不可兑现 | syntax §32.3；semantics §32；V2 §5.2 | 不能；先 `let E = m.E` 再 `case E.M`（文法不扩）。T20/T21 |
| P1-8 | `self:` 词法上是 SyntaxError | syntax §33.1/§33.4；semantics §8.1/§33；V2 §7.1/§7.2 | `SyntaxError: 'self' 不能作为命名实参名`。T23 |
| B2 | `;` 独占行判定归属/错误优先级 | syntax §31.1/§31.4；V2 §3.1/§3.2 | lexer 计算 `semi_alone`（注释按空白）；同行错误优先；终结检查特判 `Semi`。T35 |
| B3 | DebugScope/Switch 未进 AST 深度 | syntax §3.8/§3.9；V2 §9 | `check_ast_depth` 纳入 `DebugScope.body`、`Switch` 臂/default；10000/10001。T34 |
| B4 | 顶层 DebugScope 声明与 export 双写 | V2 §9；interface §31.5 | modules 与 graph/check **成对递归**；顶层范围声明对 export/import 冲突透明。T33 |
| B5 | 顶层 `;` 与 import 顺序 | syntax §31.2 #6；V2 I2 | 顶层范围算普通语句；位于 import 前 → `ImportOrder`（I2 例外）。T33 |

## D.3 必须钉死的次要项（P2）

| 编号 | 问题 | 修订位置 | 结论 |
|---|---|---|---|
| C2 | `break`/`continue` 在 fn/lambda 边界不重置 | syntax A31/§32.5；semantics §32；V2 §6.3 | 函数/lambda/方法体是目标屏障；其内 `break`/`continue` 不能指向外层循环 |
| C5 | `{names}` 分隔符/匿名名 | syntax §33.4；semantics §8.1；V2 §8 | `、` 分隔、按声明序；匿名 `<fn>` |
| C6 | I2 与 enum/import 位置冲突 | V2 I2 | 明确例外：enum 只直接位于 Program；顶层范围算普通语句 |
| C7/C8/C9 | 迁移清单/grep 矛盾/`;;` 快照≠日志 | V2 §11/§12；本文件 C.5 | 重写而非替换；`tests/**` 与 `#[cfg(test)]` 允许 `;;` 负例；非测试源为 0；sortviz 重跑基线 |
| C10 | §4.1 行内示例违反独占行 | V2 §4.1 | 改为多行说明（`if c {` 换行 `;` 换行 `let t = 1` 换行 `;` 换行 `}`） |
| C11 | 插值 `:` 深度表述不一致 | syntax §2.8/A15/A33；V2 §2/§7.3 | 统一“花括号 depth==1 且括号/方括号深度 0” |
| C12 | §3.3 漏 enum/case 块位置 | syntax §3.3 | 补 `enum` 成员表、`case`/`default` 体块 |
| C13 | case 换行/错误/负 i64::MIN | syntax §32.4/§32.5 | `{` 前允许换行；`case` 与常量同行；`-i64::MIN` 复用特判 |
| C14 | CaseValue 无 span | interface §32.1；V2 §6.1 | `CaseValue { kind, span }` |
| C15 | enum 与 let 重声明 | syntax §32.3；semantics §32 | 可被同层后声明遮蔽；仅对 enum 绑定赋值报 `EnumRebind` |
| C16 | switch 后换行 | syntax §32.4 | `switch <expr>` 与 `{` 之间允许换行（§3.5） |
| C17 | FieldEnum 穷尽 match | V2 §9；interface §10.4 | 显式跨 owner 接缝；三处 match 同步 |
| P2-1 | ValueMsg 存 Value 破坏 Eq | interface §10.4；V2 §8 | 存渲染 `String`，模板不变 |
| P2-2 | switch 重复检查 O(n²) | V2 §6.2；semantics §32 | HashSet，平均 O(k) |
| P2-3 | import 根容器写入 | V2 §4.3 | 不记（kind=Import） |
| P2-4 | `E.M += 1` 错误顺序 | syntax §32.3；V2 §5.2 | 先按既有运算/类型检查；写回时 `EnumMemberImmutable` |
| P2-5 | 形参重名 | syntax §33.4；semantics §8.1 | 解析期 `参数名重复：'{name}'` |
| P2-6 | `NamedArgArity.m`/missing 顺序 | interface §10.4；V2 §7.2/§8 | `m`=位置+管道+命名；missing 按声明序 |
| P2-7 | `E[非 string]` | syntax §32.3；semantics §32 | TypeError，沿用 `运算符 '[]' 不支持 {t} 与 string` |
| P2-8 | `jsonStringify(E)` 文案 | V2 §5.2 | 沿用既有“不可序列化”文案（有理由不做专用消息） |
| P2-10 | ScopeDebug 退役波及 Closure.def_scope 等 | V2 §9 | 单列机械任务；Closure.def_scope 置空/删除 |
| P2-11 | 弹栈顺序 | V2 §4.2 | 显式“push→执行→无条件 pop→处理 Result” |
| P2-12 | write_dump 改名 | V2 §9 | `write_debug`，复用 stdout→stderr |
| P2-13 | legacy eval 无 SourceMap | V2 §4.3 | 回退 `<command>` |
| P2-14 | REPL enum 重定义 | syntax §32.3 | 与 let 一致：后绑定遮蔽 |
| P2-15 | 空 switch | syntax §32.4；V2 §6.2 | 合法；无匹配无 default → ValueError |
| P2-16 | 错误类计数 12 vs 13 | V2 I7/§12；ADR 11:25 修正 | 不新增（现 13 具体类，含 ExecutionLimitError） |
| P2-17 | `case E.M` 基名未定义 | V2 §6.2；semantics §8.1 | 未定义 → NameError；非 enum → CaseBaseNotEnum |
| P2-18 | switch 标签不扣步/深度 | V2 §6.2；syntax §3.8/§3.9 | 标签只查 enum、不扣步；AST 深度纳入臂/default |

## D.4 有理由不做（已记录）

| 项 | 理由 |
|---|---|
| `case m.E.M` 三级别名文法 | 需要命名空间/枚举解析扩展；`let E = m.E` 已覆盖，零文法风险 |
| `jsonStringify(E)` 专用消息 | 沿用既有不可序列化文案，避免动旧文案与测试 |
| `E[非 string]` 专用文案 | 沿用既有 `[]` 文案，避免新增消息面 |
| `CaseValue` 基名/成员两段 span | 整标签 span 足够定位；两段 span 只增加 AST 体积 |
| `default` 关键字 span（P2-9） | 运行期不对 `default` 报错（parser 已保证位置/唯一/最后）；不增 `default_span` |

## D.5 最终规范补钉（12:00，core/runtime 定向确认）

| 项 | 修订位置 | 最终语义 |
|---|---|---|
| label 载体 | syntax §31.5；semantics §31.9；interface §10.5/§31.2/§31.3；V2 §4.1/§4.6；ADR 12:00 | `Block.label`/`Env.label`/`CapturedVar.home_label`/`top` 统一 **`Arc<str>`**；Arc clone 原子、`Program: Sync`、`top` static；语义不变、热路径不 `format!`。日志键 `(file: Rc<str>, label: Arc<str>, name: Rc<str>)` |
| AST 深度 | syntax §3.9；V2 §9 | `DepthNode`/`check_ast_depth` 补 `CallNamed.args`/`named[].value`/`pipe`（除 `DebugScope.body`、`Switch` 臂/default 外） |
| 图校验 | V2 §9；interface §31.5；ADR | `validate_execution_graph` 递归 `DebugScope.body` 并收 `EnumDecl`（R7），与 `modules.local` 成对 |
| for/默认值 scope | interface §31.2；V2 §4.1/§4.2；semantics §31.9 | `for` 每轮 `child_labeled(body_block.label)`；struct 默认值临时 scope 取所在 env 标签（globals→`top`） |
| `Block.label` | V2 §9；interface §31.2 | AST 增只读 `Block.label: Arc<str>` |
| grep 口径 | V2 §11/§12 | `docs/spec` 与 `docs/guide/errors.md` 不列零命中；源码注释旧 `;;` 清理；补 formatter/cli/py/life/sortviz/02_basics/test_dump；sortviz 重跑 |
| `case m.E` | syntax §32.3；V2 §5.2 | 三段 `m.E.M` → 解析期 `CaseValueNotConst`；两段 `m.E` → 运行期 `CaseBaseNotEnum`；先 `let E=m.E` 再 `case E.M` |
| 重复 case span | V2 §6.2；interface §32.1 | 报**后出现者** `CaseValue.span` |
| 空 switch | syntax §32.4；V2 §6.2 | 合法；无 default → 必 `ValueError` |
| HashSet 键 | V2 §6.2 | 带 int/bool/nil/string 类型 tag，平均 O(k) |
| `self:` / named `_` | syntax §33.4；semantics §8.1；V2 §8 | `self:` → `'self' 不能作为命名实参名`；named value 的 `_` → `占位符 '_' 不能作为命名实参的值` |
| `ArgCount.m` / Self / piped | V2 §7.2；semantics §33；interface §31.2 | `m` 只数位置实参；`BindingKind::Self` 不占 Env 槽；`CallNamed.piped = pipe.is_some() || 旧 span 启发式` |
