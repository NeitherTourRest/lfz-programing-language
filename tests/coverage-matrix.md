# LFZ V2 黑盒覆盖快照（2026-12-07）

> 当前口径：分支 `v2-language-identity`，runner 通道分离修复后的 release 构建 `Temp/rust-toolchain/target/release/lfz.exe`，1,485,824 B，SHA-256 `27236a1ac71cf4f728cda1ff28fbd73f22d536344458d60e63449c813bdf3719`，`--version=lfz 2.0.0`；官方 Rust **841/841**（本轮 tooling 全目标）。上一轮候选 02（`7088db02…`）证据作为历史保留。
> `lfz test --json` → **248 / 248 PASS，0 FAIL，0 ERROR，exit 0**（连续两轮逐字节相同）；`lfz test` 人类可读同为 248 PASS。
> 构成：76 个自动发现 `.lfz`（`tests/lfz` 47 + `tests/csv` 29）+ 172 条 `cases.json` 用例（`cases.json` 条目 **178** = 172 清单 + **6 条 `attach`**，attach 不计数）。
> 断言能力（契约 v1.4 §16）：`expect.stdout` 只比 `print`；`expect.stderr` 比子进程真 stderr（`eprint` / `;` 调试日志 / `check` 警告）；`expect.msg_contains` 对错误 `message` 做子串核对（须与 `expect.error` 同条）。
> **以下“T12 当前覆盖快照”及其后续 `;;` 行属 v1 历史**，保留不改；v2 已用单 `;` 写入日志取代 `;;` 快照。

## V2.1 用例构成

| 构成 | 数量 | 说明 |
|---|---:|---|
| 自动发现 `tests/lfz/*.lfz` | **47** | 旧 43（`test_dump` 重写）+ 4 新：`test_enum`、`test_enum_import`、`test_switch`、`test_named_args` |
| 自动发现 `tests/csv/*.lfz` | **29** | 未变 |
| `cases.json` 清单用例 | **172** | 旧 157 + 15 条 V2 解析期负例 |
| `expect.stderr` attach | **3** | `test_dump`（581 B）、`test_switch`（35 B）、`test_enum_import`（24 B）= 原 `expect.stdout` golden，内容原字节不变，只改键；不增加 `total` |
| `expect.stdout` attach | **3** | `test_builtins_io`（10 B）、`test_enum`（21 B）、`test_named_args`（4 B）；不增加 `total` |
| `expect.msg_contains` 负例 | **12** | 错误类 + 稳定消息子串双核对（不取行号/列号/字节偏移） |
| **默认集合计** | **248** | 47 + 29 + 172；`lfz test --json` 实测 248/248 |

## V2.1b 输出 / 消息断言一览（2026-12-07）

| attach 用例 | 流 | 期望字节 | 覆盖点 |
|---|---|---:|---|
| `lfz/test_dump.lfz` | stderr | 581 | `;` 调试日志行格式、作用域标签、遮蔽去重 |
| `lfz/test_switch.lfz` | stderr | 35 | 分支体 `block L:C` 标签 |
| `lfz/test_enum_import.lfz` | stderr | 24 | 被导入模块 `enum_dep.lfz.(top).x` 标签 |
| `lfz/test_builtins_io.lfz` | stdout | 10 | `print` 内容（`"\nx\na b\n\na\n"`），`eprint` **不得**混入 |
| `lfz/test_builtins_io.lfz` | stderr | 17 | `eprint("b")` 与 `check(false)` 警告（`"\n\nb\ncheck 失败\n"`） |
| `lfz/test_enum.lfz` | stdout | 21 | `print(str(Status))` / 成员值 / `len`：`"<enum Status>\npaid\n3\n"` |
| `lfz/test_named_args.lfz` | stdout | 4 | 命名实参调用结果：`"6\n3\n"` |

> 逐 golden 的字节数 / SHA-256 / 实测比对见 `tests/evidence/2026-12-07-runner-fix/golden-inventory.json`。

## V2.2 特性覆盖

| 特性 | 用例组 | assert 数 | 负例 | 输出 attach | 状态 | 证据 |
|---|---|---:|---:|---:|---|---|
| 调试范围：解析 / 独占行 / 配对 / AST | `test_dump` + 4 neg | 19（与下行同一文件） | 4（`msg_contains` 2） | 1（stderr） | 通过 | `tests/evidence/2026-12-07-runner-fix/` |
| 调试范围：T1–T9 / T12 合法 / T17–T19 / T26–T29 / T31–T32 | `test_dump` | 19 | 0 | 1（stderr） | 通过 | `golden-inventory.json`（581 B） |
| 调试范围：T13–T15 入口 / `--json` / `check` | 外部补充 | 0 | 0 | 0 | 待补（外部 harness） | `docs/reports/V2-blackbox.md` §8 |
| `enum` 值/成员/不可变/JSON/显示 | `test_enum` + 4 neg | 25 | 4（`msg_contains` 1） | 1（stdout） | 通过（缺失成员 attempt 已回填，bug-20261204-01 关闭） | `golden-inventory.json`（21 B） |
| `enum` 导入 / 模块 basename / `export` | `test_enum_import` + module | 9 | 0 | 1（stderr） | 通过（T16/T33） | `golden-inventory.json`（24 B） |
| `switch` 首匹配/默认/重复/无匹配/非标量/控制流 | `test_switch` + 3 neg | 12 | 3 | 1（stderr） | 通过 | `golden-inventory.json`（35 B） |
| 分支体 `block L:C` 标签 | `test_switch` | 含上行 12 | 0 | 1（stderr） | 通过 | `golden-inventory.json`（35 B） |
| 命名实参位置/未知/重复/缺参/管道/内置/`self:` | `test_named_args` + 4 neg | 16 | 4 | 1（stdout） | 通过 | `golden-inventory.json`（4 B） |
| 命名实参插值 / format spec | `test_named_args` | 含上行 16 | 0 | 1（stdout） | 通过 | 同上 |
| `print` / `eprint` 输出通道（stdout vs stderr） | `test_builtins_io` | 14 | 0 | 2（stdout 10 B + stderr 17 B） | 通过 | `golden-inventory.json` |
| 旧 229 回归 | 旧套件 | 229 paths | 0 | 0 | 通过（与候选 02 基线 248 path/verdict 0 差异；229 为子集） | `tests/evidence/2026-12-07-runner-fix/baseline-compare.txt` |

## V2.3 未纳入默认集的外部补充（待 tooling/verifier 能力）

| 项 | 原因 |
|---|---|
| T12 四条 `;` 非法消息/span、T35 精确消息 | `cases.json` 的 `expect.msg_contains` 只做**稳定子串**核对，不覆盖精确消息/span |
| T13 `-e`/stdin/REPL、T14 `--json` 通道、T15 `check` | `lfz test` 只执行文件；需 CLI 子进程 |
| T19 加/删 `;` 双程序逐字节 diff | `expect.stdout` 是单文件固定 golden |
| T34 10000/10001 深度生成输入 | 大输入不入库，需生成器 |
| T20 缺失成员 `attempt` 捕获 | 已回填 `test_enum`：`!ok` / `FieldError` / `value == nil`；候选 01 PASS，**bug-20261204-01 关闭** |
| T33 ImportOrder 消息 | 类名以外的消息需 CLI |

---

# T12 当前覆盖快照（2026-10-25）

当前正式166/166通过；旧130保留，以下为T12新增覆盖。下面旧阶段统计按原日期保留。

| 特性 | 用例组文件 | 正常/边界assert | 错误用例 | 状态 | 证据 |
| -- | -- | -- | -- | -- | -- |
| JSON映射/整数/浮点/struct数据面 | `tests/lfz/test_t12_json_values.lfz` | 28 | 32负例中parse/encode类 | 通过 | `docs/reports/T12-blackbox-evidence/release-suite.json` |
| Unicode/转义/任意键/美元 | `test_t12_json_unicode.lfz` | 16 | 孤立代理/非法控制/错误escape/BOM | 通过 | 同上 |
| JSON引用/方法过滤/128层/索引 | `test_t12_json_references.lfz` | 8 | 129层/双容器环/函数/模板/Inf/NaN | 通过 | 同上 |
| argv默认/身份/别名/闭包/HOF/遮蔽 | `test_t12_argv.lfz` | 12 | 直接/别名arity | 通过 | 同上 |
| CLI入口/参数原样/JSON通道/精确错误 | `tests/t12_cli_check.py` | 91项进程检查，含一次166项runner | 按独立命令检查 | 通过 | `docs/reports/T12-blackbox-evidence/release-cli.json` |

负例总计32，位于 `tests/fixtures/t12_*.lfz` 并只追加到 `tests/cases.json`；不将每行重复归类重复计数。准确输入与断言粒度见脚本与完整报告 [T12-blackbox.md](../docs/reports/T12-blackbox.md)。

---

# LFZ 黑盒测试 — 覆盖矩阵（定稿）

> 唯一写者: test-engineer ｜ 状态: **定稿（P5.4）+ 等价路径补测（P5.6）+ 容量溢出回归（P5.7）+ 解析期上限回归（P5.8）** ｜ 最后更新: 2026-09-27
> 事实源: `docs/spec/{syntax,semantics,interface-contract}.md`（冻结 v1 + §3.8/§3.9 解析期上限 v1.1 补钉） ｜ runner 契约: `docs/tooling/runner-contract.md`（v1.2）
> 断言方式: LFZ 内建 `assert(cond, msg)` / `check(cond, msg)`；负例经 `tests/cases.json` 的 `expect.error` 声明（§8.1 的 12 类名之一）
> 运行命令: `cargo run --quiet -- test`（默认发现 `tests/**/*.lfz`，排除 `fixtures/`）

---

## 0. 定稿总览

### 0.1 用例构成（合计 **90**）

| 构成 | 数量 | 说明 |
|---|---|---|
| 正向自动发现 `.lfz` | **27 文件 / 599 `assert`** | `tests/lfz/**/*.lfz`；首行恒 `#42`；见 §1.1 / §6 |
| ├ P5.1 基础语言特性 | 7 文件 / 114 | `test_literals` `test_let_var` `test_arithmetic` `test_precedence` `test_division_modulo` `test_int_min` `test_preamble` |
| ├ P5.2 控制流/函数/闭包/结构体/管道/插值/`;;`/A1/A6 | 10 文件 / 179 | `test_if_else` `test_loops` `test_functions` `test_closures` `test_structs` `test_pipe` `test_interpolation` `test_dump` `test_reference_semantics` `test_cycle_safety` |
| ├ P5.3 内置函数全表 | 8 文件 / 263 | `test_builtins_{array,higher_order,struct,string,math,convert,random,io}` |
| ├ P5.6 等价路径双路补测 | 1 文件 / 41 | `test_equivalence_paths`（关闭接缝盲区；小节见 §1.3） |
| └ P5.8 解析期上限边界补测 | 1 文件 / 2 | `test_parse_limits`（`§3.8` 恰 1000 层 / `§3.9` 恰 9999 项「限内放行」；负例见 §5.6） |
| 负例清单 `expect.error` | **62** fixture | `tests/fixtures/**`；逐个见 §5 |
| 正向豁免（非 `.lfz`） | **1**（`fixtures/plain_ok.txt`） | 清单无 `expect`，判正常 PASS（非 `.lfz` 不要求前导） |
| **合计** | **90** | `cargo run --quiet -- test` → **90 PASS / 0 FAIL / 0 ERROR**，exit 0 |

