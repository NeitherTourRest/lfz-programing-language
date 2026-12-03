# T30 公开黑盒暂存计划（2026-12-03）

**状态：未执行 LFZ，未验收；仅 Python 静态结构自检。** `lfz test` 默认递归发现 `tests/**/*.lfz`，只排除 `fixtures/`（`docs/tooling/runner-contract.md` §2）；所以全部 21 个 `.lfz`（含模块依赖）暂放 `docs/validation/t30-blackbox/`，绝不进入现有默认 182 用例。旧 `tests/cases.json`、`tests/REPORT.md`、`tests/coverage-matrix.md` 未修改。实际执行须由 team-lead 后续 GO。

## 一命令与 oracle

静态：`python -B tests/t30_csv_cli.py --self-check` → `STATIC ONLY: 55 cases / 20 scripts; LFZ NOT RUN`，exit 0（模块依赖为第 21 文件）。只检查 ID 不重复、文件存在且 `#42`、数据配方引用合法；不产 CSV/不启解释器。

候选就绪后：`python -B tests/t30_csv_cli.py --binary Temp/T30/target/release/lfz.exe`。脚本仅使用 Python stdlib；显式绝对化 binary，不构建、不使用 PATH 上的旧 `lfz`。在项目根目录 CWD 启动候选，用 `run --json FILE [-- DATA...]` 校验单行 JSON/exit/错误类及消息、LFZ `assert` 与 `print(jsonStringify(...))` 的业务输出按 CLI 契约重定向至 stderr；必要的 `check --json`/`repl` 单独调用。UTF-8 严格解码；报告按用例 ID 给出期望、观测及失败详情，`Temp/T30-blackbox/report.json` 为执行**后**才产生，失败 exit 1。CSV raw bytes 仅执行时按需生成于 `Temp/T30-blackbox/`；N/N+1 流式生成单条约 16MiB，不入库；`--self-check` 不生成。

## ID → 冻结条款 → 判定

| ID/数量 | T30 契约 | oracle |
|---|---|---|
| `R141-four/atomic/capture/module`（4） | §1–2；R-141 | LFZ `assert` 四标签、单 RHS/失败不发布、顶层2/局部1、模块 export；精确成功标记 |
| `R141-source/missing/type/duplicate/tag/var`（6） | §1–2、§6 | exit2、类/消息关键字/源码 line+col；重复名字第2个位置，非法标签类型位 |
| `R141-check-only/repl-global`（2） | §1–2、§8 | check 不求值成功 JSON；同一 REPL 会话声明、旧全局函数动态得2 |
| `R142-read-*`（7） | §3–4；R-142 | csvRead 原字符串对象/标题序、单/双BOM、CRLF、引号换行/转义、仅标题空数组的确定性 JSON |
| `R142-{empty,blank_header,duplicate,width,bare_cr,bad_utf8,limit_n1}-{csv_read,csv_group}`（14） | §4、§6；R-142 | 两入口共同错误类/原因，已固定偏移组核 record/line/byte-column/field/offset；双入口消息+类一致 |
| `R142-limit-n`（1） | §4.1；R-142 | CSV 记录恰 16777216 字节成功，LFZ 对 region 字符数做 assert；N+1 首超限字节拒绝 |
| `R143-group-*`（9） | §3–4；R-143 | JSON 精确字节：BOM/CRLF/UTF8/8KiB键、无匹配/空输入/跳坏金额、上下 i64/零和 |
| `R143-equivalence/pipe/shadow`（3） | §3；R-143 | LFZ 显式 csvRead 求和与聚合相等、data-last 管道、直接同名遮蔽 |
| `R143-missing-column/bad_amount/max_plus/min_minus/intermediate-overflow`（5） | §3–4、§6 | 缺列/非法整数/两端外一格 ValueError；中间 checked overflow 可被 attempt 捕获 |
| `R143-config-missing/extra/wrong-type`（3） | §3、§6 | 不存在的路径前配置先验；缺/多字段 ValueError，非字符串 TypeError，LFZ attempt 形状 |
| `R144-attempt-timeout`（1） | §5–6；R-144 | `--timeout-ms 0` 全局 ExecutionLimitError exit2，不能输出吞错哨兵 |

**暂存共 55 个进程级案例 / 20 种 LFZ 执行脚本 + 1 个模块依赖文件。** 此数量不是新 `lfz test` 用例数；其中成功/错误/attempt 均为待跑 oracle，不记 PASS。8KiB 覆盖长字段+对象键；BOM、Unicode/CRLF/CSV 行列按原始字节。REPL prompt 只检查唯一输出标记和 exit，不逐字依赖提示文本。

## 后续门禁与已知边界

1. 候选实际实现、独立审阅与 team-lead GO 后先执行此 runner，保存候选 SHA、原始流、55 条结果；失败逐条提交缺陷，不修改旧测试求绿。待成功再由 team-lead 授权按 runner 契约迁入 `tests/fixtures/` + `tests/cases.json` 及默认发现正例，重新计数并全量 `& $binary test`，更新覆盖矩阵/报告；当前不可把 docs 暂存目录当自动发现。
2. 无同宿主 `share_mode(0)`/Drop spy/故障注入能力；退出后重开不足以证明释放。§5.1 对象内部 poll、取消优先 deadline、native 不扣 steps 与资源在 `attempt` 返回**之前**释放，须交 Rust 同宿主测试及独立 verifier，CLI 成绩不可替代。此处只覆盖 attempt 全局终止的外部可见部分。
3. 尚未做实现侧 LFZ `check` 或 run，也未生成性能样本；静态自检不验证解析、位置、候选兼容或 182 旧回归；所有实际结果待补。

## 迁移注记（2026-12-03）

已按 runner 契约迁入默认一键集合：默认发现 **229/229 PASS、0 FAIL、0 ERROR、exit 0**（旧 182 + 新 47 = 29 自动 `.lfz` + 18 条 `cases.json` 负例）；扩展 `tests/t30_csv_cli.py` 更新至 `tests/fixtures/t30/ext` 并新增字段 3 判别例，**56/56 PASS、exit 0、候选 SHA 前后一致**。审计建议的“后续字段溢出”（字段 3，offset 16777237）与字段 1 例同时保留；CSV 数据错误的脚本侧 span 由默认 `attempt` 用例和扩展 runner 的 `script_pos` 断言。`cases.json` 仍只支持错误类（无 line/col），精确位置不入清单。旧 139 条 JSON 未改、旧 182 全部保留、旧审计/原始证据未覆盖。详见 `docs/reports/T30-blackbox-migration.md`。
