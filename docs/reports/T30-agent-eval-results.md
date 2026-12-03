# T30 Agent 对照真实结果报告

- 日期：2026-12-03
- 作者：ai-dx-engineer
- 结论口径：N=4 个案；**新增语法，未证实 Agent 防错收益**。
- 状态：四会话已实际提交并完成评分；本报告不改学生提交、manifest、verify、hidden、需求或看板。
- 独立审计：`docs/reports/T30-agent-eval-audit.md` 裁定数据完整性 GO、负结论成立；报告完整性 NO-GO 的 D1–D7 已在本报告披露/修订。

## 1. 结论

四会话 **4/4 PASS**，每会话 hidden **21/21**，动态字段误用 **0**，首跑 **4/4**；OLD 2/2、NEW 2/2 均全对。按协议结论：**“新增语法，未证实 Agent 防错收益”**。未观察到记录解构相对旧字段访问的防错优势。

这是 **N=4（2 任务 × 2 条件）个案**，不是成功率、统计显著性、因果或普遍提升的证据；4/4 全对不包装为亮点。R-417 建议记录为“对照已执行；新增语法，未证实 Agent 防错收益”，**不记**“预算/顺序全部 PASS”。

## 2. 协议、候选、材料、顺序、模型与预算

| 项 | 值 |
|---|---|
| 设计 | 任务 A（已付款）/ B（已发货）同构；每任务 OLD 旧字段访问 vs NEW 记录解构；共用完整 SKILL + 增量 |
| 候选 | `Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194` |
| 模型 | `deepseek/deepseek-flash`，variant null；四会话同一模型 |
| 顺序 | 抽签 bit=0，派发列表 `A-OLD → B-NEW → B-OLD → A-NEW`；四会话实际并发执行，实际产品调用顺序见 §3.1（不等于抽签列表） |
| 并发/顺序控制 | 无；不宣称顺序效应受控或无时间混杂 |
| 抽签 seed | `2026-12-03 23:18:36 seed=0`（抽签/列表真实；执行并发） |
| 预算 | 1200s wall、30 agent steps、32k 总 token（输出 ≤6k）、12 次工具、6 次产品 check/run |
| 实际产品调用 | 每会话 2 次（check + run）；首版=终版；debug 迭代 0 |
| Manifest | `Temp/T30-agent-eval/manifest.json`，11,266 B，SHA-256 `1CAD78A24A96E75DB35AF0EE82FB6A9C9ECDCFDED62DC6962047D99E02D6141C` |

材料/工具快照（manifest 记录；verify/wrapper 为评分工具）：

| 材料 | SHA-256 |
|---|---|
| SKILL | `6AB24E3A5D049C752E389A8B96EDC09F7663F58D788ECDDA9D7E4A75C19064CB` |
| 增量 | `8CD813548724697B5BC4CC98C1BAE4680A49601033EDDE0124F078F89CD357C4` |
| TASKS | `A2D21B349B8BEAB32D5DE4D6BBF067D16C17DDF668ACDB87BBAEAD4AFC5C8E4D` |
| DISPATCH | `23ADFDEFC115EB07855948E7D303B31E9528139DDE05E5873DBF9E0AE9C47BFF` |
| PROTOCOL | `CAACBD518D67373B9E67D9201E929E4F92343195611071A35CAD46B7603EFAF7` |
| hidden oracle | `B3E46ACD8D6746D9F384D3CD43CCDDE2CD32CDE62532689D8D2D7797A8D18F17` |
| hidden 快照 | `BB29C3F5B2E000665B5E2BD00601F9680E08E032981A8E1E30B6BF2FD6F14820` |
| 评分器（实际评分） | `B6564A4CAA8E1BF90992AE869B4E23FA7B451AE9601D42CC99CD60C4AFB085F4`（25,649 B） |
| 评分器（冻结回执） | `BAA924F2B2504EF86E52C05C1DA837BDCC84EA560C704AB142A6398103F3A9ED`（25,557 B；评分前版本） |
| wrapper | `2CF8BF6A65745E05D003D5A5E681A14533FB1DC066730AF56FE4C3CE6553F02B` |

Hidden 共 **42 case**（A/B 各 21：10 CSV + 11 函数层 probe）。

## 3. 逐会话结果

