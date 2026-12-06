# LFZ 编程提示模板（prompt skeleton）

> 用途：把本文件 + `SKILL.md`（或 `docs/guide/ai/README.md`）一起交给一个**从未见过 LFZ** 的 Agent，让它产出可运行的 `.lfz` 程序。

---

## 模板 A：写一个新程序

```
你是一名 LFZ 程序员。只允许使用我提供的《LFZ 编程指南》中列出的语法，
严禁联想 Python / C / JS 的语法来补全（**不要凭记忆写 LFZ**；指南没写的语法
一律视为不存在，先查指南 §10 的 spec）。输出必须是**完整可运行**的 `.lfz` 文件，
不要伪代码、不要零散片段。

【任务】
<在此描述你要写的小程序，例如：读取一个整数数组，用管道 filter/map/reduce 求和并打印>

【硬性要求】
1. 每个 `.lfz` 文件第一行必须恰好是 `#42`（三字符 + 换行），否则无法运行。
2. **调试范围只用独占一行的 `; … ;`**：开/闭各占一行；不要用旧 `;;`，不要把 `;` 当语句分隔符。闭合时打印 `文件名.(作用域).变量名: 值`。
3. **enum** 只能写在模块顶层，成员值只能是字符串字面量；**switch** 是表达式，分支之间换行、不要写 `break`、`default` 唯一且最后，无匹配且无 default 会 `ValueError`；**命名实参**只用于用户函数/lambda/方法（内置拒绝），位置实参必须在前。
4. 整除用 `div(a, b)`；`/` 恒为 float。
5. `let` 不可重绑定，需要重新赋值用 `var`。
6. 条件/逻辑运算必须是 bool（无 truthiness）。
7. 交付前逐条核对《LFZ 编程指南》的「自检清单」。
8. **按指南 §0.5先check再实跑**：先 `lfz check <file.lfz>`；成功只代表前端通过，再用 `cargo run --quiet -- run <file.lfz>` 或 `lfz run <file.lfz>` 运行，
   确认**退出码为 `0`** 再交付；若报错，按指南 §4.5「错误类 → 原因 → 修法」修正后重跑。
9. **字符串处理纪律**：不要对 `string` 取下标（`s[i]` 非法 → 先 `split("", s)`，见指南 §4-22）；
   **大 n 时不要在循环里用 `s = s + …` 或 `push` 累积**（O(n²)，用指南 §4.6 的 O(n) 写法）。
10. 当前候选已实现 79 内置及 range(n)/range(lo,hi)，使用指南 §6 已列签名。字符串按 Unicode 标量计数；indexOf 最坏 O(n·m)，contains 线性扫描。文件 IO 为 UTF-8，相对路径基于进程 CWD；本项目只在项目内读写，临时件放 Temp/，父目录需存在。T30 记录解构/CSV 见指南 §6.9；V2 三项见 §6.10。
11. 参数须放CLI的 -- 后，用argv()读取；JSON用jsonParse/jsonStringify，不手写拼接/解析。业务JSON正常模式输出，--json为执行状态；详见指南§6.2。
12. -e/stdin源码无需#42；stdin源码已读到EOF，不能再从同一stdin读数据。JSON两内置作高阶回调要lambda包装，不直接取其函数值。
13. 附 stdout/stderr 与真实退出码，文件 IO 标明路径及副作用。

【输出格式】
- 一个或多个 ```lfz 代码块（含 `#42` 首行）；
- 每个程序的预期 stdout。
```

---

## 模板 B：审查 / 修改已有 LFZ 代码

```
下面是 LFZ 代码。请依据《LFZ 编程指南》检查并修正，只输出修正后的完整文件。

【检查点】
- 首行是否恰好 `#42` + 换行；
- `;` 是否只作独占一行的调试范围开关？是否残留旧 `;;`？范围内是否成对闭合？
- `enum` 是否在模块顶层、成员值是否字符串字面量？是否对 enum/成员赋值？
- `switch` 分支是否逐行、无 `break`、`default` 唯一且最后？被匹配值是否标量？
- 命名实参是否只用于用户函数/lambda/方法？位置实参是否全在前、名字是否精确？
- `/` 是否被误当整除（应为 `div`）；
- 是否对 `let` 重绑定（应改 `var` 或只改容器内容）；
- 是否依赖容器内置就地修改（应接收返回的新值）；
- `${}` 内是否误写 `\"`（应为 `"`）；
- 是否使用了单引号字符串（LFZ 只有双引号）；
- 条件是否都是 bool；
- 是否对 `string` 取了下标（`s[i]` 应改为 `split("", s)` 后对数组索引）；
- 大循环里是否用 `s = s + …` / `push` 累积（应为指南 §4.6 的 O(n) 写法）；
- 退出码是否理解正确（`lfz run` 下 assert 失败 → `2`；`lfz test` 下用例失败 → `1`）；
- 是否按 §6.1 核对 data-last、Unicode 标量、空 fill、ord/chr、IEEE 数学与 IO 的 CWD/UTF-8 边界；
- 参数是否放在 -- 后、argv返回值修改是否不影响下一次调用；业务JSON和CLI --json是否区分；JSON是否符合i64/Unicode/128容器/重复键边界；
- 是否出现/期待了旧的编号错误码（禁止，只有类名 + 中文消息）。

