# runner 通道分离修复 · 独立验收报告

> 角色：verifier（模拟助教，**只验证、不修复**）
> 日期：2026-12-07
> 任务：独立验收「runner 通道分离修复」（评审缺陷 1/2/3 修复链）
> 被测二进制：`Temp/rust-toolchain/target/release/lfz.exe`
> **结论：通过（可交付）** —— 各项全部 PASS，仅 2 条非阻塞低危观察，**无缺陷单**。

被测改动范围（`git diff --stat`，共 19 文件 +1019/−213）：
`src/builtins.rs`（三态 sink）、`src/test_runner.rs` + `src/cli.rs`（capture-child / `expect.stderr` / `expect.msg_contains`）、`tests/test_runner.rs` + `tests/cli.rs`（回归）、`tests/cases.json` + `tests/lfz/test_{builtins_io,enum,named_args}.lfz`（golden 迁移与增强）、`docs/tooling/runner-contract.md`、`tests/REPORT.md` / `coverage-matrix.md`。

---

## 0. 验收清单与结论总表

| # | 验收项（任务书） | 结论 | 证据 |
|---|---|---|---|
| V1 | 方向 A：仅 `eprint("golden")` + `expect.stdout="golden\n"` → **FAIL**（假通过消除） | **PASS** | §2.1 / `Temp/verifier-runner-fix/results.json` A |
| V2 | 方向 B：`print("golden")`+`eprint("diagnostic")` + `expect.stdout="golden\n"` → **PASS**（假失败消除） | **PASS** | §2.2 / results.json B |
| V3 | `expect.stderr` 命中 / 不命中各一例 | **PASS** | §2.3 / results.json C_hit,C_miss |
| V4 | `expect.msg_contains` 命中 / 错原因不命中（`int("abc")` 判别控制） | **PASS** | §2.4 / results.json D_hit,D_miss |
| V5 | `expect.msg_contains` 缺 `expect.error` → 清单非法 exit 2 | **PASS** | §2.5 / results.json E |
| V6 | `stdout_hex` 仅内部字段；正常 `test --json` 无泄漏；hex 编解码正确 | **PASS** | §3.1 / §5.1 |
| V7 | `;` 调试日志仍走 stderr（spec §31 未变；`docs/spec` 零改动） | **PASS** | §3.2 |
| V8 | `--json` stdout 恒单行 JSON | **PASS** | §3.3 |
| V9 | Rust 全目标并行 **841/841** | **PASS** | §4 / `cargo-parallel.txt` |
| V10 | Rust 全目标串行 **841/841** | **PASS** | §4 / `cargo-serial.txt` |
| V11 | 黑盒 `test --json` **248/248**，两轮逐字节一致 | **PASS** | §5.2 |
| V12 | 6 条 attach golden 逐字节核对 | **PASS** | §5.3 |
| V13 | 旧 229 零回归（old_missing=0/new_only=0/verdict_changed=0） | **PASS** | §5.4 |
| V14 | REPORT/coverage-matrix 口径与实际一致（12 条 msg_contains、248=76+172、178=172+6） | **PASS** | §6 |
| V15 | `git -c core.whitespace=cr-at-eol diff --check` exit 0 | **PASS** | §7 |

**PASS 15 / FAIL 0。**

---

## 1. 被测对象与身份

| 项 | 值 |
|---|---|
| 路径 | `Temp/rust-toolchain/target/release/lfz.exe` |
| 大小 | 1,485,824 B |
| SHA-256 | `27236a1ac71cf4f728cda1ff28fbd73f22d536344458d60e63449c813bdf3719`（与作者声明 `27236A1A…DF3719` 一致） |
| `--version` | `lfz 2.0.0` |
| 构建时间戳 | 2026-12-07 18:11:33（跑完全部测试后 SHA 未变 → 黑盒与 Rust 测试用的是同一枚二进制） |
| 工具链 | 便携 `cargo 1.100.1` / `rustc 1.100.1`（`RUSTUP_HOME=Temp/rust-toolchain/.rustup`、`CARGO_HOME=Temp/rust-toolchain/.cargo`、`CARGO_TARGET_DIR=Temp/rust-toolchain/target`） |