### 0.2 判定口径 / 退出码（runner 契约 §4/§5，D-008）

| 情形 | 判定 |
|---|---|
| 全链路无任何 `LfzError` | **PASS** |
| `check(cond)` 返回 `false`（非致命，A4） | **PASS**（警告写 stderr，不改退出码） |
| 清单声明 `expect.error` 且实际类名一致 | **PASS**（负例） |
| 仅 `AssertionError`（`assert` 失败 / `fail`）且**未**在清单声明 | **FAIL** |
| 其余任一错误类且**未**在清单声明（含缺 `#42` → `CosmosAnswerError`） | **ERROR** |
| 退出码 | `0` 全 PASS；`1` 有 FAIL 无 ERROR；`2` 有 ERROR / 环境错误 |

### 0.3 覆盖结论

- **语言特性**：词法 / 表达式 / 语句 / 函数 / 闭包 / 结构体 / 管道 / 富插值 / `;;` / 引用语义（A1）/ 环安全（A6）等 `docs/spec/` 声明的语言特性**均有用例**（见 §1.1 / §1.2）。
- **等价路径**：凡 spec 声明「两种写法等价」处均**双路覆盖**（`s.k ≡ s["k"]` 读 / 写 / 调用、复合赋值脱糖、管道 data-last 脱糖、块注释 ≡ 空格、`a--b`）——专节见 **§1.3**（P5.6，关闭 verifier P9 rev.2 §9.4 指出的接缝盲区）。
- **内置函数**：`interface-contract.md` §10.7 全表 **54** 个 → **53 个**由 LFZ 黑盒覆盖，**1 个（`input`）跳过**并由 Rust 单测覆盖（见 §2 / §4）。
- **容量溢出回归**：`repeat` / `range` 超大入参的容量溢出（`bug-20260927-03` / `bug-20260927-04`）由负例 `builtin_repeat_capacity_overflow` / `builtin_range_capacity_overflow` 锁定（断言错误类 `OverflowError`；直跑 `lfz run <fixture>` 退出码 `2`，**不 panic / 不崩溃**）——见 §5.5 / §8。
- **解析期上限回归**：`syntax.md` §3.8 `PARSE_DEPTH_LIMIT = 1000` 与 §3.9 `AST_DEPTH_LIMIT = 10000` 由「限内放行正例 + 超限负例」双向锁定——`(`×1000 / `1+1+…`×9999 合法（`test_parse_limits`），`(`×1001 / `1+1+…`×10000 → `SyntaxError`（`parse_nesting_overflow` / `ast_depth_overflow`，直跑 exit 2，**不 panic / 不 abort**）——见 §1.1 / §5.6 / §8。
- **错误模型**：§8.1 **12 个具体错误类** → **11 个**由黑盒负例覆盖，**1 个（`IOError`）** 由 Rust 单测覆盖（见 §3 / §4）；基类 `LfzError` 不直接抛出（spec §8.1），无触发用例。
- **不可断言项**：`;;` 输出文本、错误消息文本、行号/列号、`input`、程序 stdout 捕获等 —— 逐条在 §4 给出「为什么测不到 + 由谁覆盖」。**V2（2026-12-07）起**：`;` 调试日志 / `print` / `eprint` 文本分别由 `expect.stderr` / `expect.stdout` 逐字节覆盖，错误原因由 `expect.msg_contains` 做稳定子串核对（见顶部 V2.1 / V2.1b）。

---

## 1. 特性覆盖表（语言特性）

### 1.1 特性 × 用例组（P5.1 + P5.2 合并）

> 计数口径：**正常** = happy path；**边界** = 空 / 极值 / 单元素 / 嵌套 / 快照 / 极端形态；**错误** = 期望抛错的负例（经 `tests/cases.json` 的 `expect.error` 声明，判 PASS）。同一负例服务多个特性行时存在跨行重复计数——**去重后负例总数以 §5 为准（62）**。

