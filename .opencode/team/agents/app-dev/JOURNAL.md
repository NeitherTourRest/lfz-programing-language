# app-dev — 工作日志
> 只追加，最新条目在最上方。
## [2026-09-27] P8 交付：LFZ 应用「排序算法可视化」（sortviz.lfz）
- 来源: team-lead P8 任务书（交付物 6 / 评分项 5，30 分）
- 完成: 先读 SKILL.md + docs/spec + tests 样例；确认 LFZ v1 无模块/无 CLI 参数/无文件 IO；据此定单文件架构；用 LFZ 从零实现 5 算法 + 字符画逐帧 + Stats 统计 + assert/check 校验（341 行/有效 290）；写 README + 开发记录（6 轮迭代、踩坑、验证）
- 产出: `app/sortviz.lfz`（9705 B）、`app/README.md`、`app/DEV_RECORD.md`；实测 3 命令退出码 0；`cargo build` 0 warning；`cargo run --quiet -- test` 82/82；`git status` 仅 `?? app/`
- 决策: 单文件架构（无 import）；参数用源码常量（无 CLI 参数）；默认零 `input()`（EOF→IOError）；取整用 `div`
- 下一步: 配合 ppt-presenter 演示；等待 verifier 独立验收；已向 ai-dx-engineer 提 1 条指南补充建议
- 阻塞: 无
## [2026-09-22] 角色初始化
- 来源: 团队初始化（系统构建）
- 完成: 角色定义与活文档建立
- 产出: `.opencode/agents/app-dev.md`
- 下一步: 等待 team-lead 调度

## [2026-10-25 01:04] T12实用应用与sortviz参数化
- 来源: team-lead T12任务书，用户自主方向授权。
- 完成: 阅读LFZ编程skill与spec§16；jsonflow配置筛选/投影、严格验证后输出；sortviz四参数与range/map生成；README/开发记录同步。
- 产出: app/jsonflow.lfz、fixtures/t12三文件、verify_jsonflow.py、sortviz.lfz、verify_sortviz.py；docs/reports/T12-app.md与T12-app-evidence。
- 证据: release自检37/37+11/11，均exit0；默认sortviz与旧源码+旧exe stdout逐字节一致，150自测0失败；sortviz362行/311有效行。
- 决策: 整批JSON数据流，不凑新应用200行；输入输出别名识别受API限制，README公开，验证失败保留输出不等于原子IO。
- 下一步: 独立验收与统一发布。
- 阻塞: 无。
## [2026-10-29] T15 jsonbatch应用
- 来源：team-lead按§18新attempt契约派发坏JSON混批应用。
- 完成：新增jsonbatch/夹具/Python独立oracle/说明/证据，旧83f新功能缺失红测保留，新1a5a候选38/38实跑通过。
- 变更：仅app新增T15产物与自身记录，旧sortviz/jsonflow不动，不Git。
- 下一步：verifier独立验收；整文件/非原子/路径别名限制已公开；R304仍OPEN。
- 阻塞：无。

## [2026-10-30] T16四模块应用准备
- 来源：team-lead按§21派发实际三文件以上模块应用。
- 完成：common/record/batch/main及33进程Python oracle、说明；AST PASS，未实跑修前C、不编译。
- 下一步：最终hash后实跑、manifest/证据；旧应用和旧oracle不改，不Git。
- 阻塞：待最终candidate，无应用实现阻塞。

## [2026-10-30] T16四模块应用作者最终验证
- 最终C cdedc9/902656B核hash，默认sandbox模块读取拒绝IOError保留；同字节许可提权33/33通过exit0，无产品绕过。
- app/t16-evidence/results/manifest、说明最终节及自身STATUS落盘；旧应用/旧oracle未改，不编译不Git。
- 下一步：verifier独立复跑，R304仍OPEN；无应用阻塞。

## [2026-10-30] T17预算应用验证准备
- 按§22新增专属验证器及实用命令/协作deadline与副作用边界说明，旧应用和oracle不改。
- AST与prepare-only通过，尚未最终产物实跑，无解释器启动/编译/Git；等待root最终hash。

