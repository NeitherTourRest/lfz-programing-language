# language-architect — 工作日志
> 只追加，最新条目在最上方。

## [2026-09-27 22:50] T11-③ 语言侧：v1.1 七项补强 ADR + `docs/spec/` 规范文本（先 ADR 后改规范；只改 `docs/spec/**` + DECISIONS.md）
- 来源: team-lead 下达「T11-③ 语言侧：为 v1.1 的 7 项补强写 ADR + 落 `docs/spec/` 规范文本」（完整启动；用户已授权本迭代）。依据 `FEATURE-AUDIT.md` §6.1（IN 7 项）/ §5（6 焦点裁定）/ §7（冻结约束兼容性）。**本轮只改 `docs/spec/**` + `DECISIONS.md`**，不碰 `src/**`/`tests/**`/`docs/guide/**`/`.opencode/skills/**`/`REQUIREMENTS.md`/看板；未 commit/tag/push。
- 完成:
  - **先追加 1 条综合 ADR**（DECISIONS.md 末条，标题 `[2026-09-27 22:50]`），逐项给出「精确签名 / data-last / 返回 / 错误类与精确消息 / 边界 / 复杂度 / 文法改动 / 落点」+ **兼容性核对表**（A1–A7 / §4.5 确定性 / M6 / §2.3 / 12 类错误类）+ **影响面** + **是否需用户追认**。
  - **7 项裁定要点**：① `string` 取下标 → `TypeError`（固化既有 impl 行为，消息 `运算符 '[]' 不支持 string 与 array / struct`，读写同源；正解 `split("",s)` O(n)）；② `range(lo,hi)` 半开、`hi<=lo→[]`、1/2 参重载、**3 参 OUT**；③ 字符串方法族 `indexOf`/`endsWith`/`padEnd`/`padStart`/`substring`（data-last、返回新值；`indexOf` **最坏 O(n·m) 须标注**；`substring` 与 `slice` 同夹取口径；`pad*` 空 fill→`ValueError: 填充串不能为空`）；④ 文件 IO `readFile`/`writeFile`/`appendFile`（UTF-8、相对 CWD、不沙箱；`IOError` 三条新消息；与 `input()` 同属外部 IO；**不得隐式转换**）；⑤ `ord`/`chr`（O(1)；非 string/int→`TypeError`，长度/码点→`ValueError`）；⑥ math `sin`/`cos`/`log`/`exp`（O(1)、int→float 加宽；**`log(0)`→`-Inf`、`log(负)`→`NaN`**，IEEE 非报错）；⑦ `contains(v,xs)`（O(n) 线性、仅 array、struct 用 `has`、用 `==` 含环安全）。
  - **规范落点（逐处）**：`semantics.md` §4.2（`[]` 补钉一条）、§4.5.6（NaN/Inf 产地扩 log/exp/sin/cos）、§4.5.7（加宽清单扩 4 math）、§8.1（`TypeError`/`ValueError`/`IOError` 三触发行 + `ValueError` 细分表 3 行）；`interface-contract.md` §8.1（`ValueError`/`IOError` 消息）、§10.7（`range` 拆两行 + 字符串 5 行 + math 4 行 + `ord`/`chr` 2 行 + `contains` 1 行 + **新增「文件 IO」段** + 更新 math 注/加宽清单 + **新增「v1.1 补钉内置的边界与复杂度」段**）、§10.8（`ValueMsg` 3 变体）。
  - **无文法改动**：`docs/spec/syntax.md` **零改动**（7 项均为内置表 / 运算符语义，无新记号、无新优先级层）；`range(lo,hi)` 复用既有调用语法。**不新增错误类**（仍 12 类 + 基类）。**新增 15 内置**（54→69）。
- 产出: `.opencode/team/DECISIONS.md`（+1 ADR，`+113/-0`）；`docs/spec/interface-contract.md`（`+48/-6`，37050→45098 B）；`docs/spec/semantics.md`（`+10/-6`，37929→41143 B）；`docs/spec/syntax.md`（**0 改动**，70043 B）。三文件 UTF-8 无 BOM、中文完好（`read` 复核）。
- 证据: 一手实跑 `dist/lfz.exe`（`Temp/probe_*.lfz`，已清理）：`s[0]`/`s["k"]` → `TypeError: 运算符 '[]' 不支持 string 与 array / struct`（exit 2）；`range(1,4)` → `函数 range 期待 1 个参数，得到 2`（exit 2）；`ord("a")` → `NameError: 未定义的名字 'ord'`（exit 2，证 v1 无此内置）。`git diff --numstat`（我 3 文件）见上；`git diff --stat -- docs/spec/syntax.md` **为空**（证零文法改动）。逐处「原文 → 新文」见本轮结构化汇报。
- 决策: ADR「v1.1 语言补强（T11-③）：7 项先 ADR 后改规范」（含 7 项总表 + 兼容性核对表 + 影响面 + 追认表）。
- 下一步: team-lead 转 **core-dev**（`builtins.rs` 注册 15 内置 + `range` 2 参分支；`error.rs` 加 `ValueMsg` 三变体）、**runtime-dev**（15 内置语义实现；`push`+`join` O(n) 惯用法为可选优化）、**test-engineer**（15 内置黑盒正/负例 + `coverage-matrix.md` 加行；文件 IO 夹具用 `Temp/`）、**docs-writer / ai-dx-engineer**（guide/skill 同步 54→69 + 新消息 + D1–D7）；**verifier** 复验；**REQUIREMENTS.md R-401 spec 字节数再次陈旧** → requirements-analyst 刷新。
- 阻塞: 无。**需用户追认**：仅 **#4 文件 IO**（新外部副作用面，建议明确追认）；#2（`range(lo,hi)` 使旧报错输入变合法）与 #6（`log(0)`→`-Inf` 语义口径）为提示项。

## [2026-09-27 22:15] 第 4 类残余裁定：`AST_DEPTH_LIMIT = 10000`（AST 深度上限，`SyntaxError`）+ 与解析嵌套「口径分离」（R-S3；v1.1 补钉，先 ADR 后改 spec）
- 来源: team-lead 下达「裁定第 4 类残余崩溃（深左偏 AST / 表达式递归深度）」——即本架构师 `[21:40]` ADR「关联发现（另立，未裁定）」所标注、core-dev `[22:10]` 以数据上报的残余项（用户已批准"全修"）。本轮**只改 `docs/spec/**` + `DECISIONS.md`**，不碰 `src/**`/`tests/**`。
- 完成:
  - **一手实测（本机 `target\debug\lfz.exe`，256 MiB 大栈线程，阈值二分）**：`1+1+…` **T=91650 正常 / T=91700 崩**（exit `-1073741571`，`print` 未执行 ⇒ **崩在求值递归**）；帧大小——解析嵌套 ≈**18.3 KiB/层**、AST 求值递归 ≈**2.93 KiB/层**（`256 MiB÷91675`）、AST 析构 ≈**0.27 KiB/层**（未执行分支：80 万项正常 / 160 万项崩）、函数调用帧 ≈**14.2 KiB/帧**（组合反推：9999 层递归 + 42000 项深表达式正常 / 45000 项崩）。
  - **候选逐一论证**：(a) 表达式递归计入运行期 `RecursionError` → **否决**（语义错位、不覆盖析构、热路径侵入大、静态→动态退化）；(b) 解析期 AST 深度上限 → **采纳（主）**（静态确定、一处同时护求值+析构、复用 `SyntaxError`、零求值器改动）；(c) AST 迭代析构 → **列为可选加固**（(b) 已使析构 ≈2.7 MiB/95× 余量 ⇒ YAGNI，仅放宽上限时才用）；(d) 组合 → **=(b)（+(c) 可选）**，非 (a)+(b)+(c)。
  - **裁定**：① 新增 **`AST_DEPTH_LIMIT = 10000`**（独立常量；与运行期同值但**度量不同**：AST 节点深度 vs 调用帧深度）；② 度量 = AST 节点深度（`depth(n)=1+直接语法子节点深度最大值`；**括号分组透明**；**左结合链深度=链长**）；③ 错误类**复用 `SyntaxError`**，新增 `SyntaxMsg::ExprTooDeep`（18→19），逐字符消息 **`表达式嵌套过深（超过 10000 层）`**；④ **无 `Traceback` 头**；⑤ `span` = 首次超限节点首字符；⑥ **口径分离**：`PARSE_DEPTH_LIMIT` **不**改为"AST 深度"，两度量正交（`(((1)))` 前者大；`1+1+…` 后者大）⇒ **分别设限**。
  - **量化论证**：解析 1000×18.3 KiB ≈17.9 MiB（≥14×）；求值 10000×2.93 KiB ≈28.6 MiB（**≈9×**）；析构 10000×0.27 KiB ≈2.7 MiB（≈95×）；**组合最坏** 10000×14.2 + 10000×2.93 KiB ≈**167 MiB ≤256 MiB（≈1.5×）**。**结论：纯深链余量 ≈9×、组合最坏不溢出。**
  - **订正**：21:40 ADR 中"函数递归帧 ≈26 KiB / 10000 层需 256 MiB"为粗估；实测函数帧 ≈**14.2 KiB**。
  - **纪律**：先追加 ADR（DECISIONS.md 末条），后改 spec；spec v1 冻结不变（v1.1 补钉）；未改 `src/**`/`tests/**`/`REQUIREMENTS.md`/`TEAM_BOARD.md`/`PROJECT_STATE.md`；未 commit/tag/push。
