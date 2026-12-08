> **当前复验（2026-12-07；交付 `dist/lfz.exe` = `lfz 2.0.1`）**：1,485,824 B，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`；官方计数 Rust **841/841**、黑盒 **248/248**。**§13 为本轮现行复验**（7 示例 check/run、关键正反例、REPL/fmt）；**§12 及更早为历史**（V2 候选02 = `lfz 2.0.0`，1,488,384 B，`7088DB02…FBD39`，Rust 825/825、黑盒 248/248；其“未跑 V2 Agent 对照”是当时状态，原值不改写）。V2 Agent 对照已另行执行（2026-12-06，N=4：4/4、各 12/12、OLD/NEW 2/2，未观察到优势）；这不等于对本次修订版 SKILL 的受控验证。
>
> **阅读指引**：§1–§11 为早期/历史轮次；**§12 为 v2.0.0 历史**；**§13 为 v2.0.1 当前复验**。不要用 §12 的版本号/计数描述现行交付。

# `lfz-programming` SKILL — 实测验证记录（ai-dx-engineer）

> 证据文化：无证据不算完成。本文件记录「只凭 `SKILL.md` 能否写出可运行 LFZ 程序」的**实测**闭环。
> 基线：`docs/spec/` 冻结 v1、解释器 `cargo run` 可用（P3/P4 已完成）。命令均在**仓库根目录**、PowerShell 下执行（先 `$env:Path += ";$env:USERPROFILE\.cargo\bin"`）。
> 日期：2026-09-27（§7 第 4 次实测于 P7c 增量交付补充）。

---

## 1. 交付要求 → SKILL 落点对照（本包交付证据）

本包同时满足**作业要求（`task-info.md` 第 4 条）**与 **`docs/spec/interface-contract.md` §11.1 五条硬性要求**。逐条如下。

### 1.1 作业要求第 4 条（`task-info.md`）

> 原文要求：设计 **LFZ 语言**的开发指南（例如 Skills 等文档），供编程 Agent 使用，使 Agent 能用 LFZ 顺利编写代码。

| 要求拆解 | SKILL / 本包落点 | 证据 |
|---|---|---|
| (a) 产出「开发指南」且以 **Skill 等形式** | `.opencode/skills/lfz-programming/` 是一个标准 opencode Skill（`SKILL.md` 带 frontmatter `name`/`description`），并附 `README.md`（安装）、`prompt-template.md`（模板）、`VERIFICATION.md`（证据） | `SKILL.md` L1–L4 含 `name: lfz-programming` + `description`；包内 4 文件 |
| (b) **面向编程 Agent** | `SKILL.md` 开篇声明「读者：未接触过 LFZ 的编程 Agent」；**硬纪律**「不要凭记忆写 LFZ」；写作遵循 AI 友好原则（陷阱前置、正反例对照、完整可运行示例） | `SKILL.md` 顶部读者声明 + 🚫 硬纪律；§4 24 条陷阱"错误→结果→正确"三段式 |
| (c) 让 Agent 能**顺利编写代码**（可运行） | §0.5「Agent 标准工作流（6 步）」把写码变成**可执行流程**（第 5 步**强制实跑、必须 exit 0**）；§2/§4.5 帮 Agent 自诊断报错；§7 分级示例含真实输出；§8 自检清单；本文件 §13 提供现行复验证据 | §0.5 六步；§4.5「错误类→原因→修法」27 行对照；§7 L1–L6；VERIFICATION §13 |
| (d) 是**指南**而非新语法定义 | 全篇标注「事实源 `docs/spec/`；本文件是速查/转述，不定义新语法；冲突以 spec 为准」 | `SKILL.md` 顶部 + §10；`README.md` §4 |

### 1.2 `interface-contract.md` §11.1 五条硬性要求

| §11.1 要求 | SKILL 中的位置 | 落实方式 |
|---|---|---|
| ① `#42` 首行规则（置顶） | **§1「铁律」**（正文第一节） | 恰 3 字符 `#42` + 行终止符；违反 → `CosmosAnswerError: 你忘记了宇宙的答案`；**仅按扩展名 `.lfz`（大小写不敏感）**触发；非 `.lfz`/REPL/stdin/`-e` 豁免；列出 `# 42`/`#42 `/`#43`/`##42`/前导空白/仅 3 字节/空文件等全部变体反例；BOM 豁免 |
| ② 错误类清单（逐条：触发条件 + 中文消息示例） | **§2「错误类清单」** | 13 个具体类 + 基类 `LfzError`，逐行给出「触发条件 / 中文消息示例 / 阶段」，并附 10 条实测消息样本 |
| ③ 所有代码示例必须含 `#42` 首行（片段须注明） | **§3 / §4 / §7** | 所有完整程序示例首行均为 `#42`；§3/§4 骨架片段在块前统一注明「若作为 `.lfz` 文件，首行须为 `#42`」；§9 提示模板要求输出含 `#42` |
| ④ 禁止出现旧 `E-xxx` 错误码 | **§2 表头声明 + §8 自检清单 + 全文** | 明确「只有类名 + 中文消息，不存在任何编号错误码」；SKILL / README / 本文件全文均不含任何 `E-` 编号错误码 |
| ⑤ `check` 非致命 / `assert` 致命（A4） | **§5「check 非致命 / assert 致命」** | 表格写死三者行为 + 实测 `check(1==2)` → stdout `continue` / stderr `check 失败：soft` / 退出码 `0` |

### 1.3 结论

两条来源的要求**均达标**（无缺口）。P7c 增量为强化 (c) 与"最后一公里"：新增 `SKILL.md` §0.5 工作流、§4.5 错误→修法表、顶部硬纪律，新增 `README.md`（三种安装方式），并把 §7 扩到 L4（新实跑程序）。

### 1.4 T11-③ 增量 → 要求 (c) 追溯（D1–D7 + O(n) 构建）

盲测 2/8 暴露的 7 条缺口（`FEATURE-AUDIT.md` §6.2）全部落在要求 **(c)「让 Agent 能顺利编写代码」**上；本次逐条落点与实测证据如下（证据全文见本文件 §8）：

| 缺口 | SKILL 落点 | 实测证据 |
|---|---|---|
| D1 字符串不可下标 + `split("", s)` 惯用法 | §4-22 / §4.5 / §6 `split` / L5 | §8.1 |
| D2 `range` 完整签名（`range(n)`，1 参） | §6 `range` | §8.1 |
| D3 循环体 `let` 每轮新绑定 | §4-23 / §3 / L5 | §8.1 |
| D4 退出码语境（`run`→2 / `test`→1） | §0 / §5 / §8 | §8.1 |
| D5 对齐 `<`/`>`/`^`+fill；无动态宽度 | §3 / §4.5 | §8.1 |
| D6 `len(string)` 合法 + O(n) 提醒 | §6 `len` / §4.6 | §8.1 |
| D7 隐性语法正面示例（链式下标赋值 / `else if` / 多 `${}` / 零参 `print()` / 短路） | §3 / §4 / §7 L5 | §8.1 |
| 新增：O(n) 字符串 / 数组构建惯用法 | §4.6 / §4-24 / §8 | §8.2 |

---

## 2. 实测程序（代码 + 真实输出 + 退出码）

> 源文件：`docs/guide/ai/examples/{01_hello,02_basics,03_students,04_wordcount}.lfz`。

### 2.1 `01_hello.lfz`

