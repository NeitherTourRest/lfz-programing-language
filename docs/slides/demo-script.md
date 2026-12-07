# LFZ 答辩 · 现场演示脚本（13 页 / 10 分钟版）

> 交付物 8（系统介绍 PPT 配套）｜ 作者：ppt-presenter ｜ 最后更新：2026-12-07
> 适用：LFZ 课程验收。PPT **13 页**，本脚本与页序一一对应；现场演示 **4 组**，穿插在 P5/P6/P8/P11。
> 发布物：`dist\lfz.exe`（V2.0.1），1,485,824 B，SHA `E53AB450…49D2`，`--version` = `lfz 2.0.1`；PATH 上 `lfz` 等义。
> 事实源：`README.md`、`V2-final-verification.md`、`delivery-checklist.md`、`V2-python-comparison-fresh.md`、`R304-window-20261206.md`、`examples/demos/README.md`、`app/gui/README.md`。

---

## 0. 13 页/时间分配

| 页 | 内容 | 用时 | 现场动作 |
|---:|---|---:|---|
| 1 | 封面：LFZ — 可观察的脚本语言 | 20s | — |
| 2 | 验收地图：5 评分项 + 8 提交物 | 20s | — |
| 3 | LFZ 是什么：`#42` + 最小代码 | 30s | — |
| 4 | 解释器 5 项基本功能 | 30s | — |
| 5 | 调试范围 `; … ;`（行车记录仪/A1） | 40s | **debug_scope_story** |
| 6 | enum+switch 状态机 + 命名实参 | 50s | **state_machine** |
| 7 | 语言长处 + 架构一行 | 30s | — |
| 8 | 测试 248/248 | 60–90s | **lfz test --json** |
| 9 | 性能 4.47×、14/18、R304 OPEN（重建基线 18/19） | 60s | — |
| 10 | 指南人+AI | 50s | — |
| 11 | Agent 应用 sortviz + GUI | 60s | **sortviz --small** |
| 12 | 8 项提交物 × 5 评分项 + 边界 | 60s | — |
| 13 | 结尾 | 20s | — |

**合计 ≈ 8.5–9.5 分钟，留 0.5–1 分钟余量。**

---

## 1. 现场命令总表（4 组）

| # | 页 | 命令 | 预期输出（摘要） | 时长 | 失败回退 |
|---:|---:|---|---|---|---|
| 1 | 5 | `dist\lfz.exe run examples\demos\debug_scope_story.lfz` | `earlyReturn(1) = early` + 两行日志 | 20s | 切 P5 预录 |
| 2 | 6 | `dist\lfz.exe run examples\demos\state_machine.lfz` | `after pay: paid, total=99.5` / `auditState: paid` | 20s | 切 P6 预录 |
| 3 | 8 | `lfz test --json`（或 `dist\lfz.exe test --json`） | `total=248 passed=248 failed=0` | 60–90s | 记 FAIL，切预录 JSON |
| 4 | 11 | `dist\lfz.exe run app\sortviz.lfz -- --small 4 --big 30 --seed 7 --no-frames` | `5 种算法全部通过正确性校验` | 30–60s | 切 `app/golden/v2/default.stdout` |
| 0 | 任意 | `dist\lfz.exe --version` | `lfz 2.0.1` | 5s | 换 U 盘 dist |

> 可选：GUI `python app\gui\lfz_studio.py`；无显示/无 Tkinter 时只展示 `app/gui/screenshot.png`，不占正式时间。

---

## 2. 逐条命令（真实输出/回退）

### 2.1 `--version`

```powershell
dist\lfz.exe --version
```
```
lfz 2.0.1
```
旁白：「发布物是 dist\lfz.exe，V2.0.1；SHA E53AB450…，与 P1/P12 一致。」

---

### 2.2 `debug_scope_story.lfz`（P5）

```powershell
dist\lfz.exe run examples\demos\debug_scope_story.lfz
```
真实输出：
```
earlyReturn(1) = early
debug_scope_story.lfz.(fn sumTo).total: 15
sumTo(5) = 15
debug_scope_story.lfz.(top).count: 2
count=2
```
旁白：「`; … ;` 是行车记录仪，不是全量快照；A1 透明，加/删分号不改变程序。早期 return 穿出，闭合点没执行，所以不打日志。」
失败：切 P5 预录；不现场改 demo。

---

### 2.3 `state_machine.lfz`（P6）

```powershell
dist\lfz.exe run examples\demos\state_machine.lfz
```
真实输出：
```
after pay: paid, total=99.5
after ship: shipped
illegal move caught: ok=false, class=AssertionError
state_machine.lfz.(top).auditState: paid
auditState=paid
state=draft, state=paid, state=shipped, state=cancelled
```
旁白：「enum 是 string-backed；switch 是表达式、首匹配、无贯穿；命名实参让调用点可读；attempt 接住非法迁移。」
失败：切 P6 预录。

---

### 2.4 `lfz test --json` 248/248（P8，评分项 2 高光）

```powershell
$r = & dist\lfz.exe test --json 2>$null | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"
```
真实输出：
```
total=248 passed=248 failed=0 errored=0
```
旁白：「248 = 47 lfz + 29 csv + 172 cases，3 条 attach 不重复；旧 229 path 全在，唯一 test_dump ERROR→PASS。」
失败：记录 FAIL/ERROR 用例名，切 `tests/evidence/2026-12-07-runner-fix/` 预录；不重跑碰运气。

