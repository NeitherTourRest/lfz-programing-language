# V2 前端实现报告（core-dev：lexer / parser / AST / error / modules）

> 基线：分支 `v2-language-identity`，HEAD `75faa0d`（V2 spec v2.0.2 已冻结）。
> 范围：只改 `src/error.rs`、`src/ast.rs`、`src/lexer.rs`、`src/parser.rs`、`src/modules.rs`、`tests/unit/{main,messages_v2}.rs`、本报告与本人 STATUS/JOURNAL。
> 未改：`env/value/evaluator/builtins/lib/cli/formatter/csv`、旧 LFZ 测试、spec、需求、看板；未提交/未委派。
> 结论：**前端 6 步全部完成**；隔离 harness **323/323** 全绿；错误消息正常 crate 阶段 **11/11** + 旧 `error::` **28/28**；完整 crate 只剩 **3 个 evaluator-owned 接缝错误**（预期 E0004/E0599/E0063），已停写交 runtime。

---

## 1. 证据总览

| 步骤 | RED（未实现/未升级） | GREEN（实现后） | 日志（`Temp/V2/core-front/`） |
|---|---|---|---|
| 1 error.rs | 正常 crate 编译 RED：**31 errors**，EXIT 101 | **11 passed / 0 failed**（`tests/unit/messages_v2`）；旧 `error::` **28 passed / 0 failed** | `step1-error-red.txt` / `step1-error-green.txt` / `step1-error-regression.txt` |
| 2 ast.rs | 隔离 harness 编译 RED：**24 errors**（缺 `DebugScope/EnumDecl/Switch/CallNamed/Block.label`） | **6 passed / 0 failed**（AST 形状/标签/Sync） | `step2-ast-red.txt` / `step2-ast-green-run.txt` |
| 3 lexer.rs | 编译 RED：**5 errors**（`Token.semi_alone` 缺失、`Dump` 未覆盖等） | **12 passed / 0 failed**（6 AST + 6 lexer） | `step3-lexer-red.txt` / `step3-lexer-run.txt` |
| 4 parser.rs | 编译 RED：**18 errors**（旧 parser 对新 AST/lexer/error 不兼容：`Dump`/`LoneSemicolon`/`Block.label`/`semi_alone`/`env`） | **29 passed / 0 failed** | `step4-parser-red.txt` / `step4-parser-run.txt` |
| 5 modules.rs | 运行 RED：**31 passed / 3 failed**（`export` 范围声明、`EnumDecl` 导出、scope 声明参与 import 冲突） | **34 passed / 0 failed** | `step5-modules-red.txt` / `step5-modules-run.txt` |
| 全量 harness | — | **323 passed / 0 failed**（含原 ast/lexer/parser/modules/loader/source/span 内测） | `final-harness.txt` |
| 完整 crate | 预期接缝：**3 errors**（见 §6） | — | `full-crate-check.txt` |

**隔离 harness 命令（可复现）**

```powershell
$root=(Get-Location).Path
$bin=Join-Path (Join-Path (Split-Path $root -Parent) 'toolchain') 'rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin'
$env:RUSTUP_TOOLCHAIN='1.90.0-x86_64-pc-windows-msvc'
$env:RUSTUP_HOME=Join-Path $root 'Temp\T30\rustup-home'
$env:CARGO_MANIFEST_DIR=$root
& (Join-Path $bin 'rustc.exe') --edition 2021 --test Temp/V2/core-front/harness.rs -o Temp/V2/core-front/front-tests.exe
Temp/V2/core-front/front-tests.exe --test-threads=1
# → test result: ok. 323 passed; 0 failed
```

**Step 1 正常 crate 命令**

```powershell
$env:CARGO_HOME=Join-Path $root 'Temp\T30\cargo-home'
$env:CARGO_TARGET_DIR=Join-Path $root 'Temp\T30\target'
$env:RUSTC=Join-Path $bin 'rustc.exe'; $env:PATH="$bin;$env:PATH"
& (Join-Path $bin 'cargo.exe') test --offline --release --test unit messages_v2
& (Join-Path $bin 'cargo.exe') test --offline --release --lib error::
```

> 说明：step 2 起 `tests/unit` 目标无法再编译（它链接完整 `lfz` lib，而 lib 因 evaluator 未接线报 E0004）。这是**预期的跨 owner 接缝**，不是被掩盖的失败；step 1 的 GREEN 日志产生于 AST 改动之前，记录在案。

---

## 2. 实现内容（按文件）