```lfz
#42
print("Hello, LFZ!")
```

命令与输出：
```
> cargo run --quiet -- run docs\guide\ai\examples\01_hello.lfz
Hello, LFZ!
exit=0
```

### 2.2 `02_basics.lfz`（类型 / 算术陷阱 / if 表达式 / 插值 / V2 调试范围）

```lfz
#42
;
let name = "LFZ"
var count = 3
count = count + 1
;
print("hello, ${name}")
print("7 / 2 = ${7 / 2}")
print("div(7, 2) = ${div(7, 2)}")
print("-7 % 3 = ${-7 % 3}")
print("round(2.5) = ${round(2.5)}")
print("round(3.5) = ${round(3.5)}")

;
let grade = if count > 3 { "high" } else { "low" }
;
print("grade = ${grade}")
```

命令与输出（V2 候选02）：
```
> dist\lfz.exe check docs\guide\ai\examples\02_basics.lfz
check-exit=0
> dist\lfz.exe run docs\guide\ai\examples\02_basics.lfz
02_basics.lfz.(top).name: LFZ
02_basics.lfz.(top).count: 4
hello, LFZ
7 / 2 = 3.5
div(7, 2) = 3
-7 % 3 = 2
round(2.5) = 2
round(3.5) = 4
02_basics.lfz.(top).grade: high
grade = high
run-exit=0
```

### 2.3 `03_students.lfz`（**管道 + 插值 + 结构体**，稍复杂综合）

```lfz
#42
struct Student {
    name: "",
    score: 0,
    fn isTop() => self.score >= 90,
    fn line() => "${self.name}: ${self.score:>3}",
}

fn average(xs) {
    var total = 0.0
    for s in xs { total += float(s.score) }
    total / float(len(xs))
}

let roster = [
    Student { name: "Alice", score: 93 },
    Student { name: "Bob", score: 67 },
    Student { name: "Cara", score: 88 },
]

let ranked = roster |> sortBy((s) => -s.score)
print("ranking (desc):")
for s in ranked { print("  " + s.line()) }

let names = roster |> map((s) => s.name) |> join(", ")
print("members: ${names}")
print("average: ${average(roster):.2f}")
let top = roster |> maxBy((s) => s.score)
print("top: ${top.name} (${top.score})")
```

命令与输出：
```
> cargo run --quiet -- run docs\guide\ai\examples\03_students.lfz
ranking (desc):
  Alice:  93
  Cara:  88
  Bob:  67
members: Alice, Bob, Cara
average: 82.67
top: Alice (93)
exit=0
```

### 2.4 最小任务基线（§9 参考解）

```lfz
#42
fn sum_even(xs) {
    xs |> filter((x) => x % 2 == 0) |> reduce((acc, x) => acc + x, 0)
}
print(sum_even([1, 2, 3, 4, 5]))
```

`run --json` → `{"ok":true}`，exit `0`；非 JSON 输出 `6`。

### 2.5 V2 综合示例 `07_v2_features.lfz`（enum / switch / 命名实参 / `; … ;`）

源文件：`docs/guide/ai/examples/07_v2_features.lfz`（内容见 `SKILL.md` §7 L6）。命令与输出：

```
> dist\lfz.exe check docs\guide\ai\examples\07_v2_features.lfz
check-exit=0
> dist\lfz.exe run docs\guide\ai\examples\07_v2_features.lfz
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
run-exit=0
```

覆盖：enum 成员/`len`/`has`/显示、switch 首匹配与 `default`、命名实参 `lo:`/`hi:`/`fallback:`、调试范围只记 `rows`（容器根名）与 `total`（首次写入序）。完整证据见 `docs/reports/V2-skill-evidence.md`。

---

## 3. 错误类实测（类名 + 中文消息 + 退出码；`run --json`）

| 触发程序 | 类名 | 中文消息 | 退出码 |
|---|---|---|---|
| `.lfz` 缺 `#42` | `CosmosAnswerError` | `你忘记了宇宙的答案` | 2 |
| `#42 `（尾随空格）/ 仅 3 字节 `#42` / 空 `.lfz` | `CosmosAnswerError` | `你忘记了宇宙的答案` | 2 |
| `;` 与其它记号同行（`let x = 1 ;`） | `SyntaxError` | `调试分号 ';' 必须独占一行` | 2 |
| 旧 `;;` | `SyntaxError` | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` | 2 |
| 只有开启 `;` 没有闭合 | `SyntaxError` | `调试范围未闭合：缺少配对的 ';'` | 2 |
| `let a = 1` 后 `a = 2` | `TypeError` | `不能重新赋值 let 变量 'a'；let 只锁重绑定，不锁内容` | 2 |
| `1 + "a"` | `TypeError` | `运算符 '+' 不支持 int 与 string` | 2 |
| `if 1 { ... }` | `TypeError` | `条件必须是 bool，得到 int` | 2 |
| `1 / 0` | `ZeroDivisionError` | `除以零` | 2 |
| `[1,2][5]` | `IndexError` | `下标 5 越界（长度 2）` | 2 |
| `{ k: 1 }.missing` | `FieldError` | `结构体没有字段 'missing'` | 2 |
| `9223372036854775807 + 1` | `OverflowError` | `整数溢出：结果超出 i64 范围` | 2 |
| `int("abc")` | `ValueError` | `无法把 string 转换为 int（'abc'）` | 2 |
| `int(float("nan"))` | `ValueError` | `无法把 float 转换为 int（'nan'）` | 2 |
| `int(float("inf"))` | `OverflowError` | `整数溢出：结果超出 i64 范围` | 2 |
| `min([])` | `ValueError` | `空数组没有极值（min）` | 2 |
| `print(undefined_thing)` | `NameError` | `未定义的名字 'undefined_thing'` | 2 |
| `assert(1 == 2, "bad")` | `AssertionError` | `断言失败：bad` | 2 |
| `fn f(n) { f(n+1) }; f(0)` | `RecursionError` | `递归深度超限（超过 10000 层）` | 2 |
| `check(1 == 2, "soft")`（非致命） | — | stderr：`check 失败：soft`（stdout 继续输出） | **0** |
| 非 `.lfz` 文件（`.txt`）无 `#42` | — | 正常运行（扩展名豁免） | 0 |

**头部规则边界实测**：`Foo.LFZ`（大写扩展名）带头 → 正常运行；`NoHdr.LFZ` 不带头 → `CosmosAnswerError`；`<BOM>#42` → 正常运行；程序中间 `let x = 1 # 2` → `SyntaxError: '#' 只能出现在文件首行的前导位；(字符串 / 注释 / 格式说明符内的 '#' 除外)`。

**其他实测事实**：`-9223372036854775808` 合法（i64::MIN）；`/` `div` `%` `round` 行为如上；管道 `xs |> map(f) |> join(sep)` 与 `10 |> push(_, [1,2])` 均通过；`push` 返回新值（原 `xs` 不变）；`keys({b:1,a:2})` → `["a", "b"]`；`sort([3,1,2])` 不改原数组且返回 `[1,2,3]`；自引用 struct 显示 `{me: <cycle>}`。

---

## 4. 实测驱动的修正清单（体现「用结果说话」）

下列每一条都是**我按初稿写程序时真的踩到 / 验证出**的问题，已回填 SKILL：