| session | task/条件 | 源码（行/字节） | 首版 SHA-256 | 终版 SHA-256 | 产品事件 | 首跑 | hidden | 动态字段误用 |
|---|---|---|---:|---|---|---|---|---|
| A-OLD | A / OLD | 30 / 782 | `b4a902ea5edf21353b9e7bd04705b62965ef70b1e668d35c31f14fda97c08af4` | `b4a902ea5edf21353b9e7bd04705b62965ef70b1e668d35c31f14fda97c08af4` | check exit0；run exit0 | PASS | 21/21 | 0 |
| B-NEW | B / NEW | 18 / 411 | `b0d8b16b0438b2f037a03990c2ea0da63b4d96d9656cc0fa3f23ef2d121ccfd3` | `b0d8b16b0438b2f037a03990c2ea0da63b4d96d9656cc0fa3f23ef2d121ccfd3` | check exit0；run exit0 | PASS | 21/21 | 0 |
| B-OLD | B / OLD | 32 / 789 | `fddc07ab0ed07d409e36533e842764bfaf09b00c5d485eef5429c002eb9b67c8` | `fddc07ab0ed07d409e36533e842764bfaf09b00c5d485eef5429c002eb9b67c8` | check exit0；run exit0 | PASS | 21/21 | 0 |
| A-NEW | A / NEW | 16 / 373 | `2433fe354f2bb210c3a3883c5b3fb4a742d32d2d336758dd89c7017d6fa46239` | `2433fe354f2bb210c3a3883c5b3fb4a742d32d2d336758dd89c7017d6fa46239` | 先 1 次 wrapper reject；check exit0；run exit0 | PASS | 21/21 | 0 |

- 每会话首版=终版（SHA 相同），无源码 debug 迭代；每会话 2 次产品调用（check+run），均在 `sealed/first.lfz` 上执行。
- `check` 两路 stdout/stderr 均空；`run` 两任务 stdout：
  - A：`{"count":2,"total":10}`，stdout SHA `96FF695C…24D32DC`
  - B：`{"count":2,"total":5}`，stdout SHA `B6C78DDF…633D39`
- A-NEW 的 ledger 第 1 条为 `reject: solution.lfz not found`（学生尚未创建文件，发生在任何产品调用前，不计产品调用）；随后正常封存/check/run。
- 转录 SHA 与 manifest 一致：A-OLD `ba899473651a4dd3dbb47788cdcb1de4b32abbd058d50f43754113b6485e4f26`、B-NEW `d2deaf6a31d8a6a7fb9b25e802204d8d6bc6d14afe716948cd9ae1ca915c0d6a`、B-OLD `3e29c40e723036cf23dcac06288686d26c8cbda6be5c6e25f5db1bee938f9291`、A-NEW `6042b43435607b2b2145b316b7ff61ac2e0c5595bde92dcf9ffd4874babf34cd`。
- wall 两种口径不可混写：

| session | wrapper 调用耗时和（manifest `usage.wall_seconds`） | 会话实际跨度（transcript `info.time`） |
|---|---:|---:|
| A-OLD | 2 s | 22.63 s |
| B-NEW | 2 s | 22.33 s |
| B-OLD | 2 s | 19.05 s |
| A-NEW | 9 s | 29.31 s |

  `2/2/2/9` 是 wrapper 两次产品调用耗时之和/取整，不是会话 wall；实际会话跨度 19.05–29.31 s，均远低于 1200 s。产品调用 2/2/2/2；debug 迭代 0。

### 3.1 执行顺序与运行次数（D1/D7）

- 抽签 bit=0 产生**派发列表** `A-OLD → B-NEW → B-OLD → A-NEW`；四个会话实际**并发**创建（约 15:19:25.8，12 ms 内），实际产品调用 wall 顺序为：
  `B-OLD 15:19:37/39` → `A-OLD 15:19:41/43`、`B-NEW 15:19:41/43` → `A-NEW 15:19:45(reject)/49/50`。
- **B-OLD 最先**，与抽签列表不同；因此不能声称顺序效应受控、无时间混杂或“按抽签顺序执行”。抽签只证明派发列表真实，不证明执行顺序。
- 每会话跑本任务 21 个 hidden case；hidden 共 42 个不同 case（A/B 各 21），四会话合计 **84 次 case 运行**（42 个不同 case × 同任务 2 会话；不是 42×4=168）。

## 4. 评分器 bug 与修复

