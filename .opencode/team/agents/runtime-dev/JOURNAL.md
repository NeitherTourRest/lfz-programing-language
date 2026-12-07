# runtime-dev — 工作日志
> 只追加，最新条目在最上方。
## [2026-12-07 18:01] builtins 输出三态 sink（Capture）— 修评审缺陷 1 第一步（去 stdout/stderr 混流）
- 来源: team-lead 子任务书「修复评审缺陷 1 的第一步（builtins 侧，你唯一拥有 `src/builtins.rs`）」。背景：`lfz test` 的 `expect.stdout` 在子进程 `lfz test --json <case>` 下靠 `set_stdout_to_stderr(true)` 把程序 stdout 重定向到 stderr，与真 stderr 混流 → 纯 `eprint` 假通过、`print`+`eprint` 假失败。
- 完成（TDD）：先写 3 条新单测（`capture_collects_print_lines_only` / `capture_and_stderr_targets_are_mutually_exclusive` / `capture_routes_debug_logs_and_input_prompt_to_stderr`）→ 编译失败 RED（`E0425: cannot find function take_captured_stdout / set_stdout_capture / prompt_goes_to_stderr`，23 errors，exit 101）→ 实现 → 621/621 GREEN（×3 稳定）。
- 实现（仅 `src/builtins.rs`）：`STDOUT_TO_STDERR: AtomicBool` → `STDOUT_SINK: AtomicU8` + 私有枚举 `StdoutSink{Stdout,Stderr,Capture}`；新增 `pub fn set_stdout_capture(on: bool)`、`pub fn take_captured_stdout() -> Vec<u8>`；`static CAPTURED_STDOUT: Mutex<Vec<u8>>`（const `Vec::new`，中毒 `into_inner` 继续）。`b_print` 按三态写出；`write_debug`（`;` 日志）、`b_input` 提示改用 `prompt_goes_to_stderr()`（`Stdout` 之外一律 stderr，§31 `--json` 语义不变）；`eprint`/`check`/错误渲染未动。`set_stdout_to_stderr(bool)` 签名与行为保留（true→Stderr、false→Stdout），与 capture 互斥（后者整体覆盖三态）。
- 产出/证据: `Temp/runtime-capture-red.txt`（RED 12446 B，23 errors）、`Temp/runtime-capture-green.txt`（GREEN 94674 B）：`cargo test --release --offline --lib` → `test result: ok. 621 passed; 0 failed; 0 ignored`（原 lib 618 + 新增 3）；连跑 3 次均 621/621。`git -c core.whitespace=cr-at-eol diff --check` exit 0；`git diff --stat` 仅 `src/builtins.rs` +209/−16。3 条 warning（`parser.rs tok_semi`、`process_control/http_control Unsupported`）均为本轮未触碰文件的既有 warning。
- 决策: 用单一线程安全三态 `AtomicU8`（而非叠加 bool），保证「最后一次 setter 生效」的互斥语义；捕获只覆盖 `print` 家族，其它输出保持 stderr。并发干扰防护：`test_runner` 单测会调用 `set_stdout_to_stderr`，故新用例持 `SINK_LOCK` 且仅当场景结束时 sink 仍为 `Capture` 才接受结果（有界重试），避免 flaky。
- 下一步: tooling-dev 在 `test_runner.rs` 子进程路径改用 `set_stdout_capture(true)` + `take_captured_stdout()` 作为 `expect.stdout` 的实际 stdout，真 stderr 单独收集；`--json` 旧路径保持不变（本步不碰 cli/test_runner）。
- 阻塞: 无。
## [2026-09-27 21:19] T11 修复批次 — runtime panic 硬化（bug-03/-04 + obs-B-03 + 抽样扩查全修）
- 来源: team-lead 任务书「修复 runtime 侧缺陷 + 全量 panic 硬化排查（用户批准全修）」。依据 `docs/reports/conformance-C-builtins-cli.md` §③（bug-20260927-03/-04）、`docs/reports/conformance-B-semantics.md` §3（obs-B-03）、`docs/spec/interface-contract.md` §10.7/§10.8、`semantics.md` §8.1/§8.2；**range/repeat 行为按 architect ADR `[2026-09-27 21:10]` 落地**。
- 修复（每条均先复现 panic/abort 并留原文）:
  1. **bug-20260927-03** `repeat` 溢出 → panic（exit 101）→ `OverflowError`（`容量溢出：所需容量超出可分配上限`，`OverflowMsg::Capacity`）：`src/builtins.rs b_repeat` 补 `isize::MAX` 容量上界（原 `checked_mul` 仅挡 `usize` 溢出，漏 `(isize::MAX, usize::MAX]` 窄带）。**同源** `"s" * n`（`src/evaluator.rs repeat_str`）同修。
  2. **bug-20260927-04** `range` 超大 n → panic（exit 101）→ `OverflowError`（同消息）：`b_range` 加「`n × size_of::<Value>()` 超 `isize::MAX`」容量预检（按 ADR）。
  3. **obs-B-03** 索引越界**写入**插入符 col 2（`[`）→ 修为 col 1（基座 `a`），与**读取**（基座 `a`）一致：`exec_assign` 写路径统一用 `target.span`（基座 span）替代 `seg.span`，`read_segment` 增参 `err_span`。
  4. **抽样扩查新发现 2 类可达 panic**（审计报告未列）：① 格式说明符**超大 width** → 分配 abort（`memory allocation of 99999999998 bytes failed`）；② 超大 **precision** → `core::fmt` panic（`Formatting argument out of range`，实测 ≥65536）。修为 `MAX_FMT_WIDTH=1_000_000` / `MAX_FMT_PRECISION=65535` → 受控 `ValueError`（`格式说明符非法：…`，syntax §2.8）。
  5. `src/error.rs`：按 ADR 新增 `OverflowMsg::Capacity`（无字段）+ `message()` 分支（ADR 明示由 runtime-dev 落地）。
- 产出/证据:
  - 修复前（`target\debug\lfz.exe run`）：`repeat(2^62,"ab")` / `range(2^62)` / `"ab"*2^62` → `panicked ... capacity overflow`，exit **101**；`"${1:99999999999d}"` → `memory allocation of 99999999998 bytes failed`，exit **-1073740791**；`"${1.5:.999999999f}"` → `panicked at src\evaluator.rs:1768 ... Formatting argument out of range`，exit **101**。
  - 修复后（同命令）：三条 → `OverflowError: 容量溢出：所需容量超出可分配上限`，exit **2**；两条 fmt → `ValueError: 格式说明符非法：…`，exit **2**（stderr 字节 hex 核验 UTF-8 `e5 ae b9 e9 87 8f …`）。
  - obs-B-03：`a[5]=9` → `--json` `col:1`（基座 `a`）；`print(a[5])` → `col:7`（基座 `a`）——两形态插入符同指基座首字符。
  - `cargo build` / `cargo build --all-targets` → **0 warning**；`cargo test` → **451 passed / 0 failed / 0 ignored**（lib 368 + main 47 + cli 24 + test_runner 12；新增 **6**）；`target\debug\lfz.exe test` → **PASS 85 / FAIL 0 / ERROR 0**，exit **0**。
  - `git diff --stat -- src/` → `src/builtins.rs 60+/4-`、`src/error.rs 32+/2-`、`src/evaluator.rs 198+/10-`（合计 290+/16-）。新增/修改单测 6 条（repeat/range 容量溢出、`string*int` 容量溢出、写入 span、格式上限、`OverflowMsg::Capacity` 消息）。
- 决策: 追加 ADR `[2026-09-27 21:19]`（runtime panic 硬化：两条容量溢出消息 + 格式说明符上限）。改动文件仅 `src/builtins.rs` / `src/evaluator.rs` / `src/error.rs`（`error.rs` 按 architect ADR 明示授权落地 `OverflowMsg::Capacity`）。
- 未决（回报 team-lead，**未自行决定**）: ① **parser 深嵌套**（`((((…))))` / `[[[[…]]]]`，~2e5 层）→ **main 线程栈溢出**（exit -1073741571），属 `src/parser.rs`（core-dev），建议加解析深度上限 + `SyntaxError`；② `range` 容量预检边界 = `isize::MAX` 字节，仍存在 `n×16 ≤ isize::MAX` 但物理不可分配的 OOM-abort 窄带（ADR 所定边界；彻底可控需 `try_reserve`，待裁定）；③ `Display` 无深度上限（`a=[a]×2e5` 实测未溢出，仅理论残余）。
- 阻塞: 无。
## [2026-09-27] bug-20260927-01 修复 — `s["k"]()` 未绑定 `self`（`s.k ≡ s["k"]`）
- 来源: team-lead 任务书「修 bug-20260927-01」（轻量启动）。依据 `docs/spec/semantics.md` §4.5（L51 明文 `s.k ≡ s["k"]` … 并调用（`self` 绑定））+ §3.7；缺陷单见 `docs/reports/P9-verification.md` §5。
- 复现（修复前，`#42` 前缀临时文件置于预批准 `%TEMP%\opencode`）: `print(p.norm2())` / `print(p["norm2"]())` → stdout `25`，stderr `NameError: 未定义的名字 'self'`，`--json` = `{"ok":false,"error":"NameError",...}`，exit=2。修复后 → stdout `25\n25`，stderr 0 bytes，`--json` = `{"ok":true}`，exit=0。
- 完成（`src/evaluator.rs` `eval_call`，改动最小，只补一条语义）:
  - 在既有 `ExprKind::Field`（`recv.m(...)` 绑定 `self`）分支后，新增 `ExprKind::Index { object, index }` 分支：先求 object、再求 index；**仅当** 接收者为 `Value::Struct(_)` 且键为 string（`iv.as_str().is_some()`）时，`index_read` 取字段后以 `Some(recv)` 作 `self_override` 调用（与 `.字段()` 完全同路径，`piped=false`）；其余（数组下标、非 string 键）走原通用路径（`self_override=None`，保留 `piped`）——**不改变数组下标调用 / 非函数字段 / 数据面 A5 等任何既有行为**。
  - 未改 `docs/spec/**`（规范已写明，只需实现对齐）、未改 `tests/**`、未改 `docs/guide/**`、README；未改他人模块（`error.rs`/`ast.rs`/`parser.rs`/`span.rs`/`lexer.rs`/`loader.rs`）。
