# T30-05C1：记录声明前端实施与跨owner交接

## 前置及范围

设计契约已独立GO，05A value/env基础件双GO；先等05B CSV reader与注册任务完成，收到team-lead派工后才写源码。core已有实施计划 `docs/reports/T30-core-plan.md`，执行此计划的精确用例/顺序，以权威契约为上位；本brief只限定交接与证据，不能自行定义语法。

允许core写 `src/ast.rs`、`src/parser.rs`、`src/error.rs`、`src/modules.rs` 及各内嵌新单测；若lexer真需新增token则不在范围，因为四标签仍IDENT。其它owner文件一律只读。新报告 `docs/reports/T30-core-implementation.md`、本人STATUS/JOURNAL；临时harness/日志仅当前项目Temp/T30/core-front。

## 实施步骤与接口

1. 错误枚举/精确消息先测试RED→GREEN（真实正常crate尚无新增AST时），九个新增消息逐项核类/字段/模板/来源span。旧13类、attempt形状、旧消息不改。
2. 按contract §1新增RecordDecl/RecordBinding/RecordType准确数据形状与derive；parser let后花括号分支、Soft模式范围、唯一RHS、name_span/type_span/let_span；原表达式深度只遍历init，不给metadata虚增深度。
3. AST新增后runtime未接执行分支，**完整crate可能E0004**，这是明确待交接状态。用core-plan所列项目内临时前端crate引用真实源码做parser/modules测试，编译适配桩只用于无求值的前端单测，不放进src、不得伪装成正式产品。不能给新语法返回nil/Unsupported或空运行分支追全库绿。
4. 模块声明集合纳入全部名字；export前向声明及import第二字段冲突的位置用字段name_span，不用let。REPL续行/明确非法输入、模式非空/不重名/只四标签、不允许var解构，按规范用例精确断言。
5. 语法/模块新单测与原前端适用单测均跑真实harness；极端深度/栈压力留真实大栈整库验证，报告明确未覆盖。harness筛选必须实际非零，不拿缺依赖/stub编译失败当目标RED。
6. 停写交接：列出最终AST形状、全部新增error变体，runtime须处理的exec_stmt_inner穷尽分支、validate_execution_graph、while直接声明识别/capture/dump/attempt白名单。core不修改evaluator或env/value；后续runtime真实接线后由tooling统一完整release测试及check/fmt/repl。

## 验证与收工

- 每组新增测试先运行相关RED再实现GREEN。精确输入/期望消息/span见 `T30-core-plan.md` 第26–31行及权威contract，发现两者冲突以spec为准并报告。
- 保存真实命令、编译及运行输出/exit/测试数，不把harness通过称全库通过；src/evaluator未接线的已知E0004应明确列为阶段交接项而非忽略。
- 不删除/改弱旧测试，不提交、委派或项目外写入；不动已过的CSV/value/env。
- 报告列授权源码差异与各组测试结果、AST交接检查清单、适配桩限制、完整产品尚待验证点；自己STATUS/JOURNAL。此阶段可“前端交接就绪”，不能自行宣称T30产品验收完成。