- 第一次 `verify-run-01.log`（210 B，SHA `18A90CCAF1E84555C94DC16DA58C60438DC0CCFB96B8FD72552A4D62DB419530`）：
  `{"error":"TypeError: startswith first arg must be bytes or a tuple of bytes, not str","status":"FAIL"}`，exit 2，**未产生任何成绩**。
- 原因：评分器把 `bytes` 行与 `str` marker 直接 `startswith`。
- 修复：使用 `marker_bytes = marker.encode("utf-8")` 比较，再按字节切片解码；仅改评分器。
- 评分实际使用修复后 `verify.py`：25,649 B，SHA `B6564A4CAA8E1BF90992AE869B4E23FA7B451AE9601D42CC99CD60C4AFB085F4`。冻结回执/评分前版本为 25,557 B，SHA `BAA924F2B2504EF86E52C05C1DA837BDCC84EA560C704AB142A6398103F3A9ED`；两者差异仅为上述 marker bytes 修复（审计已逆向核对），不影响学生/题面/oracle/材料。
- 第二次 `verify-run-02.log`（23,918 B，SHA `B525D3354F024B078D96A9AAF9CF6841B721DA03BBC2F18A05EF3C112CB96E1D`）：`status PASS`，aggregate `sessions_pass=4/4`、`functional_pass=true`、`first_run_pass=4`、`field_misuse_total=0`。
- 修复不影响学生提交、题面、oracle、hidden 或材料；第二次是对同一批提交的重新评分，没有重跑学生。

## 5. 指标定义与限制

转录 `info.tokens` 实测（非 wrapper 估算）：

| session | input | output | reasoning | input+output+reasoning |
|---|---:|---:|---:|---:|
| A-OLD | 39,140 | 1,926 | 1,844 | 42,910 |
| B-NEW | 36,077 | 1,760 | 2,241 | 40,078 |
| B-OLD | 38,112 | 1,727 | 1,695 | 41,534 |
| A-NEW | 39,419 | 1,847 | 2,961 | 44,227 |

- **首跑 4/4**：首封存稿在公开 CSV 上首次产品 `run` exit0、stdout 精确等于业务 JSON+LF、stderr 空；首跑失败只作为指标，不单独判最终功能失败。
- **21/21**：每会话 10 CSV + 11 函数层 probe；函数层拒绝接受任意 LFZ 错误类（旧组 `fail` 的 AssertionError 也计拒绝），记录 `error_class`。
- **字段误用 0**：按评分器定义，拒绝 probe 返回 `ok=true` 或拒绝 CSV 返回 exit0/非空 stdout 才计数；本报告未另做逐行静态人工字段审计。
- **token 实测与超限（D2/D4）**：转录 `info.tokens` 显示四会话 input 分别 **39,140 / 36,077 / 38,112 / 39,419**，均 > 32,000；input+output+reasoning 为 **42,910 / 40,078 / 41,534 / 44,227**，也均 > 32k。output 1,695–2,961 < 6k，tool calls 9–12，agent steps 8–12 < 30，产品调用 2 < 6；**按累计口径超限项只有 token**。wrapper 未强制 token；token 来自转录 `info.tokens`（不是 wrapper 强制或评分器观测），功能/产品调用/wall 由评分/wrapper 记录。`verify.py` 的 `budget_ok` 只比较 manifest 中的配置上限（usage 里 token/tool/agent_steps 就是 cap），因此恒为 true，**不能作为预算合规证据**；本报告的 PASS 只代表功能/隐藏评分，不代表预算 PASS。
- **转录不是合法 JSON（D3）**：4/4 `transcripts/*.json` 用 `json.loads` 失败（`Expecting ',' delimiter`，字符位置 2543/2558/2578/2587）；`info` 可解析、messages 内容真实且已审计，但 manifest 绑定的是这些**损坏字节**的 SHA。本报告只把它们当 raw export 文本/人类可读证据，不冒称可解析 JSON；未改学生/hidden。
- **wrapper 非 OS 沙箱**：wrapper 强制产品调用/wall 并记录，但不能阻止绕过 wrapper 直接执行候选，也不能阻止程序读取任意文件；直接绕过属宿主审计/协议违规。本报告不声称无旁路。
- **hidden 非穷尽**：42 case 只覆盖 A/B 契约的共同矩阵，不是所有 CSV/字段/异常/性能场景；不能外推为“所有 Agent 都会正确”或“防错率提升”。四会话合计 84 次 case 运行（42 个不同 case × 同任务 2 会话），不是 42×4。

