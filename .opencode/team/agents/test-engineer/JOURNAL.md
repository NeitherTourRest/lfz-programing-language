# test-engineer — 工作日志
> 只追加，最新条目在最上方。
## [2026-12-07 21:05] 补记 v2.0.1 发布基线（候选 04）一句
- 来源: team-lead 子任务（v2.0.1 已发布，候选 04 `E53AB450…49D2`；只在 REPORT 当前状态段末尾补一句基线说明，不改数字与历史，不提交不委派）。
- 改动: `tests/REPORT.md`「V2 当前状态（2026-12-07）」段末新增 1 行 **发布基线** —— 发布物 `dist\lfz.exe` = v2.0.1 候选 04（1,485,824 B，SHA-256 `E53AB450…49D2`），248/248 两轮一致、golden 字节同；clean 构建 SHA 不可复现（MSVC 链接时间戳/GUID），验收以冻结文件为准。
- 证据: `Get-FileHash dist\lfz.exe` → `E53AB4507757630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`；`.Length` = 1,485,824（与任务书一致）。`git -c core.whitespace=cr-at-eol diff --check` → **exit 0**；`git diff --stat` → `tests/REPORT.md | 1 +`，1 file changed, 1 insertion(+)，**0 deletions**（证明未动任何数字/历史段落）。
- 未做: 未重跑 `lfz test`（本轮不涉及用例变更，沿用 `tests/evidence/2026-12-07-runner-fix/` 的 248×2 证据）；未改 `tests/cases.json`/`.lfz`/`coverage-matrix.md`；未提交/未委派。
- 口径提醒: 报告里黑盒**被测构建**（`Temp/.../lfz.exe`, `27236a1a…`）与**发布物**（`dist\lfz.exe`, `E53AB450…`）同为 1,485,824 B 但哈希不同，属不同构建产物；引用时勿混用。
## [2026-12-07 20:20] runner 通道分离修复：3 条 attach 迁 stderr + 消息子串/输出 oracle 增强，248/248
- 来源: team-lead 子任务（tooling 已修评审缺陷 1 并新增 `expect.stderr` / `expect.msg_contains`；要求迁移 3 条 attach、给关键负例补消息子串、给关键正例补输出断言、实跑复验与文档更新）。
- 被测: `Temp/rust-toolchain/target/release/lfz.exe`，1,485,824 B，SHA-256 `27236a1ac71cf4f728cda1ff28fbd73f22d536344458d60e63449c813bdf3719`，`lfz 2.0.0`。
- 迁移: `tests/cases.json` 中 `lfz/test_dump.lfz`(581 B)、`lfz/test_switch.lfz`(35 B)、`lfz/test_enum_import.lfz`(24 B) 的 `expect.stdout`→`expect.stderr`，golden 字符串一字未动（迁移前实测 stdout 0 B → 3 FAIL，即 tooling 报的 245/248）。
- 负例增强: 12 条 `expect.msg_contains`（实跑每个夹具取真实 stderr 后截稳定子串）：`你忘记了宇宙的答案` / `嵌套深度超限` / `';;' 已废弃` / `必须独占一行` / `枚举成员名重复` / `未定义的名字` / `不支持 int 与 string` / `除以零` / `整数溢出：结果超出 i64 范围` / `结构体没有字段` / `无法把 string 转换为 int` / `JSON 解析失败`；刻意排除行号/列号/字节偏移与夹具变量名。
- 正例增强: 3 条 attach 输出 oracle —— `test_builtins_io`（stdout 10 B `"\nx\na b\n\na\n"` 只含 print；stderr 17 B `"\n\nb\ncheck 失败\n"` 证明 eprint/check 走真 stderr）、`test_enum`（21 B `"<enum Status>\npaid\n3\n"`）、`test_named_args`（4 B `"6\n3\n"`）；脚本只加 print、未删断言。
- 实跑: `lfz.exe test --json` 两轮 → **248/248 PASS、0 FAIL/ERROR、exit 0**，两轮 JSON **逐字节相同**（SHA `98884ac4…33abf`），第三轮复跑仍相同；`lfz.exe test` 人类可读 248 PASS + 汇总行，exit 0，三个 stderr 均 0 B。
- 计数: total 248（76 自动 + 172 清单）；`cases.json` 条目 175→**178**（172 清单 + 6 attach）；attach 3→6，未新增第 249 例。
- 基线: 与 `tests/evidence/2026-12-04-v2/candidate-02/lfz-test-run1.json` 逐条比 → old_missing 0 / new_only 0 / verdict_changed 0。
- 判别力: 4 项控制在 `Temp/` 副本目录实跑 —— msg_contains 命中 PASS、换 `int("abc")` 后同类不同因 FAIL(exit1)、stdout golden 2B vs 10B FAIL、stderr golden 2B vs 17B FAIL。
- 产出: `tests/evidence/2026-12-07-runner-fix/{run-01.json,run-02.json,run-human.txt,*.err,golden-inventory.json,baseline-compare.txt,discriminative-controls.json,README.md}`；`tests/REPORT.md`（顶部 V2 当前状态 + §2.3/§6 注）；`tests/coverage-matrix.md`（V2.1/V2.1b/V2.2/V2.3/§3/§4）；`DECISIONS.md` ADR 2026-12-07 20:20；本 STATUS/JOURNAL。
- 未做: 未改 `src/**`（含 tests/*.rs 的 tooling 文件）、`docs/tooling/**`、`docs/spec/**`、`app/**`；未提交/未 push；stage 快照未同步；T30 56 未重跑。
- 经验: ① PowerShell 5.1 读 UTF-8 无 BOM 的 .ps1 会把中文按 GBK 解码 → 临时验证脚本要从 `cases.json` 取 needle；② `cmd /c >` 文件重定向可避免 .NET 先读 stdout 导致的 stderr 管道死锁；③ 文档里「cases.json 条目数」与「total」是两个数，attach 增长只改前者。
- 下一步: 交 verifier 独立复跑本构建的 248×2 / 6 attach golden / 旧 229。
## [2026-12-04 20:54] 修正 V2-blackbox §9 陈旧 Rust 计数
- 将 `docs/reports/V2-blackbox.md §9` 的 `822/0` 改为 **825/825**（历史 tooling 中间态 822 标注）；确认 `tests/REPORT.md`/`coverage-matrix.md` 当前段无 822/824 残留；`git diff --check` 本人文件 exit 0。
## [2026-12-04 20:36] 最终候选 02 证据刷新
- 来源: team-lead 刷新 brief（candidate-02 冻结；当前文档绑定 02、Rust 824→825）。
- 候选: `Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`，`--version=lfz 2.0.0`（实测）。
- 实跑: `lfz test --json` 两次 → **248/248 PASS、failed=0、errored=0、exit 0**，两次 path/verdict 相同；Rust 官方 825/825（brief 数字，未在本地重跑）。
- 校验: 三个 attach golden 字节 581/35/24；旧 229 missing=0，唯一 `test_dump` ERROR→PASS，其余 228 不变，新增 19 全 PASS；`test_enum` PASS，attempt 三断言仍在（45-48 行）。
- `;;`: tests/lfz、tests/csv、cases.json 0 命中；仅负例 legacy_double_semi.lfz 命中（stage-manifest 文本除外）。
- 产出: 新目录 `tests/evidence/2026-12-04-v2/candidate-02/`（两次 JSON、三个 golden、baseline 对比、README）；更新父 README、REPORT、coverage-matrix、V2-blackbox.md 当前候选段；candidate-01/fc95 保留为历史。
- 未做: 未改测试资产/src/spec/需求/看板/app/docs（仅 docs/reports/V2-blackbox.md 按任务更新）；未提交/委派；56 未重跑。
- 下一步: verifier 独立复跑候选 02；外部 harness 仍待 tooling/verifier。
## [2026-12-04 19:06] V2 黑盒文档计数修正：47+29+172
- 来源: verifier 对候选 01 黑盒 GO，指出低危文档计数错误（不影响 248 结果）。
- 完成: 将 `tests/REPORT.md`、`tests/coverage-matrix.md`、`tests/evidence/2026-12-04-v2/README.md`、`docs/reports/V2-blackbox.md §0` 的“47+172=248”改为 **47（tests/lfz）+29（tests/csv）+172（cases.json 非 attach）=248**（或 76 自动发现+172）；coverage V2.1 表补 `tests/csv` 29 行；保留 248、3 attach=175 条目等其余事实。
- 未动: `docs/reports/V2-blackbox.md §2` 明细表原本正确；未改测试/源码/spec/需求/看板；未重跑 LFZ。
- 产出: 上述 4 文档；本 STATUS/JOURNAL；`git diff --check` exit 0。
- 下一步: 停写。
## [2026-12-04 19:00] V2 candidate-01 回填 bug-20261204-01 断言，248 不变
- 来源: team-lead 轻量任务（候选 01 已冻结；回填 enum 缺失成员 attempt 断言，不增计数）。
- 完成: `tests/lfz/test_enum.lfz` 既有文件内加入 `attempt(() => Status["Missing"])` 三断言：`!missing.ok`、`class == "FieldError"`、`value == nil`；同步 stage 副本；未新增文件/用例/第 249 例；`test_enum` 不打印，stdout golden 不变。
- 实跑: `Temp\V2\candidate-01\lfz.exe test --json`（SHA `fa351b1d…a1552`）→ **248/248 PASS、0 FAIL、0 ERROR、exit 0**，两次逐例 path/verdict 相同；`test_enum` 单例 PASS，bug 关闭。
- 旧 229: 0 path 缺失；仅 `test_dump` ERROR→PASS（设计）；其余 228 不变；新增 19 全 PASS。
- 产出: `tests/evidence/2026-12-04-v2/candidate-01/`（两次 JSON、test_enum 单例、baseline 对比、README）；`tests/REPORT.md`/`tests/coverage-matrix.md` V2 段更新（候选 SHA、bug 关闭）；本 STATUS/JOURNAL。
- 未做: 未改 src/spec/需求/看板/app/docs；未写外部 harness；未提交/委派。
- 下一步: verifier 独立复跑候选 01 的 248/attach/旧 229；external harness 仍待 tooling/verifier；其他 owner 清 `;;`。
## [2026-12-04 18:42] V2 黑盒整合：默认 248/248 PASS
- 来源: team-lead 任务（tooling runner `expect.stdout`/attach 已就绪；完成 staging、整合、实跑、报告）。
- 完成: 5 个 stage 正向（test_dump 重写 + test_enum/test_enum_import/test_switch/test_named_args）、module fixture、15 条解析负例、`stage-manifest.json`；整合进 `tests/lfz`（47 自动）+ `tests/cases.json`（3 attach + 15 负例，条目 157→175）；默认 248。
- 实跑: `target\release\lfz.exe test --json` → **248/248 PASS、0 FAIL、0 ERROR、exit 0**，两次逐例 path/verdict 相同（SHA `fc9544ae…fce8a`）；非 `--json` 248 行 PASS。
- 旧 229: 229 个 path 全在；仅 `test_dump` ERROR→PASS（设计），其余 228 不变；新增 19 全 PASS。
- attach 实测: `test_dump` 581 B、`test_switch` 35 B、`test_enum_import` 24 B，逐字节匹配；父 `--json` stdout 单行。
- 回归: `tests/t30_csv_cli.py` 56/56、FAIL 0、SHA_UNCHANGED true。
- 静态: `POSITIVES 5 / NEGATIVES 15 / CASES_ENTRIES 175 / ATTACH 3 / ERRORS 0`；全部 stage LFZ 首行 `#42`，import 双路径可解析；新正向 `tests/lfz` 0 个 `;;`，仅负例 `legacy_double_semi` 含 `;;`。
- 缺陷: `bug-20261204-01` — `attempt()` 不捕获 enum 缺失成员 `FieldError`；默认 248 暂不放该断言，外部补充保留（最小复现见 V2-blackbox）。
- 产出: `docs/reports/V2-blackbox.md`、`tests/REPORT.md`/`coverage-matrix.md` V2 段、`tests/evidence/2026-12-04-v2/`、staging/manifest；本 STATUS/JOURNAL。
- 未做: 未改 src/spec/需求/看板/app/docs；未写外部 harness；未提交/委派。
- 下一步: runtime 修 bug 后回填 enum 缺失成员断言；tooling/verifier 补外部 harness；其他 owner 清 `;;`；verifier 独立复跑 248/56。
## [2026-12-04 12:09] V2 迁移计划按方案 A 修订（`expect.stdout` 官方化）
- 来源: team-lead 轻量启动；裁定方案 A：扩展 `lfz test` 可选 `expect.stdout`；方案 B 仅补充证据；sortviz golden 归 app-dev。
- 完成: 更新 `V2-TEST-MIGRATION-PLAN.md`：默认集 248 构成（43+4+29+157+15；3 attach 不增计数）、`expect.stdout`/`cases.json`/外部 harness 分工、`;;` 零命中范围、runtime 停写后实施顺序；新增 §5.6 runner 契约（schema/比较/判定/失败输出/兼容单测）；T1–T36 证据列改 S/C/O。
- 产出: `.opencode/team/agents/test-engineer/V2-TEST-MIGRATION-PLAN.md`（356 行）；STATUS 覆盖更新。
- 关键决策: `expect.stdout` 逐字节 UTF-8（含换行、不 trim/不归一）；attach 不增 total；mismatch 记 FAIL；`--json` 仍单行且捕获逻辑 stdout；不扩 `expect.stderr`/`expect.exit`。
- 归属: sortviz 由 app-dev 重建 V2 golden；life/02_basics 按示例重写；test-engineer 只消费应用回归结果。
- 下一步: 等 tooling 落地 `expect.stdout` 后做契约冒烟，再按计划 §5.1 落测试。
- 阻塞: 无计划阻塞；实施前置为 tooling 实现与 runtime 停写。
- 未做: 未写/改测试源码、未运行 LFZ、未提交、未委派。
## [2026-12-04 12:07] V2 测试迁移只读规划（`;;`→`;` 逐文件映射 + 新黑盒矩阵）
- 来源: team-lead 子任务（完整启动；只读规划 V2 测试重写，不改测试/源码/文档/需求/看板、不提交/不委派）。
- 完成: 读 `V2-contract.md` §10/§11/§12；`git grep` 全仓 `;;`（排除 `docs/spec`/历史），逐文件判定“快照≠日志”；盘点 43 自动 `.lfz` + 29 CSV + 157 清单 = 229；给出 37 文件迁移表（用途/为何不能机械替换/目标写法/owner/验证）、enum/switch/命名实参/调试范围 T1–T36 黑盒矩阵、旧 229 平滑替换规则、248 计划计数与验收命令。
- 产出: `.opencode/team/agents/test-engineer/V2-TEST-MIGRATION-PLAN.md`（约 303 行）；STATUS 覆盖更新。
- 关键证据: `tests/lfz` 43、`tests/csv` 29、`cases.json` 157、`fixtures/**/*.lfz` 179；`git grep -c ";;"`：`test_dump` 10、`cli.rs` 17、`cli_t14.rs` 1、`t14_cli_check.py` 2、`t16b_cli_check.py` 1、`t21_cli_fmt.py` 2、`formatter.rs` 2、`life` 2、`sortviz` 3、`02_basics` 2、`docs/guide` 21、skill 14、qa-prep 2。
- 决策: 不机械替换；`test_dump` 重写为语义断言、字节日志交外部 harness；`life`/`02_basics` 是示例不计入 `lfz test`；sortviz 重建 V2 基线；15 条解析期负例进 `cases.json`，运行期负例用 `attempt`；计划 229→248。
- 下一步: 等 team-lead 定 runner stdout 契约（扩 `expect.stdout` 或外部 harness+一键 wrapper）后再落测试。
- 阻塞: ① 当前 runner 不捕获程序 stdout；② sortviz v1.3.0 字节基线失效；③ `;;` grep 零命中与负例口径；④ `single_semi` 语义漂移；⑤ `lfz test`/`lfz run` 模块路径不同。
- 未做: 未写/改任何测试源码、未运行 LFZ、未提交、未委派。
## [2026-12-03 21:10] T30 解构与 CSV 黑盒暂存
- 来源: team-lead 子任务（完整启动；只准备公开黑盒，不编译/不启动 LFZ，不修改现有自动发现列表）。
- 完成: 读取项目状态/看板/本人和 tooling STATUS、T30 契约/R-141–144/runner 发现规则；确认 `tests/t30/` 会被自动发现，遂在 `docs/validation/t30-blackbox/` 暂存 21 个 LFZ 文件；新建 Python 静态/候选执行双模式 runner 与按 ID 追溯计划。未改源码/旧 182 用例/cases/REPORT/矩阵。
- 产出: `tests/t30_csv_cli.py`、`docs/validation/t30-blackbox/`、`docs/reports/T30-blackbox-plan.md`；`python -B tests/t30_csv_cli.py --self-check` → `STATIC ONLY: 55 cases / 20 scripts; LFZ NOT RUN`，exit0；Python AST → `PY_AST_OK`；`git diff --check` exit0，仅静态检查，不曾启动 LFZ。
- 决策: 无新增 ADR（按已有发现规则选择暂存目录，不更改跨角色契约）。
- 下一步: 等实现与 team-lead GO，执行显式 `--binary`，记录逐例原始结果；经授权再迁入默认发现并更新旧报告/矩阵。
- 阻塞: 新 CSV 内置未接入，不得称当前案例通过；同宿主释放/轮询由 Rust/独立 verifier 验证。
## [2026-12-01] 证据入库：Temp 日志复制到 tests/evidence/2026-12-01/
- 来源: team-lead 追问（Temp/ 被 .gitignore 忽略，提交后证据丢失）。
- 完成: 新建 `tests/evidence/2026-12-01/`；`Temp/lead-verify-blackbox.txt` → `windows-dist-blackbox.txt`、`Temp/lead-verify-blackbox-newbuild.txt` → `windows-target-blackbox.txt`；REPORT §0.1 三处证据引用改为仓库内相对路径（Linux 行改为 `docs/reports/linux-compatibility-evidence/`），新增节内 `Temp/` 引用归零；`Temp/2026-12-01/facts.md` 不再被引用。
- 重要发现: 两份 Temp 日志是 **UTF-16LE + BOM**（PS 5.1 重定向），且**汇总行中文在生成时已按 GBK 解码而乱码且不可逆**；`PASS` 行 / 用例名 / 全部数字不受影响。入库文件为**逐字符忠实副本**（仅转 UTF-8 无 BOM，`-ceq` 比较 True），另写 `README.md` 记录来源、编码事实、SHA256 与复核计数。
- 产出: `tests/evidence/2026-12-01/{windows-dist-blackbox.txt,windows-target-blackbox.txt,README.md}`；`tests/REPORT.md`（引用更新）。
- 复核: 两文件各 182 行 `^PASS`、0 `^FAIL`、0 `^ERROR`；`git status --short tests/` → `M tests/REPORT.md` + `?? tests/evidence/2026-12-01/`（`cli_t18a/b.rs` 为他人并发改动）。
- 下一步: 若需可读汇总行，建议下次用 `[Console]::OutputEncoding = [Text.Encoding]::UTF8` 重新捕获（我不擅自替换已有证据字节）。
## [2026-12-01] tests/REPORT.md 顶部“当前状态”刷新为 182 实测
- 来源: team-lead 子任务（轻量启动）——只更新 `tests/REPORT.md` 头部当前状态，保留全部历史段落；不 commit/push，不改其他交付物。
- 完成:
  - 顶部新增 `# LFZ 黑盒测试集 — 当前状态（2026-12-01）` + `## 0. 2026-12-01 当前实测`（0.1 结论表 / 0.2 一条命令 / 0.3 解释器候选 / 0.4 覆盖构成 / 0.5 与历史数字关系）。
  - 原 `# T12 当前实测快照（2026-10-25）` 段落整体下移并标注 `# 【历史】…（原文保留）`，两段正文原样保留（只改标题行）。
  - §1–§9 正文与 T11-13 / T14 / T15 / T16-B 历史段落**一字未改**；未改用例文件、未改 `tests/cases.json`、未改 `tests/coverage-matrix.md`。
