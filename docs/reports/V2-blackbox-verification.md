# V2 候选 01 黑盒/回归独立验收报告（verifier）

> 日期：2026-12-04 19:04 ｜ 分支 `v2-language-identity`（HEAD `75faa0d`）
> 角色：verifier（模拟助教，只验证不修复）
> 被测对象：`Temp/V2/candidate-01/lfz.exe`
> 字节：**1,484,288 B** ｜ SHA-256：**`fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552`**
> 方式：全部结论基于本机实跑（Windows）；未修改 src/tests/spec/需求/看板/app/docs；一次性验证脚本与临时工件在 `Temp/V2-verifier-audit/`；未提交/未委派。

---

## 0. 结论

**GO（可交付，附低危文档残余）**。任务书 6 项要求全部通过；候选 01 的 248/248、旧 229 零回归、3 条 `expect.stdout` 硬断言、`bug-20261204-01` 关闭、T30 CSV 56/56、Rust 824 均**独立复现成立**。
唯一须修正项是**文档计数表述**（多处写“47+172”，实际构成为 47 lfz + 29 csv + 172 = 248），属低危、不影响任何测试判定与候选二进制；已列 §7 缺陷单 `bug-20261204-V2-01`（建议 owner=test-engineer）。

| 任务项 | 结论 | 证据引用 |
|---|---|---|
| 1. 两次 `--json` 248/248、0 fail/0 err、exit0、path/verdict 稳定；构成核对 | **通过**（构成表述需订正） | §2 |
| 2. 三个 `expect.stdout` golden 真实通过；`test_enum` attempt FieldError 断言真实 | **通过** | §3、§4 |
| 3. 旧 229 全在、仅 test_dump ERROR→PASS、19 新增全 PASS；候选 SHA 前后一致 | **通过** | §5 |
| 4. `t30_csv_cli.py` 在候选01 上 56/56、SHA_UNCHANGED | **通过** | §6 |
| 5. `;;` 仅负例；`expect.stdout` 非软断言；Rust 824 日志真实/未过滤 | **通过** | §7、§8 |
| 6. 缺陷最小复现/owner/通过条件 | 1 项低危文档 | §9 |

---

## 1. 环境

- OS：Windows（本机）；二进制：Windows release。
- 命令均在仓库根 `D:\XUE\...\Temp\t30-csv-agent-guard` 执行。
- 关键哈希：候选 `fa351b1d…1552`；`target/release/lfz.exe` 同 SHA（`Get-FileHash` 实测一致）。

---

## 2. 任务项 1 — `lfz test --json` 两次与构成

### 2.1 两次运行（逐字节相同）

```
命令：& Temp/V2/candidate-01/lfz.exe test --json > run1.json 2> run1.err
run1: exit=0  50542 B  1.15 s
run2: exit=0  50542 B  1.11 s
run1.json SHA-256 = 0B3F1348CFCD64A9785C795BEBABA61EB149B9980AE91E6F846098811DC6F227
run2.json SHA-256 = 0B3F1348CFCD64A9785C795BEBABA61EB149B9980AE91E6F846098811DC6F227  →  两次完全一致
候选 SHA before/after = FA351B1D3F0543D5CF478E2AAD087B4070722AC9403A2E2106D55AA1619A1552（不变）
```

解析 run1.json：

```
ok=True  total=248  passed=248  failed=0  errored=0
cases 数组长度 = 248；verdict 分布：PASS 248（无 FAIL/ERROR）
stdout 单行 JSON（non_empty_lines=1，末尾 1 个换行）
```

补充人类可读模式 `lfz test`（非 `--json`）：`exit=0`，`PASS` 行 248、`FAIL` 0、`ERROR` 0，汇总“248 通过 / 0 失败 / 0 错误”；stderr 15 B（用例自身 `print`/`check` 非致命输出，非 runner 错误）。

### 2.2 构成核对（实测）

| 组成 | 实测数量 | 证据 |
|---|---:|---|
| `tests/lfz/*.lfz` 自动发现 | **47** | `tests/lfz` 文件计数=47；run1 中 `tests/lfz/` 前缀 case=47 |
| `tests/csv/*.lfz` 自动发现 | **29** | `tests/csv` 文件计数=29；run1 中 `tests/csv/` 前缀 case=29 |
| `tests/cases.json` 非 attach 用例 | **172** | cases.json 条目 175，attach=3，非 attach=172；均为 `tests/fixtures/**` |
| 自动发现小计 | **76** | 47 + 29 |
| **默认总数** | **248** | 76 + 172 = 248 |

