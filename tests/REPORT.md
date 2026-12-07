# LFZ 黑盒测试集 — 当前状态（2026-12-01）

> 本文件结构：**顶部 = V2 当前状态（2026-12-07）+ V2 上一轮状态（2026-12-04）→ 2026-12-01 当前实测（历史当前状态）**；其下依次是各历史阶段的**原文段落**（T12 快照 → 报告正文 P5 → T11-13 → T14 → T15 → T16-B）。历史段落里的 90 / 130 / 166 / 178 等计数属于各自当时的语境，**按原日期原样保留，本轮不改写**。

---

## V2 当前状态（2026-12-07，runner 通道分离修复后）

> 本节为最新口径；下方「V2 上一轮状态（2026-12-04）」是候选 02 冻结时的同一 248 集合记录，保留不改。

- **被测二进制**：`Temp/rust-toolchain/target/release/lfz.exe`，1,485,824 B，SHA-256 `27236a1ac71cf4f728cda1ff28fbd73f22d536344458d60e63449c813bdf3719`，`--version` = `lfz 2.0.0`（评审缺陷 1「runner 通道分离」修复后的 release 构建）。上一轮候选 `Temp/V2/candidate-02/lfz.exe`（`7088db02…`）保留了历史证据，不再代表当前 runner 语义。
- **runner 能力（契约 v1.4 §16）**：`expect.stdout` 只与**进程内捕获的 `print`** 逐字节比较；新增 `expect.stderr`（与**子进程真 stderr** 逐字节比较：`eprint`、`;` 调试日志、`check` 警告、回收诊断）；新增 `expect.msg_contains`（对实际错误 `message` 做**子串**匹配，必须与 `expect.error` 同条，否则清单非法 exit 2）。
- **官方一键**：`lfz.exe test --json` → **248 / 248 PASS，0 FAIL，0 ERROR，exit 0**；连续两轮输出**逐字节相同**（`run-01.json` = `run-02.json`，SHA-256 `98884ac41e8c2babb774bf83d047b77148b040079cc77a4d6158165945d33abf`）。`lfz.exe test`（人类可读）同样 **248 行 `PASS` / 0 `FAIL` / 0 `ERROR`**，末行「共 248 个用例，通过 248，失败 0，错误 0」，exit 0。
- **构成不变**：248 = 76 个自动发现 `.lfz`（`tests/lfz` 47 + `tests/csv` 29）+ **172 条** `tests/cases.json` 清单用例；`cases.json` 条目 **178** = 172 清单 + **6 条 `attach`**（attach 不增加 `total`，新增 3 条输出 oracle 全部是 attach，故**总数保持 248**）。
- **3 条 attach golden 改走 `expect.stderr`**（**内容与字节数原样不变，只改键**）：`lfz/test_dump.lfz` **581 B**、`lfz/test_switch.lfz` **35 B**、`lfz/test_enum_import.lfz` **24 B** —— 它们输出的是 `;` 调试日志，按新语义属**子进程真 stderr**，不再属 `print` 的 stdout。
- **新增输出 oracle（3 条 attach，正例）**：`test_builtins_io`（stdout `"\nx\na b\n\na\n"` = 10 B，**只含 `print`**；stderr `"\n\nb\ncheck 失败\n"` = 17 B，含 `eprint("b")` 与 `check(false)` 警告 → 证明 `print`/`eprint` **通道分离**）、`test_enum`（stdout `"<enum Status>\npaid\n3\n"` = 21 B）、`test_named_args`（stdout `"6\n3\n"` = 4 B）。
- **负例口径升级**：由「只断错误类」改为「**错误类匹配 + 关键负例消息子串核对**」。当前 **12 条**关键负例带 `expect.msg_contains`（只取该错误类的**稳定消息片段**，不取行号/列号/字节偏移）：`CosmosAnswerError` 1、`SyntaxError` 4（`;` 非独占、`;;` 已废弃、嵌套深度超限、枚举成员名重复）、`NameError` 1、`TypeError` 1、`ZeroDivisionError` 1、`OverflowError` 1、`FieldError` 1、`ValueError` 2（JSON 解析失败、`int("abc")`）。
- **判别力自检（负向控制）**：把 JSON 非法转义夹具换跑 `int("abc")` 后，`ValueError` 类仍匹配但 `msg_contains` 不再命中 → 判 **FAIL**（exit 1），证明子串断言不是同义反复；故意写错 stdout golden（2 B vs 实际 10 B）与 stderr golden（2 B vs 实际 17 B）同样判 **FAIL** 并给出 `stdout_diff` / `stderr_diff`。证据：`tests/evidence/2026-12-07-runner-fix/discriminative-controls.json`。
- **对照基线（逐条）**：与候选 02 已验收基线（`tests/evidence/2026-12-04-v2/candidate-02/lfz-test-run1.json`，248 条）比较 → `old_missing = 0`、`new_only = 0`、`verdict_changed = 0`（248/248 path 与 verdict 完全一致）；旧 229 是该 248 的子集，故 **229 全在且未变**。证据：`tests/evidence/2026-12-07-runner-fix/baseline-compare.txt`。
- **证据**：`tests/evidence/2026-12-07-runner-fix/`（两轮 `--json`、人类可读一轮、`golden-inventory.json` 逐 golden 的字节数 + SHA-256 + 实测比对、判别力对照组）。
- **发布基线**：发布物 `dist\lfz.exe` 即 **v2.0.1 候选 04**（1,485,824 B，SHA-256 `E53AB450…49D2`），248/248 两轮一致、golden 字节相同；工具链 clean 构建的 SHA **不可复现**（MSVC 链接时间戳/GUID 不同），故验收以该冻结文件为准，不以重建物哈希比对作为判据。