## [2026-10-30] T17应用预算作者验收
- 最终1946ab9/943104B核hash；默认canonicalize权限拒绝保留，同产物许可提权40/40 PASS，exit0。
- callback内部预算28，0..28完整保留；正常等价/早期KEEP/完成IO不回滚覆盖。结果/manifest/最终说明齐，旧app及oracle不改，不编译/Git。
- 下一步：独立验证；R304仍OPEN，无应用阻塞。

## [2026-10-30] T18-A工具编排作者验收
- 新toolplan配置驱动绝对exe argv，attempt局部失败继续、全局资源终止穿透；本地fixture独占复制核hash。
- 最终4093714/984064B默认sandbox7/7 PASS；首份全绿后增加deadline真实exec行/帧断言，最终7/7再过，两个结果和manifest完整保留。
- 禁用不spawn/能力隔离/9任务argv及退出码/三局部错误继续/全局deadline/全体验证/空计划覆盖；无编译Git/旧app修改。
- 交独立verifier与发布收口，R304OPEN，用户边界本轮后停止，无应用阻塞。

## [2026-10-31] T18-B HTTP应用准备
- 任务：root限定B交付，新增JSON任务批处理与stdlib loopback独立oracle，旧app不改。
- 产出：httpplan/verify_httpplan/T18-B说明及属性；AST/prepare-only PASS，0解释器/无server启动。
- 下一步：最终hash后实跑7项，完整保留失败与回收证据；不公网/外装/系统信任改动/编译/Git，R304OPEN。

## [2026-10-31] T18-B HTTPplan最终作者验收
- 轻量启动读STATUS，核冻结18d328d9/1029120B；默认2/3失败保留（WinHTTP12029、零请求），正常OS许可同字节7/7通过。
- 请求显式参数/重复头/404与302正常/三局部失败继续/真实回调全局deadline不可吞/KEEP/前置验证/空计划及server完整关闭均有证据。
- 归档default-permission-failure/results/manifest，更新开发说明；无应用oracle修复、产品/旧app/编译/Git修改。交root及独立verifier，R304OPEN，本轮B后停止。

## [2026-11-03] T19逐条JSONL准备
- 读启动三文件/角色/skill/§25契约，新增有界批处理及14进程独立oracle，AST与prepare-only通过，0解释器。
- 开放输入前清空输出与批次不回滚如实文档化；不虚称关闭/性能实证。等待最终hash，旧应用不改，无编译Git，T19后停止。

## [2026-11-04] T19恢复检查
- 确认已有应用/oracle/说明，重跑AST与prepare-only通过，0解释器；归档app/t19-evidence/preparation.json。
- 等最终hash再实跑14小样进程，无产品/旧app/编译/Git修改，释放slot。

## [2026-11-04] T19最终14项功能实跑
- 核5d2219f8/1041920B，最终固定cell/closure应用14/14 PASS，所有进程结束；无提权/规模测/编译Git。
- 首CLI --json oracle误用、逐行closure版14绿、let重绑定失败全部原样归档。正确struct cell赋值后同产物14绿，固定闭包为静态分配改进而非生产变更。
- t19-evidence报告/版本/manifest与说明齐；256条已写批次在坏UTF8后保留、earlyfalse毒尾及lineNo核对通过。global零预算KEEP，不扩大为callback资源/关闭/性能结论。交root收口，仅T19。

## [2026-11-04] T20 REPL应用准备
- 启动三文件/§26契约/项目skill复核，新增交互JSON检查台及6组真正repl重放oracle，保准备指纹。
- AST和prepare-only PASS/0解释器；不以普通run替代REPL，不把错误恢复宣称回滚。待最终hash，释放slot；无旧app/产品/编译/Git改动，仅T20收口。

## [2026-11-11] T20最终应用验收
- 核a545d0c2/1100800B，修首版分号fixture为多行函数，核失败前struct写入保留。EOF oracle修空行caret预期及诊断措辞；全部首版、失败和最终结果归档。
- 最终6/6 PASS，历史函数定义处源码与caret精确断言，说明/manifest齐。只app与自身记录，未改产品/旧应用，无编译/Git。已结束测试进程，交root。

