# LFZ V2 测试迁移计划（只读规划，不落测试代码）

> 分支：`v2-language-identity` ｜ HEAD：`75faa0d` ｜ 规范：`docs/spec/V2-contract.md`（任务书称 v2.0.2；文件头仍写 v2.0.0，内容含 T1–T36、§11 迁移清单、§12 验收）
> 本轮性质：**只读盘点 + 可执行映射 + runner 契约修订**。未改 `tests/**`、`src/**`、`docs/**`、需求或看板；未运行 LFZ/候选，未产生任何“通过”结论。
> 事实源：`docs/spec/V2-contract.md`、`docs/spec/syntax.md` §31–§33、`docs/spec/semantics.md` §31–§33、`docs/tooling/runner-contract.md`。
> 我负责：`tests/*.lfz`、`tests/cases.json`、`tests/REPORT.md`、`tests/coverage-matrix.md`、黑盒 Python harness；不碰解释器源码。
> **team-lead 已裁定（2026-12-04）**：采用**方案 A**——`lfz test` runner 增加可选 `expect.stdout`，官方一键命令仍是 `lfz test`；方案 B 外部 harness 只作补充证据。
> **执行结果（2026-12-04 18:42）**：staging/整合/实跑已完成；`target\release\lfz.exe test --json` → **248/248 PASS、0 FAIL、0 ERROR、exit 0**（两次一致）；详见 `docs/reports/V2-blackbox.md` 与 `tests/evidence/2026-12-04-v2/`。已知 `bug-20261204-01`（`attempt` 不捕 enum `FieldError`），默认 248 暂不放入该断言。

---

## 0. 结论摘要

- **迁移文件面**：37 个 tracked 文件（不含 `docs/spec/**` 与历史报告），其中测试资产 10、`src` 10（9 个文件仅注释/单测，1 个 formatter 夹具）、`app`/`examples` 6、指南/skill/PPT 11。
- **`;;` 不是“替换”而是“语义重写”**：旧 `;;` = 当前可见变量快照（内→外、遮蔽去重、全角冒号）；新 `; … ;` = 显式范围内**写入日志**（ASCII 冒号、带文件/作用域标签、早退/错误不打印、跨函数屏障）。仓库内 4 个可执行资产（`test_dump`、`life`、`sortviz`、`02_basics`）必须逐个人工改写，禁止 `;;`→`;` 机械替换。
- **官方一键（方案 A）**：`lfz test` 计划 **229 → 248** = 旧 43 自动 `.lfz` + 4 个新正向文件 + 29 个 CSV 自动文件 + 旧 157 条清单 + 15 条解析期负例。`expect.stdout` 只以 **attach 条目**方式挂到已自动发现的文件，**不改变计数**。
- **证据分层**：
  - `expect.stdout`（官方）：调试日志、switch 分支标签、模块 basename 等**确定性 stdout**；
  - `cases.json` `expect.error`：15 条解析期负例（只断类名）；
  - 外部 harness（补充）：四条语法消息/span、`-e`/stdin/REPL、`--json` 单行、`check` 零输出、A1 双程序逐字节对比、深度/行终结精确消息；
  - Rust 单测/性能：内部边界与 T25/T36。
- **不改归属**：sortviz 的 V2 golden 由 **app-dev** 重建并重跑自检，不归 test-engineer；`life`/`02_basics` 按**示例**重写（不计入 `lfz test`）。
- **T30 数字全部作废**：229/56/789/202/15 均为候选 02（SHA `E7C2CD40…`）的 v1 成绩；V2 每个数字必须绑定 v2 候选 SHA 与日期重新实测，旧数字只作回归参照。

---

## 1. 基线事实（本轮只读实测）

### 1.1 用例构成

```text
tests/lfz/*.lfz                 43
tests/csv/*.lfz                 29
tests/cases.json entries       157   （旧 139 + T30 18）
tests/fixtures/**/*.lfz        179   （不自动发现）
默认 lfz test 当前计数          229 = 43 + 29 + 157
```

命令：`(Get-ChildItem tests/lfz -Filter *.lfz).Count` 等；`Select-String tests/cases.json '"path"'` 合计 157。
状态来源：本人 STATUS（2026-12-03 22:29 候选 01 实测 229/229、56/56），**本轮未复跑**。

### 1.2 `;;` 命中（`git grep -c ";;"`，仅列需决策文件）

| 文件 | 命中行数 | 性质 |
|---|---:|---|
| `tests/lfz/test_dump.lfz` | 10 | 4 个 `;;` 语句 + 注释；**重写** |
| `tests/cli.rs` | 17 | 4 个 `--json` 通道测试；**重写** |
| `tests/cli_t14.rs` | 1 | `check` 非执行哨兵；**替换** |
| `tests/t14_cli_check.py` | 2 | 同上；**替换** |
| `tests/t16b_cli_check.py` | 1 | 模块副作用哨兵；**替换** |
| `tests/t21_cli_fmt.py` | 2 | fmt 夹具 `pipe_dump.lfz`；**重写** |
| `src/formatter.rs` | 2 | 同一夹具的 Rust 单测；**重写** |
| `examples/life.lfz` | 2 | 行 14 注释 + 行 137 EOF 快照；**重写** |
| `app/sortviz.lfz` | 3 | 行 5/18 注释 + 行 47 配置快照；**重写** |
| `docs/guide/ai/examples/02_basics.lfz` | 2 | 行 2 注释 + 行 19 快照；**重写** |
| `docs/guide/{tutorial,reference,README,records-csv}.md` | 8/3/1/1 | 教程/参考/错误指引；**重写** |
| `docs/guide/lfz-tutorial.html` | 8 | 同上；**重写** |
| `docs/guide/errors.md` | 2 | **旧错误目录**；改写消息但保留 `;;` 作为迁移消息文本 |
| `docs/guide/ai/README.md` | 9 | AI 指南；**重写** |
| `.opencode/skills/lfz-programming/{SKILL,VERIFICATION,prompt-template}.md` | 9/3/2 | AI skill；**重写** |
| `docs/slides/qa-prep.md` | 2 | “dump 文本不可断言”结论；**改口径** |
| `src/{ast,builtins,cli,env,error,evaluator,lexer,parser,value}.rs` | 见 §2.2 | 生产注释/单测；owner 改写 |

**`;;` 零命中范围（team-lead 裁定）**：
- 排除：`docs/spec/**`（迁移消息/文法）、`docs/guide/errors.md`（错误目录）、`docs/reports/**`、`tests/evidence/**`（历史）。
- 必须为 0：`src` 非测试代码（含文档注释；`#[cfg(test)]` 仅允许负例）、`app`、`examples`、`docs/guide` 其余文件、`docs/slides`。
- 允许：`tests/**` 的负例 fixture（含 `;;`），以及 `#[cfg(test)]` 内的负例断言。
- 建议门禁命令：`git grep -n ";;" -- src app examples docs/guide docs/slides ':!docs/guide/errors.md'`，再人工核对 `src` 命中均位于 `#[cfg(test)]`。
`tests/fixtures/single_semi.lfz` 本身不含 `;;`，但语义从“单 `;` 非法”变为“EOF 未闭合范围”，需改清单名。

