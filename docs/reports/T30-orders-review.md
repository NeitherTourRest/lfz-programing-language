# T30 订单示范应用 独立验收报告（R-512）

> 验收人：verifier（模拟助教，只验证不修复）
> 时间：2026-12-03 22:21
> 对象：`app/t30_orders/`（main.lfz / verify.py / DEV_RECORD.md / README.md / sample_orders.csv）
> 固定候选：`Temp/T30/functional-candidate-01/lfz.exe`，1,209,344 字节，
> SHA-256 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`（非发布 / 非性能冻结）
> 依据：`REQUIREMENTS.md` R-512（546 行）；`docs/spec/T30-contract.md` §3/§7；`docs/reports/T30-functional-candidate.md`
> 独立证据目录：`Temp/T30-orders-review/`（未覆盖作者原件 `Temp/T30-orders/`）
> **当前状态（2026-12-03 23:16 追加）**：R-512 现绑定**固定候选 02**（`functional-candidate-02`，SHA `E7C2CD40…CEA8194`）；候选 01 的验收作为历史保留于下文 §①–§⑤ 与“候选02复核”节之前。两候选 15/15 与字节输出一致。

---

## ① 验收清单与结论总表

| # | 判定项 | 结论 | 证据引用 |
|---|---|---|---|
| AC1 | `python -B app/t30_orders/verify.py --binary <候选>` 退出码 0 且全部夹具 + Python oracle 断言 PASS | **通过** | §②-1、§②-2 |
| AC2 | `Test-Path app/t30_orders/DEV_RECORD.md` 为 True | **通过** | §②-3 |
| AC3 | 覆盖正常端到端订单汇总与规定错误场景，输出与 oracle 字节一致 | **通过** | §②-4 |
| AC4 | verify.py 为待交付接口，候选路径显式传入 | **通过** | §②-1 |
| AC5 | 既有 ≥200 行应用要求独立保持，未被替代/修改 | **通过** | §②-5 |
| X1 | oracle 独立性：不是复述 main 逻辑 | **通过**（4 例手算一致） | §②-6 |
| X2 | 错误例真实非零退出 + 契约消息 | **通过** | §②-7 |
| X3 | DEV_RECORD 如实记录迭代/踩坑/覆盖，不虚构 | **通过**（无矛盾、指纹吻合） | §②-3、§②-8 |
| X4 | main 用 `csvGroupSum`+`jsonStringify`、显式路径、无第三方依赖、无性能声称 | **通过** | §②-9 |
| X5 | `--explain` 展示记录解构且说明字段为 string 原值 | **通过** | §②-10 |
| X6 | 不额外强加 200 行、未改既有应用、未把本应用当 T30 完整认证 | **通过** | §②-5、§②-11 |

**观察项（低，非阻塞）**：O1 verify.py 未断言 `--explain` 路径；O2 期望 SHA 硬绑候选 01；O3 本 GO 仅限候选 01 范围。见 §③。

---

## ② 逐条详细证据

### ②-1 独立执行 verify.py（AC1 / AC4）

在项目根实际执行（`--work` 指向独立目录，避免覆盖作者原件）：

```
SHA_BEFORE=F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374
[PASS] normal
[PASS] quoted_unicode
[PASS] empty_result
[PASS] header_only
[PASS] negatives_zero
[PASS] custom_columns_bom_crlf
[PASS] help
[PASS] invalid_missing_output
[PASS] invalid_unknown_arg
[PASS] bad_csv_unclosed
[PASS] bad_csv_width
[PASS] bad_header_duplicate
[PASS] empty_file
[PASS] bad_amount
[PASS] output_io_fail
{"status": "completed", "total": 15, "passed": 15, "results": "Temp\\T30-orders-review\\results.json"}
EXIT_CODE=0
SHA_AFTER=F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374
SHA_MATCH=True
```

- 命令：`python -B app\t30_orders\verify.py --binary Temp\T30\functional-candidate-01\lfz.exe --work Temp\T30-orders-review`
- 结果：**15/15 PASS，exit 0**；控制台日志 `Temp/T30-orders-review/verify-console.log`，汇总 `Temp/T30-orders-review/results.json`。
- `results.json` 记录 `sha256_before == sha256_after == expected == f95889a6…beea374`，前后一致。
- 候选路径显式传入；脚本启动时按 `EXPECTED_SHA` 校验二进制，SHA 不符立即退出 2（负控见 §②-12）。

### ②-2 SHA 守卫负控（佐证 AC1 非"假绿"）

用错误 `--expected-sha`（全 0）另开独立子目录执行，脚本在执行任何用例前即拒绝：

```
error: binary SHA f95889a6…beea374 != expected 0000000000000000…
NEGCTL_EXIT=2
```

证据：`Temp/T30-orders-review/sha-guard-negctl/`。说明脚本确实按字节钉住候选，不会静默使用重编产物。

### ②-3 DEV_RECORD 存在性与指纹一致性（AC2 / X3）

- `Test-Path app\t30_orders\DEV_RECORD.md` → **True**（14,150 字节）。
- 源码/夹具指纹与 DEV_RECORD §5.5 自报值逐一实测吻合：

| 文件 | 字节 | 实测 SHA-256 | DEV_RECORD 自报前 16 位 | 一致 |
|---|---|---|---|---|
| main.lfz | 5,544 | `c23a4f4cedd218ac6e66f135183b95bea19afaa2f5ae6549f431a8dc7d0bbf49` | `c23a4f4cedd218ac…` | ✅ |
| verify.py | 20,238 | `1680b3077fe4950159c3e92ae048a4ad5e09a047d38185a436cf25565adb2146` | `1680b3077fe49501…` | ✅ |
| sample_orders.csv | 78 | `4476fafdec68dc5cbc91fd41a8aaa12001991f421ef60c2b26bf6ed5959eb555` | `4476fafdec68dc5c…` | ✅ |

DEV_RECORD 记录的需求清单、迭代 5 轮、踩坑（PowerShell BOM、CJK 控制台乱码、`Tee-Object` 空输出）、覆盖对照表均与独立证据相互印证，**未发现与实测矛盾的虚构陈述**（叙事真实性无法逐字证伪，但无矛盾即视为如实）。

### ②-4 成功例输入与字节输出（AC3）

以下从**本人独立运行**的 `Temp/T30-orders-review/cases/` 提取（`expected==actual` 均为 True）：

| 用例 | 输入（repr 摘要） | 实际输出字节（repr） | 字节 | 期望==实际 |
|---|---|---|---|---|
| normal | `region,amount,status\n东,12,paid\n西,5,paid\n东,-2,paid\n北,7,void\n南,3,paid\n` | `{"东":10,"南":3,"西":5}` | 26 | ✅ |
| quoted_unicode | 引号逗号/`""`转义/emoji 混合 | `{",":1,"say \"hi\"":20,"东,区":15,"🙂区":-5}` | 49 | ✅ |
| empty_result | 两行均 `void` | `{}` | 2 | ✅ |
| header_only | 仅标题 | `{}` | 2 | ✅ |
| negatives_zero | 正负相抵 + 独立负组 | `{"东":0,"北":-10,"西":0}` | 27 | ✅ |
| custom_columns_bom_crlf | BOM+CRLF，`state/zone/cents`，含小写 `paid` 干扰行 | `{"A":200,"A,B":100}` | 19 | ✅ |

### ②-5 范围纪律：200 行与既有应用（AC5 / X6）

- R-512 明文"本条不要求新订单应用达到 200 行"；`main.lfz` 实测 **155 行，有效行（非空、非纯 `//`）134 行**，与 DEV_RECORD/README 自报一致，未被强行凑 200 行。
- 既有课程应用 `app/sortviz.lfz` 实测 **362 行**（≥200），文件存在且未改动。
- `git status --short -- app` 仅显示 `?? app/t30_orders/`（唯一新增），**没有任何既有 app 文件被修改**。
- **未改 src/tests/spec**：本应用交付面仅新增 `app/t30_orders/`；`main.lfz` 为纯 LFZ 脚本，只消费既有内置 `csvGroupSum`/`csvRead`/`jsonStringify`/`writeFile`，无需改解释器。工作区中 `src/*.rs`、`docs/spec/*` 的 modified 与 `src/csv.rs`、`tests/t30_csv_cli.py` 的 untracked 是**既有 T30 功能源码**（见 `T30-functional-candidate.md` §源码身份，本任务前已存在），不可归因于本次订单应用；本人只读核验，未新增任何 src/tests/spec 改动。