| # | 现象（实测） | 初稿问题 | 修正（已落地 SKILL） |
|---|---|---|---|
| 1 | `print("x = ${\"a\" + \"b\"}")` → `SyntaxError: 非法字符 '\'` | 初稿未提醒 `${}` 内是 CODE 模式 | 新增陷阱 §4-8：`${}` 内写普通 `"`，不要写 `\"` |
| 2 | `10 \|> push([1, 2])` → `TypeError`（`10` 被追加为**末参** `push([1,2],10)`） | 初稿易误以为 `10` 自动进首位 | 陷阱 §4-9 + §3 示例明确 `10 \|> push(_, [1, 2])` |
| 3 | `let a = 1; a = 2` → `SyntaxError`（先撞 `;`），**不是** `TypeError` | 错误类样例表里误写为 `TypeError` | 改为「对 let 变量再次赋值 → TypeError」，避免 `;` 干扰 |
| 4（历史，T12已替代） | `run -e '...'` → 「只接受一个 `<file>` 参数」；`run -`（stdin）→ `IOError: 无法读取：-` | 初稿照 spec 提 `-e`/stdin 豁免，易误导 AI 去用 | §0 写死：**CLI v1 只有 `run <file>` / `test`**，无 `-e`/stdin/REPL；程序一律落成 `.lfz` 文件 |
| 5 | `run --json` 时程序 `print` 输出走 **stderr**，stdout 只有一行 JSON | 初稿未点明，AI 可能误判输出位置 | §0 注明 `--json` 的流行为 |
| 6 | `min([])`、`int(float("nan"))`、`int(float("inf"))` 三类易混边界 | 初稿只在表里泛写 | §4-13 / §4-18 + §2 实测样本逐条钉死 |

> 结论：**经上述修正后，本 SKILL 中的每个 LFZ 示例与每条消息样本均来自真实运行**；最小任务基线一次跑通（exit 0）。

---

## 5. 内置函数数目核对（T12 当轮 72；历史 54/69）

按 `interface-contract.md` §10.7 分组计数并逐名列出（SKILL §6）：核心/数组 21 + struct 5 + 字符串 8 + 数值/转换/IO/断言 20 = **54**。这是原始54项基线。2026-10-24 新增数组1 + 字符串5 + 数值/转换6 + 文件IO3 = 15；当时分组22 + 5 + 13 + 29 = **69**，range 重载不另计名字。2026-10-25 T12新增argv/jsonParse/jsonStringify三个名称，总数 **72**。

---

## 6. 复现方式

```powershell
$env:Path += ";$env:USERPROFILE\.cargo\bin"
cd "D:\XUE\2026fall\Program Design\lfz-programing language design"
cargo run --quiet -- run docs\guide\ai\examples\01_hello.lfz
cargo run --quiet -- run docs\guide\ai\examples\02_basics.lfz
cargo run --quiet -- run docs\guide\ai\examples\03_students.lfz
cargo run --quiet -- run docs\guide\ai\examples\04_wordcount.lfz
echo $LASTEXITCODE    # → 0
```

---

## 7. 第 4 次实测（P7c 增量）—「词频统计」：struct + 方法（带参）+ `while` + 管道 + 插值

> 目的：验证**只凭本 skill 的工作流**，能否写出一个**此前没写过**、且把 §3/§6 多个特性组合起来的小工具。程序见 `docs/guide/ai/examples/04_wordcount.lfz`（已同步进 SKILL §7 的 L4）。

### 7.1 用到的 skill 条目（自查）

| skill 条目 | 用途 |
|---|---|
| §0.5 第 1 步 | 首行写 `#42` |
| §0.5 第 2 步 | 到 §6 核对 `has` / `len` / `entries` / `sortBy` / `take` / `split` 的**签名与 data-last 顺序** |
| §3「结构体（模板+方法）」 | `struct Counter { ... fn bump(w) {...} }`；`Counter {}` 用默认字段 |
| §3「while / for」 | `while i < len(ws)` 驱动计数；`for e in c.top(3)` 遍历 |
| §3「管道 data-last」 | `self.counts \|> entries() \|> sortBy((e) => -e[1]) \|> take(n)` |
| §3「字符串插值 / 格式说明符」 | `"total=${self.total}"`、`"${e[0]}: ${e[1]:>2}"` |
| §0.5 第 5 步 | 写完**立刻** `cargo run --quiet -- run`，看到 exit `0` |
| §0.5 第 6 步 / §8 | 交付前过自检清单 |

### 7.2 踩的坑与解决（实测暴露）

| # | 现象 | 根因（对应 §4/§4.5） | 解决 |
|---|---|---|---|
| 1 | 首版把格式说明符写在占位符**外面**（`"${e[0]}:>${e[1]}"`），输出里出现字面量 `:>` | §3 明确格式说明符必须写在 `{}` 内、紧跟 `:` 之后；这是**从别语言带过来的直觉** | 改成 `${e[1]:>2}`（宽度/对齐都放进占位符内） |
| 2 | 计数时担心"读一个还不存在的键"会报错 | §4.5：读缺失键 → `FieldError`（§4-21） | 先 `has(w, self.counts)` 判断分支；缺失时写入 `1` |
| 3 | 不确定空 struct 字面量与"动态加字段"是否合法 | §3 `{}` 为 struct 字面量；`semantics.md` 明确实例可动态加字段 | 用 `Counter {}` + `self.counts[w] = ...` 动态加键，实测通过 |

> 说明：本次先在**临时目录**用两个探测程序（`probe1.lfz` / `probe2.lfz`）确认 `{}` / 动态键 / 方法改 `self` / `while` / 管道后，才写正式程序——这正是 §0.5「先查 §6、立刻跑」的流程体现。

### 7.3 程序（`docs/guide/ai/examples/04_wordcount.lfz`）

```lfz
#42
struct Counter {
    counts: {},
    total: 0,
    fn bump(w) {
        if has(w, self.counts) {
            self.counts[w] = self.counts[w] + 1
        } else {
            self.counts[w] = 1
        }
        self.total += 1
    },
    fn top(n) => self.counts |> entries() |> sortBy((e) => -e[1]) |> take(n),
    fn report() => "total=${self.total}, distinct=${len(self.counts)}",
}

fn count_all(ws) {
    let c = Counter {}
    var i = 0
    while i < len(ws) {
        c.bump(ws[i])
        i += 1
    }
    c
}

let text = "the quick brown fox jumps over the lazy dog the fox jumps the"
let words = text |> split(" ")

let c = count_all(words)
print(c.report())
print("top 3 words (desc):")
for e in c.top(3) {
    print("  ${e[0]}: ${e[1]:>2}")
}
```

### 7.4 实跑证据

```
> cargo run --quiet -- run docs\guide\ai\examples\04_wordcount.lfz
total=13, distinct=8
top 3 words (desc):
  the:  4
  fox:  2
  jumps:  2
exit=0

> cargo run --quiet -- run --json docs\guide\ai\examples\04_wordcount.lfz
（stdout）{"ok":true}
（stderr）total=13, distinct=8 / top 3 words (desc): / the: 4 / fox: 2 / jumps: 2
json-exit=0
```

> 校验：文本 13 个词、8 个不同词；`the`×4、`fox`×2、`jumps`×2。`entries` 按键升序 + `sortBy` 稳定 → 并列按键序。**结论：一次跑通，退出码 `0`。**

### 7.5 结论

