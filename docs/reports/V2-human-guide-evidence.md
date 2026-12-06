# V2 人类向指南证据（候选 02）

> 日期：2026-12-04
> 负责人：docs-writer
> 范围：`README.md`、`docs/guide/{README,reference,tutorial,records-csv,errors,line-processing,lfz-tutorial.html}`、`examples/life.lfz`。
> **发布后补记（2026-12-06）**：本报告是候选 02 的实跑快照；发布后 `dist/lfz.exe` 已替换为 V2.0.0（候选 02，`7088db02…`）。报告中“未改 dist”均指证据采集时状态。
> 结论：当前人类向文档与示例已绑定**最终候选 02**；69 次示例复跑结果与候选 01 **逐字节一致**。旧 `;;` 仅保留在迁移说明/负例/历史语境。**未测量 V2 性能或 Agent 收益，未改动 `dist/lfz.exe`。**

## 0. 候选历史（旧记录保留）

- **candidate-01（历史）**：`Temp/V2/candidate-01/lfz.exe`，1,484,288 bytes，SHA-256 `FA351B1D3F0543D5CF478E2AAD087B4070722AC9403A2E2106D55AA1619A1552`，`--version` 为 `lfz 1.4.0`。其 69 次示例原始日志保留在 `Temp/V2-docs/{readme,guidereadme,reference,tutorial,html,examples,probe}/`、`Temp/V2-docs/{life,repl,test-summary}.out|err`；本报告不覆盖、不改写这些旧日志。
- **candidate-02（当前）**：见下节。旧候选结果仅作历史，不作为当前候选结论。

## 1. 候选

| 项 | 值 |
|---|---|
| 路径 | `Temp/V2/candidate-02/lfz.exe` |
| 大小 | 1,488,384 bytes |
| SHA-256 | `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39` |
| 跑前/跑后 | 一致（§7） |
| `lfz --version` | `lfz 2.0.0`（stdout，exit 0） |
| `lfz --help` | 含“调试范围（v2）”一节：`;` 必须独占一行；打印格式 `文件名.(作用域).变量名: 值` |
| 官方回归 | Rust **825/825**（串行/默认并行）、黑盒 **248/248**；见 [`V2-candidate-02.md`](V2-candidate-02.md) |

## 2. 全量测试

命令（项目根）：

```powershell
& .\Temp\V2\candidate-02\lfz.exe test
```

结果：

```text
汇总：共 248 个用例，通过 248，失败 0，错误 0
exit 0
```

原始日志：`Temp/V2-docs/candidate-02/test-summary.out`、`test-summary.err`。
与 candidate-01 的 `Temp/V2-docs/test-summary.out|err` **逐字节一致**。

## 3. 示例实跑汇总（候选 02）

共 **69 次**核心示例运行（不含 `lfz test`）：**66 次 exit 0**，3 次为文档明确展示的预期失败。

| 来源 | 运行数 | 结果 | 原始目录/文件 |
|---|---|---|---|
| `README.md` | 1 | 1×exit 0 | `Temp/V2-docs/candidate-02/readme/` |
| `docs/guide/README.md` | 6 | 6×exit 0 | `Temp/V2-docs/candidate-02/guidereadme/` |
| `docs/guide/reference.md` | 8 | 8×exit 0 | `Temp/V2-docs/candidate-02/reference/` |
| `docs/guide/tutorial.md` | 23 | 22×exit 0；`tut12` 预期 `AssertionError` exit 2 | `Temp/V2-docs/candidate-02/tutorial/` |
| `docs/guide/lfz-tutorial.html` | 27 | 26×exit 0；`ex23` 预期 `TypeError` exit 2 | `Temp/V2-docs/candidate-02/html/` |
| `examples/life.lfz` | 1 | exit 0 | `Temp/V2-docs/candidate-02/life.out` |
| `docs/guide/records-csv.md` REPL 片段 | 1 | 预期 `TypeError` exit 2 | `Temp/V2-docs/candidate-02/repl.out` / `.err` |
| A1 透明性对照（加/删 `;`） | 2 | 均 exit 0；非日志输出逐字节一致 | `Temp/V2-docs/candidate-02/probe/a1_*.lfz` |

