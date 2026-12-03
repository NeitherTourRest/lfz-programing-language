# T30 测试迁移独立复核（verifier）

> 复核对象：test-engineer 的 `docs/reports/T30-blackbox-migration.md`（55 项 T30 黑盒迁入默认 `lfz test` + 扩展 runner 保留）。
> 复核性质：verifier 独立黑盒复核，**只验证不修复**。作者自述不采信，全部结论以本报告所列实际命令与输出为准。
> 固定候选（未重建）：`Temp/T30/functional-candidate-01/lfz.exe`，1,209,344 B，SHA-256 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`。
> 时间：2026-12-03。本次只读交付物，另在项目内新增 `Temp/T30-migration-review/` 证据工件与本报；未改 `tests/`、`src/`、`docs/spec/`、需求、看板，未提交、未委派。

## 1. 结论

**GO（范围限“迁移真实性 / 旧用例保全 / 新增判别力 / 默认与扩展实跑”）。**

在固定候选 01 上，默认 `test` 两次均 **229/229、0 失败、exit 0**，逐例 path/verdict 两轮完全一致；扩展 runner **56/56、exit 0**；候选 SHA 前后不变。旧 182 条 **0 缺失、0 非 PASS、0 改名**；旧 `cases.json` 139 条 **逐项不变（仅追加 18）**；新增 47 条 **唯一、无重复计数、断言非空**，且字段 3 N+1 负控可证断言真实有判别力。未发现需开缺陷单的问题。

本 GO **不认证**：同宿主资源释放（`share_mode(0)`/Drop spy/句柄）、内部 8 KiB poll、取消时序、性能与 Agent 收益；这些仍归 Rust 同宿主测试与独立专项。

## 2. 验收清单与结论总表

| 编号 | 验收项 | 结论 | 关键证据 |
|---|---|---|---|
| V1 | 默认 `test --json` 两次：total=229/0 失败/exit0/逐例稳定 | **通过** | §3.1：run1/run2 均 `total 229 passed 229 failed 0 errored 0`、exit 0、`repeat_same True` |
| V2 | 候选 SHA 前后不变（未重建） | **通过** | §3.1、§3.2：`F95889A6…BEEA374` 前后一致 |
| V3 | 扩展 runner 56/56/exit0/SHA | **通过** | §3.2：`SUMMARY 56/56 FAIL 0 SHA_UNCHANGED true`，exit 0 |
| V4 | 旧 182 完整：0 缺失、0 非 PASS、0 改名 | **通过** | §3.3：`old_missing 0`、`old_nonpass 0`、`name_diffs 0`；并与迁移前 `legacy-blackbox-json.log` 182 条 path/verdict 全同 |
| V5 | 旧 `cases.json` 139 条逐项不变，仅追加 18 | **通过** | §3.4：`cases_old 139 cases_new 157 appended 18 prefix_equal True` |
| V6 | 新增 47 唯一、无重复计数、非空断言 | **通过** | §3.5：229 条 43+29+6+12+139，路径全唯一；29 脚本 assert 1–4 个、0 个弱断言/`check` 软断言 |
| V7 | 字段 3 N+1 判别例 + 原字段 1 例仍在 | **通过** | §3.6：两例均 PASS；字段 3 负控改字段 1 后真实 FAIL/exit1 |
| V8 | CSV 数据错误脚本侧 span（默认+扩展） | **通过** | §3.7：默认 `line==4 && col==23` 且逐字断言完整消息；扩展 14 例 `script_pos` 实测一致 |
| V9 | `--timeout-ms 0` 终止真实、未被 attempt 吞 | **通过** | §3.8：`ExecutionLimitError`/exit2、stderr 空（未打印吞没标记） |
| V10 | 未删断言/跳过/改 oracle 弱化 | **通过** | §3.9：29 脚本无弱断言、无 `check`；旧 55 case-spec 字段 0 差异；旧 21 扩展脚本字节一致 |
| V11 | 默认发现规则/负例 schema 限制如实说明 | **通过** | §3.10：与 `docs/tooling/runner-contract.md` §2/§3 一致；`fixtures` 不自动发现、18 负例仅登记错误类 |
| V12 | 未改 `src`/`spec`/需求；候选未重建 | **通过（有证据链限制）** | §3.11：迁移测试工件 mtime 均晚于 src/spec/需求；`tests/lfz` git 未改；候选 SHA 不变 |

## 3. 逐项证据

### 3.1 默认一键集合两次实跑

命令（项目根，`Temp/T30-migration-review/review_default.py` 内实际执行 `subprocess.run([cand,"test","--json"])`）：

```text
python -B Temp/T30-migration-review/review_default.py
sha_before F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374
run1 exit 0 t 0.64 {'total': 229, 'passed': 229, 'failed': 0, 'errored': 0, 'ok': True}
run2 exit 0 t 0.62 {'total': 229, 'passed': 229, 'failed': 0, 'errored': 0, 'ok': True}
sha_after F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374 unchanged True
repeat_same True 229 229
nonpass []
```

- 原始工件：`Temp/T30-migration-review/run1.stdout.json`、`run2.stdout.json`、`run1.stderr.txt`、`run2.stderr.txt`、`run1.meta.txt`、`run2.meta.txt`（两轮 stderr 内容相同，均为旧用例自身的 `print`/`dump`/`check 失败` 输出，非 runner 错误）。
- 两轮逐例 `(path, verdict)` 序列完全相同，无抖动。

### 3.2 扩展 runner 56/56

命令：

```text
python -B tests/t30_csv_cli.py --binary <cand> --output-dir Temp/T30-migration-review/ext-56
... (56 行 PASS)
SUMMARY 56/56 FAIL 0 SHA_UNCHANGED true report=...\Temp\T30-migration-review\ext-56\report.json
EXT_EXIT=0
sha_pre  F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374
sha_post F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374
```

`report.json` 内 `candidate_sha256_pre/post` 相同、`candidate_sha_unchanged: true`、`passed: 56`、`failed: 0`。用 `--output-dir` 隔离到新目录，未覆盖旧 `Temp/T30-blackbox/run-01/run-02` 证据。

### 3.3 旧 182 条完整保全

`Temp/T30-migration-review/review_default.py` 输出：

```text
baseline_total 182 after_total 229
old_missing 0 []
old_nonpass 0 []
new_extra 47
dupe_paths False
name_diffs 0
all_old_paths_present True
```

交叉核对迁移前候选目录中的 `Temp/T30/functional-candidate-01/legacy-blackbox-json.log`（`total=182 passed=182 failed=0`）：

```text
same_paths True n 182 182
only_in_base []  only_in_legacy []
verdict_diff []
```

旧 43 个 `tests/lfz/*.lfz` 未被修改：`git status --short -- tests/lfz` 输出为空。

### 3.4 旧 `cases.json` 只追加

对比 `git show HEAD:tests/cases.json` 与工作区文件（结构化 JSON 逐项比较）：

```text
cases_old 139 cases_new 157 appended 18
prefix_equal True
dup_new_paths 0
```

即旧 139 条 `path/name/expect` 全部原样保留，新增 18 条位于末尾，路径无重复。

### 3.5 新增 47 条的唯一性与断言非空

默认 229 条按目录分布（`Temp/T30-migration-review/run1.stdout.json`）：

```text
total 229
tests/lfz 43
tests/csv 29
tests/fixtures/t30/record 6
tests/fixtures/t30/csv_neg 12
other tests/fixtures 139
all unique True
```

43（旧自动发现）+139（旧清单）+29（新自动发现）+18（新清单负例）=229；`new_extra 47` 且路径全唯一，无重复计数。

29 个 `tests/csv/*.lfz` 静态扫描（`scan_assertions.py`）：每个脚本 `assert` 数 1–4 个，**0 个常量弱断言**（`assert(true/1/0/"")`），**0 个 `check()` 软断言**，无 TODO/skip 指令（`test_csv_group_skip.lfz` 的 “skip” 是被测 CSV 的未匹配行语义，不是跳过用例）。

追加的 18 条负例：18/18 文件存在且 `expect.error` 均为 12 个合法错误类之一；路径相对发现根 `tests/` 正确。抽查直接运行 4 条，均真实以声明类退出 2 且消息具体：

```text
rd_width.lfz            -> ValueError  （记录 2，行 2，字节列 1，字段 1，字节偏移 21：字段数不匹配：期待 3，得到 2）
grp_empty.lfz           -> ValueError  （记录 1，行 1，字节列 1，字段 1，字节偏移 0：缺少标题记录）
record_missing_error.lfz-> FieldError  （结构体没有字段 'x'）
record_tag_error.lfz    -> SyntaxError （记录解构不支持类型标签：array）
```

### 3.6 字段 3 N+1 判别力（负控）

- 原字段 1 例仍在：`tests/csv/test_csv_limit_n1_field1.lfz` 断言 `记录 2，行 2，字节列 16777217，字段 1，字节偏移 16777237`。
- 新增字段 3 例：`tests/csv/test_csv_limit_n1_field3.lfz` 运行时生成 `region,amount,status\n` + `x`×(CAP−6) + `,1,paid`，第 3 字段 `paid` 的 `d` 恰为首个超限字节（字节列 16777217），期望 **字段 3**、offset 16777237。

实跑交付脚本：`PASS`、exit 0。为证明断言不是空转，另在 `Temp/` 写一次性负控 `probe_field3_wrong.lfz`（同样输入，但把期望改成“字段 1”）：

```text
=== delivered field3 ==={"ok":true,...,"verdict":"PASS"} exit=0
=== wrong-field probe ==={"ok":false,...,"verdict":"FAIL","error":"AssertionError","message":"断言失败：probe_wrong_field_should_fail",...} exit=1
```

即由字段 1 改字段 3 会让断言真实失败——断言确实校验字段序号，具备判别力。同时 `Temp/t30_mig_limit_n1_field3.csv` 实测 `16,777,239` 字节，证明 16 MiB 输入真实生成、未被跳过。

扩展 runner 第 56 例 `R142-limit_n1_field3-csv_read` 固定 oracle `pos=(16777237, 2, 16777217, 2, 3)`，`script_pos=(2,12)`；实测消息含 `…字段 3，字节偏移 16777237…`。

### 3.7 CSV 数据错误脚本侧 span

- 默认：`tests/csv/test_csv_read_error_span.lfz` 对 `"a,b\nx\n"` 断言 `error.line == 4 && error.col == 23`，并逐字断言完整消息 `CSV 错误（记录 2，行 2，字节列 1，字段 1，字节偏移 4）：字段数不匹配：期待 2，得到 1`。该例在 229 中 PASS。
- 扩展：`tests/t30_csv_cli.py` 对 14 个 CSV 数据错误案例加 `script_pos`（`csv_read`=line 2 col 12，`csv_group`=line 2 col 14），`run_one` 第 216–219 行实际比对 `(payload.line,payload.col)`；报告实测 `R142-width-csv_read`=(2,12)、`R142-width-csv_group`=(2,14)，与 oracle 一致，56/56 PASS。

### 3.8 `--timeout-ms 0` 终止

扩展案例 `R144-attempt-timeout`：脚本 `csv_termination.lfz` 为

```lfz
#42
let r = attempt(() => csvRead(argv()[0]))
print("BAD_TERMINATION_SWALLOWED")
```

以 `flag=("--timeout-ms","0")` 运行，期望 `ExecutionLimitError`/exit2。实测 `observed.exit=2`、`error=ExecutionLimitError`、`message=执行时间上限已到`、**stderr 为空**（未打印 `BAD_TERMINATION_SWALLOWED`），说明终止未被 `attempt` 吞掉，PASS。

### 3.9 无删断言/跳过/改 oracle 弱化

- **旧 55 例**：`Temp/T30-blackbox/run-02-fixture-fixed/case-spec.json`（55）与新 `ext-56/case-spec.json`（56）逐字段比较，共享 55 例的 `id/script/oracle/data/value/error/reason/pos/flag` **0 差异**；新增字段仅为 `script_pos`（14 例，属**加强**）。
- **旧扩展脚本**：`tests/fixtures/t30/ext/*` 21 个文件与 `docs/validation/t30-blackbox/*` **21/21 字节哈希一致**（无 only_old/only_new/hash_diff）。
- **旧 139 清单**：前缀结构相等（§3.4），无改名/改期望。
- **旧 43 脚本**：git 未改（§3.3）。
- **新增 29 脚本**：断言非空且具体（§3.5），无弱断言/软检查。

### 3.10 默认发现与负例 schema 限制如实说明

`docs/tooling/runner-contract.md` §2/§3 规定：默认根 `tests/`、跳过 `fixtures` 目录；`cases.json` 仅支持 `path`/`name`/`expect.error`。核对：

- 18 个新负例位于 `tests/fixtures/t30/**`（不自动发现），只经清单登记，每条仅 `expect.error`；
- 29 个正例/边界脚本位于自动发现的 `tests/csv/`；
- 精确 span/消息断言放在 LFZ 脚本（`attempt` 错误对象的 `line/col/message`）与扩展 runner，未在 `cases.json` 伪造 schema 外字段。

迁移报告 §3、§8 对此限制的说明与实际一致，未夸大。

### 3.11 未改 src/spec/需求、候选未重建

- `git status --short` 显示 `src/`、`docs/spec/`、`REQUIREMENTS.md` 相对 HEAD 有修改，但这些是 T30 功能实现的既存改动（此前已记录，候选 01 于 13:24 构建）。本次迁移工件（`tests/cases.json` 14:27、`tests/fixtures/t30` 14:26、`tests/csv` 14:31、`tests/t30_csv_cli.py` 14:30、迁移报告/证据 14:31 UTC）均晚于 `src/*.rs` 最大 mtime（14:23:43）、`docs/spec/*.md`（06:52）、`REQUIREMENTS.md`（14:22），支持迁移未再改这些文件。
- `tests/lfz/*.lfz`（43）git 无改动；旧审计与 `run-01/run-02` 证据未被覆盖。
- 候选可执行文件 mtime 13:24，均早于迁移测试工件；本次复核所有运行前后 SHA 恒为 `F95889A6…BEEA374`，未重建。

> 证据链限制：工作区没有“迁移前 src 快照”可做字节级前后 diff。上述为 mtime 先后关系 + 候选 SHA 不变 + `tests/lfz` git 未改 + 迁移报告未声明改 src 的组合证据；足以支持“无证据表明迁移改了 src/spec/需求”，但不是密码学级的全量前后比对。

## 4. 缺陷单汇总

**无。** 本次复核未发现旧用例缺失、断言弱化、空断言、跳过、oracle 改动或计数重复。

## 5. 回归记录

本切片此前未登记产品缺陷；本次为迁移首验，无“修复后复验”项。以下既有缺口仍维持原状态、不因本次 GO 改变：

| 项目 | 状态 | 说明 |
|---|---|---|
| 同宿主资源释放 / Drop spy / `share_mode(0)` | 未在本次范围 | CLI/进程退出不能证明，归 Rust 同宿主与独立专项 |
| 内部 8 KiB poll / 取消优先级 / 时序 | 未在本次范围 | 归 Rust 定向测试 |
| 性能 / Agent 收益 | 未在本次范围 | 未授权、未测量 |

## 6. 残余风险（不阻塞 GO）

1. **默认负例仅断言错误类**：受 `cases.json` schema 限制，18 条默认负例只校验类名；精确位置/消息由 1 条默认 span 脚本与扩展 14 例承担，未覆盖全部 18 条的坐标。低风险，已在报告 §3/§8 如实披露。
2. **旧 runner 代码无归档副本**：旧 55 例 runner 源码未单独留存，无法对旧 runner 做字节级复算；但旧 55 的 `case-spec` 完整保留，且新 runner 对旧 55 的 oracle 字段 0 差异、14 例仅新增 `script_pos`，判别力未降。
3. **迁移前 src 快照缺失**：见 §3.11，证据链为 mtime + SHA + git 未改，非字节级前后比对。
4. **固定候选与当前 src 不完全同步**：候选 01 构建于 13:24，之后 `src` 仍有 T30-05D 测试设施改动（候选未重建）。本复核只对固定候选成立；正式发布需重建后全套复验。
5. **脚本固定写 `Temp/t30_mig_*` 文件名**：并发运行可能互相覆盖；单进程串行重复运行无影响。非评分项。

## 7. 未覆盖 / 边界

- 本报告只认证 T30 迁移的真实性、旧用例保全、新用例判别力、默认与扩展实跑；不认证产品资源释放、内部 poll、取消时序、性能、Agent 收益。
- 候选为 `Temp/T30/functional-candidate-01/lfz.exe` 固定字节；换候选需重跑并更新 expected SHA。
- 默认 `test` 须在仓库根执行（旧用例 `Temp/...` 与新夹具 `tests/fixtures/...` 均按 cwd 解析），与 runner 契约一致。

## 8. 证据路径

| 路径 | 内容 |
|---|---|
| `Temp/T30-migration-review/run1.stdout.json` / `run1.meta.txt` / `run1.stderr.txt` | 默认 `test --json` 第 1 轮：229 例、exit0、SHA |
| `Temp/T30-migration-review/run2.*` | 默认 `test --json` 第 2 轮（逐例一致） |
| `Temp/T30-migration-review/ext-56/report.json` + `raw/` | 扩展 runner 56 例报告与逐例原始流 |
| `Temp/T30-migration-review/review_default.py` | 默认两轮 + 旧 182/cases 前缀比对脚本 |
| `Temp/T30-migration-review/analyze_cases.py` / `compare_ext.py` / `compare_case_spec.py` / `scan_assertions.py` | 新增 18 条、旧 55 映射、旧 55 oracle、断言扫描复核脚本 |
| `Temp/T30-migration-review/probe_field3_wrong.lfz` | 字段 3 断言的错误期望负控（FAIL/exit1） |
| `Temp/T30-migration/baseline-182.json`、`Temp/T30/functional-candidate-01/legacy-blackbox-json.log` | 迁移前 182 基线（本次独立交叉核对） |
| `Temp/T30-blackbox/run-02-fixture-fixed/{report.json,case-spec.json}` | 迁移前 55 例证据 |
| `Temp/t30_mig_limit_n1_field1.csv` / `..._field3.csv` / `t30_mig_limit_n.csv` | 运行时生成的真实 16 MiB 输入（16,777,238/16,777,239 B） |
