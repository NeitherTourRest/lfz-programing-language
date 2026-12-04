# LFZ v1 语法规范（syntax.md）

> 本文件是 LFZ v1 的唯一事实源（冻结于 2026-09-23）。变更须先 ADR，后改文档。
> **v2.0.0（2026-12-04）**：新增 §31 调试范围、§32 `enum`/`switch`、§33 命名实参；改写 §2.3/§2.6/§2.8/§3.3/§4.4/§5（A10–A13、A28–A33）/§7/§9/§14/§15。ADR 见 `DECISIONS.md`「LFZ v2 语言身份五项拍板…」；实施契约见 [V2-contract.md](./V2-contract.md)。
> 作者: language-architect ｜ 状态: **spec v1 = FROZEN** ｜ 冻结 ADR: `.opencode/team/DECISIONS.md` D-016「spec v1 冻结」
> 冻结基线: `.opencode/team/DRAFT-LFZ-v0.5.md`（含 3 处冻结前补钉）
> 同族文件: [semantics.md](./semantics.md) ｜ [interface-contract.md](./interface-contract.md)

本文件定义 LFZ 的**形式**：词法、`#42` 文件前导与可移植性策略、文法（EBNF）、语句 / 表达式 / 块、运算符优先级、歧义消解审计、样例程序。**语义**（值模型、引用语义、作用域 / 闭包 / cell、求值语义、错误语义）见 [semantics.md](./semantics.md)；**实现契约**（`Span` / 帧 / `LfzError` / 作用域标签 / 调试日志 / loader 接口 / 内置函数表）见 [interface-contract.md](./interface-contract.md)。

**本文件内容映射（保留原 DRAFT 章节编号以利交叉引用）**：§0、§1、§2、§3（§3.1–§3.5、**§3.8**、**§3.9**）、§4（§4.1、§4.3、§4.4）、§5、§6、§7、§9、§12、§14、§15；**v2.0.0 新增 §31–§33**。
**不在本文件**：§3.6 / §3.7 / §4.2 / §4.5（→ semantics.md）、§8（→ semantics.md §8 与 interface-contract.md §8.1）、§10 / §11 / §13（→ interface-contract.md）。

---

## 0. 相对 v0.2 的差异摘要（用户新指令的落地）

| # | 用户指令 | v0.2 | v0.3 采用 |
|---|---|---|---|
| A | **文件前导 `#42`** | 无 | **新增**：`.lfz` 文件第一行必须恰好 `#42`+行终止符；仅文件模式；无变体；失败抛 `CosmosAnswerError`（§2.2、§6-B、§8）；**v0.4 把"仅文件模式"收窄为"仅 `.lfz` 扩展名文件"，见下表 F** |
| B | **Python 风格错误模型** | `E-xxx` 编号 + 消息模板 | **全量改写**：命名错误类 + 中文消息 + 位置 + 插入符 + traceback；**取消编号**；新增 `CosmosAnswerError`（§8） |
| C | **可移植性** | UTF-8 无 BOM；`LF/CRLF/CR` | **放宽**：跳过 BOM；接受 `\n/\r\n/\r`；非 UTF-8 清晰报错；`#42` 仍严格（§2.1、§6-B7/B8） |
| D | 样例必须带头 | 无头 | **所有样例程序加 `#42` 首行**（§9） |
| E | AI 指南 / test-runner | 无要求 | **新增硬性要求**：AI 指南写死 `#42` 首行 + 错误类清单；runner 契约要求测试文件带头（§11，见 interface-contract.md） |

**连带修订**：
- 错误码 → 类名映射表（§13，仅追溯用，不进入用户输出）。
- EBNF：`program` 增加 `[ preamble ]`（§7）——**v0.5 已删，改由 loader 消费（M2）**。
- Rust 实现新增 **loader 阶段**、**AST `Span`**、**调用栈（traceback）**（§10）；调试输出（v2.0.0）使用**作用域标签 + 写入日志**（见 interface-contract.md §10.5 / §31）。
- 保留：5 大特色（D-007）、Rust（D-011）、float 与 `int→float` 加宽、花括号块、换行终结语句、**`; … ;` 调试范围（v2.0.0 取代 `;;`）**、`${}` 插值、A1–A33 全部歧义规则（v2.0.0 增 A28–A33）。

### v0.3 → v0.4 差异摘要（用户本轮拍板落地）

| # | 变更点 | v0.3 | v0.4 采用 |
|---|---|---|---|
| F | **前导检查触发条件** | "文件即需前导"（凡从文件路径加载即要求 `#42`，**不限扩展名**） | **仅按扩展名触发**：扩展名（ASCII 大小写不敏感）== `lfz` 才校验；**非 `.lfz` 文件豁免**（§2.2.0、B11、§7） |
| G | `CosmosAnswerError` 源码行显示 | 不显示第 1 行原文/插入符 | **保持**（**已定**；§8.2、B10） |
| H | 空程序体 | 允许（`#42` + 行终止符即合法） | **保持**（**已定**；B2、§7） |
| I | `hint` / `提示：` 行 | v1 不输出（§14-4 列为"可选"议题） | **明确写死 v1 不输出**；可选能力**列入 v1.1 backlog**（§8.1） |
| J | `#42` 后行终止符 | 必须紧跟行终止符 | **保持**（**已定**；3 字节 `#42` → `CosmosAnswerError`；B2） |
| K | §14 开放问题 | 5 项待拍板 | **清掉 5 项**；仅剩 v0.2/v0.3 **遗留默认 4 条**（§14） |

### v0.4 → v0.5 差异摘要（A/B/C 全部落地）

> A = 用户 7 条「语义定稿」拍板；B = runtime-dev 可求值性必修 13 条；C = core-dev 可解析性必修 M1–M6 / N1–N2。本节差异摘要仅列**语法/形式**相关项 + 索引；语义项全文见 [semantics.md](./semantics.md)。

| # | 变更点 | v0.4 | v0.5 采用 |
|---|---|---|---|
| A3 | **除法 / 取模** | 未定义 `/`；`div` 未冻结 | `/` 恒返回 `float`（真除法）；`div(a,b)` = **向下取整**（Python `//`）；`%` = **Python 取模**（符号随除数）（§2.3 词法记法；语义见 semantics.md §4.2） |
| B12 | `i64::MIN` 字面量 | 未处理 | `-9223372036854775808` **必须合法**；INT 承载原文 + 一元负号特判；越界字面量 → `SyntaxError`（§8.1；实现见 interface-contract.md §10.8） |
| M1 | `${…}` 内裸换行 | 未定义 | **禁止**：lexer 在 `INTERP` / `STR` 遇裸 `\n` → `SyntaxError`（§2.8） |
| M2 | EBNF `[preamble]` | parser 可见 | **改为 loader 消费、parser 不可见**：`program` 去掉 `[preamble]`（§7） |
| M3 | `=> {…}` 歧义 | 未明确 | **写死为块**（`fn f() => {…}`、`(x) => {…}` 均为块体）；要返回 struct 须 `=> ({…})`（§3.3、§7） |
| M4 | `_` 绑定范围 | 未定义嵌套 | `_` 只绑定**词法上直接包含它的最近管道 RHS**；**lambda 体内 `_` 非法**（§4.3） |
| M5 | 未列出转义 | 未定义 | 未列举转义（`\q`、`\{` 等）→ `SyntaxError`；STR 内 `{`/`}` 无需转义（§2.8） |
| M6 | `format_spec` 交接 | 含糊 | lexer 产出 **`FORMAT_SPEC` 原始文本 token**；AST 插值节点存 `format_spec: Option<String>`（§2.8、§7；实现见 interface-contract.md） |
| N1 | `CallFrame.span` | §10.3 含糊 | 澄清为"该帧当前求值节点 span"，与 §8.3 示例 2 对齐（interface-contract.md §10.3） |
| N2 | B12 `//#42` 反例 | 表述有误 | 仅当在 `.lfz` **第 1 行**时才 `CosmosAnswerError`；其它行 `//#42` 是合法注释（§6-B12） |

> 语义项（A1/A2/A4/A5/A6/A7、B1–B11/B13）全文见 [semantics.md](./semantics.md) §4.5 与 §8；B8/B10/B11 的实现契约见 [interface-contract.md](./interface-contract.md) §10。

---

## 1. 语言身份（不变）

LFZ（读作 "elf-zee"）是**动态类型、表达式导向的通用脚本语言**，魂为一句话：

> **「万物皆值，值皆可流；一种结构，两种面孔。」**

- **万物皆值**：`if`、块、函数、数组、结构体全是值；块的值 = 最后一条表达式的值；函数体末尾表达式的值 = 返回值（`return` 仅用于提前退出）。
- **值皆可流**：任何值都能顺 `|>` 管道流向下一函数，`_` 占位符可把它精确塞进任意参数位。
- **一种结构，两种面孔**：复合类型仅 `array`（有序）与 `struct`（无序键值）；`struct` 同时具备对象面孔（`.字段`/方法）与字典面孔（`["键"]`），同源存储。
- **无魔法 / 确定性**：无 truthiness（条件必须 `bool`）、无隐式转换（唯一例外 `int→float` 按 IEEE 加宽，**加宽可能不精确**，见 [semantics.md](./semantics.md) §4.5.7）、越界/缺字段/整数溢出/类型不符一律结构化报错。
- **仪式感（v0.3 新增；v0.4 收窄触发面）**：每个 **`.lfz` 文件**（按扩展名判定，大小写不敏感）以 `#42` 起手——「宇宙的答案」，缺失即 `CosmosAnswerError`；**非 `.lfz` 文件**与 REPL/stdin/`-e` 豁免。

**与现有语言的差异一句话**：F# 的管道（尾参注入）+ Elixir 的 `_` 插位 + Python 的动态易用与换行风格 + C 的花括号块 + Rust 的"无隐式/溢出即错"纪律 + 一种自成一体的"字典=对象"统一 struct + 独一无二的 `#42` 文件前导与 `CosmosAnswerError`。

---

## 2. 词法基础（v0.3 修订）

### 2.1 源文本、编码与行终止符（修订）

- 文件后缀 `.lfz`；源码编码 = **UTF-8**。
- **BOM（`U+FEFF`）**：文件**开头**若有 UTF-8 BOM（字节 `EF BB BF`）→ **静默跳过**，不作为源码内容、不报错。仅跳过一个 BOM。
- **行终止符**接受三种：`\n`（LF，`U+000A`）、`\r\n`（CRLF，`U+000D U+000A`）、`\r`（CR，`U+000D`）。加载器**统一归一化为 `\n`**（§2.2）。
- **非 UTF-8** → `SyntaxError`（消息见 [semantics.md](./semantics.md) §8）。**判定顺序：先编码校验，后前导校验**（见 §2.2）。
- **缩进与空白纯视觉**：`空格` / `Tab` 只作 token 分隔，**不决定块结构**（块由 `{}` 决定）。
- **字符串内不允许裸（未转义）行终止符** → `SyntaxError`（§2.8）。
- **文件扩展名决定"是否要求前导"**（v0.4 新增）：仅当路径扩展名（ASCII 大小写不敏感）== `lfz` 时要求 `#42` 前导；非 `.lfz` 文件豁免。判定规则见 §2.2.0。

### 2.2 文件前导 `#42`（v0.3 核心新增；v0.4 改为按扩展名触发）

#### 2.2.0 文件扩展名判定（v0.4 新增，规范性）

**前导 `#42` 的强制，仅由「路径的扩展名」决定**（不再"凡文件皆需前导"）。

```
ext(path):
  1. 取路径的最后一个路径分量：按 '/' 与 '\' 两者切分，取最后一段。
     （盘符 'C:' 中的 ':' 不参与切分，故 Windows 路径安全。）
  2. 若该分量不含 '.' -> 无扩展名。
  3. 否则取【最后一个 '.'】之后的子串为扩展名（可为空串）。
  4. 扩展名与 "lfz" 比较时按 ASCII 大小写不敏感。
```

- **是 `.lfz` 文件（要求前导）**：`foo.lfz`、`Foo.LFZ`、`a.b.Lfz`、`x.lfZ`。
- **非 `.lfz` 文件（豁免前导）**：`foo.txt`、`foo`（无扩展名）、`foo.`（扩展名为空串）、`.gitignore`（扩展名 `gitignore`）、`foo.lfz.bak`（扩展名 `bak`）、`foo.lfz.txt`（扩展名 `txt`）。
- **大小写不敏感**（Windows 友好）：`.lfz` / `.LFZ` / `.Lfz` / `.lfZ` 均视为 `.lfz`，仅按 **ASCII** 折叠（不涉及 Unicode 大小写）。
- **判定只看路径字符串**：不访问文件系统、不解析符号链接或 Windows 8.3 短名；同名不同扩展名严格区分；`lfz run` 传入什么路径，就按该路径字符串判定。
- **无路径即无扩展名**：REPL / stdin / `-e` 无路径 → 不是 `.lfz` 文件 → 豁免（§6-B9）。

#### 2.2.1 前导定义（规范性）

1. 前导是一行**恰好等于** `#42` 的内容（三个字符：`U+0023` `U+0034` `U+0032`），**其后必须紧跟一个行终止符**（`\n` | `\r\n` | `\r`）。**仅三字节 `#42`、无行终止符 → `CosmosAnswerError`**（**v0.4 已定**；§6-B2）。
2. **`#` 是「文件开头专用符号」，与注释无关**：注释仍用 `//` 与 `/* */`。`#` 出现在前导位之外的任何位置（字符串 / 注释 / 格式说明符之外）→ 非法字符 `SyntaxError`。
3. **触发条件 = 扩展名为 `.lfz`（ASCII 大小写不敏感）的文件**（§2.2.0）。分三档：
   - **(a) `.lfz` 文件**：**要求**前导；缺失/违规 → `CosmosAnswerError`。
   - **(b) 非 `.lfz` 文件**（如 `.txt`）：**不要求**前导；即使经 `lfz run` 执行也**不校验**（仍是文件模式：UTF-8 校验、跳 BOM、归一化行终止符、错误用真实路径）。
   - **(c) 非文件入口**（REPL / stdin / `-e`）：**豁免**前导。
4. **不允许任何变体**：`# 42`、`#42abc`、`#43`、`#42 `（尾随空格）、`#42\t`、`##42`、前导空行/空格、BOM 之后的空行——全部违规。
5. 不满足 → 抛 **`CosmosAnswerError`**，用户可见消息**恒为**「你忘记了宇宙的答案」，**不显示编号、不显示 hint、不显示第 1 行原文/插入符**（**v0.4 均定**；语义见 [semantics.md](./semantics.md) §8）。

#### 2.2.2 加载器算法（唯一确定，逐字节）

```
load_file(path):
  1. is_lfz = ( ext(path) 按 ASCII 大小写不敏感 == "lfz" )。     // §2.2.0
  2. 读入全部字节。
  3. 按 UTF-8 解码整文件；解码失败 -> SyntaxError（编码错误），终止。
     （先编码、后前导：非 UTF-8 文件报编码错，而非 CosmosAnswerError；所有文件皆然。）
  4. 若文本以 U+FEFF 开头 -> 去掉一个该字符（仅一次）。
  5. 将文本中 \r\n 与单独 \r 归一化为 \n。
  6. 若 !is_lfz：
       - 不校验、不消费前导；line_base = 0；交接 lexer。
  7. 若 is_lfz：
       a. 若文本为空 -> CosmosAnswerError（line 1）。
       b. 若前 3 个字符不严格等于 "#42" -> CosmosAnswerError（line 1）。
       c. 若第 4 个字符不是行终止符（已归一化为 \n；若是 EOF 或其它字符，
          含空格/Tab/字母/第 2 个 '#'）-> CosmosAnswerError（line 1）。
       d. 消费 "#42" 三字符与其后的 \n（即整个前导行）；
          **不产出任何 token（含不产出 NEWLINE）**。
       e. line_base = 1（前导占原第 1 行）；交接 lexer。
load_source(text):          # REPL / stdin / -e 使用
  跳过前导校验；仍做解码(3)/跳 BOM(4)/归一化(5) 中适用步骤；
  line_base = 0。
```