---

## 2. 逐文件迁移映射（当前用途 / 为何不能机械替换 / 目标写法 / owner / 验证）

### 2.1 测试资产（`tests/`）

| # | 文件 | 当前用途 | 为何不能机械替换 | 目标写法 | owner | 验证命令 |
|---|---|---|---|---|---|---|
| T-01 | `tests/lfz/test_dump.lfz` | 7 个 assert，4 个 `;;`，只证明“执行不报错” | `;;` 是快照；EOF/末尾快照改成单 `;` 即“未闭合”；即使补成 `; … ;`，没有写入就零行，输出不可比 | 保留文件名，重写为 **v2 语义断言 + 确定性日志 golden**；`cases.json` attach `expect.stdout` | test-engineer | `lfz test`（含 stdout 比对） |
| T-02 | `tests/fixtures/single_semi.lfz` | 自动发现外的 `#42\n;\n` 负例 | v2 语义变为“开范围后 EOF”，错误类是 `SyntaxError` 但消息/span 变 | 文件保留；`cases.json` 的 `name` 改为 `debug_scope_unclosed_eof`；`expect.error` 仍 `SyntaxError` | test-engineer | `lfz test --json`；外部 harness 断消息/span |
| T-03 | `tests/cases.json` | 157 条清单 | 不能把 `;;` 放进自动发现 `.lfz`（会判 ERROR）；旧 schema 无 stdout 字段 | **只追加** 15 条解析期负例 + 3 条 attach `expect.stdout`；旧 157 条不动；attach 不增加计数 | test-engineer | `lfz test --json` 计数 248 |
| T-04 | `tests/coverage-matrix.md` | 旧 `;;` 覆盖行（§1.1/§1.2/§4/§8） | 旧行描述 v1 快照语义，状态“部分/文本未断言”已过时 | 旧行标“v1 历史，已被 v2 取代”；新增调试范围/enum/switch/命名实参行；`expect.stdout` 覆盖单独标注 | test-engineer | 人工审阅 + 报告交叉核对 |
| T-05 | `tests/REPORT.md` | 2026-12-01 历史快照，含 `;;` 不可断言说明 | 历史证据不得改写 | 顶部加“V2 报告入口”链接，正文历史段保留；V2 结果写 `tests/REPORT-V2.md` 或顶部新增 §0.6 | test-engineer | 人工审阅 |
| T-06 | `tests/cli.rs` | 4 个 `run --json` + `;;` 同通道测试，断言 `z ： 5`（全角） | 新格式 `<file>.(top).z: 5`（ASCII），且日志需要范围内**写入**（`let z = 5` 在范围内） | 改为 `#42\n;\nlet z = 5\n;\n`；期望 stderr 含 `.(top).z: 5`；保留 stdout 单行 JSON/非 json 走 stdout 两条 | tooling-dev | `cargo test --offline --release` |
| T-07 | `tests/cli_t14.rs:135` | `check` 不执行程序的哨兵源含 `;;` | 单 `;` 在 v2 是未闭合 → `check` 反而 exit 2，哨兵失效 | 换成合法 v2 范围：`;\nlet hidden = 1\n;\n`（仍不求值）；或删 `;;` 用 `print`/`eprint` 即可 | tooling-dev | `cargo test --offline --release` |
| T-08 | `tests/t14_cli_check.py:127,196` | `check` 三来源/副作用 mutation 的 `;;` 哨兵 | 同上；且 mutation 里单 `;` 会让“成功检查”变语法错 | 合法范围对 `;\nlet hidden = 1\n;\n`；另把 `;\n`（未闭合）加入负例期望 `SyntaxError` | tooling-dev | `python -B tests/t14_cli_check.py --binary <cand> --output <new>` |
| T-09 | `tests/t16b_cli_check.py:64` | 模块“不执行”哨兵含 `;;` | 模块图路径下未闭合 `;` 是语法错，`no_eval_*` 会误红 | 用 `;\nlet hidden = 1\n;\n`；保持“无输出/无文件副作用”原意 | tooling-dev | `python -B tests/t16b_cli_check.py --binary <cand> --output <new>` |
| T-10 | `tests/t21_cli_fmt.py:57-58` | fmt 夹具 `pipe_dump.lfz` 期望 `;;` 原样保留 | v2 应保真 `;` 独立行；`format_source` 不得把 `;` 当非法 | 夹具改为 `\t;\n\tlet y = 1\n\t;\n`，期望仅去行首 TAB/行尾空白，`;` 保留 | tooling-dev | `python -B tests/t21_cli_fmt.py --binary <cand> --expected-sha <sha> ...` |

> 另：`tests/t20_cli_repl.py` 当前不含 `;;`，不属“迁移”文件，但必须**新增** REPL `;` 未闭合/跨 cell/EOF 用例（T13，owner tooling）；`tests/t30_csv_cli.py` 不动，作为 56/56 回归门禁。

### 2.2 源码（owner 执行；我只给黑盒侧要求）

| 文件 | 现状 | 目标 | owner | 验证 |
|---|---|---|---|---|
| `src/formatter.rs:117-118` | 单测含 `;;` 夹具 | 改 v2 `;` 对；`format_source` 不得返回 `InvalidSource` | tooling-dev | `cargo test` + fmt 27 例 |
| `src/error.rs` | `SyntaxMsg::LoneSemicolon` 旧消息 | 删变体；加 §8 全套 v2 变体 | core-dev | `cargo test` |
| `src/lexer.rs` / `parser.rs` / `ast.rs` | `Dump`/`;;` 最大匹配/单测 | 删 `Dump`；`semi_alone`；`DebugScope`/`EnumDecl`/`Switch`/`CallNamed` | core-dev | `cargo test` + T12/T34/T35 |
| `src/evaluator.rs` / `env.rs` / `value.rs` / `builtins.rs` / `cli.rs` | `Dump`/`ScopeDebug` 可见链 | 追踪栈/屏障/BindingKind/EnumNs/switch/kwargs/REPL probe | runtime-dev（cli 归 tooling） | `cargo test` + T1–T33 |
| `src/**` 文档注释 | 大量 `;;` 说明 | 非测试代码 0 命中 | 各 owner | §5.4 grep 门禁 |

### 2.3 应用与示例

