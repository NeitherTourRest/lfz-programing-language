# LFZ 答辩 · 问答预案（13 页 / 10 分钟版）

> 交付物 8（系统介绍 PPT 配套）｜ 作者：ppt-presenter ｜ 最后更新：2026-12-07
> 用法：**24 问**；优先打磨 Q1–Q6、Q7–Q17（设计决策）。答案与 13 页 PPT、`task-info.md`、`V2-final-verification.md` 一致。
> 原则：**不确定就说不确定；未实现就说「当前版本未覆盖，列为后续工作」。不撒谎比答得漂亮重要。**
> 统一兜底：「这一点记录在 `<对应文件>` 中，实现细节以源码为准，会后可以补充。」

**基线**：V2.0.1；`dist\lfz.exe` 1,485,824 B，SHA `E53AB450…49D2`；Rust **841/841**（2026-12-07 重建 + verifier 独立复跑；825 为 v2.0.0 时代记录）；黑盒 **248/248**（本次实跑）；79 内置、13 错误类；R304 **OPEN**（重建基线 18/19；历史两窗 16/19）。

---

## 1. 基础要求

### Q1 ★★ 「task-info 的 5 项基本功能、8 项提交物，怎么对应？」　（高｜高）

**现场一句话**：P2 是验收地图，P12 是逐项收口。
1. **5 项基本功能**：基本类型、数组/struct、基本 IO、分支循环、函数——P4 逐条对；每项有黑盒用例。
2. **8 项提交物**：spec、src、tests、reports、guide+SKILL、app+DEV_RECORD、Git、PPT——P12 全部 ✅。
3. **5 个评分项**：解释器 20、自动测试 20、性能 10、语法/指南 20、Agent 应用 30。
4. **现场**：5 项里 4 组现场跑（debug/state_machine/test/sortviz），其余看 PPT。
**兜底**：`task-info.md`；README 交付物索引；P2/P12。

---

### Q2 ★★ 「解释器的 5 项基本功能真的都实现了吗？」　（高｜高）

**现场一句话**：P4 五张卡就是 task-info 五项；都有命令/用例。
1. **类型**：`int/float/string/bool/nil`；`i64` 溢出即 `OverflowError`。
2. **数组/struct**：引用语义；struct 同时是对象和字典。
3. **IO**：`print/input/readFile/writeFile/appendFile`；CSV/JSON 内置。
4. **分支循环**：`if/else`、`while`、`for`；`if/switch` 是表达式。
5. **函数**：`fn`/lambda、闭包按 cell 捕获、递归 10000 层限额。
6. **证据**：26 `.rs`、79 builtins、13 错误类；248 黑盒。
**兜底**：`docs/spec/interface-contract.md`；`docs/guide/reference.md`；P4。

---

## 2. V2 亮点

### Q3 ★★ 「`; … ;` 调试范围会不会改变程序？A1 怎么证明？」　（高｜高）

**现场一句话**：P5 跑 `debug_scope_story`，日志不是错误，程序结果不变。
1. **A1**：范围不创建作用域；加/删 `;` 只多/少日志行。
2. **只记数据写入**：`let/var`/解构、重绑定、复合赋值、容器根名；`fn/struct/enum/import` 名、形参、`for` 变量、`self` 不记。
3. **早退/错误不打印**：`return/break/continue` 或错误穿出，闭合点没执行。
4. **格式**：`file.(scope).name: value`；stdout；`--json` 下 stderr。
**兜底**：`syntax.md` §31；`examples/demos/debug_scope_story.lfz`；P5。

---

### Q4 ★ 「为什么叫“行车记录仪”，不是全量快照？」　（中｜中）

**现场一句话**：旧 `;;` 才是全量快照；V2 只录范围内发生的写入。
1. **同一 `(file,scope,name)` 只一行**，值取最后一次写入；顺序按首次写入。
2. **跨函数/闭包写入被 Barrier 挡住**，不记到调用者范围。
3. **有范围成本**：T25 高写入 `numeric_while` 1.44×、`for_loop` 1.22×、`empty_while` 1.26×（7/7）；低写入 recursion/map 在噪声内。
4. **k=8000** 1.71×，不能宣称严格 O(k)。
**兜底**：`V2-contract.md` §4；`V2-performance-final.md` §7；P5。

---

### Q5 ★★ 「enum/switch 为什么这样设计？」　（高｜高）

