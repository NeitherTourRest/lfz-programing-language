# LFZ 语言与解释器 — 程序设计课程作业

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
> 最后更新: 2026-12-07（V2.0.1 已发布：runner 通道分离修复） by docs-writer
> 仓库地址: https://github.com/NeitherTourRest/lfz-programing-language

LFZ 是一个解释型通用脚本语言及其解释器，配套黑盒测试、性能对比、人/AI 开发指南与 Agent 开发应用。项目由 14 名 opencode AI 开发团队协作完成。

## V2.0.1 已发布（2026-12-07，tag v2.0.1）

V2.0.1 只修测试 runner，不改语言：`print`（逻辑 stdout）与 `eprint`（stderr）不再混流，`expect.stdout` 只比对 `print` 字节；新增 `expect.stderr` 与 `expect.msg_contains`（必须与 `expect.error` 同时声明，否则清单非法）；`stdout_hex` 仅内部字段、正常 `test --json` 不泄漏。`docs/spec/` 零改动，`;` 调试日志仍走 stderr，**语法/语义与 V2.0.0 完全一致**。

> 发布物：`dist/lfz.exe`（**1,485,824 bytes**，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`，`--version` → `lfz 2.0.1`；由候选 04 冻结文件同字节复制）。annotated tag **`v2.0.1`**（tag 对象 `a680eec05792291c33b227350809d5148c262508`，peel `25df254`）。Rust **841/841**（并行、串行各一遍；V2.0.0 为 825，+16 项 runner 回归；构成 lib 621 / main 74 / cli 32 / test_runner 22 / cli_t12 12 / cli_t14 12 / cli_t16b 7 / cli_t16c 5 / cli_t17 9 / cli_t18a 6 / cli_t18b 3 / cli_t20 7 / cli_t21 5 / unit 26），黑盒 **248/248**（两轮逐字节一致），旧 229 零回归。verifier 独立复核 **PASS 15 / FAIL 0**，见 [runner 通道分离修复独立复核](docs/reports/runner-fix-independent-review.md)。教程网页 42 例已在新 dist 复验：exit 与 stdout/stderr SHA-256 与 V2.0.0 **逐项一致**（runner 修复不影响解释语义），记录见 [教程示例证据](docs/tutorial/evidence.md) §7。发布复跑证据见 [v2.0.1 release evidence](docs/reports/V2-release-evidence/v2.0.1/README.md)。V2.0.0 发布物归档在 `dist/archive/lfz-v2.0.0.exe`（1,488,384 bytes，SHA-256 `7088DB02…FBD39`），保留为历史。

## V2.0.0 已发布并推送 GitHub（2026-12-04，tag v2.0.0）— 历史

V2 把 v1 的 `;;` 全量变量快照改为**调试范围** `; … ;`，并新增三项语言能力：

- **调试范围 `; … ;`**：开、闭两个 `;` 都必须**独占一行**，同层下一个 `;` 即关闭。范围**不创建作用域**，加/删 `;` 只改变日志，不改变程序结果。闭合时按首次写入顺序输出 `<file>.(<scope>).<name>: <value>`，只记录数据变量（`let`/`var`/解构、裸名重绑定、复合赋值、容器根名）；`fn`/`struct`/`enum`/`import` 名、形参、`for` 变量、`self` 不记录；`return`/`break`/`continue` 或运行时错误穿出时不打印。
- **`enum`（string-backed）**：`enum OrderStatus { Paid = "paid", ... }`。成员值是普通 `string`，用 `OrderStatus.Paid` 或 `OrderStatus["Paid"]` 读取；`type(E) == "enum"`，`len(E)`、`has("Paid", E)` 可用；枚举绑定不可重赋值，成员不可修改，不支持迭代与整表 JSON 序列化。
- **`switch` 表达式**：首匹配、无贯穿、不需要 `break`，`default` 可选且必须最后。被匹配值必须是 `int`/`string`/`bool`/`nil`；无匹配且无 `default` → `ValueError`；分支体各自新作用域。
- **命名实参**：`f(height: 3, width: 4)` 顺序无关；位置实参必须全部在前。**仅用户函数 / lambda / 方法**支持，内置函数暂不支持。管道默认注入最后形参（`x |> f()`），`_` 可指定位置（`x |> f(_)`）。

旧 `;;` 已不再是合法语法，会报 `SyntaxError: ';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合`。迁移时不要机械替换：v1 的 `;;` 是“当前可见变量快照”，v2 的 `;` 是“范围内写入日志”，通常应删除 `;;`，或把 `;` 放到需要观察的数据写入前后并接受输出变化。

权威规范见 [V2 契约](docs/spec/V2-contract.md) 与 `docs/spec/` 三份 spec 的 §31–§33；人类向讲解见 [开发者指南](docs/guide/README.md)、[语言参考](docs/guide/reference.md)、[语法教学网页（菜鸟风格单页）](docs/tutorial/lfz-tutorial.html) 与 [单页教程](docs/guide/lfz-tutorial.html)。

> **V2.0.0 历史发布物**：`dist/archive/lfz-v2.0.0.exe`（1,488,384 bytes，SHA-256 `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`，`--version` → `lfz 2.0.0`；当时由 V2 候选 02 同字节复制，现归档保留）。annotated tag **`v2.0.0`**（tag 对象 `2a74af32bd9a32b76ed2a4156ea61ab85943c9de`，peel `e9b4519`），已推送 origin（4 个分支 + `v1.4.0`/`v2.0.0` tags；2026-12-06 `git ls-remote` 已核验）。**当时**回归为 Rust **825/825**、黑盒 **248/248**（当前 V2.0.1 为 841/841，见文首）。2026-12-06 已用项目内便携 rustc/cargo 1.100.1 在 Windows 复跑：并行/串行各 **825/825**，新 exe SHA-256 `57F0163CA4DEB3FDC39F71072610FE6D6334A013A411DE5D48F668366DB20CA6`（工具链不同，与发布物**字节不同、仅功能等价**），`lfz test` **248/248**、sortviz **16/16**；verifier 独立复跑双 PASS，见 [V2 重建/跨平台证据独立复核](docs/reports/V2-rebuild-independent-review.md) §A。Linux（WSL2 Ubuntu）同日复跑 Rust **789/789**、黑盒 **248/248** 且与 Windows golden 零差异（同报告 §B）。**R304 OPEN，不作全面提速声明**。发布复跑证据见 [V2 release evidence](docs/reports/V2-release-evidence/README.md)，示例证据见 [V2 人类向指南证据](docs/reports/V2-human-guide-evidence.md)。
>
> **性能口径**：启动 **4.47×**（2026-12-06 fresh；历史 2026-12-04 为 4.54×）、总耗时 **14/18 更快**；R304 **OPEN**（重建基线窗 **18/19**，`numeric_loop 10000` FAIL，verifier 独立复算一致）。**不宣称 19/19 或“全面提速”**。详见 [V2 Python 对照（fresh）](docs/reports/V2-python-comparison-fresh.md)、[R304 2026-12-06 窗口](docs/reports/R304-window-20261206.md)、[独立复核](docs/reports/R304-window-20261206-independent-review.md) 与 [V2 最终验收](docs/reports/V2-final-verification.md)。以上为 V2.0.0 窗口；**V2.0.1 未重跑性能**（只修 runner，未改解释器求值路径），R304 仍 OPEN。

## T30 记录解构与 CSV 内置（历史能力，已在 V2 中保留）

T30 轮次在隔离工作区加入两项面向脚本的能力，用于编写更防错的 CSV→JSON 脚本：

- **检查型记录解构**：`let {name: int|float|string|bool} = structExpr`。右值单次求值，按字段书写序精确检查四种类型，不做隐式转换；缺字段报 `FieldError`、类型不符报 `TypeError`（位置都在字段名）；全部通过才一次发布，失败不半发布。
- **CSV 内置**：`csvRead(path)` 全量返回 struct 数组，字段值全为 `string`；`csvGroupSum(config, path)` 在配置预检（四键 + 路径，先于 IO）后按 `whereField/equals` 精确筛选，只解析匹配行的 `i64` 金额并按 `groupField` 分组求和，返回分组 struct；`jsonStringify` 按 UTF-8 字节键序输出确定性 JSON。

