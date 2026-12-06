# V2 Agent 对照计划（仅准备；未派学生、未运行 LFZ）

> 状态：**PREPARED_NOT_RUN**。本轮只产出计划与题面材料，供 team-lead 审阅；不创建隐藏 oracle/verify.py/wrapper 最终文件，不派学生，不运行 LFZ，不构建，不生成成绩/manifest/PASS。
> 触发缺口：`PROJECT_STATE.md`（2026-12-06 剩余真实缺口）、`TEAM_BOARD.md` V2-18/V2-29/V2-33/V2-34、`docs/reports/delivery-checklist.md` 均记录 **“V2 Agent 对照未跑”**。T30 的受控学生设施只作**只读参考**；本轮不改 `docs/validation/t30-agent-eval/` 任何文件。
> 事实源：`docs/spec/syntax.md` §31–§33、`docs/spec/semantics.md` §31–§33、`docs/spec/V2-contract.md`（v2.0.2）。本文只转述，不定义语法；与 spec 冲突时以 spec 为准。

## 1. 目标与待答问题

对比两组“从未接触过 LFZ”的受控编程 Agent 在**两个 V2 专属状态机任务**上的表现：

| 组 | 可见指南 | 特征 |
|---|---|---|
| `OLD` | `v1.4.0` tag 的 `SKILL.md` 逐字节快照 | 有记录解构/CSV（§6.9），**无** `enum`/`switch`/命名实参/`; … ;` 调试范围；旧 `;;` 仍写在指南里 |
| `NEW` | 当前 V2 `SKILL.md` 逐字节快照 + `GUIDE-ADDENDUM-v2.md` | 含 V2 三项新增与 `; … ;`；任务指定用 `enum`/`switch`/命名实参实现 |

待答问题（N=4，只报个案）：

1. 首稿（封存版）在公开 CSV 上首次 `run` 是否一次成功（`first_run`）？
2. 终稿在隐藏 CSV + 函数 probe 上是否满足状态机契约（`functional`）？
3. 非法迁移/未知事件/缺字段/错类型是否被正确拒绝，还是被静默接受（`field_misuse` 中的 state/field 两类）？
4. `NEW` 组是否在以上指标上优于 `OLD` 组？

**不预设收益**。`enum`/`switch`/命名实参是 `NEW` 组的指定实现手段，不是评分中的源码形状硬要求；评分只测运行行为。若 `NEW` 更好，也只写“N=4 个案中表现更好，样本不足以推断普遍收益/因果”。

## 2. 设计概览

