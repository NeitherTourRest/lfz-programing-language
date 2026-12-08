# ai-dx-engineer — 工作日志
> 只追加，最新条目在最上方。
## [2026-09-27 23:40] T11-③ P0 — skill 修订 7 条盲测缺口（D1–D7）+ O(n) 构建性能红线
- 来源: team-lead 任务书「T11-③ P0：修订 AI 开发指南（skill）的 7 条盲测暴露缺口」；依据 `FEATURE-AUDIT.md` §6.2 / §0 / §7.1 + `docs/reports/blind-test/{knapsack_dp,maze_bfs}.report.md` + `docs/spec/**`（只读）。
- 完成（**逐条实跑验证后落地**，仅改 skill 包 4 文件）:
  - D1 字符串不可下标（`s[0]`→`TypeError`）+ `split("",s)` 惯用法（一次 O(n)，之后 O(1) 索引）
  - D2 `range(n)` 完整签名（`[0,n)`；`n<0`→`[]`；**只 1 参**，**不写** v1.1 的 `range(lo,hi)`）
  - D3 循环体 `let`/`var` 每轮新绑定（闭包输出 `0/10/20` 反证，引 §4.5.0/A2）
  - D4 退出码语境（`lfz run` 下 assert→**2**；`lfz test` 下用例失败→**1**；消除 §0↔§5 歧义）
  - D5 对齐 `align ∈ {<,>,^}` + fill（如 `:0>5`、`*^7`）；宽须字面数字、**无动态宽度**（用 `repeat`）
  - D6 `len(string)` 合法、按 Unicode 标量计数（`"日本語"`→3、`"😀"`→1）；O(n) 提醒
  - D7 隐性语法正面示例（链式下标赋值 / `else if` / 多 `${}` / 零参 `print()` / `&&`·`||` 短路）
  - **新增 §4.6**「O(n) 字符串/数组构建性能红线」+ 复杂度实测表 + 正确惯用法
- 产出: `.opencode/skills/lfz-programming/` — `SKILL.md` **37925 B**、`VERIFICATION.md` **23837 B**、`README.md` **5932 B**、`prompt-template.md` **3265 B**；`git diff --stat` = 仅这 4 文件。
- 证据: `VERIFICATION.md` §8（逐条命令 + 输出 + 退出码 + 探针源码）；探针原在 `Temp\lfz-dx\`（**已清**，源码已内联进 §8.4）。
- 决策: DECISIONS `### [2026-09-27 23:40] [ai-dx-engineer] …` —— **订正 `FEATURE-AUDIT §7.1` 的 `push+join` 建议**：实测 `s=s+c`（61/139/425/1582 ms @40k..320k）与 `push` 累积（251/674/4076 ms）**皆 O(n²)**；真 O(n) = `range|>map|>join`（25/35/56/104 ms）或「预分配 + 下标写」。
- 下一步: T11-05 落地时同步 §6/§4.6；请 team-lead 派盲测重跑（T11-06）量测 2/8 → ?
- 阻塞: 无。
## [2026-09-27 23:10] P7c — lfz-programming skill 包「可直接交付」升级（增量）
- 来源: team-lead 任务书「升级 `.opencode/skills/lfz-programming/` 为可直接交付给编程 Agent 使用的 Skill 包」（对应 `task-info.md` 第 4 条 + `interface-contract.md` §11.1）
- 完成（四件事，**未重做 P7b**）:
  1. 对照表：`task-info` 第 4 条拆 (a)–(d) + §11.1 五条 → `SKILL.md` 落点，写入 `VERIFICATION.md` §1；结论**达标、无缺口**。
  2. 新增 `README.md`：是什么/给谁/何时；**三种安装**（本项目重启生效 / 全局 `%USERPROFILE%\.config\opencode\skills\` / DSH `dsh-skill-filesystem` 配置片段）；运行前提（cargo PATH 坑、`dist\lfz.exe`、`cargo run --quiet -- run`）；入口限制；不做什么。
  3. `SKILL.md` 强化：顶部 🚫 硬纪律「不要凭记忆写 LFZ」；新增 §0.5 **Agent 标准工作流（5 步）**（未步强制实跑、须 exit 0）；新增 §4.5 **错误类→原因→修法**（26 行）；§7 新增 **L4**；§10 增补 README 指针。`prompt-template.md` 模板 A 增补「不凭记忆 + 按 §0.5 实跑」。
  4. **第 4 次实测**：新写 `docs/guide/ai/examples/04_wordcount.lfz`（struct + 带参方法 + `while` + 管道 + 插值）→ **exit 0**；记录进 `VERIFICATION.md` §7。
- 产出:
  - `.opencode/skills/lfz-programming/`：`SKILL.md`（28748 B / 554 行）、`README.md`（5596 B / 121 行，**新**）、`VERIFICATION.md`（15028 B / 311 行）、`prompt-template.md`（2721 B）
  - `docs/guide/ai/examples/04_wordcount.lfz`（759 B）
- 证据:
  - 4 示例全部 exit 0：`cargo run --quiet -- run docs\guide\ai\examples\{01_hello,02_basics,03_students,04_wordcount}.lfz`
  - `04_wordcount` 输出：`total=13, distinct=8` / `top 3 words (desc):` / `  the:  4` / `  fox:  2` / `  jumps:  2`；`--json` → stdout `{"ok":true}`，exit 0
  - 严格 `E-[0-9]`（区分大小写）检索 SKILL/README/VERIFICATION → **0 命中**（无旧编号错误码）
- 决策: 见 DECISIONS `[2026-09-27 23:10] [ai-dx-engineer]`（skill 包交付形态 + 三种安装方式 + 事实源边界）。
- 下一步: 与 app-dev 闭环回填卡点；spec 变更时同步 SKILL 并重跑 4 示例 + 最小基线。
- 阻塞: 无。

## [2026-09-27 22:00] P7b — AI 向开发指南 + lfz-programming SKILL
- 来源: team-lead 任务书「P7b — AI 向开发指南 + `lfz-programming` SKILL」（交付物 5 的另一半，评分项 4）
- 完成:
  1. 读取权威输入 `docs/spec/interface-contract.md` §11.1（5 条硬性要求）与 `docs/spec/{syntax,semantics}.md`、`docs/tooling/runner-contract.md`、`tests/REPORT.md`。
  2. 产出 `.opencode/skills/lfz-programming/SKILL.md`（frontmatter `name: lfz-programming` + `description`；§11.1 五条逐条写死：`#42` 置顶、12 错误类清单、示例含首行、禁编号码、check/assert 语义）。
  3. 产出 `docs/guide/ai/README.md`（人类可读正文版，与 SKILL 内容一致）+ 可运行示例 `docs/guide/ai/examples/{01_hello,02_basics,03_students}.lfz`。
  4. 产出 `prompt-template.md`、`VERIFICATION.md`（实测记录 + §11.1 对照表 + 修正清单）。
  5. **实测**：3 个示例程序 + 最小任务基线全部 `cargo run --quiet -- run` 跑通（exit 0）；13 类错误场景实测类名/消息/退出码；头部规则边界实测（`#42 ` 尾随空格/仅 3 字节/空文件 → CosmosAnswerError；`.LFZ` 大小写不敏感；BOM 豁免；程序中间 `#` → SyntaxError）。
