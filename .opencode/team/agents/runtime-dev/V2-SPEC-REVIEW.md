# V2-contract 运行时可实现性评审（runtime-dev，只读）

- **日期**：2026-12-04
- **分支 / HEAD**：`v2-language-identity` / `2f91ce9`（工作树有 spec 修改与未跟踪 `V2-contract.md`，本轮未改动）
- **评审范围**：`docs/spec/V2-contract.md` 全文；`syntax.md` §31–§33；`semantics.md` §3.6 / §4.5 / §8.1 / §31–§33；`interface-contract.md` §8.1 / §10.4 / §10.5 / §31–§33。只读必要源码：`src/env.rs`、`src/evaluator.rs`（相关路径）、`src/value.rs`、`src/error.rs`、`src/builtins.rs`、`src/modules.rs`、`src/source.rs`、`src/parser.rs`（仅 pipe/params/block）、`src/lexer.rs`（仅 token）、`src/json_codec.rs`、`src/ast.rs`（仅 Block/Lvalue）。
- **方法**：静态逐条对照 + 在现有架构上推演最小实现路径；未编译、未运行、未修改 `spec/src/tests/需求/看板`，不委派。

---

## 0. 结论

### 0.1 总体：**NO-GO（条件式）**

冻结文本**不能整体按字面直接开工**。分项结论：

| 规范块 | 结论 | 理由摘要 |
|---|---|---|
| §3–§4 调试范围（`;`、Env label、屏障、日志、A1） | **条件 GO** | 架构可承载；但 Env 需增加 label **和绑定种类**，标签物化有 R-304 风险，A1 还需 core 在 `modules.local` 递归 `DebugScope.body`。 |
| §5 `enum` | **条件 GO** | 值/错误/JSON/显示触点清晰；但“导入的枚举可直接作 `case E.M`”与现有单点文法/命名空间导入冲突。 |
| §6 `switch` | **条件 GO** | 求值顺序/控制流可实现；仅重复检查复杂度、错误 span、空臂等边界需钉死。 |
| §7 命名实参 + 管道 | **NO-GO** | 冻结 AST 无法表达“管道注入的是哪个实参”，`PipeArgConflict` / “注入末形参”不可实现；`x |> f(a:1)` 目前会被 `desugar_pipe` 错误包装。 |

### 0.2 转 GO 的最小条件（建议按序）

1. **P0-1（必须改 AST/spec）**：core 在 `CallNamed` 上增加显式管道注入元数据（或等价机制），并让 `desugar_pipe` 处理 `CallNamed`/占位符；architect 钉死注入值的求值顺序与冲突规则。
2. **P1-1**：Env 绑定元数据从 `(name, slot, mutable)` 扩展为含 `BindingKind`（Let/Var/Param/For/Fn/Struct/Enum/Import）。否则 I3、`fn/struct/enum` 名排除、`不能重新赋值枚举` 三件事都做不对。
3. **P1-2**：标签物化/性能方案定稿（缓存 `Rc<str>` 或改为廉价 `LabelSpec` 惰性解析），并明确“调试栈为空时不压 Barrier”。否则“热点函数调用无额外成本 / R-304 无回归”的验收不成立。
4. **P1-3**：architect 对 **struct 默认值表达式的延迟求值** 是否算“静态范围边界”作出裁决（建议：默认值求值视为追踪边界）。
5. **P1-4**：core 让 `modules.local`（以及 `check/graph` 的声明收集）递归 `DebugScope.body` 并纳入 `EnumDecl`。
6. **P1-7 / P1-8 / P2-1**：导入枚举作 `case` 的语法/文档二选一；`self:` 解析为 Type 错误而非 Syntax 错误；`DebugScope` 自身不扣步（或修改 §3.3）。

以上 1 未关闭前，**§7 不得开工**；2–6 可在 §3/§4/§5/§6 实现前以 ADR/任务书补齐。

---

## 1. 阻塞项（P0）

### P0-1 管道命名实参注入无法从冻结 AST 还原

- **严重度**：P0（阻塞 §7 开工）
- **规范行**：
  - `V2-contract.md` §7.1 L321：`x |> f(a: 1)` 生成 `CallNamed`，注入末参。
  - `V2-contract.md` §7.2 L326–L343：位置实参绑定 `0..k`，命名按名绑定；管道注入目标是**最后一个形参**；已被显式给出 → `PipeArgConflict`。
  - `semantics.md` §4.5.1 L129；`syntax.md` §33.1 L1309–L1321。
- **现状证据**：
  - `src/parser.rs:1754-1770` `desugar_pipe` **只匹配 `ExprKind::Call`**；`CallNamed` 会走 `_ => Call { callee: rhs, args: [left] }`，把整个 `CallNamed` 当被调值。
  - `src/evaluator.rs:453-455` `is_pipe_desugared` 只返回 `bool`（靠 `Call.span != callee.span`），**没有“注入到哪个实参/形参”的信息**；`replace_placeholder`（parser L1778–L1843）也只递归 `Call`，不处理 `CallNamed.named[].value`。
  - 无占位符的 `x |> f(a: 1)` 与占位符形式 `x |> f(_, a: 1)` 在替换后可能产生**形状相同**的 AST，运行期无法区分。
- **最小反例**：
  ```lfz
  #42
  fn f(a, b) { b }
  print(1 |> f(a: 2))      // 期望：注入末形参 b=1；输出 1
  ```
  按当前 `desugar_pipe` 会生成 `Call { callee: CallNamed{f, named:[a:2]}, args:[1] }` → `PipeRhsNotFunction`/`NotCallable`。即使 core 改成“把 left 追加到 `CallNamed.args`”，多形参函数会绑定到错误位置，且 `PipeArgConflict` 无信息可判。
