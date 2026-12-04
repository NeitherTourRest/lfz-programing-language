# LFZ v2.0.0 实施契约（V2-contract）

> **性质**：本文件是 [interface-contract.md](./interface-contract.md) 的**组成部分**，与 `syntax.md` §31–§33、`semantics.md` §3.6/§31–§33 共同构成 **v2.0.0 冻结**。它是 core-dev / runtime-dev 的实施依据，**不是提案**；任何偏离须先追加 ADR 再改 spec。
> **范围**：只增加三项能力（调试范围 `; … ;`、`enum`/`switch`、命名实参），并删除 v1 的 `;;`。**不改**旧值模型、**不新增错误类**（现 13 个具体类，含 `ExecutionLimitError`）、旧测试与 R304 门槛。
> **状态**：2026-12-04 冻结；实现与证据尚未产生。

---

## 1. 冻结清单与不变量

| # | 不变量 | 说明 |
|---|---|---|
| I1 | `;` **只**作调试范围开关 | 文法中只有 `debug_scope` 含 `;`；无语句分隔符、无空语句、无 `for(;;)` |
| I2 | 调试范围**不创建作用域** | 加/删 `;` 不改变名字解析/生命周期/捕获/程序结果；唯一差异是 stdout 日志。**已知例外**：`enum` 只能直接位于 Program、顶层 `DebugScope` 算普通语句（位于 import 前会使后续 import 报 `ImportOrder`） |
| I3 | 只打印**数据变量** | `let`/`var`/解构、裸名重绑定、复合赋值、容器写入（根名）；排除 `fn`/`struct`/`enum` 名、`import` 别名、形参、`for` 变量 |
| I4 | 只追踪**静态范围** | 范围体内、非函数/闭包/方法体的写入；跨函数/闭包修改不记账 |
| I5 | 早退/错误**不打印** | 闭合 `;` 未执行即不输出；控制流/错误语义不变 |
| I6 | 范围语句的值 = **块值** | 不因插入 `;` 改变函数隐式返回 |
| I7 | **不新增错误类** | 现为 13 个具体类（含 `ExecutionLimitError`）；`FieldEnum` 归 `FieldError`；`--json` 集合不变 |
| I8 | 版本 **v2.0.0** | 破坏性：删 `;;`/`Dump`；`;` 重定义；`switch`/`enum` 保留字；`ScopeDebug` 退役 |

---

## 2. v2 文法增量（ISO EBNF）

```ebnf
statement      = decl_stmt | assign_stmt | fn_decl | struct_decl | enum_decl
               | while_stmt | for_stmt
               | return_stmt | break_stmt | continue_stmt
               | debug_scope | expr_stmt ;

debug_scope    = ";" , { NEWLINE | statement } , ";" ;

enum_decl      = "enum" , IDENT , "{" , [ enum_member_list ] , "}" ;
enum_member_list = enum_member , { "," , enum_member } , [ "," ] ;
enum_member    = IDENT , [ "=" , STRING ] ;

unary          = ( "-" | "!" ) , unary | postfix | if_expr | switch_expr | lambda ;
switch_expr    = "switch" , expression , "{" , { NEWLINE | case_arm }
               , [ default_arm , { NEWLINE } ] , "}" ;
case_arm       = "case" , case_const , block ;
default_arm    = "default" , block ;
case_const     = ( [ "-" ] , INT ) | STRING | "true" | "false" | "nil"
               | IDENT "." IDENT ;

call           = "(" , [ call_args ] , ")" ;
call_args      = [ positional , { "," , positional } , [ "," ] ]
               , [ named , { "," , named } , [ "," ] ] ;
positional     = expression ;
named          = IDENT , ":" , expression ;
```

**与 §7 的关系**：`args` 仍只服务 `array_lit`（`[ … ]` 不收命名实参）；`call` 改用 `call_args`。`dump_stmt` 已删除。

**词法增量**：

- 无 `;;` 记号；`;` 是单字符 `SEMI`。
- `switch` / `enum` 是保留字；`case` / `default` 是上下文关键字（仅分支位）。
- `_` 只能作**位置实参**（且只在管道 RHS）；`named` 的 value 不允许 `_`。
- `INTERP` 内维护 `(`/`[` 深度；只有**花括号 depth == 1 且括号/方括号深度 0** 的 `:` 触发 `FORMAT_SPEC`（保留既有 `"${{x: 1}}"`）。

---

## 3. 调试范围：解析与 AST

### 3.1 独占逻辑行（逐字符判定）

一个 `;` 合法当且仅当：

1. 它所在**物理行**（`;` 不跨行）中，把行注释 `// …` 与**闭合块注释**按空白计（§2.5）后，非空白内容**恰为**该 `;`；且
2. 它不是字符串内容。

文件最后一个 `;` 允许无行尾换行。否则 `SyntaxError`。