---

### 2.5 `sortviz --small`（P11，评分项 5）

```powershell
dist\lfz.exe run app\sortviz.lfz -- --small 4 --big 30 --seed 7 --no-frames
```
真实输出（节选末行）：
```
自测 150 次排序，失败 0 次（check 非致命）
== 完成：5 种算法全部通过正确性校验 ==
```
旁白：「sortviz 370 行，5 算法、字符画、seed 可复现；16/16 自检、150 次属性测试 0 失败；GUI 只是 Tkinter 宿主。」
失败：切 `app/golden/v2/default.stdout`；不现场改应用。

---

### 2.6 GUI（可选）

```powershell
python app\gui\lfz_studio.py
```
窗口打开后选「井字棋」，输入框 `1 / 4 / 2 / 5 / 3`，点运行 → `X 获胜！`。
失败：`--self-test` 看退出码；无显示用 `app/gui/screenshot.png`。

---

## 3. 关键命令速查

```powershell
dist\lfz.exe --version

dist\lfz.exe run examples\demos\debug_scope_story.lfz
dist\lfz.exe run examples\demos\state_machine.lfz

$r = & dist\lfz.exe test --json 2>$null | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"

dist\lfz.exe run app\sortviz.lfz -- --small 4 --big 30 --seed 7 --no-frames

python app\gui\lfz_studio.py
```

---

## 4. 永远不砍 / 可压缩

**永远不砍**：
- `--version` + `lfz test --json` + 一个 V2 demo（debug_scope_story 或 state_machine）+ `sortviz --small` + P12 交付物对照 + P12 诚实边界。

**可压缩**：P3/P4 细节 → P7 架构一行 → P9 性能只念 4.47×/14/18/R304 OPEN → P10 指南只念 17 篇/69+7/24。

---

## 5. 失败预案 F0–F9

- **F0 dist 缺失/SHA 不符**：`Get-FileHash dist\lfz.exe` 不是 `E53AB450…49D2` → 换 U 盘 dist 或切预录；不用 T30 旧 dist 冒充。
- **F1 `--version` 失败**：换备份 dist；仍失败切封面预录。
- **F2 测试非全绿**：记录 FAIL/ERROR 用例名，切 `tests/evidence/2026-12-07-runner-fix/` 预录；不重跑碰运气。
- **F3 debug_scope_story 失败**：先 `--help` 确认 V2；仍失败切 P5 预录。
- **F4 state_machine 失败**：切 P6 预录；不改 demo。
- **F5 sortviz 太慢/终端窄**：用 `--small 4 --big 30 --no-frames`；仍慢切 golden。
- **F6 GUI 失败**：`--self-test`；无显示用截图。
- **F7 中文乱码**：`chcp 65001` 或编辑器打开；不是 LFZ 算错。
- **F8 终端卡死**：`Ctrl+C`，切预录。
- **F9 被问性能**：R304 OPEN（重建基线 18/19；历史两窗 16/19）；841 为 2026-12-07 重建 + verifier 独立复跑；不宣称 19/19 或全面提速。

---

## 6. 备份方案与答辩前核对

| 备份 | 内容 |
|---|---|
| ① PPT | `docs/slides/LFZ-defense.pptx`（13 页）+ `docs/slides/LFZ-defense.pdf`（13 页，已导出） |
| ② dist | `dist\lfz.exe`（1,485,824 B，SHA `E53AB450…49D2`） |
| ③ demo | `examples/demos/*.lfz`、`app/sortviz.lfz`、`app/gui/screenshot.png` |
| ④ 命令 | 本文件 §3 |
| ⑤ 输出 | 248 汇总、debug_scope_story、state_machine、sortviz 预录 |
| ⑥ 兜底 | 「记录在 <文件>，会后补充」 |

**答辩前 5 分钟核对**：
- [ ] `dist\lfz.exe --version` = `lfz 2.0.1`，SHA = `E53AB450…49D2`。
- [ ] `dist\lfz.exe test --json` 预跑 248/248。
- [ ] `debug_scope_story.lfz`、`state_machine.lfz`、`app/sortviz.lfz`、`app/gui/screenshot.png` 存在。
- [ ] GUI 可打开，或截图可展示。
- [ ] PPT 13 页、16:9、页脚连续；PDF 备份就位。

---

## 7. 可核证据（2026-12-07，dist）

| 命令 | 实测结果 | 退出码 |
|---|---|---|
| `dist\lfz.exe --version` | `lfz 2.0.1` | 0 |
| `dist\lfz.exe test --json` | `total=248 passed=248 failed=0 errored=0` | 0 |
| `debug_scope_story.lfz` | `earlyReturn(1) = early` + 两行日志 | 0 |
| `state_machine.lfz` | `after pay: paid, total=99.5` / `auditState: paid` | 0 |
| `sortviz.lfz --small ...` | `5 种算法全部通过正确性校验`；150 次 0 失败 | 0 |
| `verify_sortviz.py` | `16/16` | 0 |
| `t30_orders\verify.py` | `15/15` | 0 |
| Rust `cargo test` | 841/841（2026-12-07 重建 + verifier 复跑） | 0 |

> 性能数字来自 `V2-python-comparison-fresh.md`（2026-12-06 复跑）与 `R304-window-20261206.md`（重建基线 18/19）；R304 仍 OPEN。
