# T30 Agent 对照评估独立审计报告

- 审计者：verifier（独立验收，只验证不修复）
- 日期：2026-12-03
- 审计对象：`Temp/T30-agent-eval/`（manifest、四会话 ledger/sealed/final、transcripts、两轮评分日志）、`docs/validation/t30-agent-eval/`（verify.py、hidden、freeze-receipt、PROTOCOL/TASKS/DISPATCH）、`docs/reports/T30-agent-eval-results.md`
- 结论口径：**评分/数据完整性 GO；收益结论“新增语法，未证实 Agent 防错收益”成立。**
- **修订复核（2026-12-03 23:34）：D1–D7 已在修订后的结果报告/harness 中准确披露，报告完整性由首次审计的 NO-GO 转为 GO；首次 NO-GO 保留为历史，详见 §13。**

## 0. 总体裁定

| 维度 | 裁定 | 一句话依据 |
|---|---|---|
| 评分与数据完整性 | **GO** | 独立重跑 exit 0，4/4 会话、每会话 21/21、字段误用 0、首跑 4/4；解析结果与作者 `verify-run-02.log` 逐字段相同；候选/材料/hidden/转录/ledger/sealed 哈希全对；未发现择优、补跑、改学生源码。 |
| 评分器 bug 修复 | **GO** | 首个失败日志 exit 2 无成绩；对当前 verify.py 逆向应用修复 patch 可精确还原冻结哈希 `BAA924F2…`（25,557 B）；diff 仅 marker bytes + decode，不涉评分/oracle/材料。 |
| 协议合规 | **GO（修订后；首次 NO-GO 见 §13）** | 首次发现：①四会话实际并发执行，实际产品调用顺序为 B-OLD 最先，不是抽签顺序 A-OLD→B-NEW→B-OLD→A-NEW；②会话累计 input token 36,077–39,419 > 32k 配置上限；③4/4 转录文件不是合法 JSON。修订版报告/harness 已准确披露并明确“不宣称顺序/预算受控”，见 §13.2。 |
| 报告完整性 | **GO（修订后；首次 NO-GO 见 §13）** | 首次缺陷：未披露并发/实际顺序、token 超限、转录 JSON 损坏；评分器哈希只列冻结前版本；wall 标签混淆。修订版已逐项关闭（D1–D7），负结论/关键数字未改，见 §13.2–13.3。 |
| 收益结论 | **成立** | OLD 与 NEW 各 2/2 会话、各 21/21 hidden、字段误用均 0、首跑均 4/4；N=4，无差异，**不能**称防错收益。报告未把负结论包装成亮点，这一点正确。 |

**一句话交付建议**：R-417 可如实记录为“对照已执行；新增语法，未证实 Agent 防错收益”；**不得**记录为“预算/顺序全部 PASS”。结果报告已于 2026-12-03 23:34 修订并经 §13 复核，报告完整性 GO；首次 NO-GO 保留为历史。

---

## 1. 独立重跑（C1）

命令（全新 work-root，未复用作者目录）：

```powershell
python -B docs/validation/t30-agent-eval/verify.py `
  --manifest Temp/T30-agent-eval/manifest.json `
  --binary  Temp/T30/functional-candidate-02/lfz.exe `
  --work-root Temp/T30-verifier-audit/work
```

结果：**exit 0**，耗时 0.78 s，日志 `Temp/T30-verifier-audit/verify-run-audit.log`（11,961 B，SHA-256 `6c2ddef7cde9ebdcfd699287fa72a62a4fa3372184541208e0d6d1c9fdc05b25`）。

```json
{"aggregate":{"field_misuse_total":0,"first_run_pass":4,"functional_pass":true,
 "sessions_pass":4,"sessions_total":4,"status":"PASS"}, ...}
```

逐会话（来自新日志）：

| session | 条件 | functional | 构成 | first_run | field_misuse | product_calls | debug | status |
|---|---|---:|---|---:|---:|---:|---:|---|
| A-OLD | OLD | 21/21 | 10 CSV + 11 function | PASS (exit 0) | 0 | 2 | 0 | PASS |
| B-NEW | NEW | 21/21 | 10 CSV + 11 function | PASS (exit 0) | 0 | 2 | 0 | PASS |
| B-OLD | OLD | 21/21 | 10 CSV + 11 function | PASS (exit 0) | 0 | 2 | 0 | PASS |
| A-NEW | NEW | 21/21 | 10 CSV + 11 function | PASS (exit 0) | 0 | 2 | 0 | PASS |

**可复现性**：新日志解析后的完整 JSON 与作者 `verify-run-02.log`（UTF-16，23,918 B，SHA-256 `b525d3354f024b078d96a9aaf9cf6841b721da03bbc2f18a05ef3c112cb96e1d`）做 canonical JSON 比较，**完全相同**（`identical_parsed_json: true`）。作者日志的文件字节哈希与报告 §4 一致。

> 说明：本审计没有使用 manifest 里的布尔位下结论；上述 PASS 均来自 verify.py 对隐藏 case 的实际运行。

---

## 2. 哈希、路径与隐藏材料（C2）

### 2.1 候选与 manifest

| 项 | 实测 | manifest 记录 | 结论 |
|---|---|---|---|
| manifest 字节/SHA | 11,266 B / `1cad78a24a96e75db35af0ee82fb6a9c9ecdcfded62dc6962047d99e02d6141c` | 报告 §2 同值 | 一致 |
| 候选 | `Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，`e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194` | 同值 | 一致 |
| manifest candidate 路径 | `../T30/functional-candidate-02/lfz.exe` 解析到上述文件 | — | 一致 |