**判定归属（v2.0.1）**：**lexer** 在发射 `Semi` 时计算 `Token.semi_alone`（它拥有源码与注释信息；块注释按空白、未闭合块注释先报 `UnterminatedBlockComment`）。parser **只消费**该标志，不按 token 邻接推断。`; // note` 合法；`; x`、`; /*x*/ let` 非法；`; /*x*/` 合法（注释按空白）。

### 3.2 配对与嵌套

- 解析器在**每个语句序列**（Program 顶层或 block `{}`）内维护“当前是否在某个开放范围中”。
- 语句位遇 `;`：若当前序列没有开放范围 → **开启**，递归解析语句直到同层再遇 `;`；若已有开放范围 → 该 `;` 是**闭合**（由开启方消费）。
- 因此同层两个 `;`（两行）= 一个空范围，不是嵌套。
- 嵌套只能经内层块（`if`/`while`/`for`/`fn`/`switch` 分支体）。
- 在开放范围内遇到 `}` 或 EOF → `UnclosedDebugScope`（span = 开启 `;`）。
- 同一行紧跟（列 +1）的第二个 `;` → `LegacyDoubleSemi`；其它同行情形 → `DebugSemiNotAlone`。**同行判定优先于一切位置错误**。
- **语句终结检查特判**：`parse_stmt_seq` 在语句结束后遇 `Semi`，必须先走 `semi_alone` 判定——`let x = 1 ;` → `DebugSemiNotAlone`，`x = 1;;` → `LegacyDoubleSemi`；**不得**报 `语句之间必须有换行`。

### 3.3 AST

```rust
// 删除 StmtKind::Dump { scope: ScopeId }
StmtKind::DebugScope { body: Vec<Stmt>, close_span: Span }
```

- `Stmt.span` = 开启 `;`；`close_span` = 闭合 `;`。
- **无作用域节点**；`body` 的声明落在当前作用域（A1）。
- 求值：顺序执行 `body`；`Flow::Value(v)` → 打印日志并返回 `v`；`Return`/`Break`/`Continue` → 不打印，原样返回；`Err` → 不打印，原样返回。
- 步数：只按 `body` 内实际节点计；`DebugScope` 本身**不额外扣步**——`exec_stmt` 对 `DebugScope` 跳过自身 `poll`，打印（含 stdout 写）不扣步。

---

## 4. 调试范围：求值、标签、日志、输出

### 4.1 作用域标签 ABI

```rust
// AST（core）
Block.label: Arc<str>;                            // "block L:C"；parser 预计算
// runtime Env
label: Arc<str>;                                  // 只读；预计算，不在热路径 format!
fn child_labeled(&self, label: Arc<str>) -> Rc<RefCell<Env>>;
```

- **预计算（v2.0.1）**：`block L:C` 在 parser 生成 `Block.label`；`fn 名`/`fn <anonymous>` 在 Closure/UserFn 创建时缓存；`top` 用静态 `Arc<str>`。运行期只 `Arc::clone`（原子计数，不分配），**不得**在 `exec_block`/`exec_for`/`call_user` 热路径 `format!`（R-304/T25 门槛）。`Arc` 使 `Block`/`Program` 保持 `Sync`；语义不变。
- **`for` 迭代 env**：每轮 `child_labeled(body_block.label)`，不得复用上一轮标签或 `top`。
- **struct 默认值临时 scope**：取所在 env 的标签（globals → `top`），并在默认值求值期间压 Barrier（§4.2）。
- **BindingKind（v2.0.1）**：`Env` 名字槽为 `(name, slot, kind)`，`kind ∈ {Let,Var,Param,For,Fn,Struct,Enum,Import,Self}`；`mutable` 由 kind 派生（Let/Enum/Import 不可变，其余可变）；`local_binding` 返回 kind。写日志按 kind 过滤：Let/Var/Param/For 记；Fn/Struct/Enum/Import/Self 不记。`Enum` 重绑定 → `EnumRebind`，`Import` → `ImportRebind`，`Let` → 旧 let 消息。`CapturedVar` 携带 `kind` 与 `home_label: Arc<str>`。**`BindingKind::Self` 不占 Env 槽**（`self` 是方法帧隐式绑定）。

| 作用域 | 标签 |
|---|---|
| Program/模块顶层、REPL 根、`-e`/stdin 顶层 | `top` |
| 命名函数体（含 struct 方法） | `fn <名字>` |
| 匿名 `fn(...)` / lambda 体 | `fn <anonymous>` |
| `if`/`else`/`while`/`for` 体块 | `block L:C`（`{` 的 1-based 行:列，Unicode 标量） |
| `switch` 分支体块 | `block L:C`（同上） |
| 调试范围体的声明 | **继承包围作用域标签**（范围不建作用域） |

> **捕获变量**：写入闭包捕获的变量时，标签必须是该变量的**home 作用域**标签，不是闭包自身标签。实现须能从捕获项取到 home 标签（例如 `CapturedVar` 增加 `home_label: Arc<str>`，捕获时从所属 `Env` 读取）；不得用闭包标签冒充。

