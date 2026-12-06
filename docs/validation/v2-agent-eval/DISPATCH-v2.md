# 四份独立学生会话提示（派发时逐份完整复制，不发送本文件其它题）

每份的 `[学生目录]` 由调度方填入各自隔离目录；候选固定为 `dist/lfz.exe`（`lfz 2.0.0`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`）。学生模型统一 `deepseek/deepseek-flash`，两条件相同。可见材料：本条件指南（NEW 另加 `GUIDE-ADDENDUM-v2.md`）、**同一份** `TASKS-v2.md`、自己沙箱的 `input.csv`。隐藏输入/oracle 在 `docs/validation/v2-agent-eval/hidden-v2/`，评分接口为 `docs/validation/v2-agent-eval/verify.py`；学生不可读 hidden。派发顺序以 PROTOCOL-v2 的平衡随机回执为准，不以本文排版次序替代。**当前未派学生、未冻结、未评分**，本轮只刷新派发材料。

## 共同运行环境与输出契约（派发时原样附在每份提示前）

- 运行环境是 **V2 解释器** `dist/lfz.exe`（`lfz 2.0.0`）。若指南提到旧 `;;`，它在 V2 已删除，运行会 `SyntaxError`；不要使用。需要查看变量请用 `print`。
- 最终程序**不得保留任何调试打印**（旧 `;;` 或其它调试输出都一样）；stdout 必须**恰好一行**业务 JSON + 单个 LF，不得有其它 stdout。
- 只允许使用本条件指南 + 共用 `TASKS-v2.md`（NEW 另加 addendum）中列出的语法；不要凭 Python/C/JS 猜 LFZ。程序第一行 `#42`；一条语句一行。
- 只能通过 `student_wrapper.py` 运行；**不要直接执行 `dist/lfz.exe`**；不得编译/安装/联网/修改指南/题包/其它沙箱。
- 预算：20 分钟 wall、30 agent steps、最多 32k 总模型 token（生成不超 6k）、12 次工具调用、6 次产品 check/run；wrapper 强制产品调用/wall 并写入 `ledger.json`/`events/`。token 上限当前环境不能强制。

## A-OLD

1. **角色/目标**：你是第一次写 LFZ 的独立编程 Agent。按 `TASKS-v2.md` 的任务 A 实现订单状态机，交完整 `.lfz` 程序，不交伪代码。
2. **可见输入**：只读 `docs/validation/v2-agent-eval/guides/OLD/SKILL.md`（v1.4.0 指南快照）与 `docs/validation/v2-agent-eval/TASKS-v2.md`；[学生目录] 的 `input.csv` 是任务 A 公开样例，运行时 `argv()[0]` 给出该路径。不能读 `src/`、`tests/`、`docs/spec/`、hidden、其它学生目录或其它条件指南；不得修改指南/题包/候选。**只使用 OLD 指南列出的语法**；请用旧写法（字符串常量、`if`/`else`、普通位置实参等）实现与题面完全相同的行为，不要使用指南未列出的任何语法。
3. **任务**：严格按 `TASKS-v2.md` §2 实现 `nextOrderState(state, event, strict)` 与 `summarizeOrders(rows)`；契约、公开 CSV、期望输出、拒绝条件以该文件为准。`strict=true` 时任何非迁移拒绝；`strict=false` 时非迁移返回原 state；非法 state 始终拒绝。每行必须是 struct，`state`/`event` 存在且为 string；任一行不满足或迁移拒绝 → 整个程序拒绝。主程序只 `print(jsonStringify(summarizeOrders(csvRead(argv()[0]))))`。
4. **唯一差异/限制**：本会话是 **OLD 条件**；唯一与 NEW 不同的是指南版本与实现手段。不得使用旧 `;;`；不得保留调试输出；不得针对本组增删规则。
5. **交付/首次封存**：在[学生目录]保存 `solution.lfz`，第一次 check/run 之前由 wrapper 自动封存；提交该路径、完整源码、首次封存标识（`sealed/first.lfz` 的 SHA/时间）以及所有报错/修复记录。允许继续修复，但不要覆盖首次版本记录。
6. **验证与预算**：只能通过：
   ```powershell
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session A-OLD --dir <学生目录> check solution.lfz
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session A-OLD --dir <学生目录> run solution.lfz -- input.csv
   ```
   候选固定 `dist/lfz.exe`（SHA-256 `7088DB02…FBD39`）。首次 check/run 前 wrapper 自动封存 `sealed/first.lfz`；**不要直接运行 `lfz.exe`**。预算见上。运行后报告 stdout/stderr/exit，未运行就直说未运行。只需首交一份；禁止窥探隐藏用例。

