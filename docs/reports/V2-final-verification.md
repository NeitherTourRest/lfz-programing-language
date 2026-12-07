# V2 最终候选 02 独立验收报告（verifier）

> 日期：2026-12-04 20:52 ｜ 分支 `v2-language-identity`（HEAD `75faa0d`）
> 角色：verifier（模拟助教，**只验证不修复**）；完整启动。
> 被测最终候选：`Temp/V2/candidate-02/lfz.exe`
> 字节：**1,488,384 B** ｜ SHA-256：**`7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`** ｜ `--version` = **`lfz 2.0.0`**
> 全部结论基于本机 Windows 实跑；一次性工件在 `Temp/V2-final-verify/`；未改 src/tests/spec/需求/看板/app/docs/slides；未提交/未委派。

> **发布后补记（2026-12-06）**：本报告是 **候选 02 验收快照**（快照时 HEAD `75faa0d`、V2 实现尚未提交、未打 tag）。**发布后已闭合**：V2 已提交到分支 `v2-language-identity`（当前 HEAD `b85e42a`，其后另有文档提交），并打注释标签 **`v2.0.0`**（tag 对象 `2a74af32…` → 提交 `e9b4519`）；所有分支与 tags 已推送 GitHub（`v2-language-identity`）。**最终交付状态以 `docs/reports/delivery-checklist.md` 顶部 V2.0.0 节为准**。正文 §9/§10/§12 中“未提交 / 未打 tag / HEAD `75faa0d`”均为**快照时**状态，发布后已闭合；本报告 **GO（功能可交付）** 与 **R304 OPEN（性能未闭合）** 结论、以及全部数字均不变。

---

## 0. 结论（分两层，勿混）

**A. 黑盒/回归/应用/文档/性能报告数据一致性：GO（可交付）**
任务书 9 项必核全部通过，作者声明与独立实测一致（唯一差异是文档里一处陈旧“822”应作 825，属文字，不影响任何计数或候选）。

**B. 性能绝对门槛 R304：未闭合（OPEN）**
两完整窗均 **16/19**（A：16 PASS/0 ENV/3 FAIL；B：16 PASS/2 ENV/1 FAIL），**绝对门槛 19/19 未达成**；无任何一项在两窗均 FAIL（无稳定回归），重点回归 `struct_small 4`、`string_map 8000` 已不再 FAIL，但 `string_map 8000` 仅一窗 PASS、余量 0.2 ms 级。**本报告不替 perf 宣称 R304 通过；R304 仍 OPEN。**

> 一句话：**候选 02 可交付（功能/黑盒/应用/文档/数据）；性能 R304 未闭合（OPEN），不得宣传“19/19”或“V2 全面提速”。**

| # | 必核项 | 结论 | 关键数字 | 证据 §|
|---|---|---|---|---|
| 1 | 候选身份/SHA/版本；跑前跑后一致；candidate-01 未变 | 通过 | 1,488,384 B / `7088db02…bd39` / `lfz 2.0.0`；c01 `fa351b…1552` 未变 | §1 |
| 2 | `lfz test --json` ×2、构成、旧 229、golden、test_enum | 通过 | 248/248 ×2（JSON 逐字节同）；47+29+172；581/35/24；missing 0、仅 test_dump ERROR→PASS、19 新全 PASS | §2 |
| 3 | Rust 825（读日志 + 独立重跑串行） | 通过 | 独立重跑 **825 passed / 0 failed / 0 ignored / 0 filtered**，exit 0 | §3 |
| 4 | T30 CSV 56 在候选 02 重跑 | 通过 | **56/56、FAIL 0、SHA_UNCHANGED true、exit 0** | §4 |
| 5 | 应用 sortviz / t30_orders / manifest / V1 守卫 | 通过 | 16/16、150 次 0 失败、golden 4152/1654 不变、订单 15/15、manifest=02、V1 守卫拒绝 02 | §5 |
| 6 | 文档/Skill 当前段 02/825/2.0.0；示例实跑 | 通过 | 无 `;;` 可执行示例；15 个示例 + life 在 02 正确 | §6 |
| 7 | PPT 30 页/候选 02/R304 16/19 OPEN/T30 历史 | 通过 | 30 页；含 `7088db02…`、825、248、16/19、OPEN | §7 |
| 8 | 性能 raw 复算一致；无虚假表述 | 通过 | A 16/0/3、B 16/2/1、T25 16 对、Python 18/18 全与 raw 一致；R304 OPEN | §8 |
| 9 | 8 项提交物存在；记录未完成项 | 通过（附交付状态） | 8 项在；**快照时未提交；发布后已提交/tag/push**（见顶部补记） | §9 |

