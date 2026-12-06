# LFZ 答辩 · 问答预案（18 页版）

> 交付物 8（系统介绍 PPT 配套）｜ 作者：ppt-presenter ｜ 最后更新：2026-12-06
> 用法：按「高概率 × 高杀伤力」排序；优先打磨 Q1–Q13。答案与 18 页 PPT、`task-info.md`、`V2-final-verification.md` 一致。
> 原则：**不确定就说不确定；未实现就说「当前版本未覆盖，列为后续工作」。不撒谎比答得漂亮重要。**
> 统一兜底：「这一点记录在 `<对应文件>` 中，实现细节以源码为准，会后可以补充。」

**基线**：V2.0.0；`dist\lfz.exe` 1,488,384 B，SHA `7088db02…5fbd39`；Rust **825/825**（2026-12-04 verifier 重跑；本次环境无 Rust 未复跑）；黑盒 **248/248**（本次实跑）；79 内置、13 错误类；R304 **OPEN**（两窗 16/19）。

---

## 1. 基础要求（task-info）

### Q1 ★★ 「task-info 的 5 项基本功能、8 项提交物，你们怎么对应？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **5 项基本功能**：基本类型、数组/struct、基本 IO、分支循环、函数定义/调用——见 P4；每项都有黑盒用例与示例。
2. **8 项提交物**：语法文档 `docs/spec/`、解释器 `src/`、黑盒 `tests/`、性能报告 `docs/reports/`、人/AI 指南 `docs/guide`+SKILL、应用+记录 `app/`、Git 历史 `.git/`、PPT `docs/slides/`——P16 逐项 ✅。
3. **5 个评分项**：解释器 20、自动测试 20、性能 10、语法/指南 20、Agent 应用 30；P2 是验收地图。
4. **现场对应**：P15 跑 248 测试、V2 demo、sortviz、GUI；P16 一页收口。
5. **不凑数**：8 项都有可执行命令或可打开文件；没有“只写文档没实现”。

**兜底**：「`task-info.md` 原文 + `README.md` 交付物索引；P2/P16 是逐项对照。」

---

### Q2 ★★ 「LFZ 到底是什么？`#42` 有什么意义？」　（概率：高｜杀伤力：中）

**答案要点**：
1. **一句话**：LFZ 是「万物皆值，值皆可流；一种结构，两种面孔」的可观察脚本语言；V2.0.0 用 Rust 实现，仅 std。
2. **`#42` 是文件前导铁律**：每个 `.lfz` 第一行必须恰好 `#42` + 换行；缺失即 `CosmosAnswerError`；`# 42`、`#42 `、`##42` 全部非法。
3. **不是注释**：程序中间出现 `#` 是 `SyntaxError`；字符串/注释/格式说明符里的 `#` 才是普通字符。
4. **设计动机**：辨识度 + 强制文件入口校验 + 好记；`-e`/stdin 片段不要求 `#42`。
5. **现场**：P3 给最小代码，P15 跑 `hello`/demo。

**兜底**：「`docs/spec/syntax.md` §1/§2.2；指南 README 置顶第一条。」

---

### Q3 ★★ 「解释器的 5 项基本功能真的都实现了吗？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **类型**：`int/float/string/bool/nil`；`i64` 溢出即 `OverflowError`。
2. **数组/struct**：数组引用语义；struct 同时是对象（`.字段`/方法）和字典（`["键"]`）。
3. **IO**：`print/input/readFile/writeFile/appendFile`；CSV/JSON 内置。
4. **分支循环**：`if/else`、`while`、`for`；`if/switch` 是表达式，块值即返回值。
5. **函数**：`fn`/lambda，可传参/返回；闭包按 cell 捕获；递归超 10000 层转 `RecursionError`。
6. **证据**：P4 + 248 黑盒 + `examples/demos/*.lfz`。

**兜底**：「`docs/spec/interface-contract.md`；`docs/guide/reference.md`；tests/REPORT.md。」

---

### Q4 ★ 「解释器架构是什么？为什么这么分层？」　（概率：中｜杀伤力：高）

