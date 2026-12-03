# T30-05C 前端实施计划（只读 preflight，2026-12-03）

> **实施者**：后续续此会话的 core-dev；本轮只核查、未编辑或编译源码。执行时按 TDD 先 RED 再 GREEN；runtime/tooling 单一写者仍须分别完成其消费端，不能把“前端可解析”冒充“语言可执行”。

**目标**：按 `docs/spec/T30-contract.md` §1/§2/§6/§8、`syntax.md` §30、`semantics.md` §30、`interface-contract.md` §30 实现 `RecordDecl` 的 AST/解析/诊断/静态模块声明，并清楚隔离与运行时的编译接缝。当前看板 T30-05C 待办；05A 基础接口已落盘、05B `src/csv.rs` 正由 runtime 独立开发；不复用旧 726/731 声称本切片通过。

## 文件与编译接缝

| 文件/位置 | 单一写者 | 精确工作及新增变体后的风险 |
|---|---|---|
| `src/ast.rs:87-161` | core | 加 `StmtKind::RecordDecl { bindings: Vec<RecordBinding>, init: Expr }`；`RecordBinding { pub name:String, pub name_span:Span, pub type_span:Span, pub expected:RecordType }` (`Clone,Debug,PartialEq`)；`RecordType::{Int,Float,String,Bool}` (`Clone,Copy,Debug,PartialEq,Eq`)。stmt span 是 `let`，两个成员 span 分别是相应 IDENT 首字符。旧 `all_statement_kinds_constructible` 要纳入新节点。 |
| `src/parser.rs:264-286,695-713` | core | `DepthNode::Stmt` 是穷尽 match，增加变体立即 **E0004**：`RecordDecl` 只走 `init` 子表达式；`parse_decl` 仅当 `let` 后 `{` 进入模式，`var {` 沿旧 `UnexpectedToken(expected="变量名")`；Soft 花括号与 SIG `=`/RHS；REPL EOF 与非法立即错误。`src/lexer.rs` token 仍为 Ident，不增全局关键字。 |
| `src/error.rs:27-137,143-185,194-212,216-331` | core | 增 SyntaxMsg::{RecordDuplicate,RecordType}、TypeMsg::{RecordSource,RecordField,CsvConfigType}、ValueMsg::{CsvConfig,CsvPathNul,CsvData}、OverflowMsg::CsvSum；逐一补对应 `message()` 穷尽 match，否则 **E0004**；保旧 13 类与 `LzError` 外形；精确模板见契约 §6，非 E-xxx 编码。 |
| `src/modules.rs:40-64` | core | `local()` 的 `all` 对模式全部名字插入，`seen/imported` 按每个 `name_span` 检查 import 冲突；export 可先引用后文解构，import 同名冲突定位字段名字。现有 `binding: Option<(&String,Span)>` 只容单个，必须改成逐名字迭代；`module_declaration_span` 不变。 |
| `src/evaluator.rs:198-213,1010-1066,1077-1089,1932` | runtime | `exec_stmt_inner` 穷尽 match **必报 E0004**；由 runtime 增真实 RHS 单次求值、不可变借用/类型与字段检查、native-only 提交前 poll、`Env::define_immutable_batch`。`validate_execution_graph` 两处模式需纳入全部名字、手造空/重名拒绝及 import/export 防御（现 `_`/`None` 会静默漏）；`exec_while` 直接声明检查要加入新变体，否则每轮绑定泄漏；attempt 白名单新增 `OverflowMsg::CsvSum`。自由名/闭包捕获、调试名字的实际所有者亦须 runtime 核查，不能只让 Rust 编译通过。**core 不改本文件。** |
| `src/formatter.rs:13-45`、`src/cli.rs:1382,1411` | tooling | formatter 是 lexer layout + 再解析、无 StmtKind match，暂不因新变体产生 E0004；需验 `fmt` token/列/span 保真与 REPL probe 续行。CLI 仅消费 parser/模块探针，不新增语法处理。`src/lib.rs:6-32` 中 CSV 模块注册由 tooling 独占；新内置 evaluator/builtins 由 runtime 接入。 |

实际 `StmtKind` 穷尽匹配主要在 `parser.rs:266` 与 `evaluator.rs:1011`；`modules.rs`、`evaluator.rs:198,211,1078` 有通配/仅识别旧 Decl，**可编译但漏行为**，同样是交接阻断。`src/ast.rs` 其他部分为类型及现有非穷尽测试；不以 grep 无 E0004 推断语义已齐。`src/span.rs:12-29` 的行列按 Unicode 标量、1-based，不借用 CSV 的字节列。`src/env.rs` 05A 批接口现存，但此处不触碰。

