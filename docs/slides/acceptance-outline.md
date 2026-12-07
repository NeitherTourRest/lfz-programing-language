# LFZ 课程验收展示大纲（10 分钟版）

> 目标：按 `task-info.md` 的 **5 个评分项 + 8 项提交物**展示「实现了什么」，把时间花在**现场可验证**的基础要求、V2 亮点、测试与应用上；少讲流程，多跑命令。
> 时长：**8.5–9.5 分钟**（留 0.5–1 分钟余量）；PPT **13 页**；现场演示 4 组，穿插在对应页。
> 发布物：`dist\lfz.exe`（V2.0.1，1,485,824 B，SHA `E53AB450…49D2`，`lfz 2.0.1`）。

## 0. 10 分钟时间轴（PPT 13 页）

| 时间 | 内容 | 对应页 | 现场动作 |
|---|---|---|---|
| 0:00–0:40 | 封面 + 验收地图：5 评分项 / 8 提交物 / 今天跑 4 组 | P1–P2 | 无 |
| 0:40–1:40 | LFZ 是什么：`#42` + 最小代码；解释器 5 项基本功能 | P3–P4 | 无 |
| 1:40–2:20 | V2 亮点 1：`; … ;` 调试范围（行车记录仪/A1） | P5 | **跑 `debug_scope_story`** |
| 2:20–3:10 | V2 亮点 2+3：enum/switch 状态机 + 命名实参 | P6 | **跑 `state_machine`** |
| 3:10–3:40 | 语言长处 + 架构一行 | P7 | 无 |
| 3:40–4:40 | 测试：一条命令 248/248；构成/旧 229 | P8 | **跑 `lfz test --json`** |
| 4:40–5:40 | 性能：6 对、启动 4.47×、R304 OPEN（重建基线 18/19） | P9 | 无 |
| 5:40–6:30 | 指南人+AI：spec/guide/SKILL；69 + 7/24 示例 | P10 | 无 |
| 6:30–7:30 | Agent 应用：sortviz 370 行、16/16、150 次；GUI 截图 | P11 | **跑 `sortviz --small`** |
| 7:30–8:30 | 8 项提交物 × 5 评分项 + Git/tag/dist + 诚实边界 | P12 | 无 |
| 8:30–9:00 | 结尾 + 欢迎提问 | P13 | 无 |
| 9:00–9:30 | 缓冲 / 追问 | — | — |

**合计 9:00，留 0.5–1 分钟余量。** 超时优先砍 P7/P10 细节，不砍 P5/P6/P8/P11 的现场命令。

## 1. 现场命令（4 组，优先实际跑）

在项目根目录；`dist\lfz.exe` 与 PATH 上的 `lfz` 等义。

```powershell
# 0) 版本（10 秒）
dist\lfz.exe --version
# 期望：lfz 2.0.1

# 1) V2 调试范围（P5，20 秒）
dist\lfz.exe run examples\demos\debug_scope_story.lfz
# 期望：earlyReturn(1) = early
#       debug_scope_story.lfz.(fn sumTo).total: 15
#       debug_scope_story.lfz.(top).count: 2

# 2) enum/switch/命名实参/attempt（P6，20 秒）
dist\lfz.exe run examples\demos\state_machine.lfz
# 期望：after pay: paid, total=99.5
#       state_machine.lfz.(top).auditState: paid

# 3) 黑盒一键（P8，60–90 秒）
$r = & dist\lfz.exe test --json 2>$null | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"
# 期望：total=248 passed=248 failed=0 errored=0

# 4) 应用快速参数（P11，30–60 秒）
dist\lfz.exe run app\sortviz.lfz -- --small 4 --big 30 --seed 7 --no-frames
# 期望：5 种算法全部通过正确性校验；150 次自测失败 0 次

# 可选：GUI（无显示则只用截图）
python app\gui\lfz_studio.py
# 选井字棋，输入 1/4/2/5/3 → X 获胜！
```

## 2. 若被压到 5 分钟（极限压缩版）