---

## V2 上一轮状态（2026-12-04，分支 `v2-language-identity`，候选 02；原文保留）

> 本节是候选 02 冻结时的 248 集合记录（当时 3 条 attach 走 `expect.stdout`）；其下的 2026-12-01 及更早段落是历史原文，保留不改。

- **被测二进制（当前最终候选）**：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`，`--version` = `lfz 2.0.0`（候选 01 `fa351b…` 与 fc95 runner 证据保留为历史）。
- **官方一键**：`Temp\V2\candidate-02\lfz.exe test --json` → **248 / 248 PASS，0 FAIL，0 ERROR，exit 0**；连续两次逐例 path/verdict 相同。
- **官方 Rust**：候选 02 串行/默认并行均为 **825 / 825**（824 + runtime fast-path 测试），作为当前发布候选计数。
- **构成**：**248 = 76 个自动发现 `.lfz`（`tests/lfz` 47 + `tests/csv` 29）+ 172 条 `tests/cases.json` 清单用例**。其中 `tests/lfz` 47 = 旧 43（含重写的 `test_dump`）+ 4 新正向（`test_enum`/`test_enum_import`/`test_switch`/`test_named_args`）；`tests/csv` 29 未变；清单 172 = 旧 157 + 15 条 V2 解析期负例。JSON 条目 157→175，其中 3 条为 `attach`，不增加 `total`。
- **`expect.stdout` attach（3，2026-12-04 当时口径）**：`lfz/test_dump.lfz`（581 B）、`lfz/test_switch.lfz`（35 B）、`lfz/test_enum_import.lfz`（24 B）；逐字节含换行/ASCII 冒号/`block L:C` 标签。**2026-12-07 起已按新 runner 语义迁移为 `expect.stderr`（内容不变），见顶部 V2 当前状态。**
- **旧 229 对照**：旧 229 个 path 全部仍在；除 `tests/lfz/test_dump.lfz` 按设计由 `ERROR`（旧 `;;`）变为 `PASS` 外，其余 228 条 verdict 不变；新增 19 条全部 PASS。
- **T30 扩展 runner**：`python -B tests/t30_csv_cli.py --binary target\release\lfz.exe --output-dir Temp\v2-stage\csv56` → **56/56 PASS、FAIL 0、SHA_UNCHANGED true**（fc95 runner 上回归；不计入 248，候选 02 未重跑）。
- **`;;` 检查**：`tests/lfz`、`tests/csv`、`tests/cases.json` 0 命中；新正向 0 命中；仅负例 `tests/fixtures/v2/neg/legacy_double_semi.lfz` 含 `;;`（迁移消息负例）。`app`/`examples`/`docs/guide`/`docs/slides`/`src` 仍有旧 `;;`，属对应 owner 的未完成迁移，不在本文件改写。
- **`bug-20261204-01` 已关闭（断言回填）**：`tests/lfz/test_enum.lfz` 内已加入 `attempt(() => Status["Missing"])` 三断言（`!r.ok`、`class == "FieldError"`、`value == nil`）；候选 01/02 均 PASS。**不新增文件/用例，默认总数仍 248**。
- **证据**：`tests/evidence/2026-12-04-v2/candidate-02/`（候选 02 两次 `--json`、三个 stdout golden、旧 229 对比）；`candidate-01/` 与父目录 fc95 runner 证据保留为历史；`docs/reports/V2-blackbox.md` 记录整合过程。

---

## 0. 2026-12-01 当前实测（当前状态）

### 0.1 结论

| 平台 / 环境 | 命令 | 结果 | 证据 |
|---|---|---|---|
| Windows（win32，PowerShell） | `dist\lfz.exe test` | **182/182 PASS，0 FAIL，0 ERROR，exit 0** | `tests/evidence/2026-12-01/windows-dist-blackbox.txt`（182 行 `PASS` + 汇总行，逐行可核对） |
| 同上（构建产物复跑） | `target\release\lfz.exe test` | **182/182 PASS，exit 0**（同源码重建产物，非冻结候选字节） | `tests/evidence/2026-12-01/windows-target-blackbox.txt` |
| 同上（本轮 test-engineer 独立复跑） | `dist\lfz.exe test` | **182/182 PASS，0 FAIL，0 ERROR，exit 0** | 本轮终端输出：`PASS` 行 182 条、`FAIL` 0 条、`ERROR` 0 条 |
| Linux（WSL2 Ubuntu 24.04.1，`rustc`/`cargo` 1.100.1 stable） | `./target/release/lfz test` | **182/182 PASS，0 FAIL，0 ERROR，exit 0** | `docs/reports/linux-compatibility-evidence/`（同一源码在 Linux 重新构建后实测；项目置于 WSL 家目录构建，避开 9p 文件系统误差） |

汇总行（Windows，逐字符稳定）：

```
汇总：共 182 个用例，通过 182，失败 0，错误 0
```

> 一致性提示：Windows 控制台以 GBK 代码页回显该行时，中文汉字可能出现乱码（数字不受影响），但**判定无歧义**；以退出码与 `PASS/FAIL/ERROR` 行数为准。

### 0.2 一个命令跑全部用例

- 打包/发布形态：`lfz test`（本机为 `dist\lfz.exe test`）；源码树形态：`cargo run --quiet -- test` —— 两条命令**完全等价**。
- 自动发现规则：默认发现根为 `tests/`，递归收集 `tests/**/*.lfz`（大小写不敏感，**排除 `tests/fixtures/`**），并执行 `tests/cases.json` 中声明 `expect.error` 的负例；用例稳定排序输出。
- 每个用例一行 `PASS/FAIL/ERROR <name>`，末尾汇总行；退出码 `0` = 全 PASS，`1` = 有 FAIL，`2` = 有 ERROR / runner 环境错误。助教侧**只需一条命令**即可看到全部结果。

### 0.3 解释器候选

- 被测二进制：`dist/lfz.exe`，**1,137,664 B**，SHA256 `f0d483f7a0cbf2d9c45da5bd684327f8ac177ac4c2378e23230eba86d29a4ed9`（T29 冻结候选；本轮已用 `Get-FileHash` 复核，与事实表一致）。
- 上文 **Windows 侧的 `dist\lfz.exe` 针对该冻结候选字节**；**Linux 侧（及 Windows 的 `target\release\lfz.exe` 重建产物）为同一源码重新构建的产物，功能结论一致但二进制字节不同**。T12→T27/T28 期间用例集**只增不删**，既有断言未被放宽。

### 0.4 覆盖构成

- **182 = 43 个自动发现正向 `.lfz` + 139 条 `tests/cases.json` 声明用例**（139 条中 138 条为 `.lfz` 负例、1 条为 `fixtures/plain_ok.txt` 非 `.lfz` 正例）。
- **182 由 T12 的 166 扩展而来**：T12/旧阶段基数 166 之上，新增 **T14–T27 功能用例**——T15 受控错误恢复（`test_t15_{batch,errors,results,state}.lfz` + 8 条负例）、T27 `findIndex`（`test_find_index.lfz`、`test_find_index_shadow.lfz`、`test_find_index_shadow_noncallable.lfz`）、T28 数组 `push` 重绑定（`test_push_rebinding.lfz`）等；既有用例文件与既有断言**未删除、未放宽**。
- **覆盖矩阵仍以 `tests/coverage-matrix.md` 为准**（特性 × 用例组 → 状态 → 证据）；其顶部 T12 快照同为当前口径，历史小节按原日期保留。本报告只陈述运行结果与构成，不替代矩阵。

### 0.5 与历史数字的关系（重要）

**本节的 182 是本轮（2026-12-01）在冻结候选二进制上的实跑结果**，**不是**对历史 90 / 130 / 166 / 178 任何一次记录的重写或替代叙述。历史阶段（P5.1–P5.8 的 29→51→82→85→87→90、T11-13 的 130、T12 的 166、T15 的 178、T16-B 基线 178）各自保留在其原段落与 §9 回归记录中，口径以当时命令与当时候选版本为准。

---

# 【历史】T12 当前实测快照（2026-10-25，原文保留）

release 1.4.0正式黑盒 **166/166 PASS，0 FAIL/ERROR，exit 0**；原130项保留，新增4正例组64 assert及32负例。另 `tests/t12_cli_check.py --lfz target/release/lfz.exe --output Temp/T12/test-engineer/recheck.json --full-suite` 可执行91项进程验收（含一次正式全量），本轮91/91通过。

完整报告见 [T12-blackbox.md](../docs/reports/T12-blackbox.md)，一手证据见 `docs/reports/T12-blackbox-evidence/`。解释器SHA256 `fb8e5653827de1e1c3f73b81d37f21314ad41adfdc4d99f37cb8ca5f6491f47d`。下面旧90/130等数字属于各自历史阶段，不是当前总数。

---

# LFZ 黑盒测试集 — 测试报告（P5）

> 交付物：评分项 2（20 分）｜ 负责人: test-engineer ｜ 状态: **定稿（P5.4）+ 等价路径补测（P5.6）+ 容量溢出回归（P5.7）+ 解析期上限回归（P5.8）** ｜ 最后更新: 2026-09-27
> 测试对象: LFZ 解释器（`cargo run -- test` runner + `lfz` 解释器） ｜ 基线: P3 解释器核心 `v0.2.0`
> 事实源: `docs/spec/{syntax,semantics,interface-contract}.md`（冻结 v1 + §3.8/§3.9 解析期上限 v1.1 补钉） ｜ runner 契约: `docs/tooling/runner-contract.md`（v1.2）
> 配套文件: 覆盖矩阵 `tests/coverage-matrix.md`；用例 `tests/lfz/**/*.lfz` + `tests/fixtures/**` + 清单 `tests/cases.json`

---

## 1. 概述

本测试集是 LFZ 语言的**黑盒测试集**：只依赖 `docs/spec/` 声明的**公开语法与语义**判定解释器行为是否正确，**不读解释器实现代码**、**不修改解释器源码**。目标是证明 LFZ 解释器实现了 spec 声明的**全部语言特性**，且行为符合 spec。

**定稿结论**：`cargo run --quiet -- test` → **90 用例全绿（90 PASS / 0 FAIL / 0 ERROR，退出码 0）**；覆盖 `docs/spec/` 声明的语言特性全集、`interface-contract.md` §10.7 全表 **54** 个内置（53 黑盒 + 1 由 Rust 单测）、§8.1 **12** 个错误类（11 黑盒 + 1 由 Rust 单测）。**P5.6** 依 verifier《P9-verification.md》rev.2 §9.4 建议，为规范声明「两种写法等价」的路径补**双路**用例（专节见覆盖矩阵 §1.3）。**P5.7** 为 `bug-20260927-03`（`repeat` 容量溢出）与 `bug-20260927-04`（`range` 超大 `n`）修后补 2 条负例（断言类 `OverflowError`；直跑 exit 2，不再 panic），防回归（见 §7）。**P5.8** 为新增的解析期上限 `syntax.md` §3.8（`PARSE_DEPTH_LIMIT = 1000`）与 §3.9（`AST_DEPTH_LIMIT = 10000`）补**限内放行正例 + 超限负例**双向回归：`(`×1001 / `1+1+…`×10000 → `SyntaxError`（直跑 exit 2，不再 panic / abort），`(`×1000 / 9999 项 → exit 0（见 §5.1 / §9）。

---

## 2. 测试方法

### 2.1 黑盒原则

- 只用 LFZ **语言本身**编写正向用例（`tests/lfz/**/*.lfz`，用内建 `assert`/`check` 表达断言）。
- 只依赖 spec 公开行为；spec 未定义处不自行假设（如溢出语义以 spec 补钉为准）。
- **不读解释器实现、不改解释器源码**；发现缺陷只出缺陷单（§7），由 core-dev / runtime-dev 修复。
- 每个用例可单独运行、互不依赖；用例文件之间不共享全局状态假设。

### 2.2 runner 契约（`runner-contract.md` v1.2，T-R1 … T-R4）

| 条目 | 内容 | 本测试集的遵循方式 |
|---|---|---|
| **T-R1** | 用例执行链与 `lfz run` 一致；缺/非法 `#42` → `CosmosAnswerError`（判 ERROR，退出码 2） | 所有 `.lfz` 首行恒为 `#42` |
| **T-R2** | 负例经 `cases.json` 的 `expect.error` 声明（取值必须是 §8.1 的 12 类名之一）；夹具放非自动发现处 | 62 负例放 `tests/fixtures/`，在 `tests/cases.json` 声明 |
| **T-R3** | 仅 `AssertionError`（`assert` 失败 / `fail`）判 FAIL；`check` 失败非致命（PASS）；`expect` 不符判 FAIL | 错误类断言以「类名一致」为准；`check` 用例断言非致命 |
| **T-R4** | 默认发现根 `tests/`；递归 `*.lfz`（大小写不敏感）；排除 `fixtures/`；结果稳定排序 | 27 个正向 `.lfz` 放自动发现域，62 负例放 `fixtures/` |

