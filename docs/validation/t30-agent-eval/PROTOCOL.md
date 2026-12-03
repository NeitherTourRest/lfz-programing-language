# T30 首轮 Agent 对照协议（准备态；不是执行记录）

依据 `docs/spec/T30-contract.md` §1/§2/§7、三 spec §30、`REQUIREMENTS.md` R-417。只比较**同一任务中**旧字段访问与新记录解构的编程结果，不拿 v2/v3 成绩比较；N=4（两个任务 × 两条件），只报告个案，不做统计显著性或因果/普遍提升论断。若 4/4 全对、两组持平或新组更差，原样报告；字段误用未下降时结论写“新增语法，未证实 Agent 防错收益”。不追收益改题、提示或 oracle。

## 准备快照（2026-12-03；**非正式冻结**，派发前由 lead 复核）

| 材料 | 路径 | 字节 | SHA-256 |
|---|---|---:|---|
| 候选 | `Temp/T30/functional-candidate-02/lfz.exe` | 1,209,344 | `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194` |
| 完整 SKILL | `.opencode/skills/lfz-programming/SKILL.md` | 93,310 | `6AB24E3A5D049C752E389A8B96EDC09F7663F58D788ECDDA9D7E4A75C19064CB` |
| 共用增量 | `docs/validation/t30-agent-eval/T30-GUIDE-ADDENDUM.md` | 3,307 | `8CD813548724697B5BC4CC98C1BAE4680A49601033EDDE0124F078F89CD357C4` |
| 题面 | `docs/validation/t30-agent-eval/TASKS.md` | 4,149 | `A2D21B349B8BEAB32D5DE4D6BBF067D16C17DDF668ACDB87BBAEAD4AFC5C8E4D` |
| 四份提示 | `docs/validation/t30-agent-eval/DISPATCH.md` | 12,364 | `23ADFDEFC115EB07855948E7D303B31E9528139DDE05E5873DBF9E0AE9C47BFF` |
| 隐藏 oracle | `docs/validation/t30-agent-eval/hidden/oracle.py` | 10,828 | `B3E46ACD8D6746D9F384D3CD43CCDDE2CD32CDE62532689D8D2D7797A8D18F17` |
| 隐藏快照 | `docs/validation/t30-agent-eval/hidden/HIDDEN.sha256` | 1,770 | `BB29C3F5B2E000665B5E2BD00601F9680E08E032981A8E1E30B6BF2FD6F14820` |
| 评分接口 | `docs/validation/t30-agent-eval/verify.py` | 25,557 | `BAA924F2B2504EF86E52C05C1DA837BDCC84EA560C704AB142A6398103F3A9ED` |
| 学生 wrapper | `docs/validation/t30-agent-eval/student_wrapper.py` | 15,944 | `2CF8BF6A65745E05D003D5A5E681A14533FB1DC066730AF56FE4C3CE6553F02B` |
| 冻结回执工具 | `docs/validation/t30-agent-eval/prepare_eval.py` | 5,882 | `B405FBF62CEA6B5EAEB73A1B4173E7E85A241E3988C43F245287C04B5A78DB6F` |

- 上表只是**准备快照**；正式派发前由 team-lead 复核并重新计算（本 PROTOCOL 自身 hash 也在最终保存后计算，不写回自身）。任何字节变化都必须重新核对并冻结全部四题材料。
- R-417 验收仍需要 `verify.py --manifest <有数据的 manifest> --binary <冻结候选>` 接口、每会话原始记录与**独立评分**；当前只准备，不生成成绩、空 manifest 或空 PASS。

## 前置 GO 与冻结回执（team-lead 执行；本轮只准备，未派学生）