示例、边界与常见错误见 [记录解构与 CSV 指南](docs/guide/records-csv.md)，实跑证据见 [T30 人类指南证据](docs/reports/T30-human-guide-evidence.md)，权威细则见 [T30 契约](docs/spec/T30-contract.md)，订单示范见 [t30_orders](app/t30_orders/README.md)。

> **历史证据**：上述示例在 T30 固定功能候选上实跑；该候选是**历史基线**，归档在 `dist/archive/lfz-v1.4.0.exe`（1,209,344 bytes，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`），不是当前发布物。V2 保留记录解构与 CSV 内置；当前 `dist/lfz.exe` 为 **V2.0.1**（1,485,824 B，SHA-256 `E53AB450…`），V2.0.0（候选 02）归档为 `dist/archive/lfz-v2.0.0.exe`。

## T29 历史候选（2026-11-21）

T29 历史候选包含 T27 的 `findIndex(predicate, array)` 首次匹配查找、T28 的独占数组追加缓冲复用和 T29 的高阶函数回调参数帧复用。`findIndex` 返回零基索引，未命中返回 `nil`。循环中的 `xs = push(item, xs)` 可复用独占数组的底层缓冲，已有别名的数组仍保留浅复制行为。回调返回的闭包保有各次调用独立的参数绑定。[findIndex 与 JSON 路由](docs/reports/T27-find-index.md) · [数组追加](docs/reports/T28-array-append.md) · [回调帧实现与实测](docs/reports/T29-callback-frames.md)

T29 通过 726 项 Rust release 测试、182 项 LFZ 黑盒、17 套既有回归、37 项 REPL 和 27 项格式化测试。JSON 路由 9 项、交互式 JSON 应用 6 项、人类指南 3 项和 AI 指南 4 项实跑通过，十组独立差分的退出码与双通道逐字节一致。正式窗口由独立审核重算，R304 原 19 条固定绝对线、原 struct 降时目标及九项 JSON/CLI 能力均通过。`struct_ops 8000` 中位 15.2285 ms，相对原基线下降约 82.98%。结论限定于本机同窗整体进程耗时。[独立验收](docs/reports/T29-independent-verification.md) · [归档离线复核](docs/reports/T29-independent-evidence/offline-audit.py)

T29 历史记录：当时 `dist/lfz.exe` 为 1137664 字节的 T29 候选，SHA256 `f0d483f7a0cbf2d9c45da5bd684327f8ac177ac4c2378e23230eba86d29a4ed9`。候选源码与产物、基准原始输入均有精确字节归档。该节为历史，非当前发布物。[候选 ZIP](benchmarks/t29/results/candidate-snapshot.zip) · [候选指纹](benchmarks/t29/results/candidate-snapshot.json) · [基准输入 ZIP](benchmarks/t29/results/benchmark-inputs.zip)

### Linux 兼容性实测（2026-12-01）

在 WSL2 Ubuntu 24.04.1（`Linux 6.6.87.2-microsoft-standard-WSL2`，rustc/cargo 1.100.1 stable）上，项目复制到 WSL 家目录后构建：`cargo build --release` 成功（5 条 Linux 侧 dead-code 警告，来自 Windows 专属分支）。修复前 `cargo test --release --no-fail-fast` 为 696 passed / 6 failed（总计 702），失败全部落在 Windows 专属集成测试 `tests/cli_t18a.rs`（5 项，依赖 `Temp/toolchain/.../rustc.exe` 与 Windows 子进程夹具）和 `tests/cli_t18b.rs`（1 项，断言 Windows 绝对路径权限优先级）。给这两个文件加 `#![cfg(windows)]` 后，Linux 为 **693 passed / 0 failed**——即 Windows 726 项中 33 项 Windows 专属测试不参与，Windows 侧仍 726/726、不减少任何断言。

同环境 `lfz test` 为 **182/182 PASS（exit 0）**，`lfz run app/sortviz.lfz` exit 0 且 5 算法全部校验通过。`exec` 与 `httpRequest` 在 Linux 返回 Unsupported 诊断（`ValueError: 当前平台不支持受控子进程` 及 HTTP 对应消息），这是设计行为，**不代表** Linux 与 Windows 功能等价。详见 [Linux 兼容性报告](docs/reports/linux-compatibility.md)。

以上结论限定于上述 WSL2 环境与 2026-12-01 实测；未实测的 Linux 发行版或原生内核不作断言。

## T26 历史回调优化候选（2026-11-17）

T26 省去用户函数回调每次分配的临时参数向量，参数值仍逐个克隆至独立参数槽。Windows 候选 B 通过 715 项 Rust release 测试、37 项公开 REPL 测试、27 项公开格式化测试及旧版全量回归。[回调优化与验证](docs/reports/T26-R304-callback-experiments.md)

在本机单次正式窗口，独立复算确认 R304 原 19 条固定绝对线全部通过。`struct_ops 8000` 的中位耗时由原基线 89.4598 ms 降至 17.5651 ms，约下降 80.37%。本窗口计入启动、解析、I/O 和执行，未测峰值内存。[R304 独立审计](docs/reports/T26-independent-verification.md)

候选 B 为 1119232 字节，SHA256 `7a14421320bc93d460d3be9abf48aa89b9c8091f7c6fc928ee11e860e52aa8ef`。本轮交付候选归档，无正式发布或新标签。[候选快照](benchmarks/t26/results/candidate-snapshot.zip)

## T22 Windows REPL 中文控制台验证（2026-11-14）

T20 留下的普通 Windows 控制台中文验证现已完成。同一 T21 候选在 CP437、CP936、CP65001 下通过 15/15 项独立检查，覆盖 BMP 中文输入、回显和错误诊断。六组 ConPTY 对照与管道的独立 UTF-8 字节记录支持该结论。特殊的只写 `CONOUT$` 重定向在 CP437 和 CP936 仍可能乱码。Emoji 控制台显示本轮未验收。[独立验证](docs/reports/T22-independent-verification.md) · [ConPTY 对照](docs/reports/T22-tooling.md) · [管道证据](docs/reports/T22-pipe-evidence/manifest.json) · [REPL 指南](docs/guide/repl.md)

仍使用 T21 候选，R304 仍开放。

## T21 保真空白格式化（2026-11-13）

运行 `dist\lfz.exe fmt FILE` 会把格式化结果写到 stdout，输入文件保持原样。命令将顶层代码行首 Tab 等列替换为空格，并清理可安全删除的代码行尾空白。注释、字符串及插值、数字原写法、BOM、`#42` 和换行序列都保留。格式化只校验当前文件，无需读取模块依赖。旧式裸 `fmt` 文件调用仍按原规则处理。[格式化指南](docs/guide/formatting.md)

Windows 候选 `76ac4cb51fe8ff1a67cd697540e483f50759e4fd67dce00636781481d492f11e`（1117184 字节）通过独立 715 项 Rust 测试、23 项自编见证和全部旧回归（含 REPL 37 项）。公开 27 项与人类指南 2 项也通过。192 个库内样本中，173 个合法输入的输出与原件一致且幂等，19 个拒绝样本输出诊断且 stdout 为空。旧版对照可用 T20 候选 ZIP 内的 exe，或本地 `Temp/T21-release/lfz-T20-a545d0.exe`。[独立验收](docs/reports/T21-independent-verification.md) · [候选指纹](docs/reports/T21-release-evidence/archive-verification.json)

T21 历史交付为 1.4.0 候选，无新性能窗口或正式标签。中文终端渲染的后续结果见上方 T22。

## T20 历史交互式 REPL 与 Agent v3（2026-11-11）