**现场一句话**：P6 跑 `state_machine`，enum/switch/命名实参/attempt/日志一次看全。
1. **enum string-backed**：成员就是普通 string，CSV/JSON 直接互操作。
2. **switch 表达式**：可作右值/尾表达式；首匹配、无贯穿、不需要 `break`。
3. **default** 可选、必须最后；无匹配 → `ValueError`，不是静默 `nil`。
4. **边界**：enum 只能模块顶层；导入 enum 先 `let E = m.E`。
**兜底**：`syntax.md` §32；`examples/demos/state_machine.lfz`；P6。

---

### Q6 ★ 「命名实参只支持用户函数？管道怎么交互？」　（中｜中）

**现场一句话**：命名实参让调用点可读；内置拒绝，管道仍 data-last。
1. **仅用户函数/lambda/方法**；内置 `range(3, step: 1)` → `TypeError`。
2. **位置实参全在前**；未知/重复/缺参 → `TypeError`；`self:` → `SyntaxError`。
3. **管道**：`x |> f()` 注入末参；`_` 显式插位；命名占用末参 → `PipeArgConflict`。
4. **现场**：P6 代码；`state_machine` 调用点。
**兜底**：`syntax.md` §33；`V2-contract.md` §7；P6。

---

## 3. 设计决策（为什么这么设计）

### Q7 ★★ 「为什么用 Rust 实现、为什么动态类型？」　（高｜高）

**现场一句话**：task-info 不限实现语言；我们选 Rust + 动态类型是「单 exe 发布 + 内存安全 + std only」的取舍。
**展开**：
1. **Rust**：无 GC、内存安全、release 单 exe；`Rc<RefCell>` 表达动态值/闭包环境；std 足够写 lexer/parser/evaluator/JSON/CSV。
2. **动态类型**：脚本语言面向快速脚本/Agent 生成；类型检查放在运行时错误 + 结构化诊断，减少语法负担。
3. **代价**：树遍历 + 名字查链 → 纯计算慢；我们如实披露，不宣称全面提速。
4. **std only**：可复现、无供应链风险、评审可只读源码。
**兜底**：`DECISIONS.md` D-011；`README.md`；P4/P9。

---

### Q8 ★★ 「为什么每个 `.lfz` 必须以 `#42` 开头？为什么不是注释？」　（高｜中）

**现场一句话**：`#42` 是语言签名 + 强制入口校验，不是注释。
**展开**：
1. **辨识度**：独一无二的文件签名，满足 task-info「不能与现存语言完全相同」。
2. **强制校验**：缺失/变体（`# 42`、`#42 `、`##42`）→ `CosmosAnswerError`，退出码 2。
3. **不是注释**：`#` 只在首行前导位合法；程序中间出现 `#` 是 `SyntaxError`；字符串/注释/格式符里的 `#` 才是普通字符。
4. **豁免**：`-e`/stdin 片段不要求、不消费 `#42`；只按 `.lfz` 扩展名触发。
**兜底**：`syntax.md` §1/§2.2；`DECISIONS.md` D-013/D-014；P3。

---

### Q9 ★★ 「为什么调试范围用独占一行的 `;`，而不是 `;;`、关键字或注释标记？」　（高｜高）

**现场一句话**：旧 `;;` 是全量快照；新 `;` 是范围开关，A1 透明，且不会和语句分隔符混淆。
**展开**：
1. **旧 `;;` 的代价**：全量快照无法表达“只看这段写入”，且与“语句分隔符”语义冲突。
2. **不是关键字**：`;` 已是词法记号，独占一行即可开/关；parser 用 `semi_alone` 特判，避免 `let x=1;` 歧义。
3. **不是注释标记**：注释不产生运行时行为；调试范围要执行并打印，必须是语法结构。
4. **A1 透明**：范围不创建作用域；`return/break/continue/错误` 穿出不打印。
**兜底**：`syntax.md` §31；`V2-contract.md` §3–§4；P5。

---

### Q10 ★★ 「为什么 enum 是 string-backed？」　（高｜高）

**现场一句话**：LFZ 的主场景是 CSV/JSON 数据脚本，成员是 string 才能直接互操作。
**展开**：
1. **互操作**：`Status.Paid == "paid"` 直接成立；可进 CSV/JSON，不用转换。
2. **没有底层整数**：不引入 C/Java 的 ordinal；`type(E)=="enum"`，`len(E)`、`has("Paid",E)` 可用。
3. **不可变**：enum 绑定/成员赋值 → `TypeError`；成员名/值唯一。
4. **边界**：不支持迭代、`keys/values/entries`、整表 `jsonStringify`；导入 enum 先 `let E = m.E`。
**兜底**：`syntax.md` §32.1–32.3；`V2-contract.md` §5；P6。