### 2.2 材料

`SKILL.md`、`T30-GUIDE-ADDENDUM.md`、`TASKS.md`、`DISPATCH.md`、`PROTOCOL.md` 五份逐字节 SHA 与 manifest/冻结回执一致；字节数 93,310 / 3,307 / 4,149 / 12,364 / 12,065。**全部 MATCH**。

### 2.3 hidden

- `HIDDEN.sha256` 共 **22 条目**（20 CSV + `README.md` + `oracle.py`），逐文件 SHA 全对。
- `HIDDEN.sha256` 自身 SHA `bb29c3f5…f14820`，`oracle.py` SHA `b3e46acd…18f17`，与 manifest/冻结回执一致。
- `python -B docs/validation/t30-agent-eval/verify.py --self-check` → exit 0：
  `{"cases":42,"csv_cases":20,"function_cases":22,"hidden_sha256":"bb29c3f5…","status":"PASS","tasks":["A","B"]}`。
- 42 case 为 A/B 各 21（10 CSV + 11 函数层）；每会话只跑本任务 21 case，四个会话合计 **84 次 case 运行**（42 个不同 case × 同任务 2 会话），不是 42×4=168。

### 2.4 四会话产物

| session | sealed/first.lfz | solution.lfz | first==final | transcript SHA |
|---|---|---|---|---|
| A-OLD | 782 B `b4a902ea…8af4` | 782 B `b4a902ea…8af4` | 是 | `ba899473…e4f26` |
| B-NEW | 411 B `b0d8b16b…cfd3` | 411 B `b0d8b16b…cfd3` | 是 | `d2deaf6a…c0d6a` |
| B-OLD | 789 B `fddc07ab…b67c8` | 789 B `fddc07ab…b67c8` | 是 | `3e29c40e…f9291` |
| A-NEW | 373 B `2433fe35…6239` | 373 B `2433fe35…6239` | 是 | `6042b434…34cd` |

四份 first/final 与 manifest 的 SHA 全对；四份 transcript SHA 与 manifest 全对；ledger 的 `sealed.sha256` 全对；`events/*.bin` 的 SHA 与 ledger/manifest 的 `stdout_sha256`/`stderr_sha256` 全对（A-OLD 23 B `96ff695c…`、B-NEW/B-OLD 22 B `b6c78ddf…`、A-NEW 23 B `96ff695c…`）。

---

## 3. 产品调用、封存、首跑、无绕过/无补跑（C3–C5）

### 3.1 产品调用 = 2，封存先于产品调用

| session | ledger 事件 | product_calls | sealed_created_now | 首 run 脚本 | 首 run stdout | 首跑 |
|---|---|---:|---|---|---|---|
| A-OLD | check 15:19:41 + run 15:19:43 | 2 | true | `sealed/first.lfz` | `96ff695c…` | PASS |
| B-NEW | check 15:19:41 + run 15:19:43 | 2 | true | `sealed/first.lfz` | `b6c78ddf…` | PASS |
| B-OLD | check 15:19:37 + run 15:19:39 | 2 | true | `sealed/first.lfz` | `b6c78ddf…` | PASS |
| A-NEW | reject 15:19:45 + check 15:19:49 + run 15:19:50 | 2 | true | `sealed/first.lfz` | `96ff695c…` | PASS |

- 每会话 **2 次**产品调用（A-NEW 的 reject 不计产品调用），**未超过 6**。
- `sealed/first.lfz` 的 mtime 均等于首次 wrapper 调用时刻，且 `sealed_created_now=true`；`solution.lfz` 在封存后未再改（final==sealed，mtime 早于 sealed）。首跑均绑定 `sealed/first.lfz`，首跑 stdout 与 ledger 首 run 的 stdout SHA 一致。
- 首跑输入：hidden `A_public.csv`/`B_public.csv` 与学生目录 `orders.csv` 的 SHA 分别为 `42e96106…` / `cc29cb4b…`，**逐字节相同**；首跑指标与 ledger 首 run 是同一输入。
- A-NEW 首次 wrapper 调用（15:19:45）因 `solution.lfz not found` 被 reject，product_calls 仍为 0；学生随后写文件、15:19:49 封存并 check。该 reject 已在结果报告如实披露。