`cases.json`：条目 **175** = 172 用例 + **3 条 `attach`**（`lfz/test_dump.lfz`、`lfz/test_switch.lfz`、`lfz/test_enum_import.lfz`），attach 不增 `total`。

> **重要订正（见 §9，bug-20261204-V2-01）**：任务书及 `tests/REPORT.md`、`tests/coverage-matrix.md`、`evidence/README.md`、`V2-blackbox.md §0` 均写“构成 **47 + 172**”，但 47+172=219≠248；实测真正的三段式是 **47（lfz）+ 29（csv）+ 172（清单）= 248**。`V2-blackbox.md §2` 的表格本身正确（含 29 csv）。这是**文档计数错误**，不是测试结果错误。

---

## 3. 任务项 2（其一）— 三个 `expect.stdout` golden 真实通过

cases.json 内三条 attach 的 `expect.stdout` 与证据文件长度一致（581/35/24 B）。为验证“真实通过”而非“自证”，我**独立**用候选 01 `run` 三个文件并以 cmd 原始字节捕获 stdout，与 golden 逐字节比较：

```
tests/lfz/test_dump.lfz         actual=581 B  golden=581 B  BYTE_IDENTICAL=True  run_exit=0
tests/lfz/test_switch.lfz       actual= 35 B  golden= 35 B  BYTE_IDENTICAL=True  run_exit=0
tests/lfz/test_enum_import.lfz  actual= 24 B  golden= 24 B  BYTE_IDENTICAL=True  run_exit=0
```

golden 摘要：
- test_dump：`test_dump.lfz.(fn clamp).s: 1` … `test_dump.lfz.(top).tail: 1`（19 行）
- test_switch：`test_switch.lfz.(block 90:12).t: 1`
- test_enum_import：`enum_dep.lfz.(top).x: 1`

**结论**：三条 golden 与候选 01 真实输出逐字节一致；且因整套 248 已全 PASS（§2），attach 比较真实生效。

（说明：首次用 PowerShell `1>` 重定向得到 UTF-16LE/CRLF 导致“不匹配”是**抓取编码伪差**，改用 `cmd /c` 原始字节后全部一致；不影响结论。）

---

## 4. 任务项 2（其二）— `test_enum` 的 attempt FieldError 断言真实（bug-20261204-01 关闭）

`tests/lfz/test_enum.lfz` 第 44–48 行为真实断言（非空、非注释）：

```
let missing = attempt(() => Status["Missing"])
assert(!missing.ok, "enum_missing_member_not_ok")
assert(missing.error["class"] == "FieldError", "enum_missing_member_class")
assert(missing.value == nil, "enum_missing_member_value_nil")
```

独立探针（`Temp/V2-verifier-audit/probe_enum_attempt.lfz`，候选 01 实跑）输出：

```
false            // r.ok
FieldError       // r.error["class"]
true             // r.value == nil
FieldError       // 普通 FieldError 对照仍可捕获
exit=0
```

负控（`probe_capacity.lfz`）：`attempt(() => range(4611686018427387904))` 仍**不被吞**——`exit=2`，`OverflowError: 容量溢出`，未执行后续语句。证明修复只扩展了 enum `FieldError` 捕获，未放宽资源类错误。

修复 RED→GREEN 证据（回读）：`Temp/V2/runtime/attempt-red.txt`（`v2_attempt_captures_enum_missing_member_as_field_error ... FAILED`）→ `attempt-green.txt`（`2 passed; 0 failed; 615 filtered out`，定向子集属预期）。`test_enum` 单例直跑：`{"ok":true,...verdict":"PASS"}`，exit 0。

**结论**：`bug-20261204-01` 在候选 01 上**已关闭**，断言真实且计入 248（不新增文件/用例）。

---

## 5. 任务项 3 — 旧 229 零回归 + 候选 SHA 前后一致

以 tooling 保存的迁移前基线 `Temp/v2-runner-before.tsv`（229 条：228 PASS + 1 ERROR=`tests/lfz/test_dump.lfz`）对照我本次 run1 的 path/verdict（**自行解析比对，不采信现成 compare 文件**）：

