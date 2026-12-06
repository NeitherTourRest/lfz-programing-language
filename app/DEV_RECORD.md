# DEV_RECORD — LFZ 应用「排序算法可视化」开发记录

> 交付物 6（评分项 5，30 分）｜ 应用：`app/sortviz.lfz` ｜ 作者：app-dev
> 开发依据：`.opencode/skills/lfz-programming/SKILL.md`（下称 SKILL）+ `docs/spec/`（唯一事实源）
> 本记录真实、可复现；所有命令与输出均来自本次开发会话的实测转录。
>
> **说明（2026-12-04 V2 迁移）**：§1–§8 是 P8 交付时的原始记录，口径为 LFZ v1.3/v1.4——
> 其中的 `;;`（全量变量快照）在 v2.0.0 已废止。历史段保持原样并就地标注；
> 当前 v2 状态、golden 重建与自检证据见 **§9**。

---

## 0. 交付清单与规模

| 项 | 值 | 证据 |
|---|---|---|
| 源码 | `app/sortviz.lfz` | 9705 bytes，单文件（UTF-8 无 BOM，LF 换行） |
| 总行数 | **341** | `(Get-Content app\sortviz.lfz -Encoding UTF8).Count` = 341；LF 字节数亦为 341 |
| 有效行（去空行/纯注释） | **290** | 过滤后计数 = 290 |
| 空行 / 纯注释行 | 27 / 24 | — |
| 首行 | 恰好 `#42` + `\n` | 前 5 字节 `23 34 32 0A 2F` |
| 运行 | 退出码 0 | `cargo run --quiet -- run app/sortviz.lfz` |
| 回归 | `cargo build` 0 warning；`cargo run --quiet -- test` = **82/82 通过** | 见 §6 |

> **规模结论：341 行 ≫ 200 行；有效行 290 ≫ 200。达标，且非注释/空行堆砌。**
>
> ⚠️ **计数坑（工具侧，非 LFZ）**：本机 Windows PowerShell 5.1 的 `Get-Content` **不带 `-Encoding`** 时按系统 ANSI（GBK）解码 UTF-8 源文件，会把 `Count` 报成 **327**（失真）；显式 `-Encoding UTF8` 或直接数 LF 字节均为 **341**。故本节一律用 `-Encoding UTF8` 口径。

---

## 1. 选题理由

**选题：排序算法可视化（终端字符画）。**（选题经 team-lead 与用户确认，见 PROJECT_STATE §6：应用选题已定 = 排序算法可视化。）

选择理由，逐条对应 LFZ 的语言能力：

1. **天然体现 LFZ 的「值皆可流」**：排序把「数组」当作数据流穿过比较/交换/归并，正好用管道 `|>`（data-last）表达 `xs |> map(...) |> join(...)`。
2. **天然体现「结构体两种面孔」**：用 `struct Stats` 同时当**计数器对象**（方法 `self.cmp += 1`）与**记录**（打印 `self.line()`），展示 struct 的对象面孔。
3. **引用语义与算法契合**：LFZ 的 `array` 是引用类型、传参按引用（SKILL §4-10 / semantics §4.5.2），原地交换 `xs[j] = v` 是合法且自然的——这让冒泡/选择/插入/快排能以教科书形式落地。
4. **可复现演示**：`seed(n)` 固定随机序列（SKILL §6），保证答辩现场每次运行得到**逐字节相同**的数组与统计，演示可控。
5. **3 分钟可讲完**：小 N 逐帧展示「算法长什么样」，大 N 一张统计表对比「算法有多快」，信息密度高、节奏清晰。

**为什么不写别的**：命令行记账/任务清单类应用依赖文件持久化，但 LFZ v1 **无文件读写内置**；猜数字/单词测验依赖 `input()`，但**非交互环境会 EOF**（实测见 §5-P3）。排序可视化是少数**不依赖外部 IO、仅靠数组+循环+管道就能闭环**且能出彩的选题。

---

## 2. 需求分析

### 2.1 功能清单（验收口径）

| 编号 | 需求 | 验收口径 |
|---|---|---|
| R1 | ≥3 种排序算法（冒泡、选择、插入）+ 至少再加 1 种 | 实现 **5** 种：冒泡/选择/插入/归并/快速 |
| R2 | 逐帧可视化：用 `repeat`/插值打印条形图 | 每个快照打印 `|###  |##  |...|`，`#` 数 = 数值比例 |
| R3 | 规模可配、种子可指定（`seed(n)`）、算法可选 | 顶部常量 `N_SMALL/N_BIG/SEED/SHOW_FRAMES`；`seed(SEED)` 固定序列 |
| R4 | 默认参数在无 stdin 下可直接跑通 | 默认路径**不调用 `input()`**，实测退出码 0 |
| R5 | 统计比较/交换/步数 | `Stats` 结构体，输出三列计数 |
| R6 | 收尾正确性校验（`assert` 或自校验） | `assert(isSorted && == sort())`；另 150 次属性自测 |
| R7 | 用上 5 特色中 ≥3 个 | 全用：管道/结构体/富插值/check+assert/`;;`（v1 口径；v2 改为显式配置快照，见 §9） |
| R8 | ≥200 行真实 LFZ；每文件首行 `#42` | 341 行（有效 290）；首行字节 `23 34 32 0A` |
| R9 | 不改解释器/规范/测试；无第三方依赖；不 commit | 仅新增 `app/`；见 §6 回归 |

