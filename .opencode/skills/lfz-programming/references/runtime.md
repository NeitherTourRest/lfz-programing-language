# LFZ 运行环境与补充规则

## 1. CLI

```text
lfz run FILE.lfz [-- ARG...]
lfz FILE.lfz [-- ARG...]
lfz -e CODE [-- ARG...]
lfz run -e CODE [-- ARG...]
lfz - [-- ARG...]
lfz run - [-- ARG...]
lfz check FILE.lfz
lfz check -e CODE
lfz check -
lfz test [路径...]
lfz fmt FILE
lfz repl [-- ARG...]
```

- `--` 之后的参数原样进入 `argv()`；没有 `--` 时不得追加脚本参数。
- `-e` 的下一个 token 无条件当作源码，即使它是 `--json` 或 `--help`。
- `-e` / stdin / REPL 不要求 `#42`；`.lfz` 文件要求。
- `lfz fmt FILE` 把保真格式化结果写到 stdout，**不修改原文件**。
- `lfz repl` 是持久 REPL，支持 `:help`、`:reset`、`:quit`；`repl --json` 是用法错误。
- `lfz test` 的用例失败退出码是 `1`；其他错误仍是 `2`。

### 1.1 `check` 的边界

- `check` 只做加载、词法、语法、AST 深度和模块图检查，**不求值**。
- 不执行 `print`、`input`、文件 IO、循环或函数体。
- 不检查未定义名字、运行期类型、参数个数、IO 路径或终止性。
- 成功时 stdout/stderr 为空，exit 0。
- 前端失败时 stderr 诊断，exit 2。
- `check` 通过只代表前端通过；`print(1 / 0)` 能通过 check，但 run 会报除零。
- `check` 不接受执行限额，也不执行 `exec` / `httpRequest`。

### 1.2 `--json`

`lfz run --json FILE`：

- 成功时 stdout 恰好一行 `{"ok":true}`。
- 程序自己的 `print` / 调试日志 / `input` 提示转到 stderr。
- 失败时 stdout 是单个错误对象，包含 `ok`、`error`、`message`、`file`、`line`、`col`、`traceback` 等字段。
- 不要把业务 JSON 和 CLI 状态对象混在同一个 stdout 里解析。

`lfz check --json` 成功：

```json
{"ok":true,"mode":"check","executed":false}
```

失败时仍是单个 JSON 对象，带 `ok:false`、`mode:"check"`、`executed:false` 和错误字段。

### 1.3 执行限额

```text
lfz --max-steps 200 --timeout-ms 2000 run job.lfz
```

- 两项都只接受“选项 + 空格 + 值”，**不接受** `--max-steps=200` 等号写法。
- 值必须是非空 ASCII 十进制数字，可表示为 u64；允许 `0` 和前导零。
- `--max-steps` 计的是求值节点进入次数，不是源码行数或循环次数。
- `--timeout-ms` 是协作式检查窗口，不是硬实时中断；大范围构造、排序、JSON、IO 等
  native 操作可能持续到下一个检查点。
- 耗尽时抛 `ExecutionLimitError`，`attempt` 不能捕获，也不会补充预算。
- `check`、`test`、`--help`、`--version` 不接受这些限额。

### 1.4 显式授权

宿主能力默认关闭，只在当前执行会话内有效。

```text
lfz --allow-process run job.lfz -- ABSOLUTE_TOOL.exe
lfz --allow-http --max-steps 1000 --timeout-ms 5000 run fetch.lfz -- http://127.0.0.1:8080
```

- `--allow-process` 允许 `exec`。
- `--allow-http` 允许 `httpRequest`。
- 两个 flag 都不接受值，`--allow-process=xxx` 是用法错误。
- 授权只影响执行命令；`check` / `test` / `--help` / `--version` 拒绝这些选项。
- 未授权时调用内置会报 `ValueError`，不是静默降级。

## 2. 模块

```lfz
// mathx.lfz
#42
var base = 40
let shared = [1]
fn add(x) => base + x
export base, shared, add
```

```lfz
// main.lfz
#42
import lib from "./mathx.lfz"
print(lib.add(2))       // 42
lib.shared[0] = 7
```

- `import alias from "./relative.lfz"` 必须位于其他语句之前。
- 路径相对**导入者文件所在目录**，必须是无插值的相对 `.lfz` 路径；
  不补扩展名，不接受绝对路径或网络路径。
- `export a, b` 只导出本模块的直接顶层绑定。
- 每个模块有独立全局；导出函数在定义模块的全局中执行。
- namespace 是普通 struct：导出时的标量是快照，容器/函数共享原引用。
- 模块图在 `check` 阶段检查循环、别名冲突、缺导出、坏路径和语法。
- 导入的 struct 模板要先用 `let P = lib.Point`，再 `P { ... }`；
  不支持 `lib.Point { ... }`。
