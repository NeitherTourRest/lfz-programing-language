# LFZ 内置函数（79 个）

约定：

- **data-last**：被操作的 `array` / `struct` / `string` 恒为最后一个参数。
  `xs |> f(a)` 等价于 `f(a, xs)`。
- **容器更新返回新值**：除非用赋值语法 `a[i] = v` / `s.k = v`，否则不修改原容器。
- 参数数量或类型不符 → `TypeError`。命名实参不适用于任何内置。
- 下文的 `->` 只表示返回类型，不是 LFZ 语法。

## 1. 核心 / 数组（23）

| 签名 | 说明 |
|---|---|
| `len(x) -> int` | array 元素数 / struct 数据字段数 / string 的 Unicode 标量数 / enum 成员数。`len(string)` 是 O(n)。 |
| `range(n) -> array[int]` | `[0, 1, …, n-1]`；`n < 0` → `[]`。 |
| `range(lo, hi) -> array[int]` | 半开区间 `[lo, hi)`；`hi <= lo` → `[]`。 |
| `push(v, xs) -> array` | 追加 `v` 的新数组。 |
| `pop(xs) -> array` | 去掉末元素的新数组；空数组 → `IndexError`。 |
| `removeAt(i, xs) -> array` | 去掉下标 `i`（支持负索引）的新数组。 |
| `insert(i, v, xs) -> array` | 在 `i` 插入 `v` 的新数组；`i ∈ [0, len]`，**不支持负索引**。 |
| `swap(i, j, xs) -> array` | 交换 `i` / `j`（支持负索引）的新数组。 |
| `slice(from, to, xs) -> array` | `[from, to)` 的新数组；两端夹取到 `[0, len]`。 |
| `min(xs) -> value` | 全序最小值；空数组 → `ValueError`。 |
| `max(xs) -> value` | 全序最大值；空数组 → `ValueError`。 |
| `sum(xs) -> int\|float` | 全 int → int；含 float → float；空数组 → `0`。 |
| `minBy(keyFn, xs) -> value` | 按 `keyFn` 结果取最小；空数组 → `ValueError`。 |
| `maxBy(keyFn, xs) -> value` | 按 `keyFn` 结果取最大；空数组 → `ValueError`。 |
| `sort(xs) -> array` | 稳定升序新数组；元素须同类型可比。 |
| `sortBy(keyFn, xs) -> array` | 按 `keyFn` 稳定升序新数组。 |
| `map(f, xs) -> array` | 逐元素映射。 |
| `filter(pred, xs) -> array` | `pred` 必须返回 `bool`。 |
| `reduce(f, init, xs) -> value` | `f(acc, x)` 折叠。 |
| `take(n, xs) -> array` | 前 `n` 个；`n` 夹取到 `[0, len]`。 |
| `drop(n, xs) -> array` | 去掉前 `n` 个。 |
| `each(f, xs) -> nil` | 仅副作用遍历。 |
| `contains(v, xs) -> bool` | array 中是否存在与 `v` 深相等的元素；仅 array。 |
| `findIndex(pred, xs) -> int\|nil` | 首个匹配下标；未找到 `nil`；空数组不调用回调。 |

## 2. struct / 字典（5）

| 签名 | 说明 |
|---|---|
| `keys(s) -> array[string]` | 数据字段键，UTF-8 字节序升序。 |
| `values(s) -> array` | 与 `keys` 同序的数据字段值。 |
| `entries(s) -> array[[k,v]]` | 数据字段的 `[key, value]` 二元数组。 |
| `has(k, s) -> bool` | 是否是数据字段；enum 上查成员名。方法字段 → `false`。 |
| `del(k, s) -> struct` | 去掉数据字段 `k` 的新 struct；缺失或方法字段 → `FieldError`。 |

## 3. 字符串（13）