**行号语义（v0.4 明确，规范性）**：lexer 报告的 `line` = **本地行号 + `line_base`**，本地行号自 1 起（body 首行 = 本地 1）。
- **`.lfz` 文件**：body 首行 = 1 + 1 = **2**（前导 = line 1）。
- **非 `.lfz` 文件 / `load_source`**：body 首行 = 1 + 0 = **1**。

**规则冲突消解（规范性）**：
- `#` 只在**加载器的文件前导位**（`is_lfz` 的步骤 7d）被消费；lexer 的 CODE 模式**从不接受** `#`。
- 因此 `#` 合法出现的场景**仅**：(a) `.lfz` 文件前导位；(b) 字符串文本内（STR 模式）；(c) 注释内；(d) 格式说明符文本内（§2.8）。其余一律 `SyntaxError`。

### 2.3 多字符记号的最大匹配表（沿用 v0.2 §2.2）

词法采用**最长匹配（maximal munch）**。完整记号表（长→短，**必须整体识别**）：

```
=>   ==   !=   <=   >=   &&   ||   |>
+=   -=   *=   /=   %=
//   /*   */
(   )   [   ]   {   }   ,   :   .   _
=   <   >   !   +   -   *   /   %   ;
```

- **`;` 是单字符记号**：**不存在** `;;` 记号（`;;` 恒为两个 `SEMI`）；`;` 只出现在调试范围产生式（§31），**不是**语句分隔符，也不产生空语句。

- **`#` 不是记号**：只在 **`.lfz` 文件**的前导位由加载器消费，CODE 模式下出现即非法字符（§2.2）。
- **禁止合成**（不存在这些记号，必须拆开）：`>>` `<<` `++` `--` `->` `..` `??` `::` `|` `&`。
- `//` **恒为行注释**，绝不构成除法运算符。**除法语义（v0.5 定稿，A3）**：`/` 恒为**真除法**并返回 `float`（`7 / 2 == 3.5`）；**整数向下取整除法**用内置 `div(a, b)`（等价 Python `//`）；`%` 为 **Python 取模**（结果符号随除数，`-7 % 3 == 2`）。详见 [semantics.md](./semantics.md) §4.2。

### 2.4 注释（沿用 v0.2 §2.3）

- 行注释 `// … 到行尾`（**不含**行尾换行；其后换行仍是 `NEWLINE` 记号）。注释内 `#` 是普通字符。
- 块注释 `/* … */`，**不可嵌套**；一个（**已闭合**的）块注释经词法后**等价于一个空格**。
  - **规范性**：块注释**不产生** `NEWLINE`，**不充当语句分隔符**。跨行块注释把两行粘成一条逻辑行 → 若导致两条语句相邻则 `SyntaxError`（A22）。
  - **规范性（v1 补钉）**：**未闭合块注释**——`/*` 之后直到 **EOF** 仍无匹配的 `*/` → **`SyntaxError`**（子消息 `块注释在此处未闭合（缺少 '*/'）`，见 [semantics.md](./semantics.md) §8.1）；`span` 指向 `/*` 中的 `/`。**禁止**静默消费至 EOF 当作空白：「等价一个空格」**仅**适用于**有匹配 `*/` 的闭合块注释**（与 §2.8 字符串遇 EOF → `SyntaxError` 同源）。

### 2.5 空白与换行（沿用 v0.2 §2.4）

- 空白 = 空格 / Tab / `\r`（归一化前）/ **闭合**块注释（未闭合块注释见 §2.4）。
- **`NEWLINE` 是独立记号**（值 `\n`，加载器已归一化）。其"是否有效"由**解析器的换行模式栈**决定（§3.2），**不是**词法阶段按括号深度统一抑制。

### 2.6 标识符与关键字（沿用 v0.2 §2.5）

```
IDENT = (letter | "_") , { letter | digit | "_" } ;
letter = "a"…"z" | "A"…"Z" ;
```

- **仅 ASCII**。
- **保留 token**：单独一个 `_` 不是标识符，而是占位符 token `PLACEHOLDER`（只用于管道右侧，A24）。`_x`、`x_` 是普通标识符。
- **关键字（v1 保留，不可作标识符）**：
  `let` `var` `fn` `return` `if` `else` `while` `for` `in` `break` `continue` `struct` `true` `false` `nil` `self` `switch` `enum`
- **上下文关键字（v2.0.0）**：`case` / `default` **只在 switch 分支位**被当作关键字；其余位置仍是普通 `IDENT`（`r.default`、`{ default: 1 }`、`let case = 1` 合法）。`switch` / `enum` 是**保留字**，`r.switch` / `r.enum` 需写 `r["switch"]` / `r["enum"]`。
- **未来保留（当前使用即 `SyntaxError`）**：
  `match` `class` `import` `from` `try` `catch` `rescue` `yield` `async` `await` `and` `or` `not` `is`
- **关键字不可作裸字段名（v1 补钉，规范性）**：**关键字**（上两段共 18 个 + 未来保留字）**不能**作为**点访问的字段名**（`.字段`）、**struct 成员名**（`member`）或**字面量字段名**（`field_init` 的 `IDENT` 形式）——这些位置要求 `IDENT`，关键字不满足，故 `r.self` 与 `{ self: 1 }` 均为 `SyntaxError`。需要以保留字为键时，用**字符串键**：`r["self"]` / `{ "self": v }`（`STRING` 键不受限；见 §7 `field`/`field_init`/`member`、§9.4 样例）。`case` / `default` 不是保留字，不受本条限制。

### 2.7 数值字面量（沿用 v0.2 §2.6）

```
INT   = dec_int | "0x" hex_digits | "0b" bin_digits | "0o" oct_digits ;
FLOAT = digit {digit|"_"} "." digit {digit|"_"} [exponent]
      | digit {digit|"_"} exponent ;            (* 指数式无小数点，如 1e10 *)
```

- `1_000`、`0xFF`、`0b1010`、`0o755`、`3.14`、`2.5e-3`、`1e10` 合法。
- **边界（消歧）**：小数点后**必须**有数字 → `1.` 是 `INT(1)` 紧跟 `.`（字段访问，A23）；`.5` 非法（须写 `0.5`，`SyntaxError`）。不存在 `..` 记号。

### 2.8 字符串与插值（沿用 v0.2 §2.7，补 3 条）

**词法产出结构化记号**（不是单个 `STRING` token），供 parser 组合：

```
STRING_BEGIN  TEXT(片段)  INTERP_BEGIN  <普通代码记号流>  [FORMAT_SPEC]  INTERP_END  STRING_END
```

**lexer 模式栈** `M ∈ { CODE, STR, INTERP }`：

1. `CODE` 下遇 `"` → 发 `STRING_BEGIN`，push `STR`。
2. `STR` 下：
   - 普通字符 → 累积为 `TEXT`（遇 `"` 结束发 `STRING_END`）；转义 `\n \t \r \\ \" \e \$` 在 `TEXT` 中解码（`\e` = ESC 0x1B）。**`#` 是普通字符**（`"#42"` → 文本 `#42`）。**未列出的转义（如 `\q`、`\{`、`\'`、`\0`）→ `SyntaxError`**（消息见 [semantics.md](./semantics.md) §8.1）；**`{` / `}` 在 `STR` 内是普通字面字符，无需转义**（M5）。
   - 遇 **`${`** → 发 `INTERP_BEGIN`，置**花括号深度 `depth = 1`**，push `INTERP`，转入 `CODE`。
   - 遇未转义 `"` → 发 `STRING_END`，pop。
   - 遇**裸行终止符**（`\n`）→ `SyntaxError`（字符串未闭合，见 §8）。(**补充规则 1**)
   - 遇 EOF → `SyntaxError`（字符串未闭合）。
   - **`{` / `}` 在 `STR` 模式下是普通字面字符**（无特殊含义，A14）。
3. `INTERP` 模式（即 `CODE` 模式下）：
   - `{` → `depth += 1`；`}` → `depth -= 1`；当 `depth` 归 0 → 发 `INTERP_END`，pop 回 `STR`。
   - 遇 `"` → 递归进入 `STR`（嵌套字符串）；从 `STR` 返回后仍处于 `INTERP`，`depth` 不变。
   - **遇裸行终止符 `\n`（任何 `depth` 下）→ `SyntaxError`**（插值表达式**不跨物理行**，即使括号内也不行——这是 §3.1「括号续行」的**唯一例外**）。**（M1，写死为"禁止"）**
   - 在 `depth == 1`（相对 `INTERP` 的顶层）、**`(`/`)` 与 `[`/`]` 深度均为 0**、且遇到第一个 `:` → 记为 **format-spec 分隔点**；`:` 之后到匹配 `}` 之间的**全部原始字符**由 lexer 以一个 **`FORMAT_SPEC` 原始文本 token** 发出（不再逐字符走 `CODE` 记号化），其文本即 `format_spec`。**（v2.0.0 补钉）** 括号/方括号深度在 `INTERP` 内的 `CODE` 记号流中维护；只有回到括号外，`:` 才是格式分隔符。这样 `"${f(a: 1)}"` 里的 `:` 属于命名实参（§33），而 `"${x:>5}"` 仍是格式说明符。**规范性**：深度为 0 的**第一个** `:` 之后不再有第二个分隔点；括号内出现的 `:` 一律按普通 `CODE` 记号处理。
   - 遇到 `INTERP` 的 EOF → `SyntaxError`（字符串未闭合）。
4. 后缀格式说明符：
   ```
   format_spec = [ [fill] align ] [sign] [width] [ "." precision ] [type] ;
   align = "<" | ">" | "^" ;  type = "d" | "x" | "X" | "o" | "b" | "f" | "e" | "s" ;
   ```
   - **format_spec 是原始文本**（非 CODE 模式）：其中的 `#` 等字符按字面处理，**不触发非法字符**。(**补充规则 2**)
   - 非法说明符 → `ValueError`；说明符与值类型不符 → `TypeError`（见 [semantics.md](./semantics.md) §8）。(**补充规则 3**)
   - **format_spec 交接（M6，规范性）**：lexer 产出 `FORMAT_SPEC` token（承载原始文本）；parser 据此构造插值节点，**AST 节点字段为 `format_spec: Option<String>`**（无 `:` 时为 `None`）。`format_spec` 文本内**不解析 `#` / `{}` / 转义**，一律按字面处理。

**无冲突理由（规范性）**：块/字面量的 `{}` 出现在 `CODE` 模式；插值仅由 `$` 前缀的 `${` 触发且发生在 `STR`→`INTERP` 模式内。两个字符集在**模式上互斥**，故 `${…}` 与块花括号**不可能冲突**。`$` 后非 `{` → 字面 `$`。

---

## 3. 语句、块、换行（沿用 v0.2 §3；错误码改为类名；v0.5 增补 §3.3 M3「`=> {` 为块」）

> 本节定义语句与块的**形式**；`; … ;` 调试范围的**语义**（§3.6）与值显示形式（§3.7）见 [semantics.md](./semantics.md)。

### 3.1 语句终结规则（否定式）

- **没有**语句分隔符。**一条语句占一条逻辑行**（same-line 两条语句**不可能**）。`;` **不是**分隔符，它只是调试范围的开关（§31）。
- **唯一**的换行续行手段是**括号**：`( … )`、`[ … ]`，以及**字面量/声明体** `{ … }`。括号内换行被忽略。
- **不允许**行尾运算符续行，**不允许**反斜杠续行，**不允许**行首 `.`/`|>` 续行（A2）。

### 3.2 解析器换行模式栈（**必须由 parser 管理**）

> 为什么不能只按 lexer 括号深度？因为块可嵌在 `()`/`[]` 里，例如 `f(fn(x){ let y=x \n y })`——若在 `(` 内统一抑制换行，块内语句就会粘连。故换行是否有效**只能由 parser 依上下文决定**。

解析器维护 `NLMode ∈ { SIG, IGN }` 栈（初始 = `SIG`）：

| 进入构造 | push | 该上下文内 `NEWLINE` |
|---|---|---|
| 程序顶层 / **块 `{`**（if/while/for/fn/lambda/else 的函数体） | `SIG` | **有效**：终结语句 |
| 实参表 `( … )`、数组字面量 `[ … ]`、**struct 字面量/声明的成员表 `{ … }`** | `IGN` | **忽略**：当空白跳过 |

- `IGN` 模式下：解析器**跳过**所有 `NEWLINE` 记号。
- `SIG` 模式下：`NEWLINE` 终结当前语句。
- 嵌套时**各构造独立 push/pop**：例如 `f(fn (x) { … })` 中，`(` 压 `IGN`，块 `{` 再压 `SIG`，块内换行有效；块闭合 pop 回 `IGN`。
- **块 `{` 与 字面量 `{` 的判定**：完全由**文法位置**决定（§3.3），不靠词法。

**语句终结检查**：每条语句解析完后，下一个有效记号**必须**是 `NEWLINE`（消费连续多个）、`}` 或 `EOF`；否则 `SyntaxError`（同一逻辑行出现两条语句）。

### 3.3 `{` 的两种角色：块 vs struct 字面量

按**文法位置**二分，二者并集覆盖全部可能，无重叠：

1. **块位置（block-required）**：紧跟下列头部之后（中间允许换行，§3.5）：
   `if <expr>`、`else`、`while <expr>`、`for <id> in <expr>`、`fn <name>(<params>)`、`fn (<params>)`、`(<params>) =>`、`struct <Name>`、**`enum <Name>` 的成员表**、**`switch <expr>` 的分支表**、**`case <const>` / `default` 后的体块**（§31–§32：这些 `{` 不是 struct 字面量）。
   → 此处 `{` **是块**。
2. **表达式位置**：其余一切期待表达式之处遇到 `{`（可选前置类型名 `IDENT`）→ **struct 字面量**。
   - 含**语句起始处**的 `{`：LFZ **没有"裸块语句"**，故语句首 `{` 恒为**匿名 struct 字面量**（A9）。**规范性钉死（v1 补钉）**：语句位 `{ … }` ≡ `expr_stmt` → `expression` → … → `struct_lit`（§7）；其成员按 `field_list` 解析，故
     - 正例：`{ "k": 1 }`（合法，匿名 struct 字面量表达式语句，值被丢弃）、`{ }`（合法，**空**匿名 struct）。
     - 反例：`{ let x = 1 }` → **`SyntaxError`**（`let` 非 `field_init` 的 `(IDENT|STRING)` 头）；`{ ; }` → **`SyntaxError`**（`;` 不能出现在成员表内；在 `fn`/`if`/`while`/`for`/`switch` 分支的**真块体**内仍合法）。
     - 程序顶层 / 块体**不存在**「裸 `{` 开新作用域」语法；作用域仅由 `if`/`while`/`for`/`fn`/`lambda` 体、`switch` 分支体与 struct 字面量成员表产生。**调试范围 `; … ;` 不产生作用域**（§31）。
   - **例外**：`if`/`while` 条件位、`for` 可迭代位与 `switch` 被匹配位**禁止裸 struct 字面量**（§3.4 / A6 / A28）。