- 回归单测（TDD：先失败后通过）: `evaluator::tests::struct_method_via_bracket_index_call_binds_self` —— 断言 `p.norm2() == p["norm2"]()`（同 `self` 接收者，均为 25），且经方括号 / 点号各调一次写自身字段的 `bump()` 后 `p["n"] == 2`（`self` 生效的直接证据）。
- 产出/证据:
  - `git diff --stat` → `src/evaluator.rs | 99 +++...`（**1 file changed, 99 insertions(+)**），`git status --porcelain` 仅 `M src/evaluator.rs`。
  - `cargo build --message-format=json 2>$null | Select-String '"level":"warning"'` → **WARNINGS=0**；`cargo build` → `Finished`（无 warning/error）。
  - `cargo test` → lib **362 passed / 0 failed / 0 ignored**（基线 361 +1 新增）+ 42 + 16 + 12，合计 **432 → 0 failed**。
  - `cargo run --quiet -- test` → **PASS 82 / 汇总 82 通过 0 失败 0 错误**，exit 0（未破坏、未新增黑盒用例）。
  - 边界回归实跑：`fs[0]()`（数组下标调用）→ `ok:true`；`p["x"]()`（int 字段）→ `TypeError: 不可调用：int 不是函数`；`fs["0"]()`（数组 string 下标）→ 既有 `TypeError` 不变。
- 决策: 无新增 ADR（纯实现对齐既有规范 §4.5，无跨角色契约变更）。
- 下一步: 建议 team-lead 核验后由 release-manager 提交 `fix(runtime): bind self for s["k"]() method call (bug-20260927-01)`；由 verifier 复验并回归。
- 阻塞: 无。
## [2026-09-24 08:54] P3.11 bug-06 接线完成 — `let` 重绑定检查落地，摘掉 `#[ignore]`（lib 361 passed / 0 ignored）
- 来源: team-lead 任务书「完成 bug-20260924-06 的最后一步：接线 `let` 重绑定检查，并摘掉阻塞占位 `#[ignore]`」。依据 ADR `.opencode/team/DECISIONS.md` `[2026-09-24 00:30] …P3.11 验收 3 处规范裁定` 裁定 1 #2、`docs/spec/semantics.md` §4.5.2/§8.1、`docs/spec/interface-contract.md` §10.8。
- 完成:
  - **前提已满足**：core-dev 已在 `src/error.rs` 落地 `TypeMsg::ImmutableRebind { name: String }`（消息逐字符 `不能重新赋值 let 变量 '{name}'；let 只锁重绑定，不锁内容`，`class_name()` 仍映射 `TypeError`）。**未改 `error.rs`**（红线）。
  - **`src/evaluator.rs` 接线（tri-state）**：新增模块级私有 `enum AssignOutcome { Assigned, Immutable, NotFound }`；`Interp::assign_name` 返回类型由 `bool` 改为 `AssignOutcome`，沿 **env 链 → 捕获 cell → globals** 内→外解析，命中 `Env::local_mutable(i) == Some(false)` / 捕获 `mutable == false` → `Immutable`（**不写入**）；`exec_assign` 无后缀分支 match 三态：`Assigned` → `Ok`，`NotFound` → 既有 `NameError`（`self` 保持 `NotFound`，行为不变），`Immutable` → `type_error(TypeMsg::ImmutableRebind { name }, target.span)`（`span` = 赋值目标首字符）。
  - **捕获 cell 携带可变性**（ADR 裁定 1 #2 要求）：`src/value.rs` 新增 `pub type CapturedVar = (Rc<str>, Cell, bool)`，`UserFn.captured` 由 `Rc<Vec<(Rc<str>, Cell)>>` 改为 `Rc<Vec<CapturedVar>>`；`evaluator.rs` `Scope.captured` 同步改型；`make_closure` 捕获时读 `Env::local_mutable(idx)`（`unwrap_or(true)`）写入标志并随继承传递 → 支持**闭包内**判定捕获的 `let` 重绑定。
  - **`let`/`var` 定义与 `a[i]=` / `s.k=` 容器路径不变**（A1；后两者不经 `assign_name`）。
  - **摘除 `#[ignore]`**：`let_rebind_is_type_error` 移除 `#[ignore]` 及其注解，并扩充为覆盖两条路径（① 顶层 `let`（globals）；② 闭包捕获的 `let`（captured cell））——保持为**单个**测试函数以维持验收计数 **361**。消息断言以 `error.rs` 落地实现为准（逐字符）。
- 产出:
  - `git diff --stat -- src/value.rs src/evaluator.rs` → `2 files changed, 111 insertions(+), 38 deletions(-)`（evaluator.rs 139 行变动、value.rs 10 行）。**仅动自有模块**；未改 `src/span.rs`/`src/error.rs`/`src/loader.rs`/`src/lexer.rs`/`src/ast.rs`/`src/parser.rs`、未改 `docs/spec/`、`Cargo.toml`。
  - `cargo build` → `Finished`（**0 warning**）；`cargo build --tests --message-format=json 2>$null` → `WARN_COUNT=0`。
  - `cargo test` → lib **`361 passed; 0 failed; 0 ignored`**（基线 360 passed / **1 ignored** → ignored **1 → 0**）+ bin **9 passed** + `tests/cli.rs` **7 passed**（全绿）。
  - `cargo test --lib let_rebind_is_type_error` → `1 passed; 0 ignored`；`cargo test --lib var_rebind_is_still_allowed` → `1 passed`。
  - **bug-06 真实 CLI 证据**（临时文件置于预批准 `%TEMP%\opencode`，均以 `#42` 前缀）：`let a = 1; a = 2` → **EXIT=2**，stderr `TypeError: 不能重新赋值 let 变量 'a'；let 只锁重绑定，不锁内容`；闭包捕获版 → **EXIT=2**，同消息（`'x'`）；`var b = 1; b = 2; print(b)` → **EXIT=0**、stdout `2`。
  - **bug-09 未回归**：深递归 `.lfz` → **EXIT=2**，stderr **123 行**、`  File "` 帧行 **40**、第 32 行 `  ... 省略 9961 帧 ...`、末行 `RecursionError: 递归深度超限（超过 10000 层）`。
- 决策: 无新增 ADR（严格落地既有裁定 1；`CapturedVar` 为裁定 1 #2 明令「捕获 cell 须携带可变性」的实现细节）。
- 下一步: 待 team-lead 核验；建议 release-manager 提交 `fix(p3): enforce let rebind TypeError (bug-20260924-06)`。
- 阻塞: 无。
## [2026-09-24 08:46] P3.11 缺陷落地 — bug-09（traceback 折叠）完成；bug-06（`let` 重绑定）阻塞于 core-dev
- 来源: team-lead 任务书「落地架构师已裁定的两条非阻塞缺陷」；依据 ADR `.opencode/team/DECISIONS.md` `[2026-09-24 00:30] [language-architect] P3.11 验收 3 处规范裁定`（裁定 1 / 裁定 3）、`docs/spec/semantics.md` §4.5.2/§8.2/§8.4、`docs/spec/interface-contract.md` §10.3/§10.8。
- 完成:
  - **bug-20260924-09（完成）**：`src/cli.rs` `render_error` 的人类可读 traceback 增加**显示层折叠**（§8.2）：帧数 `T ≤ 40` 逐帧原样；`T > 40` → **首 10 帧** → 一行 `  ... 省略 {T−40} 帧 ...`（前缀 2 空格）→ **尾 30 帧**。新增规范常量 `TRACEBACK_HEAD=10` / `TRACEBACK_TAIL=30` / `TRACEBACK_FOLD_THRESHOLD=40`，新增 `push_frames` / `push_trace_frame`。**数据层不动**：`TracedRun.frames` / `LzError` 保持**完整不折叠**（§10.3 / §8.4）。
  - **bug-20260924-06（阻塞，按任务书 ⚠️ 停工）**：ADR 裁定需**新增 `TypeMsg::ImmutableRebind { name: String }`**（`src/error.rs`，属 core-dev）。`Select-String src\*.rs -Pattern ImmutableRebind` 确认**当前不存在**（仅 `docs/spec/interface-contract.md` §10.8 有定义）→ 无法命名该变体 → 无法抛出 → 负例无法通过。**未改 `src/error.rs`**（红线）；求值器侧接线待 core-dev 落地后执行（清单见 STATUS「待办 / 阻塞」）。
- 产出:
  - `git diff --stat -- src/cli.rs src/evaluator.rs` → `cli.rs +102/−6`、`evaluator.rs +29`；仅动自有模块。
  - `cargo build --tests --message-format=json` → **warnings=0 errors=0**。
  - `cargo test` → **360 lib**（`359 passed / 1 ignored / 0 failed`）+ **9 bin**（全过）+ **7 tests/cli**（全过）= **375 passed / 0 failed / 1 ignored**（基线 `373 passed`，未破坏）。
  - bug-09 回归 `cli::tests::deep_recursion_traceback_is_folded`（bin）→ **ok**；bug-06 正例 `evaluator::tests::var_rebind_is_still_allowed` → **ok**；bug-06 负例 `evaluator::tests::let_rebind_is_type_error` → **`#[ignore]`**（`--ignored` 运行证实当前因缺陷而 panic：`let 重绑定应报错`）。
  - 真实 CLI 证据：`lfz run` 深递归文件 → stderr **123 行**（原 ~30000 行），`  File "` 帧行 **40**，含逐字符 `  ... 省略 9961 帧 ...`（T=10001，N=9961），末行 `RecursionError: 递归深度超限（超过 10000 层）`，退出码 **2**。
