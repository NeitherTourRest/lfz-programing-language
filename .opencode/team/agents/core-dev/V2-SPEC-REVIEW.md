# V2-contract 可实现性评审（core-dev / lexer·parser·AST·error·modules）

> **性质**：只读评审。未改 `docs/spec/**`、`src/**`、`tests/**`、需求/看板；未编译、未运行测试（任务书要求不实现）。
> **范围**：`docs/spec/V2-contract.md`（456 行）＋ `syntax.md` §31–§33 / A10–A13 / A28–A33 / §2.6 / §2.8 / §3.3–§3.5 ＋ `semantics.md` §3.6 / §8.1 / §31–§33 ＋ `interface-contract.md` §10.4 / §10.5 / §31–§33；源码只读 `lexer.rs` / `parser.rs` / `ast.rs` / `error.rs` / `modules.rs` / `formatter.rs` / `cli.rs` 相关段。
> **基线**：分支 `v2-language-identity`，HEAD `2f91ce9`。

---

## 0. 结论

**NO-GO（条件式，1 项阻塞）**

- **可以实现**：`;` 词法/AST/配对、`enum`、`switch`、命名实参、错误变体、modules/check/fmt/REPL 的绝大部分结构改动都能落在现有架构上；错误消息模板在 `semantics.md` §8.1 与 V2-contract §8 之间**逐条一致**（已核对，见 §5）。
- **必须先改契约（P0，唯一阻塞）**：**管道 + 命名实参的注入目标在冻结 AST 里没有表示位**，且 §7.2 的绑定算法完全没有管道注入步骤。按现文本实现必然产出错误绑定或错误消息（见 B1）。
- **开工前需架构给一句定论（P1，3 项）**：`;` 独占行的判定归属与错误优先级（B2）、`DebugScope.body` 未进 AST 深度/遍历清单（B3）、顶层 `DebugScope` 的声明扫描与 `export` 双写一致（B4）。
- 其余 18 项（B5、C1–C17）为 P2/P3：可在实现中闭合，或需 spec 补一句话/补迁移清单。

> 建议：**B1 先出 ADR 再动 `ast.rs`**。AST 是 core→runtime 的唯一交接物，冻结后再改代价最高。

---

## 1. 阻塞项（P0）

### B1 管道注入 + 命名实参：AST 无处安放，绑定算法自相矛盾

**规范**：V2-contract §7.2（323–343 行）、§7.1 AST（312–316 行）、§9 `ast` 行（383 行）；syntax §33.2 第 4 条（1328 行）、§33.4（1348 行）；interface-contract §33.1（1257–1264 行）。

**最小反例**

```lfz
#42
fn f(a, b) => a * 10 + b
print(1 |> f(a: 2))        // §33.2：注入“最后一个形参” b → 12
```

**按现契约会怎样**

1. 解析器把 `1 |> f(a: 2)` 脱糖。现有 `desugar_pipe`（`src/parser.rs:1754-1771`）唯一的无占位符语义是 **`args.push(left)`**（data-last 追加为“下一个位置实参”，测试 `pipe_without_placeholder_appends_as_last_arg` 亦如此）。
2. `CallNamed { callee, args: [1], named: [a: 2] }`。
3. §7.2 绑定算法 `binding[0..args.len()] = args` → `binding[0] = 1`；再 `a` 的下标也是 0 → 已绑定 → 抛 **`DuplicateParam`**（“参数 'a' 被重复指定”）。
4. 但规范要求“注入最后一个形参、冲突报 **`PipeArgConflict`**”。**两种行为都写不出来**：追加位置实参永远只能命中 `binding[args.len()]`，而“最后一个形参”的下标只有**求值期知道被调者**后才能得到。

**为什么不能靠 runtime 兜底**：脱糖后的节点与普通 `f(1, a: 2)` **结构完全相同**，运行时无法区分“第一个位置实参来自管道”。§7.2 的算法里也确实**没有**任何管道步骤——说明这段是漏写，不是我没读懂。

**同一处还有未定义组合**：`x |> f(_, a: 1)`（占位符 `_` 与命名实参混用）——`_` 原位替换为位置实参 0，同时命名实参又指定形参 0 时归哪条错误，未规定。

