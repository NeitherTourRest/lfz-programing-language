# ppt-presenter — 工作状态
> 最后更新: 2026-12-07 by ppt-presenter

## 当前状态
**v2.0.1 答辩材料口径同步完成。** 13 页 PPT 仅改事实（版本/字节/SHA/Rust 计数/性能口径），结构、页数、版式、视觉不动；已用本机 PowerPoint COM 重导 PDF（13 页）并逐页导出 PNG，改动页 P1/P9/P12/P13 目检 **PASS**，其余 9 页与 v2.0.0 渲染**逐像素相同**（PIL bbox=None）。三份配套文档（demo-script / qa-prep / acceptance-outline）同步 v2.0.1；visual-check 增加 v2.0.1 修订记录。未提交、未委派。

## 进行中
- （无）

## 产出（本次）
| 文件 | 大小 | SHA-256 | 说明 |
|---|---:|---|---|
| `docs/slides/LFZ-defense.pptx` | 113,372 B | `6D427C84982D1AB649A90C9EE3B67E692DE0E6678D1796668D7C36307196E6F6` | 13 页；P1/P9/P12/P13 文本更新 |
| `docs/slides/LFZ-defense.pdf` | 399,507 B | `9B8CDDC2E4779F7584509382AB54402EAEDF3C4DB4B4DABC50ABDCC883CFF121` | **13 页**；PowerPoint COM `SaveAs(...,32)` 重导 |
| `docs/slides/demo-script.md` | 8,457 B | `49F5A43896387B9126DDD654408B4735D40CFDF39EBFC992B9501CE04407D6A2` | v2.0.1/SHA/841/4.47/18/19；新证据目录 |
| `docs/slides/qa-prep.md` | 18,263 B | `5D6872E85203B27CBFE086B2506A09816EC963F9A14D010C7CBFEB587BE9A526` | 基线改 v2.0.1；Q13/Q17/Q19/Q24 数字与口径；仍 24 问 |
| `docs/slides/acceptance-outline.md` | 6,182 B | `E83319DBC26A2F5B5B100D9E9DA5CA85C0423E8546149BB6A2535CD6237E67CC` | 版本/SHA/841/4.47/18/19 |
| `docs/slides/visual-check.md` | 5,433 B | `0410384510A7BFECA2149BFB16CF23D4723954876C9738A8F9AA370BAE32E095` | 新增 v2.0.1 修订记录 + 既有 P9 问题说明 |

**PNG 证据**：`Temp/ppt-render-v201/slide-01.png` … `slide-13.png`（1280×720，13 张）。

## 本次改动摘要
- **P1**：`V2.0.1 ｜ 2026-12-07`；`dist/lfz.exe：1,485,824 B ｜ SHA E53AB450…49D2`。
- **P9**：启动 `4.54×→4.47×`；`11.615/52.798 → 11.354/50.711 ms`；最差净比 `9.21/2.70/1.56 → 9.62/2.93/1.70×`；右侧比值表整表按 fresh 更新；`R304 两窗 16/19 → 重建基线 18/19`；来源行改为 fresh + R304 窗报告。
- **P12**：解释器行 `825（12-04）→ 841（12-07 重建 + verifier 复跑）`；性能行 `R304 18/19 OPEN`；Git 行 `tag v2.0.1 / 1,485,824 B / E53AB450…49D2`；边界行 `841`/`重建基线 18/19`。
- **P13**：`V2.0.1 已发布 ｜ 1,485,824 B`。
- **未改**：P2–P8、P10、P11 任何文字；P10 `指南当前段已同步 V2（候选 02 / 825 / 248）`**保留 825**——`delivery-checklist.md` 明确指南证据仍绑候选 02/825，改 841 会变成虚假表述。
- **口径判断**：任务书写「性能口径不变（4.47×/14/18、R304 OPEN 18/19）」，而 PPT 原为历史 `4.54×/16/19`；按 `V2-python-comparison-fresh.md`、`R304-window-20261206.md` 与 `delivery-checklist.md`，本轮把 P9/P12 对齐到当前口径（并保留「历史两窗 16/19」说明）。

## 实测证据（2026-12-07）
- **dist**：`Length=1,485,824`；SHA `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`；`--version` = `lfz 2.0.1`；`test --json` → `total=248 passed=248 failed=0 errored=0`。
- **PDF**：PyPDF2 读取 **13 页**；399,507 B。
- **PNG**：13 张；P1/P9/P12/P13 目检 PASS；其余 9 页与 `Temp/ppt-render` 旧 PNG 逐像素相同。
- **PPT 校验**：13 页、16:9（12191695×6858000）、`ZIP.testzip()=None`；全文无 `V2.0.0`/`1,488,384`/`7088db02`/`4.54`/`16/19`。
- **diff-check**：`git -c core.whitespace=cr-at-eol diff --check -- docs/slides` exit 0（仅 LF/CRLF 提示）。

## 已知既有问题（非本次引入）
- P9 第 4 张统计卡（`TextBox 18`「4 重计算更慢」）被右侧比值面板覆盖，v2.0.0 渲染即不可见；本次按「视觉不动」未重排。可见文本仍含「net 多数纯计算更慢」与最差三项，诚实口径不受影响。建议 team-lead 决定是否删除冗余 shape 或重排。

## 未做 / 不能声称
- 未改页数/结构/配色/页脚；未改 `src`/`tests`/`spec`/`app`/`docs/guide`。
- 未重跑 Rust 841（引用 verifier/release 证据）；未重跑性能（引用 2026-12-06 fresh/R304 窗）；未复跑 Linux；V2 Agent 对照未变。
- 未提交、未委派。

## 阻塞 / 需要支持
- （无）

## 下一步计划
1. 答辩机打开新 PDF 确认字体/数字；如需再导，用同一 COM 方法。
2. 决定 P9 第 4 卡（隐藏 shape）是否删除/重排——需 team-lead 授权改版式。
3. 按 demo-script 用 v2.0.1 预演 4 组命令，计时 8.5–9.5 min。

## 关键经验（写给未来的自己）
- **数字是事实，口径要连坐**：改启动倍数必须同时改 `11.615/52.798`、右侧比值表与最差项，否则同页混用两个快照。
- **`825` 不都是一回事**：解释器测试计数可改 841；指南证据锚点仍 825，不能全局替换。
- **python-pptx 保存后用 COM 重导 PDF/PNG**，再用 PIL 对比未改页可证明「无版式漂移」。
- **PPT 文本是单 run**，`run.text` 替换即可保留字体/字号/颜色。