- 导入的 enum 要先 `let E = lib.E`，再 `case E.Member`；
  `case lib.E.Member` 不是合法常量。

## 3. 记录解构

```lfz
#42
let row = { region: "东", amount: "12", paid: true }
let {
    region: string,
    amount: string,
    paid: bool,
} = row

let cents = int(amount)
print(cents + 1)       // 13
```

- 只支持 `let { 名字: 标签, ... } = 表达式`。
- 标签只能是 `int`、`float`、`string`、`bool`。
- 不做转换：`{ amount: "12" }` 用 `amount: int` 解构会 `TypeError`。
- 允许多余字段；缺字段 → `FieldError`；类型不符 → `TypeError`。
- 失败时不发布任何新名字；已发生的副作用不回滚。
- 不支持别名、默认值、嵌套、可选字段或剩余字段。
- 同一模式内名字重复 → `SyntaxError`。

## 4. CSV

### 4.1 `csvRead(path)`

```lfz
#42
let rows = csvRead("orders.csv")
for r in rows {
    print(r.region + ": " + r.amount)
}
```

- 严格 CSV：不跳空行，不推断数字/bool/nil。
- 每条记录是全新匿名 struct，字段插入序 = 标题序。
- **所有字段值都是 string**，包括 `"12"`、空串、`"true"`。
- 标题后无数据 → `[]`。
- 全量物化，内存随文件增长。

### 4.2 `csvGroupSum(config, path)`

```lfz
#42
let totals = csvGroupSum(
    {
        whereField: "status",
        equals: "paid",
        groupField: "region",
        sumField: "amount",
    },
    "orders.csv",
)
print(jsonStringify(totals))
```

- `config` 必须是含四个 string 字段的 struct 实例。
- 四个键按 `whereField`、`equals`、`groupField`、`sumField` 的顺序检查存在性。
- 先完整校验配置和路径，再读 CSV。
- 每行先验证 CSV 格式/UTF-8/列数，再做 where 精确比较。
- 只有匹配行的 sum 字段才转换为 i64；不匹配行不转换金额，但 CSV 格式仍须合法。
- `equals` 是精确比较：不 trim、不折叠大小写、不做 Unicode 归一化。
- 金额只接受可转 i64 的十进制字符串；转换失败 → `ValueError`，累计溢出 → `OverflowError`。
- 返回 `{组名: i64}`，组名原文；无匹配 → `{}`。
- 失败不返回部分结果。

## 5. JSON

```lfz
#42
let text = readFile("config.json")
let config = jsonParse(text)
print(config.title)
print(jsonStringify({ title: config.title, count: len(config.values) }))
```

- `jsonParse` 只接受 string；`null` → `nil`，object → 匿名 struct。
- 拒绝 BOM、注释、尾逗号、重复键、非法前导零、NaN/Inf、裸控制字符、孤立代理。
- 整数按 i64 精确解析；含小数点/指数的是有限 f64。
- 最大嵌套 128 层。
- `jsonStringify` 输出紧凑、无换行；对象键按 UTF-8 字节序升序。
- 函数、struct 模板、非有限 float、循环引用、超过 128 层 → `ValueError`。
- JSON 文本里的 `$` / `${...}` 是普通数据，不触发 LFZ 插值。

## 6. REPL 与格式化

```text
lfz repl
> 1 + 2
3
> :quit
```

- REPL 保留上下文；未闭合的 `{` 或 `;` 会进入续行。
- 一个调试范围不能跨 cell。
- `:reset` 清空会话状态，`:quit` 退出。
- REPL 源码不要求 `#42`。
- `lfz fmt FILE` 只清理顶层代码的行首 TAB 与安全行尾空白；
  保护注释、字符串、字面量、BOM 和原行终止符；结果写 stdout，不改原文件。

## 7. 运行期 IO

- `readFile` / `writeFile` / `appendFile` / `forEachLine` / `csvRead` 的路径都相对
  **进程当前工作目录**，不是脚本所在目录。
- 不展开 `~`，不规范化，不自动创建父目录，不提供沙箱。
- `writeFile` 会覆盖并截断；写之前先完成编码与校验，避免错误路径破坏已有输出。
- `input()` 从 stdin 读一行；EOF → `IOError`。
- 用 stdin 作为源码入口（`lfz -`）时，程序里的 `input()` 会立即遇到 EOF；
  代码与数据不要共用同一个 stdin。
