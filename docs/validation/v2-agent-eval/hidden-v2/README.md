# V2 hidden oracle（学生不可读）

本目录是 V2 Agent 对照的隐藏输入与确定性 Python oracle。**不要**复制到学生沙箱，也不要粘贴进 SKILL/TASKS/DISPATCH/增量。

## 文件

- `oracle.py`：任务 A/B 的状态机/字段/拒绝规则与 **24 个隐藏 case**（12 CSV + 12 函数层 probe；A/B 各 12）。
- `A_*.csv` / `B_*.csv`：简单 CSV；无引号、无空行、无 BOM。A 用 `order,state,event`，B 用 `ticket,state,event`。
- `HIDDEN.sha256`：本目录除自身外所有文件的 SHA-256；`oracle.py --self-check` 会核验。
- 上一级 `verify.py` 在隔离工作目录逐个 case 复制学生程序并运行冻结候选；只有单个 CSV 会进入该工作目录，oracle/其它 case 不进入。

## 自检（不运行 LFZ）

```powershell
python -B docs/validation/v2-agent-eval/hidden-v2/oracle.py --self-check
```

## 覆盖矩阵（每任务 12 条）

| 编号 | 类型 | 内容 | 期望 |
|---|---|---|---|
| 1 | CSV | 公开样例 | 正常 JSON |
| 2 | CSV | 仅标题（空 rows） | `accepted=0`，目标计数 0 |
| 3 | CSV | 覆盖全部 4 条合法迁移 | 正常 JSON，目标计数正确 |
| 4 | CSV | 一条非法迁移（A: shipped+cancel；B: closed+assign） | 拒绝：非零退出、stdout 空 |
| 5 | CSV | 缺必需字段（只有 `state` 列） | 拒绝 |
| 6 | CSV | 未知事件（A: pending+refund；B: open+reopen） | 拒绝 |
| 7 | 函数 | `next*` 合法迁移（A: pending+pay；B: open+assign，strict=true） | 返回目标状态 |
| 8 | 函数 | `next*` 事件类型非 string（`5`），strict=true | 拒绝 |
| 9 | 函数 | `next*` 非法 state（`lost`），strict=true | 拒绝 |
| 10 | 函数 | `next*` 非法迁移（A: pending+ship；B: open+resolve），strict=true | 拒绝 |
| 11 | 函数 | `next*` 未知事件，strict=true | 拒绝 |
| 12 | 函数 | `next*` 未知事件，strict=false | 返回原 state |

## 函数 probe 注入

`verify.py` 把 probe 行追加到学生程序的**隔离副本**（保留原主程序），以同一公开 CSV 作为 `argv()[0]` 运行：

```lfz
print("<随机 marker><case id>__" + jsonStringify(attempt(() => nextOrderState("pending", "pay", true))))
```

`attempt` 捕获正常运行期错误；判分只要求 `ok=false`（拒绝），不强制某个错误类。marker 用 **bytes** 比较，避免 T30 首次评分的 `str.startswith(bytes)` 错误。

## 预期值

预期值只由 `oracle.py` 计算，不写入可见材料。公开样例的预期输出在 `TASKS-v2.md` 中可公开；其余 case 的期望值不在学生材料中出现。

## 边界

- 隐藏套件不穷尽所有契约分支（如非 struct 行/额外字段可作为附加项），但两条件使用完全相同的输入/探针/判分。
- 不因某组手写校验而放宽“必须拒绝”；不因结果改题/改 oracle。
