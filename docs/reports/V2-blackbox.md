# V2 黑盒整合报告（test-engineer）

> 日期：2026-12-04 ｜ 分支：`v2-language-identity` ｜ 当前被测二进制：`Temp/V2/candidate-02/lfz.exe`（1,488,384 B，`--version=lfz 2.0.0`）
> SHA-256：`7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`
> 官方 Rust：**825 / 825**（串行/并行；824 + runtime fast-path 测试）；历史 candidate-01（`fa351b…`）与 fc95 runner 证据保留。
> 依据：`docs/spec/V2-contract.md` T1–T36、`docs/tooling/runner-contract.md` §3/§16、`V2-TEST-MIGRATION-PLAN.md`
> 性质：黑盒整合报告；2026-12-04 候选 02 刷新当前候选段（历史 candidate-01/fc95 保留）；未改 `src`/spec/需求/看板/app。

---

## 0. 结论

1. **默认一键 `lfz test --json`：248 / 248 PASS，0 FAIL，0 ERROR，exit 0**；连续两次逐例 path/verdict 相同。
2. **构成**：47 个 `tests/lfz` `.lfz` + 29 个 `tests/csv` `.lfz`（合计 76 个自动发现）+ 172 条 `cases.json` 用例 = **248**；JSON 条目 157→175，其中 3 条 `attach` 不增计数。
3. **旧 229 不回归**：旧 229 个 path 全部仍在；除 `tests/lfz/test_dump.lfz` 按设计由 `ERROR`（旧 `;;`）变为 `PASS` 外，其余 228 条 verdict 不变；新增 19 条全部 PASS。
4. **`expect.stdout` 已生效**：`test_dump` 581 B、`test_switch` 35 B、`test_enum_import` 24 B 三个 attach 逐字节匹配，程序输出不回显、`--json` stdout 单行。
5. **T30 扩展 runner 回归**：`tests/t30_csv_cli.py` **56/56 PASS、FAIL 0、SHA_UNCHANGED true**（fc95 runner 整合时实测，不计入 248；候选 02 未重跑）。
6. **`bug-20261204-01` 已关闭**：候选 01 起 `attempt()` 已能捕获枚举成员缺失的 `FieldError`；`test_enum` 已回填 `!ok` / `FieldError` / `value == nil` 三断言，候选 02 保持 PASS，248 不变。

---

## 1. 交付物

### 1.1 Staging（保留，便于复核）

`tests/fixtures/v2/stage/`：

| 文件 | 用途 |
|---|---|
| `lfz/test_dump.lfz` | 重写版调试范围语义 + 确定性日志（T1–T9/T12 合法/T17–T19/T26–T29/T31–T32） |
| `lfz/test_enum.lfz` | enum 值/成员/不可变/JSON/显示 |
| `lfz/test_enum_import.lfz` | 导入 enum + 模块顶层 debug 日志 + `export`（T16/T20/T33） |
| `lfz/test_switch.lfz` | switch 首匹配/默认/错误/控制流 + 臂体 `block L:C` 标签 |
| `lfz/test_named_args.lfz` | 命名实参位置/未知/重复/缺参/管道/内置拒绝/方法/插值 |
| `fixtures/v2/mod/enum_dep.lfz` | 模块 fixture：`; let x=1 ;` + `export x` + `export Shared` |
| `neg/*.lfz` | 15 条解析期负例 |
| `stage-manifest.json` | 逐文件 attach、golden、期望类、外部补充与 spec 冲突 |

### 1.2 已整合进默认发现

- `tests/lfz/test_dump.lfz` **替换**（同 path，不增计数）。
- 新增：`tests/lfz/test_enum.lfz`、`tests/lfz/test_enum_import.lfz`、`tests/lfz/test_switch.lfz`、`tests/lfz/test_named_args.lfz`（+4）。
- `tests/fixtures/v2/mod/enum_dep.lfz`、`tests/fixtures/v2/neg/*.lfz`（15）。
- `tests/cases.json`：追加 3 条 attach + 15 条负例；旧 157 条原样保留。

### 1.3 报告与证据

- `tests/REPORT.md`：顶部新增 V2 当前状态段；历史段落不改。
- `tests/coverage-matrix.md`：顶部新增 V2 覆盖快照；旧 T12/`;;` 行保留为历史。
- `tests/evidence/2026-12-04-v2/`：两次 `--json`、三个 stdout golden、旧 229 baseline 对比、README。
- 本报告。

---

## 2. 计数与构成

| 组成 | 旧数 | V2 变化 | V2 合计 |
|---|---:|---:|---:|
| 自动发现 `tests/lfz/*.lfz` | 43 | 替换 `test_dump` + 新增 4 | **47** |
| 自动发现 `tests/csv/*.lfz` | 29 | 0 | **29** |
| `cases.json` 清单用例 | 157 | +15 负例 | **172** |
| `expect.stdout` attach | 0 | +3（不计数） | 3 |
| **默认 `lfz test`** | **229** | **+19** | **248** |

