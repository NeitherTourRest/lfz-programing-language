# T30 Agent 对照评分接口与隐藏 oracle（准备态，未运行）

> 2026-12-03 后续：四会话已实际提交并完成评分，真实结果见 `docs/reports/T30-agent-eval-results.md`；本文件保留接口/schema/派发前快照，不再代表当前运行状态。

- 日期：2026-12-03
- 作者：ai-dx-engineer
- 状态：**接口与隐藏 oracle 已创建；未派学生、未运行 LFZ、未计时/构建、未生成成绩或空 PASS。**
- 候选：`Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`。

## 1. 文件与准备快照

| 文件 | 作用 | 字节 | SHA-256 |
|---|---|---:|---|
| `docs/validation/t30-agent-eval/hidden/oracle.py` | A/B 确定性 Python oracle 与 42 个隐藏 case | 10,828 | `B3E46ACD8D6746D9F384D3CD43CCDDE2CD32CDE62532689D8D2D7797A8D18F17` |
| `docs/validation/t30-agent-eval/hidden/HIDDEN.sha256` | hidden 目录除自身外 22 个文件的 SHA 快照 | 1,770 | `BB29C3F5B2E000665B5E2BD00601F9680E08E032981A8E1E30B6BF2FD6F14820` |
| `docs/validation/t30-agent-eval/verify.py` | 评分接口（实际评分版本；冻结回执版本为 25,557 B `BAA924F2…`） | 25,649 | `B6564A4CAA8E1BF90992AE869B4E23FA7B451AE9601D42CC99CD60C4AFB085F4` |
| `docs/validation/t30-agent-eval/student_wrapper.py` | 学生唯一入口（封存/产品预算/ledger） | 15,944 | `2CF8BF6A65745E05D003D5A5E681A14533FB1DC066730AF56FE4C3CE6553F02B` |
| `docs/validation/t30-agent-eval/prepare_eval.py` | 冻结回执工具（lead-only） | 5,882 | `B405FBF62CEA6B5EAEB73A1B4173E7E85A241E3988C43F245287C04B5A78DB6F` |
| `.opencode/skills/lfz-programming/SKILL.md` | 学生共用完整指南 | 93,310 | `6AB24E3A5D049C752E389A8B96EDC09F7663F58D788ECDDA9D7E4A75C19064CB` |
| `docs/validation/t30-agent-eval/T30-GUIDE-ADDENDUM.md` | 学生共用增量 | 3,307 | `8CD813548724697B5BC4CC98C1BAE4680A49601033EDDE0124F078F89CD357C4` |
| `docs/validation/t30-agent-eval/TASKS.md` | 题面 | 4,149 | `A2D21B349B8BEAB32D5DE4D6BBF067D16C17DDF668ACDB87BBAEAD4AFC5C8E4D` |
| `docs/validation/t30-agent-eval/DISPATCH.md` | 四份提示 | 12,364 | `23ADFDEFC115EB07855948E7D303B31E9528139DDE05E5873DBF9E0AE9C47BFF` |
| `docs/validation/t30-agent-eval/PROTOCOL.md` | 协议 | 12,065 | `CAACBD518D67373B9E67D9201E929E4F92343195611071A35CAD46B7603EFAF7` |

> 以上是**准备快照**，不是正式冻结回执。派发前由 team-lead 复核；任何字节变化都要重新核对并冻结全部四题材料。后续实际评分使用 `verify.py` 25,649 B `B6564A4C…`（冻结回执为 25,557 B `BAA924F2…`；差异仅 marker bytes 修复，见 `T30-agent-eval-results.md` §4）。

## 2. 隐藏 oracle 与 case

- 位置：`docs/validation/t30-agent-eval/hidden/`。**不放入** `Temp/T30-agent-eval` 学生沙箱，也不写入 SKILL/TASKS/DISPATCH/增量。
- 42 个 case：20 个 CSV（A/B 各 10）+ 22 个函数层 probe（A/B 各 11）。
- CSV case 覆盖：公开样例、仅标题、额外字段、i64 边界、缺必需字段、非匹配行非法金额、负值/零和、空筛选值、匹配行非法整数、求和溢出。
- 函数层 probe 覆盖：空数组、额外字段、缺字段、筛选/数值字段非 string、row 非 struct、匹配行非法整数、非匹配行非法金额不转换、空筛选值、零/负金额、两个必需字段都缺。
- oracle 规则：逐行要求两个必需字段存在且为 string；仅匹配行解析 i64（trim、可选正负号、禁止小数点/指数/下划线/十六进制）；逐次 checked 求和；任何越界/类型/缺字段按拒绝处理。CSV 值全 string，类型/缺字段探针只能函数层注入。
- 自检（纯 Python，不运行 LFZ）：