### 2.2 输入 / 输出

- **输入**：源码顶部 CONFIG 常量（因 CLI 无参数，见 §5-P1）。默认 `N_SMALL=8, N_BIG=600, SEED=42, CELLW=6, SHOW_FRAMES=true`。
- **输出**（stdout）：`;;` 变量 dump（v1 口径；v2 为 6 行显式配置快照，见 §9）→ 阶段 1 小 N 逐帧条形图 → 阶段 2 大 N 统计表 → 阶段 3 自测汇总 → 完成行。
- **退出码**：`0` 成功；`2` 任一 `assert` 失败或语法/运行时错误。

---

## 3. 开发过程：提示词与迭代

> 说明：本任务的「编程 Agent」即 app-dev 本人。下表的「提示词/自指令」记录我**每一轮实际驱动自己的指令来源与内容**（任务书原文、SKILL 条目、我据反馈发出的下一轮指令），对应「用了什么提示词 → 得到什么 → 下一轮怎么调整」。任务书要求的 3 轮以上迭代，这里记录 **6 轮**。

### 轮次 1 — 架构选型（提示词：任务书 §1–3 + SKILL §0/§1）

- **提示词/自指令**：「读 SKILL §0 确认 CLI 能力与运行方式；读 spec 确认是否有模块机制；据此定 `app/` 的文件结构。」
- **动作**：读 SKILL §0（CLI 只有 `run`/`test`）、SKILL §1（`#42` 铁律）、`docs/spec/syntax.md` §2.6（`import`/`from` 是**未来保留字**）。
- **得到**：LFZ v1 **无 import/模块**；`lfz run` **不接受参数**。
- **调整（关键设计决策）**：原计划的「入口文件 + algorithms 模块」**不可行** → 改为**单文件 + 分节**；参数改为**源码常量**。这一步直接决定了后续所有实现形态。

### 轮次 2 — 首版实现（提示词：SKILL 提示模板 §9 + 自检清单 §8）

- **提示词/自指令**：「按 SKILL §9 提示模板：只允许用指南列出的语法，输出完整可运行 `.lfz`（含 `#42`），实现 5 算法 + 条形图 + Stats + 逐帧回调 + 三阶段驱动；写完对照 §8 清单自检。」
- **得到**：首版写完。**自检时发现自己留了一个未定义变量 `stHead`（阶段 2 表头）**——若直接运行将是 `NameError`（运行期错误，退出码 2）。
- **调整**：删掉占位符，表头改为字面字符串。**这是 6 轮里唯一一次「会导致程序失败」的缺陷，靠 §8 清单在运行前拦下**（印证了指南的价值）。

### 轮次 3 — 首次实跑 + 观感修正（提示词：任务书「必须实际跑通」）

- **提示词/自指令**：「`cargo run --quiet -- run app/sortviz.lfz`，贴真实输出与退出码。」
- **得到**：**首次真跑即退出码 0**；5 算法全部 `[校验通过]`，自测 150/150。但观察到观感问题：标签 `bubble pass 1`（13 字符）超过 12 宽，`padRight` 不截断 → 标签与 `|` 之间**没有空格**，可读性差。
- **调整**：`barLine` 的 `padRight(label, 12)` → `padRight(label, 14)`，所有标签至少留 1 空格。

### 轮次 4 — 特性强化（提示词：任务书要求「用上 5 特色」）

- **提示词/自指令**：「审自己的代码：`|>` 只有 1 处（L55），太单薄。用管道重构更多数据流，并加一个真正有用的统计函数。」
- **得到**：新增 `summarize(xs)`（`xs |> min() |> max() |> sum()` 三条管道），并把 `max(data)`→`data |> max()`、`sort(data)`→`data |> sort()`、`slice(...)`→`data |> slice(...)`。
- **调整**：管道 `|>` 运算符从 1 个增到 9 个；文件由 332 行增至 341 行（+9）。

### 轮次 5 — 边界与坑验证（提示词：SKILL §4 陷阱清单）

- **提示词/自指令**：「SKILL §4 列了 21 条陷阱。挑 5 条最相关的做最小复现实验，确认我对语言边界理解正确，并作为开发记录证据。」
- **得到**：5 个探针文件（跑完即删）输出见 §5-P1–P5。
- **调整**：确认「默认不调用 `input()`」「无 import」等结论后，最终定稿。

### 轮次 6 — 模式验证与回归（提示词：任务书 §4/§6）

- **提示词/自指令**：「验证『小规模逐帧』与『大规模仅统计』两种模式都退出码 0；跑 `cargo build` 看 warning；跑 `cargo run --quiet -- test` 确认 82/82 不被影响。」
- **得到**：三命令均退出码 0；`cargo build` 0 warning；`test` 82/82（见 §6）。
- **调整**：无（通过），收尾写文档。

---

## 4. 依据 SKILL.md 的决策记录

> 「AI 编程指南」的实测闭环：逐条列出**我因 SKILL 的哪一条**做了**什么决策**。这是评分项 4 与 5 的交叉证据。

