# LFZ 趣味 Demo

这些 demo 用同一份 `dist/lfz.exe`（V2.0.0）运行，覆盖 V2 的调试范围、enum/switch、命名实参，以及 LFZ 的管道、数组/struct、闭包、JSON、CSV 和错误恢复。

> 想要窗口界面：运行 `python app\gui\lfz_studio.py`（Tkinter 宿主；每个 demo 仍由 LFZ 执行，截图见 `app/gui/screenshot.png`）。

## 运行

```powershell
# 猜数字（固定 seed，输入猜数；示例输入：50、75、88）
dist\lfz.exe run examples\demos\guess_number.lfz

# 井字棋（双人；示例输入：1、4、2、5、3，X 获胜）
dist\lfz.exe run examples\demos\tic_tac_toe.lfz

# 订单状态机（enum/switch/命名实参/attempt/调试范围）
dist\lfz.exe run examples\demos\state_machine.lfz

# 数据管道（struct/数组/|>/filter/map/sortBy/reduce/JSON）
dist\lfz.exe run examples\demos\pipeline_report.lfz

# CSV 小报表（csvRead + 分组聚合 + JSON）
# 可从项目根运行；也可直接在本目录运行：lfz run csv_report.lfz
dist\lfz.exe run examples\demos\csv_report.lfz

# 调试范围故事（A1 透明、return 穿过不打印、只记数据写入）
dist\lfz.exe run examples\demos\debug_scope_story.lfz
```

## 每个 demo 看什么

| 文件 | 类型 | 展示点 |
|---|---|---|
| `guess_number.lfz` | 小游戏 | `while`、`input`、`attempt` 捕获非法整数、`randInt/seed` |
| `tic_tac_toe.lfz` | 小游戏 | `enum`、`switch`、数组、函数、循环、输入校验 |
| `state_machine.lfz` | 语言长处 | enum/switch 状态机、命名实参、`attempt` 错误恢复、`; … ;` 日志 |
| `pipeline_report.lfz` | 语言长处 | `|>` 管道、filter/map/sortBy/reduce、struct 当字典、JSON 输出 |
| `csv_report.lfz` | 场景特化 | `csvRead`、字符串→int、分组聚合、确定性 JSON |
| `debug_scope_story.lfz` | 身份特性 | A1 透明、`return` 穿出范围不打印、只记录数据写入 |

> 猜数字的 secret 由 `seed(7)` 固定，示例输入 `50, 75, 88` 可复现获胜；井字棋示例输入 `1,4,2,5,3` 可复现 X 获胜。
>
> `csv_report.lfz` 会自动查找 `data/orders.csv` 与 `examples/demos/data/orders.csv`，所以从 `examples/demos` 或项目根运行都可以；也可以把 CSV 路径作为第一个 argv 传入。

## 已验证输出（2026-12-06，`dist/lfz.exe` 2.0.0）

- `guess_number`（输入 50/75/88）→ `猜中！答案是 88，用了 3 次。`
- `tic_tac_toe`（输入 1/4/2/5/3）→ `X 获胜！`
- `state_machine` → `after pay: paid, total=99.5` / `after ship: shipped` / `illegal move caught: ok=false, class=AssertionError` / `state_machine.lfz.(top).auditState: paid`
- `pipeline_report` → `total=530` / `byRegion={"East":230,"North":180,"South":120}`
- `csv_report` → `rows=6 total=530` / 同样的 `byRegion` JSON
- `debug_scope_story` → `earlyReturn(1) = early` / `debug_scope_story.lfz.(fn sumTo).total: 15` / `debug_scope_story.lfz.(top).count: 2`

六个 demo 在 `dist/lfz.exe` 上均 exit 0；日志行是 V2 调试范围的预期输出，不是错误。