---

## 1. 任务项 1 — 候选身份（命令与输出）

```
Temp/V2/candidate-02/lfz.exe  bytes=1,488,384  SHA256=7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39
--version  stdout: "lfz 2.0.0"   exit=0
target/release/lfz.exe  SHA256=7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39   （= 候选 02）
dist/lfz.exe            SHA256=E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194   （仍是 T30 v1.4.0，未替换，符合“非正式发布”）
Temp/V2/candidate-01/lfz.exe  bytes=1,484,288  SHA256=FA351B1D3F0543D5CF478E2AAD087B4070722AC9403A2E2106D55AA1619A1552  （未变）
所有实跑（黑盒/Rust/CSV/应用/示例）结束后再取：cand02 与 cand01 SHA 均与初始一致。
```

`--help` 含 V2 调试段：`; 必须独占一行；开启调试范围…关闭时打印…文件.(作用域).变量名: 值（stdout；--json 下为 stderr）`。

**结论：通过。** 版本号 `2.0.0`、字节、SHA 全部与作者声明一致；候选 01 未被覆盖。

---

## 2. 任务项 2 — 黑盒（两次 `--json`、构成、旧 229、golden、test_enum）

### 2.1 两次运行（逐字节相同）

```
run1: exit=0  50542 B  →  ok=true total=248 passed=248 failed=0 errored=0
run2: exit=0  50542 B  →  ok=true total=248 passed=248 failed=0 errored=0
run1.json SHA = run2.json SHA = 0B3F1348CFCD64A9785C795BEBABA61EB149B9980AE91E6F846098811DC6F227  （逐字节相同）
cases 数组长度 = 248；verdict 分布 = PASS 248；stdout 单行 JSON（non_empty_lines=1）
```

### 2.2 构成（实测）

| 组成 | 数量 |
|---|---:|
| `tests/lfz/*.lfz` 自动发现 | **47** |
| `tests/csv/*.lfz` 自动发现 | **29** |
| `tests/cases.json` 非 attach 用例 | **172** |
| **默认总数** | **248** |

`cases.json` 条目 **175 = 172 用例 + 3 attach**（不计数）；3 条 attach 及 golden 长度：
`lfz/test_dump.lfz` 581 B、`lfz/test_switch.lfz` 35 B、`lfz/test_enum_import.lfz` 24 B。
（历史 V2-blackbox 早期“47+172”计数已在候选段修正为 47+29+172；本轮实测一致。）

### 2.3 旧 229 零回归（自行解析 `Temp/v2-runner-before.tsv` 比对）

```
baseline=229  current=248
OLD_MISSING = 0
VERDICT_CHANGES = 1   tests/lfz/test_dump.lfz : ERROR -> PASS
NEW_CASES = 19        new_PASS = 19   （4 正向 lfz + 15 解析期负例）
```

### 2.4 三个 `expect.stdout` golden（原始字节独立复现）

```
test_dump.lfz        exit=0  actual=581  golden=581  BYTE_IDENTICAL=True
test_switch.lfz      exit=0  actual= 35  golden= 35  BYTE_IDENTICAL=True
test_enum_import.lfz exit=0  actual= 24  golden= 24  BYTE_IDENTICAL=True
```

### 2.5 `test_enum` 的 attempt 三断言

`tests/lfz/test_enum.lfz` 第 44–48 行为真实断言（非注释、非空）：
`!missing.ok`、`missing.error["class"]=="FieldError"`、`missing.value==nil`；
单例直跑候选 02：`{"ok":true,...,"verdict":"PASS"}`，exit 0。`bug-20261204-01` 维持关闭。

**结论：通过。**

---

## 3. 任务项 3 — Rust 825（读日志 + 独立重跑）

> **2026-12-06 审计注**：825/825 是 **2026-12-04 候选 02 验收时 verifier 的本机独立重跑记录**；2026-12-06 最终审计环境未安装 Rust/cargo，未能再次复跑；源码、Cargo `2.0.0` 与 `dist` 二进制均已保留，可按 `README` 安装 Rust 重建。该限制**不改变功能 GO / R304 OPEN 结论**。