> HTML 的 27 个 `#42` 代码块抽取为 `ex00`–`ex26`；另用 `debug.lfz` 精确复跑 4.1 的示例。`ex20`/`ex21` 为模块对，`ex24`/`ex25` 使用 `Temp/V2-docs/html/orders.csv`。
> 额外还复跑了 11 条负例/探针（`legacy`、`pitfalls`、`switch_nomatch`、`switch_dup`、`named_builtin`、`named_unknown`、`named_order`、`enum_rebind`、`enum_missing` 等），退出码符合预期；日志在 `Temp/V2-docs/candidate-02/probe/`。
> 复跑沿用 `Temp/V2-docs/{readme,guidereadme,reference,tutorial,html,examples}/` 中抽取的同源文件，新输出写入 `Temp/V2-docs/candidate-02/`；因此错误信息中的相对路径与旧日志一致，可直接逐字节比较。

### 3.1 与 candidate-01 的逐字节比较

比较脚本：`Temp/V2-docs/compare-candidate-01-02.py`（读取旧日志与新日志的 `.out`/`.err`）。

```text
compared 200 files; diffs 0
```

即：所有同名旧/新日志（核心示例、精确命名示例、`check`、负例探针及 `lfz test`）共 200 个文件与 candidate-01 **逐字节一致**。无差异需报告。

## 4. 关键输出（候选 02，逐字）

### 4.1 `docs/guide/README.md` / `reference.md`：调试范围

```powershell
& .\Temp\V2\candidate-02\lfz.exe run .\Temp\V2-docs\examples\v2_guide.lfz
```

```text
v2_guide.lfz.(top).total: 10
10
exit 0
```

`reference.md` 的 `ref_debug.lfz` 输出（`Temp/V2-docs/candidate-02/examples/ref_debug.out`）：

```text
ref_debug.lfz.(top).total: 10
10
```

### 4.2 `enum`

```powershell
& .\Temp\V2\candidate-02\lfz.exe run .\Temp\V2-docs\examples\ref_enum.lfz
```

```text
paid
enum
2
true
exit 0
```

### 4.3 `switch`

```powershell
& .\Temp\V2\candidate-02\lfz.exe run .\Temp\V2-docs\examples\ref_switch.lfz
```

```text
已付款
未知
exit 0
```

`switch` 负例（`Temp/V2-docs/probe/switch_nomatch.lfz`）：

```text
ValueError: switch 没有匹配的 case，且缺少 default（值：9）
exit 2
```

重复 case（`Temp/V2-docs/probe/switch_dup.lfz`）：

```text
ValueError: switch 的 case 值重复：1
exit 2
```

### 4.4 命名实参

```powershell
& .\Temp\V2\candidate-02\lfz.exe run .\Temp\V2-docs\examples\ref_named.lfz
```

```text
12
10
exit 0
```

内置拒绝命名实参（`Temp/V2-docs/probe/named_builtin.lfz`）：

```text
TypeError: 内置函数 len 不支持命名参数
exit 2
```

### 4.5 教程 Step 9 / 15 / 16

```powershell
& .\Temp\V2\candidate-02\lfz.exe run .\Temp\V2-docs\examples\s9.lfz
& .\Temp\V2\candidate-02\lfz.exe run .\Temp\V2-docs\examples\s15.lfz
& .\Temp\V2\candidate-02\lfz.exe run .\Temp\V2-docs\examples\s16.lfz
```

`s9.lfz`：

```text
s9.lfz.(top).alpha: 2
s9.lfz.(top).beta: two!
done
```

`s15.lfz`：

```text
已付款
未知(refunded)
true
2
```

`s16.lfz`：

```text
12
10
5
```

### 4.6 HTML 单页教程 4.1

```powershell
& .\Temp\V2\candidate-02\lfz.exe run .\Temp\V2-docs\html\debug.lfz
```

