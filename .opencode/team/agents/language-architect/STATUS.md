# language-architect — 工作状态
> 最后更新：2026-12-04 12:49 by language-architect

## 当前状态
**V2 最终规范补钉完成（v2.0.1）**：core/runtime 定向确认（GO 条件式）后的 7 项已落地——label 统一 `Arc<str>`、`CallNamed` 进 AST 深度、`validate_execution_graph` 递归、`for`/默认值 scope 标签、`Block.label`、grep 口径与迁移清单、P3 钉死。**剩余 P0/P1 = 0**。本轮后**停写**；未改 `src/`、`tests/`、需求、看板；未 commit/委派。

## 闭合摘要（问题 → 最终语义）
- **P0-1/B1 管道**：`CallNamed.pipe = Option<PipeInjection>`（`LastParam(Box<Expr>)`）。无 `_` → 末形参；有 `_` → parser 替换到占位位置（`pipe=None`）；`x |> f(a:1)` 注入末参；`x |> f(1)` 纯位置 `Call` 保持 v1 追加（完整 data-last 即末参，欠参 `ArgCount`）；末参已占 → `PipeArgConflict`；占位撞命名 → `DuplicateParam`；零参 → `ArgCount`；内置追加；求值序 callee → 位置 → pipe → 命名。
- **P1-1 BindingKind**：`Let/Var/Param/For/Fn/Struct/Enum/Import/Self`；mutable 派生；日志只记 Let/Var/Param/For；`Enum→EnumRebind`、`Import→ImportRebind`、`Let→旧消息`；`CapturedVar{kind,home_label}`。
- **P1-2 标签/屏障**：label 预计算 `Arc<str>`（`Block.label`/`Env.label`/`CapturedVar.home_label`/`top`），Arc clone 原子、`Program: Sync`、`top` static；热路径不 `format!`；`debug` 栈空不压 Barrier；`DebugScope` 自身不 poll、打印不扣步；T25/T36。
- **P1-3 默认值**：struct 默认值求值压 Barrier；外层范围不记；内层自开范围照常。
- **P1-4/B4 模块**：`modules`/`graph`/`check` 递归 `DebugScope.body`、收 `EnumDecl`；`export` 可见顶层范围声明；import 冲突递归。
- **B2 行终结**：lexer 计算 `Token.semi_alone`（闭合块注释按空白）；parser 只配对；同行错误优先；终结检查特判 `Semi`。
- **B3/C14/P2-18 深度/span**：`DebugScope.body`、`Switch` 臂/default 进 AST 深度；`CaseValue{kind,span}`。
- **P1-7/P1-8/P2-1/P2-2/P2-3/P2-15/P2-16/P2-17**：导入枚举需 `let E=m.E`；`self:` SyntaxError；`ValueMsg` 存 String；switch 重复 HashSet 平均 O(k)；import 根写入不记；空 switch → ValueError；错误类计数改“不新增（现 13 含 ExecutionLimit）”；case 基名未定义 NameError/非 enum CaseBaseNotEnum。
- **有理由不做**：`case m.E.M` 三级别名；`jsonStringify(E)` 专用消息；`E[非 string]` 专用文案；`default_span`。
- **12:00 最终补钉**：label 统一 `Arc<str>`（Block/Env/CapturedVar.home_label/top）；`CallNamed.args`/`named[].value`/`pipe` 进 AST 深度；`validate_execution_graph` 递归 `DebugScope.body` + `EnumDecl`；`for` 每轮 `child_labeled(body_block.label)`、默认值 scope 取所在 env 标签（globals→`top`）；`Block.label` 进 AST；grep 口径排除 `docs/spec`/`docs/guide/errors.md`；P3 钉死（重复 case 后者 span、HashSet 类型 tag、空 switch 必 ValueError、named `_` 专用消息、`ArgCount.m` 只数位置、`Self` 无槽、`piped` 判定）。
- **12:49 笔误修正**：V2 §10 T31 的 `let g = f; g = 2` 改为 `var g = f; g = 2`，并写明期望 `file.(top).g: 2`（`let` 不可重绑定，原示例自相矛盾；测试意图不变：函数值变量仍属数据变量、重新赋值要打印）。语义未改。

## 产出
- `docs/spec/syntax.md`（约 1370 行）：§31 行判定/优先级/顶层位置；§32 enum 遮蔽/导入别名/负 MIN/空 switch/函数 break 屏障；§33 管道注入/`self:`/重名/`_` 位置；§3.3/§3.8/§3.9；A24/A31/A32/A33。
- `docs/spec/semantics.md`（约 617 行）：§3.6 #12/#13（不扣步、默认值屏障）；§4.5.1（管道/标签顺序）；§8.1（ImportRebind、重名、`self:`、enum 下标、ValueMsg String）；§31.9/#10；§32/§33 补钉。
- `docs/spec/interface-contract.md`（约 1291 行）：§8.1 13 类；§10.4 新变体/ValueMsg String；§10.5 BindingKind/预计算；§31.3 屏障门控/默认值；§32.1 CaseValue span；§33.1 CallNamed.pipe；§10.6/§31.5 交接。
- `docs/spec/V2-contract.md`（约 508 行）：I2 例外、I7 计数、§2 `_`/brace depth、§3.1 lexer、§3.2 终结、§3.3 不扣步、§4.1/§4.2/§4.3/§4.6、§5.2、§6、§7 管道、§8、§9、T30–T36、§11/§12。
- `.opencode/team/DECISIONS.md`：11:25 条目修正为 13 类/形参边界；新增 11:48 闭合 ADR（并修正 11:25 条目原先误插入的位置，恢复 test-engineer 条目完整）。
- `V2-DESIGN-PROPOSAL.md`（约 762 行）：新增“第四部分 D 双评审闭合表”（P0/P1/P2/有理由不做），状态改为 v2.0.1。

## 证据
- `git diff --check -- docs/spec .opencode/team/DECISIONS.md .opencode/team/agents/language-architect`：**exit 0**（仅 Git LF→CRLF 提示）。
- 自写 UTF-8/行尾检查 8 文件：`BAD=0`（无尾随空格/TAB、无 CR）。
- `git diff --stat`（tracked）：6 文件 `790 insertions / 140 deletions`；`src/`/`tests/` 无改动。
- 闭合表：P0 1 项、P1 12 项（含 B2–B5）、P2/次要项 29 行，均给“修订位置 + 最终语义/测试”；4 项“有理由不做”单列。

## 实现阶段接口清单（已定向确认，供实现核对）
1. `CallNamed.pipe` 字段与 `desugar_pipe`/`replace_placeholder` 覆盖；纯位置 `Call` 保持 v1 的边界。
2. `Token.semi_alone` 的 lexer 实现与终结检查特判。
3. `BindingKind` 进 `Env`/`CapturedVar`/模块 globals/REPL 的迁移面。
4. label 预计算位置（Block/Closure/UserFn）与 Barrier 空栈门控。
5. 默认值 Barrier 的压栈点（`eval_struct_lit`）。
6. modules/graph/check 的递归与 `EnumDecl` 收集成对改动。
7. `CaseValue.span`/`ValueMsg String`/HashSet 去重。
8. 迁移清单（formatter/cli/py/error）与 `;;` 负例范围。

## 下一步
停写；按切片实现前，core/runtime 对上述接口点做最终核对（已 GO 条件式）。性能 R-304/T25、Agent 对照仍须在新候选上实测。

## 阻塞
无编写阻塞；实现/性能/Agent 证据未产生，不得据本冻结宣称通过。