日志（4 份）：`Temp/V2/tooling/candidate02-test-{serial,parallel}-final.txt`、`Temp/V2/runtime/perf-fix-full-{serial,parallel}.txt` —— 各目标均 `0 ignored; 0 filtered out`，合计 **825**。

**独立重跑串行**（工具链 `Temp/T30/rustup-home`，RUSTUP_TOOLCHAIN=1.90.0-x86_64-pc-windows-msvc）：

```
cargo test --offline --release -- --test-threads=1
CARGO_EXIT=0  耗时≈30 s
目标 15 行 test result：PASSED_SUM=825  FAILED_SUM=0  IGNORED_SUM=0  FILTERED_SUM=0
分项：lib 618 | main 68 | cli 32 | t12 12 | t14 12 | t16b 7 | t16c 5 | t17 9 | t18a 6 | t18b 3 | t20 7 | t21 5 | test_runner 15 | unit 26
日志 SHA = 02140F4BDF6493C756A156113247B802253435B27518D1AB0C29E64B6FB5FF02
```

（lib 618 比候选 01 的 617 多 1 = runtime fast-path 扫描测试；825 = 824 + 1。）

**结论：通过。** 825 真实、未过滤、无 ignored；独立重跑与作者日志一致。

---

## 4. 任务项 4 — T30 CSV 56 在候选 02 重跑（刷新波唯一未跑项）

```
python -B tests/t30_csv_cli.py --binary Temp/V2/candidate-02/lfz.exe --output-dir Temp/V2-final-verify/csv56
EXIT=0  耗时 1.9 s
PASS=56  FAIL=0  ERROR=0
SUMMARY 56/56 FAIL 0 SHA_UNCHANGED true
候选 SHA before=after=7088DB02…bd39
```

**结论：通过。** 这一项闭合了“候选 02 未重跑 T30 CSV”的证据缺口。

---

## 5. 任务项 5 — 应用

```
python -B app/verify_sortviz.py --lfz <cand02> --expected-sha <02> --output Temp/V2-final-verify/sortviz-cand02.json
  → {"passed": 16}  exit=0  lfz_sha before==after==7088DB02…bd39
  default golden: 4152 B  sha 098c6f89…1a79（= manifest）
  custom  golden: 1654 B  sha 88b11430…5531（= manifest）
  150 次排序自测：失败 0 次
  V1 历史 golden（legacy v1.4.0 e7c2cd40…）复现 sha 12e40cbd…1358

app/golden/v2/manifest.json  candidate_sha256 = 7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39  （= 02）
app/golden/v2/{default,custom}.stdout 实测 bytes=4152/1654，SHA 与 manifest 一致（未重录）

python -B app/t30_orders/verify.py --binary <cand02> --expected-sha <02> --work <new>
  → {"total":15,"passed":15}  exit=0

legacy V1 守卫：verify_sortviz.py --legacy-v1-exe <cand02>
  → exit=2，报“--legacy-v1-exe 必须是 v1.4.0 的 SHA e7c2cd40…；实际 7088db02…（候选 02 不是 v1）”  → 拒绝成功
```

**结论：通过。** 16/16、150 次 0 失败、golden 4152/1654 不变、订单 15/15、manifest=02、V1 守卫拒绝候选 02。

---

## 6. 任务项 6 — 文档 / Skill

- **当前段货币性**：`README.md`、`docs/guide/README.md`、`.opencode/skills/lfz-programming/SKILL.md`、`docs/guide/ai/README.md` 顶部当前段均绑 **candidate-02 / `lfz 2.0.0` / Rust 825 / 黑盒 248**；`fa351b`/candidate-01 只出现在“历史 §9”语境。
- **可执行示例 `;;` 审计**：`docs/guide`、`examples`、`.opencode/skills/lfz-programming` 下 **`.lfz` 文件 `;;` 命中 = 0**；文本中的 45 处 `;;` 全为迁移说明/负例/历史（如“旧 `;;` 已废弃”“不能机械替换”“T30 历史”）。`examples/` 下 `;;` = 0。
- **抽查实跑（候选 02，15 个示例 + life）**：
  - AI 示例 `01`–`05`、`07`：check=0 / run=0，输出符合预期（`02_basics` 为 V2 ASCII 冒号写入日志：`name: LFZ` / `count: 4` / `grade: high`；`07_v2_features` 输出 rows/total/已付款/未知(refunded)/10/0/paid/3/true/5）。
  - `06_find_index_budget`：`check=0`；`run --max-steps 10000` → **exit 2、`ExecutionLimitError: 执行步数预算已耗尽`**（无 `--max-steps` 会 `while true` 长跑，已按设计加参数）。
  - 文档抽取示例 `ref_enum` / `ref_switch` / `ref_named` / `s9` / `s15` / `v2_guide` / `debug`：均 exit 0，输出与 `V2-human-guide-evidence.md` 一致。
  - `examples/life.lfz`：exit 0，2724 B，末行 `[OK] 自校验通过：滑翔机 4 代后平移 (1, 1)`。