### 2.1 `src/error.rs`
- 删除 `SyntaxMsg::LoneSemicolon`（v1 文案）与其严格单测。
- 新增 `SyntaxMsg`：`DebugSemiNotAlone`、`LegacyDoubleSemi`、`UnclosedDebugScope`、`EnumTopLevelOnly`、`EnumDuplicateName{name}`、`EnumDuplicateValue{value}`、`EnumValueNotString`、`SwitchDefaultNotLast`、`SwitchBreakInArm`、`CaseValueNotConst`、`NamedAfterPositional`、`DuplicateNamedArg{name}`、`DuplicateParamName{name}`、`SelfNamedArg`、`NamedValuePlaceholder`。
- 新增 `TypeMsg`：`SwitchScrutineeNotScalar{t}`、`CaseBaseNotEnum{name}`、`EnumMemberImmutable{enum_name,member}`、`EnumRebind{name}`、`ImportRebind{name}`、`BuiltinNoNamedArgs{name}`、`UnknownNamedArg{func,name}`、`DuplicateParam{name}`、`PipeArgConflict{name}`、`NamedArgArity{name,n,m,missing}`（`{names}` 用 `、`、按声明序）。
- 新增 `ValueMsg`：`SwitchNoMatch{value:String}`、`DuplicateCaseValue{value:String}`（**只存渲染后的 String**，满足 `Eq`）。
- 新增 `LzError::FieldEnum{enum_name,name,span}`（class 仍 `FieldError`）+ `field_enum()` 构造器；`class_name/message/span` 三处穷尽 match 同步。
- 消息逐字对齐 `V2-contract §8` / `semantics §8.1`；13 个具体错误类不变。

### 2.2 `src/ast.rs`
- 删除 `use crate::env::ScopeId`（AST 不再依赖 runtime env）、删除 `StmtKind::Dump`。
- 新增 `StmtKind::DebugScope{body:Vec<Stmt>, close_span}`、`StmtKind::EnumDecl(EnumDecl)`、`EnumMember`。
- 新增 `ExprKind::Switch{scrutinee,arms,default}`、`SwitchArm`、`CaseValue{kind,span}`、`CaseValueKind`。
- 新增 `ExprKind::CallNamed{callee,args,named,pipe}`、`NamedArg{name,name_span,value}`、`PipeInjection::LastParam(Box<Expr>)`。
- `Block` 增只读 `label: Arc<str>`；新增 `Block::new(span, stmts)`（按 `{` 的 1-based 行:列预计算 `block L:C`）。`Block`/`Program` 保持 `Send+Sync`。

### 2.3 `src/lexer.rs`
- 删除 `TokenKind::Dump` 与 `;;` 二字符最大匹配：`;` 恒为单字符 `SEMI`（`;;` = 两个 SEMI）。
- `switch` / `enum` 作为保留字（`Reserved`）；`case`/`default` 保持 `Ident`（上下文关键字）。
- `Token` 增 `semi_alone: bool`；lexer 发射 `Semi` 时按 §31.1 计算：本行前缀无其它非空白（`line_has_code`，每个 `\n` 重置，含块注释内）、后缀只允许空白 / **闭合**块注释 / 尾随 `//`；未闭合块注释返回 `false` 并由主扫描报 `UnterminatedBlockComment`（词法错误优先）。
- `INTERP` 模式改为 `{braces, parens, brackets}`；`:` 仅在 **braces==1 且 parens==0 且 brackets==0** 时切 `FORMAT_SPEC`（保留既有 `"${{x: 1}}"` 与 `${x:>5}`）。

### 2.4 `src/parser.rs`
- `;` 独占行/配对：
  - `parse_stmt_seq` 语句位 `Semi`：`!semi_alone` → 同行/迁移错误（优先）；否则开启 `parse_debug_scope`。
  - `parse_debug_scope`：同层第一个 `Semi` 关闭；EOF（置 `expected_eof` 供 REPL）/`}` → `UnclosedDebugScope`（span=开启 `;`）；范围内 `import`/`export` → `ModuleDeclTopLevel`。
  - `expect_stmt_terminator`：语句后遇 `Semi` 先走独占行诊断，**不报** `语句之间必须有换行`。
  - `expect()` / `unexpected()` 对同行 `;` 统一拦截（覆盖 `f(a; b)` 等非语句位）。
