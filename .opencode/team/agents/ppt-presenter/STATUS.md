# ppt-presenter — 工作状态
> 最后更新: 2026-12-06 by ppt-presenter

## 当前状态
**V2-G5 已闭合：13 页 PPT 已用本机 PowerPoint COM 导出 PDF，并逐页 PNG 目检。** 目检发现 3 处排版问题（P3 两处标题样式、P7 长处标题/正文样式、P8 证据卡长文件名右溢出），已在 PPT 内修复；修复后重新导出 PDF（13 页）与 13 张 PNG，逐页复查 **13/13 PASS**。结构/口径未变：13 页、16:9、页脚连续；R304 OPEN、825 未复跑、V2 Agent 未对照、Linux 未复跑等真实缺口保留。

## 进行中
- （无）

## 产出（本次）
| 文件 | 大小 | SHA-256 | 说明 |
|---|---:|---|---|
| `docs/slides/LFZ-defense.pptx` | 113,344 B | `011BD11C32607E4422D41BBF3BDECB1C029F157DFF107FD0F7970CC4997532F2` | 13 页；目检修复 P3/P7/P8；结构/口径未变 |
| `docs/slides/LFZ-defense.pdf` | 398,277 B | `955C0F99A8D28CDD965825E240ABBAEF33F816D2A6538C1525AE2018BF8D8442` | **13 页**；PowerPoint COM `SaveAs(...,32)` 导出 |
| `docs/slides/visual-check.md` | 3,197 B | `F06B4324444BB16A4F60221CEA1383D6269E965C580A570FED456D1F38DA8EA2` | 逐页 PASS/ISSUE + 修复说明 |
| `docs/slides/demo-script.md` | 8,329 B | `7B05EA3DD0A4320A2B6C605C4C3C8F0D3CCDD7B91C309A9698405F2F6BB4DE80` | 备份表补 PDF 已导出 |
| `docs/slides/qa-prep.md` | 17,752 B | `4AB5A7BF029DFEB54CEE6A3C8E93C930C0B900A4236D30F6000D69D043148950` | 未改 |
| `docs/slides/acceptance-outline.md` | 6,032 B | `024A26AFF5F24AF1865BC8EED5FC557972347B602A882BC06D9B0BC83B5D3FDF` | 未改 |

**PNG 证据**：`Temp/ppt-render/slide-01.png` … `slide-13.png`（1280×720，13 张，最终渲染）。

## 视觉目检结论
| 页 | 结论 | 问题/修复 |
|---:|---|---|
| 1–2 | PASS | 封面/验收地图，无溢出 |
| 3 | ISSUE→PASS | 后两组标题继承正文样式；改为 17pt 粗体 |
| 4–6 | PASS | 解释器/调试范围/enum+switch+命名实参；代码在框内 |
| 7 | ISSUE→PASS | 长处标题/正文样式错位；统一标题 15pt 粗、正文 11.5pt |
| 8 | ISSUE→PASS | 证据卡长文件名右溢出；缩短 `cov-matrix.md`/`evidence/v2/`，9pt+word_wrap |
| 9–13 | PASS | 性能/指南/应用+GUI/交付+边界/结尾；截图清晰、页脚连续 |

## 实测证据（2026-12-06）
- **PDF**：13 页（PyPDF2 读取）；398,277 B；SHA `955C0F99…8D8442`。
- **PNG**：13 张，1280×720；逐页目检 13/13 PASS。
- **PPT**：python-pptx `SLIDES=13`、16:9、ZIP `testzip()=None`、页脚 2–13 连续、1 张截图；17 组断言 true（无 Temp/V2、无 ZS、无 19/19 全面、无 30/18 页、R304 OPEN、SHA、248、825、指南同步、GUI、8 项/5 项、P5/P6/P8/P11 命令）；`validate.py` PASS。
- **dist**：`lfz 2.0.0`；test 248/248；sortviz 16/16；订单 15/15。
- **diff-check**：`git -c core.whitespace=cr-at-eol diff --check -- docs/slides` exit 0（仅 LF/CRLF 提示）。

## 未做 / 不能声称
- 未改口径/结构：R304 OPEN（两窗 16/19）；825 为 2026-12-04 verifier 重跑、本次无 Rust 未复跑；V2 Agent 未对照；Linux/macOS 未复跑。
- 未改 `src`/`tests`/`spec`/需求/看板/`docs guide`/`app`；未提交/委派。
- 目检基于本机 PowerPoint 渲染；答辩机如字体替换不同，建议现场再打开一次确认。

## 阻塞 / 需要支持
- （无）

## 下一步计划
1. 答辩机打开 `LFZ-defense.pdf` 确认字体/截图；如需再导一次 PDF，用同一 COM 方法。
2. 按 demo-script 预演 4 组命令，计时 8.5–9.5 min；超时按 5 分钟极限版。
3. 若 verifier 独立复算 R304，再更新 P9/P12；否则保持 OPEN。

## 关键经验（写给未来的自己）
- **PowerPoint COM 导出 PDF 用 `Presentation.SaveAs(path, 32)`**（ppSaveAsPDF=32）；`ExportAsFixedFormat` 在 PowerShell 里参数绑定会报类型不匹配，SaveAs 更稳。
- **逐页 PNG 用 `Slides.Item(i).Export(path,"PNG",1280,720)`**；先清空 `Temp/ppt-render` 再导，避免旧图。
- **长文件名会溢出**：证据卡里的 `tests/coverage-matrix.md` 要缩短或加空格；word_wrap 对无空格长 token 不一定有效。
- **修复后必须重导 PDF/PNG**：本次 P3/P7/P8 共 3 处修复，重导后 13/13 PASS。
- **目检不替代口径检查**：17 组文本断言与 `validate.py` 仍要跑。