**建议修法（二选一，需 ADR）**

- **方案 A（推荐，保持 §33.2 语义）**：`CallNamed` 增显式字段，例如
  `ExprKind::CallNamed { callee, args, named, pipe: Option<Box<Expr>> }`（或 `Call { args, named: Vec<NamedArg>, pipe: Option<..> }`），
  绑定序：位置 → `0..n`；命名 → 按名；`pipe` → **最后一个形参**；该形参已被位置/命名占用 → `PipeArgConflict`。同时补 `_`+named 的规则（`_` 视为显式位置，注入后若与命名撞位 → `DuplicateParam` 或 `PipeArgConflict`，二者择一并写死）。
- **方案 B（不改 AST，改语义）**：明确“管道注入 = 追加为下一个位置实参（v1 data-last）”，删除 `PipeArgConflict` 一条，冲突一律走 `DuplicateParam`。代价：`1 |> f(a: 2)` 从“注入 b”变成“与 a 撞位报错”，与 §33.2 宣称的语义不一致，且 `PipeArgConflict` 变死消息。

**owner**：language-architect（含 core/runtime 会签）。**在 ADR 落地前，`ast.rs` 的命名实参部分不应开工。**

---

## 2. 开工前必须给结论（B2–B4 为 P1；B5 为 P2）

### B2 `;`“独占物理行”判定：契约分配给 parser，但 parser 拿不到源码

**规范**：V2-contract §3.1（65–72 行）、§3.2（74–81 行）、§9 `parser` 行（382 行）；syntax §31.1/§31.4（1126–1173 行）、A10（417 行）；interface-contract §31.5（1197 行）。

**事实**

- `parser::parse(tokens: &[Token])`（`src/parser.rs:122`）**只有 token 流**；`lexer::lex(text, line_base)`（`src/lexer.rs:170`）才有源码。
- 注释在词法期被丢弃，token 流里**没有任何“这里有 `//` 注释”的信息**。

**三个具体后果**

1. **块注释相邻的 `;`**：`/*x*/ ;` 与 `; /*x*/` 按 §3.1 非法（该行除 `;` 外还有块注释），但纯 token 判定只看“前后 token 不在本行”，会**放行**。而 `; // note` 合法、`; x` 非法，两者 token 层面恰好可区分（有无后续 token），所以偏差只出现在块注释。
2. **错误优先级未定**：`f(a; b)`、`{ k: 1; }` 同时满足“同行”和“非语句位”。§31.4 第 1 行与第 5 行谁先命中，规范没写，但 test-engineer 会逐字断言。
3. **现有终结检查会先报错**：`let x = 1 ;` 走到 `parse_stmt_seq` 的语句终结检查（`src/parser.rs:525-530`），当前实现会报 `语句之间必须有换行`，**不是**规范要求的 `调试分号 ';' 必须独占一行`；`x = 1;;` 同理，会报 TwoStatements 而不是 `';;' 已废弃…`。必须在终结检查里对 `Semi` 特判，否则验收台词全错。

**建议**：把“独占行”实现成词法事实（lexer 在发 `Semi` 时校验本行上下文，或给 `Token` 加 `semi_alone: bool`），parser 只做配对/未闭合；并在 §31.4 写明“同行”优先于“非语句位”。若坚持 parser 判定，请在 §3.1 明确“以记号流为准（块注释按空白计）”，否则 `/*x*/ ;` 的实现偏差会长期存在。

**owner**：language-architect（文字）＋ core（实现）。

### B3 `DebugScope.body` 不在 AST 深度/遍历清单里 → 深度上限可被绕过

**规范**：V2-contract §3.3（85–93 行）、§9 `ast`/`parser` 行（382–383 行）；syntax §3.9（AST_DEPTH_LIMIT=10000）。

**事实**：AST 深度上限由 `parser::check_ast_depth` + `DepthNode`（`src/parser.rs:160-358`）实现，**显式逐个产生式列子节点**。新节点必须登记，否则：

```lfz
#42
;
1+1+1+…（100001 个）
;
```

