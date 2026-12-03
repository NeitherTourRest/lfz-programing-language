# T30 hidden oracle（学生不可读）

本目录是 T30 Agent 对照的隐藏输入与确定性 Python oracle。**不要**复制到 `Temp/T30-agent-eval` 学生沙箱，也不要粘贴进 SKILL/TASKS/DISPATCH/增量。

- `oracle.py`：任务 A/B 的字段/类型/整数/求和规则与 42 个隐藏 case（20 个 CSV + 22 个函数层 probe）。
- `A_*.csv` / `B_*.csv`：简单 CSV；无引号、无空行、无 BOM。A 用 `status`/`amount`，B 用 `fulfillment`/`units`。
- `HIDDEN.sha256`：本目录除自身外所有文件的 SHA-256；`oracle.py --self-check` 会核验。
- `verify.py`（上一级）在隔离工作目录逐个 case 复制学生程序并运行冻结候选；只有单个 CSV 会进入该工作目录，oracle/其它 case 不进入。

自检（不运行 LFZ）：

```powershell
python -B docs/validation/t30-agent-eval/hidden/oracle.py --self-check
```

隐藏 case 覆盖：公开样例、仅标题、额外字段、i64 边界、缺必需字段、非匹配行非法金额、负值/零和、空筛选值、匹配行非法整数、求和溢出；函数层再覆盖缺字段、筛选/数值字段非 string、row 非 struct、空数组、额外字段、非匹配非法金额不转换。预期值只由 `oracle.py` 计算，不写入可见材料。