- 产出:
  - `.opencode/skills/lfz-programming/SKILL.md`（~21 KB）
  - `.opencode/skills/lfz-programming/prompt-template.md`、`VERIFICATION.md`
  - `docs/guide/ai/README.md`、`docs/guide/ai/examples/*.lfz`（3 个）
  - 证据：`03_students.lfz` → `ranking (desc): / Alice: 93 / Cara: 88 / Bob: 67 / members: Alice, Bob, Cara / average: 82.67 / top: Alice (93)`，exit 0
- 决策: SKILL 中如实写明「本 CLI v1 只有 `run <file>` / `test`，无 `-e`/stdin/REPL」——与 spec §11.1「REPL/stdin/-e 豁免」存在实现间隙，已向 team-lead 报告（不在 `src/**` 改动授权内）。
- 实测驱动修正 6 处（详见 VERIFICATION.md §4）：`${}` 内 `\"` 非法；`10 |> push([1,2])` 末参语义；`let a=1; a=2` 实为 SyntaxError；CLI 无 `-e`/stdin；`--json` 程序输出走 stderr；`min([])`/`int(NaN)`/`int(±Inf)` 边界。
- 下一步: 与 app-dev 闭环收集 P8 卡点并回填 SKILL；spec 变更时同步 SKILL 并重跑最小基线。
- 阻塞: 无
## [2026-09-22] 角色初始化
- 来源: 团队初始化（系统构建）
- 完成: 角色定义与活文档建立
- 产出: `.opencode/agents/ai-dx-engineer.md`
- 下一步: 等待 team-lead 调度

## [2026-10-24 13:36] T11-14 同步已实现69内置及range双参
- 来源：team-lead任务书。
- 完成：skill四文件同步；保留D1–D7并订正当前D2；补全新增签名与Unicode/复杂度/IEEE/IO边界。
- 产出：docs/reports/T11-v11-skill-evidence.md（5516B）；20assert正例exit0、13负例exit2、L1–L5全exit0、最小基线6与IEEE nan nan nan/exit0。
- 决策：无新语义决策，转述最新spec。
- 下一步：team-lead组织新Agent盲测与独立验收；临时件Temp/ai-dx-v11由其统一清理。
- 阻塞：无。

## [2026-10-25 01:11] T12 Agent参数/JSON工作流指南同步
- 来源：team-lead T12任务；后追加专项授权AI指南入口docs/guide/ai/README.md。
- 完成：四skill与AI入口统一1.4.0/72内置，补--参数保真、-e/stdin、argv别名遮蔽/隔离、严格JSON/i64/Unicode/错误offset/深度/循环/方法过滤及平均索引复杂度；保留历史实测但明确旧CLI限制被替代。
- 产出：docs/reports/T12-skill-evidence.md及raw目录；30/30作者示例/边界/旧L1–L5和最小基线通过，exe hash fb8e5653827de1e1c3f73b81d37f21314ad41adfdc4d99f37cb8ca5f6491f47d。首次作者探针误写s.self，按spec改s.me，无产品修复。
- 决策：无新语言决策；旧v2 raw ZIP hash保持90a6a3e3d894e7a813b06463506d5cc540e0a4570d7b005a3fd27ccc6a776d84，不修改旧manifest/题目/成绩/学生提交。
- 下一步：独立验收/发布；新Agent效果需另测，不以作者回归冒充盲测。
- 阻塞：无；未git、未委派，临时件项目Temp。
## [2026-10-29 10:52] T14恢复与指南收口
- 来源：team-lead轻量恢复，已读自身STATUS。
- 产出：四skill文件、AI入口、T14-skill报告与原字节证据manifest；先check再run和§17边界。
- 验证：锁定83f56/774656B产物，作者新增27/27，exit0；未扩大旧例全量或新盲测。
- 边界：R304OPEN/候选，不Git不编译不改源或其他角色文档，旧v2冻结不变。
- 下一步：team-lead最终交付与提交；无阻塞。

## [2026-10-29] T15 attempt指南及实跑完成
- 产出：四skill+AI入口、T15-skill证据，73内置与完整恢复/副作用边界同步。
- 命令：run_examples.py --binary target/release/lfz.exe --output docs/reports/T15-skill-evidence/results.json，exit0，25/25，1a5a…/782848B。
- 边界：非新Agent盲测，旧v2未改；不编译/不Git/不改源或人类指南；R304OPEN，无性能承诺。
- 下一步：team-lead独立验收/提交，无阻塞。

## [2026-10-30] T16-C AI模块指南及实跑完成
- 四skill+AI入口§6.4同步，静态图check不初始化再run，模块home/快照共享/argv/模板与API迁移边界明确。
- run_examples.py锁cdedc9/902656B，同exe提权18/18 exit0；默认沙箱1/18权限失败保留。
- docs/reports/T16-C-skill-evidence.md及manifest原始证据齐，无新Agent盲测/旧v2更改/编译/Git/产品修改。R304OPEN，无C性能声明。
- 下一步：team-lead独立验收/提交，无阻塞。

## [2026-10-30] T17 AI限额指南与38例完成
- 四skill/AI入口§6.5与13错误类同步，先check再限额run、两token严格usage及协作终止边界。
- 同1946ab/943104B提权38/38 exit0，默认37/38模块canonicalize权限失败保留，manifest记录五文档与原始输出。
- 未编译/Git/改源/人指南/旧v2；R304OPEN，非性能或正式发布。下一步team-lead收口，无阻塞。

