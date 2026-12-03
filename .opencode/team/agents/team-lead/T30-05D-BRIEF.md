# T30-05D：CSV 两个 LFZ 内置与端到端接入

## 前置、边界与所有权

等05C1/C2记录语法集成通过审阅、core停写且已完整编译后，team-lead明确派工才实施。runtime唯一写 `src/evaluator.rs`、`src/builtins.rs` 及内嵌新单测；原则上不改已经独立通过的csv/value/env，如确需改接口须先报告并重新核契约。core的error消息变体已在C1实现，不越权改error。新报告 `docs/reports/T30-csv-builtins.md` 和本人STATUS/JOURNAL。

契约以 `docs/spec/T30-contract.md` §3–7及三spec §30为唯一权威，本文不重新定义错误。仅std，不能调用Python替LFZ聚合，不引入第三方crate、不改旧基准门槛、不复制第二套CSV parser。

## 接入点与行为

1. evaluator私有 `csv_read(&mut self,args:&[Value],span:Span)->R<Value>` 与 `csv_group_sum(...)`，沿既有内置遮蔽/普通调用/管道脱糖机制注册；裸名不增加一等值。BUILTIN_NAMES字母序77→79，普通/HOF表65+8不变，特殊内置4→6；无context直接call/call_with按契约在arity前拒“evaluator context”。计数断言如因新增内置必须更新，只能忠实扩大新全集/保持原77名字不丢，不删除或削弱原测试，并在报告列出理由。
2. 全实参原左到右求值一次→arity/配置实例类型/path类型→必需键顺序/多余raw字段UTF8序/键值string→路径NUL→native control→文件预检。模板拒绝，方法字段不被A5过滤忽略；空文件不跳参数预检；配置owned复制后释放借用再IO。
3. 共享CsvReader及标题帮助函数。标题空/重复按序、精确列数/错误位置，脚本span/source始终LFZ调用，CSV位置只进入message；首错不被后错或cleanup cancel覆盖。所有错误路径与成功/取消必须drop/finish后返回，不暴露部分rows/totals。
4. csvRead物化全新匿名struct数组、原字段值全string；每行object用try_object_with_poll构造，输出数组前检查native control。此路径全量物化，不宣称流式恒定内存。
5. csvGroupSum选择器只查一次，逐record校验CSV后where精确比较，只有匹配转金额（沿Unicode trim+ASCII十进制/i64规则），输入序checked_add；HashMap+首次插入序结果Vec（平均线性，非每行查全部组），无历史rows/struct数组。组空键/零和保留，结果object同新可中断入口；jsonStringify复用旧codec确定性UTF8键序，不写第二serializer。
6. native只共享cancel/deadline，不扣AST步，cancel优先；长标题/字段验证/分组/对象构造各自循环轮询，不能用reader内部poll替代其它自有长循环。单次std操作非硬实时边界按契约。错误映射保13类，CsvSum仅新增可attempt的Overflow白名单；Capacity/全局终止不得吞。

## 测试与证据

先真实新增运行测试RED→GREEN，不拿现在未注册builtin编译/行为错误当已过。至少：正确示范（csvRead解构后显式int，csvGroupSum同结果）、空/仅标题、遮蔽/管道/非一等、配置顺序与raw多字段/模板、标题/列数/UTF8/引号跨行与精确message/span、匹配/未匹配坏金额、i64两端/转换失败/中间累计溢出、多个组/空键/零和/确定性JSON。

资源：同宿主成功与失败/取消后Windows排他重开正负控或真实控制见证、native不扣步、attempt不吞执行限额、构造8193组/宽标题/长Unicode键内部控制检查；保已有reader/value测试，不重复伪造已关闭缺陷。测试文件写项目内Temp/T30新名字，不覆盖旧原件；需要全局allocator见证时只能复用已审线程局部安全机制，不重新引入裸指针全局状态。

最终完整 `cargo test --offline --release -- --test-threads=1`，全部目标真实数/0失败/exit0，报告RED/GREEN与新增项清单；源码停写后tooling再统一release/现黑盒+新公开黑盒、check/fmt/repl验证。此切片完成不自动授权性能测窗；候选须独立功能与资源验收后再冻结计时。
