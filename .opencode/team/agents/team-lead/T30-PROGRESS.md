# T30 执行账本

计划：`T30-EXECUTION-PLAN.md`；确认提案在主工作区同名角色目录；基点 `e09dfefa5a31316c631a2fb0f9e37e75dc2331be`。当前实现分支 `t30-csv-agent-guard`。本账本由 team-lead 维护，状态不从对话记忆推断。

## 开工依赖扫描（规范冻结前）

| 阶段/接口关系 | 检查结果与处理 |
|---|---|
| 规范、需求→前端/运行时 | 目前只有已确认提案，具体 EBNF/AST 与错误模板未冻结；阻止写实现，先交架构师与审阅 |
| 前端→运行时 | 新声明 AST 与字段 span 必须统一；架构师契约给明确结构，前端先行避免临时不编译 |
| CSV 解析→两内置 | 必须共享状态机；文件读取、安全预算与错误位置同约束，不得复制解析器 |
| 模块注册/formatter→前端/运行时 | src/lib.rs 归 tooling，AST 新变体可能影响 formatter；契约阶段提前列出消费点，再串行安排跨文件改动 |
| 黑盒→解释器/runner | 旧用例不删/不改弱；只在 CLI/runner 契约可运行后增量测试 |
| 性能→CSV 实现 | 冻结生成器、Python stdlib 同题与输出后才计时，不能用历史 string_ops 结果作证 |
| Agent 对照→新语法/指南 | 同题同预算，不能用旧 v2/v3 数字作因果对照；无改善也要如实报告 |
| 应用/指南→规范 | 示例与语法须引用最终 spec；不在草图阶段生成声称可运行的新语法程序 |
| Git 发布→所有阶段 | 仅 release-manager 可以提交；工作树未提交 diff 供审阅，不借题自动推送/合并 |
| 环境→所有实现验证 | Rust 位置未知；tooling 只做环境探查与基线，不动源码或 spec，可与规范定稿并行 |

## 调度记录