| 签名 | 说明 |
|---|---|
| `split(sep, s) -> array[string]` | `sep == ""` → 按 Unicode 标量拆成单字符数组，O(n)。 |
| `join(sep, xs) -> string` | 元素必须全是 string。 |
| `trim(s) -> string` | 去首尾空白。 |
| `upper(s) -> string` | ASCII 大写。 |
| `lower(s) -> string` | ASCII 小写。 |
| `replace(old, new, s) -> string` | 全部替换。 |
| `repeat(n, s) -> string` | 重复；`n <= 0` → `""`；容量溢出 → `OverflowError`。 |
| `startsWith(prefix, s) -> bool` | 是否以 `prefix` 开头。 |
| `endsWith(suffix, s) -> bool` | 是否以 `suffix` 结尾；空后缀 → `true`。 |
| `indexOf(sub, s) -> int` | 首次出现的标量下标；未找到 `-1`；空子串 `0`；最坏 O(n·m)。 |
| `padEnd(width, fill, s) -> string` | 右补到标量宽度；`fill` 不能为空。 |
| `padStart(width, fill, s) -> string` | 左补到标量宽度；`fill` 不能为空。 |
| `substring(from, to, s) -> string` | 标量半开区间；两端夹取；`from >= to` → `""`。 |

## 4. 数学 / 随机 / 转换 / IO / 断言（29）

| 签名 | 说明 |
|---|---|
| `abs(x) -> int\|float` | 同型，绝不加宽；`i64::MIN` → `OverflowError`。 |
| `floor(f) -> int` | 向下取整。 |
| `ceil(f) -> int` | 向上取整。 |
| `round(f) -> int` | 四舍六入五成双（银行家舍入）。 |
| `sqrt(f) -> float` | `f < 0` → `nan`。 |
| `pow(a, b) -> float` | 数值幂；溢出 → `±inf`。 |
| `div(a, b) -> int` | 整数向下取整；两参必须 int；`b == 0` → `ZeroDivisionError`。 |
| `rand() -> float` | `[0.0, 1.0)`。 |
| `randInt(lo, hi) -> int` | `[lo, hi)`；`lo >= hi` → `ValueError`。 |
| `seed(n) -> nil` | 固定随机序列。 |
| `str(x) -> string` | 显示形式。 |
| `int(x) -> int` | string/float/bool → int；float 向零截断；`NaN` → `ValueError`；`±Inf` / 超界 → `OverflowError`。 |
| `float(x) -> float` | int/string/bool → float；支持 `"inf"`、`"-inf"`、`"nan"`。 |
| `type(x) -> string` | 类型名。 |
| `print(...) -> nil` | 空格连接参数 + 换行，写 stdout。 |
| `eprint(...) -> nil` | 同 `print`，写 stderr。 |
| `input(prompt?) -> string` | 先打印提示；EOF → `IOError`。 |
| `assert(cond, msg?) -> nil` | 失败 → `AssertionError`（致命）。 |
| `check(cond, msg?) -> bool` | 失败 → stderr 警告 + `false`，不中断。 |
| `fail(msg?) -> never` | 抛 `AssertionError`。 |
| `sin(f) -> float` | 正弦；int 加宽。 |
| `cos(f) -> float` | 余弦；int 加宽。 |
| `log(f) -> float` | 自然对数；`log(0)` → `-inf`，负数 → `nan`。 |
| `exp(f) -> float` | e 的 f 次方。 |
| `ord(c) -> int` | `c` 必须恰好一个 Unicode 标量。 |
| `chr(n) -> string` | 合法 Unicode 码点，排除代理区。 |
| `readFile(path) -> string` | UTF-8 全量读取。 |
| `writeFile(path, contents) -> nil` | UTF-8 覆盖写。 |
| `appendFile(path, contents) -> nil` | UTF-8 追加。 |

文件 IO 注意：

- `path` / `contents` 必须是 string，不做隐式转换。
- 相对路径相对**进程当前工作目录**；不展开 `~`、不规范化、不自动建父目录。
- 读失败 `IOError: 无法读取：{path}`；非法 UTF-8 会附带说明；写/追加失败分别报
  `无法写入` / `无法追加`。

## 5. CSV（2）

| 签名 | 说明 |
|---|---|
| `csvRead(path) -> array[struct]` | 严格 CSV；每条记录全新匿名 struct，字段按标题序，**所有字段值都是 string**；全量物化。 |
| `csvGroupSum(config, path) -> struct` | 按配置筛选并分组求和；`config` 是含 `whereField`、`equals`、`groupField`、`sumField` 四个 string 字段的 struct；返回 `{组名: i64}`；无匹配 → `{}`。 |

- `csvRead` 不推断数字/bool/nil；`"12"` 仍是 string，需要时显式 `int(...)`。
- `csvGroupSum` 的 `equals` 是精确比较，不做 trim、大小写折叠或 Unicode 归一化。
- 求和字段必须是合法 i64 十进制；转换失败 → `ValueError`，累计溢出 → `OverflowError`。
- CSV 调用失败不返回部分结果。