| SKILL 条目 | 决策 | 代码/证据 |
|---|---|---|
| **§0** CLI v1 只 `run`/`test`，无 `-e`/stdin/REPL | 参数用源码常量，不用任何外部输入 | §0 CONFIG（L11–17） |
| **§1** `.lfz` 首行必须恰好 `#42`+换行 | 首行严格 `#42`；交付前做**字节级**校验 | 前 5 字节 `23 34 32 0A 2F` |
| **§4-1** `;` 非法；打印变量用 `;;` | 全程一语句一行、无 `;`；用 `;;` dump 配置 | L19 `;;` |
| **§4-2** `/` 恒返回 `float`；整除用 `div` | 条形比例 `div(v*w, mx)`；归并中点 `div(len, 2)` | L50、L187 |
| **§4-4** `let` 不可重绑定，用 `var` | 常量用 `let`；累加器（`i/j/out/fails/key`）用 `var` | 全文件 |
| **§4-6** 换行终结语句；续行仅括号内 | 无行尾运算符续行、无行首 `|>` | 全文件 |
| **§4-7** `=> {` 恒为块 | `snap` 回调用块体 `(label, arr) => { if show {...} }` | L259–261 |
| **§4-8** `${}` 内用普通双引号、勿写 `\"` | 避免插值内嵌套字符串（表头改为字面量） | L329、README §5 |
| **§4-9** 管道 data-last；`_` 不穿 lambda | `xs |> map(f) |> join("|")`、`data |> sort()` | L55、L256–263 |
| **§4-10** 容器内置返回新值、不改原容器 | 排序前 `data |> slice(0, len)` 拷贝副本再原地交换 | L256 |
| **§6** `seed` 固定随机序列 | 数据生成前 `seed(SEED)`，三阶段各 seed 一次 | L302、L325、L337 |
| **§8** 交付前自检清单 | 逐项打勾后交付；拦下 `stHead` 缺陷 | §3 轮次 2 |

> **反馈结论**：本指南**准确、够用**——按 §8 清单自检后，首版真跑即通过（唯一缺陷在运行前被拦下）。给 ai-dx-engineer 的一条补充建议见 §8。

---

## 5. 踩坑与修复（含语言能力限制）

> 下列 P1–P5 均有**最小复现 + 实测输出**（探针文件跑完即删，输出为本次会话转录）。

### P1（语言能力限制｜高）无模块系统 → 应用只能单文件

- **现象**：多文件「入口 + 模块」方案无法成立。
- **最小复现**（`app/_probe_import.lfz`）：
  ```lfz
  #42
  import "helpers"
  print("ok")
  ```
- **实测输出**：
  ```
  File "app/_probe_import.lfz", line 2
      import "helpers"
      ^
  SyntaxError: 这里期待 表达式，但得到 'import'
  ```
  退出码 2。依据：`syntax.md` §2.6 将 `import`/`from` 列为**未来保留字**。
- **绕行**：改单文件 + 分节；用 §4/§5/§6 注释分节，逻辑分模块（`§4 排序算法` 等）。
- **对应用的影响**：`app/` 只有一个 `.lfz` 源文件；README §4 明确说明。

### P2（语言能力限制｜高）无 CLI 参数/环境变量/文件读取 → 参数只能写进源码

- **现象**：无法用 `--n 8 --seed 42` 之类配置。
- **依据**：`cli.rs` 的 `parse_args` 只接受 `run <file>`（多参数即报错）；SKILL §0/§6 无 env/文件内置。
- **绕行**：顶部 CONFIG 常量；README §5 给「改常量→运行」的**可复现步骤**（改 `SHOW_FRAMES`、`SEED`、`N_BIG`）。
- **对应用的影响**：演示两种模式需改一行常量后重跑（任务书明确允许「改源码常量」方式）。

### P3（行为陷阱｜高）`input()` 在无 stdin 环境 EOF → IOError

- **最小复现**（`app/_probe_input.lfz`）：
  ```lfz
  #42
  print("before input")
  let x = input("? ")
  print("got " + x)
  ```
- **实测输出**：
  ```
  before input
  ? Traceback (most recent call last):
    File "app/_probe_input.lfz", line 3, in <module>
      let x = input("? ")
              ^
  IOError: 输入结束（EOF）
  ```
  退出码 2。
- **绕行**：**默认路径完全不调用 `input()`**，保证 `cargo run` 无 stdin 也退出码 0（满足 R4）。

### P4（语法陷阱｜中）`;` 是非法语句分隔符

- **最小复现**（`app/_probe_semi.lfz`）：`let x = 1; let y = 2`。
- **实测输出**：
  ```
  File "app/_probe_semi.lfz", line 2
      let x = 1; let y = 2
               ^
  SyntaxError: 语句之间必须有换行
  ```
  退出码 2。**绕行**：一语句一行（SKILL §4-1）。

### P5（语义陷阱｜中）`let` 不可重绑定、`/` 返回 float

- **最小复现**：`app/_probe_let.lfz`（`let a = 1` 后 `a = 2`）→ `TypeError: 不能重新赋值 let 变量 'a'；let 只锁重绑定，不锁内容`（退出码 2）；`app/_probe_div.lfz`（`7 / 2` 与 `div(7,2)`）→ 输出 `7 / 2 = 3.5`、`div(7, 2) = 3`（退出码 0）。
- **绕行**：累加器一律 `var`；整除一律 `div`。

### P6（实现特性｜低）容器内置返回新值 → 归并建结果有 O(n) 拷贝开销

- **现象**：`push(v, out)` 每次返回新数组（SKILL §4-10），归并排序用 `push` 逐个建结果，单次归并 O(k²)。
- **影响**：`N_BIG` 取 600（`quick`/`merge` 计数均为千级、运行瞬时）；文档提醒调大 `N_BIG` 需注意耗时。属如实记录的语言/实现特征，非缺陷。