- 决策: 无新增 ADR（严格照 language-architect 裁定，无自主设计）。
- 阻塞: **bug-06 待 core-dev 在 `src/error.rs` 增 `TypeMsg::ImmutableRebind { name: String }`**。落地后 runtime-dev 接线 `exec_assign`（tri-state + captured 可变性）并移除 `#[ignore]`。
- 下一步: 待 core-dev #1 → 完成 bug-06 求值器接线 + 启用负例。
## [2026-09-24 04:00] P3.9b — `src/builtins.rs`：7 个高阶内置（§10.7 全表 54/54 齐备）
- 来源: team-lead 任务书「P3.9b — `src/builtins.rs`：7 个高阶内置」；依据 `docs/spec/interface-contract.md` §10.7（HOF 签名/语义 + 边界补钉）、§8.1（错误类↔消息）、§10.8（`R<T>`），`semantics.md` §4.5.6（全序）、§8.1。
- 完成:
  - **调用能力注入（关键决策）**：新增 `pub type Invoke<'a> = &'a mut dyn FnMut(&Value, &[Value], Span) -> R<Value>` 与 `HofFn`；7 个 HOF 只依赖此窄接口。**为何 `&mut dyn FnMut` 而非任务书推荐的 `&dyn Fn`**：`call_user` 需 `&mut self`（改递归深度 `depth` + 压/弹 `trace` 帧栈），共享借用无法表达可变能力。**为何不做求值器特判**：会割裂内置表并破坏「脱离 evaluator 可测」。
  - **求值器侧**：新增 `Interp::call_value`（非函数 → `NotCallable`；函数 → `call_user`）；`eval_call` 内置派发由 `builtins::call` 改调 `builtins::call_with(..., &mut invoke)`（`invoke` = 就地闭包）。
  - **表结构**：保留 `TABLE: [Builtin; 47]` 与 `lookup` / `call` **语义与签名不变**；新增 `HOF_TABLE: [Hof; 7]`、`lookup_hof`、`HOF_NAMES`、`call_with`；`is_builtin` = 两表并集；`BUILTIN_NAMES` 47 → **54**。
  - **7 个 HOF 语义**（全部 data-last、A1 返回新值、错误带调用点 span）：`map` 逐元素；`filter` 谓词须 `bool` 否则 `TypeError::ConditionNotBool`；`reduce` 左折叠 `f(acc,x)`、空→`init`；`sortBy` 按 key 升序**稳定**；`minBy`/`maxBy` 空→`ValueError`「空数组没有极值（{func}）」、非空返回原元素；`each` 仅副作用、返回 `nil`。回调**先校验**为函数（空容器也对非法 `f` 报错）。
- 产出:
  - `Get-ChildItem src\builtins.rs,src\evaluator.rs` → builtins.rs **90390 B**、evaluator.rs **119972 B**（合法 UTF-8）。
  - `cargo build` → `Finished`（**0 warning**）；`cargo build --tests --message-format=json 2>$null` → `warnings=0 errors=0`。
  - `cargo test` → **`256 passed; 0 failed; 0 ignored`**（基线 246 + 净新增 10）。
  - 新增测试（11；替换 1 条过时断言）：builtins `hof_map_returns_new_array_and_leaves_original` / `hof_filter_requires_bool_predicate` / `hof_reduce_folds_left_to_right` / `hof_sort_by_is_stable_and_uses_key` / `hof_min_by_max_by_and_empty_value_error` / `hof_each_visits_all_and_returns_nil` / `hof_callback_type_and_arg_count_checks` / `hof_names_are_registered`；evaluator `e2e_hof_map_routes_and_rejects_non_function_callback` / `e2e_hof_data_last_and_arg_count_checks` / `hof_drives_user_closures_through_evaluator`。单测均传 **stub 回调**（不依赖 evaluator）；另含 2 条 `lex+parse+eval` + 1 条程序化 AST 闭包全链路。
- 决策: 追加 ADR `[2026-09-24 04:00] [runtime-dev] P3.9b 高阶内置：调用能力注入（Invoke ABI）+ §10.7 全表 54/54 齐备`。**未**改 `docs/spec/`、`error.rs`、`span.rs`、`loader.rs`、`lexer.rs`、`ast.rs`、`parser.rs`、`Cargo.toml`。
- 缺口（上报，不自行发明）: (1) parser 尚无 lambda → HOF 成功路径暂以程序化 AST 覆盖，待 lambda 落地改回 e2e；(2) 请 architect 确认「回调先校验 / `filter` 非 bool 用 `ConditionNotBool`」； (3) v1 内置非一等值 → `map(len, xs)` 不可写（与 spec §9 样例一致）。
- 下一步: 待 team-lead 核验；parser lambda 落地后补成功路径 e2e。
- 阻塞: 无。

## [2026-09-24 02:30] P3.8 — `src/evaluator.rs` 语义定稿（§4.5 确定性八项 / A4 / A5 / A6 / RecursionError / `;;` / traceback）
- 来源: team-lead 任务书「P3.8 — `src/evaluator.rs` 语义定稿」，依据 `docs/spec/semantics.md` §4.5（全节）/§3.6/§3.7/§8，`interface-contract.md` §10.3/§10.4/§10.5/§10.8。
- 完成:
  - **§4.5 确定性八项**：B1 求值序（二元左→右、赋值 key→rhs、数组/struct 字面量书写序、短路）；B2 `for` 迭代快照；B3 struct 键 UTF-8 字节序升序；B4 迭代/递归栈上限；B6 `float` IEEE（`NaN` 比较、`±Inf`、除零不产 Inf）；B7 struct 实例化平拷贝；B13 `int→float` 加宽（唯一入口 `Value::as_f64`）+ 精确比较。
  - **RecursionError（B4）**：`Interp.depth` 帧深计数，`> RECURSION_LIMIT(10000)` → `LzError::Recursion { depth, limit, span }`；**深结构**路径经新 `Value::deep_eq_bounded(other, limit) -> Result<bool,u32>`（`==`/`!=` 接入，超限转 `RecursionError`）。
  - **求值线程（关键工程决策）**：树遍历器 10000 层递归在 8 MiB / 64 MiB 栈均**栈溢出**，故 `eval_module_traced` 在 **256 MiB 大栈线程**上求值；结果经 `Transfer<T>`（`unsafe impl Send`，`join` happens-before 保证不并发）跨线程移交。
  - **A4**：`check` 非致命（`builtins` 已实现；单测确认返回 `false` 且**继续执行**、不产 `LzError`）；`assert` / `fail` 致命（`AssertionError`，消息构造方组装：`断言失败：{msg}` / `{msg}`）。
  - **A5**：单测锁定 struct 数据面（`keys`/`values`/`entries`/`display`/`==`/`has`/`len`）**不含**函数值字段。
  - **A6**：`==` 环安全（重访即相等）+ 身份优先；`!=` 取反；端到端构造自引用环验证不报错、不死循环。
  - **`;;`（Dump）**：新增纯函数 `pub fn render_dump(&[(Rc<str>, Value)]) -> String`（行格式 `<name> ： <value>`，U+FF1A 全角冒号）；`visible_entries` 沿可见链**内→外**、同层**声明序（slot 升序）**、**遮蔽去重**；Dump 处理器仅收集 + 写 **stdout**。
  - **traceback**：新增 `pub fn eval_module_traced(&Program) -> TracedRun` 与 `TracedRun::frame_name`；按 §10.3 N1「进入 Call 先更新当前帧 span 为调用点，再压新帧」，帧栈自最外层→最内层，位置用 `Span`（line/col）。
  - **跨模块扩展**（只改 runtime-dev 自有模块）：`value.rs` 增 `deep_eq_bounded`（`deep_eq` 签名/行为不变）；`env.rs` 增 `Env::bindings()`（声明序）。
- 产出:
  - `Get-ChildItem src\evaluator.rs,src\env.rs,src\value.rs` → evaluator.rs **114981 B**、env.rs **22303 B**、value.rs **45986 B**（均合法 UTF-8）。
  - `cargo build --tests --message-format=json 2>$null` → **warnings = 0**。
  - `cargo test` → **`226 passed; 0 failed; 0 ignored`**（新增 `evaluator::tests::*` **15**，全绿）。
  - 新增测试（15）：b1_evaluation_order_is_left_to_right / b2_for_iterates_over_snapshot / b3_struct_keys_are_byte_order_sorted / b4_deep_recursion_yields_recursion_error / b6_float_ieee_rules / b7_struct_instantiation_is_flat_copy / b13_int_float_widening_is_the_only_implicit_conversion / a4_check_nonfatal_assert_and_fail_fatal / a5_struct_data_plane_excludes_method_fields / a6_equality_is_cycle_safe_and_identity_first / dump_render_is_pure_and_formats_lines / dump_visible_entries_inner_to_outer_shadow_dedup / dump_statement_runs_and_returns_nil / traceback_frames_follow_call_site_rule / end_to_end_lex_parse_eval_smoke。
- 决策: 追加 ADR [2026-09-24 02:30]（求值大栈线程 + `TracedRun` traceback ABI + `deep_eq_bounded` + 规范缺口）。**未**改 `docs/spec/`、`error.rs`、`ast.rs`、`parser.rs`、`span.rs`、`lexer.rs`、`loader.rs`、`Cargo.toml`。
- 缺口（上报，不自行发明）: (1) `LzError`（§10.4）无帧栈字段而 §10.3 要求写入 → 新增 `eval_module_traced` 带出帧栈，请 architect 确认；(2) `let` 重绑定错误类未定义（仍不强制）；(3) `Display`/`fmt` 无法返回 `RecursionError`（深结构仅 `==` 路径收口）；(4) `StructDef` 模板 `==` 仍同一性（承 P3.6b）。
- 事故与恢复: 一次误用 PowerShell `Get-Content`+`Set-Content` 改 `src/evaluator.rs`，导致 UTF-8 中文双重编码 + 换行吞并（源码结构性损坏）；经 `git checkout HEAD -- src/evaluator.rs`（HEAD 恰为 P3.7 基线 79980 B）恢复后，**全程改用 `edit`/`write` 工具**重做本批编辑。已将教训写入 STATUS「关键经验」。
- 下一步: 待 team-lead 核验 P3.8；P3.9b（7 个高阶内置）。
- 阻塞: 无。