## A-NEW

1. **角色/目标**：你是第一次写 LFZ 的独立编程 Agent。按 `TASKS-v2.md` 的任务 A 实现订单状态机，交完整 `.lfz` 程序，不交伪代码。
2. **可见输入**：只读 `docs/validation/v2-agent-eval/guides/NEW/SKILL.md`（当前 V2 指南）、`docs/validation/v2-agent-eval/GUIDE-ADDENDUM-v2.md` 与 `docs/validation/v2-agent-eval/TASKS-v2.md`；[学生目录] 的 `input.csv` 是任务 A 公开样例，运行时 `argv()[0]` 给出该路径。不能读 `src/`、`tests/`、`docs/spec/`、hidden、其它学生目录或其它条件指南；不得修改指南/题包/候选。
3. **任务**：严格按 `TASKS-v2.md` §2 实现 `nextOrderState(state, event, strict)` 与 `summarizeOrders(rows)`；契约、公开 CSV、期望输出、拒绝条件以该文件为准。`strict=true` 时任何非迁移拒绝；`strict=false` 时非迁移返回原 state；非法 state 始终拒绝。每行必须是 struct，`state`/`event` 存在且为 string；任一行不满足或迁移拒绝 → 整个程序拒绝。主程序只 `print(jsonStringify(summarizeOrders(csvRead(argv()[0]))))`。
4. **唯一差异/限制**：本会话是 **NEW 条件**；请用 `enum` 表示状态/事件、`switch` 表示状态机迁移、命名实参传递 `strict: true`。`; … ;` 只可用于临时调试，**最终程序必须删除**；不得使用旧 `;;`。不得针对本组增删规则。
5. **交付/首次封存**：在[学生目录]保存 `solution.lfz`，第一次 check/run 之前由 wrapper 自动封存；提交该路径、完整源码、首次封存标识（`sealed/first.lfz` 的 SHA/时间）以及所有报错/修复记录。允许继续修复，但不要覆盖首次版本记录。
6. **验证与预算**：只能通过：
   ```powershell
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session A-NEW --dir <学生目录> check solution.lfz
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session A-NEW --dir <学生目录> run solution.lfz -- input.csv
   ```
   候选固定 `dist/lfz.exe`（SHA-256 `7088DB02…FBD39`）。首次 check/run 前 wrapper 自动封存 `sealed/first.lfz`；**不要直接运行 `lfz.exe`**。预算见上。运行后报告 stdout/stderr/exit，未运行就直说未运行。只需首交一份；禁止窥探隐藏用例。

## B-OLD