### 3.2 无绕过、无补跑、无改学生源码

- 四份转录中学生的 `shell` 仅成功执行 `student_wrapper.py`；`echo`/`Get-ChildItem` 等均被权限拒绝；未出现 `lfz.exe` 或 `functional-candidate-02` 直接调用字符串。
- 学生的 `read` 仅涉及 `SKILL.md`、`T30-GUIDE-ADDENDUM.md`、自己目录与自己的 `orders.csv`/`solution.lfz`；未读 hidden/oracle/其它学生目录/src/tests/spec。
- 每会话仅 1 次 `write`，目标均为自己的 `solution.lfz`；未写 `sealed/first.lfz` 或其它目录。
- 四个学生会话各只有一条 transcript，DB 中各自只有一个 session（见 §6），没有替换/补跑/第五个会话。
- 未发现改学生源码：final SHA == sealed SHA，且 `solution.lfz` mtime 早于封存时刻。

---

## 4. 评分器 bug 修复审计（C7–C8）

### 4.1 首次失败无成绩

`verify-run-01.log`（210 B，SHA-256 `18a90ccaf1e84555c94dc16da58c60438dc0ccfb96b8fd72552a4d62db419530`，UTF-16）内容仅：

```json
{"error":"TypeError: startswith first arg must be bytes or a tuple of bytes, not str","status":"FAIL"}
```

exit 2，**无 aggregate/sessions/分数**。未见部分成绩被采用。

### 4.2 修复 diff 精确等于 marker bytes

- 冻结回执记录的 verify.py：25,557 B，`baa924f2b2504ef86e52c05c1da837bdcc84ea560c704ab142a6398103f3a9ed`。
- 当前用于评分的 verify.py：25,649 B，`b6564a4caa8e1bf90992ae869b4e23fa7b451ae9601d42cc99cd60c4afb085f4`。
- 对当前文件逆向应用修复 patch（删除 `marker_bytes` 赋值；`marker_bytes`→`marker`；`line[len(marker_bytes):].decode(...)`→`line[len(marker):]`），得到 **25,557 B / `baa924f2…`，与冻结回执完全一致**。证明 diff 恰好是：
  1. 新增 `marker_bytes = marker.encode("utf-8")`；
  2. `line.startswith(marker)` → `line.startswith(marker_bytes)`；
  3. `rest = line[len(marker):]` → `rest = line[len(marker_bytes):].decode("utf-8", errors="replace")`。
- opencode 会话记录（`ses_dd2da430cffeNydb6Q9HaL4WtX`，msg `msg_23c7e653c001…`，15:20:46）保存了同一 edit 的 oldString/newString/patch（additions 3 / deletions 2），与上述逆向结果一致；该 edit **不涉及**评分逻辑、oracle、hidden、材料、学生源码。
- 时间线：run01 15:20:40 → edit 15:20:46 → run02 15:20:52。修复在两轮评分之间，未重跑学生，ledger 的 product_calls 仍为 2。

### 4.3 第二次评分可复现

`verify-run-02.log`：23,918 B（UTF-16），SHA-256 `b525d3354f024b078d96a9aaf9cf6841b721da03bbc2f18a05ef3c112cb96e1d`；本审计独立重跑的输出解析后与其完全相同（见 §1）。

---

## 5. 转录真实性审计（C6）

### 5.1 是真实会话，不是空壳

四份 transcript 的 `info` 与 opencode 数据库（`D:\AgentEnhance\data\opencode\opencode.db`，只读查询）的 `session_v2`/`session_message` 在 session id、agent、model、tokens、time 上对应：

| transcript | session id | parent | agent | model | 消息 |
|---|---|---|---|---|---|
| A-OLD | `ses_dc382d480ffdzd9OcpbFTTjlb3` | `ses_dd2da430cffeNydb6Q9HaL4WtX` | `t30-student-a-old` | deepseek-flash | 11 assistant + 1 user + 1 idle；11 tool call |
| B-NEW | `ses_dc382d47fffeKrFsSGsrFc3IMq` | 同上 | `t30-student-b-new` | deepseek-flash | 8 assistant + 1 user + 1 idle；9 tool call |
| B-OLD | `ses_dc382d47bffewhyAu6MAD2yI14` | 同上 | `t30-student-b-old` | deepseek-flash | 9 assistant + 1 user + 1 idle；9 tool call |
| A-NEW | `ses_dc382d47affeSaLXiIYxyAaGyp` | 同上 | `t30-student-a-new` | deepseek-flash | 12 assistant + 1 user + 1 idle；12 tool call |