- T30-01：language-architect，`openai/gpt-6.1-sol#medium`，新会话 `ses_dc56a2904ffeJU9QtCAiKyA8mP`；输出三 spec 与 T30-contract，进行中。
- T30-02：tooling-dev，`openai/gpt-6-sol#medium`，新会话 `ses_dc569ea45ffes3exqHTMWQTghI`；输出 T30-environment，进行中。
- 两个旧子会话额度错误不是已完成；不沿用其状态。
- T30-02 首次返回报告已核读：Rust 1.90 编译成功，lib 532 passed/12 failed，exit101，后续目标未跑；未更动 src/tests。已复核 src/process_control/windows.rs 的 rustc 固定路径；同意在项目内准备真实工具链/夹具依赖，原会话第一次修正执行中。禁止改测试、伪造输出或删除首轮失败，须逐项定位再完整复测。
- T30-02 已完成（2026-12-03 14:37）：真实环境/夹具准备后串行与默认并行各726/0、exit0。已核两份原始日志全部15个 test result 汇总（含0 doctest）、报告/本人STATUS及 src/tests/Cargo干净状态。不是新产品验收，不需要重新派环境任务。首次失败原样保留，Temp清理会影响基线复现。
- 待 T30-01 返回后：需求更新与契约独立审阅，再按确切接口细化 RED→GREEN 任务。尚无任何新功能通过声明。
- T30-01 已交付（14:38）：核读 `T30-contract.md` 214行、架构师STATUS；三spec diff检查通过，src/tests仍无改。提交独立审阅前生成本人目录 `T30-spec-review.diff`（新contract未追踪，明确另读）。
- T30-03 进行中：requirements-analyst，6 Luna medium，新会话 `ses_dc55f1100ffeYQheB035SGahkK`。
- T30-04 进行中：verifier，6.1 Sol medium，新会话 `ses_dc55f5bc3ffe4vz9JWplFws1P1`；只审契约，不重复实跑旧基线，不修源码。
- T30-03 首次交付已核读：7条新待办需求、评分映射、本人STATUS/JOURNAL；小修正已返原会话：新订单示范不重复额外200行课程门槛，冻结release候选替代debug cargo run，未创建runner标待交付。已在原verifier会话增补最终矩阵审阅，不另开重复审阅。
- T30-03 需求编写完成：已核最终REQUIREMENTS 532–558行及本人STATUS，修正齐备。所有新需求仍待验收；旧应用课程≥200行保留。
- T30-04报告交付：需求范围/7条矩阵GO，工程NO-GO；G01 Value::object/from_fields缺构造中poll接口，G02局部捕获cell与全局动态lookup描述冲突。team-lead已核实际src/value.rs617–623及evaluator939–940，问题成立。
- T30-01首次修正已派回原架构会话：明确可中断索引构造ABI、保留预算承诺；明确全局2/局部1判据，不更改旧全局语义。修后只对G01/G02定向复审，未GO不派实现。
- T30-01首次修订交付：新增§5.1新泛型可中断批构造与内部双8192检查，§2全局2/局部1；架构师STATUS已核，新contract259行，未改源码。T30-04原会话第一次定向复审进行中，不重跑基线、不全量重审。
- T30-04第一次定向复审完成：报告§7独立工程契约GO，G01/G02规范层关闭，未新增阻塞；不是产品通过。
- T30-05A运行中：runtime-dev `ses_dc54dcbc4ffeYMRod2hzb0NSwm`，6 Sol medium，任务书T30-05A-BRIEF.md；value/env基础接口与真实RED/GREEN/全回归。完成后核报告/差异并派独立任务审阅；之后再实施CSV及AST集成，避免跨角色不编译中间态并发。
- T30-05A实现交付：已核foundation报告、本人STATUS、全部Rust结果731/0，实际src diff仅env/value161新增行。新独立审阅会话 `ses_dc547de42ffefwpJRB876Q4CEB`，输入任务书/报告/UTF8 diff包；不重复全套重跑。
- T30-05B-BRIEF.md已备：新csv.rs纯std状态机独立rustc测试，后tooling注册；不与05A评审并发实施、不把未注册CSV测试冒称cargo覆盖。
- T30-05A审阅：规范GO/质量NO-GO，仅F01测试字段内部阈值存在末尾poll假阳性，生产代码未发现错误。已派原runtime第一次修正仅追加8193空键成功恰3次poll的测试；不破坏生产逻辑假造RED，定向结果与旧731全套时点分开。补后原reviewer只核F01。
- F01补测已交：完整名称定向1/1，首次短名exact导致0用例不算通过；生产实现未改。原reviewer定向复审已派，05B等待此质量GO。
- 05A完成：原review§6独立双GO，F01规范层/测试覆盖关闭；当前尚未跑新的732全套，不自造数字。
- 05B进行中：原runtime会话 `ses_dc54dcbc4ffeYMRod2hzb0NSwm` 续派纯std CSV reader，按05B-BRIEF独立测试、后注册。
- 05C-preflight并行只读：core-dev `ses_dc53f6af4ffeeONuUOyciMT2K5`，6Sol medium；输出AST消费者与跨owner编译/TDD交接计划，不写源码/不并发编译，不影响runtime工作。
- 05C-preflight已交：核读T30-core-plan.md与成员STATUS，编译接缝和非穷尽静默漏项齐备。暂不派core实施：05B还须跑完整Cargo，不能此时新增Stmt使其编译失败；05B审阅后按core隔离TDD→runtime执行→tooling注册/整编顺序推进。
- 05B交付已核：src/csv.rs542行SHA A4A0D129…F89994，实际独立12/12与Cargo732/0分开；源码仅新csv，value/env仍先前切片。独立审阅会话 `ses_dc5326d1dffef9SUUcAsRzGnNZ` 进行中。保留初期O(n²)长运行被终止及修正记录，不挪作性能基准。
- 05C1-BRIEF已备；调整集成顺序：reader审阅GO后先tooling注册csv并完整回归，确保独立12条纳入cargo，然后core前端TDD与runtime执行接线；最终正式全量仍tooling协调。没有新用户范围变更。
- 05B审阅双NO-GO，两真实反例已核：field MAX逗号消费后offset错1；decode取消后仍复制16385字段。已返原runtime第一次修正，真实回归RED/GREEN，不降低控制契约，报告行数纠正576（原称542）。修后只复验F01/F02与相关边界，不再全量重审05A。
- 05B首修交付：当前742行SHA3E188DAF…A92ABC；独立16/16、未注册Cargo732/0，RED计数2failed及解码1failed保留。原verifier第一次定向复审已派，额外只看新allocator直接并行影响。注册brief已备，待双GO。
- 05B定向复审：F01/F02已独立关闭（计数2/2、cancel/deadline1/1及独立阈值正控），规范GO。新增质量F03外线程污染/裸指针生命周期，已派第二次修正并改变策略：只测试区TLS owned+RAII，保reader生产不变；先负控RED再正/负控与串行/并行GREEN，禁止无限重试。
- F03修订交付：TLS拥有值+不可跨线程guard，真实外线程RED→GREEN与清理正负控；独立串行/并行18/18，生产段哈希不变。原verifier只复核F03已派。注册brief更新18条/预计750，未跑不计通过；旧732全套不含CSV。
- 05B已完成：独立review§7双GO，F01–03关闭。05B-register已续tooling原会话，只lib注册/list/串行并行/现182黑盒，所有其它源码停写；结果返回后才派core实施，防编译竞争。
- 05B-register已核完成：实际list CSV18条；两个全套各750/0（15目标）、黑盒182全PASS；候选4235D383…D470F1；lib diff只1行。报告T30-csv-registration，未覆盖新语法。
- 05C1实施已续原core会话：error/AST/parser/modules真实RED/GREEN及隔离前端harness；遇evaluator预期E0004不可空分支追绿。05C2 runtime真实求值任务书已准备，待core停写后派，不并发写源。
- 05C1交接核收：error1/1、前端harness280/0（11未测），4源码230增7删，diff-check通过。已停core，续runtime原会话执行05C2；新增AST完整crate未编译接缝尚未闭合，C1不单独算完整产品任务，源齐后C1/C2整体独立审阅。
- 性能并行准备：perf-engineer `ses_dc4fafeecffeFW1Hv7fXeCIsrs`，仅计划/确定性输入与Python oracle，不启动LFZ或编译/计时，正式窗口待候选冻结另行GO。
- perf准备已交并核计划/STATUS：三档固定输入与Python oracle，作者selftest exit0；lead复核 `python -B benchmarks/t30/selftest.py` 后台sh_23b0ae4aa001YQnEZXhJVq3ACF，结果待通知不轮询。无LFZ计时/正式PASS manifest；05D内置任务书已准备。
- lead首轮selftest后台timeout=1000被终止exit143，无输出不算通过；已改timeout120000重跑shell sh_23b0c0e0e001yoy0EJ8F4Gl8hB。此为执行配置错误，非Python oracle断言失败；待通知。
- lead第二轮selftest成功返回全部三规模JSON，输入SHA/输出SHA/paid与64组均匹配协议表；perf准备完成，仅oracle非计时，不冒称LFZ性能已测。
- 05C2真实求值报告已核：定向14/14、正式全Rust773/0含前端未测11项；核心必测提交前cancel/deadline时序仍缺。已续原runtime只补确定性测试，保持生产逻辑，可最小复用安全TLS test helper。C1/C2整体源码就绪后独立审阅，不先算语法验收。
- ai-dx准备并行会话ses_dc4091a30ffeW2veg15sSdNK6S，仅小样本最多4学生协议/题包，不派学生、不跑LFZ/编译；正式对照待候选与runner/独立验证齐备。
- ai-dx准备已交：核9行汇总与本人STATUS，TASKS/DISPATCH/GUIDE-ADDENDUM/PROTOCOL已备，SHA仅快照。无学生/执行/成绩，预算可强制wrapper与隐藏oracle待后续真正候选后落实。
- C2补证已核：实际定向16/16、串行/并行各775/0，生产逻辑未改，安全testhelper复用257字节分配证据。生成T30-record-integration-review.diff，独立语法审阅ses_dc3fe33b7ffekTj8lwcWa1lfRt进行中；C1/C2合并检查，不把单纯harness算产品。
- 公开测试并行准备ses_dc3fd5454ffewv2HZW84XU5eYf：仅暂存LFZ/CLI runner和计划，禁止运行LFZ/整编或改当前默认发现测试集，候选可执行后另GO实跑。
- C1/C2完成：独立record integration规范/质量双GO，31/0与witness4/0重叠不相加，真实Temp变异删poll失败exit101。Q01 unused Spanned minor deferred，不阻塞不单独修复。
- 05D新runtime会话ses_dc3f71526ffeiA36xBzlcl5j93（6Sol medium）只evaluator/builtins按05D-BRIEF接两CSV内置；新上下文避免重读长历史，当前唯一源码写者，不改已过reader/value接口或做性能计时。
- test准备已核：docs暂存21LFZ（20脚本+1模块）、runner55进程案例，lead实际self-check输出STATIC ONLY并exit0，未启动LFZ或加入默认182列表。05D进行中，候选就绪后再实跑/接入一键测试。
- 05D初步交付已核：两个内置、真实NameError RED、定向8/8、完整783/0；运行中控制/构造内中断/取消后句柄未全证。tooling原会话先构建固定功能副本，不改源；RESOURCE-BRIEF已准备，固定候选后55公开黑盒与仅测试补证可并行。若生产更动则新候选，不混旧结果。
- 模型回退（22:14）：14角色全部恢复deepseek/deepseek-flash，移除opencode.json GPT默认；静态核查14/14通过。工具链完成固定功能候选01（SHA F95889A6…BEEA374；旧黑盒182/REPL37/fmt27与CSV smoke通过）。
- 三路恢复：test-engineer原会话实跑55新黑盒绑定候选01；runtime原会话按RESOURCE-BRIEF仅测试补证；app-dev原会话开发订单示范绑定候选01。均不新建重复任务、不改已完成切片；ChatGPT中断的旧尝试无产物。
- 后续：回收三路→05D统一独立审阅→公开用例接入默认一键集合→指南/人AI更新→冻结正式候选→R304复验与CSV性能/Agent对照。
- 55黑盒已回收：固定候选01首跑51/55，4失败全为夹具（保留token `.class`、limit_n1字段位置），仅修夹具/runner后55/55、oracle未改；16MiB/终止项真实执行。已核summary.json与报告，派verifier独立审计证据与修正合规 `ses_dc3b92f28ffehEu3LBPqDrhMm1`。
- 订单示范已回收：15/15、SHA前后一致、155行/134有效；已核results.json/文件哈希，派verifier按R-512复核 `ses_dc3b92f28ffdYFv2ycU30j3tlU`。两复核回前不迁默认集合/不记R512通过。
- runtime资源补证仍进行；05D保持未完成。
- R-512已独立GO：核T30-orders-review报告，独立复跑15/15、SHA前后一致、成功例字节与手算、8错误例exit2/消息、守卫负控、DEV_RECORD指纹、155行/既有应用未改。O1--explain未断言deferred；O2换候选需--expected-sha；O3范围限应用+候选01。
- 已派requirements-analyst（新DeepSeek会话）仅将R-512写入矩阵，不预记R141-143/R306/R417；待黑盒审计与资源补证回收。
- R-512矩阵已更新：仅R-512“通过（限候选01）”及证据/范围/O1，文末注记其余T30仍待办；27行增量、diff-check通过。不改变评分映射或旧R304。
- 黑盒审计双GO已核：G1两轮逐例流SHA/独立重生成输入重跑、G2保留token与limit_n1字段1契约修正、无skip；旧runner无归档副本/后续字段溢出缺口/恰N仅csvRead/CSV span未断言列残余风险。已派迁移会话`ses_dc3b57c42ffeG54CWi40JNht0F`：默认集合+扩展56例+新判别例，旧182不改，迁移回前不记一键完成。
- CSV资源补证已核：6新测试定向14/14、完整串行/并行789/0；构造首键copies=32<total=40000与前段负控、deadline/cancel优先、attempt不吞、Windows同宿主释放均具；作者称仅cfg(test)/csv helper、候选01未重建。已派05D独立审阅`ses_dc3b206acffeME1POpJ8gdSIgH`，要求含生产未改结构核验/必要Temp变异；最终发布重建候选复验。
- 测试迁移已核：默认229/229（182旧+47新）、两次稳定；扩展56/56；cases.json 157（仅追加18）、旧182保留；字段3 N+1与CSV span已补；候选SHA不变。已派迁移审计`ses_dc3aea0b6ffexyHatoW5Ewudkl`独立复跑/比对旧182/判新增判别力；回前不记一键完成。
- 05D审阅双GO已核：契约逐项、资源定向/变异/Windows释放、生产字节级还原6C046F9D；候选01未重建；O-1/O-2记deferred。正式发布前须tooling重建候选复验。
- 指南更新启动：docs-writer `ses_dc3aca0f4ffe7RRSH0x5o6Jdv9`、ai-dx `ses_dc3aca0f4ffdqxjdheC40cOOQu` 并行，示例在候选01上实跑；不宣称性能/Agent收益。
- 迁移审计GO已核：默认两次229/229、扩展56、旧182零缺失/139 cases不变、229构成唯一、新增29脚本无弱断言、字段3 Temp反例真实FAIL、CSV span/终止/16MiB真实。残余风险已记录不阻塞。
- 候选02构建已派tooling `ses_dc3ab2fc0ffexjJBCO5TwXI1Le`：从当前源码重建，789/229/56/REPL37/fmt27/10应用，01不覆盖、不测性能。通过后更新R141-144并冻结性能窗口。
- 候选02完成并核：SHA E7C2CD40…A8194、1,209,344B；Rust串/并789、229、56、REPL37、fmt27、应用202+15；28源0变化；生产与01等价（6C046F9D/BC52）、.text无差异。唯一toolplan缺fixture已复制同字节并披露。冻结；再改源码建03。
- requirements更新已派`ses_dc3a6db80ffe9rNMS4dXiLugVd`：R141-143通过限02、R144部分（R304待），不碰R306/417。perf待docs/ai结束后独占窗口。
- perf harness准备已派`ses_dc3a69ed7ffe04Uyi2XSH1PAQB`：driver/verify/manifest+三档正确性dry-run，不启动正式计时；GO条件=源码停写/02冻结/无并发重负载/输入oracle driver manifest冻结。
- requirements已完成：R141-143通过（限02）、R144部分（R304与独立资源脚本待）、R306/417待办；三报告与SHA已绑定。全仓diff-check因docs/guide行尾空白exit2，待docs-writer完成后修；不归因本轮。
- 待办：R144的`verify_resources.py`由verifier在最终独立验收交付；R304另窗；R306/R417正式测评。
- docs人类指南首版已交：records-csv+36run/4check/1REPL候选01全过，明确全量物化/非流式/非硬实时、不宣收益。发现证据绑01与行尾空白；已派首修改用候选02重跑并清理自己文件空白，完成前不记通过。AI SKILL仍跑；perf未计时。
- AI Skill首版已交：§6.9/模板/README/VERIFICATION+16主例2探针候选01实跑、diff-check干净、不宣收益；已派同会话用候选02重跑更新证据/SHA。DISPATCH/PROTOCOL待派学生前刷新。
- AI Skill已完成：候选02 18例check17/18、run11/18、7预期失败、与01 diff0、SHA一致、diff-check干净；DISPATCH/PROTOCOL派发前刷新。
- 人类指南已完成：候选02 41/41符合预期，与01证据123/123字节一致；实际行尾空白0，三指南为历史-text CRLF，cr-at-eol后全仓diff-check exit0；不改换行策略。
- 当前仅等perf-prep；回后发正式CSV计时独占GO，再R304另窗。
- perf-prep已核：driver151B/仅任务；harness dry-run/freeze/measure无授权拒绝；verify六步；三档dry-run payload==oracle、raw=payload+1LF、候选02 SHA不变；dry-run被拒当measured。已发正式GO `ses_dc3a69ed7ffe04Uyi2XSH1PAQB`，正式freeze+≥7轮交替+启动/峰值负控，窗口独占；R304另窗，学生不跑。完成后verifier独立复算。
- Agent材料刷新完成：PROTOCOL/DISPATCH/TASKS绑02+DeepSeek Flash、快照非冻结、无成绩；隐藏oracle/预算wrapper/随机回执待计时后准备，R417待办。
- CSV窗口04完成并核：freeze/manifest SHA、候选SHA全程一致；54/54正式；10k14.632/92.120、100k57.483/250.512、1M498.906/1844.824ms；启动8.94/65ms；峰值5.7/15.7MiB；负控有效；报告口径限native融合vs stdlib。失败窗口01-03保留。R304另窗已派同一perf会话；期间不跑学生/构建。
- CSV结果待独立复算，R306不预记；R144仍待R304。
- R304复验完成：19/19 PASS、0不确定；532+152样本；struct8k 17.9315ms/降79.9558%；输入用父项目冻结副本（worktree t12字节不符）已披露。已派verifier独立复算R304 `ses_dc38fd9fcffeOKOCZW1ZBoLN0u`；CSV复算`ses_dc38fd9fdffe6uYe90wfMUc6jt`并行。
- Agent准备：新增非团队t30-student（steps30、仅沙箱/skill/lfz命令），ai-dx建hidden oracle/verify.py；未派学生。R306/R417/R144待复算与实测后更新。
- CSV性能复算GO已核：候选/freeze/manifest哈希、54/6/54/30样本、三档统计、114流、内存负控全一致；O-1/O-2 deferred；无外部时钟见证。R-306待R304复算后一起更新。
- R304复算GO已核：684条/19项/阈值/输入/源一致；struct8k 17.9315降79.9558%；EOL差为等价；O-1/O-2/O-3 deferred。R-144脚本已派verifier `ses_dc3b206acffeME1POpJ8gdSIgH` 交付并实跑02；成功后更新R306/R144。
- Agent hidden 42case+oracle/verify已交；verify.py仅评分器，已续ai-dx补student_wrapper（首稿自动封存、6次产品调用、20min、固定candidate/cwd）与prepare freeze，改DISPATCH命令；token不可强制须写明。t30-student待改shell白名单到wrapper。R417仍待真实四会话。
- R-144资源脚本已通过：exit0、28源/14测试、变异FAIL/负控PASS、错SHA/缺件非零；R-144接口闭合。已派requirements写R306/R144通过限02；app-dev订单默认SHA改02复跑15/15。R417仍待学生。
- 订单02复跑已核：15/15、SHA前后一致、01↔02成功例6/6字节同、main/sample/oracle未改；已派原R512 verifier独立重跑02。
- requirements仍在独立执行资源脚本（含两次cargo+变异）；等待完成。
- R306/R144已完成：requirements实跑verify_results exit0（ratio 0.1588/0.2295/0.2704）、verify_resources exit0（run-231401），写通过限02并保留历史；R417唯一待办。全仓cr-at-eol diff-check exit0。
- R512候选02独立GO已核：15/15、SHA同、01↔02成功例6/6字节同、verify.py仅绑定变更；已派requirements改R512限02。T30仅R417待学生。
- Agent材料完成：student_wrapper/prepare/verify大小写修复/DISPATCH命令；freeze-receipt生成（9文件+22hidden，bit=0，A-OLD→B-NEW→B-OLD→A-NEW）；四个独立agent/沙箱已建，四学生会话已派（IDs见STATUS）。token不可强制已写明；评分待verify.py+独立审计。
- Agent评分完成：四会话各2产品调用、首版=终版；manifest绑定转录/ledger/材料/hidden；verify首次bytes/str bug exit2（无成绩），修marker_bytes后PASS：4/4、21/21×4、field_misuse0、first_run4/4。OLD/NEW均全对→未证实收益，不判亮点通过。已派ai-dx报告+verifier审计；R417按实情。
- Agent结果报告已交：结论/数字/限制/修复披露齐；manifest SHA 1CAD78A2…；verifier审计`ses_dc3811ed0ffe2bLVo16ZJqk2pG`进行中。之后R417记录→release-manager最终提交/标签/dist+ppt更新。
- Agent审计完成：数据完整性GO、负结论成立；报告完整性NO-GO需披露D1–D7（并发实际顺序、tokens 36–39k超32k、transcript非法JSON、budget_ok恒true、verify SHA、wall口径、42case×4=84 runs）。已派ai-dx修订；R417记“对照执行完成、未证实收益、预算未强制”；修订后最终发布。
- Agent报告已修订：D1–D7逐项披露、负结论与4/4数据保留；verifier复验中。待GO后R417→最终发布。
- Agent审计最终GO：报告/数据/负结论均GO；R417建议措辞已给；requirements `ses_dc3734a49ffe9Y3W71j7sT03YD` 写入中；ppt `ses_dc372f9a4ffeBMsAQeouRtd7tw` 更新中。之后release-manager提交/标签/dist/交付清单，不push/merge除非用户确认。
- R417已完成：状态“对照已执行（未证实收益）”，4/4/21/21/误用0/首跑4/4、N=4、tokens超32k、顺序未控、不记收益/预算PASS。T30需求全部记录。仅PPT/发布。现有tag至v1.3.0，预计v1.4.0。
- PPT已完成：25页pptx SHA B04667B7…、demo/QA30问；候选02实测hello/explain/解构/订单/test229/verify OK；未做视觉/PDF。
- release-manager `ses_dc36c67f1ffeLmbsPzURHIIe9o` 进行中：分支原子提交/tag v1.4.0/dist/229+订单smoke/交付清单；不push/merge。
- 发布完成：15提交/HEAD 78feeb4/tag v1.4.0；dist=候选02 1,209,344B SHA E7C2CD40…；dist test229、订单15/15；清单T30节G1–G7；工作树干净；未push/merge。T30需求全部记录。待用户决定推送/合并、PPT目检/PDF、可选Linux复跑。
