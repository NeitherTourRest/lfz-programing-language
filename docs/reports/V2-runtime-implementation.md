# V2 运行时实现报告（runtime-dev）

> 分支 `v2-language-identity`；入口 HEAD `75faa0d`（core 前端已停写）。
> 范围：只改 `src/env.rs`、`src/value.rs`、`src/evaluator.rs`、`src/builtins.rs`、`src/json_codec.rs`（EnumNs 触点）、本报告与本人 STATUS/JOURNAL。
> 未改 `ast/lexer/parser/error/modules/lib/cli/formatter/csv`、旧 LFZ 测试、spec/需求/看板；未提交/未委派。

## 0. 结论

runtime 接线完成：Env 标签/`BindingKind`/捕获 home、`Value::EnumNs`、DebugScope 屏障日志、enum/switch/命名实参/管道、`validate_execution_graph` 递归均已实现，并走真实 parse→eval 测试。

**完整 `cargo test` 已 0 失败**：test-engineer/tooling 完成旧 `;;` 资产迁移后，串行与默认并行均 **824/824 pass、exit 0**（lib 617、main 68、cli 32、t12 12、t14 12、t16b 7、t16c 5、t17 9、t18a 6、t18b 3、t20 7、t21 5、test_runner 15、unit 26）。`lfz test` 非模块用例的 `file` 路径接缝也已在 tooling 侧修复（实测 `a.lfz.(top).x: 1`）。

## 1. 入口状态与 RED 基线

- core-dev 报告：前端隔离 harness **323/323**；完整 crate 只剩 **3 个 evaluator-owned 接缝错误**。
- 本轮实际 `cargo check` 观察到同一 3 个 RED：
  - `E0599`：`StmtKind::Dump` 已删除；
  - `E0063`：`Block` 初始化缺 `label`；
  - `E0004`：`ExprKind::CallNamed`/`Switch` 未覆盖。
- 实现后 `cargo check --offline --release` **exit 0**（仅 4 个既有非 runtime 警告：`Unsupported` 变体、`LineReadError/CsvReadError` 字段未读）。
- 说明：新增行为测试是在接线过程中加入的，**未保留每个测试实现前的独立 RED 日志**；本报告不把“先写后实现”包装成逐条 TDD 证据，只保留 crate 接缝 RED、core harness 与最终 GREEN。日志：`Temp/V2/runtime/cargo-check.txt`。

## 2. 实现内容

### 2.1 Env（`src/env.rs`）

- `label: Arc<str>` + 静态 `top`；`child_labeled` / `child_after_labeled`。
- `BindingKind { Let, Var, Param, For, Fn, Struct, Enum, Import, SelfBinding }`（Rust 关键字不能作 `Self` 变体名；注释说明 `Self` 不占 Env 槽）。
- `Env.names: Vec<(String, u32, BindingKind)>`；`local_binding_kind`；`local_binding`/`local_mutable` 兼容包装。
- `define_named_kind`、`define_immutable_batch`（Let）、`prepare_call(..., label)`（Param）、`named_bindings`、`label()`。
- `CapturedVar { name, cell, kind, home_label: Arc<str> }`（`src/value.rs`）；捕获/继承同步 kind 与 home label。
- 生产调用点：Decl→Let/Var、RecordDecl→Let、for→For、fn→Fn、struct→Struct、enum→Enum、param→Param、import→Import。
- 重绑定分流：`AssignOutcome::Immutable(kind)` → Enum/Import/Let 三类错误；写入钩子按 `kind.is_logged()` 过滤。

### 2.2 Value / Builtins

- `Value::EnumNs(Rc<EnumDef>)`；`EnumDef { name, members: Vec<(Rc<str>,Rc<str>)> }`。
- `type_name=="enum"`；显示 `<enum E>`；`same_identity` 加 EnumNs；`eq_rec` 异 Rc 落 false（同一性）。
- `get_field`/`index_read`：`E.M`/`E["M"]` 返回成员 string；缺成员 `FieldEnum`；`E[非 string]` 走 `运算符 '[]' 不支持 {t} 与 string`。
- `write_final`：`E.M = …`/`E["M"] = …` → `EnumMemberImmutable`。
- `builtins`：`len(E)` 成员数；`has("M", E)` 成员名；`keys/values/entries/del/for` 继续既有 TypeError。
- `json_codec::encode`：EnumNs 与 function/struct-def 同档“不支持函数或结构体定义”。
- `write_dump` → `write_debug`（同 `print` 通道；`--json` stderr）。