### 2.3 断言与判定口径

- **正向**：`assert(cond, msg)`（失败致命 → `AssertionError`）；`check(cond, msg)`（软检查，读返回值，非致命，A4）。
- **负例**：只断言**错误类**（§8.1 的 12 类名之一），**不逐字断言中文消息 / 行号 / 列号**（理由见 §6）。**V2（2026-12-07）起**：关键负例另用 `expect.msg_contains` 做**消息子串**核对（12 条，见顶部 V2 段），仍不逐字断言整条消息、不绑行号/列号。
- 判定与退出码（D-008 / 契约 §4–§5）见 §3.2。

### 2.4 每特性 ≥3 用例（正常 / 边界 / 错误）

以 `docs/spec/` 特性清单为基准逐特性建用例组：**正常**（happy path）、**边界**（空 / 极值 / 单元素 / 嵌套 / 快照 / 极端形态）、**错误**（期望抛错的负例）。命名：用例组文件 `test_<特性>.lfz`；断言消息 `<特性>_<场景>_<期望>`，保证失败可定位。详见覆盖矩阵 §1–§3。

---

## 3. 运行方式

### 3.1 命令

```bash
# 一键运行全部用例（在仓库根目录）
cargo run --quiet -- test
```

- 默认发现根 = cwd 下 `tests/`；递归收集 `tests/**/*.lfz`（**排除 `tests/fixtures/`**）；读取 `tests/cases.json` 声明负例。
- 每用例一行 `PASS/FAIL/ERROR <name>`；末尾汇总行逐字符稳定：`汇总：共 <N> 个用例，通过 <P>，失败 <F>，错误 <E>`。
  - 机器可读：`cargo run --quiet -- test --json` → **末行**为汇总 JSON（`ok/total/passed/failed/errored/cases`；本测试集实测 `{"ok":true,"total":90,"passed":90,"failed":0,"errored":0,...}`）。
  - **注意（已知工具链偏差，待 team-lead / tooling-dev 裁定）**：契约 §9.3 的输出重定向仅覆盖内建 `print` / `input` 提示，**未覆盖 `;;` dump 指令**——`;;` 文本仍写 stdout，含 `;;` 的用例（`test_dump.lfz`）会使 `--json` 的 stdout 出现**多行**（JSON 恒在**最后一行**）。此为 **runner/CLI 契约与实现间隙**（非黑盒测试集缺陷，`src/**` 未改）；机器消费建议取 stdout 最后一行。主要交付命令为**非 `--json`** 的 `cargo run --quiet -- test`，不受此影响。