- `enum`：仅 `parse_stmt(top_level=true)`（Program / REPL cell 顶层）；成员值必须非插值字符串；名字/值解析期唯一；`enum E { }` 合法；支持 `{` 前换行。
- `switch`：`ExprKind::Switch`（`unary` 层）；被匹配位复用 `parse_cond`（NO_BRACE_LITERAL）；`{` 前允许换行；分支体块；`default` 至多一个且必须最后；分支间 ≥1 NEWLINE；`case` 常量支持 int（含 `-` / 进制 / `i64::MIN`）、非插值 string、`true`/`false`/`nil`、`IDENT.IDENT`；`IDENT.IDENT.IDENT` / 表达式 / 浮点 → `CaseValueNotConst`；`CaseValue.span` = 标签首字符、`SwitchArm.span` = `case`。
- `break`/`continue` 目标栈：`Loop` / `Switch` / `Barrier`。`break` 先遇 `Switch` → `SwitchBreakInArm`；`continue` 越过 `Switch`；函数 / lambda 体压 `Barrier`（不再误穿外层循环，也不再误撞 switch 帧）。
- 命名实参：新 `parse_call_args`（位置在前、命名在后、重复名、`self:`、命名值内 `_` 拒绝）；`array_lit` 继续用 `parse_args`（不收命名）。
- 管道：`desugar_pipe` 对 `CallNamed` 生成 `pipe=Some(LastParam(left))`；有 `_` 时替换为位置实参（`pipe=None`）；纯 `Call` 保持 v1 追加末参。`replace_placeholder` 递归 `CallNamed.args/named[].value/pipe`、`if`/`switch`（含分支块与语句内嵌套调用），修复 v1 遗留的“`_` 藏在 if/switch 实参中不被替换”。
- `parse_cond` 修正：条件表达式自身的“最外层”不再被外层 `(`/`[` 的 `group_depth` 抑制（`f(if c {…} else {…})` 由此可解析）。
- `parse_params` 形参重名 → `DuplicateParamName`。
- AST 深度：`DepthNode` 覆盖 `DebugScope.body`、`Switch.arms[].body`、`Switch.default`、`CallNamed.args/named[].value/pipe`（新增 `DepthNode::Arm`）。

### 2.5 `src/modules.rs`
- 新增 `top_level_decls()`：Program 直接语句 + **顶层 `DebugScope.body` 透明展开**（不递归普通块）。
- `local()` 改用它：`EnumDecl` 进入声明集/导出可见；顶层范围声明对 `export`/import 冲突透明；`ImportOrder` 仍由 parser 保证（顶层范围算普通语句）。
- runtime `validate_execution_graph` 的成对递归**不在本切片**（见 §7 交接）。

---

## 3. AST 形状（core → runtime 交接物）

```rust
// 语句
StmtKind::DebugScope { body: Vec<Stmt>, close_span: Span }   // Stmt.span = 开启 ';'
StmtKind::EnumDecl(EnumDecl)
struct EnumDecl { span: Span, name: String, name_span: Span, members: Vec<EnumMember> }
struct EnumMember { name: String, name_span: Span, value: String, value_span: Span }

// 表达式
ExprKind::Switch { scrutinee: Box<Expr>, arms: Vec<SwitchArm>, default: Option<Block> }
struct SwitchArm { value: CaseValue, body: Block, span: Span }   // span = 'case'
struct CaseValue { kind: CaseValueKind, span: Span }             // span = 标签首字符
enum CaseValueKind { Int(i64), Str(String), Bool(bool), Nil, EnumMember { enum_name: String, member: String } }

ExprKind::CallNamed { callee: Box<Expr>, args: Vec<Expr>, named: Vec<NamedArg>, pipe: Option<PipeInjection> }
struct NamedArg { name: String, name_span: Span, value: Expr }
enum PipeInjection { LastParam(Box<Expr>) }

// 块
struct Block { span: Span, stmts: Vec<Stmt>, label: Arc<str> }    // label = "block L:C"
```

不变量：`CallNamed.span == callee.span`（普通调用同规）；`DebugScope.body` 的声明落在包围作用域（A1）。

---

## 4. 隔离 harness（`Temp/V2/core-front`）

- `harness.rs` 用 `#[path]` 编译**真实** `span/error/loader/source/lexer/ast/parser/modules`，不含 evaluator/value/env/builtins/cli。
- `evaluator::on_eval_stack` 为**同形替身**：真实 256 MiB 作用域线程 + `Transfer<T>` 单线程移交（线程创建失败退化当前栈），使 parser 的深嵌套/深 AST 测试与生产同栈行为一致。
- `front_tests.rs`：34 个 v2 定向测试（AST 形状 6、lexer 6、parser 17、modules 5）。
- 限制（明确）：不含求值/CLI/黑盒/性能；模块测试用内存 `ParsedEntry`（`local()` 在解析 import 目标之前运行，不需要磁盘夹具）；compile-RED 代表“新测试需要的 API/节点尚不存在”，不是行为级单测 RED。

