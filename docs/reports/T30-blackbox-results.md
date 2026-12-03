# T30 公开黑盒 55 例实跑结果（2026-12-03）

> 范围：本报告只记录 `test-engineer` 对固定功能候选 01 的**黑盒执行**。它不是 verifier/P9 独立验收，不证明同宿主资源释放/内部轮询/取消时序，也不替代性能测窗。
>
> 候选（未覆盖、未重建）：
> `D:\XUE\2026fall\Program Design\lfz-programing language design\Temp\t30-csv-agent-guard\Temp\T30\functional-candidate-01\lfz.exe`
> 1,209,344 字节；SHA-256 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`；`lfz 1.4.0`。
> 运行前后 SHA 一致（`Temp/T30-blackbox/candidate-pre-run.json`、`candidate-post-run.json`）。

## 1. 结论

| 执行 | 命令 | exit | PASS | FAIL | 未运行 |
|---|---|---|---|---|---|
| 首次按暂存状态实跑（保留失败） | `run-01-as-is` | **1** | **51/55** | **4/55** | 0 |
| 仅修正测试夹具后复跑（oracle 未改） | `run-02-fixture-fixed` | **0** | **55/55** | **0/55** | 0 |

- **4 个首次失败全部归类为测试夹具/runner 缺陷，不是产品失败**；没有向 core-dev / runtime-dev 提交产品缺陷单。逐条归因见 §3。
- 修正只涉及测试自己的 runner/脚本/输入夹具，**没有修改任何期望值（oracle）**；修正记录与前后 SHA 见 `Temp/T30-blackbox/fixture-fixes.json`。
- 最终对固定候选的黑盒结论：**55/55 通过，0 产品失败，0 未运行**。16MiB 成功边界与 N+1 拒绝、`--timeout-ms 0` 的全局终止均实际执行。
- 资源同宿主证据仍缺失：`share_mode(0)`、Drop spy、内部 poll、attempt 返回前释放句柄等**不在本报告结论内**，按 plan/contract §5.1、§8.5 交 Rust 与独立 verifier。

## 2. 实际命令与退出码

所有命令均在项目根目录
`D:\XUE\2026fall\Program Design\lfz-programing language design\Temp\t30-csv-agent-guard`
执行；输出目录均为项目内新建目录，未覆盖旧文件。

### 2.1 候选身份与 CLI JSON 键核对

```powershell
& "Temp/T30/functional-candidate-01/lfz.exe" --version
# lfz 1.4.0 ; exit 0
(Get-FileHash "Temp/T30/functional-candidate-01/lfz.exe" -Algorithm SHA256).Hash
# F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374
```

实测错误 JSON 键为 `ok`、`error`、`message`、`file`、`line`、`col`、`traceback`；**不是 `error_class`**。现有 runner 的 `run_one` 使用 `payload.get("error")`，与本批实测一致；首次 4 个失败不是键名问题。runner 没有为此改断言。

### 2.2 首次执行（按暂存状态，保留失败日志）

```powershell
python -B tests/t30_csv_cli.py --binary "D:\XUE\2026fall\Program Design\lfz-programing language design\Temp\t30-csv-agent-guard\Temp\T30\functional-candidate-01\lfz.exe" --output-dir "Temp/T30-blackbox/run-01-as-is"
# exit 1
# SUMMARY 51/55 FAIL 4 report=...\Temp\T30-blackbox\run-01-as-is\report.json
```

首次原始控制台日志：`Temp/T30-blackbox/run-01-console.log`。逐例原始流：`run-01-as-is/raw/<ID>.stdout|.stderr|.json`（REPL 另有 `.stdin`）。首次输入/脚本 SHA：`run-01-as-is/input-sha256.json`、`source-sha256.json`。

### 2.3 首次失败后的夹具修正（只改测试自己的夹具）

| 文件 | 修正前 SHA-256 | 修正后 SHA-256 | 修正内容 |
|---|---|---|---|
| `tests/t30_csv_cli.py` | `5AE2A79B31063597F29F7AC63C9DC128366976DED530062AAB76AA1020BF77D6` | `2CCF957DC2034B4D3EAE9E17E0E7FFCAE8B9273FED6AE5D37F37A970BA6711CD` | `limit_n1` 夹具改为让第 CAP+1 字节落在字段 1；oracle 未改 |
| `docs/validation/t30-blackbox/record_atomic.lfz` | `f9f20c425fc1eb3e7a66dec2df8da34994bf091aafaa14e1e526ff11b94a91c5` | `363406f3820519d8c717bcde23cf9d3941470aa62d0e355910695d8ce2aac892` | `r.error.class` → `r.error["class"]` |
| `docs/validation/t30-blackbox/csv_overflow.lfz` | `b63b62da7dc69f0afc50a7fa9a9b98b7c1aeb7b3af3775bdbaa8beb0f88c358d` | `5c412a2eac21076bcded2e878735c0a2953367271147e7bd1ee40f5a55449db5` | `result.error.class` → `result.error["class"]` |

`limit_n1` 输入夹具前后均为 16,777,239 字节，但内容不同：首次 `7ce29d66…`（溢出在字段 3），修正后 `50cea53c…`（溢出在字段 1）。**没有修改任何 oracle 值**；详见 `fixture-fixes.json`。

### 2.4 修正后复跑

```powershell
python -B tests/t30_csv_cli.py --binary "D:\XUE\2026fall\Program Design\lfz-programing language design\Temp\t30-csv-agent-guard\Temp\T30\functional-candidate-01\lfz.exe" --output-dir "Temp/T30-blackbox/run-02-fixture-fixed"
# exit 0
# SUMMARY 55/55 FAIL 0 report=...\Temp\T30-blackbox\run-02-fixture-fixed\report.json
```

复跑控制台日志：`Temp/T30-blackbox/run-02-console.log`。逐例原始流：`run-02-fixture-fixed/raw/<ID>.stdout|.stderr|.json`（REPL 另有 `.stdin`）。

### 2.5 运行后身份复核

```powershell
(Get-FileHash "Temp/T30/functional-candidate-01/lfz.exe" -Algorithm SHA256).Hash
# F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374
(Get-Item "Temp/T30/functional-candidate-01/lfz.exe").Length
# 1209344
```

`candidate-post-run.json` 记录 `candidate_sha_unchanged_since_pre_run: true`。未构建、未覆盖 `functional-candidate-01`、未调用 `target` 可能重编的版本。

## 3. 首次失败逐条归因（4 例，均为夹具/runner 缺陷，0 产品缺陷）

### F1 `R141-atomic`

- **最小复现**（本次新写的最小探针，已实跑）：
  ```lfz
  #42
  let r = attempt(() => 1)
  print(r.error.class)
  ```
  `lfz check --json` → exit 2；`lfz run --json` → exit 2：
  `{"ok":false,"error":"SyntaxError","message":"这里期待 字段名，但得到 'class'","line":3,"col":15,...}`
- **首次用例实际**：exit 2，`SyntaxError`，`line 13, col 37`，`message=这里期待 字段名，但得到 'class'`；证据 `run-01-as-is/raw/R141-atomic.stdout`。
- **契约条款**：`docs/spec/syntax.md` §2.6 —— `class` 是保留 token，不能作字段名；字段访问需 `IDENT` 或字符串下标。`docs/spec/T30-contract.md` §6 的 attempt error 形状字段名是 `class`，只能通过 `error["class"]` 访问。
- **期望 vs 实际**：测试夹具期望程序成功并输出 `record_atomic_ok`；实际因夹具自身写了非法 `.class` 而在运行前 SyntaxError。
- **归因/owner**：测试夹具缺陷，owner = test-engineer；**不计产品失败**。
- **修正/回归**：脚本改为 `r.error["class"]`；run-02 PASS，输出 `record_atomic_ok`。

### F2 `R143-intermediate-overflow`

- **最小复现**：同上，`#42` 后写 `print(r.error.class)` 即检查期 SyntaxError；本次探针 `Temp/T30-blackbox/probes/fixture-class-min.lfz` 已实跑。
- **首次用例实际**：exit 2，`SyntaxError`，`line 3, col 43`，`message=这里期待 字段名，但得到 'class'`；证据 `run-01-as-is/raw/R143-intermediate-overflow.stdout`。
- **契约条款**：同 F1；另外 `T30-contract.md` §4/§6 要求中间 checked_add 溢出为 `OverflowError`，由 `attempt` 捕获。
- **期望 vs 实际**：测试夹具期望 `attempt` 捕获 `OverflowError` 并输出该错误；实际先因 `.class` 语法错误失败。
- **归因/owner**：测试夹具缺陷，owner = test-engineer；**不计产品失败**。
- **修正/回归**：脚本改为 `result.error["class"]`；run-02 PASS，输出 `{"class":"OverflowError",...}`（见 §4 表）。