## [2026-11-18] T27 规则路由准备
- 依据项目 AI 指南与 §28，新增 JSON 事件规则路由及九组独立验证。谓词计数见证首条匹配后短路，重叠顺序、输入和校验边界均有预期。
- AST 与 prepare-only 通过，0 次解释器启动。等待冻结候选再实跑。

## [2026-11-18] T27 最终验证
- 检查 lead 的九组实跑证据，重叠规则交换后各调用一次谓词，第二条命中调用两次，三组无效输入退出 2。候选及源码指纹核对一致。
- 更新应用说明和记录。正式报告归档由 lead 处理。

## [2026-11-21] 应用阅读注释
- 在已有语句末追加中文 // 注释，说明共享模块、错误恢复、固定批量、短路以及输出副作用。逐行断言原代码字节前缀、行数和换行类型一致。
- 文件修改清单与前后 SHA256
- app/sortviz.lfz，5 处，362 行，f25f3ecf97cf0efd221adc55fa643ee43a8055a93e690760218c005093f95662 → a94dd240945c23bd4f584b3478196b11a7edccdb2203e215cf68138798007953
- app/jsonroute.lfz，5 处，42 行，eb706d114f47d3534f497597f51ac39f73eba8ff29ce40e3baa9f2b7d815ccb4 → ee4d144090bb4e7473394132706095895378f315a3a561e3f9b06e878660104c
- app/jsonlstream.lfz，9 处，36 行，2e209be7fd74c2e0a53bbcf6bc651da78fbbbf6faf7930db2ff879a20ce8210e → d8c1ad8dbbe954bcd558ab04173abf2e7e26d425596f4f634ae40eaaf30e6853
- app/jsonbatch.lfz，3 处，31 行，adcc2a25dd3237082b043f0c1be99d66545a9cc2f47cb6e873c5756debafb0c7 → ba7ef7721497d105d35c3b00f8f2de936cba17b3c7d568354269953b83b1642e
- app/jsonbatch_modules/common.lfz，2 处，11 行，11e6f5bf1649dc3ba227d4e6e1b8b0ffb667d1828e8ef6301ae4f38721fc7cfd → 2d3cacc3dd7641a0682358f14b4d11241dbf0d630619d07f0a2ef3e62f3eb53c
- app/jsonbatch_modules/record.lfz，2 处，8 行，176fbdfcfab9aa590bdcb0627d644ed1b7b5359b45a1af61f5da6cf2e5f24d1e → e7073cf211ef86d6e2b1ed9c2078e62eeace5fa9858e9a0cf40a6d0a726370da
- app/jsonbatch_modules/batch.lfz，3 处，14 行，6afaa5a157d4375c2c7388331c933c76746d0c728196c1d6b487c5b3f830d406 → 89e1460e9f772eda4e8e5c4f6a14caa1fbbcd301b5d97a2392a3b326247915e3
- app/jsonbatch_modules/main.lfz，3 处，17 行，f8d5f441abe308ee9c1c97c6645601882fcf139acf8ee9b7352a0306d9f5a15f → 3b77d051f44d345ea4bd5c2e706397fa00c64ebc5638c2cd3f37d4a92f3e8579
- app/toolplan.lfz，4 处，38 行，b06a9bc3c00dc0822b7a88f5477a9365144a7883b2f783c918f1944cb13a0d65 → c9166fd8eab179634c3f2a3d442e1f45ae319f7bf6d61eea7b6e8e01e2bec97c
- app/httpplan.lfz，3 处，39 行，77187a030c515d08dfd948091c918c91f63a347161361f6e281f5da244b45fdc → d9806f987eb38971134d960114992123446d68b8a1163f30568436053cc7d2b2
- app/jsonflow.lfz，2 处，73 行，3663a59f9563a7c7ab339c5b7389542eae107e94451aa6def86505604dbf89be → a96ceda3a620eeb43bce4493c0970cdcd81a049555b28fdd8cb4cd26f28530ee