### ②-6 oracle 独立性 + 手算（X1）

- verify.py 的 oracle 为**纯 Python 标准库从零实现**（自带四状态 CSV 状态机 + 单遍分组求和 + `json.dumps(sort_keys=True,separators=(",",":"))`），在**运行候选之前**先算 `expected.json`，再对候选实际输出做**逐字节比对**；不调用 LFZ、不导入 main 逻辑、不采信候选输出。属于独立实现而非复述。
- 手算核对（全部与实测一致）：
  - **normal**：paid 行 东12 / 西5 / 东-2 / 南3 → 东=12+(-2)=10、西=5、南=3；键 UTF-8 字节序 东(E4)<南(E5)<西(E8) → `{"东":10,"南":3,"西":5}`，26 字节 ✅
  - **quoted_unicode**：全 paid → `","=1`、`say "hi"`=20、`东,区`=10+5=15、`🙂区`=-5；首字节序 `,`(2C)<`s`(73)<`东`(E4)<`🙂`(F0) → 49 字节 ✅
  - **negatives_zero**：东=5-5=0、西=-3+3=0、北=-10；键序 东(E4)<北(E5)<西(E8) → `{"东":0,"北":-10,"西":0}`，27 字节 ✅
  - **custom_columns_bom_crlf**：state==PAID 精确（小写 paid 不计）→ zone "A,B"=100、zone "A"=250-50=200；`A` 为 `A,B` 前缀故在前 → `{"A":200,"A,B":100}`，19 字节 ✅
