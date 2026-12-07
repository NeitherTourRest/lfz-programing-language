# P10 交付完整性核对报告 — 对照 `task-info.md` 8 项提交物

> 作者：release-manager ｜ 日期：2026-09-27 12:28 ｜ 核对基线 HEAD：**`ab36f81`**（分支 `main`）
> 核对依据：`task-info.md`（§「作业提交的内容」8 项 + §「评分原则」5 项 20/20/10/20/30）、`.opencode/team/REQUIREMENTS.md`（v1 需求矩阵）、`docs/spec/`（语法/语义唯一事实源）
> **口径声明**：本报告只回答「**交付物齐不齐 / 在哪 / 能否按命令复现**」；「**功能对不对**」由 verifier 的 `docs/reports/P3-verification.md`（rev.3 PASS）与 `docs/reports/P9-verification.md`（CONCERNS）回答。两者互补，本报告不替代验收结论。

---

## 2026-12-07 v2.0.1 发布（runner 通道分离修复 + 黑盒 oracle 增强，tag `v2.0.1`）

> 复核人：release-manager ｜ 日期：2026-12-07 ｜ 分支 **`v2-language-identity`**
> 发布物：`dist/lfz.exe` = **候选 04 冻结文件**同字节（来源 `Temp/V2/candidate-04/lfz.exe`，Temp 不入库），**1,485,824 B**，SHA-256 **`E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`**，`--version` = **`lfz 2.0.1`**
> 版本锚点：annotated tag **`v2.0.1`** 指向包含本节的提交（对象 SHA 记入 §G 回执，tag 打完后由 post-tag 普通提交补记，不写入被 tag 的提交自身）；`v2.0.0`/`v1.4.0` 均未移动。
> 口径不变：本节只回答「**齐不齐 / 在哪 / 能否按命令复现**」；「**对不对**」以 verifier 的 `runner-fix-independent-review.md`（runner 修复两方向回归）与 `V2-final-verification.md`（功能 **GO**；性能 **R304 OPEN**）为准。
> **发布物唯一性**：本版一律使用候选 04 冻结文件；同源码 clean 构建的 SHA **不可复现**（MSVC 链接器 PE 时间戳/调试 GUID，两枚 clean 产物仅差 20 B / 5 段），不重建、不比对重建 SHA（见 §C.4）。

### A. v2.0.0 → v2.0.1 变化点

`git log --oneline v2.0.0..HEAD`：tag 之后共 **30** 个提交 + 本轮发布提交。按关注点归类：

| 类别 | 变化 | 代表提交 |
|---|---|---|
| **fix(runner)** | `expect.stdout` 只比逻辑 stdout；新增 `expect.stderr`（子进程真 stderr 逐字节）与 `expect.msg_contains`（错误消息子串，须与 `expect.error` 同条）；`test --json <case>` 以 `LFZ_TEST_CAPTURE_CHILD=1` 由子进程 `stdout_hex` 携带捕获；`;` 调试日志仍走 stderr（V2-contract §31 未变）；人类/JSON 报告按流标 `stdout_diff`/`stderr_diff`；`attach` 不增计数 | `90a5275` |
| **test(blackbox)** | 3 条 attach golden 由 `expect.stdout` 迁到 `expect.stderr`；新增 `test_builtins_io` 的 stdout/stderr 双 oracle、`test_enum`/`test_named_args` stdout golden；12 条负例以 `msg_contains` 核关键子串 | `23ea3e1` |
| **docs(review)** | runner 修复独立评审（真实缺陷 A/B 复现、两方向回归、6 attach 逐字节核、旧 229 零回归） | `6546d14` + [`runner-fix-independent-review.md`](runner-fix-independent-review.md) |
| **chore(release)** | `Cargo.toml`/`Cargo.lock` version `2.0.0 → 2.0.1`（仅版本行） | `1a7a1a3` |
| 期间已入库的其它交付 | 教程网页（`docs/tutorial/lfz-tutorial.html`）、6 个演示/游戏、LFZ Studio GUI runner、PPT 13 页 10 分钟版 + PDF + 13/13 目检、V2 Agent 对照、fresh Python 对照、R304 重建基线窗、Windows 825/Linux 789 重建复核、项目结构文档 | `a3dbcb9`…`7a1f548`、`cc0dfcc`、`a607c46` |

**修复语义（要点）**：修复前 runner 把子进程 stderr 当逻辑 stdout，导致「`eprint` 假通过 / `print`+`eprint` 假失败」；修复后两通道分离，`attach` 的 `;` 日志断言改挂 `expect.stderr`。黑盒计数不变：**248 = 47（`tests/lfz`）+ 29（`tests/csv`）+ 172（`cases.json` 计数用例）**；`cases.json` 共 **178** 条目 = 172 + **6 attach**（`test_dump`/`test_switch`/`test_enum_import`/`test_builtins_io`/`test_enum`/`test_named_args`），含 **12** 条 `msg_contains`。

### B. 8 项提交物（`task-info.md` §「作业提交的内容」，v2.0.1 现状）

| # | 提交物 | 实际位置 | 复现命令 / 本轮证据 | 状态 |
|---|---|---|---|---|
| 1 | 语法规则文档 | `docs/spec/syntax.md`（109,364 B）、`semantics.md`（74,402 B）、`interface-contract.md`（178,419 B）、`V2-contract.md`（34,023 B） | 本轮未改 spec；V2 契约 §31–§33 + I1–I8 仍在（调试范围 `;`、enum/switch/命名实参） | ✅ 齐备 |
| 2 | 解释器源程序（评分项 1） | `src/**` **26** 个 `.rs` + `Cargo.toml`/`Cargo.lock`（**2.0.1**） | 候选 04（同源码 HEAD `002dc2c` + 版本行）：Rust **841/841** 并行 + 串行各一遍（825 基线 **+16** = runtime 三态 sink 3 + runner 单测 6 + `tests/test_runner.rs` 集成 7）；`dist\lfz.exe test --json` **248/248**（两次逐字节同、等于 golden） | ✅ 齐备（Windows 841；Linux 未在本轮重跑，见 §D） |
| 3 | 完整黑盒测试集（评分项 2） | `tests/lfz` 47 + `tests/csv` 29 + `tests/cases.json` 178 条目（172 用例 + 6 attach）+ `tests/fixtures/v2/` + `tests/REPORT.md` + `tests/coverage-matrix.md` + `tests/evidence/2026-12-07-runner-fix/` | 默认 `lfz test --json` **248/248**、stderr 0 B；旧 **229** 零回归；3 条 attach golden 已按新通道迁移并逐字节核（`runner-fix-independent-review.md` §5.3） | ✅ 齐备 |
| 4 | 性能测试报告（评分项 3） | `docs/reports/V2-performance-final.md`、`V2-python-comparison-fresh.md`、`R304-window-20261206.md`（+ 独立复核）及历史报告 + `benchmarks/t25`、`benchmarks/t30` harness | 与 v2.0.0 同口径：R304 重建基线窗 **18/19**（唯一 FAIL `numeric_loop 10000` 18.6215 vs 线 17.9676 ms）→ **R304 仍 OPEN**；Python 对照 fresh 18/18 一致、启动 4.47×、总耗时 LFZ 更快 14/18。本轮为 runner 修复，未重跑性能窗（不宣称性能变化） | ✅ 齐备（R304 OPEN） |
| 5 | 开发指南 + AI 文档（评分项 4） | `README.md`、`docs/guide/**`、`docs/tutorial/lfz-tutorial.html`、`.opencode/skills/lfz-programming/**` | 本轮未改文档正文（由 docs-writer 后续刷新）；现存示例证据仍绑 **候选 02 / `lfz 2.0.0` / Rust 825 / 黑盒 248**，对 v2.0.1 适用（语言语义未变，仅 runner 通道与测试口径变化），计数差异见 §D 的 v2.1-G2 | ✅ 齐备（示例计数待刷新） |
| 6 | Agent 应用源代码 + 开发记录（评分项 5） | `app/sortviz.lfz`（≥200 行）、`app/DEV_RECORD.md`、`app/golden/{v1,v2}/`、`app/t30_orders/`、`examples/demos/`（6 演示/游戏） | 候选 04 实跑：`verify_sortviz.py` **16/16**（含 150 次自测 0 失败、V1/V2 golden 字节不变）；`t30_orders/verify.py` **15/15**；4 个演示 exit 0、stderr 0 B、sortviz 演示 ≡ `app/golden/v2/custom.stdout` | ✅ 齐备 |
| 7 | 所有工作的 Git 历史记录 | 本地 `.git/` + GitHub `origin`，分支 `v2-language-identity` | `git log --oneline v2.0.0..HEAD` 原子提交序列（修复/测试/评审/记录分离）；annotated tag **`v2.0.1`**；`v2.0.0`、`v1.4.0` 未移动（§G） | ✅ 齐备（已 push origin） |
| 8 | 系统介绍 PPT | `docs/slides/LFZ-defense.pptx`（13 页 10 分钟版，**113,806 B**，SHA `A8C70564…`）+ `LFZ-defense.pdf`（**13 页**，**404,860 B**，SHA `F966AF51…`）+ `demo-script.md` + `qa-prep.md` + `acceptance-outline.md` + `visual-check.md`（13/13 PASS） | 答辩前清扫后实跑：页内指标已按当前口径刷新为 Rust **841**、黑盒 **248**（旧 825 文字已清扫）；PDF 由清扫后 PPTX 重新导出，13 页 | ✅ 齐备（指标已刷新） |

### C. 发布证据（候选 04 / dist / 全局安装）

**C.1 候选 04 身份（冻结，不重建）**

| 项 | 值 |
|---|---|
| 文件 | `Temp/V2/candidate-04/lfz.exe`（冻结文件，Temp 不入库） |
| 字节数 / SHA-256 | **1,485,824** / **`E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`** |
| `--version` | **`lfz 2.0.1`**（exit 0） |
| 源码锚点 | HEAD `002dc2c` + `Cargo.toml` version `2.0.1`；`git status --short -- src tests` 建前建后为空 |

**C.2 候选 04 完整电池（`Temp/V2/candidate-04/evidence.md`）**

| 电池 | 结果 |
|---|---|
| Rust `cargo test --release` | **841/841**（并行）、**841/841**（`--test-threads=1`），exit 0 两次 |
| `lfz test --json` ×2 | **248/248**；25,269 B；`98884AC4…33ABF` 两轮逐字节同、且与 `tests/evidence/2026-12-07-runner-fix/run-01.json` 逐字节同；stderr 0 B |
| T30 CSV 扩展 | **56/56**（`SHA_UNCHANGED true`） |
| sortviz | **16/16**（含 150 次自测、V1/V2 golden、6 项坏参数拒绝） |
| 订单应用 | **15/15**（`status=completed`） |
| 演示 ×4 | 全 exit 0、stderr 0 B |

**C.3 dist 与全局安装（复跑证据 [`V2-release-evidence/v2.0.1/`](V2-release-evidence/v2.0.1/README.md)）**