运行 `dist\lfz.exe repl` 可逐段执行 LFZ。变量和函数跨输入段保留，诊断标出实际来源 `<repl:N>`，出错后仍可继续输入。失败前已发生的副作用会保留。用 `:reset` 清空会话，用 `:quit` 退出。会话曾出错时退出码为 2，重置定义也会保留这个退出状态。当前 REPL 有输入和会话容量限制，`import/export` 请用脚本入口。多行输入、共享 stdin 和限额见[REPL 指南](docs/guide/repl.md)，[JSONdesk](app/T20-REPL-JSONDESK.md)提供交互示例。

Windows 候选 `a545d0c294eb85276abc5556f297434806ea1def598192ee664593550c579a3c`（1100800 字节）通过独立验收，包括 705 项 Rust 测试、37 项公开 REPL 测试和全部旧回归。应用 6 项、人指南 16 项及 AI 指南 8 项为作者实跑，原始结果经独立核对。真实 Windows 终端已验证英文提示与退出行为，中文渲染待验。[独立验收](docs/reports/T20-independent-verification.md) · [产物与归档指纹](docs/reports/T20-release-evidence/archive-verification.json)

Agent v3 首次封存提交认证 4/4，功能 27/27、源码 4/4、协议 4/4。独立审阅核对了 29/29 条真实产品进程记录，四题会话均为 `gpt-6.1-sol`、`medium`。冻结任务包另有四份参考通过、八份负控制预期拒绝、九项预算控制通过。v3 使用新题，历史 v2 八题按原报告保留。[v3 独立评分](docs/reports/T20-agent-v3-verification.md) · [冻结任务包清单](docs/validation/agent-benchmark-v3/v3-t20-r01/manifest.frozen.json)

现有 AST 会丢失注释与部分原始写法，[格式化器评估](docs/reports/T20-formatter-assessment.md)据此暂缓生产实现。当前为 1.4.0 候选，R304 仍开放，T20 未开启性能窗口或打正式标签。

## T19 历史有界逐行文件候选（2026-11-04）

T19 候选有 76 个内置函数和 13 类错误，新增 `forEachLine(callback,maxLineBytes,path)` 流式处理普通 UTF-8 文件和 JSONL。回调以 `line,lineNo` 调用，固定解析闭包与可变 text cell 可避免逐行创建闭包带来的元数据增长。任意用户回调仍可能额外分配或积累结果。

最终候选1041920B、SHA256 `5d2219f88db8b3196cac259941fc0a8a3b489ef03519bc7e20415f8edf6388e5`，[精确归档](docs/reports/T19-release-evidence/build.json)包含递归24源码、Cargo、测试及exe。[独立报告](docs/reports/T19-independent-verification.md)功能PASS：684 harness、旧全部回归、公开47、jsonlstream14、自编8；人指南42次check/run、AI45为作者实跑，独立文档/规模审计结果以报告最终段为准。

[唯一正式规模窗口](docs/reports/T19-performance.md)window01共42样本=7预热+35正式，全部输出与hash正确，没有失败择窗重跑。固定聚合驱动下10/100/300MiB流式峰值WS约6.5MiB，10MiB整文件基线约34.9MiB；300MiB LFZ中位9.335709s、Python6.244406s，LFZ约慢49.5%，**不能称吞吐领先或R304达标**。独立实际解析100MiB输入675779行并重算SHA与聚合oracle通过。warm-cache、OS峰值工作集与处理墙时口径见报告，不是物理磁盘速度或任意脚本恒定内存证明。

[逐行指南](docs/guide/line-processing.md)说明UTF8/CRLF/BOM/EOF和提前停止、行字节上限、attempt/global终止；[应用](app/T19-JSONLSTREAM.md)示范坏记录继续处理。普通文件检查存在TOCTOU，读取可能阻塞，协作终止不能强制中断native读取；RAII释放执行关闭但无法报告OS close失败，不承诺事务/权限沙箱或硬实时。

所有新oracle/driver初版、515-1故障与固定闭包改进、初始独立失败均保留。大input只在项目Temp，不进入Git或发布ZIP。R304仍OPEN，原门槛不改，候选非正式发布、不打tag。用户仅授权本轮交付后停止，不T20、不重建automation，其余计划未实施。以下HTTP等为历史指纹记录。

## T18-B 历史Windows HTTP候选（绑定18d328）

T18-B 历史候选为 1.4.0、75内置/13错误类，新增`httpRequest(method,url,headers,body,timeoutMs,maxResponseBytes)`，默认禁用，仅本次run的`--allow-http`显式授权；与子进程权限独立。Windows WinHTTP后端已验，非Windows受控Unsupported。HTTP状态404/500是正常响应，调用者检查status；不自动重定向、代理、cookie回发、认证或应用重试。

最终产物1029120B，SHA256 `18d328d9e48780f8e6ae638f9ad24f53186d94f2207ca24da8928cbbba0d0916`；[递归源码/测试/exe归档](docs/reports/T18-B-release-evidence/build.json)冻结28成员。[最终独立报告](docs/reports/T18-B-independent-verification.md)：667 harness、HTTP公开49、httpplan7、独立请求11以及全部旧回归通过；人指南21/AI25分别为作者实跑，不虚增独立计数。首4normal及补充40真实race、失败和修复过程均保留证据。

响应限额是**完整WinHTTP API头文本UTF8字节+body原始字节**，不是wire/TLS/chunk framing限额；两者及有界scratch也不是进程总内存上限。严格UTF8响应、全局取消/deadline穿透attempt、局部timeout可恢复，清理有诊断门禁。系统默认证书验证不关闭；本地自签拒绝只有审计证据，**未验证可信TLS成功**，不声称公网HTTPS已验。详见[HTTP指南](docs/guide/http.md)与[应用](app/T18-B-HTTPPLAN.md)。

默认AI17/25中的8项WinHTTP12029、同字节正常OS许可25/25、TLS首config失败、首normal/race及其它历史原始材料均保留，不改写为一次通过；临时TLS私钥不入源码/发布归档。R304OPEN，无本批性能窗口，候选非正式发布、不打tag。仅完成用户授权B收口，不进入T19，不重建已删除自动化；其余计划未实施。以下A/T17是历史指纹记录。

## T18-A 历史Windows受控子进程候选（绑定409371）

T18-A 历史候选为 1.4.0、74内置/13错误类，新增`exec(argv, timeoutMs, maxOutputBytes)`，默认禁用，仅显式`--allow-process`启用本session能力。只接受显式绝对.exe，不搜索PATH或隐式拼shell；用户仍可显式选择shell，不视为安全沙箱。Windows后端已验收，非Windows受控Unsupported，不声称跨平台已实现。

最终快照984064B、SHA256 `4093714b2dc61bb72dbc4f43db67a798a9bcaf152ad33a11d4d7457d1f7d9c86`，[递归源码/测试/exe归档](docs/reports/T18-A-release-evidence/build.json)冻结26成员，包含Windows后端及fixture源码。[最终独立验收](docs/reports/T18-A-independent-verification.md)追加PASS：649 harness、公开45、toolplan7、自编真实进程12、旧全部回归（含T17公开134/预算app40、C公开29/app33）通过；人指南22/AI26为分列作者实跑。

详见[子进程指南](docs/guide/subprocess.md)及[工具计划应用](app/T18-A-TOOLPLAN.md)。输出按两流合并原始字节限额、严格UTF8，局部timeout可被attempt恢复，全局deadline/取消仍穿透；Windows Job与显式清理不等于权限隔离或硬实时保障。执行继承host环境/cwd、stdin为EOF，不提供任意env/cwd/stdin配置。真实资源关闭错误诊断不会伪装为成功。

默认受限环境的C0000008/权限失败、E5阶段Close修正、NUL新oracle首次失败及全部原始证据均保留，不改写为一次通过。R304仍OPEN，无本轮性能计时，候选非正式发布、不打tag。**按用户要求本轮到此停止，不启动HTTP或其它后继设计/源码；其余计划未实施。** 最终提交/推送与停止自动化由主会话确认实际回执。以下T17/C为历史指纹记录。

## T17 历史协作式执行限额候选（绑定1946ab）

T17提供可选`--max-steps N`与`--timeout-ms N`，默认不限额；Rust宿主另可注入取消token。步数按实际stmt/expr入口计，模块初始化、函数和回调共享会话余量；执行终止为新增第13类ExecutionLimitError，不能被attempt吞掉，既有副作用不回滚。

