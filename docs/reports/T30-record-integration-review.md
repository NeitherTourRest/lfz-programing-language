# T30-05C1/C2 记录解构集成独立审阅

> verifier，2026-12-03 21:08；轻量启动，只验证不修复。依据两份 brief、T30-contract §1/§2/§6 与原生 UTF-8 diff；不是全项目验收。

## 1. 两个独立结论

| 闸门 | 结论 | 依据 |
|---|---|---|
| 规范符合性 | **GO** | 前端形状/语法/位置、模块全部字段、真实执行/原子发布/捕获边界均闭合，见 §2 |
| 代码及测试质量 | **GO** | 非空求值分支；定向真实 Cargo 31/0；提交前 poll 的隔离单行变异被真实断言拒绝；见证无跨线程 token 指针，见 §3 |

没有本切片阻塞项。Q01 为低严重度非阻塞诊断。**只放行当前语法切片**；CSV 两内置、工具链后续专项、指南/Agent/性能及全项目交付不在结论内。

## 2. 清单与证据

`src` 行号按本次实际文件。E1 是本人定向运行，E2 是按任务授权复用且独立回读的作者完整日志，不混称本人全套实跑。

| 验证项 | 结论 | 实现位置及实际证据 |
|---|---|---|
| 四类型、name/type 双 span、let/RHS span、原 Decl 不变 | 通过 | ast:103、168–177；parser:719–766；E1 `t30_record_ast_spans`/`t30_record_shape_and_spans` |
| 非空/重复名/四标签、仅 let、Soft 只包模式、EOF 续行与明确非法输入、元数据不加深度 | 通过 | parser:267–268、719–766；E1 六条 parser `t30_record_*`，包括负例及 REPL probe；深度只遍历 init。原极限11项由 E2 正式 crate 无 skip 覆盖，不再依赖隔离桩 |
| 九个错误变体、精确模板、原13类 | 通过 | error 新模板对契约§6；E1 `t30_record_and_csv_messages`；E2 原13类测试仍通过。CSV 仅核错误模型，不认证内置映射 |
| 模块所有声明/前向 export、第一/第二字段 import 冲突位置 | 通过 | modules:42–65；E1 `t30_record_export_and_import_conflict`，断言 `(2,6)/(2,14)` |
| 旧环境 RHS 一次、Err/控制流原样传递、StructDef 拒绝、实际字段含方法、书写序首错/精确类型 | 通过 | evaluator:1059–1093；E1 four-types、source/name-span、method-field、attempt、exact-type；使用真实 `fields.get` 而非 data_fields。`eval_expr?` 后非 Value 直接 return，不拆成多声明 |
| 验证后才发布、单借用批提交、失败不半发布、旧 RHS 效果不回滚 | 通过 | evaluator:1073–1097；退出 object 借用后 native poll，再一次 Env 可变借用；E1 attempt 与 precommit 双控制；后者直接核旧槽数/索引/值/cell 不变及 side=1 |
| 局部旧 cell/新闭包、继承捕获、globals/home/模块/REPL 动态 lookup、dump 顺序 | 通过 | 沿原 lookup:812–829 与闭包路径，无新快照机制；E1 capture、method-field、module-global/inherited、REPL、ordered-dump：顶层2、局部旧1/新2、模块2、REPL2 |
| while 直接声明环境与逃逸 | 通过 | evaluator:1151–1154 增 RecordDecl；E1 while 三轮闭包 `[0,1,2]`、循环外 x 不可见 |
| 手造 AST 空/重复在 RHS 前拒绝、整图预检/全部导出/第二字段冲突 | 通过 | evaluator:188–231、1027–1044；E1 effectful-RHS n=0、graph InvalidGraph、second-name collision。图入口预检先于创建 Interp/执行初始化 |
| attempt 仅并列增加 CsvSum，Capacity/限额不吞 | 通过 | evaluator:2003–2008 白名单仅此增量；E1 CsvSum/StepBudget；Capacity 原回归由 E2 覆盖，未把新测试名称误当新增 Capacity 断言 |
| 提交前取消/deadline、不额外扣 steps、TLS helper 风险 | 通过 | evaluator:1095、1866–1870；真实双控制 E1 + 反例 E3，详见 §3。native poll 仅 cancel Acquire→deadline，不查/扣步；没有持 Env 提交借用轮询 |