`DebugScope` 的 `body` 不可达 → 深左偏 AST 逃过 10000 层检查 → 求值/析构在 256 MiB 栈上也未必安全（这正是 §3.9 要收口的东西）。同理 `switch` 的 `arms[].body` / `default` 必须登记（虽然分支嵌套通常经块，但**链式表达式仍要计**）。

**建议**：在 §9 `parser` 行显式写“`check_ast_depth`/`DepthNode` 必须把 `DebugScope.body`、`Switch.arms[].body`、`Switch.default` 作为子节点”；core 实现时用 `tests/unit/ast_depth.rs` 追加“范围内长链”正反例（先 RED）。

### B4 顶层 `DebugScope` 的声明与 `export`：modules 与 evaluator 必须同步递归

**规范**：V2-contract §9 `modules`/`graph`/`check` 行（388 行）；interface-contract §31.5（1197 行）；syntax §31.2 第 2 条（1141 行）。

**事实**（两处独立扫描，必须同时改，否则运行时 `invalid_graph`）

- `src/modules.rs:41-67 local()`：只遍历 `program.stmts` 一层；`export` 的 `MissingExport`、import 别名冲突都基于此。
- `src/evaluator.rs:198-230`：模块图自校验同样只遍历一层，`bindings` 不含 `DebugScope` 内声明 → 导出元数据“无效”。
- 而 `src/evaluator.rs:274-276` 的导出取值是 `env.local_index(name)`，顶层范围里的绑定**确实存在**（A1）。

**最小反例**（`lib.lfz`）

```lfz
#42
;
let x = 1
;
export x
```

现状：`modules` 报 `导出名没有顶层声明：x`；若只改 modules 不改 evaluator，则运行期报 `导出元数据无效`。语义上二者都不对（A1 说 `x` 就是模块级绑定）。

**建议**：规范写明“顶层 `DebugScope.body` 对声明扫描**透明**（与 A1 一致），`export` 可以引用其中声明；`enum`/`import`/`export` 本身仍禁止出现在范围内”，并把 modules.rs 与 evaluator.rs 的递归列为同一任务的**成对改动**（跨 owner：core + runtime）。

### B5 顶层 `;` 与 import 顺序（需明示）

`src/parser.rs:512-520`：import 之前只要出现过任何非 `ImportDecl` 语句即 `ImportOrder`。于是

```lfz
#42
;
;
import a from "./a.lfz"
```

是 `SyntaxError`。这可能是想要的行为（模块声明必须最先），但它直接否定 I2“加/删 `;` 只改日志”，也会让“给模块文件顶层插一个范围”变成编译错误。请在 §31.2/§31.3 明示“顶层调试范围也算普通语句，位于 import 之后”；否则实现者两种选择都“合规”。

---

## 3. 实现注意项（P2，可在实现中闭合）

### C1 `_` 与命名实参混用未定义

`x |> f(_, a: 1)`：`_` 是显式位置实参，命名实参却指定同名形参。归 `DuplicateParam` 还是 `PipeArgConflict`？与 B1 一并裁决。

### C2 `break`/`continue` 目标栈与 fn/lambda 边界

契约要求“目标栈区分 loop 与 switch”，但现有 `loop_depth`（`src/parser.rs:99, 1023, 1042`）**在函数体边界不重置**（`parse_fn_body` 839–846、`parse_arrow_fn_body` 873–880 只改 `fn_depth`/`pipe_stack`）。于是：

```lfz
for i in range(1) {
    let g = () => { break }     // 现状：parser 接受（loop_depth 仍为 1）
}
```

引入 switch 帧后，`switch` 分支内的 lambda 里写 `break` 会**先撞到 switch 帧**，报 `switch 不会贯穿，不需要 break`——比现状更错。规范对“λ/函数体是否为 break/continue 边界”沉默。建议明确“函数/lambda 体是 break/continue 屏障”，实现时压 `LoopBarrier` 帧；这会顺带修正一个既有宽松点，属于行为变更，需 spec 背书。

### C3 `replace_placeholder` 必须覆盖 `CallNamed`

`src/parser.rs:1778-1850` 沿可嵌套节点递归替换 `_` 哨兵。新增 `CallNamed` 后若不处理，`x |> f(_, a: 1)` 的 `_` 会以 `Ident("_")` 存活到运行期 → **NameError**（不是 SyntaxError），且 `_` 只可能在实参位，属于必然踩到的路径。