当前快照943104B、SHA256 `1946ab9ca5162d68f83a9d098424bd0bafdf6feadc6ea90527e0db9e1db12c45`，[精确源码/测试/exe归档](docs/reports/T17-release-evidence/build.json)已封存。[最终独立报告](docs/reports/T17-independent-verification.md)后续追加PASS：624 harness、最终公开134、预算应用40、自编14，以及旧全回归和C公开29/应用33通过。指南32/AI38为作者实跑，并经独立SHA审计，不冒称独立逐例重跑。首次121/122矩阵与CONCERNS、oracle订正及全部原始失败记录均保留，不重写历史结论。

```powershell
./dist/lfz.exe check --json job.lfz
./dist/lfz.exe --max-steps 10000 --timeout-ms 1000 run job.lfz -- '输入'
```

限额只在求值节点边界协作检查，native计算或阻塞IO内部不强制中断；timeout不含读取/解析/构图，不是内存/权限沙箱、CPU配额或硬实时保障。check/test/help/version不接受限额，参数及CODE/argv保护规则见[限额指南](docs/guide/execution-limits.md)。R304仍OPEN，无本批性能计时，候选非正式发布、不打tag；后继T18活动实现不属于本冻结验收。以下C/B为历史指纹。

## T16-C 历史模块执行候选（绑定cdedc9）

C已实现模块初始化/执行、定义模块中的函数与闭包查名、跨文件错误来源及模块化应用，先完成B静态图检查再初始化依赖。当前C快照1.4.0、902656B、SHA256 `cdedc9b980aa207b28bf895ef95ce76fde18e47ef758c19c187b3f9c2da08006`；[精确源码、测试和exe归档](docs/reports/T16-C-release-evidence/build.json)冻结24项，后继活动源码不能冒用为C验收输入。

[最终独立报告](docs/reports/T16-C-independent-verification.md)：599 release harness、公开29、四文件JSONL应用33、自编真实模块15、旧attempt13/check117/CLI91含178/app37+11/jsonbatch38/JSON140全部PASS；人类指南11/AI示例18为分列作者实跑，不虚增独立数。模块缓存仅在本次session内，共享依赖只初始化一次；模块函数和逃逸闭包在定义模块查名，失败来源与trace使用真实文件。CLI check仍只做图检查，不运行初始化。

模块写法与边界见[模块指南](docs/guide/modules.md)、[应用](app/T16-JSONBATCH-MODULES.md)及spec §21。T17 §22仅冻结后继设计，本C没有预算执行功能或资源隔离承诺。R304OPEN，无本轮性能计时、非正式发布，不打tag；不拿B/C功能通过代替效率门槛。以下B/A为历史指纹记录。

## T16-B 历史非执行模块图检查候选（绑定8ea375）

B提供import/export声明解析与静态依赖图检查，**仅graph check，不初始化或执行模块**。C执行层§21是后继设计，不属于B已验收能力；后续活动源码可能进入C，实现版本须按独立指纹区分。

B快照1.4.0、859136B、SHA256 `8ea375dcd08098ef61d040a57a7b1ad28a28c2fdc25a5ca4921a75b728944480`，[精确18源码/2Cargo/exe归档](docs/reports/T16-B-release-evidence/build.json)保全21成员，不含C设计文档。已落盘最终独立验收报告确认：584 harness、公开38、旧attempt13/check117/CLI91含178/app37+11/jsonbatch38/JSON140，另18独立模块进程PASS；见[独立报告](docs/reports/T16-B-independent-verification.md)。默认受限环境canonicalize失败及作者控制记录保留，不能把失败环境结果冒充通过。

模块图验证遵循[§20契约](docs/reports/T16-B-design.md)，图错误与来源归属不等于模块已经运行。73内置保持，旧T15 Result与CLI无模块路径保持。R304OPEN，无本批性能计时、不打正式标签；旧v2及原始测试不改。下文A/T15均属历史指纹。

## T16-A 历史来源身份基础候选（绑定65a29）

本批只提供Rust侧来源元数据、错误来源载荷与函数定义模块身份基础，**尚无import/export解析、模块加载或模块执行**。现CLI、T15 Result/error/trace字段及73内置保持；不是已经可用的模块系统。

当前target/dist为1.4.0候选，783872B，SHA256 `65a29eaea54f32d1d2b404f22aed09389c3ffa71e6a81acb8fa6351d32fa42b7`，[源码与产物指纹](docs/reports/T16-A-release-evidence/build.json)已保全。[最终独立验收](docs/reports/T16-A-independent-verification.md)已通过：562 release harness、attempt13、check117、旧CLI91（含178官方黑盒）、旧应用37+11、jsonbatch38、旧JSON/argv140及新Rust API witness编译/执行全部PASS。另16程序×2模式=32组、64进程的新旧差分逐字节一致，源码/Cargo测前后指纹一致。本批没有新增LFZ语法或CLI行为。Rust witness首次默认LTO链接配置不匹配的失败日志保留，按现有库匹配编译参数后通过，不冒称产品运行缺陷。

Rust库使用者注意：公开`UserFn`新增`home_module`字段，手写结构体构造须迁移；旧Span、LzError、TraceFrame、Loaded与Program形状保持。SourceId/ModuleId分域，来源表是可选元数据，不会自动读文件、规范化路径或切换globals。见[设计](docs/reports/T16-A-design.md)和[契约§19](docs/spec/interface-contract.md)。

R304仍OPEN，无本批性能计时，不打正式标签、不移动旧标签与v2冻结材料。后继T16-B设计草案不是已实现能力；以下T15/T14为历史候选记录。

## T15 历史受控错误恢复候选（绑定1a5a）

T15 历史记录：当时项目内解释器为 1.4.0 候选，**73内置**，新增`attempt(f)`；target/dist均782848B，SHA256 `1a5a3d1c650440929bb599961763573def8b56d33811a8f266688246ac63dd6c`。[构建指纹](docs/reports/T15-release-evidence/build.json)保全当时源码/Cargo与精确产物。[最终独立功能验收](docs/reports/T15-independent-verification.md)已通过：549 release harness、178官方黑盒（包含在旧CLI91 full内）、attempt公开13、check117、旧应用37+11、新jsonbatch38、旧JSON/argv140及额外38独立进程全部PASS。人类指南20/20、AI示例25/25为各作者实跑结果，与独立验收分列，不累加重叠用例。

`attempt`接收零参数函数并调用一次，返回`ok/value/error`三字段struct；成功nil与失败有明确区分。仅恢复规定的业务错误及整数越界，保留完整错误消息、位置和traceback。语法/前导错误、递归超限、容量溢出及宿主panic/abort/分配失败不被捕获；参数求值及attempt自身校验在恢复边界之外。它不回滚已发生的容器/cell修改、文件写入、输出或随机状态，不是事务或资源隔离。详见[契约§18](docs/spec/semantics.md)与[实现](docs/reports/T15-runtime.md)。

```lfz
#42
let result = attempt(fn() { jsonParse("bad JSON") })
print(result.ok)
```

[jsonbatch](app/T15-JSONBATCH.md)演示good/bad/good JSONL记录继续处理、按输入顺序输出错误数据；IO与资源边界保持原契约，输出路径别名及非原子写限制见应用说明。旧check前端检查仍不执行attempt回调。

R-304仍OPEN，本轮不做T15性能计时，不把T12/T13旧成绩当当前二进制测量。仍是功能候选、非正式发布，不打v1.4.0标签，不移动旧标签与v2冻结材料。T13两项生产优化已拒收，失败证据保留。下文T14/T12数据均是各自指纹的历史记录。

## T14 历史非执行前端检查候选（绑定83f56）