### 3.2 退出码语义（`0` / `1` / `2`）

| 退出码 | 条件 |
|---|---|
| `0` | 全部用例 **PASS**（本测试集目标状态） |
| `1` | 无 `ERROR`，但存在 **FAIL**（测试失败：仅 `AssertionError` 且未在清单声明） |
| `2` | 存在 **ERROR**（任一非 `AssertionError` 未被清单声明的错误类，含缺 `#42`）；或 runner 环境错误（参数 / 缺目录 / 清单非法 / 未发现用例） |

### 3.3 环境

- 平台: Windows（win32）；Shell: PowerShell。**无第三方依赖**，仅需 Rust 工具链。
- 构建: `cargo build`；测试运行器为 CLI 内建 `lfz test` 子命令。

---

## 4. 用例总数与构成（**90**）

| 构成 | 数量 | 说明 |
|---|---|---|
| 正向自动发现 `.lfz` | **27 文件 / 599 `assert`** | `tests/lfz/**/*.lfz`，首行恒 `#42` |
| ├ 基础语言特性（P5.1） | 7 文件 / 114 | 字面量 / let-var / 算术 / 优先级 / 除法取模 / i64 边界 / `#42` |
| ├ 控制流·函数·闭包·结构体·管道·插值·`;;`·A1·A6（P5.2） | 10 文件 / 179 | 见覆盖矩阵 §1 |
| ├ 内置函数全表（P5.3） | 8 文件 / 263 | 见覆盖矩阵 §2 |
| ├ 等价路径双路补测（P5.6） | 1 文件 / 41 | `test_equivalence_paths.lfz`；见覆盖矩阵 §1.3 |
| └ 解析期上限边界补测（P5.8） | 1 文件 / 2 | `test_parse_limits.lfz`；见覆盖矩阵 §1.1 / §5.6 |
| 负例清单 `expect.error` | **62** fixture | `tests/fixtures/**` + `tests/cases.json`（P5.1–P5.4 的 58 + **P5.7 的 2** + **P5.8 的 2**） |
| 正向豁免（非 `.lfz`） | **1**（`fixtures/plain_ok.txt`） | 非 `.lfz` 不要求 `#42`，判正常 PASS |
| **合计** | **90** | `cargo run --quiet -- test` → **90 PASS / 0 FAIL / 0 ERROR**，exit 0 |