> **未修改解释器/规范/测试**：以上均为**应用侧绕行**；`src/`、`docs/spec/`、`tests/` 一行未动。

---

## 6. 测试验证

### 6.1 应用自测命令与结果（真实转录，退出码均 0）

**命令 1（默认：逐帧 + 统计）**
```powershell
$env:Path += ";$env:USERPROFILE\.cargo\bin"
cargo run --quiet -- run app/sortviz.lfz
# → 阶段1 逐帧条形图 + 阶段2 统计表 + 阶段3 自测 150/150
# EXIT=0
```

**命令 2（机器可读）**
```powershell
cargo run --quiet -- run --json app/sortviz.lfz
# → stdout: {"ok":true}      EXIT=0
```

**命令 3（仅统计模式：把 `SHOW_FRAMES` 改为 `false` 后重跑）**
```powershell
# 改 app/sortviz.lfz 第 17 行 SHOW_FRAMES = false
cargo run --quiet -- run app/sortviz.lfz
# → 阶段1 不再有逐帧条形图，仅统计行      EXIT=0
# （验证后已复原为 true）
```

**关键输出节选（命令 1）**：
```
== 阶段 2：大规模仅统计对比（N=600，不输出逐帧） ==
数据摘要: min=0  max=99  sum=30660  n=600
  算法         比较次数    交换次数      步数   校验
  bubble     比较=179510  交换= 93045  步数=179510  [校验通过]
  selection  比较=179700  交换=   589  步数=179700  [校验通过]
  insertion  比较= 93640  交换= 93045  步数= 93640  [校验通过]
  merge      比较=  4803  交换=     0  步数=  5576  [校验通过]
  quick      比较=  6473  交换=  2433  步数=  6473  [校验通过]

== 阶段 3：属性自测（随机数组 × 5 算法，check 非致命） ==
  自测 150 次排序，失败 0 次（check 非致命）
== 完成：5 种算法全部通过正确性校验 ==
```
> 统计合理性交叉验证：`bubble` 比较次数 ≈ n(n−1)/2 = 600·599/2 = 179700（实测 179510，因提前退出优化略少）；`insertion` 交换次数 = `bubble` 交换次数 = 逆序对数 93045（两者交换次数只依赖逆序对，吻合）；`merge`/`quick` 为 O(n log n) 量级（千级）。**计数自洽，说明统计正确。**

### 6.2 质量门禁

| 命令 | 结果 | 退出码 |
|---|---|---|
| `cargo build` | `Finished`，**0 warning / 0 error** | 0 |
| `cargo run --quiet -- test` | 汇总：**82 个用例，通过 82，失败 0，错误 0** | 0 |

### 6.3 需求 → 验证对照表

| 需求 | 验证方式 | 结果 |
|---|---|---|
| R1 5 种算法 | 命令 1 输出 5 段 | ✅ 冒泡/选择/插入/归并/快速 |
| R2 逐帧条形图 | 命令 1 阶段 1 | ✅ 每趟/每轮一行 `|###  |...|` |
| R3 规模/种子/开关可配 | 命令 1/2/3；改常量复现 | ✅ 常量控制 |
| R4 无 stdin 可跑通 | 命令 1（无重定向 stdin） | ✅ 退出码 0 |
| R5 统计三类计数 | 命令 1 阶段 2 | ✅ 比较/交换/步数 |
| R6 正确性校验 | `assert` + 150 次属性自测 | ✅ 0 失败 |
| R7 用 ≥3 特色 | §4 对照表 | ✅ 5 项全用 |
| R8 ≥200 行 / 首行 `#42` | §0 计数 + 字节校验 | ✅ 341/290 行；`23 34 32 0A` |
| R9 不越界/无依赖/不 commit | `git status`（仅 `app/` 新增） | ✅ 见收工汇报 |

---

## 7. 复现与演示脚本（给 ppt-presenter）

**现场 3 分钟演示路径**：

1. `cargo build`（可跳过，已构建）。
2. `cargo run --quiet -- run app/sortviz.lfz` —— 展示：`;;` dump（v1 口径）→ 阶段 1「冒泡逐趟条形图」（**算法长什么样**）→ 阶段 2「5 算法统计表」（**算法有多快**：merge/quick 千级 vs bubble 17 万级）→ 阶段 3「150 次属性自测 0 失败」（**正确性**）→ 退出码 0。**v2 演示改用** `./dist/lfz.exe run app/sortviz.lfz`（V2.0.0 发布物；配置快照为 6 行显式 print，其余输出不变；见 §9.10）。
3. （可选）把 `SHOW_FRAMES` 改 `false` 再跑一次 —— 展示「大规模仅统计」模式。
4. （可选）`git log --oneline` / 打开 `app/DEV_RECORD.md` —— 展示「Agent 依据 SKILL.md 开发」的过程证据。

**演示看点一句话**：*「同一个数组，bubble 要比较 17.9 万次，quick 只要 6473 次——LFZ 用管道 + 结构体 + 字符画，把算法行为直接跑给人看。」*

> ⚠️ **终端编码提示**：本机 PowerShell 默认 GBK 控制台；直接运行 `cargo run` 中文显示正常；若把输出**再经管道**（`| Select-Object`）可能因编码转换出现乱码——这是终端/编码问题，**非 LFZ 或应用问题**（`print` 写的是 UTF-8）。演示时直接运行、不接管道即可。

---

