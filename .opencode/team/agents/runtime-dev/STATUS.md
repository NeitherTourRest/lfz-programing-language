# runtime-dev 状态

2026-12-04 11:46：**V2-contract 运行时可实现性只读评审完成（未实现、未改 spec/src/tests/需求/看板）**。产出 `.opencode/team/agents/runtime-dev/V2-SPEC-REVIEW.md`。

- **结论**：**NO-GO（条件式）**。§7 命名实参+管道为 **NO-GO**（冻结 AST 无法表达注入目标）；§3–§4 调试范围、§5 enum、§6 switch 为 **条件 GO**。
- **P0**：`CallNamed` 缺显式管道注入元数据；`src/parser.rs:1754 desugar_pipe` 只处理 `Call`，`src/evaluator.rs:453 is_pipe_desugared` 只有 bool；`PipeArgConflict`/注入末形参不可实现。需 architect+core 先改 AST/spec。
- **P1（需 ADR/裁决）**：
  1. `Env.names` 只有 `(String,u32,bool)`，无法过滤 `fn/struct/enum/import` 名、无法区分 `EnumRebind` 与 `let` 重绑定；需 `BindingKind` 并进入 `CapturedVar`。
  2. `label: Rc<str>` 的物化不能每轮循环/每次调用 `format!`；且 §4.2 要求每次函数调用 push Barrier，与 §4.6“无额外成本”冲突。建议 LabelSpec 惰性解析或 AST/Closure 预计算，并在 debug 栈空时跳过 Barrier。
  3. struct 模板默认值延迟求值（§4.5.8）会破坏 §3.6 的“静态范围”：默认值里的 `if`/`switch` 写入会在实例化时被误记；需 architect 裁定默认值为追踪边界。
  4. `src/modules.rs:41 local()` 未递归 `DebugScope.body`、未收 `EnumDecl`：`; let x=1 ; export x` 报 MissingExport、import 冲突漏检、`export E` 失败（A1）。
- **P2 摘要**：`DebugScope` 自身多扣 1 步；REPL file 为 `<repl:N>` 而非 `<repl>`；导入枚举不能直接 `case m.E`（命名空间是 struct，需 `let E=m.E`）；`self:` 在 KwSelf 词法下是 SyntaxError 而非 TypeError；`ValueMsg` 不能直接存 `Value`（Eq）；switch 去重 O(n²)；import 别名容器写/`E.M +=`/重复形参/`NamedArgArity` 等边界未钉死。
- **可直接落地**：`Value::EnumNs` 的显示/type/len/has/字段/不可变/JSON/相等触点已列全；switch 求值顺序/控制流/值；日志的 4 个写入钩子；Region 携带 file 与 Journal 去重；这些都是常规实现。

**阻塞**：等待 language-architect 处理 P0-1 与 P1-1..P1-3 的 ADR/裁决；等待 core-dev 的 AST/parser/modules 增量（`CallNamed` 注入、`DebugScope`、`EnumDecl`、`self:`）。在 P0-1 关闭前不实现/不假设命名实参管道绑定。

**进行中**：无（评审已交）。

**下一步**：team-lead 汇总 core/runtime 双评审 → 决定改 spec/AST 或降级 §7；随后按 `V2-SPEC-REVIEW.md` §8 顺序分派实现。

**关键经验**：V2 的表面改动（`;`/enum/switch/kwargs）在 runtime 侧真正的成本集中在 Env 元数据（label+kind+home_label）、热路径标签物化/屏障成本、以及 AST 是否携带“管道注入值”这一信息；冻结前必须把这些 ABI 钉死，否则实现会返工。
