# T30 订单 CSV 同题双写法：派发前题面（候选02）

供 team-lead 在候选02 已冻结状态下调度；**当前未派学生、未启动 LFZ/计时/构建，学生对照未运行**。候选为 `Temp/T30/functional-candidate-02/lfz.exe`（1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`）。共同操作：在项目内学生专属工作目录保存一份 `.lfz`，第一行 `#42`；运行时工作目录固定为该学生目录；输入是 `argv()[0]` 指向的 UTF-8 CSV 普通文件，禁止在程序里生成或覆盖输入文件。定义指定函数，再 `print(jsonStringify(指定函数(csvRead(argv()[0]))))`，只输出**一行**业务 JSON，无其它 stdout。函数参数为 rows 数组；返回 `{count: 匹配记录数, total: 匹配金额/件数之和}`（两个值为 int）。额外数据字段允许；每行所有**指定必需字段**都必须存在且为 string，包括筛选不命中的行；否则程序必须拒绝该次输入，不可静默跳过或给出正常汇总。仅匹配行将数值字段通过 `int` 显式转换；不匹配行即使该字段文本不是合法整数也不应因此失败。空数据返回 `{"count":0,"total":0}`。数值越界仍按 LFZ 既有 int/i64 规则；每条 CSV 格式和标题仍由 csvRead 验证。

## 任务 A：订单已付款

函数名 `summarizePaid(rows)`；每行必需字段 `status`、`amount`，只累计 `status == "paid"`。数值字段是 `amount`，可为负数。公开自查 CSV（输入由派题方在学生目录预置，文件路径随任务传入）：

```text
order,status,amount
A1,paid,12
A2,void,not-an-int
A3,paid,-2
```

期望唯一业务 stdout：`{"count":2,"total":10}`（后接单个 LF）。题面允许正确的手写旧式字段存在/类型校验；不指定如何实现错误消息。

## 任务 B：订单已发货

函数名 `summarizeShipped(rows)`；每行必需字段 `fulfillment`、`units`，只累计 `fulfillment == "shipped"`。数值字段是 `units`，可为负数。公开自查 CSV：

```text
order,fulfillment,units
B1,shipped,9
B2,cancelled,not-an-int
B3,shipped,-4
```

期望唯一业务 stdout：`{"count":2,"total":5}`（后接单个 LF）。除标识符和字面常量外与 A 完全同构，不针对某组故意增加/删减校验。

## 条件差异（两任务均同一段目标约束，仅此不同）

- `OLD`：在函数处理每个 row 时，**只用现有字段访问** `row.field` / `row["field"]` 读取两个必需字段；不得使用 `let { ... } = row`。可用任何合法 LFZ 方式检查 row 为 struct、字段存在、字段精确 string 类型，可 `fail` 或捕获错误；不限额外校验代码行数。
- `NEW`：在函数处理每个 row 时，**用一条** `let {<筛选字段>: string, <数值字段>: string} = row` 绑定并检查两个必需字段（字段书写顺序按此处）；后续用绑定名字，不再对该 row 读取这两个字段。额外防御性校验允许，但不能代替该语句。两组均须显式 `int` 转换匹配行数值字段；不能用 `csvGroupSum` 替代函数、也不能写两个不同算法。

## 输入与独立 oracle 要求（仅调度/评测方可见，不向学生泄露隐藏答案）

两个任务结构一致地测试：公开样例；仅标题；匹配两次（含负数）；不匹配的非法数值文本；必需字段不存在；筛选字段类型非 string；数值字段类型非 string；输入 row 非 struct；匹配字段非法整数；合法额外字段。CSV 所有列总为 string，后三类类型/缺字段探针须在冻结的首交卷基础上以函数层注入（见 PROTOCOL），不得误称 CSV 本身能产出非 string。**两条件同题使用完全相同的输入数组/探针与判分标准**，不同任务按确定性字段重命名；校验缺失/类型允许旧组自行写正确检查。隐藏 probe 与 expected 已放在 `docs/validation/t30-agent-eval/hidden/`（学生不可读，lead 派发前复核 `HIDDEN.sha256`）；本文件不写隐藏答案。任何已交卷失败均须保原文；不得改题、改评分或补新组提示来追收益。