| 项 | 设计 |
|---|---|
| 任务数 | 2（A 订单状态机；B 工单状态机，结构同构、仅标识符/字面量不同） |
| 条件数 | 2（`OLD` / `NEW`） |
| 学生数 | 每组 2 名（OLD：`A-OLD`/`B-OLD`；NEW：`A-NEW`/`B-NEW`），共 4 个独立会话 |
| Agent | 复用 `t30-student-a-old/a-new/b-old/b-new` 四个受控学生 agent 的**名称与角色**；权限、沙箱、指南路径必须改为 V2 路径（见 §5） |
| 模型 | 统一 `deepseek/deepseek-flash`；四会话同模型、同预算；不跨模型比较历史成绩 |
| 候选 | `dist/lfz.exe`，`lfz 2.0.0`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39` |
| 沙箱 | `Temp/V2-agent-eval/sessions/<A-OLD|A-NEW|B-OLD|B-NEW>/`（Temp 可重建，不作为交付物） |
| 运行入口 | 下一代 `student_wrapper.py`（V2 版）：固定候选/cwd、首稿封存、6 次产品调用、1200 s wall、ledger/events 原始流；**不得直接执行候选** |
| 评分 | 下一代 `verify.py`（V2 版）+ `hidden-v2/oracle.py`；候选/材料/hidden/manifest 全哈希校验，隔离工作目录逐 case 运行 |
| 结论口径 | 只允许“**对照执行完毕，结果如实报告**”；N=4 个案，不做统计显著性/因果/普遍提升论断；不调题、不补提示追收益 |

注：按 T30 与四个 `t30-student-*` agent 的既有设计，本次是 **2 任务 × 2 条件 = 4 个会话**；每组 2 名学生分别承担 A/B，不是每格 2 名（那会是 8 会话）。

## 3. 材料快照与可见性

### 3.1 当前已核哈希（只读）

| 材料 | 来源 | 字节 | SHA-256 |
|---|---|---:|---|
| 候选 | `dist/lfz.exe`（`lfz 2.0.0`） | 1,488,384 | `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39` |
| OLD 指南 | `git cat-file blob v1.4.0:.opencode/skills/lfz-programming/SKILL.md` | 93,310 | `6AB24E3A5D049C752E389A8B96EDC09F7663F58D788ECDDA9D7E4A75C19064CB` |
| NEW 指南 | `.opencode/skills/lfz-programming/SKILL.md`（当前 V2） | 115,414 | `53234CB7A5E4A7F91D9A023D2308C282B9CF279B3F83F27B9638897D3BAF6F4F` |
| 题面 | 本目录 `TASKS-v2.md` | 冻结时记录 | 冻结时记录 |
| NEW 增量 | 本目录 `GUIDE-ADDENDUM-v2.md` | 冻结时记录 | 冻结时记录 |
| 协议 | 本目录 `PLAN.md`（派发时另出 `PROTOCOL-v2.md` 或把本文件冻结为协议） | 冻结时记录 | 冻结时记录 |

已核事实（只读命令，不运行 LFZ）：

```powershell
python -B -c "import subprocess,hashlib; b=subprocess.check_output(['git','cat-file','blob','v1.4.0:.opencode/skills/lfz-programming/SKILL.md']); print(len(b), hashlib.sha256(b).hexdigest())"
# 93310 6ab24e3a5d049c752e389a8b96edc09f7663f58d788ecdda9d7e4a75c19064cb
```

- OLD 快照与 T30 PROTOCOL 的 SKILL 快照**同一字节**（93,310 B / `6AB24E3A…64CB`），说明它确实是 v1.4.0 时代指南。
- 对 OLD 快照做词面检查：`enum`=0、`switch`=0、`命名实参`=0；`§6.9`（记录解构/CSV）存在。因此 OLD 组可用 CSV/解构/`if`/`has`/`type`/`fail`，但不能用 V2 三项新增。
- NEW 快照含 `§6.10` V2 三项新增与 `; … ;`；两条件都含 `§6.9`，把差异尽量收敛到 V2 特性。

### 3.2 快照与可见性规则

下一轮建：

```text
docs/validation/v2-agent-eval/
  guides/
    OLD/SKILL.md          # v1.4.0 原始字节，只读
    NEW/SKILL.md          # 当前 V2 原始字节，只读
  GUIDE-ADDENDUM-v2.md    # 仅 NEW 组可见
  TASKS-v2.md             # 两组同一份
  DISPATCH-v2.md          # 四份提示，派发时逐份复制
  PROTOCOL-v2.md          # 派发前冻结
  hidden-v2/              # 学生不可见
  student_wrapper.py      # V2 版
  verify.py               # V2 版
  prepare_eval.py         # V2 版冻结回执
