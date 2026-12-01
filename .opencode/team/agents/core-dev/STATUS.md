# core-dev — 工作状态
> 最后更新：2026-11-21 by core-dev

## 当前状态
核心源码中文阅读注释维护完成。source.rs 新增5行、modules.rs 新增13行、loader.rs 新增1行普通独立 // 注释。词法、语法、AST、管道改写、Span 与错误模型已有完整说明，沿用现有注释。

## 内容
补充 SourceId/ModuleId 分配、源码记录与错误位置关联、加载失败来源、静态声明检查、显式DFS栈、规范路径缓存与循环诊断、后序初始化顺序、有界读取及源码字节预算的阅读说明。

## 验证证据
编辑脚本逐文件记录原始bytes，移除本轮新增注释后逐字节还原一致，测试区段后缀逐字节一致。git diff --check exit0，diff合计19新增行。依任务未运行cargo或计时。
SHA256 source e3221d1d9f7c97f13ea5591fe84f15a356967e72deff1cc8c495b541e154b1b5；modules c60c8ead0d1d333781a0ceb14052190c220306cff83735c951ce203accafc3e7；loader ad1cc9f0c2cdb94d623fde43a1f9997e0c98d1421f3750ecf901a486625e8768。

## 下一步
交 team-lead 汇总阅读注释变更，当前无阻塞。
## parser 文件头补充维护
已将74行旧阶段说明改为21行阅读导航，说明 parse/probe、上下文与换行、管道 Call 改写、模块声明和来源位置联系。替换区间仅为首个 use 前的注释与空行，首个 use 至文件末尾 bytes 完全一致。diff --check exit0；SHA256 495a39a0bc2c69784828c38c885016387af84a871902bb900d98be89b85fcc29。

## 错误模型与解析职责注释复核
error.rs 明确 Rust 类型 LzError 与用户基类名 LfzError，修正 R<T> 大小说明并移除消息枚举的固定计数。R<()> 测试旁注释限定为当前目标上的具体断言。parser 文件头明确 parse_stmt_seq 先检查顶层/导入顺序，再调用声明解析函数。两文件脚本校验均为纯注释修改，反向替换后字节完全一致，diff --check exit0。error SHA150b5f7e1b17632f2696241c12bd6bd8fb37657cedbc34f945c2c0935dc96d20，parser SHAc4fb2215512456995d7dc0b9a4d494deadcda16ae6c8c98d0a6b0d63433c8740。