## [2026-12-03] T30 订单示范应用 + 独立验收
- 来源: team-lead 转派（完整启动，DeepSeek 新会话）；R-512；固定候选01
- 完成: 交付 app/t30_orders/{main.lfz,sample_orders.csv,verify.py,README.md,DEV_RECORD.md}。默认用 csvGroupSum 单遍筛选 paid、按 region 汇总 amount；--explain 用 csvRead + 记录解构展示首条订单字段均为 string；--help 与参数/CSV/金额/输出 IO 错误均有可读诊断。verify.py 用 Python stdlib oracle 同输入逐字节比对。
- 产出: `python -B app/t30_orders/verify.py --binary Temp/T30/functional-candidate-01/lfz.exe` → 15/15 PASS，exit 0；候选 SHA 前后一致 f95889a6…beea374；证据 Temp/T30-orders/{results.json,verify-console.log,check-evidence.json,sample-run.json,explain-evidence.json,cases/}。main.lfz 155 行/134 有效行，SHA c23a4f4cedd218ac…；verify.py SHA 1680b3077fe49501…。
- 决策: 主路径只调一次 csvGroupSum，不为了展示解构而先 csvRead 物化全表；--explain 明确限定小数据。本示范不凑 200 行、不宣称 T30 完整认证（55 新黑盒/资源补证另轨）。
- 下一步: 交 verifier 按 R-512 独立复核；供 ppt-presenter 取演示路径与亮点素材。
- 阻塞: 无。未发现解释器/内置缺陷，未提交缺陷单。

## [2026-12-03] T30 订单应用迁移候选02并复核
- 来源: team-lead 轻量启动任务（候选02已冻结，生产代码与01等价）
- 完成: `verify.py` 默认 `EXPECTED_SHA` → `e7c2cd40…cea8194`，默认证据目录 → `Temp/T30-orders-candidate-02/`（避免默认运行覆盖01），docstring 同步；保留 `--expected-sha` 显式覆盖。README/DEV_RECORD 候选路径/SHA/证据目录更新为02，新增 §5.6 复核记录；候选01仅作首次交付历史与覆盖示例。
- 产出: `python -B app/t30_orders/verify.py --binary Temp/T30/functional-candidate-02/lfz.exe` → 15/15 PASS，exit 0；`sha256_before==after==expected==e7c2cd40…cea8194`。证据 `Temp/T30-orders-candidate-02/{results.json,verify-console.log,check-evidence.json,sample-run.json,explain-evidence.json,cases/}`；01证据 `Temp/T30-orders/`（expected f95889…）未覆盖、15/15。
- diff-check: 01↔02 成功例 `expected.json` 6/6 字节相同、`output.json` 6/6 字节相同、15 例 exit 15/15 相同；`main.lfz` SHA 仍 c23a4f4c…、`sample_orders.csv` 仍 4476fafd… 未变；`verify.py` 新 SHA 680581b3…（20,664B）。02 的 `sample-run.json` 26B、无尾LF、输出 SHA 44df02e6…（与01相同）。
- 决策: 只改候选绑定与默认证据目录，不动示例脚本/oracle/用例期望；新候选另用新目录/新SHA。
- 下一步: verifier 用候选02路径按 R-512 复核；ppt-presenter 取02演示素材。
- 阻塞: 无。