## [2026-09-24 01:30] P3.7 — `src/evaluator.rs` 核心（树遍历求值器：表达式 / 语句 / 控制流 / 函数与闭包 / 调用）
- 来源: team-lead 任务书「P3.7 — `src/evaluator.rs` 核心」，依据 `docs/spec/semantics.md` §3.6/§3.7/§4/§4.2/§4.5.1–§4.5.11，`interface-contract.md` §10.2/§10.3/§10.5/§10.6/§10.7/§10.8。
- 完成:
  - **公开入口**：`pub fn eval_module(&Program) -> R<Value>`（返回最后一条语句值）、`pub fn run(&Program) -> R<()>`。（AST 类型名为 `Program`，非 `Module`。）
  - **表达式**：字面量（Int/Float/Str/Bool/Nil）、标识符、`self`、数组、struct 字面量/实例化、字段、下标、调用、一元（`-`/`!`）、二元（算术/比较/相等）、短路逻辑、`if`、插值（含格式说明符子集 `[fill]align/sign/0/width/.precision/type`）、lambda。
  - **语句**：`let`/`var`、赋值（`=`/`+=`/`-=`/`*=`/`/=`/`%=`；`a[i]=v`/`s.k=v` **原地修改** A1；嵌套路径写入）、`if`、`while`、`for…in`（array 元素快照 / struct 数据字段键字节序快照，§4.5.4）、`break`/`continue`/`return`、`fn` 声明（递归）、`struct` 声明（默认值 + 方法）、块作用域。
  - **A2 捕获**：闭包创建时对非顶层具名局部 `Env::capture_local` 原地升级为共享 `Cell`，闭包与定义作用域共享；`for`/`while` 每轮新子作用域 → **每轮独立 cell**。
  - **调用**：用户函数（新帧挂在 `globals` 下 + 参数绑定 + 返回）、内置（ABI `fn(&[Value], Span) -> R<Value>`，**`Span` 取调用点**）、方法（`recv.m()` 绑定 `self`）。
  - **错误**：`R<T>` 冒泡，位置取节点 / 调用点 `Span`（新增测试锁定非 `Span::START`）。
  - **名字解析 = 运行时查名**（见 ADR）：`env.rs` 增 per-scope 名字表（`define_named`/`local_index`/`get_local`/`set_local`/`capture_local`/`named_indices`），查名顺序 调用帧/块 → 捕获 cell → globals。
  - **跨模块扩展**：`value.rs` `Closure` 增 `user: Option<Rc<UserFn>>`、新增 `UserFn`、`StructDef` 扩为 `{name, fields, methods}` + `Value::struct_template`；`Closure::named/anonymous`、`Value::struct_def` 签名不变。
- 产出:
  - `Get-ChildItem src\evaluator.rs` → **`evaluator.rs  79980`**（原 182 B；合法 UTF-8）。
  - `cargo build --message-format=json 2>$null | Select-String '"level":"warning"'` → **0 warning**。
  - `cargo test` → **`195 passed; 0 failed; 0 ignored`**（新增 `evaluator::tests::*` **26** 个，全绿）。
  - 新增测试名（26）：arithmetic_precedence_and_string_concat / int_overflow_and_division_by_zero / modulo_python_semantics / comparisons_and_nan_ieee / equality_is_deep_and_cycle_safe / logical_short_circuits / if_expression_yields_branch_value / while_loop_accumulates / for_loop_with_break_and_continue / for_over_struct_iterates_keys_sorted / factorial_recursion / closure_counter_shares_cell / loop_iterations_get_independent_cells / user_fn_arity_mismatch_is_type_error / array_index_read_and_negative / a1_array_write_is_visible_through_alias / a1_struct_field_write_through_alias_and_dynamic_add / nested_index_write_through_path / struct_template_method_binds_self / struct_template_defaults_are_reevaluated_per_instance / builtins_len_push_str_range / builtin_call_span_is_call_site_and_argcount_checks / interpolation_plain_and_format_spec / function_body_block_value_is_last_expr / return_propagates_out_of_loops_and_branches / runtime_errors_carry_node_span。
- 决策: 追加 ADR [2026-09-24 01:30]（运行时查名策略 + A2 捕获 + `Env`/`value.rs` 扩展 + 4 项规范缺口）。**未**改 `docs/spec/`、`error.rs`、`ast.rs`、`parser.rs`、`span.rs`、`lexer.rs`、`loader.rs`、`Cargo.toml`。
- 缺口（上报，不自行发明）: (1) `let` 重绑定的错误类 §8.1 未定义 → 本批**存储** `mutable` 但**暂不强制**；(2) `;;`（`Dump`）输出、`ScopeDebug`/`def_scope` 可见链 → P3.8；(3) `RecursionError`（帧深上限）与 `TraceFrame`/traceback 组装 → P3.8（当前无限递归无保护）；(4) §4.5.5 深结构 10000 层上限仍未施加（承 P3.6b 遗留）。
- 下一步: P3.8（`Dump`/`;;`、`check` 专项、`RecursionError`、traceback、`let` 不可变性）；P3.9b（HOF 需将 `call_user` 提升为可复用 ABI）。
- 阻塞: 无。
## [2026-09-24 00:40] P3.6b — `src/value.rs` 值语义辅助（A6 环安全深相等 + §4.5.6 全序）唯一共享实现
- 来源: team-lead 任务书「P3.6b — 值语义辅助落 `src/value.rs`」，依据 `docs/spec/semantics.md` §4.5.6（全序）/§4.5.7（精确比较）/§4.5.9（A5/A6）/§3.7，`interface-contract.md` §10.7。
- 完成:
  - `src/value.rs` 新增**唯一**公开 ABI（P3.7/P3.9b 消费）:
    - `pub fn Value::deep_eq(&self, other: &Value) -> bool` —— A6：`Rc::ptr_eq` 身份优先 → 标量（§4.2/§4.5.6/§4.5.7）/ 容器结构比较；容器维护「已访问有序对集合」，重访 ⇒ 相等（环安全）；struct 忽略函数值字段（A5）、键集字节序、键序无关。
    - `pub fn Value::total_cmp(&self, other: &Value) -> Option<Ordering>` —— §4.5.6 全序：`-Inf<有限<+Inf<NaN`；int/float 混合按 §4.5.7 精确；仅同类别可比，否则 `None`。
    - `pub fn Value::order_kind(&self) -> Option<OrderKind>` + `pub enum OrderKind { Num, Str }`。
    - `pub(crate) const TWO_POW_63: f64`（与 `builtins` 共用）。
  - 私有内核：`eq_rec`（有序对集合 `Vec<(usize,usize)>`，`Rc::as_ptr` 作身份）、`num_eq_int_float`、`cmp_int_float`、`num_order`。
  - `src/builtins.rs` 改造：**删除**内联比较器 `Kind` / `order_kind` / `total_cmp_ok` / `num_order` / `cmp_int_float` + 本地 `TWO_POW_63`；`sort`/`min`/`max` 改调 `Value::total_cmp`，`validate_orderable` 改调 `Value::order_kind`（消除两份口径漂移）。
- 产出:
  - `git diff --stat -- src/value.rs src/builtins.rs` → `2 files changed, 462 insertions(+), 100 deletions(-)`（`value.rs 445+/1-`、`builtins.rs 17+/99-`）。
  - `cargo build --tests --message-format=json 2>$null` → `warnings=0 errors=0`。
  - `cargo test` → **`169 passed; 0 failed`**（新增 value 单测 **15**：`deep_eq_*` 10 + `total_cmp_*` 4 + `order_kind_classification` 1）。
  - 既有 `builtins::tests::sort_is_stable` / `sort_stable_total_order_and_type_error` / `min_max_total_order_and_empty` 仍全绿（行为无冲突）。
- 决策: 追加 ADR [2026-09-24 00:40]（共享 ABI + `StructDef` 相等保守口径 + §4.5.5 深度上限遗留项），供 P3.7/P3.9b/architect 对齐。**未**改 `docs/spec/`、`error.rs`、`env.rs`、`Cargo.toml`。
- 缺口（上报，不自行发明）: (1) `StructDef`（模板）的 `==` 规范未定义——暂取**同一性**；(2) §4.5.5 深结构 10000 层上限（`RecursionError`）在 `deep_eq`/`Display` 中**未**实现（递归实现，无显式迭代栈/`Result`），建议随 P3.7 收口；(3) `< <= > >=` 的 IEEE `NaN→false` 语义**不**由 `total_cmp` 承担，P3.7 须自行处理。
- 下一步: P3.7 求值器消费 `deep_eq`/`total_cmp`；P3.9b HOF 复用 `total_cmp`。
- 阻塞: 无。

## [2026-09-24] P3.9a 契约缺口闭合 — `src/builtins.rs`（清单 3/4/5 落地）
- 来源: team-lead 任务书「改造 `src/builtins.rs`（P3.9a 缺口的代码落地，清单 3/4/5）」，依据 ADR [2026-09-24 00:20] language-architect「P3.9a 契约缺口闭合（6 项）」。
- 完成（逐条）:
  1. `min`/`max` 空数组 → `ValueMsg::EmptyExtremum { func }`（不再 `Convert` 兜底）：`empty_collection_value_error`（L1079）改用新变体；消息 `空数组没有极值（min）` / `（max）`。
  2. `randInt(lo>=hi)` → `ValueMsg::BadRange { lo, hi }`：`b_rand_int`（L884）；消息 `区间非法：5 >= 5`。
  3. `del(k,s)` 仅作用于数据字段：`b_del`（L686）判定由 `raw_fields`「存在即删」改为「数据字段集合」；新增共用谓词 `is_data_field`（L634），`b_has`（L675）复用之；方法字段 → `FieldError`（`结构体没有字段 'm'`）。不变量 `del(k,s) 成功 ⟺ has(k,s)` 由新测 `del_succeeds_iff_has_is_true` 锁定。
  4. 确认对齐（**无代码变更**）: `pop([])` → `Index{-1,0}`（`b_pop` L487）；`insert` 不支持负索引、越界 → `Index{i,len}`（`b_insert` L509）；`floor`/`ceil`/`round` 复用 `int(float)` 口径（`float_to_int` L305：NaN→`Convert{float,int,nan}`、±Inf/超界→`Overflow`）——三者均已满足，仅补断言。
  5. `minBy`/`maxBy`：HOF，属 P3.9b；代码里**无占位实现**（仅文档 TODO），无需改。