- **建议修法**：
  - AST 增加显式注入信息，例如：
    ```rust
    ExprKind::CallNamed { callee, args, named, pipe: Option<PipeInjection> }
    enum PipeInjection { Appended, Placeholder(usize) }
    ```
    或在 `Call` 上统一加 `piped: bool` + `injected_index: Option<usize>`；关键是运行期必须知道“哪个值来自管道”。
  - `desugar_pipe` 对 `CallNamed`：无占位符时把 left 追加到 `args`（并在求值顺序上按“最后一个位置实参”处理），有占位符时替换 named 值/参数；`replace_placeholder` 递归 `CallNamed`。
  - architect 写死：注入值相对显式位置实参/命名实参的**求值顺序**；`NamedArgArity` 的 `m` 是否计入注入值；`PipeArgConflict` 的 span 与名字。
- **owner**：language-architect（语义/顺序）+ core-dev（AST/parser）。runtime 拿到 AST 后才能实现绑定。

---

## 2. 高优先级（P1，需裁决或高风险）

### P1-1 Env 只有 `mutable`，无法实现 I3 的“只记数据变量”和枚举重绑定错误

- **严重度**：P1（实现前必须扩契约 §9/§31.2）
- **规范行**：`V2-contract.md` I3 L15、§4.3 L140–L157（尤其 L147–L150、L155）；`semantics.md` §3.6 #3 L24–L29、§5.2 L228；`interface-contract.md` §31.2 L1159–L1162（只写“加 label”）。
- **现状证据**：
  - `src/env.rs:55` `names: Vec<(String, u32, bool)>`；`local_binding` L161–L167 只返回 `(slot, mutable)`。
  - `src/evaluator.rs:843-878` `assign_name` 只区分 `Assigned / Immutable / NotFound`；`declare_fn` L1216、`declare_struct` L1230、模块 import L268 都用 `define_named`，未保留“绑定种类”。
- **最小反例**：
  ```lfz
  #42
  fn f() { 1 }
  ;
  f = 2          // I3：fn 名不是数据变量 → 不得打印；但赋值本身合法
  ;
  ```
  以及：
  ```lfz
  #42
  let g = f       // g 是数据变量
  ;
  g = 2           // 必须打印 file.(top).g: 2
  ;
  ```
  若按“值是不是函数”判断，会同时把 `g` 误排除；若只看 `mutable`，无法区分 `fn` 名与 `let`。
  另一个：
  ```lfz
  #42
  enum E { A = "a" }
  ;
  E = 1           // 期望 TypeError：不能重新赋值枚举 'E'
  ;
  ```
  当前 `define_named(..., false)` 会走 `ImmutableRebind` → `不能重新赋值 let 变量 'E'`。
- **建议修法**：
  - `Env.names` 改为 `(Rc<str>/String, slot, BindingKind)`；`mutable` 由 kind 派生（Let/Enum/Import 不可变，Var/Param/For/Fn/Struct 可变）。`local_binding` 返回 kind。
  - `CapturedVar` 同步携带 `kind`（闭包内重绑定/容器根写入也需要）。
  - `assign_name` 返回 `(outcome, kind, label)`；`Enum + Immutable → TypeMsg::EnumRebind`，`Let/Import + Immutable → 旧 let 消息`。
  - 写日志钩子按 kind 过滤：Fn/Struct/Enum/Import 永不记；Let/Var/Param/For 记；`self` 仍由 `LvalueBase::SelfValue` 排除。
  - 更新 `V2-contract.md` §9 `env` 行 / §31.2，明确“label + binding kind”；建议追加 ADR。
- **owner**：runtime-dev（实现）+ language-architect（契约文字/ADR）。

### P1-2 `label: Rc<str>` 的物化方式与“每次函数调用压 Barrier”和性能验收冲突

- **严重度**：P1（R-304 / T25 验收风险；需 ADR 或实现方案）
- **规范行**：`V2-contract.md` §4.1 L101–L116（`label: Rc<str>`、`child_labeled`）、L118；`interface-contract.md` §10.5 L130（“标签在作用域创建时由 AST 节点算出”）；`V2-contract.md` §4.2 L130（进入任意 fn/lambda/方法体 push Barrier）；§4.6 L191–L194（“热点函数调用无额外成本”）。
- **现状证据**：
  - `src/evaluator.rs:1146-1148` 每个块 `exec_block` 新建 `Env`；`L1202-1204` `for` **每轮迭代**新建 `Env`；`call_user` L2203–L2231 每次调用新建或复用函数帧。
  - 现有 Env 无 label；若按字面 `format!("block {}:{}", span.line, span.col)` / `format!("fn {}", name)` 在作用域创建时构造 `Rc<str>`，`for`/`while` 每轮和每次函数调用都会**分配字符串**；与 §4.6 的“无额外成本”直接冲突。
  - §4.2 要求每次调用 push/pop `Barrier`；即使无活动 Region，这也是每次调用的额外 Vec 操作。
- **建议修法（二选一，建议 B）**：
  - A. core 在 `Block`/`Closure`/`UserFn` 上预计算 `label: Rc<str>`，runtime 只做 `Rc::clone`（每次块/调用仍有 1 次引用计数）。
  - B. Env 存廉价 `LabelSpec { Top, Fn(Rc<str>), Block(Span) }`，仅在**首次调试写入**时解析/缓存成 `Rc<str>`；`child_labeled` 改为传 `LabelSpec`。这与冻结的 `label: Rc<str>` ABI 不同，需 architect 同意并改 §4.1/§31.2。
  - 无论哪种：`debug` 栈为空时**不压 Barrier**（与“最近 Region 在 Barrier 之上”等价），只在非空时压/弹；为 `top` 使用常量缓存。