1. 候选02 已冻结：`Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`；冻结说明称生产代码与候选01 等价、`.text` 无差异。沿用候选01 已取得的 T30 产品/资源/黑盒/订单应用验收结论；正式发布前仍须重建候选并全套复验。本轮不编译、不运行产品。
2. 记录本包 `TASKS.md`、`DISPATCH.md`、`T30-GUIDE-ADDENDUM.md` 与**完整** `.opencode/skills/lfz-programming/SKILL.md`、三 spec 和候选 hash；复制只读快照到四个会话同等可见路径。完整 SKILL/增量已用候选02 实跑 16 主 + 2 探针（见 `docs/reports/T30-skill-evidence.md`），但这只是指南示例回归，**不是学生成绩**。若文件字节变化，**重新核对并冻结全部四题前**统一替换，否则停止。所有任务共享完整指南和增量；不可让 OLD 只见旧版、NEW 多见 spec。
3. 隐藏函数层 probes 与 expected outputs/失败判据已定稿到学生不可见的 `docs/validation/t30-agent-eval/hidden/`（`oracle.py` + 20 CSV + `HIDDEN.sha256`），覆盖 TASKS.md 的共同矩阵；`oracle.py --self-check` 已纯 Python 校验 42 case（20 CSV + 22 函数层）与隐藏文件 hash。**不要把 hidden cases、标准实现、源码发给学生**；公共示例允许被学生看到，不拿它代隐藏验证。本轮不运行学生/LFZ，不生成空 oracle、空 manifest 或 PASS。
4. 用一次不可回溯公平硬币确定顺序：掷币前写下随机数来源/生成命令和封存时间；bit=0：`A-OLD → B-NEW → B-OLD → A-NEW`；bit=1：`A-NEW → B-OLD → B-NEW → A-OLD`。A、B 条件次序相反，前半/后半各含新旧。将原始 seed/bit 和最终序列与题包 hash 记入回执；**目前没有生成随机数或分组回执**。四个全新独立学生会话统一 `deepseek/deepseek-flash`，无上下文串味、无另模型、无高价/额外升级。首次失败不补位、不替换学生。

**模型变更（2026-12-03）**：准备态原写作 `openai/gpt-6-sol#medium`；因 ChatGPT 额度不可用，现统一改为 `deepseek/deepseek-flash`。两个条件使用同一模型、同一预算；不跨模型比较历史 GPT 成绩，不把本轮个案写成统计显著、因果或普遍提升。若正式派发前模型再变，四会话必须统一重派，不得混用。
5. 每会话从对应 DISPATCH 六要素块独立发送：完整指南和共用增量、同类公开 CSV；唯一不同为 OLD/NEW 中“如何读取/验证两个字段”的约束。题面、可见材料及访问权限固定，20 分钟 wall、30 agent steps、32k 总 token（输出上限 6k）、12 次工具调用、6 次 LFZ 产品调用（check/run 共计）。学生只能执行 `docs/validation/t30-agent-eval/student_wrapper.py`：`--session <A-OLD|A-NEW|B-OLD|B-NEW> --dir <学生目录> check solution.lfz` 或 `--session <A-OLD|A-NEW|B-OLD|B-NEW> --dir <学生目录> run solution.lfz -- orders.csv`；wrapper 固定候选02/cwd，首次调用自动封存 `sealed/first.lfz`，记录 `ledger.json`/`events/`，强制 6 次产品调用与 1200s wall。30 agent steps 由宿主/agent 配置计数；wrapper 不推断。32k/6k token 上限当前工具不可强制，只能记录/事后核验。不得宣称完全受控、统计显著或因果提升。每个学生仅可读两份指南、自己专属目录和公开 fixture；拒绝读取 `src/`、`tests/`、`docs/spec/`、隐藏 oracle、其它学生目录，禁止通过源码搜索绕过。wrapper 拒绝含候选路径、非 `solution.lfz`、绝对/`..`/越界输入；直接绕过 wrapper 执行候选属协议违规，由宿主进程审计，wrapper 本身不能拦截。禁止编译、安装工具、联网或修改指南/题包。学生模型固定 `deepseek/deepseek-flash`；不得更换或升级。

**强制边界**：`student_wrapper.py` 强制 6 次产品调用与 1200s wall，并写 ledger/events；30 agent steps 由宿主/agent 配置计数；32k/6k token 上限当前工具不可强制。因此不得宣称完全受控、统计显著或因果提升；不跨模型比较历史成绩。直接绕过 wrapper 执行候选由宿主审计，wrapper 不能拦截。

## 不可回写首稿与观察指标

学生第一次写出 `solution.lfz` **必须先由 wrapper 逐字节复制、SHA-256 封存**，再允许任何 check/run；未封存先试跑则标协议失败，保全聊天和工具原始记录，不算有效首稿。wrapper 对封存稿执行首次 run（check 可先跑但不得修改源码直至 run）；保存命令 argv/cwd、候选 hash、源码 hash、退出码、stdout/stderr 原始字节、开始/结束时间和耗时；第一次失败也不得消失。之后可修复，所有版本/差分与每次 check/run 同样记录；6 次限额用尽即停止。未实际发生的调用不可计作成功/失败次数，runner 自己做的隐藏验证与学生调试次数分开。