新增程序与 `§2` 的 3 个示例**不重复**（首次覆盖"struct 带参方法 + `while` 驱动 + 动态键 struct 计数"的组合），**一次跑通、exit 0**；暴露的 1 个真实坑（格式说明符位置）已回填到本节，并印证 §0.5 工作流有效。

---

## 8. T11-③ 修订实测（D1–D7 + O(n) 构建，2026-09-27）

> 目的：把 skill 盲测 **2/8** 暴露的 7 条缺口（`FEATURE-AUDIT.md` §6.2 D1–D7）逐条落地——**每条先用 `lfz` 实跑验证，再写入 `SKILL.md`**。
> 环境：`dist\lfz.exe`（v1.0.1，由当前源码重建）；控制台 `chcp 65001` 以正确显示中文；探针在 `Temp\lfz-dx\`（**临时件，收工已清**，源码见 §8.4）。

> 历史说明：以下 §8 是 2026-09-27 实测；D2 双参 range 失败为旧行为。当前 range(lo,hi) 已实现，最新证据见 §9；D1/D3–D7 仍适用。

### 8.1 逐条实测证据

| # | 修订 | 探针命令（`dist\lfz.exe run …`） | 实测输出 | 退出码 | 写入 SKILL |
|---|---|---|---|---|---|
| **D1** | 字符串不可下标 | `d1_str_index.lfz`（`print("abc"[0])`） | `TypeError: 运算符 '[]' 不支持 string 与 array / struct` | **2** | §4-22 / §4.5 / §6 `split` |
| D1 | `split("", s)` 惯用法 | `d1_split_idiom.lfz` | `["a", "b", "c"]` / `a` / `c` / `日` `本` `語` | **0** | §4-22 / §6 / L5 |
| **D2** | `range(n)` 签名 | `d2_range.lfz`（`range(3)`/`range(0)`/`range(-1)`） | `[0, 1, 2]` / `[]` / `[]` | **0** | §6 `range` |
| D2 | 只接受 1 参 | `d2_range2.lfz`（`range(1, 4)`） | `TypeError: 函数 range 期待 1 个参数，得到 2` | **2** | §6 `range`（**不写** `range(lo,hi)`） |
| **D3** | 循环体 `let` 每轮新绑定 | `d3_letloop.lfz`（循环内 `let x` + 闭包） | `0` / `10` / `20`（共用 cell 会是 20/20/20） | **0** | §4-23 / §3 / L5 |
| **D4** | `run` 下 assert 失败 → 2 | `d4_assert_run.lfz` | `AssertionError: 断言失败：boom` | **2** | §0 / §5 / §8 |
| D4 | `test` 下用例失败 → 1 | `lfz test <含失败用例的目录>` | `汇总：共 1 个用例，通过 0，失败 1，错误 0` | **1** | §0 / §5 / §8 |
| **D5** | 对齐 `<`/`>`/`^` + fill | `d5_align.lfz` | `[ab   ]` `[   ab]` `[ ab  ]` `[00042]` `[**ab***]` `[00005]` `[3.14]` `[ff]` | **0** | §3 / §4.5 |
| D5 | 动态宽度不支持 | `d5_width_dynamic.lfz`（`${"ab":>w}`） | `ValueError: 格式说明符非法：'>w'` | **2** | §3 / §4.5 |
| **D6** | `len(string)` 合法、按标量 | `d6_len_string.lfz` | `3` `0` `3` `1` `3` `5`（`"日本語"`→3、`"😀"`→1） | **0** | §6 `len` / §4.6 |
| **D7** | 隐性语法合集 | `d7_misc.lfz` | `[[0, 0], [7, 0]]` / `B` / `A` / `x-y-xy` /（空行）/ `after-blank` / `false` / `true` | **0** | §3 / §4 / L5 |
| 示例 | L5（内联示例） | `ex_l5.lfz` | 见 `SKILL.md` §7 L5（输出逐行一致） | **0** | §7 L5 |

**D7 覆盖的 5 个构造**（均**一次跑通**）：链式下标赋值 `t[1][0] = 7`、`else if` 链、一条串多 `${}`、零参 `print()`（空行）、`&&`/`||` 短路（`xs == []` 时 `len(xs) > 0 && xs[0] == 1` 不越界）。

### 8.2 新增：O(n) 字符串 / 数组构建（性能红线，**含一处与审计建议相反的实测发现**）

`FEATURE-AUDIT.md` §7.1 指出「循环内 `s = s + c` 拼接是 O(n²)」，并**建议**改为「先 `push` 到数组再 `join`（O(n)）」。逐条实跑复核如下（循环 N 次，毫秒，≈值）：

| 写法 | N=40000 | N=80000 | N=160000 | N=320000 | 实测复杂度 |
|---|---|---|---|---|---|
| `var s=""` + `s = s + "x"` | 61 | 139 | 425 | 1582 | **O(n²)**（审计说法**成立**） |
| `var a=[]` + `a = push("x", a)` + `join` | 251 | 674 | 4076 | 超时 | **O(n²)**（审计**建议不成立**） |
| `range(n) \|> map((i)=>"x") \|> join("")` | 25 | 35 | 56 | 104 | **O(n)** ✅ |
| 预分配 `arr[i]="x"` + `join` | 33 | — | 85 | 151 | **O(n)** ✅ |
| `split("", s)` + 逐字符遍历 | 30 | — | 71 | 127 | **O(n)** ✅ |

**结论（与 `FEATURE-AUDIT.md` §7.1 的偏差，已报 team-lead）**：
1. `s = s + c` 确为 O(n²) —— 源码：`Str + Str` 由 `src/evaluator.rs` 的 `arith` 中 `Value::Str + Value::Str` 分支实现为 `format!("{a}{b}")`（复制整个前缀；当前约 :3328）。
2. **但「`push` 到数组再 `join`」同样是 O(n²)**：`push` 遵守 A1 返回**新数组**，由 `src/builtins.rs` 的 `b_push`（当前约 :633–637）调用 `array_snapshot`（当前约 :410–413，`xs.borrow().to_vec()`）整体克隆，循环累积常数更大、**更慢**。→ **不能照搬为 O(n) 建议**。
3. **真正 O(n) 的惯用法**：①`range(n) |> map(f) |> join("")`（下标驱动，单次分配）；②**预分配 + 下标写** `arr[i] = v`（唯一原地写语法，条件累积）。已写入 `SKILL.md §4.6`。

### 8.3 复现命令

```powershell
chcp 65001
$env:Path += ";$env:USERPROFILE\.cargo\bin"
$exe = "dist\lfz.exe"
& $exe run Temp\lfz-dx\probes\d1_str_index.lfz      # exit 2 (TypeError)
& $exe run Temp\lfz-dx\probes\d1_split_idiom.lfz    # exit 0
& $exe run Temp\lfz-dx\probes\d2_range.lfz          # exit 0
& $exe run Temp\lfz-dx\probes\d2_range2.lfz         # exit 2
& $exe run Temp\lfz-dx\probes\d3_letloop.lfz        # exit 0
& $exe run Temp\lfz-dx\probes\d4_assert_run.lfz     # exit 2
& $exe test Temp\lfz-dx\testcases                   # exit 1
& $exe run Temp\lfz-dx\probes\d5_align.lfz          # exit 0
& $exe run Temp\lfz-dx\probes\d5_width_dynamic.lfz  # exit 2
& $exe run Temp\lfz-dx\probes\d6_len_string.lfz     # exit 0
& $exe run Temp\lfz-dx\probes\d7_misc.lfz           # exit 0
& $exe run Temp\lfz-dx\probes\ex_l5.lfz             # exit 0 (L5)
& $exe run Temp\lfz-dx\probes\snip1.lfz             # exit 0 -> 0,1,4,9,16
& $exe run Temp\lfz-dx\probes\snip2.lfz             # exit 0 -> 0-10-20
```

### 8.4 探针源码（临时件已清，此处保留以便复现）

```lfz
// d1_str_index.lfz（expect exit 2）        // d1_split_idiom.lfz（expect exit 0）
#42                                         #42
let s = "abc"                               let s = "abc"
print(s[0])                                 let cs = split("", s)
                                            print(cs)
                                            print(cs[0])            // a
                                            print(cs[2])            // c
                                            for c in split("", "日本語") { print(c) }