## 8. 给 ai-dx-engineer 的指南反馈（评分项 4 实测闭环）

- **总体评价**：SKILL.md **可直接支撑独立开发**——我按它从零写出 341 行、一次真跑通过的应用；§8 自检清单在运行前拦下了唯一会致错的缺陷（`stHead` 未定义）。**指南有效。**
- **建议补充 1 条（中）**：在 §0 或 §3 增加一句明确声明——**「LFZ v1 无模块/import，也无法从 CLI/环境/文件读参数；跨文件复用不可行，应用应写为单文件 + 源码常量配置」**。本次若未先读 `syntax.md` 保留字表，很容易按其他语言习惯先写 `import` 才发现行不通（我实跑确认 `import` → `SyntaxError`）。这条对「AI 写稍大应用」的场景价值高。
- **可补充 1 条（低）**：在 §6 `input` 行备注「非交互环境（如评测/CI）默认不要用 `input`，否则 EOF → `IOError` 退出码 2」——我据此把默认路径设计为**零 `input`**。

---
<!-- END DEV_RECORD.md by app-dev -->

## T12 增量开发（2026-10-25）

以上为P8历史开发记录，历史“无CLI参数/文件IO”的限制已经解除，以本节与当前README为准。本轮没有重新宣称一次完成P8；保留原始迭代过程。

### 选题与需求

team-lead下发“参数/JSON/文件工作流实用示例”任务，我先读取LFZ编程skill和冻结spec§16，选择配置驱动的记录筛选与字段投影。它覆盖Agent常见的任务结果整理：用配置声明条件与所需字段、复用同一程序处理不同JSON文件。输入和配置严格校验，先完成编码后写文件；输出保留记录顺序并使用确定性键序。

### 实际迭代过程

1. **任务转为契约与首版**：明确配置 `{where:{field,equals},select:[...]}`，where=null表示全选；实现argv路径、配置/记录验证与filter/map投影。首版在target/debug上直接跑夹具成功，3条→2条，中文/emoji/大整数精确保留；证据初始输出在项目Temp，正式证据用release重新运行归档。
2. **独立oracle与坏数据检查**：编写Python标准库自检，独立实现LFZ bool/数值相等边界及字段投影，覆盖空集、无匹配、Unicode键、嵌套投影、未知/缺失/重复配置、坏记录、坏JSON、参数/路径错误、输出保留和机器通道。首次37项全部通过，没有为失败改产品逻辑。
3. **旧应用参数化与兼容**：把sortviz配置数值改为可更新绑定，参数解析置于块局部，避免 `;;` 看到新增全局名字（v1 口径；v2 中 `;` 只记录范围内写入，见 §9）；genData改range/map保持随机调用顺序。添加11项自检，用v1.3.0旧源码+旧exe对比新源码+release，默认stdout逐字节一致；自定义参数连续两次输出相同，150次排序自测0失败，机器通道与坏参数均通过。

### 边界与取舍

没有为jsonflow凑200行；已有sortviz继续承担课程有效行硬指标。文件处理整批内存加载，未包装成流式工具。没有路径规范化API，只能拒绝输出与输入/配置字面相同；README明确要求调用者提供独立输出文件，不承诺别名识别。`writeFile`本身不是原子替换，因此“已有输出保留”仅覆盖本应用验证/编码阶段失败。旧归并教学实现仍用push返回新数组，不将本轮genData优化宣传成全部算法的渐近优化。

### 验证与演示

release应用验证、完整原始stdout/错误转录、源码与解释器hash见 `docs/reports/T12-app.md` 与 `docs/reports/T12-app-evidence/`。演示优先运行README夹具jsonflow，再跑小规模sortviz参数示例，无需修改源码。应用自检报告不是verifier独立验收结论。

---

## 9. V2 迁移（2026-12-04）：`;;` → 显式配置快照 + 固定 golden

> **时点说明**：§9.1–§9.9 记录迁移与候选绑定过程，属历史记录；其中提到的
> `Temp/V2/...` 路径**已随发布清理删除**（`Temp/` 可随时重建，不是交付物），
> 相关证据见 `docs/reports/V2-app.md` 与本记录的文字转录。
> **发布清理后**的开箱即用复核（默认命令、真实结果）见 **§9.10**；持久化交付物是
> `app/golden/**` 与 `app/verify_sortviz.py`。

### 9.1 触发与判定

V2 语言身份（`src` 分支 `v2-language-identity`，冻结候选 `Temp/V2/candidate-01/lfz.exe`，
SHA-256 `fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552`）**删除了 `;;`**：

- 旧 `;;`：语句位一行，打印**此刻全部变量快照**（v1 输出形如 `N_SMALL ： 8`）。
- 新 `;`：**独占一行、成对**的调试范围；闭合时按**首次写入顺序**打印
  `<文件名>.(<作用域>).<变量名>: <值>`，**只记录范围内的数据写入**（`docs/spec/syntax.md` §31、
  `docs/spec/semantics.md` §3.6）。

因此 `;;` **不能机械替换**：`sortviz` 的 `;;` 位于参数解析之后、要打印 6 个**早已声明**的
配置变量；换成一对空 `;` 会**静默输出零行**（丢快照），换成一个 `;` 则直接未闭合报错。

**判定**：配置快照改为 6 行显式 `print`（保持“每项一行”的旧输出结构），前 6 行字节
**有意变化**；其余输出与算法行为不变。V1 输出留档、V2 固定 golden 新增，旧证据不覆盖。