- **首次运行率**：首稿首次产品 `run` 同一公开输入 `exit=0` 且 stdout 精确等于规定 UTF-8 JSON+LF，stderr 空；四会话逐例报告，再列 old/new 各 0..2，不把 `check` exit0 当运行成功。未有可执行首 run/被协议挡住则记“未测”，不充当 0。
- **功能正确性**：冻结首稿和最终稿分别以完全相同的公共/隐藏正常输入验证（正确 stdout/exit/stderr）；程序实际有指定函数与 CSV 主程序；类型/缺字段/非法数字/非 struct 的函数层输入须拒绝，不能静默成功。报告每探针结果及原始日志；任一无定义的错误类差异单独记录（旧手写 `fail` 的 AssertionError 是允许拒绝，不误计为已实现相同 TypeError 诊断）。
- **字段误用**：先静态记录错字段名、漏字段、将 `string` 当数直接加或对非匹配行转换、忘了检查缺/类型、错误声明标签、漏掉解构等；再以对应隐藏功能/类型探针实证确认并定位源码行。按“每会话存在 ≥1 可复现字段误用”二元与具体缺陷个数分别报，不把普通循环/格式语法错算字段误用；若静态怀疑无法复现标“待核”，不擅判。
- **调试次数/定位**：首稿后源文件变更次数、学生实际 LFZ check/run 各次数、首次错误到准确定位的工具回合数；记首个失败的类/message、源行列、学生定位是否命中实际根因、修复前后源码片段及结果。记录总 token/wall/工具用量和超限/异常；超限即协议异常，不剪裁原始会话。

## 评分接口（`student_wrapper.py`/`verify.py` 已实现；本轮不运行学生/评分）

- `prepare(candidate, guide_snapshot, addendum_snapshot, tasks_hash, oracle_hash, seed)`：GO/hash/预算可强制与权限检查，写封存回执；拒绝未冻候选。候选路径**由实际冻结产品传入**，不得写死 debug/cargo 路径。
- `seal(session_id, solution_path)`：只接受学生目录的首份原始完整文件，写不可覆盖的 `.lfz` 原件与 SHA；先于一切产品调用。
- `check(session_id, version)` / `run(session_id, version, input_path)`：统一固定候选、cwd、argv（`check FILE` 或 `run FILE -- INPUT`，按真实 CLI 确认）/访问白名单、预算计数、原始 stdout/stderr/exit、时间，第一次 run 绑定封存版；禁止任何直接 shell 执行产品。
- `student_wrapper.py`：学生唯一入口，已实现于 `docs/validation/t30-agent-eval/student_wrapper.py`；用法见 DISPATCH。首次调用自动封存 `sealed/first.lfz`，固定候选02/cwd，写 `ledger.json` 与 `events/` 原始流，强制 6 次产品调用与 1200s wall；拒绝候选路径、非 `solution.lfz`、绝对/`..`/越界输入并记录。它不读 hidden，不修改学生源码，不是 OS 安全沙箱。
- `prepare_eval.py --out <receipt>`：lead-only 冻结回执，已实现于 `docs/validation/t30-agent-eval/prepare_eval.py`；记录候选/指南/题包/协议/hidden/verify/wrapper hash、模型、budgets、seed/order 占位；不生成 scoring manifest/PASS。本轮不执行。
- `verify.py --manifest <实际有数据的 manifest.json> --binary <冻结候选>`：已实现于 `docs/validation/t30-agent-eval/verify.py`；本轮只做 `--self-check`（纯 Python，42 case），**未运行学生/LFZ/评分**。只读重核候选/指南/题包/顺序/budget/原始提交版本 hash，公共正常+函数层隐藏正负 oracle；逐会话输出带原始文件路径的判分 JSON/文字，异常时非零退出。函数层可在学生程序的**隔离副本**后追加 probe 调用（保留原主程序：配同一公开 CSV argv），不覆盖/修补学生原件；普通正常值比 JSON 字节与单 LF，异常经 `attempt(() => 指定函数([合成记录]))` 检查 `ok==false` 和类，不因为旧组自行 `fail` 而放宽“必须拒绝”。若运行签名/捕获约束与真实实现不符，先报告并统一修协议、全部会话**未派发前**再冻；不可单组改 oracle。
- 未来 manifest 至少含 `candidate_sha256,guide_sha256,addendum_sha256,tasks_sha256,dispatch_sha256,oracle_sha256,seed,order,model,variant,budgets,sessions[4]`；每 session 含 condition/task、会话原始转录 hash、首稿/终稿源码 hash、所有 check/run 原始事件及隐藏验证事件。**本次不创建空 `manifest.json`，不伪造会话/计数或 PASS**。