```

```lfz
// d2_range.lfz（exit 0）                    // d2_range2.lfz（exit 2）
#42                                         #42
print(range(3))                             print(range(1, 4))
print(range(0))
print(range(-1))
```

```lfz
// d3_letloop.lfz（exit 0 -> 0/10/20）        // d4_assert_run.lfz（exit 2）
#42                                         #42
var fns = []                                print("before")
var i = 0                                   assert(1 == 2, "boom")
while i < 3 {                               print("after")
    let x = i * 10
    let f = fn() => x
    fns = push(f, fns)
    i += 1
}
for f in fns { print(f()) }
```

```lfz
// d5_align.lfz（exit 0）                    // d5_width_dynamic.lfz（exit 2）
#42                                         #42
let n = 5                                   let w = 5
print("[${"ab":<5}]")    // [ab   ]         print("[${"ab":>w}]")
print("[${"ab":>5}]")    // [   ab]
print("[${"ab":^5}]")    // [ ab  ]
print("[${42:0>5}]")     // [00042]
print("[${"ab":*^7}]")   // [**ab***]
print("[${n:05d}]")      // [00005]
print("[${3.14159:.2f}]") // [3.14]
print("[${255:x}]")      // [ff]
```

```lfz
// d6_len_string.lfz（exit 0）               // d7_misc.lfz（exit 0）
#42                                         #42
print(len("abc"))        // 3               let t = [[0, 0], [0, 0]]
print(len(""))           // 0               t[1][0] = 7
print(len("日本語"))      // 3               print(t)                 // [[0, 0], [7, 0]]
print(len("😀"))          // 1               fn grade(n) {
print(len("a😀b"))        // 3                   if n >= 90 { "A" }
print(len("hello"))      // 5                   else if n >= 80 { "B" }
                                                else if n >= 70 { "C" }
                                                else { "F" }
                                            }
                                            print(grade(85))         // B
                                            print(grade(95))         // A
                                            let a = "x"
                                            let b = "y"
                                            print("${a}-${b}-${a}${b}")  // x-y-xy
                                            print()                  // 空行
                                            print("after-blank")
                                            let xs = []
                                            print(len(xs) > 0 && xs[0] == 1)     // false
                                            print(len(xs) == 0 || xs[0] == 1)    // true
```

> `d4` 的 `test` 侧探针：`Temp\lfz-dx\testcases\fail_case.lfz` = `#42` + `let x = 1` + `assert(x == 2, "…")`；`lfz test` 该目录 → `失败 1`、exit `1`。
> 说明：上述探针均为**临时件**，已按团队约定从 `Temp/` 清理；本文保留命令与输出作为可复现证据。


## 9. 2026-10-24 已实现特性同步

已同步 SKILL §6/§6.1（69内置、range双参）、README、prompt-template；依最新 interface-contract §10.7。新 exe 命令、完整源码、stdout/错误消息与退出码见 `docs/reports/T11-v11-skill-evidence.md`。T11-③ 当轮为示例/回归实跑，未宣称新 Agent 盲测通过率。原 D1–D7 历史证据保留，D2 单参限制由双参重载替代。

## 10. 2026-10-25 T12：1.4.0 / 72 内置（历史作者阶段）

T12 当轮同步四 skill 文件与 AI 指南入口 docs/guide/ai/README.md。新增§6.2包括argv上下文/一等别名/遮蔽、参数--界限、-e/stdin与#42、CLI状态与业务JSON通道、严格JSON精确i64/Unicode/重复解码键/128容器/循环与共享/方法过滤；JSON与旧69内置不泛化一等值，高阶场景用lambda包装。

作者示例与回归 **30/30通过**，解释器1.4.0，SHA256 fb8e5653827de1e1c3f73b81d37f21314ad41adfdc4d99f37cb8ca5f6491f47d。5个旧分级程序和偶数求和最小基线保留通过；正负例完整命令、输入hex、stdout/stderr与退出码在docs/reports/T12-skill-evidence/results.json，可重跑脚本同目录run_examples.py。详见docs/reports/T12-skill-evidence.md。

首版新探针误用关键字字段s.self造成SyntaxError，按既有spec改s.me构造环后正确得到ValueError；失败单独保留author-probe-error.json，不计为产品缺陷或30项通过。未修改解释器以迎合文档。

这是作者实跑，不是新的独立Agent盲测。旧v2首轮8/8、131/131属于原冻结输入；raw-inputs-submissions.zip SHA256保持90a6a3e3d894e7a813b06463506d5cc540e0a4570d7b005a3fd27ccc6a776d84。active skill/exe更新后不能改旧manifest重新计分；旧复现先在项目Temp独立还原原输入，新测另建版本化manifest。
## 11. 2026-10-29 T14：先check再run

四skill文件与AI入口已同步三spec §17：六步工作流、三来源、CODE保护、正常/JSON及usage例外、非执行/非静态分析边界。CLI check与LFZ断言内置区分；检查成功不代表执行成功。

作者新增示例与关键兼容 **27/27通过**，实际使用target/release/lfz.exe，774656B，SHA256 `83f56a194e216862c45377f4c3971b085744a7ba2363163e1edac6af5e85ac79`。覆盖先检查再运行偶数求和最小基线、语法有效运行期错误、无限循环/递归/input/dump不执行、文件哨兵不改不创建、CODE字面保护、参数错误、原run JSON与非致命check内置。命令、stdout/stderr原字节hex和退出码见 `docs/reports/T14-skill-evidence/results.json`，验证器同目录run_examples.py。

这是作者指南示例回归，非新Agent盲测；旧v2的8/8、131/131及其manifest不改、不重新计分。T13省分配候选被拒收，生产优化已撤回，T14 当轮不宣称提速；R304仍OPEN，1.4.0为候选、非正式发布。

## T15 受控业务错误恢复（历史轮次，2026-10-29）

T15 当轮 73 内置，新增 attempt(f)；契约三spec§18，使用规则和坏JSON继续示例见SKILL.md §6.3。作者聚焦新增示例与关键兼容实际记录见docs/reports/T15-skill-evidence.md；不重跑/改写旧v2或历史T12/T14成绩，R304仍OPEN。

## T16-C本地模块补充（2026-10-30）

模块任务按SKILL.md §6.4先检查完整根图再执行；每文件#42，静态相对import/显式export、独立home globals、session缓存与namespace快照/共享边界。模板、跨源诊断、attempt无file和RustAPI迁移均引用三spec §19–21。作者新增实跑见docs/reports/T16-C-skill-evidence.md，不覆盖旧v2成绩，不宣称性能或正式发布。