**`=>` 后紧跟 `{` 的判定（M3，v0.5 定稿）**：在**箭头体位置**（`fn <name>(<params>) =>`、`fn (<params>) =>`、`(<params>) =>` 的 `=>` 之后），**若下一个有效记号是 `{`，该 `{` 一律解析为块（block）**，不是 struct 字面量——即 `=> { … }` **恒为块体**。若要在箭头位置**返回一个 struct 字面量**，必须加括号：`=> ({ k: 1 })`。此规则消除 `fn(...) => {…}` 与 `(<params>) => {…}` 的块/字面量歧义。

### 3.4 控制流条件位的"禁裸花括号"规则（采 Rust 规则）

> 问题：`IDENT {` 是"模板实例化"（`Student { x:1 }`），故 `if c { }` 会被误读为条件 `c{…}`。

**规则（规范性）**：解析 `if`/`while` 的条件表达式、`for … in` 的可迭代表达式、**`switch` 的被匹配表达式**（v2.0.0）时，进入 **NO_BRACE_LITERAL 模式**：

- 在该表达式的**最外层**（不在任何 `()`/`[]` 内）遇到 `{` → **终止表达式**，该 `{` 交给块。
- 进入 `(`/`[` 时**临时清除**该限制；离开时**恢复**（只在"最外层"生效）。
- 因此条件里要用 struct 字面量，**必须加括号**（A6）。

### 3.5 头部与块之间的换行

- **块前换行**：当文法**期待一个块**时，解析器先**跳过**任意 `NEWLINE`，再期待 `{`。
- **`else` 前换行**：解析完 `if` 的 consequence 块后，解析器**保存位置 → 跳过 `NEWLINE` 们 → 看下一个有效记号是否为 `else`**；是则消费并解析 `else` 分支，否则**回退**。
- 花括号使块边界明确，故悬挂 `else` **不存在**：`else` 一律绑定**最近的、尚未闭合的** `if`（A4）。

> **§3.6 `; … ;` 调试范围语义** 与 **§3.7 值显示形式** 见 [semantics.md](./semantics.md)。

### 3.8 解析嵌套深度上限（v1.1 补钉，规范性）

> **背景（v1.1）**：递归下降解析器对**深层嵌套**的源码会耗尽调用栈——实测（主线程栈 `SizeOfStackReserve = 1 MiB`，debug 构建）`(` 嵌套约 **62 层**即 `thread 'main' has overflowed its stack`，进程 **abort**、退出码 **`-1073741571`**。为兑现「**任何合法输入都不得使解释器因栈耗尽而崩溃**」，本节钉死**解析期**的嵌套上限。

**规则（规范性）**：

1. **解析嵌套深度（parse nesting depth）** = 递归下降过程中**同时活跃的嵌套构造层数**的峰值。进入下列任一构造的**子结构**时深度 `+1`，离开时 `−1`：
   - 分组 `(` expression `)`；调用实参表的实参、索引下标表达式；
   - 数组字面量 `[ … ]`；struct 字面量 / 实例化的**字段值** `{ … }`；
   - 块 `{ … }`（`if` / `while` / `for` / `fn` / `lambda` / `struct` / `enum` 的体或成员表）及其**条件 / 可迭代表达式**；
   - **`DebugScope` 体**、**`switch` 的各分支体与 `default` 体**（`case` 常量不计表达式深度）；
   - 一元前缀操作数（`-x` / `!x`）；字符串插值 `${ … }` 内的表达式。
   **不**计层：同一层级上的**左结合链**（`a + b + c`、`f(a)(b)(c)`、`a[0][0]`）——它们由**迭代循环**展开（[syntax.md](./syntax.md) §4.4 的二元层骨架），**不**增加解析递归深度。
2. **上限 = `PARSE_DEPTH_LIMIT = 1000`**。深度达到 **1001** 时，**立即**以 **`SyntaxError`** 终止，**绝不**继续递归、**绝不**栈溢出。子消息（逐字符）：**`嵌套深度超限（超过 1000 层）`**（细分表见 [semantics.md](./semantics.md) §8.1）；`span` = **第 1001 层嵌套的开启记号**（`(` / `[` / `{` / `if` / `while` / `for` / `fn` / `${`）的**首字符**。
3. **栈契约（实现要求）**：解析必须在**栈容量 ≥ 64 MiB** 的线程上进行，以保证 `PARSE_DEPTH_LIMIT` 层**可达且不溢出**；**推荐**把整条 `load → lex → parse → eval` 流水线放到既有的 **256 MiB** 大栈线程上（见 [interface-contract.md](./interface-contract.md) §10.9 的量化依据）。
4. **分类不变**：该错误属**加载 / 解析期**，**无** `Traceback` 头（与 `SyntaxError` / `CosmosAnswerError` 同类，[semantics.md](./semantics.md) §8.2）；**不新增错误类**（不新增错误类（现 13 类 + 1 基类））。

- **正例**：`(`×1000 `1` `)`×1000 → 深度恰 1000 → **合法**，正常解析执行。
- **反例**：`(`×1001 `1` `)`×1001 → `SyntaxError: 嵌套深度超限（超过 1000 层）`（`span` 指向**第 1001 个** `(`）；`[`×1001、`{"a":`×1001、`if(true){`×1001、`"${`×1001 同理（各自第 1001 层开启记号处终止）。

### 3.9 表达式 / 语句结构深度上限（AST 深度，v1.1 补钉，规范性）

> **背景（v1.1）**：§3.8 的上限只约束**递归下降的同时活跃层数**；而**左结合链**（`a + b + c`、`a[0][0]`、`f(a)(b)(c)`、`a.b.c`、`x |> f |> g`）由**迭代循环**解析（见 §4.4 的二元层骨架与 §4.1 后缀），**不增加**解析嵌套层，却产出**深左偏 AST**：`1+1+…` 的 T 项链其 AST 深度 = T。求值器**递归**遍历该左脊（`Binary` / `Logical` / `Index` / `Call` / `Field` 的 `left` / `object` / `callee`），故 T 足够大即耗尽求值栈——实测（256 MiB 求值栈线程、debug 构建）`1+1+…` 在 **T = 91700** 项即 `thread '<unnamed>' has overflowed its stack`、进程 abort、退出码 **`-1073741571`**（**`print` 尚未执行 ⇒ 崩在求值递归**，非仅析构）；T = 91650 仍正常。仅靠 §3.8 **不能**消除该路径，故必须对**产出的 AST 深度**另设上限。

**规则（规范性）**：

1. **AST 深度（AST depth）** = 解析产出的**语法树节点嵌套深度**：以 `Program` 为根，对每个节点 `n` 令 `depth(n) = 1 + 其直接语法子节点深度的最大值`（**无子节点者 `depth = 1`**）；**程序的 AST 深度 = 顶层语句深度的最大值**（空程序 = `0`）。其中「直接语法子节点」按各产生式：`Binary`→`left`/`right`，`Logical`→`left`/`right`，`Index`→`object`/`index`，`Call`→`callee`/`args`，**`CallNamed`→`callee`/`args`/`named[].value`/`pipe`**，`Field`→`object`，`Unary`→`operand`，`if`→`cond`/`then_block`/`else`，**`DebugScope`→`body` 内语句**，**`Switch`→`scrutinee`/`arms[].body`/`default`**，块→块内语句，语句→其子表达式 / 子块。**`check_ast_depth`/`DepthNode` 必须登记 `DebugScope.body`、`CallNamed.args`/`named[].value`/`pipe`、`Switch.arms[].body`、`Switch.default`**，否则范围内的长链/管道注入会绕过 10000 层检查。
   - **括号分组透明**（无独立节点，见 §4.4）：`((((1))))` 的 **AST 深度 = 1**，而其**解析嵌套深度 = 4**。
   - **左结合链**：`1+1+…`（T 项）的 **AST 深度 = T**；`a[0][0]…`（T 个 `[0]`）、`f(a)(b)…`、`a.b.c…`、`x |> f |> g…` 同理随链长线性增长，而它们的**解析嵌套深度 = O(1)**。
   - **两度量的关系（关键）**：AST 深度与 §3.8 的解析嵌套深度**正交、不可互推**——`(((1)))` 处前者小后者大，`1+1+…` 处前者大后者小。故**必须分别设限**，§3.8 **不能**替代本条。
2. **上限 = `AST_DEPTH_LIMIT = 10000`**（**独立**常量；数值与 [semantics.md](./semantics.md) §4.5.5 的运行期递归上限**相同**，但**度量不同**：此处为 AST 节点深度，彼处为函数调用帧深度）。任一节点的 AST 深度达到 **10001** 时，**立即**以 **`SyntaxError`** 终止，**绝不**进入求值、**绝不**栈溢出。子消息（逐字符）：**`表达式嵌套过深（超过 10000 层）`**（细分表见 [semantics.md](./semantics.md) §8.1）。
3. **`span`** = **首次使 AST 深度超过上限的那个节点的首字符**（各节点 `span` 规则照各产生式既有定义；链式构造的节点 `span` 通常取其链起点，见 §4.4）。
4. **检查时机与方式（实现要求）**：须在**解析期**判定——构建中**自底向上累加**，或紧接解析之后以**显式栈迭代遍历**——并在**求值之前**拒绝；**检查本身不得以 AST 深度递归**（否则该检查自身即栈溢出）。见 [interface-contract.md](./interface-contract.md) §10.9 **R-S3**。
5. **分类不变**：该错误属**加载 / 解析期**，**无** `Traceback` 头（与 `SyntaxError` / `CosmosAnswerError` 同类，[semantics.md](./semantics.md) §8.2）；**不新增错误类**（不新增错误类（现 13 类 + 1 基类））。
6. **与 §3.8 的分工**：`(` / `[` / `{` / `if` / `while` / `for` / `fn` / `${` 的**嵌套**由 §3.8（1000 层）**先行**触发（递归下降时即达 1001）；本条的 **10000** 主要收口**迭代解析**产生的**左结合长链**（及一切 AST 深度随元素数线性增长、而解析嵌套不增长的构造）。

- **正例**：AST 深度恰为 **10000** 的结构 → 合法。例：`1+1+…`（省略号链共 **9999** 项）作为**表达式语句**（语句包装计 1 层 ⇒ 9999 + 1 = 10000）；`a[0][0]…`（**9998** 个 `[0]`）作为表达式语句（`a` 深 1，+9998 层下标，+1 语句 = 10000）。
- **反例**：AST 深度达 **10001** → `SyntaxError: 表达式嵌套过深（超过 10000 层）`。例：`1+1+…`（共 **10000** 项）作为表达式语句（10000 + 1 = 10001）；`f(a)(b)…`、`a.b.c…`、`x |> f |> …` 的等价长度链同理。`span` 指向首次使深度超限的节点首字符（链式构造通常为**链起点**）。

---

## 4. 表达式、运算符与优先级（沿用 v0.2 §4）

> **§4.2 类型化运算符** 与 **§4.5 求值语义规范** 见 [semantics.md](./semantics.md)。本节含 §4.1 优先级表、§4.3 管道语义、§4.4 优先级修正。

### 4.1 优先级表（高 → 低，全部左结合）

| 级别 | 运算符 | 说明 | 结合性 |
|---|---|---|---|
| 1（最紧） | `()` `[]` `.` | 调用 / 索引 / 字段（postfix） | 左 |
| 2 | `-` `!`（一元前缀） | 取负 / 逻辑非 | 右（前缀） |
| 3 | `*` `/` `%` | 乘 / 除 / 取模 | 左 |
| 4 | `+` `-` | 加 / 减 / 字符串连接 | 左 |
| 5 | **`\|>`** | **管道** | 左 |
| 6 | `<` `<=` `>` `>=` | 比较 | 左 |
| 7 | `==` `!=` | 相等 | 左 |
| 8 | `&&` | 短路与 | 左 |
| 9（最松） | `\|\|` | 短路或 | 左 |

直观规则：**`|>` 比 `+ - * / %` 松，比任何比较/逻辑都紧**（Elixir 位置）。

### 4.3 管道语义（特色 1，parser 阶段脱糖，运行时零开销）

**语法**：`pipe_expr = add_expr { "|>" pipe_rhs }`，`pipe_rhs = postfix | lambda`。

**脱糖规则**（解析期）：

1. `L |> F(a1,…,an)`：若参数中**恰有一个 `_`** → 把 `L` 替换该位；**无 `_`** → `L` **追加为末参**（data-last）；**≥2 个 `_`** → `SyntaxError`。
2. `L |> R`（R 非调用：函数名/方法/lambda）→ `R(L)`。
3. `R` 求值后不是函数 → 运行时 `TypeError`。
4. `_` 出现在右侧之外 → `SyntaxError`（含 `let _ = …` 绑定）。
5. `L |> R1 |> R2` 左结合 = `R2(R1(L))`；`_` 可出现在右侧调用实参的**任意嵌套深度**（但见规则 6）。
6. **`_` 的词法绑定范围（M4，v0.5 定稿）**：`_` **只绑定词法上"直接"包住它的最近一个 `|>` 的 RHS**。判定：从 `_` 沿语法树向外的**第一条** `|>`-RHS 路径若不**穿过任何 lambda 体**，则绑定该管道；否则 `_` **非法** → `SyntaxError`。**推论：`_` 不得出现在任何 lambda（`fn(…) {…}` / `(…) => …`）的函数体内**（λ 体是独立词法作用域）。例：`L |> f(g(_))` **合法**（嵌套调用不穿 λ）；`L |> map((x) => x + _)` **非法**（穿 λ）；`L |> ((x) => _ + 1)` **非法**。

### 4.4 管道优先级的修正（真 bug 已修，采表）

v0.2 已修正 v1 的"表 vs EBNF"矛盾。v0.3 保持：

```
cmp_expr  = pipe_expr { ("<"|"<="|">"|">=") pipe_expr } ;
pipe_expr = add_expr  { "|>" pipe_rhs } ;
add_expr  = mul_expr  { ("+"|"-") mul_expr } ;
mul_expr  = unary     { ("*"|"/"|"%") unary } ;
unary     = ("-"|"!") unary | postfix | if_expr | switch_expr | lambda ;
```

- `1 + 2 |> f` → `(1+2) |> f` → `f(3)` ✅
- `xs |> sum() > 10` → `(xs |> sum()) > 10` ✅
- `xs |> sum() + 1` → **语法错误**（`|>` 右侧仅收 `pipe_rhs`）→ 须写 `(xs |> sum()) + 1`。**有意为之、已写死**（A2）。

---

## 5. 歧义审计与消解（A1–A33；A1–A27 沿用 v0.2/v0.5，A28–A33 为 v2.0.0 新增；错误码统一替换为类名）

> 每条格式：**潜在歧义** → **消解规则** → **正例** / **反例**。所有语法类违规均为 `SyntaxError`，运行类见 [semantics.md](./semantics.md) §8。