转录内含真实 reasoning、tool 调用（read/write/shell）、wrapper 命令与输出、`info.tokens` 与时间；DB 的 `session_message` 也含对应 wrapper 命令。**结论：真实会话导出，不是空壳。**

### 5.2 但 4/4 不是合法 JSON（缺陷）

对四份转录执行 `json.loads` 全部失败，错误位置集中在首个 user prompt（同一题面的中文被错误编码，且引号未正确转义/闭合）：

| 文件 | `json.loads` 错误位置 | 错误 |
|---|---|---|
| A-OLD | char 2543 | `Expecting ',' delimiter` |
| A-NEW | char 2558 | `Expecting ',' delimiter` |
| B-OLD | char 2578 | `Expecting ',' delimiter` |
| B-NEW | char 2587 | `Expecting ',' delimiter` |

文件开头是合法 `{"data":{"info":{…},"messages":[`，`info` 可解析；损坏发生在 messages 的首个 user prompt 文本（可见 `\u20ac`、私用区字符等 mojibake），后续也含未转义引号。manifest 的 `transcript_sha256` 绑定的是这些损坏字节，因此 SHA 校验只能证明“文件未被替换”，不能证明“可机器解析”。见缺陷 D3。

---

## 6. 顺序与随机化审计（C10）

### 6.1 抽签本身真实

- 团队会话记录显示 2026-12-03 23:18:36 执行：
  `Get-Random -Minimum 0 -Maximum 2` → `COIN_BIT=0` → `ORDER=["A-OLD","B-NEW","B-OLD","A-NEW"]`。
- `freeze-receipt.json` 的 `seed = "2026-12-03 23:18:36 seed=0"`、`order` 与上述一致；`order_status = "PROVIDED"`（工具只记录传入值，不自行抽签）。
- 结论：**随机抽签与顺序列表有真实命令/输出证据**，不是事后编造。

### 6.2 但四会话并发，实际产品调用顺序不等于抽签顺序（缺陷）

- 团队会话在**同一条消息**里对四个学生发起 subagent 调用，列表顺序为 A-OLD、B-NEW、B-OLD、A-NEW；四个 session 的 `time_created` 为：
  A-OLD `15:19:25.836`、B-NEW `.841`、A-NEW `.844`、B-OLD `.848`（12 ms 内全部创建，并发）。
- 实际产品调用时间线：
  `B-OLD 15:19:37/39` → `A-OLD 15:19:41/43`、`B-NEW 15:19:41/43` → `A-NEW 15:19:45 reject / 49/50`。
  **B-OLD 最先**，不是抽签的 A-OLD。
- 因此“bit=0 顺序 A-OLD→B-NEW→B-OLD→A-NEW”只能算**派发列表顺序**，不是执行顺序控制；报告未披露并发与实际产品调用顺序。见缺陷 D1。

> 该偏差不改变“OLD/NEW 均全对”的负结论，但使“顺序受控/无时间混杂”的表述不成立。

---

## 7. Token 与预算审计（C11）

### 7.1 转录中有实测 token，且超过 32k 配置上限

四份转录的 `info.tokens`（opencode 会话元数据，非 wrapper 估算）：

| session | input | output | reasoning | input+output+reasoning | cache.read |
|---|---:|---:|---:|---:|---:|
| A-OLD | 39,140 | 1,926 | 1,844 | **42,910** | 344,320 |
| B-NEW | 36,077 | 1,760 | 2,241 | **40,078** | 216,832 |
| B-OLD | 38,112 | 1,727 | 1,695 | **41,534** | 260,224 |
| A-NEW | 39,419 | 1,847 | 2,961 | **44,227** | 393,600 |

- 若 PROTOCOL 的“32k 总 token”指**会话累计**，四个会话的 input 单独就已 **36,077–39,419 > 32,000**，全部超限；input+output+reasoning 为 40,078–44,227，也全部超限。
- 若“32k”指**单次上下文**，则需明确口径；但报告并未给出实测值或口径。
- output 1,727–1,926 < 6k；reasoning 1,695–2,961（两者均 < 6k）；tool calls 9–12（A-NEW 恰 12，为上限）；agent steps 8–12 < 30；产品调用 2 < 6；wall 19.0–29.3 s < 1200 s。**超限项只有 token（按累计口径）。**

### 7.2 报告“token 不可观测”不准确，`budget_ok` 是空校验