## [2026-10-30] T18-A AI子进程指南及26例完成
- 四skill/AI入口§6.6与74内置同步，显式能力/绝对argv/额度/错误恢复/cleanup与平台边界清晰。
- 同4093714/984064B、独占51b83f fixture正常OS权限一次26/26 exit0；五文档前后hash一致，原始参数输出与manifest保全。
- 未编译/Git/改源/人指南/旧v2；R304OPEN，无性能或正式发布声明。本轮交付后停止，不HTTP。
- 下一步team-lead收口，无阻塞。

## [2026-10-31] T18-B HTTP AI准备完成
- 五AI文档§6.7与loopback验证器准备；prepare-only exit0，仅提取两示例，解释器/网络0启动，无最终hash或成绩。
- 专属准备报告/prepare.json保全文档与脚本hash；不使用A字节冒称HTTP过，无旧v2/人指南/源/spec/Git/编译变动。
- 等root最终hash后轻量唤醒实跑，R304OPEN，不恢复自动化或自动T19。

## [2026-10-31] T18-B AI最终25例完成
- 绑定18d328/1029120B同冻结产物，默认17/25触网12029失败保留，正常OS网络许可同脚本25/25 exit0；五文档SHA前后相同，服务关闭回执true。
- 报告/manifest/原脚本/准备阶段报告齐；POST echo一次与不跳转由访问日志复核。
- 无公网/TLS信任改动/源/spec/人指南/Git/编译/旧v2改变；不冒称作者覆盖TLS/精确API N/race注入/token，R304OPEN，B收口不自动T19。

## [2026-11-04 01:25] T19 AI准备完成
- 来源：team-lead T19 prepare-only任务，完整启动并读§25/T19-contract和人指南。
- 完成：五文档同步；JSONL提取、22文件小场景/源与数据SHA；实际prepare-only exit0，0LFZ/网络启动。报告docs/reports/T19-skill-evidence.md。
- 边界：无产品/人指南/spec/旧v2/编译/Git，Temp项目内；准备期重复#42纠正保两次prepare记录。未宣称T19实际通过/新盲测/性能。
- 下一步：等最终hash GO，45次以内聚焦check→run；R304OPEN，本轮T19结束不T20/automation。
- 阻塞：无，释放slot。

## [2026-11-04 01:35] T19最终AI作者45/45
- 来源：team-lead轻量GO，5d2219/1041920B。
- 完成：prepare快照保留，五文档cell/parseCurrent一次closure与reader/callback内存边界同步；两次45/45，最终final-results五文档前后SHA一致/check marker不存在，实际是22场景+1check见证不冒90独立例。
- 产出：docs/reports/T19-skill-evidence.md、final-results/manifest，STATUS覆盖。无LFZ失败，无活LFZ进程，交还perf窗口。
- 边界：无编译/产品/人指南/spec/Git/旧v2/网络/规模大测。R304OPEN；T19收口不T20/automation。
- 阻塞：无。

## [2026-11-04] T20新测评提案
- 来源：team-lead T20规划任务，完整启动，读NEXT/旧v2冻结协议及metadata/现§18–25与skill。
- 完成：docs/reports/T20-agent-eval-plan.md，v3四综合任务、同预算、先独立审题负控制再冻结、真实model/tooltrace与源码功能协议三轴认证。
- 证据：仅文档静态提案；SHA256 588321c5634f52d7855320b5b4f462571de7b0ec2dda3f5954a302faa28cd3dd。
- 边界：0学生/0题目运行，旧v2/2-8/8-8不动，无产品/人指南/spec/指南/Git变更，§26未冻不猜语法，R304OPEN不自动化。
- 下一步：team-lead定范围预算，独立审题后正式冻结包再GO实测，无当前阻塞。

## [2026-11-04] T20 v3任务包准备
- 来源：root批准4题20min/40tool/5周期后GO准备非正式run。
- 完成：docs/validation/agent-benchmark-v3/v3-t20-r01，四题/reference八负控/oracles/runner/审计契约/draft manifest；Python AST最终PASS，首bytes literal错误保全。
- 证据：0LFZ/0学生；报告T20-agent-eval-package-preparation.md。未冻结最终exe/docs，未声称正负控通过。
- 下一步：独立verifier审题/实际控制、wrapper/tooltrace采集可用性、最终hash freeze后root学生GO。
- 边界：旧v2/历史分数/产品/指南/spec/Git不动，R304OPEN，不自动化。

## [2026-11-04] T20 REPL/审计第二准备
- 五docs§26/formatter说明，8例prepare0LFZ；预算9纯控制过，wrapper和trace exporter备。关联session实际可读但302/300匹配不全，不冒完整trace。
- 独立预审C02导出/argv、C01刷批错误保留、C04公开服务与关闭门禁修复，原manifest保，新draft待独立实跑。报告T20-ai-repl-evidence.md；无产品/编译/Git/旧v2变更，释放slot。

## [2026-11-11] T20 AI 最终指南及 v3 派发准备
- a545d0c2 实际 8/8，五文档 SHA 不变。
- v3 C04 命名冲突已修，原脚本和首日志保留。草稿加入候选/五文档 SHA 与工作区派发材料，待独立控制后由 root 冻结。

## [2026-11-18 15:22] T27 findIndex AI 指南与实跑
- 来源：team-lead 轻量启动任务及 §28 / T27-contract。
- 完成：新增独立 AI 指南、验证说明与两个示例，保留 T20 冻结 v3 五文档。
- 产出：候选 4816058d…ac636 / 1119744 B。check/run 4/4，预算场景 exit2 和 ExecutionLimitError 指向回调。Temp/T27-ai/results.json 保留原始输出和输入 SHA。
- 下一步：team-lead 收录交付。测试进程已退出。
- 阻塞：无。