【代码】
```lfz
<粘贴代码>
```
```

---

## 最小任务基线（验证指南是否可用）

```
用 LFZ 写一个函数，接收整数数组，返回其中偶数元素之和；用管道 filter / reduce 实现；打印结果。
输入 [1,2,3,4,5] → 输出 6。
```

参考解（实测通过，exit 0）：

```lfz
#42
fn sum_even(xs) {
    xs |> filter((x) => x % 2 == 0) |> reduce((acc, x) => acc + x, 0)
}
print(sum_even([1, 2, 3, 4, 5]))
```

输出：`6`

## V2 最小任务基线（验证三项新能力）

```
用 LFZ 写一个程序：
1. 定义 enum Color { Red = "red", Blue = "blue" }（模块顶层）；
2. 写 fn describe(c, fallback)，用 switch 匹配 Color.Red / Color.Blue，default 返回 fallback；
3. 用命名实参调用 describe("red", fallback: "未知") 与 describe("green", fallback: "未知")；
4. 用独占一行的 ; … ; 观察 a、b、seen 三个数据变量。
```

参考解（实测通过，exit 0）：

```lfz
#42
enum Color {
    Red = "red",
    Blue = "blue",
}

fn describe(c, fallback) {
    switch c {
        case Color.Red { "红" }
        case Color.Blue { "蓝" }
        default { fallback }
    }
}