**结论：通过。** 附低危残余见 §10（`records-csv.md` 主示例仍绑 T30 候选且已披露；历史 T 段仍有“当前 1.4.0”字样，均在带日期的历史标题下）。

---

## 7. 任务项 7 — PPT

> **2026-12-06 审计注**：本报告验收快照的 PPT 为 **30 页**；后续答辩稿已优化为 **18 页**（`docs/slides/LFZ-defense.pptx`，SHA-256 `02013D43…`）——仅页数变化，评分项/提交物覆盖与指标/数据、功能 GO、R304 OPEN 结论均不变。
>
> **2026-12-06 第二次审计注**：18 页稿又压缩为 **13 页（10 分钟版）**——`docs/slides/LFZ-defense.pptx` 实测 13 页、113,341 B、SHA-256 `5A96F54D…F2EC6BC`、`SLIDES=13`、16:9、`ZIP.testzip()=None`、页脚 2–13 连续；全文无 `ZS` / `Temp/V2` / `19/19` 表述，无旧页数（30/18）表述。仅页数与演示节奏变化，评分项指标、数据、8 项提交物覆盖、功能 GO 与 R304 OPEN 结论均不变；30 页/18 页快照保留为历史。
>
> **2026-12-07 审计注**：在本报告快照（v2.0.0）之后，项目又发布了 **v2.0.1**（runner 通道分离修复 + 黑盒 oracle 增强；annotated tag `v2.0.1` 对象 `a680eec0…62508` → peel commit `25df254`，发布物为候选 04 冻结文件，**1,485,824 B**、SHA-256 `E53AB450…49D2`、`--version` = `lfz 2.0.1`）。**本报告的全部历史数字与两层结论不变**：功能/黑盒/应用/文档/数据一致性仍为 **GO（可交付）**，性能 **R304 仍 OPEN**；v2.0.1 只改 runner 的 stdout/stderr 通道与黑盒 oracle（计数口径仍 248 = 47+29+172、6 attach、12 条 `msg_contains`），不改变语言语义与 v2.0.0 的验收判定。v2.0.1 的发布证据见 `docs/reports/delivery-checklist.md` 顶部「2026-12-07 v2.0.1 发布」节（候选 04 电池 841/841、248/248 ×2、T30 CSV 56/56、sortviz 16/16、订单 15/15）与 `docs/reports/runner-fix-independent-review.md`（缺陷 A/B 复现与回归）；该节 §C.4 已如实披露**同源码 clean 构建的 SHA 不可复现**（MSVC 链接器 PE 时间戳/调试 GUID，两枚 clean 产物仅差 20 B / 5 段），因此**验收一律使用冻结文件（候选 04）的 SHA**，不以 clean 重建 SHA 比对。

python-pptx 可打开 `docs/slides/LFZ-defense.pptx`（148,158 B）：

```
SLIDE_COUNT = 30
含：候选 02 SHA（7088db02…5fbd39）、`lfz 2.0.0`、Rust 825、黑盒 248、
    R304 两窗 16/19（OPEN）、T30 性能/Agent 标注为“历史证据/历史”
```

结构/文本断言通过；未做视觉渲染/PDF（按要求不做，见 §10）。

---

## 8. 任务项 8 — 性能 raw 复算一致性

### 8.1 R304（`Temp/V2/perf/final-r304{,b}/window.json` 自行重算）

| 窗口 | 自行重算计数 | 与报告 |
|---|---|---|
| final-r304（A） | PASS 16 / ENV 0 / FAIL 3；FAIL=array_builtins 1000、struct_small 16、struct_small 64 | 一致 |
| final-r304b（B） | PASS 16 / ENV 2 / FAIL 1；FAIL=numeric_loop 100000；ENV=numeric_loop 10000、string_map 8000 | 一致 |