## [2026-12-03 20:56] T30 Agent 同题双写法对照仅准备
- 来源: team-lead 子任务「完整启动，仅并行准备T30 Agent对照题包与协议，不运行学生Agent、不启动LFZ、不编译」。
- 完成: 读取启动三文件及 T30 契约/三spec/R-417/既有完整指南；写两个同构订单任务与四个独立六要素提示、两组完全相同的指南增量、首次封存/预算/隐藏函数类型输入与平衡随机顺序协议；旧组可手写完整校验。未执行任何 LFZ/学生会话/编译，未生成 oracle、随机 bit、manifest 或 PASS。
- 产出: `docs/validation/t30-agent-eval/{T30-GUIDE-ADDENDUM,TASKS,DISPATCH,PROTOCOL}.md`、`docs/reports/T30-agent-eval-plan.md`；只读 Get-FileHash 输出见报告末段，`git diff --check -- docs/validation/t30-agent-eval docs/reports/T30-agent-eval-plan.md` exit 0（新增未跟踪文件仍需派发前复核）。
- 决策: 未改现有 SKILL 或他人源码；新语法仅作**未认证**共用规范摘录；N=4 仅报个案，不宣称统计因果/成功率提升。
- 下一步: 请 lead 在真实候选验收后冻结快照/隐藏 oracle/顺序/预算并派 4 学生；确需 wrapper/verify 时另行串行授权。
- 阻塞: 真实候选及可执行预算/权限管控尚未就绪，R-417 保持待办。


## [2026-12-03 22:39] T30 AI 指南：记录解构与 CSV 并入正式 SKILL 并实跑
- 来源: team-lead 子任务「更新编程 Agent 向 SKILL/AI 指南，加入记录解构/CSV，示例在候选01 实跑；不派学生」。
- 完成: 在 SKILL 新增 §6.9（30 秒速查、常见坑前置、解构四类型/原子绑定/字段位置、csvRead 全 string、csvGroupSum 四键与确定性 JSON、attempt/全局终止、最小任务基线）；同步 prompt-template、VERIFICATION、T30-GUIDE-ADDENDUM；顶部版本对齐与内置计数改为 79。
- 产出: .opencode/skills/lfz-programming/{SKILL.md,README.md,prompt-template.md,VERIFICATION.md}；docs/validation/t30-agent-eval/T30-GUIDE-ADDENDUM.md；docs/reports/T30-skill-evidence.md；Temp/T30-skill/transcript.txt 与 16 个用例。
- 证据: 候选01 SHA-256 F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374，运行前后一致；16 例全部 check/run，check exit0 15、run exit0 10、6 个预期失败（TypeError/FieldError/模板/.class/IO/ExecutionLimitError）。原始 stdout/stderr/exit 见 transcript。
- 决策: 指南字节已变；若派学生，须按 PROTOCOL 重新冻结四题材料。未做收益/性能测量，不宣称提高通过率。
- 下一步: 由 team-lead 决定是否重新冻结并派学生；本任务不派。
- 阻塞: 无（学生对照前置仍待 lead 安排）。
## [2026-12-03 22:44] T30 Skill 首修：改绑候选02重跑18例
- 来源: team-lead 轻量启动任务「候选02已冻结，用02重跑16主+2 int探针，同脚本同预期，更新指南与证据，不改示例/预期」。
- 完成: 核02为1,209,344B/SHA E7C2CD40…CEA8194；复制18个用例到 Temp/T30-skill-candidate-02（逐字节相同），用02全部check/run，前后SHA一致；更新 evidence 的候选路径/SHA/bytes/逐例目录；SKILL/README/VERIFICATION/prompt-template/addendum 的候选01说明改为02；01用例与transcript保留未覆盖。
- 产出: docs/reports/T30-skill-evidence.md；Temp/T30-skill-candidate-02/transcript.txt + 18用例；.opencode/skills/lfz-programming/{SKILL.md,README.md,prompt-template.md,VERIFICATION.md}；docs/validation/t30-agent-eval/T30-GUIDE-ADDENDUM.md。
- 证据: 16主用例 check exit0 15/16、run exit0 10/16、6预期失败；2探针 18 run exit0、17先输出12后ValueError exit2；合计18例 check 17/18、run 11/18、预期失败7/18；与01逐例stdout/exit无差异。
- 决策: 示例/预期未改；未派学生/未测性能/未改src/tests/spec/需求/看板；DISPATCH/PROTOCOL快照留待派发前统一刷新。
- 下一步: team-lead 决定是否重新冻结并派学生；本任务不派。
- 阻塞: 无。
## [2026-12-03 22:46] T30 Agent对照派发前刷新（候选02/模型变更；未运行）
- 来源: team-lead 轻量启动任务「更新 t30-agent-eval 四文档为可派发状态，候选02+SHA、DeepSeek flash、快照、R-417；不运行学生/LFZ/计时/构建」。
- 完成: PROTOCOL 绑定候选02并加准备快照表/模型变更/R-417说明；DISPATCH 四份提示填候选02路径与SHA、统一 deepseek/deepseek-flash、扩禁区；TASKS 绑定02并保持 OLD/NEW 同构；addendum 保持02与未做收益对照。隐藏 oracle 未创建，未生成空 manifest/PASS。
- 产出: docs/validation/t30-agent-eval/{PROTOCOL,DISPATCH,TASKS,T30-GUIDE-ADDENDUM}.md；快照见 PROTOCOL 与 STATUS。
- 证据: 候选 1,209,344B SHA E7C2CD40…CEA8194；SKILL 6AB24E3A…64CB；增量 8CD81354…57C4；TASKS EB8F9CB9…C582；DISPATCH 231C9C55…3081；PROTOCOL D396A3AC…A97E；required diff --check exit 0。
- 决策: 原 GPT 模型因额度不可用统一改 DeepSeek flash；两条件同模型同预算，不跨模型比较历史成绩，不宣称显著；预算/封存/隐藏答案/旧组正确校验规则保留。
- 下一步: lead 复核快照、创建隐藏 oracle、预算 wrapper、随机分组回执后派 4 个独立会话；R-417 仍需 verify 接口+有数据 manifest+独立评分。
- 阻塞: 无（学生对照未运行，不生成成绩）。
## [2026-12-03 23:10] T30 隐藏oracle与评分接口准备（未运行）
- 来源: team-lead 轻量启动任务「创建 hidden oracle 与 verify.py，供四名学生提交后独立评分；不运行学生/LFZ/构建/计时」。
- 完成: 在 docs/validation/t30-agent-eval/hidden/ 建 oracle.py、20 CSV、README、HIDDEN.sha256（22文件）；实现 verify.py（候选SHA/manifest schema/提交与transcript hash/隔离运行hidden/判分JSON/非零失败）；写 docs/reports/T30-agent-eval-harness.md；PROTOCOL/DISPATCH/TASKS 引用 hidden/verify 并更新快照。
- 产出: hidden/oracle.py B3E46ACD…18F17；hidden/HIDDEN.sha256 BB29C3F5…F14820；verify.py FB71FB4F…CAF0；候选 E7C2CD40…CEA8194；报告 T30-agent-eval-harness.md。
- 证据: oracle.py --self-check 与 verify.py --self-check 均 PASS（42 case=20 CSV+22函数层，hidden_sha256 bb29c3f5…850d）；py_compile exit0；缺 manifest 测试 exit2；required diff --check exit0。
- 决策: 隐藏答案只在 hidden/，不进入学生 Temp 沙箱；每 case 工作目录只放学生程序与该 case CSV；函数层 probe 追加隔离副本并随机 marker；不生成空 manifest/PASS。
- 下一步: lead 复核快照、随机顺序回执/预算 wrapper、派4独立 deepseek/deepseek-flash 会话；之后 verify.py 实际评分，R-417 仍需独立评分。
- 阻塞: 无（学生未运行，成绩未生成）。
## [2026-12-03 23:15] T30 派发前补件：student wrapper/封存/预算/freeze receipt（未运行）
- 来源: team-lead 轻量启动任务「补齐 student wrapper/封存/预算与 prepare_eval；更新DISPATCH/PROTOCOL/harness；不运行学生/LFZ」。
- 完成: 新增 student_wrapper.py（学生唯一入口，自动封存 sealed/first.lfz、固定候选02/cwd、ledger/events、6产品调用+1200s wall、拒绝候选路径/非solution.lfz/绝对/../越界、记录原始流）；新增 prepare_eval.py（lead-only freeze receipt，含候选/指南/题包/协议/hidden/verify/wrapper hash、模型/budgets、seed/order占位，不生成manifest/PASS）；DISPATCH四份提示换精确wrapper命令；PROTOCOL记录30 agent steps/产品与wall强制/token不可强制/不跨模型；harness报告更新。
- 产出: student_wrapper.py 15,944B SHA 2CF8BF6A…F02B；prepare_eval.py 5,882B SHA B405FBF6…DB6F；verify.py 25,557B SHA BAA924F2…A9ED；PROTOCOL 12,065B SHA CAACBD51…FAF7；DISPATCH 12,364B SHA 23ADFDEF…7BFF。
- 证据: 纯Python测试 wrapper 坏路径/../直接候选token/会话不匹配/预算超限/wall超限拒绝并写ledger，seal首次复制二次不覆盖；verify.py --self-check PASS（42 case）；py_compile exit0；prepare仅--help未生成回执；required diff --check exit0。未运行LFZ/学生/计时/构建。
- 决策: 首次product check/run运行封存副本，之后运行当前solution.lfz；wrapper不读hidden/不改源码；直接绕过wrapper由宿主审计；token上限不可强制，不宣称完全受控/统计显著。
- 下一步: lead复核快照、执行prepare_eval、掷币/顺序回执、预算wrapper环境、派4独立 deepseek/deepseek-flash；之后verify.py评分。R-417仍未验收。
- 阻塞: 无。