## [2026-12-04 19:06] sortviz 迁移 V2 + 重建固定 golden
- 来源: team-lead 转派（完整启动，DeepSeek 新会话）；候选01 冻结 SHA fa351b1d…9a1552；分支 v2-language-identity
- 完成: ①旧 `;;` 3 处（L5/L18 注释、L47 语句）迁移：语句位改 6 行显式 print 配置快照（V2 的 `;` 只记录范围内写入，不是全量快照；机械替换会静默零行，已用探针证明）；②`verify_sortviz.py` 由 v1.3 活体比对改为固定 golden 模型（16 项、--record-golden/--legacy-v1-exe/--expected-sha）；③新增 app/golden/v1（历史留档）与 v2（默认/自定义 golden + manifest），app/.gitattributes 加 `golden/** -text`；④README/DEV_RECORD（顶部说明 + §9）/docs/reports/V2-app.md 同步；⑤t30_orders grep 0 `;;`，未改 oracle，附加冒烟 15/15。
- 产出: `python -B app/verify_sortviz.py --legacy-v1-exe dist/lfz.exe --output Temp/V2/app-verify/sortviz-check-v2-final.json` → {"passed": 16} exit 0（复跑 -confirm.json 同）；候选 SHA 前后 fa351b1d…9a1552；V2 默认 stdout 4152B sha 098c6f89…、自定义 1654B sha 88b11430…、V1 历史 4170B sha 12e40cbd…；golden manifest sha b210ed56…；源码 CRLF→LF sha 235cd338…；370 行/316 有效行。证据 Temp/V2/app-verify/（red-pre-migration/probe-semicolon/output-diff/skill-l2-repro/t30-orders-smoke）。
- 决策: V2 `;` 不作为快照替代；默认输出仅前 6 行有意变化，第 7–80 行与 V1 逐字节相同；golden 更新只允许经评审 + --record-golden；源码哈希归一 CRLF→LF。
- 下一步: verifier 用候选01 独立复跑；V2 若出 candidate-02 需 --expected-sha 绑定并按需重录 golden。
- 阻塞: 无。指南残留（SKILL §L2 676/694 行与 §8 875 行仍写 `;;`）已记录，转 ai-dx，不代改。

## [2026-12-04 19:44] 应用/golden 绑定最终候选02（历史候选01 保留）
- 来源: team-lead 轻量启动 + `V2-REFRESH-BRIEF.md` / `docs/reports/V2-candidate-02.md`；候选02 1,488,384 B SHA 7088db02…fbd39，lfz 2.0.0
- 完成: ①`app/verify_sortviz.py` 默认 `--lfz`/`FROZEN_CANDIDATE_SHA` → 候选02；新增 `LEGACY_V1_SHA` 守卫（非 v1.4.0 的 `--legacy-v1-exe` 直接 exit 2），归档存在时默认自动复跑 V1，`--no-legacy-v1` 可跳过；②`app/golden/v2/manifest.json` 的 `candidate_sha256` → 02（保留 `candidate_sha256_previous`=01），stdout 字节不动、未重录；③README/DEV_RECORD（§9.9 新增，9.1–9.8 标注为候选01 迁移史）/docs/reports/V2-app.md/golden README 同步；④预放 v1.4.0 归档 `Temp/V2/archive/lfz-v1.4.0.exe`（与 dist 同字节）。
- 产出: `python -B app/verify_sortviz.py --output Temp/V2/app-verify/candidate-02-default-16.json` → {"passed": 16} exit 0；golden 默认 4152B 098c6f89… / 自定义 1654B 88b11430…（与候选01 相同）；150 次自测 0 失败×2、[校验通过]×10；候选 SHA before==after 7088db02…fbd39；manifest SHA d2a2c80d…c95935；t30_orders 候选02 15/15（Temp/V2/app-verify/t30-orders-candidate-02）。
- 决策: 换候选只改绑定不重录 golden；legacy 复跑必须绑定 v1.4.0 归档 SHA，禁止隐式用 dist；归档存在才自动包含（保证默认 16/16）。
- 下一步: verifier 用候选02 独立复跑（新报告路径）；候选03 需 --expected-sha 绑定。
- 阻塞: 无。候选02 未出现 stdout 字节变化，未触发停止条件。