- **最小性能反例**（建议加入 T25）：
  ```lfz
  #42
  var s = 0
  for i in range(200000) { let x = i; s += x }
  print(s)
  ```
  在无 `;` 时，每轮 `let x` 触发一次块 label 物化；若为 `format!` 则每轮一次分配。
- **owner**：language-architect（ABI/ADR）+ runtime-dev（实现）+ perf-engineer（窗口复测）。

### P1-3 struct 模板默认值的“延迟求值”破坏静态范围模型

- **严重度**：P1（语义边角，需 architect 裁决）
- **规范行**：`semantics.md` §4.5.8 L197（默认值**每次实例化**重新求值）；§3.6 #3 L24–L28（只记**词法上**在范围内、且不在 fn/lambda/方法体的写入）；`V2-contract.md` §4.2 L136（声称屏障模型“精确实现静态范围”）。
- **现状证据**：`src/evaluator.rs:1626-1666` `eval_struct_lit` 在实例化时求默认值；模块上下文用 `defaults_scope`（env=模块 globals），**没有 Barrière/Barrier**。
- **最小反例**：
  ```lfz
  #42
  struct S { v: if true { n = 1 } }
  var n = 0
  ;
  let s = S{}     // 默认值在范围内求值，但 `n = 1` 词法上在 struct 声明处（范围外）
  ;
  print(n)
  ```
  期望：按 §3.6 #3，`n = 1` 不在范围内 → **零日志**。动态屏障模型会在 `let s = S{}` 执行时看到 Region 在栈顶，把 `n` 记入日志（`top`）。反向情形（struct 声明在范围内、实例化也在范围内）按静态词法应记录，但简单加 Barrier 会漏记。
- **建议修法**：architect 明确以下之一：
  1. struct 默认值求值一律视为追踪边界（Barrier），并在 §3.6/§4.2 写明“默认值表达式中的写入不属于任何外层范围”；
  2. 在默认值 AST/StructDef 上携带“词法所属范围 id”，运行期按静态包含关系判断（工作量大）；
  3. 明确“默认值不在任何范围内”，即只支持情形 1。
  推荐 1 + 文档，验收矩阵补一条。
- **owner**：language-architect（语义）+ runtime-dev（实现）。

### P1-4 A1 在模块声明收集中不成立：`modules.local` 未递归 `DebugScope.body`，且缺 `EnumDecl`

- **严重度**：P1（A1/I2 验收 T19、导出/冲突检查）
- **规范行**：`V2-contract.md` I2 L14、§4.1 L118、§9 L388（modules/graph/check 穷尽遍历）；`semantics.md` §3.6 #1 L22。
- **现状证据**：`src/modules.rs:41-67` `local()` 只遍历 `program.stmts` 的直接项；`all` 集合只收 `Decl/RecordDecl/FnDecl/StructDecl/ImportDecl`。没有 `DebugScope` 递归，也没有 `EnumDecl`。
- **最小反例**：
  ```lfz
  #42
  ;
  let x = 1
  ;
  export x
  ```
  A1 下 `x` 是模块级绑定，应可导出；当前 `local()` 看不到 `x` → `SyntaxError: 导出名没有顶层声明`。
  ```lfz
  #42
  enum E { A = "a" }
  export E
  ```
  即使没有调试范围，也会因 `all` 缺 `EnumDecl` 报 MissingExport。
  ```lfz
  #42
  import a from "./a.lfz"
  ;
  let a = 1
  ;
  ```
  `ImportConflict` 不会被检测到（A1 下应检测）。
- **建议修法**：core 把声明收集抽成递归：遇到 `StmtKind::DebugScope{body} → 递归 body`；`EnumDecl` 加入 `all`（但不允许在 DebugScope 内，parser 保证）。`check` 与图初始化共用。`Builder.push` 的 import 收集仍只需直接顶层（import 不允许在范围内）。
- **owner**：core-dev（modules/check）；runtime 仅消费。

### P1-5 `DebugScope` 作为 Stmt 会被 `exec_stmt` 额外扣 1 步，违反 §3.3

- **严重度**：P2（规范性小偏差，但 A1/预算可观测）
- **规范行**：`V2-contract.md` §3.3 L93（“只按 body 内实际节点计；`DebugScope` 本身不额外扣步”）；`semantics.md` §31 L577（不改变步数）。
- **现状证据**：`src/evaluator.rs:1016-1025` `exec_stmt` 对**每个** `StmtKind` 先 `poll(stmt.span)?`；把 `DebugScope` 放进 `exec_stmt_inner` 会自然多扣 1 步。若预算恰好处于边界，加 `;` 会改变 `ExecutionLimit`，违反 A1 的“仅日志差异”。
- **建议修法**：在 `exec_stmt` 对 `StmtKind::DebugScope` 跳过自身 `poll`（body 内节点照常 poll）；或在 §3.3 改为“范围本身计 1 步”。推荐前者。
- **owner**：runtime-dev（实现）+ architect（如需改文）。

### P1-6 REPL 的 `file` 伪名不符合 `<repl>`

- **严重度**：P2
- **规范行**：`syntax.md` §31.5 L1183（REPL → `<repl>`）；`V2-contract.md` §4.3 L153。
- **现状证据**：`src/evaluator.rs:338` REPL source 的 `display_path = format!("<repl:{}>", cells+1)`；CLI 报告层另行使用 `<repl>`（`src/cli.rs:1388`）。
- **最小反例**：REPL 中 `; let x = 1 ;` 会打印 `<repl:1>.(top).x: 1`，而规范要求 `<repl>.(top).x: 1`。
- **建议修法**：Region 计算 file 时把 `<repl:N>` 归一为 `<repl>`；或 REPL source 统一 `display_path="<repl>"`（但会影响既有 traceback 证据，需评估）。
- **owner**：runtime-dev（或 tooling/core 统一伪名）。