> **实现前提**：既有“块是否创建子作用域”的分析（`exec_while`/`exec_for` 的 `binds_locals` 一类）必须**递归进 `DebugScope.body`**；否则下面这种写法会把 `t` 定义到外层，违反 I2（注意 `;` 必须独占行）：
>
> ```lfz
> if c {
>     ;
>     let t = 1
>     ;
> }
> ```

### 4.2 追踪栈（屏障模型）

```rust
enum DebugEntry { Region(Rc<RefCell<Journal>>), Barrier }
type DebugKey = (Rc<str>, Arc<str>, Rc<str>);      // file, label, name
struct Journal { order: Vec<DebugKey>, map: HashMap<DebugKey, Value> }
```

- `Interp` 持有 `debug: Vec<DebugEntry>`。
- 进入 `DebugScope`：`push(Region(journal))`。
- 进入任意 `fn`/lambda/方法体：**仅当 `debug` 栈非空时** `push(Barrier)`；退出（正常/早退/错误）`pop`。空栈跳过等价（没有 Region 需要保护），保热路径。
- **struct 模板默认值求值**：`push(Barrier)`；临时 scope 取**所在 env 的标签**（globals → `top`）；默认值内自开的 `Region` 照常记账；默认值内写入不进外层范围。
- 写入时：从栈顶向下找**最近 `Region`**；若先遇到 `Barrier` 或栈空 → **不记账**。
- 闭合 `DebugScope`：弹出自己的 `Region`；仅当结果为 `Flow::Value` 时按 `order` 打印。
- **所有退出路径**（正常、`Return`/`Break`/`Continue`、`Err`，含 Rust `?` 早退）都必须弹出本帧压入的 `Region`/`Barrier`；建议用 RAII guard 或统一收尾，禁止因错误路径残留屏障导致后续写入错记。
- 嵌套范围：内层 `Region` 在栈顶，外层自然收不到内层写入。

> 该模型精确实现“静态范围”：任何跨函数/闭包/方法的写入都在屏障之后，不会记到调用者的范围。

### 4.3 记账判定（实现钩子位置）

| 语句 | 记录 | 记什么 |
|---|---|---|
| `let x = e` / `var x = e` | ✅ | `x`，值 = 新绑定值 |
| 记录解构 `let {a: int, b: int} = e` | ✅ | 每个绑定名（书写序）；失败不记 |
| `x = e` / `x += e` … | ✅ | `x`，值 = 写入后的值 |
| 形参 / `for` 变量的**显式赋值**（`p = e` / `p += e`） | ✅ | `p`，标签 = 该名字绑定所在作用域 |
| `a[i] = e` / `s.k = e` / `s["k"] = e` / 复合 | ✅ | **根名** `a`/`s`，值 = 根容器（引用） |
| `fn` / `struct` / `enum` 声明 | ❌ | — |
| `import` 别名 | ❌ | — |
| `import` 别名为根的容器写入（`m.x = 1`） | ❌ | — |
| 形参绑定 / `for` 变量绑定（**绑定事件**） | ❌ | — |
| `self`（方法接收者）的字段写入/重绑定 | ❌ | — |
| 只读访问 / 内置内部状态 | ❌ | — |

- `file` = 该写入语句所在**活动模块**源文件的 basename；`-e`/stdin/REPL 用伪名。
- `label` = 被写绑定所在 `Env` 的 `label`（不是写入点所在块）。
- **形参 / `for` 变量 / `self` 的边界（规范性）**：形参与 `for` 变量**只绑定 → 不打印**；范围内用赋值/复合赋值**显式改写**它们，或以其为根的容器写入 → **打印**（标签取绑定所在作用域）；`self` **永久排除**，`self.x = e` 与 `self` 重绑定都不打印。
- 同一 `DebugKey`：原位更新值；`order` 只记首次。
- 容器值按引用保存；闭合时渲染当前内容（外部修改可见，但不新增行）。

### 4.4 输出格式（字节级）

```
<file> "." "(" <label> ")" "." <name> ": " <value> "\n"
```

- 分隔符：ASCII `.`、`(`、`)`、**`": "`（U+003A U+0020）**。
- `<value>` = `Value::to_string()`（[semantics.md](./semantics.md) §3.7），与 `print` 完全一致。
- 空日志 → `""`（零行）。
- 每项一行；无表头/表尾；顺序 = `order`。
- 通道：与 `print` 相同（stdout；`--json` 下 stderr）。写失败 → `LfzError::Io`，span = `close_span`。

```rust
pub fn render_debug(entries: &[(Rc<str>, Arc<str>, Rc<str>, Value)]) -> String;
```

### 4.5 控制流、错误、入口

| 情形 | 行为 |
|---|---|
| 正常闭合 | 打印 |
| `return`/`break`/`continue` 直接穿出 | 不打印；流原样 |
| 运行时错误 | 不打印；错误原样（类/消息/span/traceback 不变） |
| 范围内调用函数里的 `return` | 只返回该函数；范围继续 |
| 打印失败 | `IOError`，span = 闭合 `;` |
| `--json` | 调试行 → stderr；stdout 仍单行 JSON |
| `check` | 零输出、不求值 |
| REPL | 未闭合 `;` → `probe_repl_input` 返回 `Incomplete`；不能跨 cell；EOF 未闭合 → `SyntaxError` |
| `-e` / stdin | 整段为一个程序；未闭合 → `SyntaxError`；伪名 `<command>` / `<stdin>` |

