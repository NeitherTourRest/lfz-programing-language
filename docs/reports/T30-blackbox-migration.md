# T30 黑盒迁移报告：55 项进程黑盒 → 默认一键集合（2026-12-03）

> 范围：把 T30 的 55 项进程级黑盒按 `docs/tooling/runner-contract.md` 的真实发现规则迁入默认 `lfz test`，保留 `tests/t30_csv_cli.py` 作为 R-142 扩展进程验收；并补 verifier 审计建议的“首个超限字节在后续字段”判别例与 CSV 数据错误的脚本侧 span 断言。
>
> 性质：作者（test-engineer）自测与迁移记录，不是 verifier / P9 独立验收；不认证同宿主资源释放、内部 poll、取消时序或性能。
>
> 候选（未覆盖、未重建）：`Temp/T30/functional-candidate-01/lfz.exe`，1,209,344 字节，SHA-256 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`。迁移实跑前后 SHA 一致。
>
> 未改动：`src/`、`docs/spec/`、`.opencode/team/REQUIREMENTS.md`、`TEAM_BOARD.md`；`tests/cases.json` 既有 139 条原样保留（仅追加）。旧审计 `docs/reports/T30-blackbox-audit.md` 与旧 `Temp/T30-blackbox/run-01/run-02` 原始证据**未覆盖**。

## 1. 结论与真实数字

| 入口 | 命令 | 结果 | exit |
|---|---|---|---|
| 默认一键（迁移前基线） | `& $candidate test --json` | **182 / 182 PASS，0 FAIL，0 ERROR** | 0 |
| 默认一键（迁移后） | `& $candidate test` | **229 / 229 PASS，0 FAIL，0 ERROR** | **0** |
| 默认一键（机器可读，复跑） | `& $candidate test --json` | `total=229 passed=229 failed=0 errored=0`，两次逐例 path/verdict 相同 | 0 |
| R-142 扩展进程验收 | `python -B tests/t30_csv_cli.py --binary $candidate` | **56 / 56 PASS，0 FAIL**，候选 SHA 前后一致 | **0** |

- **默认用例真实新增 47 个**：29 个自动发现 `.lfz`（`tests/csv/`）+ 18 条 `tests/cases.json` 夹具用例；**不是**把旧 182 成绩冒充新增。
- 旧 182 用例**全部保留**：迁移后 229 中，旧 182 条逐条仍在且全部 PASS；`tests/cases.json` 旧 139 条 JSON 内容与 `HEAD` 逐项完全一致（仅文件末尾追加新条目并补一个分隔逗号）；`tests/lfz/*.lfz` 旧 43 个文件 `git status` 未显示任何修改。
- **0 产品失败、0 未运行**；未发现需开缺陷单的产品缺陷。4 个首次失败的历史归因仍以旧审计为准，本迁移未重跑、未改写。

## 2. 迁移后的目录与发现规则

runner 契约 §2：默认发现根 `tests/`，递归 `*.lfz`，**跳过任何名为 `fixtures` 的目录**；`cases.json` 只声明 `expect` / `name`，负例必须放非自动发现处。

| 新位置 | 是否默认发现 | 用途 |
|---|---|---|
| `tests/csv/*.lfz`（29） | **是** | 自包含正例/边界：记录解构 4、CSV 读取 8、聚合 12、配置/值错误 3、16MiB 限额 3 等；运行期只写 `Temp/t30_mig_*.csv` |
| `tests/fixtures/t30/data/*.csv`（23） | 否（数据夹具） | 小体积确定性 CSV 输入；含 BOM/双 BOM/CRLF/裸 CR/非法 UTF-8/8KiB 长键/溢出数据 |
| `tests/fixtures/t30/record/*.lfz`（6 负例 + 1 模块正例依赖） | 否 | 记录解构错误经 `cases.json` 登记；`record_module_dep.lfz` 为模块依赖 |
| `tests/fixtures/t30/csv_neg/*.lfz`（12） | 否 | CSV 数据错误（`csvRead` ×6、`csvGroupSum` ×6）经 `cases.json` 登记 |
| `tests/fixtures/t30/ext/*.lfz`（21） | 否 | R-142 扩展进程验收脚本（argv 驱动），只由 `tests/t30_csv_cli.py` 显式运行 |

**为什么不把 21 个 argv 脚本放自动发现域**：它们依赖 `argv()[0]` 与进程级 `--timeout-ms 0` / `check` / `repl`，直接作为默认用例会在无 argv 时失败；因此默认集合改用自包含脚本覆盖同一语言行为，argv 脚本保留在 `fixtures` 下供扩展 runner 使用。

### 2.1 新旧文件映射

| 旧（暂存） | 新（默认/扩展） | 说明 |
|---|---|---|
| `docs/validation/t30-blackbox/{20 脚本 + 1 模块依赖}` | `tests/fixtures/t30/ext/` 同名 21 文件 | 逐字节复制（SHA-256 全部一致），供 `tests/t30_csv_cli.py` |
| `tests/t30_csv_cli.py` 内 `fixture()` 配方 | `tests/fixtures/t30/data/*.csv` + `tests/csv/test_csv_read_*.lfz` | 读取类正例改为自包含脚本 + 已提交小夹具 |
| `docs/validation/t30-blackbox/record_*.lfz` | `tests/csv/test_record_{four_types,atomic,capture,module}.lfz` + `tests/fixtures/t30/record/*` | 正例自包含；6 个错误例经 `cases.json` |
| `docs/validation/t30-blackbox/csv_*.lfz` | `tests/csv/test_csv_group_*.lfz`、`test_csv_limit_*.lfz` | 聚合/限额改为自包含断言 |
| 旧暂存目录 | 保留只读，未删除 | 旧审计/旧报告的路径仍可追溯 |

## 3. `tests/cases.json` 变更

- 变更前：139 条；变更后：**157 条**（+18）。
- 追加内容：记录解构错误 6 条（`TypeError` / `FieldError` / `SyntaxError` ×3）、CSV 数据错误 12 条（`csvRead`/`csvGroupSum` × 6 类，均 `ValueError`）。
- **旧 139 条逐项 JSON 相等**（含 path/name/expect），验证脚本 `Temp/T30-migration/verify_preservation.py` 输出 `old prefix byte-equal in JSON: True`。
- **schema 能力限制（重要）**：runner 契约 §3 的 `cases.json` 只支持 `path` / `name` / `expect.error`（错误类），**不支持期望行号/列号/消息/CSV 数据位置**。因此：
  - 18 条负例只登记**错误类**；
  - 精确的脚本侧 span 与 CSV 位置断言放在 LFZ 脚本自身（`attempt` 错误对象含 `class/message/line/col/traceback`）与扩展 runner 中，不在 `cases.json` 伪造 schema 外字段。

## 4. 审计建议的两项补强

### 4.1 “后续字段溢出”判别例（新增）

审计 §4.2 指出：修正后只保留“首个超限字节在字段 1”，丢失了对字段计算的判别力。本次**同时保留字段 1 并新增字段 3**：

| 用例 | 输入记录长度 | 首个超限字节 | 期望/实测位置 |
|---|---|---|---|
| 字段 1（保留） | CAP+1 | 字段 1 的 `x` | record 2, line 2, byte-column 16777217, **field 1**, offset 16777237 |
| **字段 3（新增）** | CAP+1 | 字段 3 的 `d`（`paid` 末字符） | record 2, line 2, byte-column 16777217, **field 3**, offset 16777237 |

- 默认集合：`tests/csv/test_csv_limit_n1_field1.lfz`、`tests/csv/test_csv_limit_n1_field3.lfz` 在运行时生成 16MiB 输入到 `Temp/`，用 `attempt` 捕获并断言 `class == "ValueError"` 及**完整 CSV 位置子串**（`记录 2，行 2，字节列 16777217，字段 N，字节偏移 16777237`）。
- 扩展 runner：新增第 56 例 `R142-limit_n1_field3-csv_read`，固定 oracle `pos=(16777237, 2, 16777217, 2, 3)`；原 `R142-limit_n1-*` 字段 1 用例保留。实测 JSON：`...字段 3，字节偏移 16777237...`。

### 4.2 CSV 数据错误的脚本侧 span

- 默认集合：`tests/csv/test_csv_read_error_span.lfz` 用 `attempt(() => csvRead(p))` 捕获数据错误，断言 `error.line == 4 && error.col == 23`，并逐字断言完整消息（含 CSV 数据位置）。
- 扩展 runner：对全部 14 个 CSV 数据错误案例新增 `script_pos` 断言（`csv_read` = line 2 col 12，`csv_group` = line 2 col 14）；`case-spec.json` 记录该字段。实测 `R142-width-csv_read` / `csv_group` 的脚本 span 分别为 `(2,12)` / `(2,14)`，与 oracle 一致。
- 现状：`cases.json` 无 span 字段，故默认负例仍只断言类；精确 span 由脚本/扩展 runner 承担，已在 §3 说明。

## 5. 真实命令与输出

均在项目根目录执行，候选显式绝对路径，未使用 PATH 上的 `lfz`。

### 5.1 迁移前基线（182）

```powershell
$cand = (Resolve-Path 'Temp/T30/functional-candidate-01/lfz.exe').Path
& $cand test --json
# exit 0
# {"ok":true,"total":182,"passed":182,"failed":0,"errored":0,...}
```

### 5.2 迁移后默认一键（229）

```powershell
& $cand test
# exit 0
# PASS 行 229 条；FAIL/ERROR 行 0 条
# 汇总：共 229 个用例，通过 229，失败 0，错误 0
```

机器可读（连续两次）：

```text
run1: exit=0 total=229 passed=229 failed=0 errored=0
run2: exit=0 total=229 passed=229 failed=0 errored=0
repeatable_same_paths_and_verdicts True 229 229
```

原始输出：`Temp/T30-migration/default-plain-console-utf8.log`（UTF-8，229 行 PASS + 汇总）、`after-default.json`、`after-default-run2.json`。

### 5.3 R-142 扩展进程验收（56）

```powershell
python -B tests/t30_csv_cli.py --binary $cand
# exit 0
# SUMMARY 56/56 FAIL 0 SHA_UNCHANGED true report=...\Temp\T30-blackbox\report.json
# 同一命令连续两次均 56/56、exit 0；候选 SHA 前后一致
```

隔离复跑（不覆盖旧证据目录）：

```powershell
python -B tests/t30_csv_cli.py --binary $cand --output-dir Temp/T30-migration/ext-56
# exit 0；SUMMARY 56/56 FAIL 0 SHA_UNCHANGED true
```

runner 自身现在也在执行前后对候选做 SHA-256：`candidate_sha256_pre == candidate_sha256_post`，不一致则以非零退出。逐例原始 stdout/stderr/json 在默认 `Temp/T30-blackbox/raw/` 或显式 `--output-dir` 的 `raw/` 下；默认模式的 `raw/`、`sources/` 可重复覆盖（只覆盖该 runner 自己的输出，不动 `run-01-as-is/`、`run-02-fixture-fixed/`、`audit-verifier-20261203/`）。

### 5.4 候选身份

```text
before = F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374
after  = F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374
```

## 6. 旧用例保全核对

| 核对项 | 结果 | 证据 |
|---|---|---|
| `tests/cases.json` 旧 139 条 | JSON 逐项相等 | `verify_preservation.py` → `old prefix byte-equal in JSON: True` |
| 旧 182 条在迁移后 | 0 缺失、0 非 PASS | `baseline-182.json` vs `after-default.json` |
| `tests/lfz/*.lfz`（43） | 未修改 | `git status --short -- tests` 仅 `M tests/cases.json` 与新增未跟踪目录 |
| 旧审计与旧原始流 | 未覆盖 | `T30-blackbox-audit.md`、`Temp/T30-blackbox/run-01-as-is/`、`run-02-fixture-fixed/` 原样 |
| 产品源码 | 本任务未改一行 | `src/` 的未提交改动是 T30 既有实现，不属本任务；候选 SHA 前后一致 |

## 7. 覆盖映射（55 旧进程例 → 新入口）

| 旧组（数量） | 默认集合覆盖 | 扩展 runner 保留 |
|---|---|---|
| R141 记录解构正例（4） | `tests/csv/test_record_*`（4） | 是 |
| R141 记录解构错误（6） | `cases.json` + `tests/fixtures/t30/record/*`（6） | 是（含精确 line/col） |
| R141 `check` / REPL（2） | 否（默认 runner 无该入口） | 是（唯一入口） |
| R142 读取正例（7） | `test_csv_read_*`（8，含 span 例） | 是 |
| R142 双入口数据错误（14） | `csv_neg/*`（12，类）+ 默认 span 例 | 是（全部 14，含 CSV 位置与脚本 span） |
| R142 恰 N（1） | `test_csv_limit_n.lfz` | 是 |
| R142 N+1 字段 1（2） | `test_csv_limit_n1_field1.lfz` | 是 |
| **R142 N+1 字段 3（新增）** | `test_csv_limit_n1_field3.lfz` | **是（第 56 例）** |
| R143 聚合正例/等价/管道/遮蔽（12 场景） | `test_csv_group_*`（10 文件；BOM/CRLF 复用 orders 断言） | 是 |
| R143 值错误（5） | 3 个脚本覆盖（missing-column / integer errors / intermediate overflow） | 是 |
| R143 配置错误（3） | `test_csv_group_config_errors.lfz` | 是 |
| R144 全局终止（1） | 否（默认 runner 无 `--timeout-ms`） | 是（唯一入口），仅外部可见终止 |

**合计**：旧 55 + 新增字段 3 = **扩展 56**；默认新增 47 条用例组（29 自动 + 18 清单）。

## 8. 未覆盖 / 边界（不夸大）

1. `check --json` 非执行、REPL 会话动态查名、`--timeout-ms 0` 全局终止仍只能由扩展 runner 覆盖；默认 `lfz test` 不提供这些入口。
2. 同宿主资源（`share_mode(0)`、Drop spy、句柄释放）、内部 8KiB poll、取消优先级仍归 Rust 与独立 verifier；CLI/进程退出不能证明。
3. 默认脚本中的 `tests/fixtures/...` 路径按 runner 契约以 **cwd（仓库根）** 解析；一键命令须在仓库根执行（旧用例的 `Temp/...` 同样如此）。
4. 16MiB 输入不提交，运行时生成于项目内 `Temp/`；重复运行覆盖同名文件，无跨用例共享状态。
5. 本报告不构成发布/性能认证；未构建、未提交、未委派。
6. `tests/REPORT.md` 与 `tests/coverage-matrix.md` 保持 2026-12-01 历史快照，**本轮不改写**；T30 迁移后的当前计数与证据以本报告及 `Temp/T30-migration/` 为准。

## 9. 证据路径

| 路径 | 内容 |
|---|---|
| `Temp/T30-migration/baseline-182.json` | 迁移前 182 例逐例结果 |
| `Temp/T30-migration/after-default.json` / `after-default-run2.json` | 迁移后 229 例逐例结果（两次） |
| `Temp/T30-migration/default-plain-console-utf8.log` | 非 `--json` 全量控制台输出（UTF-8，229 PASS） |
| `Temp/T30-migration/ext-56/report.json` + `raw/` | 56 例扩展报告与逐例 stdout/stderr/json（显式 `--output-dir`） |
| `Temp/T30-blackbox/report.json` + `raw/` | 直接 `python -B tests/t30_csv_cli.py --binary $cand` 的 56 例报告与原始流（新模式可重复，不覆盖旧 `run-01/02`/audit 目录） |
| `Temp/T30-migration/migration-evidence.json` | 候选 SHA、计数、新旧映射、新文件清单与 SHA-256 |
| `Temp/T30-migration/verify_preservation.py` | 旧 139 条 JSON 相等、旧 182 条 0 缺失核对 |
| `Temp/T30-migration/make_fixtures.py` / `make_neg_scripts.py` | 确定性生成数据夹具与负例脚本（可重建） |
| `tests/t30_csv_cli.py` | R-142 扩展 runner（显式 `--binary`、前后 SHA、56 例、脚本 span） |
| `tests/csv/`、`tests/fixtures/t30/` | 默认新用例、数据夹具、负例与扩展脚本 |