> `cases.json` JSON 条目为 **175**（157 + 15 + 3 attach）；`total` 只数自动发现文件与清单新增 case，attach 不重复计数。

---

## 3. `expect.stdout` attach（3）

| 目标 | 字节 | golden 摘要 |
|---|---:|---|
| `lfz/test_dump.lfz` | 581 | 19 行：`test_dump.lfz.(fn clamp).s: 1` … `test_dump.lfz.(top).tail: 1` |
| `lfz/test_switch.lfz` | 35 | `test_switch.lfz.(block 90:12).t: 1` |
| `lfz/test_enum_import.lfz` | 24 | `enum_dep.lfz.(top).x: 1` |

- 全部为 ASCII `: `、basename、`(top)`/`(fn 名)`/`(block L:C)`；含结尾 `\n`。
- 捕获实现按 tooling §16（subprocess `lfz test --json` 的 stderr = 逻辑 stdout）；本次实测匹配，程序输出未回显到父 JSON stdout。

---

## 4. 15 条解析期负例

| 组 | 文件 | cases.json name | 期望 |
|---|---|---|---|
| 调试 | `legacy_double_semi` | `debug_scope_legacy_double_semi` | `SyntaxError` |
| 调试 | `semi_not_alone` | `debug_scope_semi_not_alone` | `SyntaxError` |
| 调试 | `semi_in_call` | `debug_scope_semi_in_call` | `SyntaxError` |
| 调试 | `scope_unclosed_block` | `debug_scope_unclosed_block` | `SyntaxError` |
| enum | `enum_not_top` | `enum_not_top_level` | `SyntaxError` |
| enum | `enum_dup_member` | `enum_duplicate_member` | `SyntaxError` |
| enum | `enum_dup_value` | `enum_duplicate_value` | `SyntaxError` |
| enum | `enum_member_nonstring` | `enum_member_not_string` | `SyntaxError` |
| switch | `switch_default_not_last` | `switch_default_not_last` | `SyntaxError` |
| switch | `switch_break_in_arm` | `switch_break_in_arm` | `SyntaxError` |
| switch | `switch_case_not_const` | `switch_case_not_const` | `SyntaxError` |
| 命名实参 | `named_after_positional` | `named_after_positional` | `SyntaxError` |
| 命名实参 | `named_duplicate` | `named_duplicate_arg` | `SyntaxError` |
| 命名实参 | `param_duplicate` | `param_duplicate_name` | `SyntaxError` |
| 命名实参 | `self_named_arg` | `self_named_arg` | `SyntaxError` |

- 单独运行均 exit 2、`ERROR` 类 `SyntaxError`；进清单后判 PASS。
- 精确消息/span 不在 `cases.json`（schema 仅类名），由外部补充用例覆盖。

---

## 5. 实跑结果

### 5.1 默认一键（两次）

```
target\release\lfz.exe test --json
run1: total=248 passed=248 failed=0 errored=0 exit=0
run2: total=248 passed=248 failed=0 errored=0 exit=0
two-run identical: true
```

证据：`tests/evidence/2026-12-04-v2/lfz-test-run1.json`、`lfz-test-run2.json`。

### 5.2 旧 229 对比

- 旧基线：`Temp/v2-runner-before.tsv`（tooling 保存；229 条 path/verdict）。
- 结果：**0 个 path 缺失**；**verdict 变化仅 1 条**：`tests/lfz/test_dump.lfz` `ERROR → PASS`（按设计替换旧 `;;`）。
- 新增 19 条（4 正向 + 15 负例）全部 PASS。
- 证据：`tests/evidence/2026-12-04-v2/baseline-compare.txt`。

### 5.3 T30 CSV 扩展 runner

```
python -B tests/t30_csv_cli.py --binary target\release\lfz.exe --output-dir Temp\v2-stage\csv56
SUMMARY 56/56 FAIL 0 SHA_UNCHANGED true
```

不计入 248；作为 v2 runner 对 CSV 套件的回归门禁。

### 5.4 `;;` 检查

| 范围 | 结果 |
|---|---|
| `tests/lfz/**` | 0 命中 |
| `tests/csv/**` | 0 命中 |
| `tests/cases.json` | 0 命中 |
| `tests/fixtures/v2/**` | 仅 `neg/legacy_double_semi.lfz`（负例）与 `stage-manifest.json` 文本 |
| `app` / `examples` / `docs/guide` / `docs/slides` / `src` | **仍有旧 `;;`**，属 app-dev/docs-writer/ai-dx/ppt/core/runtime/tooling 的待迁移面；本任务不改 |

> `src` 中 `#[cfg(test)]` 的 `;;` 负例属允许范围；非测试文档注释仍需对应 owner 清理。

