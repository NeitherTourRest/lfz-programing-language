# docs-writer 状态

## 当前（2026-12-07 09:52，verifier B-1 已修复）

verifier 对 `docs/tutorial/lfz-tutorial.html` 的独立复核开缺陷 **B-1（中）**：两个「输入文件」代码块缺末尾 LF，照页面复制复跑的错误文案与结果框不一致。本轮只修这两处并同步证据；其它 40 例、页面结构、章节未动。

### 本轮产出
- `docs/tutorial/lfz-tutorial.html`：**96,450 B**，SHA-256 `490b51c6175823a853da903b32b445e7c1ca5b77ae17abff9e599472ec91f3de`。
  - `bad_syntax.lfz` 输入块：`#42\nlet x =\n`（12 B，SHA `e58e5164…`），块下加「⚠ 输入末尾需含换行」提示。
  - `orders.csv` 输入块：92 B，SHA `cab9b122…`，同样补末尾 LF + 提示。
  - `file_io` 结果框下加注：真实 stdout `line1\nline2\n\n`（13 B），结果框按统一口径去末尾换行（O-2）。
- `docs/tutorial/evidence.md`：页面字节/SHA 更新；§2 写清「结果框统一去末尾换行」口径；§4 输入表补字节数与「含 LF」；新增 §6 B-1 复验（页面输入 SHA、复跑 stdout/stderr SHA、负控、O-1/O-2 说明）。
- `docs/tutorial/README.md`：实例展示口径改为「stdout/stderr 文本，展示时去末尾换行」；输入文件数量/末尾 LF 说明同步。
- 复验脚本（Temp，不入库）：`Temp/tutorial-gen/fix_b1.py`、`check_evidence.py`、`regress_check.py`。

### 验证（证据）
- 解释器：`dist/lfz.exe`，1,488,384 B，SHA-256 `7088DB02…FBD39`，`lfz --version` → `lfz 2.0.0`。
- 从页面重新解析输入字节实跑：
  - `bad_syntax.lfz` 12 B `e58e5164…` → `lfz check` exit 2，stderr 140 B `ddc602cd56c5fd73…`，与结果框去末尾 LF 后逐字符一致；
  - `orders.csv` 92 B `cab9b122…` → `lfz run csv_demo.lfz` exit 0，stdout 38 B `dddc7cae…`，与结果框一致；
  - 负控（删末尾 LF）复现 `a015c8d7…`（`这里期待 表达式，但得到 '文件末尾'`），确认 B-1 根因。
- 42 例回归：结果框文本、命令、exit 与 verifier 基线 `Temp/verifier-tutorial/results.json` 逐项一致（`mismatches=[]`）。
- HTML 结构：HTMLParser 无错误、12 节、41 个锚点全部命中、79 内置集合与 `src/builtins.rs` 一致。
- `git -c core.whitespace=cr-at-eol diff --check` exit 0；三个改动文件行尾空格/TAB 为 0、均 LF。

### 范围
- 未改其它 40 例、章节结构、`src/`、`tests/`、`docs/spec/`、需求/看板、AI skill、PPT、`app/`、`dist/`。
- 未提交、未委派。

## 待处理 / 需 team-lead 知会
1. 请 verifier 复验 B-1：页面两个输入块 SHA 是否 = evidence，`bad_syntax` 复跑 stderr 是否 = `ddc602cd…`；O-2 为口径说明而非对齐。
2. `docs/tutorial/` 整体仍未纳入 git（`?? docs/tutorial/`），提交由 release-manager/team-lead 统一处理。
3. `Temp/tutorial-gen/gen.py` 仍按旧逻辑 `rstrip('\n')` 生成输入块；本轮页面是直接编辑，若将来重跑生成器会覆盖 B-1 修复，须先同步生成器/part 文件（已在此记录）。
4. 答辩前建议浏览器目检新增提示行的显示。

## 历史
- 2026-12-07：菜鸟风格单页语法教学网页交付（12 章 / 42 实例 / 79 内置；96,450 B 前版 95,900 B）。
- 2026-12-06：README/交付清单/Linux 报告当前 V2 口径同步；架构导读 `.rs` 计数 26；PPT 13 页同步。
- 2026-12-04：V2 人类向文档绑定最终候选 02（69 次示例：66 exit0 + 3 预期失败）。
- 2026-12-03：T30 记录解构与 CSV 人类向指南（候选 01 → 02 证据）。
- 2026-12-01：T29/Linux 当前状态文档刷新。
- 2026-11-21：架构导读；2026-11-18：T27 findIndex 指南验收。

无阻塞。
