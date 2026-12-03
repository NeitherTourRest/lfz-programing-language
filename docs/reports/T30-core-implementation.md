# T30-05C1 前端实现交接（2026-12-03）

## 范围及结论

只写 `src/ast.rs`、`src/parser.rs`、`src/error.rs`、`src/modules.rs` 及其内嵌单测；隔离适配文件/日志只在 `Temp/T30/core-front/`。**前端交接就绪**，不是完整 crate GREEN、更不是 T30 运行语义通过。`src/evaluator.rs` 尚无 `RecordDecl` 执行分支；完整 crate 新枚举会触发预期 E0004；没有为消除此错加入空执行/Unsupported 或修改任何 runtime 源。05B 的 `src/csv.rs` 和 tooling 的 `src/lib.rs` 既有修改不属于本交付。

## 形状与行为

- AST：`StmtKind::RecordDecl { bindings: Vec<RecordBinding>, init: Expr }`；`RecordBinding { name:String, name_span:Span, type_span:Span, expected:RecordType }` 全部 `pub`，`RecordType::{Int,Float,String,Bool}`。`RecordBinding: Clone+Debug+PartialEq`；`RecordType: Clone+Copy+Debug+PartialEq+Eq`；`StmtKind` 沿旧 derive。示例 `let {x: int, y: bool,} = row`：语句 `(1,1)`，x `(1,6)/(1,9)`，y `(1,14)/(1,17)`，init `(1,26)`。
- parser：`let` 后紧随 `{` 才进入记录模式；`var {` 仍 UnexpectedToken(expected=`变量名`)；仅四个大小写精确 IDENT 标签；名字重复立即定位第二个 IDENT；非法标签定位标签；其它 token 沿原 UnexpectedToken。模式内 Ign（Soft）换行含 `//` 注释；闭合 `}` 后恢复外层 Sig。花括号纳入原解析嵌套深度 guard；AST 深度仅 `1 + init`（字段元数据不是树子节点）；EOF 原 `expected_eof` 驱动 REPL 续行。旧 `Decl` 不变。
- error：按契约 §6 增 `SyntaxMsg::{RecordDuplicate{name},RecordType{name}}`、`TypeMsg::{RecordSource{actual},RecordField{name,expected,actual},CsvConfigType{name,actual}}`、`ValueMsg::{CsvConfig{reason,name},CsvPathNul,CsvData{offset,line,column,record,field,reason}}`、`OverflowMsg::CsvSum{offset,line,column,record,field}`；共 **9 个新变体**，`CsvConfig` 测两个 reason。类名仍由原 `LzError` 构造器映射 13 类，不增加 `E-xxx` 或数据文件 source。`RecordSource` 关联 let span，`RecordField` 关联字段 name_span，CSV 除数据位置嵌入消息外使用 LFZ 调用 span，实际构造职责归 runtime。
- modules：`local()` 收集所有字段名进入顶层声明集合（支持前向 export）；按字段 name_span 判 import 同名冲突；仍遵旧同层重复声明语义。无文件 IO 的 `local()` 单测；原模块构图现有单测随隔离 harness 回归。

## RED→GREEN 实际证据（项目内完整原始记录）

工具链为同级现存只读 `..\toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin\{rustc,cargo}.exe`。执行根目录即当前 worktree；先设 `$env:CARGO_HOME="$PWD/Temp/T30/cargo-home"; $env:RUSTUP_HOME="$PWD/Temp/T30/rustup-home"; $env:RUSTUP_TOOLCHAIN="1.90.0-x86_64-pc-windows-msvc"; $env:CARGO_TARGET_DIR="$PWD/Temp/T30/target"; $env:TEMP="$PWD/Temp/T30/tmp"; $env:TMP=$env:TEMP; $env:RUSTC="<同级只读 bin>/rustc.exe"; $env:PATH="<同级只读 bin>;$env:PATH"`；`<同级只读 bin>` 对应 `docs/reports/T30-environment.md:21-44`。PowerShell `*>` 捕获所有输出，保留 exit code。

