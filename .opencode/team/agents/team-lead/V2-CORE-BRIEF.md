# V2-CORE：LFZ v2 前端实现任务书

> 基线：分支 `v2-language-identity`，HEAD `75faa0d`（V2 spec/ADR/评审已提交）。权威：`docs/spec/V2-contract.md` v2.0.2 + 三 spec §31–§33。**本切片只做 core 前端**；runtime evaluator 由后续切片接入。目标 v2.0.0。

## 所有权与边界

- core-dev 只写：`src/error.rs`、`src/ast.rs`、`src/lexer.rs`、`src/parser.rs`、`src/modules.rs` 及其内嵌/`tests/unit` 新增测试、本人 STATUS/JOURNAL、`docs/reports/V2-core-implementation.md`。
- **不改** `src/env.rs`/`value.rs`/`evaluator.rs`/`builtins.rs`/`lib.rs`/`cli.rs`/`formatter.rs`/`src/csv.rs`、旧 LFZ 测试、spec、需求、看板；不提交/委派。
- 新增 AST 变体后完整 crate 会因 evaluator 穷尽分支 **E0004**；这是明示接缝。**不得**加空分支/Unsupported 追绿。用隔离前端 harness 跑 parser/modules/AST 测试（参照 T30 `Temp/T30/core-front` 模式），正常 crate 只在前端错误消息阶段可跑。

## 实施顺序（每步先 RED 再 GREEN）

1. **error.rs**（正常 crate 可编译阶段）
   - 删除 `LoneSemicolon`；新增 V2 §8.1 全部变体（`DebugSemiAlone`、`LegacyDoubleSemi`、`DebugUnclosed`、enum/switch/named args 相关、`FieldEnum`、`ImportRebind`、`DuplicateParamName`、`SelfNamedArg`、`CaseValueNotConst`、`CaseBaseNotEnum`、`PipeArgConflict`、`NamedArgArity`、`EnumMemberImmutable` 等，按契约逐字）。
   - 13 个具体错误类不新增；旧消息不改；`ValueMsg` 等不得存 `Value`（用渲染 String）。
   - RED：`tests/unit/messages_v2.rs` 逐条 exact 消息/类/span；旧 13 类回归。GREEN 后记录。
2. **ast.rs**
   - 删除 `StmtKind::Dump`（去掉对 `env::ScopeId` 的依赖）；新增 `DebugScope { body, close_span }`；`EnumDecl`；`Switch`/`CaseValue`；`CallNamed { callee, args, named, pipe }`、`NamedArg`、`PipeInjection::LastParam(Box<Expr>)`；`Block.label: Arc<str>`；`DepthNode` 覆盖 `DebugScope.body`/`Switch` 臂/default/`CallNamed.args/named[].value/pipe`。
   - RED：AST shape/span/label/深度测试（隔离 harness 或 `ast.rs` 内测，编译 RED 允许）。
3. **lexer.rs**
   - 删除 `;;` 最大匹配/DUMP；`;` 单字符 `SEMI`；`switch`/`enum` 保留字（`case`/`default` 上下文关键字按契约）；`Token.semi_alone`（lexer 判定：本行前缀、后缀空白/闭块注释/尾随 `//`；块注释内换行重置）；`INTERP` 内跟踪 `()`/`[]` 深度，只有深度 0 的 `:` 才切格式说明符；保留 `${x:>5}` 回归。
   - RED：`;`/`;;`/`switch`/`enum`/插值/`semi_alone` 正反例；旧 lexer 测试回归。
4. **parser.rs**
   - `;` 独占行配对：`parse_stmt_seq` 同层第一个 `Semi` 关闭；未闭合/块内越界/多余/同行错误/`;;` 迁移；语句终结检查特判 `Semi`（`let x=1 ;`/`x=1;;` 不得报通用“语句之间必须有换行”）；`;` 非语句位按契约报错。
   - `enum` 顶层（含 REPL cell 顶层）；`switch` 表达式/`NO_BRACE_LITERAL`/case 常量/default 最后/空 switch 合法/重复留给 runtime；`break` 目标栈（switch 不充当 break 目标，break 穿 switch 报专用 SyntaxError）；`continue` 仍指最近循环。
   - 命名实参：位置在前、命名在后、重复名、`self:` 专用 SyntaxError、named value 内 `_` 拒绝；`CallNamed`；`desugar_pipe` 支持 `CallNamed.pipe`/`LastParam`；`replace_placeholder` 递归 `CallNamed.args/named[].value` 及 `If`/`Switch` 分支块；普通 `CallNamed.span == callee.span` 不变量。
   - `CaseValue`：int/string/bool/nil/`IDENT.IDENT`（enum）；`IDENT.IDENT.IDENT` 解析期 `CaseValueNotConst`；`case m.E` 运行期 `CaseBaseNotEnum`；重复 case span 后出现者（runtime 检查）。
   - `parse_params` 重复形参名；REPL `probe_repl_input`：`;` 未闭合=Incomplete，明确非法=Error；AST 深度/嵌套限制覆盖新节点。
   - RED：parser 正反例、span/错误消息、EBNF 边界、REPL；隔离 harness。
5. **modules.rs**
   - `local()` 只递归 `DebugScope.body`（不递归普通块），收全部数据/`EnumDecl` 名字；`export` 可见顶层范围声明；import 冲突/`ImportOrder`；`module_declaration_span` 只直接顶层。
   - RED：`; let x=1 ; export x`、`export E`、import 冲突、`;` 前于 import；隔离 harness。
6. **交接与证据**
   - 不碰 cli/formatter；列出 tooling 需同步的 REPL `expected_eof`/fmt token 测试/`Token` 字段。
   - 报告 `docs/reports/V2-core-implementation.md`：每步 RED/GREEN 命令、真实计数、隔离 harness 限制、完整 crate 仍 E0004 的明确状态、AST 形状、runtime 交接清单、残余 P2/P3。
   - 自己 STATUS/JOURNAL；停写，交 team-lead 派 runtime。

## 必须覆盖的边界（来自双评审）

- `x |> f(a:1)` / `x |> f(_,a:1)` / `x |> f(1)` / 零参/内置/方法/lambda；`PipeArgConflict`/`DuplicateParam`/`ArgCount`；`_` 不跨 lambda；named value 的 `_` 专用错误。
- `;` 前/后块注释、行尾 `//`、EOF 最后 `;`、`; ;`/`;;`/`let x=1 ;`。
- `DebugScope` 自身不 poll；AST 深度 10000/10001 边界；范围内长表达式。
- `switch` 空臂、default 最后、case 常量类型、`case m.E.M`、`case m.E`、重复。
- 模块顶层范围/`EnumDecl`/export/import/循环依赖。
- `Arc<str>` label（Block/Program Sync）；不每调用 `format!`。
- 旧 `;;` 资产只列迁移清单，不现在改测试/文档。

## 完成判据

- 前端 6 步每步有真实 RED→GREEN；隔离 harness 全绿；错误消息正常 crate 测试全绿。
- `git diff --check -- src/{error,ast,lexer,parser,modules}.rs` exit 0；`git status --short -- src tests` 只显示授权文件。
- 完整 crate 仍 E0004 是预期，不得声称产品全绿；不提交。