## [2026-12-03 23:22] T30 Agent 对照真实结果报告（未重跑）
- 来源: team-lead 轻量启动「T30 Agent对照已完成，写真实结果报告，不重跑学生/不改数据」。
- 完成: 写 docs/reports/T30-agent-eval-results.md；核对 manifest、verify-run-02、转录、ledger、源码；记录协议/候选/材料/顺序/模型/预算/逐会话首终SHA/事件/首跑/21case/误用/评分器bug/限制。
- 结果: 4/4 sessions PASS、每会话21/21 hidden、field_misuse=0、first_run=4/4；OLD 2/2与NEW 2/2均全对；每会话2次产品调用、首版=终版、debug 0；结论“新增语法，未证实Agent防错收益”；N=4无统计显著/因果/普遍提升。
- 证据: manifest SHA 1CAD78A2…D6141C；verify-run-02 SHA B525D335…96E1D PASS；verify-run-01 SHA 18A90CCA…419530 因 bytes/str marker bug exit2未产生成绩，修复后重评分且不影响学生/题面/oracle/材料。
- 限制: token/tool/agent steps仅配置上限（usage_note）；wrapper非OS沙箱；hidden 42非穷尽；仅DeepSeek flash/Windows/两任务；独立验收待verifier/lead。
- 未改: 学生提交/manifest/verify/hidden/需求/看板；未提交/委派；未重跑学生。
- 下一步: lead/verifier 复核报告与原始证据；R-417 最终验收不由本报告替代。
- 阻塞: 无。


## [2026-12-03 23:32] T30 结果报告按独立审计修订（D1–D7）
- 来源: team-lead 轻量启动「按 docs/reports/T30-agent-eval-audit.md 修订结果报告，披露 D1–D7；不重跑学生/不改学生提交/hidden」。
- 完成: 修订 docs/reports/T30-agent-eval-results.md 与 harness；保留 4/4、21/21、误用0、首跑4/4 与负结论；披露并发/实际顺序、token 超限、transcript 非法JSON、budget_ok空校验、评分器实际SHA、wall口径、84次运行。
- 产出: results 14,378B SHA 184DD603…56DA；harness 11,617B SHA 4DE7FAFA…3B05。未改 manifest/verify/hidden/学生/需求/看板。
- 证据: D1 B-OLD 最先 15:19:37/39；D2 input 39,140/36,077/38,112/39,419 超32k；D3 json.loads 2543/2558/2578/2587；D4 budget_ok恒true；D5 实际评分 B6564A4C 25,649B vs 冻结 BAA924F2 25,557B；D6 会话跨度 22.63/22.33/19.05/29.31s；D7 84 runs。
- 决策: R-417 记录“对照已执行；新增语法，未证实Agent防错收益”，不记预算/顺序全部PASS；负结论不变。
- 下一步: lead/verifier 复核修订报告。
- 阻塞: 无。


## [2026-12-04 19:08] V2 AI 指南迁移（候选01 实跑）