var seen = 0
;
let a = describe("red", fallback: "未知")
seen += 1
let b = describe("green", fallback: "未知")
seen += 1
;
print(a)
print(b)
print(seen)
```

实测输出（文件名 `v2_baseline.lfz`）：
```
v2_baseline.lfz.(top).a: 红
v2_baseline.lfz.(top).seen: 2
v2_baseline.lfz.(top).b: 未知
红
未知
2
```

判定：`check` exit0；`run` exit0；日志只含数据变量且按首次写入顺序；无 `;;`；switch 无 `break`。

## 模板 C：Agent 数据脚本调用约定

```text
使用LFZ 2.0.0，读取argv()[0]的JSON配置，按任务完成数据处理。
若交付.lfz文件，首行必须#42；用-e执行的CODE不加该前导。
正常stdout只输出一个jsonStringify业务结果，诊断写eprint。
若调用者要求CLI --json，则业务print改走stderr，stdout仅执行状态。
参数始终放在--之后，包括JSON文本、空串、--json字面数据。
配置先jsonParse并验证，输出先完整jsonStringify后再writeFile。
报告真实命令、stdout/stderr、退出码和文件副作用。
```

## T14模板补充：分开检查和执行证据

```text
先用lfz check FILE / check -e CODE / check -检查生成源码。
合法check --json结果必须有mode:"check",executed:false；usage错误stdout空/stderr文本。
check不执行、不静态检查名称/类型/IO，不代表沙箱，也不保证运行成功。
CODE外不能传--或脚本参数；检查通过后才按任务授权运行，运行参数放--后。
分别报告两步命令、stdout/stderr、退出码和实际文件副作用。
源码check(cond,msg)是独立的非致命断言内置，不是CLI check。
```

## T15模板补充

需逐条恢复业务错误时用attempt(() => ...)，严格按指南§6.3检查ok及error["class"]。先check再run，捕获失败不回滚IO/容器副作用；资源终止不可吞。成功Result含函数/环时不能保证可JSON编码。提交时说明哪些记录成功、哪些失败，而非只报告exit0。

## T16-C本地模块补充（2026-10-30）

模块任务按SKILL.md §6.4先检查完整根图再执行；每文件#42，静态相对import/显式export、独立home globals、session缓存与namespace快照/共享边界。模板、跨源诊断、attempt无file和RustAPI迁移均引用三spec §19–21。作者新增实跑见docs/reports/T16-C-skill-evidence.md，不覆盖旧v2成绩，不宣称性能或正式发布。

## T17执行限额补充（2026-10-30）

Agent工作流：先check前端/模块图，再按任务配置--max-steps N与--timeout-ms N运行。只支持两token，等号族拒绝；CODE及--后argv保护。详情SKILL.md §6.5及三spec§22。当前13错误类、73内置，ExecutionLimitError不被attempt吞掉，业务恢复不补预算。截止时间/native阻塞边界是协作式；库取消token不等于CLI Ctrl-C处理。作者新增例证见docs/reports/T17-skill-evidence.md，旧v2不改，R304OPEN。

## T18-A工具执行补充（2026-10-30）

当前74内置/13错误类，exec需显式--allow-process，先check不执行再按授权限额run。只接受绝对.exe/独立argv，不搜索PATH或隐式shell；非零exitCode仍成功值，严格UTF8及双流合并rawbyte额度，局部错误可恢复而全局资源终止不吞，cleanup宿主异常不保证单JSON。详见SKILL.md §6.6及三spec§23；仅Windows已验、非沙箱。作者记录T18-A-skill-evidence.md，旧v2不改，R304OPEN。本轮交付后停止，不进入HTTP。

## T18-B HTTP补充（2026-10-31，最终候选）

本轮新授权HTTP，交付后收口不T19/不恢复自动化。当前75内置/13错误类，按SKILL.md §6.7和三spec§24先check再显式--allow-http限额run；不以旧A二进制冒称HTTP通过。六参三键、独立能力、重复header/4xx正常、strictUTF8、API头文本UTF8+body非wire限额、无自动跳转/cookie/auth/proxy/retry、局部恢复/全局终止与双sidecar宿主例外清晰；Windows先验非沙箱。作者先prepare-only，最终锁定18d328候选后才实跑，证据报告列实际计数，不覆盖历史准备记录。


## T19 逐行/JSONL准备（2026-11-04）
本轮新授权覆盖旧T18-B“不T19”停止边界，仅T19交付后收口不T20/automation。76内置/13类，先读SKILL.md §6.8：forEachLine三参data-last、严格bool、lines/stopped，raw LF前含CR额度与UTF8/尾行规则。JSONL复用jsonParse+callback内attempt继续坏行；整流失败不能恢复offset，副作用不回滚。AST共享预算/native仅cancel-deadline、RAII统一释放但std Drop不报告close错误、普通文件TOCTOU/同步阻塞边界必须说明。旧readFile不变，无新权限/context/CLI。先非执行check，再带run限额，以--保护数据argv。完整程序与预期由§6.8提供，实际提取/小样由docs/reports/T19-skill-evidence/run_examples.py记录；此段保留准备阶段说明；最终5d2219已绑定实跑，实际次数与文档SHA见专属报告，仍不宣称性能/新盲测成绩。旧v2不动，R304OPEN。


T19内存边界补充：reader只保有界当前行与8KiB缓冲，不代表任意callback或整个解释器总内存O(cap)。每行新建`attempt(() => jsonParse(line))`会创建UserFn，现func_names保留其诊断元数据，随行数增长。大文件应在循环外一次定义`let cell={text:""}`与`let parseCurrent=()=>jsonParse(cell.text)`，回调中更新`cell.text=line`再`attempt(parseCurrent)`；let字符串不可重绑定，struct字段可改。回调自身也在调用外仅创建一次；计数/固定输出批，别collect全文件或每行创建closure。此规避不改变产品funcID语义，不代替峰值内存实测。


## T20 REPL 工作流（§26，最终候选）

当前规范仍76内置/13错误类，新增`lfz repl`，formatter经评估本轮暂缓，无format命令/check静态规则扩张。依据三spec§26和docs/reports/T20-formatter-assessment.md；本节对应冻结产物 a545d0c2，示例的实际输出见作者验证报告。v3新题另轨，不重写旧v2或比较旧2/8/8/8。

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

Rust ReplSession/ReplConfig整个生命周期及析构必须在on_eval_stack，!Send/!Sync；eval_cell返回Result<Option<TracedRun>,ReplHostError>，None为空cell。host错误不伪LFZ错误；配置/来源/poison均按§26。无新UserFn公开字段。formatter暂缓因comments/trivia丢失、管道脱糖/数字原拼写丢失，不能用AST打印冒充保真格式化。

作者准备与实际运行证据见docs/reports/T20-ai-repl-evidence.md；v3协议trace缺失为UNKNOWN，wrapper不证明无旁路。R304OPEN，仅T20交付收口，不恢复自动化。

## T30记录解构与CSV补充（2026-12-03，候选02实跑）

本轮新增记录解构与两个 CSV 内置；只使用 SKILL.md §6.9 列出的写法，不把 Python/C 的 `:=`、类型注解、`csv` 模块或隐式转换带进来。任务含 CSV 时，先读 §6.9.1 常见坑，再写完整程序。

必须遵守：

1. 记录解构只有 `let {a: int, b: string} = expr`；四标签只能是 int/float/string/bool，精确匹配；不支持别名/默认值/嵌套/可选字段；RHS 必须是 struct 实例，模板 `P` 不行。
2. `csvRead(path)` 的**每个字段值都是 string**；金额要先 `amount: string` 再显式 `int(amount)`。不要写 `amount: int` 期待自动转换。
3. `csvGroupSum(config, path)` 的 config 必须恰好四键 `whereField` / `equals` / `groupField` / `sumField`，值全为 string；where 与 equals 完全相等才匹配；不匹配行的金额不转换。
4. 错误记录用 `r.error["class"]`，不要写 `r.error.class`（`class` 是保留字）。
5. `lfz check` 不执行 CSV/文件 IO，check 通过后仍必须 run；普通 CSV/配置错误可 `attempt`，取消/截止 `ExecutionLimitError` 不可吞。
6. 输出确定性 JSON 用 `jsonStringify(struct)`；不要依赖分组首次出现顺序当键序（JSON 按 UTF-8 字节键序）。

最小任务基线（完整可运行；实测 stdout `15` 再 `{"A":5,"东":10}`，exit 0）：

```lfz
#42
writeFile("Temp/lfz-skill-orders.csv", "region,amount,status\n东,12,paid\nA,5,paid\n西,not-an-int,void\n东,-2,paid\n")
let rows = csvRead("Temp/lfz-skill-orders.csv")
let total = (rows
    |> filter((r) => r.status == "paid")
    |> map((r) => int(r.amount))
    |> reduce((acc, x) => acc + x, 0))