### 2.3 evaluator：DebugScope / Barrier / 日志

- `Interp.debug: Vec<DebugEntry::{Region,Barrier}>`；`Journal { file, order, map }`，map 为 `label → name → Value` 两级，更新时按 `&str` 查找，避免每次写入分配 name。
- `DebugScope`：
  - `exec_stmt` 对 `DebugScope` **跳过自身 poll**；体内节点照常 poll；
  - push Region → `exec_stmts` → **无条件 pop** → 仅 `Ok(Flow::Value)` 渲染并 `write_debug`；`Err/Return/Break/Continue` 不打印；
  - 打印失败 `LzError::Io`，span=`close_span`，Region 已弹出。
- 函数/lambda/方法：**仅 `debug` 非空时** push Barrier；body_result 后先 pop，再 restore/返回 Err。
- struct 默认值：默认值求值期间 push Barrier（debug 非空时）；默认值内自开 Region 照常打印；`active_module/file` 切换与恢复。
- 标签：
  - `Block.label`（core parser）用于 `exec_block`/`exec_for`；`for` 每轮 `child_labeled(body.label)`；
  - `Closure.label`（`fn 名`/`fn <anonymous>`）用于函数帧；
  - `top` 静态；REPL `<repl:N>` 归一 `<repl>`；模块/`-e`/stdin 伪名。
- `file`：`active_file` + `module_files` 缓存（ModuleId→basename，模块/REPL 创建时一次计算），`set_active_module` 只 clone；legacy 非模块 CLI 从进程参数恢复基名（`-e`/stdin/文件）。
- 写入钩子 4 处：
  1. `let`/`var` Decl；
  2. 记录解构（成功批发布后，按书写序）；
  3. 裸名/复合赋值（写入后重读值）；
  4. 容器根名写（`a[i]=`/`s.k=`/`s["k"]=`，记录根容器引用）。
  仅 debug 活跃时 clone/查找；Fn/Struct/Enum/Import/Self 不记；`self` 由 `LvalueBase::SelfValue` 永久排除；import 根容器写也不记。
- A1：`exec_while` 的 `binds_locals` 递归 `DebugScope.body`；范围声明落包围作用域；`exec_block`/`for`/`switch` 各自标签。
- 旧 `;;` 的 `Dump` 分支删除；`visible_entries`/`render_dump` 仅保留测试辅助，不再作为打印来源（见 §8）。

### 2.4 evaluator：enum / switch / CallNamed

- `EnumDecl`：不可变 `Enum` 绑定，创建 `Value::enum_namespace`。
- `switch`：
  - scrutinee 一次；标量检查（int/string/bool/nil）；
  - **先求全部标签**（字面量/enum 查名；未定义基名 NameError、非 enum CaseBaseNotEnum、缺成员 FieldEnum；不 poll）；
  - typed `HashSet` 重复检查（int/bool/string/nil 分键，平均 O(k)，后出现者 `CaseValue.span`）；
  - 首匹配、无贯穿、default 最后、空 switch 合法；无匹配无 default → `SwitchNoMatch`（值渲染 String）；
  - 分支 `exec_block` 各自作用域；`continue`/`return` Flow 原样，`break` 由 parser 拦截；体值=块值。
- `CallNamed`：
  - 求值：callee → 显式位置 args → pipe → named；
  - 绑定：位置 → named → pipe（`LastParam` 最后形参）；
  - `UnknownNamedArg`/`DuplicateParam`/`PipeArgConflict`/`ArgCount`（`m` 只数位置）/`NamedArgArity`（`m`=位置+pipe+named，missing 声明序）；
  - 内置 named → `BuiltinNoNamedArgs`（实参求值后）；`argv` 等内置值同样拒绝；
  - 方法 `self` 隐式、不计 n；lambda/方法同用户函数；
  - `piped = pipe.is_some() || is_pipe_desugared(span)`，保留 `PipeRhsNotFunction`；
  - `x |> f(1)` 仍走纯 `Call` v1 追加；`x |> f(_)` 为位置实参。