**答案要点**：
1. **执行链**：loader（UTF-8/BOM/#42）→ lexer → parser → AST（全节点 Span）→ evaluator → value/env/builtins → CLI/REPL/test。
2. **modules**：动态图 + 循环检测；`check` 覆盖整图。
3. **值模型**：`enum Value`；array/struct 引用语义；闭包按 cell 捕获。
4. **错误**：13 类 + 中文消息 + 位置 + traceback；解析期无 traceback，运行期有。
5. **限额/能力**：`--max-steps`/`--timeout-ms`/cancel；`exec`/`httpRequest` 仅 Windows。
6. **契约先行**：`interface-contract.md` 冻结 AST/求值/错误模型，core/runtime 并行。

**兜底**：「P9；`docs/guide/architecture.md`；src/ 26 个 .rs。」

---

## 2. V2 亮点

### Q5 ★★ 「`; … ;` 调试范围会不会改变程序？A1 透明怎么证明？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **不会**。范围不创建作用域；加/删 `;` 只多/少日志行，程序结果不变（A1）。
2. **现场证据**：`debug_scope_story` 输出 `earlyReturn(1) = early` + 两行日志；日志行不是错误。
3. **只记数据写入**：`let/var`/解构、裸名重绑定、复合赋值、容器根名；`fn/struct/enum/import` 名、形参、`for` 变量、`self` 不记录。
4. **早退/错误不打印**：`return/break/continue` 或错误穿出，闭合点没执行，日志丢弃。
5. **格式**：`file.(scope).name: value`；stdout；`--json` 下 stderr。

**兜底**：「P5；`docs/spec/syntax.md` §31；`examples/demos/debug_scope_story.lfz`。」

---

### Q6 ★ 「调试范围为什么叫“行车记录仪”，不是全量快照？」　（概率：中｜杀伤力：中）

**答案要点**：
1. **只录范围内发生的写入**，不是把当前所有变量拍一张快照；旧 `;;` 才是全量快照，V2 已废止。
2. **同一 `(file,scope,name)` 只一行**，值取最后一次写入；顺序按首次写入。
3. **跨函数/闭包写入被 Barrier 挡住**：不会记到调用者范围。
4. **高写入循环有成本**：T25 有范围 `numeric_while` 1.44×、`for_loop` 1.22×、`empty_while` 1.26×（7/7）；低写入 recursion/map 在噪声内。
5. **k 个不同写入**：k=8000 1.71×，不能宣称严格 O(k)。

**兜底**：「`V2-contract.md` §4；`V2-performance-final.md` §7。」

---

### Q7 ★★ 「enum/switch 为什么这样设计？和 C/Java 有什么不同？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **enum 是 string-backed**：成员就是普通 string，CSV/JSON 直接互操作；没有底层整数、没有新类型。
2. **switch 是表达式**：可作右值/尾表达式；首匹配、无贯穿、不需要 `break`；`default` 可选、必须最后。
3. **无匹配**：没有 `default` → `ValueError`（带值），不是静默 `nil`。
4. **边界**：enum 只能模块顶层；成员名/值唯一；导入 enum 先 `let E = m.E`，不能直接 `case m.E.M`。
5. **现场**：`state_machine.lfz` 用 enum/switch/命名实参/attempt/`;` 日志管订单状态。

**兜底**：「P6；`docs/spec/syntax.md` §32；`examples/demos/state_machine.lfz`。」

---

### Q8 ★ 「命名实参只支持用户函数？管道怎么交互？」　（概率：中｜杀伤力：中）

**答案要点**：
1. **仅用户函数/lambda/方法**；内置不支持，`range(3, step: 1)` → `TypeError`。
2. **位置实参必须全在前**；命名按精确名字绑定；未知/重复/缺参 → `TypeError`；`self:` → `SyntaxError`。
3. **管道**：`x |> f()` 注入最后一个形参；`_` 显式插位；命名已占用末参 → `PipeArgConflict`。
4. **可读性**：调用点写参数名，减少位置错；方法 `self` 隐式绑定。
5. **现场**：P7 代码 + `state_machine`。