| 时间 | 内容 | 动作 |
|---|---|---|
| 0:00–0:20 | 验收地图一句话 | 5 评分项 / 8 提交物；今天跑 3 条 |
| 0:20–1:00 | `debug_scope_story` | 看日志 + A1 透明 |
| 1:00–2:30 | `lfz test --json` | 248/248 |
| 2:30–3:30 | `sortviz --small` | 5 算法 + 150 次 0 失败 |
| 3:30–4:20 | P12 交付物 + 边界 | 8 项/5 项；R304 OPEN |
| 4:20–5:00 | 结尾 | GitHub + Q&A |

> 5 分钟版其余页不逐页讲，只停留在 P12/P13；**不砍测试和 sortviz**。

## 3. 失败回退（F0–F9 精简）

- **F0 dist 缺失/SHA 不符**：换 U 盘 `dist\lfz.exe`；仍不行切预录。
- **F1 `--version` 失败**：换备份 dist；仍失败切封面预录。
- **F2 测试非全绿**：记录 FAIL/ERROR 用例名，切 `tests/evidence/2026-12-07-runner-fix/` 预录；不重跑碰运气。
- **F3 debug_scope_story 失败**：先 `--help` 确认 V2；仍失败切 P5 预录。
- **F4 state_machine 失败**：切 P6 预录；不改 demo。
- **F5 sortviz 太慢/终端窄**：用 `--small 4 --big 30 --no-frames`；仍慢切 `app/golden/v2/default.stdout`。
- **F6 GUI 打不开/Tkinter 缺失**：展示 `app/gui/screenshot.png`，改跑 CLI demo。
- **F7 中文乱码**：`chcp 65001` 或编辑器打开；不是 LFZ 算错。
- **F8 终端卡死**：`Ctrl+C`，切预录，继续。
- **F9 被问 V2 性能**：R304 OPEN（重建基线 18/19；历史两窗 16/19）；841 为 2026-12-07 重建 + verifier 独立复跑；不宣称 19/19 或全面提速。

## 4. 评分项对照（答辩可念）

| 评分项 | 展示什么 | 关键数字 | PPT |
|---|---|---|---|
| 解释器实现（20） | 26 `.rs`、79 builtins、13 错误类；CLI/REPL/check；V2 四项 | 841（2026-12-07 重建 + verifier 复跑）、248、旧 229 零回归 | P4–P7 |
| 自动测试（20） | 47 lfz + 29 csv + 172 cases + 3 attach；一条命令 | 248/248；旧 229 零回归 | P8 |
| 性能（10） | 6 对 LFZ vs Python；启动/总耗时/纯计算三层 | 18/18 一致；启动 4.47×；总耗时 14/18 更快；4 个重计算更慢；R304 OPEN（重建基线 18/19） | P9 |
| 语法 + 指南（20） | spec 5 文件；guide 17 篇；AI SKILL | 69 人类示例；7 AI 示例 + 24 负例 | P10 |
| Agent 应用（30） | sortviz 370 行 + DEV_RECORD 567 行；订单 15/15 | 16/16；150 次 0 失败；≥200 行 | P11 |

## 5. 交付物位置（被问时）

- 语法：`docs/spec/`（5 文件）
- 解释器：`src/`（26 个 `.rs`）
- 黑盒：`tests/lfz`、`tests/csv`、`tests/cases.json`
- 性能：`benchmarks/`、`docs/reports/V2-python-comparison-fresh.md`、`R304-window-20261206.md`、`V2-performance-final.md`
- 指南/AI：`docs/guide/`、`.opencode/skills/lfz-programming/`
- 应用：`app/sortviz.lfz`、`app/DEV_RECORD.md`、`app/gui/`
- Git：tag `v2.0.1`、分支 `v2-language-identity`、GitHub 已推送（dist SHA `E53AB450…`）
- PPT：`docs/slides/LFZ-defense.pptx`

## 6. 一句话收口

> LFZ 是可观察的脚本语言：基础 5 项功能齐全，V2 加了调试范围/enum-switch/命名实参；248 黑盒一条命令全绿，sortviz 370 行真实应用；性能启动快、纯计算仍慢，R304 OPEN，我们如实说。
