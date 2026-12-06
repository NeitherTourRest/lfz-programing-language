# T30 设计提案：可检查的记录任务与 CSV→JSON 快路径

> 状态：**待用户确认的提案；非 LFZ 规范、非已实现功能**。提出人：team-lead，2026-12-03。确认后由 language-architect 将语法与语义定稿到 `docs/spec/`，再按所有权实施。本提案只负责设计选择，不授权改动现有测试或旧性能门槛。

## 1. 故事、目标与边界

一句话：**LFZ 的订单报表任务在源码里显式展示所依赖的数据字段，错误尽早指出字段与行号；对大量 CSV 记录可走不构造全量对象的单遍聚合路径，输出确定性的 JSON。**

- 现有 `#42` 标记语言身份，`;;` 输出现场变量；本轮不重新包装已有功能为“新亮点”。
- 两个独立主张：**防错**要用同任务 Agent 盲测证实；**性能**要以同输入同输出的 Python 标准库对照证实。任一主张失败不使另一主张“自动通过”。
- 第一版无需迁就历史语法；但现有测试不删除、不改弱断言，旧 R304 仍用冻结协议验收。
- 解释器只用 Rust std。CSV/JSON 基准不调用 Python/pandas 代 LFZ 工作。

## 2. 实现路线比较

| 路线 | 效果 | 代价 | 裁决 |
|---|---|---|---|
| A：纯文档/普通 `readFile`+`split` | 小，容易交付 | 无法正确处理引号/字段中换行，不能合理声称 CSV 性能 | 不选 |
| B：为订单报表添加整套 DSL/SQL/静态类型系统 | 故事强，代码短 | 新语言子系统，首版风险及可复核范围过大 | 不选 |
| **C：检查型记录解构 + 共享 CSV 解析器 + 单遍聚合内置** | 防错语法与数据快路径各自可验证，两个用法共用 CSV 语义 | 三个小接口、前端与运行时都需要测试 | **建议采用** |

## 3. 防错语法：带基本类型的记录解构

概念示例（**当前不可执行**；须由 language-architect 定稿）：

```lfz
#42
let {region: string, amount: string, status: string} = row
let cents = int(amount)
```

- 新 `let` 形式只接受一个 `struct` 表达式。右侧只求值一次，所有字段存在且满足所声明基本类型后，**原子地**建立三个不可重绑定的局部变量；任一失败不残留半建立的变量。允许输入有额外字段。
- 第一版类型标签只考虑已有 `int/float/string/bool` 四种精确类型，不引入隐式转换、泛型或任意表达式；`nil`、array、struct 的类型约束留后续。重复绑定名或不支持类型标签为解析错误。
- 字段缺失用既有 `FieldError`，类型不符用 `TypeError`；诊断包含字段名、预期/实际类型与解构语句位置。带字段自身 span 更佳，但必须在规范中确定。
- CSV 字段原始值均为 `string`。`amount: string` 只验证输入形状；`int(amount)` 才负责十进制转换。**此语法不声称静态理解外部文件或保证金额合法。**
- `lfz check` 对本语法做词法/语法检查，但不执行文件 IO，也不能在静态阶段证明 CSV 字段确实存在。

## 4. 通用 CSV 接口与共享解析器

- 新 `csvRead(path)` 返回一组匿名 struct；首行是字段名，后续每行的每个字段按标题映射为 string。仅供小样例、Agent 盲测和等价性见证使用；**全量物化，不作为大数据性能卖点**。
- `csvRead` 与聚合快路径必须使用**同一个 Rust CSV 状态机**，不得一个宽松一个严格。输入为 UTF-8；支持逗号、双引号转义 `""`、引号内逗号/换行、LF/CRLF、末行无换行；拒绝重复/空标题、字段数不等、引号未闭合、引号后非法字符、非法 UTF-8。输入 BOM 及裸 CR 的处理由架构师显式定案，不能交给实现者猜测。
- 对格式错误报含物理行号/记录号的 `ValueError`；宿主读取失败按现有 IO 边界报 `IOError`。单条记录大小应有明确上限并在报告中公开，以防无限增长；上限需与现有 `forEachLine` 策略一致或给出理由。