---

### Q11 ★★ 「为什么 switch 是表达式、不贯穿、default 最后、无匹配 ValueError？」　（高｜高）

**现场一句话**：LFZ 的 `if` 已是表达式，`switch` 跟随；首匹配/无贯穿是为了消灭 Agent 高频错误。
**展开**：
1. **表达式**：可作语句/右值/尾表达式，块值即结果；和 `if` 一致。
2. **无贯穿**：首匹配直接返回，不需要 `break`；分支里写 `break` 报 `SyntaxError`。
3. **default 最后**：至多一个，最后；让“兜底”显式。
4. **无匹配 ValueError**：漏分支是错误，不静默 `nil`；case 值重复也 `ValueError`。
**兜底**：`syntax.md` §32.4–32.5；`V2-contract.md` §6；P6。

---

### Q12 ★★ 「为什么命名实参只支持用户函数/lambda/方法，内置拒绝？」　（高｜中）

**现场一句话**：内置 79 个签名是稳定 API；命名实参先服务用户函数，避免把内置形参名冻结成契约。
**展开**：
1. **内置签名稳定**：data-last 约定已固定；加命名会扩大兼容面。
2. **用户函数受益最大**：调用点写参数名，减少位置错；方法 `self` 隐式绑定。
3. **管道规则**：无 `_` 注入末参；`_` 显式插位；命名占用末参 → `PipeArgConflict`。
4. **错误显式**：未知/重复/缺参 → `TypeError`；`self:` → `SyntaxError`。
**兜底**：`syntax.md` §33；`V2-contract.md` §7；P6。

---

### Q13 ★★ 「为什么求值器用树遍历，而不是字节码 VM？」　（高｜高）

**现场一句话**：课程范围/正确性优先；树遍历便于限额、取消和调试范围插桩；代价是纯计算慢。
**展开**：
1. **正确性优先**：AST 直接求值，语义路径短；错误 span/traceback 自然。
2. **限额/取消**：每个节点 `poll`，`--max-steps`/`--timeout-ms`/cancel 容易注入。
3. **调试范围**：写入钩子/Barrier 直接插在 evaluator 的赋值路径。
4. **代价**：无 resolver/字节码 → 递归/高频调用慢；`fib28` net 9.62×，如实说。
**兜底**：`docs/guide/architecture.md`；`performance.md`；P9。

---

### Q14 ★★ 「为什么无 truthiness、无隐式转换、i64 溢出即错？」　（高｜中）

**现场一句话**：这是「无魔法」设计：错误显式化，Agent 不会靠猜。
**展开**：
1. **条件必须 bool**：`if 1` → `TypeError`，不玩 truthiness。
2. **无隐式转换**：`"1"+1` → `TypeError`；要 `int()`/`str()` 显式转。
3. **i64 溢出即错**：不静默回绕；`OverflowError`。
4. **收益**：错误早暴露、可预测；代价是写起来更啰嗦。
**兜底**：`semantics.md`；`docs/guide/reference.md`；P7。

---

### Q15 ★ 「为什么用 `attempt` 而不是 try/catch？」　（中｜高）

**现场一句话**：LFZ 把错误当数据：`attempt` 返回 Result 三字段，assert 致命、check 非致命。
**展开**：
1. **Result 三字段**：`ok`、`value`、`error`；错误是普通值，可管道/JSON。
2. **assert vs check**：`assert` 抛 `AssertionError`（致命）；`check` 写 stderr 并继续（非致命）。
3. **可恢复边界**：`attempt` 捕获运行期错误；`Capacity`/`ExecutionLimit` 不吞。
4. **现场**：`state_machine` 的非法迁移被 `attempt` 接住。
**兜底**：`semantics.md` §18；`docs/guide/error-recovery.md`；P6。

---

### Q16 ★★ 「为什么黑盒测试集用 LFZ 写、runner 用 Rust、一条命令？」　（高｜高）

