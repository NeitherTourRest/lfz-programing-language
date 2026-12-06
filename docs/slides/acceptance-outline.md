# LFZ 课程验收展示大纲（15 分钟版）

> 目标：按 `task-info.md` 的 **5 个评分项 + 8 项提交物**展示“实现了什么”，把时间花在**现场可验证**的解释器、测试、应用与 V2 亮点上；少讲团队流程，多跑命令。
> 建议时长 15 分钟（可压到 12，扩到 18）；PPT 约 18 页，现场演示 5–7 分钟。

## 0. 时间轴

| 时间 | 内容 | 对应 PPT |
|---|---|---|
| 0:00–1:30 | 开场 + 验收地图：task-info 五项、八项交付物、今天现场看什么 | 1–2 |
| 1:30–3:30 | 基础解释器：类型/数组/struct/IO/分支循环/函数；`#42`、表达式导向、`|>`、无魔法 | 3–4 |
| 3:30–6:00 | V2 亮点：`; … ;` 调试范围 → 现场跑；enum/switch 状态机 → 现场跑；命名实参 | 5–8 |
| 6:00–8:00 | 黑盒测试：一条命令 248/248；构成、旧 229、T30 CSV 56；现场跑 | 10 |
| 8:00–9:30 | 性能：6 对 LFZ vs Python；启动 4.54×、总耗时 14/18；R304 OPEN 口径 | 11 |
| 9:30–10:30 | 人/AI 指南：spec/guide/skill；`check`/限额/结构化错误；69 + 7/24 示例 | 12 |
| 10:30–12:30 | Agent 应用：sortviz 370 行 / 150 次排序；6 个 demo + GUI Studio | 13–14 |
| 12:30–14:00 | 8 项交付物/Git/tag；现场演示收尾 | 15–17 |
| 14:00–15:00 | 诚实边界 + Q&A | 17–18 |

## 1. 开场话术（30 秒）

> “LFZ 是一个动态类型、表达式导向的解释型脚本语言，用 Rust 实现。今天按 task-info 的五项要求展示：解释器、自动测试、性能对比、人/AI 指南、Agent 应用；同时现场跑 V2 的四个亮点和几个 demo。所有数字都能在本机用 `lfz` 命令复现，性能/Agent 的局限我们也会如实说明。”

## 2. 现场演示命令（优先实际跑）

在项目根目录：

```powershell
# 0) 确认版本
lfz --version
# 期望：lfz 2.0.0；若 PATH 未更新，改用 .\dist\lfz.exe

# 1) 基础解释器 / 应用
lfz run examples\hello.lfz
# 现场用快速参数，仍展示 5 算法 + 统计 + 150 次自检
lfz run app\sortviz.lfz -- --small 4 --big 30 --seed 7 --no-frames

# 2) V2 调试范围（重点）
lfz run examples\demos\debug_scope_story.lfz
# 期望日志：debug_scope_story.lfz.(fn sumTo).total: 15
#          debug_scope_story.lfz.(top).count: 2
# 说明：A1 透明；return 穿出范围不打印；只记录数据写入

# 3) enum/switch + 命名实参 + attempt
lfz run examples\demos\state_machine.lfz
# 期望：paid → shipped；非法迁移被 attempt 捕获；auditState 日志

# 4) 小游戏（现场输入）
@('1','4','2','5','3') | lfz run examples\demos\tic_tac_toe.lfz
# 期望：X 获胜！

# 5) 黑盒测试（一条命令）
lfz test --json
# 期望：248/248，failed=0，errored=0

# 6) 数据管道 / CSV
lfz run examples\demos\pipeline_report.lfz
lfz run examples\demos\csv_report.lfz
# 期望：total=530；byRegion={"East":230,"North":180,"South":120}

# 7) GUI（可选，30 秒）
python app\gui\lfz_studio.py
# 选择“井字棋”→运行；或直接展示 app\gui\screenshot.png
```

## 3. 每个亮点的“一句话解释”

| 亮点 | 一句话 | 现场证据 |
|---|---|---|
| `; … ;` 调试范围 | 不是全量快照，而是“一段代码的写入日志”；A1 透明，不创建作用域 | `debug_scope_story.lfz` 日志 + 加/删 `;` 结果不变 |
| enum/switch | string-backed 状态；switch 是表达式、无贯穿、default 最后、无匹配 ValueError | `state_machine.lfz` |
| 命名实参 | 调用点自解释；仅用户函数/lambda/方法，内置拒绝 | `state_machine.lfz` / 代码页 |
| 管道/表达式 | `\|>` + 高阶函数，数据流可读 | `pipeline_report.lfz` |
| 无魔法/错误 | 条件必须 bool；无隐式转换；结构化错误/`attempt`/`check`/限额 | `lfz check`、错误页/代码 |
| Agent 应用 | 370 行 LFZ 应用，150 次排序 0 失败 | `sortviz.lfz` + `DEV_RECORD.md` |
| GUI/趣味 demo | Tkinter 宿主，业务逻辑仍由 LFZ 执行 | `app/gui/lfz_studio.py` + 截图 |