逐项 old/new 中位、limit、new/old 比值与报告 §4/§5 表格**逐格相同**（例：noop A 13.6424、struct_small 4 A/B 18.1542/17.7606 PASS、string_map 8000 A 22.3275 PASS / B 22.7573 ENV、struct_ops 8000 A/B 25.5821/22.1309 ≤ 62.6219 → 30% 目标 PASS）。`assessment`：R304=**OPEN**、`all_19_absolute_pass=false`、`overall_original_efficiency_gate_pass=false`。

### 8.2 T25（`Temp/V2/perf/final-t25/window.json`，16 对）

自行重算 b/a 与“7 对中 b 更慢”：
- 无范围：noop 1.1880(5/7)、empty 1.0978(5/7)、numeric 0.9204(1/7)、for 1.0168(3/7)、recursion 1.1844(6/7)、map 0.9923(4/7)；
- 有范围：empty 1.2585/7、numeric 1.4431/7、for 1.2224/7、recursion 0.9241(2/7)、map 0.8066(1/7)；
- O(k)：1.0465/0.9309/1.1332/1.6847/1.7129（k=4000、8000 均 7/7）。
与报告 §7 全部一致。

### 8.3 Python（`Temp/V2/perf/v2-python/raw.json`）

18 单元 `out_equal=true`，LFZ/Python 中位、ratio、net ratio 与报告 §4 逐项一致（例：recursion_fib 28 431.135/98.349 ratio 4.384 net 9.210；function 1M 518.598/240.878 ratio 2.153 net 2.696）；LFZ 总耗时更快 **14/18**；`lfz_sha256_before=7088db02…`。

### 8.4 raw 文件 SHA 与报告声明

```
final-r304/window.json   098A7D51…9B4B   ✓
final-r304/assessment   22A3563D…D296   ✓
final-r304b/window.json  CB74E5AA…CD72   ✓
final-r304b/assessment  B15DF357…69E0   ✓
final-t25/window.json    26FD7DEE…3E48   ✓
v2-python/raw.json       C206BBEE…D2D8   ✓
```

### 8.5 虚假表述扫描

跨 `V2-performance-final.md`、`V2-performance.md`、`V2-python-comparison.md`、PPT 文本、`demo-script.md`、`qa-prep.md`：所有 “19/19” 均出现在**否定/历史**语境（“不能宣称 19/19”“T30 R304 19/19（历史）”）；所有 “全面提速/全面领先” 均为**否定**（“不宣称全面领先”“不得说全面提速”）。**未发现把 19/19 或全面提速说成 V2 结论的虚假表述。**

**结论：通过（数据一致）；R304 明确 OPEN，未替 perf 宣称通过。**

---

## 9. 任务项 9 — 8 项提交物与未完成项

| # | 提交物 | 存在性 |
|---|---|---|
| 1 | 语法文档 | `docs/spec/{syntax,semantics,interface-contract,V2-contract}.md`（V2-contract 33,508 B） ✓ |
| 2 | 解释器源码 | `src/**` 26 个 `.rs` + `Cargo.toml` + `Cargo.lock` ✓ |
| 3 | 黑盒测试 | `tests/lfz` 47、`tests/csv` 29、`tests/cases.json`、`tests/REPORT.md`、`tests/coverage-matrix.md` ✓ |
| 4 | 性能报告 | `V2-performance-final.md`、`V2-python-comparison.md`（+历史 `V2-performance.md`） ✓ |
| 5 | 开发指南 | `README.md`、`docs/guide/**`、`.opencode/skills/lfz-programming/**` ✓ |
| 6 | 应用+记录 | `app/sortviz.lfz`、`app/DEV_RECORD.md`（531 行）、`app/t30_orders/**` ✓ |
| 7 | git 历史 | 238 commits（HEAD `75faa0d`） ✓ |
| 8 | PPT | `docs/slides/LFZ-defense.pptx`（30 页，148,158 B） ✓ |

**交付状态（快照时状态；发布后已闭合——见顶部补记）**：快照时 V2 实现**尚未提交**——工作树 `79 个已跟踪修改 + 45 个未跟踪新增`，HEAD 为设计冻结 `75faa0d`；无 `v2.0.0` tag（当时最新 tag 至 `v1.4.0`）。**发布后**已提交到 `v2-language-identity`、打 `v2.0.0` tag 并推送（tag 对象 `2a74af32…` → 提交 `e9b4519`，HEAD `b85e42a`）；最终以 `docs/reports/delivery-checklist.md` 顶部 V2.0.0 节为准。