- **A1 换行终结语句 vs 括号内换行**：NL 模式栈（§3.2）。`SIG` 内 `NEWLINE` 终结语句；`IGN` 内当空白。正例 `f(a,\n b)`；反例 `let x = 1 let y = 2` → `SyntaxError`。
- **A2 行尾运算符不续行**（Python 式，**括号是唯一续行手段**）。正例 `let x = (1 +\n 2)`；反例 `let x = 1 +\n2` → `SyntaxError`。
- **A3 `{` 前换行**：块期待位先跳过换行再见 `{`；表达式位换行照常终结语句。正例 `if c\n{ … }`；反例 `let p = Foo\n{ x: 1 }` → 两句（陷阱，不报错）。
- **A4 `else` 与 `if` 换行 / 悬挂 else**：跳过换行看 `else`；绑定最近未闭合 `if`。反例 第二个 `else` 无主 → `SyntaxError`。
- **A5 `{}` 双重角色**：纯文法位置判定；无裸块语句。正例 `while c { … }` / `let d = { "k": 1 }`。
- **A6 `if c { … }` 被吞块**：条件/可迭代/**`switch` 被匹配**位 NO_BRACE_LITERAL（§3.4）。反例 `if Point { x:1 }.x > 0 { }`、`switch Point { x: 1 } { … }` → `SyntaxError`。
- **A7 struct 成员分隔符**：**逗号必填**，尾逗号可选，声明体与字面体一致，其 `{}` 内换行忽略。反例 缺逗号 → `SyntaxError`。
- **A8 数组元素 / 实参跨行**：同 A7（逗号必填，换行忽略，尾逗号可选）。
- **A9 语句首 `{`**：恒为匿名 struct 字面量（语句位 ≡ `expr_stmt`→`struct_lit`，§3.3 规则 2；EBNF `statement` **无** `block_stmt` 产生式）。正例 `{ "k": 1 }`；反例 `{ let x = 1 }` / `{ ; }` → `SyntaxError`。
- **A10 `;` 的独占行（v2.0.0）**：`;` 是单字符记号 `SEMI`，**只在独占逻辑行时合法**（该行除它之外只有行首/行尾空白与一个尾随 `//` 注释；文件最后一个 `;` 可无行尾换行）。`x = 1 ;`、`; ;`、`;;`、`;[1]` 均 `SyntaxError`：一般消息 `调试分号 ';' 必须独占一行`，相邻（同行、列 +1）`;;` 用迁移消息。反例 `let x = 1; let y = 2`。
- **A11 `;` 的成对与唯一用途（v2.0.0）**：语句位的 `;` **开启**调试范围，同一语句序列内下一个 `;` **闭合**；`;` 不是语句分隔符、不产生空语句、不出现在任何其它产生式。因此 `for(;;)` 之类写法在第一个 `;` 处即报错（不是被禁用，而是**无法写出**）。见 §31。
- **A12 未闭合 / 多余 `;`（v2.0.0）**：EOF 或所在块 `}` 先于闭合 → `SyntaxError`（`调试范围未闭合：缺少配对的 ';'`，span 指开启的 `;`）。语法上任何语句位 `;` 都先被当作开启，故“多余的闭合”最终以未闭合报错，**不会静默忽略**。
- **A13 `;` 的输出（v2.0.0）**：见 [semantics.md](./semantics.md) §3.6（`<file>.(<scope>).<name>: <value>`、首次写入序、只记数据变量、早退/错误不打印、`--json` 随 `print` 走 stderr）。
- **A14 插值 `${}` 与块花括号**：字符串内 `{`/`}` 是普通字面字符；插值必须由 `${` 触发；模式上互斥，无冲突。
- **A15 插值转义 / 嵌套 / `:` 切分**：`\${` 输出字面 `${`；`$` 后非 `{` 即字面 `$`；仅切分 `depth==1` **且括号/方括号深度为 0** 处的第一个 `:`（v2.0.0 补钉，见 §2.8）。反例 `"${x"` → `SyntaxError`；`"${f(a: 1)}"` 中的 `:` 在括号内，不作格式分隔。
- **A16 一元负号 vs 减法**：`-` 单记号，前缀=一元 / 中缀=减法；无 `--`。`a--b` = `a - (-b)`。
- **A17 管道 `|>` 与换行**：仅同一逻辑行或括号内跨行。反例 第二行以 `|>` 开头 → `SyntaxError`。
- **A18 `|>` vs `||` vs `|`；`=>` vs `==` vs `=`；`//` vs 除**：最大匹配表（§2.3）。单独 `|`/`&` 非法 → `SyntaxError`；`//` 恒为**行注释**。**除法语义见 [semantics.md](./semantics.md) §4.2**：`/` 真除法（返回 `float`）、`div(a,b)` 向下取整、`%` Python 取模；`//` **绝不**是除法运算符。
- **A19 `return`/`break`/`continue` 后换行**：`return` 行尾 = 返回 `nil`；返回值须同行。`break`/`continue` 天然无歧义。
- **A20 lambda `(params) => …` vs 括号表达式**：`( … )` 后前瞻 `=>` → lambda；含逗号只可能是参数表。反例 `(a + b) => c` → `SyntaxError`。
- **A21 赋值 vs 表达式语句（lvalue）**：先按表达式解析；后跟 `assign_op` 则左侧须为 lvalue，否则 `SyntaxError`。反例 `f() = 1`、`a + b = 1`。
- **A22 块注释跨行是否作分隔符**：**不算**（等价空格）；粘出两语句 → `SyntaxError`。
- **A23 数值字面量边界**：小数点后必须有数字；不许前导小数点。反例 `.5` → `SyntaxError`。
- **A24 `_` 占位符 vs 标识符**：单独 `_` 仅可作 `|>` 右侧调用的**位置实参**，且**须词法上直接归属最近管道的 RHS 且不穿 λ**（§4.3 规则 6，M4）；**不得作命名实参的值**（`f(a: _)` → `SyntaxError`）。绑定/主位使用、或出现在任何 lambda 体内 → `SyntaxError`。
- **A25 `>>` 不合成**：拆成两个 `>`；v1 无泛型/移位，无冲突。
- **A26 `if`/`switch`/lambda 后直接后缀调用**：`if_expr`/`switch_expr`/`lambda` 不作 postfix 基，须加括号。反例 `if c {1} else {2}(x)`、`switch x { default {1} }(y)` → `SyntaxError`。
- **A27 `=>` 后 `{` 的角色（M3）**：箭头体位置 `=>` 之后的 `{` **恒为块**；`fn f() => {…}`、`(x) => {…}` 均为块体；要返回 struct 字面量须写 `=> ({ … })`。正例 `fn f() => { 1 }`；反例（意图返回 struct 却未加括号）`fn f() => { k: 1 }` → 块内 `k: 1` 非法语句 → `SyntaxError`。

- **A28 `switch` 与 `{`（v2.0.0）**：`switch` 的被匹配表达式位进入 **NO_BRACE_LITERAL**（同 `if`/`while`），该表达式最外层的 `{` 归 switch 的分支表。正例 `switch s { case 1 { … } }`；反例 `switch s.x { y: 1 } { … }` → `SyntaxError`（要传 struct 字面量须写 `switch (S { y: 1 }) { … }`）。
- **A29 `case` / `default` 的上下文性（v2.0.0）**：二者**只在 switch 分支位**被识别为关键字（该位置不可能是表达式语句）；分支体内部仍是普通 `IDENT`，`let case = 1`、`r.default` 合法。`default` 至多一个且必须最后；`case` 后必须跟 `case_const` 与块。
- **A30 `enum` 成员表（v2.0.0）**：与 struct 成员表同形（逗号必填、尾逗号可选、`{}` 内换行忽略），但成员只有 `IDENT [ "=" STRING ]`，**不允许方法、表达式、插值字符串**。反例 `enum E { A = 1 }`、`enum E { fn f() => 1 }` → `SyntaxError`。
- **A31 `break` 与 `switch` / 函数边界（v2.0.0）**：`break` 到最近循环的路径上若先遇到 `switch` → `SyntaxError`（`switch 不会贯穿，不需要 break`）。**函数/lambda/方法体是 `break`/`continue` 的目标屏障**：其内的 `break`/`continue` 不能指向外层循环（报 `'{kw}' 只能出现在循环体内`）。`continue` 其余情形指向最近循环；分支体内**自己声明的循环**里的 `break` 合法。反例 `for i in xs { switch i { case 1 { break } } }`、`for i in xs { let g = () => { break } }`。
- **A32 命名实参与位置实参（v2.0.0）**：一次调用中位置实参必须全部在前；命名实参之后出现位置实参 → `SyntaxError`（`命名实参必须写在位置实参之后`）；同一调用内命名重复 → `SyntaxError`（`命名实参名重复：'{name}'`）；形参重名 → `SyntaxError`（`参数名重复：'{name}'`）；`self:` → `SyntaxError`（`'self' 不能作为命名实参名`）。`f(a: 1, 2)`、`f(x: 1, x: 2)`、`f(a: _)` 均非法。
- **A33 插值 `:` 与命名实参（v2.0.0）**：`INTERP` 内只有**花括号 depth == 1** 且**括号/方括号深度为 0** 的第一个 `:` 才是格式分隔点（§2.8）；`"${f(a: 1)}"` 合法（命名实参），`"${x:>5}"` 语义不变（格式说明符），`"${{x: 1}}"` 仍是 struct 字面量里的 `:`。反例 `"${f(a: 1):>5}"` 仍是“对调用结果套格式”，合法。

**审计条目数：33（A1–A33；A28–A33 为 v2.0.0 新增）。**

---

## 6. 新增规则的歧义 / 边界审计（B1–B12）★ v0.3 新增；v0.4 修订（B1/B2/B9/B10/B11/B12，按扩展名触发）；v0.5 修订 B12（N2）

> 针对用户本轮新指令（文件前导 `#42` / 错误模型 / 可移植性）逐项给出**规则 + 正例 + 反例**。默认入口模式记为 `FILE`；若涉及其它入口模式则显式标注。

### B1. 空文件（0 字节）
- **规则**：**`.lfz` 文件**要求前导 → 空 `.lfz` 文件 → `CosmosAnswerError`（line 1）；**非 `.lfz` 空文件**不要求前导 → **合法空程序**（执行无输出）。
- 正例：空的 `x.txt`（非 `.lfz`）→ 合法空程序。
- 反例：`build artifacts` 产生的 0 字节 `x.lfz` → `CosmosAnswerError: 你忘记了宇宙的答案`。

### B2. 只有 `#42`、无行终止符（EOF 紧随）——**v0.4 已定**
- **规则**：`.lfz` 文件中 `#42` 后**必须**紧跟行终止符；EOF → `CosmosAnswerError`（line 1）。
- 正例：`#42\n`（合法，**程序体为空亦合法——v0.4 已定**）；`#42\r\n`、`#42\r` 均合法。
- 反例：文件内容恰为 3 字节 `#42`（无换行）→ `CosmosAnswerError`。

### B3. `#42` 前有空行 / 空格 / Tab
- **规则**：前导必须在**第 1 行第 1 列**；任何前置空白 → `CosmosAnswerError`。
- 正例：`#42\nlet x = 1\n`。
- 反例：`\n#42\n…`、` #42\n…`、`\t#42\n…` → 均 `CosmosAnswerError`。

### B4. BOM 位置
- **规则**：仅跳过**文件最开头**的一个 BOM（`U+FEFF`）；之后即要求 `#42`。
- 正例：`<BOM>#42\n…`（合法）；`#42\n…`（无 BOM 亦合法）。
- 反例：`<BOM>\n#42\n…`（BOM 后有换行）→ `CosmosAnswerError`；`<BOM><BOM>#42\n`（双 BOM）→ `CosmosAnswerError`；`\n<BOM>#42`（BOM 非开头）→ `CosmosAnswerError`。

### B5. 前导内容的变体（严格）
- **规则**：第一行内容必须**恰好** 3 字符 `#42`，无任何变体。
- 正例：`#42` + 行终止符。
- 反例（全部 `CosmosAnswerError`）：`# 42`（有空格）、`#42abc`、`#43`、`#42 `（尾随空格）、`#42\t`、`##42`、`#４２`（全角）、`#42;`、`#42//x`。

### B6. `#` 出现在程序中间
- **规则**：CODE 模式下 `#` 非法，除非处于前导位。**字符串内 `#` 合法**；注释内 `#` 合法；格式说明符内 `#` 合法（§2.2、§2.8）。
- 正例：`print("#42")`、`print("# a # b")`、`// #42 这是注释`、`"${x:#>5}"`。
- 反例：`let x = 1 # 2` → `SyntaxError`（非法字符 '#'）；第 2 行 `#42` → `SyntaxError`；`f(#)` → `SyntaxError`。

### B7. CRLF / LF / CR 三种行终止符
- **规则**：三者均接受，加载器归一化为 `\n`。
- 正例：`#42\r\nlet x = 1\r\nprint(x)\r\n`、`#42\n…`、`#42\r…`。
- 反例：`#42<U+2028>…`（行分隔符非三种之一）→ `CosmosAnswerError`；混合 `\r\n` 与裸 `\r` 仍合法（各自归一化）。

### B8. 非 UTF-8 编码
- **规则**：**先编码校验、后前导校验**；非 UTF-8 → `SyntaxError`（非 `CosmosAnswerError`）。
- 正例：UTF-8（带/不带 BOM）皆可。
- 反例：文件含非法字节 `0xFF 0xFE` → `SyntaxError: 文件不是合法的 UTF-8 编码（首个非法字节位于 0x…）`。

### B9. REPL / stdin / `lfz run -e` / 非 `.lfz` 文件 豁免
- **规则**：只有**扩展名为 `.lfz` 的文件**要求前导（§2.2.0）；REPL / stdin / `-e`（无路径）与**非 `.lfz` 文件**均**豁免**。
- 正例：`lfz run -e 'print(1 + 2)'`、`echo 'print(1)' | lfz run -`、REPL 输入 `let x = 1`、`lfz run note.txt`（非 `.lfz` 文件）→ 均**不**要求 `#42`。
- 反例：无（豁免是定义）。
- **附则**：`-e`/stdin/REPL 的出错位置伪路径分别为 `<command>` / `<stdin>` / `<repl>`（[semantics.md](./semantics.md) §8.3）；非 `.lfz` 文件出错仍用其**真实路径**。

### B10. `CosmosAnswerError` 的位置信息
- **规则**：无前导时，位置**固定为第 1 行**；**不显示源码行、不显示插入符、不显示编号/hint**（**v0.4 已定**）。
- 正例（输出）：
  ```
  File "forgot.lfz", line 1
  CosmosAnswerError: 你忘记了宇宙的答案
  ```
- 反例：无（输出格式唯一）。
- 说明：不加 `Traceback` 头（加载期错误，见 [semantics.md](./semantics.md) §8.2）。

### B11. `lfz init/fmt/test/check` 是否统一查头（**v0.4 改为按扩展名**）
- **统一原则（规范性）**：**"`.lfz` 文件即需前导"（file with ext `.lfz` ⇒ header）**。凡以**扩展名为 `.lfz`（ASCII 大小写不敏感）的文件**身份进入加载器的输入，**一律**校验前导；**非 `.lfz` 文件**与 **REPL/stdin/`-e`** 一律豁免。因此**所有子命令自动一致**。
- 分命令约定（工具链表，v0.4 更新）：
  | 命令 | v1 状态 | 是否查头 | 失败行为 |
  |---|---|---|---|
  | `lfz run <file.lfz>` | ✅ 实现 | **是**（扩展名 `.lfz`） | `CosmosAnswerError`，退出码 2 |
  | `lfz run <file.txt>`（非 `.lfz`） | ✅ 实现 | **否（扩展名豁免）** | 不因缺前导报错；按普通源加载执行 |
  | `lfz test` | ✅ 实现 | **是**（每个 `.lfz` 测试文件；非 `.lfz` 夹具豁免） | 记该用例为 error，退出码 2 |
  | `lfz check <file>` | ⏸ 延后 | 同 `run`（按扩展名） | 同 `run` |
  | `lfz fmt <file>` | ⏸ 延后 | 同 `run`（按扩展名；fmt **不**自动补前导） | `CosmosAnswerError`，退出码 2 |
  | `lfz init` | ⏸ 延后 | 生成的项目 `.lfz` 模板**自动含 `#42` 首行**（新手不踩坑） | — |
  | REPL / stdin / `-e`（stdin/-e: T12；REPL仍延后） | 见§16 | **否（豁免）** | — |
- 正例：`lfz run ok.lfz`（有头）→ 正常；`lfz run plain.txt`（无头非 `.lfz`）→ 正常；`lfz test`（全部测试为 `.lfz` 且带头）→ 正常。
- 反例：`lfz run noheader.lfz` → `CosmosAnswerError`，退出码 2；`lfz run plain.txt` **不会**因缺前导报错。

### B12. 前导的字节精确性与"唯一入口"
- **规则**：`.lfz` 文件的 `#42` 校验在**解码后、词法前**完成；`#` 不进入记号流。lexer 永不产生 `#` 记号。
- 正例：`#42` 首行被消费且**不产出 `NEWLINE` 记号**（程序体首行的行号仍从 2 起，由 `line_base = 1` 保证）；`#42` 之后第 2 行写 `//#42 注释` → **合法**（注释内 `#` 是普通字符）。
- **反例（N2 改写）**：`//#42` **仅当它位于 `.lfz` 文件第 1 行**时才触发 `CosmosAnswerError`（第 1 行必须**恰好**是 `#42`，`//#42` 不满足）；**在其它任何行**，`//#42` 都是**合法**行注释，**直接放行**。`x = #42` → `SyntaxError`（CODE 模式非法字符 `#`）。

**审计条目数：12（B1–B12）。**

---

## 7. EBNF（ISO EBNF，v0.5 修订版）

```
(* ============================================================
   LFZ v0.5 grammar — ISO EBNF
   记法: = 定义 ; , 连接 ; | 选择 ; { } 0..n ; [ ] 可选 ; " " 终结符
   约定:
   - 加载器（loader）在词法前完成: UTF-8 校验 -> 跳 BOM -> 归一化行终止符
     -> 若扩展名为 .lfz 则校验并消费 preamble (否则跳过)。违反 -> CosmosAnswerError。
   - preamble 由 loader 消费, parser 完全不可见（M2）: parser 不处理 preamble 记号。
   - NEWLINE 是否有效由「解析器换行模式栈」决定（§3.2），非词法统一处理。
   - 块仅在 block-required 位；其余 { 为 struct 字面量（§3.3）。
     "=>" 之后紧跟的 "{" 亦为块（M3）。
   - if/while 条件位、for 可迭代位禁用裸 struct 字面量（§3.4）。
   - 字符串 STR/INTERP 模式内禁止裸换行（M1）；STR 内 "{" "}" 为普通字符；
     未列举的转义序列 -> SyntaxError（M5）。
   - 所有二元运算符左结合；优先级见 §4.1。
   - '#' 不是记号: 仅出现在 loader 的 preamble 消费中；CODE 模式下出现即非法字符。
   ============================================================ *)

program        = { NEWLINE | statement } , EOF ;
(* 规范性 mode 区分 (v0.5, 按扩展名; preamble 由 loader 消费, parser 不可见 —— M2):
   - .lfz 文件 (ext 按 ASCII 大小写不敏感 == "lfz"): 文件第一行必须是 preamble,
     否则 loader 报 CosmosAnswerError; loader 消费该行后把余下文本交 lexer。
   - 非 .lfz 文件: 不要求 preamble; 仍是文件模式
     (UTF-8 校验 / 跳 BOM / 行终止符归一化 / 错误用真实路径)。
   - 非文件入口 (REPL / stdin / -e): 不要求 preamble。
    preamble 行在词法前被 loader 消费, 不产出任何记号 (含不产出 NEWLINE),
    parser 完全不可见; loader 返回 line_base (=1 当且仅当消费了 preamble 行);
    词法行号 = 本地行号 + line_base。 *)

preamble       = "#42" , NEWLINE ;      (* loader 级构造, parser 不可见; 内容严格无变体; 见 §6-B5 *)

block          = "{" , { NEWLINE | statement } , "}" ;
(* 规范性: 相邻两 statement 之间必须 >=1 个 NEWLINE; statement 后可直接为 "}" 或 EOF。
   违反 -> SyntaxError。 *)

statement      = decl_stmt | assign_stmt | fn_decl | struct_decl | enum_decl
               | while_stmt | for_stmt
               | return_stmt | break_stmt | continue_stmt
               | debug_scope | expr_stmt ;

decl_stmt      = ( "let" | "var" ) , IDENT , "=" , expression
               | record_decl ;
record_decl    = "let" , "{" , record_bindings , "}" , "=" , expression ;
record_bindings = record_binding , { "," , record_binding } , [ "," ] ;
record_binding = IDENT , ":" , record_type ;
record_type    = "int" | "float" | "string" | "bool" ;
assign_stmt    = lvalue , assign_op , expression ;
assign_op      = "=" | "+=" | "-=" | "*=" | "/=" | "%=" ;
lvalue         = IDENT , { "." , IDENT | "[" , expression , "]" } ;

fn_decl        = "fn" , IDENT , "(" , [ params ] , ")" , body ;
body           = block | "=>" , ( block | expression ) ;   (* "=>" 后紧跟 "{" => 块 (M3) *)
struct_decl    = "struct" , IDENT , "{" , [ member_list ] , "}" ;
member_list    = member , { "," , member } , [ "," ] ;
member         = fn_decl | IDENT , ":" , expression ;

enum_decl      = "enum" , IDENT , "{" , [ enum_member_list ] , "}" ;
enum_member_list = enum_member , { "," , enum_member } , [ "," ] ;
enum_member    = IDENT , [ "=" , STRING ] ;          (* v2.0.0; 仅顶层; 见 §32 *)

while_stmt     = "while" , expression , block ;
for_stmt       = "for" , IDENT , "in" , expression , block ;
return_stmt    = "return" , [ expression ] ;          (* 换行即返回空 *)
break_stmt     = "break" ;
continue_stmt  = "continue" ;
debug_scope    = ";" , { NEWLINE | statement } , ";" ;
(* v2.0.0: 两个 ";" 各自独占逻辑行; 同层配对（同层第一个 ";" 即闭合，
   不递归本产生式；要嵌套必须放进内层块）; 不创建作用域; 见 §31 *)
expr_stmt      = expression ;

params         = IDENT , { "," , IDENT } ;

(* -------- 表达式: 高 precedence -> 低 -------- *)
expression     = or_expr ;
or_expr        = and_expr , { "||" , and_expr } ;
and_expr       = eq_expr  , { "&&" , eq_expr } ;
eq_expr        = cmp_expr , { ( "==" | "!=" ) , cmp_expr } ;
cmp_expr       = pipe_expr , { ( "<" | "<=" | ">" | ">=" ) , pipe_expr } ;
pipe_expr      = add_expr , { "|>" , pipe_rhs } ;
add_expr       = mul_expr , { ( "+" | "-" ) , mul_expr } ;
mul_expr       = unary    , { ( "*" | "/" | "%" ) , unary } ;
unary          = ( "-" | "!" ) , unary | postfix | if_expr | switch_expr | lambda ;
postfix        = primary , { call | index | field } ;
call           = "(" , [ call_args ] , ")" ;
index          = "[" , expression , "]" ;
field          = "." , IDENT ;
call_args      = [ positional , { "," , positional } , [ "," ] ]
               , [ named , { "," , named } , [ "," ] ] ;
positional     = expression ;
named          = IDENT , ":" , expression ;          (* v2.0.0; 位置实参必须全部在前 *)
args           = expression , { "," , expression } , [ "," ] ;
pipe_rhs       = postfix | lambda ;

primary        = INT | FLOAT | STRING
               | "true" | "false" | "nil" | "self"
               | IDENT | "_"
               | array_lit | struct_lit
               | "(" , expression , ")" ;

array_lit      = "[" , [ args ] , "]" ;
struct_lit     = [ IDENT ] , "{" , [ field_list ] , "}" ;
field_list     = field_init , { "," , field_init } , [ "," ] ;
field_init     = ( IDENT | STRING ) , ":" , expression ;

if_expr        = "if" , expression , block ,
                 [ "else" , ( if_expr | block ) ] ;
switch_expr    = "switch" , expression , "{" , { NEWLINE | case_arm }
               , [ default_arm , { NEWLINE } ] , "}" ;
case_arm       = "case" , case_const , block ;
default_arm    = "default" , block ;
case_const     = ( [ "-" ] , INT ) | STRING | "true" | "false" | "nil"
               | IDENT "." IDENT ;                   (* v2.0.0; 见 §32 *)
lambda         = "fn" , "(" , [ params ] , ")" , body
               | "(" , [ params ] , ")" , "=>" , ( block | expression ) ;   (* "=>" 后 "{" => 块 (M3) *)

(* -------- 词法 -------- *)
IDENT          = ( letter | "_" ) , { letter | digit | "_" } ;   (* 单独 "_" 除外 *)
letter         = "a" | ... | "z" | "A" | ... | "Z" ;
digit          = "0" | ... | "9" ;
INT            = dec_int | "0x" , hex_digits | "0b" , bin_digits | "0o" , oct_digits ;
dec_int        = digit , { digit | "_" } ;
FLOAT          = digit , { digit | "_" } , "." , digit , { digit | "_" } , [ exponent ]
               | digit , { digit | "_" } , exponent ;
exponent       = ( "e" | "E" ) , [ "+" | "-" ] , digit , { digit } ;
NEWLINE        = "\n" ;                 (* 加载器已把 \r\n / \r 归一化为 \n *)
COMMENT        = "//" , { any_except_newline } | "/*" , { any } , "*/" ;