**错误类分布**（`expect.error` 逐类计数，合计 62）：`CosmosAnswerError` 5、`SyntaxError` 13、`NameError` 1、`TypeError` 11、`IndexError` 6、`FieldError` 4、`ZeroDivisionError` 3、`OverflowError` 7、`ValueError` 10、`AssertionError` 1、`RecursionError` 1、`IOError` 0（见 §5.3 / §6）。

---

## 5. 覆盖矩阵摘要

> 完整矩阵见 `tests/coverage-matrix.md`。

### 5.1 语言特性覆盖

| 特性域 | 状态 | 证据 |
|---|---|---|
| 词法：int/float/string(+转义)/bool/nil 字面量、`#42` 前导严格性、i64 边界 | ✅ 通过 | 覆盖矩阵 §1.1（词法行） |
| 绑定：标识符、`let`/`var`、复合赋值 | ✅ 通过 | 同上 |
| 表达式：算术、比较、逻辑（含短路）、一元、优先级、`/`（float）、`div`、`%` | ✅ 通过 | 同上 |
| 语句：`if`/`else`（语句+表达式）、`while`、`for`（array/range）、`break`/`continue`、`return` | ✅ 通过 | 同上 |
| 函数：声明/调用/参数/返回值/递归/函数字面量/函数作值/同一性 | ✅ 通过 | 同上 |
| 闭包（A2）：按 cell 捕获、多实例/多闭包/循环每轮 | ✅ 通过 | 同上 |
| 结构体：字面量/模板/平拷贝/匿名/动态字段/`.k ≡ ["k"]`/方法 vs 数据面（A5）/`del` | ✅ 通过（`s.k≡s["k"]` **读/写/调用双路**；bug-20260927-01 已修复） | 同上（覆盖矩阵 §1.3） |
| 管道 `\|>`：data-last / `_` 占位 / 链式 / 组合 | ✅ 通过 | 同上 |
| 富字符串插值：多段/嵌套/格式说明符/`\$` | ✅ 通过 | 同上 |
| `;;` dump：作用域链/遮蔽去重 | ⚠️ 部分（执行不报错；文本见 §6） | 同上 |
| 引用语义（A1）：原地修改 + 内置返回新值 + 负索引 | ✅ 通过 | 同上 |
| 环安全（A6）：自引用容器 `==` 等价 | ✅ 通过（`<cycle>` 文本见 §6） | 同上 |
| **等价路径**：`s.k≡s["k"]`（读/写/调用）、复合赋值脱糖、管道 data-last 脱糖、块注释≡空格、`a--b`、短路 | ✅ 通过（两写法均有用例且结果一致） | 覆盖矩阵 §1.3（P5.6） |
| 错误模型（§8.1） | ⚠️ 部分（11/12 黑盒 + `IOError` 由 Rust 单测） | §5.3 / §6 |
| **解析期上限**：§3.8 嵌套深度 `1000` / §3.9 AST 深度 `10000`（限内放行 + 超限 `SyntaxError`） | ✅ 通过（双向；负例直跑 exit 2，不 panic） | 覆盖矩阵 §1.1 / §5.6（P5.8） |
| 可移植性 / 入口一致性 | ⏭ 待实现（P5.5） | 覆盖矩阵 §9 |

