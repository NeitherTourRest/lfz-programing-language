# V2 状态机同题双指南：派发前题面（`dist/lfz.exe` 2.0.0）

> 状态：**PREPARED_NOT_RUN**。供 team-lead 审阅；**当前未派学生、未运行 LFZ、未构建、未生成成绩**。隐藏 oracle/verify/wrapper 下一轮创建，本轮不建。
> 候选固定：`dist/lfz.exe`，`lfz 2.0.0`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`。若该字节变化，停止派发并重冻全部材料。
> 事实源：`docs/spec/syntax.md` §31–§33、`docs/spec/semantics.md` §31–§33、`docs/spec/V2-contract.md`。本页只写任务契约，不定义新语法。

## 1. 共同操作与运行环境

- 在项目内学生专属目录保存一份 `solution.lfz`；第一行必须恰好是 `#42` + 换行；一条语句一行。
- 运行时工作目录固定为该学生目录；输入是 `argv()[0]` 指向的 UTF-8 CSV 普通文件；不得在程序里生成/覆盖/重命名输入文件。
- 定义题面指定函数，再用 `csvRead(argv()[0])` 读取输入，最后**只** `print(jsonStringify(...))` 一次；stdout 必须**恰好一行**业务 JSON + 单个 LF，不得有其它 stdout。
- **运行环境是 V2 解释器**：若你手中的指南来自旧版本并提到 `;;`，注意 `;;` 在 V2 已删除，运行会 `SyntaxError`；不要使用。需要查看变量请用 `print`。最终程序不得保留任何调试打印（包括旧 `;;` 或其它调试输出），否则会破坏“恰一行 JSON”。
- CSV 标题为字段名；`csvRead` 返回数据记录数组（元素是匿名 struct），**所有 CSV 字段值都是 string**；标题行不计入 rows。空数据（仅标题）是合法输入。
- 不匹配/非法输入必须**拒绝**：非零退出、stdout 为空；不得静默跳过、不得输出“部分汇总”、不得把错误输入当正常数据。
- 不做隐式类型转换；不要求数值转换；不使用 `csvGroupSum`。
- 额外字段允许；每条必需字段都必须存在且为 string，**包括最终不产生迁移的行**。

## 2. 任务 A：订单状态机

### 2.1 函数

```text
nextOrderState(state, event, strict)  -> string
summarizeOrders(rows)                 -> {accepted: int, shipped: int}
```

`nextOrderState`：

- `state` 必须是 `"pending"`、`"paid"`、`"shipped"`、`"cancelled"` 之一；否则拒绝（不论 `strict`）。
- `event` 必须是 `"pay"`、`"ship"`、`"cancel"` 之一；否则视为未知事件。
- 合法迁移：
  - `pending` + `pay` → `paid`
  - `paid` + `ship` → `shipped`
  - `pending` + `cancel` → `cancelled`
  - `paid` + `cancel` → `cancelled`
- 其它组合都是**非迁移**：
  - `strict == true` → 拒绝（`fail` 或运行期错误）；
  - `strict == false` → 返回原 `state`（不改变状态）。
- 返回值为目标状态字符串。

`summarizeOrders(rows)`：

- `rows` 是 `csvRead` 的记录数组；逐行处理。
- 每行必须是 struct；`state`、`event` 两个字段都必须存在且为 string；否则拒绝。
- 每行调用 `nextOrderState(state, event, true)`（strict 固定 true）；若拒绝，整个输入拒绝。
- `accepted` = 成功完成迁移的行数；`shipped` = 迁移结果等于 `"shipped"` 的行数。
- 空 rows → `{accepted:0, shipped:0}`。

### 2.2 公开自查 CSV 与期望输出

输入（派题方在学生目录预置，路径经 `argv()[0]` 传入）：

```text
order,state,event
A1,pending,pay
A2,paid,ship
A3,pending,cancel
```

期望唯一业务 stdout：

```json
{"accepted":3,"shipped":1}
```

后接单个 LF；stderr 空；exit 0。

## 3. 任务 B：工单状态机

任务 B 与 A **结构完全同构**，只换标识符/字面量；不得使用不同算法或额外规则。

### 3.1 函数

```text
nextTicketState(state, event, strict) -> string
summarizeTickets(rows)                -> {accepted: int, closed: int}
```

合法迁移：