(* 字符串: 结构化记号（lexer 产出, parser 组合） *)
STRING         = STRING_BEGIN , { TEXT | interpolation } , STRING_END ;
interpolation  = INTERP_BEGIN , expression , [ ":" , FORMAT_SPEC ] , INTERP_END ;
FORMAT_SPEC    = raw_text ;    (* lexer 产出的原始文本 token; AST 存 format_spec: Option<String> (M6) *)
format_spec    = [ [ fill ] , align ] , [ sign ] , [ width ] ,
                 [ "." , precision ] , [ type ] ;
align          = "<" | ">" | "^" ;
type           = "d" | "x" | "X" | "o" | "b" | "f" | "e" | "s" ;
TEXT           = string_text ;  (* STR 内文本; 转义在此解码; 未列举转义 -> SyntaxError (M5) *)
```

**maximal-munch 记号表**：见 §2.3。**错误类表**：见 [semantics.md](./semantics.md) §8 与 [interface-contract.md](./interface-contract.md) §8.1。

---

## 9. 样例程序（v0.3 语法，**全部含 `#42` 首行**，含 `;` 调试范围；v0.5 新增 §9.4 新语义演示）

### 9.1 样例 A —— 学生成绩统计（完整程序，含 `;` 调试范围）

```
#42
// ============================================================
// grades.lfz — 学生成绩统计（v0.3 语法）
// 覆盖: struct/方法、array、函数、while/for/if、
//       字符串插值、管道 |>、assert、基本 IO、`;` 调试范围
// ============================================================

struct Student {
    name: "",
    score: 0,
    fn isTop() => self.score >= 90,
    fn line() => "${self.name}: ${self.score:>3}",
}

fn sortDesc(xs) {
    var pool = xs
    var out = []
    while len(pool) > 0 {
        var best = 0
        for i in range(len(pool)) {
            if pool[i].score > pool[best].score { best = i }
        }
        out = push(pool[best], out)
        pool = removeAt(best, pool)
    }
    out
}

fn average(xs) {
    assert(len(xs) > 0, "average() 需要非空数组")
    var total = 0.0
    for s in xs { total += float(s.score) }
    total / float(len(xs))
}

;
let roster = [
    Student { name: "Alice", score: 93 },
    Student { name: "Bob",   score: 67 },
    Student { name: "Cara",  score: 88 },
]
;                                    // ← 调试范围闭合：只打印数据变量

print("原始名单：")
for s in roster { print("  " + s.line()) }

let ranked = roster |> sortDesc()

print("")
print("排名：")
var rank = 1
for s in ranked {
    let star = if s.isTop() { "★" } else { "·" }
    print("  ${rank}. ${star} ${s.line()}")
    rank += 1
}

print("")
print("平均分 = ${average(roster):.2f}")
let top = ranked |> maxBy((s) => s.score)
print("最高分 = ${top.name} (${top.score})")
```

闭合 `;` 处（stdout；只打印数据变量，按首次写入序）预期：

```
grades.lfz.(top).roster: [{name: "Alice", score: 93}, {name: "Bob", score: 67}, {name: "Cara", score: 88}]
```

`Student`（struct 名）、`sortDesc` / `average`（函数名）**不是数据变量**，不打印。

### 9.2 样例 B —— 词频统计（完整程序，含 `;` 调试范围、多行管道）

```
#42
// ============================================================
// words.lfz — 词频统计（v0.3 语法）
// 覆盖: 匿名 struct（字典面孔）、struct 方法、动态字段、
//       多行管道链（括号续行）、格式说明符、check、`;` 调试范围
// ============================================================

struct Word {
    text: "",
    count: 0,
    fn bump() { self.count += 1 },
    fn row() => "${self.text:>10} │ ${self.count:>3}",
}

fn countWords(text) {
    var table = {}
    for w in text |> split(" ") {
        if has(w, table) {
            table[w].bump()
        } else {
            table[w] = Word { text: w, count: 1 }
        }
    }
    table
}

;
let text = "the quick the fox the dog a quick fox"
let freq = countWords(text)
;                                    // ← 打印本次范围写入的数据变量

check(len(freq) == 5, "期望 5 个不同的词，实得 ${len(freq)}")

print("词频 Top 3")
let top3 = (freq                       // ← 多行管道必须括号化
    |> values()
    |> sortBy((w) => -w.count)
    |> take(3))
for w in top3 {
    print("  " + w.row())
}

// 格式说明符一览
let pi = 3.14159265
let n = 42
print("pi=${pi:.3f}  n=${n:05d}  hex=${n:x}  right=${n:>6}")
```

闭合 `;` 处（stdout）预期：

```
words.lfz.(top).text: the quick the fox the dog a quick fox
words.lfz.(top).freq: {a: {count: 1, text: "a"}, dog: {count: 1, text: "dog"}, fox: {count: 2, text: "fox"}, quick: {count: 2, text: "quick"}, the: {count: 3, text: "the"}}
```

`Word`（struct 名）与 `countWords`（函数名）不打印。

程序主体预期输出：

```
词频 Top 3
         the │   3
         fox │   2
       quick │   2
pi=3.142  n=00042  hex=2a  right=    42
```

> **tie 处理（v1.1 补钉，规范性）**：`sortBy` 为**稳定**排序（§10.7）。`fox` 与 `quick` 计数同为 `2`（tie），其相对次序取**输入序**；而输入序 = `values(freq)` 序 = `keys(freq)` 的**字节序升序**（`'f'`=0x66 < `'q'`=0x71）→ `fox` 必先于 `quick`。故 Top 3 为 `the / fox / quick`；解释器输出即本段所示，为**正确**行为（原样例文本次序有误，本次订正）。

### 9.3 样例 C —— 排序可视化核心片段（服务 P8 应用，片段；作为文件时首行亦为 `#42`）