- 产出（实测证据）:
  - `dist\lfz.exe test` → **182/182 PASS，0 FAIL，0 ERROR，exit 0**（`Temp/lead-verify-blackbox.txt`：182 行 PASS + 汇总行；`Temp/lead-verify-blackbox-newbuild.txt` 同结果；本轮我亦独立复跑，PASS 行 182 / FAIL 0 / ERROR 0，exit 0）。
  - `./target/release/lfz test`（WSL2 Ubuntu 24.04.1，rustc 1.100.1）→ **182/182 PASS，exit 0**（来源 `Temp/2026-12-01/facts.md` §2，team-lead 实测）。
  - `Get-FileHash dist\lfz.exe` → `F0D483F7…D29A4ED9`，1,137,664 B，与事实表候选一致。
  - 构成核对：43 个自动发现正向 `.lfz` + 139 条 `tests/cases.json` 声明 = 182。
- 决策: 无新 ADR（纯文档头部刷新，无跨角色决策）；沿用 facts.md §4 的“只写当前状态段、不重写历史”纪律。
- 下一步: 若解释器候选再次变更，仅需替换 §0.1 表格与 §0.3 SHA256，历史段落继续不动。
- 阻塞: 无。
## [2026-09-27 23:20] P5.8 解析期上限回归补测（§3.8 `PARSE_DEPTH_LIMIT` / §3.9 `AST_DEPTH_LIMIT`）
- 来源: team-lead 任务书 **P5.8**（完整启动；为刚落地的两个解析期上限补「限内放行正例 + 超限负例」黑盒回归，并更新矩阵/报告计数）
- 完成:
  - **新增负例 +2**（大体积夹具，按 T-R2 放非自动发现目录）：
    - `tests/fixtures/parse_nesting_overflow.lfz` = `#42` + `(`×1001 `1` `)`×1001 → `SyntaxError: 嵌套深度超限（超过 1000 层）`；
    - `tests/fixtures/ast_depth_overflow.lfz` = `#42` + `1` `+1`×9999（10000 项）→ `SyntaxError: 表达式嵌套过深（超过 10000 层）`。
  - **`tests/cases.json` 61→63**：两条声明 `expect.error = "SyntaxError"`（只断错误类，不逐字断消息；严格遵循 runner 契约 §3，未发明契约外字段）。
  - **新增正例 `tests/lfz/test_parse_limits.lfz`（2 `assert`）**：`(`×1000（嵌套深度恰 1000）合法、`1+1+…` 9999 项（AST 深度恰 10000）合法（「上限过小误杀合法程序」的护栏）。
  - **断言口径（关键）**：runner 只断言**错误类**；「退出码 = 2 / = 0、消息关键片段」**以直跑 `lfz run <file>` 取证**（runner 为进程内执行，无退出码断言通道）。
  - **`tests/coverage-matrix.md` 同步**：§0.1（合计 87→90、正向 26→27 文件 / 597→599、负例 60→62）、§0.3、§1.1（+2 行 §3.8/§3.9）、§1.2（+1 行）、§3（`SyntaxError` 11→13、合计 62）、**新增 §5.6 P5.8（编号 61/62）**、§6.5 正向（27/599）、§8（90/90 + 直跑 exit 2）；header 加「解析期上限回归（P5.8）」。
  - **`tests/REPORT.md` 同步**：§1、§2.2 T-R2/T-R4、§3.1、§4 计数表（+P5.8 行、合计 90）、错误类分布（`SyntaxError` 13、合计 62）、§5.1、§5.3、§8、§9（P5.8 四行）。
  - **未做（按指令）**：未新增 100000 项夹具（任务仅要求 2 条负例；100000 项仅作带外直跑证据，结果 exit 2）；未改 `src/**`、`docs/spec/**`、`app/**`、`docs/guide/**`、`.opencode/skills/**`；未删除/改写任何既有用例。