## T17 执行限额补充（历史轮次，2026-10-30）

Agent工作流：先check前端/模块图，再按任务配置--max-steps N与--timeout-ms N运行。只支持两token，等号族拒绝；CODE及--后argv保护。详情SKILL.md §6.5及三spec§22。T17 当轮 13 错误类、73 内置，ExecutionLimitError不被attempt吞掉，业务恢复不补预算。截止时间/native阻塞边界是协作式；库取消token不等于CLI Ctrl-C处理。作者新增例证见docs/reports/T17-skill-evidence.md，旧v2不改，R304OPEN。

## T18-A 工具执行补充（历史轮次，2026-10-30）

T18-A 当轮 74 内置/13 错误类，exec需显式--allow-process，先check不执行再按授权限额run。只接受绝对.exe/独立argv，不搜索PATH或隐式shell；非零exitCode仍成功值，严格UTF8及双流合并rawbyte额度，局部错误可恢复而全局资源终止不吞，cleanup宿主异常不保证单JSON。详见SKILL.md §6.6及三spec§23；仅Windows已验、非沙箱。作者记录T18-A-skill-evidence.md，旧v2不改，R304OPEN。当轮交付后停止，不进入HTTP。

## T18-B HTTP 补充（历史轮次，2026-10-31）

T18-B 当轮新授权 HTTP，交付后收口不 T19/不恢复自动化。当轮 75 内置/13 错误类，按SKILL.md §6.7和三spec§24先check再显式--allow-http限额run；不以旧A二进制冒称HTTP通过。六参三键、独立能力、重复header/4xx正常、strictUTF8、API头文本UTF8+body非wire限额、无自动跳转/cookie/auth/proxy/retry、局部恢复/全局终止与双sidecar宿主例外清晰；Windows先验非沙箱。作者先prepare-only，最终锁定18d328候选后才实跑，证据报告列实际计数，不覆盖历史准备记录。


## T19 逐行/JSONL 准备（历史轮次，2026-11-04）
T19 当轮新授权覆盖旧T18-B“不T19”停止边界，仅T19交付后收口不T20/automation。76内置/13类，先读SKILL.md §6.8：forEachLine三参data-last、严格bool、lines/stopped，raw LF前含CR额度与UTF8/尾行规则。JSONL复用jsonParse+callback内attempt继续坏行；整流失败不能恢复offset，副作用不回滚。AST共享预算/native仅cancel-deadline、RAII统一释放但std Drop不报告close错误、普通文件TOCTOU/同步阻塞边界必须说明。旧readFile不变，无新权限/context/CLI。先非执行check，再带run限额，以--保护数据argv。完整程序与预期由§6.8提供，实际提取/小样由docs/reports/T19-skill-evidence/run_examples.py记录；此段保留准备阶段说明；最终5d2219已绑定实跑，实际次数与文档SHA见专属报告，仍不宣称性能/新盲测成绩。旧v2不动，R304OPEN。


T19内存边界补充：reader只保有界当前行与8KiB缓冲，不代表任意callback或整个解释器总内存O(cap)。每行新建`attempt(() => jsonParse(line))`会创建UserFn，现func_names保留其诊断元数据，随行数增长。大文件应在循环外一次定义`let cell={text:""}`与`let parseCurrent=()=>jsonParse(cell.text)`，回调中更新`cell.text=line`再`attempt(parseCurrent)`；let字符串不可重绑定，struct字段可改。回调自身也在调用外仅创建一次；计数/固定输出批，别collect全文件或每行创建closure。此规避不改变产品funcID语义，不代替峰值内存实测。


## T20 REPL 工作流（历史轮次；现行复验见 §13）

> **历史（T20 当轮，2026-11-04）**：当轮 76 内置/13 错误类，新增 `lfz repl`；formatter 当轮经评估暂缓（**后续 T21 已实现 `lfz fmt FILE`**），无 format 命令/check 静态规则扩张。依据三spec§26和docs/reports/T20-formatter-assessment.md；本节对应冻结产物 a545d0c2，示例的实际输出见作者验证报告。v3新题另轨，不重写旧v2或比较旧2/8/8/8。**现行 `lfz 2.0.1` 的 repl/fmt 复验见 §13.2。**

建议Agent开发文件先check再带限额run；REPL用于交互探索，不代模块图check。可用`lfz --max-steps 1000 --timeout-ms 2000 repl -- 中文`；权限仍默认禁用、显式--allow-process/--allow-http沿当前会话，reset不增权，argv是启动快照。repl不接源码来源，`--json`usage拒绝，不提供JSONL输出协议。

以下为pipe输入（每物理行一行，不是一个-e源码），预计最后显示2，再显示5，最终退出0：

```repl
var total=1
total=total+1
total
:reset
5
:quit
```

完整cell立即执行，只执行新cell。函数/块等不完整时继续读；空白/注释不占history，非nil最后值Display一行stdout，nil静默，print不再重复echo。TTY prompt写stderr，pipe无prompt/欢迎语。if闭块即可完整，else须与闭合`}`同物理行组成同cell，否则下一行else不是上个cell续接。裸string不能跨LF，不猜中文错误消息判断完整性。

空pending才识别整行trim的:help/:reset/:quit；未知命令计失败后继续，pending里冒号是源码。input()消费同stdin下一物理行（即使:quit也只是数据），不会重放为REPL源码。EOF完整正常结束，未完成pending用真实编译诊断并exit2；任一cell/命令失败使最终exit2，reset/quit不抹累计失败。

单Interp共享globals，现let/var遮蔽规则沿用；失败前声明/容器/IO/RNG效果保留，无事务回滚。REPL在任何效果前拒import/export，文件run/check模块功能不变。每非空提交来源<repl:N>保至reset，旧函数/default错误指真实定义cell，不用当前文本画caret；reset从1重建但旧outcome可诊断。

每cell重建max_steps与相对timeout（parse后求值起算），不覆盖host绝对deadline或取消token；reset保配置不清已取消token。未捕获资源错可由host开启下一显式cell，不等于attempt可吞ExecutionLimitError。stmt/expr步数与native协作/阻塞边界沿旧规范，不宣称硬时界。

raw pending/cell最多1MiB，累计源码16MiB，4096非空提交（含失败），65536诊断func/default ID。前三类admission是宿主容量错误，不造业务Result；funcID途中耗尽为ExecutionLimitError/ReplCapacity，消息“REPL 会话容量已耗尽”，不可attempt吞，session poison直到reset；已有部分副作用保留。双cleanup诊断也poison，pipe遇poison结束；TTY仅reset/help/quit。pending超cap观察即结束，不无限drain。source/func_names历史snapshot有成本，不能宣称长会话恒定内存。

Rust ReplSession/ReplConfig整个生命周期及析构必须在on_eval_stack，!Send/!Sync；eval_cell返回Result<Option<TracedRun>,ReplHostError>，None为空cell。host错误不伪LFZ错误；配置/来源/poison均按§26。无新UserFn公开字段。**T20 当轮 formatter 暂缓**（comments/trivia 丢失、管道脱糖/数字原拼写丢失，不能用 AST 打印冒充保真格式化）；T21 已实现 `lfz fmt FILE`，现行复验见 §13.2。

作者准备与实际运行证据见docs/reports/T20-ai-repl-evidence.md；v3协议trace缺失为UNKNOWN，wrapper不证明无旁路。R304OPEN，仅T20交付收口，不恢复自动化。

