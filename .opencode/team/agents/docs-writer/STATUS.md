# docs-writer 状态

## 当前（2026-12-07 19:40，README 新增「如何获得可运行的解释器」）

响应独立验证指出的答辩前风险 2：`dist/` 被 `.gitignore` 排除，新克隆仓库没有可运行解释器。已在 `README.md` 的「快速开始」区域开头新增小节「如何获得可运行的解释器（新克隆仓库必读）」，只改这一处。

### 本轮产出
- `README.md`（+46 行，纯新增）：「快速开始」标题下、原 `git clone` 代码块之前插入：
  - 前置说明：`dist/` 被 `.gitignore` 第 20–22 行排除，新克隆无 `lfz.exe`。
  - **途径 ① Releases**：链接 `releases/tag/v2.0.1`，文案为「Releases 页面（如未上传，见构建途径 ②）」，不写死资产已上传；核对表 = 版本 `lfz 2.0.1` / 1,485,824 B / SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`；附 `Get-FileHash` 校验片段。
  - **途径 ② 本机构建**：Rust 1.100.1 MSVC → `powershell -ExecutionPolicy Bypass -File scripts\build-release.ps1`，产物 `target\release\lfz.exe` 并复制为 `dist\lfz.exe`；`.\dist\lfz.exe --version` → `lfz 2.0.1`。
  - **途径 ③ 开发机**：`dist\lfz.exe` 与全局 PATH 已就绪。
  - **诚实注记 3 条**：`dist/`+`/target/` 不入 Git；clean 构建 SHA 不可复现（MSVC 时间戳/GUID，两次 clean 构建可能差约 20 字节/5 段），比对以冻结发布物 `E53AB450…49D2` 为准、勿重建后比 SHA；任何途径 `lfz --version` 必须为 `lfz 2.0.1`。

### 验证（证据）
- 发布物实测复核：`dist\lfz.exe` = 1,485,824 B，SHA-256 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`，`--version` → `lfz 2.0.1`（与文档一致）。
- 构建脚本行为核对（`scripts/build-release.ps1` 第 51/59/71/74/85 行）：`cargo build --release` → 复制 `target\release\lfz.exe` 到 OutDir（默认 `<repo>\dist`）→ 打印大小/版本/冒烟；文档描述与脚本一致。文档未编造 `rustc --version` 输出（改为「应以 rustc 1.100.1 开头」）。
- 行尾/空白：`git -c core.whitespace=cr-at-eol diff --check -- README.md` **exit 0**；README 全文件 460 行全 CRLF（bareLF=0）。
- 仓库级 `git -c core.whitespace=cr-at-eol diff --check` 为 **exit 2**，唯一问题来自他人文件 `.opencode/team/agents/team-lead/STATUS.md:305 new blank line at EOF`（非我改动，无权修改，已如实报告）。
- 仅 1 个文件改动：`README.md`（`git diff --stat` → 1 file changed, 46 insertions）。

### 范围
- 未改 `docs/spec/`、`src/`、`tests/`、`app/`、`dist/`、AI skill、PPT、团队看板/状态。
- 未提交、未委派、未新增第二处章节。

## 待处理 / 需 team-lead 知会
1. Releases 资产是否已上传由 release-manager 落地；若已上传，README 文案中的「如未上传」提示可在提交前删去（当前写法对两种情况都成立）。
2. `docs/tutorial/` 整体仍未纳入 git（`?? docs/tutorial/`），提交由 release-manager/team-lead 统一处理。
3. `Temp/tutorial-gen/gen.py` 若重跑会覆盖教程页版本号/SHA 修改，须先同步生成器。
4. README 篇幅很长（414+ 行），答辩现场建议直接用 `docs/slides/acceptance-outline.md` 的时间轴导航；新小节位于「快速开始」首屏附近，可直接指给评委。

## 历史
- 2026-12-07：V2.0.1 口径刷新（README/guide/tutorial），教程页 42 例新 dist 复验。
- 2026-12-07：B-1 修复（输入块末尾 LF）与 O-1/O-2 口径；教程页 42 例。
- 2026-12-07：菜鸟风格单页语法教学网页交付（12 章 / 42 实例 / 79 内置）。
- 2026-12-06：README/交付清单/Linux 报告当前 V2 口径同步；架构导读 `.rs` 计数 26；PPT 13 页同步。
- 2026-12-04：V2 人类向文档绑定最终候选 02（69 次示例：66 exit0 + 3 预期失败）。
- 2026-12-03：T30 记录解构与 CSV 人类向指南（候选 01 → 02 证据）。
- 2026-12-01：T29/Linux 当前状态文档刷新。
- 2026-11-21：架构导读；2026-11-18：T27 findIndex 指南验收。

无阻塞。