- 产出:
  - `tests/fixtures/parse_nesting_overflow.lfz`（新）、`tests/fixtures/ast_depth_overflow.lfz`（新）、`tests/lfz/test_parse_limits.lfz`（新）
  - `tests/cases.json`（+2 → 63 条：62 `expect.error` + 1 豁免）、`tests/coverage-matrix.md`（改）、`tests/REPORT.md`（改）
  - 证据:
    - `cargo run -q -- test` → **90 PASS / 0 FAIL / 0 ERROR，exit 0**（含 `PASS parse_nesting_1001_is_nesting_too_deep` / `PASS ast_depth_10000_terms_is_expr_too_deep` / `PASS tests/lfz/test_parse_limits.lfz`）
    - `cargo run -q -- test --json` → 单行 `{"ok":true,"total":90,"passed":90,"failed":0,"errored":0,...}`
    - `cargo run -- run tests/fixtures/parse_nesting_overflow.lfz` → `SyntaxError: 嵌套深度超限（超过 1000 层）`，`$LASTEXITCODE = 2`
    - `cargo run -- run tests/fixtures/ast_depth_overflow.lfz` → `SyntaxError: 表达式嵌套过深（超过 10000 层）`，`$LASTEXITCODE = 2`
    - `cargo run -- run tests/lfz/test_parse_limits.lfz` → `$LASTEXITCODE = 0`，stderr 空
    - `cargo build` → **0 warning / 0 error**；`cargo test` → **482 passed / 0 failed / 0 ignored**（lib 379 + main 48 + cli 28 + test_runner 12 + unit 15）