T14 历史记录：当时 `dist/lfz.exe` 为1.4.0候选、774656B，SHA256 `83f56a194e216862c45377f4c3971b085744a7ba2363163e1edac6af5e85ac79`；[构建来源与源码指纹](docs/reports/T14-release-evidence/build.json)已保全。[最终独立验收](docs/reports/T14-independent-verification.md)已通过：542项release测试、新check公开117/117、旧CLI91/91（内含166官方黑盒）、应用37+11、旧独立140及本轮自编57见证全部PASS。人类指南27/27、AI示例27/27作者实跑通过；作者证据与独立验证分别记录，不合并虚增计数。

```powershell
./dist/lfz.exe check examples/hello.lfz
./dist/lfz.exe check -e 'print(1 / 0)'
./dist/lfz.exe --json check -e 'print(1 / 0)'
# {"ok":true,"mode":"check","executed":false}
```

`check FILE`、`check -e CODE`、`check -`只执行加载、词法、语法和现有AST深度检查，不运行代码。普通成功双流空，失败退出2；机器结果明确`executed:false`。检查成功不代表名字、类型、参数个数、IO路径或实际执行正确，也不是资源隔离机制。它与LFZ内置`check(condition)`不同，且不接受`--`脚本参数。详见[契约§17](docs/spec/syntax.md)、[实现证据](docs/reports/T14-tooling.md)、[公开验收](docs/reports/T14-blackbox.md)、[指南](docs/reports/T14-guide-evidence.md)及[AI示例](docs/reports/T14-skill-evidence.md)。公开验收首次116/117的非法UTF8文件oracle错误按既有spec订正，首次证据保留，没有修改产品或降低旧测试要求。

T13两项省分配生产优化因唯一性能窗口有回归而拒收，已恢复T12生产行为，仅保留新增回归测试。其9cda候选、16源码/Cargo/exe和全部失败证据已[独立封存](docs/reports/T13-release-evidence/candidate-snapshot.json)，[性能结果](docs/reports/T13-performance.md)为15 PASS/2 ENV/2 FAIL，R-304仍OPEN。T14不另开性能窗口，不能把T13结果当作83f新二进制的性能成绩。本轮仍是功能候选，非正式发布，不创建v1.4.0标签、不移动v1.3.0；旧v2基线和原始材料保持不变。

## T12 历史候选工作快照（以下计数绑定47ED，不代表当前T14）

T12 历史工作快照为 **1.4.0 候选、72 内置，非正式发布**；当时不创建 `v1.4.0` 标签，旧 `v1.3.0` 不移动。最终47ED二进制的功能已独立复验通过：522项Rust release、166项黑盒、91项进程检查、应用37+11项、140个自编witness，另16个旧新差分覆盖8类while范围，stdout/stderr/exit逐字节一致。R-304 保持开放：19 项原绝对性能线中 15 项达线、3 项环境不确定、1 项未通过。源码和完整成功/失败证据可作为候选 checkpoint 提交保存，不代表整体效率或正式版本验收完成。

- `argv()` 与 `--` 脚本参数，支持空字符串、Unicode 和字面量选项；`-e CODE`、stdin 源码入口方便 Agent 直接执行片段。
- `jsonParse` / `jsonStringify`：精确 i64、有限浮点、Unicode、严格重复键检查、有界深度和环拒绝；struct 数据面按 UTF-8 键序输出确定性 JSON。
- [jsonflow](app/README.md)：用配置和参数驱动 JSON 筛选、字段投影及结果文件；[sortviz](app/README.md) 新增规模、种子与帧显示参数，默认输出与旧版一致。
- [T12 黑盒](docs/reports/T12-blackbox.md)、[应用验证](docs/reports/T12-app.md)、[人类指南](docs/reports/T12-guide-evidence.md)、[AI 指南](docs/reports/T12-skill-evidence.md)及[性能报告](docs/reports/T12-performance.md)分别保留证据。功能结果不替代性能门槛，最终验收与交付状态以项目状态和最终报告为准。

## 课程阶段记录（历史里程碑，当前T14以本页顶部为准）
| 阶段 | 内容 | 状态 |
| -- | -- | -- |
| P0 | 团队就绪（脚手架通过 S1–S5） | ✅ 已完成 |
| P0.5 | 版本基线（git init + 初始提交 + `v0.1.0` 标签） | ✅ 已完成 |
| P2 | 语言设计（`docs/spec/` v1 三件套冻结，D-016） | ✅ 已完成 · 里程碑 **`v0.2.0`** |
| P3 | 解释器核心（loader / lexer / ast / parser / evaluator / builtins(72) / CLI） | ✅ 已完成 |
| P4 | 工具链（CLI、一键测试 runner、打包脚本） | ✅ 已完成 |
| P5 | 黑盒测试集（35 正向 + 130 负例 + 1 豁免，共 166 用例；覆盖矩阵） | ✅ 已完成 · 里程碑 **`v0.3-tested`** |
| P6 | 性能基准（LFZ vs Python，预热 + 多轮 + 中位数） | ✅ 已完成 |
| P7 | 文档（人类手册 5 篇 + AI 指南 / skill） | ✅ 已完成 |
| P8 | 应用（`app/sortviz.lfz` P8 时 362 行；当前 370 行，5 算法；JSON 数据脚本 jsonflow） | ✅ 已完成 · 里程碑 **`v0.4-app`** |
| P9 | 独立验收（交付物级，verifier） | ✅ 已完成 · 结论 **CONCERNS（无阻塞）** |
| P10 | 交付完整性（README 刷新 + 交付清单核对 + 提交） | ✅ 已完成 · 里程碑 **`v1.2.1`** |

> **本 README 由 release-manager 在每个阶段里程碑实时更新**，以反映最新交付状态、Git 基线与版本标签。

## 当前 V2.0.1 发布物验证

| 项 | 命令/来源 | 结果 |
| -- | -- | -- |
| 版本 | `dist\lfz.exe --version` | `lfz 2.0.1`（exit 0） |
| dist | `dist\lfz.exe` | **1,485,824 B**，SHA-256 `e53ab45077573630e371fbc21ca70caf47ceb4a5ead80c9a1091ed2e477349d2`；runner 通道分离修复（语义未变） |
| Rust 回归 | 便携 rustc/cargo 1.100.1（2026-12-07） | **841/841**（并行、串行各一遍；V2.0.0 为 825，+16 项 runner 回归；构成 lib 621 / main 74 / cli 32 / test_runner 22 等，详见独立复核 §4） |
| 黑盒 | `dist\lfz.exe test` | **248/248**，exit 0（两轮逐字节一致；与候选 02 基线逐条 0 差异） |
| 性能 | R304 重建基线窗（2026-12-06，V2.0.0 窗口） | **OPEN，18/19**（`numeric_loop 10000` FAIL）；启动 4.47×、14/18 更快；独立复算一致。V2.0.1 未重跑性能 |
| 标签 | `git tag` | annotated `v2.0.1`（对象 `a680eec05792291c33b227350809d5148c262508`，peel `25df254`）；历史 `v2.0.0`（对象 `2a74af32…`，peel `e9b4519`） |

> 发布复跑见 [v2.0.1 release evidence](docs/reports/V2-release-evidence/v2.0.1/README.md)；runner 修复见 [独立复核](docs/reports/runner-fix-independent-review.md)；详细验收见 [V2 最终验收](docs/reports/V2-final-verification.md)、[V2 重建/跨平台独立复核](docs/reports/V2-rebuild-independent-review.md)、[R304 2026-12-06 窗口](docs/reports/R304-window-20261206.md) 与[独立复核](docs/reports/R304-window-20261206-independent-review.md)。

> **诚实边界（2026-12-07 更新）**：① Windows Rust 回归已用便携工具链复跑：V2.0.0 为 825/825（§A，verifier 独立 PASS），V2.0.1 为 **841/841** 并行/串行（author 声明；verifier 独立复跑 841/841，PASS 15 / FAIL 0）；② Linux 上次复跑为 V2.0.0 的 789/789，36 项差额为 `cfg(windows)` 门禁（§B）；**V2.0.1 未重跑 Linux**，不作 841 跨平台断言；③ V2 Agent 对照已执行（4/4 会话、每会话 12/12 hidden、首跑 4/4、`field_misuse` 0；OLD/NEW 均 2/2 全对，**未观察到防错优势**，N=4 个案），verifier 独立复核 PASS；④ PPT 已导出 PDF 并逐页目检 **13/13 PASS**。R304 仍 **OPEN**，不得宣传 19/19 或全面提速。证据：[Agent 对照结果](docs/reports/V2-agent-eval-results.md) · [独立复核](docs/reports/V2-agent-eval-independent-review.md) · [PPT 目检](docs/slides/visual-check.md)。