| 域 | 特性 | 用例组文件 | 正常 | 边界 | 错误 | 状态 | 证据 |
|---|---|---|---|---|---|---|---|
| 词法 | `int` 字面量（十进制 / 前缀 / 下划线 / 显示） | `tests/lfz/test_literals.lfz` | 6 | 4 | 0 | 通过 | `cargo run --quiet -- test` → 90/90 PASS，exit 0 |
| 词法 | `float` 字面量（小数点 / 指数 / 整值显示 `.0`） | `tests/lfz/test_literals.lfz` | 5 | 3 | 0 | 通过 | 同上 |
| 词法 | `string` 字面量与转义 `\n \t \r \\ \" \e \$` | `tests/lfz/test_literals.lfz` | 3 | 11 | 0 | 通过 | 同上 |
| 词法 | `bool` | `tests/lfz/test_literals.lfz` | 5 | 0 | 0 | 通过 | 同上 |
| 词法 | `nil` | `tests/lfz/test_literals.lfz` | 3 | 0 | 0 | 通过 | 同上 |
| 词法 | `#42` 前导严格性（缺 / 尾随空格 / Tab / 无换行 / 空文件） | `tests/lfz/test_preamble.lfz` + `tests/fixtures/*` | 1 | 4 | 5 | 通过 | 同上；5 负例均 → `CosmosAnswerError` |
| 词法 | `#42` 豁免（非 `.lfz` 文件不要求前导） | `tests/fixtures/plain_ok.txt` | 2 | 0 | 0 | 通过 | 同上；`non_lfz_file_no_preamble_required` PASS |
| 词法 | `i64` 边界（`i64::MIN` / `i64::MAX` / 溢出） | `tests/lfz/test_int_min.lfz` | 3 | 5 | 2 | 通过 | 同上；负例 `int_literal_exceeds_i64`(SyntaxError) / `abs_i64_min_overflow`(OverflowError) |
| 绑定 | 标识符 + `let` / `var` + 复合赋值 | `tests/lfz/test_let_var.lfz` | 6 | 6 | 2 | 通过 | 同上；负例 `let_rebind` / `let_compound_rebind` → `TypeError` |
| 表达式 | 算术 `+` `-` `*` | `tests/lfz/test_arithmetic.lfz` | 4 | 3 | 2 | 通过 | 同上；负例 `operator_type_mismatch`(TypeError) / `int_overflow_add`(OverflowError) |
| 表达式 | 比较 `== != < <= > >=` | `tests/lfz/test_arithmetic.lfz` | 6 | 0 | 0 | 通过 | 同上 |
| 表达式 | 逻辑 `&& \|\| !`（含短路） | `tests/lfz/test_arithmetic.lfz` | 7 | 2 | 0 | 通过 | 同上；短路用例内嵌 `1 / 0` 验证右操作数未求值 |
| 表达式 | 一元 `-` | `tests/lfz/test_arithmetic.lfz` | 2 | 0 | 0 | 通过 | 同上 |
| 表达式 | 复合赋值 `a[i] += v` / `s.k += v` ≡ 显式 读→算→写（§4.5.1） | `tests/lfz/test_equivalence_paths.lfz` | 4 | 0 | 0 | 通过 | 同上；`equiv_compound_*` |
| 表达式 | `a--b` ≡ `a - (-b)`（A16） | `tests/lfz/test_equivalence_paths.lfz` | 2 | 0 | 0 | 通过 | 同上；`equiv_dashdash_*` |
| 表达式 | 逻辑 `&&`/`||` 分组等价 + 短路跳过右操作数（§4.1/§4.5.1） | `tests/lfz/test_equivalence_paths.lfz` | 5 | 0 | 0 | 通过 | 同上；`equiv_*_grouping` / `equiv_short_circuit_*` |
| 表达式 | 优先级与结合性 | `tests/lfz/test_precedence.lfz` | 8 | 3 | 0 | 通过 | 同上 |
| 词法 | （已闭合）块注释 ≡ 一个空格（§2.3/A22） | `tests/lfz/test_equivalence_paths.lfz` | 3 | 0 | 0 | 通过 | 同上；`equiv_block_comment_*` |
| 表达式 | `/` 恒为 `float` + `div(a,b)` 向下取整 | `tests/lfz/test_division_modulo.lfz` | 9 | 0 | 2 | 通过 | 同上；负例 `divide_by_zero` / `builtin_div_by_zero` → `ZeroDivisionError` |
| 表达式 | `%` 符号随除数（Python 取模） | `tests/lfz/test_division_modulo.lfz` | 4 | 1 | 1 | 通过 | 同上；负例 `modulo_by_zero` → `ZeroDivisionError` |
| 语句 | `if` / `else`（语句形态 + 表达式形态 + `else if` 链 + 嵌套 + 作实参） | `tests/lfz/test_if_else.lfz` | 9 | 2 | 1 | 通过 | 同上；负例 `if_condition_not_bool` → `TypeError`（无 truthiness） |
| 语句 | `while` / `for … in`（array、range）/ `break` / `continue` | `tests/lfz/test_loops.lfz` | 11 | 5 | 2 | 通过 | 同上；负例 `for_over_string`(TypeError) / `syntax_continue_outside_loop`(SyntaxError) |
| 语句 | `for` 迭代快照（改长度不改次数、元素内部改动可见）+ struct 键 UTF-8 字节序 | `tests/lfz/test_loops.lfz` | 3 | 2 | 0 | 通过 | 同上；`'Z'(0x5A) < 'a'(0x61)` 用例验证字节序 |
| 函数 | `fn`：声明 / 调用 / 参数 / 返回值（显式·隐式·提前）/ 无参 / 函数字面量 | `tests/lfz/test_functions.lfz` | 20 | 5 | 1 | 通过 | 同上 |
| 函数 | 递归（阶乘 / 斐波那契）+ 函数作值（type / 显示 / 同一性） | `tests/lfz/test_functions.lfz` | 2 | 6 | 1 | 通过 | 同上；负例 `deep_recursion` → `RecursionError` |
| 函数 | `RecursionError`（深递归 > 10000 帧） | `tests/fixtures/deep_recursion.lfz` | 0 | 0 | 1 | 通过 | 同上；`expect.error = "RecursionError"` |
| 闭包 | 闭包（A2）：counter 共享 cell / 多实例独立 / 多闭包共享 / 循环每轮独立 cell / 嵌套 / 捕获形参 | `tests/lfz/test_closures.lfz` | 11 | 3 | 0 | 通过 | 同上 |
| 结构体 | struct：字面量 / 模板默认值 / 平拷贝（可变默认值不共享）/ 匿名 / 动态字段 | `tests/lfz/test_structs.lfz` | 12 | 5 | 0 | 通过 | 同上 |
| 结构体 | struct 字段 `.k` ≡ `["k"]`（**读**，数据面） | `tests/lfz/test_structs.lfz` + `tests/lfz/test_equivalence_paths.lfz` | 6 | 0 | 0 | 通过 | `p.x == p["x"]`；`equiv_struct_read_two_forms_equal` |
| 结构体 | struct 字段 `.k = v` ≡ `["k"] = v`（**写**，原地改容器 §4.5.2） | `tests/lfz/test_structs.lfz` + `tests/lfz/test_equivalence_paths.lfz` | 4 | 0 | 0 | 通过 | 两写法写后经另一写法可见；两实例最终值相同 |
| 结构体 | 方法 `.k()` ≡ `["k"]()`（含 `self` 绑定 / 改 `self`；bug-20260927-01 回归） | `tests/lfz/test_structs.lfz` + `tests/lfz/test_equivalence_paths.lfz` | 11 | 0 | 0 | 通过 | `p["norm2"]()==25`、`cc["bump"]()` 写回同一实例 |
| 结构体 | 缺失键读取 `.k` 与 `["k"]` 均 → `FieldError`（两取法等价报错） | `tests/fixtures/{field_dot_missing,field_bracket_missing}.lfz` | 0 | 0 | 2 | 通过 | `field_dot_read_missing_field_error` / `field_bracket_read_missing_field_error` |
| 结构体 | 方法字段 vs 数据面（A5）：`keys/values/entries/has/len/显示` 均不含方法字段 | `tests/lfz/test_structs.lfz` | 7 | 0 | 0 | 通过 | 同上 |
| 结构体 | `del` 仅作用数据面（删数据字段成功；删方法字段 → `FieldError`；删缺失键 → `FieldError`） | `tests/lfz/test_structs.lfz` + `tests/fixtures/*` | 3 | 0 | 2 | 通过 | 同上；负例 `del_method_field` / `del_missing_data_field` → `FieldError` |
| 管道 | `\|>`：data-last 注入 / `_` 占位符 / 链式 / 与 `map/filter/reduce/sum/take/slice` 组合 / 优先级 | `tests/lfz/test_pipe.lfz` | 11 | 3 | 3 | 通过 | 同上；负例 `pipe_rhs_not_function`(TypeError)、`pipe_multiple_placeholders`(SyntaxError)、`pipe_underscore_in_lambda`(SyntaxError) |
| 管道 | `L \|> F(...)` 脱糖 ≡ 直接调用（`L \|> f(_)` ≡ `f(L)`；data-last，§4.3/§4.4） | `tests/lfz/test_equivalence_paths.lfz` | 9 | 0 | 0 | 通过 | 同上；`equiv_pipe_*`（sum/take/slice/map/filter/reduce/len/裸函数/占位符 两条写法结果一致） |
| 插值 | 富字符串插值：多段 / 嵌套字符串 / `format_spec`（`:>3` `:<4` `:05d` `:.2f` `:x` `:X`）/ `\$` 转义 | `tests/lfz/test_interpolation.lfz` | 10 | 6 | 2 | 通过 | 同上；负例 `interp_bad_format`(ValueError)、`interp_format_type_mismatch`(TypeError) |
| 调试 | `;;` dump（顶层 / 函数 / 块作用域 / 遮蔽去重） | `tests/lfz/test_dump.lfz` | 5 | 2 | 0 | 通过（**文本未断言**，见 §4） | 同上；执行到 `;;` 不报错 |
| 引用 | A1 引用语义：`a[i]=v` / `s.k=v` 原地可见；`push/pop/removeAt/insert/swap/slice/sort/map/filter/del` 返回新值不改原容器；负索引 | `tests/lfz/test_reference_semantics.lfz` | 20 | 9 | 0 | 通过 | 同上 |
| 引用 | A6 环安全：自引用 struct / array 的 `==` 等价（身份优先 + 重访即相等 + 不死循环） | `tests/lfz/test_cycle_safety.lfz` | 5 | 4 | 0 | 通过（**`<cycle>` 文本未断言**，见 §4） | 同上；`==` 可断言 |
| 错误 | 语法错误模型（单 `;` / `#` 越位 / `_` 绑定 / 循环外 `break` / 非法字符 / 未闭合括号） | `tests/fixtures/*` | 0 | 0 | 6 | 通过 | 同上；6 个 fixture 均 → `SyntaxError` |
| 错误 | 名字 / 类型 / 除零 / 溢出错误模型 | `tests/fixtures/*` | 0 | 0 | 9 | 通过 | 同上；`NameError`×1、`TypeError`×2、`ZeroDivisionError`×3、`OverflowError`×4（含 `repeat`/`range` 容量溢出，bug-20260927-03/04 回归） |
| 解析 | §3.8 解析嵌套深度上限：`(`/`[`/`{`/`if`/`while`/`for`/`fn`/`${` 递归嵌套恰 **1000** 层合法、**1001** 层超限 | `tests/lfz/test_parse_limits.lfz` + `tests/fixtures/parse_nesting_overflow.lfz` | 0 | 1 | 1 | 通过 | 同上；正例 `parse_nesting_1000_is_legal`；负例 `parse_nesting_1001_is_nesting_too_deep` → `SyntaxError`（直跑 exit 2） |
| 解析 | §3.9 AST 深度上限：`1+1+…` 链恰 **9999** 项（AST 深度 `10000`）合法、**10000** 项（深度 `10001`）超限 | `tests/lfz/test_parse_limits.lfz` + `tests/fixtures/ast_depth_overflow.lfz` | 0 | 1 | 1 | 通过 | 同上；正例 `ast_depth_9999_terms_is_legal`；负例 `ast_depth_10000_terms_is_expr_too_deep` → `SyntaxError`（直跑 exit 2） |

### 1.2 特性域状态总览（`docs/spec/` 全集对照）

> `状态` 取值：`通过` / `部分` / `待实现（spec 已定，未测）` / `失败（缺陷单编号）` / `阻塞（解释器未实现）`。

| 特性域 | spec 依据 | 状态 | 备注 |
|---|---|---|---|
| 字面量 / 标识符 / let-var / 算术 / 比较 / 逻辑 / 优先级 / 除法取模 / i64 边界 / `#42` | syntax §2、§4、§6；semantics §4.2 | **通过** | P5.1 ✅ |
| 控制流：`if/else`、`while`、`for`、`break`/`continue`、`return` | syntax §3、§7；semantics §4.5.1 | **通过** | P5.2 ✅ |
| 函数：声明、参数、递归、闭包按 cell 捕获、lambda、`RecursionError` | syntax §7；semantics §4.5.3/§4.5.5 | **通过** | P5.2 ✅ |
| 结构体：字面量/模板/实例化、`.字段`、`["键"]`、方法/`self`、动态字段、数据面（A5）、`del` | syntax §3.3、§7；semantics §4.5.8/§4.5.9 | **通过**（`s.k ≡ s["k"]` 读/写/调用**双路覆盖**；bug-20260927-01 已修复，见 §7） | P5.2 ✅ / P5.6 ✅ |
| 管道 `\|>` 与 `_` 占位符（脱糖、data-last、多 `_` → `SyntaxError`、λ 内 `_` 非法） | syntax §4.3/§4.4（A24/M4） | **通过** | P5.2 ✅ |
| 字符串插值 `${}` 与格式说明符（含非法说明符 → `ValueError`、类型不符 → `TypeError`） | syntax §2.8、§7；semantics §3.7 | **通过** | P5.2 ✅ |
| 字符串/数组 `for` 迭代快照、struct 键字节序 | semantics §4.5.4 | **通过** | P5.2 ✅ |
| A1 引用语义（原地修改 + 内置返回新值） | semantics §4.5.2/§4.5.11 | **通过** | P5.2 ✅ |
| A6 环安全（`==`；`<cycle>` 渲染文本不可断言） | semantics §4.5.9 | **通过**（文本见 §4） | P5.2 ✅ |
| `;;` dump（作用域链、内→外、slot 升序、遮蔽去重、通道=stdout） | semantics §3.6 | **部分**（执行不报错已覆盖；**文本通道不可端到端断言**，见 §4） | P5.2 ✅ / 文本待工具支持 |
| 数组：字面量、索引（含负索引）、越界、切片、元素赋值、快照迭代 | syntax §7；semantics §4.5.4 | **通过** | P5.2 ✅ / P5.3 ✅ |
| 内置函数 54 个（array/struct/string/math/转换/IO/断言，data-last） | interface-contract §10.7 | **通过**（53 个黑盒；`input` 由 Rust 单测，见 §2/§4） | P5.3 ✅ |
| 值显示形式（嵌套引号、struct 键字节序、`<cycle>` 环安全） | semantics §3.7/§4.5.9 | **部分**（struct/匿名/标量显示已测；`<cycle>` 文本见 §4） | P5.3 ✅ / 文本见 §4 |
| 相等语义（深结构相等、环安全、function 同一性） | semantics §4.5.9（A6） | **部分**（标量/混合比较、环安全、function 同一性已测；其余见 §4） | P5.2/P5.3 ✅ |
| 等价路径（`s.k≡s["k"]` 读/写/调用、复合赋值脱糖、管道 data-last 脱糖、块注释≡空格、`a--b`、短路） | semantics §3.7/§4.5.1/§4.5.2；syntax §2.3/§4.3/§4.4/A16/A22 | **通过**（两写法均有用例且结果一致；单路覆盖视为未覆盖） | P5.6 ✅（专节 §1.3） |
| 错误模型全量（12 类 + traceback 折叠 + `--json` 字段逐字符） | semantics §8；interface-contract §8.1 | **部分**（**11/12 类**黑盒负例；`IOError` 由 Rust 单测；traceback 折叠 / `--json` 逐字符由 Rust 单测 + CLI e2e 覆盖，非黑盒范畴 —— 见 §3/§4） | P5.4 ✅ |
| 可移植性（BOM、CRLF/LF/CR、非 UTF-8 → `SyntaxError`） | syntax §2.1、§6-B4/B7/B8 | 待实现 | P5.5 |
| 入口一致性（REPL / stdin / `-e` 豁免前导；伪路径） | syntax §6-B9 | 待实现 | P5.5 |
| 解析期上限（§3.8 解析嵌套深度 1000 / §3.9 AST 深度 10000） | syntax §3.8/§3.9；interface-contract §10.9 R-S1/R-S3 | **通过**（限内放行正例 + 超限 `SyntaxError` 负例双向；负例直跑 exit 2，**不 panic / 不 abort**） | P5.8 ✅ |