- 产出:
  - `git diff --stat -- src/builtins.rs` → `1 file changed, 55 insertions(+), 28 deletions(-)`。
  - `cargo build --tests --message-format=json 2>$null` → `warnings=0 errors=0`。
  - `cargo test` → `135 passed; 0 failed`（builtins 模块 **36** 个测试全绿：新增 `del_succeeds_iff_has_is_true` + 改动 `min_max_total_order_and_empty` / `rand_seed_deterministic_and_rand_int` / `del_returns_new_struct_and_missing_field` / `insert_bounds_and_new_array` / `floor_ceil_round_widen_and_banker`）。
- 决策: 无新 ADR（纯代码落地，遵循既有 ADR 裁定；未新增/改 spec、未改 `error.rs`）。
- 下一步: P3.7 求值器 → P3.9b（7 个高阶内置；`minBy`/`maxBy` 空数组复用 `EmptyExtremum`）。
- 阻塞: 无。（注：本轮 `cargo test` 期间 core-dev 的 `src/lexer.rs` 正在并发编辑，曾出现 2 次瞬时 lexer 测试失败；core-dev 改动稳定后全绿，与本轮 `builtins.rs` 无关。）

## [2026-09-23] P3.9a — `src/builtins.rs`（内置函数第一批：全部非高阶内置）
- 来源: team-lead 任务书「P3.9a — `src/builtins.rs`（内置函数第一批）」，契约 §10.7 全表 + §8.1/§10.8，semantics §3.7/§4.2/§4.5.6/§4.5.7/§4.5.10/§8.1。
- 完成:
  - 稳定 ABI：`BuiltinFn = fn(&[Value], Span) -> R<Value>`、`Builtin{name,min_args,max_args,func}` + `Builtin::call`（集中校参数个数）、`lookup`/`call`/`is_builtin`/`BUILTIN_NAMES`、`static TABLE: [Builtin;47]`（表与名单一致性由测试锁定）。
  - **47 个非高阶内置**全部实现（核心/数组 14、struct 5、字符串 8、数学/随机/转换/IO/断言 20）；**7 个高阶内置**（map/filter/reduce/sortBy/minBy/maxBy/each）留 P3.9b（`// TODO(P3.9b)`）。
  - 规范要点：A1「返回新值、原容器不变」（含 Rc 不同一断言）；A5/B3 数据面 + 字节序升序；§10.7 加宽补钉（`floor/ceil/round/sqrt/pow` 经 `as_f64`，`abs` 同型不加宽）；`int()` 极窄边界（NaN→ValueError / ±Inf→Overflow / 截断超界→Overflow）；银行家舍入 `round`；`div` 向下取整 + `i64::MIN/-1` 溢出；§4.5.6 全序（NaN 最后，int/float 数学精确比较）+ 稳定 `sort`；自实现 `splitmix64` 随机（无第三方依赖）；`check` 非致命 / `assert`·`fail` 致命；错误均携带调用点 `Span`。
- 产出:
  - `src/builtins.rs`（**72102 B / 1549 行**，含单测）。
  - `cargo build --tests --message-format=json 2>$null` → `warnings=0 errors=0`。
  - `cargo test` → **`82 passed; 0 failed`**（P3.6 基线 47 + 本批新增 **35** 个单测）。
- 决策: ABI 由「建议」的 `fn(&[Value])->R<Value>` **扩展为携带调用点 `Span`**（满足「运行时错误必须带位置」红线）；已追加 ADR（跨 P3.7 求值器接口）。
- 缺口（非阻塞，已上报）: `min`/`max` 空数组与 `randInt(lo>=hi)` 的 `ValueError` 无消息模板；`pop([])` 的 `IndexError` 下标未规定；`floor/ceil/round` 对 NaN/Inf/超界的返回未规定；`del` 对方法字段的判定未规定。
- 下一步: 等 P3.7 求值器就绪 → P3.9b（7 个高阶内置）。
- 阻塞: 无。

## [2026-09-23] P3.6 — `src/value.rs` + `src/env.rs`（值模型 + 作用域/cell/ScopeDebug）
- 来源: team-lead 任务书「P3.6 — value.rs + env.rs」，契约 §10.5 + semantics §3.6/§3.7/§4.5.2(A1)/§4.5.3(A2)/§4.5.7。
- 完成:
  - `value.rs`：`enum Value`（八类 + `StructDef` 模板）、`type_name()`、构造便捷函数、`as_f64()` 唯一加宽入口、严格访问器、§3.7 `Display`（含环安全 `<cycle>`、struct 数据面排序/跳方法字段）、`StructObj`。
  - `env.rs`：`Env` 作用域链 + 绝对槽位 + A2 `capture` 原地升级 cell（counter 语义、循环迭代各自独立 cell）；`ScopeDebug`/`ScopeId`/`FuncNameId`/`NameInterner`/`ScopeDebugTable`（内→外 + slot 升序 + 遮蔽去重的 `visible_slots()`）/`ScopeChain`。
- 产出:
  - `src/value.rs`（22760 B）、`src/env.rs`（17621 B）。
  - `cargo build --tests --message-format=json 2>$null` → `warnings=0 errors=0`。
  - `cargo test` → `47 passed; 0 failed`（P3.6 新增 20 个单测；`Value` 16 B 已锁定）。
- 决策: §10.5 的具体类型落地（`ScopeId`/`FuncNameId`/`ScopeChain` 置于 `env.rs`）；`Value` 增 `StructDef` 变体承载 struct 模板。已追加 ADR 供 core-dev 同步（不改 spec）。
- 下一步: 等 team-lead 派 P3.7 `evaluator.rs` 核心。
- 阻塞: 无。

## [2026-09-22] 角色初始化
- 来源: 团队初始化（系统构建）
- 完成: 角色定义与活文档建立
- 产出: `.opencode/agents/runtime-dev.md`
- 下一步: 等待 team-lead 调度

## [2026-10-24 13:28] T11-12 v1.1 内置实现交付
- 来源：team-lead；后续追加用户明确追认文件IO。
- 完成：builtins.rs新增15内置、range1/2参；注册69；8组v11单测先落盘后实现。
- 证据：旧exe red.lfz → TypeError期待1参；red-io.lfz → readFile NameError。cargo历史路径不存在，恢复后调用被中断，尚无新源码编译/测试通过证据。定向/全量测试由team-lead接手。
- 边界：仅builtins.rs及自身STATUS/JOURNAL，未改spec/黑盒/guide，未commit。
- 下一步：统一编译/复验；architect裁决ord/substring/pad复杂度。

## [2026-10-25 00:57] T12-04 Agent数据运行时
- 来源：team-lead任务及冻结interface-contract §16；error.rs两变体专项授权已追加ADR。
- 完成：argv上下文/身份/别名与默认兼容、严格JSON72内置、StructObj字段索引；新增11项边界单测。
- 产出：src/{json_codec,evaluator,builtins,value,error,lib}.rs；docs/reports/T12-runtime-evidence.md及4原始日志。cargo test --lib399/399通过。
- 订正：首轮argv Rust期望漏数组字符串引号，订正后全过；保留失败日志。
- 下一步：CLI/黑盒/性能/独立验收。
- 阻塞：无；未git、未改其他角色交付物。


## [2026-10-25 01:11] T12数字循环性能异常隔离诊断
- 来源：team-lead紧急任务，轻量启动。
- 完成：HEAD旧源码/同字节当前源码同1.90标准profile隔离重建；7轮交错数字循环控制；根target慢binary原字节复制后按路径/名字条件出现正常与较慢两档。所有输出正确，精确机制未知。
- 产出：docs/reports/T12-runtime-performance-diagnostic.md及perf-diagnostic9份原始证据。FB8E同字节末组target181.38ms/Temp同名174.66ms/dist99.22ms，不能归因为源码或缓存bug。
- 决策：不盲改argv/索引，不调整阈值或规模；按team-lead指定Temp/T12/perf-subject.exe统一旧新条件后由perf复测。
- 下一步：perf正式复测/独立验证。
- 阻塞：无；本次未修改源码/Cargo参数、不git、不清target。


## [2026-10-25 22:52] T12恢复后的CPU控制与窄while优化
- 来源：team-lead紧急任务恢复，轻量启动；上轮额度中断不等于完成。
- 诊断：同subject/同CPU/同优先级与CPUtime确认首版主要回归仍存在。cold/inline/Box/Rc索引及模块撤回候选均未形成有效修复，所有控制源码/结果保全；不宣称编译器或缓存根因。
- 完成：architect批准无直接Decl/FnDecl/StructDecl的while省每轮空Env，检查循环前一次；5项语义回归、全Rust522/522、黑盒166/166、实际dump文本与JSON通道PASS。
- 性能证据：固定CPU0 500k旧113.12/首版197.72/候选101.81ms，CPU93.75/171.875/78.125ms；正式全负载性能由perf另测。
- 产出：src/evaluator.rs；docs/reports/T12-runtime-performance-diagnostic.md与完整原始证据。target/dist821760B，SHA7641b1ba98551d8726918b320d18501d62e30faa5c8c5c08fe2dc789a4748d81；首版exactexe/source/Cargo快照及variant源码归档均逐项回读。
- 纪律：未改Cargo/profile/阈值/旧测试，不git；构建复制dist已专项授权，全部临时项目内；安全清约248MB已完成中间物保留唯一证据。
- 下一步：perf正式复验，verifier独立验收，发布经理收口。
- 阻塞：无代码阻塞，性能验收待定。


## [2026-10-25 23:16] T12最后两项构建候选筛选
- 来源：team-lead轻量启动，聚焦启动与短任务效率，不再扩展无结论模块诊断。
- 完成：隔离opt-level=2与s，其余release参数不变；方法先冻结，4版本同subject/换字节5秒/2预热7正式/8case，288进程输出全部正确。
- 证据：docs/reports/T12-runtime-startup-candidates.md及startup-candidates归档。opt2体积821760→759808B、noop17.9451→14.6609ms，500k88.4131→89.6030ms、大struct23.3245→21.1936ms；其余部分负载成本增加。opts632320B但500k108.1174ms不优先。
- 门槛：原固定线未改，8项旧5/8、7641 4/8、opt2/opts5/8；不是完整19项性能通过。
- 下一步：建议team-lead决定opt2体积/启动取舍，release-manager唯一改主profile后完整复验。
- 纪律：主Cargo/dist及正式源码均未改，不git；全部临时/归档项目内，未删旧失败证据。