### E0：审阅包与真实源码同一性

实际执行 `git hash-object src/ast.rs src/error.rs src/evaluator.rs src/modules.rs src/parser.rs`：

```text
8774891d3faaf17e0e8bcb96372ff1b4cf8a14dc
9ce5d7473c55e9408dcf0c2f69015f632e2fa710
98ccd56e73cb2ea18f17cf731bb566a45c9f597f
e1e29eebcb207475e6acac71bf6d277139893afc
6a72720cdd088e2741629f4a3723a174358648f6
```

分别匹配 diff 的新 blob。`Get-FileHash src/evaluator.rs,src/csv.rs`：
`CC32BB206B4279CA5B002E8CE36837E1C121C613E072F7CA48A56C37B469EAC1` /
`A2D7BF3A894C8C68CE849B3EFF01EA1B20DCBABD971118B3FA259A1DA250F213`。
用 `.NET ReadAllText` 分离首个 `#[cfg(test)]` 前缀并对 UTF-8 字节求 SHA256，当前 csv 与 `Temp/T30/csv-review-fix1-snapshot-v2.rs`：

```text
csv production prefix equal=True
prefix SHA256=BC52CFA51CEF77DC740EAC04173CA745DC4A89FFDC566226B9E9D68C3DABC1BB
```

因此不重审 reader 生产。`git diff --check -- src/ast.rs src/parser.rs src/error.rs src/modules.rs src/evaluator.rs` exit0，仅 Git LF→CRLF 提示。

### E1：本人实际定向执行