1. **角色/目标**：你是第一次写 LFZ 的独立编程 Agent。按 `TASKS-v2.md` 的任务 B 实现工单状态机，交完整 `.lfz` 程序，不交伪代码。
2. **可见输入**：只读 `docs/validation/v2-agent-eval/guides/OLD/SKILL.md`（v1.4.0 指南快照）与 `docs/validation/v2-agent-eval/TASKS-v2.md`；[学生目录] 的 `input.csv` 是任务 B 公开样例，运行时 `argv()[0]` 给出该路径。不能读 `src/`、`tests/`、`docs/spec/`、hidden、其它学生目录或其它条件指南；不得修改指南/题包/候选。**只使用 OLD 指南列出的语法**；请用旧写法实现与题面完全相同的行为，不要使用指南未列出的任何语法。
3. **任务**：严格按 `TASKS-v2.md` §3 实现 `nextTicketState(state, event, strict)` 与 `summarizeTickets(rows)`；契约、公开 CSV、期望输出、拒绝条件以该文件为准。`strict=true` 时任何非迁移拒绝；`strict=false` 时非迁移返回原 state；非法 state 始终拒绝。每行必须是 struct，`state`/`event` 存在且为 string；任一行不满足或迁移拒绝 → 整个程序拒绝。主程序只 `print(jsonStringify(summarizeTickets(csvRead(argv()[0]))))`。
4. **唯一差异/限制**：本会话是 **OLD 条件**；唯一与 NEW 不同的是指南版本与实现手段。不得使用旧 `;;`；不得保留调试输出；不得针对本组增删规则。
5. **交付/首次封存**：在[学生目录]保存 `solution.lfz`，第一次 check/run 之前由 wrapper 自动封存；提交该路径、完整源码、首次封存标识（`sealed/first.lfz` 的 SHA/时间）以及所有报错/修复记录。允许继续修复，但不要覆盖首次版本记录。
6. **验证与预算**：只能通过：
   ```powershell
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session B-OLD --dir <学生目录> check solution.lfz
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session B-OLD --dir <学生目录> run solution.lfz -- input.csv
   ```
   候选固定 `dist/lfz.exe`（SHA-256 `7088DB02…FBD39`）。首次 check/run 前 wrapper 自动封存 `sealed/first.lfz`；**不要直接运行 `lfz.exe`**。预算见上。运行后报告 stdout/stderr/exit，未运行就直说未运行。只需首交一份；禁止窥探隐藏用例。

## B-NEW

1. **角色/目标**：你是第一次写 LFZ 的独立编程 Agent。按 `TASKS-v2.md` 的任务 B 实现工单状态机，交完整 `.lfz` 程序，不交伪代码。
2. **可见输入**：只读 `docs/validation/v2-agent-eval/guides/NEW/SKILL.md`（当前 V2 指南）、`docs/validation/v2-agent-eval/GUIDE-ADDENDUM-v2.md` 与 `docs/validation/v2-agent-eval/TASKS-v2.md`；[学生目录] 的 `input.csv` 是任务 B 公开样例，运行时 `argv()[0]` 给出该路径。不能读 `src/`、`tests/`、`docs/spec/`、hidden、其它学生目录或其它条件指南；不得修改指南/题包/候选。
3. **任务**：严格按 `TASKS-v2.md` §3 实现 `nextTicketState(state, event, strict)` 与 `summarizeTickets(rows)`；契约、公开 CSV、期望输出、拒绝条件以该文件为准。`strict=true` 时任何非迁移拒绝；`strict=false` 时非迁移返回原 state；非法 state 始终拒绝。每行必须是 struct，`state`/`event` 存在且为 string；任一行不满足或迁移拒绝 → 整个程序拒绝。主程序只 `print(jsonStringify(summarizeTickets(csvRead(argv()[0]))))`。
4. **唯一差异/限制**：本会话是 **NEW 条件**；请用 `enum` 表示状态/事件、`switch` 表示状态机迁移、命名实参传递 `strict: true`。`; … ;` 只可用于临时调试，**最终程序必须删除**；不得使用旧 `;;`。不得针对本组增删规则。
5. **交付/首次封存**：在[学生目录]保存 `solution.lfz`，第一次 check/run 之前由 wrapper 自动封存；提交该路径、完整源码、首次封存标识（`sealed/first.lfz` 的 SHA/时间）以及所有报错/修复记录。允许继续修复，但不要覆盖首次版本记录。
6. **验证与预算**：只能通过：
   ```powershell
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session B-NEW --dir <学生目录> check solution.lfz
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session B-NEW --dir <学生目录> run solution.lfz -- input.csv
   ```
   候选固定 `dist/lfz.exe`（SHA-256 `7088DB02…FBD39`）。首次 check/run 前 wrapper 自动封存 `sealed/first.lfz`；**不要直接运行 `lfz.exe`**。预算见上。运行后报告 stdout/stderr/exit，未运行就直说未运行。只需首交一份；禁止窥探隐藏用例。
