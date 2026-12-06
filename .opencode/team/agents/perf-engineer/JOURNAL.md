# perf-engineer — 工作日志
> 只追加，最新条目在最上方。
## [2026-09-27 12:06] P6 — LFZ vs Python 性能基准与报告交付
- 来源: team-lead 任务书「P6 性能基准与报告（评分项 3/10 分，交付物 4）」
- 完成:
  1. 建 `benchmarks/`：6 基准（数值循环 / 函数调用 / 递归 / 数组内建 / 结构体字典 / 字符串），每个含功能等价 LFZ + Python 实现（同算法同规模，输出经 stdin 传 N）。
  2. 写一键 harness `run_all.py`（仅标准库）：预热 2 轮 + 计时 5 轮取中位数（附 min/max）+ 每轮断言 LFZ 输出 == Python 输出；单列 noop 启动基线 + net 值；写 `results/raw.json`。
  3. 执行测量并产出 `docs/reports/performance.md`（方法/环境/数据表/结论/瓶颈/局限/期望输出）。
  4. 探针定位两处超线性：`push` 整表拷贝 O(N²）、struct 字符串键线性扫描 O(N²）。
- 产出:
  - `benchmarks/{run_all.py,README.md}`、`benchmarks/lfz/*.lfz`、`benchmarks/python/*.py`、`benchmarks/fixtures/noop.*`、`benchmarks/results/raw.json`
  - `docs/reports/performance.md`
  - 证据：`cargo build --release` 全量重编 0 warning/0 error（3.08 s）；`python benchmarks/run_all.py --warmup 2 --runs 5` → 18/18 输出一致；noop 启动 LFZ 11.67 ms vs CPython 42.34 ms。
- 决策: ADR `[2026-09-27 12:06] [perf-engineer] P6 性能基准基线与两处超线性退化上报`（已追加 DECISIONS.md）。
- 下一步: runtime-dev 按报告 §6 优化后，perf-engineer 复测更新数据。
- 阻塞: 无。

## [2026-09-22] 角色初始化
- 来源: 团队初始化（系统构建）
- 完成: 角色定义与活文档建立
- 产出: `.opencode/agents/perf-engineer.md`
- 下一步: 等待 team-lead 调度

## [2026-10-25] T12实现前性能基线
- 来源：team-lead委派T12-03，用户要求特色、实用、Agent友好与高效。
- 完成：完整启动；阅读旧报告和当前源码；新增有界运行器，19测量单元各预热2/正式7，133次正式运行输出全部校验一致。
- 产出：benchmarks/t12/run.py、results/before.json、before-small.json、docs/reports/T12-performance.md；两命令exit0。旧exe原hash保全Temp/t12-perf/lfz-before.exe。
- 建议：优先StructObj字段索引（实际Vec扫描）；保留原始重复键first-match及排序/别名；应用避免循环push。未修改runtime或他人产物，未Git。
- 下一步：新release exe后复测旧负载并增加JSON/CLI入口开销。
- 阻塞：无；第二阶段依赖新实现，按调度释放slot。
## [2026-10-25] T12首版性能回归及JSON/CLI测量
- 先冻结阈值及一次交错复查规则，再测hashfb8e…f47d。19旧单元16过线，numeric100k/500k、string2k初测及复查仍超线，立即报team-lead修复；不调整门槛。
- struct8k降时约71.8%，small4/16/64均过线；只限定样本。6JSON+3CLI单元输出独立oracle一致；JSON三档字节/总耗时/启动占比已记录。
- 新增new_features.py/recheck.py、after/after-small/recheck/comparison/new-features JSON，报告及自身记录更新；未改源码，未Git。
- 下一步：修复最终hash后重测，当前释放slot。

## [2026-10-25] T12最终同执行路径复测仍超阈
- 来源：team-lead要求控制旧Temp/newdist路径条件；原阈不变。
- 完成：final_compare.py将旧新exe先copy同一Temp/T12/perf-subject.exe，启动前核hash；每换bytes预热2+7，case组次序交替。19项16过线3超阈，所有输出正确。
- 数值500k同路径旧104.259/新189.340ms，dist探针171.409ms；路径差异机制未知，不能据另一诊断99ms宣布已解决。struct8k约78.1%局部降时，小对象均过线。
- 产出：final-same-path.json、final-new-features.json、报告及自身记录；全部旧失败证据保留。JSON/入口63次正式输出全一致。
- 下一步：效率门槛未通过，继续诊断超阈；已通知verifier可开始功能验证。释放slot。

## [2026-10-25] 修复版复测脚本准备
- 来源：team-lead预告while空Env候选，等待最终hash。
- 完成：final_compare显式new-binary/expected-new-sha参数、old固定hash、每轮核hash；--help exit0；fb8exe保全副本。原19阈及30%目标未动。
- 未执行候选计时；等正式hash和构建/测试结束后再复测全组，当前释放slot。

## [2026-10-25] 7641修复版全组性能测量及环境限制
- 来源：team-lead确认最终1.4.0/821760B/hash7641，构建测试已停。
- 初始Python-c readiness cwd异常但shell继续测量，fixed-same-path为诊断批，诚实披露。随后新增readiness.py，CPU9.55%/旧noop13.232ms达原线；再择窗全组测量一次。
- fixed-idle-same-path19项13过线，后半6项新旧均超原线，按冻结规则环境不确定不放行；numeric500k105.462→91.254ms、struct8k94.963→22.746ms，dist500k107.484ms。
- 新功能组最终每启动核hash，fixed-hashchecked-new-features九单元63正式输出oracle一致。报告开头最新结论重写，历史失败/路径控制/诊断均保留；原19门槛/30%struct目标未动。
- 下一步：需另安排稳定静默窗口处理环境不确定，当前不自行无限重测；释放slot。未改源码、未Git。

## [2026-10-25] 预指定CPU0控制实验仍未通过整体门槛
- 新增进程内affinity控制，父先mask=1、子创建继承、finally恢复；两harness原16777215/active1/restored16777215均验证。官方说明已核查并引用。测前方法落盘后执行，原阈不变。
- fixed-cpu0-same-path19项12过线、5环境不确定、2略超原线（array50k、小对象4键），未隐藏；JSON/入口9项输出全正确。数值500k94.414ms、struct8k23.704ms。
- 原始JSON全保留，报告最新结论更新；大量old也超原参考，依预定规则不再自选窗口，待root静默冷却安排。未源码/Git，当前收工释放slot。

## [2026-10-25] 固定静默90秒/换bytes等待5秒控制窗口完成
- team-lead安排其它agent静默，测前方法落盘，不挑最快读数；未绑核、90秒静默，每次subject换bytes固定5秒，再2+7。readiness CPU11.69%/旧noop15.098达标；全19组原序完成一次。
- quiet1四份JSON完整保留，GetProcessTimes user/kernel及wall逐轮记录，所有273旧/新/探针+63新功能正式输出正确。
- 13项在原线内、5环境不确定、1startup超线，整体仍未通过。numeric500k107.422→90.379、struct8k92.184→21.535约76.6%降时；阈不放宽，不用局部收益抵消失败。
- 报告开头及完整CPU/wall表已更新，历史失败保留；不自行追加窗口。未源码/Git，收工释放slot。

## [2026-10-25] opt2正式主产物唯一全组测量完成
- 来源：team-lead确认release-manager批准opt-level2产物47ED/759808B，构建测试已停止。测前方法落盘，默认未绑核每copy等5秒，原2+7/顺序/阈不变，只此正式hash一次完整全组。
- opt2-same-path273正式输出正确、opt2-new-features63正式输出oracle一致、逐轮hash核验；opt2-assessment绑定SHA。
- 15项过原线、3环境不确定、1map8k超线，R304 OPEN，不能宣布整体效率通过。numeric500k90.804ms、struct8k21.198ms约77.3%降时；string4kpaired慢28.8%也明确披露。
- 最终报告顶端更新，原FB8/7641/路径/CPU0/quiet1失败证据全保留；不虚构LLVM微因，不以包体/主循环抵消未过项。当前作为可审阅候选checkpoint，测量结束已通知root，其它任务可恢复。未源码/Git，收工释放slot。

## [2026-10-27] T13双基线测前冻结
- 来源：team-lead全自动连续推进任务，先准备、禁止开发期间计时。
- 产出：benchmarks/t13/freeze.py、run.py、protocol.json；docs/reports/T13-performance.md。协议SHA74934a4e…，原19线/源码oracle不变；三标签轮转，9能力双标签，固定5秒/2+7。
- 证据：两脚本AST解析PASS，19项，预计532正式/152预热；实际启动计时0。T12 47ED字节已项目内小副本保全。
- 下一步：最终hash/准许后只跑一次全窗并保全partial/失败，不择窗改线。

## [2026-10-27] T13最终候选零启动预检
- 产出：benchmarks/t13/results/preflight.json；旧149b/T12 47ed/新9cda三hash与761344B、protocol hash、src/Cargo hashes、原mask16777215全部核对成功。
- 命令：run.py --new-binary dist/lfz.exe --expected-new-sha 9cda0c6fd5d85178335e8b758a843fc5f66574826bab4a80f2418a318e171cf9 --output Temp/t13-perf/final-window.json --preflight，exit0。
- 未启动解释器/未计时，等待独占准许。

## [2026-10-27 19:46] T13唯一双基线窗口收工
- 来源：team-lead明确独占准许；其他项目agent静默，最终9cda/761344B冻结。
- 命令：run.py --new-binary dist/lfz.exe --expected-new-sha 9cda0c6fd5d85178335e8b758a843fc5f66574826bab4a80f2418a318e171cf9 --output benchmarks/t13/results/final-window.json，exit0。一次完整窗口，无重跑排样；原19线15PASS/2环境不确定/2FAIL，R304 OPEN。
- 证据：final-window.json SHA74cdf505…，19×3×7+9×2×7+7=532正式及152预热全部输出/hash正确，src/Cargo/protocol前后一致。assess.py零启动复核全PASS，并用Temp新输出复算字节完全相同。
- 产出：T13-performance.md 12715B；原19组三标签/9能力全表，包含map2k、小对象4失败、map8k/string2k环境不确定和string8k/JSON stringify4k等paired回归，不以消分配替代性能结论。
- 下一步：独占已释放，verifier独立审计；不新增profile或择窗凑门槛。
- 阻塞：整体效率R304未通过；测量任务完成。

## [2026-11-03] T19测量准备收工
- T19-performance-plan/benchmarks/t19/prepare.py与prepared证据落盘；prepare-only exit0，小样4174B/37行，独立重解析oracle一致，0 LFZ/0网络/无大文件。
- 规划最终hash独占窗口、10/100/300MiB OS峰值和warm-cache5轮；尚无实测，R304OPEN。未改产品/旧测试/性能原线，不编译/Git，等待最终GO。

## 2026-11-04 runner已准备，未测量
benchmarks/t19/measure.py、stream.lfz、whole.lfz、reference.py已落。prepare-only实际exit0，product_invocations=0/measured=false，协议绑定候选5d2219f…/1041920B但尚未启动其check/run。每新进程打印恒定小JSON→input空prompt活进程握手→OS PeakWorkingSetSize→父释放input→wait；处理wall截至父收到JSON行，握手采集等待另列总exit时间；Python同任务无hash计时参考，各规模stream/Python交错，10MiB另whole基线，一预热五正式共42样本。每样本输出/峰值/时间/失败逐件落盘，any失败停止保全不择轮，候选hash初末锁定，输入生成/独立二次oracle窗外。
当前只prepare-only/AST通过，LFZ新驱动和OS峰值API尚未实际验证；必须root另GO无并发后先小样驱动check/run+live峰值/握手，再生成10/100/300MiB。没有大档/产品启动/网络/编译/Git，不套684成绩当性能。R304OPEN。测量入口python -B benchmarks/t19/measure.py --run --binary target/release/lfz.exe --expected-sha FINAL --root Temp/T19-perf/window01；不要在其它验收进行时执行。
## [2026-11-04] T19唯一规模窗口完成
- ALL QUIET后修共享cell单闭包，初两驱动原文保全；小样与64MiB OS peak负对照过。
- window01三档42/42通过，stream peak约6.5MiB不随10→300MiB线性增长，whole10约34.9MiB；300LFZ9.336s对Python6.244s，LFZ慢49.5%披露。
- T19-performance报告/111项证据manifest齐，无重跑择窗或修改产品；已释放窗口，R304OPEN，不T20/automation。

## [2026-11-20] T28 固定对照驱动
- 8 个 LFZ 测项，两版 1+6 轮，112 次；追加 Python 同题 2k/4k/8k 共 21 次，分别保全原始结果。
- 实际仅用 Python 静态载入和生成全部夹具，核对旧协议源码。定向窗口与 R304 待 team-lead 使用最终产物运行，未编译或改动旧测试与门槛。

## [2026-11-20] T28 剩余开销诊断已准备
- 总调度报告正式窗部分结果后追加单独诊断脚本，仅项目内轻量文件操作。SHA256 90cbad5d05d46e27b2321d8b904a00b44172da967b98a64afbbdbbead9df8a06，待主调度在正式窗结束后执行。

## [2026-12-03 16:32] T30 CSV→JSON 性能准备与 Python oracle
- 来源: team-lead 本轮并行准备任务；只设计协议/输入/参考，不启动 LFZ、编译或计时。
- 完成: 按 T30-contract §3–7 与 R-306/R-144 冻结三档10k/100k/1M、种子20261203、64组与5/7匹配、引号/Unicode/BOM/未匹配非法金额、i64检查及无尾 LF JSON；生成器、DictReader/dict/json 参考和索引公式独立自检已完成。计划详细说明 print 传输与无尾 LF payload、启动/近似净时、峰值 OS 负控和待交付验证器 schema。
- 产出: `benchmarks/t30/{generate,reference,selftest}.py`、`benchmarks/t30/results/inputs/orders-{10000,100000,1000000}.csv`、`docs/reports/T30-performance-plan.md`；`python -B benchmarks/t30/selftest.py` exit0；输入 SHA `2d6d12d2…3badebb`/`5a7dd39d…48216a`/`4838160a…d0878`，完整哈希及 Python oracle 见计划表；`git diff --check` exit0。
- 决策: 无跨角色 ADR；本任务未定义新语义或改动原 R-304 门槛。
- 下一步: runtime 接线及功能/资源验收后，由 team-lead 冻结候选/停源码并明确 GO，再开发 LFZ driver、正式 runner/verify_results.py，执行唯一窗口与独立复验。
- 阻塞: 尚无冻结候选/测窗 GO；本轮未有 LFZ 计时数据。

## [2026-12-03 22:44] T30 CSV 性能 harness 准备与三档 dry-run
- 来源: team-lead 子任务（候选02上准备 driver/harness/verify，只做正确性 dry-run，不启动正式计时）
- 完成: 写 `benchmarks/t30/driver.lfz`（#42，一次 csvGroupSum 四键 config + argv()[0]，print(jsonStringify(result))）；写 `noop.lfz`/`noop.py`、`harness.py`（dry-run/freeze/受保护 measure）、`verify_results.py`（manifest v1 六步验证，要求外部 freeze）；候选02上三档各执行1次（非计时），剥离恰一传输 LF 后 payload 与 oracle 逐字节一致，exit 0，stderr 0B。
- 产出: `benchmarks/t30/{driver.lfz,noop.lfz,noop.py,harness.py,verify_results.py}`；`benchmarks/t30/results/dry-run/{dryrun.json,freeze-dryrun.json,independent-check.txt,orders-*/{stdout,stderr,payload}.bin}`；`docs/reports/T30-performance-harness.md`；计划末尾加准备进展链接。driver SHA `3377fbb7…2a8e`，harness `05fe0285…709d4`，verify `587d18dc…4fa83`；dry-run 10k/100k/1M payload SHA 分别 `a35f9e98…b2fae`/`0e604f11…d210bd`/`a7d488b1…808f3`，raw stdout 为 payload+1B LF。
- 决策: 无跨角色 ADR；正式 freeze 仍待 GO 后生成，dry-run freeze 明确 mode=dry-run 不可当正式回执。
- 下一步: 等源码停写、候选02冻结、无并发重负载与 team-lead GO；先 formal freeze 并外部记录 SHA，再 measure（1预热+≥7正式/侧/档、交替、启动、内存/负控），最后独立 verify；R304 另窗。
- 阻塞: 正式窗口未 GO；内存采样代码未实跑（需 64MiB 负控）；verify 成功路径尚无真实 measured manifest 可跑。
## [2026-12-03 22:54] T30 CSV 正式性能窗口 window-04 完成
- 来源: team-lead 正式 GO（候选02冻结、源码停写、无并发重负载；仅此窗口，不测 R304）
- 完成: formal freeze + measure + verify 自检。三档 10k/100k/1M 各 1 预热 + 9 正式/侧/档，交替 L,P/P,L；整进程 perf_counter_ns；启动 noop 9/侧/档；内存 5/侧/档 + 64MiB 负控（peak 79,892,480 > current 12,394,496，marker 存活）。54 正式 + 6 预热 + 54 启动全部 exit 0、stderr 0 B；30 内存样本 marker 存活。
- 结果（整进程中位）: 10k LFZ 14.6320ms / Python 92.1202ms（0.1588，6.296×）；100k 57.4826 / 250.5119（0.2295，4.358×）；1M 498.9063 / 1844.8235（0.2704，3.698×）。近似净时 LFZ 5.6919/48.5529/489.9693ms，Python 27.0859/186.4890/1779.6129ms；峰值中位 LFZ 5.633/5.719/5.746MiB，Python 16.023/15.898/15.695MiB。诚实口径：native 融合 CSV 路径 vs Python stdlib+用户层循环，不是通用解释吞吐。
- 产出: `docs/reports/T30-performance.md`；`benchmarks/t30/results/window-20261203-04/freeze.json`（SHA `7F1B8E1E…390B`）；`.../run/manifest.json`（SHA `AD9BBA51…CE16A`）；`.../run/verify-selfcheck.txt`；原始证据 261 文件/242,816B。候选 SHA 前后 `E7C2CD40…CEA8194`。
- 失败/中止窗口（保留、未复用）: window-01 noop.py 文本模式 CRLF 导致 Python 启动探针失败；window-02 验证器不兼容源码 manifest UTF-8 BOM；window-03 验证器对 source-manifest 大写 SHA 大小写敏感。每次修复验证器/探针后独立重开窗口；window-04 为唯一有效窗口。
- 决策: 无跨角色 ADR；报告只给 runtime-dev 优化建议，未改产品；R304 另窗。
- 下一步: 交 team-lead/verifier 独立复算；不自行宣称独立验收；R304 按原协议另窗。
- 阻塞: 无（正式窗口完成）；独立验收与 R304 未做。
## [2026-12-03 23:04] T30 候选02 原 R304 独立窗口复验
- 来源: team-lead 正式 GO（另窗 R304，不与 CSV 窗口拼接/复用；无其它重负载/构建/学生）
- 完成: 按 `benchmarks/t13/protocol.json` 原 19 项、old/t12/new 三标签、2 预热 + 7 正式、5s settle、15s timeout、case index mod 3 标签旋转运行唯一完整窗口 `R304-20261203`。当前 worktree 的 t12 输入字节与协议 SHA 不一致且不改历史文件；从父项目只读复制原字节到 `Temp/T30-r304/frozen/`，并用原 `run.py` 逐字副本 `benchmarks/t30/r304_run_frozen.py`（仅改三处路径，SHA `fceef2ba…ef64`）运行。冻结基线 old `Temp/t12-perf/lfz-before.exe` / t12 `Temp/t13-perf/lfz-t12.exe` 哈希均与协议一致。
- 结果: **19 PASS / 0 FAIL / 0 ENVIRONMENT_INDETERMINATE**；532 正式 + 152 预热全部 exit 0、stdout 符合 oracle、stderr 0B；源码与候选前后不变。`struct_ops 8000` new 17.9315ms vs before 89.4598ms，降 79.9558%，原 30% 目标 PASS（上限 62.62186ms）。
- 产出: `docs/reports/T30-R304-revalidation.md`；`benchmarks/t30/results/R304-20261203/{preflight.json,window.json,assessment.json}`；window SHA `9d931894…131a`，assessment `97ffb42e…1955`，protocol `74934a4e…f1bb`；runner `fceef2ba…ef64`；原始 window 401,437B。作者 assessment 仍为 `REQUIRES_INDEPENDENT_REVIEW`。
- 诚实比较: 19 项均在原绝对线内，但 `noop`、`numeric_loop 100000`、`struct_small 4` 等 new 慢于 old/t12；逐项 new/old、new/t12 已在报告表中给出，未重设阈值/未择优/未重试。
- 决策: 无跨角色 ADR；不改产品/测试/规范/需求/看板；不跑学生/CSV 窗口；不提交/委派。
- 下一步: 交 team-lead/verifier 独立复算 684 条记录、阈值、基线与源码不变性；不自行宣称独立验收通过或 R304 关闭。
- 阻塞: 无（窗口完整）；独立验收未做。

## [2026-12-04 20:00] V2 候选 01 R304 全窗复验与 T25 微基准
- 来源: team-lead V2 任务书；用户要求 quiet 不干净就丢弃重跑，目标一份可交付的干净窗口。
- 完成: 候选 01（FA351B1D…A1552）上按原 T13/R304 协议（74934A4E…F1BB，19 项、2+7、5 s、15 s、旋转，阈值未改）跑 b/c/d 三个有效窗口；d 主窗 17 PASS/0 ENV/2 FAIL，`struct_ops 8000` 19.9600 ms ≤ 62.62186 ms（降 77.69%）。`struct_small 4` 三窗全超线（19.403/20.253/19.549 vs 18.7462），`string_map 8000` 两窗超线（24.011/23.314 vs 22.5214）。b 窗另 3 项失败在 c/d 转 PASS，判为波动。T25 新增逐样本交替 harness：无范围 numeric +11.3%（7/7）、map +16.3%（7/7）；有范围 numeric +41.3%（+31.195 ms，7/7）；O(k) k=8000 +85.615 ms（7/7）但超线性。零分配仅静态审查+时间证据，非 allocator 计数。用户清除其它 agent 的 `dir /s` 扫描后 quiet 才通过；attempt-01/02 保留作废。
- 产出: `docs/reports/V2-performance.md`（SHA 7EF85F41…F54C）；`Temp/V2/perf/{README.md,final-tables.md,R304-stability.json}`；窗口 `R304-20261204b/c/d/{window,assessment,preflight,run.log,quiet-*}`；T25 `T25-20261204{,b}/window.json`、`T25-interleaved/{window,run.log,quiet-*}`；新增 `benchmarks/t25/{v2_quiet,v2_bench,v2_interleaved,v2_tables,v2_interleaved_tables}.py` 与 `benchmarks/t30/r304_run_v2{,b,c,d}.py`。
- 决策: 原协议“一候选一窗口、不自动重试”被多窗口复现性检查偏离；依据运行前 quiet 最低选 d 为主窗，所有窗口原样保留、未删样本；已在 DECISIONS 追加 ADR（2026-12-04 20:00）。R304 OPEN，V2 性能合同未达成。
- 下一步: verifier 独立复算 b/c/d 与 T25；runtime-dev 对 numeric_while/map_callback/struct_small 4/string_map 8000 做 profiler 与定向 A/B；修复后安静窗口重跑 19 项；不改阈值。
- 阻塞: 无（窗口完整）；独立验收未做。

## [2026-12-04 20:45] V2 候选 02（lfz 2.0.0）R304 最终复验与 T25 final
- 来源: 用户任务书；候选 02 已冻结，要求最终性能复验。
- 完成: 候选 02（7088DB02…BD39，1,488,384 B，lfz 2.0.0）上按原协议（74934A4E…F1BB，19 项/2+7/5 s/15 s/旋转，阈值未改）跑两完整窗。A `final-r304` 16 PASS/0 ENV/3 FAIL；B `final-r304b` 16 PASS/2 ENV/1 FAIL；两窗失败项互不重合，**无一项两窗均 FAIL**。重点：`struct_small 4` A/B 18.1542/17.7606 PASS（c01 d 19.5493 FAIL）→ 修复；`string_map 8000` A 22.3275 PASS、B 22.7573 ENV（超线 0.2359，old 30.8758 也超线）→ 不再 FAIL 但余量 0.2 ms 级；`struct_ops 8000` A/B 25.5821/22.1309 ≤ 62.62186，降 71.40%/75.26%，目标 PASS。T25 final：numeric 0.9204（1/7）、map 0.9923（4/7）→ 修复；recursion 1.1844（6/7）残余；ranged numeric 1.4431（+32.027，7/7）；O(k) k=4000 +28.954、k=8000 +83.091（7/7，超线性）。
- 产出: `docs/reports/V2-performance-final.md`（SHA 0F742979…5928）；`Temp/V2/perf/final-README.md`；`final-tables.md`（65BA7DD6…82E8）；`final-r304/{window 098A7D51…9B4B,assessment 22A3563D…D296}`；`final-r304b/{window CB74E5AA…CD72,assessment B15DF357…69E0}`；`final-t25/window.json` 26FD7DEE…3E48；新增 `benchmarks/t30/r304_run_v2e.py` 3AB919F3…511D、`v2f.py` 9679B4AC…CE9A、`benchmarks/t25/v2_interleaved_final.py` 5E99CFC4…F68D、`v2_final_tables.py` DCBDBB34…B368。
- 决策: 因 A 窗内 old noop 16.5355 高于原 noop 线，按更严 quiet 11.4512 重开 B 作确认窗；两窗全部保留、未删样本，A 主窗/B 确认窗，不按结果择优。R304 OPEN；不宣称 19/19 或独立验收。
- 下一步: verifier 独立复算 A/B 与 T25 final；更安静机器复跑边缘项；runtime-dev 关注 recursion/启动/active-range/O(k) 残余；不改阈值。
- 阻塞: 无（窗口完整）；独立验收未做。

## [2026-12-04 21:05] V2 候选 02 六对 LFZ vs Python 描述性基准
- 来源: 用户任务书（交付物 3 的 V2 六对基准，描述性，不作 R304 绝对门槛）。
- 完成: 新增 `benchmarks/v2_python_scratch.py`（`run_all.py` 的 scratch 版，6 对/3 规模/2+5/whole-process wall/noop 启动基线/逐轮 stdout 断言），只写 `Temp/V2/perf/v2-python/raw.json`，不覆盖历史 raw。候选 02（7088DB02…BD39，lfz 2.0.0），Python 3.13.9；quiet old noop 12.019 ms 通过；affinity 默认 mask 16777215。18/18 单元 stdout 一致，候选 SHA 前后不变。
- 结果: 启动 LFZ 11.615 ms vs Python 52.798 ms（4.54×）；总耗时 LFZ 更快 14/18；net 纯计算多数更慢：recursion_fib 28 9.21×、function_calls 1M 2.70×、numeric_loop 1M 1.56×、struct_ops 40k 2.81×、string_ops 30k 1.83×；array_builtins 三档总耗时 0.217/0.237/0.618，1k/10k net 0.175/0.333。相对 P6：struct_ops 40k 1753.092→54.842 ms（31.97×）、string_ops 30k 1684.116→52.383（32.15×）、array_builtins 100k 82.487→50.512（1.63×）；numeric/function/fib 未改善。
- 产出: `docs/reports/V2-python-comparison.md`（SHA 7D7D655E…8A2B）；`docs/reports/performance.md` 顶部 V2 复核节（+13 行，T29/T30 原样）；`benchmarks/README.md` 顶部 V2 结论节（+9 行）；`Temp/V2/perf/v2-python/{raw.json C206BBEE…D2D8,run.log 2EB750DF…A19D,tables.md D3FB6222…B9EB,quiet-r01.json 2BE214FF…C665}`；历史 raw 未改（73AE01D4…37A6）。
- 决策: 描述性对照不套 R304 阈值；总耗时与 net 并列，避免用启动优势夸大计算性能；不宣称全面领先或全面落后。未改 src/tests/spec/需求/看板/app/docs guide/skill/PPT，未提交/委派。
- 下一步: verifier 复算六对 raw 与 R304 A/B；更安静机器复跑边缘 R304 项；不改阈值。
- 阻塞: 无。

## [2026-12-06 16:05] 两份 V2 性能报告加 2026-12-06 审计注
- 来源: 用户轻量任务；独立审查指出 R304/T25/Python 计时均为 2026-12-04 历史窗口，2026-12-06 最终审计未重测。
- 完成: 仅在 `docs/reports/V2-performance-final.md` 与 `docs/reports/V2-python-comparison.md` 顶部各加 2 行审计注：前者注明 R304 A/B 与 T25 为 2026-12-04 历史记录、未重测、R304 仍 OPEN（16/19×2）、不得宣称 19/19 或全面提速；后者注明 LFZ vs Python 为 2026-12-04 历史对照、未重测、结论限当时环境、不作通用吞吐承诺。未改任何数字、未改 R304 OPEN/GO 结论。
- 产出: 两份报告各 +2 行（`git diff --stat` 2 files changed, 4 insertions）；`STATUS.md` 覆盖更新并追加本 JOURNAL 条。未重跑任何计时。
- 决策: 历史计时与“当前日期认证”分离；若需 2026-12-06 当前认证，必须重跑并另写报告，本次不冒充。
- 下一步: 若最终审计要求当前计时，重跑 R304/T25/Python；verifier 独立复算历史窗口。
- 阻塞: 无。

## [2026-12-06 23:18] 新鲜 Python 对照复跑完成；R304 窗口因双基线缺失阻塞
- 来源: 用户子任务（完整启动）；先用冻结候选 dist/lfz.exe 复跑六对基准，再做 R304 独占窗口。
- 完成: 任务一按 2026-12-04 同口径（6 对×3 规模，2 预热+5 正式，noop 2+7，整进程 wall，每次运行 stdout 逐字节比较）复跑；quiet CPU 21.85%/old noop 12.5917ms 通过（v2_quiet.py 两行路径副本，原 Temp 旧副本已清理，改指同字节 dist/archive/lfz-v1.4.0.exe）。任务二按原协议/原阈值/原冻结输入准备，冻结输入 4/4 匹配；运行器 --preflight 在第 121 行因缺 Temp/t12-perf/lfz-before.exe 失败，窗口未开启、0 样本。
- 产出: docs/reports/V2-python-comparison-fresh.md（启动 11.354/50.711ms=4.47×；总耗时 14/18；net fib28 9.615×、function1M 2.931×、numeric1M 1.703×；18/18 一致）；docs/reports/R304-window-20261206.md（19/19 NOT_RUN，R304 OPEN 不变）；证据 Temp/perf-20261206/**（raw.json 0A0560D9…6AFF、consistency 5293056A…53F9、facts 59FAA6DD…A896、preflight 5E393635…99F8、SHA256SUMS.txt）。
- 决策: R304 不用近似二进制/不重建冒充（历史 rustc 1.98.1 vs 本机 1.100.1），不跑 new-only 假窗；六对差异按会话噪声披露，不称提速。
- 下一步: 恢复 old/t12 精确字节（149B184E…D5AB、47ED2BFE…261F）后开新完整窗；或 team-lead 授权协议变更。
- 阻塞: R304 双基线二进制缺失（详见报告 §4/§9）。
## [2026-12-06 23:48] R304 重建基线窗口：18/19，R304 OPEN；Python 六对同日复跑
- 来源: 用户 2026-12-06 授权（经 team-lead）：原冻结基线不可恢复，安装 rustc 1.98.1 重建 old/t12 并另开一窗。
- 完成: 便携 rustup 装 1.98.1-x86_64-pc-windows-msvc（rustc 1.98.1 / cargo 1.98.1）；v1.3.0 `53e6d88` 重建 old 732,672 B `8606FBF0…35BC`（原 766,464/`149B184E…`），`9fe5e40` 重建 t12 739,840 B `547A94BD…A73A`（原 759,808/`47ED2BFE…`）；`--version` 1.0.1/1.4.0，19×3 smoke 57/57。新增 `benchmarks/t13/protocol-addendum-20261206.json`（`9C7AAC30…83F4`）只绑定基线新路径/SHA；`benchmarks/t30/r304_run_rebuilt.py`（`F751740D…6262`）仅 2 处 diff。quiet CPU 20.5163%、重建 old noop 15.1801≤16.3071。单窗 19 项：18 PASS/0 ENV/1 FAIL；532 正式+152 预热全 exit0/输出对；FAIL=numeric_loop 10000 new 18.6215 vs 线 17.9676（old 17.4404 未超线→FAIL）；struct8 22.5382≤62.62186（降 74.8063%）。
- 产出: `docs/reports/R304-window-20261206.md`；`Temp/perf-20261206/r304/{window.json 3379B44B…FA6A,summary.json,window-run.log,smoke.json,quiet/quiet-r01.json,preflight-rebuilt.log}`；`Temp/r304-baselines-rebuild/{old,t12}/lfz.exe`；ADR `[2026-12-06 23:55]`。
- 决策: 原 SHA 不可恢复，不强行凑字节；增补只改基线配置，阈值/组序/冻结输入/判定零改动；本窗与历史 A/B 不混算；18/19 → **R304 OPEN**，不重跑择窗。
- 下一步: 若需关闭 R304，由 team-lead 决定是否在更安静窗口重跑或由 verifier 独立复算本窗；重建基线的接受范围需书面结论。
- 阻塞: 无（窗口完成）；R304 因 1 项超线仍 OPEN。