- 关键独立性反证：oracle 与产品输出**均与手算一致**，且 non-`expected` 分支会在字节不符时 `AssertionError`，非"接受任意输出"。

### ②-7 错误例真实非零退出与消息（X2）

本人独立运行 `cases/*/exit.txt`、`stderr.txt`（均 `exit 2`，均**未留下输出文件** `output_exists False`）：

| 用例 | exit | 关键消息（契约 §6 口径） |
|---|---|---|
| invalid_missing_output | 2 | `t30_orders: missing --output` / `AssertionError: missing --output` |
| invalid_unknown_arg | 2 | `t30_orders: unknown argument: --bogus` / `AssertionError: unknown argument: --bogus` |
| bad_csv_unclosed | 2 | `ValueError: CSV 错误（记录 2，行 3，字节列 1，字段 1，字节偏移 34）：引号字段未闭合` |
| bad_csv_width | 2 | `ValueError: CSV 错误（记录 2，行 2，字节列 1，字段 1，字节偏移 21）：字段数不匹配：期待 3，得到 2` |
| bad_header_duplicate | 2 | `ValueError: CSV 错误（记录 1，行 1，字节列 8，字段 2，字节偏移 7）：标题重复` |
| empty_file | 2 | `ValueError: CSV 错误（记录 1，行 1，字节列 1，字段 1，字节偏移 0）：缺少标题记录` |
| bad_amount | 2 | `ValueError: CSV 错误（记录 2，行 2，字节列 5，字段 2，字节偏移 25）：字段不是合法 i64 十进制整数` |
| output_io_fail | 2 | `IOError: 无法写入：<path>` |

消息与 `T30-contract.md` §6 模板一致（记录/行/字节列/字段/字节偏移齐备）；失败路径因 `writeFile` 在聚合成功后才执行而不残留输出，符合 README 说明。

### ②-8 DEV_RECORD 覆盖对照（X3）

DEV_RECORD §3（迭代 5 轮）、§4（4 条真实踩坑）、§5.3（15 条覆盖对照）、§6（边界/未覆盖）与我独立运行结果一致：正常/引号 Unicode/空结果/仅标题/负数零和/BOM+CRLF+自定义列/帮助/8 类错误全部复现。§4 所述"原型改用 `Path.write_bytes()`、取证改用 `subprocess`"与 verify.py 实际实现吻合。

### ②-9 main 实现面核查（X4）

- 默认路径：`csvGroupSum(reportConfig(cfg), cfg.input)` → `jsonStringify(totals)` → `writeFile(cfg.output, text)`（main.lfz 126–133 行）。✅
- 显式路径：`--input/-i` 与 `--output/-o` 解析并校验（44–113 行），缺失即 `die`。✅
- 无第三方依赖：`main.lfz` 无 `import/require`（扫描仅命中 "input" 文本误报）；`verify.py` 仅用 stdlib（argparse/hashlib/json/os/shutil/subprocess/sys/pathlib）。✅
- 无性能声称：main/README/DEV_RECORD 中扫描 `ms/毫秒/快于/慢于/speedup/benchmark/吞吐/RSS` **零命中**；DEV_RECORD §2.3 明确"不做性能测量"。✅

### ②-10 `--explain` 实测（X5）

本人独立运行（捕获 UTF-8）：