```
baseline_count=229   current_count=248
OLD_MISSING_COUNT=0                         // 旧 229 个 path 全部仍在
VERDICT_CHANGES_COUNT=1
  tests/lfz/test_dump.lfz   ERROR → PASS    // 唯一变化，按设计（V2 重写）
NEW_CASE_COUNT=19  （全部 PASS）
  = 4 个正向 lfz（test_enum/test_enum_import/test_named_args/test_switch）
  + 15 条解析期负例（tests/fixtures/v2/neg/*.lfz）
候选 SHA after 全部运行 = FA351B1D…1552（与 before 一致）
```

**结论**：旧 229 全在；仅 `test_dump` ERROR→PASS；其余 228 verdict 不变；19 新增全 PASS；候选 SHA 前后一致。

> 局限（低危）：`v2-runner-before.tsv` 为 tooling 事前保存，我未从“迁移前二进制”独立重建该基线；但其内部自洽（229=248−19、missing=0、唯一变化恰为 `test_dump` 的旧 `;;`）且与 `tests/REPORT.md`/`V2-candidate.md` 一致，风险低。

---

## 6. 任务项 4 — T30 CSV 扩展 runner 回归

```
命令：python -B tests/t30_csv_cli.py --binary <candidate-01> --output-dir Temp/V2-verifier-audit/csv56
EXIT=0   耗时 2.1 s
SUMMARY 56/56 FAIL 0 SHA_UNCHANGED true
SHA_BEFORE = SHA_AFTER = FA351B1D…1552
report.json SHA-256 = A184CE2FEA70C059DFBCA7080AFD4DE372182D39E5BB30F724D99CCBFF069613
```

**结论**：56/56 全 PASS、FAIL 0、SHA_UNCHANGED true；V2 候选未破坏 T30 CSV 回归（不计入 248）。

---

## 7. 任务项 5（其一）— 旧 `;;` 仅负例

- `tests/lfz/**`：**0** 命中
- `tests/csv/**`：**0** 命中
- `tests/cases.json`：**0** 命中
- 全 `tests/`（排除 evidence）仅：`tests/fixtures/v2/neg/legacy_double_semi.lfz`（负例，正文 `x = 1;;`）、其 staging 副本 `tests/fixtures/v2/stage/neg/legacy_double_semi.lfz`、以及 `stage-manifest.json` 文本。`tests/REPORT.md`/`coverage-matrix.md` 内的 `;;` 为历史说明文本，非可执行资产。

抽查 6 条负例实跑：均 `exit=2` 且消息符合类名/语义（`legacy_double_semi`→`SyntaxError: ';;' 已废弃…`；`semi_not_alone`→分号须独占一行；`enum_dup_member`→成员名重复；`switch_default_not_last`→default 须最后；`named_duplicate`→命名实参重复；`self_named_arg`→self 不能作命名实参）。

**结论**：通过——可执行测试面旧 `;;` 仅存于负例 fixture（+ staging 副本/manifest 文本）。

---

## 8. 任务项 5（其二、其三）— `expect.stdout` 非软断言 + Rust 824 真实未过滤

### 8.1 `expect.stdout` 是硬断言（判别力实证）