- 决策: 无新 ADR（纯回归补测，无跨角色决策）。工具链限制（`cases.json` 无退出码断言通道）继续记入 STATUS「阻塞/需要支持」与 REPORT §8。
- 下一步: P5.5（可移植性 / 入口一致性）；建议 team-lead 定夺是否为「100000 项旧崩溃点」补大体积夹具。
- 阻塞: 无（`src/**` 未改，无新缺陷单）。
  - **经验固化为铁律**：① 进程上限类修复必须补「断言错误类」夹具（进程内 runner 一旦 panic 会带崩整轮）；② 上限边界必须「正例 + 负例」成对；③ 20 KB 级 stderr 勿用管道抓取（会死锁），改用 `cmd /c ... > out 2> err` 文件重定向；④ PowerShell `@('p'+$v)` 会拆成两元素插换行，须先算 `$line` 再入数组。
## [2026-09-27 22:30] P5.7 容量溢出回归补测（bug-20260927-03/04 修后补负例，防回归）
- 来源: team-lead 任务书 **P5.7**（完整启动；为刚修好的 `repeat` / `range` 溢出行为补黑盒回归用例 + 更新矩阵/报告计数）
- 完成:
  - **新增负例 +2**（最小复现作夹具内容）：`tests/fixtures/repeat_capacity_overflow.lfz` = `#42`+`repeat(4611686018427387904, "ab")`；`tests/fixtures/range_capacity_overflow.lfz` = `#42`+`range(4611686018427387904)`。均无 BOM、末行 `\n`，与 `overflow_add.lfz` 同风格。
  - **`tests/cases.json` 58→60**：两条声明 `expect.error = "OverflowError"`（严格遵循 runner 契约 §3，未发明契约外字段）。
  - **断言口径（关键）**：runner 只断言**错误类**；「退出码 = 2」**以直跑 `lfz run <fixture>` 取证**（runner 为进程内执行，无退出码断言通道）。直跑两夹具均得 `OverflowError: 容量溢出：所需容量超出可分配上限`，`$LASTEXITCODE = 2`（原为 Rust panic / exit 101）。
  - **`tests/coverage-matrix.md` 同步**：§0.1（合计 85→87、负例 58→60）、§2.1 `range` 行 / §2.4 `repeat` 行（新增容量溢出负例）、§1.1 错误行（7→9，`OverflowError` 2→4）、§3 错误类表（`OverflowError` 5→7、合计 58→60）、**新增 §5.5 P5.7 容量溢出回归（编号 59/60）**、§7 缺陷表（bug-03/04 已修复）、§8 运行证据（87/87 + 直跑 exit 2）；header 状态加「容量溢出回归（P5.7）」。
  - **`tests/REPORT.md` 同步**：§4 计数（85→87、负例 58→60、`OverflowError` 5→7、错误类分布合计 60）、§2.2 T-R2/T-R4（58→60）、§5.3 错误类表（7）、§7 缺陷表（bug-03/04）、§8 复现（87/451）、§9 回归表（P5.7 三行）；正文计数全部 85→87。
  - **未做（按指令）**：`;;` × `--json` 用例未新增（tooling-dev 处理中）；未改 `src/**`、`docs/spec/**`、`app/**`、`docs/guide/**`、`.opencode/skills/**`；未删除/改写任何既有用例（仅新增 + 更新计数/行）。
- 产出:
  - `tests/fixtures/repeat_capacity_overflow.lfz`（新）、`tests/fixtures/range_capacity_overflow.lfz`（新）
  - `tests/cases.json`（+2 → 61 条，60 `expect.error` + 1 豁免）、`tests/coverage-matrix.md`（改）、`tests/REPORT.md`（改）
  - 证据（命令与结果）:
    - `cargo run -q -- test` → **87 PASS / 0 FAIL / 0 ERROR，exit 0**（含 `PASS builtin_repeat_capacity_overflow` / `PASS builtin_range_capacity_overflow`）
    - `cargo run -- test --json` → 单行 `{"ok":true,"total":87,"passed":87,"failed":0,"errored":0,...}`
    - `cargo run -- run tests/fixtures/repeat_capacity_overflow.lfz` → `OverflowError: 容量溢出：所需容量超出可分配上限`，`$LASTEXITCODE = 2`
    - `cargo run -- run tests/fixtures/range_capacity_overflow.lfz` → 同上，`$LASTEXITCODE = 2`
    - `cargo build` → **0 warning / 0 error**；`cargo test` → **451 passed / 0 failed / 0 ignored**（lib 368 + main 47 + cli 24 + test_runner 12）
- 决策: 无新 ADR（纯回归补测，无跨角色决策）。工具链限制（`cases.json` 无退出码断言通道）记入 STATUS「阻塞/需要支持」与 REPORT §8。
- 下一步: 等 tooling-dev 修完 `;;` × `--json` 后另派补例；继续 P5.5（可移植性 / 入口一致性）。
- 阻塞: 无。
## [2026-09-27 19:45] P5.6 等价路径双路补测（关闭接缝盲区；verifier P9 rev.2 §9.4 建议）
- 来源: team-lead 任务书 **P5.6**（关闭「等价路径接缝盲区」；轻量启动）
- 完成:
  - **新增 `tests/lfz/test_equivalence_paths.lfz`（41 `assert`）**：`s.k≡s["k"]` 读 / 写 / 调用 / 改 `self`（同一实例）；复合赋值脱糖；管道 data-last 脱糖（sum/take/slice/map/filter/reduce/len/裸函数/占位符）；块注释 ≡ 空格；`a--b ≡ a-(-b)`；逻辑分组 + 短路；`/` vs `div` 非等价并置。
  - **补强 `tests/lfz/test_structs.lfz`（27→36 `assert`）**：`p["norm2"]()==25`、`p["describe"]()`、`cc["bump"]()` 写回**同一实例**、两实例分别用点/方括号驱动最终值相同、数据字段写两路可见；改写过时注释（"仅在 `.字段()` 调用点绑定"）。
  - **负例 +2**：`fixtures/{field_dot_missing,field_bracket_missing}.lfz` → `FieldError`（缺失键读取两取法等价报错）；`tests/cases.json` 56→58。
  - **矩阵新增 §1.3「等价路径双路覆盖小节」**（E1–E11 + 诚实列出「未找到等价表述 / 无法断言」5 条）；`REPORT.md` / 矩阵数字全量同步；bug-20260927-01 标记**已修复**。
  - **先行探针**：9 个临时 probe 验证 `a[i]+=`、`s.k+=`、`5--3`、内联 `/*c*/`、`p["k"]()`、管道等价全部可用（用完即删）。