### C4 REPL `Incomplete` 需要 `expected_eof`

`probe_repl_input`（`src/parser.rs:133-145`）只在 `expected_eof` 被置位时返回 `Incomplete`。`UnclosedDebugScope` 在 **EOF** 路径必须置位（`self.expected_eof.set(true)`，参照 `expect`/`unexpected` 的 454–474 行），否则 REPL 输入一行 `;` 会直接报致命错误而不是继续 `...>`。**块内 `}` 路径**则不置位（硬错误），两条路径要分开。

### C5 两条消息的渲染细节未定，逐字断言会卡住

- `函数 {name} 期待 {n} 个参数，得到 {m}；缺少：{names}`（syntax 1349 / V2 368 / semantics 313）——`{names}` 多个名字的**分隔符未定**（`、` 还是 `, `？）。最小用例：`fn f(a,b,c) => a` 调 `f(a: 1)` → 缺 `b`、`c`。
- `函数 {func} 没有名为 '{arg}' 的参数`（V2 367）——`func` 对**匿名 lambda**（`((a) => a)(b: 1)`）取什么？`<fn>`？`<anonymous>`？未定。

建议 architect 各补一句，否则 test-engineer 无法写字节级断言。

### C6 I2 的措辞与既有豁免冲突

I2（V2 14 行）称“加/删 `;` 不改变…程序结果；唯一差异是 stdout 日志”，但：

```lfz
enum E { A = "a" }
```
外层加一对 `;` → `EnumTopLevelOnly`。import 同理（B5）。建议 I2 加限定：“除 §32.2/§31.2 的 enum/import 位置规则外”。

### C7 迁移清单漏项（只列清单，不写测试）

V2 §11“Rust 单测”只点名 lexer/parser/ast/evaluator/env，实际会失败的还有：

| 文件 | 内容 | owner |
|---|---|---|
| `src/formatter.rs:117-118` | fmt 保真单测的 `;;` 字面量（改后 `format_source` 会返回 `InvalidSource`） | tooling-dev |
| `tests/cli.rs:511, 534, 557, 583` | 4 个 `--json` 通道测试直接用 `;;` 源 | tooling-dev |
| `tests/cli_t14.rs:135` | `check` 非执行见证源含 `;;`，改后 check 会 exit 1 | tooling-dev |
| `tests/t14_cli_check.py:127, 196`、`tests/t16b_cli_check.py:64` | 同类 check harness 源 | tooling-dev |
| `tests/t21_cli_fmt.py:57-58` | fmt 夹具 `pipe_dump.lfz` 含 `;;` | tooling-dev |
| `src/error.rs:52,118,902` | `LoneSemicolon` 变体与其严格单测（v2 后无生产者） | core |

`tests/lfz/test_dump.lfz`（10 处）、`examples/life.lfz`（2）、`app/sortviz.lfz`（3）、`docs/guide/ai/examples/02_basics.lfz`（2）已在 §11 列出，但见 C9 的语义问题。

### C8 §12 验收 `grep ";;" = 0` 与“`;;` 负例证据”自相矛盾

V2 §12 第 1 条（447 行）要求 `grep -R ";;" src tests app examples` = 0；同清单第 2 条（448 行）与 T12 行（409 行）又要求“`;;` 迁移消息”有 **unit + 黑盒**证据——这类测试**必须**在源里写 `;;`。建议改为：非测试源（`src` 去 `#[cfg(test)]`、`app`、`examples`、`docs`）为 0；`tests/**` 与 `#[cfg(test)]` 允许 `;;` 仅出现在负例。

### C9 `;;`（可见变量快照）≠ `;`（写入日志）：三个资产不能机械替换

这是最容易在实现后返工的迁移风险：