- 来源: team-lead「更新 AI 向指南到 V2」+ app-dev 中途补充「旧 L2/§8 仍 `;;`、机械替换会静默丢快照」。
- 完成: SKILL/README/VERIFICATION/prompt-template 与 `docs/guide/ai/README.md` 更新到 V2；`02_basics.lfz` 重写为 `; … ;`，新增 `07_v2_features.lfz`；新增 `docs/reports/V2-skill-evidence.md`。
- 产出: 示例 `01`–`05`、`07` check/run exit0；`06` check0、run exit2（需 `--max-steps`，设计如此）；V2 负例 24 条全部 exit2 且消息匹配 spec；A1 透明、`-e` 伪名、`--json` 通道、`check` 零输出均实测。
- 证据: 候选 SHA `FA351B1D…1552`；`Temp/V2-skill/transcript.txt`；`Temp/V2/app-verify/skill-l2-repro.txt`；`git grep ';;'` 55 处全为迁移/负例；scoped diff-check exit0。
- 决策: 指南明确“`; … ;` 不是 `;;` 替代品；机械替换 exit0 但快照静默消失；打印已有变量用 `print`”；不宣称 V2 Agent 收益（对照未跑）。
- 下一步: 若 lead 派新 Agent 做 V2 同题对照，据实记录卡点并回填；spec 变更即同步 §6.10/§12。
- 阻塞: 无（V2 Agent 对照未授权/未跑，属已知未覆盖）。


## [2026-12-04 20:35] V2 skill/AI 指南刷新到最终候选02

- 来源: team-lead 轻量启动「候选02 冻结，刷新 AI skill/AI 指南/示例/证据」+ brief `V2-REFRESH-BRIEF.md`、报告 `V2-candidate-02.md`。
- 完成: 当前文档/示例/证据绑定 candidate-02；历史 candidate-01 段保留并标注；`docs/reports/V2-skill-evidence.md` 新增 §9 历史。
- 产出: 候选 `Temp/V2/candidate-02/lfz.exe`，1,488,384 B，`lfz 2.0.0`，SHA `7088DB02…FBD39`（前后一致）；官方 825/825、248/248。
- 实跑: 7 示例 check 全 0；`01`–`05`、`07` run 0；`06` run 2（ExecutionLimitError，设计如此）；24 条负例全部 exit2 且消息匹配 spec；正例/A1/`--json`/`check` 全部通过；app-dev 机械替换反例仍 exit0 但快照消失。
- 证据: `Temp/V2-skill/transcript-candidate-02.txt`；`docs/reports/V2-skill-evidence.md`；`git grep ';;'` = 55 处全迁移/负例，examples = 0；diff-check exit0。
- 决策: 当前段用候选02/2.0.0/825；candidate-01 只作历史保留；不宣称 V2 Agent 收益（对照仍未跑）。
- 下一步: 等 lead 决定是否派 V2 同题 Agent 对照；候选/规范再变时同步当前段并保留历史。
- 阻塞: 无。


## [2026-12-06] 清理 VERIFICATION 中“ZS 语言”引用

- 来源: team-lead 轻量启动「审计发现 VERIFICATION.md 第 17 行仍引用任务书原文 ZS；当前交付物统一用 LFZ」。
- 完成: 将 §1.1 引用改为意译，明确“设计 LFZ 语言的开发指南……供编程 Agent 使用，使 Agent 能用 LFZ 顺利编写代码”。
- 审计: `.opencode/skills/lfz-programming/**` 与 `docs/guide/ai/**` 的 `ZS`（含大小写词边界）命中 0；历史快照/外部证据未改。
- 证据: 仅 `VERIFICATION.md` 1 文件 1 行变更；`git -c core.whitespace=cr-at-eol diff --check -- .opencode/skills/lfz-programming/VERIFICATION.md` exit0。
- 决策: 不触碰 SKILL 行为/示例/候选02 版本绑定；不提交/委派。
- 下一步: 等 lead 决定 V2 Agent 对照；候选/规范变化时同步。
- 阻塞: 无。


## [2026-12-06] 发布后清理已删除 Temp 路径并 dist 复跑

- 来源: team-lead 补充任务「Temp 已清理，active AI skill/AI 指南仍引用已删除路径；当前改 dist，历史改归档，并 dist 复跑」。
- 完成: 当前候选路径统一 `dist/lfz.exe`；T30 历史候选改 `dist/archive/lfz-v1.4.0.exe`；证据改 `app/DEV_RECORD.md` §9.7 / `docs/reports/V2-app.md` / `docs/reports/V2-skill-evidence.md` / `docs/reports/T30-skill-evidence.md`；T30 CSV scratch 路径改 `Temp/lfz-skill-orders.csv`。
- 复跑: dist `lfz 2.0.0`，SHA `7088DB02…FBD39`；7 示例 check 全 0，`01`–`05`、`07` run 0，`06` `--max-steps` run 2（ExecutionLimitError）；负例 `;;` run 2。输出与候选02 一致。
- 证据: `Temp/dist-rerun-summary.txt`（本轮运行摘要）；`docs/reports/V2-skill-evidence.md` §10；`git grep 'Temp/V2\|Temp/T30' -- .opencode/skills/lfz-programming docs/guide/ai` = 0；diff-check exit0。
- 决策: 不改 SKILL 语义/示例逻辑；仅替换失效路径并标明历史归档；不宣称 V2 Agent 收益（对照未跑）。
- 下一步: 等 lead 决定 V2 Agent 对照；dist/规范再变时同步。
- 阻塞: 无。


## [2026-12-06 22:40] V2 Agent 对照准备：PLAN/TASKS/ADDENDUM（未派学生）