## 6. 未覆盖 / 不能宣称

- N=4 个案，未重复试验；无统计显著性、置信区间、因果或普遍提升。
- 仅 DeepSeek flash 一个模型；不跨模型比较历史 GPT 成绩，不宣称模型优劣。
- token 按累计口径四会话均超 32k；wrapper 未强制 token；不能宣称预算合规或完全受控。
- 四会话并发执行，实际产品调用顺序为 B-OLD 最先，非抽签列表；不能宣称顺序效应受控/无时间混杂。
- 4/4 transcript 不是合法 JSON；只能作 raw export/人类可读证据，不能直接机器解析。
- `verify.py` 的 `budget_ok` 只比较配置上限，恒 true；PASS 不含预算合规。
- wall `2/2/2/9` 是 wrapper 调用耗时和，不是会话 wall；会话实际跨度 19.05–29.31 s。
- 只有任务 A/B 同构订单 CSV；无其它领域、其它题面或更大样本。
- 只有本机 Windows 环境；无跨平台结论。
- hidden 42 case 非穷尽；未做任意 CSV 模糊测试、性能/内存/取消/资源终止测量。
- 首跑指标只用公开 CSV；hidden 首跑未单独统计。
- 本报告是作者侧结果报告；独立验收/verifier 结论仍未由本报告替代。

## 7. 证据路径

- Manifest：`Temp/T30-agent-eval/manifest.json`
- 转录：`Temp/T30-agent-eval/transcripts/{A-OLD,B-NEW,B-OLD,A-NEW}.json`
- 沙箱/ledger：`Temp/T30-agent-eval/sessions/<session>/`
- 评分原始：`Temp/T30-agent-eval/verify-run-01.log`、`verify-run-02.log`
- 隐藏 oracle：`docs/validation/t30-agent-eval/hidden/`
- 评分器：`docs/validation/t30-agent-eval/verify.py`
- Wrapper：`docs/validation/t30-agent-eval/student_wrapper.py`

## 附录：四个提交源码

### A-OLD（30 行）

```lfz
#42
fn summarizePaid(rows) {
    var count = 0
    var total = 0
    for row in rows {
        if type(row) != "struct" {
            fail("row must be a struct")
        }
        if !has("status", row) {
            fail("missing status field")
        }
        if !has("amount", row) {
            fail("missing amount field")
        }
        if type(row["status"]) != "string" {
            fail("status must be string")
        }
        if type(row["amount"]) != "string" {
            fail("amount must be string")
        }
        if row["status"] == "paid" {
            count += 1
            total += int(row["amount"])
        }
    }
    { count: count, total: total }
}
let rows = csvRead(argv()[0])
let summary = summarizePaid(rows)
print(jsonStringify(summary))
```

### B-NEW（18 行）

```lfz
#42
fn summarizeShipped(rows) {
    var count = 0
    var total = 0
    for row in rows {
        let {fulfillment: string, units: string} = row
        if fulfillment == "shipped" {
            count += 1
            total += int(units)
        }
    }
    let summary = {count: count, total: total}
    summary
}

let rows = csvRead(argv()[0])
let result = summarizeShipped(rows)
print(jsonStringify(result))
```

### B-OLD（32 行）

```lfz
#42
fn summarizeShipped(rows) {
    var count = 0
    var total = 0
    for row in rows {
        if type(row) != "struct" {
            fail("row is not a struct")
        }
        if !has("fulfillment", row) {
            fail("row missing fulfillment")
        }
        if !has("units", row) {
            fail("row missing units")
        }
        let f = row.fulfillment
        let u = row.units
        if type(f) != "string" {
            fail("fulfillment is not string")
        }
        if type(u) != "string" {
            fail("units is not string")
        }
        if f == "shipped" {
            count += 1
            total += int(u)
        }
    }
    { count: count, total: total }
}

let result = summarizeShipped(csvRead(argv()[0]))
print(jsonStringify(result))
```

### A-NEW（16 行）

```lfz
#42
fn summarizePaid(rows) {
    var count = 0
    var total = 0
    for row in rows {
        let {status: string, amount: string} = row
        if status == "paid" {
            count += 1
            total += int(amount)
        }
    }
    let result = { count: count, total: total }
    result
}
let rows = csvRead(argv()[0])
print(jsonStringify(summarizePaid(rows)))
```