**兜底**：「`docs/spec/syntax.md` §33；`V2-contract.md` §7。」

---

### Q9 ★ 「LFZ 的语言长处，用一句话说？」　（概率：中｜杀伤力：中）

**答案要点**：
1. **万物皆值**：`int/string/array/struct/function` 都是一等值。
2. **值皆可流**：`|>` data-last，把数据穿过 filter/map/reduce。
3. **一种结构，两种面孔**：struct 同时是对象和字典，同源存储。
4. **错误是数据**：`attempt` 返回 Result；`assert` 致命、`check` 非致命。
5. **无魔法**：无 truthiness、无隐式转换、i64 溢出即错。

**兜底**：「P8；`docs/spec/semantics.md`；`docs/guide/reference.md`。」

---

## 3. 测试与性能

### Q10 ★★ 「248 是怎么来的？旧 229 零回归是什么意思？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **248**：47 个 `tests/lfz/*.lfz` + 29 个 `tests/csv/*.lfz` + 172 条 `cases.json`；3 条 `attach` 不重复计数。
2. **旧 229 零回归**：229 个旧 path 全在；228 条 verdict 不变；唯一 `test_dump` 从旧 `;;` 的 ERROR → PASS。
3. **新增 19**：4 个正向（enum/enum_import/switch/named_args）+ 15 条解析期负例，全部 PASS。
4. **golden**：`test_dump` 581 B、`test_switch` 35 B、`test_enum_import` 24 B 逐字节一致。
5. **现场**：`dist\lfz.exe test --json` 一条命令 248/248。

**兜底**：「P10；`tests/REPORT.md`；`tests/coverage-matrix.md`；`tests/evidence/2026-12-04-v2/`。」

---

### Q11 ★ 「测试覆盖到什么程度？哪些测不到？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **覆盖到的**：248 黑盒；79 builtin；13 错误类；CLI/REPL/fmt；V2 负例覆盖 `;`/enum/switch/命名实参。
2. **黑盒只断言错误类**：精确消息文本、span、`;` 日志逐字节、REPL 跨 cell 由 Rust 单测/CLI e2e/现场实跑补充。
3. **不可断言项**：`input()` 端到端、traceback 折叠、`--json` 字段逐字符；报告 §6 明列。
4. **边界**：hidden/黑盒不是穷尽证明；旧 229 对比是 path/verdict 级。
5. **结论**：248 是当前候选回归证据，不是“所有输入都正确”。

**兜底**：「`tests/REPORT.md` §6；`tests/coverage-matrix.md`。」

---

### Q12 ★★ 「性能到底怎么样？LFZ 比 Python 快还是慢？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **6 对基准 × 3 规模 = 18/18**：每轮 LFZ/Python stdout 逐字节一致，exit 0。
2. **启动**：LFZ **11.615 ms** vs Python **52.798 ms** → **4.54×**。
3. **总耗时**：LFZ 快 **14/18**；短负载主要吃启动优势。
4. **纯计算**：扣除启动后多数更慢；最差 `fib28` net **9.21×**、`function 1M` **2.70×**、`numeric 1M` **1.56×**；`array_builtins` 总耗时最好（0.217–0.618）。
5. **诚实**：不宣称全面领先，也不宣称全面落后。

**兜底**：「P11；`docs/reports/V2-python-comparison.md` §1/§5/§6。」

---

### Q13 ★★ 「R304 是不是 19/19？V2 是不是全面提速？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **不是**。R304 **OPEN**；两完整窗均 **16/19**（A 16 PASS/0 ENV/3 FAIL；B 16 PASS/2 ENV/1 FAIL）。
2. **无一项两窗均 FAIL**：A/B 失败项互不重合；`struct_small 4` 已修复，`string_map 8000` 仅 A 窗 PASS、B 窗 ENV（余量 0.2 ms 级）。
3. **不宣称 19/19 或全面提速**；`struct_ops 8000` A/B 25.58/22.13 ms，30% 目标 PASS，但比 T30 17.93 ms 慢。
4. **环境**：两窗 old noop 16.49–16.54 ms，高于原线 16.307；需 verifier 更安静窗口独立复算。
5. **T30 CSV 1M 498.9 vs 1844.8 ms** 是 T30 历史证据，不是 V2 通用吞吐。

