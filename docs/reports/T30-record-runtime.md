# T30-05C2 RecordDecl 运行时接线（2026-12-03）

## 范围

仅改 `src/evaluator.rs`（含其内嵌14条新单测），未改 AST/parser/error/modules/lib/value/env/csv；未接 CSV LFZ 内置。读取 `T30-05C2-BRIEF.md`、前端交接报告及 T30 契约。05B reader 已通过的测试不计作本轮新增。

## RED → GREEN

先新增通过真实 lexer/parser/interpreter 执行的测试，再运行完整 crate 的定向构建。第一次 RED (`Temp/T30/record-runtime-red.txt`) exit101 包含测试自身编译问题；修正测试借用/Flow::Debug 后，**有效 RED** `Temp/T30/record-runtime-e0004-red.txt` exit101：唯一错误 `error[E0004]: non-exhaustive patterns: &ast::StmtKind::RecordDecl { .. } not covered`；这是编译 RED，**没有运行失败断言**。实现真实分支后 `Temp/T30/record-runtime-target-final-v3.txt` exit0，14 passed / 0 failed（含后续扩充单测）。中途因测试示例使用无效表达式赋值/保留关键字、测试 overflow 实参顺序导致的失败均已修正，不算生产 RED。

环境与完整命令（所有工件位于项目内，旧日志不覆盖）：

```powershell
$root=(Get-Location).Path
$bin=Join-Path (Split-Path $root -Parent) 'toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin'
$env:CARGO_HOME=Join-Path $root 'Temp\T30\cargo-home'
$env:RUSTUP_HOME=Join-Path $root 'Temp\T30\rustup-home'
$env:RUSTUP_TOOLCHAIN='1.90.0-x86_64-pc-windows-msvc'
$env:CARGO_TARGET_DIR=Join-Path $root 'Temp\T30\target'
$env:TEMP=Join-Path $root 'Temp\T30\tmp'; $env:TMP=$env:TEMP
$env:RUSTC=Join-Path $bin 'rustc.exe'; $env:PATH="$bin;$env:PATH"
& (Join-Path $bin 'cargo.exe') test --offline --release --lib t30_record_tests -- --test-threads=1 *> Temp/T30/record-runtime-target-final-v3.txt
# exit0；14 passed
& (Join-Path $bin 'cargo.exe') test --offline --release -- --test-threads=1 *> Temp/T30/record-runtime-full-serial-v2.txt
# exit0；库591/591、main58/58、集成各目标合计124/124，合计773/773；0 failed，0 filtered
```

完整命令**无 skip**，覆盖前端隔离 harness 此前未跑的11项极端深度/负载；旧 750/182 是交接旧时点，不作为此轮成绩。此前两次完整 `record-runtime-full-serial-{v1,final}.txt` 均为772/772；最后新增继承捕获/模块重绑定后重跑 `record-runtime-full-serial-v2.txt` 为773/773。

## 生产路径与验证

- `exec_stmt_inner`: stmt 入口原 poll 不变；手造空/重复模式在 RHS 前 SyntaxError；求旧环境 RHS 一次并原样传播控制流/错误。只接受 `Value::Struct`，模板 actual 固定 `struct definition`；对象**一次**不可变借用按书写序 `get` 实存字段（含方法），先报缺字段 FieldError(name_span) / 精确类型 RecordField(name_span)，克隆到临时有序向量。退出借用后 `line_native_poll(stmt.span)` 只查 cancel/deadline，随后单次可变借用调用 `define_immutable_batch`、返回 nil；失败无目标发布且 RHS 旧副作用不撤销。
- 图入口 `validate_execution_graph` 收集所有模式名，空/重复拒绝 InvalidGraph；全部字段参加 export 存在性与 import alias 冲突检测，执行图之前拒绝非法元数据。
- `exec_while` 的直接声明检测增加 RecordDecl；`attempt_recoverable` 溢出只增加 `CsvSum`，原 `IntegerOutOfRange` 保留，ExecutionLimit 未加入。普通闭包捕获、dump、新槽次序均沿原 Env 规则。
- 14项新测试覆盖四精确类型与 int→float 拒绝、缺字段/错类型 name_span=(1,12)、非实例 let=(1,1)/模板 let=(2,1)、方法字段 function 不被数据面隐藏、失败原子目标/旧 RHS 副作用、同名全局动态2/局部旧cell1与新闭包2、while三轮逃逸与无泄漏、REPL 多cell/失败后继续、模块双导出/模块全局重绑定与手造 graph 无效/第二字段别名冲突、局部继承捕获旧 cell、手造模式 RHS 不执行、dump 插槽顺序、CsvSum attempt 白名单。