| 项 | 值 |
|---|---|
| `dist/lfz.exe` | 1,485,824 B，SHA `E53AB450…49D2`（= 候选 04），`--version` = `lfz 2.0.1` |
| `dist\lfz.exe test --json` | exit 0；**248/248**；25,269 B；SHA `98884AC4…33ABF` **等于 golden**；stderr 0 B |
| 旧 v2.0.0 归档 | `dist/archive/lfz-v2.0.0.exe`，1,488,384 B，SHA `7088DB02…FBD39`（原 `dist/lfz.exe` 字节原样保存） |
| 全局 PATH 安装 | `C:\Users\19170\AppData\Local\Programs\lfz\lfz.exe`：覆盖前 `7088DB02…`（v2.0.0）→ 覆盖后 `E53AB450…49D2`（同字节）；`lfz --version` = **`lfz 2.0.1`** |
| **发布资产可获取**（GitHub Release） | [Release v2.0.1](https://github.com/NeitherTourRest/lfz-programing-language/releases/tag/v2.0.1) → 资产 `lfz.exe`：1,485,824 B、`state=uploaded`、列表标记 **Latest**；**服务端 digest** `sha256:e53ab45077573630e371fbc21ca70caf47ceb4a5ead80c9a1091ed2e477349d2`（GitHub 独立计算，取自 `gh release view v2.0.1 --json assets`）与 §C.1 冻结 SHA 逐位一致；`Invoke-WebRequest` 回拉后本地 hash/size 一致、`--version` = `lfz 2.0.1` → 新克隆仓库可直接下载运行，无需构建 |

**C.4 构建字节不可复现（如实披露）**

同源码/同工具链（便携 rustc/cargo 1.100.1 MSVC）/同参数 clean 构建三次得 `A08B19B4…`（增量）、`E53AB450…`（clean #1，冻结采用）、`41FE57B5…`（clean #2）；两枚 clean 产物逐字节仅差 **20 字节 / 5 段**（偏移 256、1254036、1254064、1254092 各 1 B，1254384–1254399 共 16 B 为 PE 调试目录 GUID 区），`.text` 与业务数据相同 → MSVC 链接器时间戳/GUID 所致。**口径**：候选身份 = 源码 HEAD + version + 钉住的确切 SHA；**不宣称**「同源码可重现同一 SHA」，验收一律使用冻结文件。

### D. 缺口口径（沿用 + 本轮增量）

| 编号 | 缺口 | 说明 |
|---|---|---|
| V2-G1 | **R304 OPEN** | 重建基线窗 18/19（`numeric_loop 10000` 唯一 FAIL），verifier 独立复算一致；不得宣传 19/19 或全面提速。 |
| V2-G2 | **T25 残余** | `recursion`≈1.184、`noop`≈1.188 仍慢于基线；有范围 O(k) 非严格线性；限当前回调策略。 |
| V2-G3 | V2 Agent 对照 | 已执行（4/4、各 12/12、首跑 4/4、误用 0；OLD/NEW 均 2/2）→ **未观察到防错优势**（N=4），不推断收益。 |
| V2-G4 | Linux 复跑 | 上次 Linux **789/789** 对应 825 基线（2026-12-06）；本轮 **841** 计数未在 Linux 重跑，`841−789` 差额含 36 项 `cfg(windows)` 与本轮新增测试，**未经实测不主张 Linux 841**。 |
| V2-G5 | dist / Temp 不入库 | `dist/`、`Temp/` 被忽略；交付包须附 `dist/lfz.exe`（SHA 见 §C.3）。 |
| v2.1-G1 | docs / PPT 指标未刷新 → **部分闭合** | **部分闭合（PPT/QA 口径已清扫；P9 隐藏卡版式问题待答辩前决定去留）**：答辩前清扫已把 PPT 与 QA 稿页内指标刷为 Rust **841** / 黑盒 **248**，PDF 重新导出（`A8C70564…` / `F966AF51…`）；指南示例计数仍绑候选 02 待 docs-writer 刷新。 |
| v2.1-G2 | 黑盒口径变更的文档面 | `expect.stdout` 不再接收 stderr、`;` 日志断言改用 `expect.stderr` 的新规则已写入 `docs/tooling/runner-contract.md` v1.4；若后续文档写旧规则即过时。 |

### E. 本节结论

- **8 / 8 提交物实体存在、位置正确、命令可复现**；#4 附口径缺口（V2-G1 R304 OPEN），#5/#8 附计数刷新项（v2.1-G1），均非交付物缺失。
- **发布物已切换**：`dist/lfz.exe` 与全局 PATH `lfz` 均为候选 04 同字节（`E53AB450…49D2`，`lfz 2.0.1`），旧 v2.0.0 已归档 `dist/archive/lfz-v2.0.0.exe`。
- **runner 修复**有独立评审（[`runner-fix-independent-review.md`](runner-fix-independent-review.md)）：缺陷 A/B 真实复现→修复后两方向回归通过、6 attach 逐字节核、旧 229 零回归、Rust 全量未过滤 841。
- 结论只覆盖「齐备 / 在哪 / 能否复现」；功能是否正确以 verifier 独立验收为准。

### F. 复跑命令（发布物）

```powershell
dist\lfz.exe --version                                   # lfz 2.0.1, exit 0
cmd /c "dist\lfz.exe test --json > out.json 2> out.err"   # ok=true total=248 passed=248, exit 0
(Get-FileHash dist\lfz.exe -Algorithm SHA256).Hash        # E53AB450…49D2
lfz --version                                             # lfz 2.0.1（全局 PATH）
```

### G. 发布回执（tag `v2.0.1`）

- annotated tag **`v2.0.1`** 对象 SHA **`a680eec05792291c33b227350809d5148c262508`**，peel commit **`25df254696ee44a4befa6b79cac312681e12d83e`**（`docs(reports): add v2.0.1 delivery checklist and release evidence`，含版本号提交 `1a7a1a3`、本节与候选/电池证据）；`git rev-parse v2.0.1` / `v2.0.1^{}` 与 `git ls-remote --tags origin v2.0.1` 三处一致。tag 对象 SHA 由 post-tag 普通提交 `chore(release): record v2.0.1 receipt` 补记于此（**不写入被 tag 的提交自身**，tag 不移动）。
- 本轮发布提交：`1a7a1a3 chore(release): bump version to 2.0.1`（Cargo.toml/lock + tooling 记录 + ADR）→ `25df254 docs(reports): add v2.0.1 delivery checklist and release evidence`（本节 + 发布证据 + `.gitattributes` 字节钉住）。
- 已 push origin：分支 `v2-language-identity` + tag `v2.0.1`；`git ls-remote --tags origin v2.0.1` 与本地一致；**非 force-push、未 merge `main`**。
- `v2.0.0` 保持不动（对象 `2a74af32…c9de`，peel `e9b4519`）；`v1.4.0` 保持不动（对象 `8e100317…5705`，peel `448e6ba`）。
- 发布物：`dist/lfz.exe` = 候选 04，1,485,824 B，SHA `E53AB450…49D2`；归档 `dist/archive/lfz-v2.0.0.exe`（1,488,384 B，`7088DB02…FBD39`）、`dist/archive/lfz-v1.4.0.exe`（1,209,344 B，`E7C2CD40…A8194`）。

---

## 2026-12-04 V2.0.0 最终交付（语言身份迭代，tag `v2.0.0`）

> 复核人：release-manager ｜ 日期：2026-12-04 ｜ 分支 **`v2-language-identity`**（base `75faa0d`，V2 设计冻结）
> 发布物：`dist/lfz.exe` = V2 候选 02 同字节（构建产物已归档为发布物；不保留 Temp 路径），**1,488,384 B**，SHA-256 **`7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`**，`--version` = **`lfz 2.0.0`**
> 版本锚点：annotated tag **`v2.0.0`** 指向包含本节与最终验收记录的提交；tag 对象 SHA 由 `git rev-parse v2.0.0` 复核并记入 release-manager STATUS/JOURNAL（**不写入被 tag 的提交自身**），不得移动/覆盖 `v1.4.0`。
> 口径不变：本节只回答「**齐不齐 / 在哪 / 能否按命令复现**」；「**对不对**」以 verifier 的 `V2-final-verification.md`（功能/黑盒/应用/文档/数据一致性 **GO**；性能 **R304 OPEN**）为准。本轮已 push origin（4 分支 + `v1.4.0`/`v2.0.0` tags；未 merge `main`）、未改项目外文件。

### A. 本机复跑（发布物可执行性，2026-12-04）

```text
dist\lfz.exe --version
  -> lfz 2.0.0   exit 0
dist\lfz.exe test --json
  -> exit 0; ok=true total=248 passed=248 failed=0 errored=0
  -> docs/reports/V2-release-evidence/dist-test.json (50,542 B; SHA 0B3F1348…F227)
python -B app\verify_sortviz.py --lfz dist\lfz.exe --expected-sha 7088db02…fbd39 --output docs/reports/V2-release-evidence/dist-sortviz.json
  -> exit 0; {"passed":16}; default 4,152 B / custom 1,654 B golden; 150 次排序 0 失败
python -B app\t30_orders\verify.py --binary dist\lfz.exe
  -> exit 0; {"total":15,"passed":15}
(Get-FileHash dist\lfz.exe -Algorithm SHA256).Hash
  -> 7088DB02…FBD39   (= 候选 02)
```

复跑环境：Windows 11 10.0.26200、Python 3.13.9。`dist-test.stderr.txt` 的 682 B 为测试自身预期 stderr（含 `check 失败` 样例），不是失败。
原始日志与哈希见 [`V2-release-evidence/README.md`](V2-release-evidence/README.md)。
**口径提示**：`app/t30_orders/verify.py` 默认 `EXPECTED_SHA` 已改为候选 02（`7088db02…`），裸命令即可复跑；审计 v1.4.0 历史需显式传旧 SHA（`e7c2cd40…`）。

### B. 8 项提交物（`task-info.md` §「作业提交的内容」）

| # | 提交物 | 实际位置 | 复现命令 / 本轮证据 | 状态 |
|---|---|---|---|---|
| 1 | 语法规则文档 | `docs/spec/{syntax,semantics,interface-contract}.md` + `docs/spec/V2-contract.md`（34,023 B，§31–§33 + I1–I8） | `git show 08dfbd3 -- docs/spec`；V2 契约定义调试范围 `;`、枚举/switch/命名实参、记账与错误 | ✅ 齐备 |
| 2 | 解释器源程序（评分项 1） | `src/**` 26 个 `.rs` + `Cargo.toml`/`Cargo.lock`（**2.0.0**） | 候选 02 的 28 文件源码清单构建前后 **0 变化**；Rust **825/825**（2026-12-06 便携工具链，串行与默认并行各一遍；verifier 独立复跑 PASS）；Linux **789/789**（同日 WSL2，差额 36 为 `cfg(windows)` 门禁）；`dist\lfz.exe test --json` **248/248**（Linux 同结果、与 Windows golden 零差异） | ✅ 齐备（Windows + Linux 均已复跑） |
| 3 | 完整黑盒测试集（评分项 2） | `tests/lfz`（47）+ `tests/csv`（29）+ `tests/cases.json`（172 用例 + 3 attach）+ `tests/fixtures/v2/` + `tests/REPORT.md` + `tests/coverage-matrix.md` | 默认 `lfz test` **248/248**；旧 229 零回归（missing 0，仅 `test_dump` ERROR→PASS，19 新增全 PASS）；T30 CSV 56 在候选 02 重跑 **56/56** | ✅ 齐备 |
| 4 | 性能测试报告（评分项 3） | `docs/reports/V2-performance-final.md`、`V2-python-comparison-fresh.md`、`R304-window-20261206.md`（+ 独立复核）、`V2-performance-fix.md`、`V2-performance.md`（历史）+ `benchmarks/t25`、`benchmarks/t30` harness | R304 历史两窗 16/19；**2026-12-06 重建基线窗 18/19**（`numeric_loop 10000` FAIL，verifier 独立复算一致）→ **R304 OPEN**；Python 对照 fresh 18/18 输出一致、启动 4.47×、LFZ 总耗时更快 14/18 | ✅ 齐备（R304 OPEN） |
| 5 | 开发指南 + AI 文档（评分项 4） | `README.md`、`docs/guide/**`、`.opencode/skills/lfz-programming/**` | 当前段绑 **candidate-02 / `lfz 2.0.0` / Rust 825 / 黑盒 248**；候选 02 上 69 次示例（66 exit0 + 3 预期失败）、AI 7 示例 + 24 负例复跑；证据 `V2-human-guide-evidence.md`、`V2-skill-evidence.md` | ✅ 齐备 |
| 6 | Agent 应用源代码 + 开发记录（评分项 5） | `app/sortviz.lfz`（370 行，≥200）、`app/DEV_RECORD.md`（567 行）、`app/golden/{v1,v2}/`、`app/t30_orders/` | `verify_sortviz.py` → **16/16**、150 次排序 0 失败、golden 4,152/1,654 B 不变；`t30_orders` → **15/15**；V1 legacy 守卫拒绝候选 02 | ✅ 齐备 |
| 7 | 所有工作的 Git 历史记录 | 本地 `.git/` + GitHub `origin`，分支 `v2-language-identity` | `git log --oneline 75faa0d..v2.0.0`：按关注点拆分的原子提交序列（分组见 §D）；annotated tag **`v2.0.0`**；`v1.4.0` 未移动 | ✅ 齐备（已 push origin） |
| 8 | 系统介绍 PPT | `docs/slides/LFZ-defense.pptx`（**13 页（10 分钟版）**，113,344 B，SHA `011BD11C…97532F2`）+ `LFZ-defense.pdf`（**已导出**，13 页，398,277 B）+ `demo-script.md` + `qa-prep.md`（24 问）+ `acceptance-outline.md` + `visual-check.md`（**13/13 PASS**） | python-pptx 可开；含候选 02 SHA、825、248、R304 重建基线窗 18/19 OPEN；T30 标注为历史；PDF 已导出、13 页逐页目检通过 | ✅ 齐备 |

### C. 测试 / 性能 / 文档结论（引用报告，不重下验收）

- **功能与测试**：`dist\lfz.exe test --json` **248/248、0 失败**；Rust **825/825**（2026-12-06 便携工具链并行/串行各一遍，verifier 独立复跑一致）；Linux **789/789**（同日 WSL2，`825−789=36` 为 `cfg(windows)` 门禁），Linux `lfz test` 248/248 与 Windows golden `missing/extra/verdict_mismatch=0`；T30 CSV **56/56**；sortviz **16/16**；t30_orders **15/15**。verifier 判定功能侧 **GO（可交付）**。
- **V2 语言能力**：调试范围 `;`（`文件名.(作用域).变量名: 值`，不创建作用域）、string-backed `enum`、表达式 `switch`（无贯穿/无 break/无匹配且无 default → `ValueError`）、命名实参（用户函数/lambda/方法）。
- **性能**：R304 历史两完整窗 16/19；**2026-12-06 重建基线窗 18/19**（`numeric_loop 10000` 为唯一 FAIL：18.6215 vs 线 17.9676 ms），verifier 独立复算一致。**R304 仍 OPEN，不得宣传「19/19」或「V2 全面提速」。**
- **Python 对照**：fresh 18/18 输出一致；启动 11.354 vs 50.711 ms（**4.47×**，历史 2026-12-04 为 4.54×）；总耗时 LFZ 更快 14/18，4 个重计算慢；限本机同宿主，非通用吞吐结论。
- **Agent 对照**：4/4 会话、每会话 12/12 hidden（合计 48/48）、首跑 4/4、`field_misuse` 0；OLD/NEW 均 2/2 全对，**未观察到防错优势**（N=4 个案）；verifier 独立复核 PASS。不推断普遍收益。

### D. Git 提交分组与标签

提交按关注点原子拆分（`type(scope): subject`），`v2.0.0` 指向最终提交：

```text
docs(spec)       V2 契约与实现对齐
feat(core)       前端 enum/switch/命名实参/调试范围 + 前端单测
feat(runtime)    evaluator/env/value/builtins/json_codec + 运行时单测 + 热路径
feat(tooling)    cli/test_runner/formatter + runner contract + CLI 迁移测试
test(blackbox)   tests/lfz+csv+cases+fixtures/v2+REPORT/覆盖矩阵+能力迁移证据
feat(app)        sortviz V2 + golden + t30_orders
docs(guide)      人类指南/教程/README + AI skill
docs(reports)    V2 设计/实现/性能/Python/验收报告 + benchmark harness + 发布证据
chore(release)   Cargo 版本 2.0.0
docs(slides)     答辩 PPT/演示稿/QA
chore(team)      团队状态/评审记录 + DECISIONS ADR
docs(reports)    V2.0.0 交付清单（本节）
```

- 所有提交为原子逻辑提交；`Temp/`、`dist/`、`benchmarks/t30/results/inputs/`、`__pycache__/` 均被忽略，未 `git add .`。
- `git -c core.whitespace=cr-at-eol diff --check` 全仓通过；`src/**`、`Cargo.toml/lock`、`app/golden/**` 保持 `-text`（字节保真）。
- `v2.0.0` 为 annotated tag（附 V2 四项、825/248、候选 02 SHA、R304 OPEN）；`v1.4.0` 保持不变。tag 对象 SHA 记入 release-manager STATUS/JOURNAL。

### E. 已知缺口（口径 / 环境项，非交付物缺失）

| 编号 | 缺口 | 说明 / 建议 |
|---|---|---|
| V2-G1 | **R304 OPEN（性能未闭合）** | 历史两窗 16/19；**2026-12-06 重建基线窗 18/19**（唯一 FAIL `numeric_loop 10000`：18.6215 vs 线 17.9676 ms），verifier 独立复算一致（[窗口](R304-window-20261206.md)、[独立复核](R304-window-20261206-independent-review.md)）。绝对门槛 19/19 未达，不得宣传 19/19/全面提速。 |
| V2-G2 | **T25 残余** | 无范围 `numeric_while`/`map_callback` 优于基线，但 `recursion` ≈1.184、`noop` ≈1.188 仍慢；有范围 O(k) 非严格线性（k=4000/8000 均 7/7 更慢）；限当前回调策略。 |
| V2-G3 | ~~**V2 Agent 对照未跑**~~ → **已闭合（2026-12-06）** | 对照已执行：4/4 会话、每会话 12/12 hidden（合计 48/48）、首跑 4/4、`field_misuse` 0；OLD/NEW 均 2/2 全对，**未观察到防错优势**（N=4 个案，不作统计/因果结论）；verifier 独立复核 PASS。证据：[对照结果](V2-agent-eval-results.md)、[独立复核](V2-agent-eval-independent-review.md)。仍不得宣称 Agent 防错收益。 |
| V2-G4 | ~~**Linux 未跑**~~ → **已闭合（2026-12-06）** | WSL2 Ubuntu 24.04.1（rustc/cargo 1.100.1）复跑：`cargo test` 并行/串行各 **789/789**（`825−789=36` = lib 27 + `cli_t18a` 6 + `cli_t18b` 3，逐项核对 `cfg(windows)`）；`lfz test` **248/248** 与 Windows golden **0 差异**；`exec`/`httpRequest` 仍为 Unsupported（设计行为，不代表全功能等价）。证据：[独立复核 §B](V2-rebuild-independent-review.md)、[Linux 报告末节](linux-compatibility.md)、`Temp/linux-v2-evidence.md`。 |
| V2-G5 | ~~**PPT 未视觉目检 / 未导出 PDF**~~ → **已闭合（2026-12-06）** | `LFZ-defense.pdf` 已导出（13 页，398,277 B，SHA `955C0F99…8D8442`）；13 页逐页目检 **13/13 PASS**（`docs/slides/visual-check.md`）；PPT 新 SHA `011BD11C…97532F2`。答辩机字体差异仍建议现场打开一次。 |
| V2-G6 | **dist / Temp 不入库** | `dist/`、`Temp/` 被忽略；交付包须附带 `dist/lfz.exe`（SHA 同上）或由候选 02 复制。 |
| V2-G7 | **t30_orders 默认已改候选 02** | 应用默认 `EXPECTED_SHA` 已改为候选 02（`7088db02…`），裸命令即可复跑；审计 v1.4.0 历史需显式传旧 SHA（`e7c2cd40…`）。 |
| V2-G8 | **CSV 历史基线归档** | `docs/guide/records-csv.md` 的 CSV 主示例为 **T30 历史基线**，归档在 `dist/archive/lfz-v1.4.0.exe`；V2 未改 CSV 内置，V2 相关 REPL 片段已在候选 02 复跑。 |

### F. 本轮结论

- **8 / 8 提交物实体存在、位置正确、命令可复现**；其中 #4 附口径缺口（V2-G1：R304 OPEN）；#2/#8 的 Windows/Linux 复跑与 PPT 目检均已闭合。
- **5 / 5 评分项均有对应交付物与实测证据**；评分项 3 的 R304 如实标 **OPEN**（重建基线窗 18/19），评分项 4 的 V2 Agent 对照已执行并如实报告「未观察到防错优势」（N=4）。
- **交付完整性判定：齐备**。源码、spec、测试、性能/Python、指南与 AI skill、应用、PPT、Git 历史与本清单均已就位；发布标签 `v2.0.0` 已创建，`v1.4.0` 未移动。
- 结论只覆盖「齐备 / 在哪 / 能否复现」；功能是否正确以 verifier 独立验收为准，本报告不替代验收。

### G. 发布回执（已 push origin；未 merge `main`）

- annotated tag **`v2.0.0`** 对象 SHA **`2a74af32bd9a32b76ed2a4156ea61ab85943c9de`**，peel commit **`e9b45197fee67cda40c49f136fe5592112d2a8a4`**（含本节与最终验收记录）；`git rev-parse v2.0.0` 复核一致，tag 未移动/未重打。
- **`v1.4.0` 保持不动**：对象 `8e100317fb6a063c88f6b6d35b8849f588c15705`，指向 `448e6ba`。
- dist 发布物 `dist/lfz.exe` = 候选 02，**1,488,384 B**，SHA-256 **`7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`**；旧 v1.4.0 归档 `dist/archive/lfz-v1.4.0.exe`，**1,209,344 B**，SHA-256 **`E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`**。
- dist 四命令回执：`--version` → `lfz 2.0.0`（exit 0）；`test --json` → **248/248**（exit 0）；sortviz → **16/16**（exit 0）；t30_orders → **15/15**（exit 0，默认候选 02）。
- 本机 `git status` 干净（仅忽略项）；`git -c core.whitespace=cr-at-eol diff --check 75faa0d..HEAD` 通过；**已 push origin（4 分支 + `v1.4.0`/`v2.0.0` tags）、未 merge `main`、未改项目外文件**。
- 本节回执由 post-tag 普通提交 `chore(release): record v2.0.0 receipt` 写入；该提交在 tag 之后，**tag 仍指向 `e9b4519`**。

---

## 2026-12-03 T30 最终交付复核（记录解构 + CSV 内置，tag `v1.4.0`）

> 复核人：release-manager ｜ 日期：2026-12-03 ｜ 分支 **`t30-csv-agent-guard`**（base `e09dfef`，T29 收口）
> 发布物：`dist/lfz.exe` = `Temp/T30/functional-candidate-02/lfz.exe`，**1,209,344 B**，SHA-256 **`E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`**
> 版本锚点：annotated tag **`v1.4.0`** 指向包含本节与收工记录的最终提交；T30 逻辑提交序列见 §D。
> 口径不变：本节只回答「**齐不齐 / 在哪 / 能否按命令复现**」；「**对不对**」以 verifier 报告为准（`T30-performance-audit.md`、`T30-R304-audit.md`、`T30-migration-review.md`、`T30-agent-eval-audit.md`、`T30-orders-review.md`、`T30-resource-witness.md`）。本轮未 push、未 merge `main`、未改主工作区。

### A. 本机复跑（发布物可执行性，2026-12-03 23:47 +08:00）

```text
dist\lfz.exe test --json
  -> exit 0; total=229 passed=229 failed=0 errored=0
  -> docs/reports/T30-release-evidence/dist-test.json (23,344 B)
python -B app\t30_orders\verify.py --binary dist\lfz.exe
  -> exit 0; {"status":"completed","total":15,"passed":15}
  -> docs/reports/T30-release-evidence/dist-orders-verify.log (453 B)
(Get-FileHash dist\lfz.exe -Algorithm SHA256).Hash
  -> E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194  (= 候选 02)
```

复跑环境：Windows 11 10.0.26200、Python 3.13.9；`dist-test.stderr.txt` 的 446 B 为测试自身预期 stderr（含 `check 失败` 样例），不是失败。原始日志与哈希见 [`T30-release-evidence/README.md`](T30-release-evidence/README.md)。

### B. 8 项提交物（`task-info.md` §「作业提交的内容」）

| # | 提交物 | 实际位置 | 复现命令 / 本轮证据 | 状态 |
|---|---|---|---|---|
| 1 | 语法规则文档 | `docs/spec/{syntax,semantics,interface-contract}.md` + `docs/spec/T30-contract.md` | `git show 003ffd3 -- docs/spec`；三 spec §30 与 T30 契约（记录解构双 span/原子绑定、共享 CSV 状态机/预算/错误/API） | ✅ 齐备 |
| 2 | 解释器源程序（评分项 1） | `src/`（26 个 `.rs`，新增 `src/csv.rs`）+ `Cargo.toml`/`Cargo.lock` | 候选 02 的 28 文件源码清单构建后 **0 变化**；`dist\lfz.exe test --json` **229/229**；Rust **789/0**（串行与默认并行），扩展 **56/56** | ✅ 齐备（Linux 未在 02 复跑） |
| 3 | 完整黑盒测试集（评分项 2） | `tests/`（默认 229）+ `tests/csv/`（29 脚本）+ `tests/fixtures/t30/`（63 夹具）+ `tests/t30_csv_cli.py`（扩展 56） | 默认 `lfz test` 229/229；迁移审计：旧 182 **缺失 0 / 非通过 0 / 名称差异 0**，`cases.json` 139→157 仅追加 18 | ✅ 齐备 |
| 4 | 性能测试报告（评分项 3） | `benchmarks/t30/` + `results/` 窗口 + `docs/reports/T30-performance.md`、`T30-R304-revalidation.md` | 正式窗 54 正式+6 预热+114 流；三档整进程中位 LFZ/Python = **14.632/92.120、57.483/250.512、498.906/1844.824 ms**；R304 **19/19**、struct 8k **17.9315 ms（-79.9558%）** | ✅ 齐备（限本机/冻结协议/native 融合 API） |
| 5 | 开发指南 + AI 文档（评分项 4） | `docs/guide/records-csv.md` + `README/errors/reference/line-processing`；`.opencode/skills/lfz-programming/` | 候选 02 上人类指南 **36 run + 4 check + 1 REPL** 全符合；AI 技能 18 例（check 17/18、run 11/18、7 例预期失败）；证据 `T30-human-guide-evidence.md`、`T30-skill-evidence.md` | ✅ 齐备 |
| 6 | Agent 应用源代码 + 开发记录（评分项 5） | `app/t30_orders/`（`main.lfz` 155 行、README、DEV_RECORD、sample、`verify.py`）；既有 `app/sortviz.lfz` 362 行 | `python -B app\t30_orders\verify.py --binary dist\lfz.exe` → **15/15、exit 0**；成功例与候选 01 逐字节相同，8 类错误 exit 2 | ✅ 齐备 |
| 7 | 所有工作的 Git 历史记录 | 本地 `.git/`，分支 `t30-csv-agent-guard` | `git log --oneline e09dfef..v1.4.0`：按关注点拆分的原子提交序列（含本清单与收工记录）；annotated tag **`v1.4.0`**；`git tag -n` 共 10 个标签；工作区干净（仅忽略项） | ✅ 齐备（本地；未 push） |
| 8 | 系统介绍 PPT | `docs/slides/LFZ-defense.pptx`（**25 页**，21 页含 T30/CSV 内容）+ `demo-script.md` + `qa-prep.md` | 文件 127,424 B（原 90,758 B）；XML 关键词检查命中 T30/CSV/csvGroupSum；演示稿/预案同步负结论与限制 | ✅ 齐备（未逐页目检、未导出 PDF） |

### C. 测试 / 性能 / R304 / Agent 结论（引用报告，不重下验收）

- **功能与测试**：发布物 `test --json` **229/229、0 失败**；订单应用 **15/15**；候选 02 报告另有 Rust **789/0**、扩展 **56/56**、REPL **37/37**、fmt **27/27**、既有 10 应用 **202/202**。
- **CSV 性能**：LFZ 比同题 Python 快约 **3.7–6.3×**，但比较对象是 **native 融合 API vs stdlib 循环**，**不是通用解释吞吐**；结论限本机、冻结协议、整体进程耗时，且无外部时钟见证。
- **R304**：684 样本（532 正式 + 152 预热）、19/19 PASS、0 FAIL/0 不确定；struct 8k 17.9315 ms vs 基线 89.4598 ms，降 **79.9558%**，低于 62.62186 ms 上限；输入/候选/协议 SHA 三方一致。
- **Agent 对照**：4/4 会话、每会话 **21/21** hidden、字段误用 **0**、首跑 **4/4**；**OLD 与 NEW 均全对 → 新增语法，未证实 Agent 防错收益**（N=4，不构成统计结论）。不记「收益 / 预算 / 顺序」PASS。

### D. Git 提交与标签

```text
344ae65 chore(repo): ignore rebuildable T30 benchmark inputs and pin fixture bytes
003ffd3 feat(lang): add checked record destructuring and CSV builtins
6f76b3d test(t30): add CSV and record blackbox suite with migration evidence
9ef2a6d docs(guide): document record destructuring and CSV builtins
caa86e2 feat(app): add T30 orders CSV reporting application
2ce8ec1 perf(t30): add CSV benchmark harness and measured evidence
510e874 test(t30): add independent resource witness for CSV builtins
84fa5b7 test(agent-eval): add controlled T30 agent comparison
106e08a docs(slides): update defense deck and script for T30
ecc966e docs(reports): add T30 design, implementation and review records
7b48781 chore(team): record T30 execution state and review trail
9ed981b chore(repo): pin candidate source bytes for reproducible manifests
(+ 本清单提交与 release closeout 记录)
```

- 所有提交均为原子逻辑提交，提交信息统一 `type(scope): subject`；`git status` 干净，仅 `Temp/`、`dist/`、`benchmarks/t30/results/inputs/`、`__pycache__/` 为忽略项。
- `core.whitespace=cr-at-eol` 的逐提交 `diff --check` 通过；`src/**`、`Cargo.toml`、`Cargo.lock` 已标记 `-text`，使候选 02 的 28 文件源码清单在 Windows 检出后仍按 LF 字节复算。
- `v1.4.0` 为 annotated tag（附 T30 内容与候选 SHA），tag 对象 SHA 见 release-manager 的 STATUS/JOURNAL 与最终回执；tag 不可变，若后续清单再改须新建提交并重新评估标签。

### E. 已知缺口（均为「口径 / 环境」缺口，非交付物缺失）

| 编号 | 缺口 | 说明 / 建议 |
|---|---|---|
| T30-G1 | **Agent 未证实收益** | 两组均全对，N=4；四会话 input tokens **36,077–39,419 超 32k**（input+output+reasoning 40,078–44,227）；实际并发与产品调用顺序未受控；transcript 为 raw export（非合法 JSON）；manifest usage 是上限且 `budget_ok` 恒 true。不得对外宣称防错收益、预算或顺序控制通过。 |
| T30-G2 | **Linux 未在候选 02 复跑** | T30 的 Rust/黑盒/性能结论均为 Windows 本机；Linux 仅 T29 历史证据（693/0、182/182），不得外推为 T30 等价。 |
| T30-G3 | **PPT 未逐页目检 / 未导出 PDF** | 25 页已含 T30 内容，但版式、字体与投影效果需人工目检；答辩前建议导出 PDF 备份。 |
| T30-G4 | **评分器限制** | `verify.py` 的 `budget_ok` 恒 true（token 上限工具不可强制）；学生 transcript 为 raw export，需保留原始流而非当 JSON 解析。 |
| T30-G5 | **大输入未入库** | `benchmarks/t30/results/inputs/` 3 个 CSV 合计 **21,818,050 B**（最大 19,655,763 B），按 `.gitignore` 不入库；可用 `python -B benchmarks/t30/generate.py`（seed 20261203）确定性重建，字节数/SHA-256 见 `T30-performance.md` 与各窗口 `freeze.json`/`manifest.json`。 |
| T30-G6 | **dist 不入库** | `dist/` 被忽略；交付包须附带本机 `dist/lfz.exe`（SHA 同上）或由候选 02 原样复制，Git 内不保存二进制。 |
| T30-G7 | **性能结论边界** | native 融合 API vs stdlib 循环、单机单窗、无外部时钟见证；不得表述为通用解释器吞吐或硬实时保证。 |

### F. 本轮结论

- **8 / 8 提交物实体存在、位置正确、命令可复现**；其中 #2/#4/#8 附环境或口径缺口（T30-G2/G3/G7）。
- **5 / 5 评分项均有对应交付物与实测证据**；评分项 4 的 Agent 部分按负结论如实记录（T30-G1）。
- **交付完整性判定：齐备**。源码、spec、测试、性能/R304、指南与 AI skill、订单应用、PPT、Git 历史与本清单均已就位；发布标签 `v1.4.0` 已创建。
- 结论只覆盖「齐备 / 在哪 / 能否复现」；功能是否正确以 verifier 独立验收为准，本报告不替代验收。

---

## 2026-12-01 最终交付复核（T29 + Linux）

> 复核人：release-manager ｜ 日期：2026-12-01 ｜ 核对基线：HEAD **`1427ce4`**（2026-11-21），远端 `main` 与本地一致
> 数据源：本节 A 的回验命令 + `README.md` 顶部、`tests/REPORT.md`、`docs/reports/performance.md`、`docs/reports/linux-compatibility.md`（verifier 生成中）。本节数字一律来自上述仓库内可追溯来源，不另造数；历史段落（下文 `2026-11-21 T29`、`2026-09-27` §0–§5）保留原文与当时口径，不改写。
> 口径不变：本节只回答「**齐不齐 / 在哪 / 能否按命令复现**」；「**对不对**」以 verifier 独立验收为准（T29 见 `T29-independent-verification.md`）。

### A. 本节回验（release-manager 本机，2026-12-01）

```text
git rev-list --count HEAD                              # 213
git tag                                                # 9 个（最新 v1.3.0 / 2026-10-24）
git rev-parse HEAD                                     # 1427ce4（main 与 origin 同步）
(Get-Item dist\lfz.exe).Length                         # 1137664 B
(Get-FileHash dist\lfz.exe -Algorithm SHA256).Hash     # f0d483f7…a4ed9
(Get-ChildItem src -Filter *.rs -Recurse).Count        # 25
wc -l docs/spec/{syntax,semantics,interface-contract}.md app/sortviz.lfz
                                                       # 1049 / 506 / 1101 / 362
```

git / dist 命令在 PowerShell 直接执行；行数为 `wc -l` 口径，本机以等价的 `splitlines()` 逐文件复算，结果一致（另：`src/` 25 文件合计 24 279 行）。

上述 7 项由本节命令直接取得、可复跑（提交计数、标签数、HEAD、实物字节数与 SHA256、`src/` 文件数、spec 与应用行数）。测试与性能计数不在本轮重跑，出处为仓库内报告：`README.md` 顶部（726 / 693 / 182 与 T29 摘要）、`tests/REPORT.md` §0（182/182 双平台，一个命令跑全部）、`docs/reports/performance.md` §「2026-12-01 当前性能结论」（19/19、15.2285 ms、-82.98%、-46.7%）、`docs/reports/linux-compatibility.md`（Linux 构建与 693 / 33 口径，verifier 生成中）；内置数与错误类以 `src/builtins.rs`（`BUILTIN_NAMES`）与 `src/error.rs`（`class_name()`）为源。

> **行数口径**：本节行数一律为 `wc -l` / `splitlines()` 口径（**含空行**）。旧版 `Measure-Object -Line` 漏计空行，得到 583 / 246 / 538、323、21 750，已弃用，不作本节任何数字。

### B. 8 项提交物（`task-info.md` §「作业提交的内容」）

| # | 提交物 | 状态 | 要求位置 → 实际位置 | 2026-12-01 证据 | 缺口 |
|---|---|---|---|---|---|
| 1 | 语法规则文档 | ✅ 齐备 | `docs/spec/` → `docs/spec/` | `syntax.md` 1049 行 / `semantics.md` 506 行 / `interface-contract.md` 1101 行，为语法语义唯一事实源 | 无 |
| 2 | 解释器源程序（评分项 1） | ✅ 齐备 | `src/` → `src/` | 25 个 `.rs` / **24 279 行**（含注释），仅 std、零第三方依赖；**77 内置**（T27 `findIndex`）/ **13 错误类**；Windows `cargo test --release` **726 passed / 0 failed**；Linux 构建成功、**693 passed / 0 failed** | Linux 侧 33 项 Windows 专属测试不参与（见 D-2） |
| 3 | 完整黑盒测试集（评分项 2） | ✅ 齐备 | `tests/` → `tests/` | Windows `dist\lfz.exe test` → **182/182 PASS，exit 0**；Linux `./target/release/lfz test` → **182/182 PASS，exit 0** | 无 |
| 4 | 性能测试报告（评分项 3） | 🟡 齐备（结论口径受限） | `benchmarks/` + 报告 → `benchmarks/` + `docs/reports/performance.md` | T29 正式窗 **19/19 绝对门槛 PASS / 0 FAIL / 0 环境不确定**（152 预热 + 532 正式）；`struct_ops 8000` 15.2285 ms（原 89.4598 ms，**-82.98%**） | T29 后未重跑完整 Python 对照套件（D-3） |
| 5 | 开发指南 + 给 AI 的文档（评分项 4） | ✅ 齐备 | `docs/guide/` + AI skill → `docs/guide/` + `docs/guide/ai/` + `.opencode/skills/lfz-programming/` | 人类指南 **15 篇**；AI 指南 `docs/guide/ai/`；`SKILL.md` **82 122 B** | 无 |
| 6 | Agent 应用源代码 + 开发记录（评分项 5） | ✅ 齐备 | `app/` + 开发记录 → `app/` | `app/sortviz.lfz` **362 行**（≥200）+ `app/DEV_RECORD.md`；`lfz run app\sortviz.lfz` **exit 0，5 算法全部校验通过**；`app/` 另有 9 个 LFZ 程序/模块（共 10 个） | 无 |
| 7 | 所有工作的 Git 历史记录 | 🟡 齐备（待补发布标签） | `.git/` → 本地 + `origin/main` | **213 次提交、9 个标签**（最新 `v1.3.0` 2026-10-24）、main 与 origin 同步、HEAD `1427ce4` | T29 后无正式发布标签（D-1） |
| 8 | 系统介绍 PPT | ✅ 已更新 | `docs/slides/` → `docs/slides/` | `LFZ-defense.pptx` **16 页**（2026-12-01 更新：T29 性能页、Linux 实测页）+ 演示脚本 + 答辩预案 | 无；页数与数据一致性见 release-manager 复核记录 |

### C. 5 项评分项（20 / 20 / 10 / 20 / 30）

| 评分项（分值） | 对应提交物 | 状态 | 证据（2026-12-01） | 缺口 / 限定 |
|---|---|---|---|---|
| 1. 解释器实现（20） | #2 | ✅ 齐备 | Windows 726 / Linux 693 Rust 测试全绿；77 内置、13 错误类；实物 `dist/lfz.exe` 1 137 664 B / SHA256 `f0d483f7…a4ed9`；`examples/hello.lfz` 冒烟 exit 0 | 无 |
| 2. 自动测试脚本（20） | #3 | ✅ 齐备 | 单命令 `lfz test`：182/182 PASS，exit 0，Windows/Linux 双平台一致 | 无 |
| 3. 性能测试（10） | #4 | 🟡 齐备（限定） | T29 19/19 通过；启动 11.7 ms vs CPython 3.13 42.3 ms（≈3.6×）；T28→T29 数组管道 92.85→49.52 ms（-46.7%） | 完整 Python 对照未在 T29 后重跑（D-3）；结论限本机 / 冻结协议 / 整体进程耗时 |
| 4. 语法说明 + 人 & AI 指南（20） | #1 + #5 | ✅ 齐备 | spec 三件套（1049/506/1101 行）+ 15 篇人类指南 + AI 指南 + skill 82 122 B | 无 |
| 5. Agent 应用（30） | #6 | ✅ 齐备 | `sortviz.lfz` 362 行、exit 0、5 算法自校验通过、`DEV_RECORD.md` 完整 | 无 |
| 支撑：交付完整性（Git） | #7 | 🟡 213 提交 / 9 标签 / 远端同步 | 历史覆盖脚手架→冻结→实现→工具→测试→性能→文档→应用→T26–T29 | 无 T29 后发布标签（D-1） |
| 支撑：交付完整性（PPT） | #8 | ✅ 16 页已更新 | pptx、演示脚本与预案齐备，含 T29 与 Linux 页 | 无 |

### D. 明确缺口（3 项 + 1 项已关闭，均为「状态 / 口径」缺口，**非交付物缺失**）

| 编号 | 缺口 | 影响 | 建议责任人 / 动作 |
|---|---|---|---|
| D-1 | **T29 后无正式发布标签**：最新 `v1.3.0` = 2026-10-24，早于 T26–T29 | 交付物 7 的里程碑锚点停在 T25 前；当前 `dist/` 实物为「候选冻结物」而非「发布物」 | release-manager 起草 tag 说明 → team-lead 授权后 `git tag -a v1.4.0 -m …`（附 T26–T29 摘要与通过条件） |
| D-2 | **Linux 仅核心语言与黑盒实测**：构建 + 693 Rust + 182 黑盒 + `sortviz` 通过；726−693=**33 项 Windows 专属测试不参与**（修复前 696 passed / 6 failed，失败项全为 `tests/cli_t18a.rs`、`tests/cli_t18b.rs` 的 Windows 子进程与绝对路径夹具）；`exec` / `httpRequest` 在 Linux 返回 `Unsupported` 诊断（设计如此）。证据：`README.md` Linux 兼容性实测小节、`docs/reports/linux-compatibility.md`（verifier 生成中） | 跨平台结论只能声明「核心语言与黑盒可用」，**不得**声明全功能等价 | verifier / team-lead 统一对外表述口径；PPT 与 README 不宣传 Linux 全功能 |
| D-3 | **完整 Python 对照套件未在 T29 后重跑** | 评分项 3 的 Python 对比数据仍为 P6 / T28 口径 | perf-engineer 补跑，或在 `performance.md` 显式标注「T29 后未重跑」的口径 |
| D-4 | ~~PPT 仍为 2026-09-27 版 14 页~~ → **已关闭（2026-12-01）**：更新为 16 页，新增 T29 性能页与 Linux 实测页，修正旧计数（54→77 内置、82→182 黑盒、431→726/693 测试、341→362 行） | 已消除“讲解与实物不一致”风险 | release-manager 复核页数与数据一致性 |

> **提交状态注**：截至本次复核，工作区含本轮文档刷新的未提交改动（`git status` 多个 docs / 团队文件为 ` M`）。按任务书要求，本节**未 commit / 未 tag / 未 push**，由主调度在建档完成后统一提交。

### E. 本轮结论

- **8 / 8 提交物实体存在、位置正确、命令可复现**；其中 #4、#7、#8 附状态缺口（D-1 / D-3 / D-4），#2 的跨平台结论见 D-2。
- **5 / 5 评分项均有对应交付物与实测证据**；评分项 3 的 Python 对照口径待补（D-3）。
- **完整性判定：齐备，发布动作未闭合**——源码、测试、文档、应用、Git 历史、性能数据、PPT 均已就位；剩余动作只是「打发布标签 + 补性能对照口径」，**不需要补做任何交付物**。
- 结论只覆盖「齐备 / 在哪 / 能否复现」；「功能是否正确」以 verifier 独立验收为准。

---

> **2026-10-24 本轮补充核对（T11-12/13/14/16）**：8 项交付物位置保持齐备。当前 69 内置、494 Rust 测试（388+48+28+15+15）、130 黑盒；语言 witness 74/74，V01 干净 CWD 130/130 已独立闭环，详见 `T11-v11-reverification.md`。本地执行 `scripts/build-release.ps1` exit 0，`dist/lfz.exe` 766464 B、`lfz 1.0.1`，hello 冒烟输出 `Hello, LFZ!`；发布版 `dist/lfz.exe test --json` total/passed=130、failed/errored=0、exit 0。SHA256=`149B184E442FFBF250590431FA0AEFFAB401EAC526FAF60B4B435F620725D5AB`，原文见 `T11-v11-release-evidence/`。构建有本机 rustup canonicalize 提示，不声称零 warning。`dist/` 被忽略，仅本地刷新、不强制入库；版本仍 1.0.1，既有 8 个 tag 不变，本轮不打 v1.3.0。同题 8 盲测缺原题材料未重跑，历史 2/8 不变。下文 2026-09-27 原始计数、缺陷和历史标签信息保留其当时语境；当前状态以本补充及本轮独立报告为准。
> **2026-10-24 v2 正式首轮补充核对**：新增[正式独立验收报告](agent-benchmark-v2/v2-20261024-r01/REVIEW.md)与[认证结果](agent-benchmark-v2/v2-20261024-r01/certified-results.json)，run-id `v2-20261024-r01`：8/8 整题、131/131 功能用例，8 份源码约束与协议审查均 PASS；学生共 9 次 LFZ 自调，各题首次自调均 exit 0（8/8），仅为自选测试辅指标。模型为会话日志确认的 `gpt-6.1-sol / medium`；隔离范围为分题无历史派发、指令约束及已记录工具审计，未声称 OS 隔离。新八题是独立 v2 基线，不以历史 2/8 计算提升。[原始字节 ZIP](agent-benchmark-v2/v2-20261024-r01/raw-inputs-submissions.zip)及其[哈希清单](agent-benchmark-v2/v2-20261024-r01/raw-archive.json)提供 Git 行尾归一化之外的原文留存。当前解释器仍为 Cargo 1.0.1 / 69 内置 / 494 Rust 测试 / 130 正式黑盒；dist 766464 B、SHA256 `149B184E442FFBF250590431FA0AEFFAB401EAC526FAF60B4B435F620725D5AB`，本轮不重编译或改 Cargo，保持冻结 pin。`v1.3.0` 交付里程碑包含已验收的 v1.1 实现、测试/指南及 v2 正式首轮认证与原始证据；Git 附注标签为发布凭据，不等同于解释器 1.0.1 的版本变更。上方“本轮不打 v1.3.0”仅描述前一批发布时点。
## 2026-11-21 T29 当前候选交付

本地 `dist/lfz.exe` 已更新为 T29，1137664 字节，SHA256 `f0d483f7a0cbf2d9c45da5bd684327f8ac177ac4c2378e23230eba86d29a4ed9`。T26 旧实物已保存在项目 `Temp/T29/lfz-T26-7a144213.exe`，SHA256 `7a14421320bc93d460d3be9abf48aa89b9c8091f7c6fc928ee11e860e52aa8ef`。新旧实物分别与各自冻结 ZIP 内的 exe 逐字节一致。T29 ZIP 745482 字节，SHA256 `f34a034cb31a25a5f15d5a1a2602661b9729ca36a1e7dd646eac0022e65f9854`，全部成员长度和 SHA 已回读核对。[候选 ZIP](../../benchmarks/t29/results/candidate-snapshot.zip) · [清单](../../benchmarks/t29/results/candidate-snapshot.json)

已交付 T27 首次匹配 `findIndex`、T28 独占数组追加缓冲复用与 T29 回调帧复用。最终候选通过 726 项 Rust release、182 项 LFZ 黑盒、17 套既有回归、37 项 REPL、27 项格式化、JSON 路由 9 项与交互工具 6 项。人类指南 3 项、AI 指南 4 项实跑通过，十组独立功能差分逐字节一致。[T27](T27-find-index.md) · [T28](T28-array-append.md) · [T29 实测及功能记录](T29-callback-frames.md)

独立审核复算 76 组、684 条正式窗记录（152 预热、532 正式），原 19 条固定线、struct 至少 30% 降时目标与九项 JSON/CLI 能力全部通过。struct_ops 8000 中位 15.2285 ms，相对原基线下降 82.9773%。JSON parse 相邻可比净时比均低于 3.0，stringify 按原规则保留总时口径。原始计时及历史失败保持归档。[独立验收](T29-independent-verification.md) · [离线复算入口](T29-independent-evidence/offline-audit.py) · [原字节基准输入](../../benchmarks/t29/results/benchmark-inputs.zip)

主调度在候选四组提交后授权本次本地交付切换，文档与角色记录供最后交付提交使用。当前为候选交付，无正式发布或新标签。

## 2026-11-17 T26 历史回调优化候选交付

Windows 候选 B 为 1119232 字节，SHA256 `7a14421320bc93d460d3be9abf48aa89b9c8091f7c6fc928ee11e860e52aa8ef`。精确候选 ZIP 为 739914 字节，SHA256 `2d831875d1a4aee967cd58c82fb7ee98fc5035034950dc779a6820450eade361`。[候选快照](../../benchmarks/t26/results/candidate-snapshot.zip)

候选 B 通过 715 项 Rust release 测试、37 项公开 REPL 测试、27 项公开格式化测试及旧版全量回归。B 省去用户回调的临时参数向量，保留参数绑定与已有调用行为。原型 A 与 B 的筛选结果分别留存，B 按预定条件进入正式窗口。[回调优化与验证](T26-R304-callback-experiments.md)

R304 原 19 条固定绝对线全部通过，无环境不确定项。独立复核 684 条原始记录，包括 152 次预热与 532 次正式样本。`struct_ops 8000` 为 17.5651 ms，相对原 89.4598 ms 下降 80.3654%，达到原至少 30% 降时目标。结论限定于本机、固定协议与该窗口的整体进程耗时。无正式发布或新标签。[R304 独立审计](T26-independent-verification.md) · [原始窗口](../../benchmarks/t26/results/gate-b.json)

## 2026-11-13 T21 格式化候选交付

Windows `target/release/lfz.exe` 与本地 `dist/lfz.exe` 均为 1117184 字节，SHA256 `76ac4cb51fe8ff1a67cd697540e483f50759e4fd67dce00636781481d492f11e`。候选 ZIP 771423 字节，SHA256 `a4c2e0650cc2dc4a27a3433a3a811b03890d99f8b229c03672bbc6f2f9f5b197`，递归 25 源码、14 Rust 测试、2 Cargo 文件和 exe 共 42 项逐字节核对。独立证据清单 72 件、工具链证据 39 件和两份实测指南也核对通过。[归档复核](T21-release-evidence/archive-verification.json)

独立 715 项 Rust 测试、23 项新见证及全部旧回归通过，包含 T20 REPL 37 项与真实 stdout 关管道失败。公开 27 项、人指南 2 项通过，独立核对其原始记录。库内 192 个输入中，173 个合法输入输出与原件一致且幂等，19 个拒绝输入有诊断且 stdout 为空。初次失败与旧版红测原件保留。[独立验收](T21-independent-verification.md)

格式化只处理顶层代码空白，旧式裸 `fmt` 调用按原规则解析。公开旧版对照使用原 T20 ZIP 的 `target/release/lfz.exe`，或本地保全副本 `Temp/T21-release/lfz-T20-a545d0.exe`，两者 SHA256 均为 `a545d0c294eb85276abc5556f297434806ea1def598192ee664593550c579a3c`。已更新的 dist 是本轮候选。

基线 `881d3f92c97f4adc8dc8c06f067adb50a60a7cd2`。提交预检分为契约、格式化实现、测试及验收、指南、候选记录五组。原用户 28/1/1 行只从临时暂存副本过滤，工作区原文保留。旧 v2、冻结 v3 与五份 AI 文档保留原字节。R304 仍开放，中文终端渲染待验，无本轮性能窗口或正式标签。[分组预检](T21-release-evidence/prepare-checkpoint.py)

## 2026-11-11 T20 历史交互式候选交付

`target/release/lfz.exe` 与本地 `dist/lfz.exe` 同为 1100800 字节，SHA256 `a545d0c294eb85276abc5556f297434806ea1def598192ee664593550c579a3c`。原 T19 dist 先保留在项目 `Temp/T20-release/lfz-T19-5d2219.exe`。既有候选 ZIP 760103 字节、SHA256 `31f34b432db98ca8ac139b1b5f1a8c8a08d379cd69769e0fb52f593504fb6ff0`，递归 24 源码、13 Rust 测试、2 Cargo 文件与 exe 共 40 项均回读逐字节匹配。v3 冻结 ZIP 46 项也均核对，含任务、审查签收、同候选 exe 和五份 AI 文档。[归档复核](T20-release-evidence/archive-verification.json)

独立验收通过 705 项 Rust 测试、37 项公开 REPL 测试与全部旧回归。JSONdesk 6、人指南 16、AI 指南 8 为作者实跑，11 份指南与应用证据经独立核对。Windows 真实 ConPTY 通过英文提示、正常退出和出错重置后累计退出码，中文渲染待验。保留首轮编译、公开测试、应用、旧回归驱动与评分器失败证据。[独立验收](T20-independent-verification.md)

Agent v3 冻结 manifest SHA256 `793caa2c2a006ab6a843b58513040f52ef164ac0ce039f760bd06baa798763b9`。四参考、八负控制和九项预算控制符合预期。四份首次封存答卷独立认证 4/4，功能 27/27、源码 4/4、协议 4/4，29/29 条真实产品进程记录逐项匹配。四个会话均用 `gpt-6.1-sol` / `medium`。审计范围为已关联会话工具记录及冻结运行包装器。[首轮独立评分](T20-agent-v3-verification.md)

提交预检分为契约、REPL、测试及独立证据、应用、指南、v3、候选记录七组，基线 `0d293b407cc653e4c8249d2f64561c30a0ea5ab3`。改动源码与 Rust 测试从候选 ZIP 生成暂存副本，公开 Python 测试核固定指纹。原用户三块 28/1/1 行仅从 `Temp` 暂存副本滤去，工作区原文保留。冻结任务包、证据以及实测五份 AI 和六份人类文档使用限定路径的 Git 字节保真属性。[分组预检](T20-release-evidence/prepare-checkpoint.py)

格式化器完成评估，生产实现暂缓。R304 仍开放，T20 没有性能窗口，仍为候选交付。旧 v2 与旧标签保留，不打正式标签。

## 2026-11-04 T19 历史候选收口

最终1041920B/SHA5d2219f88db8b3196cac259941fc0a8a3b489ef03519bc7e20415f8edf6388e5；28项精确ZIP701750B/SHA8c90cd23ecb72e51590fcd3c4cedbab7f7fb2f24d2d2d22ea41b2261a40383bb，全回读及输入前后字节一致。递归24src+2Cargo+1本轮测试+exe，大输入仅Temp不归档。

T19-independent-verification.md功能PASS：684/旧全部回归/公开47/app14/自编8；人指南42check/run、AI45为作者证据。正式window01唯一42样本（7warm/35formal），规模原始111文件与实际输入SHA、七组中位及OS峰值独立重算匹配，100MiB实际675779行独立oracle通过。固定驱动stream约6.5MiB WS，10MiBwhole约34.9MiB；300MiB LFZ9.335709s/Python6.244406s，慢约49.5%，R304OPEN，不称整体性能达标。

76内置/13类错，普通文件TOCTOU与阻塞native边界、RAII无法报告OSclose错误、用户callback额外内存均公开。所有oracle/driver初版、515-1及固定闭包证据保留不重写历史。单列perf提交组含benchmarks/t19 runner/reference/drivers/prepare及测量原始记录，不遗漏，不入Temp大数据。

基线c2a3d3946ddd874cf9aeb87bbc33284fc3097a51；原用户28/1/1三块只Temp过滤快照，root代Git。仅本轮结束，不T20/automation，不tag，效率门槛与未实施计划仍开放，不虚报最终已推送。

## 2026-10-31 T18-B历史HTTP最终候选收口

最终1029120B/SHA18d328d9e48780f8e6ae638f9ad24f53186d94f2207ca24da8928cbbba0d0916；精确ZIP691881B/SHA1333cfcf3990e7b92aab05adb6746bc48a1a7d44524ca1915c07feb9b65cb8fa，28成员=递归23src+2Cargo+2本轮测试+exe，全回读及冻结前后输入一致，无临时TLS私钥。清单T18-B-release-evidence/。

独立T18-B-independent-verification.md确认667harness/全部旧回归/HTTP49/httpplan7/独立11通过。人指南21/AI25是作者实跑；AI默认17/25的8项12029失败与正常OS许可25/25均保留且服务关闭。首4normal、40race补充、TLS首次config失败及全部历史证据不覆盖。TLS仅系统自签拒绝审计，未验证可信TLS成功。

Windows已验、非Windows Unsupported；响应限额为完整API头文本UTF8字节+body，非wire字节。75内置/13错误类，HTTP默认禁用、显式session权限与process权限独立，不宣传网络/内存权限沙箱。R304OPEN，无性能窗口、不tag、不正式发布。

基线740fd32371584da1d5afc9b12d262a434b1c87f8；源及本轮tests只从冻结ZIP产stagecopy，用户原28/1/1三块仅Temp过滤，root代Git。只本轮B结束，不T19、不重建自动化；其余计划未实施。实际提交/推送回执前不虚报已push。

## 2026-10-30 T18-A历史最终候选及当轮停止

最终984064B/SHA4093714b2dc61bb72dbc4f43db67a798a9bcaf152ad33a11d4d7457d1f7d9c86，递归21src（含process_control/windows.rs与fixture.rs）+2Cargo+2测试+exe共26项精确ZIP660476B/SHA c37e323cfea252ec416f85a8052e627c7771e43a6cee0762e853dadd73c08b38，全部回读且冻结前后字节一致。T18-A-release-evidence保全清单。

最终独立报告T18-A-independent-verification.md追加PASS：649harness/公开45/toolplan7/自编process12/旧全回归含T17公开134app40及C29app33；人指南22/AI26为作者证据。74内置、13错误类，exec默认禁用且显式授权session；Windows已验、非Windows Unsupported。Job清理/输出/局部timeout/global deadline边界见指南，不宣传权限或内存沙箱、硬实时或所有OS故障均绝对可回收。

所有默认沙箱C0000008、权限限制、E5 Close阶段修正和NUL oracle首次失败原文保留，不用最终PASS覆盖过程。R304OPEN，无性能窗口，不tag，非正式发布；本轮功能结束后停止，不进入HTTP或任何后继设计/源码，其余计划未实施。root代执行最后分组提交/推送及停止自动化，实际回执前不声称已完成这些动作。

基线123230f，原用户28/1/1三块仅Temp过滤stagecopy，工作树保留；源码与两测试按最终ZIP暂存，不编译/改源/profile，本角色不Git。

## 2026-10-30 T17历史执行限额候选（最终独立PASS）

T17快照943104B/SHA1946ab9ca5162d68f83a9d098424bd0bafdf6feadc6ea90527e0db9e1db12c45，精确ZIP629305B/SHA3d9155399dfda66a3b9b127a3cc11bf7954de12354e59b52727c129c88683f83，23成员=18源码+2Cargo+2改动测试+exe，全部回读及前后字节一致；T17-release-evidence保存清单，后继T18不得混入T17验收或提交。

T17-independent-verification.md保留初始CONCERNS及最终追加PASS：624 harness/最终公开134/预算应用40/自编14、旧全回归/C29/app33通过；指南32/AI38为作者实跑，独立核对SHA，不虚报逐例重跑。首次121/122失败、oracle裁定与修正证据均保留原文。

可选步数/截止/宿主取消共享会话预算，默认unlimited；ExecutionLimitError不可被attempt恢复，副作用不回滚。协作节点检查不限制native内部或阻塞IO，不是硬实时/内存/权限沙箱。R304OPEN，无性能窗、不正式发布不tag。主会话按冻结ZIP源/测试stage，保护原用户28/1/1三块，活动T18源码保持未提交。

## 2026-10-30 T16-C历史模块执行候选（独立功能通过）

C902656B/SHA cdedc9b980aa207b28bf895ef95ce76fde18e47ef758c19c187b3f9c2da08006，精确归档T16-C-release-evidence/candidate-snapshot.zip：611909B/SHA8a6f9d0acadb86fa56ca49bb7e0a82650f7fd00902348dbf46b4bfbe7b8a9532。24成员=18源码+2Cargo+3项C相关测试+exe，全部回读并前后指纹一致；不含T17实现或spec文档。Temp另保C精确exe。

独立实际599 harness/模块公开29/新应用33/独立模块15及旧13/117/91含178/37+11/38/140全PASS，证据T16-C-independent-verification.md。人指南11、AI18为作者实跑分别记录。C仅当前spec §21模块执行与跨文件诊断；§22/T17为后继冻结设计，预算/资源终止未在C实现验收。

R304OPEN，无C性能窗口、不tag，仍候选非正式发布。Git source及3测试必须从C ZIP生成stage副本，不add活跃T17源码/新测试。原用户28/1/1三块严格过滤保留；B已推9d7e1aa不重做，旧v2/Cargo/profile不动。

## 2026-10-30 T16-B历史graph check候选

B快照859136B/SHA8ea375dcd08098ef61d040a57a7b1ad28a28c2fdc25a5ca4921a75b728944480，源码及产物精确归档T16-B-release-evidence/candidate-snapshot.zip（21项=18src+2Cargo+exe，全部回读一致），ZIP SHA db4ae08e66dd43d7a90c9ddd33706b170ee36c014114840922431c36292556ca。Temp/T16-B-release/lfz-B-8ea375.exe另保留B字节，活动C源码不能冒用为B输入。

已落盘最终独立报告确认584harness、公开38、旧13/117/91含178、旧app37+11/新38/JSON140和18独立模块进程PASS，测前后源码hash一致；详T16-B-independent-verification.md。默认环境canonicalize限制的失败/控制记录保留，明确运行条件。

B只做声明前端与完整静态图check，不初始化模块；C§21规划文档不代表B实现了import/export执行。R304OPEN，本轮无性能窗口、不正式发布不tag。旧v2、Cargo/profile和原测试不变；新增BCLI7组是授权扩展，原用户28/1/1三块工作树保留。B源若已被C修改，主会话须使用冻结ZIP的stage副本，而非git add活动源码。

## 2026-10-29 T16-A历史候选（基础与兼容独立通过）

当前1.4.0/783872B/SHA256 `65a29eaea54f32d1d2b404f22aed09389c3ffa71e6a81acb8fa6351d32fa42b7`；T16-A-release-evidence保留17src+2Cargo及产物指纹。独立报告T16-A-independent-verification.md绑定本指纹：562 release harness/attempt13/check117/CLI91含官方178/旧应用37+11/jsonbatch38/JSON140全部PASS，新Rust API witness匹配LTO配置编译执行成功，16程序双模式32组64进程差分逐字节一致，源码/Cargo前后一致。首次默认链接失败日志保留，不视作产品运行缺陷。原73内置不变，不新增语法/CLI。

A仅Rust来源元数据、错误来源sidecar与函数home基础，尚无import/export解析、加载或执行；CLI与T15 Result形状不变。公开UserFn新增home_module构造字段是Rust API迁移，外部literal须补字段，不能宣称全部Rust API不变。旧Span/LzError/TraceFrame/Loaded/Program形状保持。

R304OPEN，无本批性能计时、不打tag，后继T16-B草案不视作实现。候选路径组及用户28/1/1过滤快照由T16-A-release-evidence/prepare-checkpoint.py准备；主会话代Git，本角色不编译、不改源码/profile，不宽泛stage，旧v2与原测试不动。

## 2026-10-29 T15历史候选（功能独立验收完成）

当前73内置，新增attempt受控业务错误恢复；版本1.4.0、782848B、SHA256 `1a5a3d1c650440929bb599961763573def8b56d33811a8f266688246ac63dd6c`，来源及18项源码/Cargo指纹见`T15-release-evidence/`。本角色验hash复制dist，不编译、不改源码/profile。

- 作者回执549release/178官方/13公开/jsonbatch38通过；最终独立及指南仍进行中，暂不写完成。错误白名单、不可捕获资源/前端错误、无副作用回滚及参数边界遵循三spec §18。
- 新应用`app/jsonbatch.lfz`及`app/T15-JSONBATCH.md`提供坏记录继续处理，原应用/JSON规则不变。
- R304OPEN，无T15性能窗口，候选非正式发布；旧v2/tags/Cargo保持，原旧测试仅授权3项注册元数据72→73同步。
- 当前基线2c0e079；Git分组应包含尚未提交的NEXT-ITERATIONS规划及上轮root记录。3个用户原28/1/1行须由过滤快照暂存，不整文件add。主会话代Git，本角色未操作仓库索引。

## 2026-10-29 T14历史候选补充（非正式发布）

当前dist为1.4.0/774656B/SHA256 `83f56a194e216862c45377f4c3971b085744a7ba2363163e1edac6af5e85ac79`，来源及18项源码/Cargo指纹见`T14-release-evidence/`。本角色只验hash并复制现有构建，没有重编译或改变profile。

- 非执行check三入口与机器`executed:false`见spec §17和`T14-tooling.md`。只检查前端，不能推断运行成功/类型正确或IO可用，也不替代隔离措施。
- 最终独立验收`T14-independent-verification.md`绑定83f56：542 release、公开117、旧CLI91（含166官方黑盒）、应用37+11、旧独立140及新增57见证全部PASS。原始材料T14-independent-evidence/保全；人类指南27/27、AI示例27/27分别是作者实跑证据。公开首次116/117中作者UTF8 oracle订正及首次原始结果保留，不将其误报为产品修复。
- T13两项生产优化拒收并恢复T12生产行为，仅保留8项新增测试；9cda源码/Cargo/exe快照在`T13-release-evidence/candidate-snapshot.zip`，不与T14新产物混淆。
- T13唯一性能窗口15PASS/2ENV/2FAIL，R-304仍OPEN。T14本轮不新增性能窗口，不拿T13成绩冒充83f性能；不正式发布、不创建v1.4.0或移动v1.3.0。
- 本轮Git路径分组见`T14-release-evidence/commit-groups.json`；主会话已完成前5组候选提交86acd9e/c5aa671/625dc69/8589a3c/e1ed520，第6组记账与推送待实际回执，不提前写已push；初始用户3块28/1/1行仍需过滤stage快照，旧v2及原始测试不动。

下文T12/P10/T11记录均保留各自历史日期、版本和hash，不作为T14最终验收结论。

## 2026-10-25 T12 1.4.0 候选工作快照（非正式发布）

当前 Cargo 1.4.0、72内置，最终候选release opt-level=2，target/dist均759808B、SHA256 `47ed2bfe2a2694b11bd611172cfcf0000d0bfc58e3b9bd809ca95f066dd0261f`。R-304仍开放，**不打v1.4.0正式标签、不移动v1.3.0**。允许保存源码和可复现成功/失败报告的候选checkpoint；这与正式发布是不同状态，当前不虚构提交/推送回执。

| 本轮交付 | 位置与证据 | 当前结论 |
| -- | -- | -- |
| 契约 | `docs/spec/`三件套§16、`T12-design.md` | argv、代码入口、严格确定性JSON、字段索引及while作用域优化边界；不增加语言文法 |
| 运行时与CLI | `src/json_codec.rs`及相关runtime/CLI；`T12-release-evidence/final-opt2/` | 最终cargo test --release **522/522**（404+48+28+12+15+15），0failed/ignored |
| 正式黑盒与进程 | `T12-blackbox.md`、`T12-blackbox-evidence/` | 阶段166/166、91/91；91含一次全量黑盒，不累加为独立新用例。最终47ED独立复验已通过 |
| 独立功能 | `T12-independent-verification.md`及原始目录 | 最终47ED独立PASS：522/166/91、140witness、应用37+11、16旧新差分覆盖8类while范围且stdout/stderr/exit逐字节一致；见T12-independent-final/ |
| 应用与指南 | `T12-app.md`、`T12-guide-evidence.md`、`T12-skill-evidence.md` | jsonflow37、sortviz11，150排序自测；人类35代码块+10探针、AI30探针作者证据。最终binary已由verifier复验；不将作者回归冒充独立盲测 |
| 性能 | `T12-performance.md`、`benchmarks/t12/results/opt2-same-path.json`及opt2新功能数据 | 19原绝对线15达线、3环境不确定、1未通过；R-304开放，不用局部收益抵消失败 |
| 最终构建 | `T12-release-evidence/final-opt2/build-final.json`、两日志、Cargo快照、源码hash | 759808B/47ED，opt2且LTO/codegen1/strip不变；旧FB8阶段记录保留，不冒用为最终hash |
| Git准备 | `T12-release-plan.md`及checkpoint预检/文件分组清单 | 仅准备，主会话代执行候选提交与main推送；本角色未Git写入。初始用户3处28/1/1行保留 |

局部实测：结构体8k旧93.431→新21.198ms（耗时减少约77.3%），numeric500k旧104.940→新90.804ms，startup新16.287ms在原16.307ms线内。string_map8k新22.691ms超22.521ms、旧21.871ms在线；其余3项同期旧也超线而环境不确定。所有计时含进程启动等完整开销，限定该轮条件；不是所有负载都加速或已达到整体效率目标的证明。

课程8项交付物仍在原位置，PPT本轮未变。jsonflow不识别路径别名、写入不是原子操作，调用者应指定独立输出文件；具体限制见`app/README.md`。旧v2题集、manifest、原始ZIP与成绩不改，active skill/exe变更属于新版本边界；复现旧基线在项目Temp恢复原9输入，后续测评另建版本。项目外安装未更新。

---
> **历史存档（2026-09-27 P10）**：以下 0–8 节为早期清单，数字（431/82/14 页等）不代表 V2；当前结论以上方 V2.0.0 节为准。
## 0. 结论速览

| 维度 | 结论 |
|---|---|
| 8 项交付物 | **8 / 8 齐备**（存在、位置正确、按命令可复现） |
| 5 个评分项（20/20/10/20/30） | **5 / 5 交付物齐备** |
| 交付完整性 | ✅ **闭环**（P9 唯一短板「PPT 未入库」已由提交 `ab36f81` 闭合） |
| 非阻塞遗留 | 1 项 `bug-20260927-01`（**功能正确性**范畴，verifier 记录、runtime-dev 修复中）——**不影响**本清单「完整性」结论 |

> 一句话：**八项齐全、有据可查、命令可复现**；唯一未闭合的是一处「规范已写、实现未达」的中等缺陷，属 verifier 复核项，不是交付物缺失。

---

## 1. 核对总表（8 项）

| # | task-info 提交内容 | 要求位置 | 实际位置 | 状态 | 关键证据（命令） | 单写者（负责人） |
|---|---|---|---|---|---|---|
| 1 | LFZ 语言的语法规则文档 | `docs/spec/` | `docs/spec/` | ✅ 齐备 | `Get-ChildItem docs/spec`：3 文件 / 62 389 + 33 931 + 30 592 B | language-architect |
| 2 | 能够执行 LFZ 语言的解释器源程序 | `src/` | `src/` | ✅ 齐备 | `cargo build` 0 warning；`cargo test` 431 全绿 | core-dev / runtime-dev |
| 3 | LFZ 语言的完整黑盒测试集 | `tests/` | `tests/` | ✅ 齐备 | `cargo run -- test` → 82/82 exit 0 | test-engineer |
| 4 | 对 LFZ 语言的性能测试报告 | `benchmarks/` + 报告 | `benchmarks/` + `docs/reports/performance.md` | ✅ 齐备 | `python benchmarks/run_all.py` → All outputs matched: True | perf-engineer |
| 5 | LFZ 语言的开发指南文档以及给 AI 使用的文档 | `docs/guide/` + AI skill | `docs/guide/`（5 篇 + `ai/`）+ `.opencode/skills/lfz-programming/` | ✅ 齐备 | 3 个 AI 示例逐行复现一致；SKILL 含 `#42`×21 | docs-writer / ai-dx-engineer |
| 6 | 编程 Agent 使用 LFZ 开发的应用程序源代码 + 开发记录 | `app/` + 开发记录 | `app/sortviz.lfz` + `app/DEV_RECORD.md` | ✅ 齐备 | `cargo run -- run app/sortviz.lfz` exit 0；**341 行** ≥ 200 | app-dev |
| 7 | 所有工作的 Git 历史记录 | `.git/` | `.git/`（本地 + `origin/main`，4 标签） | ✅ 齐备 | `git rev-list --count HEAD` = 66；`git tag` = 4 | release-manager |
| 8 | 系统介绍 PPT | `docs/slides/` | `docs/slides/`（pptx + 演示脚本 + 预案） | ✅ 齐备 | `LFZ-defense.pptx` **14 页** / 84 304 B，已入库 | ppt-presenter |

---

## 2. 逐项核对（位置 → 验证命令 → 实测结果 → 结论）

### 交付物 1 — 语法规则文档

- **位置**：`docs/spec/{syntax.md, semantics.md, interface-contract.md}`
- **验证命令**：
  ```powershell
  Get-ChildItem docs/spec -File | Select-Object Name,Length
  ```
- **实测结果**：
  ```
  interface-contract.md = 30 592 B
  semantics.md          = 33 931 B
  syntax.md             = 62 389 B
  ```
  含 EBNF 文法（`syntax.md` §7）、语义与错误模型（`semantics.md`）、实现接口契约（`interface-contract.md`）；文首标注「LFZ v1 唯一事实源（冻结于 2026-09-23）」。
- **结论**：✅ **齐备**。

### 交付物 2 — 解释器源程序（评分项 1）

- **位置**：`src/`（15 文件：`ast/builtins/cli/env/error/evaluator/json/lexer/lib/loader/main/parser/span/test_runner/value`）
- **验证命令**：
  ```powershell
  cargo build
  cargo test
  cargo run -- run examples/hello.lfz
  ```
- **实测结果**：
  ```
  cargo build → Finished（0 warning / 0 error；零第三方依赖，仅 std）
  cargo test  → 431 passed / 0 failed / 0 ignored（lib 361 + main 42 + cli 16 + test_runner 12）
  cargo run -- run examples/hello.lfz → Hello, LFZ!（exit 0）
  ```
- **结论**：✅ **齐备**（存在、可构建、可运行）。
- **备注（正确性范畴，交 verifier）**：P9 记录 `bug-20260927-01`（`s["k"]()` 未绑定 `self`，与 `semantics.md` L51 明文冲突）——runtime-dev 修复中；该缺陷**不改变**「源程序齐备」这一完整性结论。

### 交付物 3 — 完整黑盒测试集（评分项 2）

- **位置**：`tests/`（`lfz/` 25 正向 + `fixtures/` 57 文件 + `cases.json` 68 行 + `coverage-matrix.md` 425 行 + `REPORT.md` 214 行）
- **验证命令**：
  ```powershell
  cargo run --quiet -- test
  ```
- **实测结果**：
  ```
  汇总：共 82 个用例，通过 82，失败 0，错误 0
  （exit=0）—— 一个命令跑全部
  ```
- **结论**：✅ **齐备**（一个命令跑全部、覆盖全特性、每特性 ≥3 用例）。

### 交付物 4 — 性能测试报告（评分项 3）

- **位置**：`benchmarks/`（`run_all.py` + `lfz/` 6 + `python/` 6 + `fixtures/` + `results/`）+ `docs/reports/performance.md`（339 行）
- **验证命令**：
  ```powershell
  cargo build --release
  python benchmarks/run_all.py --quick --warmup 1 --runs 3
  ```
- **实测结果**：预热 + 多轮取中位数，每轮断言 `LFZ stdout == Python stdout` → `All outputs matched: True`；报告含方法/环境/数据/结论/瓶颈/局限。
- **结论**：✅ **齐备**（P9 §2.4 独立复跑一致）。

### 交付物 5 — 开发指南（人 + AI）（评分项 4）

- **位置**：`docs/guide/`（`README/tutorial/reference/errors/testing`）+ `docs/guide/ai/README.md` + `docs/guide/ai/examples/{01,02,03}_*.lfz` + `.opencode/skills/lfz-programming/{SKILL.md, prompt-template.md, VERIFICATION.md}`
- **验证命令**：
  ```powershell
  cargo run --quiet -- run docs\guide\ai\examples\01_hello.lfz
  cargo run --quiet -- run docs\guide\ai\examples\02_basics.lfz
  cargo run --quiet -- run docs\guide\ai\examples\03_students.lfz
  Select-String -Path .opencode/skills/lfz-programming/SKILL.md -Pattern '#42'
  ```
- **实测结果**：3 个示例逐行复现与 `VERIFICATION.md` 一致（均 exit 0）；`SKILL.md` 含 `#42` 21 处、12 错误类名全出现。
- **结论**：✅ **齐备**（人类手册 + AI skill，AI 指南经全新示例实测）。

### 交付物 6 — 应用源代码 + 开发记录（评分项 5，30 分）

- **位置**：`app/{sortviz.lfz, README.md, DEV_RECORD.md}`
- **验证命令**：
  ```powershell
  cargo run --quiet -- run app/sortviz.lfz
  # 行数（LF 字节计数，避免 PowerShell GBK 失真）
  $t=[Text.Encoding]::UTF8.GetString([IO.File]::ReadAllBytes("app\sortviz.lfz")); ([regex]::Matches($t,"`n")).Count
  ```
- **实测结果**：
  ```
  exit=0；输出含「自测 150 次排序，失败 0 次」「== 完成：5 种算法全部通过正确性校验 ==」
  LF 行数 = 341（≫ 200 达标）；首行 #42；DEV_RECORD.md = 299 行（含 6 轮提示词迭代/踩坑/回归证据）
  ```
- **结论**：✅ **齐备**（可运行、341 行、5 算法 + 可视化 + 统计 + 自校验、开发记录完整）。

### 交付物 7 — Git 历史记录

- **位置**：`.git/`（本地）+ `https://github.com/NeitherTourRest/lfz-programing-language`（远程）
- **验证命令**：
  ```powershell
  git rev-list --count HEAD
  git tag
  git ls-remote origin refs/heads/main
  ```
- **实测结果**：
  ```
  commit count = 66（含本报告所在提交链）
  tags = v0.1.0 / v0.2.0 / v0.3-tested / v0.4-app
  origin/main = 本地 HEAD
  ```
- **结论**：✅ **齐备**（历史覆盖脚手架→冻结→实现→工具→测试→性能→文档→应用→验收）。

### 交付物 8 — 系统介绍 PPT

- **位置**：`docs/slides/{LFZ-defense.pptx, demo-script.md, qa-prep.md}`
- **验证命令**：
  ```powershell
  Add-Type -AssemblyName System.IO.Compression.FileSystem
  $zip=[IO.Compression.ZipFile]::OpenRead((Resolve-Path docs\slides\LFZ-defense.pptx))
  ($zip.Entries | Where-Object { $_.FullName -match '^ppt/slides/slide\d+\.xml$' }).Count
  $zip.Dispose()
  ```
- **实测结果**：
  ```
  pptx slides = 14；LFZ-defense.pptx = 84 304 B（合法 OOXML/ZIP）
  demo-script.md = 13 860 B；qa-prep.md = 20 450 B
  git 状态：已跟踪（`A docs/slides/...` 入库于 ab36f81）
  ```
- **结论**：✅ **齐备**。**本轮修复**：P9 时该项为 🟡「已产出未入库」；提交 `ab36f81` 将 `docs/slides/` 三文件纳入 Git，**交付完整性闭环**。

---

## 3. 核对轮次记录（≥3 轮）

### 轮 1 — 静态清单核对（存在性与位置）
- **时间**：2026-09-27 12:2x
- **方法**：按 `task-info.md` 8 项，逐项 `Get-ChildItem` 目标目录，核对**文件是否存在、位置是否与索引一致**。
- **证据**：
  ```
  docs/spec   → syntax.md / semantics.md / interface-contract.md        ✅ 3
  src         → 15 文件                                                  ✅
  tests       → cases.json / coverage-matrix.md / REPORT.md / cli.rs / test_runner.rs / lfz/ / fixtures/  ✅
  benchmarks  → run_all.py / lfz(6) / python(6) / results/ / README.md   ✅；docs/reports/performance.md   ✅
  docs/guide  → README/tutorial/reference/errors/testing.md + ai/        ✅
  .opencode/skills/lfz-programming → SKILL.md / prompt-template.md / VERIFICATION.md  ✅
  app         → sortviz.lfz / README.md / DEV_RECORD.md                  ✅
  docs/slides → LFZ-defense.pptx / demo-script.md / qa-prep.md           ✅
  .git/                                                                  ✅ 存在
  ```
- **结论**：8 / 8 项**实体存在且位置正确**；P9 遗留的 `docs/slides/`（`??` 未跟踪）在轮 1 时点已随 `ab36f81` 入库。

### 轮 2 — 逐项复跑验证命令（可运行性与数字）
- **时间**：2026-09-27 12:2x（提交 1 之后、提交 2 之前）
- **方法**：对「需运行」的交付物**实际执行命令**取原始输出；数字以实测为准（不用陈旧自报值）。
- **证据（原文）**：
  ```
  $ cargo build                 → Finished（0 warning / 0 error）
  $ cargo test                  → 361 + 42 + 16 + 12 = 431 passed / 0 failed / 0 ignored
  $ cargo run --quiet -- test   → 汇总：共 82 个用例，通过 82，失败 0，错误 0；exit=0
  $ cargo run -- run app/sortviz.lfz （P9 复核）→ exit 0；5 算法 [校验通过]
  sortviz LF 行数               → 341
  pptx slide 数                 → 14
  git tag                       → v0.1.0 / v0.2.0 / v0.3-tested / v0.4-app
  ```
- **口径说明**：行数用 **LF 字节计数**（`[regex]::Matches($t,"\n")` = 341）；`Get-Content | Measure-Object -Line` 因本机 GBK 解码失真（实测 327），**不作为判据**。
- **结论**：全部关键命令**可复现且与预期一致**；无「声称能跑却跑不动」的交付物。

### 轮 3 — 对照评分矩阵与 `REQUIREMENTS.md`
- **时间**：2026-09-27 12:2x
- **方法**：将 8 项提交物映射到 `task-info.md` 5 个评分项（20/20/10/20/30）与 `REQUIREMENTS.md` §1.1–1.5、§6「验收清单」，确认**每个评分项都有对应交付物且已验证**。
- **证据（映射表）**：

  | 评分项（分值） | `task-info.md` 对应提交内容 | `REQUIREMENTS.md` 对应 | 交付物 | 证据 |
  |---|---|---|---|---|
  | 1. 解释器（20） | #2 解释器源程序 | §1.1 | `src/` | `cargo test` 431 全绿；hello/5 特色 exit 0 |
  | 2. 自动测试（20） | #3 黑盒测试集 | §1.2 | `tests/` | `cargo run -- test` 82/82 exit 0 |
  | 3. 性能（10） | #4 性能报告 | §1.3 | `benchmarks/` + `docs/reports/performance.md` | All outputs matched: True |
  | 4. 文档（20） | #1 语法 + #5 开发指南 | §1.4 | `docs/spec/` + `docs/guide/` + skill | spec 三件套；3 示例实测复现 |
  | 5. 应用（30） | #6 应用 + 开发记录 | §1.5 | `app/` | exit 0；341 行 |
  | 支撑（交付完整性） | #7 Git + #8 PPT | §1.6 / §6 | `.git/` + `docs/slides/` | 66 commits、4 tags；PPT 14 页已入库 |

- **`REQUIREMENTS.md` §6「验收清单」交叉核对**（12 条，逐条命中）：0 warning、431 全绿、Hello、综合特性、5 特色、`#42` 强制、`--json` 错误、一键黑盒、版本号、性能对比、零依赖、Git 历史——**12/12 均有对应实测证据**（见轮 2 与各交付物小节）。
- **结论**：5 / 5 评分项交付物**齐备且经实跑证据覆盖**；无「有分项但无交付物」的缺口。

---

## 4. 遗留与风险

| 编号 | 事项 | 范畴 | 影响 | 处理 |
|---|---|---|---|---|
| `bug-20260927-01` | `s["k"]()` 取到方法后调用未绑定 `self`（与 `semantics.md` L51 冲突） | **功能正确性**（非完整性） | 评分项 1 的实质减分风险 | runtime-dev 修复中；修后 verifier 复验 |
| `bug-20260927-02` | `lfz test --json` stdout 非单行（25 行，末行才是 JSON） | 功能正确性（低，已自认） | **已闭合** | ✅ **closed（verifier T11 复验裁定不成立 / 不可复现）**：当前源码同源构建下 stdout 恒为单个 JSON（1 行）；见 [`T11-reverification.md`](T11-reverification.md) §⑥ |
| `obs-03` | `Cargo.toml` `version = "0.1.0"` 未随标签升 | 元数据 | 无（不影响评分） | 可选对齐 |
| `obs-05` | 语言命名「LFZ」是否符合课程「以本人名字命名」 | 需人工确认 | 需 team-lead/用户确认 | 上报 team-lead |

> **口径**：以上均**不影响**「8 项交付物齐备」的完整性结论；`bug-01/02` 属 verifier 验收范畴，由 verifier 复验是否升级为 PASS。

---

## 5. 最终结论

> ## 结论：**交付完整性 —— 闭环**（8 / 8 齐备；5 / 5 评分项交付物齐备）

- **齐备**：`task-info.md` 8 项提交物**全部存在、位置正确、按命令可复现**；P9 唯一短板（PPT 未入库）已由提交 `ab36f81` 闭合。
- **可查**：每项均附**可复制命令 + 原始实测输出**；核对 3 轮（静态清单 → 逐项复跑 → 评分矩阵对照）。
- **待闭（非阻塞）**：`bug-20260927-01` 为 verifier 复核项，由 runtime-dev 修复、verifier 复验。
- **打标建议**：`v1.0-final` 待 verifier 复验 PASS 后，由 team-lead 下令打标（本清单不自行打标）。

> 本报告为 verifier 终验的输入之一；与 `docs/reports/P9-verification.md` 互补——本报告答「齐不齐」，P9 答「对不对」。