- 产出:
  - `tests/lfz/test_equivalence_paths.lfz`（新）、`tests/lfz/test_structs.lfz`（改）、`tests/fixtures/field_{dot,bracket}_missing.lfz`（新）、`tests/cases.json`（改）、`tests/coverage-matrix.md`（改）、`tests/REPORT.md`（改）。
  - 证据: `cargo run --quiet -- test` → **85 PASS / 0 FAIL / 0 ERROR，exit 0**（82→85）；`cargo clean -p lfz; cargo build` → **0 warning / 0 error**；`cargo test` → **432 passed / 0 failed / 0 ignored**（lib 362）；`git status --porcelain` 仅 `tests/**`（+他人 verifier 文件）。
- 决策: ADR [2026-09-27 19:45] **等价双路纪律**（凡 spec 声明等价，两路都须有用例且结果一致）。
- 下一步: P5.5（可移植性 / 入口一致性）；bug-02（`test --json` 多行）仍待 tooling 裁定。
- 阻塞: 无（`src/**` 未改，无新缺陷单）。

## [2026-09-27 18:20] P5.4 黑盒测试集定稿批（12 类错误核对 + 查漏补缺 + 覆盖矩阵定稿 + REPORT）
- 来源: team-lead 任务书 **P5.4**（轻量启动；只读 STATUS.md + coverage-matrix.md）
- 完成:
  - **12 类错误矩阵核对**（对照 `interface-contract.md` §8.1）：逐类统计 `cases.json` 的 `expect.error`，确认 **11/12** 类有黑盒触发用例（`CosmosAnswerError`5 / `SyntaxError`11 / `NameError`1 / `TypeError`11 / `IndexError`6 / `FieldError`2 / `ZeroDivisionError`3 / `OverflowError`5 / `ValueError`10 / `AssertionError`1 / `RecursionError`1）；**`IOError` 黑盒跳过**（runner 不提供 stdin，`input()` 有阻塞/EOF 不可复现风险），按任务授权注明**由 Rust 单测覆盖**（`src/builtins.rs::tests::input_reads_line_crlf_and_eof` EOF→`IOError`、`src/error.rs::tests::class_name_all_twelve_match_spec_exactly`）；基类 `LfzError` 不直接抛出（spec §8.1）。
  - **查漏补缺 §10.7 内置**：54 个逐项核对 → **53 黑盒 + 1 跳过（`input`）**；`print`/`eprint`/`check` 输出文本不可捕获 → 仅断言「返回值/不报错」，在矩阵/报告注明替代覆盖者。
  - **`tests/coverage-matrix.md` 重构定稿**：§0 总览（用例构成/判定退出码/覆盖结论）、§1 特性覆盖表（词法/表达式/语句/函数/闭包/结构体/管道/插值/`;;`/A1/A6）+ 特性域状态总览、§2 内置 54 逐个、§3 **错误类 12 逐个**、§4 **不可断言项清单（8 条，逐条「为什么测不到 + 由谁覆盖」）**、§5 负例 56、§6 正向 25、§7 缺陷单、§8 运行证据、§9 后续批次。
  - **新建 `tests/REPORT.md`**：测试方法（黑盒 + runner 契约 T-R1…T-R4）、运行方式（`cargo run --quiet -- test` + 退出码 0/1/2 语义）、用例总数与构成（82 = 正向 25 文件/547 assert + 负例 56 + 豁免 1）、覆盖矩阵摘要（特性/内置/错误类）、不可断言项与理由、如何复现（可复制命令）、回归记录。
- 产出:
  - `tests/coverage-matrix.md`（定稿，重构）
  - `tests/REPORT.md`（新建）
  - `.opencode/team/DECISIONS.md` 追加 ADR「黑盒覆盖边界：`IOError`/`input` 交由 Rust 单测」
  - 证据: `cargo run --quiet -- test` → `汇总：共 82 个用例，通过 82，失败 0，错误 0`，exit **0**；`cargo clean -p lfz; cargo build` → **0 warning / 0 error**；`cargo test` → **431 passed / 0 failed / 0 ignored**（361+42+16+12）。
- 决策: 新增条目见 `DECISIONS.md` [2026-09-27 18:20]；黑盒只断「错误类」不断消息/span/输出文本；`IOError`/`input` 由 Rust 单测覆盖（任务授权）。
- 下一步: P5.5（可移植性 BOM/CRLF/非 UTF-8；入口一致性 REPL/stdin/`-e`）；bug-20260927-01 修复后补 `p["方法"]()` 端到端用例并回归。
- 阻塞: 无（bug-20260927-01 仍待修，不影响定稿全绿；`src/**` 未改）
## [2026-09-27 15:00] P5.3 黑盒测试第三批（内置函数全表 54 个逐个覆盖）
- 来源: team-lead 任务书 **P5.3**（轻量启动）
- 完成: 新增 **8** 个正向用例文件（**263** 条 `assert`）+ **23** 条负例夹具；`cases.json` 扩充至 **56** 负例 + 1 正向豁免；`coverage-matrix.md` 新增 **§2b 内置 54 个逐个对照表**，并更新 §3 诚实标注 / §5.3 负例清单 / §6.3 正向清单 / §7 证据 / §8 骨架状态。
- 产出:
  - `tests/lfz/`：`test_builtins_array.lfz`(70) / `test_builtins_higher_order.lfz`(28) / `test_builtins_struct.lfz`(26) / `test_builtins_string.lfz`(33) / `test_builtins_math.lfz`(43) / `test_builtins_convert.lfz`(39) / `test_builtins_random.lfz`(10) / `test_builtins_io.lfz`(14)
  - `tests/fixtures/`（23 条，均带 `#42`）：`pop_empty`(IndexError) / `removeAt_out_of_range` / `removeAt_negative_out_of_range` / `insert_negative_index` / `insert_index_too_large` / `swap_out_of_range` / `min_empty` / `max_empty` / `minBy_empty` / `maxBy_empty`(ValueError) / `filter_predicate_not_bool` / `join_non_string_element` / `sort_mixed_types` / `div_non_int`(TypeError) / `int_nan` / `int_bad_string` / `float_bad_string` / `randInt_bad_range` / `floor_nan`(ValueError) / `int_inf` / `sum_overflow` / `ceil_inf`(OverflowError) / `fail_raises`(AssertionError)
  - 证据: `cargo run --quiet -- test` → `汇总：共 82 个用例，通过 82，失败 0，错误 0`，exit **0**；`cargo clean -p lfz; cargo build` → **0 warning / 0 error**；`cargo test` → **431 passed / 0 failed / 0 ignored**。
- 决策:
  - **54 内置中 53 个**由 LFZ 黑盒覆盖；唯 `input` **跳过自动发现**（runner 不提供 stdin，可能 EOF/阻塞，不稳），按任务授权注明**由 Rust 单测 `src/builtins.rs::tests::input_reads_line_crlf_and_eof` 覆盖**。
  - **内置名非一等值**：`type(type)` → `NameError`；spec §10.7 未声明内置名可作实参，故不作断言（矩阵 §3 诚实标注）。
  - `print`/`eprint`/`check` 输出文本不可捕获 → 只断言返回值。
  - 负例实际错误类与 §8.1 期望**逐项吻合**（23/23），无新缺陷单。
