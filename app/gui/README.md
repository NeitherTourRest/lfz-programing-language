# LFZ Studio — GUI Demo Runner

![LFZ Studio](screenshot.png)

`lfz_studio.py` 是一个小型 Tkinter GUI 宿主：窗口/列表/按钮负责交互，**每个 demo 仍由 LFZ 解释器执行**（`dist/lfz.exe`，找不到时回退到 PATH 的 `lfz`）。

> 边界说明：LFZ 本身是终端脚本语言，没有原生 GUI 库；本项目用 Python/Tkinter 做宿主，业务逻辑（游戏规则、数据管道、状态机、CSV 聚合、调试范围）全部在 `examples/demos/*.lfz` 里。

## 运行

```powershell
# 在项目根
python app\gui\lfz_studio.py

# 无界面自检：逐个 demo 运行并打印退出码
python app\gui\lfz_studio.py --self-test

# 只创建窗口 0.9 秒后退出（CI/冒烟用）
python app\gui\lfz_studio.py --smoke

# 自动跑井字棋并截图（README 用的截图）
python app\gui\lfz_studio.py --screenshot app\gui\screenshot.png
```

## 功能

- 左侧选择 6 个 demo：猜数字、井字棋、订单状态机、数据管道、CSV 报表、调试范围故事。
- 右侧显示说明；游戏 demo 的输入框预填示例输入（每行一条）。
- “运行 Demo”在后台线程调用 LFZ，输出区显示 stdout/stderr/退出码。
- 顶部显示 LFZ 版本；底部状态栏显示运行状态。

## 截图/演示建议

1. 打开后先选“井字棋”，输入框保持 `1 / 4 / 2 / 5 / 3`，点“运行 Demo”，应看到 `X 获胜！`。
2. 选“订单状态机”，展示 enum/switch/命名实参/`attempt`/`; … ;` 日志。
3. 选“数据管道报表”，展示 `|>`、filter/sortBy/reduce 和 JSON。
4. 选“CSV 小报表”，展示 `csvRead` 与分组聚合。

GUI 只是宿主；答辩时请强调 LFZ 的执行路径：`lfz run examples/demos/*.lfz`。