- 来源: team-lead 子任务「完整启动。闭合缺口『V2 Agent 对照未跑』；本轮只做准备，不派学生」。
- 完成: 复读 `docs/validation/t30-agent-eval/` 的 PROTOCOL/DISPATCH/TASKS/GUIDE-ADDENDUM、`student_wrapper.py`、`prepare_eval.py`、`verify.py`、`hidden/oracle.py` 与本人 T30 STATUS/JOURNAL；核 `v1.4.0`/当前 SKILL 与 `dist/lfz.exe` SHA；写 V2 对照计划、两状态机题面、NEW 组 V2 速查增量；明确 OLD/NEW 双指南、4 会话、行为-only 评分、22–24 hidden、token 不强制、抽签顺序、R304 窗口错开、与 T30 的 10 点差异。
- 产出: `docs/validation/v2-agent-eval/PLAN.md` 24,620 B SHA `65A41B9D…A568`；`TASKS-v2.md` 7,891 B SHA `80B69965…1C38`；`GUIDE-ADDENDUM-v2.md` 10,189 B SHA `7C5EB89A…0B9C`。未创建 hidden/verify/wrapper/DISPATCH/PROTOCOL/freeze/manifest；未派学生/未运行 LFZ/未构建。
- 证据: OLD `git cat-file blob v1.4.0:.opencode/skills/lfz-programming/SKILL.md` = 93,310 B / `6AB24E3A…64CB`，`enum`/`switch`/`命名实参` 词面 0，含 `§6.9`；NEW 当前 SKILL 115,414 B / `53234CB7…6F4F`；候选 `dist/lfz.exe` 1,488,384 B / `7088DB02…FBD39`；三文件无行尾空白；`git -c core.whitespace=cr-at-eol diff --check` exit 0（仅既有文件 LF→CRLF 警告）。
- 决策: OLD 用 v1.4.0 指南、NEW 用当前 V2 指南 + addendum；共享 TASKS 只保留“V2 已删除旧 `;;`、最终不得有调试输出”的兼容说明，不向 OLD 泄露 `; … ;`/enum/switch/命名实参；评分只测行为，不检查源码形状；token 预算不可强制，`budget_ok=null`；不预设收益，结论只写“对照执行完毕，结果如实报告”。
- 下一步: 等 team-lead 审阅批准；下一轮建快照/hidden/verify/wrapper/dispatch/freeze，掷币定序后派 4 个 DeepSeek flash 学生，评分交 verifier 独立复核。
- 阻塞: 无（V2 Agent 对照未运行，等待批准）。


## [2026-12-06 22:47] V2 Agent 对照材料建设：guides/PROTOCOL/DISPATCH/hidden/wrapper/verify/prepare/sandboxes（未冻结/未派学生）

- 来源: team-lead「PLAN 已批准，执行 §12 第 2–5 步；只建材料，不冻结、不派学生」。
- 完成: 生成 OLD/NEW 指南原字节快照；写 `PROTOCOL-v2.md`/`DISPATCH-v2.md`；建 `hidden-v2/`（24 case = 12 CSV + 12 函数 probe、README、HIDDEN.sha256）；写 V2 `student_wrapper.py`/`verify.py`/`prepare_eval.py`（含 `--check`）；更新四个学生 agent 权限；建四个沙箱与公开 CSV；跑 oracle/verify self-check、probe 注入验证、好/坏样例 dry-run、wrapper dry-run。
- 产出: `guides/OLD/SKILL.md` 93,310 B `6AB24E3A…64CB`；`guides/NEW/SKILL.md` 115,414 B `53234CB7…6F4F`；`PROTOCOL-v2.md` 12,680 B `1374BFA9…CE82`；`DISPATCH-v2.md` 11,194 B `940D3B44…C9ED`；`hidden-v2/oracle.py` 10,090 B `DAD91EC3…1979`；`HIDDEN.sha256` 1,110 B `595F2739…67AA`；`student_wrapper.py` 15,980 B `BACB9E16…4098`；`verify.py` 31,474 B `94A6BE11…5784`；`prepare_eval.py` 6,582 B `C32848D8…377A`。
- 证据: `oracle.py --self-check` PASS（24/12/12，hidden `595F2739…`）；`verify.py --self-check` PASS；probe 注入在 `dist/lfz.exe` 实跑（enum+嵌套 switch+命名实参+attempt，marker 可解析）；好样例 A/B 各 12/12 PASS、field_misuse 0；坏样例 A 6/12 FAIL、field_misuse 6；wrapper A-OLD 首次 check/run exit0、sealed 使用、首次后 events=2/rejects=0，第二次 run 使用 solution，`../input.csv` 拒绝只写 rejects；`prepare_eval.py --check` `CHECK_OK` files=11/hidden=14；dry-run 证据 `Temp/V2-agent-eval/dryrun/`（SUMMARY.md）。
- 决策: 隐藏 24 条（不是 22）以保持每任务 12 条矩阵；probe 只测 `next*` 标量参数，CSV 测 `summarize*`；`field_misuse` 保留 T30 键名并细分 state_transition/field_validation/csv_rejections/function_rejections；token `NOT_ENFORCED`、`budget_ok=null`；不检查源码是否使用 enum/switch/命名实参。
- 下一步: team-lead 复核 SHA/R304 窗口；批准后 `prepare_eval.py --out` 写 freeze receipt、掷币定序、派 4 学生；评分交 verifier。
- 阻塞: 无（未冻结/未派学生/未评分，等待批准）。


## [2026-12-06 23:06] V2 Agent 对照评分：4/4 PASS、12/12、未观察到防错优势

- 来源: team-lead「V2 Agent 对照 4 名受控学生已全部交卷；按 PROTOCOL/PLAN §6 评分、写结果报告；不重跑学生/不改 hidden/verify/solution」。
- 完成: 从 opencode session API 导出 4 份 raw transcript（`Temp/V2-agent-eval/transcripts/<ID>.messages.json` + `*.session.json` + `index.json`）；从 ledger/sealed/solution/transcript 建 `Temp/V2-agent-eval/manifest-v2.json`（候选/材料/hidden/model/budgets/order/4 sessions/events/rejects/usage）；运行冻结 `verify.py --manifest`；写 `docs/reports/V2-agent-eval-results.md`；生成 4 个 per-session JSON 与 summary。
- 结果: 4/4 会话 PASS；每会话 12/12 hidden（6 CSV + 6 函数 probe）；first_run 4/4；field_misuse=0；源码首稿=终稿（debug_iterations=0）。OLD 2/2、NEW 2/2 全对，**未观察到 V2 指南的防错优势**；N=4 个案，不做统计/因果/普遍提升。
- 逐会话: A-OLD 12/12/2 calls/49,017 token/7,110 output；A-NEW 12/12/2/47,967/8,414；B-OLD 12/12/2/45,545/5,371；B-NEW 12/12/3/40,249/8,456。所有会话产品调用 ≤6、wall ≤44 s、steps ≤10；token 均 >32k、3/4 输出 >6k，但 token 不可强制，`budget_ok=null`。
- 证据: manifest 13,056 B SHA `f1838a1b…85b64`；verify 输出 11,574 B SHA `4eeda00f…3a905`；summary SHA `fa53a947…93db`；报告 10,465 B SHA `a6986ef6…cad0c`；候选 SHA 前后 `7088DB02…FBD39`；`verify.py`/`oracle.py` SHA 未变（`94A6BE11…` / `DAD91EC3…`）。
- B-NEW 遗留: `bad.csv` 自建负向自查；第 3 次调用 `run solution.lfz -- bad.csv` exit2、stderr 522 B（`non-transition: closed + assign`），未改源码；评分只复制 solution + hidden CSV，`bad.csv` 不进入评分目录，不影响 12/12。
- 披露: 实际并发派发、声明顺序不等同受控顺序；wrapper 非 OS 沙箱；NEW 指南 115,414 B vs OLD 93,310 B 存在长度/版本混杂；hidden 24 非穷尽；freeze receipt 的 status 字段仍为工具生成的 `PREPARED_NOT_FROZEN`，本轮按用户给的 seed/bit/order 评分。
- 下一步: verifier 独立复核 manifest/verify/transcript；requirements/PPT/交付清单同步“对照执行完毕、未观察到防错优势”；不重跑学生、不改评分器。
- 阻塞: 无。