## RED/GREEN 的真实隔离方案（实施阶段，非本轮运行记录）

先单独对 `error.rs` 写消息单测，再补四个枚举及 message；本阶段无新增 AST，正常 `cargo test --offline --release --lib error::tests::... -- --exact` 可运行（要用实际完整测试路径，不能以 0 tests/exit0 作 GO）。**AST 新变体入树以后不跑全库 cargo**，直至 runtime 有对应执行分支；不能用新语法生成 `nil`、`Unsupported`、跳过求值或 `_ =>` 伪装全库 GREEN。

为使解析/模块的 RED/GREEN 不被 runtime 未更新的 E0004 遮挡，实施时在 **本工作区内** `Temp/T30/core-front/harness.rs` 新建仅测试用独立 crate root（不放 `src/` 或 `tests/`，不提交），按依赖顺序用 `#[path = ".../src/span.rs"] mod span;` 等引用真实、当时的 `error,loader,lexer,ast,parser,source,modules` 文件；仅提供编译适配桩 `mod env { #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct ScopeId(pub u32); }` 与 `mod evaluator { pub fn on_eval_stack<F:FnOnce()->R,R>(f:F)->R { f() } }`（**只用于模块/解析单测中已有测试引用；不能对其运行深度栈压力/任何求值用例**）。`modules.rs` 自带测试需 `CARGO_MANIFEST_DIR` 编译时环境变量，设为本工作区根；`modules::valid_module_path` 和 `build_graph` 使用真实文件而非仿造逻辑。先仅运行过滤后特定用例，后扩大到该 harness 前端现有/新增非大栈单测；用于 AST 深度边界的 case 必须在有真实 256MiB 栈的完整环境重验。所有路径用 PowerShell `$root=(Get-Location).Path; $env:CARGO_MANIFEST_DIR=$root; $src=Join-Path $root 'Temp/T30/core-front/harness.rs'; $bin=Join-Path $root 'Temp/T30/core-front/front-tests.exe'; $rustc=Join-Path (Split-Path $root -Parent) 'toolchain/rustup/toolchains/1.90.0-x86_64-pc-windows-msvc/bin/rustc.exe'; & $rustc --edition=2021 --test -C opt-level=2 $src -o $bin; $LASTEXITCODE; & $bin --list`（实际项目 edition 先核 Cargo.toml 后保持一致）。`#[path]` 用实际绝对路径（可在 harness 中预生成路径，生成本身仅属于后续获 GO 的临时测试工件）。只运行确有列出的完整测试名 `& $bin --exact parser::tests::t30_record_ast_spans`，记录 test counts + exit code；**编译失败的 RED 也是诚实 RED**，先核失败属于目标新接口/解析行为，不能把缺 stub/拼写/工具链误当 RED。harness 不替代正式 crate：runtime/tooling 源齐并获 team-lead GO 后由唯一协调者执行正常 `cargo test --offline --release -- --test-threads=1`，前后另核源码 hash/活动写入，记录 lib/main/各 integration 通过数。环境变量、真实工具链和旧夹具准备见 `docs/reports/T30-environment.md:17-46`；不得在原有并发 CSV 写入时整编。

## 串行 TDD 任务（每小步：先写目标测试→运行确认相关 RED→最小生产改动→同命令 GREEN→记录结果；本轮未执行）