**兜底**：「P11/P17；`V2-performance-final.md` §1/§8；`README.md` 性能口径。」

---

### Q14 ★ 「T30 CSV 的 3.7–6.3× 还能用吗？」　（概率：中｜杀伤力：中）

**答案要点**：
1. **只是 T30 历史证据**：LFZ native `csvGroupSum` vs Python stdlib 循环，比较整任务延迟，不是通用解释吞吐。
2. **数字**：1M 498.906 vs 1844.824 ms（L/P 0.2704，快 3.70×）；峰值约 5.7 vs 15.7 MiB。
3. **边界**：只有 64 个分组；高基数/任意 callback 未测；仅 Windows 同宿主。
4. **V2 未重跑 CSV 窗口**；P11 只引用历史，不冒充 V2 性能。
5. **R304 另算**：两窗 16/19 OPEN。

**兜底**：「`T30-performance.md` §2/§4/§7。」

---

## 4. 指南、应用与交付

### Q15 ★★ 「人向和 AI 指南真的同步 V2 了吗？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **已同步**：`docs/guide/` 17 篇、README、`.opencode/skills/lfz-programming/**` 当前段覆盖调试范围/enum/switch/命名实参（候选 02/825/248）。
2. **人类示例**：69 个（66 exit0 + 3 预期失败）；V2 示例与候选 02 对齐。
3. **AI 示例**：7 个示例 + 24 个负例；SKILL 含 #42、13 错误类、21 条陷阱、79 内置 data-last。
4. **权威**：`docs/spec/` 5 文件是唯一权威；指南只讲解不定义新语法。
5. **check**：只解析不求值；错误/限额/结构化错误都有说明。

**兜底**：「P12；`V2-human-guide-evidence.md`；`V2-skill-evidence.md`；`SKILL.md`。」

---

### Q16 ★ 「AI 指南怎么证明 Agent 真能用？」　（概率：中｜杀伤力：高）

**答案要点**：
1. **实测闭环**：app-dev 只凭 SKILL 从零写出 sortviz；DEV_RECORD 567 行逐轮记录提示词/结果/调整。
2. **可交叉验证**：应用 `dist\lfz.exe run app\sortviz.lfz` exit 0；16/16 自检；150 次属性测试 0 失败。
3. **失败也记录**：唯一会致错的未定义变量 `stHead` 被 §8 自检清单在运行前拦下。
4. **AI 示例**：7 示例 + 24 负例；机械替换陷阱写进 SKILL。
5. **V2 Agent 对照未跑**：不宣称 V2 防错收益；T30 4/4 只是历史负结论。

**兜底**：「P13；`app/DEV_RECORD.md` §3/§4/§8；`app/README.md`。」

---

### Q17 ★★ 「Agent 应用满足 ≥200 行吗？功能完整吗？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **sortviz.lfz 370 行**，5 种排序、字符画、seed 可复现；远超 200 行。
2. **16/16 自检**；150 次属性测试 0 失败；`assert` 与内置 `sort()` 对比校验。
3. **V2 迁移**：旧 `;;` 改显式 `print`；A1 引用语义保留；V2 golden 重建。
4. **订单应用**：155 行、15/15、26 B JSON；作为 CSV/记录解构补充。
5. **DEV_RECORD 567 行**：6 轮迭代，逐条记录 SKILL 决策。

**兜底**：「P13；`app/README.md`；`app/DEV_RECORD.md`；`verify_sortviz.py`。」

---

### Q18 ★ 「8 项提交物、Git 历史、发布状态？」　（概率：高｜杀伤力：中）