## T12 历史功能验证（候选 47ED，非当前）
| 项 | 命令 | 实测结果 |
| -- | -- | -- |
| 构建 | `cargo build --release` | **exit 0**（仅 std；本机 rustup 路径 canonicalize 提示，不宣称零 warning） |
| Rust release 回归 | `cargo test --release` | **522 passed / 0 failed / 0 ignored**（lib 404 + main 48 + cli 28 + cli_t12 12 + test_runner 15 + unit 15） |
| 黑盒测试 | `cargo run -- test` | **166 个用例，通过 166，失败 0，错误 0**（exit 0，一个命令跑全部） |
| 端到端 | `cargo run -- run examples/hello.lfz` | `Hello, LFZ!`（exit 0） |
| 应用 | `cargo run -- run app/sortviz.lfz` | exit 0；**5 算法**全部 `[校验通过]`；**T12 时 362 行；当前 370 行**，150 次排序自测无失败 |
| T12 历史候选构建 | `dist\lfz.exe`（当时） | **759808 B**（`lfz 1.4.0`，release opt-level=2）；**历史记录，非当前发布物** |

> **T11 / v1.3.0 历史发布基线**：当轮已实现 15 个新内置（总计 69）与 `range(lo, hi)`，含获用户追认的 `readFile` / `writeFile` / `appendFile`。独立定向验证 74/74，runner 干净工作目录 130/130；详见 [T11-v11-reverification.md](docs/reports/T11-v11-reverification.md)。用户已授权改用新八题建立 v2 基线，正式首轮结果见下方报告；历史 2/8 保留且不作跨题集提升比较。Cargo 版本仍为 1.0.1，`v1.3.0` 交付里程碑包含上述已验收实现、测试与 v2 正式首轮证据；Git 附注标签为发布凭据，解释器版本保持 1.0.1。
>
> **T11 历史产物** SHA256：`149B184E442FFBF250590431FA0AEFFAB401EAC526FAF60B4B435F620725D5AB`。`dist/` 为忽略的构建目录；可用 `scripts/build-release.ps1` 重建。构建与发布版黑盒原始证据见 [T11-v11-release-evidence/](docs/reports/T11-v11-release-evidence/)。
候选 SHA256：`47ED2BFE2A2694B11BD611172CFCF0000D0BFC58E3B9BD809CA95F066DD0261F`；[最终构建与522项日志](docs/reports/T12-release-evidence/final-opt2/build-final.json)绑定 Cargo、profile 和源码哈希。profile 采用实测的体积/启动取舍 `opt-level=2`，保留 LTO、单 codegen 与 strip；不能将多项优化的全部效果单独归因于字段索引。

[性能报告](docs/reports/T12-performance.md)披露同期同路径：结构体8000键 93.431→21.198ms（耗时约减少77.3%），500k数值循环104.940→90.804ms；startup 16.287ms在原16.307ms线内、余量很小。string_map8000项22.691ms高于原22.521ms线；另外3项因同期旧版也超参考而标环境不确定，均不算通过。部分负载即使在绝对线内仍比同期旧版慢，完整原始值和失败记录保留。

## 交付物索引（8 项）
| # | 交付物 | 位置 | 评分项 |
| -- | -- | -- | -- |
| 1 | LFZ 语法规则文档 | `docs/spec/`（syntax / semantics / interface-contract；V2 增量见 `V2-contract.md`） | — |
| 2 | LFZ 解释器源程序 | `src/`（**26 个 `.rs`** 文件，Rust 仅 std；2026-12-06 实测） | 1（20 分） |
| 3 | LFZ 完整黑盒测试集 | `tests/`（**248 用例** = `tests/lfz` 47（含 3 个 `attach`）+ `tests/csv` 29 + `cases.json` 172 条 fixture 用例；`coverage-matrix.md` + `REPORT.md`） | 2（20 分） |
| 4 | LFZ 性能测试报告 | `benchmarks/` + `docs/reports/performance.md` + `V2-python-comparison-fresh.md` + `R304-window-20261206.md`（+ 独立复核） | 3（10 分） |
| 5 | 开发指南（人 + AI） | `docs/guide/` + `docs/guide/ai/` + `.opencode/skills/lfz-programming/` + 语法教学网页 `docs/tutorial/lfz-tutorial.html`（单文件离线；**42 例已在 V2.0.1 复验**） | 4（20 分） |
| 6 | 应用源代码 + 开发记录 | `app/sortviz.lfz`（**370 行**，`wc -l` 实测；5 算法；2026-12-06）+ `app/jsonflow.lfz` + `app/DEV_RECORD.md` | 5（30 分） |
| 7 | Git 历史记录 | `.git/`（仓库历史 + 版本标签） | — |
| 8 | 系统介绍 PPT | `docs/slides/`（`LFZ-defense.pptx` **13 页（10 分钟版）** + `LFZ-defense.pdf` 同名 13 页（**已导出，398,277 B**）+ `demo-script.md` + `qa-prep.md` + `acceptance-outline.md` + `visual-check.md`（**逐页目检 13/13 PASS**）；含 V2 调试范围/enum/switch/命名实参、R304 OPEN 与诚实边界） | — |

