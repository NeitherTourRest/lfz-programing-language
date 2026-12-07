# 2026-12-07 runner 通道分离修复后的黑盒复验证据

> 角色: test-engineer ｜ 被测: `Temp/rust-toolchain/target/release/lfz.exe` ｜ 契约: `docs/tooling/runner-contract.md` v1.4（§16）

## 1. 被测二进制

| 项 | 值 |
|---|---|
| 路径 | `Temp/rust-toolchain/target/release/lfz.exe` |
| 大小 | 1,485,824 B |
| SHA-256 | `27236a1ac71cf4f728cda1ff28fbd73f22d536344458d60e63449c813bdf3719` |
| `--version` | `lfz 2.0.0` |
| 说明 | tooling-dev 修复「评审缺陷 1（runner 通道分离）」后的 release 构建；Rust 全目标 841/841（tooling 侧记录） |

## 2. 全量结果（两条命令）

```
Temp\rust-toolchain\target\release\lfz.exe test --json        # run-01.json / run-02.json
Temp\rust-toolchain\target\release\lfz.exe test               # run-human.txt
```

| 轮次 | 命令 | 结果 | 退出码 | 证据 |
|---|---|---|---|---|
| 1 | `test --json` | **248/248 PASS，0 FAIL，0 ERROR** | 0 | `run-01.json`（SHA-256 `98884ac41e8c2babb774bf83d047b77148b040079cc77a4d6158165945d33abf`） |
| 2 | `test --json` | **248/248 PASS，0 FAIL，0 ERROR** | 0 | `run-02.json`（与 run-01 **逐字节相同**） |
| 人类可读 | `test` | **248 行 `PASS`、0 `FAIL`、0 `ERROR`**，末行「共 248 个用例，通过 248，失败 0，错误 0」 | 0 | `run-human.txt` |

- 三轮 `stderr` 均为 0 字节（`run-01.err` / `run-02.err` / `run-human.err`）。
- 计数：`total=248`，`cases` 数组 248 条（`attach` 不重复计数）；`cases.json` 条目 **178** = 172 条清单用例 + 6 条 `attach`（全部指向已自动发现的 `.lfz`，不增 `total`）。
- 基线对照：与候选 02 已验收基线（`tests/evidence/2026-12-04-v2/candidate-02/lfz-test-run1.json`）逐条比较 → `old_missing=0`、`new_only=0`、`verdict_changed=0`（详见 `baseline-compare.txt`）。

## 3. 本轮变更（`tests/cases.json` + 3 个脚本）

### 3.1 3 条 attach golden 迁移 `expect.stdout` → `expect.stderr`（内容原字节不变）

| 用例 | golden 字节 | 迁移前 | 迁移后 | 实测 stderr |
|---|---:|---|---|---|
| `lfz/test_dump.lfz` | 581 | `expect.stdout`（新语义下实际 0 B → FAIL） | `expect.stderr` | 581 B，SHA-256 `8935ea95e54edcef6e6c124e117f5566a3f716a906b55a274f895c93418af4a1` |
| `lfz/test_switch.lfz` | 35 | 同上 | `expect.stderr` | 35 B，SHA-256 `8228506369ef2ebe6e18f64e63b7fdb31a551134a8dd894ddf105719e91cd083` |
| `lfz/test_enum_import.lfz` | 24 | 同上 | `expect.stderr` | 24 B，SHA-256 `629ea87a1a73c5d1792d691f92f13df175848bac628241de27f1fc76a2d8daf6` |

这三条 golden 全是 `;` 调试日志；按 v1.4 契约 §16.1，`;` 日志属于**子进程真 stderr**，不属于 `print` 的 stdout。迁移只改键，golden 字符串一字未动。

### 3.2 新增输出 oracle（3 条 attach，不增 `total`）

| 用例 | 流 | 期望（JSON 转义） | 字节 | 实测 SHA-256 |
|---|---|---|---:|---|
| `lfz/test_builtins_io.lfz` | stdout | `"\nx\na b\n\na\n"` | 10 | `03a6bec2241cdb2d28869b322ed86738bf6e1ba4763aed725c1370ab5e53f4df` |
| `lfz/test_builtins_io.lfz` | stderr | `"\n\nb\ncheck 失败\n"` | 17 | `e688b27c122eb3d0aa5dfd17b2947672f553fd84fdf4ed80c05ec1edc8b160ce` |
| `lfz/test_enum.lfz` | stdout | `"<enum Status>\npaid\n3\n"` | 21 | `12fe1ee52e7b4ecd9c697ca7d30abac4cb2812f120d4ec7657b5062383809696` |
| `lfz/test_named_args.lfz` | stdout | `"6\n3\n"` | 4 | `d82a9eb64a6286b5a7a51e5ffcb47bdd1801dfac7a5bd3b1ed97a6d42cd6e127` |