---

## T30 记录解构与 CSV（历史候选02/v1.4.0；2026-12-03；现行复验见 §13）

> 目的：验证 `SKILL.md` §6.9 的新示例可只凭指南复现；不是学生/AI 盲测，不比较旧字段访问写法，不宣称防错或性能收益。

- 候选：**T30 历史归档** `dist/archive/lfz-v1.4.0.exe`，1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`；前后 SHA 一致。
- 原始流水：历史证据已归档，不再随 `Temp/` 保留；汇总报告：`docs/reports/T30-skill-evidence.md`。
- 16 个主用例全部 `check`/`run`：check 成功 15（`11_dot_class` 为故意语法错误）、run 成功 10；6 个预期失败用例分别覆盖类型/方法/模板/缺文件/步数终止/保留字字段。另 2 个 int 边界探针：`18_int_matrix` run 成功，`17_int_strings` 预期 `ValueError`。合计 check 17/18、run 11/18。

覆盖点：四类型精确匹配、额外字段、单次 RHS、全局 2/局部 1 捕获判据、失败不发布旧绑定仍为 1；`csvRead` 全 string 与显式 `int`；`csvGroupSum` 四键配置、预检先于 IO、不匹配金额不转换、确定性 JSON、无匹配 `{}`；`attempt` 捕获普通 CSV 错误但不吞 `ExecutionLimitError`；`check` 不执行 IO。逐例命令/stdout/退出码见汇总报告。

---

## 12. V2 候选02 实测（历史：v2.0.0；2026-12-04；原值不改写）

> 目的：验证 `SKILL.md` §4.7 / §6.10 / §7 L6 / §9 的 V2 内容可在固定候选上复现；不是学生/AI 盲测，不宣称防错率、Agent 收益或性能。
> 候选：已发布 `dist/lfz.exe`，`lfz 2.0.0`，1,488,384 B，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`（前后一致）。官方回归 Rust 825/825、黑盒 248/248。
> 原始命令/输出：`docs/reports/V2-skill-evidence.md`（含“发布后 dist 复跑”记录；candidate-01 历史见 §9）。

### 12.1 示例文件（check/run）

| 文件 | check | run | 备注 |
|---|---|---|---|
| `01_hello.lfz` | 0 | 0 | `Hello, LFZ!` |
| `02_basics.lfz` | 0 | 0 | 已重写为 `; … ;` 写入日志；**不再使用 `;;`** |
| `03_students.lfz` | 0 | 0 | 原输出不变 |
| `04_wordcount.lfz` | 0 | 0 | 原输出不变 |
| `05_find_index.lfz` | 0 | 0 | `findIndex witnesses passed` |
| `07_v2_features.lfz` | 0 | 0 | 新增；enum/switch/命名实参/范围 |
| `06_find_index_budget.lfz` | 0 | **2** | 设计如此：需 `--max-steps`，`ExecutionLimitError` 不被 `attempt` 吞 |

### 12.2 正例（V2 语义）

| 程序 | 断言 | 结果 |
|---|---|---|
| `probe_features.lfz` | 范围内 `a`/`b`/`rows` 记账；函数内写 `total` 不记账；switch/enum/命名实参输出正确 | exit 0；`a: 10`、`b: 21`、`rows: [[0, 7]]`；`total` 无日志 |
| `a1_plain` vs `a1_scoped` | A1 透明：加/删 `;` 除日志外 stdout 逐字节一致 | 两者均 `6`/`done`；scoped 多一行 `a1_scoped.lfz.(top).total: 6` |
| `early_return.lfz` | `return` 穿出范围 → 不打印；正常闭合 → 打印 | `find([7])` 零日志；`find([])` 打印 `early_return.lfz.(fn find).hit: 9` |
| `-e 'var x=1;…'` | `-e` 伪名 `<command>` | `<command>.(top).x: 2`，exit 0 |
| `run --json` | 调试行走 stderr；stdout 单行 JSON | stdout `{"ok":true}`；stderr 含打印与日志；exit 0 |
| `check` 含范围文件 | 零输出、不求值 | exit 0，stdout/stderr 空 |
| `v2_baseline.lfz` | §9 V2 最小基线 | exit 0；`a: 红`、`seen: 2`、`b: 未知` |
| `skill-l2-mechanical.lfz`（app-dev 反馈，独立复跑） | 把旧 L2 的 `;;` 机械换成两行 `;` | **check 0、run 0，但 name/count/grade 快照全部静默消失**；仅旧 `print` 输出 7 行。结论：`;` **不是** `;;` 的替代品；打印已有变量用 `print` |

### 12.3 负例（逐条匹配 spec 消息）

| 场景 | 类 | 消息（实测） | 退出码 |
|---|---|---|---|
| `let x = 1 ;` | `SyntaxError` | `调试分号 ';' 必须独占一行` | 2 |
| `;;` | `SyntaxError` | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` | 2 |
| 只有开启 `;` | `SyntaxError` | `调试范围未闭合：缺少配对的 ';'` | 2 |
| 块内 `enum` | `SyntaxError` | `枚举声明只能出现在模块顶层` | 2 |
| `enum E { A = 1 }` | `SyntaxError` | `枚举成员值必须是字符串字面量` | 2 |
| `E = 1` | `TypeError` | `不能重新赋值枚举 'E'` | 2 |
| `E.A = "x"` | `TypeError` | `枚举 'E' 的成员不可修改` | 2 |
| switch 无匹配无 default | `ValueError` | `switch 没有匹配的 case，且缺少 default（值：9）` | 2 |
| switch case 重复 | `ValueError` | `switch 的 case 值重复：1` | 2 |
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

### 12.4 旧 `;;` 残留

- `SKILL.md` / `README.md` / `VERIFICATION.md` / `prompt-template.md` / `docs/guide/ai/README.md`：仅保留迁移说明与负例（`';;' 已废弃…`、`;;` 是旧 dump 的说明）；无正向示例。
- `docs/guide/ai/examples/02_basics.lfz`：已重写为 `; … ;`；仓库内 `examples/` 其它文件无 `;;`。
- 历史报告 `docs/reports/T30-*` 不改写（v1 语义，已被 V2 取代）。

### 12.5 未覆盖

- 未跑 V2 Agent 对照（无新学生/新任务对照），因此不宣称 Agent 收益、防错率或学习曲线改善。
- 未重跑 R304/性能、未验证 Linux；候选02 仅用于指南示例实跑。

---

## 13. 现行 dist 复验（`lfz 2.0.1`，2026-12-07）

> 目的：复核本 SKILL 在当前交付二进制上的可运行性，并与 §12 的 v2.0.0 历史证据分开。**不是新的 Agent 盲测**，不宣称防错率/性能；也不把 2026-12-06 的 V2 Agent 对照（N=4、未观察到优势）冒充为对本修订版 SKILL 的受控验证。
> 流程：先静态扫描旧版（版本/REPL/fmt/陷阱计数/内置表/章节位置）并用负例确认实际行为，再做最小精确修订；以下是修订后的复验。旧版错误点见本轮 STATUS/JOURNAL 与 git diff。
> 环境：仓库根目录、Windows PowerShell；`dist\lfz.exe` = `lfz 2.0.1`，1,485,824 B，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`。原始 stdout/stderr 保存在 `Temp/aidx-reverify/`（临时件，不入库）；以下命令可复现。中文输出用 `cmd /c` 重定向以保留 UTF-8。