## 验收与证据
| 证据 | 位置 |
| -- | -- |
| v2.0.1 发布复跑（dist 切换、黑盒 248/248 两轮逐字节、与 golden 相同） | [v2.0.1 release evidence](docs/reports/V2-release-evidence/v2.0.1/README.md)（2026-12-07） |
| runner 通道分离修复独立复核（Rust 841/841 并行/串行、黑盒 248/248 两轮、旧 229 零回归；PASS 15 / FAIL 0） | [runner 修复独立复核](docs/reports/runner-fix-independent-review.md)（2026-12-07） |
| 教程网页 42 例 V2.0.1 复验（exit 与 stdout/stderr SHA-256 与 V2.0.0 逐项一致） | [教程示例证据](docs/tutorial/evidence.md) §7（2026-12-07） |
| V2 人类向指南示例（V2.0.0 / 候选 02，命令/stdout/exit/SHA） | [V2 人类向指南证据](docs/reports/V2-human-guide-evidence.md)（2026-12-04） |
| T30 记录解构与 CSV 人类指南示例（T30 候选 → 候选 02，命令/stdout/exit/SHA） | [T30 人类指南证据](docs/reports/T30-human-guide-evidence.md)（2026-12-03） |
| V2 重建 / 跨平台证据独立复核（Windows 825 复跑 §A（V2.0.0）、Linux 789 复跑 §B，双 PASS） | [V2 重建独立复核](docs/reports/V2-rebuild-independent-review.md)（2026-12-06） |
| V2 Agent 对照结果与独立复核（4/4 会话、12/12 hidden、首跑 4/4、`field_misuse` 0；未观察到防错优势，N=4） | [对照结果](docs/reports/V2-agent-eval-results.md)、[独立复核](docs/reports/V2-agent-eval-independent-review.md)（2026-12-06） |
| V2 Python 对照 fresh（18/18 一致、启动 4.47×、14/18 更快） | [V2 Python 对照（fresh）](docs/reports/V2-python-comparison-fresh.md)（2026-12-06） |
| R304 重建基线窗 18/19（`numeric_loop 10000` FAIL，R304 OPEN）+ 独立复算 | [窗口报告](docs/reports/R304-window-20261206.md)、[独立复核](docs/reports/R304-window-20261206-independent-review.md)（2026-12-06） |
| PPT 视觉目检（13 页逐页，13/13 PASS；PDF 已导出） | [PPT 目检记录](docs/slides/visual-check.md)（2026-12-06） |
| Linux 兼容性实测（WSL2 Ubuntu 24.04：2026-12-01 T29 基线 693/726 Rust、182 黑盒；2026-12-06 V2 复跑 789/789 Rust、248 黑盒零差异、sortviz、exec/http Unsupported） | [Linux 兼容性报告](docs/reports/linux-compatibility.md)（2026-12-01，末节 2026-12-06 补记） |
| T29 候选独立验收与性能证据 | [独立验收](docs/reports/T29-independent-verification.md)、[回调帧实现与实测](docs/reports/T29-callback-frames.md) |
| T12 最终47ED独立功能验收（不含效率通过结论） | [独立报告](docs/reports/T12-independent-verification.md)、[最终原始材料](docs/reports/T12-independent-final/)；522/166/91、应用37+11、140witness、16旧新while差分 |
| T12 应用、指南与构建 | [应用 37+11 项](docs/reports/T12-app.md)、[人类指南 35 代码块+10 探针](docs/reports/T12-guide-evidence.md)、[AI 30 探针](docs/reports/T12-skill-evidence.md)、[最终候选构建证据](docs/reports/T12-release-evidence/final-opt2/build-final.json) |
| T12 性能（R-304 未过门槛）与待发布计划 | [性能报告](docs/reports/T12-performance.md)、[发布准备](docs/reports/T12-release-plan.md) |
| P3 解释器核心验收（rev.3 终验 **PASS**，缺陷闭环 10/10，新增回归 0） | [`docs/reports/P3-verification.md`](docs/reports/P3-verification.md) |
| P9 交付物级独立验收（8 项逐项实跑，**CONCERNS（无阻塞）**） | [`docs/reports/P9-verification.md`](docs/reports/P9-verification.md) |
| 黑盒测试报告（覆盖矩阵说明 + 已知偏差自认） | [`tests/REPORT.md`](tests/REPORT.md) |
| 交付完整性核对报告（对照 8 项，≥3 轮） | [`docs/reports/delivery-checklist.md`](docs/reports/delivery-checklist.md) |
| 项目状态检查 | [`docs/reports/status-check.md`](docs/reports/status-check.md) |
| T11 规范符合性审计 A（词法 / 文法 / 解析 / 5 特色，79 条款） | [`docs/reports/conformance-A-syntax.md`](docs/reports/conformance-A-syntax.md) |
| T11 规范符合性审计 B（求值语义 / 错误模型，28 条款） | [`docs/reports/conformance-B-semantics.md`](docs/reports/conformance-B-semantics.md) |
| T11 规范符合性审计 C（内置 54 / loader / runner 契约 / CLI，50 条款） | [`docs/reports/conformance-C-builtins-cli.md`](docs/reports/conformance-C-builtins-cli.md) |
| T11 修复批次全量复验（37 条款含子项 + 2 补充，**PASS 39 / FAIL 0**） | [`docs/reports/T11-reverification.md`](docs/reports/T11-reverification.md) |
| T11 特性缺口审计（IN 7 项 / OUT 18 项 / P0 文档 7 条） | [`.opencode/team/FEATURE-AUDIT.md`](.opencode/team/FEATURE-AUDIT.md) |
| T11 前置 skill 盲测（8 题零上下文 agent，通过 2/8） | [`docs/reports/blind-test/`](docs/reports/blind-test/) |
| LFZ Agent 编程基准 v2（冻结新八题任务与验收工具） | [`docs/validation/agent-benchmark-v2/TASKS.md`](docs/validation/agent-benchmark-v2/TASKS.md) |
| v2 正式首轮独立验收（8/8 整题，131/131 功能用例；源码及协议审查 PASS） | [`v2-20261024-r01/REVIEW.md`](docs/reports/agent-benchmark-v2/v2-20261024-r01/REVIEW.md) |

> 正式首轮 `v2-20261024-r01` 使用 8 个独立无历史 Agent 会话，模型记录为 `gpt-6.1-sol / medium`；[认证结果](docs/reports/agent-benchmark-v2/v2-20261024-r01/certified-results.json)为 **8/8 整题、131/131 功能用例**，8 份源码约束及协议均经独立审查。学生共 9 次 LFZ 自调，各题首次自调均 exit 0（8/8）；这是学生自选测试的过程辅指标，不代表首跑就通过冻结验收。隔离限于分题无历史派发、提示词约束和已记录工具动作审计，未实施 OS 隔离。本轮建立新基线，不与历史 2/8 直接比较或计算提升比例；[原始字节归档](docs/reports/agent-benchmark-v2/v2-20261024-r01/raw-inputs-submissions.zip)保留输入与提交证据。
> P3 复核夹具与命令原文见 [`docs/reports/fixtures-p3-rev3/`](docs/reports/fixtures-p3-rev3/)。
> P9 报告同时记录 2 项非阻塞遗留（`bug-20260927-01`：`s["k"]()` 未绑定 `self`；`obs-01`：README 陈旧），本 README 刷新即闭合 `obs-01`。
> T11 复验裁定 `bug-20260927-02`（`lfz test --json` stdout 非单行）**不成立 → 关闭**（当前源码同源构建下 stdout 恒为单个 JSON）；复验证据见 [`docs/reports/T11-reverification.md`](docs/reports/T11-reverification.md)。

## 版本里程碑
| 标签 | 对应阶段 | 说明 |
| -- | -- | -- |
| `v0.1.0` | P0.5 | 项目脚手架 + 团队宪法 + 冻结 v1 语言规范 |
| `v0.2.0` | P2/P3 | 语言设计冻结 + 解释器核心实现 |
| `v0.3-tested` | P5 | 黑盒测试集完成（54 内置覆盖 + 覆盖矩阵） |
| `v0.4-app` | P8 | 排序算法可视化应用（341 行，5 算法）+ 开发记录 |
| `v1.0-final` | P9/P10 | 最终交付（LFZ v1）：规范冻结 + 解释器（445 单测全绿）+ 黑盒集（85 用例全绿）+ 性能报告 + 人/AI 指南 + 341 行排序可视化应用 + Git 历史 + 答辩 PPT |
| `v1.1.0` | P4.4 | 打包：裸文件调用 `lfz <file>`、release profile（lto/strip）、自包含 `dist/lfz.exe` + 构建/安装脚本 |
| `v1.2.0` | P7 | `lfz-programming` skill 包：5 步 Agent 工作流、错误→修复映射、安装 README、需求追溯、4 个实测程序 |
| `v1.2.1` | T11 | 修复批次收口：6 条 ADR（`repeat`/`range` 容量溢出统一 `OverflowError`、`PARSE_DEPTH_LIMIT=1000`、`AST_DEPTH_LIMIT=10000`、§9.2 样例订正、`float` 显示口径、零帧错误渲染）+ v1 `;;`×`--json` 通道修复（v2 已废弃 `;;`，见文首迁移说明）+ 越界写 span 修复；**482 单测 / 90 黑盒全绿** |
| `v1.3.0` | T11 / Agent benchmark v2 | 15 新内置与 range 双参、文件 IO、494 Rust 测试 / 130 黑盒；v2 正式首轮 8/8 整题、131/131 功能用例与源码/协议独立审查证据；解释器仍为 1.0.1，发布以 Git 附注标签为凭据 |

> **`v1.3.0` 交付里程碑**：69 内置、494 Rust 测试与 130 黑盒，以及 v2 正式首轮 8/8 整题、131/131 功能用例的独立认证与原始证据归档；以 Git 附注标签为发布凭据。解释器版本仍为 1.0.1。历史上 `v1.0-final` 为 P10 首次终交付标签，`v1.2.1` 为 T11 修复批次里程碑。

## 团队说明
本项目由 14 名 AI 开发团队运作。团队宪法见 `AGENTS.md`；团队共享记忆（组织架构、看板、需求、决策、状态）见 `.opencode/team/`。任务入口：`task-info.md`（原始要求）、`.opencode/team/REQUIREMENTS.md`（需求矩阵）、`.opencode/team/PROJECT_STATE.md`（全局状态）。

## 快速开始

### 如何获得可运行的解释器（新克隆仓库必读）