## [2026-12-06 13:00] 发布清理后修复应用自检默认路径（dist/lfz.exe，16/16）
- 来源: team-lead 轻量启动；父项目 `v2-language-identity`，Temp/target 已清理，发布物 dist/lfz.exe V2.0.0 SHA 7088db02…fbd39，旧 v1.4.0 归档 dist/archive/lfz-v1.4.0.exe
- 完成: ①`app/verify_sortviz.py` 默认 `--lfz`→`dist/lfz.exe`、`--output`/tmp→`Temp/app-verify/`、`LEGACY_V1_PATH_HINT`→`dist/archive/lfz-v1.4.0.exe`（保留 `--no-legacy-v1` 与 v1.4.0 SHA 守卫），报告日期改动态；②`app/t30_orders/verify.py` 默认 `EXPECTED_SHA`→`7088db02…fbd39`，help/docstring 改“默认 V2，v1.4.0 需显式旧 SHA”，未改 oracle/断言/DEFAULT_WORK；③README×2、两处 DEV_RECORD、golden README、`docs/reports/V2-app.md` 当前段统一为 dist/归档，历史段标注保留、说明 Temp/V2 证据已删。
- 产出: `python -B app/verify_sortviz.py --output Temp/audit-sortviz-default.json` → {"passed": 16} exit 0（golden 4152B 098c6f89…/1654B 88b11430… 不变，150 次自测 0 失败，V1 留档 12e40cbd…，SHA 前后 7088db02…fbd39）；`python -B app/t30_orders/verify.py --binary dist/lfz.exe` → 15/15 exit 0（`Temp/T30-orders-candidate-02/results.json`）。
- 决策: 默认值指向发布物、证据写 Temp（可重建）；旧构建审计必须显式二进制+SHA，禁止隐式回退。
- 下一步: verifier 用默认命令独立复跑；新候选需 --expected-sha 绑定。
- 阻塞: 无。观察：SKILL §6.10.2 引用的 Temp/V2 证据路径已随清理失效，转 ai-dx 处理。

## [2026-12-06 13:20] 清理后路径收尾：manifest/演示命令改 dist，历史 Temp 路径标注
- 来源: team-lead 补充任务（Temp 已清理，app 当前/演示文档仍引用 Temp/V2）
- 完成: ①`app/golden/v2/manifest.json` `candidate_note` 的 V1 复跑路径 → `dist/archive/lfz-v1.4.0.exe`，绑定描述改 V2.0.0 发布物（manifest SHA → 780c7b23…ec6f2，文档引用同步）；②`app/DEV_RECORD.md` 演示命令 Temp/V2/candidate-02 → `./dist/lfz.exe`，§9 前言与 §9.9 加“历史路径已随发布清理删除，证据见 docs/reports/V2-app.md 与文字转录”；§9.1–§9.9 的 Temp 路径保留为历史；③`docs/reports/V2-app.md` manifest SHA 同步。
- 产出: `python -B app/verify_sortviz.py --output Temp/audit-sortviz-manifest-note.json` → {"passed": 16} exit 0（manifest SHA 780c7b23…，golden 4152B 098c6f89…/1654B 88b11430… 不变，SHA 前后 7088db02…fbd39）；`python -B app/t30_orders/verify.py --binary dist/lfz.exe` → 15/15 exit 0。
- 复核: `git grep -n 'Temp/V2' -- app` 剩余仅 §9 历史段与 golden README 历史采集说明（均已标注清理）；当前/演示段 0。`git diff --check` exit 0。
- 决策: 当前/演示路径只用 dist；历史 Temp 路径保留但必须紧邻“已清理”说明；manifest 字段变更需同步引用 SHA。
- 下一步: verifier 默认命令复跑；SKILL 的失效 Temp 证据引用转 ai-dx。
- 阻塞: 无。