| # | 文件 | 当前用途 | 为何不能机械替换 | 目标写法 | owner | 验证 |
|---|---|---|---|---|---|---|
| A-01 | `app/sortviz.lfz:47` | 参数解析后 `;;` 快照 6 个配置全局 | 快照 ≠ 日志；行 47 之前没有“范围内写入”；参数解析在块内，范围放前面会把整段模拟写入都记进来 | **建议删除 `;;`**，保留既有配置回显；若要演示，可在 6 个配置声明处包一个小范围并接受输出变化。**任选都需重定基线** | app-dev | `lfz run app/sortviz.lfz`；`app/verify_sortviz.py`（改后） |
| A-02 | `app/verify_sortviz.py` | 默认 stdout 与 v1.3.0 逐字节相同 + 11 项自检 | V2 输出必然不同；“字节相同”不能保留，否则只能改期望追绿 | 改为 **V2 新基线**：固定 flags 的期望 stdout/SHA + 150 次排序失败 0 + 坏参数 exit 2；删除 v1.3.0 对照或标记历史 | app-dev（test-engineer 不接管） | `python -B app/verify_sortviz.py ...`（参数需改） |
| A-03 | `app/DEV_RECORD.md` / `app/README.md` | 宣称 `;;` 是 5 特色之一 | 述旧 | 改为 `;` 写入日志；更新输出样例与 R7 行 | app-dev | 人工审阅 |
| A-04 | `examples/life.lfz:137` | **示例**（非测试；不在 `tests/`，不被发现；仅 release 提交过） | 末尾 `;;` 是“此刻全部变量”快照；v2 单 `;` 到 EOF 未闭合；补成对也没有后续写入 → 零行 | **删除 `;;` 与行 14 注释**；保留 `[OK]` 自校验 print。life 无 `lfz test` 计数 | app-dev | `lfz run examples/life.lfz`（exit 0 + glider assert） |
| A-05 | `docs/guide/ai/examples/02_basics.lfz:19` | **AI skill 示例**，有 VERIFICATION 实跑证据，不是 `lfz test` 用例 | 末尾快照；期望输出 `name ： LFZ` 等为 v1 格式 | 若保留演示：在 `count = count + 1` 外包 `; … ;`，期望输出改为 `02_basics.lfz.(top).count: 4`；否则删 `;;` | ai-dx-engineer | `lfz run docs/guide/ai/examples/02_basics.lfz` + VERIFICATION 重跑 |
| A-06 | `app/t30_orders/main.lfz` 等其余 10 应用 | 无 `;;` | 不需改源码 | 仅回归 | app-dev/verifier | 10 应用 + 订单 15/15 |

### 2.4 指南、skill、PPT

| 文件 | 目标 | owner | 验证 |
|---|---|---|---|
| `docs/guide/tutorial.md` | Step 9 从“`;;` 快照”改为“`; … ;` 写入日志”；示例改为范围；全角冒号改 ASCII | docs-writer | 实跑示例 |
| `docs/guide/reference.md` | 特性表/显示表/§引用改写；新增 enum/switch/kwargs | docs-writer | 人工 + 实跑 |
| `docs/guide/README.md` | 单 `;` 错误行改为 v2 四种非法形式 | docs-writer | 人工 |
| `docs/guide/records-csv.md:173` | REPL 示例的 `;;` 改为 `print(x)` 或合法范围；保留“失败不发布”结论 | docs-writer | 实跑 REPL |
| `docs/guide/lfz-tutorial.html` | 同步 tutorial 全部 `;;` 段 | docs-writer | 浏览器人工 |
| `docs/guide/errors.md` | **旧单 `;` 消息行 → v2 四条语法消息**；`;;` 仅作为迁移消息文本保留 | docs-writer | 人工 |
| `docs/guide/ai/README.md` | 重写 §`;;`；新增三项；错误表/检查清单更新 | ai-dx-engineer | 实跑示例 |
| `.opencode/skills/lfz-programming/SKILL.md` | 同上；L2 示例、错误表、检查清单 | ai-dx-engineer | 实跑 + `VERIFICATION.md` |
| `.../VERIFICATION.md` / `prompt-template.md` | 期望输出/提示词改为 v2；`prompt-template` 的“打印变量用 `;;`”删除 | ai-dx-engineer | 重跑 |
| `docs/slides/qa-prep.md` | ①“`;;` 文本不可黑盒断言”改为“V2 调试行可字节断言（`expect.stdout`）”；③同步 | ppt-presenter | 人工 + demo |
| `docs/slides/LFZ-defense.pptx` / `demo-script.md` | 若含 `;;`，同步；演示加 `;` 范围 | ppt-presenter | 目检 |

### 2.5 明确不改

- `docs/spec/**`：V2 契约与三 spec 是事实源，`;;` 作为迁移消息/文法历史保留。
- `docs/reports/**`、`tests/evidence/**`：历史证据，按 §11 “不改写”，迁移报告标注“v1 语义，已被 v2 取代”。
- `tests/lfz/*` 其余 42 个正向文件、`tests/csv/*` 29 个、旧 `cases.json` 139 条、T30 18 条：**不删不改**。

---

## 3. 关键资产裁决

### 3.1 sortviz：app-dev 重定基线，test-engineer 只做回归验收

- 现 `app/verify_sortviz.py` 的不变量是 `old.stdout == new.stdout`（v1.3.0 旧应用 vs 当前应用），并断言 `'自测 150 次排序，失败 0 次'`、坏参数 exit 2、`--json` 通道。
- V2 改写后默认 stdout 必然变化（删除/改写 `;;` 段）。**归属 app-dev**：
  1. app-dev 改源码后，用 v2 候选跑固定 flags（`--small 4 --big 30 --seed 7 --no-frames`）生成新 golden；
  2. `verify_sortviz.py` 改为对 **v2 golden** 比对（或断关键行 + 稳定 SHA），并保留 150 次自检/坏参数/`--json` 三项；
  3. 证据中明确写“v1.3.0 字节基线已由 V2 取代”，不得再声称 `default_byte_identical_to_v1.3.0`。
- test-engineer 只在 §5.4 应用回归中**消费**该脚本结果，不修改 golden/脚本；verifier 独立复跑。

### 3.2 `life` 与 `02_basics` 是“示例”不是“测试”

- `examples/life.lfz`：独立示例，**不在** `tests/` 发现根，不被 `lfz test` 收集；无自动化断言（除程序内 `assert`）。V2 只需 `lfz run` exit 0、滑翔机 assert 通过。
- `docs/guide/ai/examples/02_basics.lfz`：AI skill 的示例，由 `VERIFICATION.md` 的实跑命令与期望输出约束，**不是** `lfz test` 用例。它的“通过”证据属于 ai-dx，不是评分项 2 的用例计数。
- 结论：两者都不计入 229/248；但都必须重写并重跑，否则文档/skill 示例会在 v2 下报 `UnclosedDebugScope`。

### 3.3 `cases.json` 负例登记（单 `;` 未闭合、`;;` 迁移）

runner 契约（§3/§4）的 `expect.error` 只能声明**类名**，不能断消息/span；方案 A 只新增 `expect.stdout`，**不扩 `expect.stderr`/`expect.exit`**。登记规则：