### 9.2 RED 证据与语义探针（真实运行）

迁移前用候选01 直接跑未改动的 `app/sortviz.lfz`（对应 git HEAD 版本）：

```text
Temp/V2/candidate-01/lfz.exe run app/sortviz.lfz
exit=2  stdout=0 字节
  File "app/sortviz.lfz", line 47
    ;;                     // ← 变量 dump：此刻全局仅上方 6 个配置项
    ^
SyntaxError: ';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合
```

语义探针（`Temp/V2/app-migration/probe/`，用于确认“写入日志 ≠ 快照”）：

| 探针 | 内容要点 | 候选01 实际 stdout |
|---|---|---|
| `p1.lfz` | `;` 包住 `let A/var n/var arr` 三个声明后闭合 | `p1.lfz.(top).A: hello` / `p1.lfz.(top).n: 8` / `p1.lfz.(top).arr: [1, 2]` |
| `p2.lfz`（`-- 4`） | 顶层 `;` 包住 `if`，块内 `let v` + `N = v` | `p2.lfz.(block 5:20).v: 4` / `p2.lfz.(top).N: 4` |

结论：① `;` 只打印**范围内发生的写入**，不会打印范围外已存在的变量；② 范围内嵌套块里的
`let` 也会记账（标签是 `block L:C`）。若把参数解析整段包进 `;`，会混入 `block L:C.value`、
`block L:C.used` 等噪声行，反而破坏既有输出结构——所以选择显式 `print`，不在默认路径保留 `;`。

### 9.3 代码修改（`app/sortviz.lfz`）

| 位置 | 修改 |
|---|---|
| L5 注释 | `;; 变量 dump` → `显式配置快照（v2：;; 已废止）` |
| L18 注释 | 说明参数解析只用块局部名、快照只打印 6 个配置项 |
| L47 原 `;;` | 替换为 3 行注释 + 6 行 `print("NAME: ${NAME}")` |

规模（实测，排除空行/纯注释行/`#42`）：

```powershell
(Get-Content app\sortviz.lfz | Where-Object { $_.Trim() -ne '' -and -not $_.Trim().StartsWith('//') -and -not $_.Trim().StartsWith('#42') }).Count
# 316
```

总行 **370**（迁移前 362），有效行 **316**（§0 记录的 290 是 341 行时点口径）→ 仍远超 200 行硬指标。文件 11,764 字节
（工作树 CRLF）；CRLF→LF 归一后源码 SHA-256 为
`235cd338361ef3bd12a9cb55a43e3b4f67406bc021a38480c3febb85f7031f1a`（与仓库 blob 口径一致）。

语句位旧 `;;` 已清零（注释里保留 2 处迁移说明，不是可执行语法）：

```powershell
(Select-String -Path app\*.lfz,app\t30_orders\*.lfz -Pattern '^\s*;;' | Measure-Object).Count
# 0
```

### 9.4 输出差异（有意变化只有 6 行）

| 项 | V1（v1.3.0 源码 + `dist/lfz.exe` v1.4.0） | V2（候选01 + 迁移后源码） |
|---|---|---|
| 默认 stdout | 4,170 B / 80 行，SHA `12e40cbd5d6f46f2cc70d729beaa6e55d5e1a41d614b9e98b5fe961aaef31358` | 4,152 B / 80 行，SHA `098c6f8904a8c33318a653aa17766d2dfbe98c6dd96fdf2dc359bfa6d4681a79` |
| 前 6 行 | `APP_NAME ： LFZ 排序算法可视化` …（全角冒号） | `APP_NAME: LFZ 排序算法可视化` …（ASCII 冒号+空格） |
| 第 7–80 行 | — | **与 V1 逐字节相同** |
| 自定义参数 stdout | — | 1,654 B，SHA `88b11430b17b3e2fd214589dfcdb7c0bed201774dd26f70ef27568f168f65531` |
| 150 次自测 | 失败 0 | 失败 0（默认与自定义两次运行均含 `自测 150 次排序，失败 0 次`） |

逐段比对（项目内一次性脚本，非交付脚本）：

```python
old = <v1 默认 stdout>; new = <v2 默认 stdout>
old.split(b'\n')[6:] == new.split(b'\n')[6:]   # True
```

### 9.5 固定 golden 与自检（16 项，0 失败）

新增/更新的交付文件：

| 文件 | 作用 |
|---|---|
| `app/golden/v2/default.stdout` | 默认运行固定期望（4,152 B，`098c6f89…`） |
| `app/golden/v2/custom.stdout` | `--small 4 --big 30 --seed 7 --no-frames` 固定期望（1,654 B，`88b11430…`） |
| `app/golden/v2/manifest.json` | 绑定候选 SHA、源码 SHA（CRLF→LF）、argv、每项 SHA/字节数 |
| `app/golden/v1/default.stdout` + `manifest.json` | V1 `;;` 输出**历史留档**（4,170 B，`12e40cbd…`），V2 不要求相等 |
| `app/golden/README.md` | 采集方式、更新规则、边界（1.0.1 旧解释器本机无副本） |
| `app/.gitattributes` | `golden/** -text`，防止 autocrlf 改写逐字节基准 |
| `app/verify_sortviz.py` | 改为“固定 golden 比对”模型；`--record-golden` 仅用于经评审的有意变更 |

自检命令与真实结果：