## [2026-12-07 22:26] SkillTest 纯 LFZ 项目排期与关键路径分析器（436 有效行，15/15）
- 来源: 用户明确指令（子会话），设计已批准；读 `SkillTest/DESIGN.md` 与 `IMPLEMENTATION_PLAN.md`，要求 RED→GREEN、LFZ/PowerShell 验证、不虚构结果。
- 完成: ①按启动协议读 PROJECT_STATE/TEAM_BOARD/自身 STATUS 与 `lfz-programming` skill；②先写 `verify.lfz` 与 fixtures，在 `scheduler.lfz` 缺失时实跑得到 RED（exit 2，`IOError: 无法读取：SkillTest/scheduler.lfz`）；③用纯 LFZ 实现 `scheduler.lfz`：csvRead + 表头/字段校验、拓扑分层最早时间、无进展环检测（未处理子图可达自身，仅报环内）、逆拓扑 latest/slack、确定性关键路径、宽字符对齐表/时间线、JSON 写入；④GREEN：`check` 两份均 exit 0，`verify.lfz` **15/15 PASS**；⑤补默认 `schedule.json`、失败不新建 JSON、失败不覆盖哨兵 JSON 的 PowerShell 实测；⑥写 README（功能/运行/示例/JSON/结构/验证覆盖/行数/边界）。
- 产出: `SkillTest/{scheduler.lfz,verify.lfz,sample.csv,README.md,fixtures/*.csv}`。行数实测 `scheduler.lfz` 总 519 / 有效 **436**；verify 总 197 / 有效 154。命令：`.\dist\lfz.exe check SkillTest\scheduler.lfz` → 0；`.\dist\lfz.exe check SkillTest\verify.lfz` → 0；`$exe=(Resolve-Path .\dist\lfz.exe).Path; .\dist\lfz.exe run SkillTest\verify.lfz --allow-process -- $exe` → 15 PASS / exit 0。样例：总工期 10、A -> C -> D -> E；多路径剩余任务全 critical、展示 S -> X -> Z；`cycle_local.csv` stderr = `AssertionError: 检测到循环依赖，涉及任务：B, C, D`（exit 2，E/F 未出现）。
- 决策: 产品单文件、无宿主语言；`exec` 已在 2.0.1 实测可用（须 `--allow-process` + 绝对 exe），仅作端到端驱动；0 字节 CSV 先 `readFile` 判空（`csvRead` 会报“缺少标题记录”而非返回 `[]`）；表格 `oneLine` 清洗换行、JSON 保留原值；任务书限定目录/文件类型，未建 `DEV_RECORD.md`，开发记录落在 README 验证节与本记录。
- 下一步: team-lead 复核；可交 verifier 独立复跑与 ppt-presenter 作演示素材；若需并入正式评分项 5，待确认是否补 `DEV_RECORD.md`。
- 阻塞: 无。未改 `src/`、`tests/`、`docs/spec/`、`app/` 或其他交付物，未 commit。

## [2026-12-07 22:24] 用户原样样例回归 + 时间线稳定排序修复（仍 15/15）
- 来源: 用户/独立审核指出 `sample.csv` 不是原始示例，并要求 RED→GREEN、修 `renderTimeline` 复合 key 溢出、仅改负责文件。
- 完成: ①先改 `verify.lfz` 的 sample 预期（A3/B2/C4/D2/E1；B EF5、C EF7、D ES7/EF9、E ES9/EF10、E deps=[D]、planned/in_progress、时间线 [0,3)/[9,10)）但保留旧 sample，实跑 RED-1：`sample/stdout-timeline-start 未找到 [[0,3)]`，exit 2（`Temp/sched-red-sample-*.txt`）；②把 `sample.csv` 改为用户原始数据后，sample 通过，但内嵌 `large_es.csv` 触发 RED-2：旧 `earliest_start * 100000 + i` 在 1e14 起点 `OverflowError`（`Temp/sched-red-sort-*.txt`）；③`renderTimeline` 改为 `sortBy((i) => tasks[i].earliest_start, range(n))`，LFZ 实测 sortBy 稳定（同 key 保持输入序），同 ES 保 CSV 顺序、大 ES 不溢出；④README 输入/交互表/JSON 换成实跑真实输出并补稳定排序/大 ES 说明；⑤GREEN：`check` 两份 0，`verify.lfz` 15/15 PASS exit 0（`Temp/sched-green-final.txt`）。
- 产出: 修改 `SkillTest/{sample.csv,verify.lfz,scheduler.lfz,README.md}`；新增 `SkillTest/fixtures/large_es.csv`。scheduler 总 521/有效 436（行数要求不变）。sample 真实输出：总工期 10、A -> C -> D -> E；B 3-5 slack2；C 3-7；D 7-9；E 9-10。
- 决策: 排序 key 只用 ES，依赖 sortBy 稳定性；不再用放大+索引复合整数，避免大 ES 溢出与任务数 >100000 时混叠。大 ES 回归内嵌 sample 场景，保持 15 组计数，不虚增。
- 下一步: 交 team-lead/verifier 复核；若需正式 DEV_RECORD 由 team-lead 定。
- 阻塞: 无。未改 DESIGN/IMPLEMENTATION_PLAN，未改 src/tests/spec/app，未 commit。