### F3/F4 `R142-limit_n1-csv_read` / `R142-limit_n1-csv_group`

- **最小复现**：首次 `run-01-as-is/limit_n1.csv`（16,777,239 字节，SHA `7ce29d66…`）+
  `docs/validation/t30-blackbox/csv_read.lfz` 或 `csv_group.lfz`：
  ```powershell
  & "Temp\T30\functional-candidate-01\lfz.exe" run --json "docs\validation\t30-blackbox\csv_read.lfz" -- "Temp\T30-blackbox\run-01-as-is\limit_n1.csv"
  ```
  实际：exit 2，`ValueError`，
  `CSV 错误（记录 2，行 2，字节列 16777217，字段 3，字节偏移 16777237）：记录超过 16777216 字节上限`。
- **契约条款**：`T30-contract.md` §4.1（`CSV_MAX_RECORD_BYTES=16777216`，逻辑记录原始语法字节计费，N+1 前拒绝）与 §6（`CsvData` 固定位置：record/line/byte-column/field/offset，`RecordLimit` 定位首个超限 byte）。
- **期望 vs 实际**：首次 runner oracle 期望 `record 2, line 2, byte-column 16777217, field 1, offset 16777237`；实际 `field 3`。首次夹具把记录构造为 `x*(CAP-6) + ",1,paid\n"`，第 CAP+1 个记录字节落在 `paid` 的最后一个字符，**字段 3 才是契约要求的首个超限 byte 所在字段**；实际字段 3 正确，runner 的固定 oracle 与夹具不一致。
- **归因/owner**：runner/夹具缺陷，owner = test-engineer；**不计产品失败**。首次的字段 3 观测保留为证据，不当作产品 bug。
- **修正/回归**：把 `limit_n1` 夹具改为 `x*(CAP+1)`，使首个超限 byte 落在字段 1；oracle 保持 `(offset 16777237, line 2, col 16777217, record 2, field 1)` 不变。run-02 两入口均 PASS，实际消息为
  `CSV 错误（记录 2，行 2，字节列 16777217，字段 1，字节偏移 16777237）：记录超过 16777216 字节上限`。