---

## 10. 残余 / 风险（与作者声明的差异）

1. **R304 OPEN（性能未闭合）**：两窗 16/19；`string_map 8000` 仅 A PASS、B ENV（余量 0.2 ms）；A/B 失败项互不重合、无稳定 FAIL，但绝对门槛未达。**不得宣传“19/19”或“V2 全面提速”**（文档/PPT 已如实标注）。
2. **V2 实现未提交/未打 tag（快照时状态；发布后已闭合）**：见 §9；快照时 HEAD 75faa0d、工作树未提交；**发布后已提交/tag/push**（见顶部补记）。
3. **V2 Agent 对照未跑**：无新旧指南 Agent 班测，不得宣称 Agent 收益（作者已声明）。
4. **Linux 未跑**：仅 Windows 本机；跨平台未验证。
5. **PPT 未视觉渲染/PDF**：仅结构/文本断言。
6. **性能环境**：仅 Windows 同宿主、整进程 wall、无 RSS/allocator；A/B 两窗为协议偏离（已披露，需独立复核——本报告已核数据忠实，但绝对门槛仍 OPEN）。
7. **文档低危残余**：
   - `docs/guide/records-csv.md` 主 CSV 示例仍绑 `Temp/T30/functional-candidate-02`（CSV 内置未变；V2 相关 REPL 片段另在候选 02 复跑，已披露）——非错误，但“当前段=02”在该文件不完全成立。
   - `docs/reports/V2-blackbox.md §9` 仍写“未跑完整 Rust **822**/0”（应为 **825**），为陈旧文字，不影响计数/候选；`V2-candidate-02.md`/`tests/REPORT.md` 均正确写 825。
   - `README.md`/`docs/guide/README.md` 等历史 T 段仍出现“当前 1.4.0 候选”字样（均位于带日期的 T15/T16 历史标题下，非当前声明）。
8. **旧 229 基线为 tooling 事前保存**（`Temp/v2-runner-before.tsv`，228 PASS+1 ERROR），未从“迁移前二进制”独立重建；内部自洽（229=248−19、missing 0、唯一变化为 test_dump），风险低。

---

## 11. 与作者声明的差异（仅列差异，其余全部吻合）

- **一致**：SHA/字节/版本、825/248、旧 229 零回归、T30 CSV 56（本轮补跑）、应用 16/15、manifest=02、V1 守卫拒绝 02、golden 4152/1654、PPT 30 页、R304 两窗 16/19 OPEN、T25 与 Python raw 数值、无虚假性能表述。
- **差异（文字，非数据）**：`V2-blackbox.md §9` 陈旧“822”应作 825；`records-csv.md` 主示例仍绑 T30 候选（已披露）。

---

## 12. 交付裁定

- **功能/黑盒/应用/文档/数据一致性：GO（可交付）**。候选 02 `7088db02…bd39`（`lfz 2.0.0`）在 248/248、旧 229 零回归、825/825、T30 CSV 56/56、应用 16/16+15/15 上全部独立通过；文档/PPT 数值与 raw 一致且无虚假性能宣称。
- **性能：R304 OPEN（未闭合）**。两窗 16/19，绝对门槛未达；本报告**不**认定 R304 通过，建议由 perf 在更安静环境/时段独立复跑。
- **交付前必须（发布后已闭合）**：release-manager 提交 V2 实现并打 `v2.0.0`（或团队决定的标签）——**已执行**：`v2-language-identity` 已提交、tag `v2.0.0` 已打并推送（tag 对象 `2a74af32…` → 提交 `e9b4519`，HEAD `b85e42a`；见顶部补记）；最终以 `docs/reports/delivery-checklist.md` 顶部 V2.0.0 节为准。

---

## 附录 A：本次实跑产物（临时，不属交付物）

`Temp/V2-final-verify/`：`bb-run1.json`/`bb-run2.json`、`rust-serial.txt`（SHA `02140F4B…FF02`）、`csv56/`、`sortviz-cand02.json`、`t30-orders/`、`spot/`（示例与 06 预算负例）、`pptx-text.txt`、`recompute*.py`、`read_pptx.py` 等。