### P1-7 “导入的枚举也能作 `case E.M`”与文法/导入语义矛盾

- **严重度**：P2（契约声明不可直接兑现）
- **规范行**：`V2-contract.md` §5.2 L236；`semantics.md` §32 L583；`syntax.md` §32.4 L1261（`case_const = ... | IDENT "." IDENT`）。
- **现状证据**：导入生成的是**命名空间 struct**（`src/evaluator.rs:264-269` `define_named(alias, ns)`；`modules.rs` 导出集合构造 `Value::object(entries)`），因此：
  ```lfz
  import m from "./a.lfz"   // m 是 struct 命名空间
  switch x { case m.E { ... } }  // 解析为 enum_name="m", member="E"
  ```
  运行期 `m` 是 struct → `CaseBaseNotEnum`；要命中枚举必须 `let E = m.E` 后再 `case E.M`。
- **建议修法**：architect 二选一：
  - 文档明确“导入枚举需先 `let E = m.E` 别名”，并把该写法加入 T20/T21；
  - 或扩展 `case_const` 支持 `IDENT "." IDENT "." IDENT`，并定义命名空间/枚举的解析规则（core 实现）。
  推荐前者（零文法风险），当前 L236 措辞需修正。
- **owner**：language-architect（文字/文法）+ core-dev（若改文法）。

### P1-8 `self:` 在现有词法下是 SyntaxError，不是约定的 TypeError

- **严重度**：P2
- **规范行**：`V2-contract.md` §7.2 L341（“方法 `self` 隐式绑定；`self:` → 未知参数”）；`syntax.md` §33.4 L1345（未知参数 → TypeError）。
- **现状证据**：`src/lexer.rs:623` `"self" => TokenKind::KwSelf`；`named = IDENT ":" expression`（`V2-contract.md` §2 L50），parser 的命名实参位只会接受 `Ident`。`self:` 会在解析期报“期待 IDENT”，而不是运行期 `函数 m 没有名为 'self' 的参数`。
- **建议修法**：parser 在 named 名字位接受 `KwSelf`（保留 `name_span`），runtime 按 `UnknownNamedArg` 处理；或 architect 把 §7.2 改为 SyntaxError 并补错误表。
- **owner**：core-dev / language-architect。

---

## 3. 中优先级（P2，实现时处理/建议补文）