- `examples/life.lfz:137` 末尾一个 `;;`，意图“打印此刻全部变量”。v2 里单个 `;` 是**开启**，到 EOF 即未闭合；即使补成 `; … ;`，它记录的是**范围内发生的写入**，而此文件此处没有写入 → **零行**。要保留意图只能把开启 `;` 挪到变量声明之前，但那会把整个模拟过程的写入都记进来（容器还会按引用渲染）→ 输出完全不可比。
- `app/sortviz.lfz:47` 注释写“此刻全局仅上方 6 个配置项”；v2 要打印这 6 项必须把开 `;` 放到它们**声明之前**（其中部分在 `fn`/参数解析里，标签会变成 `fn <名>`），且 `optionIndex += 2` 之类写入也会入账 → sortviz 的**自检与证据基线必须重跑/重写**。
- `docs/guide/ai/examples/02_basics.lfz:19` 同型。

建议：把 §11 的“`;;` 改为 `;` 范围”改成“**重写**为等价的可观察行为（多数情况下直接删除 `;;` 并保留既有 `print`）”，并明确 sortviz 输出基线刷新由 app-dev 负责、证据由 verifier 复核。

### C10 V2 §4.1 的内联示例本身违反 §3.1

118 行示例 `if c { ; let t = 1 ; }` 被用来论证“`binds_locals` 必须递归进 `DebugScope.body`”。结论正确，但该写法在 §3.1 下**非法**（`;` 与 `{`、`let` 同行）。建议改成多行示例，避免 runtime 实现者据例以为“行内 `;` 合法”。

---

## 4. 低危 / 精确性（P3）

- **C11 插值 `:` 深度的表述不一致**：规范正文 `syntax.md` §2.8（236 行）与 A15（422 行）写的是“**花括号 depth == 1** 且 `(`/`[` 深度为 0”；V2-contract §2（59 行）与 §7.3（347 行）只写“`(`/`[` 深度 0”。照后者字面实现会让**既有** `"${{x:y}}"`（struct 字面量里的 `:`，`src/lexer.rs:1321` 测试）被误判为格式说明符 → 现测回归。实现以 §2.8 为准；建议 V2 §2/§7.3 补“花括号 depth==1”。（`lexer.rs:399` 现为 `interp_depth()==Some(1)`，需再加 `(`/`[` 计数。）

- **C12 §3.3 的块位置清单漏 `enum <Name>`**：284 行列了 struct/switch 等，未列 enum 成员表与 case/default 体块。严格按“其余一切 `{` 是 struct 字面量”会得到矛盾读法；建议补两项（也顺带确认 `enum E\n{ … }` 与 `case 1\n{ … }` 依 §3.5 允许换行）。

- **C13 `case` 周边换行与错误消息未定义**：`case` 与常量之间、`case_arm` 之间、`default` 与体块之间、`default` 与前一个 arm 同行等；以及“两 arm 同一行”“arm 位置出现非 case/default 记号”没有对应消息（§8 表无）。另：`case -9223372036854775808` 需要复用 `parse_unary` 的 i64::MIN 特判（`src/parser.rs:1276-1283`），否则会先撞 `IntegerOutOfRange`。

- **C14 `CaseValue` 无 span**：`EnumMember { enum_name, member }`、`Int(i64)`、`Str(String)` 都不带位置，运行期 `CaseBaseNotEnum` / `枚举没有成员` / `DuplicateCaseValue` 只能指向 `SwitchArm.span`（`case` 关键字）。若 test-engineer 要精确到 `E.M`，需在 AST 加成员/基名 span（属冻结 AST 变更，趁 B1 一起改最省）。

- **C15 enum 与 `let` 重声明**：`enum E {…}` 之后 `let E = 1` 是允许（遮蔽）还是 `EnumRebind`/重复声明错误？`E = 1` 已定为 `EnumRebind`；`let` 路径未定。另 `enum E` 与 `fn E`/`struct E` 同名亦未定（`modules::local` 现在对同名只做 `HashSet::insert`，不报错）。

- **C16 `switch <expr>` 后换行**：§3.3 把“switch 的分支表”列为 block-required 位置，§3.5 说块前可跳过换行 → `switch x\n{ … }` 合法；但 §32.4 EBNF 写作 `"switch" , expression , "{"` 看起来必须同行。建议在 §32.4 补一句“`{` 前允许换行（§3.5）”。

- **C17 `LzError::FieldEnum` 是新增 `LzError` 变体**：`error.rs` 的 `class_name`/`message`/`span` 三个穷尽 `match`（406/429/460 行）要同步；`cli.rs`/`evaluator.rs` 中若存在穷尽 match 会一起编译失败。这与 T30 的“新变体=跨 owner 接缝”同型，**属预期接缝**，但应在任务书里写成显式交接项，避免有人用空分支追编译绿。

