# core-dev — 工作状态
> 最后更新：2026-12-04 18:53 by core-dev

## 当前状态
V2 前端实现完成并停写；本轮只做 **core-owned 源码注释清理**（无代码/测试/字符串变更）。基线 `v2-language-identity`（HEAD `75faa0d`，V2 源码仍为未提交工作树）。报告 `docs/reports/V2-core-implementation.md`；隔离 harness 复跑 **323/323** 全绿。

## 本轮改动（注释 only）
- `src/ast.rs:154-156`（`StmtKind::DebugScope` 文档）：把“旧双分号 dump”改为“v1 全量快照式双分号已删除；`; … ;` 是配对调试范围，只记录范围内数据写入（写入日志），按首次写入序打印，不打印全量可见变量、不是单语句 dump”。（+3/−1 行注释）
- `src/error.rs:54-55`（`SyntaxMsg::LegacyDoubleSemi` 文档）：说明这是迁移消息、消息字面量在 `message()` 中逐字保留（负例证据），语义为 `; … ;` 配对调试范围；不再在文档注释里重复 `;;` 字面量。（+2/−1 行注释）
- 未改任何代码、字符串字面量（`error.rs` 迁移消息本身保留）、测试、spec。

## 验证
- `git diff --check -- src/{ast,lexer,parser,error,modules}.rs` → **exit 0**。
- 隔离 harness 重编重跑 → **323 passed / 0 failed**（注释不影响行为）。
- 其余三文件（lexer/parser/modules）本轮 0 改动：其生产注释已是 v2 语义（“旧双分号记号不存在”等）。

## 仍存在的 `;;`（均为允许项，未改）
- `src/error.rs:149`：迁移错误消息**字面量**（规范要求，负例证据）。
- `src/lexer.rs:1035-1039`、`src/parser.rs:5606/6156/6165/6371`：`#[cfg(test)]` 内的测试注释/断言字符串/负例（任务要求不改测试）。
- `src/cli.rs:1427`：tooling-owned 测试字符串（非本切片）。

## 进行中 / 阻塞
无（注释任务已完）。V2 完整 crate 仍存在 evaluator 接缝（未由本切片改变）；等 runtime 接线后整库回归。

## 下一步
- runtime 按 `docs/reports/V2-core-implementation.md` §7 接线（Env.label/BindingKind/CapturedVar、DebugScope 不 poll+Region 栈、屏障、CallNamed 绑定、Switch 求值、EnumNs、默认值 Barrier、`validate_execution_graph` 成对递归）。
- tooling 迁移 `Token.semi_alone`、fmt/REPL/CLI 夹具中的 `;;`。
- test-engineer：v2 黑盒 T1–T36；`life/sortviz/02_basics` 重写（非机械替换）。

## 关键经验
- 仓库 `src/**` 是 LF（`-text`）；编辑后务必核对 `git ls-files --eol`，避免整文件 CRLF 化导致 diff 爆炸。
- 注释验收口径：非测试源码注释应为 0 个旧 `;;`；迁移消息字面量与测试负例属规范/证据例外。
- 隔离 harness（`Temp/V2/core-front`，真源码 + 256MiB `on_eval_stack` 替身）是前端唯一可跑的回归；注释改动后复跑一次即可证明无行为变化。