## [2026-10-27 19:29] T13高阶调用与join分配优化
- 来源：team-lead派发；用户要求自动连续推进，架构师批准两项语义不变内部优化。
- 完成：去逐回调args.to_vec；join去Value快照，保留回调输入快照及所有既有语义。先七回归旧实现7/7，再候选8/8；cargo test --release530/530，0failed/ignored。
- 产出：src/evaluator.rs、src/builtins.rs；docs/reports/T13-runtime.md、T13-runtime-evidence/。候选761344B、SHA9cda0c6fd5d85178335e8b758a843fc5f66574826bab4a80f2418a318e171cf9。
- 决策：不改profile/AST/spec/旧测试/旧基线，dist47ED保持；性能由perf独占正式计时，作者停止构建/测试。
- 下一步：双基线原19线性能与独立功能/语义验收；不得以源码少分配冒称所有负载变快。
- 阻塞：无实现阻塞，等待独立验收；R304仍开放。

## [2026-10-27 19:51] T13性能候选拒收并撤回生产实现
- 来源：team-lead裁定正式同期测量未提供验收改善证据；verifier先核冻结源码指纹，收到GO后再撤回。
- 完成：两源码生产前缀准确恢复cbc974b，逐字节与Git对象一致；保留全部8新增测试、原作者530功能证据/manifest及失败测量，不改历史。
- 产出：T13-runtime-evidence/retraction-source-check.json；T13-runtime.md追加拒收与撤回节。
- 决策：不再次择窗测同候选，不将旧9CDA exe当恢复源码产物；未编译/测试/改dist/profile/spec/Git。
- 下一步：tooling统一T14最终release验证保留8测试，恢复后结果另记；R304开放。
- 阻塞：无源码阻塞，已向调度者报源码就绪。

## [2026-10-29] T15 attempt实现与作者验收
- 来源：team-lead明确GO，spec §18冻结。实现特殊Interp内置与完整状态恢复，variant业务白名单，非捕获原传播。
- 证据：T15-runtime.md/manifest，549release全过、7新增unit；真实NameError红测保留，元数据3项调整已明确授权。
- 产物782848B/1a5a3d1c…63dd6c，未改dist/profile/旧行为测试/CLI/Git，停止编译。
- 下一步：下游独立验收；R304OPEN。

## [2026-10-29] T16-A运行时只读审查
- 读取PROJECT_STATE/TEAM_BOARD/自身STATUS及runtime角色；rg与源码片段核对单globals五条依赖、UserFn/TracedRun构造点、TraceFrame Copy shape和attempt恢复路径。
- 建议先legacy0 identity与函数origin表，不在A切换globals；session持Env避免闭包强Rc全局环，fault定位深处冻结，C补active状态恢复。
- 未改产品/测试/spec、未编译或Git；已向team-lead汇报，待契约冻结再实施。

## [2026-10-29] T16-A运行时基础实现与作者验收
- 依据§19添加home_module/active_module ENTRY、TracedRun可选来源sidecar，严格校验原子替换和安全Option查询；旧语言/CLI/Result字段不变。
- 新runtime7unit定向通过；与core6合并完整release562/562/build通过。target65a29eae…/783872B，日志与manifest已保全。
- 无模块执行/性能/正式发布声明，未改旧test/dist/profile/Git；停止编译/改源交下游。

## [2026-10-29] T16-B模块执行预检源码交接
- 已按§20.8给统一旧入口添加整Program首声明guard、单module帧及两叶节点防御match；3新增unit覆盖6入口和late export副作用预阻断。
- git diff --check通过，未编译；core统一执行release后才有行为验收，源码/报告已交team-lead。
- 无globals/session/C实现、不改dist/profile/旧测试/Git；腾slot等C契约。

## [2026-10-30] T16-B中断恢复只读核对
- 按轻量任务仅读自身STATUS和实际evaluator guard/3unit、spec§20.8；确认Interp前完整root预检、精准首次span、单MODULE帧及两个AST防御分支均落盘。
- git diff --check src/evaluator.rs通过；未编译、未改代码。core唯一release --lib统一验证，尚不宣称通过；若编译问题再由team-lead唤醒修复。
- 本人收工腾slot给tooling，不Git不调度。

## [2026-10-30] T16-C库阶段完成交接
- §21单session graph执行、home globals/来源栈/attempt恢复、TemplateContext默认值上下文与资源保护已在value/evaluator完成。9新增C unit。
- 默认--lib448通过/8旧canonicalize权限失败保留；parent同一harness提权串行456/456通过，不改旧test。真实缺API红测与作者fixture/测试编译失误日志全留存。
- 报告/manifest完成，源码冻结；不再编译，tooling唯一完整release和CLI整合，dist/profile/Git未改。R304OPEN，无正式发布声明。

### [2026-10-30 13:00] T17库交接
3limits入口和节点poll完成；红→7新增runtime绿，默认完整459/8旧权限失败保留，同harness交parent复核。报告及manifest落盘，停止源码编译，tooling接完整CLI。未作性能声明。

### [2026-10-30] T17补测交接
parent库467PASS；仅新增4unit覆盖线程同步取消、7HOF、diamond预算、模板default来源帧，未编译验证。evaluator A673CCA7…，diff check过，停止写源交tooling唯一最终release。

### [2026-10-30] T18-A源码交接
三context/exec/host diagnostics与74注册落盘，4新unit未编译，diff check过；停止写源交tooling唯一编译。无真实进程成功声明。

### [2026-10-30] T18平台校验修正
仅evaluator复用backend路径规则，1新无spawn测试，非Windows合法绝对路径不再误报Executable；未编译/未Linux实测，停写交tooling。

### [2026-10-30] T18-B只读接口评审
审§23/EvalContext/diagnostics/builtins/value容器；给出旧shape保留新HTTPcontext、重复头/文本UTF8/多层大小上限/全局终止与独立诊断门禁建议。仅专属报告与自身记忆，无源改/编译/网络。

### [2026-10-31] T18-B运行时源码交接
六参httpRequest/shared helpers/默认禁用http能力/严格UTF8/独立diagnostics及75注册落盘，4新unit未编译，停止写源交tooling唯一release。报告与静态缺符号记录保全，无真实网络或通过声明。

### [2026-11-03] T19只读可行性review
审NEXT/Invoke/evaluator预算与attempt/文件IO，交callback逐行有界读/文本边界/不扣步native poll/home来源/显式关闭诊断/跨平台与RSS门禁建议。仅专属报告与自身记忆，无产品源码或编译。

### [2026-11-03] T19运行时源码交接
forEachLine/76注册/预检/native-only poll/统一finish与5新unit落盘；存活host关闭与marker取消见证源码已备但未运行。停止写源/编译，交tooling唯一release。无OSclose错误或性能通过声明。

### [2026-11-04] T20 REPL源码交接
先只读review后按root§26 GO实现session/source/home/sharedglobals/恢复与capacity，7新unit未编译。evaluator25F94AE7…，diff check过，停写交tooling。SourceMap snapshot复制成本已披露，旧API/UserFn/Value未变。

### [2026-11-04] T20新增oracle修正
首lib527/1失败因非法后置import先触发ImportOrder；仅本轮测试保原输入精确旧诊断，并新增合法import/export预检无副作用断言。evaluator049FF34A…，diff check过，未编译停源交tooling。首失败日志未动。

### [2026-11-17] T26 globals 切换原型
保存基线后仅调整 call_user，普通脚本省去 globals 保存恢复，模块和 REPL 维持 home 与返回路径。候选 FC850936…，diff check 通过，交主调度统一构建与对照。

### [2026-11-17] T26 独立回调原型
保存 A 差异，从精确基线生成 B。回调借用实参切片后逐个绑定，直接调用移动 Vec。B 982f54cd… 交主调度统一执行运行和性能验证。

### [2026-11-18] T27 运行时准备
读取 builtins 和 evaluator 派发路径，确认 findIndex 仅改高阶注册与实现可复用原快照、回调、错误和遮蔽规则。给主调度交接注册统计与独立 join 借用方案。当前待契约冻结。

### [2026-11-18] T27 findIndex 源码交付
按 §28 实现和注册 findIndex，加入快照短路、0/nil、布尔与错误位置三项测试。静态检查 join 字节一致，builtins 源 SHA256 729c8487…，交主调度构建验证。

### [2026-11-18] T27 join 借用候选
join 改为持原数组借用遍历，校正 BUILTIN_NAMES 注释。逐字节逆向比对确认仅这两处差异。既有用例覆盖所需边界。候选 111acf0a… 交主调度构建与对照。

### [2026-11-20] T28缓冲复用原型
设计后获GO，仅普通push赋值在写入前证明唯一强引用+无Weak再移动Vec到fresh Rc，原分派/Flow/错误优先/计步保护。采root FnOnce和local_binding共用建议。4unit未编译，evaluator DF62EF3C…/env07800B07…停写交root。

### [2026-11-20] T29隔离参数帧原型
先准备Temp完整src/Cargo副本及4新unit，root确认T28归档后核66565e3并同步两源。小帧HOF私有cache、Shared cell隔离、正常清值与参数名复用，未编译/计时，固定门槛待root执行，失败可原字节恢复。

### [2026-11-21] runtime中文源码注释
10文件补72行独立//，补关键入口、闭包与缓冲复用、JSON、reader和原生资源取消/释放说明。按root授权纠正两处模块头旧doc说明。基线/字节验证收据存Temp/comment-runtime，非注释字节完全一致，fixture未写。停源交root验收。

### [2026-11-21] 中文注释复核修订
四文件仅注释修订，清理builtins旧计数及注册误述，模板实例化定义上下文说明，poll与note_error_span文档归位，逐行回调行号补齐。保前后收据且非注释字节完全一致，已停源。