### 13.1 7 个分级示例（check / run）

| 文件 | check | run | stdout 摘要 |
|---|---|---|---|
| `01_hello.lfz` | 0 | 0 | `Hello, LFZ!` |
| `02_basics.lfz` | 0 | 0 | 3 行写入日志 + `hello, LFZ` / `7 / 2 = 3.5` / `div(7, 2) = 3` / `-7 % 3 = 2` / `round` 两行 / `grade = high` |
| `03_students.lfz` | 0 | 0 | `ranking (desc):`、`Alice:  93`/`Cara:  88`/`Bob:  67`、`members: Alice, Bob, Cara`、`average: 82.67`、`top: Alice (93)` |
| `04_wordcount.lfz` | 0 | 0 | `total=13, distinct=8`、`the:  4`/`fox:  2`/`jumps:  2` |
| `05_find_index.lfz` | 0 | 0 | `findIndex witnesses passed` |
| `06_find_index_budget.lfz` | 0 | **2** | 设计如此：`lfz --max-steps 200 --timeout-ms 2000 run …` → `ExecutionLimitError: 执行步数预算已耗尽` |
| `07_v2_features.lfz` | 0 | 0 | 两行写入日志（`rows`/`total`）+ `已付款`/`未知(refunded)`/`10`/`0`/`paid`/`3`/`true`/`5`/`[{amount: 6, status: "paid"}, {amount: 7, status: "pending"}]` |

复现命令：

```powershell
.\dist\lfz.exe check docs\guide\ai\examples\01_hello.lfz
.\dist\lfz.exe run   docs\guide\ai\examples\01_hello.lfz
# …… 02–05、07 同理
.\dist\lfz.exe --max-steps 200 --timeout-ms 2000 run docs\guide\ai\examples\06_find_index_budget.lfz
```

### 13.2 正例（V2 / REPL / fmt / 入口）

| 程序/命令 | 实测 stdout（节选） | exit |
|---|---|---|
| `pos_scope.lfz`（`; … ;`） | `pos_scope.lfz.(top).total: 5`；`pos_scope.lfz.(top).ok: true`；`5`；`true` | 0 |
| `pos_v2_baseline.lfz`（enum/switch/命名实参/范围） | `a: 红`；`seen: 2`；`b: 未知`；`红`；`未知`；`2` | 0 |
| `pos_l5.lfz`（split/闭包/对齐/短路） | `["L", "F", "Z"]`、`[ab  ` 与 `**ab**]` 等对齐行、`false`、`true` | 0 |
| `pos_record.lfz`（§6.9.2 记录解构） | `2`；`1` | 0 |
| `pos_csv_read.lfz`（§6.9.3 `csvRead`） | `4`；`string`；`string`；`东 12 paid`；`13` | 0 |
| `pos_csv_group.lfz`（§6.9.4 `csvGroupSum`） | `{"A":5,"东":10}`；`10`；`{}` | 0 |
| `pos_csv_baseline.lfz`（§6.9.6 最小基线） | `15`；`{"A":5,"东":10}` | 0 |
| `lfz -e`（调试范围，`-e` 源码不需要 `#42`） | `<command>.(top).x: 2`；`2` | 0 |
| `lfz --json run pos_scope.lfz` | stdout `{"ok":true}`；stderr 含两行写入日志 + `5`/`true` | 0 |
| `lfz repl`（pipe：`print(2+3)` + `:quit`） | `5` | 0 |
| `lfz fmt Temp\aidx-reverify\fmt_input.lfz` | 格式化结果写 stdout（行尾空白删除、行首 TAB→SP）；**输入文件字节数不变** | 0 |
| `lfz run Temp\aidx-reverify\neg_no_header.txt` | `1`（非 `.lfz` 由 `run` 加载，豁免 `#42`） | 0 |

### 13.3 关键负例（类名 + 消息 + 退出码；均实测）

| 反例 | 类 | 实测消息（节选） | exit |
|---|---|---|---|
| `let x = 1 ;` | `SyntaxError` | `调试分号 ';' 必须独占一行` | 2 |
| `;;` | `SyntaxError` | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` | 2 |
| 只开 `;` 不闭合 | `SyntaxError` | `调试范围未闭合：缺少配对的 ';'` | 2 |
| 块内 `enum E { A }` | `SyntaxError` | `枚举声明只能出现在模块顶层` | 2 |
| `enum E { A = 1 }` | `SyntaxError` | `枚举成员值必须是字符串字面量` | 2 |
| switch 分支写 `break` | `SyntaxError` | `switch 不会贯穿，不需要 break` | 2 |
| switch 无匹配且无 `default` | `ValueError` | `switch 没有匹配的 case，且缺少 default（值：9）` | 2 |
| switch `case` 值重复 | `ValueError` | `switch 的 case 值重复：1` | 2 |
| `f(a: 1, 2)` | `SyntaxError` | `命名实参必须写在位置实参之后` | 2 |
| `max(a: 1)` | `TypeError` | `内置函数 max 不支持命名参数` | 2 |
| `1` 管道到 `f(b: 2)`（末参已命名） | `TypeError` | `管道注入的参数 'b' 已被显式指定` | 2 |
| `s[0]`（string） | `TypeError` | `运算符 '[]' 不支持 string 与 array / struct` | 2 |
| `let a = 1` 后 `a = 2` | `TypeError` | `不能重新赋值 let 变量 'a'；let 只锁重绑定，不锁内容` | 2 |
| `.lfz` 缺 `#42` | `CosmosAnswerError` | `你忘记了宇宙的答案` | 2 |
| `lfz repl --json` | CLI usage | `lfz: repl 不支持 --json` + 用法 | 2 |

### 13.4 与 §12 的关系

- §12 是 **v2.0.0 候选02**（1,488,384 B、`7088DB02…FBD39`、Rust 825/825、黑盒 248/248）的历史记录，**原值不改写**；其“未跑 V2 Agent 对照”是当时状态。
- 本节是 **v2.0.1** 的当前复验；官方发布状态为 Rust 841/841、黑盒 248/248（见 `PROJECT_STATE.md` / `docs/reports/` 的 v2.0.1 证据）。本轮另实跑 `.\dist\lfz.exe test --json` → `{"ok":true,"total":248,"passed":248,"failed":0,"errored":0}`，exit `0`（完整 JSON 在 `Temp/aidx-reverify/raw-test.json`）。Rust 841/841 未在本轮重跑，沿用发布证据。
- §6.9 的现行复验**只跑了四条正例**（§6.9.2 记录解构、§6.9.3 `csvRead`、§6.9.4 `csvGroupSum`、§6.9.6 最小基线），**未复跑 T30 的全部 18 例**；其余 14 例仍以 T30 历史证据为准。
- V2 Agent 对照（2026-12-06）已执行：4/4 会话 PASS、各 12/12、first_run 4/4、field_misuse=0；OLD 2/2、NEW 2/2，**未观察到新版指南的防错优势**；N=4 个案，不能推断普遍收益。
- 该对照的 **NEW 指南是冻结快照**（其 SHA 与旧 SKILL 文件一致），**不是本次修订后的指南**；不能把 4/4、12/12 或“未观察到优势”说成新版 SKILL 的验证结果，也不能据此虚构新实验。
- 本轮未重跑 R304/性能，未验证 Linux/macOS；不把示例通过当作性能或跨平台结论。
