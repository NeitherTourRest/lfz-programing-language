# T30 55 项新黑盒独立审计（verifier）

> 审计对象：test-engineer 对固定功能候选 01 的 55 项 T30 黑盒执行结果，以及首次 4 个失败后的夹具/runner 修正。
>
> 审计性质：只验证、不修复。本报告不重做全量设计审阅，不认证同宿主资源释放、内部 poll、取消时序或性能。
>
> 候选（未覆盖、未重建）：`Temp/T30/functional-candidate-01/lfz.exe`，1,209,344 字节，SHA-256 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`，`lfz 1.4.0`。
>
> 审计工件：`Temp/T30-blackbox/audit-verifier-20261203/`（一次性脚本 `run_audit.py`、独立重生成的输入、逐例 stdout/stderr/json、`audit.json`）。未修改 `src/`、`tests/`、`docs/validation/`、他人报告或看板；无提交、无委派。

## 0. 两闸门结论

| 闸门 | 结论 | 一句话依据 |
|---|---|---|
| G1 证据真实性 | **GO** | 两轮 55 例的原始流、exit、输入、源码快照逐例重算 SHA 全部一致；独立重跑 10 个案例与 run-02 原始流逐字节相同；候选运行前后 SHA 不变。唯一残余是旧 runner 文件未归档、其 before-SHA 无法独立复算（见 §4.1）。 |
| G2 夹具修正合规 | **GO** | `.class` 确为 LFZ 保留字，改字符串键是修夹具而非改业务断言；`limit_n1` 只改输入字节使首个超限 byte 落在字段 1，oracle 值未改（两轮 case-spec 55 例完全相同）；未删断言、未跳过案例。残余是“后续字段溢出”场景不再覆盖（见 §4.2）。 |

**对作者结论的独立判断：** “run-02 55/55 真实、首次 4 个失败均为夹具/runner 缺陷、0 产品失败、oracle 未改” **在本报告证据范围内成立**。但 55/55 仅证明该固定候选的 CLI 外部可见行为，**不能**证明同宿主资源释放/内部 poll/取消时序。

## 1. 候选身份与运行前后 SHA

| 检查 | 结果 | 证据 |
|---|---|---|
| 候选 SHA-256 | `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374` | `Get-FileHash` 实测；`candidate-pre-run.json` / `candidate-post-run.json` |
| 候选字节数 | 1,209,344 | `Get-Item .Length` 实测 |
| 版本 | `lfz 1.4.0` | `--version` |
| 审计运行前后 SHA | 前后同为 `f95889…a374`，`sha_unchanged: true` | `Temp/T30-blackbox/audit-verifier-20261203/audit.json` |

审计脚本显式使用绝对路径 `Temp/T30/functional-candidate-01/lfz.exe`，未使用 PATH 上的 `lfz`，未构建、未覆盖候选。

## 2. G1 证据真实性：逐层复核（不采信汇总 JSON 自述）

### 2.1 两轮汇总与原始文件

| 运行 | report 计数 | 原始文件 | 重算 SHA 不符 | report-only / raw-only ID |
|---|---|---|---|---|
| `run-01-as-is` | 51 PASS / 4 FAIL / 55 | 55 stdout + 55 stderr + 55 json + 1 stdin = 166 | 0 | 无 / 无 |
| `run-02-fixture-fixed` | 55 PASS / 0 FAIL / 55 | 166 | 0 | 无 / 无 |

复核方法：对每个 `<ID>.json` 读取其 `stdout_sha256`/`stderr_sha256`，重算对应 `<ID>.stdout`/`<ID>.stderr` 字节哈希；并逐例核对 `report.json` 的 `observed.exit`/`observed.stdout`/`observed.stderr` 与原始流一致。结果：**0 处不符**。

`summary.json` 的 55 行 `run01`/`run02` 状态与两份 `report.json` 逐例一致（0 处不符）。

### 2.2 输入与源码快照

| 项 | run-01 | run-02 | 结论 |
|---|---|---|---|
| `case-spec.json` | 55 例 | 55 例 | **完全相同**（含全部 oracle 期望值/位置） |
| `source-sha256.json` | 21 文件 | 21 文件 | 仅 `record_atomic.lfz`、`csv_overflow.lfz` 两处哈希不同；快照实际字节重算与清单 0 不符 |
| `input-sha256.json` | 25 输入 | 25 输入 | 仅 `limit_n1` 不同；其余 24 个输入字节完全相同；目录内实际 `*.csv` 重算与清单 0 不符 |

独立按契约公式重新生成输入，结果与两轮清单/实际文件逐字节一致：

| 输入 | 字节 | SHA-256 | 与清单 |
|---|---|---|---|
| `limit_n.csv` | 16,777,238 | `d246e0e0…b6dbab90c` | 两轮相同 |
| `limit_n1.csv`（首次旧夹具） | 16,777,239 | `7ce29d66…c49a84ff` | 与 run-01 相同 |
| `limit_n1.csv`（修正后） | 16,777,239 | `50cea53c…b2684acaf9` | 与 run-02 相同 |

### 2.3 首次 4 个失败的原始输出（保留原文）

- `R141-atomic`：exit 2，`SyntaxError`，`line 13, col 37`，`这里期待 字段名，但得到 'class'`。
- `R143-intermediate-overflow`：exit 2，`SyntaxError`，`line 3, col 43`，同消息。
- `R142-limit_n1-csv_read`：exit 2，`ValueError`，`CSV 错误（记录 2，行 2，字节列 16777217，字段 3，字节偏移 16777237）：记录超过 16777216 字节上限`。
- `R142-limit_n1-csv_group`：同上，脚本 span 为 `line 2, col 14`。

以上与 `run-01-as-is/raw/<ID>.stdout` 原文一致。

### 2.4 独立重跑（显式固定候选）

使用本审计自己生成的输入（非导入作者夹具函数），显式绝对路径启动候选；每例保存 stdout/stderr/json。结果与 run-02 原始流**逐字节相同**（同路径同脚本时）：

| 案例 | exit | 关键观测 | 与 run-02 原始流 |
|---|---|---|---|
| `R141-atomic` | 0 | stderr `record_atomic_ok` | 逐字节相同 |
| `R143-intermediate-overflow` | 0 | stderr `{"class":"OverflowError",...}` | 逐字节相同 |
| `R142-limit_n1-csv_read`（新夹具） | 2 | 字段 1，字节偏移 16777237 | 逐字节相同 |
| `R142-limit_n1-csv_group`（新夹具） | 2 | 字段 1，字节偏移 16777237 | 逐字节相同 |
| `R142-limit-n`（恰 N） | 0 | stderr `limit_n_ok` | 逐字节相同 |
| `R144-attempt-timeout`（`--timeout-ms 0`） | 2 | stdout `ExecutionLimitError`，stderr 空，无 `BAD_TERMINATION_SWALLOWED` | 逐字节相同 |
| `R142-read-quotes`（普通） | 0 | `[{"amount":"5","region":"e\"f","status":"paid"}]` | 逐字节相同 |
| `R143-group-i64_ends`（普通） | 0 | `{"hi":9223372036854775807,"lo":-9223372036854775808}` | 逐字节相同 |
| `limit_n1_old-csv_read`（旧夹具，补充） | 2 | 字段 **3**，字节偏移 16777237 | 与 run-01 原始流逐字节相同 |
| `limit_n1_old-csv_group`（旧夹具，补充） | 2 | 字段 **3**，字节偏移 16777237 | 与 run-01 原始流逐字节相同 |

旧夹具补充重跑证明：产品按“首个超限 byte 所在字段”计算，字段 3 是正确结果，不是产品回归；原失败确为 oracle 与夹具不一致。

## 3. G2 夹具修正合规

### 3.1 `.class` → `["class"]`：语法要求，不是改业务断言

- `docs/spec/syntax.md` §2.6（194–197 行）：`class` 属“未来保留（当前使用即 `SyntaxError`）”；关键字/未来保留字**不能作点访问字段名**，需要保留字为键时用字符串键 `r["self"]` / `{ "self": v }`。
- `docs/spec/T30-contract.md` §6：attempt error 形状字段名为 `class`，故只能 `error["class"]` 访问。
- 独立最小探针：
  - 失败 attempt 后 `print(r.error.class)` → exit 2，`SyntaxError`，`这里期待 字段名，但得到 'class'`。
  - 同一失败 attempt 后 `print(r.error["class"])` → exit 0，stderr `TypeError`。
- 脚本 diff 只有访问形式：`r.error.class` → `r.error["class"]`（`record_atomic.lfz`）、`result.error.class` → `result.error["class"]`（`csv_overflow.lfz`）。`assert(calls == 1)`、`assert(a == 9)`、`assert(result.ok == false && ... == "OverflowError")`、`print` 等**全部保留**。
- 结论：首次 F1/F2 是夹具自身语法错误，不是产品失败；修正后仍断言同一错误类，**未降低 oracle**。

### 3.2 `limit_n1` 字段位置：夹具对齐，oracle 未改

- 契约 §4.1：`CSV_MAX_RECORD_BYTES=16777216`，按逻辑记录原始语法字节计费，终止 LF 不计；§6 表：`RecordLimit` 位置为“首个超限 byte”。
- 旧夹具 `header + x*(CAP-6) + ",1,paid\n"`：记录长 CAP+1，首个超限 byte 是字段 3 的 `d`（字节列 16777217、偏移 16777237）。产品实测字段 3，**符合契约**。
- 新夹具 `header + x*(CAP+1) + "\n"`：记录长 CAP+1，首个超限 byte 在字段 1（字节列 16777217、偏移 16777237）。产品实测字段 1。
- 未改 oracle：run-01 与 run-02 的 `case-spec.json` **55 例完全相同**；`R142-limit_n1-*` 的固定 `pos=(16777237, 2, 16777217, 2, 1)` 在两轮一致。当前 runner 重新执行 `cases()` 归一化后与 run-02 `case-spec.json` 完全一致。
- 未删断言/未跳过：55 个唯一 ID 全在，无 skip 字段/逻辑；run-02 有 55×3+1 个原始流，全部 PASS。
- 结论：修正使夹具与“未改的固定位置 oracle”一致，且两者都满足契约；**oracle 未降低，断言未删除，案例未跳过**。

### 3.3 CLI 错误 JSON 键与 runner 断言

- 实测错误 JSON 键为 `ok`、`error`、`message`、`file`、`line`、`col`、`traceback`；**无 `error_class`**。
- `tests/t30_csv_cli.py` 中 `error_class` 出现次数 **0**；`payload.get("error")` 使用 1 处，按实际键断言错误类。首次 4 个失败均不是键名问题（2 个 SyntaxError、2 个 CSV 位置不一致）。

### 3.4 未冒充资源/内部 poll 证据

- 报告 §1/§5 明确写“同宿主资源证据仍缺失”，`share_mode(0)`、Drop spy、内部 8KiB poll、attempt 返回前释放句柄、取消优先 deadline 均归 Rust/独立 verifier；`R144` 只声明外部可见终止。test-engineer STATUS 同样写“资源同宿主/内部 poll/取消时序仍未证明”。**未发现把 CLI 结果冒充同宿主资源证据的表述。**

### 3.5 未迁入默认测试发现 / 未改旧 182

- `tests/` 下 `.lfz` 文件数 **182**（未增加）；21 个 T30 `.lfz` 全在 `docs/validation/t30-blackbox/`。
- `git status --short -- tests/cases.json tests/REPORT.md tests/coverage-matrix.md` 为空；`git diff --stat -- tests` 为空；`tests/` 下新增仅 `?? tests/t30_csv_cli.py`（Python runner，不进 `.lfz` 发现）。
- 结论：未迁入默认发现，未改旧 182 用例/REPORT/覆盖矩阵。

## 4. 缺陷/反例与残余风险

本次未发现需要开产品缺陷单的问题。以下为审计残余与覆盖率提示，**不构成两闸门 NO-GO**：

1. **旧 runner 文件未归档（G1 残余）**：`fixture-fixes.json` 声称 before-SHA `5AE2A79B…77D6`，但仓库/`Temp` 中无该版本副本；按“仅改 `limit_n1` 夹具”的描述做 4 种合理重建，均未得到该 SHA（重建日志 `Temp/T30-blackbox/audit-verifier-20261203/runner_before_reconstruct.log`）。可独立确认的是：run-01 实际输入为旧夹具 SHA `7ce29d66…`，run-01 原始失败输出与旧夹具行为一致；当前 runner SHA=`2CCF957D…` 与 run-02 证据一致；两轮 case-spec 完全相同。故“oracle 未改”有行为证据，但“旧 runner 仅改这一处”只能依赖作者自述 + 行为一致性，无法做字节级 diff。
2. **`limit_n1` 后续字段溢出场景不再覆盖（G2 残余）**：旧夹具实际覆盖了“首个超限 byte 落在字段 3”的场景，产品结果正确；修正后只保留字段 1 场景。建议另加一条“溢出落在后续字段”的错误例（作者报告 §7.3 已提出），以保留对字段计算的判别力。
3. **恰 N 仅 csvRead 覆盖**：`R142-limit-n` 只经 `csvRead`；`csvGroupSum` 的恰 N 成功路径未单列（N+1 两入口已覆盖）。
4. **CSV 数据错误的脚本侧 span 未断言**：对 5 元组 `pos` 的 CSV 错误，runner 断言 CSV 数据位置、错误类、原因，但不核对 `payload.line/col` 的脚本调用点；R141 的 2 元组错误则核对了脚本 span。属既有覆盖边界，不是本次修正引入。
5. **同宿主资源/内部 poll/取消时序、旧 182/REPL/fmt 回归、性能**：不在本批范围，报告已如实声明；本次审计亦未重跑。

## 5. 审计结论

- **G1 证据真实性：GO。** 两轮 55 例的逐例输出、exit、输入、源码快照真实存在且互相一致；独立重跑与原始流逐字节吻合；候选前后 SHA 不变。旧 runner before-SHA 未归档是可披露的残余，不影响对 55/55 与 4 个失败归因的判断。
- **G2 夹具修正合规：GO。** 两个 `.class` 修正是规范要求的语法形式修正；`limit_n1` 只改输入字节以匹配未改的契约 oracle；无 oracle 降级、无断言删除、无案例跳过；CLI 错误键与 runner 断言一致；未冒充资源证据；未迁入默认测试集、未改旧 182。
- **总体：** 在本报告覆盖范围内，test-engineer 的“run-02 55/55、0 产品失败、oracle 未改”可被采信；55/55 **不等于**同宿主资源/内部 poll/取消时序验收，相关项仍须 Rust 同宿主测试与独立 verifier 专项。

## 6. 证据路径

| 路径 | 内容 |
|---|---|
| `Temp/T30-blackbox/audit-verifier-20261203/audit.json` | 候选前后 SHA、独立生成输入 SHA、逐例重跑 exit/流 SHA |
| `Temp/T30-blackbox/audit-verifier-20261203/` 下 `*.stdout` / `*.stderr` / `*.json` | 本审计逐例原始流 |
| `Temp/T30-blackbox/audit-verifier-20261203/run_audit.py` | 一次性验证脚本（不属于交付物） |
| `Temp/T30-blackbox/audit-verifier-20261203/runner_before_reconstruct.log` | 旧 runner before-SHA 4 种重建尝试（均 no-match，记录残余） |
| `Temp/T30-blackbox/run-01-as-is/`、`run-02-fixture-fixed/` | 作者两轮 report/case-spec/sources/inputs/raw |
| `Temp/T30-blackbox/fixture-fixes.json`、`summary.json` | 修正记录与汇总（已逐项复核） |
| `docs/spec/syntax.md` §2.6、`docs/spec/T30-contract.md` §3–§6、`.opencode/team/REQUIREMENTS.md` R-142–R-144 | 判据 |