```

- 每个学生只能读：自己的沙箱、自己条件对应的 `guides/<OLD|NEW>/SKILL.md`、`TASKS-v2.md`；`NEW` 另可读 `GUIDE-ADDENDUM-v2.md`。不得读 `src/`、`tests/`、`docs/spec/`、`hidden-v2/`、其它学生沙箱、其它条件指南。
- 两条件拿到的**题面完全相同**；`DISPATCH-v2.md` 中只有“指南版本 + 指定实现手段（NEW 用 enum/switch/命名实参；OLD 用指南内旧写法）”不同。题面本身不写“必须用 enum”，避免把语法形状变成评分项。
- 候选路径固定为 `dist/lfz.exe`；wrapper/verify 都校验 SHA。若 `dist/lfz.exe` 字节变化，停止派发，重新冻结**全部**材料。

### 3.3 旧指南 `;;` 与 V2 解释器的冲突（必须处理）

OLD 指南仍教 `;;`，但 V2 已删除 `;;`（`SyntaxError: ';;' 已废弃…`）。若放任，OLD 组可能因“按指南写 `;;`”而失败，比较会变成“旧指南的语法过期”而不是 V2 特性收益。处理方式：

- 在**两组共见**的 `TASKS-v2.md` 增加“运行环境与输出契约”：解释器为 V2；若指南提到旧 `;;`，它在 V2 已删除，不要使用；需要查看变量用 `print`；**最终程序不得保留任何调试打印**，stdout 必须恰一行业务 JSON。
- 该说明**不**告诉 OLD 组 `; … ;` 的存在/用法，不泄露 NEW 特性；只是防止旧 `;;` 语法陷阱主导结果。
- 这是与 T30 的关键差异之一（T30 两组同一指南，不存在该冲突）。

## 4. 任务契约摘要（完整题面见 `TASKS-v2.md`）

两任务结构同构，只换标识符/字面量：

| 维度 | 任务 A（订单） | 任务 B（工单） |
|---|---|---|
| 状态 | `pending` / `paid` / `shipped` / `cancelled` | `open` / `assigned` / `closed` / `cancelled` |
| 事件 | `pay` / `ship` / `cancel` | `assign` / `resolve` / `cancel` |
| 合法迁移 | pending+pay→paid；paid+ship→shipped；pending+cancel→cancelled；paid+cancel→cancelled | open+assign→assigned；assigned+resolve→closed；open+cancel→cancelled；assigned+cancel→cancelled |
| 统计目标 | 结果 == `"shipped"` | 结果 == `"closed"` |
| 纯函数 | `nextOrderState(state, event, strict)` | `nextTicketState(state, event, strict)` |
| 汇总函数 | `summarizeOrders(rows)` | `summarizeTickets(rows)` |

契约要点：

1. `strict=true`：任何**非迁移**（未知事件或非法迁移）→ 拒绝（`fail`/运行期错误）；`strict=false`：非迁移返回原 `state`；**非法 `state` 始终拒绝**。
2. `summarize*(rows)`：每行必须是 struct，且 `state`、`event` 都存在且为 string（额外字段允许）；任一行不满足或 `next*(..., true)` 拒绝 → 整个程序拒绝；空 rows → `{accepted:0, shipped:0}` / `{accepted:0, closed:0}`。
3. 主程序：`print(jsonStringify(summarize*(csvRead(argv()[0]))))`，stdout 恰一行 JSON + 单个 LF；无其它 stdout；拒绝时非零退出且 stdout 为空。
4. 不使用 `csvGroupSum`；不做隐式类型转换；不读取/生成/覆盖输入文件。
5. 评分只测行为；`enum`/`switch`/命名实参是 NEW 组的指定实现手段，**不在 oracle 中做“源码必须出现某语法”的断言**。否则无法对 OLD 公平，也会把语法形状误当正确性。

## 5. 4 个会话与沙箱

| 会话 | 任务 | 条件 | 指南 | 沙箱（建议） |
|---|---|---|---|---|
| `A-OLD` | A | OLD | `guides/OLD/SKILL.md` | `Temp/V2-agent-eval/sessions/A-OLD/` |
| `A-NEW` | A | NEW | `guides/NEW/SKILL.md` + `GUIDE-ADDENDUM-v2.md` | `Temp/V2-agent-eval/sessions/A-NEW/` |
| `B-OLD` | B | OLD | `guides/OLD/SKILL.md` | `Temp/V2-agent-eval/sessions/B-OLD/` |
| `B-NEW` | B | NEW | `guides/NEW/SKILL.md` + `GUIDE-ADDENDUM-v2.md` | `Temp/V2-agent-eval/sessions/B-NEW/` |

- 复用四个 `t30-student-*` agent 的**名称/角色/模型**；下一轮在 `.opencode/agents/` 更新或复制其权限：只读本会话沙箱、本条件指南、`TASKS-v2.md`（NEW 另加 addendum）；只允许 shell 调用 V2 wrapper；禁止读源码/测试/spec/hidden/其它会话。
- 每会话只交一份 `solution.lfz`（第一行 `#42`），工作目录固定为沙箱；输入 CSV 由派题方预置，路径经 `argv()[0]` 传入。
- 首次 `check`/`run` 前，wrapper 自动把 `solution.lfz` 逐字节复制到 `sealed/first.lfz`，SHA-256 写入 ledger；首稿不可覆盖、不可回写。之后可修复，但所有版本/事件都记录；6 次产品调用用尽即停。
- 学生只能通过 wrapper 运行 `check solution.lfz` 或 `run solution.lfz -- input.csv`；不得直接执行 `dist/lfz.exe`，不得编译/安装/联网/改指南/题包。wrapper 不是 OS 安全沙箱，直接绕过由宿主审计。