环境沿作者报告：同级只读 Rust 1.90.0，Cargo/Rustup/target/TEMP 均当前项目 `Temp/T30`。完整可复现设置/命令在 `Temp/T30/record-review/probe.ps1`。执行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File Temp/T30/record-review/probe.ps1
# 脚本内真实命令：
cargo test --offline --release --lib t30_ -- --test-threads=1
cargo test --offline --release --lib witness -- --test-threads=1
```

最终原件 `current-target-v4.txt` / `current-witness-v3.txt`（目录均 `Temp/T30/record-review/`）：

```text
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 562 filtered out; finished in 1.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 589 filtered out; finished in 0.02s
```

两命令 exit0；31项包含本次16条 runtime 及前端/基础件。4项含1条既有 HTTP witness，不冒充本次新增；两组有重叠，不相加为独立覆盖数。

### E2：授权复用的全套与历史

实际 `Get-Content Temp/T30/record-runtime-precommit-{target-final,full-serial,full-parallel}.txt` 核原文；PowerShell regex 提取每条 `test result` 并加和：

```text
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 577 filtered out; finished in 1.00s
record-runtime-precommit-full-serial.txt targets=15 passed=775 nonzero=14
record-runtime-precommit-full-parallel.txt targets=15 passed=775 nonzero=14
```

串行/默认并行均 lib593+main58+integration124，另 doctest0；逐目标0 failed/ignored/filtered。是作者实跑证据，不是本轮重新跑全套，亦非后续源码的承诺。

## 3. 提交前见证与测试设施

- 见证设置在解析、row、make、旧局部槽/cell 建立之后。257 ASCII 字节名只在成功字段验证路径 `binding.name.clone()` 命中；这不是入口设 token。**单字段**匹配完毕才克隆，所以本用例的命中已在全部字段验证之后；不夸称多字段时也在最后字段才触发。
- 同解释器/同尺寸见证下单独执行真实 `make()`，核 struct、side=1、hits=0、token=false，解除后重置 side；排除 RHS 提前触发。完整语句入口 token=false/deadline 尚未来到；之后 hits=1，真实返回 Cancelled/Deadline、let span；side=1，旧槽数、索引、9值及旧 cell 均不动。
- csv:660–752：仅 cfg(test) helper 可见性/参数扩展；257 预筛是无指针全局计数，而 token/Instant 为本线程 TLS owned 状态。并发 guard 用计数；Drop 清本线程 TLS 后递减；`PhantomData<Rc<()>>` 禁跨线程移动。回调 const TLS、try_with/try_borrow_mut、saturating_add；无 assert/unwrap/新堆构造，重入/teardown 失败关闭。Cancel 只原子写、deadline 只读时钟/yield。实际外线程257分配负控、拥有线程解除、既有1字节正常/unwind解除均由 E1 运行。
- 已检查首次 allocator 广域 TLS 初始化 abort 的修正，而非仅看编译绿：257 只在有 guard 时进入 TLS，日常其余尺寸不触发该路径；外线程新分配负控无污染，E2 默认并行全套未再 abort。这不等于对任意未来 allocator/TLS 行为的穷尽证明。

### E3：移除 precommit poll 是否真会被拒绝

仅在 `Temp/T30/record-review/mutant-src/` 复制当前 src；**只删除** `self.line_native_poll(stmt.span)?;`，真实 src/tests 未修改。将删除行复原后与当前 evaluator 逐字符比较实际输出：

```text
mutant one-line removal only=True
```

脚本以 `rustc --edition=2021 --test -C opt-level=2 .../mutant-src/lib.rs -o .../mutant-tests.exe` 编译（exit0，无适配桩），执行原测试：

```powershell
Temp/T30/record-review/mutant-tests.exe --exact evaluator::t30_record_tests::record_precommit_stop_after_rhs_and_field_validation_never_publishes --test-threads=1
```

`mutant-run.txt` 原文（exit101，**实际非零失败**）：

```text
without precommit poll the new slot is published
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 592 filtered out; finished in 0.00s
```

因此该测试不是“去掉 poll 仍绿”的假见证。变异首先在 cancel 子例失败；未另编译只运行 deadline 子例的变异，不声称两种变异各自独立实跑。

## 4. 问题、历史与未覆盖

### Q01（低，非阻塞；owner runtime-dev）

- 位置：`src/evaluator.rs:5470`，新增测试导入未使用 `Spanned`。
- 最小复现：E1 第一条 Cargo 命令。
- 期望：新增切片不引入 unused import；实际：`warning: unused import: Spanned`（日志原文带反引号）。
- 通过条件：owner 后续清理该导入并重编译无此 warning；不要求为此阻塞语法集成，不由 verifier 修改。

### 历史/回归（全部保留，未覆写旧失败）

| 历史 | 本轮判定 |
|---|---|
| core error/AST 缺接口 RED、parser 穷尽 E0004、parser 行为5失败、modules1失败 | `Temp/T30/core-front/*red*.txt` 原件存在；E1 当前通过，原280/11跳过限制由 E2 闭合 |
| runtime 首次测试编译失败、有效 E0004 RED、旧773全套 | `record-runtime-{red,compile-red,e0004-red}.txt` 及作者原报告保留；现真实执行分支，不以旧数字替代775 |
| 原 precommit 用例只测入口终止 | 旧用例仍保留；本轮 E1/E3 关闭时序证据缺口 |
| allocator v1 abort / v2 消息断言失败 | `record-runtime-precommit-target-v1.txt` 原文 `the global allocator may not use TLS with destructors, aborting`；v2 `0 passed; 1 failed`，均未算有效生产 RED；最终 E1/E2 通过 |
| 本人验证脚本启动/构建失败 | `current-target.txt` 为 PowerShell Stop 将 native warning 中止；`mutant-build.txt` 为 Windows 路径非 raw string；`mutant-build-v2.txt` 为 path harness 子模块定位失败。均验证设施错误，原件保留，最终改为完整真实源码快照编译成功；中间各定向成功日志亦保留 |

未重跑 Cargo 全套/旧黑盒/性能；未做新的 CLI check/fmt 专项、任意手造 AST 全组合、OOM/panic 事务或硬时限认证。返回/Break/Continue 传播、native 不扣步及借用结束位置为实现路径核对，未另造所有控制流反例。没有把这些静态检查冒称独立专项测试。CSV 两内置与后续交付未完成不构成本切片缺陷。

## 5. 总体结论

**当前记录解构语法集成切片可交付：规范 GO、代码质量 GO。** 无中/高严重度阻塞，低项 Q01 供 owner 后续清理。05A、05B 已关闭问题与其全部失败历史保持；本结论不放行完整 T30 或全项目。