在项目内临时目录 `Temp/V2-verifier-audit/attachtest/`（**非 tests/**）构造 `a.lfz`（输出 `a.lfz.(top).x: 5\n`）+ `cases.json(attach:true)`：

```
错误 golden（期望 x: 6）：
  exit=1  {"ok":false,"total":1,"passed":0,"failed":1,...,"verdict":"FAIL","stdout_diff":{"offset":15,"expected_bytes":17,"actual_bytes":17}}
  人类模式：首个差异字节偏移 15（期望 0x36，实际 0x35）；行 1 列 16
正确 golden（期望 x: 5）：
  exit=0  {"ok":true,"total":1,"passed":1,"failed":0,"errored":0,...}
```

同时 `attach:true` 的 `total=1`（未增加计数）。证明 `expect.stdout` 不等即 FAIL（非软断言/非 skip），且 attach 不重复计数。

### 8.2 Rust 824 日志真实、未过滤（回读）

| 日志 | 结果 |
|---|---|
| `Temp/V2/tooling/cargo-test-serial.txt` | 14 目标：617+68+32+12+12+7+5+9+6+3+7+5+15+26 = **824 passed / 0 failed / 0 filtered out**，exit 0 |
| `Temp/V2/tooling/cargo-test-parallel-2.txt` | 同上 824/0，0 filtered out |
| `Temp/V2/runtime/attempt-full-serial.txt` | 同上 824/0，0 filtered out |
| `Temp/V2/runtime/attempt-full-parallel.txt` | 同上 824/0，0 filtered out |

- 每个目标均带 `test result: ok. N passed; 0 failed; **0 ignored; 0 measured; 0 filtered out**`，无 `--skip`/`--exact` 名称过滤。
- 串行日志含 **819 条**逐用例 `test … ok` 行（其余 5 条因名称/换行被摘要行覆盖），与 824 汇总一致；日志含真实编译 warning 输出，非拼凑。
- 结论：824 为真实、未过滤的完整回归（串行/默认并行各一次）。

---

## 9. 缺陷 / 残余

### 9.1 缺陷单

```
【缺陷单】bug-20261204-V2-01（低危，文档）
- 交付物：tests/REPORT.md（V2 段）、tests/coverage-matrix.md（V2 段）、
          tests/evidence/2026-12-04-v2/README.md、docs/reports/V2-blackbox.md §0
- 最小复现：读上述文件“构成 248 = 47 自动发现 .lfz + 172 cases.json”一句；
           实测 47+172=219≠248，缺 29 条 tests/csv/*.lfz 自动发现。
- 期望：构成表述应为 248 = 47(tests/lfz) + 29(tests/csv) + 172(cases.json 非 attach)；
       或写作 76 自动发现 + 172 = 248。
- 实际：多处摘要句漏掉 29 条 CSV，算术不成立（V2-blackbox.md §2 明细表本身正确）。
- 影响：不影响 248 结果、不涉及二进制/测试判定；但答辩/助教核对时“47+172=248”算式不成立，影响可信度。
- 严重度：低
- owner：test-engineer（tests/REPORT.md、coverage-matrix.md、evidence README）；V2-blackbox.md 同步。
- 通过条件：四处“47+172=248”改为“47+29+172=248（或 76 自动发现+172）”，实测数字不变。
```

### 9.2 残余（不阻塞 GO）

1. **test_switch.lfz 陈旧注释**（低，文档）：`tests/lfz/test_switch.lfz` 第 53–54 行仍写“Missing enum member … bug-20261204-01: attempt() currently does not catch enum FieldError”。该 bug 已关闭且 `test_enum` 已覆盖，注释过时（仅注释，无功能影响）。owner=test-engineer。
2. **V2-tooling.md 为中间态**：该报告写“822 / `lfz test` 229（test_dump=ERROR）”，属 runtime 修 bug 前的中间时点；最终 `V2-candidate.md`/`V2-runtime-implementation.md` 与实测均为 **824 / 248**，非矛盾而是时序。建议以 V2-candidate 为候选口径（信息项）。
3. **旧 229 基线**：见 §5 局限（未从迁移前二进制独立重建；内部自洽）。
4. **stderr 非真空**：`lfz test` 全量 stderr 含用例自身 `print`/`check` 输出（15 B，非致命）；符合 runner 契约，非错误。

---

## 10. 交付结论

**可交付（GO）**：候选 01（`fa351b1d…1552`）在本机 Windows 下，黑盒/回归证据全部独立复现成立——248/248（42+path 稳定）、旧 229 零回归（仅 test_dump 设计性 ERROR→PASS）、3 条 golden 字节级真实、`bug-20261204-01` 关闭、T30 CSV 56/56 SHA 不变、Rust 824 真实未过滤、`;;` 仅负例、`expect.stdout` 为硬断言。
须在提交文档前修正 §9.1 的计数表述（低危、不改结果）。

---

## 附录 A：本报告使用的实跑产物（临时，不属交付物）

全部位于 `Temp/V2-verifier-audit/`：`run1.json`/`run2.json`、`run1.err`/`run2.err`、`human.txt`/`human.err`、`csv56/`（含 `report.json`、`csv56.log`）、`raw_test_*.bin`、`probe_enum_attempt.lfz`、`probe_capacity.lfz`、`attachtest/`；原始证据另见 `tests/evidence/2026-12-04-v2/`。