## 5. 特化接口：单遍分组求和

概念示例（**当前不可执行**）：

```lfz
#42
let totals = csvGroupSum(
    {whereField: "status", equals: "paid", groupField: "region", sumField: "amount"},
    "orders.csv"
)
writeFile("summary.json", jsonStringify(totals))
```

- 精确功能：读取 CSV 标题并验证上述三个字段存在；每条记录先比较 `status == "paid"`，仅匹配者把十进制 `amount` 解析为有符号 i64，再按 `region` 字符串分组累加（溢出显式报错），返回 `{地区名: 合计金额}` 的匿名 struct。空输入（仅标题）返回 `{}`；未匹配记录的金额不解析。任意重复地区求和，输出交给既有 `jsonStringify` 以 UTF-8 键序稳定编码。
- 两参、数据末参；配置必须恰含 `whereField/equals/groupField/sumField` 四个字符串键，拒绝缺失/多余键和相同标题缺失。CWD 路径规则与 `readFile` 一致；不隐式写文件或启动进程。
- 实现必须**逐记录**解析和汇总，不创建整文件/全行 struct 数组；内存与“当前记录 + 不同分组数”有关，不可承诺任意输入恒定内存。是否允许用户在下一步扩展其它聚合，留到首轮测完后再决定。
- 名称、错误分类、字段比较规则、CSV 边界及预算/取消轮询由 language-architect 在定稿契约中裁决，本文不替代该权威。

## 6. 验证与停止条件

### 防错

1. 先锁定同一份订单转换/汇总题、可见指南、隐藏边界测试、每次尝试预算、Agent 型号/温度；随机分组或交叉顺序对照 **旧语法**（手动 `row.field`）与**新语法**（记录解构）。
2. 记录首次可运行率、字段误用数、功能正确率、运行次数、诊断定位；保留失败原文。旧 v2 的 8/8 与早期 2/8 不是同题对照，不得当因果证据。
3. 如果只多了一种写法而错误数不下降，报告“新增语法、未证实 Agent 防错收益”，不包装为已验证亮点。

### 性能

1. 固定 1 万/10 万/100 万条可重复 CSV 输入，含多分组、未匹配行、引号与 Unicode；LFZ 与 CPython 标准库 `csv.DictReader` + `dict` + `json.dumps(ensure_ascii=False, sort_keys=True)` 完全同题同输出。另测错误输入的一致性（不计性能）。
2. 预热、交替顺序、多轮中位数，分别报告整进程 wall、扣启动后净时间与峰值 RSS；测量输入哈希、程序源码、命令、stdout/文件字节、exit。Python 使用 stdlib，不用 pandas；LFZ 仍应通过既有 19 项 R304 和所有旧测试。
3. **不设先验“LFZ 一定追平”的结论**。达成可解释的接近 Python 数字才讲“性能特化”；否则如实披露与 Python 的差距，并以正确性/内存结果作产出，不改基准门槛追绿。

## 7. 实施边界与写者

- language-architect：`docs/spec/{syntax,semantics,interface-contract}.md` 与必要 ADR，冻结 CSV/解构语义。
- core-dev：`src/lexer.rs`、`src/parser.rs`、`src/ast.rs` 与前端单测。
- runtime-dev：`src/evaluator.rs`、`src/builtins.rs`、新 CSV 解析模块（按具体契约划所有权）与运行时单测。
- tooling-dev：必要 `src/lib.rs` 模块注册、CLI 保持既有语义、唯一构建协调。
- test-engineer：`tests/*.lfz`、`tests/REPORT.md`、覆盖矩阵；perf-engineer：`benchmarks/` 与性能报告；ai-dx-engineer：盲测；verifier：独立验收只读；docs-writer：用户指南；app-dev：示例应用。需求由 requirements-analyst 写入唯一 `REQUIREMENTS.md`。
- 本轮 **不修改**已有测试、旧性能基线或 T29 冻结证据。未获得用户对本提案的确认前不改权威规范及产品源码。
