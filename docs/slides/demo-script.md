# LFZ 答辩 · 现场演示脚本（18 页版）

> 交付物 8（系统介绍 PPT 配套）｜ 作者：ppt-presenter ｜ 最后更新：2026-12-06
> 适用：LFZ 课程验收。PPT 已压缩为 **18 页**，本脚本与页序一一对应；现场重点跑命令，不逐页念稿。
> 发布物：`dist\lfz.exe`（V2.0.0），1,488,384 B，SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`，`--version` = `lfz 2.0.0`。
> 事实源：`README.md`、`docs/reports/V2-final-verification.md`、`V2-python-comparison.md`、`V2-performance-final.md`、`examples/demos/README.md`、`app/gui/README.md`。

---

## 0. 使用说明与 18 页地图

- **总时长预算：8–10 分钟**（以实际验收时限为准）。超时优先砍 §4 的 P9–P12 讲解，保留 **P15 现场演示** 与 **P16 交付物对照**。
- **叙事线**：LFZ 是什么 → 解释器 5 项基本功能 → 三个 V2 亮点 → 语言长处/架构 → 测试/性能 → 指南/应用/demo → **现场演示** → 交付物与诚实边界。
- 全程在**仓库根目录**执行；所有命令使用 `dist\lfz.exe`，不依赖 `Temp` 下的候选副本。
- 终端编码提示：PowerShell 默认 GBK 控制台，中文输出可能显示乱码；优先用编辑器打开输出，或 `chcp 65001`；不要把输出接 `Select-Object`。

| 页 | 内容 | 讲解/演示 |
|---:|---|---|
| 1 | 封面：LFZ — 可观察的脚本语言 | 30s |
| 2 | 验收地图：5 评分项 + 8 提交物 | 40s |
| 3 | LFZ 是什么：`#42` + 最小代码 | 60s |
| 4 | 解释器：task-info 5 项基本功能 | 60s |
| 5 | 调试范围 `; … ;`（行车记录仪/A1） | 60s |
| 6 | enum + switch 状态机 | 45s |
| 7 | 命名实参与管道 | 30s |
| 8 | 语言长处：值/流/两副面孔/无魔法 | 30s |
| 9 | 架构：执行链 + 模块图 | 45s |
| 10 | 测试：一条命令 248/248 | 45s |
| 11 | 性能：启动 4.54×、纯计算仍慢、R304 OPEN | 60s |
| 12 | 指南：人向 17 篇 + AI SKILL | 45s |
| 13 | Agent 应用：sortviz + 订单 | 45s |
| 14 | 更多 demo：6 个 + GUI Studio | 45s |
| 15 | **现场演示：7 条命令** | **3–4 min** |
| 16 | 8 项提交物 × 5 评分项 | 45s |
| 17 | 诚实边界 | 45s |
| 18 | 结尾 | 20s |

---

## 1. 现场演示总表（P15）

| # | 命令 | 预期输出（摘要） | 时长 | 失败回退 |
|---:|---|---|---|---|
| 1 | `dist\lfz.exe --version` | `lfz 2.0.0` | 5s | 换 U 盘 dist；仍失败切预录 |
| 2 | `dist\lfz.exe test --json` | `total=248 passed=248 failed=0` | 60–90s | 记下 FAIL 用例，切预录汇总 |
| 3 | `dist\lfz.exe run examples\demos\debug_scope_story.lfz` | `earlyReturn(1) = early` + 两行日志 | 15s | 改跑 `debug_scope_story` 预录 |
| 4 | `dist\lfz.exe run examples\demos\state_machine.lfz` | `after pay...` / `auditState: paid` | 20s | 改跑 `switch_demo` 预录 |
| 5 | `1,4,2,5,3 \| dist\lfz.exe run examples\demos\tic_tac_toe.lfz` | `X 获胜！` | 20s | 改跑预录棋盘；不现场调输入 |
| 6 | `dist\lfz.exe run app\sortviz.lfz` | `5 种算法全部通过正确性校验` | 30–60s | 切预录；不现场改应用 |
| 7 | `python app\gui\lfz_studio.py` | GUI 窗口；选井字棋点运行 | 30s | 无 Tkinter/显示 → 改跑 CLI demo 或截图 |

> 现场只跑这 7 条；其余内容用 PPT 静态页。**不要现场重跑性能窗口、不要改解释器/应用。**

---

## 2. 逐条命令（命令 → 真实输出 → 回退）

### 2.1 `--version`（5s）

```powershell
dist\lfz.exe --version
"EXIT=$LASTEXITCODE"
```
真实输出：
```
lfz 2.0.0
EXIT=0
```
旁白：「发布物是 dist\lfz.exe，V2.0.0；SHA 7088db02…，与 PPT 第 1/16 页一致。」

---

### 2.2 `lfz test --json` 248/248（60–90s，评分项 2 高光）