### 5.2 内置函数覆盖（§10.7 全表 **54** 个）

- **覆盖数：53 / 54**（正向断言 + `expect.error` 负例逐项覆盖）。
- **跳过数：1** —— `input`：runner 不提供 stdin 约定，`input()` 可能 EOF 或**阻塞**（不可复现）→ 跳过自动发现用例，**由 Rust 单测覆盖**（`src/builtins.rs::tests::input_reads_line_crlf_and_eof`，EOF→`IOError`）。
- 关键不变量：A1「返回新值不改原容器」在 10 个容器更新内置有 `*_does_not_mutate` 断言；A5 数据面在 `keys/values/entries/has/len/del` 断言排除方法字段；`data-last` 经 `test_pipe.lfz` 组合验证。
- 逐项表见覆盖矩阵 §2。

### 5.3 错误类覆盖（§8.1，**12** 个具体类 + 基类）

| 错误类 | 数量 | 状态 |
|---|---|---|
| `CosmosAnswerError` | 5 | ✅ 黑盒通过 |
| `SyntaxError` | 13 | ✅ 黑盒通过（含 P5.8 解析期上限 `parse_nesting_overflow` / `ast_depth_overflow`） |
| `NameError` | 1 | ✅ 黑盒通过 |
| `TypeError` | 11 | ✅ 黑盒通过 |
| `IndexError` | 6 | ✅ 黑盒通过 |
| `FieldError` | 4 | ✅ 黑盒通过（`del`×2 + 缺失键读 `.k`/`["k"]`×2） |
| `ZeroDivisionError` | 3 | ✅ 黑盒通过 |
| `OverflowError` | 7 | ✅ 黑盒通过（`overflow_add` / `abs_i64_min` / `int_inf` / `sum_overflow` / `ceil_inf` + **P5.7 新增 `repeat` / `range` 容量溢出**） |
| `ValueError` | 10 | ✅ 黑盒通过 |
| `IOError` | 0 | ⏭ 黑盒跳过（环境相关）→ **Rust 单测覆盖**（见 §6） |
| `AssertionError` | 1 | ✅ 黑盒通过 |
| `RecursionError` | 1 | ✅ 黑盒通过 |
| `LfzError`（基类） | — | 不适用（基类不直接抛出，spec §8.1） |

> 结论：**11/12 类黑盒覆盖；`IOError` 由 Rust 单测覆盖**（任务授权允许）。逐类证据（fixture → manifest 名）见覆盖矩阵 §3 / §5。

---

## 6. 不可断言项与理由

runner 契约 §6 / §9.3：非 `--json` 模式下程序 `print` / `;;` 写 stdout、`check` 警告写 stderr，runner **不捕获程序 stdout**；`--json` 下程序输出重定向到 stderr，但 JSON 仅含 verdict / 错误字段。故下列项**无法在黑盒 LFZ `assert` 中逐字判定**，采用「诚实标注 + 保底不报错 + 注明替代覆盖者」：

| # | 不可断言项 | 为什么测不到 | 由谁覆盖 |
|---|---|---|---|
| 1 | `;;` dump 的**输出文本**（行格式、内→外顺序、遮蔽去重） | `;;` 写程序 stdout，runner 不捕获；`--json` 下亦不重定向（契约 §9.3 仅覆盖 `print`/`input` 提示，见 §3.1 注意） | 黑盒保底「执行不报错」+ Rust 单测渲染逻辑 + 带外人工观察。**V2（2026-12-07）起**：`;` 调试日志可用 `expect.stderr` 逐字节断言（`test_dump`/`test_switch`/`test_enum_import` 已启用） |
| 2 | 自引用容器的 **`<cycle>` 渲染字面量** | 写 stdout；渲染文本非可返回值 | 黑盒 `==` 环等价 + Rust 单测显示渲染 |
| 3 | 错误用例的**中文消息文本** | 消息措辞无契约稳定性保证；黑盒无读取消息通道 | 黑盒只断言**错误类**；Rust 单测逐条断言消息（`src/error.rs::tests`）。**V2（2026-12-07）起**：12 条关键负例已用 `expect.msg_contains` 做**稳定子串**核对（不逐字、不绑行列），见顶部 V2 段 |
| 4 | 错误的**行号 / 列号**（span） | LFZ 程序内无反射自身 span 能力 | Rust 单测（`src/error.rs`）+ CLI e2e（`tests/cli.rs`） |
| 5 | `input()` 的端到端行为 | runner 不提供 stdin；`input()` 可能 EOF 或**阻塞** | **跳过**；Rust 单测 `src/builtins.rs::tests::input_reads_line_crlf_and_eof` |
| 6 | 程序 **stdout 捕获 / 逐字比对**（`print`/`eprint`/`check` 警告） | 契约 §6：程序输出不捕获 | 黑盒仅断言返回值/不报错；CLI e2e `tests/cli.rs::json_run_print_*`。**V2（2026-12-07）起**：`expect.stdout`（仅 `print`）与 `expect.stderr`（真 stderr）可逐字节比对，`test_builtins_io` 已用作通道 oracle |
| 7 | 内置名作**一等值**（`type(type)`） | spec §10.7 未声明（示例均传 lambda） | 不作断言（仅 `type(<lambda>)=="function"`） |
| 8 | `traceback` **折叠** / `--json` 字段**逐字符** | 属 runner/CLI 输出契约，非语言内可观察量 | Rust 单测 + CLI e2e |