脚本侧改动（**只加输出、不删断言**）：

- `tests/lfz/test_builtins_io.lfz`：加 `print("a")` 与 `eprint("b")` 各一次；头注释从「输出通道不可捕获」改为「输出文本 oracle 走 `cases.json` attach」。
- `tests/lfz/test_enum.lfz`：末尾加 `print(str(Status))` / `print(Status.Paid)` / `print(len(Status))`。
- `tests/lfz/test_named_args.lfz`：末尾加 `print(add3(1, c: 3, b: 2))` / `print(calc.add(b: 2, a: 1))`。

`test_builtins_io` 的 stderr golden 含 `check(false)` 的警告文本，这是**通道**证据：`eprint("b")` 与 `check` 警告都进真 stderr，而 `print` 一个字节都不进 stderr。

逐 golden 的机器可读清单（字节数 + SHA-256 + 实测比对）：`golden-inventory.json`（6 条 attach、7 个流期望，全部 `match: true`）。

## 4. 关键负例：`expect.msg_contains`（12 条）

| # | 用例名 | 错误类 | 子串（不含行号/列号/偏移） |
|---:|---|---|---|
| 1 | `preamble_missing_first_line` | CosmosAnswerError | `你忘记了宇宙的答案` |
| 2 | `parse_nesting_1001_is_nesting_too_deep` | SyntaxError | `嵌套深度超限` |
| 3 | `debug_scope_legacy_double_semi` | SyntaxError | `';;' 已废弃` |
| 4 | `debug_scope_semi_not_alone` | SyntaxError | `必须独占一行` |
| 5 | `enum_duplicate_member` | SyntaxError | `枚举成员名重复` |
| 6 | `undefined_name` | NameError | `未定义的名字` |
| 7 | `operator_type_mismatch` | TypeError | `不支持 int 与 string` |
| 8 | `divide_by_zero` | ZeroDivisionError | `除以零` |
| 9 | `int_overflow_add` | OverflowError | `整数溢出：结果超出 i64 范围` |
| 10 | `field_dot_read_missing_field_error` | FieldError | `结构体没有字段` |
| 11 | `builtin_int_bad_string` | ValueError | `无法把 string 转换为 int` |
| 12 | `t12_json_bad_escape` | ValueError | `JSON 解析失败` |

子串取法：先实跑该夹具拿到真实 stderr，只截取**语义稳定段**——不含行号/列号/字节偏移（如 JSON 的「字节偏移 2」被排除），也不含随夹具改写的变量名（`未定义的名字`、`结构体没有字段`），保证夹具文案小改不会误伤，但错误**原因**变了就一定命中失败。

未纳入（无独立负例夹具，不新增第 249 例）：枚举缺失成员 `FieldError`（在 `test_enum.lfz` 内以 `attempt` + 类名断言覆盖）、`switch` 无匹配 `ValueError`、命名实参运行期 `TypeError`（均在 `test_switch.lfz` / `test_named_args.lfz` 内以 `attempt` 覆盖）。

## 5. 判别力（负向控制）

`discriminative-controls.json` 记录了四个临时目录实验（夹具为仓库文件的副本，跑在 `Temp/` 下，未改动仓库资产）：

| 控制 | 做法 | 期望 | 实测 |
|---|---|---|---|
| `msg_contains` 命中 | JSON 非法转义夹具 + 官方 needle `JSON 解析失败` | PASS | **PASS，exit 0** |
| `msg_contains` 不命中 | 同一清单换跑 `int("abc")`（类仍是 `ValueError`） | FAIL | **FAIL，exit 1**（`message` = `无法把 string 转换为 int（'abc'）`） |
| stdout golden 写错 | 真实 10 B 声明成 2 B | FAIL | **FAIL，exit 1**，`stdout_diff{offset 0, expected 2, actual 10}` |
| stderr golden 写错 | 真实 17 B 声明成 2 B | FAIL | **FAIL，exit 1**，`stderr_diff{offset 0, expected 2, actual 17}` |

第 2 行正是评审要求的判别力验证：**类名匹配但错误原因不同 → 必须 FAIL**。

## 6. 边界与未做

- 未改 `src/**`、`docs/tooling/**`（runner 契约）、`docs/spec/**`、`app/**`；未提交/未 push。
- `tests/fixtures/v2/stage/**` 仍是 2026-12-04 的 staging 快照（不参与发现），本轮未同步；当前权威副本是 `tests/lfz/**`。
- T30 扩展 runner `tests/t30_csv_cli.py` 56/56 是 fc95 历史证据，本轮未重跑（它独立于 `lfz test`）。
- `test_builtins_io` 的 stderr golden 含 `check 失败` 文本：这是 `check` 警告的通道证据；该文本若在 spec 层改写，需同步 golden（属预期的行为变更，不是白盒耦合）。