## 6. 隐藏 oracle 与 verify.py（下一轮创建；本轮不建）

### 6.1 规模与覆盖

目标 **22–24 条**：每任务 12 条（6 条 CSV + 6 条函数 probe），两任务合计 24 条；若冻结时压缩到 11 条/任务则合计 22 条。每个会话只评自己任务的 11–12 条。最终条数在 `hidden-v2/` 冻结时写入 `HIDDEN.sha256` 与 freeze receipt；**派发后不得增删**。

每任务覆盖矩阵（A/B 同构）：

| 编号 | 类型 | 内容 | 期望 |
|---|---|---|---|
| CSV-1 | CSV | 公开样例 3 行 | 正常 JSON |
| CSV-2 | CSV | 仅标题（空 rows） | `accepted=0`，目标计数 0 |
| CSV-3 | CSV | 覆盖全部 4 条合法迁移 | 正常 JSON，目标计数正确 |
| CSV-4 | CSV | 一条非法迁移（如 shipped+cancel / closed+assign） | 拒绝：非零退出、stdout 空 |
| CSV-5 | CSV | 缺必需字段（如只有 `state` 列） | 拒绝 |
| CSV-6 | CSV | 未知事件（如 pending+refund / open+reopen） | 拒绝 |
| FN-1 | 函数 | `next*` 合法迁移（pending+pay / open+assign，strict=true） | 返回目标状态 |
| FN-2 | 函数 | `next*` 事件类型非 string（如 `5`），strict=true | 拒绝 |
| FN-3 | 函数 | `next*` 非法 state，strict=true | 拒绝 |
| FN-4 | 函数 | `next*` 非法迁移（pending+ship / open+resolve），strict=true | 拒绝 |
| FN-5 | 函数 | `next*` 未知事件，strict=true | 拒绝 |
| FN-6 | 函数 | `next*` 未知事件，strict=false | 返回原 state |

- CSV 值天然全是 string；类型探针（以及可选的“非 struct 行”附加检查）只能经函数层注入（append 到学生程序的隔离副本），与 T30 同理。隐藏套件不穷尽所有契约分支；非 struct/额外字段等可作为附加项，但不得改变每任务 12 条的上限与两条件同题原则。
- 隐藏 CSV 不含引号/空行/BOM；A 列名 `order,state,event`，B 列名 `ticket,state,event`。
- 预期值只由 `oracle.py` 计算；不写入 `TASKS-v2.md`/`DISPATCH-v2.md`/addendum。公开样例的预期输出是题面的一部分，可公开。

### 6.2 verify.py 输出与判定

每个会话输出：

```json
{
  "id": "A-OLD",
  "task": "A",
  "condition": "OLD",
  "first_run": {"ok": false, "exit": 0, "reason": "..."},
  "functional": {"total": 12, "passed": 11, "failed": 1, "cases": ["..."]},
  "field_misuse": {
    "count": 1,
    "state_transition": 1,
    "field_validation": 0,
    "csv_rejections": 0,
    "function_rejections": 1
  },
  "budget": {
    "product_calls": {"used": 2, "limit": 6, "ok": true},
    "wall_seconds": {"elapsed": 310.2, "limit": 1200, "ok": true},
    "agent_steps": {"reported": 9, "limit": 30, "source": "host"},
    "tokens": {"reported": null, "limit_total": 32000, "limit_output": 6000, "status": "NOT_ENFORCED"},
    "budget_ok": null
  },
  "status": "FAIL"
}
```

- **first_run**：封存首稿在公开 CSV 上 `exit=0`、stdout 精确等于规定 JSON+LF、stderr 空。它是**报告指标**，不单独决定 PASS。
- **functional**：终稿在隐藏 CSV + 函数 probe 上全部通过才 `functional_ok=true`；决定 `status`。
- **field_misuse**：把“期望拒绝但实际成功”的 case 计数，分 `state_transition`（非法迁移/未知事件/非法 state）与 `field_validation`（缺字段/错类型/非 struct）；CSV 拒绝 case 若 `exit=0` 或 stdout 非空也计入。这个键名保持 `field_misuse`，便于与 T30 报告对照。
- **budget**：wrapper 可强制的 `product_calls<=6`、`wall<=1200s` 单独给 `ok`；`agent_steps` 由宿主配置计数；`tokens` 在本环境**不可强制**，记 `NOT_ENFORCED`，`budget_ok=null`（不是 `true`）。**不把 token 预算写成 PASS**（T30 审计 D4 的教训）。
- 通过条件：`functional_ok` 为 true 且候选/材料/hidden/manifest 校验通过；`budget_ok=null` 不阻断 PASS，但在报告中显式列出“预算未完全受控”。

