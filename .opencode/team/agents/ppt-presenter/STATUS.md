# ppt-presenter — 工作状态
> 最后更新: 2026-12-03 23:55 by ppt-presenter

## 当前状态
**T30 答辩材料更新完成（交付物 8）。** 已在原 T29 16 页基础上整合 T30 真实结果，产出 25 页 `LFZ-defense.pptx`、T30 版 `demo-script.md` 与 `qa-prep.md`。所有新增数字均绑定候选 02 与对应报告/窗口，未包装 Agent 收益或通用性能。

## 进行中
- （无）

## 产出（本次）
| 文件 | 大小 | SHA-256 | 说明 |
|---|---:|---|---|
| `docs/slides/LFZ-defense.pptx` | 127,424 B | `B04667B70BA4C4BA60C3E8621E7A5C965B3E2E1B4EB459F29AC2BF911F8CA670` | 25 页、16:9；新增 9 页 T30 内容，原 T29 页保留并标注历史 |
| `docs/slides/demo-script.md` | 17,447 B | `73AC0869801533842145D6FAFBDC7EB8D7874514F1B85375EFCB2C71F4395F39` | T30 现场演示脚本（候选核对 → 记录解构 → 订单 CSV→JSON → 229 测试 → 性能 verify → 回退） |
| `docs/slides/qa-prep.md` | 37,774 B | `054DE874EF9C0D8592422D84FEB37455F492D1887447FDA0B1D668C6782D72E7` | 30 问（原 19 + T30 新增 11），含 Q22/Q24/Q25/Q30 等尖锐题 |

**PPT 新增/整合页（最终顺序）**：
- P5 T30 故事：显式字段 + CSV 汇总（79 内置、记录解构、单遍 csvGroupSum、候选 02）
- P6 记录解构：一次检查、一次绑定（let-only、四类型、单次求值、原子发布、闭包边界）
- P7 CSV 内置：csvRead / csvGroupSum（预检先于 IO、先筛后解析、i64、13 错误类）
- P11 T30 测试与回归（789 / 229 / 56 / 37/27；旧 182 全保留 + 新增 47）
- P15 CSV 性能窗口 04（14.632/57.483/498.906 ms；口径、失败窗口、64 组内存边界）
- P16 R304 复验（19/19、struct 8k 17.9315 ms、-79.96%；如实披露 noop/100k 回归）
- P19 订单应用（155 行、15/15、26 B、9 个错误用例）
- P20 Agent 对照诚实负结论（4/4、21/21、误用 0、首跑 4/4；OLD/NEW 全对 → 未证实收益；N=4、token 超限、并发、transcript raw export）
- P23 T30 限制与后续工作

## 实测证据（2026-12-03，均在本工作区）
- **PPT 读取**：`python-pptx` 打开成功；`SLIDES=25`、`13.33x7.50`；ZIP `testzip()=None`；页脚 `LFZ · 2`…`LFZ · 25` 连续。
- **关键文本断言**：16 组断言全部 true（T30 标题、229、789、14.632、17.9315、4/4、负结论、155、9 类、限制页、结论页、尾页）。
- **候选 02**：`Test-Path=True`，1,209,344 B，SHA `E7C2CD40…A8194`。
- **hello**：`& $lfz run examples\hello.lfz` → `Hello, LFZ!`，exit 0。
- **记录解构**：`--explain` → `region=<东> amount=<12> status=<paid>` + 三个 string，exit 0；独立脚本 → `东 12 paid` / `13`，exit 0；失败脚本 → `TypeError: 记录解构字段 'y' 期待 string，得到 int`，exit 2。
- **订单应用**：15/15 路径同命令 → `wrote ... (3 region(s))`，exit 0；输出 **26 B**，字节 `7b22 e4b89c 223a3130 ...` 即 `{"东":10,"南":3,"西":5}`，无尾换行。
- **一键测试**：`& $lfz test --json` → `total=229 passed=229 failed=0 errored=0`，exit 0。
- **性能 verify**：`verify_results.py` → `verify: OK`，0.1588 / 0.2295 / 0.2704，exit 0。
- **报告口径**：Rust 789 串行/并行、扩展 56/56、REPL 37/37、fmt 27/27、应用 202/202 + 订单 15/15，来自 `T30-functional-candidate-02.md`（本轮未重跑 Rust 全套，脚本/报告已列）。

## 阻塞 / 需要支持
- （无）
- **需 team-lead 确认**：① 实际答辩时限（当前按 8–12 分钟编排）；② 是否需要在装有微软雅黑的机器上导出 PDF 备份（本机无 LibreOffice，本轮未生成 PDF）。

## 下一步计划
1. 在答辩机上打开 .pptx 目检字体/排版（尤其新增 P5–P7、P15–P16、P19–P20、P23），并导出 PDF 备份。
2. 按 `demo-script.md` 完整预演一遍，记录耗时；若超时按 §4 压缩（先砍步骤 2 失败示例、步骤 6）。
3. 与 app-dev 对齐订单 `--explain` 输出屏幕显示（CJK 控制台乱码时用编辑器/chcp 65001）。

## 关键经验（写给未来的自己）
- **T30 数字必须带窗口/候选**：T29 的 15.2285 ms 与 T30 的 17.9315 ms 不可直接比较；CSV 窗口与 R304 是两套协议。QA 已把这条列为 Q30。
- **Agent 负结论不能包装**：4/4 全对不等于收益；OLD/NEW 均全对、N=4、token 超 32k、并发顺序未控、transcript 非合法 JSON，PPT 与 QA 均如实写。
- **性能页先讲口径**：native `csvGroupSum`+`jsonStringify` vs stdlib 循环，不是通用解释吞吐；64 组内存不能外推高基数。
- **订单错误数是 9 个用例**（6 成功 + 9 错误 = 15），不要写 8 类；本页已按 verifier 报告修正。
- **PPT 生成**：python-pptx 复制原页形状再改文本，保留原模板；新增页后重排 slide XML 并统一页脚；保存后务必读回断言关键数字。