```powershell
# 迁移时点 dist/lfz.exe 仍是 v1.4.0；现旧 dist 已归档为 dist/archive/lfz-v1.4.0.exe
python -B app/verify_sortviz.py --legacy-v1-exe dist/archive/lfz-v1.4.0.exe `
  --output Temp/app-verify/sortviz-check-v2-final.json
# {"passed": 16, "report": "...sortviz-check-v2-final.json"}   exit=0
```

16 项 = ①默认 golden 字节比对 ②默认 150 次自测 0 失败 ③三阶段/5 算法结构（`[校验通过]` ×10）
④自定义 golden + 两次运行可复现 ⑤参数生效（无逐帧、150 次自测）⑥机器通道（stdout 恰
`{"ok":true}\n`，stderr = 自定义 stdout）⑦–⑭ 8 个坏参数 exit 2 且 stdout 空 ⑮V1 历史 golden
可复现（`--legacy-v1-exe`）⑯候选 SHA 前后一致。

报告 `Temp/V2/app-verify/sortviz-check-v2-final.json` 记录：候选 SHA 前后均为
`fa351b1d…9a1552`；源码 SHA `235cd338…f1a`；golden manifest SHA
`b210ed568c0b84f0532a33e51711b5d497ee4bc6a461462f7506f17ebf85b1d0`。
在此之前的三份报告（`sortviz-check-v2.json`、`-record.json`、`-record-2.json`）**未被覆盖**，
保留为迁移过程证据。

### 9.6 `app/t30_orders` 检查（不改业务 oracle）

- `grep -r ";;" app/t30_orders` → **0 命中**，无需修改。
- 附加冒烟（不改 `main.lfz`/oracle）：用候选01 显式传 SHA 跑既有自检（**迁移时点，历史**），
  `python -B app/t30_orders/verify.py --binary Temp/V2/candidate-01/lfz.exe --expected-sha fa351b1d…1552 --work Temp/V2/app-verify/t30-orders-smoke`
  → **15/15 PASS，exit 0**（证据 `Temp/V2/app-verify/t30-orders-smoke/results.json`）。
  该结果仅说明订单应用在 V2 候选01 上仍通过其**原**期待，不替代 T30 的候选02 认证。
  最终候选02 的复跑见 §9.9。

### 9.7 给 ai-dx-engineer 的指南反馈（评分项 4 实测闭环）

> **状态更新（2026-12-04，候选02 刷新时复核）**：本节最初记录的残留已在 SKILL.md 后续修订中
> **关闭**——§6.10.2 现在明确写“`;` 不是 `;;` 的替代品、机械替换会 exit 0 但静默丢输出”，
> 并**引用了本应用的实测证据** `Temp/V2/app-verify/skill-l2-repro.txt`；§A 反例与 §8 自检清单
> 也已同步（不再教读者用 `;;` 打印变量）。以下保留为**历史记录**（当时真实发现），不删除。

本次迁移时点（2026-12-04）SKILL.md 已更新到 V2（§3 调试范围、§6.10、错误表均正确说明
“写入日志”）。但作为“实测用户”仍发现**残留 v1 示例**，其输出无法在候选01 上成立：

| 位置 | 问题 | 实测 |
|---|---|---|
| `SKILL.md` §L2（`### L2 — … ;;`，第 676 行） | 标题与示例仍用旧 `;;`（第 694 行），期望输出第 706–708 行仍是 v1 全角冒号快照 | 照抄运行：`SyntaxError: ';;' 已废弃…`，exit 2（`Temp/V2/app-migration/probe/skill-l2-as-written.lfz`） |
| 同上（机械替换演示） | 若按“`;;` → 两行 `;`”改，程序 exit 0 但**快照 3 行全部消失**（静默丢输出） | `skill-l2-mechanical.lfz`：stdout 只有 7 行 print，无 `name/count/grade` 日志 |
| `SKILL.md` §8 自检清单（第 875 行） | 仍写“打印变量用 `;;`，独立一行” | 与 §3/§6.10 自相矛盾 |

建议：§L2 改为显式 `print` 快照（或换成一段“范围内写入”的正例）；§8 清单同步为
“需要看写入时用独占成对的 `;`；打印已有变量用 `print`”。这正是 V2 迁移最容易踩的坑——
**“`;` 不是 `;;` 的替代品”**。

### 9.8 范围声明与限制

- 未改 `src/`、`tests/`、`docs/spec/`、需求矩阵与看板；未提交、未推送、未委派。
- 未测性能；V2 候选01 的运行时/性能结论不属本应用迁移范围。
- V1 golden 用 `dist/lfz.exe`（v1.4.0）采集，**不是**旧 11 项自检（要求 1.0.1 解释器）
  的复现；已在 `app/golden/README.md` 显式标注，不冒充历史报告。
- 应用仍为单文件、无模块依赖；未新增 enum/switch/命名实参用法（超出本次迁移范围，
  如需演示 V2 新语法应另立任务并重录 golden）。

### 9.9 最终候选02 复核（2026-12-04，历史）

> 本节所有 `Temp/V2/...` 路径均为历史路径，**已随发布清理删除**；当前可执行命令见 §9.10。

**候选**：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256
`7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`，
`--version` = `lfz 2.0.0`。官方计数（`docs/reports/V2-candidate-02.md`）：Rust **825/825**
（串行/默认并行）、黑盒 **248/248**、旧 229 唯一变化 `test_dump` ERROR→PASS；候选01 的
历史报告与 824 计数保留不篡改。

