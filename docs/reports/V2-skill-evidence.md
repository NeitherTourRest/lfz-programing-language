# V2 Skill / AI 指南实测证据（ai-dx-engineer）

> 日期：2026-12-04（候选02 刷新）
> 范围：`.opencode/skills/lfz-programming/{SKILL.md,README.md,VERIFICATION.md,prompt-template.md}`、`docs/guide/ai/README.md`、`docs/guide/ai/examples/02_basics.lfz`、`docs/guide/ai/examples/07_v2_features.lfz`。
> 性质：**指南可运行性证据**。不是学生/AI 班测，不宣称 Agent 防错率、学习收益或性能。V2 Agent 对照未跑。
> **当前有效候选 = candidate-02（最终）**；candidate-01 证据保留在 §9，不删除、不覆盖。

## 1. 候选与基线

| 项 | 值 |
|---|---|
| 候选 | 已发布 `dist/lfz.exe`（V2.0.0，最终） |
| 大小 | 1,488,384 B |
| SHA-256 | `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`（dist 复跑前后一致） |
| `--version` | `lfz 2.0.0`（stdout，exit 0） |
| 官方回归 | Rust **825/825**（串行/默认并行）；黑盒 **248/248**；旧 229 零回归（`test_dump` ERROR→PASS） |
| spec | `docs/spec/V2-contract.md` v2.0.2 + `syntax.md` §31–§33 + `semantics.md` §3.6/§31–§33 |
| 原始流水 | 提交版即本报告（发布前 transcript 位于已清理的 `Temp/`；当前可复跑命令见 §2、§10） |
| 历史候选 | candidate-01：`FA351B1D…1552`（历史路径已随 `Temp/` 清理，见 §9） |

## 2. 示例文件（check/run）

命令模板：

```powershell
$exe = (Resolve-Path 'dist/lfz.exe').Path
& $exe check <file>;  "check-exit=$LASTEXITCODE"
& $exe run   <file>;  "run-exit=$LASTEXITCODE"
```

> 以下 7 个示例已在 **candidate-02** 全部复跑；输出与 candidate-01 逐字节一致（`--version` 除外：`lfz 2.0.0`）。

| 文件 | check | run | 关键 stdout |
|---|---|---|---|
| `01_hello.lfz` | 0 | 0 | `Hello, LFZ!` |
| `02_basics.lfz`（重写） | 0 | 0 | `02_basics.lfz.(top).name: LFZ` / `count: 4` / `grade: high` + 原 print 行 |
| `03_students.lfz` | 0 | 0 | 原输出不变（ranking / members / average / top） |
| `04_wordcount.lfz` | 0 | 0 | 原输出不变（total=13, distinct=8 …） |
| `05_find_index.lfz` | 0 | 0 | `findIndex witnesses passed` |
| `07_v2_features.lfz`（新增） | 0 | 0 | `rows: [...]` / `total: 5` / `已付款` / `未知(refunded)` / `10` / `0` … |
| `06_find_index_budget.lfz` | 0 | **2** | 设计如此：需 `--max-steps 10000`，`ExecutionLimitError` 不被 `attempt` 吞 |

`02_basics.lfz` 已从旧 `;;` 快照重写为两段 `; … ;` 写入日志；输出中 **ASCII 冒号 + 空格**（V2），不再有 v1 全角冒号快照。

`07_v2_features.lfz` 的完整输出：

```text
07_v2_features.lfz.(top).rows: [{amount: 6, status: "paid"}, {amount: 7, status: "pending"}]
07_v2_features.lfz.(top).total: 5
已付款
未知(refunded)
10
0
paid
3
true
5
[{amount: 6, status: "paid"}, {amount: 7, status: "pending"}]
```

## 3. 正例：V2 语义（candidate-02 复跑）

| 用例 | 断言 | 实测 |
|---|---|---|
| `probe_features.lfz` | 范围内 `a`/`b`/`rows` 记账；函数内写 `total` 不记账；enum/switch/命名实参正确 | exit 0；`a: 10`、`b: 21`、`rows: [[0, 7]]`；**无 `total` 日志** |
| `a1_plain` vs `a1_scoped` | A1 透明：加/删 `;` 除日志外 stdout 一致 | 两者均输出 `6` / `done`；scoped 多 `a1_scoped.lfz.(top).total: 6` |
| `early_return.lfz` | `return` 穿出范围不打印；正常闭合打印 | `find([7])` 零日志；`find([])` 打印 `early_return.lfz.(fn find).hit: 9` |
| `-e` 多行源码 | 伪文件名 `<command>` | `<command>.(top).x: 2` + `2`，exit 0 |
| `run --json` | 调试行走 stderr；stdout 单行 JSON | stdout `{"ok":true}`；stderr 含 print 与日志；exit 0 |
| `check` 含范围文件 | 零输出、不求值 | exit 0，stdout/stderr 空 |
| `v2_baseline.lfz` | V2 最小基线 | exit 0；`a: 红`、`seen: 2`、`b: 未知`；随后 `红/未知/2` |