print(total)
let totals = csvGroupSum({whereField: "status", equals: "paid", groupField: "region", sumField: "amount"}, "Temp/lfz-skill-orders.csv")
print(jsonStringify(totals))
```

交付时报告真实命令、stdout/stderr、退出码与 SHA；不宣称防错率或性能收益（本轮未做学生/AI 对照）。完整证据见 `docs/reports/T30-skill-evidence.md`。

## V2 三项补充（2026-12-04，候选02 实跑）

任务涉及 V2 语法时，先读 `SKILL.md` §4.7 与 §6.10，再写完整程序。必须遵守：

1. **调试范围**：只有独占一行的 `;` 能开/闭范围；开/闭各一行、同层成对。不要写旧 `;;`，不要写 `let x = 1 ;`。**`; … ;` 不是 `;;` 的替代品**：把 `;;` 机械替换成两行 `;` 会 exit 0 但快照静默消失；打印已有变量用 `print`。范围不建作用域；闭合时才打印；`return`/`break`/`continue`/错误穿出不打印。
2. **enum**：只能模块顶层；成员值只能是**非插值字符串字面量**（省略时值=成员名）；`E.M` / `E["M"]` 是普通 string；`E` 与 `E.M` 不可赋值；导入的枚举先 `let E = m.E`。
3. **switch**：是**表达式**；分支之间必须换行；`case` 只收 int/string/bool/nil 字面量或 `Enum.Member`；`default` 唯一且最后；**不要写 `break`**；无匹配且无 default → `ValueError`；case 重复 → `ValueError`；被匹配值必须是标量。
4. **命名实参**：只用于用户函数/lambda/方法；位置实参必须全部在前；名字精确匹配形参；内置一律拒绝（`内置函数 … 不支持命名参数`）；`self:` 与 `_` 作命名值都是 `SyntaxError`。
5. **管道 + 命名**：`x |> f(a: 1)` 把 `x` 注入最后形参，若该形参已被命名占用 → `PipeArgConflict`；用 `x |> f(_, a: 1)` 明确占位。
6. **证据**：报告 `check` 与 `run` 的命令、stdout、stderr、exit；示例须在固定候选上实跑。**未跑 V2 Agent 对照，不宣称收益。**

最小任务基线见上一节；完整证据见 `docs/reports/V2-skill-evidence.md`。