1. **诊断表**（`src/error.rs` 单测；无 AST 冲突）：`t30_record_and_csv_messages` 枚举全部九个新增消息的 class/message/span，至少分别测试 `RecordDuplicate{name:"x"}` → `记录解构重复绑定：x`，`RecordType{name:"array"}` → `记录解构不支持类型标签：array`，`CsvData{offset:5,line:2,column:4,record:2,field:1,reason:"闭合引号后只能是逗号或记录结束"}` → 契约 §6 完整消息，`CsvSum` → OverflowError；`CsvConfig` 的缺少/含多余、类型/源字段与 NUL 也逐项断言。RED 用上述完整测试路径的 lib 过滤；GREEN 后精确命令同前。禁止修改旧报错文案。
2. **AST/解析**（`src/ast.rs`、`src/parser.rs` 的新 unit；isolated rustc harness）：`t30_record_ast_spans` 输入 `let {x: int, y: bool,} = row`，断言 `RecordDecl` stmt `(1,1)`、x `(1,6)`/int `(1,9)`、y `(1,14)`/bool `(1,17)`、init Ident row `(1,26)`、字段顺序与枚举；`t30_record_let_only` 以 `var {x: int} = row` 断言 `UnexpectedToken(expected="变量名")` `(1,5)`；`t30_record_duplicate_and_type` 以 `let {x: int, x: int} = row` 报 RecordDuplicate `(1,14)`，`let {x: array} = row` 报 RecordType `(1,9)`；`t30_record_grammar_negative` 空模式 `let {} = row` expected `记录字段` `(1,6)`、`let {x: int,, y: bool} = row` 在第二逗号 `(1,13)`、`let {"x": string} = row` 在 `"` `(1,6)`，还有 `_`、关键字、嵌套、默认值/别名必须是 SyntaxError 而非变相成功。留意 `record_bindings` 至少一条、只允许单个末逗号，重复发现立即报错。
3. **换行/REPL/深度**（`src/parser.rs` 单测）：`t30_record_soft_sig_repl` 使用 `let {\n x: int,\n # note\n y: bool,\n} = row` 在模式内部跨行合法；`let {x: int}\n= row` 保旧 SIG 拒绝，`let {\nx: int` 和 `let {x: int} =` 的 `probe_repl_input` 是 Incomplete，`let {x: array` 与第二重复名字、双逗号是 Error；`t30_record_depth_init_only` 以深左链 RHS 对照旧 `let x = ...` 的 10000/10001 边界，断言 `ExprTooDeep` 与最早超限子节点 span，不把 bindings 计入深度；带大栈真实 crate 才验证极限，harness 只测小构造/child 路径。进入花括号应沿 parser 现有 `enter_nesting` 与模式栈规则、退出即恢复 SIG，不能无边界跳过有效 NEWLINE。
4. **模块声明**（`src/modules.rs` 单测；仍用真实 parser/graph 的隔离 harness）：`t30_record_export_and_import_conflict` 正例 `export y\nlet {x: int, y: bool} = row`（`local()` 获 y）；冲突 `import x from "./a.lfz"\nlet {x: int} = row` 的 `ImportConflict{name:"x"}` 定位 `(2,6)`；缺名 `export z\nlet {x: int} = row` `MissingExport{name:"z"}` `(1,8)`；另需一条第二字段 import 冲突断言 name_span 而不是 let；不执行模块初始化/RHS。core 成功交接的门槛是这些静态行为、真实 isolated GREEN、前端源码停写/明确 AST shape；**不声称正常库可编译或端到端执行**。

## 交接顺序及 GO

0. team-lead 确认 05B 独立写 `src/csv.rs` 可并行、本轮读写边界无冲突；保留当前 worktree 原始旧通过证据；没有授权不修改其它 owner 源。
1. core 按上述错误→AST→解析/深度/probe→模块 RED/GREEN，在前端隔离 harness 下留真实命令、失败类别和通过数。将新 enum 数据形状与五个报错/三种 span 告知 runtime，明确 **E0004 是约定中的未接线状态，绝不称全库 GREEN**；在交接前严禁正常 full cargo。
2. runtime 收到已冻结 AST 后独占 `src/evaluator.rs` 的穷尽分支、模块图防御、while/free-name/capture/attempt，及后续 CSV/builtins；先 RED 测试与真实消费，再 GREEN，不可放一个空 `RecordDecl` 分支使“编译绿”。G02 全局2/局部1、失败不半发布、字段方法和值类型、结构类型之外拒绝、同宿主 cancel 是 runtime GO 所必需。
3. tooling 待两方生产源都停写（含 05B `src/csv.rs`），独占 `src/lib.rs` 新模块注册和唯一正常完整 release 编译；若 lib 先因尚未注册 csv 失败，属于明示接缝、不可算前端 RED；若新增 Stmt 导致 evaluator E0004，则退回 runtime 补实际求值，不由 core 改他人文件。然后串行跑正式 Rust 全库及 check（静态不 IO）/fmt（layout/span 保真）/REPL（续行、Error）实际验收；失败原件保留，按 owner 归责。最终 GO：真实完整编译/用例非零、正常执行记录解构而非仅解析成功、旧测试无删除、报告分清 core isolated 与产品完整结果。

## 本次核查结果与待升级

当前权威 §1/§2/§6/§8 与前端数据形状、单写者分界没有发现不可实施矛盾；`T30-contract.md:3` 的历史“待定向复审”状态行应以 `TEAM_BOARD.md:5-11` 当前独立设计 GO 为准，**本任务不改 spec**。未运行测试/编译，未确认 05B CSV 或 05A 新补测的完整套件。若实施发现 Soft 花括号/REPL EOF 与规范不可同时满足，给 language-architect 最小输入与错误位置，待裁决后继续，不擅改语法。