- `validate_execution_graph`：新增 `collect_decls`/`has_import_conflict`，递归顶层 `DebugScope.body`、收 `EnumDecl`；与 core `modules.local` 成对；`DebugScope` 作 `other=true` 保 ImportOrder。

## 3. 测试与证据（真实计数）

### 3.1 V2 定向测试

`Temp/V2/runtime/v2-tests-final.txt`：

```text
running 13 tests
...全部 ok
test result: ok. 13 passed; 0 failed
```

覆盖：enum 值/type/display/len/has/index/identity/JSON/不可变/非 string/缺成员；switch 顺序/全标签/重复 typed+后出现者 span/控制流/空/无匹配；命名实参/管道/冲突/内置/方法/lambda/插值/eval 顺序/ArgCount.m；DebugScope 值/A1/no-poll/Journal/REPL file；graph defense 递归/Enum export。

### 3.2 完整回归（真实）

`cargo test --offline --release --no-fail-fast -- --test-threads=1`，日志 `Temp/V2/runtime/attempt-full-serial.txt`；默认并行日志 `attempt-full-parallel.txt`：

| 目标 | 结果 |
|---|---|
| lib | **617 passed / 0 failed** |
| main | 68/68 |
| cli | 32/32 |
| cli_t12 | 12/12 |
| cli_t14 | 12/12 |
| cli_t16b / t16c / t17 | 7 / 5 / 9 全过 |
| cli_t18a / t18b | 6 / 3 全过 |
| cli_t20 / t21 | 7 / 5 全过 |
| test_runner | 15/15 |
| unit | 26/26 |
| **合计** | **824 tests：824 pass / 0 fail** |

串行与默认并行均 exit 0。迁移前曾观察到的 6 个旧 `;;` 失败已在 test-engineer/tooling 側迁移后消失；runtime 未代改这些测试资产。

### 3.3 CLI 手工证据

`Temp/V2/runtime/manual-cases-utf8.txt`、`repl-utf8.txt`：

- `basic.lfz`：`basic.lfz.(fn clamp).s: 1`、`basic.lfz.(top).total: 1`、`1`（形参 raw 不打印）。
- `block.lfz`：`block 2:9` 行列。
- 双模块：`lib.lfz.(top).n: 1`、`main.lfz.(top).r: 1`（活动模块 basename）。
- `default.lfz`：默认值里的 `n=1` 不打印，仅 `let s` 打印 → `{v: nil}`；`default2.lfz` 默认值自开范围打印 `t`。
- `param.lfz`：`param.lfz.(fn f).p: 2`；`forlabel.lfz`：`block 2:19`；`self.lfz` 无 self 日志；`capture.lfz`：`capture.lfz.(fn outer).n: 1`；`cross.lfz` 跨函数写全局零日志；`flow.lfz` 直接穿出零日志。
- `kind2.lfz`：fn 名赋值不打印，`var g` 显式写打印。
- `--json`：stdout `{"ok":true}`，debug/print 行 stderr。
- `check`：exit 0、零输出。
- REPL：`<repl>.(top).q: 1`；`-e`：`<command>.(top).q: 1`；stdin：`<stdin>.(top).q: 1`。

> `lfz test` 观察：tooling 修复后已输出 `a.lfz.(top).x: 1`（不再 `<command>`）。

### 3.4 追补：`attempt` 捕获 enum 成员缺失（bug-20261204-01）

- 证据：`tests/evidence/2026-12-04-v2/bug-20261204-01/`；探针 `Temp/v2-stage/probe_enum.lfz`。
- **RED**：新增 `v2_attempt_captures_enum_missing_member_as_field_error`，首跑失败：
  `attempt(() => Status["Missing"])` 仍以 `FieldEnum` 逃逸（`Temp/V2/runtime/attempt-red.txt`）。
- **修复**：`Interp::attempt_recoverable` 的 `LzError::Field` 分支加入 `LzError::FieldEnum { .. }`；仅同类映射，不新增错误类，不放宽 ExecutionLimit/Capacity/Recursion。
- **GREEN**：`v2_attempt_captures_enum_missing_member_as_field_error` + `v2_attempt_classification_for_enum_and_import_rebinds` **2/2**（`attempt-green.txt`）；返回 `{ok:false, value:nil, error.class:"FieldError", message:"枚举 'Status' 没有成员 'Missing'"}`。
- 负控：StepBudget/ExecutionLimit、Capacity、Recursion 仍不可吞；`EnumRebind`/`EnumMemberImmutable`/`ImportRebind` 仍按 TypeError 可捕获（同普通 FieldError 语义）。
- CLI：`lfz run Temp/v2-stage/probe_enum.lfz` exit 0；`lfz test Temp/v2-stage/probe_enum.lfz` PASS。