限制：目前 `record_precommit_cancel_and_deadline_leave_old_binding_untouched` 通过**入口已终止**测试只验证终止不发布，**不能证明**验证完字段后、提交前才到达的取消/deadline 确实阻止发布；该时序缺少确定性同步探针，不把它误写成通过条件已验。完整 suite 通过但这个 T30-05C2 必测项仍缺定向证据，请 team-lead 决定后续复核/是否准许进一步仅测试区补齐，不宣称全任务关闭。没有擅改前端。

`git diff --check -- src/evaluator.rs` exit0（Git 提示下次操作可能转换 LF/CRLF）；当前 evaluator 5652行，SHA256 `9D6CDD2298D28EF981C29D8596CA08BEFCF29809B7D0C7903A581F02A3A4B399`。`src/csv.rs` SHA256 `F045FED09502D01AD26B750622B7545C0E5174251DF4BC0896C8F15F411854B9` 未触。前端旧已有工作区修改均为各自 owner 的交接工件，本轮未改。

## 2026-12-03 续测：提交前 cancel/deadline 时序缺口关闭

前节标注的“入口已终止不能证明提交前 poll”是**当时**状态；以下为新增直接证据，未改 `RecordDecl` 生产分支或旧测试断言。只扩充 `src/evaluator.rs` 的内嵌测试，以及已通过隔离审阅的 `src/csv.rs` `#[cfg(test)]` 分配见证的可复用能力：将其测试模块设 `pub(crate)`，允许见证监视 **257 字节**的单次分配，仍默认监视原 1 字节；`WitnessGuard` 继续保持 !Send、持有取消 `Arc` 或 deadline 值，TLS 仅在当前分配线程内访问；进程级 `AtomicUsize` 仅是“当前是否有257字节见证”的无指针**尺寸预筛选**，不保存 token、时间或回调状态。guard Drop 清空自身线程 TLS 后递减尺寸预筛选计数；并发 guard 用计数而非 bool，不因别的线程解除导致漏检。已有 CSV 见证测试、全套默认并行均实际通过。

### 时序与正负控

新增 `record_precommit_stop_after_rhs_and_field_validation_never_publishes` 在当前解释器中先完成解析、`row` struct 实例、`make(){side+=1; row}` 函数和旧局部 `name` cell 设置；模式名用 257 个 ASCII 字节以区分 `binding.name.clone()` 的实际 257 字节分配。`init` 为 `make()`，在武装相同尺寸见证下**先单独真实执行 RHS**：assert 返回 struct、`side==1`、见证 hits=0、cancel=false；解除见证并重置 side 后，才启动完整 `exec_stmt`。正常运行入口 token=false、deadline=当前时刻+1秒且检查未来，确认入口不已终止；唯一见证命中为值精确匹配后复制已验证 `binding.name` 的 String 克隆（`hits==1`），此时取消 token 或在分配回调等待 deadline 到达。match 前的 AST stmt/expr poll 与函数体 poll 均在该实际分配之前，RHS 负控确证不会过早触发；命中后唯一协作控制 poll 位于验证所有字段、释放对象不可变借用之后、批量发布之前。返回按类型核对 `ExecutionLimitReason::{Cancelled,Deadline}` 和 let span；`side==1` 证明 RHS 旧副作用保留；scope 槽数/当前局部索引及原值9/旧捕获 cell 值9均保持。如果删掉提交前 `line_native_poll`，此场景会从 `exec_stmt` 返回 `Ok` 并进入 `let Err(error)=result else {panic!(...)}`，而且发布新槽；故不是只验证入口终止。原入口已终止控制用例仍原样保留。

