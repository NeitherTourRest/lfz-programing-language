# T30-05C2：RecordDecl 真实求值与运行时消费者

前提：core前端05C1完成并停写后，由team-lead派工。按T30契约§1/§2/§6/§8，runtime仅写 `src/evaluator.rs` 及其内嵌新单测（若实际需要其它runtime文件，先列具体理由再协调）；既有value/env/csv已审通过，不重构。新报告 `docs/reports/T30-record-runtime.md` 和本人STATUS/JOURNAL。不得修改core的AST/parser/error/modules或tooling lib/CLI，不能伪造空执行分支使编译绿。

## 必须接通

1. exec_stmt_inner新增RecordDecl：沿stmt计步、旧环境求RHS一次，非Struct实例（StructDef单列actual）拒绝；一次不可变借用真实字段，按书写序缺失/类型精确匹配四变体；clone值入有序临时列表，释放对象借用后提交前native cancel/deadline检查，最后一次Env可变借用调用define_immutable_batch，成功nil。RHS已发生副作用不回滚，失败不发布任何目标槽。
2. 手造非法AST空模式/重复名字按契约在RHS前拒绝；图防御入口纳入全部名字、import/export冲突和非法graph，不能因通配分支静默放过。
3. while直接声明识别纳入新语句，防每轮环境累积；实际闭包捕获/dump命名沿普通声明，新名遮蔽与旧局部cell/全局动态lookup准确。
4. attempt溢出白名单仅并列增加CsvSum，保持Capacity不可吞与全局执行限额不可吞；CSV evaluator函数不属于本切片，后续独立目标接入。

## 测试先行

- 添加运行时新测试，记录当前core交接后未实现执行分支的编译RED（若是E0004要如实标注，非运行断言失败）。用真正解释器执行成功/错误场景，严禁仅解析或手写模拟求值。
- 四精确类型、缺字段/错误类型name_span/RecordSource let_span、StructDef拒绝、方法字段不被data_fields隐藏、RHS单次与错误前旧效果、验证失败目标槽不变、同层新槽/旧捕获cell、新闭包见新槽。
- 完整全局2/局部1程序；模块globals与REPL根动态查名，继承捕获保持旧cell。while反复声明与捕获逃逸，dump字段顺序。
- 原子发布前取消/deadline、不额外扣AST步；不能用入口终止代替发布前路径的目标验证。手造空/重复AST与非法graph不执行RHS。
- 图防御/import/export第二名字、失败后继续会话等跨接口至少目标回归；CSV原错误枚举新增不影响旧消息/13类。

## 命令与输出

复用环境报告当前项目内Cargo/Rustup配置。真实新增测试RED→GREEN后，`cargo test --offline --release -- --test-threads=1` 完整全目标（基准750+前端/运行时新增，以真实数为准）必须非零且0失败。若前端临时harness未覆盖极端深度，整库真实大栈环境下补验相关case，不把harness通过当正式通过。

若构建遇core源码问题，报告精确错误与责任人，由team-lead转回owner，不代修。本切片完成后停写；tooling将统一构建release/check/fmt/repl与旧黑盒回归。日志只写新Temp/T30/record-runtime-*，旧750/182及失败原件保留。

报告说明每组测试/实际错误位置/源码diff，自己STATUS/JOURNAL，不提交、不委派，不先宣称CSV内置或性能收益通过。
