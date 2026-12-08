# docs-writer — 工作日志
> 只追加，最新条目在最上方。

## [2026-12-07 22:40] 教程页白话重写（菜鸟教程口吻）

- 来源: 用户对 `docs/tutorial/lfz-tutorial.html` 的不满（话太多、太花哨、口号式表述），要求重新生成，标准是「像菜鸟教程那样，说人话」。
- 完成: 只重写说明文字——页头标题/副标题、12 章导语、段落、表格说明、tip/warn/danger、图注；删「万物皆值 / 值皆可流 / 一种结构，两种面孔 / 无魔法」等口号，改成直白说法；第 8 章「V2 亮点」改名「枚举、命名实参与调试范围」（侧边栏/上下节同步）；删 12 条重复图注。42 个实例代码、结果框、命令行、退出码、2 个输入文件块、页脚版本/SHA 全部未动。
- 产出: `docs/tutorial/lfz-tutorial.html` 86,501 B / SHA-256 `9FD7D511…8396F8`（原 96,448 B / `4FEB3383…71EF34`）；`docs/tutorial/evidence.md` §1 + 新增 §8；`docs/tutorial/README.md` 简介/第 8 章/维护规则/§5 修订记录；校验脚本与日志 `Temp/tutorial-gen/{check_blocks,validate_page,verify_v201}.py`、`validation-rewrite.log`。
- 证据: 重写前后逐项比对 code 44/44、result 42/42、stdin 2/2、cmd 42/42、exit 42/42、data-ex 42/42 全同；42 例在 `dist/lfz.exe`（`E53AB450…49D2`）重跑 28 exit0 + 14 exit2，exit/stdout/stderr SHA 与 evidence §3 一致 42/42、结果框一致 42/42、mismatch 0；HTMLParser 闭合、40 锚点有效、无外链、79 内置、13 错误类、口号 0；说明文字 CJK 3,610 → 2,500（−30.7%），全页可读 CJK 5,974 → 4,400（−26.4%）。
- 决策: 速查表名称/签名/数量与错误消息不动；冷门边界（如 `pop` 空数组）只在正文/规范，不在表格一句话里重复；已追加 ADR（2026-12-07 22:40）。
- 下一步: 若答辩前需独立背书，请 verifier 以新 SHA 复跑（旧 `tutorial-independent-review.md` 绑旧字节）。
- 阻塞: 无。仓库级 `diff --check` 仍因 team-lead STATUS 末尾空行 exit 2（非本人文件）；`docs/tutorial` scoped 检查 exit 0。

## [2026-12-03 22:58] T30 人类指南首修：候选 02 重跑与引用更新

- 来源: team-lead 首修任务（证据改用候选 02；清理本人文件行尾空白）
- 完成: 同一批 36 run + 4 check + 1 REPL 在 `Temp/T30/functional-candidate-02/lfz.exe`（1,209,344 B，SHA `E7C2CD40…CEA8194`）重跑，证据写入新目录 `Temp/T30-docs/evidence-02/`；123 个 out/err/exit 文件与 01 证据逐字节一致。更新 `T30-human-guide-evidence.md`、`README.md`、`docs/guide/records-csv.md`、`docs/guide/README.md`、`docs/guide/errors.md` 的候选 02 路径/SHA。
- 产出: `docs/reports/T30-human-guide-evidence.md`；`Temp/T30-docs/collect-evidence-02.ps1`；候选 02 SHA 跑前跑后一致。
- 决策: 示例脚本/预期不改；01 证据保留不覆盖。行尾空白逐行核查为 0 个真实空格/TAB；`diff --check` 仅剩三个 `-text` CRLF 文件的 CR-at-EOL（按任务 LF/CRLF 不计），加 `core.whitespace=cr-at-eol` 后 exit 0。
- 下一步: 交 team-lead 审阅；全仓 CRLF 策略如要统一由 team-lead 决定。
- 阻塞: 无。

## [2026-12-03 22:38] T30 人类向记录解构与 CSV 指南