`docs/spec/` 无任何改动（`git status --porcelain docs/spec` 为空）→ spec §31（`;` 调试日志通道）文本未变，符合要求。

---

## 2. 评审缺陷方向独立复现

全部用 `Temp/verifier-runner-fix/` 下的**临时 cwd**（不进仓库 `tests/`），每个场景独立目录（一 `.lfz` + 一 `cases.json`）。原始机器可读输出：`Temp/verifier-runner-fix/results.json`；驱动脚本 `Temp/verifier-runner-scripts/run.py`（一次性，不入交付物）。

### 2.1 方向 A（防假通过）：仅 `eprint` 不得满足 `expect.stdout`

程序 `case.lfz`：`#42` + `eprint("golden")`；清单 `expect.stdout = "golden\n"`。
命令：`lfz.exe test --json <A_false_pass>`。

```
exit=1  stdout_lines=1  has_stdout_hex=false
{"ok":false,"total":1,"passed":0,"failed":1,"errored":0,"cases":[
 {"...":"A_false_pass/case.lfz","verdict":"FAIL",
  "stdout_diff":{"offset":0,"expected_bytes":7,"actual_bytes":0}}]}
```

**结论 PASS**：`eprint` 输出不再被当成逻辑 stdout，捕获的 `print` 字节为 0 → `expect.stdout` 判 FAIL（旧实现会假通过）。

### 2.2 方向 B（防假失败）：`print` 真值 + `eprint` 噪声仍应 PASS

程序：`#42` + `print("golden")` + `eprint("diagnostic")`；清单 `expect.stdout = "golden\n"`。

```
exit=0  stdout_lines=1  has_stdout_hex=false
{"ok":true,"total":1,"passed":1,"failed":0,"errored":0,"cases":[
 {"...":"B_false_fail/case.lfz","verdict":"PASS"}]}
```

**结论 PASS**：`print` 的 `golden\n` 与 stderr 的 `diagnostic\n` 已分道，`expect.stdout` 只比 `print`。（旧实现 stdout=逻辑 `print`+stderr 混流 → 会假失败。）

### 2.3 `expect.stderr` 命中 / 不命中

程序：`#42` + `print("out")` + `eprint("diag")`。

| 场景 | 清单 | exit | verdict | diff |
|---|---|---|---|---|
| 命中 | `stdout:"out\n", stderr:"diag\n"` | 0 | **PASS** | — |
| 不命中 | `stderr:"wrong\n"` | 1 | **FAIL** | `stderr_diff{offset:0,expected_bytes:6,actual_bytes:5}` |

**结论 PASS**：stderr 逐字节匹配/不匹配判定正确，不匹配计入 `failed`（非 `errored`）。

### 2.4 `expect.msg_contains` 命中 / 错原因不命中（判别控制）

程序：`#42` + `int("abc")`，真实错误 `ValueError`，`message = 无法把 string 转换为 int（'abc'）`。

| 场景 | 清单 `expect` | exit | verdict |
|---|---|---|---|
| 命中 | `{error:"ValueError", msg_contains:"无法把 string 转换为 int"}` | 0 | **PASS** |
| 错原因不命中 | `{error:"ValueError", msg_contains:"JSON 解析失败"}` | 1 | **FAIL**（仍报 `error:"ValueError"`，`message` 同前） |

**结论 PASS**：类名匹配但错误**原因**不同 → 必须 FAIL。这正是评审要求的判别力，与 test-engineer `discriminative-controls.json` 的「换 `int("abc")` 后 needle 不命中」控制一致；其「`t12_json_bad_escape` + `JSON 解析失败` → PASS」正例在官方 248 全量中亦通过（§5）。

### 2.5 `expect.msg_contains` 缺 `expect.error` → 清单非法（exit 2）

程序：`#42` + `print("x")`；清单 `expect:{msg_contains:"x"}`（无 `error`）。

```
exit=2  stdout_lines=0  stderr_nonempty=true
stderr: lfz test: 清单 ...\E_msg_no_error\cases.json 第 1 项 'expect.msg_contains' 必须与 'expect.error' 同时声明
```

**结论 PASS**：stdout 为空、诊断写 stderr、退出码 2，且不执行任何用例。