---

## 7. 已知缺陷

| 缺陷单 | 现象 | 严重度 | 影响用例 | 状态 |
|---|---|---|---|---|
| **bug-20260927-01** | 经方括号取得的方法值再调用时不绑定 `self`：`p["norm2"]()` → `NameError`（`.字段()` 调用点正常） | 中 | `test_structs.lfz` 中「方括号调用方法」未断言 | ✅ **已修复**（commit `6aabdf5`）→ **P5.6 补端到端用例并回归**：`struct_method_call_bracket` / `method_bracket_mutates_same_instance` + `equiv_method_two_call_forms_equal` / `equiv_self_mutation_*` |
| **bug-20260927-03** | `repeat(n, s)` 超大 `n` → **Rust panic（进程崩溃 / exit 101）**；spec 要求 `OverflowError` | 高 | 无（原 85 黑盒未覆盖该入参） | ✅ **已修复**（runtime-dev，`OverflowMsg::Capacity`）→ **P5.7 补负例并回归**：`builtin_repeat_capacity_overflow` PASS；直跑 exit 2 |
| **bug-20260927-04** | `range(n)` 超大 `n` → **Rust panic（进程崩溃 / exit 101）**（规范原静默，ADR [2026-09-27 21:10] 裁定统一为 `OverflowError`） | 中 | 无（原 85 黑盒未覆盖该入参） | ✅ **已修复**（runtime-dev）→ **P5.7 补负例并回归**：`builtin_range_capacity_overflow` PASS；直跑 exit 2 |

> 缺陷修复前，对应用例在矩阵中标注为「未断言 / 阻塞」，**不删除、不放宽**任何已有断言。本批为修复**后**补测，属新增断言，未改动既有断言。

---

## 8. 如何复现（可复制命令）

在仓库根目录（Windows PowerShell）执行：