```
EXPLAIN exit 0
app\t30_orders\sample_orders.csv: first order (record destructuring; CSV values are strings)
  region=<东> amount=<12> status=<paid>
  type(region)=string type(amount)=string type(status)=string
  hint: call int(amount) explicitly; CSV never converts for you
EXPLAIN stderr: ''
```

- 使用 `let {region: string, amount: string, status: string} = rows[0]` 记录解构；`type(...)=string` 三字段均为 string；并显式提示 `int(amount)`。**说明 string 原值、不做隐式转换**，符合 X5。

### ②-11 未当 T30 完整认证（X6）

README §边界与非目标、DEV_RECORD §2.3/§6、T30-functional-candidate.md §未完成范围均明确：55 新黑盒、运行中资源/取消时序、性能窗口属另一工作流，本应用不宣称 T30 完整认证。✅

### ②-12 补充手工端到端（独立于 verify.py）

本人另跑 `--help`（exit 0，含 `usage:`）、`check`（exit 0，stdout/stderr 空）、样例 `run` → 输出 `{"东":10,"南":3,"西":5}`，26 字节、SHA `44df02e6…5244c`、**无尾换行**（`ends newline False`），与 verify.py 的 `normal` 期望一致。证据：`Temp/T30-orders-review/manual-sample.json`。

---

## ③ 缺陷单汇总 / 观察项

**产品缺陷：无。** 未发现可复现的功能/契约缺陷；R-512 验收标准逐项满足。

观察项（低，非阻塞，不影响 R-512 通过）：

- **O1（低）** verify.py 的 15 个夹具未覆盖 `--explain` 行为（仅 `help` 走非聚合路径）。`--explain` 正确性由本人独立手工运行（§②-10）与作者证据佐证，非 R-512 强制项。
  - 若需加固：由 app-dev 在 verify.py 增加一个 `--explain` 断言用例（不改产品代码）。
- **O2（低，运维）** `verify.py` 的 `EXPECTED_SHA` 硬绑 `functional-candidate-01`。若团队重新冻结新候选，需同步更新 `EXPECTED_SHA` 或经 `--expected-sha` 传入，否则脚本会以 exit 2 拒绝（这是设计意图，非缺陷）。
- **O3（范围）** 本 GO 仅对固定候选 `functional-candidate-01`（非发布/非性能冻结）成立；不代表正式发布、性能或 T30 全量认证。

---

## ④ 回归记录

本次为首次对新订单示范应用做独立验收，无既有缺陷回归轮次。历史 T30 切片（契约/reader/语法集成）的回归状态另见 `T30-contract-review.md`、`T30-csv-reader-review.md`、`T30-record-integration-review.md`，与本应用验收相互独立。

| 基线 | 本次复验 | 状态 |
|---|---|---|
| 作者自报 verify.py 15/15、SHA 前后一致 | 本人独立复跑 15/15、exit 0、SHA 前后一致 | 一致，无回归 |

---

## ⑤ 总体结论

**R-512：通过（GO）。**

- AC1–AC5 全部通过；追加核查 X1–X6 全部通过；**无产品缺陷**，仅 3 条低严重度观察项（O1/O2/O3，不阻塞）。
- 交付物 `app/t30_orders/` 在固定候选 `functional-candidate-01` 上端到端正确：15/15 夹具与独立 Python oracle 字节一致，错误场景真实 exit 2 且消息符合契约，`--explain` 正确展示记录解构与 string 原值，开发记录真实且指纹吻合。
- 范围合规：不强制 200 行、既有 362 行 `sortviz` 未改、未把本应用当 T30 完整认证；本应用仅新增 `app/t30_orders/`（`git status -- app` 仅此一项）。
- **交付档位：可交付（本应用 + 本候选范围）**；性能、55 新黑盒、运行中资源补证等仍属其它轨道，不在本结论内。

---

## 追加：候选 02 复核（2026-12-03 23:16）

> 触发：app-dev 已将 `verify.py` 的默认 `EXPECTED_SHA` / 默认 evidence 目录改为候选 02 并自跑 15/15；`main.lfz`/`sample_orders.csv`/oracle/断言未改。本次 verifier **只重跑绑定**，不重做全审。
> 候选 02：`Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 字节，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`。
> 独立证据目录：`Temp/T30-orders-review-candidate-02/`（新建，不覆盖候选 01 的 `Temp/T30-orders-review/`，也不覆盖作者 02 的 `Temp/T30-orders-candidate-02/`）。