---

## 3. 捕获机制只读审（capture-child）

直接以 `LFZ_TEST_CAPTURE_CHILD=1 lfz.exe test --json <单文件>` 观察内部协议（脚本 `Temp/verifier-runner-scripts/childproto.py`）：

### 3.1 `stdout_hex` 仅收 `print`，hex 编解码正确

| 程序 | JSON `stdout_hex` | 解码 | 子进程 stderr |
|---|---|---|---|
| `print("golden")` + `eprint("diagnostic")` | `676f6c64656e0a` | `b"golden\n"` | `diagnostic\n` |
| 仅 `eprint("golden")` | `""` | `b""` | `golden\n` |

`golden\n` → `67 6f 6c 64 65 6e 0a` 逐字节正确（UTF-8：`中`→`e4b8ad` 由单测 `v3_hex_roundtrip_and_invalid_input` 覆盖并在 Rust 全量通过）。`stdout_hex` 只在 capture-child 子进程 JSON 出现；**正常全量 `test --json` 输出 0 次命中该串**（§5.1）、父 runner 也不转发（每次 repro 的 `has_stdout_hex=false`）。

### 3.2 `;` 调试日志仍走 stderr（spec §31 未变）

程序：`#42` + `;` + `let z = 1` + `;` + `print("out")`，capture-child 下：
`stdout_hex = 6f75740a`（解码 `out\n`，只含 `print`），子进程 stderr = `print_semi.lfz.(top).z: 1\n`（`;` 调试日志）。
**结论 PASS**：捕获模式同属 `--json` 语义，调试日志写 stderr、不进捕获缓冲；`docs/spec/` 零改动，§31 文本未变。

### 3.3 `--json` stdout 恒单行

全部 repro 场景与全量 248 轮：`stdout_lines == 1`，全量 JSON 仅 1 个 `\n` 且以 `\n` 结尾。

---

## 4. Rust 全目标独立复跑（并行 + 串行）

命令（在同一 shell 内设置三个 env）：

```
cargo test --release --offline
cargo test --release --offline -- --test-threads=1
```

两轮**均 exit 0**，15 个 test-result 块全部 `ok`，`FAILED` 块 0、`panicked` 0。分目标：

| 目标 | 通过 | 目标 | 通过 |
|---|---:|---|---:|
| `lib` | 621 | `cli_t16c` | 5 |
| `main`（含 `src/test_runner.rs` 单测） | 74 | `cli_t17` | 9 |
| `cli`（tests/cli.rs） | 32 | `cli_t18a` | 6 |
| `cli_t12` | 12 | `cli_t18b` | 3 |
| `cli_t14` | 12 | `cli_t20` | 7 |
| `cli_t16b` | 7 | `cli_t21` | 5 |
| `test_runner`（tests/test_runner.rs） | 22 | `unit`（tests/unit/main.rs） | 26 |
| doc-tests | 0 | **合计** | **841** |

| 轮次 | passed | failed | ignored | 日志 |
|---|---:|---:|---:|---|
| 并行 | **841** | 0 | 0 | `Temp/verifier-runner-fix/cargo-parallel.txt` |
| 串行 | **841** | 0 | 0 | `Temp/verifier-runner-fix/cargo-serial.txt` |

**与作者结论「841/841」一致**；`lib 621 / main 74 / cli 32 / test_runner 22` 分项亦逐一吻合。新增回归用例已在 `tests/test_runner.rs`（方向 A/B、stderr 命中不命中、msg_contains 命中不命中、缺 error 非法、无泄漏、单行）与 `tests/cli.rs`（stderr 匹配/单行/失配 diff）中落地并实跑通过。

---

## 5. 黑盒独立复跑

### 5.1 全量与泄漏

```
lfz.exe test --json      # 两轮
```

| 轮次 | exit | stdout 字节 | SHA-256 | stderr |
|---|---:|---:|---|---:|
| 01 | 0 | 25,269 | `98884ac41e8c2babb774bf83d047b77148b040079cc77a4d6158165945d33abf` | 0 B |
| 02 | 0 | 25,269 | 同 01（**逐字节相同**） | 0 B |