| 阶段 | 实际命令（省略上述环境设置，绝非全库命令） | 原始日志及结果 |
|---|---|---|
| 错误 RED | `cargo test --offline --release --lib error::tests::t30_record_and_csv_messages -- --exact` | `Temp/T30/core-front/error-red.txt`：缺 9 个新增变体导致 E0599，exit 101；确是目标接口缺失。 |
| 错误 GREEN | 同命令 | `Temp/T30/core-front/error-green.txt`：**1 passed/0 failed/568 filtered，exit 0**。编译另显示 `src/csv.rs` 既有 `Unsupported` dead_code 两条 warning，未将其算本次源码错误。 |
| AST RED | `$env:CARGO_MANIFEST_DIR=$PWD; rustc --edition=2021 --test -C opt-level=2 Temp/T30/core-front/harness.rs -o Temp/T30/core-front/front-tests.exe` | `Temp/T30/core-front/ast-red.txt`：缺 `RecordBinding/RecordType/RecordDecl` E0422/E0433/E0599，exit 1。 |
| parser RED 接缝 | 同 `rustc` | `Temp/T30/core-front/parser-red.txt`：新 AST 与旧深度穷尽 match 的 E0004，exit 1；补真实深度子节点后重新编译。 |
| parser 行为 RED | 编译成功后 `front-tests.exe t30_record --test-threads=1` | `Temp/T30/core-front/parser-runtime-red.txt`：8 项中 **3 passed/5 failed**，新 record 被旧 `parse_decl` 拒绝，exit 101；Soft 样例中的旧计划 `# note` 被真实 lexer 拒绝为 HashPosition，纠正为现有 `// note`，REPL 测例移除不属于 `load_source` 的 `#42` 前导，got 数字按真实 `token_desc` 改为 `'1'`，不改语法。 |
| parser GREEN | 同 `rustc` + 同 8 项过滤 | `Temp/T30/core-front/parser-green-build.txt` 与 `parser-green-run.txt`：build exit 0，**8 passed/0 failed/282 filtered，exit 0**。 |
| modules RED | 同 `rustc`，`front-tests.exe --exact modules::tests::t30_record_export_and_import_conflict` | `modules-red-build.txt` build exit 0，`modules-red.txt` **0 passed/1 failed/290 filtered、exit 101**，`export y` 未看到模式第二字段而误报 MissingExport。 |
| modules GREEN | 同命令 | `modules-green-build.txt` build exit 0，`modules-green.txt` **1 passed/0 failed/290 filtered、exit 0**；第一及第二字段 import 冲突 span 分别 `(2,6)/(2,14)`，export 缺名 `(1,8)`。 |
| 当前前端适用回归 | 编译后的 `front-tests.exe --test-threads=1 --skip bracket_1001 --skip fn_block_1001 --skip paren_1000 --skip paren_1001 --skip struct_lit_1001 --skip unary_prefix_1001 --skip left_assoc_add_chain --skip index_chain --skip t16b_depth_boundaries --skip t16b_byte_admission --skip repl_errors_keep_formal_unicode_crlf_positions_and_depth_limit` | `Temp/T30/core-front/front-safe.txt`：**280 passed/0 failed/11 filtered、exit 0**（共 291 项，含 9 条新增前端单测）；被跳过的是栈深/长链或大负载，不声称已验。 |

隔离 `harness.rs` 用 `#[path]` 指向**当前真实** `span/error/loader/lexer/ast/parser/source/modules`；仅用本地 `env::ScopeId` 与 `evaluator::on_eval_stack` 同步调用适配原模块/parser 测试的编译引用。不存在 Value/Env 行为模拟、也没用桩执行任何 LFZ 程序；深度极限/真实 256MiB 栈依赖不在该 harness 的验证范围。隔离构建会出现仅该最小 crate 未调用到的 dead_code warning，不代表完整库诊断结果。`git diff --check -- src/ast.rs src/parser.rs src/error.rs src/modules.rs` exit 0；本轮没有全库 cargo、CLI、CSV 功能、黑盒或运行性能验收。

## runtime/tooling 必须接线后才能统一 GO

1. runtime 独占 `src/evaluator.rs`：`exec_stmt_inner` 对新节点**真实**执行，单次旧环境 RHS/异常原样传播、Struct 实例/四标签/字段方法照契约检查、按模式顺序预验值并在 native cancel/deadline poll 后一次 `Env::define_immutable_batch`，不半发布，不给空分支。按 §2 测局部旧捕获 cell 保 1、全局动态查名返回 2、模块全局/REPL/继承局部捕获；`;;` 可见新槽按顺序。
2. runtime `validate_execution_graph` 顶层集合纳入全部名字，手造非法 AST 空模式/重复名按 InvalidGraph 且不执行，import 冲突与 export 字段全集；`exec_while` 把 `RecordDecl` 视直接声明，避免借空子作用域泄漏。确认函数自由名/捕获分析与 debug 命名路径。attempt 仅为 `OverflowMsg::CsvSum` 并列旧 `IntegerOutOfRange` 加可捕获白名单，Capacity 仍不可捕获。CSV 错误变体用精确入参并以调用 span 构造，不把数据 CSV 位置当 LFZ source。
3. tooling 既有注册保持其 owner，待 runtime/core 双方停源码并明确 GO 后**唯一**完整 release 编译：先查 E0004 的 `src/evaluator.rs` 真分支；串行 `cargo test --offline --release -- --test-threads=1`（需当前工作区夹具）、再静态 check 不触 IO、fmt 源位置与 layout、REPL 续行及 Error、既有黑盒和新增交接用例。任何此后真实 Rust 深度边界/大栈行为须在该正常 crate 中验证；目前 280 不能替代已有 750 基线或未来全套。

## 限制与计划修订说明

旧 `docs/reports/T30-core-plan.md:30` 的 `# note` 不符合 LFZ 现有 lexer（`#` 仅前导位）；换成同样验证 Soft/注释边界的 `// note`；REPL 输入按 `loader::load_source` 不带文件前导。该处是测试夹具修正，**不是**权威规范更改。本阶段未发现 §1/§6 不可实施点；所有权、模块图防御、深度极限及端到端行为仍待后继 owner 的真实正常 crate 验收。