| ID | 问题 | 规范/证据 | 建议 | owner |
|---|---|---|---|---|
| P2-1 | `ValueMsg` 若按契约存 `Value`，会破坏 `PartialEq/Eq`（`Value` 未实现 Eq，含 f64/Rc）。 | `V2-contract.md` §8 L369；`src/error.rs:228` `ValueMsg` derive `Eq` | `SwitchNoMatch/DuplicateCaseValue` 存**渲染后的 String**（`value.to_string()`），消息模板不变；不要为 Value 实现 Eq。 | core-dev（error.rs） |
| P2-2 | `switch` 重复检查按字面两两 `==` 是 O(n²)。 | `V2-contract.md` §6.2 L274；用户要求“无隐藏 O(n²)” | 标签类型仅 int/string/bool/nil，可用 `HashSet<(tag, bits/String)>` 去重；仍用 `==` 语义生成键（`-0.0` 不涉及，无 float）。 | runtime-dev |
| P2-3 | 以 import 别名为根的容器写入是否记账未定。 | `V2-contract.md` §4.3 L148“import 别名 ❌” | 建议明确：`import` 的**绑定事件**不记；`m.x = 1` 这类容器写入也**不记**（按 kind=Import 过滤），并补 T17。 | architect |
| P2-4 | `E.M += 1` 的错误可能先落“运算符 '+' 不支持 string 与 int”，而非“成员不可修改”。 | `V2-contract.md` §5.2 L229 只写 `E.M = …` | 明确复合赋值是否也优先 `EnumMemberImmutable`；建议在写回前统一判枚举，或文档说明 `+=` 先做运算。 | architect/runtime |
| P2-5 | 形参重名未校验，命名绑定“按名找下标”会有歧义。 | `src/parser.rs:806-833` 无 duplicate 检查；`V2-contract.md` §7.2 L332 | 建议 parser 拒绝重名形参（SyntaxError）或 runtime 取“最后一个/第一个”并写死；补 T23。 | core-dev/architect |
| P2-6 | `NamedArgArity` 的 `{m}` 是否含命名实参、`missing` 顺序未钉死。 | `V2-contract.md` §7.2 L335、§8 L368 | 建议 `m = args.len()+named.len()`，`missing` 按形参声明序。 | architect |
| P2-7 | `E[0]` / `E[非 string]` 的错误形态未定义。 | `V2-contract.md` §5.2 L224 只写 `E["M"]` | 建议 TypeError（`运算符 '[]' 不支持 int 与 enum` 或既有 `[]` 文案），不要落 `FieldError`。 | architect/runtime |
| P2-8 | `jsonStringify(E)` 会复用“不支持函数或结构体定义”文案，虽符合“沿现有实现”，但会误导。 | `src/json_codec.rs:231`；`V2-contract.md` §5.2 L231 | 若可接受，保持；否则新增内部消息并仍归 `ValueError`（会动旧文案，需 ADR）。建议保持并记录。 | core-dev |
| P2-9 | `default` 关键字 span 未进入 AST（`default: Option<Block>`，Block.span 是 `{`）。 | `V2-contract.md` §6.1 L258、§8 L374 | 运行期 `default` 本身不报错（parser 已保证位置），可接受；若未来需要 default 错误 span，应增 `default_span`。 | architect/core |
| P2-10 | `ScopeDebug`/`NameInterner`/`ScopeChain` 退役会波及 `Closure::def_scope` 及 5 处构造点，不止 env。 | `src/env.rs:326-496`、`src/value.rs:793-833`、`src/builtins.rs:1640-1672`、`src/json_codec.rs:260/360` | 可退役；建议一并把 `Closure.def_scope` 改为无/`()`，同步改 builtins/json 测试；机械但需单列任务。 | core+runtime |
| P2-11 | `DebugScope` 的 `close_span` 打印失败路径需保证 Region 已弹出再写；`call_user` 的 `Err(e)=>return` 需先弹 Barrier。 | `V2-contract.md` §4.2 L133；`src/evaluator.rs:2249-2251` | 用“push → 执行（返回 Result）→ 无条件 pop → 再处理 Result”的显式收尾，避免 `?` 穿过 push/pop；不要依赖 `?` 中间路径。 | runtime-dev |
| P2-12 | `write_dump` 需改名/改语义为 `write_debug`；`render_dump`/`visible_entries`/`bindings()` 可删。 | `src/builtins.rs:1359`、`src/evaluator.rs:891-935` | 改名并复用 `stdout_to_stderr` 通道；空日志不调用写通道。 | runtime-dev |
| P2-13 | legacy `eval_module_*` 入口没有 `SourceMap`，debug 的 `file` 无来源。 | `src/evaluator.rs:568-612` | legacy 路径可回退 `<command>`；或把 source map 变为 Interp 可选字段；CLI 实际走 graph，不影响生产。 | runtime-dev |
| P2-14 | REPL 中重定义 enum/同名绑定行为未写。 | `V2-contract.md` §5.2；REPL 复用 globals | 与 `let` 一致（后绑定遮蔽）；建议补 T20/REPL 一条。 | architect |
| P2-15 | `switch` 空臂表（`switch x { }`）是否合法、是否必然 ValueError 未写。 | `syntax.md` §32.4 L1257–L1259（`{ NEWLINE | case_arm }` 可为空） | 明确 `switch x {}` → 无匹配无 default → `ValueError`；补 T21。 | architect |
| P2-16 | 错误类计数：契约写“12 + 基类”，现有实现/§22 已有 13 个（含 `ExecutionLimitError`）。 | `V2-contract.md` I7 L19；`src/error.rs:698-738` | V2 不新增类即可；但验收清单里的“仍 12 + 基类”需改成“不新增（现 13 含 ExecutionLimit）”，否则自相矛盾。 | architect |
| P2-17 | `case E.M` 中 `E` 未定义时的错误类未定（`NameError` vs `CaseBaseNotEnum`）。 | `V2-contract.md` §6.2 L273、§8 L365 | 建议 `lookup` 失败 → `NameError`；`lookup` 到非 enum → `CaseBaseNotEnum`；补 T21。 | architect/runtime |
| P2-18 | `switch` 各标签求值不经过 `eval_expr`，不扣步/不检查取消；深 switch 的 AST 深度遍历需 core 补。 | `V2-contract.md` §6.1；parser `DepthNode` | core 把 `Switch`/`CaseValue` 纳入 AST 深度/遍历；运行时标签只查 enum，不执行用户代码。 | core-dev |

---

## 4. 低优先级（P3）

- `SyntaxMsg::LoneSemicolon` 的旧文案（`单独的 ';' 非法；打印变量请用 ';;'`，`src/error.rs:118`）必须删除/替换；迁移清单已包含，但注意不要留下旧字符串。
- `tests/lfz/test_dump.lfz`、`single_semi.lfz`、`cases.json`、`sortviz`、`life.lfz` 等 `;;` 迁移按 §11 执行；`grep -R ";;"` 验收会同时命中历史报告，验收命令需排除 `docs/reports`。
- `fmt` 需把 `;` 行当 CODE、不重排 `;`/分支/命名实参；属于 core/tooling。
- `check` 零输出、只解析；若 `check` 复用 `modules.local`，P1-4 的递归同样生效。

---

## 5. 主题实现性分析（按运行时模块）

### 5.1 Env / 捕获 / 标签

**可实施性：可行，但改动面被契约低估。**

1. `Env` 加 `label`：`root`=`top`；`child_labeled`；`child_after`/`prepare_call` 设置 label；`call_user` 复用帧时更新 label。
2. **必须同时加 `BindingKind`**（P1-1），并进入 `CapturedVar`：
   ```rust
   struct CapturedVar { name: Rc<str>, cell: Cell, kind: BindingKind, home_label: Rc<str> }
   ```
   捕获时 `home_label = e.borrow().label.clone()`；继承父捕获时直接复制；**不得**用闭包自身 label（P1-1 / 契约 L116）。
3. 标签来源：
   - Program/模块/REPL/`-e`/stdin 根：`top`（`Env::root`）。
   - 命名函数/方法：`fn <cl.name>`；lambda/anonymous：`fn <anonymous>`。建议在 `Closure`/`UserFn` 上缓存 label（P1-2）。
   - 块：`block L:C`，`L:C = Block.span`（parser 已保证 `{` 位置；`src/ast.rs:284-289`、`src/parser.rs:952-963`）。`exec_block`/`exec_for` 用 labeled child；`exec_while` 的 `binds_locals` 递归 `DebugScope.body`。
