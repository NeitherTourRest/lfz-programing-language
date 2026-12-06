# V2 特性速查（NEW 组专用；与当前 SKILL §6.10 同步）

> 读者：`NEW` 条件的受控学生 Agent。本页是当前 V2 `SKILL.md` 的**增量速查**，不替代完整指南；只允许使用完整 SKILL 与本页列出的语法。
> 事实源：`docs/spec/syntax.md` §31–§33、`docs/spec/semantics.md` §31–§33、`docs/spec/V2-contract.md`（v2.0.2）。
> 候选：`dist/lfz.exe`，`lfz 2.0.0`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`。示例与 SKILL §6.10 一致；历史实跑证据见 `docs/reports/V2-skill-evidence.md`（候选02/dist 复跑）。**本页不声称本轮运行过 LFZ。**

## 1. 30 秒速查

```lfz
#42
enum Status {
    Pending = "pending",
    Paid = "paid",
}

fn classify(s, strict) {
    switch s {
        case Status.Pending { "wait" }
        case Status.Paid { "ok" }
        default { if strict { fail("unknown status") } else { "?" } }
    }
}

let a = classify("pending", strict: true)
print(a)
```

要点：`enum` 成员是 string；`switch` 是表达式、首匹配、无贯穿、`default` 最后；命名实参 `strict: true` 只用于用户函数；**不要**在最终程序里留 `; … ;` 调试范围。

## 2. 调试范围 `; … ;`（替代旧 `;;`）

| 规则 | 写法/结果 |
|---|---|
| 开/闭 `;` 各**独占一行** | `;` 前只能有空白或行尾 `//` 注释；`let x = 1 ;`、`x = 1;;` 均 `SyntaxError` |
| 成对、同层 | 只开不闭，或块 `}`/EOF 先到 → `SyntaxError: 调试范围未闭合：缺少配对的 ';'` |
| 不建作用域 | 范围内 `let`/`var` 在闭合后仍可见；加/删 `;` 不改变结果（只多日志；`enum`/`import` 的位置规则除外，本题不涉及） |
| 只在闭合时打印 | 早退（`return`/`break`/`continue`）或运行期错误穿出 → **零日志** |
| 只记数据变量 | `let`/`var` 绑定、裸名重绑定、复合赋值、容器根名；不记 `fn`/`struct`/`enum`/`import` 名、形参/`for` 变量**绑定**、`self` |
| 静态范围 | 函数/lambda/方法体内的写入**不记到调用者**；被调函数自己开的范围照常打印 |
| 输出 | `<file>.(<scope>).<name>: <value>`；ASCII `: `；顺序 = 首次写入；同键一行取最后值 |
| 通道 | 同 `print`：stdout；`--json` 下 stderr（stdout 仍单行 JSON）；`check` 零输出 |

**本题最重要的一条坑**：`; … ;` 会把日志写到 **stdout**，而题面要求 stdout **恰好一行业务 JSON**。调试时可以用，**交付前必须删除整段 `; … ;`**；需要看变量用 `print`，同样要在交付前删除。旧 `;;` 在 V2 已删除，写了会 `SyntaxError`。

## 3. `enum`（string-backed）

```lfz
enum OrderState {
    Pending = "pending",
    Paid = "paid",
    Shipped = "shipped",
    Cancelled = "cancelled",
}
```

- **只能模块顶层**（直接位于 Program；不能进块/函数/`; … ;`），否则 `SyntaxError: 枚举声明只能出现在模块顶层`。
- 成员值必须是**非插值字符串字面量**；省略 `= "…"` 时值 = 成员名；成员名/值唯一。
- `E.M` / `E["M"]` → string；缺失 → `FieldError: 枚举 'E' 没有成员 'M'`。
- `type(E) == "enum"`；`str(E)` / `print(E)` → `<enum E>`；`len(E)` 成员数；`has("M", E)`；`E == E` 同一性。
- `E = …` / `E.M = …` → `TypeError`；不支持 `for x in E`、`keys/values/entries`、`del`、`jsonStringify(E)`。
- **导入的枚举**：先 `let E = m.E`，再 `case E.Member`；`case m.E.M` 是语法错。

