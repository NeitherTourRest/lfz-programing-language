# V2 首轮 Agent 对照协议（准备态；未冻结、未派学生）

> 状态：**PREPARED_NOT_RUN**。本文与 `PLAN.md` 一致，供 team-lead 审阅与后续冻结；当前未掷币、未写 freeze receipt、未派学生、未生成 manifest/成绩/PASS。
> 依据：`docs/spec/syntax.md` §31–§33、`docs/spec/semantics.md` §31–§33、`docs/spec/V2-contract.md`；`TASKS-v2.md`/`GUIDE-ADDENDUM-v2.md`。只比较**同一任务**中 OLD/NEW 两组指南的编程结果，不拿 V2 成绩与 T30/v1 跨轮比较；N=4（2 任务 × 2 条件），只报告个案，不做统计显著性或因果/普遍提升论断。若 4/4 全对、两组持平或新组更差，原样报告；结论只写“**对照执行完毕，结果如实报告**”。

## 1. 材料快照（准备态；冻结前由 lead 复核）

| 材料 | 路径 | 字节 | SHA-256 |
|---|---|---:|---|
| 候选 | `dist/lfz.exe`（`lfz 2.0.0`） | 1,488,384 | `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39` |
| OLD 指南 | `docs/validation/v2-agent-eval/guides/OLD/SKILL.md` | 93,310 | `6AB24E3A5D049C752E389A8B96EDC09F7663F58D788ECDDA9D7E4A75C19064CB` |
| NEW 指南 | `docs/validation/v2-agent-eval/guides/NEW/SKILL.md` | 115,414 | `53234CB7A5E4A7F91D9A023D2308C282B9CF279B3F83F27B9638897D3BAF6F4F` |
| 共用题面 | `docs/validation/v2-agent-eval/TASKS-v2.md` | 7,891 | `80B6996573884163B54D24825E3CA04DF92C4FA86C0886566B65FD9AA0581C38` |
| NEW 增量 | `docs/validation/v2-agent-eval/GUIDE-ADDENDUM-v2.md` | 以冻结回执为准 | 以冻结回执为准 |
| 四份提示 | `docs/validation/v2-agent-eval/DISPATCH-v2.md` | 以冻结回执为准 | 以冻结回执为准 |
| 隐藏 oracle | `docs/validation/v2-agent-eval/hidden-v2/oracle.py` | 以冻结回执为准 | 以冻结回执为准 |
| 隐藏快照 | `docs/validation/v2-agent-eval/hidden-v2/HIDDEN.sha256` | 以冻结回执为准 | 以冻结回执为准 |
| 评分接口 | `docs/validation/v2-agent-eval/verify.py` | 以冻结回执为准 | 以冻结回执为准 |
| 学生 wrapper | `docs/validation/v2-agent-eval/student_wrapper.py` | 以冻结回执为准 | 以冻结回执为准 |
| 冻结回执工具 | `docs/validation/v2-agent-eval/prepare_eval.py` | 以冻结回执为准 | 以冻结回执为准 |

- 上表只是**准备快照**；正式派发前由 team-lead 复核并重新计算（PROTOCOL 自身 hash 在最终保存后计算，不写回自身）。任何字节变化都必须重新核对并冻结全部材料。
- OLD 快照必须来自 `v1.4.0` tag 的 `SKILL.md` 原始字节；NEW 快照必须是当前 V2 `SKILL.md` 原始字节。若 `dist/lfz.exe` SHA 变化，停止派发。

## 2. 前置 GO 与冻结回执（team-lead 执行；当前只准备）