- 下一步: P5.4（值显示/相等语义全量；错误模型 traceback 折叠 + `--json` 字段；`IOError` 非 input 路径）；P5.5（可移植性 / 入口一致性）。
- 阻塞: 无（bug-20260927-01 仍待修，不影响本批全绿）
## [2026-09-27 12:00] P5.2 黑盒测试第二批（控制流/函数/闭包/结构体/管道/富插值/`;;`）
- 来源: team-lead 任务书 **P5.2**（轻量启动）
- 完成: 新增 **10** 个正向用例文件（**170** 条 `assert`）+ **12** 条负例夹具；`cases.json` 扩充至 **33** 负例 + 1 正向豁免；更新 `coverage-matrix.md`（P5.2 矩阵 + §3 不可断言项诚实标注 + §4 缺陷单 + §5 负例清单 + §7 证据 + §8 骨架状态）。
- 产出:
  - `tests/lfz/`：`test_if_else.lfz`(11) / `test_loops.lfz`(16) / `test_functions.lfz`(26) / `test_closures.lfz`(14) / `test_structs.lfz`(27) / `test_pipe.lfz`(15) / `test_interpolation.lfz`(16) / `test_dump.lfz`(7) / `test_reference_semantics.lfz`(29) / `test_cycle_safety.lfz`(9)
  - `tests/fixtures/`：`if_condition_not_bool` / `for_over_string` / `del_method_field` / `del_missing_data_field` / `pipe_rhs_not_function` / `pipe_multiple_placeholders` / `pipe_underscore_in_lambda` / `interp_bad_format` / `interp_format_type_mismatch` / `continue_outside_loop` / `return_outside_fn` / `deep_recursion`（.lfz，均带 `#42`）
  - 证据: `cargo run --quiet -- test` → `汇总：共 51 个用例，通过 51，失败 0，错误 0`，exit **0**；`cargo clean -p lfz; cargo build` → **0 warning / 0 error**；`cargo test` → **431 passed / 0 failed**。
- 决策: `;;` 文本与 `<cycle>` 文本**不做端到端断言**（runner 不捕获程序 stdout），仅保底「不报错」并在矩阵诚实标注；错误断言只断「错误类」。
- 缺陷: 提交 **bug-20260927-01** —— `p["方法"]()` 经方括号取值再调用**未绑定 `self`**（`.字段()` 正常），违反 semantics §3.7「`s.k ≡ s["k"]` …（`self` 绑定）」；最小复现已交 team-lead，`src/**` 未改。
- 下一步: P5.4（内置函数 54 个 data-last、`IndexError`/`IOError` 负例、traceback 折叠与 `--json` 字段）。
- 阻塞: 无（bug-20260927-01 不阻塞本批全绿；修复后补端到端用例并回归）
## [2026-09-27 00:00] P5.1 黑盒测试第一批（基础语言特性）
- 来源: team-lead 任务书 **P5.1**
- 完成: 建立 `tests/lfz/`（正向，自动发现）+ `tests/fixtures/`（负例/豁免夹具）+ `tests/cases.json` + `tests/coverage-matrix.md`；编写 7 个正向用例文件（114 条 assert）+ 21 条负例 + 1 条非 `.lfz` 正向豁免。
- 产出:
  - `tests/lfz/test_literals.lfz`(40 assert) / `test_let_var.lfz`(12) / `test_arithmetic.lfz`(24) / `test_precedence.lfz`(11) / `test_division_modulo.lfz`(14) / `test_int_min.lfz`(8) / `test_preamble.lfz`(5)
  - `tests/fixtures/*`（21 负例 + `plain_ok.txt`）
  - `tests/cases.json`（22 条 manifest：21 负例 `expect.error` + 1 正向豁免）
  - `tests/coverage-matrix.md`（本批矩阵 + §5 后续特性骨架）
  - 证据: `cargo run --quiet -- test` → `汇总：共 29 个用例，通过 29，失败 0，错误 0`，exit **0**；`cargo clean -p lfz; cargo build` → **0 warning / 0 error**；`cargo test` → **431 passed / 0 failed**。
- 决策: 负例全部放 `tests/fixtures/` 经 `cases.json` 声明（遵 runner-contract §2/T-R2）；错误断言只断「错误类」不断文案。
- 下一步: P5.2（插值/格式说明符、数组、struct）。
- 阻塞: 无
## [2026-09-22] 角色初始化
- 来源: 团队初始化（系统构建）
- 完成: 角色定义与活文档建立
- 产出: `.opencode/agents/test-engineer.md`
- 下一步: 等待 team-lead 调度

## [2026-10-24] T11-13 v1.1 黑盒增量
- 来源: team-lead 派发；后续用户追认文件 IO。
- 完成: 4 正例组 / 63 assert +36 负例；cases.json 追加；REPORT/coverage-matrix §10 同步。
- 证据: target/release/lfz.exe test --json 连续两轮 130/130 PASS、exit0；tests/evidence/T11-13-blackbox.json、T11-13-blackbox-repeat.json。
- 限制: append 首次创建、非法 UTF8、OS 权限尚未覆盖；runner仅断言错误类。
- 下一步: verifier 独立验收。
- 阻塞: 无；apply_patch 挂起后改 IO.File 完成。

## [2026-10-24 17:26] LFZ Agent基准v2固定案例与执行器
- 来源: team-lead轻量启动任务；用户重写八题，先交付包不实际派8学生。
- 完成: cases131例，run.py执行器与自测，manifest九文件冻结，README/QA/manual-review.schema.json。
- 证据: Python -B run.py --freeze --self-test --lfz target/release/lfz.exe --output docs/validation/agent-benchmark-v2/QA-final-evidence.json -> exit0、ok:true、cases131；最终verify_freeze成功。
- 产出字节: cases134479、run21266、README6152、QA5288、manifest1231、schema2255、最终JSON21171。
- 限制: 非正式盲测，功能通过仍REVIEW_REQUIRED；源码算法与隔离协议待独立verifier。固定案例不证明全部输入。
- 下一步: verifier独立审查与正式测评另行调度。
- 阻塞: 无；所有临时件限项目Temp，冻结文件稳定。


## [2026-10-25] T12黑盒与CLI进程检查
- 来源：team-lead T12-06完整任务书，冻结契约§16。
- 完成：新增4正例组64assert及32负例，原130与99清单条目保持；正式166/166、独立进程91/91通过（含一次全量runner）。
- 产出：tests/t12_cli_check.py、tests/lfz/test_t12_*.lfz、tests/fixtures/t12_*.lfz、cases.json、REPORT/coverage与docs/reports/T12-blackbox.md及原始证据。
- 决策：按契约编写，不改变语义；作者insert误用和Windows NUL参数问题已透明记录。
- 下一步：verifier独立验收。
- 阻塞：无。未Git、不改实现、不修改冻结v2。

## [2026-10-27 19:56] T14 check黑盒准备及实现前红测
- 来源：team-lead连续自动推进任务；三spec §17冻结，禁止改旧测试/实现。
- 产出：tests/t14_cli_check.py、T14-blackbox.md、red和公开run语法oracle JSON；Python AST PASS。
- 证据：旧9cda烟雾0/1、脚本exit1，旧进程exit2说明命令尚缺失；不是旧产品回归。公开run输出订正作者行尾位置预期，未改产品。
- 下一步：等待最终candidate hash轻量唤醒实跑；当前收工释放slot，不编译、不Git、不改dist。

## [2026-10-29 10:46] T14最终117进程验收完成
- 来源：team-lead指定83f56a19…/774656B候选，不编译不Git。
- 首次116/117，作者误把源码非法UTF8预期IOError，既有规范SyntaxError；保留首次结果，只纠正新脚本oracle及实际date字段后新路径重跑117/117 exit0。
- 产出：T14黑盒最终JSON/报告、REPORT与coverage追加、仅新脚本原字节属性，自身记录。
- 旧LFZ/Rust/manifest不改；官方166不与117叠加。无阻塞，交独立验收。

## [2026-10-29] T15黑盒准备矩阵
- 已按宪法启动，读状态/看板/自己记忆与现规范及NEXT-ITERATIONS。
- 完成T15-blackbox.md十类验收矩阵；尚未写正式用例，尚未实跑或编译。接口待三spec §18冻结。
- 下一步：收到冻结消息后实施新增用例并以指定candidate hash运行，旧测试与历史证据不改。

## [2026-10-29] T15正式用例与旧版红测
- 冻结§18后新增4正例/8负例，原131manifest条目值前缀保留，仅追加8；公开进程脚本AST通过。
- 旧83f执行results文件NameError/exit2为缺新增内置红测；4正例check语法预检通过，未声称新语义通过。原始JSON保全。
- 预计官方178项待最终candidate实际验证；未编译、不改旧测试/Git。