**答案要点**：
1. **8 项全在**：spec、src、tests、reports、guide+SKILL、app+DEV_RECORD、.git、PPT；P16 逐项 ✅。
2. **Git**：branch `v2-language-identity`；annotated tag **v2.0.0**（tag 对象 `2a74af32…`，peel `e9b4519`）；已 push origin。
3. **dist**：`dist\lfz.exe` = 候选 02，1,488,384 B，SHA `7088db02…fbd39`，`lfz 2.0.0`。
4. **回归**：248/248、16/16、15/15；825 是 2026-12-04 verifier 重跑。
5. **不写团队流水账**：Git 历史在 `.git/`，答辩只报 tag/dist/回归。

**兜底**：「`README.md` 顶部；`docs/reports/delivery-checklist.md` V2.0.0 节。」

---

## 5. 现场与边界

### Q19 ★★ 「现场演示跑哪几条？失败怎么办？」　（概率：高｜杀伤力：高）

**答案要点**：
1. **6–7 条**：`--version`、`lfz test --json` 248、`debug_scope_story`、`state_machine`、`tic_tac_toe`（1/4/2/5/3）、`sortviz`、GUI Studio。
2. **全部用 `dist\lfz.exe`**，不依赖 Temp 候选副本。
3. **预期输出**：P15 已列；`debug_scope_story` 日志不是错误；井字棋 `X 获胜！`。
4. **失败回退**：切预录输出/截图；不现场改解释器；GUI 无显示改 CLI demo。
5. **时间**：现场演示 3–4 分钟，必须保留 248 + 一个 V2 demo + sortviz。

**兜底**：「P15；`demo-script.md` §1/§5。」

---

### Q20 ★★ 「还有哪些没做到？不要夸大。」　（概率：高｜杀伤力：高）

**答案要点**：
1. **R304 OPEN**：两窗 16/19；不宣称 19/19 或全面提速。
2. **825**：2026-12-04 verifier 独立重跑；本次 2026-12-06 环境无 Rust，未复跑。
3. **V2 Agent 对照未跑**；T30 4/4 是历史负结论，未证实收益。
4. **Linux/macOS 未复跑**；`exec/httpRequest` 仅 Windows。
5. **性能计时为 2026-12-04 历史**；PPT 未视觉目检/PDF。
6. **但功能 GO**：248/248、16/16、15/15、指南/示例实测。

**兜底**：「P17；`README.md`；`V2-final-verification.md`。」

---

### Q21 ★ 「GUI 是不是 LFZ 原生？为什么用 Tkinter？」　（概率：中｜杀伤力：中）

**答案要点**：
1. **不是原生 GUI**：LFZ 是终端脚本语言，没有原生 GUI 库。
2. **Tkinter 只是宿主**：窗口/列表/按钮负责交互；每个 demo 仍由 `dist\lfz.exe` 执行。
3. **业务逻辑在 LFZ**：游戏规则、状态机、CSV 聚合、调试范围都在 `examples/demos/*.lfz`。
4. **演示**：选井字棋，输入 `1/4/2/5/3`，应看到 `X 获胜！`；截图 `app/gui/screenshot.png`。
5. **边界**：GUI 不是评分项主体；评分项 5 看 sortviz/DEV_RECORD。

**兜底**：「P14；`app/gui/README.md`；`examples/demos/README.md`。」

---

## 6. 一句话口径

- **语言**：LFZ = 可观察脚本语言；`#42` 前导；万物皆值/值皆可流/一种结构两种面孔/无魔法。
- **V2**：`; … ;` 调试范围（行车记录仪/A1 透明）、enum/switch、命名实参。
- **实现**：Rust/std；26 个 .rs；79 builtins；13 错误类；824→**825**（verifier 重跑）。
- **测试**：248/248 = 47 lfz + 29 csv + 172 cases + 3 attach；旧 229 零回归。
- **性能**：启动 4.54×；总耗时 14/18 更快；纯计算仍慢；R304 OPEN 16/19。
- **应用**：sortviz 370 行、16/16、150 次 0 失败；订单 15/15。
- **发布**：tag v2.0.0；dist SHA 7088db02…；已 push。

**铁律**：不确定就说不确定；未实现就说「当前版本未覆盖，列为后续工作」。**不撒谎比答得漂亮重要。**
