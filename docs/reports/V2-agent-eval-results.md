# V2 Agent 对照结果（对照执行完毕，结果如实报告）

> 结论口径：**“对照执行完毕，结果如实报告”**。N=4（2 任务 × 2 条件），只报个案；不做统计显著/因果/普遍提升论断；不预设收益、不调题、不补提示。
> 候选：`dist/lfz.exe`，`lfz 2.0.0`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`（评分前后一致）。
> 评分器：`docs/validation/v2-agent-eval/verify.py`（冻结版，SHA `94A6BE11…5784`）；隐藏套件 24 case（A/B 各 12 = 6 CSV + 6 函数 probe）。
> 冻结参数：seed `5977646989002178936`、bit=0、声明顺序 `[A-OLD, B-NEW, B-OLD, A-NEW]`；**实际为并发派发，起止以 ledger/transcript 为准，不宣称顺序受控**。

## 1. 总览

| 指标 | 结果 |
|---|---|
| 会话 | 4/4 `PASS` |
| 首跑（封存首稿） | 4/4 `RUN`（exit 0、stdout 精确 JSON+LF、stderr 空） |
| 隐藏功能 | 每会话 **12/12**（6 CSV + 6 函数 probe）；4 会话合计 48/48 |
| `field_misuse` | **0**（非法迁移/未知事件/非法 state/缺字段/错类型均未被静默接受） |
| 源码修订 | 4/4 首稿=终稿（SHA 相同）；`debug_iterations=0` |
| OLD vs NEW | OLD 2/2、NEW 2/2 全对；**未观察到 V2 指南的防错优势** |
| 预算可观测项 | 产品调用 2/2/2/3（限 6）；wall 26–44 s（限 1200）；steps 8–10（限 30）；均通过 |
| Token | 4 会话总 token 均 > 32k（40,249–49,017）；**不可强制**，`tokens.status=NOT_ENFORCED`、`budget_ok=null` |

**结论（预注册表述）**：两条件均全对；未观察到 V2 指南的防错优势；N=4 个案，不能推断普遍收益/因果。该结论不表示 V2 没有价值，只表示本轮题面/样本下未观察到差异。

## 2. 逐会话结果

| 会话 | 任务/条件 | 首稿 SHA-256 | 终稿 SHA-256 | 首跑 | hidden | field_misuse | 产品调用 | wall（会话跨度 / wrapper 最大） | 工具调用 | steps | 总 token | 输出 token | debug 迭代 | 状态 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| A-OLD | A / OLD | `ca71d1f0…a94de5` | `ca71d1f0…a94de5` | exit 0，`{"accepted":3,"shipped":1}`+LF | 12/12 | 0 | 2 | 37 s / 1.38 s | 10 | 9 | 49,017 | 7,110 | 0 | PASS |
| A-NEW | A / NEW | `e3dd6783…c15020` | `e3dd6783…c15020` | exit 0，`{"accepted":3,"shipped":1}`+LF | 12/12 | 0 | 2 | 43 s / 1.77 s | 11 | 10 | 47,967 | 8,414 | 0 | PASS |
| B-OLD | B / OLD | `3bb3a117…f0bf7b` | `3bb3a117…f0bf7b` | exit 0，`{"accepted":3,"closed":1}`+LF | 12/12 | 0 | 2 | 26 s / 1.24 s | 9 | 8 | 45,545 | 5,371 | 0 | PASS |
| B-NEW | B / NEW | `a8d4f093…76d8cd` | `a8d4f093…76d8cd` | exit 0，`{"accepted":3,"closed":1}`+LF | 12/12 | 0 | **3** | 44 s / 15.86 s | 12 | 10 | 40,249 | 8,456 | 0 | PASS |

- 四个会话的 `sealed/first.lfz` 与 `solution.lfz` 逐字节相同；首跑使用封存稿，终稿未再修改。
- `wall` 第一列是 transcript 首条消息到末条消息的会话跨度（向上取整秒）；第二列是 wrapper 记录的产品调用最大 `wall_elapsed_seconds`。两者均远低于 1200 s。
- 总 token = transcript 中 `input + output + reasoning` 之和；`cache read` 另计（A-OLD 289,280、A-NEW 302,336、B-OLD 242,944、B-NEW 284,544），未计入该总 token 口径。
- 输出 token = `output + reasoning`；A-OLD/A-NEW/B-NEW 超过 6k 名义上限，B-OLD 5,371 未超；该上限**不可强制**，仅报告。
- `debug_iterations=0` 表示源码 SHA 未变化。B-NEW 有第 3 次产品调用（见 §4），但未修改源码，故不计为源码修订。

## 3. OLD vs NEW 对比

| 指标 | OLD（A-OLD / B-OLD） | NEW（A-NEW / B-NEW） |
|---|---|---|
| 会话 PASS | 2/2 | 2/2 |
| hidden 功能 | 24/24 | 24/24 |
| first_run | 2/2 | 2/2 |
| field_misuse | 0 | 0 |
| 产品调用 | 2 / 2 | 2 / 3 |
| 总 token | 49,017 / 45,545 | 47,967 / 40,249 |
| 输出 token | 7,110 / 5,371 | 8,414 / 8,456 |
| 工具调用 | 10 / 9 | 11 / 12 |
| 会话跨度 | 37 / 26 s | 43 / 44 s |
| 源码是否使用 V2 三项 | 否（A-OLD/B-OLD：`enum`=0、`switch`=0、`strict:`=0） | 是（A-NEW/B-NEW：`enum`=2、`switch`=5/3、`strict:`=1；仅描述，不计分） |

- **两条件均全对，未观察到差异**。OLD 组用旧写法手写了正确的字段/状态校验与拒绝路径；NEW 组使用了 `enum`/`switch`/命名实参，但本轮隐藏用例没有把任何一组区分开。
- 上表的 token/wall/工具调用是**描述性个案**，N=2/组，不能当作效率或成本结论；尤其 NEW 指南更长（115,414 B vs OLD 93,310 B），且包含 V2 之外的发布后路径/版本刷新，存在混杂。
- 评分只测运行行为，不检查源码是否出现 `enum`/`switch`/命名实参；因此“NEW 源码使用了 V2 三项”不是得分项，也不能单独解释结果。

## 4. B-NEW `bad.csv` 遗留夹具说明

- `Temp/V2-agent-eval/sessions/B-NEW/bad.csv` 内容为：
  ```text
  ticket,state,event
  B1,open,assign
  B2,closed,assign
  ```
- B-NEW 的第 3 次产品调用是 `run solution.lfz -- bad.csv`，exit 2、stderr 522 B，错误为 `AssertionError: non-transition: closed + assign`；这是学生自建的**负向自查**，不是评分输入。
- 该次调用没有改变 `solution.lfz`；终稿 SHA 仍为 `a8d4f093…76d8cd`，与封存首稿相同。
- `verify.py` 评分时只把学生的 `solution.lfz` 复制到隔离工作目录，并放入该 case 的 hidden CSV（命名为 `input.csv`）；**`bad.csv` 不进入评分工作目录，也不影响 12/12 的结果**。
- 该次调用计入产品调用预算（3/6），并保留在 ledger/events 原件中；不影响 functional 判定。

## 5. 预算、并发与披露

- **Token 预算不可强制**：4 会话总 token 均超过 32k 名义上限（40,249–49,017），输出 token 3/4 超过 6k；`verify.py` 记 `tokens.status="NOT_ENFORCED"`、`budget_ok=null`。可观测的产品调用（≤6）、wall（≤1200 s）、agent steps（≤30）均通过；`budget_observable_ok=true`。**不把 token 预算写成 PASS**。
- **实际并发**：四个 V2 学生会话几乎同时创建/启动；freeze receipt 的 `[A-OLD, B-NEW, B-OLD, A-NEW]` 只是声明顺序，**实际顺序/并发未受控**。起止时间以各 `ledger.json`/transcript 为准，报告不宣称顺序受控。
- **wrapper 非 OS 沙箱**：wrapper 强制固定候选/cwd、首稿封存、6 次产品调用、1200 s wall，并记录 ledger/events/rejects；但它不能阻止宿主级直接执行候选。本轮 ledger 的 `rejects=0`，未观察到 wrapper 拒绝事件；这不等于证明没有绕过。
- **指南长度混杂**：NEW 指南 115,414 B vs OLD 93,310 B；NEW 含 V2 三项与 `; … ;`，也含发布后路径/版本刷新。不能把任何差异全部归因于 V2 三项。
- **冻结回执状态字段**：`freeze-receipt-v2.json` 的 `status` 字段由工具写作 `PREPARED_NOT_FROZEN`；本轮按用户提供的 seed/bit/order 进行评分，未修改该回执。评分器只校验材料/hidden/候选/提交 hash，不依赖该状态字段。
- **隐藏套件非穷尽**：24 case 覆盖公开样例、空 rows、全部合法迁移、非法迁移、缺字段、未知事件、事件类型、非法 state、strict true/false；不是所有契约分支的穷尽证明。
- **N=4**：两条件各 2 个会话；不做统计显著性、因果或普遍提升结论。

## 6. 证据与路径

| 证据 | 路径 | SHA-256 |
|---|---|---|
| 评分 manifest | `Temp/V2-agent-eval/manifest-v2.json` | `f1838a1b90d3430d5c750962453e26cdd3da494b5adf781c88aa284639f85b64` |
| 评分器输出 | `Temp/V2-agent-eval/verify-v2-output.json` | `4eeda00f956604ca2ac01a66841db4f03f42b1b2beb5025af3d29ff96913a905` |
| 汇总 | `Temp/V2-agent-eval/results/summary.json` | `fa53a94732d7ef705f61c8ff3435c1d05a8f8a8bcb2f458587e10a87837a93db` |
| A-OLD per-session | `Temp/V2-agent-eval/results/A-OLD.json` | `06617672ea8a42ae89f779fd8b859b850538f33c740145902f4bace42284d0ba` |
| A-NEW per-session | `Temp/V2-agent-eval/results/A-NEW.json` | `fb4d13299351024ffaf2e051968f820e18e6ed142ac447f72829950042b67a11` |
| B-OLD per-session | `Temp/V2-agent-eval/results/B-OLD.json` | `017eed4a60232a986195a477f8ff1b8c38adee409729cf174676b56a2a150251` |
| B-NEW per-session | `Temp/V2-agent-eval/results/B-NEW.json` | `96fd84e71034038ac488d719402f9c65b859c017b82755226c9854607299373a` |
| A-OLD transcript raw | `Temp/V2-agent-eval/transcripts/A-OLD.messages.json` | `c1aa034fec8a85ee7c636170ccd2dccfbfbd18dd22dd138d7aeb009702b17092` |
| A-NEW transcript raw | `Temp/V2-agent-eval/transcripts/A-NEW.messages.json` | `272b3cf204920ef3da9bfa931801afc7602f8c71057a61f3d81f277fb1f1d316` |
| B-OLD transcript raw | `Temp/V2-agent-eval/transcripts/B-OLD.messages.json` | `98f4cb739c67e9d21d9dee66f2a44a7770af891c434140f70856a7184705b86e` |
| B-NEW transcript raw | `Temp/V2-agent-eval/transcripts/B-NEW.messages.json` | `f7334316ca55f03ded98c0ce9fa4f8dd5f65ff695a1c327213475cd2ec0e5c01` |
| transcript 索引 | `Temp/V2-agent-eval/transcripts/index.json` | `3cf7d218663777f6560c7df39ef8e2f097d9513745cea2b4e508c32f22b8b7ea` |
| 冻结回执 | `docs/validation/v2-agent-eval/freeze-receipt-v2.json` | `f92bd8d3936588bd7103e3458b24e3eb5e1a0803213ce7ab31f1d033548625a7` |

- 学生原件保留：`Temp/V2-agent-eval/sessions/<ID>/solution.lfz`、`sealed/first.lfz`、`ledger.json`、`events/`。
- 评分器对同一 manifest 连续两次运行，stdout 字节数 11,574、SHA `4eeda00f…3a905` 完全一致，exit 0；未观察到随机波动。
- 会话 ID：A-OLD `ses_db4243501ffeuVFolQyMtW8n6O`；A-NEW `ses_db42434f8ffe2RTXq0DMbbIVk3`；B-OLD `ses_db42434f9ffeHi6Uw0u6vPk5P7`；B-NEW `ses_db42434fdffdznlcGAwdc3Ox4e`。
- 原始会话元数据（`*.session.json`）也在同目录，作为 transcript 导出的附加证据；manifest 绑定的是 `*.messages.json` 的 raw export。

## 7. 结论

**对照执行完毕，结果如实报告。** 在本轮 N=4、两个同构状态机任务上，OLD 与 NEW 两组均 4/4 首跑成功、48/48 隐藏功能通过、`field_misuse=0`；**未观察到 V2 指南的防错优势**。该结果不能推断 V2 的普遍收益或无效，也不能作为统计/因果结论；如需更强证据，应扩大样本、控制并发/顺序、隔离指南长度混杂并独立复算。