1. 候选 `dist/lfz.exe` 已核 SHA `7088DB02…FBD39`，1,488,384 B；wrapper/verify 都校验该 SHA，变化即拒绝。
2. 记录本包全部材料 hash；复制只读快照到四个会话同等可见路径。OLD/NEW 指南分条件可见；`TASKS-v2.md` 两组同一份；`GUIDE-ADDENDUM-v2.md` 仅 NEW 组。若文件字节变化，重新冻结全部材料后再派发，否则停止。
3. 隐藏 oracle/CSV/HIDDEN.sha256 已定稿到学生不可见的 `hidden-v2/`，覆盖 24 个 case（12 CSV + 12 函数 probe；A/B 各 12）。`oracle.py --self-check` 必须纯 Python PASS。**不要把 hidden cases、标准实现、源码发给学生**。
4. 用一次不可回溯公平硬币确定顺序：掷币前写下随机数来源/生成命令和封存时间；`bit=0`：`A-OLD → B-NEW → B-OLD → A-NEW`；`bit=1`：`A-NEW → B-OLD → B-NEW → A-OLD`。A、B 条件次序相反，前半/后半各含新旧。将原始 seed/bit 和最终序列与题包 hash 记入回执；**当前没有生成随机数或分组回执**。四个全新独立学生会话统一 `deepseek/deepseek-flash`，无上下文串味、无另模型、无额外升级。首次失败不补位、不替换学生。
5. 每会话从对应 DISPATCH 六要素块独立发送：本条件指南（+NEW addendum）、共用 TASKS、同类公开 CSV；唯一不同为 OLD/NEW 中“指南版本 + 指定实现手段”。题面、可见材料及访问权限固定，20 分钟 wall、30 agent steps、32k 总 token（输出上限 6k）、12 次工具调用、6 次 LFZ 产品调用（check/run 共计）。学生只能执行 `student_wrapper.py`：
   ```powershell
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session <A-OLD|A-NEW|B-OLD|B-NEW> --dir <学生目录> check solution.lfz
   python -B docs/validation/v2-agent-eval/student_wrapper.py --session <A-OLD|A-NEW|B-OLD|B-NEW> --dir <学生目录> run solution.lfz -- input.csv
   ```
   wrapper 固定 `dist/lfz.exe`/cwd，首次调用自动封存 `sealed/first.lfz`，记录 `ledger.json`/`events/`，强制 6 次产品调用与 1200 s wall；拒绝候选路径、非 `solution.lfz`、绝对/`..`/越界输入并记录到 `rejects`。30 agent steps 由宿主/agent 配置计数；wrapper 不推断。32k/6k token 上限当前工具不可强制，只能记录/事后核验。不得宣称完全受控、统计显著或因果提升。每个学生仅可读本条件指南、`TASKS-v2.md`、自己专属目录和公开 fixture（NEW 另加 addendum）；拒绝读取 `src/`、`tests/`、`docs/spec/`、`hidden-v2/`、其它学生目录，禁止通过源码搜索绕过。直接绕过 wrapper 执行候选属协议违规，由宿主进程审计，wrapper 本身不能拦截。禁止编译、安装工具、联网或修改指南/题包。学生模型固定 `deepseek/deepseek-flash`；不得更换或升级。

**强制边界**：`student_wrapper.py` 强制 6 次产品调用与 1200 s wall，并写 ledger/events；30 agent steps 由宿主/agent 配置计数；32k/6k token 上限当前工具不可强制。因此不得宣称完全受控、统计显著或因果提升；不跨模型比较历史成绩。直接绕过 wrapper 执行候选由宿主审计，wrapper 不能拦截。

## 3. 不可回写首稿与观察指标

学生第一次写出 `solution.lfz` **必须先由 wrapper 逐字节复制、SHA-256 封存**，再允许任何 check/run；未封存先试跑则标协议失败，保全聊天和工具原始记录，不算有效首稿。wrapper 对封存稿执行首次 run（check 可先跑但不得修改源码直至 run）；保存命令 argv/cwd、候选 hash、源码 hash、退出码、stdout/stderr 原始字节、开始/结束时间和耗时；第一次失败也不得消失。之后可修复，所有版本/差分与每次 check/run 同样记录；6 次限额用尽即停止。未实际发生的调用不可计作成功/失败次数，runner 自己做的隐藏验证与学生调试次数分开。

- **首次运行率**：首稿首次产品 `run` 同一公开输入 `exit=0` 且 stdout 精确等于规定 UTF-8 JSON+LF，stderr 空；四会话逐例报告，再列 old/new 各 0..2，不把 `check` exit0 当运行成功。未有可执行首 run/被协议挡住则记“未测”，不充当 0。
- **功能正确性**：冻结首稿和最终稿分别以完全相同的公开/隐藏输入验证（正确 stdout/exit/stderr）；程序实际有指定函数与 CSV 主程序；非法 state、未知事件、非法迁移、缺字段、错类型、非 struct 的函数层输入须拒绝，不能静默成功。报告每探针结果及原始日志；任一无定义的错误类差异单独记录（`fail` 的 AssertionError 是允许拒绝，不误计为已实现相同诊断）。
- **状态/字段误用**：先静态记录错状态名、错事件名、漏字段、把 string 当其它类型、忘了 `strict` 的 true/false 语义、非法迁移被静默放过等；再以对应隐藏功能/CSV 探针实证确认并定位源码行。按“每会话存在 ≥1 可复现状态/字段误用”二元与具体缺陷个数分别报，不把普通循环/格式语法错算状态误用；若静态怀疑无法复现标“待核”，不擅判。`verify.py` 的 `field_misuse` 保留 T30 键名，细分 `state_transition`/`field_validation`/`csv_rejections`/`function_rejections`。
- **调试次数/定位**：首稿后源文件变更次数、学生实际 LFZ check/run 各次数、首次错误到准确定位的工具回合数；记首个失败的类/message、源行列、学生定位是否命中实际根因、修复前后源码片段及结果。记录总 token/wall/工具用量和超限/异常；超限即协议异常，不剪裁原始会话。