- 产出: `.opencode/team/DECISIONS.md`（+1 ADR，标题 `[2026-09-27 22:15]`）；`docs/spec/syntax.md`（**新增 §3.9** + 内容映射，`+42/-2` 本 scope 累计）、`docs/spec/semantics.md`（§4.5.5 一条 + §8.1 触发列/细分表/注，`+17/-3`）、`docs/spec/interface-contract.md`（§10.8 `ExprTooDeep` + §10.9 **R-S3** + 量化扩充 + 残余段改"已收口"，`+25/-5`）。
- 证据: 本轮后 spec 字节数 `syntax 70043 / semantics 37929 / interface 37050`；`git diff --numstat -- docs/spec` = `42/2`、`17/3`、`25/5`（含 21:40 批次，未 commit）；`git diff --numstat -- DECISIONS.md` = `234/0`；`git diff --stat` 全量见本轮汇报（`src/**`/`tests/**` 的改动均为他人在途，非本架构师）。
- 决策: ADR「第 4 类残余裁定：`AST_DEPTH_LIMIT = 10000`（AST 深度上限，`SyntaxError`，不新增错误类）+ 与解析嵌套「口径分离」（R-S3）」（含候选论证、量化、影响面、订正）。
- 下一步: team-lead 转 **core-dev**（`parser.rs` 加 `AST_DEPTH_LIMIT` + 解析期非递归深度检查；`error.rs` 加 `SyntaxMsg::ExprTooDeep`）；**test-engineer**（可选补 `1+1+…`×10001 负例 + coverage-matrix 行）；**docs-writer / ai-dx-engineer**（guide/skill 补新消息）。
- 阻塞: 无

## [2026-09-27 21:40] 解析嵌套深度上限裁定（`PARSE_DEPTH_LIMIT = 1000` + 栈契约；v1.1 补钉，先 ADR 后改 spec）
- 来源: team-lead 下达「裁定『解析深度上限』并写进规范」（用户已批准"全修"；本轮只改 `docs/spec/**` + `DECISIONS.md`，不碰 `src/**`）；输入 = runtime-dev panic 硬化排查新发现的第 3 类崩溃（深嵌套源码 → main 线程栈溢出）。
- 完成:
  - **一手复现 + 量化**（本机 `target\debug\lfz.exe` / `release\lfz.exe`，读 PE 头 + 阈值二分）：主线程栈 `SizeOfStackReserve = 1 MiB`（debug/release 同）；**真实最小触发远低于此前记录的 2e5**——debug 首个崩溃层数：struct `{"a":` **56**、插值 `"${` 58、数组 `[` 60、lambda `fn(){` 61、分组 `(` **62**、`if(true){` 178、一元 `-` 521；release `(` **228**、struct 200。退出码恒 `-1073741571`。每层最坏 ≈ **18.3 KiB**（debug）/ **5.1 KiB**（release）。
  - **裁定**：① `PARSE_DEPTH_LIMIT = 1000`（**独立**于运行期 10000；度量为"解析嵌套深度"，左结合链不计层）；② 错误类**复用 `SyntaxError`**（加载/解析期），新增 `SyntaxMsg::NestingTooDeep`（17→18），逐字符消息 **`嵌套深度超限（超过 1000 层）`**；③ **无 `Traceback` 头**（属既有「2 类不带」）；④ `span` = 第 1001 层开启记号首字符；⑤ **栈契约**：解析须在 **≥64 MiB** 栈线程（推荐复用 256 MiB `EVAL_STACK_SIZE`）。**不新增第 13 类**。
  - **量化论证**：`1000 × 20 KiB(保守) = 19.5 MiB` ⇒ 64 MiB 栈 ≥3.2×、256 MiB 栈 ≥13× 余量（debug 最坏）；release 余量更大。若改用 10000 则需 ~732 MiB 栈（4× 余量）→ 不经济，故弃"与运行期同值"。
  - **关联新发现**：**左结合链**（`1+1+…`）由迭代解析（不受本上限约束）但产出深左偏 AST，其**递归 `Drop`** 在 1 MiB 主线程约 **5000 项**即溢出（实测 N=4000 打印后 exit 0；N=5000 **打印后**崩溃）→ 已记为**关联独立问题**，建议单列裁定（不属本轮范围）。
  - **纪律**：先追加 ADR（DECISIONS.md 末条），后改 `docs/spec/`；spec v1 冻结不变（v1.1 补钉）；未改 `src/**`、`tests/**`、`app/**`、`docs/guide/**`、`.opencode/skills/**`、`REQUIREMENTS.md`；未 commit/tag/push。
