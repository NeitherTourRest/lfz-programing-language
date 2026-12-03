# T30 执行计划（待架构契约冻结）

> 用户于 2026-12-03 确认 `T30-DESIGN-PROPOSAL.md`；原提案仍保存在主工作区 `.opencode/team/agents/team-lead/`。本计划只列阶段和验收关口，不代替 language-architect 的语法/语义事实源。不得跳过契约先动源码；不得削弱已有测试或原 R304 性能门槛。

## 全局约束

- 两个并列亮点：检查型记录解构须单独通过同题 Agent 对照；CSV→JSON 单遍汇总须单独通过公平的 LFZ/Python 测评。没有测到优势就如实报告。
- 工作区是 `Temp/t30-csv-agent-guard`，主工作区 `main` 上未提交的提案与团队记录保留原样；禁止在项目外写文件。Git commit/tag 仅由 release-manager 在授权后办理。
- 交付物与团队状态按 `AGENTS.md` 单一写者规则分工。

## 阶段与依赖

1. **规范与需求冻结**（language-architect / requirements-analyst）：定稿解构 EBNF、AST/环境原子绑定、类型检查与错误 span；`csvRead` / `csvGroupSum` 精确接口、共享 CSV 状态机边界、资源限制、取消检查、配置对象、稳定序列化；将两项独立验收写入需求矩阵。分别以文档差异检查和条目完整性验收。此阶段完成之前其余角色只能读现有代码，不写新行为。
2. **前端 RED→GREEN**（core-dev）：先写 parser/AST/词法单测并观察预期失败，再实现解构声明；覆盖原子绑定需要的字段 span、重复标识、非法类型和语法歧义；全 Rust 测试回归。
3. **共享 CSV 状态机 RED→GREEN**（runtime-dev）：先有解析器单测且观察缺失功能失败，再实现小样本/边界/非法 UTF-8/CRLF/引号内换行/大记录上限/错误位置；接口供两个内置共用，不复制解析逻辑。
4. **运行时解构及内置 RED→GREEN**（runtime-dev，必要时与 core-dev 约定接口）：测试单次求值、字段缺失、类型不符、作用域原子性；测试 `csvRead` 与 `csvGroupSum` 同输入同输出、错误和资源预算，再实现功能。`csvGroupSum` 不得全量物化。
5. **工具链集成与黑盒**（tooling-dev / test-engineer）：若需注册模块先写对应集成测试；测试工程师追加 LFZ 黑盒及覆盖矩阵，不更改或删除既有用例。通过既有一键命令与新增用例。
6. **独立测评**（perf-engineer / ai-dx-engineer）：冻结生成种子、输入哈希和同题同输出 Python stdlib 代码；分开报告启动/净执行/RSS、多轮结果；Agent 对照固定任务与预算、保存原始失败及诊断。既有 R304 用原门槛复验。
7. **独立验收与交付**（verifier / docs-writer / release-manager）：验证工程师只读复现；依据规范更新人类/AI 指南和演示；发布经理核对证据后管理 Git，team-lead 更新团队状态。

## 当前阻塞

两次角色调度均返回 `Insufficient Balance`，分别是 language-architect 与 requirements-analyst；他们没有开展工作，也没有权威规范更新。team-lead 按单一写者规则不会代写 `docs/spec/`、`REQUIREMENTS.md` 或其他角色的源码与测试。本计划目前不能细化为含确切签名和 RED 测试的可执行工程任务；解除角色调度阻塞后先完成阶段 1，再展开阶段 2–7。