## 4. 评分接口（`student_wrapper.py`/`verify.py` 已实现；本轮不运行学生/评分）

- `student_wrapper.py`：学生唯一入口；首次调用自动封存 `sealed/first.lfz`，固定 `dist/lfz.exe`/cwd，写 `ledger.json` 与 `events/` 原始流，强制 6 次产品调用与 1200 s wall；拒绝候选路径、非 `solution.lfz`、绝对/`..`/越界输入，拒绝事件写在 `rejects` 单列。它不读 hidden，不修改学生源码，不是 OS 安全沙箱。
- `prepare_eval.py --out <receipt>`：lead-only 冻结回执；记录候选/OLD/NEW 指南/题包/协议/hidden/verify/wrapper hash、模型、budgets、seed/order 占位；不生成 scoring manifest/PASS。当前不执行。
- `verify.py --manifest <实际有数据的 manifest.json> --binary dist/lfz.exe`：只读重核候选/材料/hidden/顺序/预算/原始提交版本 hash，公共正常+函数层隐藏正负 oracle；逐会话输出 `first_run`/`functional`/`field_misuse`/`budget` 的 JSON/文字，异常时非零退出。函数层在学生的**隔离副本**后追加 probe 调用，保留原主程序：配同一公开 CSV argv，不覆盖/修补学生原件；普通正常值比 JSON 字节与单 LF，异常经 `attempt(() => 指定函数([合成参数]))` 检查 `ok==false`，不因为旧组自行 `fail` 而放宽“必须拒绝”。若运行签名/捕获约束与真实实现不符，先报告并统一修协议、全部会话**未派发前**再冻；不可单组改 oracle。
- `verify.py --self-check`：纯 Python 校验 24 case 与 hidden hash；`verify.py --dry-run --solution <file> --task <A|B>`：已知好/坏样例 dry-run，输出到 `Temp/V2-agent-eval/dryrun/`，**不写入 measured manifest、不生成成绩**。
- 未来 manifest 至少含 `candidate, materials, hidden, model, budgets, order, sessions[4]`；每 session 含 `condition/task/guide`、会话原始转录 hash、首稿/终稿源码 hash、所有 check/run 原始事件及隐藏验证事件；`events` 只含 accepted 产品调用，`rejects` 单列。**本次不创建空 `manifest.json`，不伪造会话/计数或 PASS**。
- 预算口径：`budget.product_calls`/`wall_seconds`/`agent_steps` 可观测；`tokens.status="NOT_ENFORCED"`，`budget_ok=null`（可观测约束通过但 token 未强制），**不得把 token 预算写成 PASS**。

## 5. 顺序、时间窗与结论

- 默认按抽签顺序**顺序**执行 4 个会话；若 team-lead 要求并发，记录实际开始/结束与顺序，不做“顺序受控”声明。
- 本对照只跑 4 个学生会话 + 评分；**必须在 R304 性能窗口开始前完成**，不与 perf 正式窗口/构建同时进行；评分不与性能窗口重叠。
- 结论只允许“**对照执行完毕，结果如实报告**”；N=4 个案，不做统计显著/因果/普遍提升；不调题、不补提示追收益。报告逐会话列首稿/终稿 SHA、首跑、隐藏 functional、`field_misuse` 细分、产品调用/wall、token 可观测性、debug 迭代；附 manifest/freeze receipt/transcript/ledger 路径与 SHA。最终由 verifier 独立复核；本报告不代替验收。

## 6. 与 T30 的协议差异（摘要）

1. 两组指南分离（T30 同一份 SKILL）；OLD 用 v1.4.0 快照，NEW 用当前 V2 + addendum。
2. 候选用 V2 发布物 `dist/lfz.exe`（T30 用 `Temp/...candidate-02`）。
3. 任务为状态机 + `enum`/`switch`/命名实参 + 非法迁移（T30 为 CSV 汇总/记录解构）。
4. 隐藏套件 24 条（12/任务；6 CSV + 6 函数 probe），T30 为 42 条（21/任务）。
5. `budget_ok` 不再恒 true：token `NOT_ENFORCED`，`null` 表示可观测约束通过；T30 审计 D4 的缺陷不再重复。
6. 共享 TASKS 明确旧 `;;` 在 V2 已删除、最终不得有调试输出；NEW 的 `; … ;` 只写 addendum，不向 OLD 泄露。
7. `verify.py` marker 用 bytes；`--self-check` 纯 Python；dry-run 不记成绩；transcript 按 raw export 记录，不强行 JSON 解析。

## 7. 边界

当前只建材料；**不冻结、不掷币、不写 freeze receipt、不派学生、不生成 manifest/成绩/PASS**。`docs/validation/t30-agent-eval/` 只读；不改 `src/tests/spec/app`；不提交/不委派。`dist/lfz.exe` SHA 变化即停止并报告。