```
#42
// bars.lfz — ASCII 排序可视化核心片段（v0.3 语法）
print("\e[2J\e[H")                     // ANSI 清屏+归位（\e = ESC 0x1B）
seed(12345)                            // 固定随机种子 → 演示可复现
var xs = range(40) |> map((i) => randInt(5, 100))

fn draw(a, hi) {
    var out = "\e[H"
    for i in range(len(a)) {
        let bar = "█" * a[i]           // string * int = 重复
        out += if i == hi { "${bar}  << " } else { bar + "\n" }
    }
    print(out)
}

for i in range(len(xs)) {
    for j in range(len(xs) - i - 1) {
        if xs[j] > xs[j + 1] { xs = xs |> swap(j, j + 1) }
        draw(xs, j)
    }
}
print("排序完成")
```

### 9.4 样例 D —— 引用语义 / 闭包捕获 / 环安全（v0.5 新语义演示）

> 覆盖 A1（引用语义 + 内置返回新值）、A2（按 cell 捕获）、A6（环安全）。
> **字段名注（v1 补钉）**：字段名**不可用保留关键字**（§2.6），故本样例用非关键字 `me` 演示自引用环；需要 "self" 作键时应写 `r["self"]`（字符串键不受限）。
> **语句分隔注（v2.0.0）**：块体内两条语句以**换行**分隔（§3.1 / §3.2）；`;` **只能独占一行且成对**（§31），故 `fn inc()` 的块体**不得**写作 `{ n += 1; n }`（`;` 与其它记号同行 → `SyntaxError`）。

```
#42
// refs.lfz — v0.5 语义演示
fn makeCounter() {
    var n = 0
    fn inc() {                      // 闭包按 cell 捕获 n（A2）
        n += 1
        n
    }
    inc
}
let c = makeCounter()
print("${c()} ${c()} ${c()}")       // 1 2 3

let a = [1, 2, 3]
let b = a                            // 引用共享（A1）
b[0] = 99
print("${a[0]} ${b[0]}")            // 99 99（同一个 array）

let xs = [3, 1, 2]
let ys = sort(xs)                    // 返回新值，不改 xs（A1）
print("${xs}  ${ys}")               // [3, 1, 2]  [1, 2, 3]

let r = {}
r.me = r                           // 自引用环（A6）
print(r)                             // {me: <cycle>}
print(r == r)                        // true（身份优先）
```

**预期输出**

```
1 2 3
99 99
[3, 1, 2]  [1, 2, 3]
{me: <cycle>}
true
```

---

## 12. 与 D-007 / D-011 / 用户指令的一致性核对

| 约束 | v0.3 状态 |
|---|---|
| D-007 5 特色（管道 / 合一 struct / 富插值 / 结构化错误 + assert·check / 确定性语义） | ✅ 全保留（§4.3、§3.7、§2.8、§8、§4.2）；**特色 4 升级为类名 + 中文消息 + traceback + `--json`**（编号取消，符合用户新指令） |
| D-007 必做核心（int/float/string/bool/nil/array/struct/function、let/var、运算符、if/while/for、函数、IO、注释） | ✅ 全覆盖（§2–§8） |
| D-007 "换行终结" | ✅ 保持（§3） |
| D-011 实现语言 = Rust | ✅ §10 已按 Rust 调整（loader / `Result` / `enum LfzError` / `Rc<RefCell>` / `Span` / **`VmFrame` / `TraceFrame`**）（见 interface-contract.md） |
| D-011 float 纳入 + int→float 加宽 | ✅ §4.2、§4.5.7（**v0.5 改口径**：加宽可能不精确；混合比较按数学精确值，B13） |
| 用户指令：花括号块 / 换行语句 / **调试范围（v2.0.0：`; … ;`，取代 `;;`）** / `${}` 插值 | ✅ §3、§2.8、§31 |
| **用户指令 A：文件前导 `#42`** | ✅ §2.2、§6-B1~B12、§7、§9、§11 |
| **用户指令 B：Python 风格错误模型 + `CosmosAnswerError`** | ✅ §8（全量改写） |
| **用户指令 C：可移植性（三种行终止符 / BOM / UTF-8）** | ✅ §2.1、§6-B4/B7/B8 |
| 用户指令 5：无歧义 | ✅ §5（**33** 条，A1–A33）+ §6（12 条，B1–B12） |
| **用户拍板 1：前导仅 `.lfz` 扩展名生效（大小写不敏感）** | ✅ §2.2.0、B11、§7、§10.1（interface-contract.md）、§11 |
| **用户拍板 2：`CosmosAnswerError` 不显示第 1 行原文** | ✅ §8.2、B10（**已定**） |
| **用户拍板 3：程序体可空（`#42` + 行终止符）** | ✅ B2、§7（**已定**） |
| **用户拍板 4：不输出 `hint`/`提示：` 行** | ✅ §8.1（明确写死）；v1.1 backlog |
| **用户拍板 5：`#42` 后必须紧跟行终止符** | ✅ §2.2.1、B2（**已定**） |

### 12.1 v0.5 语义定稿核对（A1–A7 / B1–B13 / M1–M6 / N1–N2）

| 约束 | v0.5 状态 |
|---|---|
| **A1 引用语义（array/struct 共享；`a[i]=`/`s.k=` 原地；其余内置返回新值）** | ✅ semantics.md §4.2、§4.5.2；interface-contract.md §10.7 |
| **A2 闭包按 cell 引用捕获** | ✅ semantics.md §4.5.3 |
| **A3 `/` 真除法（float）+ `div` 向下取整 + `%` Python 取模** | ✅ §2.3、A18、§4.2、 §10.7 |
| **A4 `check` 非致命（stderr + false + 继续）；`assert` 致命** | ✅ semantics.md §4.5.10、§8.1、§8.3-示例5；interface-contract.md §11.1/11.2 |
| **A5 方法字段不入数据面（keys/values/entries/display/==/has/len）** | ✅ semantics.md §3.7、§4.5.9；interface-contract.md §10.7 |
| **A6 环安全（`==` 身份优先 + 访问对集合；display `<cycle>`）** | ✅ semantics.md §3.7、§4.5.9 |
| **A7 `RecursionError`** | ✅ semantics.md §8.1、§8.2、§4.5.5；interface-contract.md §10.4 |
| **B1–B7、B13 求值语义** | ✅ semantics.md §4.5.1–§4.5.8 |
| **B8 调试输出：作用域标签 + 写入日志（v2.0.0 重写）** | ✅ interface-contract.md §10.5、§31 |
| **B9 内置函数表（data-last）** | ✅ interface-contract.md §10.7 |
| **B10 `Span` / `VmFrame` / `TraceFrame` 统一** | ✅ interface-contract.md §10.2、§10.3 |
| **B11 错误实现（`Box<LfzError>` + cold 构造 + `func_id`）** | ✅ interface-contract.md §10.3、§10.8 |
| **B12 `i64::MIN` 字面量** | ✅ interface-contract.md §10.8；semantics.md §8.1（越界 → `SyntaxError`） |
| **M1–M6（`${}` 裸换行 / `[preamble]` / `=> {` / `_` 绑定 / 转义 / `FORMAT_SPEC`）** | ✅ §2.8、§3.3、§4.3、§6-B12、§7 |
| **N1 `TraceFrame.span` 语义；N2 B12 `//#42` 反例** | ✅ interface-contract.md §10.3；§6-B12 |
| **D-007 5 特色 / D-011 Rust / 用户指令（花括号块 / 换行 / 调试范围 / `#42` / 错误模型 / 可移植性）** | ✅ 全部保留（§1–§11、§31–§33） |

---

## 14. 仍待决项（v0.5 收敛后）

> **v0.5 已把 A（用户拍板 7 条）/ B（runtime-dev 可求值性 13 条）/ C（core-dev 可解析性 M1–M6 / N1–N2）全部写死**，见 §0「v0.4 → v0.5 差异摘要」与 DECISIONS **D-015**。**v2.0.0 已把原第 1/2/4 条定案**（调试范围作用域/通道/单变量打印）；§14 现仅剩**多行续行糖**一条沿用 v0.2/v0.3 的“遗留默认”。

**v2.0.0 已定 3 条 + 遗留默认 1 条**：

1. **调试范围作用域（v2.0.0 已定）**：`; … ;` **不创建作用域**（A1）；加/删 `;` 不改变名字解析与绑定生命周期。见 §31、[semantics.md](./semantics.md) §3.6。
2. **调试输出通道（v2.0.0 已定）**：**stdout**（与 `print` 同通道，按执行顺序交织；`--json` 下与 `print` 一起转 stderr）。见 §31。
3. **多行续行糖**：当前 = **仅括号**（`()` / `[]` / 字面体·声明体 `{}` 内换行忽略）；备用 = 允许行尾运算符续行 / 行首 `.`·`|>` 续行。§3.1、A2、A17。**（例外：字符串 `STR`/`INTERP` 内一律禁止裸换行，M1。）**
4. **单变量打印形式（v2.0.0 已定）**：**不再存在**「`;name` 打印单个变量」的讨论——`;` 只作调试范围开关（§31）；单个变量请用 `print(x)`。原 v1 的「单 `;` 一律 SyntaxError」废止。

**新增未决项：无**（v0.5 未引入新的未决项；A/B/C 全部条目均已闭合）。

> 其余全部按本文件默认（含 5 特色、Rust、float、int↔float **精确**规则、`|>` 尾参注入 data-last、i64 溢出即错、负索引、深相等 + **环安全**、**引用语义**、**按 cell 捕获**、`div` 向下取整、`check` 非致命、方法不入数据面、`RecursionError`）。

---

## 15. 对 core-dev 审计的对账（保留 v0.2 §9 结论；错误码统一替换为类名）

> v0.2 §9 的 10 条对账结论在 v0.3 **全部维持**，仅把错误码替换为类名；v0.4 维持不变。摘要：

- **#1 管道优先级矛盾（真 bug）**：采纳修正层序（§4.4）；`xs |> sum() + 1` 为 `SyntaxError`。
- **#2 `if c { … }` 吞块**：采纳 Rust 的 NO_BRACE_LITERAL（§3.4、A6）。
- **#3 `;` 记号化（v2.0.0 改写）**：`;` 是**单字符**记号，**不存在** `;;` 记号；`;` 只在调试范围中独占逻辑行使用（§31）。同行 `;` / `;;` → `SyntaxError`（A10–A12）；不再是语句分隔符。
- **#4 `{}` 双角色 + 换行由 parser 管理**：NL 模式栈 `SIG/IGN`（§3.2）。
- **#5 换行终结（ASI）**：`return` 行尾 = 返回 `nil`；**括号是唯一续行手段**（部分不同意 core-dev 的续行组合，见 §14 遗留默认 3）。
- **#6 悬挂 else + `else` 前换行**：保存位置→跳过换行→看 `else`，否则回退（§3.5、A4）。
- **#7 一元负号 + 最大匹配表**：单记号 `-`；禁止合成 `>> << ++ -- -> .. ?? ::`（§2.3、A16、A25）。
- **#8 字符串插值模式栈 + 结构化记号**：`STRING_BEGIN/TEXT/INTERP_BEGIN/…/INTERP_END/STRING_END`（§2.8）。
- **#9 `>>` 不合成**：拆成两个 `>`（A25）。
- **#10 分隔符一致性**：struct 声明体与字面体、数组、实参一律**逗号必填**（A7、A8）。

### 15.1 v0.5 对 core-dev M1–M6 / N1–N2 的落地对账

- **M1**：§2.8 规则 3 写死 `INTERP`（及 `STR`）内裸换行 → `SyntaxError`（**禁止**）；§14 遗留默认 3 注明为例外。
- **M2**：§7 `program` 去掉 `[preamble]`；EBNF 头注明确"loader 消费、parser 不可见"。
- **M3**：§3.3 末尾 + §7 `body` / `lambda` 写死"`=>` 后 `{` 恒为块"；返回 struct 须加括号；新增 **A27**。
- **M4**：§4.3 规则 6 写死 `_` 绑定范围（不穿 λ；λ 体内 `_` 非法）；A24 同步。
- **M5**：§2.8 列明未列举转义 → `SyntaxError`；STR 内 `{` / `}` 无需转义；§8.1 增子消息。
- **M6**：§2.8 / §7 / §10 写死 `FORMAT_SPEC` 原始文本 token + AST `format_spec: Option<String>`。
- **N1**：interface-contract.md §10.3 澄清 `TraceFrame.span` = 该帧当前求值节点 span（进 Call 先更新当前帧再压新帧），与 §8.3 示例 2 对齐。
- **N2**：§6-B12 反例改写（`//#42` 仅第 1 行才 `CosmosAnswerError`，其它行合法）。

### 15.2 v0.5 对 runtime-dev B1–B13 与用户 A1–A7 的落地对账

- **A1 / A2** → semantics.md §4.5.2 / §4.5.3；**A3** → §2.3 / semantics.md §4.2；**A4** → semantics.md §4.5.10 / §8.1 / §8.3-示例5；**A5** → semantics.md §3.7 / §4.5.2 / §4.5.9；**A6** → semantics.md §3.7 / §4.5.9；**A7** → semantics.md §8.1 / §4.5.5。
- **B1** → semantics.md §4.5.1；**B2** → §4.5.4；**B3** → semantics.md §3.6 / §4.5.4；**B4** → §4.5.5；**B5** → §4.5.6；**B6** → interface-contract.md §10.7；**B7** → §4.5.8；**B8** → interface-contract.md §10.5；**B9** → §10.7；**B10** → §10.2 / §10.3；**B11** → §10.3 / §10.8；**B12** → §10.8；**B13** → semantics.md §4.2 / §4.5.7。

---

*（本文件为 LFZ v1 语法规范，冻结于 2026-09-23；与 [semantics.md](./semantics.md)、[interface-contract.md](./interface-contract.md) 同族。任何语法/语义/契约变更须先写 ADR，再由 language-architect 改 `docs/spec`。）*

## 16. T12 CLI 代码入口与脚本参数（2026-10-25 冻结）

本节只扩展命令行入口，LFZ 词法/EBNF/AST 均不变。§6-B9 的 stdin / -e 从延后设计转为本轮实现目标；REPL 仍延后，不因该条已有描述而视作已实现。

接受以下形态（参数是操作系统已经分词的字符串；此处不另定义 shell 引号语法）：

```text
lfz [--json] run FILE [--json] [-- ARG...]
lfz [--json] FILE.lfz [--json] [-- ARG...]
lfz [--json] run -e CODE [--json] [-- ARG...]
lfz [--json] -e CODE [--json] [-- ARG...]
lfz [--json] run - [--json] [-- ARG...]
lfz [--json] - [--json] [-- ARG...]
```