## [2026-10-29] T15最终黑盒实跑
- 指定1a5a3d1c650440929bb599961763573def8b56d33811a8f266688246ac63dd6c/782848B，官方178/178、公开13/13全部PASS。
- 首次较宽位置见证13/13后增强精确line/col/完整trace新输出再13/13，证据全部保留；旧83f缺attempt红测保留。
- REPORT/coverage追加，原131清单值前缀及旧LFZ/Rust未改，无产品修复/编译/Git。

## [2026-10-30] T16-B公开进程验收
- 新脚本38/38首次完整通过，锁8ea375dc…/859136B；旧65a29模块check缺失红测0/1保留。
- 三来源/图/真实来源/非执行哨兵/旧export/run先拒绝/bytes/depth边界实证；REPORT/coverage仅追加，旧用例/manifest不改，官方178不叠加。
- 未编译/改产品/Git，源码对照tooling冻结指纹通过，R304OPEN。

## [2026-10-30 08:00] T16-C公开进程准备
- 来源：team-lead启动任务；读取全局/看板/自己的记忆与runtime/tooling状态，§21及C设计/库报告。
- 完成：新增t16c_cli_run.py，29个有界独立进程用例；AST PASS，prepare-only exit0/cases_total29/executed:false。fixtures仅Temp/T16-C-test。
- 产出：tests/t16c_cli_run.py、docs/reports/T16-C-blackbox.md、Temp/T16-C-test/prepared.json。
- 下一步：等最终C CLI SHA后实跑；不使用B成绩称C绿。
- 阻塞：最终C CLI尚待tooling唯一编译；未编译、不改旧tests/产品/spec/dist/Git。

## [2026-10-30 08:10] T16-C最终公开29验收
- 来源：team-lead最终GO，cdedc9b9/902656B，tooling已停编译。
- 完成：核SHA，按明确许可普通文件权限运行t16c_cli_run.py完整29，首轮29/29 PASS/exit0；binary逐进程核对，验后source hashes匹配tooling最终manifest。
- 产出：docs/reports/T16-C-blackbox-evidence/final-first.json、manifest.json、-text属性及T16-C-blackbox.md更新。
- 边界：未编译/改产品/旧测试/Git；官方178单列，R304OPEN；无性能结论。
- 下一步：独立verifier继续实际复验，无本角色阻塞。

## [2026-10-30 12:55] T17公开准备与C缺功能红
- 来源：team-lead账户限制后恢复任务，读§22/T17-design与启动协议。
- 完成：新公开脚本91例准备，AST PASS，prepare-only exit0/executed:false；C固定cdedc9红0/1/exit1保留。
- 产出：tests/t17_cli_limits.py、docs/reports/T17-blackbox.md及专属evidence/manifest。
- 下一步：待最终T17 SHA后运行；无编译/产品/旧测试/Git操作。R304OPEN。

## [2026-10-30 13:25] T17等号准备补钉
- 来源：team-lead轻量启动，读自己STATUS与§22最新补充。
- 完成：未验新矩阵91→121，等号family精确消息/空值任意值/help version/CODE argv/非family边界；AST PASS，prepare-only121/executed:false/exit0。
- 产出：脚本、报告、prepared-v3-equals和独立manifest-v3；旧88/91计划及C红不改。
- 下一步：等最终T17 hash实跑；未编译/产品/旧测试/Git操作。

## [2026-10-30 13:37] T17最终公开首跑及oracle修正
- 来源：team-lead最终1946ab9c GO，轻量启动。
- 完成：default105/121、同产物许可110/121，5图canonicalize环境失败消失。7新oracle误差（双负号源码合法，空for无每轮节点）保原修正；新增有body for后122，许可118/122。
- 产出：所有原始结果/script-first/manifest-run，验后source哈希匹配tooling冻结；报告与自身记忆。
- 待裁决：4裸help/version+两flags按文件IOError而非非执行usage，已报root；未删改失败或冒称全绿。
- 边界：未编译/改产品/旧tests/Git，R304OPEN。

## [2026-10-30 13:46] T17架构裁定后最终134通过
- 来源：team-lead批准按§22明确help/version真实拼写修新oracle。
- 完成：保4裸路径IOError，补合法短长选项拒限额、同名真实文件run的steps/deadline；同1946ab9c/943104B完整许可134/134 PASS/exit0。
- 产出：final-adjudicated-permitted.json、manifest-final及报告；验后source逐项匹配tooling最终manifest。早期失败/原脚本不覆盖。
- 下一步：独立及各owner实际验收；未编译/改产品/旧tests/Git，R304OPEN。

## [2026-10-30 17:53] T18-A公开准备
- 来源：team-lead启动，读全局/看板/自身与tooling状态、§23/T18-A-design。
- 完成：新脚本45例，AST PASS/prepare-only exit0/executed:false；冻结T17缺flag红0/1原始保全。Rust fixture契约读tooling Temp源，不用系统shelloracle。
- 产出：t18a_cli_process.py、T18-A-blackbox.md与专属evidence；所有Temp项目内。
- 限制：实际外watchdog回收需普通OS进程权限；原JSON解析失败误触cleanup已修并留日志，未运行任何T18 fixture场景。Job等注入归tooling白盒，R304OPEN。
- 下一步：等最终产品+fixture hash许可实跑。本轮交付后停止，无HTTP后续。

## [2026-10-30 18:53] T18-A最终公开45通过
- 来源：root冻结4093714b/984064B及fixture51b83f05，先独占复制再许可实跑。
- 完成：watchdog权限预检PASS；首harness NUL argv被CreateProcess拒绝保全，修文件源码传literal NUL；首个完整可完成运行45/45 PASS/exit0。正常后代PID44416返回后无存活匹配。
- 产出：报告、first-complete-permitted.json、manifest-final及所有首错/旧脚本/身份/预检记录，源码验后匹配tooling close manifest。
- 边界：不编译/改产品旧tests/Git；R304OPEN，只本轮T18-A交付后停止。

## [2026-10-31] T18-B只读规划
- 来源：root启动只读准备，随后确认§24正式冻结并要求报告收工腾slot。
- 完成：读启动/NEXT/§23/reviews/§24冻结契约；编写专属loopback公开验收计划，明确实际API头文本计数、取消/诊断白盒分界、TLS未验可信成功。
- 产出：docs/reports/T18-B-blackbox-plan.md；未新脚本/编译/产品/旧测试/Git/网络请求。
- 下一步：等root唤醒及tooling fixture与真实头计数见证；仅本轮HTTP交付后收口，不T19。

## [2026-10-31] T18-B新公开脚本准备47
- 来源：root按§24 GO测试脚本，产品仍实施中，无最终hash。
- 完成：stdlib raw socket本地fixture、计数、慢头慢体滴流、POST重复头/UTF8/权限strictCLI等47准备；AST PASS、prepare-only exit0/executed:false。无listener或LFZ新功能实跑。
- 产出：tests/t18b_cli_http.py、专属报告/证据。旧缺flag红仅引用tooling，不伪称自己运行。exactN独立API头文本见证注入口pending。
- 下一步：最终hash后补足范围/许可实跑；不编译/产品/旧测试/Git，不T19。

## [2026-10-31] T18-B最终公开49通过
- 来源：root GO最终18d328d9/1029120B及真实API头见证。
- 完成：核产品/见证SHA，绑定同wire补route/body元数据；许可首次完整49/49 PASS/exit0/server_errors空，finally worker回收，无重复运行/产品修复/改oracle。
- 产出：final-first-permitted.json、原/bound witness、manifest-final及报告；验后source匹配tooling冻结，TLS作者证据仅引用归属。
- 边界：无编译/产品/旧测试/Git/公网/信任修改，R304OPEN，仅本轮HTTP收口不T19。