```powershell
$r = & dist\lfz.exe test --json 2>$null | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"
"EXIT=$LASTEXITCODE"
```
真实输出：
```
total=248 passed=248 failed=0 errored=0
EXIT=0
```
旁白：「一条命令跑完 248 个黑盒：47 个 lfz + 29 个 csv + 172 条 cases，3 条 attach 不重复计数。旧 229 path 全在，唯一变化 test_dump 从旧 `;;` 的 ERROR 变 PASS。」
若失败：记录 FAIL/ERROR 用例名，切预录 JSON/截图；**不重跑碰运气、不改解释器**。

---

### 2.3 `debug_scope_story.lfz`（15s，P5 高光）

```powershell
dist\lfz.exe run examples\demos\debug_scope_story.lfz
"EXIT=$LASTEXITCODE"
```
真实输出：
```
earlyReturn(1) = early
debug_scope_story.lfz.(fn sumTo).total: 15
sumTo(5) = 15
debug_scope_story.lfz.(top).count: 2
count=2
EXIT=0
```
旁白：「`; … ;` 是行车记录仪，不是全量快照；A1 透明，加/删分号不改变程序。早期 return 直接穿出，闭合点没执行，所以不打日志。」
若失败：先 `--help` 确认 V2 帮助；仍失败切 P5 预录输出。

---

### 2.4 `state_machine.lfz`（20s，P6 高光）

```powershell
dist\lfz.exe run examples\demos\state_machine.lfz
"EXIT=$LASTEXITCODE"
```
真实输出：
```
after pay: paid, total=99.5
after ship: shipped
illegal move caught: ok=false, class=AssertionError
state_machine.lfz.(top).auditState: paid
auditState=paid
state=draft, state=paid, state=shipped, state=cancelled
EXIT=0
```
旁白：「enum 是 string-backed，switch 是表达式、首匹配、无贯穿；无匹配且无 default 直接 ValueError。命名实参让调用点可读，attempt 接住非法迁移。」
若失败：切 P6 预录；不现场改 demo。

---

### 2.5 `tic_tac_toe.lfz`（20s，输入 1/4/2/5/3）

```powershell
1,4,2,5,3 | dist\lfz.exe run examples\demos\tic_tac_toe.lfz
"EXIT=$LASTEXITCODE"
```
真实输出（节选末行）：
```
X 获胜！
EXIT=0
```
旁白：「井字棋用 enum/switch/数组/输入校验；示例输入 1/4/2/5/3 可复现 X 获胜。」
若失败：输入串错/EOF → 切预录；不改 demo。

---

### 2.6 `sortviz.lfz`（30–60s，P13 应用）

```powershell
dist\lfz.exe run app\sortviz.lfz
"EXIT=$LASTEXITCODE"
```
真实输出（节选末行）：
```
自测 150 次排序，失败 0 次（check 非致命）
== 完成：5 种算法全部通过正确性校验 ==
EXIT=0
```
旁白：「sortviz 370 行，5 算法、字符画、seed 可复现；另有 16/16 自检脚本和 150 次属性测试。」
若失败：切预录；sortviz 只是应用展示，不影响 248 测试。

---

### 2.7 GUI Studio（30s，P14）

```powershell
python app\gui\lfz_studio.py
```
无 stdout；窗口打开后选「井字棋」，输入框保持 `1 / 4 / 2 / 5 / 3`，点「运行 Demo」，应看到 `X 获胜！`。
旁白：「GUI 只是 Tkinter 宿主；游戏规则、状态机、CSV 聚合、调试范围全部在 `examples/demos/*.lfz` 里，仍由 dist\lfz.exe 执行。」
若失败：`python app\gui\lfz_studio.py --self-test` 看退出码；无显示则改跑 CLI demo，或直接展示 `app/gui/screenshot.png`。

---

## 3. 关键命令速查

```powershell
# 发布物
dist\lfz.exe --version

# 一键测试
$r = & dist\lfz.exe test --json 2>$null | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"

# V2 调试范围
dist\lfz.exe run examples\demos\debug_scope_story.lfz

# enum / switch / 命名实参 / attempt
dist\lfz.exe run examples\demos\state_machine.lfz

# 井字棋
1,4,2,5,3 | dist\lfz.exe run examples\demos\tic_tac_toe.lfz

# 应用
dist\lfz.exe run app\sortviz.lfz

# GUI
python app\gui\lfz_studio.py
```

---

## 4. 时间分配与压缩