## [2026-12-03 15:02] T30-05A 运行时原子绑定与可中断对象构造基础接口
- 来源: team-lead `T30-05A-BRIEF.md`，契约 `docs/spec/T30-contract.md` §2/§5.1。
- 完成: 先新增5条内嵌行为测试并实际观察 E0599 RED，再最小实现 Env 批绑定和 Value/StructObj 泛型轮询构造；未改其它产品源码、旧测试或规范。
- 产出: `src/env.rs`、`src/value.rs`、`docs/reports/T30-runtime-foundation.md`；`Temp/T30/runtime-foundation-red.txt` exit101/8 E0599，`runtime-foundation-green.txt` 5/5 exit0，`runtime-foundation-full-serial.txt` 731/731 exit0；`git diff --check -- src/value.rs src/env.rs` exit0。
- 决策: 无新 ADR，严格按既有 §5.1。看板未同步新 GO 状态，回报 team-lead。
- 下一步: team-lead 核验与独立审阅；不将基础接口当 CSV/evaluator 功能验收。
- 阻塞: 无。

## [2026-12-03 15:10] T30-05A 首次修正：F01 字段阈值内部 poll 见证
- 来源: team-lead 轻量启动任务；`docs/reports/T30-foundation-review.md` §4 F01。
- 完成: 只在 `src/value.rs` 新增独立测试，8193 空键成功构造断言 poll 恰3次、全部字段及重复键 first-match；生产代码和旧五条测试未改。删掉字段阈值分支的静态反例仅2次（未实际变异，不声称 RED）。
- 产出: `docs/reports/T30-runtime-foundation.md` 新增 F01 节；初次 `--exact` 短名筛出0测试、exit0，原件 `Temp/T30/runtime-foundation-f01-targeted.txt` 不计成功；完整名复跑 `Temp/T30/runtime-foundation-f01-exact.txt` 1 passed / 0 failed，exit0；`git diff --check -- src/value.rs` exit0。
- 决策: 无 ADR，无生产变更；沿用先前 731/731 时点，不冒充本次全量成绩。
- 下一步: team-lead 安排 verifier 定向复审 F01；后续 CSV 集成统一重跑全套。
- 阻塞: 无。

## [2026-12-03 15:24] T30-05B 纯 std CSV reader/state machine
- 来源: team-lead `T30-05B-BRIEF.md`；`docs/spec/T30-contract.md` §4/§5/§6 数据枚举。
- 完成: 仅新增 `src/csv.rs` 与内嵌测试、`docs/reports/T30-csv-reader.md`。按阶段编译缺 ABI RED exit1/40 errors，初版独立7/7；内部poll位置新断言 RED 1 failed/exit101 后修正；修复16MiB引号二次方解码，旧长运行按项目内exe精准终止并保留原始失败日志。最终独立12/12、exit0。现有未注册 CSV 的 Cargo 全串行732/732、exit0，二者不冒称一键集成。
- 产出: `Temp/T30/csv-red-initial.txt`、`csv-red-internal-run-exact.txt`、`csv-final-prescribed-compile.txt`、`csv-final-prescribed-run.txt`、`csv-current-cargo-serial.txt`；`src/csv.rs` 542行/24510字节/SHA256 A4A0D12920460B4E91DA85E36AE97B04557D85E579A271F7AC02C6A56BF89994。日志和命令详见报告。
- 决策: 无跨角色 ADR；lib.rs 仅 tooling 后续注册；未接入 LFZ 内置。
- 下一步: team-lead 安排独立审阅；tooling 注册后统一 Cargo 全套与后续 evaluator 接线。
- 阻塞: 无。

## [2026-12-03 15:56] T30-05B 第一次修正 F01/F02
- 来源: team-lead 轻量任务；verifier `docs/reports/T30-csv-reader-review.md` F01/F02 与 E3/E5。
- 完成: 只改 `src/csv.rs`：先写实际失败回归并观察F01 2/2失败、F02 1/1失败（均exit101）；然后把字段/记录计数溢出检查移到消费触发字节之前，解码有效UTF8和转义引号时按8192处理字节或字段内部检查cancel/deadline；额外首错+Drop用例。没有覆盖或修改verifier原工件。
- 产出: `docs/reports/T30-csv-reader.md`首修附录及项目内Temp/T30/csv-05b-*新日志；F01定向2/2、F02定向1/1；最终独立rustc16/16 exit0，当前未注册csv的Cargo732/732 exit0（两者分开）；src/csv.rs当前742物理行/32515字节/SHA256 3E188DAF095B5FB4907B74B2E0085FC7589B54FF42D483FCEE51E5C4B2A92ABC，首次原文件正确值576行而非旧报告542。
- 决策: 无ADR，不改spec/其它源码；EOF在非空记录结束前检查下一record，不消耗不存在的终止字节。
- 下一步: team-lead请求verifier定向复审F01/F02，tooling注册lib后统一回归。
- 阻塞: 无。

## [2026-12-03 16:07] T30-05B 第二次收窄修正：F03 测试设施隔离
- 来源: team-lead 轻量任务；`docs/reports/T30-csv-reader-review.md` §6.4 F03，F01/F02已关闭。
- 完成: 首先把真实外线程一字节分配负控加入 `src/csv.rs` 测试区，观测旧见证1 failed/exit101（copies=1）；再仅在测试模块将全局AtomicPtr替换为const TLS RefCell及拥有Arc/Instant的!Send RAII guard，allocator回调try_with/try_borrow_mut、计数饱和，所有正常/失败/panic drop无残留。保留cancel/deadline见证正控。生产段与verifier只读快照一致。
- 产出: `docs/reports/T30-csv-reader.md` F03附录；Temp/T30/csv-05b-f03-red-run.txt、green-{foreign,guard,decode}.txt、saturated-{serial,parallel}.txt。最终独立rustc suite串行18/18 exit0、默认并行18/18 exit0。本轮不跑Cargo；旧732不含CSV。不运行UAF验证。生产段SHA256 BC52CFA51CEF77DC740EAC04173CA745DC4A89FFDC566226B9E9D68C3DABC1BB 同verifier快照；新完整文件839物理行/36166B/SHA256 F045FED09502D01AD26B750622B7545C0E5174251DF4BC0896C8F15F411854B9。
- 决策: 无ADR；test-only全局allocator仍存在但仅使用线程局部状态，不修改任何生产路径。
- 下一步: team-lead交verifier定向复审F03。
- 阻塞: 无。

## [2026-12-03 16:44] T30-05C2 RecordDecl 真实运行时接线
- 来源: team-lead `T30-05C2-BRIEF.md`（轻量启动），core 05C1 handoff及T30契约。
- 完成: 只改 src/evaluator.rs：先新建真实解释器测试并实录E0004编译RED，再实现RecordDecl的RHS一次、类型验证/字段位置/按序准备/native取消/批发布；graph字段全集和非法AST拒绝、while声明隔离、CsvSum attempt白名单；新增14条运行/模块/REPL/捕获/图边界测试。不改reader/05A或前端/工具链。
- 产出: docs/reports/T30-record-runtime.md；Temp/T30/record-runtime-e0004-red.txt exit101 E0004；record-runtime-target-final-v3.txt 14/14 exit0；record-runtime-full-serial-v2.txt 完整无skip串行773/773 exit0（lib591/main58/integration124）。evaluator 5652行 SHA256 9D6CDD2298D28EF981C29D8596CA08BEFCF29809B7D0C7903A581F02A3A4B399。
- 决策: 无跨角色ADR；未接CSV内置，不越界改AST/parser/error/modules/lib/value/env/csv。
- 下一步: team-lead决定是否仅补字段验证结束至batch提交间取消/deadline定向证明，或请verifier审核缺口。
- 阻塞: 尚无提交前恰到达终止的确定性测试，入口已终止负控不能冒充；故部分完成。

## [2026-12-03 21:03] T30-05C2 提交前取消与截止双场景补证
- 来源: team-lead 轻量续任务；直接授权原05C2确定性提交前两种终止测试，不推进CSV LFZ内置。
- 完成: 不改RecordDecl生产逻辑；仅扩展 evaluator 内嵌测试，复用csv唯一test-only allocator的TLS owned+RAII witness增加257字节监视及进程级纯尺寸预筛。原入口控制不动。先证实RHS在同样武装下实际完成且hits0/control有效，再完整exec_stmt中只在验证后的字段名克隆命中一次，注入cancel或等待future deadline；两者报ExecutionLimitError/let span，新槽不发布、旧局部cell/槽为9，RHS side=1仍保留。外线程真正257字节分配不改变token/hit，解除后本线程分配亦无残留。
- 产出: src/evaluator.rs、src/csv.rs cfg(test)、docs/reports/T30-record-runtime.md续章；Temp/T30/record-runtime-precommit-target-final.txt 16/16 exit0、...full-serial.txt 775/775 exit0、...full-parallel.txt 775/775 exit0。csv生产前缀与verifier只读快照SHA256同为BC52CFA51CEF77DC740EAC04173CA745DC4A89FFDC566226B9E9D68C3DABC1BB；新完整csv SHA256 A2D7BF3A894C8C68CE849B3EFF01EA1B20DCBABD971118B3FA259A1DA250F213；evaluator SHA256 CC32BB206B4279CA5B002E8CE36837E1C121C613E072F7CA48A56C37B469EAC1。
- 决策: 无ADR。早期试验广域allocator回调导致Windows TLS初始化abort，按原约束改为无指针尺寸预筛；保留真实试验日志，不称生产RED。早期错误文案断言失败也如实保留并修正断言为错误枚举。
- 下一步: 停写并交team-lead统一独立审阅C1/C2。
- 阻塞: 无。
## [2026-12-03 21:27] T30-05D CSV 内置集成
- 来源: team-lead 轻量任务 `T30-05D-BRIEF.md`，T30 契约 §3–7。
- 完成: 测试先行真实 NameError RED 后，接入 csvRead/csvGroupSum 专用派发及内置全集/无上下文拒绝；共享 reader/标题校验、固定配置预检、逐行全量记录与单遍哈希分组、native poll、checked_add/错误映射及统一 finish；新增 8 条内嵌真实解释器单测。未修改他人所属源码。
- 产出: `src/evaluator.rs`、`src/builtins.rs`、`docs/reports/T30-csv-builtins.md`；`Temp/T30/csv-builtins-red-02.txt` exit101 NameError、`...green-01.txt` 1/1 exit0、`...target-04.txt` 8/8 exit0、`...full-serial-01.txt` 783/783 exit0（lib601/main58/集成124、0失败/忽略/筛选）；Windows 同宿主排他重开正负控通过。
- 决策: 无跨角色 ADR；报告明确终止在内置运行中的确定性同步注入及取消后重开尚未覆盖，不从已有 reader/value 内部测试外推。
- 下一步: 停写交 team-lead 安排独立审阅、tooling/公开黑盒；不自行测性能/发布。
- 阻塞: 无接口阻塞；未证场景请独立审阅决定补测。