## 4. `switch`（表达式、无贯穿）

```lfz
let out = switch status {
    case "paid" { "ok" }
    case "refund" { "refund" }
    default { "other" }
}
```

- 是**表达式**：可作语句、`let` 右值、函数尾表达式；不能作后缀基。
- 被匹配值只能是 `int`/`string`/`bool`/`nil`；array/struct/float → `TypeError`。
- 分支之间**必须换行**；`case` 值只能是 int/string/bool/nil 字面量或 `Enum.Member`；其它表达式 → `SyntaxError: case 值必须是常量`。
- `default` **至多一个、必须最后**；`switch x { }` 合法（但无匹配且无 `default` → `ValueError`）。
- **首匹配、无贯穿**：分支里不要写 `break`（`SyntaxError: switch 不会贯穿，不需要 break`）；`continue` 仍指向最近循环；`return` 正常穿出。
- 无匹配且无 `default` → `ValueError: switch 没有匹配的 case，且缺少 default（值：…）`；`case` 值重复 → `ValueError`（执行任何分支前检查）。
- 分支体各自新作用域；表达式值 = 选中块块值（空块 `nil`）。

## 5. 命名实参（仅用户函数 / lambda / 方法）

```lfz
fn clamp(n, lo, hi) {
    if n < lo { lo } else if n > hi { hi } else { n }
}
print(clamp(15, lo: 0, hi: 10))          // 10
print(15 |> clamp(_, lo: 0, hi: 10))     // 10：_ 占位置参数 n
```

- 文法：`f(位置..., 名字: 值, ...)`；**位置实参必须全部在前**；同一调用命名不得重复；形参不得重名。
- 名字按**精确形参名**绑定；未知 → `TypeError`；位置+命名撞同一形参 → `TypeError: 参数 '…' 被重复指定`；缺参 → `TypeError`（带 `缺少：…`）。
- **内置函数一律拒绝命名实参**：`TypeError: 内置函数 {name} 不支持命名参数`。
- `self` 隐式绑定；`self:` → `SyntaxError`；`_` 不能作命名实参的值。
- **求值顺序**：被调者 → 位置实参 → 管道表达式 → 命名实参；绑定失败时前面的副作用已经发生（不回滚）。
- **管道**：有 `_` → 左值替换到该位置；无 `_` → 注入最后一个形参，若已被位置/命名占用 → `PipeArgConflict`；零形参 → `ArgCount`。
- 插值内可用：`"${f(a: 1)}"` 合法；`"${x:>5}"` 仍是格式说明符；`"${f(a: 1):>5}"` 先调用再格式化。

## 6. 状态机写法要点（不提供整题答案）

1. 用 `enum` 列出全部状态与事件；`enum` 放模块顶层。
2. 外层 `switch state`，每个 `case` 里再 `switch event`；**合法迁移**返回目标状态字符串。
3. 每个内层 `switch` 用 `default` 处理**非迁移**：`strict` 为 true 时 `fail(...)`，为 false 时返回原 `state`。
4. `state` 不是已知状态时，外层 `default` 直接 `fail(...)`（非法 state 始终拒绝）。
5. 用命名实参调用：`nextOrderState(state, event, strict: true)`；不要把 `strict` 写成位置参数后又在后面跟命名参数。
6. `summarize*` 先验证每行是 struct、`state`/`event` 存在且为 string，再调用 `next*(..., true)`；任一行失败就拒绝整个输入。
7. 最终主程序只 `print(jsonStringify(summarize*(csvRead(argv()[0]))))`；不要留任何调试输出。

最小骨架（只示范嵌套 `switch` 与 `strict`，不是本题完整实现）：