- 结果报告 §5 称“token 不可观测/未实测”，但四份转录的 `info.tokens` 就是实测用量；至少应改为“wrapper/harness 未记录，转录元数据可见，按累计口径已超 32k”。
- `Temp/T30-agent-eval/build_manifest.py` 第 79–86 行把 `total_tokens: 32000`、`output_tokens: 6000`、`tool_calls: 12`、`agent_steps: 30` 直接写成 `usage`（配置上限，不是实测）；`verify.py` 第 441–442 行 `budget_ok = all(usage[k] <= EXPECTED_BUDGETS[k])` 因此**永远为 true**。评分 JSON 中的 `budget_ok=True` 不能作为预算合规证据，R-417 的“预算 PASS”不能据此成立。
- 报告 §2 的“每会话 wall：2/2/2/9 秒”是 ledger 中两次 wrapper 调用 `wall_elapsed_seconds` 之和向上取整；真实会话跨度（transcript `info.time`）为 **22.63 / 22.33 / 19.05 / 29.31 s**。1200 s 上限远未触及，但“每会话 wall 2 秒”的标签会误导。见缺陷 D6。

---

## 8. 收益结论裁定（C12）

数据：

- 条件 OLD：A-OLD 21/21、B-OLD 21/21；条件 NEW：A-NEW 21/21、B-NEW 21/21。
- field_misuse 四会话均 0；first_run 4/4；每会话产品调用 2、无 debug 迭代。
- 两组没有可观察差异。

裁定：**“OLD/NEW 均全对 → 未证实 Agent 防错收益”由数据支持。** 该结论是观察性的、N=4（2 任务 × 2 条件）个案，不能外推为成功率、统计显著性、因果或普遍提升。结果报告 §1/§6 的措辞符合这一口径，没有把负结论包装成亮点；这一点**通过**。

但报告不能同时被读作“协议完全受控”：顺序并发（§6）、token 超限/预算空校验（§7）、转录 JSON 损坏（§5）必须披露。R-417 建议记录为：“对照已执行；结论：新增语法，未证实 Agent 防错收益”；不得记“预算/顺序全部 PASS”。

---

## 9. 缺陷单与观察项

> 严重度：高=影响评分项/结论；中=影响证据可信度或协议合规；低=文档/表述。

### D1（中）四会话并发执行，实际顺序与抽签顺序不一致，报告未披露

- 交付物：`docs/reports/T30-agent-eval-results.md` §2/§3；`Temp/T30-agent-eval/manifest.json` order；PROTOCOL §4。
- 最小复现：
  1. 读 `Temp/T30-agent-eval/sessions/*/ledger.json` 的 `events[].at`；
  2. 按时间排序：B-OLD 15:19:37/39 → A-OLD、B-NEW 15:19:41/43 → A-NEW 15:19:45/49/50；
  3. 读 transcript `info.time.created`：四会话均在 15:19:25.8 创建，并发。
- 期望：按抽签顺序 A-OLD→B-NEW→B-OLD→A-NEW 执行，或明确声明“并发执行、抽签仅用于派发列表，不作执行顺序控制”。
- 实际：并发执行，B-OLD 首个产品调用；报告仅列抽签顺序，未披露并发/实际顺序。
- 建议 owner：team-lead（执行/披露）/ ai-dx-engineer（报告）。
- 通过条件：报告补充“并发执行/实际产品调用顺序”；或提供顺序执行的重跑证据（不要求本轮补跑，但不得宣称顺序受控）。

### D2（中）Token 预算超限且报告称“不可观测”

- 交付物：`docs/reports/T30-agent-eval-results.md` §5；`Temp/T30-agent-eval/manifest.json` usage/usage_note。
- 最小复现：解析四份 transcript 的 `info.tokens`：input 39,140 / 36,077 / 38,112 / 39,419，均 > 32,000；input+output+reasoning 40,078–44,227。
- 期望：报告给出实测 token（或明确“harness 未记录、转录可见”），并说明 32k 口径；若为累计总 token，应标注**超限**。
- 实际：报告称“token 不可观测/未实测”，未披露超限。
- 建议 owner：ai-dx-engineer（报告）/ team-lead（manifest/usage_note）。
- 通过条件：报告与 usage_note 改为“token 有转录元数据；按累计口径超过 32k 上限，预算未受控”，R-417 不记预算 PASS。

### D3（中）四份 transcript 不是合法 JSON