### 4.6 性能

- **无活动范围**：写入路径只做一次“栈空/屏障”判断；**零分配**。
- **标签**：`block L:C`/`fn 名`/`fn <anonymous>` 预计算为 `Arc<str>`，`top` 为静态常量；作用域创建只 clone，**不 `format!`**。
- **屏障**：`debug` 栈空时不压/不弹 Barrier；只有 Region 活跃时才付 push/pop。
- **步数**：`DebugScope` 自身不 `poll`，打印不扣步（A1 透明）。
- **有范围**：每次写入一次键查找 + 一次值 clone；日志项数 = 不同 `(file,label,name)` 数；闭合 O(k) 渲染；`file` 在 Region 创建时固定。
- 不在 `fn` 体内记账 → 热点函数调用无额外记账成本。
- 验收：T25 微基准覆盖空/有范围热循环、递归、`for`/`while`、`map` 回调；R-304 全窗在 v2 候选上重跑。

---

## 5. `enum`

### 5.1 解析与 AST

- 只允许 Program / 模块顶层（**直接位于 Program 语句序列**；含 REPL cell 顶层；不在块或调试范围内）；否则 `EnumTopLevelOnly`。
- 成员值必须是**非插值** `STRING`；省略 = 成员名原文。
- 成员名唯一、值唯一（解析期，比较原始字符串）。
- `enum E { }` 合法。

```rust
StmtKind::EnumDecl(EnumDecl)
struct EnumDecl { name: String, name_span: Span, members: Vec<EnumMember>, span: Span }
struct EnumMember { name: String, name_span: Span, value: String, value_span: Span }
```

### 5.2 值

```rust
Value::EnumNs(Rc<EnumDef>)
struct EnumDef { name: Rc<str>, members: Vec<(Rc<str>, Rc<str>)> } // 声明序
```

| 操作 | 结果 |
|---|---|
| `type(E)` | `"enum"` |
| `str(E)` / `print(E)` | `<enum E>` |
| `E.M` / `E["M"]` | 成员字符串；缺失 → `FieldError: 枚举 'E' 没有成员 'M'` |
| `len(E)` | 成员数 |
| `has("M", E)` | 成员名是否存在 |
| `E == E` | true（同一性）；与其它类型 → false |
| `E = …` | `TypeError: 不能重新赋值枚举 'E'` |
| `E.M = …` | `TypeError: 枚举 'E' 的成员不可修改` |
| `for x in E` / `keys(E)` / `values(E)` / `entries(E)` / `del(k, E)` | 不支持（按既有类型错误） |
| `jsonStringify(E)` | 不支持：按既有“不可序列化值”规则报错（与 `function` 同档，类/消息沿现有实现） |
| `jsonStringify(E.M)` | 正常（成员是 string） |

- 成员值是普通 `string`：`E.M == "paid"`、可拼接、可进 CSV/JSON。
- 枚举绑定不可变，与 `let` 同级；enum 名是普通模块级绑定，可被同层 `let`/`fn`/`struct` 后声明遮蔽。
- **导入的枚举**：`case m.E.M`（三段）→ 解析期 `CaseValueNotConst`（`case 值必须是常量`，文法只到 `IDENT.IDENT`）；`case m.E`（两段，基名是命名空间 struct）→ 运行期 `CaseBaseNotEnum`。正确写法：先 `let E = m.E`，再 `case E.M`。
- `E[非 string]` → `TypeError`（沿用 `运算符 '[]' 不支持 {t} 与 string`）。

### 5.3 互操作示例

```lfz
#42
enum OrderStatus {
    Paid = "paid",
    Cancelled = "cancelled",
}
let rows = csvRead("orders.csv")
let paid = rows |> filter((r) => r.status == OrderStatus.Paid)
print(len(paid))
```

---

## 6. `switch`

### 6.1 AST

```rust
ExprKind::Switch { scrutinee: Box<Expr>, arms: Vec<SwitchArm>, default: Option<Block> }
struct SwitchArm { value: CaseValue, body: Block, span: Span }
struct CaseValue { kind: CaseValueKind, span: Span }
enum CaseValueKind { Int(i64), Str(String), Bool(bool), Nil, EnumMember { enum_name: String, member: String } }
```

- `CaseValue.span` = 整个标签首字符（错误定位）；`SwitchArm.span` = `case` 关键字。

- `Switch` 位于 `unary` 层；可作语句/右值/尾表达式；不可作后缀基。
- 分支体是块，各自作用域（同 `if` 的块规则；`binds_locals` 递归进 `DebugScope`）。
- `default` 已保证最后/至多一个。

### 6.2 求值顺序（写死）