---

## 5. 与 v2.0.2 评审闭合项对应

| 评审项 | 本切片状态 |
|---|---|
| B1 管道 + 命名实参 | `CallNamed.pipe` + `LastParam`；`x |> f(a:1)` / `x |> f(_,a:1)` / `x |> f(1)` / 零参 / 内置（运行期拒绝）/ 方法 / lambda 的 AST 与脱糖均按 §33；绑定算法留给 runtime |
| B2 `;` 独占行 | lexer 算 `semi_alone`（块注释按空白）；parser 只消费；同行优先于位置错误；终结检查特判 |
| B3 AST 深度 | `DepthNode` 覆盖 DebugScope/Switch/CallNamed；10000/10001 边界有测试 |
| B4 modules 递归 | `local()` 透明展开顶层 DebugScope + `EnumDecl`；`export` 可见；import 冲突可见 |
| B5 import 前 `;` | parser 报 `ImportOrder`（测试） |
| C5 `{names}`/匿名名 | 消息实现 `、` 分隔 + `<fn>`（runtime 传参时使用） |
| C7/C8/C9 迁移 | 见 §8（只列，不改） |
| C11 插值 `:` | 按 braces==1 + parens/brackets==0 实现，既有 `"${{x: 1}}"` 回归保留 |
| C13 `case` 常量 | 支持 `-i64::MIN`；`case 1+1` / 三段 → `CaseValueNotConst` |
| C14 `CaseValue.span` | 已加 |
| C2 break 屏障 | 函数/lambda 体 `Barrier`；switch 帧专用错误 |
| `_` in named value | `NamedValuePlaceholder`（新增内部变体，消息见 §8） |

---

## 6. 完整 crate 状态（明示接缝，未追绿）

`cargo check --offline --release` → **3 errors / EXIT 101**（全部 evaluator-owned，未加空分支）：

- `src/evaluator.rs:1130` — `StmtKind::Dump` 已删除（E0599）→ runtime 改 `DebugScope` 处理。
- `src/evaluator.rs:1257` — `Block` 缺 `label` 字段（E0063）→ runtime 用 `Block::new` 或补 label。
- `src/evaluator.rs:1480` — `ExprKind` 新增 `CallNamed`/`Switch` 未覆盖（E0004）→ runtime 绑定/求值。

因此：**不声称完整 crate/CLI/黑盒/产品全绿**；`tests/unit` 目标在当前树不可编译，属同一接缝。

---

## 7. 交接清单

### runtime（evaluator / env / value / builtins）
1. `env`：`Env.label: Arc<str>` + `child_labeled()`；`BindingKind` 九种（`Self` 不占 Env 槽）；`local_kind()`；`CapturedVar` 由元组改为携带 `kind`+`home_label: Arc<str>`；`for` 每轮 `child_labeled(body_block.label)`；struct 默认值 scope 取所在 env 标签。
2. `evaluator`：
   - `exec_stmt` 对 `DebugScope` **跳过自身 `poll`**；进入压 `Region`，闭合弹出且仅在 `Flow::Value` 时打印（`print` 同通道，失败 `LfzError::Io`，span=`close_span`）；`Return/Break/Continue/Err` 及各 `?` 路径必须弹栈。
   - fn/lambda/方法体：**仅当 `debug` 非空**压 `Barrier`；struct 默认值求值压 `Barrier`。
   - 写入钩子按 `BindingKind` 过滤（Let/Var/Param/For 记；Fn/Struct/Enum/Import/Self 不记；import 根容器写入不记）；`EnumRebind`/`ImportRebind`。
   - `ExprKind::CallNamed`：求值序 callee→args→pipe→named；绑定序 positional→named→pipe；`UnknownNamedArg`/`DuplicateParam`/`PipeArgConflict`/`BuiltinNoNamedArgs`/`NamedArgArity`（`m`=位置+管道+命名，missing 声明序，`、` 连接，匿名 `<fn>`）。
   - `ExprKind::Switch`：被匹配值一次 + 标量检查；标签按源码序解析（未定义→NameError，非 enum→`CaseBaseNotEnum`，缺成员→`FieldEnum`，span=`CaseValue.span`）；`HashSet` 重复检查（后出现者 span）；首匹配、无贯穿；无匹配→`SwitchNoMatch`（值已渲染 String）；每臂新作用域。
   - `EnumDecl` 执行：不可变 `Enum` 绑定；`E.M`/`E["M"]`；`E`/`E.M` 赋值错误；enum 名可被同层后续 `let/fn/struct` 遮蔽。
   - 删除 `StmtKind::Dump` 分支、补 `Block.label`、补 `CallNamed`/`Switch` 穷尽。
   - `validate_execution_graph`：与 `modules.local` **成对递归** `DebugScope.body` + 收 `EnumDecl`（否则导出元数据无效）。