- 来源: team-lead T30 文档子任务（更新人类向文档，候选 01 实跑留证）
- 完成: 新增 `docs/guide/records-csv.md`；更新根 `README.md`、`docs/guide/README.md`、`reference.md`、`errors.md`、`line-processing.md`；36 个 run 示例 + 4 个 check 用例 + 1 个 REPL 会话全部在固定候选 01 实跑。
- 产出: `docs/guide/records-csv.md`、`docs/reports/T30-human-guide-evidence.md`；候选 `Temp/T30/functional-candidate-01/lfz.exe` SHA-256 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374` 跑前跑后一致。
- 决策: 内置数按 `src/builtins.rs` 的 `BUILTIN_NAMES.len()==79` 与 spec §30 记为 79；只改人类向文档，未改 spec/src/tests/需求/看板/AI SKILL。
- 下一步: 交 team-lead 审阅；正式发布前需重建候选并全套复验。
- 阻塞: 无。

## [2026-12-01 15:05] R304 当前口径收口（3 处）

- 来源: team-lead 追加指令，只改当前口径，不批量改功能页、不动历史报告。
- 完成:
  - `docs/guide/README.md` 第 31 行首句 → “当前版本为 1.4.0 候选；项目级 R304 效率门槛已由 T29 于 2026-11-21 通过（19/19 绝对门槛），但仍属候选交付、未打正式发布标签。”
  - `docs/guide/README.md` §1 末尾新增 1 条提示（R304 OPEN 属 T14–T20 历史口径，当前以本页与根 README 顶部为准）。
  - `docs/guide/ai/README.md` 第 75 行 → “当前为 1.4.0 候选；项目级 R304 已由 T29 通过（2026-11-21），仍未正式发版，不是整体提速声明。”；顶部方块补 “正文中 T14–T20 的 R304 OPEN 为历史口径”。
- 产出/证据: `git diff --unified=1` 三处均为单行/单段替换；`Select-String` 复核后剩余 R304 OPEN 命中全在 T15–T20 历史章节（`docs/guide/README.md` §T15 与 ai 正文 840–1063 行）。
- 决策: 保留原文“不是整体提速声明”语义，仅替换“R304 仍 OPEN”判断。
- 下一步: 无。
- 阻塞: 无。

## [2026-12-01 14:10] 把“当前状态”类文档刷新到 T29 / Linux 实测事实

- 来源: team-lead 任务书「更新当前状态类文档到 2026-12-01 实测事实，保留历史证据原文」；唯一数据源 `Temp/2026-12-01/facts.md`。
- 完成: 只改现在时/当前口径，历史段落（T11–T28）逐字保留。
  - `README.md`：T29 段后新增“Linux 兼容性实测（2026-12-01）”小节（WSL2 Ubuntu 24.04、构建成功、修复前 696/6、`#![cfg(windows)]` 后 693/726、`lfz test` 182/182、sortviz exit 0、exec/http Unsupported、链接 `docs/reports/linux-compatibility.md`）；交付物索引 `src/` 16→25 个 `.rs`、黑盒 182 用例、sortviz 362 行；快速开始 726（Windows）/693（Linux）、182 黑盒；验收与证据新增 Linux 与 T29 两行。
  - `docs/guide/README.md`：77 内置（含 findIndex）、T28/T29 一句话、平台支持句（Windows 完整验收 / Linux 核心语言+黑盒）、导航 73→77、REPL 已实现表述。
  - `docs/guide/reference.md`：§5 77 个；§5.1 22→23，新增 `findIndex` 行；§7 spec 索引 73→77。
  - `docs/guide/testing.md`：当前基线 166→182，补 Windows/Linux 实测，“一个命令执行全部黑盒”。
  - `docs/guide/tutorial.md`：Step 11 汇总行 166→182。
  - `docs/guide/architecture.md`（未跟踪新文件）：新增「其余模块一览」表，覆盖当前 25 个 `.rs`（含 json/json_codec/formatter/modules/source/line_reader/process_control/http_control 及三个子模块文件）。
  - `docs/guide/line-processing.md`、`subprocess.md`：当前口径 76/74→77（带 2026-12-01 标注）。
  - `docs/guide/ai/README.md`：仅顶部加 2026-12-01 方块（77/13/726/693/182/T29），正文未动。
- 产出/证据: `git diff --stat -- README.md docs/guide` → 8 files changed, 34 insertions(+), 17 deletions(-)；`docs/guide/architecture.md` 为未跟踪新文件。`Select-String` 复核后，README 与 guide 中残留的 166/7x 命中全部位于 T12–T21 历史段落与里程碑表。
- 决策: `findIndex` 无匹配返回 **`nil`** 而非任务书所写 `-1`，回调为**单参数**而非 `(元素,下标)`；依据 `docs/spec/semantics.md` §28、`interface-contract.md` §28 与 `src/builtins.rs h_find_index`（`Ok(Value::Nil)`、`call(pred, from_ref(item))`）。按“spec 为唯一事实源”写 `nil` / 单参，并向 team-lead 报告任务书与实际不符。
- 下一步: 待 `docs/reports/linux-compatibility.md` 生成后核对 README 链接可达；ai/README 正文 §10 的 76 计数属 ai-dx-engineer 领地，未改，已知会。
- 阻塞: 无。

## [2026-11-21 10:47] 项目结构与架构导读

新增 `docs/guide/architecture.md`，沿 `run` 的源码处理、模块加载与求值解释各模块关系。文中 22 个相对链接逐条检查通过，已对照 `route`、`desugar_pipe` 和 `h_find_index`。以三条规则从标准输入运行 `dist/lfz.exe run app/jsonroute.lfz`，退出码 0，输出 `{"checked":2,"index":1,"matched":true,"target":"B"}`。

## [2026-09-27 23:40] T11-③ 人类向文档：D1–D7 同步 + 架构师裁定修正
- 来源: team-lead 任务书「T11-③ P0：把 7 条盲测暴露缺口同步到人类向文档」（`docs/guide/**`；与 ai-dx-engineer 并行，只改人类向）
- 完成: 依 `FEATURE-AUDIT.md` §6.2（D1–D7）/§7.1 与 `conformance-B` 的 obs-B-01/02，改 `docs/guide/` 5 文件：
  - D1 字符串不可下标 + `split("",s)`（O(n)）；D2 `range(n)` 精确签名（只写已实现的 1 参，标注 v1.1 双参未实现）；D3 循环体 `let` 每轮新绑定；D4 退出码语境（`run` assert→2 / `test` 用例失败→1）；D5 `<`/`>`/`^`+fill 可用、动态宽度不支持；D6 `len(string)` 按 Unicode 标量、O(n) 提醒；D7 隐性语法正面示例（链式下标赋值/`else if`/多 `${}`/零参 `print`/`&&`·`||` 短路）；`push`+`join` 的 O(n) 惯用法；float 显示「最短往返优先、`.0` 仅定点」；`errors.md` 零帧 Traceback 例外；新增 `容量溢出…`（OverflowError）、`嵌套深度超限（超过 1000 层）`、`表达式嵌套过深（超过 10000 层）`（SyntaxError）。
- 产出/证据:
  - `docs/reports/T11-03-docs-evidence.md`（5282 B）：全部命令 + 逐字实测输出 + 退出码。
  - `git diff --stat docs/guide/`：5 files changed, **265 insertions(+), 16 deletions(-)**；字节数 README 7153 / tutorial 18271 / reference 20825 / errors 16595 / testing 9696。
  - 实跑（`dist\lfz.exe` 710144 B）：`s[0]`→exit 2 `TypeError 运算符 '[]' 不支持 string…`；`split("","abc")`→exit 0；`range(1,4)`→exit 2；对齐 6 行全中；`:>w`→exit 2 `ValueError`；`len("你好")=2`；`repeat(4611686018427387904,"ab")`→exit 2 `OverflowError 容量溢出…`；`(`×1001→exit 2 嵌套深度超限；`1+`×10000→exit 2 表达式嵌套过深；文件不存在→**零帧** `IOError: 无法读取：…`（仅一行）。
  - 文档内 6 个新增示例逐字复跑（`doc_s13/s3b/s8b/padRight/ref35_1/ref36`）全部 exit 0。
  - `lfz test` → **90/90 exit 0**；`#42` 审计 32 块 / 30 带 `#42` / 2 故意负例。