1. 求 `scrutinee` 一次。
2. 类型检查：`int`/`string`/`bool`/`nil`；否则 `TypeError`（`SwitchScrutineeNotScalar`）。
3. 按源码序求每个 `case` 值（**只做 enum 查名，不执行用户代码、不扣步**）：
   - 字面量 → 直接得到值；
   - `EnumMember` → 解析基名：未定义 → `NameError`；不是 enum → `TypeError`（`CaseBaseNotEnum`）；成员缺失 → `FieldError`；span 用 `CaseValue.span`。
4. 重复检查（`HashSet<(tag, payload)>`，tag ∈ int/bool/nil/string，平均 **O(k)**）：任意两个标签相等 → `ValueError`（`DuplicateCaseValue`，span = **后出现者**的 `CaseValue.span`）。
5. 首匹配执行；无贯穿。
6. 无匹配：`default` → 执行；否则 `ValueError`（`SwitchNoMatch`，值已渲染为 `String`）。
7. `switch x { }`（零分支）合法：无匹配且无 `default` → `ValueError`。

> 第 3/4 步失败时**不执行任何分支**；标签求值无用户代码、无副作用。

### 6.3 控制流

| 构造 | 规则 |
|---|---|
| `break`（无任何外层循环） | 既有 `SyntaxError`：`'{kw}' 只能出现在循环体内` |
| `break`（到最近循环的路径先遇 `switch`） | 解析期 `SwitchBreakInArm`：`switch 不会贯穿，不需要 break` |
| `break`/`continue`（在函数/lambda/方法体内） | 函数体是**目标屏障**：不能指向外层循环，报既有 `'{kw}' 只能出现在循环体内` |
| `continue` | 仍指向最近循环；合法 |
| `return` | 正常穿出 |
| 分支体内自建循环的 `break`/`continue` | 合法，指向该内层循环 |

### 6.4 例子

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
print(f("a"))      // 1
print(f("z"))      // 0
```

---

## 7. 命名实参

### 7.1 AST 与解析

```rust
ExprKind::Call { callee: Box<Expr>, args: Vec<Expr> }                    // 无命名时保持
ExprKind::CallNamed { callee: Box<Expr>, args: Vec<Expr>, named: Vec<NamedArg>, pipe: Option<PipeInjection> }
struct NamedArg { name: String, name_span: Span, value: Expr }
enum PipeInjection { LastParam(Box<Expr>) }                              // v2.0.1
```

- 位置实参全部在前；命名后出现位置 → `NamedAfterPositional`。
- 同一调用 `named` 名重复 → `DuplicateNamedArg`；形参重名 → `DuplicateParamName`；`self:` → `SelfNamedArg`。
- `array_lit` 不收 `name: value`；`{ name: value }` 仍是 struct 字面量；`_` 只能作位置实参。
- **管道脱糖（v2.0.1）**：有 `_` → parser 把左值替换到占位位置（`pipe=None`）；无 `_` → `pipe=Some(LastParam(x))`。`replace_placeholder` 必须递归 `CallNamed.args`/`named[].value`（named 值中的 `_` 已由 parser 拒绝）。

### 7.2 绑定算法（v2.0.1 写死）

```
eval(callee) -> v
eval(显式位置 args 左->右)
eval(pipe 表达式)                       // 有 _ 时已在 args 中，随其位置求值
eval(named 值 左->右)
if v is 内置:  若 named 非空 -> BuiltinNoNamedArgs；否则按 v1 追加 pipe 到位置实参
elif v is 用户函数/lambda/方法:
    n = 形参数
    binding[0..args.len()] = args
    for na in named:
        idx = 形参名下标(na.name) 或 UnknownNamedArg
        if binding[idx] 已绑定 -> DuplicateParam
        binding[idx] = na.value
    if pipe is Some(LastParam(x)):
        target = n-1
        if n == 0 -> ArgCount(期待 0, 得到 1)
        if binding[target] 已绑定（位置或命名） -> PipeArgConflict
        binding[target] = x
    if 仍有未绑定 -> NamedArgArity（m = args.len()+pipe?1:0+named.len()，missing 按声明序）
    调用