```text
debug.lfz.(top).alpha: 2
debug.lfz.(top).beta: two!
done
exit 0
```

### 4.7 `examples/life.lfz`

```powershell
& .\Temp\V2\candidate-02\lfz.exe run .\examples\life.lfz
```

末尾输出（完整 stdout 见 `Temp/V2-docs/candidate-02/life.out`）：

```text
life.lfz.(top).expected: 5
life.lfz.(top).actual: 5

[OK] 自校验通过：滑翔机 4 代后平移 (1, 1)
exit 0
```

### 4.8 `check`（只解析、不求值）

对 `v2_guide`、`ref_debug`、`ref_enum`、`ref_switch`、`ref_named`、`s9`、`s15`、`s16`、`debug` 各跑：

```powershell
& .\Temp\V2\candidate-02\lfz.exe check <file>
```

9/9 exit 0，stdout 与 stderr 均为空（`Temp/V2-docs/candidate-02/examples/*.check.out|err`，长度 0）。

### 4.9 A1 透明性

同一循环程序加/删调试范围：

```text
a1_plain.lfz  exit 0
a1_debug.lfz  exit 0
非日志 stdout 逐字节一致：NON_LOG_OUTPUT_IDENTICAL
```

`a1_debug.lfz` 日志：

```text
a1_debug.lfz.(top).total: 3
a1_debug.lfz.(top).i: 3
3
```

原始文件：`Temp/V2-docs/probe/a1_plain.lfz`、`a1_debug.lfz`。

## 5. 迁移/负例证据

旧 `;;`（`Temp/V2-docs/probe/legacy.lfz`）：

```text
SyntaxError: ';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合
exit 2
```

同行 `;`（`Temp/V2-docs/probe/pitfalls.lfz`）：

```text
SyntaxError: 调试分号 ';' 必须独占一行
exit 2
```

## 6. `;;` 残留审计

检查命令：

```powershell
git grep -n -- ';;' -- README.md docs/guide examples
```

结果分类：

- **迁移说明/负例**：`docs/guide/README.md`、`reference.md`、`tutorial.md`、`records-csv.md`、`errors.md`、`lfz-tutorial.html` 中的“已废弃”说明与报错示例。
- **历史记录**：`README.md` 的 `v1.2.1` 里程碑行，已标注“v1 `;;`”与“v2 已废弃”。
- **未改**：`docs/guide/ai/**` 属 ai-dx-engineer 的 AI 指南范围，本轮未修改（由该 owner 同步）；`docs/reports/T30-*` 等历史证据不改写。

未发现仍把旧 `;;` 当作当前可用语法的示例。

## 7. 范围与限制

- 只改人类向文档、`examples/life.lfz`、本证据与本人 STATUS/JOURNAL；未改 `src/`、`tests/`、`docs/spec/`、需求/看板、AI skill、PPT、`app/`。
- 证据快照时 `dist/lfz.exe` 仍为 T30 候选 02（SHA `E7C2CD40…CEA8194`）；发布后已替换为 V2 候选 02（`7088db02…`）。
- 未测量 V2 性能，未声明 Agent 收益；R-304 未在 V2 候选重跑。
- 示例证据是“当前候选上的行为”，不替代 verifier 的独立验收。
- 候选 02 的 `lfz --version` 已是 `lfz 2.0.0`；candidate-01 的 `lfz 1.4.0` 仅保留在 §0 历史。

## 8. diff-check

```powershell
git -c core.whitespace=cr-at-eol diff --check -- README.md docs/guide/README.md docs/guide/errors.md docs/guide/lfz-tutorial.html docs/guide/line-processing.md docs/guide/records-csv.md docs/guide/reference.md docs/guide/tutorial.md examples/life.lfz
# exit 0
```

默认 `git diff --check` 会对 `.gitattributes` 标记 `-text` 的 CRLF 指南（`docs/guide/{README,errors,reference,tutorial}.md`）报 CR-at-EOL；逐行 `[ \t]+$` 检查为 **0** 个真实行尾空格/TAB。未做换行转换，避免改动这些文件的全部字节。