**绑定改动**（只改应用侧，不重录 golden）：

| 文件 | 改动 |
|---|---|
| `app/verify_sortviz.py` | 默认 `--lfz` → `Temp/V2/candidate-02/lfz.exe`；`FROZEN_CANDIDATE_SHA` → `7088db02…fbd39`；`--legacy-v1-exe` 增加 SHA 守卫（只接受 v1.4.0 `e7c2cd40…8194`） |
| `app/golden/v2/manifest.json` | `candidate_sha256` → `7088db02…fbd39`；新增 `candidate_sha256_previous`（候选01）与说明 |
| `app/README.md` / 本记录 / `docs/reports/V2-app.md` | 当前候选路径/SHA/版本同步；历史段标注保留 |

**实跑（候选02，16/16）**：

```powershell
# v1.4.0 已归档到 Temp/V2/archive/lfz-v1.4.0.exe → 自动包含 V1 复跑
python -B app/verify_sortviz.py --output Temp/V2/app-verify/candidate-02-default-16.json
# {"passed": 16, "report": "...candidate-02-default-16.json"}   exit=0
# 迁移时点的等价显式写法（当时 dist 仍是 v1.4.0）：
python -B app/verify_sortviz.py --legacy-v1-exe dist/lfz.exe --output Temp/V2/app-verify/candidate-02-final.json
```

- 报告记录：`lfz_path = Temp/V2/candidate-02/lfz.exe`；`lfz_sha256_before == after ==
  7088db02…fbd39`；golden manifest SHA `780c7b23…ec6f2`；V1 遗留 exe SHA
  `e7c2cd40…8194`（归档，或迁移时点的旧 dist）。
- **golden 字节未变**：默认 4,152 B `098c6f89…1a79`、自定义 1,654 B `88b11430…65531`
  （报告内 golden 与实际 stdout SHA 逐项相等）→ 未使用 `--record-golden`。
- **150 次自测**：默认与自定义两次运行均为 `自测 150 次排序，失败 0 次`；
  `[校验通过]` ×10；8 类坏参数仍 exit 2 且 stdout 空。
- **legacy 守卫实测**：`--legacy-v1-exe Temp/V2/candidate-02/lfz.exe` → **exit 2**，
  明确拒绝（消息要求 v1.4.0 或归档路径），不会把 V2 当 V1 复跑；`--no-legacy-v1`
  可显式跳过（15 项）。
- **`app/t30_orders`（候选02）**：
  `python -B app/t30_orders/verify.py --binary Temp/V2/candidate-02/lfz.exe --expected-sha 7088db02…fbd39 --work Temp/V2/app-verify/t30-orders-candidate-02`
  → **15/15 PASS，exit 0**；`main.lfz`/oracle/断言未改。

证据索引：`Temp/V2/app-verify/README.md`（候02 段；随发布清理删除）。发布后
`dist/lfz.exe` 换成候选02，V1 复跑必须显式指向 `dist/archive/lfz-v1.4.0.exe`。

### 9.10 发布清理后的开箱即用复核（2026-12-06，当前有效）

`Temp/`、`target/` 清理后，发布物为 `dist/lfz.exe`（V2.0.0，1,488,384 B，
SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`），
旧 v1.4.0 归档在 `dist/archive/lfz-v1.4.0.exe`（`e7c2cd40…8194`）。
本轮把脚本默认值从已删除的 `Temp/V2/...` 改回发布物路径，确保**不传路径也能跑**：

| 组件 | 现在的默认 | 说明 |
|---|---|---|
| `app/verify_sortviz.py --lfz` | `dist/lfz.exe` | 发布物；`--expected-sha` 仍默认 `7088db02…fbd39` |
| 报告 `--output` / 临时目录 | `Temp/app-verify/` | `Temp` 可删可重建，不是交付物 |
| `--legacy-v1-exe` | `dist/archive/lfz-v1.4.0.exe`（存在时自动） | SHA 守卫只接受 `e7c2cd40…8194`；`--no-legacy-v1` 可跳过 |
| `app/t30_orders/verify.py` `EXPECTED_SHA` | `7088db02…fbd39` | 旧 v1.4.0 必须显式 `--expected-sha e7c2cd40…8194` |

真实运行（默认参数，未传候选路径/SHA）：

```powershell
python -B app/verify_sortviz.py --output Temp/audit-sortviz-default.json
# {"passed": 16, "report": "...audit-sortviz-default.json"}   exit=0
# 16 项：默认 golden 4152 B 098c6f89… / 自定义 1654 B 88b11430…（字节不变）
#        150 次自测 0 失败 ×2、[校验通过]×10、机器通道、8 坏参数、V1 留档 12e40cbd…、SHA 前后一致 7088db02…

python -B app/t30_orders/verify.py --binary dist/lfz.exe
# {"status":"completed","total":15,"passed":15,"results":"Temp\\T30-orders-candidate-02\\results.json"}  exit=0
```

报告 `Temp/audit-sortviz-default.json` 记录：`lfz_path = dist/lfz.exe`、
`lfz_sha256_before == after == 7088db02…fbd39`、golden manifest SHA
`780c7b23…ec6f2`、V1 遗留 SHA `e7c2cd40…8194`。`app/t30_orders` 的
`main.lfz`/oracle/断言未改（目录名 `Temp/T30-orders-candidate-02` 是 T30 历史标签，
与 V2 候选无关，可用 `--work` 覆盖）。