---

## 5. 已核对“无阻塞”的点（正向确认）

1. **词法**：`;` 现已是单字符 `Semi`（`src/lexer.rs:694`），`;;` 只是二字符最大匹配（651 行）→ 删一行即可回到“两个 SEMI”；`TokenKind::Dump` 可整体删除（lexer 83–84、parser 580–584/1948、ast 157–160 及其测试）。
2. **关键字**：`switch`/`enum` 复用现有 `Reserved(&'static str)` 机制（`src/lexer.rs:624-637`、`token_desc` 1926 行）即可获得“保留字不可作 `r.switch`/成员名”的正确行为，`case`/`default` 保持 `Ident` 实现上下文关键字——与 §2.6（197–201 行）完全相容；仓库现有 `.lfz` 无 `switch`/`enum` 标识符（已全仓检索）。
3. **AST 形状**：`DebugScope { body: Vec<Stmt>, close_span }`、`EnumDecl`、`ExprKind::Switch{arms,default}`、`CallNamed` 都能用现有 `Spanned`/`Block`（`ast.rs:283-289`）表达，无递归尺寸问题；删除 `Dump` 后 `ast.rs:33 use crate::env::ScopeId` 可一并删除——**core 不再依赖 runtime 的 env**，边界更干净。
4. **parser 结构**：`parse_stmt_seq(top_level)` 已在 Program/块复用（501–533 行），加一个“遇到同层 `;` 即停”的模式即可实现 §3.2 配对；“嵌套只能经块”由该函数天然分层保证。`;` 出现在表达式位会落到 `parse_primary` 的 `_ => unexpected("表达式")` → `这里期待 表达式，但得到 ';'`，与 §31.4 第 5 行一致。
5. **switch 位置**：`parse_unary` 已是 `if`/`fn`/lambda 的分派点（`src/parser.rs:1270-1315`），加 `KwSwitch` 分支即可；`NO_BRACE_LITERAL` 现由 `cond_restrict + group_depth` 实现（1084–1103 行），`parse_cond` 可直接复用于被匹配位，A6/A28 语义自动成立；不作后缀基（A26）也自动成立。
6. **enum 顶层**：`parse_stmt_seq` 的 `top_level` 标志与 §32.2 要求同构（REPL cell 顶层同样走 `true`）；`modules::local` 只需加 `EnumDecl` 一行到 `all`/`bindings`。
7. **命名实参解析**：`parse_args`（1596–1617 行）现被 call/array 共用；新增 `parse_call_args` 返回 `(Vec<Expr>, Vec<NamedArg>)`、`array_lit` 继续用旧函数，即可满足 §7.1“数组不收命名”。`IDENT` + `:` 前瞻判定无语法歧义（LFZ 无三元运算符）。
8. **消费者**：`check` 只 `lex → parse →（有模块声明才 build_graph）`（`cli.rs:668-704`），不执行、不查 arity，符合 §4.5/§33.4；`fmt` 只按 lexer 布局改空白（`formatter.rs:13-34`），`;` 行是 CODE 行，无需新规则；REPL 每 cell 执行前用 `probe_repl_input` 判 `Incomplete`（`cli.rs:1382`），“范围不能跨 cell”天然成立。
9. **错误体系**：interface-contract §10.4（109–124 行）给了完整内部变体清单与承载枚举，V2 §8 与 semantics §8.1 的消息**逐条一致**（含 `;;` 迁移消息、enum/switch/kwargs/ValueError/FieldError）；class 集合不变（仍 12+基类）。
10. **AST 消费者清单**：全仓 `ExprKind::Call` 的匹配点已定位（`parser.rs:302,1754-1771,1778+`、`evaluator.rs:1291-1294,1384,1525`），新增 `CallNamed` 的编译失败点可预测；`eval_push_assignment` 的两处 `ExprKind::Call` 是 `matches!`/`let-else` 守卫，不会 panic。

---

## 6. 可实施性结论（core 侧）