else -> 既有 NotCallable
```

- **绑定顺序 ≠ 求值顺序**：值按 callee → 位置 → pipe → 命名求值；绑定按位置 → 命名 → pipe。故命名占用末参时是 `PipeArgConflict`；`_`（位置）撞命名时是 `DuplicateParam`。
- 位置实参多于形参 → 既有 `ArgCount`，`m = args.len()`（**只数位置实参**，不把命名/管道计入）；在命名绑定之前判。
- **`piped` 判定**：`CallNamed` 为 `call.pipe.is_some() || 旧 span 启发式`；纯 `Call` 沿用 `Call.span != callee.span`。用于区分 `PipeRhsNotFunction` 与 `NotCallable`。
- **纯位置 `Call`（无命名实参）**：`desugar_pipe` 仍把左值追加到 `args`（v1）；对 data-last 的完整调用，追加位即最后形参；欠参报 `ArgCount`（与 `LastParam` 同为错误，仅 missing 名单可能不同）。`CallNamed` 才带 `pipe` 字段。
- 方法 `self` 隐式绑定、不计入 `n`；`self:` 是 `SyntaxError`（不是 TypeError）。
- `_` 与命名撞同一形参 → `DuplicateParam`（`_` 是显式位置实参，不是 pipe 目标冲突）。
- 缺参消息仅在有命名实参时带 `；缺少：{names}`（`、` 分隔，按声明序，匿名名 `<fn>`）；纯位置调用保持旧消息。
- 管道注入：注入目标是**最后一个形参**；已被显式给出 → `PipeArgConflict`。

### 7.3 插值词法

- `INTERP` 内维护 `(`/`[` 深度；只有**花括号 depth == 1 且括号/方括号深度 0** 的第一个 `:` 才是 `FORMAT_SPEC`（保留既有 `"${{x: 1}}"`）。
- `"${f(a: 1)}"` → 命名实参；`"${x:>5}"` → 格式；`"${f(a: 1):>5}"` → 对结果套格式。
- 该改动对既有程序零影响（旧代码里 depth==1、括号外的 `:` 只可能是格式分隔符）。

---

## 8. 错误模板总表（v2 新增；类名不变）

| 类 | 消息 |
|---|---|
| `SyntaxError` | `调试分号 ';' 必须独占一行` |
| `SyntaxError` | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` |
| `SyntaxError` | `调试范围未闭合：缺少配对的 ';'` |
| `SyntaxError` | `枚举声明只能出现在模块顶层` |
| `SyntaxError` | `枚举成员名重复：'{name}'` / `枚举成员值重复：'{value}'` / `枚举成员值必须是字符串字面量` |
| `SyntaxError` | `switch 的 default 必须位于最后且至多一个` / `switch 不会贯穿，不需要 break` / `case 值必须是常量` |
| `SyntaxError` | `命名实参必须写在位置实参之后` / `命名实参名重复：'{name}'` / `参数名重复：'{name}'` / `'self' 不能作为命名实参名` / `占位符 '_' 不能作为命名实参的值` |
| `TypeError` | `switch 的被匹配值必须是 int / string / bool / nil，得到 {t}` |
| `TypeError` | `case 值必须是字面量或枚举成员（'{name}' 不是枚举）` |
| `TypeError` | `枚举 '{enum}' 的成员不可修改` / `不能重新赋值枚举 '{name}'` / `不能重新赋值导入名 '{name}'` |
| `TypeError` | `运算符 '[]' 不支持 {t} 与 string`（enum 下标键非 string） |
| `TypeError` | `内置函数 {name} 不支持命名参数` / `函数 {func} 没有名为 '{arg}' 的参数` / `参数 '{name}' 被重复指定` / `管道注入的参数 '{name}' 已被显式指定` |
| `TypeError` | `函数 {name} 期待 {n} 个参数，得到 {m}；缺少：{names}` |
| `ValueError` | `switch 没有匹配的 case，且缺少 default（值：{v}）` / `switch 的 case 值重复：{v}` |
| `FieldError` | `枚举 '{enum}' 没有成员 '{name}'` |

- **`ValueMsg` 只存渲染后的 `String`**（`Value` 未实现 `Eq`）：`{v}` 在构造错误时用 §3.7 渲染；模板不变。
- `{names}` 用 `、` 分隔、按形参声明序；匿名函数名 `<fn>`；`NamedArgArity.m` = 位置 + 管道 + 命名。

- `{v}`/`{t}` 分别用 §3.7 显示形式与 `type_name()`。
- 解析期错误无 `Traceback`；运行期错误沿 §8.2。
- 位置：调试错误用对应的 `;`/`close_span`；枚举用声明/成员 span；switch 用 `switch`/`case`/`default` 关键字 span；命名实参用 `name_span` 或调用点。

---

## 9. 消费者交接

| 消费者 | 必须做的事 |
|---|---|
| `parser` | `;` 配对/独占行；`enum` 顶层；`switch` 分支与 `default` 位置；`break` 跨 switch 与函数屏障；命名实参顺序/重复/`self:`；`INTERP` 括号深度；**`DepthNode`/`check_ast_depth` 覆盖 `DebugScope.body`、`CallNamed.args`/`named[].value`/`pipe`、`Switch.arms[].body`、`Switch.default`** |
| `ast` | 删 `Dump`；加 `DebugScope`/`EnumDecl`/`Switch`/`CallNamed`（或 `Call` 扩展）；**`Block.label: Arc<str>`（预计算）**；所有 `match` 穷尽 |
| `env` | 加 `label`；若退役 `ScopeDebugTable`/`NameInterner`，删除对应 API 与单测 |
| `evaluator` | 追踪栈/屏障（空栈不压）/日志/渲染；`DebugScope` 跳过自身 `poll`；BindingKind 过滤；enum 值操作；switch 求值；命名/管道绑定；默认值屏障 |
| `value` | `Value::EnumNs`、显示、`type_name`、字段/下标、不可变错误 |
| `builtins` | `len`/`has` enum；内置命名实参拒绝；调试写通道 |
| `modules`/`graph`/`check` | `modules.local` 递归 `DebugScope.body` 并收 `EnumDecl`；**runtime `validate_execution_graph` 同步递归 `DebugScope.body` 并收 `EnumDecl`**（R7，与 `modules.local` 成对，否则导出元数据无效）；顶层范围内的声明对 `export`/import 冲突**透明**（A1）；顶层范围本身是普通语句（import 之前即 `ImportOrder`）；`check` 不求值 |
| `error` | 删 `LoneSemicolon`；加 §10.4 全部变体（含 `FieldEnum`、`ImportRebind`、`DuplicateParamName`、`SelfNamedArg`）；`ValueMsg` 存 `String`；三条穷尽 match 同步 |
| `fmt` | token kind 同步；不重排 `;`/分支/实参 |
| `cli` | REPL probe 的未闭合 `;`；错误渲染类名不变 |

---

## 10. 测试矩阵（最低集合）

| # | 面 | 断言 |
|---|---|---|
| T1 | 顶层基本 | 例：`var total`→范围写→闭合输出一行；未写入名字不出现 |
| T2 | 空范围 | 零输出 |
| T3 | 函数 | 范围内声明 `var s` → `(fn clamp)`；闭合后可用；形参不出现 |
| T4 | 块 | `if` 体内范围声明 → `(block L:C)` 行列精确 |
| T5 | 循环 | `for` 变量不出现；累加器一行 |
| T6 | 遮蔽/嵌套 | 内层先打印；内层写入不进外层；同名两行不同标签 |
| T7 | 容器 | `rows[0].total = 5` → 根名 `rows`，闭合时内容 |
| T8 | 同键多次写 | 一行；位置首次、值最后 |
| T9 | 解构 | 多名字书写序；失败不记账 |
| T10 | 早退 | `return`/`break`/`continue` 穿出 → 零输出 |
| T11 | 错误 | 范围内 `1/0` → 零输出；错误类/span 不变 |
| T12 | 语法负例 | 同行 `;`、`;;`、EOF 未闭合、块内未闭合 → 四条消息与 span |
| T13 | 入口 | `-e`/stdin 伪名；REPL 续行/EOF/cell 边界 |
| T14 | 通道 | `--json` stdout 单行 JSON；调试行 stderr |
| T15 | check | 含范围/switch/enum 的文件 exit 0、零输出 |
| T16 | 模块 | 跨模块调用的写入 file 为活动模块 basename |
| T17 | 非数据变量 | `fn`/`struct`/`enum`/`import` 不出现；形参/`for` 变量**只绑定**时不出现 |
| T18 | 跨函数 | 范围内调“写全局”的函数 → 不出现；引用容器内容变化可见 |
| T19 | A1 透明 | 加/删 `;` 除日志外逐字节一致；`if` 块内范围声明不落外层 |
| T20 | enum | 默认值/显式值、重复名/值、缺失成员、不可变、`len`/`has`/显示/`==` |
| T21 | switch | 首匹配/无贯穿/`default` 最后/无匹配 ValueError/重复 case/非枚举基名/非标量 |
| T22 | switch break | 跨 switch `break` → SyntaxError；`continue` 合法；分支内循环 break 合法 |
| T23 | 命名实参 | 顺序无关；未知/重复/缺参/管道冲突；内置拒绝 |
| T24 | 插值 | `"${f(a: 1)}"` 合法；`"${x:>5}"` 不变 |
| T25 | 性能 | 无范围写路径零分配；范围内 O(k) |
| T26 | 形参：仅绑定 | `fn f(p) { ; … ; }` 中 `p` **不出现**（只绑定不打印） |
| T27 | 形参：范围内显式改写 | 范围内 `p = e` / `p += e` → **打印一行** `file.(fn f).p: 值`（按数据写入记账） |
| T28 | `for` 变量：绑定 vs 改写 | 仅绑定不出现；范围内 `x = e` / `x += e`（或 `x` 为根的容器写入）→ **打印** |
| T29 | `self` 永久排除 | `self.x = e` → **不打印**；`self` 不作为可记账名字（重绑定按既有语法/错误语义） |
| T30 | 管道 + 命名 | `1 |> f(a: 2)` 注入末参；`x |> f(_, a: 1)` → `DuplicateParam`；`x |> f(1)` 保持 v1；零参 → `ArgCount`；`x |> f(a: 1)` 中管道值求值在位置之后、命名之前 |
| T31 | BindingKind | `fn f` 声明后 `f = 2`（Fn 可变、合法）不打印；`var g = f; g = 2` → 打印 `file.(top).g: 2`（函数值变量仍是数据变量）；`E = 1` → `EnumRebind`；`import` 别名及其容器写入不打印 |
| T32 | 默认值屏障 | struct 默认值内写外层变量 → 零日志；默认值内自开 `; … ;` → 正常打印 |
| T33 | 模块递归 | `; let x = 1 ; export x` 成功；`export E` 成功；范围内声明参与 import 冲突；顶层 `;` 在 import 前 → `ImportOrder` |
| T34 | AST 深度 | `DebugScope.body` / `switch` 臂内长链：10000 合法、10001 `SyntaxError`；解析嵌套 1001 同 |
| T35 | `;` 行终结 | `let x = 1 ;` → 独占行消息；`x = 1;;` → 迁移消息；`; /*x*/` 合法；`f(a; b)` → 独占行（非“意外记号”） |
| T36 | 步数/性能 | 加/删 `;` 不改变 `ExecutionLimit` 结果；空栈无 Barrier（微基准）；label 无 `format!` |

---

## 11. 迁移清单（文件级）

| 文件 | 动作 |
|---|---|
| `tests/lfz/test_dump.lfz` | 原文件重写为 v2 调试范围（文件名保留） |
| `tests/fixtures/single_semi.lfz` | 保留（v2 仍是 `SyntaxError`：未闭合） |
| `tests/cases.json` | 保留旧条目；新增 v2 负例（同行 `;`、`;;`、块内未闭合、enum/switch/kwargs 语法） |
| `tests/coverage-matrix.md` | 改旧行描述；新增 v2 行 |
| Rust 单测 | lexer/parser/ast/evaluator/env 中所有 `Dump`/`ScopeDebug`/`;;` 用例重写；新增 enum/switch/kwargs |
| `examples/life.lfz`、`app/sortviz.lfz`、`docs/guide/ai/examples/02_basics.lfz` | **重写，不机械替换**：`;;` 是“可见变量快照”，`;` 是“写入日志”；多数情况删除 `;;` 保留既有 `print`，或把开 `;` 放到变量声明前并接受输出变化；sortviz 重跑自检并刷新证据基线（app-dev 执行、verifier 复核） |
| `src/formatter.rs` | 保真单测的 `;;` 字面量；`format_source` 不得因 `;` 返回 `InvalidSource` |
| `tests/cli.rs`、`tests/cli_t14.rs`、`tests/t14_cli_check.py`、`tests/t16b_cli_check.py`、`tests/t21_cli_fmt.py` | `;;` 源改为 `;` 或删除；`check` 源不得含 `;;`；fmt 夹具改用 v2 调试范围 |
| `src/error.rs` | 删 `LoneSemicolon` 变体与严格单测；新变体见 §8 |
| `src/**` 文档注释、`docs/guide/**` 代码块 | 旧 `;;` 注释/示例改为 `;` 或删除（**不改行为**）；`docs/spec/**` 与 `docs/guide/errors.md` **保留** `;;`（迁移消息/错误目录），不列入零命中 |
| `docs/guide/**`、`.opencode/skills/lfz-programming/**`、`docs/slides/**` | 重写 `;;` 章节；新增三项；qa-prep 的“不可断言”改为“可断言” |
| `docs/reports/conformance-*`、`T30-*`、`tests/evidence/*` | **不改写**（历史），迁移报告标注“v1 语义，已被 v2 取代” |

---

## 12. 验收清单（core/runtime 交付时逐项）

- [ ] `;;` 只作为**负例/迁移消息**出现：`tests/**` 与 `#[cfg(test)]` 允许负例；`docs/spec`（§31.4 迁移消息）与 `docs/guide/errors.md`（错误目录）**不列入零命中**；`src` 非测试代码（含文档注释）、`app`、`examples`、`docs/guide` 其余文件、`docs/slides` 为 0（`docs/reports/**`、`tests/evidence/**` 历史除外）。可执行：`git grep -n ";;" -- src app examples docs/guide docs/slides`，核对 `src` 命中仅位于 `#[cfg(test)]`；源码文档注释中的旧 `;;` 同步清理（不改行为）。
- [ ] 4 条 `;` 非法形式各有 unit + 黑盒证据；消息/span 精确。
- [ ] A1 透明：同一程序加/删 `;`，除日志外 stdout/stderr/exit 逐字节一致。
- [ ] 只记数据变量：T17、T26–T29 全过；跨函数 T18 全过。
- [ ] 输出格式字节级断言（ASCII 冒号、basename、标签、零行）。
- [ ] enum/switch/kwargs 的 T20–T24、T30 全过；**不新增错误类**（现 13 个具体类，含 `ExecutionLimitError`；`FieldEnum` 仍归 `FieldError`）。
- [ ] `--json` stdout 单行；`check` 零输出；REPL/`-e`/stdin 行为符合 §4.5。
- [ ] `cargo test` / `lfz test` / 扩展 runner 56 / REPL 37 / fmt 27 / 10 应用 / 订单 15 全绿。
- [ ] 性能：无范围零分配（证明）；R-304 全窗在 v2 候选重跑，无超阈值回归。
- [ ] 文档/skill/PPT 更新并实跑；Agent 对照如实记录（可为“未证实”）。