## 4. 55 例逐例摘要

说明：CLI `--json` 把程序 `print` 业务输出重定向到 **stderr**，stdout 仅为 `{"ok":true}`；成功业务断言在 stderr。`check`/`repl` 是单独入口。`oracle` 列：`stdout`=业务输出、`error`=exit2/JSON 错误、`attempt`=LFZ `attempt` 捕获、`attempt_config`=配置错误 attempt 形状、`limit_n`=恰 N 字节成功、`check`/`repl` 为独立入口。

| ID | oracle | run-01 | run-02 | run-02 关键观测 |
|---|---|---|---|---|
| `R141-four` | stdout | PASS | PASS | exit0; stderr=record_four_types_ok |
| `R141-atomic` | stdout | FAIL | PASS | exit0; stderr=record_atomic_ok |
| `R141-capture` | stdout | PASS | PASS | exit0; stderr=record_capture_ok |
| `R141-module` | stdout | PASS | PASS | exit0; stderr=record_module_ok |
| `R141-source` | error | PASS | PASS | exit2; TypeError @line 2:1; 记录解构需要 struct 实例，得到 int |
| `R141-missing` | error | PASS | PASS | exit2; FieldError @line 2:6; 结构体没有字段 'x' |
| `R141-type` | error | PASS | PASS | exit2; TypeError @line 2:6; 记录解构字段 'x' 期待 int，得到 float |
| `R141-duplicate` | error | PASS | PASS | exit2; SyntaxError @line 2:14; 记录解构重复绑定：x |
| `R141-tag` | error | PASS | PASS | exit2; SyntaxError @line 2:9; 记录解构不支持类型标签：array |
| `R141-var` | error | PASS | PASS | exit2; SyntaxError @line 2:5; 这里期待 变量名，但得到 '{' |
| `R142-read-orders` | stdout | PASS | PASS | exit0; stderr=[{"amount":"12","region":"东","status":"paid"},{"a… |
| `R142-read-bom` | stdout | PASS | PASS | exit0; stderr=[{"amount":"12","region":"东","status":"paid"},{"a… |
| `R142-read-crlf` | stdout | PASS | PASS | exit0; stderr=[{"amount":"12","region":"东","status":"paid"},{"a… |
| `R142-read-double_bom` | stdout | PASS | PASS | exit0; stderr=[{"amount":"12","status":"paid","﻿region":"东"},{"… |
| `R142-read-multiline` | stdout | PASS | PASS | exit0; stderr=[{"amount":"5","region":"east\nwest","status":"pa… |
| `R142-read-quotes` | stdout | PASS | PASS | exit0; stderr=[{"amount":"5","region":"e\"f","status":"paid"}] |
| `R142-read-only_header` | stdout | PASS | PASS | exit0; stderr=[] |
| `R143-group-orders` | stdout | PASS | PASS | exit0; stderr={"东":10} |
| `R143-group-bom` | stdout | PASS | PASS | exit0; stderr={"东":10} |
| `R143-group-crlf` | stdout | PASS | PASS | exit0; stderr={"东":10} |
| `R143-group-only_header` | stdout | PASS | PASS | exit0; stderr={} |
| `R143-group-skip` | stdout | PASS | PASS | exit0; stderr={"x":1} |
| `R143-group-i64_ends` | stdout | PASS | PASS | exit0; stderr={"hi":9223372036854775807,"lo":-9223372036854775808} |
| `R143-group-zero` | stdout | PASS | PASS | exit0; stderr={"x":0} |
| `R143-group-no_match` | stdout | PASS | PASS | exit0; stderr={} |
| `R143-group-eight_k` | stdout | PASS | PASS | exit0; stderr={"xxx…（8192 个 x）…":3} |
| `R143-equivalence` | stdout | PASS | PASS | exit0; stderr={"东":10} |
| `R143-pipe` | stdout | PASS | PASS | exit0; stderr={"东":10} |
| `R143-shadow` | stdout | PASS | PASS | exit0; stderr=shadow_ok |
| `R142-empty-csv_read` | error | PASS | PASS | exit2; ValueError @line 2:12; CSV 错误（记录 1，行 1，字节列 1，字段 1，字节偏移 0）：缺少标题记录 |
| `R142-empty-csv_group` | error | PASS | PASS | exit2; ValueError @line 2:14; CSV 错误（记录 1，行 1，字节列 1，字段 1，字节偏移 0）：缺少标题记录 |
| `R142-blank_header-csv_read` | error | PASS | PASS | exit2; ValueError @line 2:12; CSV 错误（记录 1，行 1，字节列 8，字段 2，字节偏移 7）：标题不能为空 |
| `R142-blank_header-csv_group` | error | PASS | PASS | exit2; ValueError @line 2:14; CSV 错误（记录 1，行 1，字节列 8，字段 2，字节偏移 7）：标题不能为空 |
| `R142-duplicate-csv_read` | error | PASS | PASS | exit2; ValueError @line 2:12; CSV 错误（记录 1，行 1，字节列 15，字段 3，字节偏移 14）：标题重复 |
| `R142-duplicate-csv_group` | error | PASS | PASS | exit2; ValueError @line 2:14; CSV 错误（记录 1，行 1，字节列 15，字段 3，字节偏移 14）：标题重复 |
| `R142-width-csv_read` | error | PASS | PASS | exit2; ValueError @line 2:12; CSV 错误（记录 2，行 2，字节列 1，字段 1，字节偏移 21）：字段数不匹配：期待 3，得到 2 |
| `R142-width-csv_group` | error | PASS | PASS | exit2; ValueError @line 2:14; CSV 错误（记录 2，行 2，字节列 1，字段 1，字节偏移 21）：字段数不匹配：期待 3，得到 2 |
| `R142-bare_cr-csv_read` | error | PASS | PASS | exit2; ValueError @line 2:12; CSV 错误（记录 2，行 2，字节列 9，字段 3，字节偏移 29）：裸 CR 非法，必须使用 LF 或 CRLF |
| `R142-bare_cr-csv_group` | error | PASS | PASS | exit2; ValueError @line 2:14; CSV 错误（记录 2，行 2，字节列 9，字段 3，字节偏移 29）：裸 CR 非法，必须使用 LF 或 CRLF |
| `R142-bad_utf8-csv_read` | error | PASS | PASS | exit2; ValueError @line 2:12; CSV 错误（记录 2，行 2，字节列 3，字段 2，字节偏移 23）：不是合法 UTF-8 |
| `R142-bad_utf8-csv_group` | error | PASS | PASS | exit2; ValueError @line 2:14; CSV 错误（记录 2，行 2，字节列 3，字段 2，字节偏移 23）：不是合法 UTF-8 |
| `R142-limit_n1-csv_read` | error | FAIL | PASS | exit2; ValueError @line 2:12; CSV 错误（记录 2，行 2，字节列 16777217，字段 1，字节偏移 16777237）：记录超过 16777216 字节上限 |
| `R142-limit_n1-csv_group` | error | FAIL | PASS | exit2; ValueError @line 2:14; CSV 错误（记录 2，行 2，字节列 16777217，字段 1，字节偏移 16777237）：记录超过 16777216 字节上限 |
| `R142-limit-n` | limit_n | PASS | PASS | exit0; stderr=limit_n_ok |
| `R143-missing-column` | error | PASS | PASS | exit2; ValueError @line 2:14; CSV 错误（记录 1，行 1，字节列 1，字段 1，字节偏移 0）：标题缺少字段：status |
| `R143-bad_amount` | attempt | PASS | PASS | exit0; stderr={"class":"ValueError",...}（字段不是合法 i64 十进制整数） |
| `R143-max_plus` | attempt | PASS | PASS | exit0; stderr={"class":"ValueError",...}（字段不是合法 i64 十进制整数） |
| `R143-min_minus` | attempt | PASS | PASS | exit0; stderr={"class":"ValueError",...}（字段不是合法 i64 十进制整数） |
| `R143-intermediate-overflow` | attempt | FAIL | PASS | exit0; stderr={"class":"OverflowError",...}（CSV 求和超出 i64 范围） |
| `R143-config-missing` | attempt_config | PASS | PASS | exit0; stderr={"class":"ValueError",...}（CSV 配置缺少字段：whereField） |
| `R143-config-extra` | attempt_config | PASS | PASS | exit0; stderr={"class":"ValueError",...}（CSV 配置含多余字段：z） |
| `R143-config-wrong-type` | attempt_config | PASS | PASS | exit0; stderr={"class":"TypeError",...}（CSV 配置字段 'whereField' 必须是 string，得到 int） |
| `R144-attempt-timeout` | error | PASS | PASS | exit2; ExecutionLimitError @line 2:1; 执行时间上限已到 |
| `R141-check-only` | check | PASS | PASS | exit0; {"ok":true,"mode":"check","executed":false} |
| `R141-repl-global` | repl | PASS | PASS | exit0; stdout=REPL_T30_OK |

### 4.1 覆盖数量对照

| 组 | 计划 | 实跑 |
|---|---|---|
| R141 记录解构（4 正常 + 6 错误 + 2 check/repl） | 12 | 12 |
| R142 CSV 读取（7 读 + 14 双入口错误 + 1 恰 N） | 22 | 22 |
| R143 聚合（9 组 + 3 等价/管道/遮蔽 + 5 值错误 + 3 配置错误） | 20 | 20 |
| R144 全局终止 | 1 | 1 |
| **合计** | **55** | **55** |

### 4.2 16MiB 与终止项的实跑证据

- `R142-limit-n`：输入 `limit_n.csv` 16,777,238 字节（header 21 + 逻辑记录恰 16,777,216 + LF），exit 0，stderr `limit_n_ok`；证明恰 N 字节记录成功。
- `R142-limit_n1-csv_read` / `csv_group`：输入 16,777,239 字节（逻辑记录 16,777,217 字节），两入口 exit 2，均报 `ValueError`，位置 `record 2, line 2, byte-column 16777217, field 1, byte offset 16777237`，reason `记录超过 16777216 字节上限`；证明 N+1 首超限字节被拒绝且两入口一致。
- `R144-attempt-timeout`：`run --json ... --timeout-ms 0` 实际 exit 2，stdout `{"ok":false,"error":"ExecutionLimitError",...}`，stderr 为空；**没有输出** `BAD_TERMINATION_SWALLOWED`，证明该外部场景下 attempt 没有吞掉全局 ExecutionLimitError。该结论**不包含**内部取消优先级/资源释放时序。

### 4.3 原始证据完整性

- `run-01-as-is/raw`：55 个 `.stdout` + 55 个 `.stderr` + 55 个 `.json` + 1 个 `.stdin`（REPL）= 166 个流文件。
- `run-02-fixture-fixed/raw`：同样 166 个流文件；另有 `input-sha256.json`、`source-sha256.json`、`case-spec.json`、`report.json`。
- 所有原始 stdout/stderr 按严格 UTF-8 解码；每个 `.json` 记录 args/cwd/exit/stdin/stdout/stderr SHA-256。
- 16MiB 输入不入库，仅存在于项目内 `Temp/T30-blackbox/run-*/`；SHA 与字节数已记录在各自 `input-sha256.json`。

## 5. 未覆盖 / 不能由 CLI 证明的范围

1. **同宿主资源**：`share_mode(0)` 故障/占用、Drop spy、打开句柄在 `attempt` 返回前释放、内部 8KiB poll 顺序、取消优先 deadline、native 不扣 steps 等，均未由本 CLI 黑盒证明；按 `T30-contract.md` §5.1、§8.5 归 Rust 同宿主测试与独立 verifier。不得用“进程退出/删除文件”冒充释放证据。
2. **R144 只是外部可见终止**：证明 `--timeout-ms 0` 下全局 `ExecutionLimitError` 不被 attempt 吞掉；不证明内部 poll/取消时序。
3. **未迁入默认测试发现**：21 个 `.lfz` 仍在 `docs/validation/t30-blackbox/`，未迁入 `tests/`；未修改旧 `tests/cases.json`、`tests/REPORT.md`、`tests/coverage-matrix.md`；未跑旧 182/REPL/fmt 回归（这些属于候选既有证据，不是本批 55 例结果）。
4. **未做**：构建、提交、性能测窗、同题比较、P9 验收结论。
5. **staging 脚本修正**：本批只改了两个自身 LFZ 脚本和 runner 的 `limit_n1` 夹具；没有改产品源码、spec、需求、看板或他人文件。

## 6. 证据清单

| 路径 | 内容 |
|---|---|
| `Temp/T30-blackbox/candidate-pre-run.json` | 运行前候选路径/字节数/SHA/版本/runner SHA/git HEAD |
| `Temp/T30-blackbox/candidate-post-run.json` | 运行后候选 SHA 复核与 `candidate_sha_unchanged_since_pre_run: true` |
| `Temp/T30-blackbox/run-01-console.log` | 首次 as-is 完整控制台输出（exit 1，51/55） |
| `Temp/T30-blackbox/run-01-as-is/` | 首次 `report.json`、`case-spec.json`、`sources/`、`input-sha256.json`、`source-sha256.json`、`raw/` |
| `Temp/T30-blackbox/run-02-console.log` | 夹具修正后完整控制台输出（exit 0，55/55） |
| `Temp/T30-blackbox/run-02-fixture-fixed/` | 复跑 `report.json`、`case-spec.json`、`sources/`、`input-sha256.json`、`source-sha256.json`、`raw/` |
| `Temp/T30-blackbox/fixture-fixes.json` | 4 个首次失败对应的夹具修正、前后 SHA、`oracle_values_changed: false`、`product_failures_found: 0` |
| `Temp/T30-blackbox/summary.json` / `case-summary.md` | 两次执行逐例 PASS/FAIL 汇总与 55 例摘要 |
| `Temp/T30-blackbox/probes/fixture-class-min.lfz` | `.class` 非法字段访问的最小复现探针 |
| `Temp/T30-blackbox/probe-fixtures/` | `limit_n1`/`overflow` 的本地探针输入（非正式证据） |

## 7. 下一步建议

1. 由 team-lead 复核本报告与 `run-01`/`run-02` 原始流；若认可“4 个首次失败均为夹具问题、0 产品缺陷”的归因，再授权把暂存 LFZ/runner 迁入 `tests/fixtures/` 与默认发现，并按 runner 契约重跑全量 `lfz test` 后更新 `REPORT.md`/覆盖矩阵。
2. 同宿主资源/取消时序另立 Rust/独立 verifier 见证任务；不要用本报告替代。
3. 若 team-lead 认为 `limit_n1` 首次字段 3 的观测也应成为正式用例，可另加一条“溢出落在后续字段”的正例/错误例；本次未改 oracle，只修正了夹具使其匹配未改的固定位置 oracle。

## 迁移注记（2026-12-03）

55 例已按 runner 契约迁入默认 `lfz test`：默认 **229/229 PASS、exit 0**（旧 182 + 新 47）；扩展 runner 路径更新并增至 **56/56 PASS、exit 0、SHA 前后一致**。新增字段 3 判别例（首个超限字节在 `paid` 的 `d`，record 2/line 2/byte-column 16777217/**field 3**/offset 16777237），原字段 1 例保留；CSV 数据错误的脚本侧 span 用默认 `attempt` 用例与扩展 runner `script_pos` 断言。旧 182 与旧证据未改，详见 `docs/reports/T30-blackbox-migration.md`。