4. **A1**：`exec_block` 不新增作用域节点；`DebugScope` 透明。`exec_while` 的优化（`src/evaluator.rs:1152-1174`）只检查直接 stmt，必须递归 `DebugScope.body`；`exec_for` 已每轮建 child（L1202），补 label 即可。
5. **label 物化**：见 P1-2；不要在 `call_user`/`exec_for` 热路径 `format!`。
6. **`ScopeDebug` 退役**：删 `ScopeDebugTable`/`NameInterner`/`ScopeChain`/`visible_entries`/`Env::bindings`；`Closure.def_scope` 一并退役或置空。机械但涉及 `builtins`/`json_codec` 测试构造点。

### 5.2 追踪栈 / 屏障 / 日志

**可实施性：可行，但必须“显式 pop 收尾”。**

- `Interp.debug: Vec<DebugEntry>`；`DebugScope` 进入先 `push(Region(journal))`，执行 body，**无条件 pop**，仅 `Ok(Flow::Value(v))` 时渲染并写出；`Err`/`Return`/`Break`/`Continue` 丢弃。
- `call_user`（`src/evaluator.rs:2161`）在参数/深度检查后、body 执行前 `push(Barrier)`；body 返回后**先 pop 再处理 Result**（当前 L2249–L2251 的 `Err(e)=>return` 是显式提醒）。同样处理 `Body::Expr`。
- **建议把 Barrier 压栈条件改为 `!self.debug.is_empty()`**（P1-2）：栈空时没有可被屏障保护的 Region，跳过 push/pop；语义等价且保住“函数调用无额外成本”。若 architect 要求字面“每次 push”，则必须接受 R-304 成本并在 §4.6 删除“无额外成本”。
- 写入只检查 `debug.last()`：若 `Region` → 记录；若 `Barrier`/空 → 不记。由于 push/pop 平衡，这就是“最近 Region 之上”的等价 O(1) 判定；不需要向下扫描。
- **Region 携带 `file`**：活动模块在一个 Region 内不会改变（跨模块函数会压 Barrier，struct 默认值见 P1-3），因此可在 Region 创建时取当前模块 basename 并固定；写入无需每写一次计算 basename。`DebugKey` 可简化为 `(label,name)` + journal.file，或保留三元组但 file 复用同一 Rc。
- **`render_debug`**：按 `order` 遍历 `map`，`value.to_string()`，一行一条；空日志返回 `""` 且不调用写通道。
- **`write_debug`**：复用 `stdout_to_stderr`；`IOError` span=`close_span`。
- **REPL**：`<repl:N>` 归一 `<repl>`（P1-6）；`Interp.sources` 需在每次 `Rc::make_mut` 插入后刷新（否则持有旧 SourceMap）。
- **struct 默认值**：P1-3 裁决后决定是否在 `eval_struct_lit` 默认值求值期间压 Barrier。

### 5.3 记账钩子（4 个写入点）

| 写入点 | 代码位置 | 记录值 | 备注 |
|---|---|---|---|
| `let`/`var` | `exec_stmt_inner` `Decl` `src/evaluator.rs:1048-1059` | 新绑定值 | `define_named` 后记录；kind=Let/Var |
| 记录解构 | `RecordDecl` `src/evaluator.rs:1060-1099` | 每个绑定名（书写序） | 校验/字段类型全过后，`define_immutable_batch` 后记录；失败不记；建议 debug 活跃时才 clone `prepared` |
| 裸名/复合赋值 | `exec_assign` path 空 `src/evaluator.rs:1279-1331` | 写入后的值 | `assign_name` 返回 kind/label；推入 `Push` 延迟写也在此后重读 |
| 容器根写 | `exec_assign` path 非空 `src/evaluator.rs:1334-1377` | 根名 `a`/`s` 的容器引用 | `LvalueBase::SelfValue` 永久跳过；`LvalueBase::Name` 在写成功后 `lookup` 根值并记录；kind=Import/Fn/Struct/Enum 跳过 |
| 不记 | `declare_fn`/`declare_struct`/`enum` 声明、import、形参/`for` 绑定、`self` | — | 声明无钩子；rebind/root 由 kind 过滤 |

- **形参/`for` 显式赋值**：kind=Param/For → 记录，label 为函数帧/循环块。
- **`self`**：`LvalueBase::SelfValue` 直接跳过；`self = …` 保持既有错误语义。
- **去重**：`Journal.map` 原位更新；`order` 首次顺序；值 clone（容器 Rc 共享）。
- **file**：Region 固定；`file` 为写入语句所在**活动模块** basename（`<command>`/`<stdin>`/`<repl>`）。
- **性能**：所有钩子入口先 `if self.debug.is_empty() { ... }`，避免构造 label/key。

### 5.4 `enum`

**可实施性：可行，触点明确。**

- `Value::EnumNs(Rc<EnumDef>)`；`EnumDef { name: Rc<str>, members: Vec<(Rc<str>,Rc<str>)> }`。
- `type_name` → `"enum"`；`Display` → `<enum E>`；`same_identity` 加 `EnumNs`；`eq_rec` 落 `_ => false`（同一 Rc 已由 `same_identity` 短路）。
- `get_field`：`EnumNs` + 成员名 → 字符串；缺失 `LzError::FieldEnum`。
- `index_read`：`EnumNs` + string key 同上；非 string 建议 TypeError（P2-7）。
- `write_final`：`EnumNs` → `TypeMsg::EnumMemberImmutable`（`E.M = …`/`E["M"] = …`）。
- `assign_name`：kind=Enum + 不可变 → `TypeMsg::EnumRebind`。
- `builtins`：`len` 成员数、`has` 成员名；`keys/values/entries/del` 继续走 `need_struct`（既有 TypeError）；`type` 走 `type_name`；`display` 走 `Display`。
- `json_codec.rs:231`：`EnumNs` 与 `Func/StructDef` 同档报错；`E.M` 是 string，正常序列化。
- `exec_for`：`EnumNs` 落入现有 `other` → TypeError（“array / struct”）；如需专门文案，需 architect。
- **无隐藏触点**：`value.rs` 的 `Value` 只有 type_name/Display/same_identity/eq_rec 的穷尽/半穷尽 match；`builtins` 的 `is_data_field` 只排除 `Func`（EnumNs 作为 struct 字段仍是数据）；`json_codec` 一处；`evaluator` 的 `get_field/index_read/write_final/exec_for`。`csv`/`http`/`process` 不直接 match Value。