**现场一句话**：task-info 明确要求“测试脚本用该语言编写，一个命令执行所有测试”；我们用 LFZ 写用例、Rust runner 统一调度。
**展开**：
1. **用例用 LFZ**：`tests/lfz/*.lfz`、`tests/csv/*.lfz` 直接跑解释器，端到端。
2. **runner 用 Rust**：发现/排序/隔离/JSON/退出码统一；`lfz test` 一条命令。
3. **清单用例**：`cases.json` 覆盖负例/CLI/span；3 条 attach 做 stdout golden。
4. **计数**：248 = 47+29+172；attach 不重复计数。
**兜底**：`tests/REPORT.md`；`docs/tooling/runner-contract.md`；P8。

---

### Q17 ★★ 「为什么性能对照选 Python、口径怎么定？」　（高｜高）

**现场一句话**：task-info 要求与 Python 比；我们分启动/总耗时/纯计算三层，不拿 native 融合 API 冒充通用吞吐。
**展开**：
1. **同一 6 对基准 × 3 规模**；LFZ/Python 每轮 stdout 逐字节一致。
2. **启动**：11.354 vs 50.711 ms → 4.47×；短负载总耗时优势主要来自这里。
3. **纯计算**：扣启动后多数更慢；fib28 net 9.62×、function 1M 2.93×、numeric 1M 1.70×。
4. **R304 OPEN**：重建基线 18/19（历史两窗 16/19），不择窗追绿；T30 CSV 是历史 native 融合，不算通用吞吐。
**兜底**：`V2-python-comparison-fresh.md`；`R304-window-20261206.md`；`V2-performance-final.md`；P9。

---

## 4. 测试与性能

### Q18 ★★ 「248 怎么构成？旧 229 零回归是什么意思？」　（高｜高）

**现场一句话**：P8 现场跑 `lfz test --json`，248/248。
1. **248**：47 lfz + 29 csv + 172 cases + 3 attach（attach 不计数）。
2. **旧 229**：229 path 全在；228 verdict 不变；唯一 `test_dump` ERROR→PASS。
3. **新增 19**：4 正向 + 15 解析期负例，全 PASS。
4. **现场**：一条命令 exit 0。
**兜底**：`tests/REPORT.md`；`tests/coverage-matrix.md`；P8。

---

### Q19 ★★ 「R304 是不是 19/19？V2 是不是全面提速？」　（高｜高）

**现场一句话**：**不是**。R304 OPEN：重建基线 18/19，历史两窗 16/19；不宣称 19/19 或全面提速。
1. **历史两窗**：A 16 PASS/0 ENV/3 FAIL；B 16 PASS/2 ENV/1 FAIL；**2026-12-06 重建基线窗 18 PASS/0 ENV/1 FAIL**（`numeric_loop 10000` 18.6215 vs 线 17.9676 ms）。
2. **重点修复**：`struct_small 4` 两窗 PASS；`string_map 8000` A PASS/B ENV（余量 0.2 ms）。
3. **不宣称**：`struct_ops 8000` A/B 25.58/22.13 ms，30% 目标 PASS，但比 T30 17.93 ms 慢。
4. **841**：2026-12-07 重建（并行+串行各一遍）+ verifier 独立复跑；825 为 v2.0.0 时代（2026-12-04）记录。
**兜底**：`R304-window-20261206.md`（+ 独立复核）；`V2-performance-final.md` §1/§8；P9/P12。

---

## 5. 指南、应用与交付

### Q20 ★★ 「人向和 AI 指南真的同步 V2 了吗？」　（高｜高）

**现场一句话**：P10：docs/guide 17 篇、README、SKILL 覆盖 V2 语法；示例证据锚定候选 02（v2.0.0 时代），教程网页 42 例已在 v2.0.1 复验一致；spec 仍是唯一权威。
1. **人类**：17 篇；69 示例（66 exit0 + 3 预期失败）；教程网页 42 例已在 v2.0.1（`E53AB450…`）复验一致（exit 与 stdout/stderr SHA 与 v2.0.0 逐项相同）。
2. **AI**：SKILL 机读版；7 示例 + 24 负例；21 条陷阱；79 内置 data-last。
3. **check**：只解析不求值；限额/结构化错误/调试范围都有说明。
4. **权威**：docs/spec 5 文件；指南只讲解不定义语法。
**兜底**：`V2-human-guide-evidence.md`；`V2-skill-evidence.md`；`SKILL.md`。

---

### Q21 ★★ 「Agent 应用满足 ≥200 行吗？功能完整吗？」　（高｜高）