新增外线程负控 `record_allocation_witness_ignores_foreign_thread_and_disarms` 在见证武装后以 `black_box`、volatile 读写进行**真正外线程257字节分配**，token/hits仍为 false/0；join 后解除，拥有线程再次真实分配亦不修改 token。无需 UAF 验证、无新生产全局测试钩子。

### 实际尝试及最终命令

首次广域 allocator 试验 `Temp/T30/record-runtime-precommit-target-v1.txt`（exit `-1073740791`）触发 Windows runtime `"the global allocator may not use TLS with destructors, aborting"`：**没有把该试验当成有效断言结果**。定位为在 allocator 的每次分配上初始化带析构的 TLS；遂增加无指针尺寸预筛，回到仅1字节或已武装的257字节访问 TLS。第二次 `...target-v2.txt` (exit101) 已运行1条真实测试，失败是测试误认 deadline 中文消息子串而非目标运行逻辑；改为精确匹配 `ExecutionLimitReason` 后 `...target-v3.txt` exit0、1 passed。二者的原件均保留，不虚构生产 RED；此续测是**补覆盖直接 GREEN**。

测试环境沿本报告上文 `$bin`、`CARGO_HOME/RUSTUP_HOME/RUSTUP_TOOLCHAIN/CARGO_TARGET_DIR/TEMP/TMP/RUSTC/PATH`，最终**不复用/覆盖**旧日志：

```powershell
& (Join-Path $bin 'cargo.exe') test --offline --release --lib evaluator::t30_record_tests:: -- --test-threads=1 *> Temp/T30/record-runtime-precommit-target-final.txt
# exit 0：16 passed / 0 failed；包含原入口终止、提交前双控制和外线程负控
& (Join-Path $bin 'cargo.exe') test --offline --release -- --test-threads=1 *> Temp/T30/record-runtime-precommit-full-serial.txt
# exit 0：lib 593/593 + main 58/58 + 各 integration 124/124 = 775/775
& (Join-Path $bin 'cargo.exe') test --offline --release *> Temp/T30/record-runtime-precommit-full-parallel.txt
# exit 0：lib 593/593 + main 58/58 + 各 integration 124/124 = 775/775（默认并行）
```

生产前缀独立校验：当前 CSV 文件 `#[cfg(test)] pub(crate) mod tests` 前的文本与只读 verifier 快照 `Temp/T30/csv-review-fix1-snapshot-v2.rs` 相应 `#[cfg(test)] mod tests` 前缀逐字符一致，UTF-8 SHA256 均为 `BC52CFA51CEF77DC740EAC04173CA745DC4A89FFDC566226B9E9D68C3DABC1BB`；新完整 CSV 863行/SHA256 `A2D7BF3A894C8C68CE849B3EFF01EA1B20DCBABD971118B3FA259A1DA250F213`，旧完整 SHA256 `F045FED09502D01AD26B750622B7545C0E5174251DF4BC0896C8F15F411854B9`；evaluator 5747行/SHA256 `CC32BB206B4279CA5B002E8CE36837E1C121C613E072F7CA48A56C37B469EAC1`。`git diff --check -- src/evaluator.rs` exit0，CSV 新文件未跟踪，尾随空白扫描0行。未覆盖：真实时间硬中断（协作式语义仍按契约），CSV LFZ 两内置仍非本切片；此结果需统一独立审阅 C1/C2，不代替审阅结论。