- 产出: `.opencode/team/DECISIONS.md`（+1 ADR，标题 `[2026-09-27 21:40]`）；`docs/spec/syntax.md`（**+§3.8**，20+/1-）、`docs/spec/semantics.md`（§8.1 触发列 + 细分表 + 注，4+/1-）、`docs/spec/interface-contract.md`（§10.8 新变体 + **新 §10.9**，15+/1-）。
- 证据: 本轮 `docs/spec` 三文件与"本轮前快照"的 `git diff --no-index --stat` = **20 / 4 / 15 insertions**；逐处「原文 → 新文」见本轮结构化汇报；阈值实测表来自 `C:\Users\19170\AppData\Local\Temp\opencode\lfz-parsedepth\` 临时夹具。
- 决策: ADR「解析嵌套深度上限裁定：`PARSE_DEPTH_LIMIT = 1000`（`SyntaxError`，不新增错误类）+ 解析栈契约」（含量化论证、影响面、关联发现）。
- 下一步: team-lead 转 **core-dev**（`parser.rs` 深度计数器 + `error.rs` 新变体 + `load→lex→parse` 移入 ≥64 MiB 线程）、**test-engineer**（`(`×1001 负例 / `(`×1000 正例）、**verifier**（复现 exit 2 非 `-1073741571`）、**docs-writer / ai-dx-engineer**（guide/skill 补 `嵌套深度超限`）。**左结合链 Drop** 建议另派裁定。
- 阻塞: 无

## [2026-09-27 21:10] 4 项规范侧审计事项收尾（range/repeat 容量溢出 + §9.2 样例 + obs-B-01/02；先 ADR 后改 spec）
- 来源: team-lead 下达「按『先 ADR、后改 `docs/spec/`』处理审计暴露的 **4 项规范侧事项**（用户已批准全修）；**本轮只改 `docs/spec/**` + `.opencode/team/DECISIONS.md`，绝对不碰 `src/**`**」（完整启动；输入 = conformance-A/B/C 三报告的缺陷单与观察节）
- 完成:
  - **① `range` 超大 n 裁定（bug-20260927-04）**：规范原静默、实现 panic（exit 101）。裁定 **统一为 `OverflowError`**，新增第二条逐字符消息 **`容量溢出：所需容量超出可分配上限`**；`range` 行补「构造结果所需容量超出运行时可分配上限 → `OverflowError`；**任何 `n` 均不得 panic**」。
  - **② `repeat` 溢出文案（bug-20260927-03）**：原措辞「溢出 → `OverflowError`」判为**不够精确**（未定义判据与消息）→ 补齐为「结果所需容量（`n * len(s)` 字节）超出可分配上限 → `OverflowError`（`容量溢出：所需容量超出可分配上限`）；**任何 `n`/`s` 均不得 panic**」。**未改实现**（由 runtime-dev 修）。
  - **③ `syntax.md` §9.2 样例 B（BUG-A-01）**：期望输出由 `the/quick/fox` **订正为 `the/fox/quick`**（`fox`=0x66 < `quick`=0x71，`sortBy` 稳定 + `keys` 字节序 ⇒ `fox` 先）+ 新增「tie 处理（v1.1 补钉）」注。**解释器输出本就是对的**；不改实现、不改测试。
  - **④ obs-B-02（float 显示）**：裁定 **「最短往返」优先**，「整值 `.0`」**限定点形式**；`1e-4 ≤ |x| < 1e16` 定点（整值补 `.0`），`|x| ≥ 1e16` 或 `0 < |x| < 1e-4` 指数（不补 `.0`）；阈值与 Python `repr` / Rust `{:?}` 一致。§3.7 `float` 行改写 + 新增「float 显示细则」注。**实现零变更**。
  - **④ obs-B-01（零帧运行期错误）**：裁定 **`Traceback` 头当且仅当帧栈非空**；零帧情形无头、无 `span` 时**仅输出末行**（如 `IOError: 无法读取：nope.lfz`），`--json` 的 `traceback` 为 `[]`。§8.2 新增「零帧情形」子条；IC §8.1「运行期 10 类带 Traceback 头」加零帧例外。**实现零变更**（规范追上事实）。
  - **纪律**：先追加 **4 条 ADR**（DECISIONS.md L754/777/787/800），后改 `docs/spec/`；未新增错误类（仍 12 类 + 基类）、未引入 `E-xxx`；未写/未改任何代码、测试、guide、skill、REQUIREMENTS；未 commit/tag/push。
- 产出: `.opencode/team/DECISIONS.md`（750→**812** 行，追加 4 条 ADR）；`docs/spec/interface-contract.md`（311→**312**，+4 处）、`docs/spec/semantics.md`（415→**422**，+4 处）、`docs/spec/syntax.md`（920→**922**，§9.2 一段）；三文件 UTF-8 无 BOM。
- 证据（`git diff --stat` 本轮 4 文件）: `docs/spec/interface-contract.md | 9 +-`、`docs/spec/semantics.md | 11 +-`、`docs/spec/syntax.md | 4 +-`、`.opencode/team/DECISIONS.md | 62 ++`；逐处 `原文 → 新文` 见本轮结构化汇报与 §关键片段；`git status --porcelain` 确认 **`src/**`、`tests/**`、`app/**`、`docs/guide/**`、`.opencode/skills/**`、`REQUIREMENTS.md` 零改动**。
- 决策: 4 条 ADR（标题行见上）；均「是否需用户追认 = 否（用户已批准全修），请知悉」。
- 下一步: team-lead 转 **runtime-dev**（`b_range`/`b_repeat` 容量预检 + `error.rs` 加 `OverflowMsg::Capacity`）+ **test-engineer**（可选补负例）+ **docs-writer / ai-dx-engineer**（`docs/guide/errors.md` L23/L29/L102 与 README L128 同步）+ **verifier**（复验 exit 2 而非 101；文件不存在路径断言"无 Traceback 头"）；影响面分析见本轮汇报（供 team-lead 决策是否触及 REQUIREMENTS R-401 文档字节数 / coverage-matrix）。
- 阻塞: 无

## [2026-09-27] LFZ 特性缺口审计 + v1.1 候选新增特性提案（审计与提案，不改 `docs/spec/`）
- 来源: team-lead 下达「LFZ 语言特性缺口审计 + 候选新增特性提案」任务（完整启动）。判据（用户给定，须同时满足）：① 便于 agent 书写（为"编程 Agent"服务）；② 性能（不得引入隐藏 O(n²)）。触发 = `lfz-programming` skill 盲测 **2/8 通过**（8 个零上下文 agent 只读 skill 写复杂程序）
- 完成:
  - **读完 4 类输入**：`BRAINSTORM.md`（Tier1–3 候选池）、`DECISIONS.md`（D-007 范围/11 项延后、D-011、D-016 冻结纪律）、`docs/spec/{syntax,semantics,interface-contract}.md`（910/415/311 行）、盲测现场（`hashmap_chain`/`json_mini`/`expr_eval` 三失败程序 + `knapsack_dp.report.md` 逐条缺口清单 + `maze_bfs.report.md` + 测试者探针 `t2_sindex`/`t7_short`）；并**只读**核对 `SKILL.md`（554 行）。
  - **解释器探针（一手证据，只读运行 `lfz.exe`，探针文件在临时目录、不入库）**：`s[0]`→`TypeError 运算符 '[]' 不支持 string 与 array / struct`（exit 2）；`range(1,4)`→`TypeError 函数 range 期待 1 个参数`；循环内 `let` 每轮新绑定（0/2/4, exit0）；`<` 左对齐可用（`[ab   ]`）；`:>w` 动态宽度→`ValueError 格式说明符非法`；`&&` 短路成立；`ord`→`NameError`；链式下标赋值/`else if`/零参 `print()` 均可用。
  - **交付审计报告**（§0–§8）：现状盘点（类型/字面量/绑定/运算符/语句/作用域/内置 54/错误模型/5 特色/未提供项）；**12 张候选卡片**（C1–C12，每张 5 段：现状 / agent 易用性·引盲测 / 性能·标注隐藏 O(n²) / 成本风险·A1–A7·445 单测·85 黑盒 / 建议 IN-OUT+P0-P2）；**18 项明确 OUT**（O1–O18，含理由）；**6 个焦点问题裁定**（a 字符串下标 / b range 签名 / c 循环 let / d 格式 `<`+动态宽度 / e `len(string)` / f Unicode折叠·math·hint）；**v1.1 建议纳入 7 项特性表** + **P0 文档修订 7 条（D1–D7）**；**兼容性核对**（A1–A7/§4.5/M6/§2.3 全兼容） + **3 条既有隐藏 O(n²) 发现**。
  - **核心结论**：盲测 2/8 的根因**主要在文档（skill）而非语言**——7 条暴露项中 5 条纯属 skill 缺口，故 **P0 全落文档侧、语言侧最高只到 P1**。语言侧建议：OUT `s[i]`（UTF-8 `Rc<String>` 下标必 O(n) → 循环 O(n²)；保留 `split("",s)` O(n) 惯用法）；IN `range(lo,hi)` / 字符串方法族(`indexOf`/`endsWith`/`padEnd`/`padStart`/`substring`) / 文件 IO / `ord`·`chr` / `sin`·`cos`·`log`·`exp` / `contains`，并补钉「字符串取下标→TypeError」。明确 OUT：`try`/`catch`、标签 `break`、`match`、生成器、`..` 区间、`in` 运算符、Unicode 折叠、hint、动态宽度、模块/类/类型注解等。
  - **纪律**：**未改 `docs/spec/`、`src/**`、`docs/guide/**`、`.opencode/skills/**`、`tests/**`；未 commit/tag/push；未写 ADR**（按任务书，ADR 与 spec 改动待**用户拍板后**再做）。
- 产出: `.opencode/team/FEATURE-AUDIT.md`（新建，UTF-8 无 BOM，bytes=39238 / 260 行）
- 证据: `git status --short` 仅 `?? .opencode/team/FEATURE-AUDIT.md`（新增）；`examples/life.lfz`、`examples/test.lfz` 为既有未跟踪文件（非本轮产生）；7 个探针程序实测输出见 FEATURE-AUDIT §1.2
- 决策: 本任务为**审计与提案**，无 ADR（待用户拍板）
- 下一步: 结构化汇报 team-lead → 用户拍板 v1.1 范围；确认后由 language-architect **先 ADR、后改 `docs/spec/`**（§4.2 下标补钉 / §10.7 内置表 / §4.5.7 math 加宽 / §8.1 文件 IO 口径）；D1–D7 文档修订可**解耦先行**交 ai-dx-engineer / docs-writer
- 阻塞: 无

## [2026-09-24 05:10] 规范侧收尾：spec-20260924-01（§9.4 样例自相矛盾）+ bug-20260924-07 / A9（语句首 `{`）裁定
- 来源: team-lead 下达「两项规范侧收尾（不改 `src/**`）：修 §9.4 样例自相矛盾；就 A9 / bug-07 给出可直接落地的裁定；先 ADR 后改 spec」（轻量启动）
- 完成:
  - **spec-20260924-01（§9.4 样例）**：`fn inc() { n += 1; n }`（单 `;` 违反 §2.3/§3.2/A11）→ **改换行为多行块体**（`n += 1` / `n`），语义与预期输出**逐字符不变**（`1 2 3`）；加「语句分隔注（v1 补钉）」。同步核查：§9.1/§9.2/§9.3 无语句分隔 `;`；§9.4 `r.self`→`r.me` 已落地（第 810 行 `r.me = r`，输出 `{me: <cycle>}`）。→ §9 全样例自洽。
  - **bug-20260924-07 / A9**：裁定 **A9 成立、不允许裸块语句**——语句位 `{ … }` ≡ `expr_stmt`→`struct_lit`（匿名）；`{ "k": 1 }` / `{ }` 合法，`{ let x = 1 }` / `{ ;; }` → `SyntaxError`；`;;` 在真块体内仍合法。**parser 的「裸块内联」简化是缺陷，须修**。依据：§3.3 规则 2 末句 / §5-A9 / EBNF `statement` 无 `block_stmt` 产生式。
  - **纪律**：先追加 ADR（2 条），后改 `docs/spec/`；三件套头部「冻结于 2026-09-23」不变；未写生产代码、未改他人交付物、未 commit/tag/push；不新增错误类、不引入 `E-xxx`。
- 产出: `.opencode/team/DECISIONS.md`（543→**602** 行，追加 2 条 ADR，标题行 L547/L566）；`docs/spec/syntax.md`（913→**920**）、`docs/spec/interface-contract.md`（311→**311**，单行扩写）、`docs/spec/semantics.md`（415，未改）
- 证据: 字节级 `syntax.md` bytes=62389 LF=920 CR=0 BOM=False last=LF(10)；`interface-contract.md` bytes=30592 LF=311 CR=0；`semantics.md` bytes=33931 LF=415 CR=0；错误类计数 `12 类 + 基类`/`运行期 10 类` 不变；`n += 1;` 清零、`r.self` 仅存 §2.6 反例；新增串 `语句分隔注`/`无 block_stmt` 命中
- 决策: ADR「spec-20260924-01 §9.4 样例自相矛盾修正（单 `;` → 换行）」+「bug-20260924-07 裁定：语句首 `{` 按 A9 作匿名 struct 字面量（parser 简化须修正）」
- 待执行代码变更（本轮未写代码）: `src/parser.rs`（core-dev：删 `parse_stmt_seq` LBrace 内联分支 + 改头注释/文档注 + 有意识更新 3 测 `block_statement_inlines_contents`/`no_brace_literal_statement_start_is_block`/`dump_inside_block_is_legal`）
- 下一步: 通知 team-lead 转 core-dev；test-engineer/verifier `spec_9_4_refs.lfz` 恢复正向夹具（期望 5 行）、`bug07_stmt_brace.lfz` 修复后应 EXIT=0；docs/ai-dx 同步「无裸块语句」与换行版 §9.4；verifier 更新 P3-verification §5/§7
- 阻塞: 无

## [2026-09-24 00:30] P3.11 验收 3 处规范裁定（let 重绑定 / .self / traceback 截断；v1 补钉）
- 来源: team-lead 下达「就 `docs/reports/P3-verification.md` 的 3 处规范裁定（bug-20260924-06 / -08 / -09）逐条裁定；先 ADR 后改 spec；不写生产代码」（轻量启动）
- 完成:
  - **裁定 1（bug-06 `let` 重绑定）**：归 **`TypeError`**（运行期），**新增 `TypeMsg::ImmutableRebind { name }`**，消息 `不能重新赋值 let 变量 '{name}'；let 只锁重绑定，不锁内容`；**不新增错误类**（复用现有类 + 子消息，对标 JS `const` 重赋值先例）。**边界钉死**：仅显式 `let` 绑定不可重绑；`var`/形参/`for` 变量/`fn` 名/`struct` 名均可变（与现有实现一致）；`a[i]=`/`s.k=` 不受限。
  - **裁定 2（bug-08 `.self`）**：**改样例**（`r.self`→`r.me`、输出 `{self:<cycle>}`→`{me:<cycle>}`），**不允许 `.self`**（parser 现行为正确，**无代码变更**）；§2.6 补「关键字不可作裸字段名」规范条目（需要保留字作键用 `s["self"]`）。
  - **裁定 3（bug-09 traceback）**：**序列化保持完整、显示层折叠**——`T>40` → 首 10 帧 + `  ... 省略 {T−40} 帧 ...` + 尾 30 帧；常量 `TRACEBACK_HEAD=10`/`TRACEBACK_TAIL=30`；`--json` 数组**不折叠**；落点 CLI `render_error`（tooling-dev），**无需 core/runtime 改动**。
  - **纪律**：先追加 ADR，后改 `docs/spec/`；三件套头部「冻结于 2026-09-23」不变；未写生产代码、未改他人交付物、未 commit/tag/push。
- 产出: `.opencode/team/DECISIONS.md`（479→**543** 行，追加 ADR，标题行 L483）；`docs/spec/syntax.md`（911→**913**）、`semantics.md`（404→**415**）、`interface-contract.md`（309→**311**）
- 证据: 字节级 bytes=61290/33931/30190、LF=913/415/311、CR=**0**、末字节=LF(10)；错误类计数 `12 类 + 基类` / `运行期 10 类` 不变；`E-xxx` 仅 §13 附录（14 处命中行，未新增）；新增串 `ImmutableRebind`/`不能重新赋值 let 变量`/`TRACEBACK_HEAD`/`... 省略`/`r.me`/`{me: <cycle>}` 命中、`r.self` 清零
- 决策: ADR「P3.11 验收 3 处规范裁定（let 重绑定 / .self / traceback 截断）」（逐条裁定 + 待执行代码变更清单 + 下游影响）
- 待执行代码变更（本轮未写代码）: `src/error.rs`（core-dev）；`src/evaluator.rs`（runtime-dev）；`src/cli.rs`（tooling-dev）
- 下一步: 通知 team-lead 转派；test-engineer 写负例/折叠快照；docs/ai-dx 同步；verifier 复验后更新 P3-verification §5
- 阻塞: 无

## [2026-09-24 01:00] 未闭合块注释（/* 至 EOF）裁定（1 处契约缺口闭合，v1 补钉）
- 来源: team-lead 下达「就 core-dev 上报的 1 处契约缺口（未闭合块注释 `/*` 至 EOF）给规范裁定」任务（轻量启动；依据 `syntax.md` §2.4/§2.5、`semantics.md` §8.1、`interface-contract.md` §10.6）
- 完成:
  - **裁定**：未闭合块注释 `/*`（至 EOF 仍无 `*/`）→ **`SyntaxError`**；**否决** core-dev 临时口径「消费至 EOF、等价空白、不报错」。**新增 `SyntaxMsg::UnterminatedBlockComment`**（无字段），消息 `块注释在此处未闭合（缺少 '*/'）`；`span` = `/*` 的 `/`。
  - **理由 4 条**：① 与 §2.8「字符串遇 EOF → SyntaxError」同源（CODE 模式同类未闭合词法区）；② LFZ「无魔法/结构化报错」红线，静默吞 EOF 掩盖漏写 `*/`；③ 最接近的 `UnterminatedString` 消息对注释**语义错误**，不可复用；④ 行业一致（C/C++/Rust/Java/Go/JS 均报错）。
  - **规范落地**：`syntax.md` §2.4（+规范性条目）+ §2.5（空白收窄为"闭合块注释"）；`semantics.md` §8.1（触发列表 + 细分表 +1 行，16→17）；`interface-contract.md` §10.6 + §10.8（变体规格）。
  - **纪律**：先追加 ADR，后改 `docs/spec/`；三件套头部「冻结于 2026-09-23」不变；不新增错误类（仍 12 类 + 基类）、不引入 `E-xxx`。
- 产出: `.opencode/team/DECISIONS.md` 追加 ADR「未闭合块注释（/* 至 EOF）裁定」（标题行 L290）；`docs/spec/syntax.md`（910→**911** 行）、`semantics.md`（403→**404** 行）、`interface-contract.md`（308→**309** 行）
- 证据: 字节级 LF=911/404/309、CR=**0**、BOM=False、末字节=LF(10)；错误类计数 `共 12 类 + 1 基类` / `运行期 10 类` 不变；`E-xxx` 仍 11 处（仅 §13）；新增串 `UnterminatedBlockComment` / `块注释在此处未闭合` / `未闭合块注释` 均命中
- 决策: ADR「未闭合块注释（/* 至 EOF）裁定」（缺口 → 裁定 → 落地 + 待执行代码变更清单 + 下游影响）
- 待执行代码变更（本轮未写代码）: `src/error.rs`（core-dev：加 `SyntaxMsg::UnterminatedBlockComment` + message + 更新「16 条」注释/测试）；`src/lexer.rs`（core-dev：未闭合块注释改报 SyntaxError，替代静默吞 EOF）
- 下一步: 通知 team-lead 转 core-dev 落地 1/2；test-engineer 可写负例断言；docs/ai-dx 补「块注释必须闭合」
- 阻塞: 无

## [2026-09-24 00:20] P3.9a 契约缺口闭合（6 项，v1 补钉）
- 来源: team-lead 下达「闭合 runtime-dev 上报的 6 处契约缺口」任务（先读 DECISIONS 末条 ADR + `semantics.md` §8.1 + `interface-contract.md` §8.1/§10.7）
- 完成:
  - **逐项裁定**（最小改动优先；6 项中 4 项零代码变更）：
    1. `min`/`max`/`minBy`/`maxBy` 空 → `ValueError`：**新增 `ValueMsg::EmptyExtremum { func }`**，消息 `空数组没有极值（{func}）`（现有 `Convert`/`BadFormatSpec` 两模板不适用）。
    2. `randInt(lo,hi)` 且 `lo >= hi` → `ValueError`：**新增 `ValueMsg::BadRange { lo, hi }`**，消息 `区间非法：{lo} >= {hi}`。
    3. `pop([])` → `IndexError`：**复用现有 `Index{idx,len}`、不新增变体**，钉死 `idx = -1`、`len = 0`（消息 `下标 -1 越界（长度 0）`），并补通用 idx/len 取值规则。
    4. `floor`/`ceil`/`round` 的 `NaN`/`±Inf`/超界：**复用 `int(float)` 口径**（`NaN`→`ValueError`、`±Inf`/取整后超 i64→`OverflowError`），写成 §4.5.7 规范（新增一条）。
    5. `del(k,s)` 对方法字段：裁定 **`del` 属数据面、仅作用于数据字段**（与 `keys`/`has`/`len` 同集合），方法字段键 → `FieldError`（不变量 `del(k,s) 成功 ⟺ has(k,s)==true`）；**runtime-dev 需改 `del` 判定**（`raw_fields`「存在即删」→ 数据字段集合）。
    6. `insert` 负索引：裁定 **不支持负索引**，合法域 `i ∈ [0, len]`，`i < 0` 或 `i > len` → `Index{idx:i,len}`；与 `removeAt`/`swap`（支持负索引）显式区分。
  - **纪律**：先追加 ADR，后改 `docs/spec/`；三件套头部「冻结于 2026-09-23」不变，改动均为**补充钉死**；不新增错误类（仍 12 类 + 基类）、不引入 `E-xxx`。
  - 只改 `semantics.md`（§4.5.7 / §4.5.9 / §8.1）与 `interface-contract.md`（§8.1 / §10.7 / §10.8）；`syntax.md` **无需改动**。
- 产出: `.opencode/team/DECISIONS.md` 追加 ADR「P3.9a 契约缺口闭合（6 项）」；`docs/spec/semantics.md`（382→**403 行**）、`docs/spec/interface-contract.md`（298→**308 行**）、`docs/spec/syntax.md` 不变（910 行）。三者 UTF-8 无 BOM。
- 证据: 行数 910/403/308、BOM=False；错误类计数 `共 12 类` 与 `运行期…10 类` 保持；`E-xxx` 仅存于既有 §13 附录（11 处，未新增）；新增串 `EmptyExtremum`/`BadRange`/`空数组没有极值`/`区间非法`/`不支持负索引` 均命中；ADR 标题行位于 `DECISIONS.md` L223。
- 决策: ADR「P3.9a 契约缺口闭合（6 项）」（逐项裁定 + 待执行代码变更清单 + 下游影响）
- 待执行代码变更（本轮未写代码）: `src/error.rs` 加 2 变体（`EmptyExtremum`/`BadRange`）；`src/builtins.rs` 改用新变体 + `del` 改数据面判定 + 确认 `pop`/`insert`/`floor` 口径。
- 下一步: 通知 team-lead 转 core-dev（`src/error.rs`）+ runtime-dev（`src/builtins.rs`）落地；test-engineer 可解除「暂不 snapshot 缺口 1–5」禁令。
- 阻塞: 无

## [2026-09-23 22:00] spec v1 冻结（3 处补钉闭合 + docs/spec 三件套 + ADR D-016）
- 来源: team-lead 下达「收尾定稿」任务（core-dev 可解析性 PASS；runtime-dev 可求值性 CONCERNS 仅 3 项且非架构级，要求拆分 spec 时一并闭合）
- 完成:
  - **补钉 1（§10.7 数值内置形参加宽）**：`floor`/`ceil`/`round`/`sqrt`/`pow` 的 `int` 实参按 §1 / §4.5.7「全局唯一隐式转换 `int→float`」加宽为 `float`；`abs` **同型不加宽**；二者差异一句话钉死；`log`/`exp` 等 v1 不提供故无加宽问题。同步 `abs` 行（同型）与 `int` 行（NaN/Inf 边界）。
  - **补钉 2（§8.2 计数订正）**：运行期错误旧计数（少算 1 类）订正为 **其余 10 类**；§12 的 §5 条目数 26 → **27**（A1–A27）；§8.1 计数自查一致（12 类 + 基类、`--json` 12、运行期 10）。
  - **补钉 3（NaN/Inf → `int` 极窄边界）**：§4.5.7 + §10.7 `int` 行 + §8.1 `ValueError`/`OverflowError` 行：`int(NaN)` → `ValueError`、`int(±Inf)` → `OverflowError`、有限浮点向零截断且超 i64 → `OverflowError`。
  - **拆分冻结**：`docs/spec/syntax.md`（**910 行**）/ `semantics.md`（**382 行**）/ `interface-contract.md`（**298 行**），共 **1590 行**；三文件均以「本文件是 LFZ v1 的唯一事实源（冻结于 2026-09-23）。变更须先 ADR，后改文档。」开头；保留原 DRAFT 章节编号锚点；相对链接互指（semantics ↔ syntax ↔ interface-contract）；信息只增不减。
  - **DRAFT 就地修订**：3 处补钉 + 文首「冻结前补钉」记录；§4.5.7 / §10.7 / §8.1 / §8.2 / §12 更新。
- 产出: `docs/spec/{syntax,semantics,interface-contract}.md`（UTF-8 无 BOM，首 3 字节 `23 20 4C`；行数 910/382/298）；`.opencode/team/DRAFT-LFZ-v0.5.md`（1522 行，已含 3 补钉）；`.opencode/team/DECISIONS.md` 追加 **D-016**
- 证据: 三件套关键词合计 `#42`=101、`ScopeDebug`=12、`RecursionError`=15、`int(NaN)`=2、`data-last`=6；`9 类` 在 `docs/spec`、DRAFT-v0.5、DECISIONS 中检索均为 0（仅存于历史 v0.3/v0.4 草案）
- 决策: ADR **D-016「spec v1 冻结」**（冻结范围 + 3 补钉 + 4 项保留默认 + 「先 ADR 后改文档」纪律）
- 下一步: 通知 team-lead 派发 P3（core-dev/runtime-dev 依本三件套实现）；docs/ai-dx/test/app 只读引用
- 阻塞: 无

## [2026-09-23 21:30] DRAFT-LFZ-v0.5 定稿（A1–A7 用户拍板 + B1–B13 / M1–M6 / N1–N2 全部落地）
- 来源: team-lead 下达的 v0.5 任务（v0.4 冻结门禁评审 core-dev/runtime-dev 均判 CONCERNS；用户 7 条语义拍板）
- 完成:
  - **A1–A7**：§4.5.2 引用语义；§4.5.3 按 cell 捕获；§2.3/§4.2 `/` 真除法 + `div` 向下取整 + `%` Python 取模；§4.5.10/§8.1 `check` 非致命（stderr + false + 继续）；§3.7/§4.5.9 方法不入数据面；§3.7/§4.5.9 环安全（`==` 访问对集合、display `<cycle>`）；§8.1/§10.4 新增 `RecursionError`。
  - **B1–B13**：新增 **§4.5 求值语义规范**（11 个子节：求值顺序/快照/键序/递归深度/IEEE/int↔float 精确算法/struct 平拷贝/相等显示/check/字符串不可变）；**§10.7 内置函数表**（data-last 签名 + 返回类型）；**per-scope `ScopeDebug`**（§10.5）；统一 `Span{line,col}` + `VmFrame`/`TraceFrame`（§10.2/§10.3）；`Result<T,Box<LfzError>>` + cold 构造 + `i64::MIN`（§10.8）。
  - **M1–M6/N1–N2**：§2.8（M1 INTERP 禁裸换行、M5 未列举转义、M6 `FORMAT_SPEC` token）；§7（M2 去 `[preamble]`、M3 `=> {` 恒为块）；§3.3（M3）；§4.3 规则 6（M4 `_` 不穿 λ）；§10.3（N1）；§6-B12（N2）。
  - §8.1 错误类 **12 类 + 基类**；§8.3 增示例 5（check stderr）与 `--json` 集合；§9.4 新语义演示；§12.1/§15.1/§15.2 核对；§14 收敛为仅 4 条遗留默认；文首标「**v0.5 = 定稿（待复审冻结）**」。
- 产出: `.opencode/team/DRAFT-LFZ-v0.5.md`（**1504 行**，UTF-8 无 BOM；字节级验证：首 3 字节 `23 20 4C`=`# L`、CR=0、无 BOM、代码围栏 60 行平衡）
- 决策: 追加 ADR **D-015**（DECISIONS.md）
- 下一步: team-lead 组织 core-dev/runtime-dev 对 v0.5 **复审**；通过后拆 `docs/spec/` 三件套并追加「spec v1 冻结」ADR
- 阻塞: 无

## [2026-09-23 19:05] DRAFT-LFZ-v0.4 定稿候选（用户拍板 5 条落地；`#42` 前导按扩展名）
- 来源: team-lead 下达的 v0.4 任务（用户对本轮 5 项开放问题拍板）
- 完成:
  - **拍板 1 前导按扩展名**：新增 §2.2.0 `ext(path)` 判定（按 `/` 与 `\` 取最后分量，最后一个 `.` 之后为扩展名，与 `"lfz"` 按 **ASCII 大小写不敏感**比较；空/无扩展名/`.gitignore`/`foo.lfz.bak` 一律豁免）；§2.2.2 加载器 `is_lfz` 分流 + `line_base`；**非 `.lfz` 文件即使被 `lfz run` 执行也不校验前导**；§1、§2.1、§2.3、§7、B1/B9/B10/B11/B12、§10.1、§11.1/11.2/11.5、§12 同步。
  - **拍板 2** `CosmosAnswerError` 不显示第 1 行原文 → 保持（标"已定"）；**拍板 3** 程序体可空 → 保持（标"已定"）；**拍板 5** `#42` 后必须紧跟行终止符（3 字节 `#42` → `CosmosAnswerError`）→ 保持（B2 标"已定"）。
  - **拍板 4 无 hint 行**：§8.1「hint 行策略」收紧为"**v1 明确不输出**"，可选 hint 列入 **v1.1 backlog**。
  - 文首加「**v0.4 = 定稿候选，可冻结**」标记 + **冻结前提条件**（5 条）与 `docs/spec/` 三件套拆分映射。
  - §0 新增「v0.3 → v0.4 差异摘要」（F–K 六行）；§14 由 5 项开放收敛为**仅 4 条遗留默认**（`;;` 作用域/通道、多行续行、单 `;`），并注明"新增未决项：无"。
- 产出: `.opencode/team/DRAFT-LFZ-v0.4.md`（**1131 行**，UTF-8 无 BOM；字节级验证：首 3 字节 `23 20 4C`=`# L`、无 BOM、LF=1131、CR=0）
- 决策: 追加 ADR **D-014**（**编号更正**：任务书原指定 D-013，但 D-013 已被 [2026-09-23 18:56] 的 v0.3 草案占用，依"ADR 只追加、不修改历史"顺延为 D-014，正文已注明）
- 下一步: team-lead/用户无异议 + core-dev/runtime-dev 可实现性评审通过 → 拆 `docs/spec/` 三件套并追加「spec v1 冻结」ADR
- 阻塞: 无

## [2026-09-23 18:56] DRAFT-LFZ-v0.3 修订草案（`#42` 前导 + Python 风格错误模型 + 可移植性）
- 来源: team-lead 下达的 v0.3 任务（用户三项新指令：文件前导 `#42` / Python 风格报错 / 可移植性）
- 完成:
  - **A 文件前导 `#42`**：仅文件模式要求、第一行恰好 `#42`+行终止符、无任何变体；`#` 为"文件开头专用符号"（与注释无关）；失败抛 `CosmosAnswerError`（消息固定「你忘记了宇宙的答案」、不显示编号/hint）；REPL/stdin/`-e` 豁免。给出加载器逐字节算法（先编码校验、后前导校验、跳 BOM、归一化行终止符）。
  - **B Python 风格错误模型**：11 类错误（`CosmosAnswerError`/`SyntaxError`/`NameError`/`TypeError`/`IndexError`/`FieldError`/`ZeroDivisionError`/`OverflowError`/`ValueError`/`IOError`/`AssertionError` + 基类 `.LfzError`）；中文消息模板；`File "<path>", line N[, in func]` + 源码行 + 插入符；跨函数 traceback（最外层帧在前）；**取消 E-xxx 编号**（`--json` 用类名）；输出示例 4 个（语法错 / 运行时错含栈 / CosmosAnswerError / `--json`）。
  - **C 可移植性**：行终止符 `\n/\r\n/\r` 归一化；BOM 静默跳过；UTF-8 强制（非 UTF-8 → `SyntaxError`）。
  - **新增 §6「新增规则的歧义/边界审计」B1–B12**（规则+正例+反例）：空文件 / 仅 `#42` 无换行 / 前导前空行空格 BOM / `# 42`·`#42abc`·`#43`·尾随空格 / `#` 在程序中间（字符串内合法）/ CRLF·LF·CR / 非 UTF-8 / REPL·stdin·`-e` 豁免 / CosmosAnswerError 位置 / `init/fmt/test/check` 统一查头 / 前导字节精确性。
  - EBNF 增 `program = [preamble] …`；§8 错误模型全量改写；§9 三个样例全部加 `#42` 首行；§10 Rust 影响（loader / `Span` / `CallFrame` / `LfzError` 枚举 / `DebugSym` 职责不变）；§11 下游硬性要求（**AI 指南写死 `#42` 首行 + 错误类清单**；**test-runner 契约要求测试文件带头**）；§12 与 D-007/D-011/用户指令一致性核对；§13 旧码→新类映射表（仅追溯）。
- 产出: `.opencode/team/DRAFT-LFZ-v0.3.md`（1059 行，UTF-8 无 BOM；字节级验证：前 3 字节 `23 20 4C`=`# L`、无 BOM、LF=1059、CR=0）
- 决策: 追加 ADR `D-013`（DECISIONS.md）
- 下一步: 等用户确认 §14 的 5 项开放问题 → 拆 `docs/spec/` 三件套并冻结 v1
- 阻塞: 无

## [2026-09-23] DRAFT-LFZ-v0.2 修订草案（用户新指令 + 歧义审计 + core-dev 对账）
- 来源: team-lead 下达的 REVISION 任务（用户新指令覆盖 v1 的 Q1 及相关选择）
- 完成:
  - 落地指令：块用 C 风格 `{}`；语句换行终结（无 `;` 终结符）；`;` 专用 → `;;` dump 变量；`${}` 插值保留并说明与块花括号无冲突。
  - 输出 **26 条歧义审计**（规则 + 正反例）：换行模式栈、`{` 双角色、条件位禁裸字面量、一元负号、管道换行、`;;` 词法/语义/作用域、插值 lexer 模式栈、分隔符统一等。
  - 修正 **v1 真 bug**：`|>` 优先级表和 EBNF 矛盾 → 采用 core-dev 的修正层序。
  - 对 core-dev 10 条独立审计逐条对账（同意 8 / 部分同意 1 / …），写入 §9。
  - 更新 EBNF、2 个完整样例（含 `;;` 与多行管道）、错误码（E-SYN-002/003/005/006）。
- 产出: `.opencode/team/DRAFT-LFZ-v0.2.md`（833 行，UTF-8 无 BOM；字节级验证首字节 `# L`、无 BOM、LF=833）
- 决策: 见本文件同批追加的 ADR（DECISIONS.md）
- 下一步: 等用户确认 §11 的 4 项开放问题 → 拆 `docs/spec/` 三件套并冻结 v1
- 阻塞: 无

## [2026-09-22] 角色初始化
- 来源: 团队初始化（系统构建）
- 完成: 角色定义与活文档建立
- 产出: `.opencode/agents/language-architect.md`
- 下一步: 等待 team-lead 调度

## [2026-10-24 13:35] v1.1 接口契约复杂度订正
- 来源: team-lead 小任务；按启动协议读取全局状态、看板、自己状态与角色定义。
- 完成: 先追加 ADR，再订正 ord 成功/错误路径、substring 前缀扫描、pad* 计数成本、文件 IO 的线性构建建议。无语言行为或签名变更。
- 产出: docs/spec/interface-contract.md；.opencode/team/DECISIONS.md；自身 STATUS.md。五项精确文本断言全部 PASS。
- 决策: [2026-10-24 13:32] ADR；沿用 [2026-09-27 23:40] push+join 实测订正。
- 下一步: 指南作者同步；需求作者刷新字节数。
- 阻塞: 无；无临时件、无 git 操作。

## [2026-10-25 00:55] T12 Agent 数据脚本设计冻结
- 来源：team-lead T12-01；用户授权自主确定实用/Agent友好/高效方向。
- 完成：先追加ADR，再写三spec §16；argv两上下文API、CLI-e/stdin和--边界、严格JSON两ValueMsg、字段索引效率约束。已把冻结接口及时传回team-lead供实现。
- 产出：docs/reports/T12-design.md、T12-design-checks.json；设计检查核对旧内置重名与v2九输入hash。没有运行新产品功能。
- 决策：新codec独立，不改runner JSON；int保真/重复键拒绝/深度128；struct沿A5数据面；旧manifest不覆盖。
- 下一步：runtime/tooling实现，test/verifier/perf依冻结契约独立验收。
- 阻塞：无。
## [2026-10-25 00:56] argv 一等载荷与遮蔽紧急补钉
- 来源：team-lead轻量唤醒，runtime-dev实作复核。
- 完成：核查源码确认旧内置按名派发而非一等值、词法变量可遮蔽；接受仅argv的Closure.builtin显式标记、Interp单一Rc及统一call_user派发。撤回初稿保留名假设，追加ADR，更新三spec/报告/结构检查。
- 产出：契约§16.6；报告追加同名let函数遮蔽及saved别名+局部形参遮蔽精确探针。20项结构检查PASS，不替代新功能实跑。
- 下一步：runtime依最小边界实现；指南不得泛称内置一等化；map解析JSON应使用用户fn包装。
- 阻塞：无；未动源码/测试/他人记录，无git。
## [2026-10-25 22:48] 无声明 while 空环境消除设计审核
- 来源：team-lead轻量紧急任务，numeric500k固定性能门禁未过。
- 完成：静态核查exec_block/while/for/lookup/assign/make_closure/visible_entries/Env first_slot与§4.5.3/10.5。准许仅while直接无Decl/FnDecl/StructDecl一次扫描跳过空Env，保留所有逻辑scope/声明与for迭代环境。
- 产出：追加ADR、契约§16.7、T12-design报告8类旧新差分witness清单；已先消息回裁定。
- 下一步：runtime最小实现，test/verifier独立等价性回归，perf按冻结阈值测量。
- 阻塞：无；设计许可不代表产品/性能实证，未改源码或测试，无git。
## [2026-10-27 19:29] T13内部分配边界与T14非执行check草案
- 来源：team-lead自动连续推进任务；运行时具体iterator/join方案和下一check功能定向。
- 完成：只读审查call_user/call_value/eval_args、Env fresh/cell/绑定、trace与self、HOF源快照、join借用及loader/lexer/parser/CLI来源/JSON/大栈析构路径。许可两个语义不变内部优化，不扩spec。
- 产出：T13-design.md 6017B，T14-check-design.md 9390B；前者8类差分矩阵，后者12类命令/非执行/前端验收矩阵；只追加19:26 ADR。
- 决策：T14先草案不实现、不混T13候选；建议check成功JSON带mode/check、executed/false，复用原错误字段；CLI参数错误是否另定义JSON由team-lead冻结。明确只前端，不做名称/类型/arity/IO路径分析。
- 下一步：runtime实现→verifier差分→perf实测；T13冻结后T14正式契约/实现。未声称产品/性能通过。
- 阻塞：无；未Git，未改spec/源码/测试/旧报告/他人状态/看板。

## [2026-10-27 19:35] T14非执行check三spec契约冻结
- 来源：team-lead轻量唤醒，批准草案全部边界；T13候选9cda0c6冻结，文档在计时前收口。
- 完成：追加19:33 ADR后写syntax/semantics/interface-contract §17；报告改冻结设计，删除待定措辞，check --help与CODE外--拒绝、usage文本例外及三键JSON明确。
- 产出：T14-check-design.md 9682 B；PowerShell文档结构自查12/12通过，非产品验证；三来源/选项保护/加载与AST析构/不求值/不静态分析/旧协议兼容全部交叉引用。
- 下一步：T13计时结束后tooling实现与独立验证；本角色收工静默。
- 阻塞：无；未改src/Cargo/旧报告，无Git或产品/性能测试。

## [2026-10-29 21:03] T15 attempt契约冻结
- 来源：team-lead确认最小Result方案与runtime路由建议。
- 产出：三spec §18、T15-design.md、追加ADR、STATUS。
- 决策：白名单恢复、完整trace/depth快照、保留函数ID与用户副作用、上下文特派不改Invoke ABI。
- 下一步：runtime实现及独立验收；无设计阻塞，未Git/产品测试。

## [2026-10-29] T16本地模块后继草案
- 产出：T16-design-draft.md10619B；文件存在/文档diff检查exit0。
- 重点：完整静态模块图支持check无执行；全局Env和函数来源/source定位需要实质改造，拒绝拼接源码/隐式global注入。
- 兼容：T15 Result字段不变，跨文件file定位先用于CLI；export采用上下文声明，仍需core补旧文法反例验证。
- 未改spec/源/测试或Git，未运行大任务；草案待批准，无设计执行阻塞。

## [2026-10-29] T16-A来源与定义模块身份接口冻结
- 来源：team-lead批准T16草案总体，A先行；先读state/board/自身status再核实际源码，提案经两次具体回执确认。
- 产出：三spec §19、T16-A-design.md6730B；只追加ADR再冻结接口。
- 决定：SourceMap Loaded可None；checked insert；TracedRun sidecar严格原子校验且legacy None；UserFn整数home_module/active ENTRY；旧公开错误/位置形状及T15Result不变。owner按core/runtime拆分，不新增loader或模块执行。
- 证据：文档diff --check exit0，§19唯一标题与签名/兼容/单写者边界核对通过；无源/测试/Git操作。
- 下一步：core/runtime实现，独立复验；B/C/D另冻结不混入A。
- 阻塞：无。R304仍OPEN，不宣称功能或性能已验收。

## [2026-10-29] T16-B后继静态图草案
- 来源：team-lead轻量任务，读自身STATUS及现source/AST/parser/lexer/loader接口；A契约不变。
- 完成：T16-B-design-draft.md15785B，节点字段、上下文export兼容、图类型/所有权、迭代DFS及实际候选受控上限、失败定位、check与run临时拒绝、owner和验收矩阵。
- 关键：图预算仅module admission后启用，普通旧大输入不变；root先读/parse不是内存沙箱，raw bytes需读时保留不事后metadata猜；依赖限读+1。B阶段run必须全Program先guard，不能先执行print再到import失败。
- 证据：文件长度/文档diff检查exit0。未改spec/source/A产物/看板，未构建或Git。
- 下一步：A独立通过后由team-lead批准B冻结；草案不是规范或已实现功能，R304OPEN。
- 阻塞：无草案交付阻塞。

## [2026-10-30] T16-B限读可观测优先级补钉
- 来源：team-lead轻量恢复，因额度中断先记录真实状态；A已独立过，B core唯一release --lib验证中。
- 完成：interface-contract §20.10追加，单file后总量优先只对实际已读bytes成立；总量剩余较小时不窥测未读尾部，不突破take(min+1)预算。
- 保持：全部上限/消息、A接口、legacy例外不变；C/T17仅草案不冻结。另补当前B已冻结与后继草案事实，纠正上次未写收工的陈旧状态。
- 证据：只追加规范补钉与ADR/本人记录，文档diff检查；无源码、编译、产品测试或Git操作。
- 下一步：释放slot，由team-lead继续B验收及C冻结，不等用户追加“继续”。
- 阻塞：无设计阻塞，R304仍OPEN。

## [2026-10-30] C实际B代码审查与最小接口提案
- 来源：team-lead轻量连续任务；读自身STATUS与当前modules/source/loader/parser/evaluator/value/CLI，B全release/hash及独立验收尚在进行。
- 产出：T16-C-interface-proposal.md10395B、T17-resource-error-proposal.md2163B，均提案未冻§21或新增错误类。
- 核心：新graph入口外层宿主错误Result，单Interp modules Env缓存；UserFn与StructDef默认表达式home定义上下文；fault来源在restore active前保存；attempt同步元数据但Result不加键。模板legacy caller语义不能偷偷改变。
- 风险：StructLit.type_name仅IDENT，先用let P=lib.Point再P{}；CLI首10尾30折叠必须用原frame index查source。ExecutionLimitError需单独ADR，预算不可恢复。
- 证据：两文件存在/长度及diff --check exit0；未改B源/spec、构建或Git。
- 下一步：team-lead裁决graph异常接口与可选TemplateContext后冻结C；B独立过才执行源码改造。
- 阻塞：无提案交付阻塞，R304仍OPEN。

## [2026-10-30] T16-C正式接口冻结
- 来源：实际B审查与C-interface-proposal后，team-lead批准宿主graph Result、单session/home/fault/attempt与可选模板定义context方向。
- 产出：三spec §21、T16-C-design.md11172B、先追加ADR；B独立通过后才允许源码GO。
- 精确接口：graph_on_thread入口/GraphExecutionError与host CLI协议，TemplateContext四字段/StructDef可选context/新构造helper，旧helpers None；默认值diagnostic frame有Recursion保护，Ok非Value Flow不吞，Err恢复active但保故障帧。
- 证据：文档diff --check exit0，所有精确签名/owner/错误与兼容字段检查；无源码/测试/构建/Git变更。
- 下一步：runtime/tooling按冻结契约接入并独立验收；T17新增ExecutionLimitError仍需独立ADR，不伪装现Recursion/Overflow。
- 阻塞：无设计阻塞，R304OPEN，规范不代表实现或正式发布。

## [2026-10-30 08:15] T17第13类终止错误及预算契约冻结
- 来源：team-lead启动与08:00独立ADR批准，要求审C实码后冻结。
- 完成：读T17双草案/NEXT/C evaluator-error-CLI；三spec追加§22，新T17-design.md；精确limits入口、节点计步/故障来源、attempt单调预算、module/token/deadline、CLI顺序和计时边界、owner与可实测验收。
- 决策：无节点不poll，末native后无节点可成功；CLI静态图后eval前计时，含内部host校验不另加API；Ctrl-C仍需平台ADR。
- 证据：git diff --check -- docs/spec docs/reports/T17-design.md exit0，仅换行提示。未改源码/测试/Git、不编译。
- 下一步：parent按C独立验收给源码GO；T17功能/最终性能另验，R304OPEN。
- 阻塞：无架构阻塞。

## [2026-10-30 13:10] T17 CLI等号边界最小补钉
- 来源：team-lead轻量任务，仅读本人STATUS与T17-CLI-review。
- 完成：三spec/设计补两新flag等号形式含help/version拒绝及精确消息；ADR追加，不改其它旧help行为。
- 证据：git diff --check文档通过；未源改/编译/测试/Git。
- 下一步：交tooling接入与独立验收；无阻塞，R304OPEN。

## [2026-10-30 14:10] T17 help/version拼写裁定
- 来源：team-lead轻量歧义裁定任务。
- 完成：读自身状态/§22.5/parse_command；三spec及设计明确合法拼写--help/-h、--version/-V，裸词按路径；ADR记录4oracle误用与历史保留。
- 澄清：CODE双负号旧规则、空for实际节点计步，不变更范围。
- 证据：文档diff --check通过；不源改/测试/编译/Git。
- 下一步：交root修正oracle并保留失败；无阻塞，R304OPEN。

## [2026-10-30] T18-A子进程精确提案
- 来源：team-lead安排T17后继，读NEXT/实际Invoke与limits后设计。
- 产出：T18-subprocess-design.md，exec三参/四键、禁用上下文、局部业务与全局终止、平台回收、UTF8/退出码/owner/fixture。
- 待裁决：平台原生FFI或依赖；绝对路径策略；cleanup诊断carrier。重大平台取舍已先报root，不直接冻spec。
- 证据：文档diff检查通过；一手Rust/Microsoft链接已记录。未源改/编译/Git。
- 下一步：root批准后冻结§23；R304OPEN。

## [2026-10-30] T18-A §23冻结
- 来源：root批准提案四点及cleanup载荷/HostFailure最终裁决。
- 完成：三spec及T18-A-design.md，精确10个ValueMsg、context三入口、ProcessReport边界、Windows先验/Linux禁用、CLI/diag门禁/owner/fixture。
- cleanup：result Ok但diag非空stdout空/stderr/exit2，资源result Err保JSON，绝不伪业务错误或覆盖reason。
- 证据：文档diff --check通过；未源改/编译/Git。下一步交root给GO；R304OPEN。

## [2026-10-30] T18-A混合CLI类别顺序补钉
- 来源：root批准首次类别裁决，轻量启动。
- 完成：三spec/两设计及ADR最小补钉；扫描错误优先、CODE/argv和旧行为保持。
- 证据：文档diff检查通过；不源改/编译/Git。
- 下一步：交root验收；遵用户最新T18-A后停止，不HTTP。

## [2026-10-30] T18-B HTTP提案与取消生命周期收敛
- 来源：root新授权仅HTTP本轮，完整启动。
- 完成：T18-B-design六参/headers/响应/上下文/非wire限额/TLS/错误/WinHTTP async/review closing安全边界。root已批准API和限额方向，仍等实现者review后冻。
- 证据：文档diff检查通过，引用Microsoft一手资料；无源/编译/Git。
- 下一步：合定生命周期再§24；不T19或自动化。

## [2026-10-30] T18-B §24正式冻结
- 来源：root批准API/限额/closing/迁移/双sidecar，读runtime review。
- 完成：三spec/T18-B-contract.md11024B，精确owned ABI/校验/11ValueMsg/CLI/owner；ADR追加。
- 证据：文档diff检查exit0，未源改/编译/Git。
- 下一步：root立即按§24 GO实现；仅本轮后收口，R304OPEN。

## [2026-11-03] T19逐行/JSONL提案
- 来源：root新授权仅本轮，完整启动。
- 完成：T19-contract-proposal.md三参/有界逐行/JSONL attempt/byte边界/回调早停/关闭/预算/内存oracle。root批准主体及tool RAII边界。
- 证据：文档diff检查过；未源改/编译/Git。
- 下一步：合runtime review冻结§25；不T20/自动化，R304OPEN。

## [2026-11-03] T19 §25正式冻结
- 来源：root批准reader ABI/owner/RAII，合runtime/tool review。
- 产出：三spec/T19-contract.md9931B，五ValueMsg、类型arity/bool检查序、有界reader/poll与关闭/规模门禁；ADR拒扩大平台close诊断。
- 证据：diff --check exit0，未源改/编译/Git。
- 下一步：rootGO core/runtime/tooling，仅本轮交付后收口，R304OPEN。

## [2026-11-04] T20 REPL提案
- 来源：root用户进入T20，完整启动。
- 产出：T20-design-proposal.md11162B；持久session/source/multiline/恢复/限额/CLI/formatter评估/新Agent包。主体root已批准，input及精确ABI等review。
- 证据：文档diff检查过，未源改/编译/Git。
- 下一步：合review冻§26，本轮交付收口，不automation，R304OPEN。

- 同轮tool/root补裁决：input保旧共享stdin语义/每物理行释放锁后eval、不新预读，提案追加覆盖旧建议；formatter有据暂缓。

## [2026-11-04] T20 §26冻结
- 来源：root最终stdin/typed probe/limits/ReplCapacity裁决，合tool review。
- 产出：三spec/T20-contract.md10245B，精确core probe/runtime session/CLI owner、来源恢复/限额/新Agent包门禁。
- 证据：diff检查exit0；未源改/编译/Git。
- 下一步：rootGO三owner；T20交付后收口，R304OPEN。

## [2026-11-13] T21保真空白格式化契约
- 来源：root授权先格式化器，启动读评估/loader/lexer。
- 完成：三spec §27、T21-contract、ADR。可观察列与CRLF合并风险已定规则，owner拆分与词法接口明确。
- 证据：文档diff检查通过；未改源或编译。
- 下一步：root调度core/tooling与独立验收。

## [2026-11-13] T21 fmt分派兼容补钉
- 依root裁决同步§27.1与T21-contract，原argv第二项为空或连字符开头回旧解析。
- 文档diff检查通过。交root和tooling，未改源码或编译。

## [2026-11-18 00:00] T27 findIndex 契约
- 来源：team-lead 轻量启动。
- 产出：三 spec §28、T27-contract.md 与 ADR。审阅名字遮蔽、filter 快照和 join。
- 证据：文档 diff 检查通过。委托 runtime 实现及验收。

## [2026-12-03 14:36] T30-01 记录解构与CSV权威契约定稿
- 来源: team-lead完整启动任务；已确认T30提案，不重复泛化设计。
- 完成: 读启动/三spec/任务计划/只读主区提案与实际AST/env/evaluator/builtins/parser/reader/error接口；先追加ADR再写三spec§30与T30-contract八节。
- 产出: docs/spec/{syntax,semantics,interface-contract}.md、docs/spec/T30-contract.md（214行/26561B）；本人STATUS已覆盖更新。
- 证据: git diff --check -- docs/spec .opencode/team/DECISIONS.md exit0；python -B内联检查五EBNF相等/新引用闭合/围栏成对/八节与接口锚点PASS；git diff --name-only -- src tests为空。未源码/测试写入、未cargo/commit/push。
- 决策: 四标签精确匹配、独立AST与双span、验证后原子发布新immutable槽；统一CSV四状态/BOM/CR/16MiB逻辑记录raw/字节位置/标题/配置/i64/取消/RAII与确定性JSON；新增累计溢出细分仅显式加入attempt白名单。
- 下一步: team-lead安排独立/core/runtime评审和下游同步后RED→GREEN，性能与Agent同题分别验，不挪用旧成绩、不弱化R304或旧测试。
- 阻塞: 本文档目标无；产品实现/实跑/收益尚未验证，不宣称评审冻结或产品通过。

## [2026-12-03 14:53] T30-01 第一次修正：G01/G02实施闸门
- 来源: team-lead轻量启动；完整读取独立review，聚焦G01/G02，不重写需求或扩设计。
- 完成: 只读核实from_fields全表无poll、make_closure跳过globals；先追加ADR，再修T30-contract §2/3/5/新增5.1/8及semantics/interface §30，syntax无需改动。
- 产出: 可中断owned字段批构造ABI（泛型E/host闭包、内部键复制/字段双8192计数、first-match与插入序、失败丢弃/取消不发布、旧API保留）；实际局部/继承捕获与动态globals/REPL边界及全局2/局部1程序判据。
- 证据: git diff --check -- docs/spec .opencode/team/DECISIONS.md exit0；python -B内联最终核查ABI/阈值/捕获判据/围栏/原源码基点PASS。首轮因semantics缺具体API名称锚点失败，补名后重跑通过，不是产品测试。src/tests/Cargo diff为空。
- 决策: DECISIONS追加「T30 G01/G02 首次闸门修正裁决」；范围/错误类/需求/旧测试与R304不变，无源码测试修改、无cargo/提交/委派。
- 下一步: verifier定向复审两项，通过前不得GO实现；新ABI需后续真实构造中取消/截止及丢弃验证。
- 阻塞: 独立闸门仍待复审，本文不宣称产品或复审通过。

## [2026-12-04 11:08] V2 语言身份设计提案（A 单分号调试范围 + B 跨语言缝合）
- 来源: team-lead 子任务、完整启动；分支 v2-language-identity / HEAD 2f91ce9；只写提案，不改 spec/源码/测试/需求/看板。
- 完成: 读 syntax §2.3/§5-A10–A13/§7/§9/§14、semantics §3.6/§3.7/§8.1、interface §10.5、ast/parser/evaluator/env/lexer 的 Dump 实现与旧测试、FEATURE-AUDIT 拒绝项；设计 A（成对 `;`、A1 非作用域、语句写入记账、`file.(scope).name: value`、早退不打印、REPL/stdin/-e 与错误）、B（enum/switch/kwargs 第一波 + 12 项候选对照 + 暂不做清单）、C（v2.0.0、spec §31–§33、源码/测试/文档/性能/Agent 迁移与验收）。
- 产出: `.opencode/team/agents/language-architect/V2-DESIGN-PROPOSAL.md`（683 行；8 个精确输出例子；4 条待拍板）。
- 证据: 依据逐条行号见提案附录 1；`git status --short` 显示本人仅新增该文件（另有 team-lead 侧既存修改，非本人所写）；未 cargo/未运行 LFZ/未 commit/未委派。
- 决策: 推荐 A1 非作用域（加 `;` 不改变程序）、`;;` 不兼容、switch 无匹配 ValueError、case/default 用上下文关键字、kwargs 仅用户函数；全部待用户拍板后先 ADR 再改 spec。
- 下一步: team-lead 汇总 4 条拍板项 → 用户确认 → 追加 ADR 并改写三 spec §31–§33 → 交 core/runtime 评审可实现性。
- 阻塞: 无；设计未冻结，产品/性能/Agent 收益均未验证。

## [2026-12-04 11:34] V2 五项拍板落地与 v2.0.0 规范冻结
- 来源: team-lead 轻量启动；用户拍板 A1、早退不打印、switch ValueError、三项全做、只打印数据变量；只改文档，不改 src/tests/需求/看板。
- 完成: 先追加 ADR；改写三 spec 并新增 §31–§33 与 `V2-contract.md`；把提案 A.4.2/例子/测试矩阵/A.8 改为“只打印数据变量 + 静态范围”，回填拍板结果。
- 产出: `docs/spec/syntax.md`（+§31 调试范围/§32 enum+switch/§33 命名实参；同步 §2.3/§2.6/§2.8/§3.1/§3.3/§3.4/§4.4/§5/§7/§9/§12/§14/§15）、`semantics.md`（§3.6 重写、§3.7/§4.2/§4.5.0/§4.5.1/§8.1、§31–§33）、`interface-contract.md`（§10.4–§10.7、§31–§33）、`V2-contract.md`（348 行：不变量/文法/AST/屏障追踪/输出字节/错误模板/消费者/25 项测试矩阵/迁移/验收）、`DECISIONS.md` ADR、提案（694 行）。
- 证据: `git diff --stat -- docs/spec .opencode/team/DECISIONS.md` = 4 文件 623+/112−；`git diff --check` exit 0；自写 UTF-8/行尾检查 BAD=0；章节锚点 §31–§33 与 V2 §1–§12 均存在。
- 决策: A1 非作用域（加 `;` 不改变程序）；只记数据变量、静态范围（屏障）；标签=绑定所在作用域（捕获取 home）；`<file>.(<scope>).<name>: <value>`；早退/错误不打印；`;` 体值=块值；switch 无匹配 ValueError；enum string-backed/不可变；kwargs 仅用户函数+修插值 `:`；v2.0.0 破坏性、无兼容开关。
- 下一步: core/runtime 只读评审可实现性（Env.label/捕获 home、屏障弹帧、binds_locals 递归、EnumNs 触点、switch 标签求值成本、插值词法回归），通过后切片实现；test-engineer 先做迁移映射与 T1–T25。
- 阻塞: 无；实现/性能/Agent 证据未产生，不宣称通过。

## [2026-12-04 11:36] V2 调试范围边界确认（形参 / `for` / `self`）
- 来源: team-lead 轻量启动；用户确认“绑定事件不记账、范围内显式改写记账、`self` 永久排除”。
- 完成: `semantics.md` §3.6 写入明确规则；`V2-contract.md` §4.3 判定表加“形参/`for` 显式赋值 ✅”行与边界说明，测试矩阵新增 T26–T29 并在验收项引用；`interface-contract.md` §31.3 同步“绑定事件”措辞。未改其它设计。
- 产出: 三文件小改（不新增章节）；V2-contract 353 行，T26–T29 位于 423–426 行。
- 证据: `git diff --check -- docs/spec .opencode/team/DECISIONS.md .opencode/team/agents/language-architect` exit 0；三文件 UTF-8 无尾随空格/TAB/CR。
- 决策: 形参/`for` 变量**只绑定 → 不打印**；范围内赋值/复合赋值（或以其为根的容器写入）→ **打印**；`self` **永久排除**。
- 下一步: 停写，交 core/runtime 评审。
- 阻塞: 无。

## [2026-12-04 11:54] V2 双评审闭合（v2.0.1）
- 来源: core-dev `V2-SPEC-REVIEW.md`（B1 P0；B2–B5 P1）与 runtime-dev `V2-SPEC-REVIEW.md`（P0-1；P1-1–P1-8；P2-1–P2-18）；逐项关闭或写明有理由不做。
- 完成: P0-1/B1 管道注入 `CallNamed.pipe/PipeInjection`；P1-1 BindingKind；P1-2 label 预计算/空栈 Barrier；P1-3 默认值 Barrier；P1-4/B4 模块递归；B2 lexer `semi_alone`；B3/C14/P2-18 深度/span；P1-5..8、P2-1..7/10..17 与 C2/C5..C17 的补钉；迁移清单/`;;` 负例范围。
- 产出: 三 spec + `V2-contract.md`（约 508 行）+ 提案新增第四部分 D 闭合表；`DECISIONS.md` 新增 11:48 ADR，并修正 11:25 条目误插入（恢复 test-engineer 条目完整、错误类计数改 13）。
- 证据: `git diff --check` exit 0；8 文件 UTF-8 无尾随空格/TAB/CR；tracked 6 文件 764+/139−；`src/tests` 无改动；闭合表 P0 1 + P1 12 + P2 29 行 + 4 项有理由不做。
- 决策: 纯位置 `Call` 保持 v1 追加（完整 data-last 即末参）；`self:` SyntaxError；导入枚举需 `let E=m.E`；`ValueMsg` 存 String；switch 重复 HashSet O(k)；错误类现 13 个不新增。
- 下一步: 停写；core/runtime 对 8 个接口点定向确认后实现。
- 阻塞: 无；实现/性能/Agent 未验。

## [2026-12-04 12:00] V2 最终规范补钉（Arc 标签 / AST 深度 / 图校验 / P3）
- 来源: core/runtime 定向确认（均 GO 条件式）；用户/team-lead 定 7 项；只改文档。
- 完成: label 统一 `Arc<str>`（Block/Env/CapturedVar.home_label/top）；`CallNamed.args/named[].value/pipe` 进 AST 深度；`validate_execution_graph` 递归 `DebugScope.body`+`EnumDecl`；`for` 每轮 `child_labeled(body_block.label)`、默认值 scope 取所在 env 标签（globals→top）；`Block.label` 进 AST/interface；grep 口径排除 `docs/spec`/`docs/guide/errors.md` 并补迁移清单；P3 钉死（case m.E 两段/三段、重复 case 后者 span、空 switch 必 ValueError、HashSet 类型 tag、named `_` 消息、ArgCount.m、Self 无槽、piped 判定）。
- 产出: `V2-contract.md` 515 行、`syntax.md` 1371、`semantics.md` 618、`interface-contract.md` 1294、提案 D.5、`DECISIONS.md` 12:00 ADR（并修订 11:48 的 Rc→Arc）。
- 证据: `git diff --check` exit 0；8 文件 UTF-8/行尾 BAD=0；tracked 6 文件 790+/140−；`src/tests` 空。
- 决策: 纯位置 `Call` 保持 v1 追加；Arc 仅用于标签；日志键 `(Rc file, Arc label, Rc name)`。
- 下一步: 停写；按切片实现前做最终核对。
- 阻塞: 无；实现/性能/Agent 未验。

## [2026-12-04 12:49] V2 T31 笔误修正（let→var）
- 来源: runtime 定向确认发现 T31 的 `let g = f; g = 2` 与 `let` 不可重绑定矛盾；实现已用 `var g` 验证。
- 完成: `docs/spec/V2-contract.md` §10 T31 改为 `var g = f; g = 2`，并写明期望 `file.(top).g: 2`；补 `fn f` 的 `f = 2` 合法且不打印。仅此一处；semantics/interface 无同样示例，未改。
- 证据: `git diff --check -- docs/spec .opencode/team/DECISIONS.md .opencode/team/agents/language-architect` exit 0；`src/tests` 未改。
- 决策: 测试意图保持“函数值变量仍是数据变量、重新赋值打印”；用户已拍板语义不变。
- 下一步: 停写。
- 阻塞: 无。