```powershell
# 0) 确保 Rust 工具链在 PATH（如未配置）
$env:Path += ";$env:USERPROFILE\.cargo\bin"

# 1) 构建（应 0 warning / 0 error）
cargo build

# 2) 一键运行全部黑盒用例（应 90 PASS / 0 FAIL / 0 ERROR，退出码 0）
cargo run --quiet -- test
#   查看退出码：
#   echo $LASTEXITCODE     # → 0

# 3) 机器可读输出（选做；stdout 为唯一一行 JSON）
cargo run --quiet -- test --json

# 4) 解释器单元/集成测试回归（该计数随 `src/**` 变更而变；本测试集以黑盒命令 90/90 为准）
cargo test
```

**预期输出（末尾汇总行，逐字符稳定）**：

```
汇总：共 90 个用例，通过 90，失败 0，错误 0
```

---

## 9. 回归记录

| 日期 | 批次 | 命令 | 结果 |
|---|---|---|---|
| 2026-09-27 | P5.1 | `cargo run --quiet -- test` | 29/29 PASS，exit 0 |
| 2026-09-27 | P5.2 | `cargo run --quiet -- test` | 51/51 PASS，exit 0 |
| 2026-09-27 | P5.3 | `cargo run --quiet -- test` | 82/82 PASS，exit 0；`cargo test` 431 passed |
| 2026-09-27 | **P5.4（定稿）** | `cargo clean -p lfz; cargo build` | **0 warning / 0 error** |
| 2026-09-27 | **P5.4（定稿）** | `cargo run --quiet -- test` | **82 PASS / 0 FAIL / 0 ERROR，exit 0** |
| 2026-09-27 | **P5.4（定稿）** | `cargo test` | **431 passed / 0 failed / 0 ignored**（361+42+16+12） |
| 2026-09-27 | **P5.6（等价路径补测）** | `cargo clean -p lfz; cargo build` | **0 warning / 0 error** |
| 2026-09-27 | **P5.6（等价路径补测）** | `cargo run --quiet -- test` | **85 PASS / 0 FAIL / 0 ERROR，exit 0**（+3 用例） |
| 2026-09-27 | **P5.6（等价路径补测）** | `cargo test` | **432 passed / 0 failed / 0 ignored**（lib 362+42+16+12；`src/**` 未改） |
| 2026-09-27 | **P5.7（容量溢出回归）** | `cargo run -q -- test` | **87 PASS / 0 FAIL / 0 ERROR，exit 0**（+2 负例：`repeat`/`range` 容量溢出 → `OverflowError`） |
| 2026-09-27 | **P5.7（容量溢出回归）** | `cargo run -- run tests/fixtures/{repeat,range}_capacity_overflow.lfz` | 均 `OverflowError: 容量溢出：所需容量超出可分配上限`，`$LASTEXITCODE = 2`（不再 panic / 101） |
| 2026-09-27 | **P5.7（容量溢出回归）** | `cargo test` | **451 passed / 0 failed / 0 ignored**（lib 368 + main 47 + cli 24 + test_runner 12；runtime-dev 修复批后即时实测。注：tooling-dev 的 `;;`×`--json` 修复批并发进行中，其后 `tests/cli.rs` 计数会变——本测试集只以 `cargo run -q -- test` 的 87/87 为准） |
| 2026-09-27 | **P5.8（解析期上限回归）** | `cargo build` | **0 warning / 0 error** |
| 2026-09-27 | **P5.8（解析期上限回归）** | `cargo run -q -- test` | **90 PASS / 0 FAIL / 0 ERROR，exit 0**（85→…→90：本批 +2 负例 +1 正例文件） |
| 2026-09-27 | **P5.8（解析期上限回归）** | `cargo run -- run tests/fixtures/{parse_nesting_overflow,ast_depth_overflow}.lfz` | 均 `SyntaxError`（`嵌套深度超限（超过 1000 层）` / `表达式嵌套过深（超过 10000 层）`），`$LASTEXITCODE = 2`（不 panic / abort）；正例 `test_parse_limits.lfz` → exit 0、stderr 空 |
| 2026-09-27 | **P5.8（解析期上限回归）** | `cargo test` | **482 passed / 0 failed / 0 ignored**（lib 379 + main 48 + cli 28 + test_runner 12 + unit 15；`src/**` 含 §3.8/§3.9 变更后的实测，非本批引入） |

> 解释器每次变更后，本测试集须复跑全量并把结果追加到本表；回归结果同时作为 verifier 独立验收（P9）的输入。

## 10. T11-13 v1.1 黑盒增量（2026-10-24，当前结果）

**当前全量 130 PASS / 0 FAIL / 0 ERROR，exit 0；连续运行两次一致。** 前文 90/90 为 P5.8 历史记录。本批新增 4 正例组、63 assert、36 负例；全量现为 31 正例文件、662 assert、98 错误负例、1 非 .lfz 正例。既有测试内容未修改。

新增文件：tests/lfz/test_v11_{range,string,unicode_math,io}.lfz；tests/fixtures/v11_*.lfz；cases.json 仅追加错误类声明。覆盖范围与边界见 coverage-matrix.md §10。

复现：从项目根目录先保证 Temp/ 存在，然后运行：

```powershell
./target/release/lfz.exe test --json > Temp/v11-blackbox.json 2> Temp/v11-blackbox.stderr.txt
$LASTEXITCODE
./target/release/lfz.exe test --json > Temp/v11-blackbox-repeat.json 2> Temp/v11-blackbox-repeat.stderr.txt
$LASTEXITCODE
```

两次 stdout 均为单个可解析 JSON，汇总均 {"ok":true,"total":130,"passed":130,"failed":0,"errored":0}；两次退出码均 0。原始 stdout 留存 tests/evidence/T11-13-blackbox.json 与 tests/evidence/T11-13-blackbox-repeat.json。stderr 是既有测试的正常输出。

IO 正例固定先覆盖写 Temp/v11_io_roundtrip.txt，再追加并读取，最后覆盖空串；重复运行无状态依赖。错误路径使用 Temp/v11_missing_dir/no_file.txt（运行前该父目录须不存在）。本批没有断言 append 首次创建、非法 UTF8、OS 权限差异；runner 只断言错误类，不独立断言退出码/精确错误文本。没有主动运行会崩溃的压力测试。

| 日期 | 批次 | 命令 | 结果 |
|---|---|---|---|
| 2026-10-24 | T11-13 | target/release/lfz.exe test --json（两次） | 130/130 PASS，exit0；4 新正例组 +36 负例 |

## T14非执行check公开进程补充（2026-10-29）

新增tests/t14_cli_check.py **117/117通过，exit0**；覆盖三来源/JSON/CODE边界/usage/加载位置/非静态保证/18文件字节哨兵组合及旧run兼容。最终83f56a19…/774656B，完整报告[ T14黑盒报告 ](../docs/reports/T14-blackbox.md)，原始证据docs/reports/T14-blackbox-evidence/final-cli-corrected-20261029.json。官方LFZ runner仍166；本轮不改任何既有LFZ/Rust/manifest用例，不叠加计数。首次116/117为作者非法UTF8 oracle误写，原JSON保留，按既有规范纠正新脚本后117通过；不是产品缺陷修复。

## T15受控错误恢复（2026-10-29）
官方178/178、0失败/错误、exit0；旧166+4正LFZ+8新增清单负例。公开精确进程13/13（另计），Result/九类可捕错误/嵌套状态/副作用/trace恢复/边界与容量传播全过。指定1a5a3d1c…/782848B，详情[ T15黑盒报告 ](../docs/reports/T15-blackbox.md)与T15-blackbox-evidence。原131清单值前缀保留，旧用例未改，Recursion资源边界未做真实abort，交单元/独立安全见证。

## T16-B模块图公开进程（2026-10-30）
公开tests/t16b_cli_check.py 38/38通过、exit0，锁8ea375dc…/859136B；旧65a29新增模块check0/1红测保留。涵盖三来源/非执行/真实文件位置/上下文兼容/run零副作用拒绝与bytes/depth边界。官方178基线不变，本轮不改原LFZ/Rust/cases值或将38并入官方数。详见[ T16-B黑盒报告 ](../docs/reports/T16-B-blackbox.md)。