### 1.3 「等价路径」双路覆盖小节（P5.6，关闭接缝盲区）

> **由来**：verifier《P9-verification.md》rev.2 §9.4 建议项——本项目第 3 次同类盲区：规范声明「两种写法 / 两个入口等价」，但黑盒集只测了一条路径。
> **纪律**：凡 spec 出现「等价 / ≡ / 脱糖为 / 两写法」表述，**两条路径都必须有断言且结果一致**；单路覆盖视为未覆盖。
> **用例文件**：`tests/lfz/test_equivalence_paths.lfz`（41 `assert`）+ `tests/lfz/test_structs.lfz` 补强（+9）。

| # | 等价声明（spec 出处） | 路径 A | 路径 B | 用例文件 → 关键断言 | 状态 |
|---|---|---|---|---|---|
| E1 | `s.k ≡ s["k"]` 取函数值并调用（`self` 绑定）§3.7 L51 / §4.5.8 | `p.norm2()` / `cc.bump()` | `p["norm2"]()` / `cc["bump"]()` | `test_structs` → `struct_method_call_bracket` / `method_bracket_mutates_same_instance`；`test_equivalence_paths` → `equiv_method_two_call_forms_equal` / `equiv_self_mutation_*` | 通过 |
| E2 | struct 数据字段读 `.k` ≡ `["k"]` §3.7 / §4.5.8 | `v.x` | `v["x"]` | `test_equivalence_paths` → `equiv_struct_read_two_forms_equal` | 通过 |
| E3 | struct 数据字段写 `.k = v` ≡ `["k"] = v`（原地改容器）§4.5.2 | `rw.x = 10` | `rw["y"] = 20` | `test_structs` → `struct_dot_write_seen_via_bracket` / `struct_bracket_write_seen_via_dot`；`test_equivalence_paths` → `equiv_struct_write_two_forms_same_result` | 通过 |
| E4 | 缺失键读取 `.k` 与 `["k"]` **同报** `FieldError` §8.1 | `s.missing` | `s["missing"]` | `tests/fixtures/{field_dot_missing,field_bracket_missing}.lfz` | 通过 |
| E5 | 复合赋值 `a[i] += v` ≡ `a[i] = a[i] + v`（`s.k += v` 同理）§4.5.1 | `a1[0] += 10` / `f1.x += 6` | `a2[0] = a2[0] + 10` / `f2.x = f2.x + 6` | `test_equivalence_paths` → `equiv_compound_*` | 通过 |
| E6 | 管道脱糖：`L \|> F(...)`（无 `_`）⇒ data-last ⇒ `F(..., L)` §4.3/§4.4 | `xs \|> sum()` / `xs \|> map(f)` / `xs \|> take(2)` / `xs \|> slice(1,3)` / `xs \|> filter(f)` / `xs \|> reduce(f,0)` | `sum(xs)` / `map(f, xs)` / `take(2, xs)` / `slice(1,3, xs)` / `filter(f, xs)` / `reduce(f,0, xs)` | `test_equivalence_paths` → `equiv_pipe_*_data_last` | 通过 |
| E7 | 管道规则 1/2：`L \|> f(_)` ≡ `f(L)`；`L \|> f` ≡ `f(L)`（裸 RHS）§4.3 | `5 \|> inc1(_)` / `5 \|> inc1` / `xs \|> len` | `inc1(5)` / `len(xs)` | `test_equivalence_paths` → `equiv_pipe_placeholder_rhs` / `equiv_pipe_bare_rhs` / `equiv_pipe_len` | 通过 |
| E8 | （已闭合）块注释 ≡ 一个空格 §2.3 / A22 | `1/*c*/+2` / `1 +/*x*/2` | `1 + 2` | `test_equivalence_paths` → `equiv_block_comment_*` | 通过 |
| E9 | 一元负号：`a--b` ≡ `a - (-b)` A16 | `5--3` | `5 - (-3)` | `test_equivalence_paths` → `equiv_dashdash_minus_neg` | 通过 |
| E10 | 逻辑分组等价 + 短路（`false && RHS` / `true \|\| RHS` 不求 RHS）§4.1/§4.5.1 | `(a && b) && c` / `a && (b && c)`；`false && (1/0==0)` | `false && true \|\| true` 组 | `test_equivalence_paths` → `equiv_*_grouping` / `equiv_short_circuit_*` | 通过 |
| E11 | **非等价并置**：`/`（真除法，float）与 `div`（向下取整，int）**明确不同** §4.2 A3 | `7 / 2 == 3.5`、`type=="float"` | `div(7,2) == 3`、`type=="int"` | `test_division_modulo`（既有）+ `test_equivalence_paths` → `nonequiv_*`；**两者均有用例**，不混同 | 通过 |

> **未在 spec 找到「等价」表述 / 无法断言者**（诚实列出）：
> 1. **`&&`/`||` 与「括号写法」**：spec **未**声明二者为等价对象；仅声明短路（§4.2/§4.5.1）与结合性（§4.1）。本批补偿性断言「分组不改变结果 + 短路」，**不主张**其为规范意义下的等价声明。
> 2. **`string * int` 重复 vs `repeat(n, s)`**：spec 分别定义（§4.2 / §10.7），**未**声明二者等价；不作等价断言（各自已有用例：`test_arithmetic` / `test_builtins_string`）。
> 3. **`if` 表达式形态 vs 语句形态**：spec 分别定义（§3、§7），**未**声明等价；`test_if_else` 已覆盖两形态。
> 4. **`has(k,s)` ⇔ `del` 成功的不变量**：一侧为抛错（`FieldError`），黑盒无法在 catch 中判定；`has==true` 正向 + `del` 失败负例（`del_missing_data_field` / `del_method_field`）合并覆盖。
> 5. **入口一致性**（`.lfz` vs stdin/`-e` 前导豁免，B9）：属 P5.5，runner 暂无 stdin 约定，**待工具支持**（见 §4）。

---

## 2. 内置函数覆盖表（`interface-contract.md` §10.7，全表 **54** 个逐个）

> 契约：`interface-contract.md` **§10.7**（54 个，`data-last`、返回新值不改原容器 A1）、**§10.7「内置边界补钉」**、**§10.7「数值内置形参加宽」**；错误类见 `semantics.md` **§8.1**。
> 用例组文件：`tests/lfz/test_builtins_{array,higher_order,struct,string,math,convert,random,io}.lfz` —— 共 **8** 文件 / **263** 条 `assert`。
> 负例：`tests/cases.json` 本批新增 **23** 条 `expect.error` fixture；另复用 P5.1/P5.2 的 `div_zero`、`del_method_field`、`del_missing_data_field`。
> 状态口径：`通过` = 有自动发现正向断言 +（如适用）`expect.error` 负例判 PASS；`跳过` = 环境相关/未声明，在「说明」列注明。

### 2.1 核心 / 数组（14 个，`tests/lfz/test_builtins_array.lfz`）

| # | 内置 | 正常+边界断言 | 错误负例（fixture → 期望类） | 状态 | 说明 |
|---|---|---|---|---|---|
| 1 | `len` | 5 | — | 通过 | array 元素数 / struct 数据字段数 / string Unicode 标量数 |
| 2 | `range` | 4 | `range_capacity_overflow` → `OverflowError` | 通过 | `n<0` → 空数组；超大 `n`（容量超可分配上限）→ `OverflowError`（bug-20260927-04 回归，**不 panic**） |
| 3 | `push` | 3 | — | 通过 | **A1** `push_does_not_mutate` |
| 4 | `pop` | 4 | `pop_empty` → `IndexError` | 通过 | `pop([])` → `Index{idx:-1,len:0}`；**A1** |
| 5 | `removeAt` | 4 | `removeAt_out_of_range` / `removeAt_negative_out_of_range` → `IndexError` | 通过 | 支持负索引；**A1** |
| 6 | `insert` | 5 | `insert_negative_index` / `insert_index_too_large` → `IndexError` | 通过 | 合法域 `i∈[0,len]`，**不支持负索引**；**A1** |
| 7 | `swap` | 4 | `swap_out_of_range` → `IndexError` | 通过 | 支持负索引；**A1** |
| 8 | `slice` | 7 | — | 通过 | 下标夹取 `[0,len]`；`from>=to` → 空；**A1** |
| 9 | `min` | 5 | `min_empty` → `ValueError` | 通过 | 确定性全序（-Inf<有限<+Inf<NaN） |
| 10 | `max` | 5 | `max_empty` → `ValueError` | 通过 | 同上 |
| 11 | `sum` | 7 | `sum_overflow` → `OverflowError` | 通过 | 全 int→int；含 float→float；空→`int 0` |
| 12 | `sort` | 8 | `sort_mixed_types` → `TypeError` | 通过 | 升序新数组；NaN 排最后；**稳定性由 `sortBy` 举证** |
| 13 | `take` | 5 | — | 通过 | `n` 夹取 `[0,len]` |
| 14 | `drop` | 4 | — | 通过 | 去前 `n` 个 |

### 2.2 高阶（7 个，`tests/lfz/test_builtins_higher_order.lfz`）

| # | 内置 | 正常+边界断言 | 错误负例（fixture → 期望类） | 状态 | 说明 |
|---|---|---|---|---|---|
| 15 | `map` | 4 | — | 通过 | 逐元素；**A1** |
| 16 | `filter` | 5 | `filter_predicate_not_bool` → `TypeError` | 通过 | 谓词须返回 `bool`；**A1** |
| 17 | `reduce` | 5 | — | 通过 | **左折叠顺序**已用 `acc*10+x`（=123）钉死；空→`init` |
| 18 | `sortBy` | 4 | — | 通过 | **稳定性**：等键元素保持输入先后序；**A1** |
| 19 | `minBy` | 3 | `minBy_empty` → `ValueError` | 通过 | 以 `keyFn` 结果为准 |
| 20 | `maxBy` | 3 | `maxBy_empty` → `ValueError` | 通过 | 同上 |
| 21 | `each` | 4 | — | 通过 | 仅副作用；返回 `nil` |

