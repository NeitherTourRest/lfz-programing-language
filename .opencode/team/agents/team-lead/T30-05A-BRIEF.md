# T30-05A：运行时基础接口（独立可测）

## 目标及先决条件

契约 `docs/spec/T30-contract.md` §2/§5.1 已由 verifier 在 `docs/reports/T30-contract-review.md` §7 判设计 GO。仅先实现不依赖新 AST/CSV 的三个基础接口；这是运行时实现第一个可独立编译验收切片。

## 全局约束与写者

- runtime-dev 只写 `src/value.rs`、`src/env.rs` 及其内嵌单测、本人 STATUS/JOURNAL、`docs/reports/T30-runtime-foundation.md`。不改 evaluator/AST/parser/lib/旧测试、不提交、不委派。
- 只用 std；保留旧 API、槽/cell、字段顺序与 first-match行为。不重构全局旧调用者。分配失败/panic 沿旧边界，不伪装为可恢复错误。
- 测试先行：添加每组真实行为测试，先运行并记录预期失败（缺接口的编译失败要明确描述，不能冒充运行断言失败），再最小实现，最后全库全套回归。不修改/弱化旧断言。

## 精确接口

原文以契约为准，不转述为新规范：

1. `pub(crate) fn Env::define_immutable_batch(&mut self, bindings: Vec<(String, Value)>)`；有序、已验证且去重的输入，在当前环境一次可变借用中等价连续 `define_named(name,value,false)`，无用户代码或poll，无可恢复失败。旧槽/cell不被覆盖，同名新增槽，次序不变。
2. `pub(crate) fn Value::try_object_with_poll<E,F>(fields: Vec<(String,Value)>, poll: &mut F) -> Result<Value,E> where F: FnMut()->Result<(),E>`。
3. `pub(crate) fn StructObj::try_from_fields_with_poll<E,F>(fields: Vec<(String,Value)>, poll: &mut F) -> Result<StructObj,E> where F: FnMut()->Result<(),E>`。

实现 §5.1 的 owned字段、无Value克隆、局部HashMap、UTF8键分块复制、字节/字段双8192计数、入口及末尾poll、Err原样传播并丢弃所有临时owned值、成功不再跑旧object/from_fields。E不加任何额外trait/lifetime约束；value不引入Env/Interp/脚本错误依赖。

## 必测行为与预期

- 批绑定有序immutable、新同名遮蔽不修改旧槽/已捕获cell、空列表不改变环境；环境隔离符合原define_named。
- 新构造与旧构造的fields插入序、get及重复键first-match逐项相同；空对象也入口和末尾poll。
- 8193空键或短键字段触发内部字段阈值；长于8192字节Unicode键触发字节阈值，UTF8边界剩1–3字节时仍推进，语义不丢字符。
- 可计数poll闭包在内部阈值返回私有非Clone/非Error错误，验证原错误类型和值保留；不能只在入口或退出设错便宣称验证内部。
- 使用既有Value的Rc/Weak引用计数等真实见证，确认取消/错误后未返回部分对象、持有字段引用释放；不在生产路径加测试专用全局钩子。
- 旧 API 行为保持，全 Rust 测试不得过滤为0或漏integration。

## 命令与证据

按 `docs/reports/T30-environment.md` 修正后的配置运行，所有缓存/输出在当前项目 `Temp/T30/`。已有工具链只读，不能复用空RUSTUP_HOME失败配置。首726基线日志保留。

- RED：对应定向新增测试；保存命令/实际失败原因/日志。
- GREEN：新增测试全过，报告具体测试名与数。
- 全回归：`cargo test --offline --release -- --test-threads=1`，预期旧726+新增全部0失败、exit0；如有残余失败按名报告，不能称完成。
- 结构：`git diff --check -- src/value.rs src/env.rs`、`git diff --stat`；只列授权文件变更。日志不覆盖原基线。

## 收工产出

`docs/reports/T30-runtime-foundation.md` 记录精确命令、环境、RED/GREEN/全套结果、未覆盖风险；自己STATUS/JOURNAL更新。简短回报“已完成/部分完成、文件、测试摘要、问题”，不要自评代替独立审阅。