### 6.3 manifest 与冻结回执

- `manifest-v2.json`（评分时生成）至少含：`candidate`、`materials`（OLD/NEW SKILL、addendum、TASKS、PROTOCOL、DISPATCH 的 SHA）、`hidden`（oracle/HIDDEN.sha256/文件表）、`model`、`budgets`、`order`、`sessions[4]`。
- 每 session 含：`condition`、`task`、`guide`、`first_solution_path/sha256`、`final_solution_path/sha256`、`transcript_path/sha256`、`transcript_format: "raw-export"`、`usage`、`events`（只含 accepted 产品调用）、`rejects`（wrapper 拒绝事件，单列，不计产品调用）。
- `prepare_eval.py`（V2 版）只写 **freeze receipt**：候选/指南/题包/协议/hidden/verify/wrapper 哈希、模型、budgets、`seed`/`order` 占位、`students_run: 0`、`scores: null`、`status: "PREPARED_NOT_FROZEN"`；不生成空 manifest、不生成 PASS。
- 本文件与下一轮的 PROTOCOL 自身 hash 在最终保存后计算，不写回自身；freeze receipt 记录全部材料 hash。

### 6.4 T30 教训（必须带进来）

1. **marker bytes**：函数 probe 的 marker 用 `bytes` 做 `startswith`/切分，不要用 `str.startswith(bytes)`（T30 首次评分 exit 2 的原因）；`verify.py --self-check` 必须在纯 Python 下 PASS。
2. **不把配置上限当实际用量**：T30 `budget_ok` 恒 true 是因为 usage 只填了配置上限；V2 用 `tokens.status="NOT_ENFORCED"`、`budget_ok=null`。
3. **transcript 是 raw export**：不强行 `json.loads`；manifest 记 `transcript_format:"raw-export"` 与 SHA。
4. **实际顺序/并发如实披露**：抽签顺序是计划顺序；若实际并发/启动顺序不同，报告写实际，不写“顺序受控”。
5. **hidden 不进沙箱**：每个 case 工作目录只放学生程序与该 case 的一个 CSV；oracle/其它 case 不进入。
6. **不改学生原件**：函数 probe append 到隔离副本；原始提交字节保留。
7. **候选 SHA 守卫**：`dist/lfz.exe` 变化即停止；wrapper/verify 都拒绝错 SHA。
8. **dry-run 不记成绩**：评分前用已知好/坏样例做 dry-run，但 dry-run 目录/结果不写入 measured manifest。

## 7. 预算与顺序

- 每会话预算：**20 分钟 wall、30 agent steps、32k 总 token（生成上限 6k）、12 次工具调用、6 次产品 `check`/`run`**。
- 可强制：wrapper 强制 6 次产品调用 + 1200 s wall，并写 `ledger.json`/`events/`；宿主/agent 配置计 30 steps。
- 不可强制：**token 预算在当前环境不能硬性拦截**；只能从 transcript 事后读取（若可得），否则记 `NOT_OBSERVED`；不得写“预算 PASS”。
- 顺序：派发前用一次不可回溯公平硬币定序，先写下随机数来源/生成命令/封存时间：
  - `bit=0`：`A-OLD → B-NEW → B-OLD → A-NEW`
  - `bit=1`：`A-NEW → B-OLD → B-NEW → A-OLD`
  - 前/后半各含旧/新，A/B 条件次序相反；记录 seed/bit/最终序列。若实际并发或启动顺序与抽签不同，如实披露，不宣称顺序受控。
- 首次失败不补位、不替换学生；不因结果改题/改 oracle/补提示。

## 8. 时间窗与并发