1. **文件位置**：解析期负例全部放 `tests/fixtures/v2/`（`fixtures` 目录被自动发现排除，避免 ERROR）。
2. **单 `;` 未闭合**：沿用 `tests/fixtures/single_semi.lfz`（内容 `#42\n;\n`），清单条目 `name` 改为 `debug_scope_unclosed_eof`，`expect.error = "SyntaxError"`。旧名 `syntax_single_semicolon` 的语义已消失，覆盖矩阵注明“v1 名称，v2 为未闭合范围”。
3. **`;;` 迁移**：新增 `tests/fixtures/v2/legacy_double_semi.lfz`，内容如 `#42\nlet x = 1\nx = 1;;\n`（相邻两分号优先 `LegacyDoubleSemi`），`expect.error = "SyntaxError"`。
4. **精确消息/span**：由外部 `tests/v2_debug_cli.py` 的 `--expect-error` 清单断言（line/col/message 前缀）；`lfz test` 只断类名。
5. **解析期负例清单（15 条，计划）**：
   - 调试 4：`legacy_double_semi`、`semi_not_alone`（`let x = 1 ;`）、`semi_in_call`（`f(a; b)`）、`scope_unclosed_block`（`if true { ; let x = 1 }`）；
   - enum 4：`enum_not_top`、`enum_dup_member`、`enum_dup_value`、`enum_member_nonstring`；
   - switch 3：`switch_default_not_last`、`switch_break_in_arm`、`switch_case_not_const`（`case m.E.M`）；
   - 命名实参 4：`named_after_positional`、`named_duplicate`、`param_duplicate`、`self_named_arg`。
6. 运行期错误（`ValueError`/`TypeError`/`FieldError`）优先在正向文件中用 `attempt` 捕获并断言 `r.error["class"]`，不新增清单条目；若用清单，同样只断类名。

### 3.4 `test_dump.lfz` 重写设计（覆盖 A1/早退/错误/块/闭包/参数/循环/self）

保留“语义断言”文件（`assert`/`attempt`），同时**用 `expect.stdout` 断确定性日志**；两者一起构成官方一键证明。

| 覆盖 | 用例（assert 名建议） | 语义断言 / 日志期望（同一文件内确定性顺序） |
|---|---|---|
| 顶层 + A1 | `debug_scope_top_writes_apply` / `debug_scope_no_new_scope` | 范围内 `alpha = alpha + 1`、`beta += 3` 后值生效；`;` 加/删结果一致 |
| 范围声明 | `debug_scope_decl_visible_after` | `; let scoped = 9 ;` 后 `scoped == 9`（I2/A1） |
| 块 | `debug_scope_block_binding_local` | `if true { ; let t = 1 ; }` 后 `t` 不在外层；日志 `block L:C` |
| 早退 | `debug_scope_return_flow` / `debug_scope_break_continue_flow` | 流与无范围版本相同；对应范围**零行** |
| 错误 | `debug_scope_error_flow` | `attempt` 捕获 `ZeroDivisionError`，流不变；范围**零行** |
| 闭包 | `debug_scope_closure_write_visible` | 闭包写捕获变量生效；**不**记入外层日志（屏障） |
| 参数 | `debug_scope_param_write` | `fn f(p) { ; p = p + 1 ; p }` 返回值正确；日志 `(fn f).p` |
| 循环 | `debug_scope_for_write` | `for x in [1,2] { ; x = x + 10 ; }` 正常结束；`x` 显式改写记 `(block L:C).x` |
| self | `debug_scope_self_write` | `self.n += 1` 生效；**不**出现 `self` 行 |
| 解构 | `debug_scope_destructure` | `; let {a: int} = {a: 1} ;` 后 `a == 1`；日志按书写序 |
| 容器 | `debug_scope_container_root` | `; rows[0] = 2 ;` 后根容器内容正确；日志根名 `rows` |
| 嵌套 | `debug_scope_nested_flow` | 内层闭合后外层继续；内层写入不进外层 |
| 非数据变量 | `debug_scope_non_data_bindings` | `fn`/`struct`/`enum`/`import` 不出现；形参/for 仅绑定不出现 |
| 语法正例 | `semi_comment_is_alone` | `; /*x*/`、`; // note` 合法；最后一个 `;` 无行尾换行也合法 |

> `test_dump` 的 `expect.stdout` 是**整个文件的精确输出**（含 `\n`）。文件内任何 assert 名/注释变化不影响 stdout，但**新增会打印的语句会改 golden**；改 golden 必须同时说明原因，不能“改期望追绿”。

---

## 4. V2 新黑盒矩阵（不写代码）

### 4.1 证据类型图例

| 代号 | 载体 | 能断言什么 | 不能断言什么 |
|---|---|---|---|
| **A** | `tests/lfz/*.lfz` 的 `assert`/`attempt` | 语义、流、错误类、值 | 程序 stdout/stderr 字节 |
| **S** | `lfz test` + `cases.json` 的 `expect.stdout`（方案 A，官方） | 指定文件的 stdout **逐字节**（UTF-8，含换行） | `--json` 外层、`-e`/stdin/REPL |
| **C** | `tests/cases.json` + `fixtures/v2/*.lfz` 的 `expect.error` | 解析期错误**类名** | 消息、span、退出码 |
| **O** | 补充 `tests/v2_debug_cli.py`（外部进程，非唯一验收） | stdout/stderr/exit、消息/span、`--json` 单行、REPL/`-e`/stdin、双程序对比 | 解释器内部/性能 |
| **R** | Rust 单测/集成（owner） | 内部边界、深度、零分配 | 黑盒行为 |
| **P** | perf-engineer 微基准 | T25/T36 热路径 | 功能 |

### 4.2 调试范围（T1–T36 关键项）