3. `value`：`Value::EnumNs`、`<enum E>` 显示、`type_name=="enum"`、同一性 `==`、字段/下标、不可变错误。
4. `builtins`：`len`/`has` 识别 enum；内置命名实参拒绝在实参求值后、arity/类型检查前；调试写通道（`write_dump`→`write_debug`）。

### tooling
- `Token` 新增 `semi_alone` 字段：`formatter` 的整 token 比较仍成立（同源两次 lex）；`fmt` 夹具/单测中的 `;;` 需迁移（`src/formatter.rs`、`tests/t21_cli_fmt.py`）。
- REPL：`probe_repl_input` 已对未闭合 `;` 返回 `Incomplete`（parser 置 `expected_eof`），`cli` 无需结构改动。
- `tests/cli.rs`、`tests/cli_t14.rs`、`tests/t14_cli_check.py`、`tests/t16b_cli_check.py` 中的 `;;` 源需迁移；`fmt` 的 `format_source` 不得因 v2 `;` 返回 `InvalidSource`。
- `tests/unit` 目标在 runtime 接线并整库可编译后重新纳入 `cargo test`。

---

## 8. 旧 `;;` 资产迁移清单（只列，本切片未改）

| 文件 | 动作 |
|---|---|
| `tests/lfz/test_dump.lfz` | 重写为 v2 调试范围（文件名保留） |
| `tests/fixtures/single_semi.lfz` | 保留（v2 仍是未闭合 `SyntaxError`） |
| `tests/cases.json` | 仅断言类名（`single_semi` 不受影响）；新增 v2 负例由 test-engineer 负责 |
| `examples/life.lfz`、`app/sortviz.lfz`、`docs/guide/ai/examples/02_basics.lfz` | **重写而非替换**（`;;` 是快照、`;` 是写入日志）；sortviz 重跑自检/证据基线 |
| `src/formatter.rs`、`tests/cli.rs`、`tests/cli_t14.rs`、`tests/t14_cli_check.py`、`tests/t16b_cli_check.py`、`tests/t21_cli_fmt.py` | 迁移 `;;` 源/夹具 |
| `docs/guide/**`、skill、slides | 重写 `;;` 章节，新增三项 |
| `docs/reports/**`、`tests/evidence/**` | 不改写（历史） |

---

## 9. 残余 / 说明（P2/P3）

1. **`NamedValuePlaceholder` 变体**：V2 §8 有消息、interface §10.4 未列；已按 §8 新增内部变体（不新增错误类）。
2. `CaseValueNotConst` 对 “常量后跟非 `{`”（如 `case 1 + 1`）报在**标签起始 span**；`IDENT.IDENT.IDENT` 亦同（§6.1 规定 `CaseValue.span` 用于定位）。
3. `switch` 分支间 ≥1 NEWLINE：同层两臂同行报 `语句之间必须有换行`（§8 未给专用消息）。
4. `EnumMemberImmutable` 的 `member` 字段按契约保留但消息只用 `enum_name`。
5. `error.rs` 的迁移消息字面量本身含 `;;`（规范要求），属 §12 零命中的**规范例外**（与 `docs/spec` 同类）。
6. `parse_cond` 的 `group_depth` 归零修正会顺带修复 v1 的 `f(if c {…} else {…})` 解析（建议 test-engineer 补一条黑盒正例）。
7. `switch` 的 `break` 屏障修正也改变了“lambda 内 break 穿过外层循环”的旧宽松行为（v2 规范 §32.5 #7 要求）。
8. 深 AST 大栈测试在 harness 内通过（`Transfer` 替身）；正式 `cargo test` 的 `tests/unit/{ast_depth,nesting_depth}` 待整库可编译后回归。

---

## 10. Git / 证据

- `git diff --check -- src tests` → **exit 0**。
- `git status --short -- src tests` → 仅 `M src/{ast,error,lexer,modules,parser}.rs`、`M tests/unit/main.rs`、`?? tests/unit/messages_v2.rs`。
- `git diff --stat -- src tests` → `6 files changed, 1191 insertions(+), 214 deletions(-)`。
- 原始日志：`Temp/V2/core-front/*.txt`（step1–step5 RED/GREEN、`final-harness.txt`、`full-crate-check.txt`、`wip/` 备份）。
- 未提交、未委派；已停写，等 team-lead 派 runtime。