`dist/` 是构建目录，被 `.gitignore` 排除（第 20–22 行），**新克隆的仓库里没有 `lfz.exe`**。先按下面任一途径拿到可运行解释器，再往下跑示例。

**途径 ①：下载 GitHub Releases 资产（免构建）**

到 [Releases 页面](https://github.com/NeitherTourRest/lfz-programing-language/releases/tag/v2.0.1) 下载 v2.0.1 的 `lfz.exe`，然后核对三项：

| 项 | 期望值 |
| -- | -- |
| 版本 | `lfz --version` → `lfz 2.0.1` |
| 大小 | 1,485,824 B |
| SHA-256 | `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2` |

```powershell
# 校验下载的 exe（PowerShell）
(Get-FileHash .\lfz.exe -Algorithm SHA256).Hash
# E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2
.\lfz.exe --version
# lfz 2.0.1
```

**途径 ②：本机构建（需要 Rust 1.100.1 MSVC 工具链）**

```powershell
# 1) 安装 Rust 1.100.1（MSVC；Windows 还需 Visual Studio Build Tools 的「使用 C++ 的桌面开发」）
#    安装入口：https://rustup.rs
rustc --version
# 输出应以 rustc 1.100.1 开头；版本不符请先 rustup toolchain install 1.100.1

# 2) 构建并打包（内部执行 cargo build --release，再把 target\release\lfz.exe 复制到 dist\lfz.exe）
powershell -ExecutionPolicy Bypass -File scripts\build-release.ps1
# 产物：target\release\lfz.exe；dist\lfz.exe；脚本结尾打印大小、版本与冒烟测试结果

.\dist\lfz.exe --version
# lfz 2.0.1
```

**途径 ③：本项目开发机**：`dist\lfz.exe` 与全局 PATH 已就绪，直接 `lfz --version` 即可。

> **诚实注记**
> 1. `dist/` 与 `/target/` 都不入 Git，所以 `git clone` 后不自带解释器——这是设计而非缺陷。
> 2. **clean 构建的 SHA 不可复现**：MSVC 链接会写入时间戳/GUID，两次 clean 构建可能相差约 20 字节、5 段内容不同。**验收与比对请以冻结发布物 SHA `E53AB450…49D2` 为准，不要重建后再比对 SHA**；重建物只保证 `--version` 为 `lfz 2.0.1` 且功能等价。
> 3. 无论哪种途径，`lfz --version` 必须输出 `lfz 2.0.1`；不是这个值说明拿错了版本。

```bash
# 克隆仓库
git clone https://github.com/NeitherTourRest/lfz-programing-language.git
cd lfz-programing-language

# 构建（Rust 工具链；无第三方依赖）
cargo build

# 运行 LFZ 脚本
#   注意：.lfz 文件首行必须为 #42（LFZ 头标记），否则报 CosmosAnswerError
cargo run -- run examples/hello.lfz
# 输出: Hello, LFZ!

# 裸文件调用：lfz <file> 等价于 lfz run <file>（run 子命令保留）
cargo run -- examples/hello.lfz
# 输出: Hello, LFZ!

# 把 dist\lfz.exe 加进 PATH 后，可直接按文件名调用
lfz Hello.lfz
# 输出: Hello, LFZ!

# 构建项目内开发版（自包含，含冒烟测试；最终字节数以构建证据为准）
powershell -File scripts\build-release.ps1

# 安装到用户 PATH（scripts\install-lfz.ps1 默认 dry-run，带 PATH 备份与 -Uninstall）
powershell -File scripts\install-lfz.ps1

# 运行 Rust release 测试（V2.0.1：2026-12-07 并行/串行各 841 passed / 0 failed；V2.0.0 为 825；T29 历史为 726）
cargo test --release

# Linux（WSL2 Ubuntu 24.04）用同一条命令：V2.0.0 实测 789 passed / 0 failed（2026-12-06）；T29 历史为 693
# V2.0.0 的 825 − 789 = 36 项为 cfg(windows) 门禁（lib 27 + cli_t18a 6 + cli_t18b 3）；V2.0.1 未重跑 Linux

# 运行黑盒测试集（一个命令跑全部，2026-12-07 V2.0.1 实测 248 用例；T29 历史为 182）
cargo run -- test

# 运行示例应用（排序算法可视化）
cargo run -- run app/sortviz.lfz
```

> `examples/hello.lfz` 内容：
> ```lfz
> #42
> print("Hello, LFZ!")
> ```

## Agent 数据脚本示例（T12 候选工作快照）

使用本项目构建的 `dist/lfz.exe`；已有全局安装可能仍是旧版。源码片段入口不要求 `#42`，保存为 `.lfz` 文件时仍要求首行前导。

```powershell
./dist/lfz.exe -e 'print(jsonStringify(argv()))' -- '中文' '--json' ''
# ["中文","--json",""]
'print(1 + 2)' | ./dist/lfz.exe -
# 3
New-Item -ItemType Directory -Force Temp | Out-Null
./dist/lfz.exe run app/jsonflow.lfz -- app/fixtures/t12/config.json app/fixtures/t12/input.json Temp/result.json
./dist/lfz.exe run app/sortviz.lfz -- --small 4 --big 30 --seed 7 --no-frames
```

`--json` 是解释器状态协议：stdout 为单个状态对象，程序输出转到 stderr。业务 JSON 可在普通模式调用 `print(jsonStringify(value))`。stdin 源码会读到 EOF，不能同时从同一 stdin 再读业务输入。`argv` 是本轮唯一新增可一等取值的内置；JSON 内置用作高阶回调时须由 lambda 包裹。jsonflow 输出路径须与输入、配置实际指向不同文件；其路径别名识别与非原子写入限制见应用 README。

旧 v2 首轮的题目、manifest、成绩及原始 ZIP 保持不变。开发版 skill/二进制已变化，旧 manifest 在当前开发目录中拒绝校验是预期；复现旧基线须从归档在项目 Temp 中恢复旧输入，不重写旧 manifest，不以旧 8/8 作为新版本盲测成绩。

## 趣味 Demo（`examples/demos/`）

`examples/demos/README.md` 提供 6 个可运行 demo，均用发布物 `dist\lfz.exe`（V2.0.1）运行：

| 文件 | 展示 |
| --- | --- |
| `guess_number.lfz` | 猜数字；`while`/`input`/`attempt`/`randInt`/`seed` |
| `tic_tac_toe.lfz` | 井字棋；`enum`/`switch`/数组/函数/输入校验 |
| `state_machine.lfz` | enum/switch 状态机、命名实参、`attempt`、`; … ;` 调试日志 |
| `pipeline_report.lfz` | data-last 管道、filter/map/sortBy/reduce、struct 当字典、JSON |
| `csv_report.lfz` | `csvRead`、字符串→int、分组聚合、确定性 JSON |
| `debug_scope_story.lfz` | A1 透明、`return` 穿出范围不打印、只记录数据写入 |

```powershell
dist\lfz.exe run examples\demos\guess_number.lfz
dist\lfz.exe run examples\demos\tic_tac_toe.lfz
dist\lfz.exe run examples\demos\state_machine.lfz
dist\lfz.exe run examples\demos\pipeline_report.lfz
dist\lfz.exe run examples\demos\csv_report.lfz
dist\lfz.exe run examples\demos\debug_scope_story.lfz
```

`csv_report.lfz` 读取 `examples/demos/data/orders.csv`；猜数字与井字棋的示例输入见 [`examples/demos/README.md`](examples/demos/README.md)，可复现文档中的输出。

> 想要窗口界面：运行 `python app\gui\lfz_studio.py`（Tkinter 宿主；每个 demo 仍由 LFZ 执行，截图见 `app/gui/screenshot.png`）。
>
> 验收展示大纲：docs/slides/acceptance-outline.md（10 分钟时间轴（含 5 分钟极限版） + 现场命令 + 回退 + Q&A）。

## 许可证
本项目采用 **MIT License**，全文见 [`LICENSE`](LICENSE)。

Copyright (c) 2026 MakeChase
