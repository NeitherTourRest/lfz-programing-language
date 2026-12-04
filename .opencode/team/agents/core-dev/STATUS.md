# core-dev — 工作状态
> 最后更新：2026-12-04 11:43 by core-dev

## 当前状态
V2-03 只读评审完成（分支 `v2-language-identity`，HEAD `2f91ce9`）。结论 **NO-GO（条件式，1 项阻塞）**，报告 `.opencode/team/agents/core-dev/V2-SPEC-REVIEW.md`。未改 spec/src/tests/需求/看板，未编译、未运行测试。

## 进行中
无。等 language-architect 对 B1（管道+命名实参 AST 表示）出 ADR，并对 B2–B5 各补一句规范后，才可动 `ast.rs`。

## 阻塞
- **B1（P0）**：`x |> f(a: 1)` 要求注入“最后一个形参”，但冻结 AST 的 `CallNamed { args, named }` 无表示位；`desugar_pipe` 只能追加位置实参，§7.2 绑定算法又完全没写管道步骤 → 必然得到 `DuplicateParam` 而非 `PipeArgConflict`。不先改契约无法实现。
- B2（P1）：`;` 独占行判定交给 parser，但 `parse(&[Token])` 无源码，块注释相邻的 `;` 不可判；且 `let x = 1 ;` 现走 TwoStatements、`x = 1;;` 也走 TwoStatements，规范台词对不上。
- B3（P1）：`DebugScope.body` / `Switch.arms[].body` 未进 `check_ast_depth` 的 `DepthNode`，范围内长链可绕过 10000 层上限。
- B4（P1）：顶层 `DebugScope` 内声明与 `export` 需 modules.rs + evaluator.rs 成对递归，否则 `MissingExport` 或 `invalid_graph`。
- B5（P2）：顶层 `;` 在 import 之前会触发 `ImportOrder`，需 spec 明示。

## 下一步
1. team-lead 转 architect：B1 二选一（`CallNamed` 加 `pipe: Option<Box<Expr>>` 推荐 / 或改回 data-last 追加语义并删 `PipeArgConflict`）+ `_`与命名实参混用规则。
2. 落实 B2–B5 的文字；C5（`{names}` 分隔符、匿名 `{func}` 名称）一并定，否则 test-engineer 无法写字节断言。
3. 迁移清单补 C7（`src/formatter.rs` 测试、`tests/cli.rs`、`tests/cli_t14.rs`、`tests/*.py` 三个 harness、`tests/t21_cli_fmt.py` fixture）与 C8（`grep ";;"=0` 与负例自相矛盾）、C9（`;;` 快照 ≠ `;` 写入日志，三个资产要重写而非替换）。

## 关键经验
- 现有前端能直接承接 v2：`Semi` 已是单字符；`switch`/`enum` 可走 `Reserved`；`switch` 挂 `parse_unary` 复用 `parse_cond` 的 NO_BRACE_LITERAL；`parse_stmt_seq(top_level)` 加“同层 `;` 停”即可做配对；`check` 只 parse、`fmt` 只改空白，都不用改结构。
- 最容易被忽略的两处：AST 深度遍历是逐个产生式手写的（新节点不登记=安全漏洞）；modules 与 evaluator 各有一份顶层声明扫描（改一处必炸另一处）。
- 删 `Dump` 后 `ast.rs` 可去掉 `crate::env::ScopeId`，core 不再依赖 runtime 的 env，边界更干净。
- 消息层面：semantics §8.1 与 V2 §8 已逐条一致；新增的只有内部变体，`class_name` 仍 12+基类。
