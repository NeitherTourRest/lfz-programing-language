# V2-RUNTIME：LFZ v2 运行时实现任务书

> 前置：core 前端（error/AST/lexer/parser/modules）完成并停写；team-lead 明确派工后实施。权威：`docs/spec/V2-contract.md` v2.0.2 + 三 spec §31–§33。目标 v2.0.0。

## 所有权与边界

- runtime-dev 只写：`src/env.rs`、`src/value.rs`、`src/evaluator.rs`、`src/builtins.rs`、`src/json_codec.rs`（仅 EnumNs 触点）及内嵌/`tests/unit` 新增测试、本人 STATUS/JOURNAL、`docs/reports/V2-runtime-implementation.md`。
- **不改** `src/ast.rs`/`lexer.rs`/`parser.rs`/`error.rs`/`modules.rs`/`lib.rs`/`cli.rs`/`formatter.rs`/`src/csv.rs`、旧 LFZ 测试、spec/需求/看板；不提交/委派。发现 core AST/接口问题先报告，不代修。
- 禁止空分支/Unsupported 追编译绿；所有新语义走真实执行。

## 实施顺序（每步先 RED 再 GREEN）

1. **Env（可先行，不依赖新 AST）**
   - `Block.label`/`Env.label`/`CapturedVar.home_label` 统一 `Arc<str>`；`top` 常量；`child_labeled(label)`；热路径只 clone，不 `format!`。
   - `BindingKind` 九种（Let/Var/Param/For/Fn/Struct/Enum/Import/Self）；Env 槽 `(name,slot,kind)`；`local_kind`/`define_named`/`prepare_call`/`define_immutable_batch`/import 定义；`CapturedVar{kind,home_label}` 捕获/继承传播；`BindingKind::Self` 不占 Env 槽。
   - 重绑定/赋值分流：Enum→`EnumRebind`、Import→`ImportRebind`、Let→旧消息；参数/循环变量显式赋值按数据写入；`self` 永久排除。
   - RED：`root_label_top`、`child_labeled_clone`、`local_binding_kind`、`captured_kind_home_label`、`prepare_call_param_kind`、`batch_record_let`、`enum_rebind_vs_let`、`import_rebind`。
2. **Value/Builtins（可先行）**
   - `Value::EnumNs`：type/display/len/has/`E.M`/`E["M"]`/identity `==`/不可变/JSON 拒绝/keys·values·entries·del·for 既有 TypeError/`E[非 string]` 专用消息/`E.M =` `EnumMemberImmutable`；string-backed 互通。
   - `json_codec`/`value` 触点；`b_len`/`b_has`；错误类仍 13。
   - RED：`enum_type_name/display/identity/json/len_has/index/immutable`。
3. **evaluator：DebugScope/Barrier**
   - `Interp.debug: Vec<DebugEntry::{Region,Barrier}>`；进入函数/lambda/方法/默认值压 Barrier；**debug 栈空不压**；所有退出路径（含 `?`/错误/return/break/continue）弹帧；Region 闭合打印；早退/错误不打印；打印不扣步；`DebugScope` 自身不 poll；体值=块值。
   - 写入钩子：Let/Var/Param/For 的声明/裸名/复合/容器根名；首次写入序、原位更新、去重键 `(file,Arc label,name)`；嵌套块/闭包外层值捕获；跨函数/闭包修改不追踪。
   - `for` 每轮 `child_labeled(body_block.label)`；struct 默认值临时 scope 取所在 env 标签并压 Barrier；`;` 范围声明落包围作用域（A1）；`binds_locals` 递归（core 已改，runtime 验证）。
   - RED：T1–T12/T17–T29 的核心；`debug_scope_skip_own_poll`；`no_print_on_return/break/continue/error`；`barrier_empty_stack_skip`；`for_label`；`default_barrier`。
4. **evaluator：enum/switch/CallNamed**
   - `EnumDecl` 求值创建 `EnumNs`；`switch`：scrutinee 一次、类型、全标签先求值+HashSet typed O(k)、重复后出现者 span、无贯穿/无 break、default 最后、无匹配 ValueError、分支作用域/break/continue/return/体值。
   - `CallNamed`：求值 callee→位置→pipe→命名；绑定位置→命名→pipe；LastParam/`PipeArgConflict`/`DuplicateParam`/`ArgCount`/`NamedArgArity`；内置 `BuiltinNoNamedArgs`；方法/lambda；`self:` 由 core parser 报 SyntaxError；`piped=pipe.is_some()||旧span`。
   - `validate_execution_graph` 递归 `DebugScope.body` 并收 `EnumDecl`；与 `modules.local` 成对；顶层范围 export/import；`ImportOrder`。
   - RED：`switch_*`、`callnamed_pipe_last_param_conflict`、`named_arg_*`、`enum_decl/import/rebind`、`graph_debug_scope_export`。
5. **回归与交接**
   - 完整 `cargo test --offline --release -- --test-threads=1` 串行 + 默认并行；0 失败；记录真实数（旧 789+新增，不预记）。
   - 不删除/弱化旧测试；旧 `;;` 资产由 test-engineer 重写，runtime 不代改。
   - 报告：每步 RED/GREEN、命令/计数、性能（debug 空栈快路径）、未覆盖；自己 STATUS/JOURNAL；停写，交 tooling/test-engineer。

## 必须遵守的评审接缝

- R1 `piped` 判定；R2 `replace_placeholder` 由 core 负责，runtime 验证；R3 `ArgCount.m` 只数位置；R4 Self 不落 Env；R5 Block.label 已补；R6 默认值 push/pop 全路径；R7 图防御递归；R8 Enum 非 string 下标专用消息；R9 重复 case 后出现者 span/typed HashSet/空 switch ValueError；R10 self: parser；R11 NamedArgArity/ArgCount 边界。
- 性能：debug 栈空时 Barrier 零成本；label 预计算；R-304 由 perf 在新候选重跑；不得用 T30 数据外推。
- 调试日志键 `(Rc file, Arc label, Rc name)`；输出 `<file>.(<scope>).<name>: <value>`；`--json` 同 print 走 stderr；空日志零行。

## 完成判据

- 完整 Rust 串行/并行 0 失败；新旧测试全绿；V2-contract T1–T36 中 runtime 负责项有证据。
- `git diff --check` 授权文件 exit0；`src` 只改 runtime 文件；不提交。
- 报告明确：新功能已接线、无空分支；性能/Agent 收益未测，不得宣称。