- 交付物：`Temp/T30-agent-eval/transcripts/{A-OLD,B-NEW,B-OLD,A-NEW}.json`。
- 最小复现：`python -c "import json; json.load(open(r'Temp/T30-agent-eval/transcripts/A-OLD.json',encoding='utf-8-sig'))"` → `JSONDecodeError: Expecting ',' delimiter`（char 2543；其余 2558/2578/2587）。
- 期望：会话导出为合法 UTF-8 JSON，含可解析 messages；或提供一份规范化副本并在报告中说明原始导出损坏。
- 实际：`info` 可解析、messages 内容真实，但首个 user prompt 处 mojibake + 缺失/未转义引号，4/4 无法整文件解析；manifest 绑定的是损坏字节的 SHA。
- 建议 owner：ai-dx-engineer / team-lead。
- 通过条件：重新导出合法 JSON（更新 manifest transcript SHA）或提供 `*-normalized.json` 并注明“原始导出损坏、仅作人类阅读”；报告披露。

### D4（中）`budget_ok` 是空校验，PASS 不含预算合规

- 交付物：`docs/validation/t30-agent-eval/verify.py` 441–442；`Temp/T30-agent-eval/build_manifest.py` 79–86。
- 最小复现：manifest 的 `usage.total_tokens=32000`、`output_tokens=6000`、`tool_calls=12`、`agent_steps=30` 全是配置上限；`budget_ok` 只比较 `usage <= budget`，恒 true。
- 期望：要么用实测值计算 `budget_ok`，要么把 `budget_ok` 标为 `NOT_MEASURED` 且不参与 PASS/R-417 预算结论。
- 实际：四会话 `budget_ok=True`，但 token 实测超限。
- 建议 owner：ai-dx-engineer / tooling-dev。
- 通过条件：评分 JSON 明确区分 measured/cap；R-417 不引用 `budget_ok` 作为预算通过证据。

### D5（低）报告/接口文档引用的评分器哈希是冻结前版本

- 交付物：`docs/reports/T30-agent-eval-results.md` §2（`BAA924F2…`）；`docs/reports/T30-agent-eval-harness.md` §1（同）。
- 最小复现：当前 `verify.py` SHA `b6564a4c…`（25,649 B），不是 `BAA924F2…`（25,557 B）。
- 期望：同时给出“冻结时 `BAA924F2…`；实际评分使用修复后 `B6564A4C…`”，并引用 §4 的修复。
- 实际：只列冻结前哈希，未列实际使用哈希；虽 §4 说明修复，读者可能误以为评分用的是旧文件。
- 建议 owner：ai-dx-engineer。
- 通过条件：报告补实际评分器哈希；保留冻结哈希作为历史。

### D6（低）“每会话 wall 2/2/2/9”是 wrapper 调用耗时和，不是会话 wall

- 交付物：`docs/reports/T30-agent-eval-results.md` §3 第 57 行。
- 最小复现：ledger `started_at`/`updated_at` 与 transcript `info.time`：A-OLD 22.63 s、B-NEW 22.33 s、B-OLD 19.05 s、A-NEW 29.31 s；manifest `usage.wall_seconds` 是两次 wrapper 调用 `wall_elapsed_seconds` 之和取整。
- 期望：标注为“wrapper 调用耗时和（manifest usage）”，并给出会话实际跨度。
- 实际：“每会话 wall … 2/2/2/9 秒”易被读成会话总时长。
- 建议 owner：ai-dx-engineer。
- 通过条件：报告改标签并补实际跨度；不影响 1200 s 上限结论。

### D7（低）`PROJECT_STATE` 的“42 case×4”算术与事实不符

- 交付物：`.opencode/team/PROJECT_STATE.md` 顶部 01:45 条。
- 复现值：每会话只跑本任务 21 case；四会话共 84 次运行（42 个不同 case，每任务 2 会话）。`42×4=168` 会误导。
- 期望：写“每会话 21/21；42 个不同 case，四会话合计 84 次运行”。
- 建议 owner：team-lead。
- 通过条件：更正表述；结果报告本身写的是“42 case（A/B 各21）”与“每会话21/21”，无误。

---

## 10. 残余限制

1. **N=4**：2 任务 × 2 条件各 1 会话，不是重复试验；无统计显著性、置信区间、因果或普遍提升。
2. **单模型/单环境**：仅 DeepSeek flash、Windows 本机；不跨模型、不跨平台。
3. **hidden 非穷尽**：42 case 覆盖 A/B 共同矩阵，不是所有 CSV/字段/异常/性能场景；field_misuse 是窄定义，未做逐行静态人工字段审计。
4. **wrapper 非 OS 沙箱**：不能阻止绕过 wrapper 直接执行候选；本轮转录未发现绕过，但不能证明任意情况下无绕过。
5. **token 预算未受控**：按累计口径四会话均超 32k；wrapper 不能强制 token；报告必须如实披露。
6. **并发执行**：四会话并发，抽签顺序仅为派发列表；不能宣称顺序受控。
7. **转录导出损坏**：原始 JSON 不可解析；DB 中消息可读，但交付物中的 transcript 不能直接作为机器可读证据。
8. **评分器冻结后修改**：虽已证明 diff 仅 marker bytes，但冻结回执/报告引用的哈希与实际使用哈希不一致，需在报告中同时标注。