## 4. 失败回退

- `lfz` 不是 2.0.0：改用 `.\dist\lfz.exe`；先 `.\dist\lfz.exe --version`。
- `sortviz` 太慢/终端太窄：改用 `--small 4 --big 30 --no-frames`（见 `app/README.md`），或展示 `app/golden/v2/default.stdout` 前几行。
- GUI 打不开/Tkinter 缺失：展示 `app/gui/screenshot.png`，并跑终端 demo。
- `lfz test` 现场异常：展示 `tests/evidence/2026-12-04-v2/candidate-02/` 的两次 JSON，再重跑一次；不要伪造。
- 网络/GitHub 不可用：用本地 `git log --oneline`、`git tag -n`、`git show v2.0.0`；说明远端曾推送。

## 5. 评分项对照（答辩时可直接念）

| 评分项 | 我们展示什么 | 关键数字 |
|---|---|---|
| 解释器实现（20） | 26 个 `.rs`、79 builtins、13 错误类；CLI/REPL/check；V2 四项 | Rust 825（verifier 历史独立重跑；本次环境无 Rust 未复跑）、黑盒 248、旧 229 零回归 |
| 自动测试（20） | `tests/lfz` 47 + `tests/csv` 29 + `cases.json` 172 + 3 attach；一条命令 | 248/248；T30 CSV 56/56 |
| 性能（10） | 6 对 LFZ vs Python；启动/总耗时/重计算如实对比 | 启动 4.54×；总耗时 14/18 更快；4 个重计算更慢；R304 OPEN（两窗 16/19） |
| 语法+指南（20） | `docs/spec` 5 文件；`docs/guide` 17 篇；AI skill | 69 人类示例、AI 7 示例 + 24 负例 |
| Agent 应用（30） | `app/sortviz.lfz` 370 行 + `DEV_RECORD.md` 567 行；t30_orders 15/15 | 16/16、150 次排序 0 失败；≥200 行 |

## 6. 可能被问的问题（简短答法）

- **为什么用 `;` 不用 `;;`？** `;;` 是可见变量全量快照；`; … ;` 是范围内写入日志，A1 不创建作用域，加/删不改变结果。
- **A1 怎么证明？** `debug_scope_story.lfz`：加/删 `;` 非日志输出一致；只有数据写入日志。
- **enum 为什么 string-backed？** 与 JSON/CSV/字符串互操作直接；成员是普通 string；不支持迭代/整表 JSON。
- **switch 为什么不贯穿？** 表达式语义、首匹配、无 break；无匹配且无 default → ValueError。
- **命名实参为什么只支持用户函数？** 内置签名稳定/向后兼容；用户函数/方法/lambda 受益最大；管道默认注入最后形参，`_` 可指定位置。
- **248 怎么构成？** 47 lfz + 29 csv + 172 cases + 3 attach（attach 不计数）；一条 `lfz test`。
- **825 能复跑吗？** 2026-12-04 verifier 独立重跑 825；当前审计环境没有 cargo/rustc，未再复跑；源码/Cargo 2.0.0/dist 保留，可按 README 安装 Rust 重建。
- **R304 为什么 OPEN？** 两窗 16/19，绝对门槛未达但无稳定 FAIL；重点回归已修；不宣称 19/19 或全面提速。
- **Agent 应用真的 ≥200 行？** `app/sortviz.lfz` 370 行，16/16、150 次排序 0 失败；`DEV_RECORD.md` 567 行。
- **GUI 是 LFZ 写的吗？** LFZ 是终端语言无原生 GUI；Tkinter 做宿主，6 个 demo 的业务逻辑仍由 `dist\lfz.exe` 执行。
- **团队怎么协作？** 14 个角色、spec-first、单一写者、独立 verifier；一句话带过，不展开流程。

## 7. 交付物位置（被问到时）

- 语法：`docs/spec/`
- 解释器：`src/`
- 黑盒：`tests/lfz`、`tests/csv`、`tests/cases.json`
- 性能：`benchmarks/` + `docs/reports/V2-python-comparison.md`、`V2-performance-final.md`
- 指南/AI：`docs/guide/`、`.opencode/skills/lfz-programming/`
- 应用：`app/sortviz.lfz`、`app/DEV_RECORD.md`、`app/gui/`
- Git：`v2.0.0` tag、`v2-language-identity` 分支、GitHub 已推送
- PPT：`docs/slides/LFZ-defense.pptx`