- `--` 仅在执行入口已经完整指定后分隔脚本参数；之后每项原样进入 `argv()`，包括空字符串、Unicode、`--json`、`-e`、`--`、`--help` 等。缺省与末尾空 `--` 均给空数组。
- `-e` 紧随的一项无条件为源码，即使等于 `--json` / `--` / `--help`；不得在读取 CODE 前全局剥除选项。缺 CODE 为 CLI 参数错误，空 CODE 则为空程序、成功退出0。
- 在 CODE/`--` 区域外，既有 `--json` 前置/后置形式继续可用；重复 `--json` 可幂等。其它 CLI 解析行为保持既有兼容性；本轮不顺带改变 help/version/test 的既有规则。
- 没有 `--` 时的额外脚本参数仍报参数错误：`lfz run a.lfz b.lfz`、`lfz -e CODE extra` 均拒绝。合法正例：`lfz run a.lfz -- one --json` 得 `argv()==["one","--json"]`。
- `lfz -e 'print(1+2)'` / `lfz run -e 'print(1+2)'` 用 `load_source`，伪路径 `<command>`；`lfz -` / `lfz run -` 读取 stdin 全部 UTF-8 源码到 EOF，用 `load_source`，伪路径 `<stdin>`；二者 `line_base=0`，不要求/不消费 `#42`，归一化/BOM纪律沿用既有 `load_source`。反例：`-e '#42\nprint(1)'` 中 `#42` 不是被消费的文件前导，按普通源码处理。
- stdin 读取/非法UTF-8失败为加载期 `IOError: 无法读取标准输入`（无span，JSON line/col null、traceback空）。stdin源码先完整读到EOF，之后程序 `input()` 遇EOF按既有 `IOError`，不承诺可同时用同一stdin提供代码和输入数据。文件/-e模式保持input可用。
- 无参数 `lfz` 仍报缺少子命令，不隐式等待stdin、不进入REPL。bare FILE入口仍要求 `.lfz`；run FILE 保持非 `.lfz` 扩展名豁免。
- `--json` 仍为执行状态/错误诊断对象协议，不返回最后表达式值；print/dump/input提示走stderr，stdout恰一个状态JSON对象。程序要输出业务JSON，应正常模式调用 `print(jsonStringify(value))`。
- 示例中的源码是 `-e` 片段；如保存为 `.lfz` 文件，文件首行仍须 `#42`。程序参数只传原始字符串，不隐式解析数字/JSON，应用自行 `int` / `jsonParse`。

新增三个内置名及类型/错误/效率契约见 [interface-contract.md](./interface-contract.md) §16；这三名不与现有69内置或关键字重名；仍可按既有词法规则被用户变量/函数遮蔽，不新增保留名限制。argv一等值的最小范围见契约§16.6。
## 17. T14 非执行 check 命令（2026-10-27 冻结）

本节只扩展CLI，不改变LFZ词法/EBNF/AST或内置 `check(condition)`。`lfz check` 只检查前端，不执行程序；成功不能解释为运行成功。

```text
lfz [--json] check [--json] FILE [--json]
lfz [--json] check [--json] -e CODE [--json]
lfz [--json] check [--json] - [--json]
```

- 每次只接受一个输入。FILE接受任意路径，使用显式run的loader规则：`.lfz`扩展名ASCII不分大小写，要求并消费首行精确 `#42` 换行；其它扩展名豁免且不消费前导。`check`不套用裸文件入口的扩展名限制。名为check的文件可用 `lfz check ./check` 检查、`lfz run check` 运行；裸 `lfz check` 是缺输入的子命令错误。
- `-e`紧随的一项无条件为完整CODE，空串亦合法；即使CODE恰为 `--json`、`--`、`--help`、`check` 也不能再解析成选项。CODE之外的 `--json` 可前置/后置，重复幂等；不得全局剥除CODE里的同名字串。
- check不执行程序，因此不接受脚本参数。CODE外任何 `--`（含空尾分隔符）及其后参数均为CLI参数错误；其它未知option、多输入、缺输入或缺CODE均拒绝。`lfz check --help`按未知option拒绝；查看帮助用 `lfz --help`。实际路径若以 `-` 开始须写 `./-name` 或完整路径，本轮不增通用路径终止符。
- 文件错误位置沿现load_file/lex/parse口径（消费前导后line_base=1）。`-e`以 `<command>`、stdin以 `<stdin>` 为诊断路径，使用load_source，line_base=0，不要求也不消费前导。stdin完整读取UTF-8源码到EOF；读取/解码失败沿既有 `IOError: 无法读取标准输入`（无span），不是新错误类。
- 前端对整个源码单元进行加载、词法、语法和现有AST结构深度检查，包含未被执行的函数体/分支；语法错误不能因不可达而被忽略。不会求值表达式、调用函数、运行内置或进入循环，不读取/写入LFZ程序声明的IO路径；读取待检查源码及stdin仍属于宿主IO。
- 正例：`lfz check -e 'print(1 / 0)'` 只要语法有效即exit0，不打印且不触发除零；`lfz check -e ''`成功。反例：`lfz check -e 'return 1'`为顶层return语法错误exit2；`lfz check x.lfz --`、`lfz check --help`为CLI参数错误exit2。
- 正常模式成功stdout/stderr均空、exit0；前端失败stdout空、stderr沿既有诊断、exit2。合法check加 `--json` 的状态协议见 [interface-contract.md](./interface-contract.md) §17；CLI参数错误无论是否出现 `--json` 仍按旧usage约定写stderr文本，stdout空、exit2。

旧run/test/裸脚本/-e/stdin执行入口、脚本参数分隔与JSON协议完全保持；新命令的实现和证据必须独立于T13冻结性能候选。

## 18. T15 受控错误恢复（2026-10-29 冻结）

新增内置调用 `attempt(f)`，不新增记号、文法或try/catch。f必须是能以零实参调用的函数值；用 `attempt(() => jsonParse(text))` 延迟可能失败的表达式。管道 `f |> attempt` 沿原脱糖规则等价。attempt仍可被局部/捕获/全局同名绑定遮蔽；attempt本身不是一等函数值，既有argv一等范围不扩大。普通参数表达式仍左到右先求值；求参错误不在本次attempt捕获范围内。

返回普通struct，成功/失败及错误字段见semantics §18、interface-contract §18。`lfz check`只解析上述调用，不检查回调参数个数或执行回调。不改变文件前导、旧run/test JSON或未捕获错误。

## 19. T16-A 基础批次（2026-10-29 冻结）
本批只增加宿主来源/模块身份载荷，不新增LFZ语法/记号/AST；import/from仍保留未实现，export旧标识符规则不变。CLI和源码前导/行列规则保持，草案不等于新文法。精确接口及后继边界见interface-contract.md §19。

## 20. T16-B 顶层静态模块声明（2026-10-29 冻结）
语法import IDENT from无插值字符串、export IDENT逗号列表；import/from保留现Reserved token，export仅语句首紧接同语句IDENT为上下文声明，旧export变量/调用/赋值/字段表达式保持。两声明只允许Program直接顶层，import须先于任何其它语句；空/含NUL/绝对或非.lfz路径拒绝。图静态导出/alias、精确AST字段与诊断见interface-contract §20。B仅check完整依赖图不初始化，C前run及旧eval遇模块声明在任何副作用前SyntaxError“模块执行尚未启用”；不是模块运行已实现。

## 21. T16-C 模块执行入口（2026-10-30 冻结）
不增加B之外的语法；import/export实际初始化由graph入口执行，旧eval仍拒绝模块Program。导出模板不支持lib.Point{}新形态，使用let P=lib.Point再P{}。模块默认值定义上下文与legacy默认值调用scope区别、来源/资源诊断帧及精确API见interface-contract §21。check仍只构图不执行；B独立通过后才实施C。

## 22. T17 宿主执行限额（2026-10-30 冻结）
不新增LFZ语法、关键字、builtin或AST。CLI执行入口新增--max-steps N/--timeout-ms N；CODE及--后argv原样保护，check/test/help/version拒限额。精确扫描顺序、u64规则/usage消息/宿主API及时间窗口见interface-contract §22。正例：lfz --max-steps 10 -e "1"；反例：lfz check --max-steps 10 file.lfz。旧无选项入口默认unlimited。Ctrl-C尚无新跨平台处理。

§22等号边界补钉：选项区--max-steps=任意文本/--timeout-ms=任意文本（含空值）一律usage拒绝，help/version也不能忽略；CODE及argv保护、其它旧help token规则保持。精确消息见interface-contract §22.5。

§22命令拼写裁定：help/version为--help/-h、--version/-V的简写称谓，不新增裸help/version别名；裸词继续按文件规则。CODE双负号仍按旧文法，check不动态查名。见interface-contract §22.5。

## 23. T18-A 子进程（2026-10-30 冻结）
不加文法；新增特殊内置exec(argv,timeoutMs,maxOutputBytes)，沿既有调用与遮蔽规则，74内置。CLI执行区--allow-process显式授权，默认禁用，CODE/argv保护沿T17。绝对exe无PATH/隐式shell，Windows首验、其它平台暂Unsupported；精确API/消息/后端见interface-contract §23。

§22与T18-A混合选项适用性：非执行命令同时带能力与限额时，按选项区首次出现类别报对应既有文案；全部扫描错误仍先于最终适用性，CODE/argv和无新flag旧行为保持。精确例子见interface-contract §23.5。

## 24. T18-B HTTP（2026-10-30 冻结）
不改文法，新增六参特殊内置httpRequest(method,url,headers,body,timeoutMs,maxResponseBytes)，75内置；headers二元array保重复、三字段响应。CLI独立--allow-http显式授权，默认禁用。精确校验/ASCII URL/头/CLI顺序见interface-contract §24；仅本轮交付后收口。

## 25. T19 逐行调用（2026-11-03 冻结）
不加文法/Value，新增forEachLine(callback,maxLineBytes,path)特殊内置，76名字；callback(line,lineNo)严格bool控制早停，返回lines/stopped。无新权限/CLI。字节/JSONL/错误/ABI见interface-contract §25。

## 26. T20 REPL（2026-11-04 冻结）
新增lfz repl命令，LFZ文法不改；core typed Complete/Incomplete探测，完整cell立即执行/真实EOF错误，多行不发明裸字符串换行。MVP import/export整cell拒绝；stdin input旧规则共享下一物理行。精确probe/session/命令/limits见interface-contract §26。

## 27. T21 保真空白格式化（2026-11-13 冻结）
lfz fmt FILE只清理顶层CODE行尾SP/TAB、行首TAB一对一换SP。保护注释、整个字符串、字面量、BOM、前导及原行终止符。命令精确形态、字节规则与保真校验见interface-contract §27。

## 28. T27 findIndex（2026-11-18 冻结）

findIndex(predicate, array) 沿普通调用和 data-last 管道语法。写法 [1, 2, 3] |> findIndex((x) => x == 2) 返回 1。作用域绑定优先，名字和参数规则见 interface-contract §28。

## 30. T30 检查型记录解构与 CSV（2026-12-03 定稿）

§7 的 `decl_stmt` 已增补四条 `record_*` 规则。四标签是原有 IDENT 的上下文拼写，不新增关键字或 token；区分大小写，且不查同名变量。IDENT 排除关键字与单独 `_`，沿 §2.6。标签不是表达式、类型声明或隐式转换。完整实施契约见 [T30-contract.md](./T30-contract.md)。

| 规则 | 正例（源码片段） | 反例（SyntaxError） |
|---|---|---|
| decl_stmt | `let {x: int} = {x: 1}` | `var {x: int} = {x: 1}` |
| record_decl | `let {x: int} = row` | `let {} = row` |
| record_bindings | `let {x: int, y: bool,} = row` | `let {x: int,, y: bool} = row` |
| record_binding | `let {name: string} = row` | `let {"name": string} = row` |
| record_type | `let {i: int, f: float, s: string, b: bool} = row` | `let {x: array} = row` |

同一模式出现重复 IDENT → 第二个名字处 SyntaxError；`let {x: int, x: int} = row` 非法。不支持别名、默认值、嵌套、可选字段或剩余字段：`let {x: int = 1} = row`、`let {x: {y: int}} = row` 均非法。不限制输入额外字段。

解析冲突裁定：

1. `let` 后的下一个 token 为 `{` → 必为 record_decl，不是 block 或 struct_lit；其它继续原声明。`let` 与 `{` 间不能跨有效 NEWLINE。
2. 开启模式 `{` 后至其配对 `}` 使用 Soft 换行（含注释），允许逐行字段；退出后恢复外层模式。不将字段视为块语句，也不把 RHS 的 struct 字面量误当模式。
3. `}` 后的 `=` 与 `=` 后 RHS 沿原声明换行规则；顶层不能在此随意断行。RHS 仍为完整 expression，优先级与结合性不变。
4. `check` 完整解析模式及重复名/标签，但不验证 RHS 值或 CSV 内容。REPL 模式未闭合/缺 RHS 可续行；已出现非法标签、重复名或多余逗号立即 Error，不当 Incomplete。
5. 顶层解构的所有名字均算声明，参与原 import 冲突和 export 存在性检查；不新增 export 模式语法。fmt 仍仅按原 lexer 布局处理，不重排模式。

完整正例（T30 实现后可执行；不是当前已实跑证据）：

```lfz
#42
let row = {region: "东", amount: "12", paid: true}
let {
    region: string,
    amount: string,
    paid: bool,
} = row
let cents = int(amount)
assert(cents == 12)
assert(paid)
```

`csvRead(path)` / `csvGroupSum(config, path)` 只是普通名称的直接/管道调用，不新增 CSV 字面量、文件前导、查询语法或一等内置值。`"orders.csv" |> csvGroupSum(config)` 合法；裸 `csvRead` 无用户绑定仍为 NameError。CSV 文本不是 LFZ 源码，不经本文件的字符串插值或 CR 归一化规则。

---

## 31. 调试范围 `; … ;`（v2.0.0 冻结）

> 本节**取代** v1 的 `;;`：§5 A10–A13 的旧文本、[semantics.md](./semantics.md) §3.6 的旧语义、[interface-contract.md](./interface-contract.md) §10.5 的旧 `ScopeDebug` 均以本节为准。`;;` 不再合法；历史报告与旧指南中的 `;;` 示例已过时。

### 31.1 词法

- `;` 是**单字符**记号 `SEMI`；**不存在** `;;` 记号（`;;` 恒为两个 `SEMI`）。
- 一个 `;` 合法，当且仅当它**独占逻辑行**：把该物理行的行注释 `// …` 与**闭合块注释**按空白计（§2.5）后，行内非空白内容**恰为**该 `;`；文件最后一个 `;` 可无行尾换行。
- **判定归属（v2.0.1）**：由 **lexer** 在发射 `Semi` 时计算 `semi_alone`（它拥有源码与注释信息）；parser 只消费该标志做配对/未闭合，不按 token 邻接自行推断。跨行闭合块注释按“块注释=空白”处理；未闭合块注释仍先报 `UnterminatedBlockComment`。`; // note` 合法；`; x` 与 `; /*x*/ let` 非法（后者注释虽按空白，但行内仍有 `let`）。
- `;` 只出现在 `debug_scope` 产生式；**不是**语句分隔符，**不产生**空语句。

### 31.2 文法

```ebnf
debug_scope = ";" , { NEWLINE | statement } , ";" ;
```

规范性：

1. 开/闭两个 `;` 各自独占逻辑行（§31.1）。
2. 范围体是**语句序列**，可含除 `import`/`export`/`enum` 声明之外的任意语句（模块声明仍只允许 Program 直接顶层；`enum` 只能直接位于 Program，见 §32.2）。
3. 解析时，范围内**同层**遇到的第一个 `;` 即为**闭合**，不按 `debug_scope` 递归；要嵌套必须把内层范围放进内层块。
4. 闭合 `;` 必须与开启 `;` 处于**同一个语句序列**（同一 Program 顶层或同一 block）。
5. **范围不创建作用域**：体内语句在包围作用域执行（A1；见 [semantics.md](./semantics.md) §3.6）。`;` 只是标记，不是块。
6. **顶层位置是普通语句**：Program 顶层的 `DebugScope` 计入“非 import 语句”，故位于 `import` 之前会使后续 import 报 `ImportOrder`（§20）。这是“加/删 `;` 不改变程序”的**已知例外**（另一个是 `enum` 只能直接位于 Program，§32.2）；`import`/`export`/`enum` 本身**不能**出现在范围内。

### 31.3 配对、嵌套、位置