### 追加-1 独立实跑（候选 02）

```
SHA_BEFORE=E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194
[PASS] normal … [PASS] output_io_fail   （15 行全部 PASS）
{"status": "completed", "total": 15, "passed": 15, "results": "Temp\\T30-orders-review-candidate-02\\results.json"}
EXIT_CODE=0
SHA_AFTER=E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194
SHA_MATCH=True   SHA_IS_CAND02=True
```

- 命令：`python -B app\t30_orders\verify.py --binary Temp\T30\functional-candidate-02\lfz.exe --work Temp\T30-orders-review-candidate-02`
- **15/15 PASS，exit 0**；候选 02 运行前后 SHA 一致且等于期望值。证据：`Temp/T30-orders-review-candidate-02/{results.json,verify-console.log,cases/}`。

### 追加-2 与候选 01 证据逐例对照（成功例字节 / 错误例退出）

| 用例 | 类型 | exp==act（02） | 字节 | 输出 SHA 前 16 | 01 输出==02 输出 |
|---|---|---|---|---|---|
| normal | success | ✅ | 26 | `44df02e64407bca4` | ✅ 一致 |
| quoted_unicode | success | ✅ | 49 | `bc62658014d72e37` | ✅ 一致 |
| empty_result | success | ✅ | 2 | `44136fa355b3678a` | ✅ 一致 |
| header_only | success | ✅ | 2 | `44136fa355b3678a` | ✅ 一致 |
| negatives_zero | success | ✅ | 27 | `f9e2179c9afdc399` | ✅ 一致 |
| custom_columns_bom_crlf | success | ✅ | 19 | `d41b9ab522b1d239` | ✅ 一致 |

错误例：8 例在候选 02 均 **exit 2**（与候选 01 相同），stderr 关键行与 01 一致（如 `ValueError: CSV 错误（记录 2，行 3，字节列 1，字段 1，字节偏移 34）：引号字段未闭合`），失败均不残留输出文件。唯一差异：`output_io_fail` 的 `IOError: 无法写入：<path>` 中路径含本次 evidence 目录名（`…review-candidate-02…`），属工作目录差异，核心错误文案相同。

### 追加-3 verify.py 变更范围核查

- 文件行数 623 = 候选 01 版 618 + 5 行（新增注释）。逐处核对：仅 `docstring`（Usage 路径改 candidate-02、evidence 目录名改 `T30-orders-candidate-02`）、`DEFAULT_WORK`（→ `Temp/T30-orders-candidate-02`）、`EXPECTED_SHA`（→ `e7c2cd40…cea8194`）及 5 行说明注释变化。
- **oracle 未变**：`OracleError`/`rust_trim`/`parse_i64`/`parse_csv`/`oracle_group_sum`、全部固定夹具（NORMAL/QUOTED_UNICODE/EMPTY_RESULT/NEGATIVES_ZERO/CUSTOM_BOM_CRLF/HEADER_ONLY/EMPTY_FILE/BAD_*）、`DEFAULT_CONFIG`、`CASES`、`run_case`/`main` 断言逻辑与 01 版逐字一致（仅行号 +5 位移）。
- **main/sample 未变**：`main.lfz` 5,544 字节 SHA `c23a4f4cedd218ac6e66f135183b95bea19afaa2f5ae6549f431a8dc7d0bbf49`；`sample_orders.csv` 78 字节 SHA `4476fafdec68dc5cbc91fd41a8aaa12001991f421ef60c2b26bf6ed5959eb555`，均与候选 01 验收时记录的指纹一致。

### 追加-4 R-512 当前范围结论

- **R-512 通过（GO），当前绑定固定候选 02**（`functional-candidate-02`，SHA `E7C2CD40…CEA8194`）；15/15、exit 0、SHA 前后一致，成功例字节与错误例退出均与候选 01 证据一致，无产品缺陷。
- 候选 01 的通过结论作为历史保留；两候选行为等价（同一 production 源码等价构建）。
- 观察项延续：O1（verify.py 未断言 `--explain`）、O2（`EXPECTED_SHA` 现硬绑候选 02，换候选需更新或用 `--expected-sha`）、O3（范围仅本候选，不含性能/55 黑盒/运行中资源补证/正式发布）。
- 本复核仅重跑绑定，不重做 oracle 独立性/DEV_RECORD 全审（其结论见上文候选 01 节，仍适用于未改动的 main/oracle/DEV_RECORD）。