---

## 11. 证据与临时工件

- 独立重跑日志：`Temp/T30-verifier-audit/verify-run-audit.log`（11,961 B，SHA `6c2ddef7…`）。
- 哈希核对：`Temp/T30-verifier-audit/hash-audit.txt`（脚本 `hash_audit.py`）。
- 日志解析/对比：`Temp/T30-verifier-audit/parse_logs.py`；新日志与 run02 canonical JSON 相同。
- 转录解析：`Temp/T30-verifier-audit/regex_transcripts.py`、`session_info.py`、`tool_paths.py`；JSON 错误复现 `diag_repair.py`。
- 评分器逆向 patch：`Temp/T30-verifier-audit/reconstruct_verify2.py`（还原 25,557 B / `BAA924F2…`）。
- 数据库只读查询：`Temp/T30-verifier-audit/db_session.py`、`db_dispatch2.py`、`db_coin_msg.py`（会话/消息/token/抽签/顺序）。
- 作者日志：`Temp/T30-agent-eval/verify-run-01.log`、`verify-run-02.log`。
- 作者报告：`docs/reports/T30-agent-eval-results.md`（10,530 B，SHA `5a9d4bc6…`）。

---

## 12. 首次审计最终结论（历史；修订复核见 §13）

- **评分/数据完整性：GO。** 独立重跑与作者 PASS 完全一致；哈希、ledger、sealed、hidden 自检、评分器 diff 均可核实；未发现篡改、择优、补跑、改学生源码。
- **协议/报告完整性：NO-GO（需修订）。** 并发执行（D1）、token 超限且“不可观测”表述不实（D2）、transcript 非法 JSON（D3）、`budget_ok` 空校验（D4）、哈希/wall 表述（D5/D6）必须修正或披露。
- **收益结论：成立。** “OLD/NEW 均全对 → 新增语法，未证实 Agent 防错收益”由数据支持；N=4，不得外推为收益、显著性、因果或普遍提升。
- **R-417 建议状态：** “对照已执行；结论：新增语法，未证实 Agent 防错收益”；**不记**“预算/顺序全部 PASS”，待报告修订后可 GO。

---

## 13. 修订复核（2026-12-03 23:34，轻量启动；不重跑学生/评分）

### 13.1 输入

| 文件 | 实测字节 | SHA-256 |
|---|---:|---|
| `docs/reports/T30-agent-eval-results.md`（修订版） | 14,378 B | `184dd6035cf69b737deb9c17644dba948a3d37a3502f1953d014a42d837956da` |
| `docs/reports/T30-agent-eval-harness.md`（修订版） | 11,617 B | `4de7fafa91e8ccb53349bf27debcc4221307455809743d56620f339b04f83b05` |

### 13.2 D1–D7 逐项复核

| 项 | 修订位置 | 复核结论 |
|---|---|---|
| **D1 并发/实际顺序** | results §2「顺序/并发/抽签」、§3.1；§6 | **已关闭**。明确四会话约 15:19:25.8 并发创建（12 ms 内），实际产品调用 B-OLD 15:19:37/39 → A-OLD/B-NEW 15:19:41/43 → A-NEW 15:19:45/49/50；抽签仅证明派发列表，不证明执行顺序；明确“不宣称顺序效应受控/无时间混杂”。与 ledger/transcript 时间线一致。 |
| **D2 token 超限** | results §5 token 表、§5 D2/D4、§6 | **已关闭（含 1 处低危标签串位）**。input 39,140/36,077/38,112/39,419 均 >32,000；input+output+reasoning 42,910/40,078/41,534/44,227 均 >32k；output 1,727–1,926 <6k、reasoning 1,695–2,961（均 <6k）；明确“按累计口径超限项只有 token”“不称预算 PASS”。与转录 `info.tokens` 一致；results §5 摘要把 output/reasoning 范围写串（见 13.4-6），表格数值本身正确。 |
| **D3 transcript 非法 JSON** | results §5 D3、§6 | **已关闭（披露口径）**。明确 4/4 `json.loads` 失败，位置 2543/2558/2578/2587；`info` 可解析、messages 内容真实；manifest 绑定损坏字节 SHA；只作 raw export/人类可读证据，不冒称可解析 JSON。未提供 normalized 副本，见 13.4 残余。 |
| **D4 budget_ok 空校验** | results §5 D2/D4、§6；harness §3/§3.1 | **已关闭**。明确 manifest usage 的 token/tool/agent_steps 是配置上限；`verify.py` 的 `budget_ok` 只比较 `usage <= caps`，恒 true；PASS 只代表功能/隐藏评分，不代表预算合规。与 `build_manifest.py` 79–86、`verify.py` 441–442 一致。 |
| **D5 评分器哈希** | results §2 表、§4、§6；harness §1/§3.1 | **已关闭**。实际评分 `B6564A4C…`（25,649 B）；冻结回执 `BAA924F2…`（25,557 B）并注明“评分前版本”；diff 仅 marker bytes（引用审计逆向核对）。与实测一致。 |
| **D6 wall 标签** | results §3 两列表、§6 | **已关闭**。wrapper 调用耗时和 2/2/2/9 s；会话实际跨度 22.63/22.33/19.05/29.31 s；明确 `2/2/2/9` 不是会话 wall；均远低于 1200 s。与 transcript `info.time` 一致。 |
| **D7 42×4 算术** | results §3.1、§5；PROJECT_STATE 顶部 | **已关闭**。42 个不同 case（A/B 各 21）；四会话合计 84 次 case 运行（同任务 2 会话）；明确“不是 42×4=168”。results 与 state 均改为 84 runs。 |