- `;` 在语句位出现即**开启**；同层下一个 `;` **闭合**。因此同一层直接写两个 `;`（两行）= **一个空范围**（合法，零输出），不是嵌套。
- **嵌套只能经由嵌套块**：`if`/`else`/`while`/`for`/`fn`/`switch` 分支的体块里再写 `; … ;`，是另一个独立范围；解析器按语句序列天然分层。
- 范围**不能跨块闭合**：在 A 块开启的范围必须在 A 块内闭合。

| 位置 | 允许 | 说明 |
|---|---|---|
| Program / 模块顶层 | ✅ | 最常用 |
| `fn` / lambda 体块内 | ✅ | 打印该次执行的写入 |
| `if`/`else`/`while`/`for` 体块内 | ✅ | |
| `switch` 分支体块内 | ✅ | |
| `-e` / stdin 整个程序 | ✅ | 伪文件名见 §31.5 |
| REPL cell | ✅ | 见 §31.7 |
| `struct` 成员表、实参表、数组字面量、索引 | ❌ | 那里没有语句；落为“意外记号” |
| `import`/`export` 区域 | ❌ | 模块声明只能位于 Program 直接顶层且 import 最先 |

### 31.4 错误（全部 `SyntaxError`）

| 触发 | 消息（逐字符） | span |
|---|---|---|
| `;` 与其它记号同行 | `调试分号 ';' 必须独占一行` | 该 `;` |
| 相邻（同行、列 +1）两个 `;`（旧写法） | `';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合` | 第一个 `;` |
| EOF 时仍有未闭合范围 | `调试范围未闭合：缺少配对的 ';'` | 开启的 `;` |
| 所在块 `}` 先于闭合 `;` | `调试范围未闭合：缺少配对的 ';'`（同一文案） | 开启的 `;` |
| `;` 出现在非语句位 | 既有“意外记号”消息 `这里期待 {expected}，但得到 ';'` | 该 `;` |

> **多余的 `;`**：语法上任何语句位 `;` 都先被当作“开启”，故没有对应开启的“多余闭合”最终以“未闭合”报错，不会静默忽略。
>
> **判定优先级（v2.0.1）**：parser 见 `Semi` 先查 `semi_alone`；不独占行 → 同行/迁移错误（二者优先于一切位置错误）。独占行但出现在非语句位 → 既有“意外记号”。语句终结检查遇 `Semi` **必须**走本条，而不是 `语句之间必须有换行`；`let x = 1 ;` → `调试分号 ';' 必须独占一行`，`x = 1;;` → `';;' 已废弃…`。

### 31.5 输出

闭合 `;` **执行时**逐行输出（格式与语义详见 [semantics.md](./semantics.md) §3.6；实现见 [V2-contract.md](./V2-contract.md) §4）：

```
<file>.(<scope>).<name>: <value>\n
```

- `<file>`：**basename**（含扩展名，原样大小写）；`-e` → `<command>`，stdin → `<stdin>`，REPL → `<repl>`（REPL 内部 source 的 `<repl:N>` 一律归一为 `<repl>`）。
- `<scope>`：绑定所在作用域 —— `top` / `fn <名字>` / `fn <anonymous>` / `block L:C`（`L:C` = 该 `{` 的 1-based 行:列，Unicode 标量计数；含 `if`/`else`/`while`/`for` 与 `switch` 分支体）。
- `<name>`：变量名（`IDENT`）。
- `: `：**ASCII 冒号 + 一个空格**（`U+003A U+0020`）；v1 的全角冒号废止。
- `<value>`：与 `print`/`str` **同一显示形式**（[semantics.md](./semantics.md) §3.7）。
- **只打印数据变量**，按**首次写入的执行顺序**；同一 `(file, scope, name)` 只一行，值取最后一次写入。
- **空日志输出零行**，不打印表头/表尾。
- 通道：与 `print` 相同（stdout；`--json` 下 stderr）。写失败 → `IOError`，span = 闭合 `;`。

### 31.6 控制流与值

- 范围语句的值 = 范围体的**块值**（末条表达式的值）；放在函数体末尾时保持隐式返回，不因插入 `;` 变成 `nil`。
- `return` / `break` / `continue` **从范围内直接穿出**，或范围体内发生运行时错误 → 闭合点未执行 → **不输出日志**；日志丢弃；控制流/错误语义完全不变。
- 范围内**调用的函数**里发生 `return` 只返回该函数，范围继续（与上一条不同）。
- 范围**不拦截** `break`/`continue`/`return`，也不是循环/函数边界。

### 31.7 入口模式

- `-e` / stdin：整段文本是一个程序；范围可跨物理行；未闭合 → `SyntaxError`。
- REPL：未闭合 `;` 并入 `probe_repl_input` 的 `Incomplete` 判定（与未闭合 `{` 同档），继续 `...>`；**一个范围不能跨 cell**；EOF 时仍有未闭合范围 → `SyntaxError`，该 cell 不执行。
- `lfz check`：只解析不求值，零输出、不记录。

### 31.8 例子

```lfz
#42
var total = 0
;
total = 10
;
print(total)
```

stdout（文件 `report.lfz`）：

```text
report.lfz.(top).total: 10
```

反例（均 `SyntaxError`）：`let x = 1; let y = 2`（同行）、`;;`（旧写法）、只有开启没有闭合（EOF/`}`）。

---

## 32. `enum` 与 `switch`（v2.0.0 冻结）

### 32.1 关键字

- **新增保留字**：`switch`、`enum`（不可作标识符；`r.switch`/`r.enum` 需字符串键）。
- **上下文关键字**：`case`、`default` **只在 switch 分支位**识别；其余位置仍是 `IDENT`（`r.default`、`let case = 1` 合法）。

### 32.2 `enum` 文法

```ebnf
enum_decl        = "enum" , IDENT , "{" , [ enum_member_list ] , "}" ;
enum_member_list = enum_member , { "," , enum_member } , [ "," ] ;
enum_member      = IDENT , [ "=" , STRING ] ;
```

- 只允许 **Program / 模块顶层**（直接位于 Program 语句序列；含 REPL cell 顶层；**不在任何块或调试范围内**）；否则 `SyntaxError`。
- 成员值必须是**非插值字符串字面量**；省略 `= "…"` 时值 = **成员名原文**。
- 成员名唯一、成员值唯一（静态检查）。
- 尾逗号可选；`enum E { }` 合法（零成员）。

### 32.3 `enum` 语义（摘要；详见 semantics §32）

- 声明创建**不可变**的模块级绑定，类型名 `"enum"`；显示 `<enum E>`。
- `E.M` → 成员字符串；`E["M"]` 同义；缺失 → `FieldError` `枚举 'E' 没有成员 'M'`。
- `type(E) == "enum"`；`len(E)` = 成员数；`has("M", E)` = 成员是否存在；`E == E` 为真（同一性）。
- 对 `E` / `E.M` 赋值 → `TypeError`；不支持迭代、`keys/values/entries`、`del`、JSON 命名空间本身。
- 与 CSV/JSON 互操作：成员值就是 `string`，可直接比较、拼接、序列化。
- **重声明/遮蔽**：enum 名是普通模块级绑定，可被同层 `let`/`fn`/`struct` 后声明遮蔽（沿后槽遮蔽）；遮蔽后 `E.M` 按新绑定解析，`E = 1` 只在对 **enum 绑定**赋值时报 `EnumRebind`。
- **导入的枚举**：`case m.E.M`（三段）→ 解析期 `case 值必须是常量`（文法只到 `IDENT.IDENT`）；`case m.E`（两段，基名是命名空间 struct）→ 运行期 `CaseBaseNotEnum`。正确写法：先 `let E = m.E`，再 `case E.Member`。

### 32.4 `switch` 文法

```ebnf
switch_expr  = "switch" , expression , "{" , { NEWLINE | case_arm }
               , [ default_arm , { NEWLINE } ] , "}" ;
case_arm     = "case" , case_const , block ;
default_arm  = "default" , block ;
case_const   = ( [ "-" ] , INT ) | STRING | "true" | "false" | "nil"
             | IDENT "." IDENT ;
```

- `switch` 是**表达式**，位于 `unary` 层（同 `if_expr`）；可作语句（值丢弃）、`let` 右值、函数尾表达式；**不能**作后缀基（A26 扩展）。
- `switch <expr>` 与分支表 `{` 之间允许换行（§3.5）；`case` 与常量必须**同一逻辑行**；`case`/`default` 与体块之间允许换行；分支之间 ≥1 NEWLINE。
- 被匹配表达式位进入 **NO_BRACE_LITERAL**（A28）。
- 分支之间必须有 **≥1 个 NEWLINE**（与语句一致）。
- `default` **可选、至多一个、必须最后**（§32.5 错误）。
- 每个分支体是**块**，各自新作用域。
- `case` 值只能是：int 字面量（可带负号/进制前缀）、**非插值**字符串、`true`/`false`/`nil`、或 `枚举名.成员名`；浮点/数组/struct/表达式 → `SyntaxError`（`case 值必须是常量`）。
- `case -9223372036854775808` 复用整数字面量的 `i64::MIN` 特判（§2.7、interface §10.8），不得先报 `IntegerOutOfRange`。
- `switch x { }` 合法（零分支）；无匹配且无 `default` → `ValueError`（§32.5）。

### 32.5 `switch` 语义（摘要；详见 semantics §32）

1. 求被匹配值一次；必须 `int`/`string`/`bool`/`nil`，否则 `TypeError`。
2. 按源码顺序求全部 `case` 值；`IDENT.IDENT` 必须解析为 enum，否则 `TypeError`；求值后检查重复，重复 → `ValueError`。以上失败均**不执行任何分支**。
3. 按源码顺序用 `==` 比较（类型不同 → false）；**首匹配**、**无贯穿**。
4. 无匹配：有 `default` → 执行；无 → `ValueError`。
5. 表达式值 = 选中块的块值（空块 → `nil`）。
6. `break`：若无任何外层循环 → 既有“`break` 只能出现在循环体内”；若到最近循环的路径**先遇 `switch`** → `SyntaxError`（`switch 不会贯穿，不需要 break`）；分支体内**自己声明的循环**里的 `break` 合法。`continue` 仍指向最近循环；`return` 正常。
7. **函数/lambda/方法体是 `break`/`continue` 的目标屏障**：其内的 `break`/`continue` 不能指向外层循环（报 `'{kw}' 只能出现在循环体内`）；分支体内 lambda 里的 `break` 也不会误撞 switch 帧。

### 32.6 例子

```lfz
#42
enum OrderStatus {
    Pending = "pending",
    Paid = "paid",
    Shipped = "shipped",
    Cancelled = "cancelled",
}

fn label(s) {
    switch s {
        case OrderStatus.Pending { "待付款" }
        case OrderStatus.Paid { "已付款" }
        case OrderStatus.Shipped { "已发货" }
        case OrderStatus.Cancelled { "已取消" }
        default { "未知(" + s + ")" }
    }
}
```

`label("paid")` → `"已付款"`；`label("refunded")` → `"未知(refunded)"`。

---

## 33. 命名实参（v2.0.0 冻结）

### 33.1 文法

```ebnf
call        = "(" , [ call_args ] , ")" ;
call_args   = [ positional , { "," , positional } , [ "," ] ]
            , [ named , { "," , named } , [ "," ] ] ;
positional  = expression ;
named       = IDENT , ":" , expression ;
```

- **位置实参必须全部在前**；命名实参之后出现位置实参 → `SyntaxError`。
- 同一调用内命名重复 → `SyntaxError`；**形参重名**（`fn f(a, a)`）→ `SyntaxError`。
- `array_lit` 仍用 `args`（只收表达式），**不**接受 `name: value`；`{ name: value }` 仍是 struct 字面量。
- `_` 只能作为**位置实参**（且只在管道 RHS）；`named` 的 value **不允许** `_`（A24 扩展）。`self` 是关键字，`self:` 不是合法 named → `SyntaxError`（`'self' 不能作为命名实参名`）。

### 33.2 语义（摘要；详见 semantics §33）

1. 先求被调者，再按**书写顺序**从左到右求全部实参。
2. **用户函数 / lambda / 方法**：位置实参依次绑定形参 0..k；命名实参按**精确名字**绑定；未知名/重复指定/缺参 → `TypeError`。方法 `self` 隐式绑定。
3. **内置函数暂不支持**命名实参 → `TypeError` `内置函数 {name} 不支持命名参数`。
4. **管道注入（`|>`，v2.0.1 钉死）**：`x |> f(…)` 由 parser 脱糖：
   - **有 `_`**：`_` 只能出现在**位置实参**位；parser 把管道左值**替换到该位置**（`pipe = None`），之后按普通位置实参绑定；`_` 与命名实参撞同一形参 → `DuplicateParam`。
   - **无 `_`**：目标 = **最后一个形参**；AST 记 `CallNamed.pipe = Some(PipeInjection::LastParam(x))`。该形参已被位置或命名实参占用 → `PipeArgConflict`；**零个形参** → `ArgCount`（期待 0，得到 1）。
   - **纯位置调用（无命名实参，`Call`）**：沿用 v1“追加为最后位置实参”；对 data-last 的完整调用，追加位就是最后形参；欠参时仍报 `ArgCount`（与“注入最后形参”同为错误，仅 `missing` 名单可能不同）。这是为保住 v1 纯位置管道行为的有意选择。
   - **内置函数**：等同 v1“追加为最后位置实参”（内置不收命名实参，`x |> f(a: 1)` 先报 `BuiltinNoNamedArgs`）。
   - **方法/lambda**：同用户函数；`self` 不计入形参。
   - **求值顺序**：被调者 → 显式位置实参（左→右）→ **管道表达式** → 命名实参（左→右）；有 `_` 时管道值随占位位置在位置实参阶段求值。
5. **不引入默认参数**：缺参仍报参数个数错误；`NamedArgArity` 的 `m = 位置实参 + 管道注入 + 命名实参`，`{names}` 按形参声明序、以 `、` 分隔；匿名函数名用 `<fn>`。

### 33.3 插值与 `:`

`INTERP` 内只有**括号/方括号深度为 0** 的第一个 `:` 才是格式分隔点（§2.8 补钉）。因此：

- `"${f(a: 1)}"` 合法：`:` 在调用括号内 → 命名实参。
- `"${x:>5}"` 语义不变：`:` 在括号外 → 格式说明符。
- `"${f(a: 1):>5}"` 合法：先命名实参调用，再对结果套格式。

### 33.4 错误

| 触发 | 类 | 消息 |
|---|---|---|
| 命名后出现位置实参 | `SyntaxError` | `命名实参必须写在位置实参之后` |
| 同一调用命名重复 | `SyntaxError` | `命名实参名重复：'{name}'` |
| 形参重名（`fn f(a, a)`） | `SyntaxError` | `参数名重复：'{name}'` |
| `self:` | `SyntaxError` | `'self' 不能作为命名实参名` |
| 命名实参的值是 `_` | `SyntaxError` | `占位符 '_' 不能作为命名实参的值` |
| 未知参数名 | `TypeError` | `函数 {func} 没有名为 '{arg}' 的参数` |
| 同一形参被重复指定 | `TypeError` | `参数 '{name}' 被重复指定` |
| 内置函数收到命名实参 | `TypeError` | `内置函数 {name} 不支持命名参数` |
| 管道末参已被显式给出 | `TypeError` | `管道注入的参数 '{name}' 已被显式指定` |
| 管道无 `_` 且零形参 | `TypeError` | `函数 {name} 期待 0 个参数，得到 1` |
| 用命名实参但仍有未绑定形参 | `TypeError` | `函数 {name} 期待 {n} 个参数，得到 {m}；缺少：{names}`（`{names}` 用 `、`；匿名函数名 `<fn>`；`m` = 位置 + 管道 + 命名） |