```powershell
python -B docs/validation/t30-agent-eval/hidden/oracle.py --self-check
# {"cases":42,"csv_cases":20,"function_cases":22,
#  "hidden_sha256":"bb29c3f5b2e000665b5e2bd00601f9680e08e032981a8e1e30b6bf2fd6f14820",
#  "status":"PASS","tasks":["A","B"]}
```

## 3. `verify.py` 接口

```powershell
python -B docs/validation/t30-agent-eval/verify.py \
  --manifest <有数据的 manifest.json> \
  --binary Temp/T30/functional-candidate-02/lfz.exe
# 可选：--work-root <repo 内目录>  --timeout <秒，默认30>
```

- 先校验：候选文件存在且 SHA 为 `E7C2…CEA8194`；manifest schema；SKILL/增量/题面/提示/协议 hash；hidden oracle 与 `HIDDEN.sha256`/文件 hash；4 个 session 覆盖 A-OLD/A-NEW/B-OLD/B-NEW；每份 first/final 提交与 transcript 的 SHA。
- 再实际运行：在 `Temp/T30-agent-eval-work/` 下**每 case 一个隔离工作目录**，只复制学生程序和该 case 的一个 CSV；用候选 `run solution.lfz -- input.csv`，比较 stdout/stderr/exit。
- 函数层：在学生程序的隔离副本末尾追加 probe 调用（保留原主程序，配公开 CSV）；用随机 marker 解析 `attempt(...)` 的 `ok/value/error.class`；不覆盖学生原件。
- 不使用学生自报的 pass/fail 代替实际运行；manifest 的 `usage`/`events` 只用于记录/次数指标（token/tool/agent steps 为配置上限，`budget_ok` 不是预算合规证据），功能结果来自上述实际运行。
- 退出码：`0` 全部通过；`1` 功能/字段判分失败；`2` manifest/schema/SHA/缺件/候选错误。任何失败都非零，不生成空 PASS。

### 3.1 manifest schema（路径相对 manifest 文件）

```json
{
  "schema_version": 1,
  "candidate": {"path": "...", "sha256": "E7C2...", "bytes": 1209344},
  "materials": {
    "skill_sha256": "...", "addendum_sha256": "...",
    "tasks_sha256": "...", "dispatch_sha256": "...", "protocol_sha256": "..."
  },
  "hidden": {
    "oracle_sha256": "...", "hidden_sha256": "...",
    "files": {"oracle.py": "...", "A_public.csv": "...", "...": "..."}
  },
  "model": "deepseek/deepseek-flash",
  "variant": null,
  "budgets": {"wall_seconds": 1200, "total_tokens": 32000,
               "output_tokens": 6000, "tool_calls": 12, "product_calls": 6},
  "order": ["s1", "s2", "s3", "s4"],
  "sessions": [{
    "id": "s1", "task": "A", "condition": "OLD",
    "first_solution_path": "...", "first_solution_sha256": "...",
    "final_solution_path": "...", "final_solution_sha256": "...",
    "transcript_path": "...", "transcript_sha256": "...",
    "usage": {"wall_seconds": 0, "total_tokens": 0, "output_tokens": 0,
              "tool_calls": 0, "product_calls": 0},
    "events": [{"kind": "run", "version": "final", "argv": ["run", "...", "--", "..."],
                "exit": 0, "stdout_sha256": "...", "stderr_sha256": "..."}]
  }]
}
```

- `hidden.files` 必须与 `hidden/HIDDEN.sha256` 的条目集合一致；`hidden_sha256` 是 `HIDDEN.sha256` 自身的 SHA。
- `sessions` 必须 4 条且非空 events；`usage.product_calls` 必须等于 check/run events 数；budgets 必须为固定值。
- `30 agent steps` 由宿主/agent 配置计数，wrapper 不推断；manifest 的 `usage` 中 token/tool/agent_steps 是**配置上限**，`verify.py` 的 `budget_ok` 只比较 `usage <= caps`，当前恒 true；PASS 只代表功能/隐藏评分，不代表预算合规。
- 缺字段、空 sessions、hash 不符、模型不是 `deepseek/deepseek-flash` 均以 exit 2 拒绝。

### 3.2 判分 JSON（摘要）