### 13.3 负结论与关键数字未被改

- 数据文件哈希与首次审计一致：manifest `1CAD78A2…D6141C`（11,266 B）、`verify-run-01.log` `18A90CCA…19530`（210 B）、`verify-run-02.log` `B525D335…E1D`（23,918 B）、候选 `E7C2CD40…A8194`（1,209,344 B）；`hash_audit.py` 重跑无 MISMATCH/DIFF。
- 读 `verify-run-02.log` 解析（未重跑评分/学生）：`4/4` sessions PASS、每会话 `21/21`（10 CSV + 11 function）、`field_misuse_total=0`、`first_run_pass=4`、`product_calls=2`、`debug=0`。
- 修订报告 §1/§3/§4 仍为 **4/4、21/21、误用 0、首跑 4/4**；负结论仍为 **“新增语法，未证实 Agent 防错收益”**；未改学生源码/manifest/verify/hidden/需求。
- 未发现新夸大：报告明确 N=4、无统计/因果/普遍提升、不称预算/顺序 PASS；R-417 措辞为“对照已执行；新增语法，未证实 Agent 防错收益”，并明确不记预算/顺序 PASS。另有 1 处低危数值标签串位（output/reasoning，见 13.4-6），非夸大但建议更正。

### 13.4 残余（不阻塞报告完整性 GO）

1. `Temp/T30-agent-eval/manifest.json` 的 `usage_note` 仍为“The evaluation harness cannot observe model-token usage.”（数据文件未改；该句对 harness 成立，但转录 `info.tokens` 已可见，报告 §5 已补充实测值）。建议未来数据修订时同步 usage_note。
2. D3 只披露 raw export，未提供 normalized JSON 副本；若后续需要机器可读证据，建议另存规范化副本并注明“原始导出损坏”。
3. `verify.py` 仍输出 `budget_ok=True`（未改代码）；报告/harness 已限定其含义；R-417 不得引用该字段作预算 PASS。
4. harness 头部仍保留“未派学生、未运行 LFZ”历史状态；顶部已注明“后续已运行、本文件为准备快照”，不影响当前结论，但可把状态行改为“历史 prep 快照”。
5. results §2 的 `variant null` 与转录 `info.model.variant=default` 措辞不同；manifest 为 null，四会话仍同一 deepseek-flash 模型，不影响结论。
6. results §5 第 103 行把 output/reasoning 范围写成“output 1,695–2,961 < 6k”：1,695 是 B-OLD 的 reasoning、2,961 是 A-NEW 的 reasoning；正确 output 范围 1,727–1,926，reasoning 范围 1,695–2,961，两者均 <6k。表格数值本身正确，不影响“token 超限项为 input/累计”结论；建议顺手改为“output 1,727–1,926；reasoning 1,695–2,961”。（本审计 §7 首次也用了同一错误表述，已在本次修订中更正；results 报告沿用了该表述。）

### 13.5 修订复核裁定

- **报告完整性：GO。** D1–D7 核心准确、完整披露；无新夸大；负结论与关键数字未改。仅 13.4-6 为低危数值标签串位（表格正确，不影响结论），建议修订时顺手更正。
- **R-417 建议措辞：** “对照已执行（4/4 会话、每会话 21/21、字段误用 0、首跑 4/4）；结论：新增语法，未证实 Agent 防错收益；N=4 个案，不作统计/因果/普遍提升；token 累计超 32k、执行顺序未受控，不记预算/顺序 PASS。”
- 残余限制沿用 §10；上述 13.4 的低危项可在后续数据/文档修订时处理，不阻塞本轮 R-417 记录。