| ID | 面 | 输入（最小） | 期望 | 证据 |
|---|---|---|---|---|
| T1 | 顶层写入 | `var total = 0` / `;` / `total = 1` / `;` | 一行 `file.(top).total: 1`；未写名字不出现 | **S** |
| T2 | 空范围 | `;` / `;` | 零行 | **S** |
| T3 | 函数标签 | `fn clamp() { ; var s = 1 ; s }` | `file.(fn clamp).s: 1`；形参不出现 | **S** |
| T4 | 块标签 | `if true { ; let t = 1 ; }` | `file.(block L:C).t: 1`，L:C 为 `{` 的 1-based 行列 | **S** |
| T5 | 循环 | `for i in range(3) { ; acc += i ; }` | `i` 不出现；`acc` 一行 | **S** |
| T6 | 遮蔽/嵌套 | 内外同名两范围 | 内层先打印；内层写入不进外层；两行标签不同 | **S** |
| T7 | 容器根名 | `; rows[0].total = 5 ;` | 只出现根名 `rows`，闭合时内容 | **S** |
| T8 | 同键多次写 | 同范围两次写 `x` | 一行；位置首次、值最后 | **S** |
| T9 | 解构 | `; let {a:int,b:int} = e ;` | 按书写序两行；失败不记账 | **S**+A |
| T10 | 早退 | `return`/`break`/`continue` 穿出 | 零行；流原样 | **S**+A |
| T11 | 错误 | 范围内 `1/0` | 零行；类/消息/span 不变 | **S**+A |
| T12 | 语法负例 | 同行 `;`、`;;`、EOF 未闭合、块内未闭合 | 四条消息 + span；`;;` 迁移消息 | C（类）+ **O**（消息/span） |
| T13 | 入口 | `-e` / stdin / REPL | 伪名 `<command>`/`<stdin>`；REPL 未闭合→Incomplete、不能跨 cell、EOF→SyntaxError | **O** |
| T14 | 通道 | `--json` + 范围 | stdout 恰一行 JSON；调试行 stderr；非 json 走 stdout | **O**（runner 自身 JSON） |
| T15 | check | 含范围/switch/enum 的文件 | exit 0、零输出、不求值 | **O** |
| T16 | 模块 | 跨模块调用写入 | `file` = 活动模块 basename（仅 `lfz test` 图路径可用；`run` 仍“模块执行尚未启用”） | **S**（`test_enum_import` attach） |
| T17 | 非数据变量 | `fn`/`struct`/`enum`/`import`；形参/for 仅绑定 | 全部不出现 | **S** |
| T18 | 跨函数 | 范围内调“写全局”的函数 | 不出现；引用容器内容变化可见 | **S** |
| T19 | A1 透明 | 同一程序加/删 `;` | 除日志行外 stdout/stderr/exit 逐字节一致；块内声明不落外层 | A + **S**（单边 golden）+ **O**（双程序 diff） |
| T20 | enum | 见 §4.3 | 见 §4.3 | A/C |
| T21 | switch | 见 §4.4 | 见 §4.4 | A/C/**S** |
| T22 | switch 控制流 | 跨 switch `break` → SyntaxError；`continue` 合法；臂内循环 break 合法 | 同左 | A+C |
| T23 | 命名实参 | 见 §4.5 | 见 §4.5 | A/C |
| T24 | 插值 | `"${f(a: 1)}"`；`"${x:>5}"`；`"${f(a:1):>5}"` | 合法；旧格式不变；对结果套格式 | A |
| T25 | 性能 | 空/有范围热循环 | 空栈零分配；有范围 O(k) | P/R |
| T26 | 形参仅绑定 | `fn f(p) { ; … ; }` | `p` 不出现 | **S** |
| T27 | 形参显式改写 | 范围内 `p = e` / `p += e` | `file.(fn f).p: 值` | **S** |
| T28 | for 变量 | 仅绑定不出现；范围内 `x = e` / `x += e` / 容器根写 | 打印 | **S** |
| T29 | self | `self.x = e` / `self` 重绑定 | 永久不打印 | **S** |
| T30 | 管道+命名 | `1 \|> f(a: 2)`；`x \|> f(_, a: 1)`；`x \|> f(1)`；零参；求值顺序 | 注入末参；DuplicateParam；v1 保持；ArgCount；位置→管道→命名 | A+C |
| T31 | BindingKind | `fn f` 名赋值；`let g=f; g=2`；`E=1`；import 别名/容器写 | 不打印；打印；EnumRebind；不打印 | **S**+C |
| T32 | 默认值屏障 | struct 默认值写外层；默认值内自开范围 | 零日志；内层正常打印 | **S** |
| T33 | 模块递归 | `; let x=1 ; export x`；`export E`；冲突；顶层 `;` 在 import 前 | 成功；成功；冲突；ImportOrder | A + C + **O**（ImportOrder 消息） |
| T34 | AST 深度 | `DebugScope.body`/switch 臂长链 10000/10001；嵌套 1001 | 10000 合法、10001 SyntaxError；1001 同 | R + C + **O**（生成器/消息） |
| T35 | `;` 行终结 | `let x = 1 ;`；`x = 1;;`；`; /*x*/`；`f(a; b)` | 独占行消息；迁移消息；合法；独占行（非“意外记号”） | C（类）+ **O**（消息/span） |
| T36 | 步数 | 加/删 `;` 的 `ExecutionLimit` 结果 | 相同 | R/P |

### 4.3 `enum`（T20）

| 用例 | 输入 | 期望 | 证据 |
|---|---|---|---|
| 默认/显式值 | `enum E { A = "paid", B }` | `E.A=="paid"`、`E.B=="B"` | A |
| 成员访问 | `E.A` / `E["A"]` | 同一 string；可拼接/进 CSV/JSON | A |
| 缺失成员 | `E["Z"]` | `FieldError`（`枚举 'E' 没有成员 'Z'`） | A(`attempt`) / C |
| 显示/类型/长度 | `type(E)`、`str(E)`、`print`、`len`、`has` | `"enum"`、`<enum E>`、成员数、bool | A |
| 同一性 | `E == E`；`E == "x"`；`E == F` | true；false；false | A |
| 不可变 | `E = 1`；`E.A = "x"` | `TypeError` EnumRebind；`TypeError` 成员不可修改 | C/A |
| 重复声明 | 成员名重复/值重复 | 解析期 `SyntaxError` | C |
| 空枚举 | `enum E { }` | 合法，`len(E)==0` | A |
| 非字符串值 | `enum E { A = 1 }` | `SyntaxError` | C |
| 顶层限制 | `fn f() { enum E { A } }` | `SyntaxError` | C |
| `for`/`keys`/`values`/`entries`/`del` | 对 `E` 调用 | 既有类型错误 | A |
| `jsonStringify` | `jsonStringify(E)` / `jsonStringify(E.A)` | E 报“不可序列化”；成员正常 | A |
| 导入 | 模块 `export E`；`m.E.A`；`let E=m.E` 后 `case E.M` | 导入可用；`case m.E.M` 解析期 `CaseValueNotConst`；`case m.E` 运行期 `CaseBaseNotEnum` | A+C |
| 遮蔽 | enum 后 `let E = 1` | 合法遮蔽；enum 名不可变 ≠ 不可遮蔽 | A |

### 4.4 `switch`（T21/T22）

| 用例 | 输入 | 期望 | 证据 |
|---|---|---|---|
| 首匹配/无贯穿 | `switch 2 { case 1 {10} case 2 {20} case 3 {30} }` | 20；后续臂不执行（副作用计数 1） | A |
| 类型 | int/string/bool/nil 各一 | 正常匹配 | A |
| 非标量 | `switch 1.5` / array / struct | `TypeError` SwitchScrutineeNotScalar | C/A |
| 无匹配有默认 | `switch 9 { case 1 {1} default {0} }` | 0 | A |
| 无匹配无默认 | `switch 9 { case 1 {1} }` | `ValueError` SwitchNoMatch | C/A |
| 空 switch | `switch 1 { }` | 合法；无匹配无默认 → `ValueError` | C |
| 重复 case | `case 1` 两次 | `ValueError` DuplicateCaseValue，span=后者 | C + O（span） |
| 默认位置 | `default` 不在最后/两个 | `SyntaxError` | C |
| 跨 switch break | `switch 1 { case 1 { break } }`（无外层循环） | `SyntaxError` SwitchBreakInArm | C |
| continue | 外层 `for` + 臂内 `continue` | 指向最近循环 | A |
| return | 函数内 switch 臂 `return` | 正常穿出 | A |
| 臂内循环 break | `case 1 { for … { break } }` | 合法 | A |
| enum 分支 | `case S.A { … }` | 匹配成员字符串 | A |
| 非枚举基名 | `case m.E { … }`（m 是 struct/命名空间） | 运行期 `TypeError` CaseBaseNotEnum | A/C |
| 缺失成员 | `case S.Z { … }` | `FieldError` | A/C |
| 分支作用域 | 臂内 `let y=…`；范围声明 | 不泄漏到外层；`binds_locals` 递归 | A |
| 求值一次 | 被匹配值来自副作用函数 | 只调用一次 | A |
| 分支体标签 | 臂内 `; let t=1 ;` | `block L:C` 为分支体 `{` 位置 | **S**（`test_switch` attach） |

### 4.5 命名实参（T23/T24/T30）

| 用例 | 输入 | 期望 | 证据 |
|---|---|---|---|
| 位置+命名 | `f(1, c: 3, b: 2)` | 绑定正确，顺序无关 | A |
| 全命名 | `f(a:1,b:2,c:3)` | 与全位置同结果 | A |
| 未知名 | `f(z: 1)` | `TypeError` 没有名为 'z' 的参数 | C/A |
| 重复名 | `f(a:1, a:2)` | `SyntaxError` DuplicateNamedArg | C |
| 位置后命名 | `f(a:1, 2)` | `SyntaxError` NamedAfterPositional | C |
| 参数声明重名 | `fn f(a, a) => a` | `SyntaxError` DuplicateParamName | C |
| 缺参 | `fn f(a,b,c)…; f(a:1)` | `TypeError` NamedArgArity，消息带“缺少：b、c” | A/C |
| 多余位置 | `f(1,2,3,4)` | 既有 `ArgCount`（只数位置） | A |
| 内置拒绝 | `len(x: [1])`；`[1] \|> len(x: 1)` | `TypeError` BuiltinNoNamedArgs | A/C |
| `self:` | `f(self: 1)` | `SyntaxError` SelfNamedArg | C |
| 管道注入 | `1 \|> f(a: 2)` | 注入最后形参；命名占末参 → PipeArgConflict | A/C |
| `_` 撞命名 | `x \|> f(_, a: 1)` | `DuplicateParam` | A/C |
| 纯位置管道 | `x \|> f(1)` | 保持 v1（追加位置） | A |
| 零参管道 | `x \|> f()` | `ArgCount`（期待 0 得到 1） | A |
| 插值 | `"${f(a: 1)}"`；`"${x:>5}"`；`"${f(a:1):>5}"` | 命名实参/格式/对结果格式 | A |
| 方法 | `obj.m(b: 2)` | 方法命名实参可用；`self` 隐式 | A |

### 4.6 覆盖矩阵更新（`tests/coverage-matrix.md`）

新增/改写行（状态取值按 §1.2 规则）：

| 特性 | 用例组 | 正常 | 边界 | 错误 | 官方 stdout | 初始状态 |
|---|---|---|---:|---:|---:|---|
| 调试范围：解析/独占行/配对/AST | `test_dump` + 4 负例 + O | 3 | 5 | 4 | 1（test_dump） | 待实现 |
| 调试范围：记账/标签/屏障/边界 T1–T9/T17–T19/T26–T29/T31–T32 | `test_dump` | 10 | 10 | 2 | 1（test_dump） | 待实现 |
| 调试范围：通道/入口/check T13–T15 | O harness | 2 | 3 | 0 | 0 | 待实现 |
| `enum` | `test_enum` / `test_enum_import` + 4 负例 | 8 | 5 | 6 | 0 | 待实现 |
| `enum` 模块 basename | `test_enum_import` + 模块 fixture | 1 | 0 | 0 | 1（test_enum_import） | 待实现 |
| `switch` | `test_switch` + 3 负例 | 8 | 6 | 6 | 1（test_switch） | 待实现 |
| 命名实参 | `test_named_args` + 4 负例 | 7 | 4 | 6 | 0 | 待实现 |
| 插值命名实参 | `test_interpolation` 扩展 | 2 | 2 | 0 | 0 | 待实现 |
| A1 透明/深度/步数 | `test_dump` + `test_parse_limits` 扩展 + R/P | 2 | 3 | 1 | 1（test_dump） | 待实现 |

旧 `;;` 行保留但标“v1 历史，已被 v2 取代”，**不删除历史证据**。

---

## 5. 迁移顺序与验收

### 5.1 方案 A 下的实施顺序（runtime 停写后执行）

0. **契约落地（前置）**：tooling-dev 按 §5.6 实现 `expect.stdout`；test-engineer 用两个最小文件做契约冒烟（一个匹配、一个不匹配），确认计数、attach、失败输出、`--json` 行为，再批量写用例。
1. **基线快照**：旧候选上跑 `lfz test --json`，保存 229 条 path/verdict 到 `Temp/v2/baseline-229.json`。
2. **先重写 `test_dump.lfz`**：语义断言 + 日志 golden；在 `cases.json` attach `expect.stdout`；跑 `lfz test`，失败逐条归因（实现缺陷记缺陷单，不改断言求绿）。
3. **4 个正向特性文件**：先放 `tests/fixtures/v2/stage/`（不自动发现），实现可用后 `git mv` 到 `tests/lfz/`：
   - `test_enum.lfz`（A）
   - `test_enum_import.lfz`（A + `expect.stdout` for module basename）
   - `test_switch.lfz`（A + `expect.stdout` for arm label）
   - `test_named_args.lfz`（A）
4. **15 条解析期负例**：fixture 放 `tests/fixtures/v2/`，追加 `cases.json`；`lfz test --json` 核对计数 248 与逐例 verdict。
5. **外部补充 harness**：`tests/v2_debug_cli.py` 仅覆盖 `lfz test` 测不到的部分（T12 消息/span、T13、T14、T15、T19 双程序 diff、T34/T35 精确消息）；它不是官方一键，结果只作补充证据。
6. **Rust/CLI 测试（owner）**：`cli.rs`、`cli_t14.rs`、`t14/t16b/t21*.py`、`formatter.rs` 按 §2 重写；跑 `cargo test` 串行/并行与各自脚本。
7. **应用/示例/文档（并行）**：sortviz + verify 新基线（app-dev）、life、02_basics、指南/skill/PPT；每项实跑。
8. **候选冻结 + 全量**：构建 v2 候选，跑 §5.4 全套；结果写 `tests/REPORT-V2.md`、更新覆盖矩阵；交 verifier 独立复跑。

### 5.2 旧 229 默认集的“平滑替换”规则

- **不删除**：旧 182（43 自动 + 139 清单）与 T30 47（29 自动 + 18 清单）全部保留。
- **唯一改内容的旧自动文件**：`test_dump.lfz`（按设计重写，path 不变，计数不变）。
- **唯一改清单语义的旧条目**：`single_semi` 的 `name`（`syntax_single_semicolon` → `debug_scope_unclosed_eof`），`expect.error` 仍 `SyntaxError`；在报告里保留旧名 → 新名映射。
- **attach 不增计数**：给已自动发现的文件加 `expect.stdout` 时，`cases.json` 只 attach，不得把该文件重复计为新 case。
- **名称保全检查**：迁移后用脚本比对 `Temp/v2/baseline-229.json`：旧 229 个 path 必须全部出现在新报告的 PASS 集合中（`test_dump` 仍在），缺失即停止并上报；新增用例单独列。
- **计数公式**：`新总数 = 229 + 新增自动 .lfz 数 + 新增清单用例数`（attach 不加）。本计划 `229 + 4 + 15 = 248`。

### 5.3 默认集 248 的构成（方案 A 交付口径）

| 组成 | 旧数 | V2 新增 | V2 合计 | 说明 |
|---|---:|---:|---:|---|
| 自动发现 `tests/lfz/*.lfz` | 43 | +4 | 47 | 4 个新正向文件；`test_dump` 重写但计数不变 |
| 自动发现 `tests/csv/*.lfz` | 29 | 0 | 29 | CSV 不动 |
| `cases.json` 清单用例 | 157 | +15 | 172 | 15 条解析期负例；**attach 条目不计入**（JSON 条目 157→175，其中 3 条 attach） |
| **默认 `lfz test` 总数** | **229** | **+19** | **248** | 4 新文件 + 15 负例 |
| `expect.stdout` attach | 0 | 3 | 3 | 挂在 `test_dump`、`test_switch`、`test_enum_import`；不改变 248 |

- 官方一键：`& $cand test`（非 `--json` 也支持 `expect.stdout`）；`--json` 用于机器核对计数，stdout 仍单行 JSON。
- **3 条 `expect.stdout` 具体分工**：
  - `lfz/test_dump.lfz`：T1–T9、T12 合法形式（`; /*x*/` 等）、T17–T19、T26–T29、T31–T32 的确定性日志；
  - `lfz/test_switch.lfz`：switch 分支体 `block L:C` 标签（T4 switch 变体）；
  - `lfz/test_enum_import.lfz`：跨模块 `file` = 活动模块 basename（T16）。
  attach 时建议省略 `name`，保持原报告名；§5.6.1 的 `name` 仅示意可选。
- **15 条 `cases.json` 负例**：§3.3 的 4 调试 + 4 enum + 3 switch + 4 命名实参，全部只断 `SyntaxError` 类名。
- **留给外部 harness（补充）**：T12 四条消息/span、T13 `-e`/stdin/REPL、T14 `--json`、T15 `check`、T19 双程序逐字节 diff、T34/T35 精确消息。
- 外部 harness ≈ 30–35 例，只补充 `lfz test` 无通道的场景；**不作为唯一验收**。
- 最终以实测 `--json` 输出为准；248 是计划值，若 negative 合并/拆分，先改矩阵再改验收数字。

### 5.4 验收命令（全部绑定同一 v2 候选 SHA）

| 层 | 命令 | 通过条件 |
|---|---|---|
| 官方一键 | `& $cand test` | exit 0；`total=248,passed=248,failed=0,errored=0`；两次逐例 path/verdict 相同；`expect.stdout` 3 项全过 |
| 机器计数 | `& $cand test --json` | stdout 单行 JSON；计数同上；stdout 失败计入 `failed`（不是 `errored`） |
| T30 回归 | `python -B tests/t30_csv_cli.py --binary $cand --output-dir Temp/v2-csv` | 56/56、exit 0、前后 SHA 一致 |
| Rust | `cargo test --offline --release -- --test-threads=1` + 默认并行 | 0 failed；记录 v2 计数（owner tooling） |
| REPL/fmt | `tests/t20_cli_repl.py`、`tests/t21_cli_fmt.py` | REPL 37/37（或 v2 实测）、fmt 27/27（夹具改后仍 27） |
| 应用 | 10 应用 + `app/t30_orders/verify.py` | 10 套全过；订单 15/15、exit 0 |
| sortviz | app-dev 改后 `app/verify_sortviz.py` | V2 新基线通过；150 次自检失败 0；坏参数 exit 2；`--json` 单行（test-engineer 只消费结果） |
| 文档 | 指南/skill 示例实跑 | exit 0，输出与文档一致 |
| 补充 harness | `python -B tests/v2_debug_cli.py --binary $cand --output-dir Temp/v2-cli` | exit 0；消息/span/REPL/`--json` 补充证据全等；不是唯一验收 |
| 零残留 | `git grep -n ";;" -- src app examples docs/guide docs/slides ':!docs/guide/errors.md'` | `src` 命中仅 `#[cfg(test)]`；`tests/**` 仅负例；排除项按 §1.2 |
| 一键外壳（可选） | `scripts/run-v2-tests.ps1 -Binary $cand` | 若 tooling 提供，任一子项失败即非 0 |

### 5.5 不得用旧 T30 成绩冒充 V2

- 旧 229/56/789/202/15 属于 T30 候选 02（`E7C2CD40…A8194`）；V2 候选构建后必须重跑。
- 旧 `tests/REPORT.md`、`docs/reports/T30-*` 只作为历史；V2 报告另起文件或新章节，引用旧数字时标“v1 历史”。
- sortviz 的 v1.3.0 字节基线同理：V2 新基线必须记录新 SHA/日期，不能沿用 T12 的 11/11。

### 5.6 tooling-dev runner 契约（方案 A：`expect.stdout`）

**目标**：在**不破坏旧 cases**的前提下，让 `lfz test` 对指定文件比对程序 stdout 逐字节；官方一键仍是 `lfz test`。

#### 5.6.1 `cases.json` schema 增量

```json
{
  "cases": [
    {
      "path": "lfz/test_dump.lfz",
      "name": "debug_scope_stdout_golden",
      "expect": {
        "stdout": "test_dump.lfz.(top).alpha: 2\n..."
      }
    }
  ]
}
```

- 字段名：**`expect.stdout`**（`string`，UTF-8）。本轮**不新增** `expect.stderr`/`expect.exit`（stderr/exit 留给外部 harness）。
- `expect.stdout` 可出现在：
  - 已自动发现的 `.lfz` 条目：**attach**，`name` 可选；**不得增加总数**；
  - `fixtures/` 下的显式文件：按既有规则新增用例。
- 同一 `path` 出现多条清单：环境错误（exit 2），避免歧义。
- `expect.stdout` 与 `expect.error` 可同时出现；比较顺序见 §5.6.3。
- `stdout` 非字符串 → 清单非法，exit 2（与非法 `expect.error` 同类）。

#### 5.6.2 比较规则

- 捕获的是**解释器正常的程序 stdout 通道**（`print`、调试日志），**不是** runner 报告/JSON 输出。
- `lfz test` 非 `--json`：有 `expect.stdout` 的用例，程序 stdout 被捕获并**不回显**到报告流；无该字段的用例保持原样直通。
- `lfz test --json`：仍须捕获同一“逻辑 stdout”并比较；runner 自己的 JSON 仍为 **stdout 唯一一行**；程序输出不得混入。若 CLI 的 `--json` 会把 `print`/调试行重定向到 stderr，runner 必须在用例执行层关闭该重定向（或改用捕获 sink），保证比较对象是逻辑 stdout。
- 编码/字节：期望字符串按 UTF-8 编码；实际 stdout 必须为合法 UTF-8；**逐字节完全相等**，包括结尾 `\n`、`\r\n`、空格；不做 trim、不做换行归一、不做 BOM 处理。空字符串 = 0 字节。
- 只比较该用例产生的 stdout；不跨用例累积。
- 捕获失败/宿主失败 → `ERROR`（exit 2）。

#### 5.6.3 判定优先级

1. 先按既有规则判定加载/解析/运行错误与 `expect.error`：
   - 期望错误类不符 / 非断言错误 → 既有 `ERROR`；
   - `assert` 失败 → 既有 `FAIL`。
2. 若错误判定为 PASS 或 FAIL，且存在 `expect.stdout`：再比较 stdout；
   - 不等 → `FAIL`（计入 `failed`，**不是** `errored`）；
   - 相等 → 维持原判定。
3. 若错误判定为 `ERROR`，先报 ERROR；stdout 细节可作为附加信息，不改变 verdict。
4. 无 `expect.stdout`：行为与 v1 完全一致（不捕获、不比较、计数不变）。

#### 5.6.4 失败输出（人类可读，必须）

```
FAIL   debug_scope_stdout_golden  (tests/lfz/test_dump.lfz:stdout)
  stdout 不匹配
    期望 128 字节：
      test_dump.lfz.(top).alpha: 2\n...
    实际 127 字节：
      test_dump.lfz.(top).alpha: 2\n...
    首个差异：字节偏移 57（期望 0x0A，实际 0x20）；行 3 列 9
```

- 必须包含：用例名、path、期望/实际**字节数**、首个差异**字节偏移**、期望/实际该字节（或 EOF）、对应行/列（按 UTF-8 解码后计算；无法定位则省略行列）。
- 转义：`\n` `\r` `\t` 显示为转义；不可打印字节显示 `\xNN`；正常 UTF-8 文本原样显示。
- 超长：每侧最多显示首个差异前后各 2048 字节，前后加 `...`；**不得**因截断影响比较结果。
- `--json`：stdout 失败时，该 case 的 JSON 对象可附 `stdout_diff: { "offset": N, "expected_bytes": E, "actual_bytes": A }`；必需字段与顺序不变；详细文本写 stderr。若 tooling 选择不加字段，至少保证人类输出与计数正确。

#### 5.6.5 回归与兼容

- 旧 157 条清单全部无 `expect.stdout` → 行为/计数不变。
- attach 条目不改变 `total`；`total` 只数“自动发现文件 + 清单新增 case”。
- 建议 tooling 单测：
  - 匹配/不匹配/空串/尾换行差异/首个差异偏移；
  - attach 不增计数；
  - `--json` 下 stdout 单行且计数正确；
  - 无 `expect.stdout` 的旧用例 zero diff；
  - 非法 `stdout` 类型 exit 2。

---

## 6. 硬问题 / 未覆盖 / 需支持

### 6.1 硬问题（按优先级）

1. ~~runner stdout 缺口~~ → **已裁定方案 A**；剩余风险是 tooling 实现细节（`--json` 下的逻辑 stdout 捕获、attach 计数）。以 §5.6 为验收契约。
2. **sortviz 基线失效（应用验收）**：归 app-dev 重建 V2 golden；test-engineer 只消费结果，不修改脚本/golden；verifier 复核。
3. **`;;` 零命中口径**：排除 `docs/spec`、`docs/guide/errors.md`、历史报告；`src` 只允许 `#[cfg(test)]`；`tests/**` 负例允许。建议在 ADR/报告写死命令。
4. **`single_semi` 名称漂移**：旧 `syntax_single_semicolon` 在 v2 是“未闭合范围”，只改 `name` 不改 `expect.error`，否则会误以为“单 `;` 仍非法”。
5. **模块执行路径差异**：`lfz test` 走 `eval_graph_traced`（可执行 import/export），`lfz run` 仍报 `模块执行尚未启用`。enum 导入/T33/T16 只能在 `lfz test` 验证；外部 harness 若需模块，必须调用 `lfz test` 而非 `run`。
6. **`;;` 迁移消息的断言位置**：`cases.json` 只能断类名；消息/span 进外部 harness；不要为它扩 `expect.stderr`。
7. **旧 `;;` 文档 REPL 示例**：`docs/guide/records-csv.md` 的 `;;` 在 REPL 中展示“失败不发布”；v2 应改 `print(x)` 或合法范围，不能只把 `;;` 换 `;`（单 `;` 在 REPL 是未闭合）。

### 6.2 未覆盖（本轮明确不做）

- **不写任何测试/源码/文档**（任务约束）；所有“通过”均为计划目标，不是结果。
- **不跑 LFZ 候选**（只读 grep/文件盘点）；229/56 等数字来自既有 STATUS，未在本轮复验。
- **不验证 Rust 内部**（label 预计算/零分配/Barrier 热路径）——owner core/runtime，R 类。
- **不验证性能**（T25/T36）——perf-engineer。
- **不验证 Linux/Windows 差异、PTY REPL 细节**——verifier / 既有 t20。
- **不替 verifier 下验收结论**。

### 6.3 需 team-lead 协调

1. tooling-dev：按 §5.6 实现 `expect.stdout` + `formatter.rs`/`cli.rs`/`t14/t16b/t21` 重写；可选一键 wrapper。
2. app-dev：sortviz/life 改写 + `verify_sortviz.py` 新基线（不由 test-engineer 接管）。
3. ai-dx-engineer：02_basics + SKILL/VERIFICATION/prompt 重写与实跑。
4. docs-writer / ppt-presenter：指南/HTML/QA 口径。
5. language-architect：确认 `switch` 仅标量（float 不算）、enum 遮蔽、`case m.E` 错误类等边界（已写在 V2-contract，若无歧义则无需新 ADR）。

---

## 7. 简报

- **文件数**：37 个（测试资产 10、`src` 10、`app`/`examples` 6、指南/skill/PPT 11）；另有 `docs/spec` 与历史报告按规则保留。
- **默认集 248**：43+29 旧自动 + 4 新自动 + 157 旧清单 + 15 新负例；3 条 `expect.stdout` attach 不增计数。
- **硬问题**：tooling 实现 `expect.stdout` 的 `--json` 捕获/attach 计数；sortviz 基线归 app-dev；grep 零命中口径；`single_semi` 语义漂移；`lfz test`/`lfz run` 模块路径不同。
- **建议顺序**：contract 冒烟 → 快照 229 → runtime 停写后重写 `test_dump` → 暂存 4 正向文件 → 15 负例入清单 → 外部补充 harness → Rust/CLI → sortviz/示例/文档 → 候选冻结 + 全量 + verifier。
- **未覆盖**：未写代码、未跑 LFZ、未验 Rust/性能/Linux，未替 verifier 下结论。