## [2026-12-03 22:25] T30-05D 资源补证：运行中终止 / 构造内终止 / 同宿主释放
- 来源: team-lead `T30-05D-RESOURCE-BRIEF.md`（完整启动），续补原 05D 必测项；固定功能候选01 已由 tooling 构建，本轮只补测试。
- 完成: 仅改 `src/evaluator.rs` 的 `#[cfg(test)] mod t30_csv_builtin_tests`（新增 6 条测试与局部 helper）；在已审 `src/csv.rs` `#[cfg(test)] pub(crate) mod tests` 内最小扩展分配见证：1-based `trigger_at`、`CancelAndDeadline`、`CancelAndPause`。保持 TLS owned + RAII、无第二 allocator、无进程全局裸指针。真实 LFZ→parse→eval 路径、真实文件：csvGroupSum 在最终对象索引首键复制处注入 cancel/deadline，构造器 8192 字节累计轮询在 32 次键复制后中止；前段负控在第 `pre` 个分配触发时构造键复制=0；csvRead 在 open 成功后首行字段解码处注入；同分配点 cancel 与到期并存时报 Cancelled；Windows 暂停在构造首键，调用持文件期间 `share_mode(0)` 重开失败，返回后成功。attempt 不吞、错误 reason/span 精确。
- 产出: `docs/reports/T30-csv-builtins.md` 新增 22:25 节；新日志 `Temp/T30/csv-builtins-resource-target-01.txt`（14/14 exit0）、`...target-02-nocapture.txt`（[05D-construct] prefix=30000 copies=30032 total=40000）、`...full-serial-01.txt`（789/789，lib607/main58/集成124）、`...full-parallel-01.txt`（789/789）。`src/csv.rs` 生产前缀 SHA256 `BC52CFA5…ABC1BB` 不变；候选01 `F95889A6…BEEA374` 未改。
- 决策: 追加 ADR 记录 test-only 见证扩展（trigger_at/组合触发），供 verifier 审阅；不改生产契约。
- 下一步: 停写，交 team-lead 安排 05D 两内置及新增资源证据统一独立审阅；正式性能窗口仍未 GO。
- 阻塞: 无。

## [2026-12-04 11:46] V2-contract 运行时可实现性只读评审
- 来源: team-lead 子任务（完整启动，DeepSeek 新会话）；分支 `v2-language-identity` HEAD `2f91ce9`。
- 完成: 只读通读 `docs/spec/V2-contract.md` 与三 spec §3.6/§4.5/§8.1/§31–§33；沿 `env.rs`/`evaluator.rs`/`value.rs`/`error.rs`/`builtins.rs`/`modules.rs`/`source.rs` 相关路径推演实现。未改 spec/src/tests/需求/看板，未实现、未编译、未提交/委派。
- 产出: `.opencode/team/agents/runtime-dev/V2-SPEC-REVIEW.md`。结论 **NO-GO（条件式）**：§7 命名实参+管道 NO-GO（`CallNamed` 缺注入元数据，`desugar_pipe` 只处理 `Call`）；§3–§4/§5/§6 条件 GO。
- 决策: 提出 P0-1（管道注入 AST/spec）与 P1-1..P1-3（Env BindingKind、label 物化/Barrier 门控、struct 默认值延迟求值边界）需 architect 裁决；P1-4（modules.local 递归 DebugScope/EnumDecl）归 core。
- 下一步: team-lead 汇总 core/runtime 双评审；按报告 §8 顺序分派。
- 阻塞: P0-1 关闭前不实现命名实参管道绑定；P1 ADR 未定前不实现热路径 label/Barrier。

## [2026-12-04 12:48] V2 runtime 接线（env/value/evaluator/builtins/json_codec）
- 来源: team-lead `V2-RUNTIME-BRIEF.md`（轻量启动），core 前端已停写、完整 crate 3 个 evaluator 接缝。
- 完成: Env label/BindingKind/CapturedVar{kind,home_label}/child_labeled/prepare_call/import；EnumRebind/ImportRebind；参数/for 显式写；self 排除。Value::EnumNs 全操作/JSON/len/has；write_debug。DebugScope Region/Barrier、空栈不压、全路径弹帧、闭合打印、早退/错误不打印、自身不 poll、体值=块值；4 写入钩子；for/default/block/closure 标签；A1 binds_locals 递归。enum/switch/CallNamed/管道；validate_execution_graph 递归。仅改授权 5 文件 + 报告/STATUS/JOURNAL。
- 产出: `docs/reports/V2-runtime-implementation.md`；`Temp/V2/runtime/v2-tests-final.txt` **11/11**；`manual-cases-utf8.txt`、`repl-utf8.txt`；`full-serial-final.txt` **808 tests / 802 pass / 6 fail（全部旧 `;;`）**；`full-parallel-final-skips.txt` 过滤 6 个已知迁移用例 **802/802 pass exit0**；`git diff --check` 授权 5 文件 exit0。
- 决策: 无新 ADR；T31 `let g=f; g=2` 与 let 不可重绑定矛盾，按语义用 var 验证，报告 P2；ScopeDebug 旧类型保留为测试辅助/def_scope，未作为打印来源。
- 下一步: team-lead 交 tooling/test-engineer；tooling 修 `lfz test` 非模块 case 的 debug `file` 路径与 6 个旧 `;;` 测试，perf 重跑 R-304。
- 阻塞: `lfz test` legacy evaluator 缺 source path（tooling）；旧 `;;` 测试 6 个（test/tooling）。

## [2026-12-04 18:51] bug-20261204-01：attempt 捕获 enum 成员缺失
- 来源: team-lead 定向任务；证据 `tests/evidence/2026-12-04-v2/bug-20261204-01/`，探针 `Temp/v2-stage/probe_enum.lfz`。
- RED: 新增 `v2_attempt_captures_enum_missing_member_as_field_error`，`attempt(() => Status["Missing"])` 仍抛 `FieldEnum`（`Temp/V2/runtime/attempt-red.txt`，1 failed）。
- 修复: `Interp::attempt_recoverable` 的 `LzError::Field` 分支加入 `LzError::FieldEnum { .. }`；不放宽 ExecutionLimit/Capacity/Recursion，不新增错误类。
- GREEN: `v2_attempt_*` 2/2（`attempt-green.txt`）；返回 ok=false/value=nil/error.class=FieldError；EnumRebind/EnumMemberImmutable/ImportRebind 仍 TypeError 可捕获；StepBudget/Capacity/Recursion 仍不可吞；probe run/test PASS。
- 回归: `attempt-full-serial.txt` 与 `attempt-full-parallel.txt` 均 **824/824 pass，0 fail，exit 0**（旧 `;;` 已由 test-engineer/tooling 迁移；`lfz test` file 路径已由 tooling 修）。
- 产出: `docs/reports/V2-runtime-implementation.md` §3.4 + 计数更新；STATUS/JOURNAL。
- 下一步: test-engineer 回填 `test_enum` 断言；perf 重跑 R-304。阻塞: 无。

## [2026-12-04 18:53] V2 runtime 源码旧双分号注释清理
- 来源: team-lead 轻量任务；只改 runtime-owned 注释。
- 完成: 将 `src/env.rs`/`src/value.rs`/`src/evaluator.rs`/`src/builtins.rs` 中解释/示例性旧双分号注释改为 V2 `; … ;` 的 Region/Barrier/写入日志/`<file>.(<scope>).<name>: <value>` 语义；旧 `ScopeDebugTable`/`NameInterner`/`render_dump` 明确标为测试辅助/旧可见链，不宣称已删除。保留字符串/错误消息/代码/测试不变；`json_codec.rs` 无旧注释。
- 产出: 约 49 行注释；源码 5 文件 `grep ';;'` = 0；`git diff --check` 授权 5 文件 exit 0；`cargo check --offline --release` exit 0。
- 决策: 注释只描述现状，不改变任何运行时语义；旧辅助类型清理仍为 P2。
- 下一步: 停写；test-engineer 回填 test_enum，perf 重跑 R-304。
- 阻塞: 无。

## [2026-12-04 20:10] V2 无范围热路径性能修复
- 来源: team-lead 性能复验任务；`docs/reports/V2-performance.md` §7–§8、`Temp/V2/perf/final-tables.md`。
- 基线: candidate01 `fa351b1d…1552` 保持未覆盖；T25 numeric +11.3%（7/7）、map +16.3%（7/7）。
- 归因实验: A inline debug_is_active（1.0258/1.0810）、B0 原源码（1.0214/1.1314）、C 无 `;` label 快路径（1.0085/1.1076）、D + active_file/Barrier 门控（focus 1.0084/1.0128；标准 0.9837/0.9630）；E 移 Closure.label 无收益已回退。
- 修复: Env label Option + child_unlabeled；程序级 debug_capable 扫描；无 `;` block/for/call 不 clone 标签/active_file、不压 Barrier；debug_is_active 短路 inline。有 `;` 标签/Region/Barrier/日志/错误不变。
- 产出: `docs/reports/V2-performance-fix.md`；`Temp/V2/perf/ab-final/`、`Temp/V2/runtime/perf-fix-v2-tests.txt`、`perf-fix-full-serial.txt`、`perf-fix-full-parallel.txt`、`Temp/V2/perf/fix-blackbox-248.json`。
- 回归: Rust 串行/并行 825/825；黑盒 248/248；V2 14/14；git diff --check 授权文件 exit0。
- 残余: recursion 1.0863（6/7）；R304 全窗未跑；ranged/O(k) 未改。阻塞: 无。