- 本对照只跑 4 个学生会话 + 评分；不需要编译/构建/性能计时。wrapper 每次产品调用只跑一个短 LFZ 程序，CPU 轻。
- **必须在 R304 性能窗口开始前完成**，且不得与 perf 正式窗口/构建同时进行。派发前由 team-lead 确认：当前无 R304/性能窗口在跑、无构建任务；若有，等待。
- 默认**顺序**执行 4 个会话（抽签顺序），降低 wall 预算互相干扰；若 team-lead 为省时间要求并发，允许并发但记录实际开始/结束与顺序，不做“顺序受控”声明。
- 评分在所有会话提交后单独进行，不与性能窗口重叠；评分工作目录在 `Temp/V2-agent-eval/work/`，结束后可删。

## 9. 结论表述（预注册）

唯一允许的总标题：**“对照执行完毕，结果如实报告”**。

| 观察到的情况 | 允许写 | 不允许写 |
|---|---|---|
| 4/4 全对、OLD 2/2 与 NEW 2/2 持平 | “两条件均全对；未观察到 V2 指南的防错优势；N=4 个案，不能推断普遍收益” | “V2 没有价值”“V2 有害” |
| NEW 2/2、OLD 1/2 | “NEW 在 N=4 个案中多通过 1 例；样本太小，不能推断统计显著/因果/普遍提升” | “V2 提升 Agent 开发效率 X%” |
| OLD 2/2、NEW 1/2 或更差 | “NEW 未表现更好；如实报告，不调题/不补提示追收益” | 隐藏/淡化 NEW 失败、重跑换学生 |
| 首跑差异但终稿都过 | 分别报告 `first_run` 与 `functional`；不把首跑当唯一结论 | 用首跑替代终稿功能结论 |

报告必须逐会话列出：首稿/终稿 SHA、首跑结果、隐藏 functional、`field_misuse` 细分、产品调用/wall、token 可观测性、debug 迭代；附 manifest/freeze receipt/transcript/ledger 路径与 SHA。最终由 verifier 独立复核；本报告不代替验收。

## 10. 与 T30 协议的差异点

| # | T30 | V2（本计划） | 原因 |
|---|---|---|---|
| 1 | 两组看**同一份**完整 SKILL + 同一 addendum | OLD 看 v1.4.0 SKILL 快照；NEW 看当前 V2 SKILL + V2 addendum | 干预本身就是“指南版本”；必须分离可见材料 |
| 2 | 候选 `Temp/T30/functional-candidate-02/lfz.exe` SHA `E7C2CD40…A8194` | `dist/lfz.exe` SHA `7088DB02…FBD39`（v2.0.0 发布物） | V2 已发布，使用发布二进制；不再依赖已清理的 Temp |
| 3 | CSV 汇总 + 记录解构/字段校验 | 状态机 + `enum`/`switch`/命名实参 + 非法迁移 | 让 V2 特性成为任务核心；同时保留 OLD 可手写等价实现 |
| 4 | 42 条 hidden（21/任务；10 CSV+11 函数） | 22–24 条（12/任务；6 CSV+6 函数；可压缩到 11/任务） | 控制本轮成本；状态机维度较少，用多条合法迁移合并到 CSV-3 提高覆盖密度 |
| 5 | `budget_ok` 由 usage 计算，T30 审计发现恒 true | `tokens.status=NOT_ENFORCED`、`budget_ok=null`；product/wall 单独 ok | 不把不可强制的 token 预算写成 PASS |
| 6 | 无 `;;`/`;` 冲突（T30 时代） | OLD 指南仍教 `;;`，V2 解释器已删除；共享 TASKS 说明消除语法陷阱 | 防止旧指南语法过期主导比较 |
| 7 | 函数 probe 主要注入 rows | `next*` 注入标量 `(state,event,strict)`；CSV 走 `summarize*` | 状态机纯函数可单独测；CSV 测字段/汇总 |
| 8 | 指南长度接近（同版） | NEW 115,414 B vs OLD 93,310 B，且 NEW 含发布后路径/版本刷新 | 披露“指南更长/更新”是混杂因素，不归因于 V2 三项 |
| 9 | 学生 agent 权限指向 `Temp/T30-agent-eval` 与共享 SKILL | 每条件独立 guide 目录 + 独立沙箱；复用 agent 名称但权限重写 | 避免 OLD 学生误读 NEW SKILL |
| 10 | T30 脚本/材料可直接参考 | V2 的 wrapper/verify/oracle 全部新建；T30 文件只读 | 候选/语法/任务均不同，不能复用旧 SHA/旧 oracle |