### 2.3 struct / 字典（5 个，`tests/lfz/test_builtins_struct.lfz`）

| # | 内置 | 正常+边界断言 | 错误负例（fixture → 期望类） | 状态 | 说明 |
|---|---|---|---|---|---|
| 22 | `keys` | 5 | — | 通过 | **字节序升序**（`'A'<'a'<'z'`）；**A5** 不含方法字段 |
| 23 | `values` | 3 | — | 通过 | 与 `keys` 同序；**A5** |
| 24 | `entries` | 4 | — | 通过 | `[k,v]` 二元数组，按 `keys` 序；**A5** |
| 25 | `has` | 6 | — | 通过 | 仅数据字段；方法字段 → `false`（**A5**） |
| 26 | `del` | 5 | `del_method_field` / `del_missing_data_field` → `FieldError` | 通过 | 返回新 struct；**A5**：`del` 成功 ⟺ `has==true` |

### 2.4 字符串（8 个，`tests/lfz/test_builtins_string.lfz`）

| # | 内置 | 正常+边界断言 | 错误负例（fixture → 期望类） | 状态 | 说明 |
|---|---|---|---|---|---|
| 27 | `split` | 5 | — | 通过 | `sep` 空串 → 按字符切分 |
| 28 | `join` | 4 | `join_non_string_element` → `TypeError` | 通过 | 元素须为 string |
| 29 | `trim` | 4 | — | 通过 | 去首尾空白 |
| 30 | `upper` | 3 | — | 通过 | ASCII 大小写 |
| 31 | `lower` | 2 | — | 通过 | 同上 |
| 32 | `replace` | 4 | — | 通过 | 全部替换；返回新串（§4.5.11） |
| 33 | `repeat` | 4 | `repeat_capacity_overflow` → `OverflowError` | 通过 | `n<=0` → 空串；`n * len(s)` 字节超可分配上限 → `OverflowError`（bug-20260927-03 回归，**不 panic**） |
| 34 | `startsWith` | 5 | — | 通过 | 空前缀恒 `true` |

### 2.5 数学（7 个，`tests/lfz/test_builtins_math.lfz`）

| # | 内置 | 正常+边界断言 | 错误负例（fixture → 期望类） | 状态 | 说明 |
|---|---|---|---|---|---|
| 35 | `abs` | 7 | — | 通过 | **同型不加宽**：`type(abs(-3))=="int"`、`type(abs(-3.0))=="float"` |
| 36 | `floor` | 4 | `floor_nan` → `ValueError` | 通过 | `int` 实参加宽；返回 `int` |
| 37 | `ceil` | 4 | `ceil_inf` → `OverflowError` | 通过 | 同上 |
| 38 | `round` | 10 | — | 通过 | **四舍六入五成双**：`round(0.5)==0`、`round(2.5)==2`、`round(-2.5)==-2` |
| 39 | `sqrt` | 6 | — | 通过 | 负数 → `NaN`（`sqrt(-1)!=sqrt(-1)`）；返回 `float` |
| 40 | `pow` | 6 | — | 通过 | 溢出 → `±Inf`（`pow(10.0,400.0)==inf`、`pow(-10.0,401.0)==-inf`） |
| 41 | `div` | 6 | `div_zero`(P5.1) → `ZeroDivisionError`；`div_non_int` → `TypeError` | 通过 | **向下取整**（`div(-7,2)==-4`）；两参须 `int` |

### 2.6 随机（3 个，`tests/lfz/test_builtins_random.lfz`）

| # | 内置 | 正常+边界断言 | 错误负例（fixture → 期望类） | 状态 | 说明 |
|---|---|---|---|---|---|
| 42 | `seed` | 5 | — | 通过 | `seed(42)` 两次得到**同一序列**（3 次 `rand` 比对）；返回 `nil` |
| 43 | `rand` | 2 | — | 通过 | 落在 `[0.0,1.0)`（20 次循环断言）；返回 `float` |
| 44 | `randInt` | 3 | `randInt_bad_range` → `ValueError` | 通过 | 落在 `[lo,hi)`（50 次循环断言）；同种子可复现 |

### 2.7 转换（4 个，`tests/lfz/test_builtins_convert.lfz`）

| # | 内置 | 正常+边界断言 | 错误负例（fixture → 期望类） | 状态 | 说明 |
|---|---|---|---|---|---|
| 45 | `str` | 14 | — | 通过 | 显示形式（§3.7）：`nan`/`inf`/`-inf`/数组/struct |
| 46 | `int` | 8 | `int_nan`→`ValueError`；`int_inf`→`OverflowError`；`int_bad_string`→`ValueError` | 通过 | float **向零截断**；`string`/`bool`→`int` |
| 47 | `float` | 9 | `float_bad_string` → `ValueError` | 通过 | 支持 `"inf"`/`"-inf"`/`"nan"` |
| 48 | `type` | 8 | — | 通过 | 8 种类型名（int/float/string/bool/nil/array/struct/function） |

### 2.8 IO / 断言（5 个，`tests/lfz/test_builtins_io.lfz`）+ `input`