- `status`、`candidate`、`materials`、`hidden`、`checks`、`sessions`、`aggregate`、`notes`。
- 每 session：`first_run`（首封存稿在公开 CSV 上的实际 run）、`functional`（21 个 task case 的通过/失败与 ID）、`field_misuse`（拒绝 probe 返回 ok=true、拒绝 CSV 返回 exit0/非空 stdout 的计数）、`usage_from_manifest`、`product_calls_from_events`、`debug_iterations_from_events`、`budget_ok`、`status`。
- 首次运行失败只作为指标报告，不单独把最终功能判 FAIL；最终 hidden 功能、SHA/schema/缺件失败才影响总 `status`/退出码。拒绝 case 的函数层接受任意 LFZ 错误类（旧组 `fail` 的 AssertionError 也算拒绝），但记录 `error_class`；拒绝 CSV 要求非零 exit 且 stdout 为空。
- 判分 JSON 不包含隐藏期望值；只包含 case ID、实际输出摘要（失败时）与指标。

### 3.3 隔离与限制

- hidden 不在学生可读的 Temp 沙箱；每个 case 工作目录只放学生程序与该 case 的 CSV；oracle 与其它 case 不进入。
- 函数层 probe 追加在隔离副本末尾，文件名随机；不是 OS 安全沙箱，不能承诺恶意程序无法枚举/猜测文件。
- 本轮只做了 `oracle.py --self-check`、`verify.py --self-check`、`py_compile` 与“缺 manifest → exit 2”接口自测；**没有运行任何学生或 LFZ**。
- R-417 仍需要真实四会话、有数据 manifest、独立评分；本接口就绪不等于验收通过。

## 4. `student_wrapper.py`（学生唯一入口）

```powershell
python -B docs/validation/t30-agent-eval/student_wrapper.py \
  --session A-OLD --dir <学生目录> check solution.lfz
python -B docs/validation/t30-agent-eval/student_wrapper.py \
  --session A-OLD --dir <学生目录> run solution.lfz -- orders.csv
```

- 首次 check/run 前把当前 `solution.lfz` 逐字节复制到 `<学生目录>/sealed/first.lfz`，记录 SHA/时间；已存在则复用，不覆盖。首次 product check 与首次 run 均运行封存副本；之后运行当前 `solution.lfz`。
- 固定候选02、cwd=学生目录；不读 hidden、不改学生源码；原始 stdout/stderr/exit/耗时写 `events/NNNN.stdout.bin`/`stderr.bin`，`ledger.json` 记事件。
- 强制 6 次产品 check/run（拒绝事件不计）、1200s wall（从首次 wrapper 调用起）；超限拒绝并记录。30 agent steps 由宿主/agent 配置计数，wrapper 不推断。
- 拒绝：候选路径/`lfz.exe` token、非 `solution.lfz`、`--dir` 越界或包含/位于 hidden、输入绝对路径/`..`/越出学生目录；全部写 reject 事件。
- wrapper 不是 OS 安全沙箱；直接绕过 wrapper 执行候选属协议违规，由宿主进程审计。
- 已做纯 Python 自测：坏路径/`..`/直接候选 token/会话不匹配/预算超限/wall 超限均拒绝并写 ledger；seal 首次复制、二次不覆盖，均未运行 LFZ。
- lead 组装评分 manifest 时：`first_solution_path=sealed/first.lfz`、`first_solution_sha256=ledger.sealed.sha256`、`final_solution_path=solution.lfz`、最后的 solution hash 取 ledger 事件；`events` 可直接映射 ledger.events；transcript/token/tool 用量由会话原始记录补。

## 5. `prepare_eval.py`（lead-only 冻结回执）

```powershell
python -B docs/validation/t30-agent-eval/prepare_eval.py \
  --out docs/validation/t30-agent-eval/freeze-receipt.json
# 可选（lead 掷币后）：--seed <text> --order '["s1","s2","s3","s4"]'
```

- 写 `status: PREPARED_NOT_FROZEN` 回执：候选/SKILL/增量/TASKS/DISPATCH/PROTOCOL/hidden oracle/HIDDEN/verify/wrapper hash，模型 `deepseek/deepseek-flash`，budgets（含 30 agent steps），seed/order 默认 null + `NOT_DRAWN`。
- 不生成 scoring manifest、不生成 PASS、不运行学生/LFZ。**本轮未执行该工具**（只 `--help`/py_compile）。

## 6. 派发前未运行状态（历史；后续已运行）

- 未创建学生会话、未生成 `manifest.json`、未生成成绩/空 PASS。
- 未运行候选 LFZ、未测性能、未构建；`oracle.py/verify.py --self-check` 只解析 hidden CSV/计算期望，wrapper 只测试拒绝与纯 Python 封存。
- PROTOCOL/DISPATCH 已引用 `hidden/`、`verify.py`、`student_wrapper.py`；正式派发前由 lead 复核快照、执行 `prepare_eval.py`、创建随机顺序回执并运行评分。