## 11. 风险与缓解

| 风险 | 缓解 |
|---|---|
| OLD 组按旧指南写 `;;` 导致语法失败 | 共享 TASKS 的“运行环境与输出契约”明确 `;;` 已删除、用 `print`；不泄露 `; … ;` |
| NEW 指南更长、含非 V2 更新，造成混杂 | 报告披露；不把差异全部归因于 V2 三项；必要时在结果中单列“指南长度/新鲜度”限制 |
| N=4、模型随机性 | 同模型/同预算/同题；只报个案；不做显著性/因果；不因一次结果调题 |
| 隐藏用例被学生看到 | `hidden-v2/` 不进沙箱；agent 权限禁止；wrapper/verify 只在隔离目录复制单 case |
| 函数 probe 与真实 CLI 签名不符 | 建 oracle 前先用 `dist/lfz.exe` 的 `check/run` 验证 `attempt(() => f(...))` 与命名/位置调用；不通过则先改协议，四会话派发前统一冻结 |
| `dist/lfz.exe` 被替换 | wrapper/verify 校验 SHA；变化即停止并重冻全部材料 |
| 学生绕过 wrapper 直接跑候选 | agent 权限 + 宿主审计；报告披露 wrapper 不是 OS 沙箱 |
| 调试输出污染 JSON（`;;`/`; … ;`/`print`） | TASKS 明确最终 stdout 恰一行；addendum 把“关闭/删除调试范围”列为高频坑；CSV 拒绝 case 要求 stdout 空 |
| 与 R304/性能窗口冲突 | 派发前 team-lead 确认窗口未开始；默认顺序执行；评分不与性能窗口重叠 |
| 评分器自身 bug | `--self-check` + dry-run 已知好/坏样例；marker 用 bytes；失败保留原件不重跑学生 |

## 12. 下一轮执行清单（本轮不做）

1. team-lead 审阅并批准本 PLAN、`TASKS-v2.md`、`GUIDE-ADDENDUM-v2.md`。
2. 建 `guides/OLD/SKILL.md`（从 `v1.4.0` 精确取字节）与 `guides/NEW/SKILL.md`（当前 V2 精确复制），核 SHA；建 `PROTOCOL-v2.md`/`DISPATCH-v2.md`。
3. 建 `hidden-v2/`：`oracle.py`、隐藏 CSV、`HIDDEN.sha256`、`README.md`；`oracle.py --self-check` 纯 Python PASS（不运行 LFZ 也可先做静态自检）。
4. 建 V2 `student_wrapper.py`/`verify.py`/`prepare_eval.py`；`py_compile`、`--self-check`、已知好/坏样例 dry-run；不把 dry-run 记成绩。
5. 更新/复制四个 `t30-student-*` agent 权限到 V2 沙箱与分条件指南；建四个沙箱与公开 CSV。
6. lead 执行 `prepare_eval.py` 写 freeze receipt；掷币定序并记录 seed/bit；冻结全部材料。
7. 按抽签顺序派 4 个独立 `deepseek/deepseek-flash` 学生会话；wrapper 自动封存首稿、记 ledger/events；导出 raw transcript。
8. 全部提交后运行 `verify.py` 评分；写 `docs/reports/V2-agent-eval-results.md`；交 verifier 独立复核；更新 STATUS/JOURNAL 与需求矩阵（R-417 对应条目）。

## 13. 本轮产出与边界

本轮只写：

- `docs/validation/v2-agent-eval/PLAN.md`（本文件）
- `docs/validation/v2-agent-eval/TASKS-v2.md`
- `docs/validation/v2-agent-eval/GUIDE-ADDENDUM-v2.md`

本轮**不**创建：`hidden-v2/`、`verify.py`、`student_wrapper.py`、`prepare_eval.py`、`DISPATCH-v2.md`、`PROTOCOL-v2.md`、`freeze-receipt`、`manifest`、任何学生沙箱/成绩。**不**运行 LFZ/学生/构建/计时；**不**修改 `docs/validation/t30-agent-eval/`；**不**提交/委派。