**若 B1 按方案 A 落地、B2–B5 各补一句规范**，core 侧工作可按下列顺序完成（每步先 RED 测试、再实现、再补齐消费者；沿用 T30 的“正常 crate 错误枚举 RED → GREEN”与 `tests/unit/` 前端隔离两条证据线）：

1. `error.rs`：删 `LoneSemicolon`，加 §10.4 全部变体（含 `LzError::FieldEnum`），消息逐字对齐 §8.1；同步三条穷尽 match 与严格单测。
2. `ast.rs`：删 `Dump` + `env::ScopeId` 依赖；加 `DebugScope` / `EnumDecl` / `Switch` / `CallNamed`（含 B1 的管道字段）与遍历辅助。
3. `lexer.rs`：删 `Dump` 合并规则；加 `switch`/`enum` 保留字；`INTERP` 增 `(`/`[` 深度（保留 brace depth==1）；落 `;` 独占行事实（B2 裁决后）。
4. `parser.rs`：`;` 配对（`parse_stmt_seq` 加“停在同层 `;`”模式）＋三/四类诊断；`enum` 顶层（`parse_stmt` 需知 top_level）＋成员唯一性；`switch` 表达式（`parse_unary` 分支 + `parse_cond` + 专用分支表循环）；`break` 目标栈（含 fn 屏障，C2）；命名实参 `parse_call_args`；`DepthNode` 覆盖新节点（B3）；管道脱糖/`replace_placeholder` 覆盖 `CallNamed`（B1/C3）；REPL `expected_eof`（C4）。
5. `modules.rs`：`EnumDecl` 入声明集；顶层 `DebugScope` 递归（B4，与 runtime 成对）。
6. `cli.rs` / `formatter.rs`：只改调用点与夹具，无结构改动。

**主要不可控点只剩 runtime 一侧**（`Value::EnumNs`、`Env.label`、`Journal`/屏障、`binds_locals` 递归、switch 求值、kwargs 绑定、`CapturedVar.home_label`）——不在本评审结论内。

---

## 7. 未覆盖（本轮不评审）

- runtime 侧：`Env.label`/`child_labeled`、捕获 home 标签、屏障弹帧（含 `?` 早退）、`binds_locals` 递归、写入钩子位置、`Value::EnumNs` 全部算子、switch 标签求值与重复检测时序、kwargs 绑定与求值顺序、`render_debug` 通道与 `--json`。
- 记账语义（§4.3 表、T17/T26–T29）与 A1 透明性的**运行期**证据。
- 性能（R-304 全窗、无范围零分配微基准）。
- 黑盒矩阵 T1–T29、coverage-matrix、REPORT 的改法（test-engineer）。
- 指南/skill/PPT/qa-prep 的文案迁移与 sortviz 基线刷新（docs-writer / ai-dx / app-dev / ppt-presenter）。

---

## 8. 评审证据（只读）

- 规范：`docs/spec/V2-contract.md` 全文；`syntax.md` 1122–1349、404–441、160–250、251–310；`semantics.md` 16–43、260–324、566–600；`interface-contract.md` 95–154、1141–1282。
- 源码（只读）：`src/lexer.rs` 20–155、300–505、600–708；`src/parser.rs` 40–130、160–358、425–624、774–1077、1110–1425、1469–1512、1592–1639、1745–1850、1920–1964；`src/ast.rs` 80–165、280–320、311–389、420–448；`src/error.rs` 20–143、400–475；`src/modules.rs` 1–70；`src/evaluator.rs` 193–242、274–276、1291–1300、1381–1397；`src/formatter.rs` 1–152；`src/cli.rs` 630–704、1370–1395。
- 资产/测试（只读检索）：`examples/life.lfz:137`、`app/sortviz.lfz:47`、`docs/guide/ai/examples/02_basics.lfz:19`、`tests/lfz/test_dump.lfz`、`tests/fixtures/single_semi.lfz`、`tests/cases.json:9`、`tests/cli.rs`、`tests/cli_t14.rs:135`、`tests/t14_cli_check.py`、`tests/t16b_cli_check.py`、`tests/t21_cli_fmt.py`。
- 未执行：`cargo`/`lfz`/测试（任务书禁止实现；本报告为静态可实施性判断）。