## [2026-11-03] T19公开规划收工
- 来源：root启动只读规划，随后确认§25/T19-contract9931B正式冻结，可收工腾slot。
- 完成：完整读启动/NEXT/proposal/reviews/冻结契约，专属小fixture矩阵及Windows真实排他重开前后控制方案。
- 产出：docs/reports/T19-blackbox-plan.md；无新脚本/实跑/编译/产品旧测试/Git修改。
- 边界：终止路径同进程关闭需库host/Drop spy，不能以进程退出或rename删除冒证据；规模与原R304另列。仅T19交付后收口不T20。

## [2026-11-03] T19公开47准备与旧版真实红
- 来源：root GO按§25落新脚本，当前无最终T19产物。
- 完成：新脚本47与小fixture，AST PASS/prepare-only exit0/executed:false；旧T18B18d328缺forEachLine真实0/1，LFZ NameError，未网络/产品编译。
- 产出：tests/t19_cli_lines.py、专属T19-blackbox报告/证据/manifest。6关闭case用同PID前后exclusive probe，不以退出/rename删除当证据。
- 下一步：等最终hash许可实跑，终止关闭及规模/perf另列；不T20/automation，R304OPEN。

## [2026-11-04] T19公开最终47通过
- 来源：root轻量GO最终5d2219f8/1041920B，作者684已停编译。
- 完成：首脚本未变，许可完整47/47 PASS/exit0；6关闭case均活PID负控32、返回后exclusive成功且PID仍alive。源码验后匹配tooling manifest。
- 产出：final-first-permitted、manifest-final、script-first、CIM清理查询0活进程及报告。
- 收工：所有47 communicate无异常，未开server；无自己LFZ活进程，不重跑以协调perf。无产品/旧tests/编译/Git/网络；R304OPEN，仅T19不T20。

## [2026-11-04] T20公开REPL36准备
- 来源：root启动完整§26/T20-contract并GO新公开脚本，当前无最终产品hash。
- 完成：新脚本36例、AST PASS/prepare-only exit0/executed:false；冻结T19 5d2219真实缺repl红0/1，未跑活动T20。
- 产出：tests/t20_cli_repl.py、T20-blackbox.md及专属evidence/计划/red/manifest。
- 边界：TTY/host安全限额与poison另列不虚计36；无产品旧测试/编译/Git/网络。最终hash后实跑，R304OPEN，本轮收口不automation。

## [2026-11-11] T20公开最终37通过
- 来源：team-lead 确认两项新 oracle 修正和普通多行块注释补例。
- 完成：同 a545d0c2…/1100800B 默认环境 37/37 PASS，exit0；首34/36与原脚本保全。
- 产出：T20-blackbox 报告及 final-corrected-default/manifest-final，验后39个源指纹匹配冻结清单。
- 下一步：交 team-lead 汇总；R304 OPEN。

## [2026-11-13] T21 公开格式化测试准备
- 来源：team-lead 轻量任务，依据冻结 §27 与 T21-contract。
- 完成：27 例准备、AST PASS、prepare-only exit0。旧版 a545d0c2 缺 fmt 红测 0/1，旧 parser 合法夹具 13/13。
- 产出：新公开脚本、T21-blackbox 报告及证据目录。
- 下一步：等最终 SHA 后实跑。R304 OPEN。

## [2026-11-13] T21 公开格式化验收收口
- 来源：team-lead 已在最终候选执行原脚本 27/27，要求核对与封存原始结果。
- 完成：核候选/脚本/T20 基线与 41 个来源指纹，原件 SHA 31542d67…按字节保存。四个旧入口精确对照及位置检查通过。
- 产出：public-final.json、manifest-final.json、报告及工作状态。
- 下一步：交 team-lead 汇总。R304 OPEN。

## [2026-11-18] T27 findIndex 公开夹具
- 来源：team-lead 批准冻结 §28 后补公开黑盒。
- 完成：三公开自动发现用例和一项预算专用夹具。旧 dist 静态检查 4/4。首语法检查发现 class 为关键字，改用下标访问。旧 dist 主用例实际 NameError、exit2。
- 产出：tests/lfz/test_find_index*.lfz、tests/fixtures/t27_find_index_budget.lfz、Temp/T27-public/baseline-red.json。
- 下一步：冻结候选提供后复验。R304 OPEN。

## [2026-11-20] T28 push 重绑定公开见证
- 来源：team-lead 轻量任务，仅新增一个生产组合场景和本人记录。
- 完成：test_push_rebinding.lfz 14 个断言。冻结 Temp/T27/candidate.exe SHA4816058d402a5d25c0455a0f9c5329febb0dd60629fc27d18654213a947ac636，执行 `run --json tests/lfz/test_push_rebinding.lfz` 得 {"ok":true}，退出0。运行后核原候选 SHA 一致。
- Oracle：64条追加后首16条页保持原容器；captured callback按序生成记录；push首参发布[10]并将目标改为[20]，最终[20,[10]]，修改发布旧数组后嵌套值同步为11；局部push返回[9,[1,2]]且只调用一次。
- 产出：用例 SHA1e1ff505645875c3a8ddc4f0827811630c4ff28c9e9d9989b0622a8db8d02359，标准发现无需manifest接入。
- 下一步：交team-lead跑T28新产物，当前绿色仅属于旧T27候选。未Cargo/Git。

## [2026-12-03 22:18] T30 55 项新黑盒实跑
- 来源: 子任务书（team-lead）要求正式运行暂存 55 项 T30 黑盒并保留逐例证据
- 完成: 固定候选 01 前后 SHA 复核；首次 as-is 实跑 51/55（exit1），4 个失败逐条归因为测试夹具/runner 缺陷（2 个 `.class` 保留字误用、2 个 limit_n1 夹具字段与固定 oracle 不一致），0 产品失败；仅修正夹具、oracle 未改，复跑 55/55（exit0）；16MiB 恰 N/N+1 与 `--timeout-ms 0` 均实际执行
- 产出: `docs/reports/T30-blackbox-results.md`；`Temp/T30-blackbox/{candidate-pre-run,candidate-post-run,fixture-fixes,summary}.json` 与 `case-summary.md`；`Temp/T30-blackbox/run-01-as-is/`、`run-02-fixture-fixed/` 原始逐例 stdout/stderr/json/input/hash；`tests/t30_csv_cli.py` 仅修 limit_n1 夹具
- 决策: 首次失败保留不删；不改 oracle 求绿；未迁入 tests 默认发现，未改旧 cases.json/REPORT/矩阵；资源同宿主证据不由 CLI 冒充
- 下一步: 等 team-lead 复核后授权迁入与全量重跑
- 阻塞: `share_mode(0)`/Drop spy/内部 poll/取消时序仍归 Rust 与独立 verifier

## [2026-12-03 22:29] T30 55 项黑盒迁入默认一键集合
- 来源: 子任务书（team-lead）要求按 runner 契约迁移、补字段3判别与 span、保留扩展 runner
- 完成: 默认 `lfz test` 182→**229/229 PASS、exit 0**（新 47 = 29 自动 `.lfz` + 18 `cases.json`）；扩展 `tests/t30_csv_cli.py` 路径更新至 `tests/fixtures/t30/ext` 并增至 **56/56 PASS、exit 0、候选 SHA 前后一致**；保留字段1 N+1，新增字段3（field 3/offset 16777237）；CSV 数据错误脚本侧 span 由默认 attempt 用例与扩展 `script_pos` 断言
- 产出: `tests/csv/`、`tests/fixtures/t30/{data,record,csv_neg,ext}/`、`tests/cases.json`（+18，旧139不动）、`tests/t30_csv_cli.py`、`docs/reports/T30-blackbox-migration.md`、计划/结果注记、`Temp/T30-migration/` 全套证据
- 决策: cases.json 无 line/col/message/span，精确位置不进清单；argv 脚本放 fixtures 由扩展 runner 跑；旧审计/旧原始证据/旧182 不动；本任务不改 src
- 下一步: 交 team-lead/verifier 独立复跑 229+56
- 阻塞: 同宿主资源/内部 poll/取消时序仍归 Rust 与 verifier；无产品缺陷