`ok=true, total=248, passed=248, failed=0, errored=0, cases_len=248`，verdict 全 `PASS`。
全量 JSON：`stdout_hex` 命中 0 次；仅 1 个换行（单行 JSON）。
**我的 run-01 与作者 `tests/evidence/2026-12-07-runner-fix/run-01.json` 逐字节相同**（同 25,269 B / 同 SHA）。

人类可读 `lfz.exe test`：exit 0，`PASS` 行 248、`FAIL` 行 0、`ERROR` 行 0，末行「汇总：共 248 个用例，通过 248，失败 0，错误 0」；输出 SHA `a75d29f1…6dee8`，与作者 `run-human.txt` 逐字节相同。

### 5.2 构成

- 自动发现 `.lfz`（`tests/**` 排除 `tests/fixtures`）实测 **76** 个（`tests/lfz` 47 + `tests/csv` 29）。
- `tests/cases.json` 条目 **178** = 172 清单 + **6 attach**（attach 不增 `total`）。
- **248 = 76 + 172** ✔

### 5.3 6 条 attach golden 逐字节核对

对每个 attach 文件以 capture-child 单文件运行，取 `stdout_hex` 解码字节与子进程 stderr，与清单期望逐字节比较（脚本 `Temp/verifier-runner-scripts/compare_and_attach.py`）：

| 用例 | 流 | 期望 | 实测 | 结论 |
|---|---|---:|---:|---|
| `lfz/test_dump.lfz` | stderr | 581 B | 581 B | **OK（逐字节）** |
| `lfz/test_switch.lfz` | stderr | 35 B | 35 B | **OK（逐字节）** |
| `lfz/test_enum_import.lfz` | stderr | 24 B | 24 B | **OK（逐字节）** |
| `lfz/test_builtins_io.lfz` | stdout | 10 B | 10 B | **OK（逐字节）** |
| `lfz/test_builtins_io.lfz` | stderr | 17 B | 17 B | **OK（逐字节）** |
| `lfz/test_enum.lfz` | stdout | 21 B | 21 B | **OK（逐字节）** |
| `lfz/test_named_args.lfz` | stdout | 4 B | 4 B | **OK（逐字节）** |

7 个流期望全部 `match=true`，与 `golden-inventory.json` 的字节数/SHA 完全一致。

### 5.4 旧 229 零回归

- 与候选 02 已验收基线（`tests/evidence/2026-12-04-v2/candidate-02/lfz-test-run1.json`，248 条）逐条比较（我的 run-01 为准）：
  `old_missing = 0`、`new_only = 0`、`verdict_changed = 0`、`old_paths_present = 248`。
- 旧 229 是该 248 的**子集**：候选 02 当时的基线对照（`tests/evidence/2026-12-04-v2/candidate-02/baseline-compare.txt`）记录 `baseline entries 229 / old paths missing 0 / old verdict changes 1（`tests/lfz/test_dump.lfz` ERROR→PASS，属 V2 有意修复，早于本轮）`。由于本轮 248 条 path/verdict 与候选 02 **逐条 0 差异**，旧 229 子集在本轮修复中 **未发生任何变化**。

---

## 6. 口径核对（REPORT / coverage-matrix 与实际一致性）

| 口径声明 | 独立核对 | 结论 |
|---|---|---|
| 「错误类匹配 + 关键负例消息子串核对（**12 条**）」 | `cases.json` 实测 `msg_contains` 恰 **12** 条：CosmosAnswerError 1、SyntaxError 4（`;;` 废弃 / 非独占行 / 嵌套深度 / 枚举成员重复）、NameError 1、TypeError 1、ZeroDivisionError 1、OverflowError 1、FieldError 1、ValueError 2（JSON 解析 / `int("abc")`）。REPORT 的分类拆分（1+4+1+1+1+1+1+2=12）与实测完全一致 | **一致** |
| 248 构成 = 76 自动 + 172 清单，`cases.json` 178 = 172 + 6 attach | 实测自动发现 76；条目 178；attach 6；有效非 attach 172；248 = 76+172 | **一致** |
| 3 条 attach golden 由 `expect.stdout` 迁移为 `expect.stderr`（内容/字节不变） | `test_dump` 581 / `test_switch` 35 / `test_enum_import` 24 字节均逐字节命中，键已为 `stderr` | **一致** |
| 新增 3 条输出 oracle（`test_builtins_io` 10+17、`test_enum` 21、`test_named_args` 4） | §5.3 全部逐字节命中 | **一致** |
| 候选 02 基线 248 条 path/verdict 0 差异；旧 229 为子集 | §5.4 复现 0/0/0 | **一致** |