### 5.5 `switch`

**可实施性：可行。**

- `ExprKind::Switch` 在 `eval_expr_inner` 新增分支：`scrutinee` 一次；类型检查 int/string/bool/nil；按源码序求全部 `CaseValue`（字面量直接构造 Value；`EnumMember` 用 `lookup` 解析 enum，非 enum → CaseBaseNotEnum，缺成员 → FieldEnum）；重复检查；首匹配；`default` 或 `SwitchNoMatch`。
- **不得短路标签**：即使已命中，也要先完成所有标签求值与重复检查（§6.2）。
- 分支体 `exec_block`（各自 child，label `block L:C`）；`Flow` 原样传播；值=块值。
- 控制流：`continue`/`return` 原样；`break` 由 parser 拦截；分支内循环的 break 由循环消费。
- 错误：`SwitchScrutineeNotScalar`、`DuplicateCaseValue`、`SwitchNoMatch`、`CaseBaseNotEnum`、`FieldEnum`；span 用 switch/case；`ValueMsg` 存渲染 String（P2-1）。
- 复杂度：重复检查用 HashSet（P2-2）。
- AST 深度/遍历由 core 补（P2-18）。

### 5.6 命名实参（§7）

**可实施性：用户函数/方法部分可行；管道部分被 P0-1 阻塞。**

- `ExprKind::CallNamed` 在 `eval_expr_inner` 新增分支；`eval_call` 按“callee → 位置 args → named”求值（与 §4.5.1 一致）。
- 分派：
  - 用户函数/lambda/方法（`Value::Func` 且 `cl.user.is_some()`）：先按位置绑定 `0..args.len()`，再按名字绑定；未知/重复/缺参分别 `UnknownNamedArg/DuplicateParam/NamedArgArity`；`self` 隐式。
  - 内置（`builtins::is_builtin` 且未被用户绑定遮蔽）：实参求值后若 `named` 非空 → `BuiltinNoNamedArgs`（在 arity/type 之前）；`argv` 闭包（`cl.builtin==Some("argv")`）同样拒绝。
  - 管道：依赖 P0-1 的注入信息。
- **保留纯位置调用的旧消息**：不要改动 `call_user` 的现有 `ArgCount` 路径；命名路径在调用前完成绑定，构造完整 `Vec<Value>` 再进 `call_user`。
- **`self:`**：P1-8。
- **插值**：runtime 只消费 AST；`${f(a:1)}` 的 `:` 归 lexer（core）；`${x:>5}` 不变。
- **错误 span**：建议 unknown/duplicate 用 `name_span`；`NamedArgArity`/`BuiltinNoNamedArgs` 用调用点；`PipeArgConflict` 用调用点。需 architect 确认（§8 L374 给“name_span 或调用点”）。
- **`m` 含义**：P2-6。

---

## 6. 代码触点清单（供实现/分工核对）

| 文件 | 位置 | 需要改什么 |
|---|---|---|
| `src/env.rs` | `Env` L50–L57；`local_binding` L161；`define_named` L138；`define_immutable_batch` L145；`prepare_call` L97；`child*` L73–L93；调试段 L309–L496 | 加 `label`、`BindingKind`、`child_labeled`；捕获 kind；删 `ScopeDebugTable/NameInterner/ScopeChain/visible_slots` 或退役 |
| `src/value.rs` | `Value` L42；`type_name` L139；`CapturedVar` L757；`Closure` L793；`fmt_value` L315；`same_identity` L445；`eq_rec` L461 | `EnumNs`；`CapturedVar` 结构；`Closure` label/退休 `def_scope`；显示/相等 |
| `src/evaluator.rs` | `Scope` L651；`Interp` L732；`lookup` L813；`assign_name` L843；`make_closure` L942；`exec_stmt` L1016；`Decl` L1048；`RecordDecl` L1060；`Dump` L1130；`exec_block` L1146；`exec_while` L1152；`exec_for` L1180；`exec_assign` L1273；`eval_struct_lit` L1626；`eval_call` L1681；`call_user` L2161；`get_field` L2271；`index_read` L2283；`write_final` L2315 | 追踪栈/屏障/日志/4 写入钩子；label/kind；`EnumNs` 操作；`Switch`；`CallNamed`；源码 map/file |
| `src/error.rs` | `SyntaxMsg` L27；`TypeMsg` L147；`ValueMsg` L228；`LzError` L371；`class_name` L405；`message` L428；`span` L459 | 新内部变体、`FieldEnum`、`EnumNs` 消息；`ValueMsg` 存 String |
| `src/builtins.rs` | `is_builtin` L274；`call` L282；`b_len` L506；`b_keys/values/entries` L958–L992；`b_has` L995；`b_del` L1006；`b_type` L1286；`write_dump` L1359 | enum 的 len/has；`write_debug` 改名；内置命名拒绝由 evaluator 负责 |
| `src/json_codec.rs` | L231 | `EnumNs` 归入不可序列化 |
| `src/modules.rs` | `local` L41–L67；`module_declaration_span` L26；`Builder.push` L75 | 递归 `DebugScope`、`EnumDecl`（P1-4） |
| `src/parser.rs` | `desugar_pipe` L1754；`replace_placeholder` L1778；`parse_params` L806；`parse_block` L952；`parse_postfix` L1362 | `CallNamed` 管道/占位符；`self:`；`Switch`/`EnumDecl`/`DebugScope`；span 不变量 |
| `src/lexer.rs` | `Dump` L84/L651；`KwSelf` L623 | 删 `Dump`；单 `;` 为 `SEMI`；`self` named 位 |
| `src/source.rs` | `SourceMap` L26；`display_path` L20 | file basename 来源 |
| `src/cli.rs` | `<repl>` L1388；`<command>/<stdin>` L633 | 伪名对齐 |