| # | 内置 | 正常+边界断言 | 错误负例（fixture → 期望类） | 状态 | 说明 |
|---|---|---|---|---|---|
| 49 | `print` | 4 | — | 通过（**文本未断言**，见 §4） | 仅断言返回 `nil`；stdout 文本不可捕获 |
| 50 | `eprint` | 2 | — | 通过（**文本未断言**，见 §4） | 同上（stderr） |
| 51 | `check` | 4 | — | 通过 | **失败非致命**：`check(false)==false` 后程序继续（A4） |
| 52 | `assert` | 2 | `fail_raises` → `AssertionError`（`assert` 失败同为 `AssertionError`） | 通过 | 成功返回 `nil`；失败→`AssertionError`（致命） |
| 53 | `fail` | 0 | `fail_raises` → `AssertionError` | 通过 | 纯负例（恒抛 `AssertionError`） |
| 54 | `input` | 0 | — | **跳过（环境相关）** | runner 不提供 stdin（可能 EOF/**阻塞**），不稳定；**由 Rust 单测覆盖**：`src/builtins.rs::tests::input_reads_line_crlf_and_eof`（EOF→`IOError`）。见 §4 |

> **54 个内置覆盖结论**：**53** 个由 LFZ 黑盒测试集（正向断言 + `expect.error` 负例）逐项覆盖；`input` 因环境依赖按任务授权**跳过并注明由 Rust 单测覆盖**（§4）。
> **关键不变量覆盖**：A1「返回新值不改原容器」在 `push/pop/removeAt/insert/swap/slice/sort/map/filter/del` 均有 `*_does_not_mutate` 断言；A5 数据面在 `keys/values/entries/has/len/del` 均断言排除方法字段。`data-last` 经 P5.2 `test_pipe.lfz` 的 `xs |> map/filter/reduce/sum/take/slice` 组合验证。

---

## 3. 错误类覆盖表（`interface-contract.md` §8.1，12 个具体类 + 基类，逐个）

> 权威来源：错误类触发条件与消息由 `semantics.md` §8.1 规范性给出；本表为**黑盒触发证据**对照。
> 断言口径：错误用例**只断言错误类**（§8.1 的 12 类名之一），**不逐字断言中文消息 / 行号 / 列号**（理由见 §4）。**V2（2026-12-07）起**：关键负例（12 条）另用 `expect.msg_contains` 做**稳定消息子串**核对，仍不逐字、不绑行列。
> 计数：`tests/cases.json` 中 `expect.error` 逐类出现次数，合计 **62**。

| # | 错误类（`--json` / `class_name()`） | 阶段 | 触发用例（fixture → manifest 名） | 数量 | 状态 |
|---|---|---|---|---|---|
| 1 | `CosmosAnswerError` | 加载 | `missing_preamble`(preamble_missing_first_line) / `preamble_trailing_space` / `preamble_trailing_tab` / `preamble_no_newline`(preamble_no_newline_eof) / `empty`(preamble_empty_file) | 5 | **通过** |
| 2 | `SyntaxError` | 加载/解析 | `single_semi` / `hash_mid_program` / `placeholder_binding` / `break_outside_loop` / `syntax_illegal_char` / `syntax_unclosed_paren` / `int_literal_overflow` / `pipe_multiple_placeholders` / `pipe_underscore_in_lambda` / `continue_outside_loop` / `return_outside_fn` / `parse_nesting_overflow`(parse_nesting_1001_is_nesting_too_deep) / `ast_depth_overflow`(ast_depth_10000_terms_is_expr_too_deep) | 13 | **通过** |
| 3 | `NameError` | 运行 | `name_error`(undefined_name) | 1 | **通过** |
| 4 | `TypeError` | 运行 | `let_rebind` / `let_compound_rebind` / `type_error_add` / `if_condition_not_bool` / `for_over_string` / `pipe_rhs_not_function` / `interp_format_type_mismatch` / `filter_predicate_not_bool` / `join_non_string_element` / `sort_mixed_types` / `div_non_int` | 11 | **通过** |
| 5 | `IndexError` | 运行 | `pop_empty` / `removeAt_out_of_range` / `removeAt_negative_out_of_range` / `insert_negative_index` / `insert_index_too_large` / `swap_out_of_range` | 6 | **通过** |
| 6 | `FieldError` | 运行 | `del_method_field` / `del_missing_data_field` / `field_dot_missing`(field_dot_read_missing_field_error) / `field_bracket_missing`(field_bracket_read_missing_field_error) | 4 | **通过** |
| 7 | `ZeroDivisionError` | 运行 | `zero_division` / `mod_zero` / `div_zero` | 3 | **通过** |
| 8 | `OverflowError` | 运行 | `overflow_add` / `abs_i64_min` / `int_inf` / `sum_overflow` / `ceil_inf` / `repeat_capacity_overflow` / `range_capacity_overflow` | 7 | **通过** |
| 9 | `ValueError` | 运行 | `interp_bad_format` / `min_empty` / `max_empty` / `minBy_empty` / `maxBy_empty` / `int_nan` / `int_bad_string` / `float_bad_string` / `randInt_bad_range` / `floor_nan` | 10 | **通过** |
| 10 | `IOError` | 运行 | —（黑盒**跳过**） | 0 | **跳过（环境相关）**：runner 不提供 stdin；`input()` 可能 EOF 或**阻塞**，不可复现。**由 Rust 单测覆盖**：`src/builtins.rs::tests::input_reads_line_crlf_and_eof`（EOF→`IOError`）+ `src/error.rs::tests::class_name_all_twelve_match_spec_exactly`。见 §4 |
| 11 | `AssertionError` | 运行 | `fail_raises`(builtin_fail_assertion_error) | 1 | **通过**（`fail(msg)`；`assert(false)` 同类） |
| 12 | `RecursionError` | 运行 | `deep_recursion`(deep_recursion_exceeds_limit) | 1 | **通过** |
| — | `LfzError`（基类） | — | —（基类**不直接抛出**，spec §8.1） | — | **不适用** |
| | | | | **合计 62** | **11/12 类黑盒覆盖 + 1 类（`IOError`）由 Rust 单测** |

> `check(false)` **不产生**任何 `LfzError`（非致命，A4）→ 不属于本表，其行为在 §1.1 / §2.8 以「返回值 + 不中断」断言。

---

## 4. 不可断言项清单（为什么测不到 + 由谁覆盖）

runner 契约（`runner-contract.md` §6 / §9.3）规定：非 `--json` 模式下解释器内建 `print` / `;;`（含 `check` 警告）写 **stdout/stderr**，runner **不对程序 stdout 做捕获与比对**（报告本身也写 stdout）；`--json` 模式下程序输出重定向到 stderr，但 JSON 仅含 verdict / 错误字段，**不含程序输出文本**。故以下项**无法在黑盒 LFZ `assert` 中逐字判定**，采用「诚实标注 + 保底不报错 + 注明替代覆盖者」策略：

> **V2 更新（2026-12-07，契约 v1.4 §16）**：本段描述的是 v1 runner。V2 runner 已支持 `expect.stdout`（仅 `print`）与 `expect.stderr`（子进程真 stderr）逐字节比对，以及 `expect.msg_contains`（错误 `message` 子串）。下表 #1 / #3 / #6 已按此部分升级，其余项（`<cycle>` 字面量、行号/列号、`input`、traceback 折叠）仍为不可断言。


| # | 不可断言项 | 为什么测不到 | 由谁覆盖（替代证据） | spec 依据 |
|---|---|---|---|---|
| 1 | `;;` dump 的**输出文本**（`<name> ： <value>` 行、内→外顺序、遮蔽去重） | `;;` 写程序 stdout；runner 不捕获程序 stdout；`--json` 下亦**不**重定向（契约 §9.3 仅覆盖 `print`/`input` 提示） | ① 黑盒保底：`tests/lfz/test_dump.lfz` 执行到 `;;` **不报错**（7 条断言均 PASS）；② Rust 单测覆盖 dump 渲染逻辑；③ 带外证据：人工 `cargo run -- run` 观察 | semantics.md §3.6 |
| 2 | 自引用容器的 **`<cycle>` 渲染字面量** | 同上（写 stdout）；渲染文本非 `assert` 可直接比对的返回值 | ① 黑盒：`test_cycle_safety.lfz` 断言 `==` 环等价 + `str(cycle)` 不抛错；② Rust 单测覆盖显示渲染 | semantics.md §3.7 / §4.5.9 |
| 3 | 所有错误用例的**中文消息文本** | 消息措辞的稳定性无契约保证；黑盒无「读取错误消息」通道 | ① 黑盒：只断言**错误类**（§8.1 的 12 类名之一）；**V2（2026-12-07）起关键负例（12 条）已用 `expect.msg_contains` 做稳定子串核对**（不逐字、不绑行列，见顶部 V2.1）；② Rust 单测逐条断言消息（`src/error.rs::tests`） | interface-contract.md §8.1 |
| 4 | 错误的**行号 / 列号**（span） | LFZ 程序内无「反射自身 span」能力；runner 报告中的位置仅供人工定位 | Rust 单测（`src/error.rs` span 断言）+ CLI e2e（`tests/cli.rs` 断言报告位置） | semantics.md §8.2 / §8.4 |
| 5 | `input()` 的端到端行为 | runner 不提供 stdin 约定；`input()` 可能 EOF 或**阻塞**（结果不可复现） | **跳过自动发现用例**；Rust 单测：`src/builtins.rs::tests::input_reads_line_crlf_and_eof`（CRLF 去尾 + EOF→`IOError`） | interface-contract §10.7 `input`；semantics §8.1 `IOError` |
| 6 | 程序 **stdout 捕获 / 逐字比对**（`print` / `eprint` / `check` 警告文本） | runner 契约 §6：程序输出不捕获（`--json` 下重定向到 stderr，但 JSON 不含程序输出文本） | ① 黑盒：仅断言返回值（`nil`/`bool`）与「执行不报错」；② CLI e2e：`tests/cli.rs::json_run_print_*` 断言重定向行为 | semantics.md §4.5.10；interface-contract §10.7 |
| 7 | 内置名作为**一等值**传递（`type(type)` / `map(type, xs)`） | spec §10.7 仅给出调用签名，未声明内置名可作实参（示例均传 lambda）；实现将其作为「仅调用名」 | 不作断言；黑盒仅断言 `type(<lambda>)=="function"` | interface-contract.md §10.7 |
| 8 | `traceback` **折叠**与 `--json` 字段**逐字符** | 属 runner / CLI 输出契约，非 LFZ 程序内可观察量 | Rust 单测（`src/error.rs`、`src/json.rs`）+ CLI e2e（`tests/cli.rs::json_*`、`tests/test_runner.rs::json_*`） | semantics §8.3/§8.4；interface-contract §10.6 |

> 若后续需要端到端断言第 1/2/6 项，须由 tooling-dev 在 runner 侧提供「捕获 / 断言程序 stdout」能力；当前不扩权，故按上表标注。

---

## 5. 负例清单（`tests/cases.json`，共 **62** 条 `expect.error` + 1 条正向豁免）

### 5.1 P5.1（21 条）

| # | fixture 路径 | manifest 名 | 期望错误类 | 覆盖特性 |
|---|---|---|---|---|
| 1 | `fixtures/missing_preamble.lfz` | `preamble_missing_first_line` | `CosmosAnswerError` | `#42` 缺失 |
| 2 | `fixtures/preamble_trailing_space.lfz` | `preamble_trailing_space` | `CosmosAnswerError` | `#42 ` 尾随空格 |
| 3 | `fixtures/preamble_trailing_tab.lfz` | `preamble_trailing_tab` | `CosmosAnswerError` | `#42\t` 尾随 Tab |
| 4 | `fixtures/preamble_no_newline.lfz` | `preamble_no_newline_eof` | `CosmosAnswerError` | `#42` 无行终止符（EOF） |
| 5 | `fixtures/empty.lfz` | `preamble_empty_file` | `CosmosAnswerError` | 空 `.lfz` 文件 |
| 6 | `fixtures/single_semi.lfz` | `syntax_single_semicolon` | `SyntaxError` | 单个 `;` |
| 7 | `fixtures/hash_mid_program.lfz` | `syntax_hash_mid_program` | `SyntaxError` | 程序中部 `#` |
| 8 | `fixtures/placeholder_binding.lfz` | `syntax_placeholder_in_binding` | `SyntaxError` | `_` 出现在绑定位 |
| 9 | `fixtures/break_outside_loop.lfz` | `syntax_break_outside_loop` | `SyntaxError` | 循环外 `break` |
| 10 | `fixtures/syntax_illegal_char.lfz` | `syntax_illegal_character` | `SyntaxError` | 非法字符 `$` |
| 11 | `fixtures/syntax_unclosed_paren.lfz` | `syntax_unclosed_paren` | `SyntaxError` | 未闭合括号 |
| 12 | `fixtures/int_literal_overflow.lfz` | `int_literal_exceeds_i64` | `SyntaxError` | `9223372036854775808` |
| 13 | `fixtures/let_rebind.lfz` | `let_rebind_is_type_error` | `TypeError` | `let` 重绑定 |
| 14 | `fixtures/let_compound_rebind.lfz` | `let_compound_rebind_is_type_error` | `TypeError` | `let` 复合赋值 |
| 15 | `fixtures/type_error_add.lfz` | `operator_type_mismatch` | `TypeError` | `int + string` |
| 16 | `fixtures/name_error.lfz` | `undefined_name` | `NameError` | 未定义名字 |
| 17 | `fixtures/zero_division.lfz` | `divide_by_zero` | `ZeroDivisionError` | `1 / 0` |
| 18 | `fixtures/mod_zero.lfz` | `modulo_by_zero` | `ZeroDivisionError` | `1 % 0` |
| 19 | `fixtures/div_zero.lfz` | `builtin_div_by_zero` | `ZeroDivisionError` | `div(1, 0)` |
| 20 | `fixtures/overflow_add.lfz` | `int_overflow_add` | `OverflowError` | `i64::MAX + 1` |
| 21 | `fixtures/abs_i64_min.lfz` | `abs_i64_min_overflow` | `OverflowError` | `abs(i64::MIN)` |

### 5.2 P5.2（12 条）

| # | fixture 路径 | manifest 名 | 期望错误类 | 覆盖特性 |
|---|---|---|---|---|
| 22 | `fixtures/if_condition_not_bool.lfz` | `if_condition_not_bool` | `TypeError` | 条件非 bool（无 truthiness） |
| 23 | `fixtures/for_over_string.lfz` | `for_over_string_not_iterable` | `TypeError` | 可迭代仅 array/struct |
| 24 | `fixtures/del_method_field.lfz` | `del_method_field_is_field_error` | `FieldError` | `del` 方法字段（A5 数据面） |
| 25 | `fixtures/del_missing_data_field.lfz` | `del_missing_data_field` | `FieldError` | `del` 缺失数据字段 |
| 26 | `fixtures/pipe_rhs_not_function.lfz` | `pipe_rhs_not_function` | `TypeError` | 管道右侧非函数 |
| 27 | `fixtures/interp_format_type_mismatch.lfz` | `interp_format_type_mismatch` | `TypeError` | 说明符与值类型不符 |
| 28 | `fixtures/interp_bad_format.lfz` | `interp_bad_format_specifier` | `ValueError` | 非法格式说明符 |
| 29 | `fixtures/pipe_multiple_placeholders.lfz` | `pipe_multiple_placeholders` | `SyntaxError` | 管道 ≥2 个 `_` |
| 30 | `fixtures/pipe_underscore_in_lambda.lfz` | `pipe_underscore_in_lambda` | `SyntaxError` | `_` 穿 λ 体（M4） |
| 31 | `fixtures/continue_outside_loop.lfz` | `syntax_continue_outside_loop` | `SyntaxError` | 循环外 `continue` |
| 32 | `fixtures/return_outside_fn.lfz` | `syntax_return_outside_function` | `SyntaxError` | 函数外 `return` |
| 33 | `fixtures/deep_recursion.lfz` | `deep_recursion_exceeds_limit` | `RecursionError` | 深递归 > 10000 帧 |

### 5.3 P5.3（23 条；内置函数边界/错误）

| # | fixture 路径 | manifest 名 | 期望错误类 | 覆盖特性 |
|---|---|---|---|---|
| 34 | `fixtures/pop_empty.lfz` | `builtin_pop_empty_index_error` | `IndexError` | `pop([])` |
| 35 | `fixtures/removeAt_out_of_range.lfz` | `builtin_removeAt_out_of_range` | `IndexError` | `removeAt(5,[1,2,3])` |
| 36 | `fixtures/removeAt_negative_out_of_range.lfz` | `builtin_removeAt_negative_out_of_range` | `IndexError` | `removeAt(-9,…)` |
| 37 | `fixtures/insert_negative_index.lfz` | `builtin_insert_negative_index` | `IndexError` | `insert` 不支持负索引 |
| 38 | `fixtures/insert_index_too_large.lfz` | `builtin_insert_index_too_large` | `IndexError` | `insert(9,…)` 超 `len` |
| 39 | `fixtures/swap_out_of_range.lfz` | `builtin_swap_out_of_range` | `IndexError` | `swap(0,9,…)` |
| 40 | `fixtures/min_empty.lfz` | `builtin_min_empty_value_error` | `ValueError` | `min([])` |
| 41 | `fixtures/max_empty.lfz` | `builtin_max_empty_value_error` | `ValueError` | `max([])` |
| 42 | `fixtures/minBy_empty.lfz` | `builtin_minBy_empty_value_error` | `ValueError` | `minBy(_,[])` |
| 43 | `fixtures/maxBy_empty.lfz` | `builtin_maxBy_empty_value_error` | `ValueError` | `maxBy(_,[])` |
| 44 | `fixtures/filter_predicate_not_bool.lfz` | `builtin_filter_predicate_not_bool` | `TypeError` | `filter` 谓词非 `bool` |
| 45 | `fixtures/join_non_string_element.lfz` | `builtin_join_non_string_element` | `TypeError` | `join` 元素非 string |
| 46 | `fixtures/int_nan.lfz` | `builtin_int_nan_value_error` | `ValueError` | `int(NaN)` |
| 47 | `fixtures/int_inf.lfz` | `builtin_int_inf_overflow_error` | `OverflowError` | `int(±Inf)` |
| 48 | `fixtures/int_bad_string.lfz` | `builtin_int_bad_string` | `ValueError` | `int("abc")` |
| 49 | `fixtures/float_bad_string.lfz` | `builtin_float_bad_string` | `ValueError` | `float("notanumber")` |
| 50 | `fixtures/randInt_bad_range.lfz` | `builtin_randInt_bad_range` | `ValueError` | `randInt(5,5)`（`lo>=hi`） |
| 51 | `fixtures/fail_raises.lfz` | `builtin_fail_assertion_error` | `AssertionError` | `fail(msg)` |
| 52 | `fixtures/sort_mixed_types.lfz` | `builtin_sort_mixed_types` | `TypeError` | `sort([1,"a"])` |
| 53 | `fixtures/sum_overflow.lfz` | `builtin_sum_overflow` | `OverflowError` | `sum([i64::MAX,1])` |
| 54 | `fixtures/floor_nan.lfz` | `builtin_floor_nan_value_error` | `ValueError` | `floor(NaN)` |
| 55 | `fixtures/ceil_inf.lfz` | `builtin_ceil_inf_overflow_error` | `OverflowError` | `ceil(±Inf)` |
| 56 | `fixtures/div_non_int.lfz` | `builtin_div_non_int_type_error` | `TypeError` | `div(1.0,2)` 非 `int` |

### 5.4 P5.6 等价路径补测（2 条；两取法等价报错）

| # | fixture 路径 | manifest 名 | 期望错误类 | 覆盖特性 |
|---|---|---|---|---|
| 57 | `fixtures/field_dot_missing.lfz` | `field_dot_read_missing_field_error` | `FieldError` | 缺失键读取（`.字段` 路径） |
| 58 | `fixtures/field_bracket_missing.lfz` | `field_bracket_read_missing_field_error` | `FieldError` | 缺失键读取（`["键"]` 路径，与 .字段 等价报错） |

### 5.5 P5.7 容量溢出回归（2 条；bug-20260927-03 / bug-20260927-04）

| # | fixture 路径 | manifest 名 | 期望错误类 | 覆盖特性 |
|---|---|---|---|---|
| 59 | `fixtures/repeat_capacity_overflow.lfz` | `builtin_repeat_capacity_overflow` | `OverflowError` | `repeat(4611686018427387904, "ab")`：`n * len(s)` 字节超可分配上限 → `OverflowError`（原 Rust panic / exit 101 → 现 exit 2，不崩溃） |
| 60 | `fixtures/range_capacity_overflow.lfz` | `builtin_range_capacity_overflow` | `OverflowError` | `range(4611686018427387904)`：元素数超可分配上限 → `OverflowError`（原 Rust panic / exit 101 → 现 exit 2，不崩溃） |

### 5.6 P5.8 解析期上限回归（2 条；`syntax.md` §3.8 / §3.9）

| # | fixture 路径 | manifest 名 | 期望错误类 | 覆盖特性 |
|---|---|---|---|---|
| 61 | `fixtures/parse_nesting_overflow.lfz` | `parse_nesting_1001_is_nesting_too_deep` | `SyntaxError` | §3.8：`(`×1001（解析嵌套深度 1001 > `PARSE_DEPTH_LIMIT` 1000）→ `SyntaxError: 嵌套深度超限（超过 1000 层）`（直跑 exit 2，**不 abort**） |
| 62 | `fixtures/ast_depth_overflow.lfz` | `ast_depth_10000_terms_is_expr_too_deep` | `SyntaxError` | §3.9：`1+1+…` 10000 项（AST 深度 10001 > `AST_DEPTH_LIMIT` 10000）→ `SyntaxError: 表达式嵌套过深（超过 10000 层）`（旧崩溃点 100000 项现亦 exit 2，**不再进程 abort**） |

> 另有 `fixtures/plain_ok.txt` → `non_lfz_file_no_preamble_required`（**无** `expect`，正向豁免，判正常 PASS）。

---

## 6. 正向用例清单

### 6.1 P5.1 正向（7 文件 / 114 条 `assert`）

| 文件 | 断言数 | 覆盖特性 |
|---|---|---|
| `tests/lfz/test_literals.lfz` | 40 | int/float/string(+转义)/bool/nil 字面量 |
| `tests/lfz/test_let_var.lfz` | 12 | `let`/`var`/复合赋值 |
| `tests/lfz/test_arithmetic.lfz` | 24 | `+ - *`、比较、逻辑（短路）、一元 `-` |
| `tests/lfz/test_precedence.lfz` | 11 | 优先级与结合性 |
| `tests/lfz/test_division_modulo.lfz` | 14 | `/`（float）、`div`（向下取整）、`%`（符号随除数） |
| `tests/lfz/test_int_min.lfz` | 8 | `i64::MIN`/`MAX` 边界 |
| `tests/lfz/test_preamble.lfz` | 5 | `#42` 前导 |

### 6.2 P5.2 正向（10 文件 / 179 条 `assert`）

| 文件 | 断言数 | 覆盖特性 |
|---|---|---|
| `tests/lfz/test_if_else.lfz` | 11 | `if` / `else`（语句 + 表达式 + 嵌套） |
| `tests/lfz/test_loops.lfz` | 16 | `while` / `for` / `break` / `continue` / 快照 / struct 键序 |
| `tests/lfz/test_functions.lfz` | 26 | `fn` / 递归 / 函数字面量 / 高阶 / 同一性 |
| `tests/lfz/test_closures.lfz` | 14 | 闭包 cell 捕获（A2） |
| `tests/lfz/test_structs.lfz` | 36 | struct / 字段 / 方法 vs 数据面（A5）/ `del` / **`.k≡["k"]` 读·写·调用双路** |
| `tests/lfz/test_pipe.lfz` | 15 | 管道 `\|>` / `_` / 链式 |
| `tests/lfz/test_interpolation.lfz` | 16 | 富字符串插值 / `format_spec` / `\$` |
| `tests/lfz/test_dump.lfz` | 7 | `;;` dump（保底不报错） |
| `tests/lfz/test_reference_semantics.lfz` | 29 | A1 引用语义 |
| `tests/lfz/test_cycle_safety.lfz` | 9 | A6 环安全 |

### 6.3 P5.3 正向（8 文件 / 263 条 `assert`，内置函数全表）

| 文件 | 断言数 | 覆盖内置 |
|---|---|---|
| `tests/lfz/test_builtins_array.lfz` | 70 | `len` `range` `push` `pop` `removeAt` `insert` `swap` `slice` `min` `max` `sum` `sort` `take` `drop` |
| `tests/lfz/test_builtins_higher_order.lfz` | 28 | `map` `filter` `reduce` `sortBy` `minBy` `maxBy` `each` |
| `tests/lfz/test_builtins_struct.lfz` | 26 | `keys` `values` `entries` `has` `del`（A5 数据面） |
| `tests/lfz/test_builtins_string.lfz` | 33 | `split` `join` `trim` `upper` `lower` `replace` `repeat` `startsWith` |
| `tests/lfz/test_builtins_math.lfz` | 43 | `abs` `floor` `ceil` `round` `sqrt` `pow` `div` |
| `tests/lfz/test_builtins_convert.lfz` | 39 | `str` `int` `float` `type` |
| `tests/lfz/test_builtins_random.lfz` | 10 | `seed` `rand` `randInt` |
| `tests/lfz/test_builtins_io.lfz` | 14 | `print` `eprint` `check` `assert`（`fail` 为负例） |

### 6.4 P5.6 正向（1 文件 / 41 条 `assert`，等价路径双路补测）

| 文件 | 断言数 | 覆盖等价性 |
|---|---|---|
| `tests/lfz/test_equivalence_paths.lfz` | 41 | `s.k≡s["k"]`（读/写/调用/改 self）、复合赋值脱糖、管道 data-last 脱糖、块注释≡空格、`a--b`、逻辑分组+短路、`/` vs `div` 非等价并置 |

### 6.5 P5.8 正向（1 文件 / 2 条 `assert`，解析期上限「限内放行」边界）

| 文件 | 断言数 | 覆盖特性 |
|---|---|---|
| `tests/lfz/test_parse_limits.lfz` | 2 | §3.8 `(`×1000（嵌套深度恰 1000）合法；§3.9 `1+1+…` 9999 项（AST 深度恰 10000）合法 |

> 正向合计：**27 文件 / 599 条 `assert`**（114 + 179 + 263 + 41 + 2）。

---

## 7. 已知偏差（缺陷单）

| 缺陷单 | 现象 | spec 依据 | 影响用例 | 状态 |
|---|---|---|---|---|
| **bug-20260927-01** | 经方括号取得的方法值**再调用时不绑定 `self`**：`p["norm2"]()` → `NameError: 未定义的名字 'self'`（`.字段()` 调用点则绑定正常） | semantics.md §3.7「`s.k ≡ s["k"]` 仍能取到该函数值并**调用（`self` 绑定）**」；§4.5.8「方法…访问时绑定 `self`」；ADR D-015 A5（DECISIONS.md） | `test_structs.lfz` 中「方括号调用方法」未断言（仅断言 `type(p["norm2"]) == "function"` 可取到函数值）；已提交 team-lead | ✅ **已修复**（commit `6aabdf5`，由 runtime-dev）→ **本批补端到端用例**：`struct_method_call_bracket` / `method_bracket_mutates_same_instance`（`test_structs.lfz`）+ `equiv_method_two_call_forms_equal` / `equiv_self_mutation_*`（`test_equivalence_paths.lfz`）；verifier P9 rev.2 §9.1 复验已闭合 |
| **bug-20260927-03** | `repeat(n, s)` 超大 `n`（`n * len(s)` 字节超可分配上限）→ **Rust panic（进程崩溃 / exit 101）** | interface-contract §10.7 `repeat`（溢出 → `OverflowError`）+ §10.8（`OverflowMsg::Capacity`，消息 `容量溢出：所需容量超出可分配上限`）；ADR [2026-09-27 21:10] | 无（原 85 黑盒未覆盖该入参）→ 本批新增 | ✅ **已修复**（runtime-dev，`OverflowMsg::Capacity`）→ **P5.7 补负例**：`builtin_repeat_capacity_overflow` PASS（直跑 exit 2，非 101） |
| **bug-20260927-04** | `range(n)` 超大 `n` → **Rust panic（进程崩溃 / exit 101）** | interface-contract §10.7 `range`（容量 → `OverflowError`）+ §10.8；ADR [2026-09-27 21:10]（规范原静默，已裁定统一为 `OverflowError`） | 无（原 85 黑盒未覆盖该入参）→ 本批新增 | ✅ **已修复**（runtime-dev）→ **P5.7 补负例**：`builtin_range_capacity_overflow` PASS（直跑 exit 2，非 101） |

---

## 8. 运行证据（P5.4 定稿 + P5.6 等价路径补测 + P5.7 容量溢出回归 + P5.8 解析期上限回归）

```
$ cargo run --quiet -- test
PASS  abs_i64_min_overflow
PASS  ast_depth_10000_terms_is_expr_too_deep
PASS  syntax_break_outside_loop
...
PASS  parse_nesting_1001_is_nesting_too_deep
PASS  builtin_range_capacity_overflow
...
PASS  builtin_repeat_capacity_overflow
...
PASS  tests/lfz/test_equivalence_paths.lfz
PASS  tests/lfz/test_parse_limits.lfz
PASS  tests/lfz/test_structs.lfz

汇总：共 90 个用例，通过 90，失败 0，错误 0
$ echo $LASTEXITCODE
0
```

- **用例总数：90** = 正向自动发现 **27**（P5.1 的 7 + P5.2 的 10 + P5.3 的 8 + P5.6 的 1 + **P5.8 的 1**）+ 清单（负例 **62** + 非 `.lfz` 正向豁免 1）。
- 正向断言总数：**599**（114 + 179 + 263 + 41 + **2**）。
- 退出码 **0**（全绿）；`test --json` 末行 → `{"ok":true,"total":90,"passed":90,"failed":0,"errored":0,...}`。
- 构建：`cargo build` → **0 warning / 0 error**。
- 回归：`cargo test` → **482 passed / 0 failed / 0 ignored**（lib 379 + main 48 + cli 28 + test_runner 12 + unit 15；含 §3.8/§3.9 单测，`src/**` 变更后的实测）。
- **新增两条容量溢出负例直跑证据**（runner 只断言错误类，退出码以直跑 `lfz run <fixture>` 取证）：
  - `repeat(4611686018427387904, "ab")` → `OverflowError: 容量溢出：所需容量超出可分配上限`，`$LASTEXITCODE = 2`；
  - `range(4611686018427387904)` → `OverflowError: 容量溢出：所需容量超出可分配上限`，`$LASTEXITCODE = 2`。
- **新增两条解析期上限负例 + 一条正例直跑证据**（P5.8；runner 只断言错误类，退出码/消息以直跑取证）：
  - `(`×1001（`fixtures/parse_nesting_overflow.lfz`）→ `SyntaxError: 嵌套深度超限（超过 1000 层）`，`$LASTEXITCODE = 2`；
  - `1+1+…` 10000 项（`fixtures/ast_depth_overflow.lfz`）→ `SyntaxError: 表达式嵌套过深（超过 10000 层）`，`$LASTEXITCODE = 2`（旧崩溃点 100000 项现亦 exit 2，不再进程 abort）；
  - `tests/lfz/test_parse_limits.lfz`（`(`×1000 / `1+1+…` 9999 项）→ `$LASTEXITCODE = 0`、stderr 空。

---

## 9. 后续批次待覆盖特性（P5.5+）

| 特性域 | spec 依据 | 状态 | 计划批次 |
|---|---|---|---|
| 可移植性（BOM、CRLF/LF/CR、非 UTF-8 → `SyntaxError`） | syntax §2.1、§6-B4/B7/B8 | 待实现 | P5.5 |
| 入口一致性（REPL / stdin / `-e` 豁免前导；伪路径） | syntax §6-B9 | 待实现 | P5.5 |
| `;;` / `print` 输出文本、错误消息文本、span 的端到端断言 | semantics §3.6/§3.7/§8.2 | 待工具支持（见 §4） | 待 tooling-dev 扩权 |

## 10. T11-13 v1.1 增量覆盖（2026-10-24，当前结果）

本节为最新增量口径；前文 P5.8 的 90/90 是历史基线。当前全量 **130/130 PASS** = 自动发现正例 **31** + 错误负例 **98** + 非 .lfz 正例 **1**；正例共 **662 assert**。本批新增 **4** 个正例文件 / **63 assert** / **36** 个负例，既有用例保留。

| 特性 | 用例组文件 | 正常用例数 | 边界用例数 | 错误用例数 | 状态 | 证据（运行命令与结果摘要） |
|---|---|---:|---:|---:|---|---|
| range(lo,hi)，兼容一参 | lfz/test_v11_range.lfz | 3 | 6 | 5 | 通过 | release test --json：130/130 |
| 字符串五内置 | lfz/test_v11_string.lfz（前19条） | 8 | 11 | 9 | 通过 | Unicode 标量、半开区间、夹取、重复截断、空 fill |
| contains/string 索引既有契约 | lfz/test_v11_string.lfz（后5条） | 3 | 2 | 3 | 通过 | 深数组相等；string 容器拒绝；索引读写拒绝 |
| ord/chr | lfz/test_v11_unicode_math.lfz（前9条） | 5 | 4 | 9 | 通过 | 代理区两端拒绝；最大码点；组合字符双标量拒绝 |
| sin/cos/log/exp | lfz/test_v11_unicode_math.lfz（后15条） | 7 | 8 | 4 | 通过 | int 加宽、float 类型、容差、NaN/Inf；log(0)无错误 |
| 文件 IO | lfz/test_v11_io.lfz | 4 | 2 | 6 | 通过 | UTF8 中文/emoji、追加、覆盖截断空串、类型/缺父目录 |

负例路径为 fixtures/v11_*.lfz，由 cases.json 声明错误类别。正常/边界计数是独立 assert 分类，不代表 runner 用例数。IO 输出限 Temp/v11_io_roundtrip.txt；每轮先覆盖，因此连续两次均通过。文件 IO 的 append 创建、非法 UTF8 内容、不可写权限场景本批尚无黑盒覆盖，不据此宣称 IO 全条款独立验收完成。

## T14 check进程覆盖补充（2026-10-29）

| 特性 | 用例 | 数量 | 状态 |
| -- | -- | -- | -- |
| 三来源/烟雾，CODE保护/JSON位置 | tests/t14_cli_check.py | 7+11 | 通过 |
| usage普通及JSON请求例外 | 同上 | 28 | 通过 |
| 名称/类型/IO/循环等非静态承诺 | 同上 | 24 | 通过 |
| 加载UTF8/前导/BOM/CRLF/错误位置 | 同上 | 17 | 通过 |
| 前端语法上下文拒绝 | 同上 | 7 | 通过 |
| 非执行文件字节/流/提示三来源组合 | 同上 | 18 | 通过 |
| 原run/check内置/help/文件命名兼容 | 同上 | 5 | 通过 |

总117/117，证据T14-blackbox-evidence/final-cli-corrected-20261029.json；83f56a19…/774656B。官方166清单/用例不改，原作者oracle差异及首次失败见T14报告，不隐藏。

## T15错误恢复增量（2026-10-29）
| 范围 | 新用例/证据 | 状态 |
| -- | -- | -- |
| Result形状/原值别名/函数/argv/管道/遮蔽 | test_t15_results.lfz | 通过 |
| 九类可捕错误/错误字段/嵌套校验/JSON编码 | test_t15_errors.lfz | 通过 |
| 容器cell副作用/逃逸闭包/连续失败/递归/HOF/trace数据隔离 | test_t15_state.lfz | 通过 |
| good-bad-good JSON批处理与错误序列化 | test_t15_batch.lfz | 通过 |
| arity/非函数/求参/容量与嵌套容量/语法先行 | 8个fixtures/t15_*及manifest追加 | 通过 |
| 精确消息/位置/完整trace及后继错误/IO与输出不回滚 | t15_cli_check.py 13进程 | 通过 |

官方178/178，公开13/13另计，指定1a5a3d1c…/782848B。Recursion不可捕边界由单元/独立安全见证处理，本角色不做真实abort，不虚计覆盖。

## T16-B模块图公开过程补充（2026-10-30）
| 范围 | 证据 | 状态 |
| -- | -- | -- |
| 三来源/菱形/别名/前向导出/真实依赖错误 | t16b_cli_check.py | 通过 |
| 顶层/次序/路径/冲突/export旧标识符兼容 | 同脚本38进程原始JSON | 通过 |
| 依赖IO/输出/循环不执行与run先拒绝 | 字节哨兵及双流/退出码 | 通过 |
| legacy大root例外/图2MiB/+1/链128/129 | 真实有界夹具 | 通过 |

38/38为CLI独立计数，不增加官方178或虚计core节点/总bytes/symlink覆盖；B模块执行仍未实现，R304OPEN。