---

## 7. 缺陷单

**无缺陷单（高/中/低均 0）。**

非阻塞低危观察（记入回归台账，不影响结论）：

- **O-1（低，测试设施）**：`src/builtins.rs` 新增的 3 条 sink 用例使用进程级全局 sink，并以 `retry_undisturbed`（最多重跑 64 次）规避同进程 `test_runner` 单测并发改写。这是测试设施对全局状态的规避手法，非产品缺陷；并行/串行两轮均 841 通过，未观察到 flaky。建议（供 owner 评估，不阻断交付）后续可改为注入式 sink 彻底消除全局竞争。
- **O-2（低，内部协议健壮性）**：`src/test_runner.rs::run` 仅在 `docs.len()==1` 时把 `stdout_hex` 追加到首个用例对象；父 runner 始终以**单文件**调用 capture-child，故产品行为无影响。若未来有人以「目录多用例」方式直接调用 capture-child，首例之外的 `print` 会聚合进同一缓冲。属内部协议边界，非本轮缺陷。

`git -c core.whitespace=cr-at-eol diff --check` → **exit 0**（输出中的 LF→CRLF 提示是既有 `.gitattributes` 行为，非 whitespace 错误）。未改 `src/**`、`tests/**`、`docs/tooling/**`、`docs/spec/**`、`app/**`；未提交、未委派。

---

## 8. 回归记录

- 本轮**新增缺陷 0**；上批 `B-1`（教学网页输入块末尾 LF）与本次 runner 修复无关联，状态不变。
- 评审缺陷 1（`eprint` 假通过）、缺陷 2（`print`+`eprint` 假失败）、缺陷 3（错误原因不可判别）在本轮均被独立复现为「已修」：方向 A FAIL（正确）、方向 B PASS（正确）、`msg_contains` 错原因 FAIL（正确）。
- 旧 229 回归：0 变化（§5.4）。

---

## 9. 总体结论

**可交付。**

- 作者声明 Rust **841/841**、黑盒 **248/248** 经独立复跑**完全吻合**（并行/串行；两轮黑盒逐字节一致）。
- 评审两个「假通过 / 假失败」方向已独立证明修复；`expect.stderr`、`expect.msg_contains`（含「类对原因错 → FAIL」判别力）均按契约工作；`msg_contains` 缺 `expect.error` → exit 2；`stdout_hex` 内部字段零泄漏；`;` 调试日志仍走 stderr、spec §31 未变；`--json` 恒单行。
- 6 条 attach golden 逐字节命中；旧 229 零回归。
- 仅 2 条非阻塞低危观察（O-1 测试设施、O-2 内部协议边界），不构成缺陷。

---

## 附录 A · 环境

- OS：Windows（win32）；工作目录 `D:\XUE\2026fall\Program Design\lfz-programing language design`。
- 工具链：便携 `cargo/rustc 1.100.1`（项目内 `Temp/rust-toolchain`，外部零写入）。
- 分支：`v2-language-identity`；HEAD `42a3172`（未提交任何验证改动）。

## 附录 B · 证据文件（Temp，一次性，不入交付物）

- `Temp/verifier-runner-fix/results.json` —— 7 个复现场景的 exit/stdout/stderr 原文。
- `Temp/verifier-runner-fix/childproto/` —— capture-child 协议探针（print/eprint/`;`）。
- `Temp/verifier-runner-fix/cargo-parallel.txt` / `cargo-serial.txt` —— Rust 全目标两轮日志。
- `Temp/verifier-runner-fix/blackbox/run-01.json` / `run-02.json` / `run-human-mine.txt` —— 黑盒两轮 + 人类可读。
- `Temp/verifier-runner-scripts/{run,childproto,blackbox,compare_and_attach,human}.py` —— 一次性验证脚本。