---

## 7. 性能 / R-304 分析

**必须满足的三条：**
1. **无活动 Region**：所有写入路径只做 `debug.is_empty()` 分支；不构造 key/label/file、不分配。`call_user` 不应无条件 push Barrier（P1-2）。
2. **函数调用**：label 必须缓存（Closure/UserFn 或 LabelSpec 惰性），不能每次 `format!`；Block label 不能每轮循环 `format!`。
3. **有活动 Region**：每次写入一次内层 map 查找 + 一次 Value clone；同键原位更新。不要把 `order` 做成 `Vec::contains`（O(k²)）；`render_debug` O(k)。建议 Region 携带 file 并在 Journal 内用 `(label,name)` 作键，避免每次写入构造 `(Rc,Rc,Rc)` 三元组（尤其 name 的 `Rc::from` 分配）；若保留 `DebugKey=(Rc,Rc,Rc)`，需用嵌套 `HashMap<Rc<str>, HashMap<Rc<str>, …>>` 以 `&str` 查找，避免每次写入分配 name。

**R-304/T25 风险点**：
- `Env` 多一个 `Rc<str>` 字段 + kind → 每个作用域创建成本；`for` 每轮创建 Env。
- `exec_block`/`exec_for` 的 label 物化（P1-2）。
- `call_user` 的 Barrier push/pop（可门控）。
- `prepare_call` 复用帧的 label 更新（每次回调）。
- 建议 T25 微基准至少覆盖：空范围热循环、有范围热循环、递归函数调用、`for`/`while` 块、`map` 回调。

---

## 8. 可实施性结论与建议顺序

1. **先 closing P0-1**（architect+core）：管道注入 AST；否则 §7 不能开工。
2. **同时定 P1-1/P1-2/P1-3**（architect ADR）：Env kind、label 物化/Barrier 门控、struct 默认值边界。
3. **core 先落 AST/parser/modules/error**（含 P1-4、P2-18、`self:`），runtime 消费冻结 AST；不要 runtime 私自假设字段。
4. **runtime 按 §5.1→§5.2→§5.3→§5.4→§5.5→§5.6 顺序实现**；每个节点先写失败测试（含 T1–T29 的 runtime 子集）。
5. **性能**：T25 微基准 + R-304 全窗在 v2 候选重跑；若 label/Barrier 成本超线，回到 P1-2 的 B 方案（LabelSpec）。
6. **不建议**先实现 §7 再回头补 AST：`CallNamed` 一旦在 parser/evaluator 铺开，返工面比现在大。

---

## 9. 未覆盖 / 本轮限制

- 未编译、未运行任何 LFZ/Rust 测试；本报告为静态评审，不是验收证据。
- 未通读 `evaluator.rs` 全部 300KB、`builtins.rs` 全部 119KB；只沿 Env/Value/调用/写入/JSON/error 路径检索，可能漏掉其他 `Value` 穷尽 match 或旧 `Dump` 引用。
- 未评审 `parser.rs`/`lexer.rs` 的完整实现（`;` 独占行、`switch`/`enum` 文法、插值深度），这些属 core 评审；本报告只列 runtime 消费面的接缝。
- 未评审 `formatter.rs`、`cli.rs` 全量、`test_runner.rs`、`docs/guide`、PPT 迁移；未跑 R-304、未做性能测量。
- 未审计旧测试/黑盒迁移；`tests/` 只读未看。
- 未对 `ExecutionLimitError` 是否属于“12 类”作规范裁决（P2-16 仅指出文本冲突）。

---

## 10. 关键证据

- `git log -1 --oneline` → `2f91ce9 docs(guide): add standalone LFZ syntax tutorial`
- `git status --short -- src tests docs/spec` → 仅 `docs/spec/{interface-contract,semantics,syntax}.md` 修改与 `?? docs/spec/V2-contract.md`（本轮未动）。
- 代码检索：
  - `src/env.rs` 无 `label`；`names: Vec<(String,u32,bool)>`（L55）。
  - `src/evaluator.rs:453` `is_pipe_desugared` 只返回 bool；`src/parser.rs:1754` `desugar_pipe` 只匹配 `Call`。
  - `src/evaluator.rs:1154` `binds_locals` 只看直接 stmt。
  - `src/modules.rs:41-67` `local()` 只收直接顶层声明。
  - `src/lexer.rs:623` `self` 为 `KwSelf`。
  - `src/error.rs:698-738` 现有 13 个具体错误类。
  - `src/evaluator.rs:338` REPL `display_path` 为 `<repl:N>`。
  - `src/json_codec.rs:231` 仅拒绝 `Func/StructDef`。
  - `src/evaluator.rs:2161-2264` `call_user` 的 `Err(e)=>return` 在 `trace.pop()` 之前（Barrier 需独立收尾）。

> 本文件只读评审结论，不构成实现或对外承诺；未修改 spec/src/tests/需求/看板。