| 段落 | 页 | 用时 | 超时压缩 |
|---|---:|---:|---|
| 开场 + 验收地图 | 1–2 | 1 min | 验收地图只念 5 个分数 |
| 语言/解释器/V2 三亮点 | 3–7 | 3 min | P6/P7 各留一句；P5 必讲 A1 |
| 长处/架构/测试 | 8–10 | 1.5 min | 架构只指执行链 |
| 性能/指南/应用/demo | 11–14 | 2 min | 性能只念 4.54× + R304 OPEN |
| **现场演示** | **15** | **3–4 min** | **必留 248 + 一个 V2 demo + sortviz** |
| 交付物/边界/结尾 | 16–18 | 1.5 min | 边界只念 R304/825/Agent/Linux |
| **合计** | 18 | **≈10 min** | 压缩后 ≈8 min |

**永远不砍**：P15 的 `--version`、`lfz test --json`、一个 V2 demo（debug_scope_story 或 state_machine）、sortviz、P16 交付物对照、P17 诚实边界。

---

## 5. 失败预案

- **F0 dist 缺失/SHA 不符**：`Get-FileHash dist\lfz.exe` 不是 `7088DB02…5FBD39` → 停止，换 U 盘备份或预录；**不要用 T30 旧 dist 冒充 V2**。
- **F1 `--version` 失败**：换备份 dist；仍失败切预录封面。
- **F2 测试非全绿**：记录 FAIL/ERROR 用例名，切预录 JSON/截图，诚实说明「现场环境相关，会后定位」；不重跑碰运气。
- **F3 debug_scope_story 失败**：先 `dist\lfz.exe --help` 确认 V2 帮助；仍失败切 P5 预录。
- **F4 state_machine 失败**：切 P6 预录；不现场改 demo。
- **F5 井字棋失败**：输入串/EOF 问题 → 切预录棋盘；不改 demo。
- **F6 sortviz 失败**：切预录；不影响测试/指南分数。
- **F7 GUI 失败**：`python app\gui\lfz_studio.py --self-test`；无显示用截图；不现场装环境。
- **F8 中文乱码**：`chcp 65001` 或用编辑器打开输出；不要以为是 LFZ 算错。
- **F9 终端卡死**：`Ctrl+C`，切预录，继续下一页；不现场调试解释器。

---

## 6. 备份方案

| 备份 | 内容 | 位置 |
|---|---|---|
| ① PPT | `docs/slides/LFZ-defense.pptx` + 答辩机导出 PDF | U 盘 + 本机 |
| ② dist | `dist\lfz.exe` 副本（1,488,384 B，SHA `7088DB02…5FBD39`） | U 盘 |
| ③ demo | `examples/demos/*.lfz`、`app/sortviz.lfz`、`app/gui/screenshot.png` | 仓库 + U 盘 |
| ④ 命令 | 本文件 §3 | 打印稿/记事本 |
| ⑤ 输出 | 248 汇总、debug_scope_story、state_machine、井字棋、sortviz 预录 | 本机/U 盘 |
| ⑥ 兜底 | 「这点记录在 <文件>，会后补充」 | `qa-prep.md` 末尾 |

**答辩前 5 分钟核对**：
- [ ] `dist\lfz.exe --version` = `lfz 2.0.0`，SHA = `7088DB02…5FBD39`。
- [ ] `dist\lfz.exe test --json` 预跑 248/248。
- [ ] `examples/demos/*.lfz`、`app/sortviz.lfz`、`app/gui/screenshot.png` 存在。
- [ ] GUI 可打开，或截图可展示。
- [ ] PPT 已换成 18 页，字体/排版正常；PDF 备份就位。

---

## 7. 可核证据（2026-12-06，dist）

| 命令 | 实测结果 | 退出码 | 来源 |
|---|---|---|---|
| `dist\lfz.exe --version` | `lfz 2.0.0` | 0 | 本轮亲跑 |
| `dist\lfz.exe test --json` | `total=248 passed=248 failed=0 errored=0` | 0 | 本轮亲跑 |
| `debug_scope_story.lfz` | `earlyReturn(1) = early` + 两行日志 | 0 | 本轮亲跑 |
| `state_machine.lfz` | `after pay: paid, total=99.5` / `auditState: paid` | 0 | 本轮亲跑 |
| `tic_tac_toe.lfz`（1/4/2/5/3） | `X 获胜！` | 0 | 本轮亲跑 |
| `sortviz.lfz` | `5 种算法全部通过正确性校验`；150 次 0 失败 | 0 | 本轮亲跑 |
| `app\gui\lfz_studio.py` | GUI 窗口 / `--self-test` 自检 | 0 | README + 截图 |
| `verify_sortviz.py` | `16/16` | 0 | 本轮亲跑 |
| `t30_orders\verify.py` | `15/15` | 0 | 本轮亲跑 |
| Rust `cargo test` | 825/825（2026-12-04 verifier 重跑） | 0 | `V2-final-verification.md` §3 |

> 性能数字来自 `V2-python-comparison.md`（2026-12-04 历史对照，本次未重测）；R304 仍 OPEN，不宣称 19/19 或全面提速。