## [2026-12-07 21:21] 修正 AI skill 至现行 2.0.1 并完成复验

- 来源: team-lead 任务书《让编程 Agent 用 LFZ 写代码的唯一负责人（评分项 4 一半 + 支撑评分项 5）》；补充指令要求按 OpenCode 官方文档修正“必须重启”、区分历史 V2 Agent 口径。
- 完成: 修正 SKILL/README/prompt-template/VERIFICATION 与 docs/guide/ai/README 的版本、REPL/fmt、24 条陷阱计数、enum 类型、findIndex/79 内置、章节导航、T20 历史 formatter 与 §6.10 候选02 口径；在现行 dist 复跑 7 示例、§6.9 示例、V2 正例、关键负例、REPL、fmt、lfz test --json；只改本人交付物，未碰 tutorial/spec/src/tests/旧冻结证据，未 commit/tag/push。
- 产出: .opencode/skills/lfz-programming/{SKILL,README,prompt-template,VERIFICATION}.md、docs/guide/ai/README.md；证据 Temp/aidx-reverify/final-check.txt（临时件）。
- 关键数字: lfz 2.0.1 / 1,485,824 B / SHA E53AB450…49D2；7 示例 01–05、07 check/run 0，06 check0/run2；§6.9 四例 run0；V2 正例 run0；负例均预期 exit2；lfz test --json 248/248 exit0；repl exit0；repl --json exit2；fmt exit0 且原文件字节不变。
- 决策: 不重排 §6.3–§6.10，仅加导航；历史 v2.0.0/825/候选02 原值保留并标注历史；V2 Agent 对照记为“已执行、N=4、未观察到优势”，明确 NEW 是冻结快照、不是本次修订版，不虚构新实验。
- 下一步: 等 team-lead/verifier 抽查；若需新版受控 Agent 验证，另派全新 Agent 执行最小任务基线。
- 阻塞: 无。

## [2026-12-07 21:27] 独立验收补正：历史口径、T30 边界、触发措辞

- 来源: team-lead 独立验收反馈（5 条）：§0.6 旧 T15/1.4.0 口径、§4.6 非当前性能、§6.1 “本轮”、README T30 复跑边界、README 自动触发保证、git diff --check CRLF 假阳性。
- 完成: SKILL §0.6 改为 T14/T15 历史口径（当轮 73、1.4.0）并写明现行 79；§4.6 标明历史计时来源（VERIFICATION §8.2，2026-09-27，v1.0.1）且不是 2.0.1 性能证明；§6.1 改 T11-③ 历史轮次；§6.2 改 T12 当轮；清理历史段“本轮/当前 N 内置”为“当轮”。README T30 明确只复跑四条正例、未复跑全部 18 例；触发说明改为可用/可被选择、必要时 @lfz-programming；V2 对照明确 NEW 为冻结快照、不是本次修订版。README/prompt/VERIFICATION 历史轮次计数同步改“当轮”。
- 静态: 关键旧串（REPL 未实现/21 条/当前T15新增attempt/本轮为1.4.0/下表为实测当前/### 6.1 本轮/当前73-75内置/都会命中本 skill/复跑同一组示例）0 命中；docs/guide/ai/README 与 SKILL 从导航起逐行一致；git -c core.whitespace=cr-at-eol diff --check exit0。
- 动态: Temp/aidx-reverify/final-check-2.txt；7 示例 check/run 正常（06 设计性 run2），四条 §6.9 正例 run0，V2 正例 run0，repl run0，repl --json run2，fmt run0；dist SHA 未变。
- 决策: 不重跑 2.0.1 性能、不虚构当前计时；不把历史 18 例或 V2 对照归为当前新 skill 验证；不碰 tutorial/冻结文件/其它 owner；不 commit/tag/push。
- 下一步: 等 team-lead/verifier 复核；如需当前性能或新版 Agent 验证，另开任务。
- 阻塞: 无。

## [2026-12-07 21:29] 最终收尾：§4.6 源码定位修正

- 来源: team-lead 最终验收指出 `SKILL.md` §4.6 行号漂移（`:1496`/`:385` 已过时）。
- 完成: 改为函数/symbol 定位并附当前行号：`src/evaluator.rs` 的 `arith` 中 `Value::Str + Value::Str` 分支（`format!("{a}{b}")`，当前约 :3328）；`src/builtins.rs` 的 `b_push`（当前约 :633–637）调用 `array_snapshot`（当前约 :410–413，`xs.borrow().to_vec()`）。同步 docs/guide/ai/README 镜像与 VERIFICATION §8.2。
- 证据: 源码核对 `evaluator.rs:3328`、`builtins.rs:410–413/633–637`；旧 `:1496`/`:385` 0 残留；其它 `*.rs:行号` 0 残留；镜像 body-identical=True；`git -c core.whitespace=cr-at-eol diff --check` exit0。
- 决策: 只用稳定函数名 + “当前约”行号，避免后续漂移；不改源码/spec/历史冻结；不 commit/tag/push。
- 下一步: 等最终验收。
- 阻塞: 无。