示例：

```lfz
#42
let rows = csvRead("orders.csv")
let totals = csvGroupSum(
    { whereField: "status", equals: "paid", groupField: "region", sumField: "amount" },
    "orders.csv",
)
print(rows)
print(totals)
```

## 6. 数据 / 错误恢复 / 宿主能力（7）

### 6.1 `argv() -> array[string]`

返回脚本参数的新数组。`lfz run file.lfz -- a b` → `["a", "b"]`；
不含程序名、不含 `--`。无参数为 `[]`。

### 6.2 `jsonParse(text) -> value`

严格单个 JSON → LFZ 值：`null` → `nil`，object → 匿名 struct。
必须传 string；禁止 BOM、注释、尾逗号、重复键、NaN/Inf、非法前导零；
最大嵌套 128 层。失败 → `ValueError`。

### 6.3 `jsonStringify(value) -> string`

JSON 可表示值 → 紧凑、无换行 string。对象键按 UTF-8 字节序升序；
函数、结构体模板、非有限 float、循环引用、超过 128 层 → `ValueError`。

### 6.4 `attempt(f) -> struct`

`f` 必须是可零参调用的函数；只调用一次。

成功：

```lfz
{ ok: true, value: v, error: nil }
```

可恢复失败：

```lfz
{ ok: false, value: nil, error: { class: "...", message: "...", line: ..., col: ..., traceback: [...] } }
```

- 捕获取决于错误类型；`SyntaxError`、`CosmosAnswerError`、`RecursionError`、
  `ExecutionLimitError`、容量溢出等终止性错误**不可捕获**。
- `attempt` 不是事务：已发生的容器修改、IO、输出、随机状态都保留。
- `f` 的参数个数/类型错误发生在捕获边界之外，直接抛 `TypeError`。
- 用 `r.ok` 判断成功，不要用 `r.value` 是否为 `nil` 判断。

```lfz
#42
let r = attempt(() => jsonParse("bad"))
if r.ok {
    print(r.value)
} else {
    print(r.error["class"])   // class 是保留字 → 必须用字符串键
}
```

### 6.5 `forEachLine(callback, maxLineBytes, path) -> struct`

逐行读取文件。`callback(line, lineNo)` 必须返回 `bool`：
`true` 继续，`false` 早停。

- `maxLineBytes`：`1..16777216`。
- 返回 `{ lines: int, stopped: bool }`；`lines` 包含返回 `false` 的那次调用，
  只有 `false` 早停令 `stopped = true`，EOF 为 `false`。
- `lineNo` 从 1 开始；行内容不含行尾 `\n`，仅剥掉 LF 前的一个 CR。
- 非法 UTF-8 或超长行在回调前失败，不能被该次回调恢复。

### 6.6 `exec(argv, timeoutMs, maxOutputBytes) -> struct`

在显式授权 `--allow-process` 下执行子进程。

- `argv`：非空 string 数组；`argv[0]` 必须是绝对 `.exe` 路径（Windows），不搜索 PATH。
- `timeoutMs`：`1..600000`；`maxOutputBytes`：`0..16777216`（stdout + stderr 合并原始字节）。
- 成功返回 `{ stdout, stderr, exitCode, signal }`；非零退出码仍是正常返回值。
- 标准输出/错误不会自动转发到终端，需要自己检查 `exitCode`。
- 未授权 → `ValueError`；平台不支持同样报受控错误。

### 6.7 `httpRequest(method, url, headers, body, timeoutMs, maxResponseBytes) -> struct`

在显式授权 `--allow-http` 下发起 HTTP 请求。

- `method`：`GET` / `HEAD` / `POST` / `PUT` / `PATCH` / `DELETE` / `OPTIONS`。
- `url`：绝对 `http` / `https` URL。
- `headers`：`[[name, value], ...]`，保留重复与顺序。
- `body`：string；`GET` / `HEAD` 必须为空。
- `timeoutMs`：`1..600000`；`maxResponseBytes`：`0..16777216`。
- 成功返回 `{ status, headers, body }`；404/500 也是正常返回值。
- `body` 必须是 UTF-8；不支持任意二进制。
- 未授权 → `ValueError`。