```lfz
#42
enum State {
    A = "a",
    B = "b",
}

fn step(state, event, strict) {
    switch state {
        case State.A {
            switch event {
                case "go" { State.B }
                default { if strict { fail("no transition") } else { state } }
            }
        }
        case State.B {
            switch event {
                case "back" { State.A }
                default { if strict { fail("no transition") } else { state } }
            }
        }
        default { fail("invalid state") }
    }
}
```

## 7. 常见错误与修法（高频前置）

| 错误写法 | 结果 | 正确写法 |
|---|---|---|
| `enum` 写在函数/块/`; … ;` 内 | `SyntaxError: 枚举声明只能出现在模块顶层` | 移到模块顶层 |
| `case Status.Pending + "x"` | `SyntaxError: case 值必须是常量` | `case` 只放字面量或 `Enum.Member` |
| `case m.E.Member` | 解析期 `case 值必须是常量` | 先 `let E = m.E`，再 `case E.Member` |
| `switch` 分支里写 `break` | `SyntaxError: switch 不会贯穿，不需要 break` | 删掉 `break`；用 `return`/块值 |
| `default` 不在最后 / 多个 `default` | `SyntaxError` | 只保留一个且在最后 |
| `switch` 无匹配且无 `default` | `ValueError` | 加 `default` 或保证覆盖所有值 |
| `f(a: 1, 2)` | `SyntaxError: 命名实参必须写在位置实参之后` | 位置实参全部放前面 |
| `f(unknown: 1)` | `TypeError`（未知形参） | 用精确形参名 |
| `len(x, strict: true)` | `TypeError: 内置函数 len 不支持命名参数` | 内置只用位置实参 |
| `let x = 1 ;` / `x = 1;;` | `SyntaxError: 调试分号 ';' 必须独占一行` / `';;' 已废弃…` | `;` 独占一行、成对 |
| 只开 `;` 不闭合 | `SyntaxError: 调试范围未闭合：缺少配对的 ';'` | 在同一个块内闭合 |
| 最终程序里留 `; … ;` 或调试 `print` | stdout 多出日志行，业务 JSON 不再“恰一行” | 交付前删除所有调试输出 |

## 8. 交付前自检（V2 组）

- [ ] 第一行恰好 `#42` + 换行；一条语句一行；没有同行 `;`、没有 `;;`。
- [ ] `enum` 全部在模块顶层；成员值是字符串字面量；成员名/值唯一。
- [ ] `switch` 是表达式；`case` 值是常量/枚举成员；`default` 唯一且最后；没有 `break`；无匹配有处理。
- [ ] 命名实参只用于用户函数/lambda/方法；位置实参在前；`strict: true` 名字精确；没有给内置函数传命名实参。
- [ ] 最终程序**没有** `; … ;`、`;;`、调试 `print`；stdout 恰一行业务 JSON + 单个 LF。
- [ ] `summarize*` 对每行检查 struct、字段存在、字段 string；非法 state/事件/非法迁移按题面拒绝。
- [ ] 空 rows 返回两个 0；额外字段允许；没有隐式类型转换。
- [ ] 先 `check` 再 `run`，都通过统一 wrapper；没有直接执行 `dist/lfz.exe`；没有编译/联网/改指南。
- [ ] 首稿已由 wrapper 封存为 `sealed/first.lfz`；报告实际 stdout/stderr/exit，不虚构。

## 9. 范围

- 本页只覆盖 V2 `dist/lfz.exe`（`lfz 2.0.0`，SHA `7088DB02…FBD39`）上的 V2 三项新增与 `; … ;`；不定义新语法。
- 旧 `;;` 只作迁移说明/负例；历史 T30/T7 证据不改写。
- **未跑 V2 Agent 对照**，本页不宣称 Agent 收益、防错率或性能；下一轮由隐藏 oracle/verify 独立评分。