**现场一句话**：P11：sortviz 370 行，16/16、150 次 0 失败；订单 15/15。
1. **sortviz**：5 算法、字符画、seed 可复现；`assert` + 内置 `sort()` 校验。
2. **自检**：16/16；150 次属性测试 0 失败。
3. **DEV_RECORD**：567 行，6 轮迭代，逐条记录 SKILL 决策。
4. **订单**：155 行、15/15、26 B JSON；≥200 行由 sortviz 承担。
**兜底**：`app/README.md`；`app/DEV_RECORD.md`；`verify_sortviz.py`。

---

### Q22 ★ 「GUI 是不是 LFZ 原生？为什么用 Tkinter？」　（中｜中）

**现场一句话**：P11 截图：GUI 只是 Tkinter 宿主，业务逻辑仍在 LFZ。
1. **不是原生**：LFZ 是终端脚本语言，没有原生 GUI 库。
2. **宿主边界**：窗口/按钮负责交互；每个 demo 由 `dist\lfz.exe` 执行。
3. **业务逻辑**：游戏规则、状态机、CSV 聚合、调试范围都在 `examples/demos/*.lfz`。
4. **演示**：井字棋 1/4/2/5/3 → `X 获胜！`；截图 `app/gui/screenshot.png`。
**兜底**：`app/gui/README.md`；`examples/demos/README.md`。

---

## 6. 现场与边界

### Q23 ★★ 「现场跑哪几条？失败怎么办？」　（高｜高）

**现场一句话**：4 组：debug_scope_story、state_machine、`lfz test --json`、`sortviz --small`；GUI 可选。
1. **全部用 `dist\lfz.exe`**；PATH 上 `lfz` 等义。
2. **预期**：P5/P6/P8/P11 页面各有一行命令 + 输出；日志不是错误。
3. **失败回退**：切预录/截图；不现场改解释器/应用。
4. **时间**：4 组 2–3 分钟；永远不砍 test + 一个 V2 demo + sortviz。
**兜底**：`demo-script.md` §1/§5；P5/P6/P8/P11。

---

### Q24 ★★ 「还有哪些没做到？不要夸大。」　（高｜高）

**现场一句话**：P12 边界：R304 OPEN（重建基线 18/19）；V2 Agent 对照已执行（OLD/NEW 均全对，N=4 未观察到防错优势）；Linux 789/789 已复跑（verifier 独立重跑一致）。
1. **R304 OPEN**：重建基线 18/19（唯一 FAIL `numeric_loop 10000`）；历史两窗 16/19；不宣称 19/19 或全面提速。
2. **841**：2026-12-07 并行 + 串行各一遍 + verifier 独立复跑；825 为 v2.0.0 时代（2026-12-04）记录。
3. **V2 Agent 对照已执行**：4/4 会话、每会话 12/12 hidden（合计 48/48）、字段误用 0；OLD/NEW 均 2/2 全对，**N=4 未观察到防错优势**，不宣称收益；T30 4/4 是历史负结论。
4. **Linux 789/789 已复跑**（verifier 独立重跑一致；841 未在 Linux 实测，差额含 36 项 `cfg(windows)` 与新增测试）；macOS 未跑；`exec/httpRequest` 仅 Windows。
5. **性能仅本机同宿主**；未做跨机器/多时段复核，不构成通用吞吐结论。
6. **但功能 GO**：248/248、16/16、15/15、指南/示例实测。
**兜底**：README；`V2-final-verification.md`；P12。

---

## 7. 一句话口径

- **语言**：LFZ = 可观察脚本语言；`#42` 前导；万物皆值/值皆可流/一种结构两种面孔/无魔法。
- **V2**：`; … ;` 调试范围（行车记录仪/A1 透明）、enum/switch、命名实参。
- **实现**：Rust/std；26 `.rs`；79 builtins；13 错误类。
- **测试**：248/248 = 47+29+172+3；旧 229 零回归。
- **性能**：启动 4.47×；总耗时 14/18 更快；纯计算仍慢；R304 OPEN（重建基线 18/19，历史两窗 16/19）。
- **应用**：sortviz 370 行、16/16、150 次 0 失败；订单 15/15。
- **发布**：tag v2.0.1；dist 1,485,824 B / SHA E53AB450…；已 push。

**铁律**：不确定就说不确定；未实现就说「当前版本未覆盖，列为后续工作」。**不撒谎比答得漂亮重要。**