---

## 6. 缺陷单（历史）

【缺陷单】`bug-20261204-01`（**已修复**：候选 01 回填，候选 02 保持 PASS）
- 现象：`attempt()` 不能捕获枚举成员缺失产生的 `FieldError`；错误直接逃逸到用例，`attempt` 返回前即终止。
- 期望：`attempt(() => Status["Missing"]).error["class"] == "FieldError"`（T15 attempt 协议 + V2 §5.2 缺失成员 FieldError）。
- 最小复现：

```lfz
#42
enum Status { A = "a" }
let r = attempt(() => Status["Missing"])
assert(r.error["class"] == "FieldError")
```

- 实测：`ERROR FieldError: 枚举 'Status' 没有成员 'Missing'`，exit 2；`attempt` 未返回 Result。
- 对照：`attempt(() => 1 / 0)`、`attempt(() => ({}).missing)` 均能正常捕获（证明不是通用 attempt 失效）。
- 影响：历史问题；默认 248 已回填该断言（不增计数）。
- 严重度：中（错误处理/可恢复性；不影响 248 的其余用例）。
- owner：runtime-dev（经 team-lead 转交）。

---

## 7. Spec / 任务口径冲突与处理

1. **staging 文件数**：任务文字“4 个正向（含 test_dump）”与 `248 = 229 + 4 新 + 15 负例`不一致；实际 stage 保留 **5 个正向 LFZ**（`test_dump` 替换 + 4 新）。若只保留 4 个（含 test_dump），默认集只能是 247。
2. **switch 同行多臂**：同一行写多个 `case … { … }` 触发 `SyntaxError: 语句之间必须有换行`；`test_enum_import` 已改为多行。语法上分支需换行，不是产品缺陷。
3. **缺失成员**：`E["Missing"]` 的 `FieldError` 本身正确；`attempt` 捕获问题已在候选 01 修复并回填 `test_enum`（不增计数，248 不变）。
4. **`tests/t16b_cli_check.py` run-guard**：tooling 已将两个“`run` 拒绝模块执行”用例迁移为 V2“`run` 成功且副作用生效”（38/38）。本任务只知会，未修改该脚本。

---

## 8. 外部补充用例清单（未写 runner）

| 项 | 需要的能力 | 说明 |
|---|---|---|
| T12 四条 `;` 非法消息/span | CLI 子进程 exit/stderr/line/col/message | `cases.json` 只断类名 |
| T13 `-e`/stdin/REPL `;` | CLI 子进程 + REPL probe | 伪名 `<command>`/`<stdin>`；未闭合→Incomplete |
| T14 `--json` | CLI 子进程 | stdout 单行 JSON；调试行 stderr |
| T15 `check` | CLI 子进程 | exit 0、零输出、不求值 |
| T19 A1 双程序 diff | 两文件逐字节比较 | 加/删 `;` 除日志外一致 |
| T34 深度 10000/10001 | 生成器 + CLI | `DebugScope.body`/switch 臂长链；1001 嵌套 |
| T35 `;` 行终结精确消息 | CLI 子进程 | `let x = 1 ;`、`x = 1;;`、`f(a; b)`、`; /*x*/` |
| T20 缺失成员 attempt | 已回填 `test_enum`（候选 01/02 PASS） | `!ok` / `FieldError` / `value == nil`；`bug-20261204-01` 关闭 |
| T33 ImportOrder | CLI 子进程 | 顶层 `;` 在 import 前 |

---

## 9. 未覆盖 / 限制

- 未新增外部 harness 代码；上表仅为清单，需 tooling/verifier 能力或后续任务。
- 未跑 Linux/macOS；仅 Windows + 本机 release 二进制。
- 未在本人会话重跑完整 Rust **825/825**（tooling 已在候选 02 报告；历史 tooling 中间态 822/0 不代表当前候选）；未跑性能/sortviz（sortviz 归 app-dev）。
- `app`/`examples`/`docs`/`src` 的旧 `;;` 未改（非本任务范围），因此全仓零命中门禁尚未满足。
- 未提交/未委派；`Temp/v2-stage/` 为本地工作目录，提交证据副本在 `tests/evidence/2026-12-04-v2/`。

---

## 10. 变更文件

- `tests/lfz/test_dump.lfz`（替换）
- `tests/lfz/test_enum.lfz`、`test_enum_import.lfz`、`test_switch.lfz`、`test_named_args.lfz`（新增）
- `tests/fixtures/v2/mod/enum_dep.lfz`、`tests/fixtures/v2/neg/*.lfz`（15）、`tests/fixtures/v2/stage/**`（staging + manifest）
- `tests/cases.json`（157→175 条目；172 用例 + 3 attach）
- `tests/REPORT.md`、`tests/coverage-matrix.md`（顶部 V2 段）
- `tests/evidence/2026-12-04-v2/**`
- 本报告