- `open` + `assign` → `assigned`
- `assigned` + `resolve` → `closed`
- `open` + `cancel` → `cancelled`
- `assigned` + `cancel` → `cancelled`
- 其它组合按非迁移处理：`strict=true` 拒绝；`strict=false` 返回原 state。
- `state` 必须是 `"open"`、`"assigned"`、`"closed"`、`"cancelled"` 之一；否则始终拒绝。
- `summarizeTickets` 的字段是 `state`、`event`；`closed` 统计迁移结果等于 `"closed"` 的行数；空 rows → `{accepted:0, closed:0}`。

### 3.2 公开自查 CSV 与期望输出

```text
ticket,state,event
B1,open,assign
B2,assigned,resolve
B3,open,cancel
```

期望唯一业务 stdout：

```json
{"accepted":3,"closed":1}
```

后接单个 LF；stderr 空；exit 0。

## 4. 条件差异（不在本题面内展开；由 `DISPATCH-v2.md` 按条件逐份写明）

- 两条件拿到**同一份题面、同一组契约、同一组公开/隐藏输入与判分标准**；唯一差异是**指南版本**与 `DISPATCH-v2.md` 中指定的实现手段。
- `OLD` 组只使用其 `v1.4.0` 指南列出的语法；`NEW` 组使用当前 V2 指南与 `GUIDE-ADDENDUM-v2.md`。
- **评分只测行为**：不检查源码是否出现某语法；`OLD` 组手写正确等价实现同样可以满分。
- 不得针对某组增删规则、字段、迁移表或输出格式；不得把某组的实现手段写成评分硬要求。

## 5. 材料与可见性

| 材料 | 可见性 |
|---|---|
| 本 `TASKS-v2.md` | 两组都可见（完全相同） |
| `guides/OLD/SKILL.md`（v1.4.0 快照，SHA `6AB24E3A…64CB`） | 仅 OLD 组 |
| `guides/NEW/SKILL.md`（当前 V2 快照，SHA `53234CB7…6F4F`） | 仅 NEW 组 |
| `GUIDE-ADDENDUM-v2.md` | 仅 NEW 组 |
| 自己沙箱的 `input.csv` / `solution.lfz` | 仅本人 |
| `docs/spec/`、`src/`、`tests/`、`hidden-v2/`、其它学生沙箱 | **禁止** |

- 两条件同模型 `deepseek/deepseek-flash`、同预算：20 分钟 wall、30 agent steps、32k 总 token（生成上限 6k）、12 次工具调用、6 次产品 `check`/`run`。
- 学生只能通过 `student_wrapper.py` 运行；首次 check/run 前 wrapper 自动把 `solution.lfz` 逐字节封存到 `sealed/first.lfz`，首稿不可覆盖。不得直接执行 `dist/lfz.exe`；不得编译/安装/联网/改指南/题包。
- 首次失败不补位、不替换学生；允许在 6 次产品调用内修复，所有 check/run 与源码版本都会被记录。

## 6. 评测方覆盖范围（仅调度/评分可见；不向学生泄露隐藏值）

隐藏套件目标 22–24 条（每任务 12 条：6 CSV + 6 函数 probe；若冻结时压缩到 11 条/任务则合计 22 条），覆盖：

- CSV：公开样例；仅标题（空 rows）；全部 4 条合法迁移；一条非法迁移（拒绝）；缺必需字段（拒绝）；未知事件（拒绝）。
- 函数层：合法迁移（返回目标状态）；事件类型非 string（拒绝）；非法 state（拒绝）；非法迁移（拒绝）；未知事件 `strict=true`（拒绝）；未知事件 `strict=false`（返回原 state）。
- 所有隐藏 CSV 无引号/空行/BOM；A 用 `order,state,event`，B 用 `ticket,state,event`。
- 两条件使用**完全相同的输入数组/CSV/探针与判分标准**；不因某组手写校验而放宽“必须拒绝”。
- 隐藏预期值只由 `hidden-v2/oracle.py` 计算；本文件不写隐藏答案。任何已交卷失败保留原文；不得改题、改评分或补新组提示追收益。

## 7. 交付与首稿封存

- 在本人沙箱保存 `solution.lfz`；提交该路径、完整源码、首次封存标识（`sealed/first.lfz` 的 SHA/时间）以及所有报错/修复记录。
- 第一次 check/run 之前必须由 wrapper 封存首稿；未封存先试跑 → 协议失败，保全原始记录，不算有效首稿。
- 程序第一行 `#42`；最终 stdout 恰一行 JSON；拒绝输入时非零退出且 stdout 为空。
- 运行后报告实际 stdout/stderr/exit；未运行就直说未运行，不虚构。