## 4. 性能快路径（代码说明，未跑 R-304）

- **无 Region**：所有写入钩子入口先做 `debug.last()` 判断；`call_user`/struct 默认值只有 `debug` 非空才 push Barrier；空栈零 push/pop。
- **label**：`Block.label` core 预计算；`Closure.label` 创建时缓存（匿名用静态）；`top` 静态；作用域创建只 `Arc::clone`。
- **file**：`module_files[ModuleId]` 缓存，切模块只 clone；Region 创建取一次；写入不计算 basename。
- **有 Region**：Journal 两级 map，更新用 `&str` 查找；首写才 `Rc<str>` name；`order` 首次序；闭合 O(k) 渲染；`DebugScope` 不 poll、打印不扣步。
- **R-304/T25 未执行**：不拿 T30 数据外推；由 perf-engineer 在新候选重跑。

## 5. 验收清单映射（runtime 负责项）

| 项 | 状态 |
|---|---|
| `;` 输出格式/空日志/REPL/`-e`/stdin/模块 basename | 已实测 |
| A1 加删 `;` 除日志外一致；范围声明不落外层 | 单测/手工 |
| 只记数据变量、参数/for 显式赋值、self 排除、跨函数不追踪 | 单测/手工 |
| DebugScope 值=块值；早退/错误不打印；自身不扣步 | 单测 |
| enum type/display/len/has/index/identity/不可变/JSON/错误 | 单测 |
| switch 顺序/typed 去重/后出现者 span/空 switch/ValueError | 单测 |
| CallNamed 求值/绑定/pipe/内置/方法/lambda/ArgCount.m | 单测 |
| `validate_execution_graph` 递归 DebugScope/EnumDecl | 单测 |
| 13 类不变、FieldEnum 归 FieldError | error 单测 + 运行错误实测 |

## 6. 变更文件

- `src/env.rs`（+112/−11）
- `src/value.rs`（+50/−6）
- `src/evaluator.rs`（+1130/−103，含本 bug 定向测试与一行可捕获修复）
- `src/builtins.rs`（+11/−4）
- `src/json_codec.rs`（+1/−1）
- 本报告；STATUS/JOURNAL。
- 未改 core 文件；`git status` 中 core 的 `ast/error/lexer/modules/parser` 修改为 core 前序产物，不是本轮。

## 7. 残余 / 阻塞

1. **P2（spec）T31 文本**：`let g = f; g = 2` 要“打印”，与 `let` 不可重绑定（§4.5.2）矛盾；实现按语义使用 `var g` 验证。建议 architect 把 T31 改为 `var g`。
2. **P2（清理）ScopeDebug 退役**：`ScopeDebugTable`/`NameInterner`/`ScopeChain`/`render_dump` 仍作为**测试辅助/Closure.def_scope**存在，已不作为打印来源；完全删除是机械任务，未在本轮扩大改动。`visible_entries` 已 `#[cfg(test)]`。
3. **P3 `legacy_debug_file`**：非模块 CLI 通过 argv 恢复 basename（`-e`/stdin/文件）；`lfz test` 已由 tooling 修复；带选项且非 `.lfz` 的极端路径仍可能回退 `<command>`。
4. **未跑**：R-304/T25 性能窗、Agent/黑盒、Linux；不宣称性能收益。

## 8. 证据路径

- `Temp/V2/runtime/cargo-check.txt`
- `Temp/V2/runtime/v2-tests-final.txt`
- `Temp/V2/runtime/attempt-red.txt`
- `Temp/V2/runtime/attempt-green.txt`
- `Temp/V2/runtime/attempt-full-serial.txt`
- `Temp/V2/runtime/attempt-full-parallel.txt`
- `Temp/V2/runtime/manual-cases-utf8.txt`
- `Temp/V2/runtime/repl-utf8.txt`
- `git diff --check -- src/env.rs src/value.rs src/evaluator.rs src/builtins.rs src/json_codec.rs` → exit 0。