- 决策: 无跨角色决策；未改 `.opencode/skills/**`、`docs/spec/**`、`src/**`、`tests/**`、`app/**`、`docs/guide/ai/**`；未 commit/tag/push。
- 下一步: 待 v1.1 语言补强落地后回补 `reference.md` §5 与教程 Step 13。
- 阻塞: 无。

## [2026-09-27 21:00] P7a 人类向开发者文档（docs/guide/）
- 来源: team-lead 任务书「P7a — 人类向开发者文档」（交付物 5 一半，评分项 4 = 20 分）
- 完成: 交付 `docs/guide/` 5 份文档 —— `README.md`(107)/`tutorial.md`(457)/`reference.md`(199)/`errors.md`(229)/`testing.md`(187)；内容覆盖安装构建、第一个程序、12 步教程、精简参考（含 54 内置 + 优先级表）、12 类错误模型、测试编写与 runner 契约。
- 产出/证据:
  - 实测命令：`cargo run --quiet -- run hello.lfz` → `Hello, LFZ!`（exit 0）；`cargo run --quiet -- run grades.lfz` → 成绩分析器完整输出（exit 0）；`cargo run --quiet -- run exercise.lfz` → 练习参考答案输出（exit 0）。
  - 测试：`cargo run --quiet -- test` → `汇总：共 82 个用例，通过 82，失败 0，错误 0`（exit 0）；`test <mini>` → 2 PASS/1 FAIL（exit 1）；`run --json e3_forgot.lfz` → `{"ok":false,"error":"CosmosAnswerError",...}`（exit 2）。
  - 审计：24 个 ```lfz 代码块，22 个以 `#42` 开头；2 个故意缺失的负例已显式标注。
  - 证据文件：`C:\Users\19170\AppData\Local\Temp\opencode\lfz-docs-verify\`（`ev2.txt`/`ev-test.txt`/`ev-json.txt`/`ev-ref.txt`/`ev-exercise.txt` + 21 个验证脚本）。
- 决策: 无（未产生跨角色决策；术语/消息严格引用 spec，未自造）。
- 下一步: 等 team-lead 复审；与 ai-dx-engineer 交叉核对共享示例术语。
- 阻塞: 无。
## [2026-09-22] 角色初始化
- 来源: 团队初始化（系统构建）
- 完成: 角色定义与活文档建立
- 产出: `.opencode/agents/docs-writer.md`
- 下一步: 等待 team-lead 调度

## [2026-10-24 13:39] T11-14 已实现内置与文件IO指南同步
- 来源: team-lead任务书；仅五个人类指南与证据、本人状态。
- 完成: 69内置、range双参、Unicode/IEEE/IO完整签名与边界；复杂度纠错；runner自动准备cwd/Temp约定。
- 产出: docs/guide五文件；docs/reports/T11-v11-guide-evidence.md（13476 B）。target/release/lfz.exe run逐块33例全部预期退出，26成功/7教学错误；额外7错误探针全通过；新增组合stdout逐字相同。
- 决策: 无新跨角色决策，沿用spec与既定ADR。
- 下一步: team-lead统一验收和发布；最终Rust全量验证由团队报告确认。
- 阻塞: 无；临时件仅Temp/docs-v11，无git操作。

## [2026-10-25 01:12] T12人类指南同步与真实示例验证
- 来源：team-lead T12任务，更新五指南而不改语法或实现。
- 完成：1.4.0/72内置、argv与--、-e/stdin、严格JSON边界/错误、业务与状态通道、jsonflow/sortviz入口和历史冻结保护。
- 产出：docs/guide五文件、docs/reports/T12-guide-evidence.md与证据目录。35/35 LFZ块、10/10新探针；91/91验收重跑（含166官方），全部exit符合预期；无abort。
- 决策：无新增语义；按spec§16.6保留argv遮蔽，仅argv提供新增一等取值；不声称尚未独立验收的性能提升。
- 下一步：统一独立验收与发布，必要时同步最终契约。
- 阻塞：无。未Git，外部资源只读，临时材料项目Temp。

## [2026-10-27] T14人类指南及验证器准备
- 来源：team-lead连续推进T14及先准备后释放slot指令。
- 完成：五指南同步check三来源/JSON/usage例外/非执行与非静态承诺；增加先check再run教程和哨兵验证说明，1.4.0候选/R304开放界限明确。
- 证据：diff --check、verify.py AST及prepare-only exit0；解释器启动0次，不宣称产品已实跑。
- 下一步：最终candidate hash就绪后轻量唤醒，运行聚焦验证并写实际计数/原始流及manifest；不改旧T12证据。
- 阻塞：仅等待最终候选；未Git、项目外只读。

## [2026-10-29] T14最终候选指南聚焦实跑
- 来源：team-lead轻量唤醒，给定83f56a候选/774656B。
- 结果：verify.py实跑27/27，exit0；三来源/JSON/usage/新教程/无执行哨兵及一个旧hello通过；未重跑无改35块。
- 证据：T14-guide-evidence/runs.json与manifest，报告新增最终节；五指南和binary测前后hash一致。
- 保护：不编译不覆盖dist不Git，其他角色产物不改，旧T12证据保留；R304仍OPEN。
- 下一步：team-lead统一验收收口；无指南阻塞。

## [2026-10-29] T15人类指南完成
- 更新五指南73内置/attempt，新增错误恢复教程。
- verify.py锁1a5a3d/782848B，20/20实跑通过，check/run教程与恢复边界证据已保存。
- 原历史证据保留，未改AI/spec/src/其他角色产物，未编译/Git，R304OPEN。


## [2026-10-30] T16-C人类指南准备
- modules.md三文件教程及五指南入口、C语义与RustAPI迁移完成。
- prepare-only通过，未启动解释器；最终hash待通知后实跑。R304OPEN，无源码/编译/Git/其他角色产物变更。


## [2026-10-30] T16-C最终指南实跑完成
- 绑定cdedc9b9/902656B，11/11提权聚焦见证通过；默认模块canonicalize失败原始记录保留，无产品绕过。
- 初次11成功后增强默认数组原地修改独立性，同字节最终11仍过；两个阶段记录保全。
- 六指南哈希、脚本/结果/manifest齐备，RustAPI仅规范引用；未编译/改源/AI/dist/Git，R304OPEN。


## [2026-10-30] T17人类指南准备
- 五指南入口和execution-limits.md对齐§22及等号补钉，verify.py准备通过零解释器启动。
- 最终hash待通知，不套620/F487；RustAPI只规范引用，R304OPEN。


## [2026-10-30] T17人类指南最终实跑完成
- 锁1946ab9c/943104B，默认31/32通过且模块canonicalize权限失败保留；同字节授权提权32/32通过。
- 五指南入口+execution-limits.md、原始runs/manifest/验证器齐备；RustAPI只规范引用，无Ctrl-C/硬实时承诺。
- 未编译/改产品/spec/AI/dist/Git，R304OPEN。


## [2026-10-30] T18-A人类指南完成
- 五指南入口+subprocess.md对齐§23，锁4093714/984064B，独占51b83f fixture默认22/22实跑通过。
- 首次keys排序oracle错误保完整记录，仅修新验证器；教程提取check/run、raw/权限/timeout/usage边界均实证。
- R304OPEN，不编译/Git/写AI/spec/产品；本轮交付后停止不HTTP。


## [2026-10-31] T18-B人类HTTP指南准备
- 五指南入口/http.md及提取示例验证器对齐§24，prepare-only成功，解释器与server均0启动。
- 最终hash待通知，不套旧产物；精确N不猜wire/TLS不公网不改信任库，Rustliteral与双诊断规范引用。
- R304OPEN，HTTP本轮后停止，不产品/spec/AI/编译/Git。


## [2026-10-31] T18-B人类指南最终完成
- 锁18d328d9/1029120B：默认GET12029保失败，正常OS许可21/21通过，server关闭记录true。
- 六指南哈希/提取教程/loopback请求及原始输出/manifest齐；Python keepalive关闭reset工具输出如实披露，无择次重跑抹除。
- 无产品/spec/AI/编译/Git/公网，R304OPEN，HTTP本轮交付后停止。


## [2026-11-04] T19人指南prepare-only
- 来源：root恢复T19正式契约任务。
- 完成：先核盘无旧T19人指南后新增逐行教程、五入口与专属验证器；prepare-only exit0，12小样，executed:false。
- 产出：docs/guide/line-processing.md、五指南、docs/reports/T19-guide-evidence.md及verify.py。
- 下一步：等待最终hash实跑并保留失败；不编译/Git，不T20或自动化。
- 阻塞：最终候选尚未冻结，未冒用旧B产品。

## [2026-11-04] T19人指南最终实跑收工
- 来源：root最终5d2219f8/1041920B轻量GO及func_names内存提醒。
- 完成：21场景42进程通过，核六指南SHA；全部同步进程退出。固定currentLine/parseCurrent复用闭包，明确reader与任意callback内存差异。
- 证据：T19-guide-evidence.md与runs/manifest；首轮第41check oracle缺换行保全first-failure/verify-first，只修验证器后第二轮和最终轮均42通过。
- 下一步：供root/release收口，不T20/automation；不网络、规模、编译/Git或产品修改。
- 阻塞：无。

### [2026-11-04] T20人指南准备
新增repl教程与五入口、16真实stdin验证场景；prepare-only exit0/executed=false。报告T20-guide-evidence.md，待最终SHA实跑。未编译/Git/产品/旧测试变更，Temp项目内，R304OPEN。

### [2026-11-11] T20 人类指南验收收口
team-lead 用原验证器对 a545d0c 候选实跑 16/16。核对 Temp 原件和独立归档副本 SHA256 同为 594c29d68b612aef7a94f350700266271cd4fc8fe67e2fd36925da9009f5365a，六份文档当前 SHA 均匹配初末记录。已更新报告和自身状态，交 team-lead 收口。R304 OPEN。

### [2026-11-13] T21 人类格式化指南完成
新增格式化指南、README 入口及复现验证器。最终 76ac4cb5 候选通过直接 stdout 和 cmd 重定向 2/2，SHA 初末绑定两文档与候选，原字节证据已保留。受限路径解析 WinError 5 首次失败另存。交 team-lead 收口。

### [2026-11-14] T22 REPL 控制台指南
依据 76ac4cb5 独立验收补充普通终端中文、UTF-8 管道捕获及只写 CONOUT$ 在 CP437/936 的显示差异。核对报告路径和 BMP 中文实测范围，交 team-lead 收口。

### [2026-11-18] T27 findIndex 人指南准备
新增说明与两份 LFZ 示例，验证器 prepare-only exit 0，3 项待实跑。保留 README 修改由 team-lead，交候选验证。

### [2026-11-18] T27 findIndex 人指南验收
team-lead 实跑最终候选 4816058d，check、主示例及预算终止 3/3。核对原始记录 SHA256 和三份指南文件初末 SHA256。更新 T27-guide-evidence.md 与个人状态，交付证据由 team-lead 归档。

## [2026-12-04 13:00] V2 人类向文档更新（候选 01）

- 来源：team-lead V2 任务书（完整启动）。
- 完成：README/guide README/reference/tutorial/records-csv/errors/line-processing/lfz-tutorial.html 从旧 `;;` 迁移到 `; … ;`；新增 enum（string-backed）、switch（表达式/无贯穿/default/ValueError）、命名实参（用户函数/lambda/方法；内置不支持）章节；统一 `;` 输出格式 `<file>.(<scope>).<name>: <value>`；旧 `;;` 只保留迁移/负例/历史语境。
- 产出：`docs/reports/V2-human-guide-evidence.md`；候选 `Temp/V2/candidate-01/lfz.exe` SHA `FA351B1D…9A1552`；`lfz test` 248/248；69 次示例实跑（66×exit0，3 次预期失败）；A1 加/删 `;` 非日志一致；`check` 9/9。
- 决策：`docs/guide/ai/**` 属 ai-dx 领地，本轮未改；`dist/lfz.exe` 仍是 T30 候选 02，文档如实说明。
- 下一步：交 team-lead/verifier 复核；正式候选冻结后如有需要再复跑。
- 阻塞：无。

## [2026-12-04 15:00] V2 人类向文档绑定最终候选 02

- 来源：`V2-REFRESH-BRIEF.md` + `docs/reports/V2-candidate-02.md`（轻量启动）。
- 完成：当前文档/证据 candidate-01→02（路径、1,488,384 B、SHA `7088DB02…FBD39`、`lfz 2.0.0`、Rust 825/248）；candidate-01 历史原样保留；重跑 69 次核心示例、10 个精确命名示例、9 个 check、11 条负例探针、`lfz test` 248、life、REPL。
- 产出：`Temp/V2-docs/candidate-02/`（新证据目录）；`Temp/V2-docs/compare-candidate-01-02.py` → 200 文件逐字节一致、0 diff；`docs/reports/V2-human-guide-evidence.md` 更新。
- 退出码：核心 69 = 66×0 + 3 预期失败；负例 9×exit2 + A1 2×0；`lfz test` exit0；life exit0；REPL 预期 exit2。
- 决策：不改 ai 指南、src/tests/spec/需求/看板/PPT/app/dist；未提交/委派。
- 下一步：交 team-lead/verifier 复核；release 切换 dist 时按 release-manager 流程。
- 阻塞：无。
- 2026-12-04：修复 JOURNAL 末尾多余空行，`git -c core.whitespace=cr-at-eol diff --check -- .opencode/team/agents/docs-writer/JOURNAL.md` exit 0。
- 2026-12-04：`records-csv.md` 页头分开标注 V2 候选 02 与 T30 历史基线，明确 CSV 主示例未在候选 02 重跑；该文件 diff-check exit 0。
- 2026-12-05：`README.md` 与 `docs/guide/README.md` 当前状态改为 V2.0.0 已发布（本地 tag `v2.0.0`、`dist/lfz.exe`=候选02、825/248、R304 OPEN 16/19），历史 T30/T29/T14/T12 的 dist 数字标历史；两文件 diff-check exit 0。
- 2026-12-06：`README.md` 与 `docs/guide/README.md` 的 V2 状态改为已推送 GitHub（4 分支 + `v1.4.0`/`v2.0.0` tags），删除“未 push”；两文件 diff-check exit 0。
- 2026-12-06：`V2-human-guide-evidence.md` 加发布后补记，并把 §7 的 dist 表述改为“证据快照时为 T30、发布后已替换为 V2 候选02”；该文件 diff-check exit 0。
- 2026-12-06：当前人类向文档的候选路径改为 `dist/lfz.exe` / `dist/archive/lfz-v1.4.0.exe`，records-csv 示例路径由 `Temp/T30-docs` 改为 `dist/`；所列文件 `git grep Temp/V2|Temp/T30` 为 0，diff-check exit 0。
- 2026-12-06：`docs/guide/architecture.md` 的 `.rs` 计数由 25 改 26（2026-12-06 实测），并补 `csv.rs` 职责行；该文件 diff-check exit 0。
- 2026-12-06：README 交付索引/当前计数同步（src 26、tests 248、sortviz 370、PPT 30 页）；补 V2 审计口径与“趣味 Demo”；testing.md 改 248/2026-12-06；reference.md 修正结构体字面量写法；diff-check exit 0。
- 2026-12-06：README“趣味 Demo”节补 Tkinter GUI 入口 `python app\gui\lfz_studio.py`；README diff-check exit 0。
- 2026-12-06：README PPT 交付物页数 30→18（验收稿），并补验收大纲 `docs/slides/acceptance-outline.md`；README diff-check exit 0。
- 2026-12-06：PPT 再优化同步（18 页→13 页）。`README.md` L253 `18 页（验收稿）`→`13 页（10 分钟版）`、L393 `15 分钟时间轴`→`10 分钟时间轴（含 5 分钟极限版）`；`docs/reports/delivery-checklist.md` L47 `18 页（验收稿），131,570 B`→`13 页（10 分钟版），113,341 B`、`qa-prep.md`（21 问）→（24 问），L87 V2-G5 `18 页结构/文本断言`→`13 页结构/文本断言`。历史快照行（25 页/30 页/18 页验收稿历史）未动。实测 `docs/slides/LFZ-defense.pptx` = 113,341 B、SHA-256 `5A96F54D…2EC6BC`，与文档一致；`git -c core.whitespace=cr-at-eol diff --check` exit 0。

## [2026-12-06] V2 收尾轮：README / 交付清单 / Linux 报告当前 V2 口径同步
- 来源: team-lead 收尾轮任务书（轻量启动；历史快照保留，只改当前 V2 段）
- 完成: ① `README.md` 发布物段改 2026-12-06 Windows 便携 rustc/cargo 1.100.1 复跑（并行/串行各 825、新 exe `57F0163C…20CA6` 功能等价、248/248、sortviz 16/16）与 Linux 789/789 证据；性能口径改启动 4.47×（历史 4.54×）、14/18 更快、R304 OPEN（重建基线窗 18/19、独立复算一致）；新增「诚实边界」四条闭合（825/Linux/Agent 对照/PPT 目检）并删去旧的“未复跑/未跑/未目检”表述；交付索引补 PDF 与新报告，验收表补 6 行新证据。② `docs/reports/delivery-checklist.md` 当前 V2 节：B 表 #2/#4/#8、C 节、E 表 V2-G1/G3/G4/G5、F 节同步；G3/G4/G5 标 ✅ 闭合并注证据，R304 保持 OPEN。③ `docs/reports/linux-compatibility.md` 末尾追加「9. 2026-12-06 V2 Linux 复跑」：789/789、248 golden 0 差异、36=27+6+3 门禁构成、WSL 全 M 行尾假象提示。
- 产出: 三个文件；`git -c core.whitespace=cr-at-eol diff --check` → exit 0（仅 LF→CRLF autocrlf 提示，无空白错误）；`git diff --stat` README 31 行、delivery-checklist 25 行、linux-compatibility 51 行。
- 决策: 只改当前 V2 段，历史快照（T29/T30/T12 等）不动；不提交、不委派；不改 src/tests/spec/PPT/app/dist。
- 下一步: 交 team-lead/verifier 复核。
- 阻塞: 无。

## [2026-12-07 09:35] 菜鸟风格 LFZ 单页语法教学网页
- 来源: team-lead 子任务「模仿菜鸟教程生成 LFZ 语法教学网页」
- 完成: 新建 `docs/tutorial/lfz-tutorial.html`：12 章、42 个实例、79 内置速查表；顶栏/粘性分组目录/滚动高亮/过滤/深色代码块/复制/运行结果/上下节；单文件无外链无构建。每个实例用 `dist/lfz.exe`（SHA 7088db02…fbd39，lfz 2.0.0）逐一实跑并注入真实 stdout；14 个预期错误贴真实 stderr 并标红。
- 产出: `docs/tutorial/lfz-tutorial.html`（95,900 B，SHA-256 `9c49fb3995e48f4ebe1a04aebf33b465f50730c6fcf6830e2b14a21109279ada`）；`docs/tutorial/evidence.md`（逐例命令/exit/输出哈希）；`docs/tutorial/README.md`；`README.md`、`docs/guide/README.md` 各加链接。实跑统计 42 = 28×exit0 + 14×预期 exit2，不符 0；HTMLParser 标签/锚点/79 内置核对通过；`git -c core.whitespace=cr-at-eol diff --check` exit 0。
- 决策: 新页作为完整单页教学；旧 `docs/guide/lfz-tutorial.html` 保留不动；实例按 12 章重写并全部重跑（与旧指南同题但非逐字复用）；不写性能数字。
- 下一步: team-lead/verifier 复核；答辩前浏览器目检一次。
- 阻塞: 无。

## [2026-12-07 09:52] 修复 verifier 缺陷单 B-1（输入文件末尾 LF）并修正 O-1/O-2 口径
- 来源: team-lead 转 verifier `docs/reports/tutorial-independent-review.md` 缺陷 B-1（中）；观察 O-1/O-2（低）。
- 完成: ① `bad_syntax.lfz` / `orders.csv` 两个「输入文件」代码块在 `</code>` 前补末尾 LF，复制按钮按 `textContent` 带走完整字节；两块下各加「⚠ 输入末尾需含换行」提示。② 从页面重新解析输入字节实跑：`bad_syntax.lfz` 12 B `e58e5164…` → `lfz check` exit 2 / stderr 140 B `ddc602cd…`，与结果框去末尾 LF 后逐字符一致；`orders.csv` 92 B `cab9b122…` → `csv_demo` exit 0 / stdout 38 B `dddc7cae…`，与结果框一致。负控（删末尾 LF）复现 `a015c8d7…` 错误文案，确认 B-1 根因。③ 更新 `evidence.md`：页面 96,450 B / `490b51c6…`，§2 写清结果框「统一去掉末尾换行」口径，§4 输入表补字节数/末尾 LF，新增 §6 复验记录；`README.md` 同步口径与输入文件数量。④ O-2：`file_io` stdout 实为 `line1\nline2\n\n`（13 B），结果框按统一口径显示 `line1\nline2`；为不破坏 42 例对照口径，未单独改结果框，改在页面该例下加注说明真实字节。
- 产出: `docs/tutorial/lfz-tutorial.html`（96,450 B，SHA-256 `490b51c6175823a853da903b32b445e7c1ca5b77ae17abff9e599472ec91f3de`）；`docs/tutorial/evidence.md`；`docs/tutorial/README.md`；复验脚本 `Temp/tutorial-gen/{fix_b1,check_evidence,regress_check}.py`。42 例结果框/命令/exit 与 verifier 基线逐项一致（mismatches=[]），HTMLParser 12 节/41 锚点/79 内置通过；`git -c core.whitespace=cr-at-eol diff --check` exit 0。
- 决策: 两个输入块同时采用「补 LF + 提示」；O-2 不改结果框（会破坏统一展示/对照口径），改用页内注 + evidence 说明。
- 下一步: 交 verifier 复验 B-1（页面输入 SHA 与复跑 stderr）；答辩前浏览器目检提示行显示。
- 阻塞: 无。

## [2026-12-07 18:55] V2.0.1 当前口径刷新（README/guide/tutorial）+ 42 例新 dist 复验
- 来源: team-lead 任务书「轻量启动；v2.0.1 已发布，刷新当前口径，历史段落保留」。
- 完成: ① `README.md` 顶部新增 V2.0.1 发布节（`dist/lfz.exe` 1,485,824 B / SHA-256 `E53AB450…49D2` / `lfz 2.0.1`，tag `v2.0.1` 对象 `a680eec0…` peel `25df254`）；Rust 当前口径 825→`841/841`（并行/串行；构成 lib 621/main 74/cli 32/test_runner 22/cli_t12 12/cli_t14 12/cli_t16b 7/cli_t16c 5/cli_t17 9/cli_t18a 6/cli_t18b 3/cli_t20 7/cli_t21 5/unit 26），黑盒 248/248；`dist/lfz.exe` SHA 与字节行、当前发布物验证表、快速开始、demo 版本标注改 V2.0.1；`7088db02…` 标为「V2.0.0 历史，见 `dist/archive/lfz-v2.0.0.exe`」；证据表新增 v2.0.1 发布复跑、runner 修复独立复核、教程 42 例复验三行；教程网页行仍 42 例。② `docs/guide/README.md`（V2.0.1 发布物、841、tag、R304 口径）、`reference.md`/`tutorial.md`/`testing.md` 更新日期与版本标注、`records-csv.md` 当前发布物改 V2.0.1/E53AB450、`errors.md` 候选 02 行加「V2.0.0 实跑；语义同 V2.0.1」、`docs/guide/lfz-tutorial.html` 三处版本标注 v2.0.1。③ `docs/tutorial/lfz-tutorial.html`：标题/顶栏/侧注/meta/FAQ 版本号与页脚「所有示例在 dist\\lfz.exe (SHA …) 上实测」全部改 V2.0.1 / `E53AB450…`，42 个结果框与代码未动；`docs/tutorial/README.md` 同步发布物信息；`docs/tutorial/evidence.md` 环境表改新 dist/页面字节/SHA，新增 §7「V2.0.1 复验」含 42 行逐例 exit/SHA/页面一致表。
- 产出: 11 个文件改动（README.md、docs/guide/{README,reference,tutorial,testing,records-csv,errors}.md、docs/guide/lfz-tutorial.html、docs/tutorial/{lfz-tutorial.html,README.md,evidence.md}）。复验: `Temp/tutorial-gen/verify_v201.py` 解析页面 42 个实例 + 2 个输入文件，在新 dist 实跑 → total 42 / exit0 28 / exit2 14 / unexpected [] / `sha_all_same=true` / `page_all_same=true`；逐例 exit 与 stdout/stderr 原始字节 SHA-256 与 V2.0.0 基线（`Temp/tutorial-gen/results.json`）全部相同。页面 96,448 B / SHA-256 `4FEB33835BB36B036749E33D085A9405D06160492987FB4A6A0461677871EF34`。`git -c core.whitespace=cr-at-eol diff --check` exit 0。
- 决策: runner 修复不影响解释语义，42 例结果框无需改动，仅换版本标识/SHA；guide 内历史实跑（V2.0.0）保留并显式标注，不伪称在 V2.0.1 重跑（仅教程网页 42 例本轮实跑）。
- 下一步: 交 team-lead/verifier；`docs/tutorial/` 仍未入 git，提交由 release-manager 统一处理。
- 阻塞: 无。

## [2026-12-07 19:40] README 新增「如何获得可运行的解释器」（答辩风险 2 收口）
- 来源: 独立验证指出答辩前风险 2（dist/lfz.exe 被 .gitignore 排除，新克隆无解释器）；team-lead 子任务（轻量启动）
- 完成: `README.md`「快速开始」下新增小节「如何获得可运行的解释器（新克隆仓库必读）」：① Releases v2.0.1 资产（`lfz.exe`，1,485,824 B，SHA-256 `E53AB450…49D2`，`lfz 2.0.1`），文案「Releases 页面（如未上传，见构建途径 ②）」不写死；② 本机构建 Rust 1.100.1 MSVC → `scripts\build-release.ps1`（`target\release\lfz.exe` → `dist\lfz.exe`）；③ 开发机 `dist\` 与 PATH 已就绪。另加诚实注记 3 条：`dist/`+`/target/` 不入 Git；clean 构建 SHA 不可复现（MSVC 时间戳/GUID，可能差约 20 B/5 段），比对以冻结发布物 SHA 为准、勿重建后比 SHA；`--version` 必须为 `lfz 2.0.1`。
- 产出: `README.md` +46 行（仅此 1 文件改动，`git diff --stat` 1 file changed, 46 insertions）；`git -c core.whitespace=cr-at-eol diff --check -- README.md` exit 0（README 460 行全 CRLF，bareLF=0）；`dist\lfz.exe` 实测 1,485,824 B / `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2` / `lfz 2.0.1`；`scripts/build-release.ps1` 第 51/59/71/74/85 行核对复制与打印行为一致。仓库级 `git -c core.whitespace=cr-at-eol diff --check` 为 exit 2，唯一问题为他人文件 `.opencode/team/agents/team-lead/STATUS.md:305 new blank line at EOF`（非我改动）。
- 决策: 不宣称 Release 资产已上传（release-manager 并行处理中）；不编造 `rustc --version` 输出，改为「应以 rustc 1.100.1 开头」。
- 下一步: 资产确认上传后可删「如未上传」提示；提交由 release-manager 统一处理。
- 阻塞: 无。

## [2026-12-08 13:10] 冻结后重写根 README（面向访客/课程验收）
- 来源: team-lead 子任务（用户要求冻结项目并重写根 README，推 `v2-language-identity`，不动 main；轻量启动）。
- 完成: 将根 `README.md` 从 460 行 T19–T30 开发流水账重写为 91 行面向仓库访客/课程验收：项目介绍、LFZ 2.0.1 特性、获取解释器三途径（Release v2.0.1 / `cargo build` / 已有 dist，含 clean 构建 SHA 不可复现注记）、快速开始（hello / `lfz test --json`）、8 项课程交付物表、`SkillTest/governance.lfz` 应用与 AG News `group_id` 缺失边界、人/AI 指南、性能口径（启动 4.47×、14/18 更快、不夸称全面优于 Python、R304 OPEN 18/19）、测试取证摘要。历史轮次只留指向 `docs/reports/` 与 git 历史的一句。
- 产出: `README.md`（91 行 / 9,271 B）。证据: `dist\lfz.exe --version` → `lfz 2.0.1`；`run examples\hello.lfz` → `Hello, LFZ!`（exit 0）；`test --json` → `{"ok":true,"total":248,"passed":248,"failed":0,"errored":0,...}`（exit 0）；`SkillTest` 内 `check governance.lfz` exit 0；PPTX zip 内 `ppt/slides/slide*.xml` = **29**；本地相对链接 18/18 存在；`git -c core.whitespace=cr-at-eol diff --check -- README.md` exit 0。
- 决策: 人类指南按任务书指向 `submission/人类开发指南/`（两文件，release-manager 将设 .gitignore 仅保留）；完整仓库手册同时指向 `docs/guide/`、`docs/tutorial/`。PPT 如实写 29 页（用户改后版本，未重生成）；`demo-script.md`/`qa-prep.md`/`visual-check.md` 标注为历史、以 `acceptance-outline.md` 为准。
- 下一步: team-lead/release-manager 统一提交推送 `v2-language-identity`；本轮未 commit/push。
- 阻塞: 无。

## [2026-12-08 14:05] README 发布事实冲突修正（性能窗口 / submission 索引 / 平台口径 / AG News 大文件）
- 来源: 用户/team-lead 独立复核发现 README 性能与发布事实冲突，要求按单一写者规则只改 README 与本人 STATUS/JOURNAL；另补 AG News 大输入被 .gitignore 排除的说明。
- 完成: ① 性能节改为同窗口表述：2026-12-07 通用 6 对×3 档（当前 v2.0.1）18/18 输出一致、整进程 **12/18 更短**、启动 11.719 vs 41.377 ms；2026-12-08 CSV→JSON（当前 v2.0.1）三档 **4.32×/3.94×/3.56×**，明示 native 融合 `csvGroupSum` 特定场景；删除旧 `14/18`、`4.47×`、`3.7–6.3×`、`未重跑性能`；R304 OPEN 标为 2026-12-06 内部门槛、非课程第 3 项通过条件。② 删除 `submission/SUBMISSION-README.md` 链接，改为「本地打包副本未纳入 Git 跟踪（仅保留两份人类指南）」。③ 测试表突出当前 `841/841`、`248/248`；Windows 825 / Linux 789 降为一句 V2.0.0 历史限定。④ AG News 段新增：`SkillTest/ag_news_train.csv`、`ag_news_12000.jsonl`、`ag_news_12000_out.*` 被 `.gitignore` 排除，新 clone 没有；按 `REAL_DATA_REPORT.md` 的下载→`prepare_real_dataset.ps1`→`governance.lfz`→`verify_real_dataset.ps1` 重建，并注明 `verify_real_dataset.ps1` 需 `lfz` 在 PATH。
- 产出: `README.md` **152 行 / 9,271 B → 165 行 / 10,963 B**。校验：stale 模式 `4.47`/`14/18`/`3.7`/`SUBMISSION-README`/`未重跑性能` 命中均为 0；`12/18`×1、`4.32×`×1、`3.94×`×1、`3.56×`×1、`841/841`×1、`248/248`×1；本地相对链接 15/15 存在；`git -c core.whitespace=cr-at-eol diff --check -- README.md` exit 0。
- 决策: 不混用 2026-12-06 旧窗口；CSV 优势限定为 native 任务级；R304 仅作内部说明，不作课程第 3 项通过条件。
- 下一步: 交 release-manager 提交推送 `v2-language-identity`；本轮未 commit/push。
- 阻塞: 无。

## [2026-12-08 14:30] README 语言能力：内置与记录解构拆分
- 来源: 用户最终核对，指出「内置 … 以及检查型记录解构 …（共 79 个内置）」易把语法解构误算进 79 个内置。
- 完成: 将原单条 bullet 拆为两条——「内置（共 79 个）：`csvRead`、`csvGroupSum`，`jsonParse`/`jsonStringify`」与「语法：检查型记录解构 `let {name: int} = structExpr`」；其余文字未动。
- 产出: `README.md` **165 行 / 10,963 B → 166 行 / 10,963 B**；语言能力块见 L21–22；`git -c core.whitespace=cr-at-eol diff --check -- README.md` exit 0。
- 决策: 79 个内置只对应内置函数；记录解构属语法，单列。
- 下一步: 交 release-manager 提交推送 `v2-language-identity`；本轮未 commit/push。
- 阻塞: 无。

## [2026-12-08 14:55] README 定版核对：sample 输出表述与 PATH 用法修正
- 来源: 用户定版核对：① README 写 `sample_output.*` 随仓库提供，但该前缀是已清掉的生成输出、本轮 gitignore 将排除；② 「把 lfz 或 ..\dist\lfz.exe 加入 PATH」技术错误（PATH 应加入 dist 目录）——要求修命令块并说明新 clone 下载的 `lfz.exe` 放置。
- 完成: ① 改为「`sample_input.jsonl` / `sample_config.json` 随仓库提供，可直接跑（输出在运行时生成）」；`sample_output.*` 与 `ag_news_12000_out.*` 等列为被排除的生成输出。② `verify_real_dataset.ps1` 前加入可复制的 `$env:PATH = (Resolve-Path ..\dist).Path + ';' + $env:PATH`，并注明可 `scripts\install-lfz.ps1` 安装 `lfz`。③ 快速开始加注：从 Release 下载的 `lfz.exe` 若在仓库根，先 `New-Item -ItemType Directory -Force dist | Out-Null; Move-Item -Force .\lfz.exe .\dist\lfz.exe`，或把命令里的 `dist\lfz.exe` 改为 `.\lfz.exe`。
- 产出: `README.md` **166 行 / 10,963 B → 170 行 / 11,527 B**；`git -c core.whitespace=cr-at-eol diff --check -- README.md` exit 0；`scripts\install-lfz.ps1` 存在；`sample_output` 仅出现在「被排除的生成输出」与 sample 运行命令中。
- 决策: PATH 设置放在 `cd SkillTest` 之后、verify 之前，确保子 `powershell -File` 继承。
- 下一步: 通知 release-manager 重 stage `README.md`；本轮未 commit/push。
- 阻塞: 无。