## 4. 负例（candidate-02 复跑；消息逐字符匹配 frozen spec）

> 24 条负例全部在 candidate-02 重跑，全部 exit 2，消息与 candidate-01 一致。

| 场景 | 类 | 实测消息 | exit |
|---|---|---|---|
| `let x = 1 ;` | `SyntaxError` | `调试分号 ';' 必须独占一行` | 2 |
| `;;` | `SyntaxError` | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` | 2 |
| 只有开启 `;` | `SyntaxError` | `调试范围未闭合：缺少配对的 ';'` | 2 |
| 块内 `enum` | `SyntaxError` | `枚举声明只能出现在模块顶层` | 2 |
| `enum E { A = 1 }` | `SyntaxError` | `枚举成员值必须是字符串字面量` | 2 |
| `E = 1` | `TypeError` | `不能重新赋值枚举 'E'` | 2 |
| `E.A = "x"` | `TypeError` | `枚举 'E' 的成员不可修改` | 2 |
| switch 无匹配无 default | `ValueError` | `switch 没有匹配的 case，且缺少 default（值：9）` | 2 |
| switch 零分支 | `ValueError` | `switch 没有匹配的 case，且缺少 default（值：1）` | 2 |
| case 重复 | `ValueError` | `switch 的 case 值重复：1` | 2 |
| switch 非标量 | `TypeError` | `switch 的被匹配值必须是 int / string / bool / nil，得到 array` | 2 |
| switch 分支 `break` | `SyntaxError` | `switch 不会贯穿，不需要 break` | 2 |
| `default` 非最后 | `SyntaxError` | `switch 的 default 必须位于最后且至多一个` | 2 |
| `case a + 1` | `SyntaxError` | `case 值必须是常量` | 2 |
| 命名后位置实参 | `SyntaxError` | `命名实参必须写在位置实参之后` | 2 |
| 命名重复 | `SyntaxError` | `命名实参名重复：'a'` | 2 |
| 形参重名 | `SyntaxError` | `参数名重复：'a'` | 2 |
| 内置命名实参 | `TypeError` | `内置函数 max 不支持命名参数` | 2 |
| 未知命名参数 | `TypeError` | `函数 f 没有名为 'c' 的参数` | 2 |
| 位置+命名撞同一形参 | `TypeError` | `参数 'a' 被重复指定` | 2 |
| 管道末参冲突 | `TypeError` | `管道注入的参数 'b' 已被显式指定` | 2 |
| 命名后缺参 | `TypeError` | `函数 f 期待 2 个参数，得到 1；缺少：b` | 2 |
| `_` 作命名值 | `SyntaxError` | `占位符 '_' 不能作为命名实参的值` | 2 |
| `jsonStringify(E)` | `ValueError` | `JSON 编码失败：不支持函数或结构体定义`（沿不可序列化值规则） | 2 |

脚本自动重跑时，`-e` 首轮因 PowerShell `Start-Process` 把多行 CODE 拆成多个实参而 usage 失败（exit 2）；改为直接 `& $exe -e $code` 后 `<command>.(top).x: 2` / exit 0。该失败是**测试脚本调用方式**，不是产品缺陷，已在 `transcript.txt` 中修正。

## 5. app-dev 反馈：`;;` 机械替换反例（关键）

app-dev 在候选01 报告：`SKILL.md` 旧 L2 仍用 `;;`、期望输出仍是 v1 全角冒号快照、§8 仍写“打印变量用 `;;`”。该反馈已修正：`SKILL.md` L2 与 `docs/guide/ai/README.md` 同步重写，§8 清单改为 V2 规则。

app-dev 当时的复跑结果（历史；探针源与记录见 `app/DEV_RECORD.md` §9.7 / `docs/reports/V2-app.md`）：

```text
> lfz.exe check <skill-l2-mechanical.lfz>   # app-dev 探针
check-exit=0
> lfz.exe run <skill-l2-mechanical.lfz>
hello, LFZ
7 / 2 = 3.5
div(7, 2) = 3
-7 % 3 = 2
round(2.5) = 2
round(3.5) = 4
grade = high
run-exit=0
```

结论（已写入 `SKILL.md` §4.7-A0、§6.10.2、§8 清单，README/prompt 同步）：

- **`; … ;` 不是 `;;` 的替代品**。`;;` 打印“当前可见变量快照”；`; … ;` 只记录“范围内数据写入”。
- 把 `;;` 机械换成两行孤立 `;`：**check/run 均 exit 0，但快照静默消失**（`name`/`count`/`grade` 一行都不打印）。
- 打印**已有变量**用 `print(x)`；只有要观察一段代码的写入时，才把 `;` 放到该段前后并接受输出变化。
- 证据：`app/DEV_RECORD.md` §9.7（已提交）与 `docs/reports/V2-app.md`（app-dev 原始记录）；候选02 独立复跑记录见本报告 §10。发布前 transcript 位于已清理的 `Temp/`，不再作为链接目标。

## 6. 旧 `;;` 残留审计

命令：

```powershell
git grep -n ';;' -- .opencode/skills/lfz-programming docs/guide/ai
```

结果：**55 处命中，全部为迁移说明或负例**（“旧 `;;` 已删除”“`';;' 已废弃…`”“不要机械替换”“旧 dump”），**没有一处是正向示例或期望输出**。`docs/guide/ai/examples/*.lfz` 中 `;;` 命中数为 **0**。

- `02_basics.lfz`：已重写为 `; … ;`。
- 其它示例：无 `;;`。
- 历史报告 `docs/reports/T30-*`、`tests/evidence/*`：不改写（v1 语义，已被 V2 取代）。

## 7. diff 检查

```powershell
git -c core.whitespace=cr-at-eol diff --check
git diff --check -- .opencode/skills/lfz-programming docs/guide/ai docs/reports/V2-skill-evidence.md
```

结果见 §8 收工记录（应 exit 0；若默认 `diff --check` 对历史 `-text` 文件报 CR-at-EOL，使用 `-c core.whitespace=cr-at-eol`，与既有 T30 口径一致）。

## 8. 未覆盖 / 限制

- **未跑 V2 Agent 对照**：没有新学生会话、没有新旧指南同题对照，因此不宣称 Agent 收益、防错率、学习曲线改善。
- 未重跑 R304 / 性能基准，未验证 Linux；候选02 只用于指南示例实跑。
- 负例只覆盖 SKILL 中列出的常见错误，不是 parser/evaluator 全量测试；全量测试属于 test-engineer/verifier。
- 本报告是作者实跑证据，不代替 verifier 的独立验收。

## 9. 历史：candidate-01 证据（2026-12-04，保留）

> 以下为最终候选冻结前的 candidate-01 记录，**不覆盖、不改写**；当前有效证据见 §1–§8。

| 项 | 值 |
|---|---|
| 候选 | candidate-01（历史；路径 `Temp/V2/candidate-01/lfz.exe` 已随 `Temp/` 清理） |
| 大小 | 1,484,288 B |
| SHA-256 | `FA351B1D3F0543D5CF478E2AAD087B4070722AC9403A2E2106D55AA1619A1552` |
| `--version` | `lfz 1.4.0`（版本号尚未 bump，行为为 V2） |
| 原始流水 | 历史 transcript 已随 `Temp/` 清理；结论保留于本文 |

- candidate-01 上同样完成 7 示例（`01`–`05`、`07` check/run exit0；`06` check0、run exit 2）与 24 条负例（全部 exit2、消息匹配 spec）。
- 候选02 复跑结果与之逐字节一致（`--version` 除外）；因此 V2 指南内容不依赖单一候选字节。
- candidate-01 的 A1 透明、`-e` 伪名、`--json` 通道、`check` 零输出结论同样在候选02 复验通过。

## 10. 发布后 dist 复跑（2026-12-06）

> 目的：`Temp/` 清理后，确认当前发布产物 `dist/lfz.exe` 可直接执行 AI 示例；不改历史数字。

- 候选：`dist/lfz.exe`，`--version` = `lfz 2.0.0`（exit 0），1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`（复跑前后一致）。
- 命令模板：`dist\lfz.exe check <file>` / `dist\lfz.exe run <file>`。

| 文件 | check | run | 备注 |
|---|---|---|---|
| `01_hello.lfz` | 0 | 0 | `Hello, LFZ!` |
| `02_basics.lfz` | 0 | 0 | 写入日志输出与候选02 一致 |
| `03_students.lfz` | 0 | 0 | 原输出不变 |
| `04_wordcount.lfz` | 0 | 0 | 原输出不变 |
| `05_find_index.lfz` | 0 | 0 | `findIndex witnesses passed` |
| `07_v2_features.lfz` | 0 | 0 | `rows`/`total`/enum/switch/命名实参输出一致 |
| `06_find_index_budget.lfz` | 0 | **2** | `--max-steps 10000`，`ExecutionLimitError: 执行步数预算已耗尽`（设计如此） |
| 负例：`#42` + `let x = 1` + `;;` + `print(x)` | — | **2** | `SyntaxError: ';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` |

结论：dist 与候选02 行为一致（`--version` 均为 2.0.0）；7 个示例中 6 个成功、`06` 按设计报 `ExecutionLimitError`；负例 `;;` 按 spec 拒绝。原始命令/输出可在仓库根目录按上表复跑。
