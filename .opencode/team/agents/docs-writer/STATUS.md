# docs-writer 状态

## 当前（2026-12-07 22:40，教程页白话重写）

用户反馈 `docs/tutorial/lfz-tutorial.html` 话多、口号多，要求按菜鸟教程的口吻重新生成。本轮只重写说明文字，实例与页脚事实冻结。

### 本轮产出
- `docs/tutorial/lfz-tutorial.html`：**86,501 B**（原 96,448 B），SHA-256 `9FD7D5117370EAA1A3C0F348189D380E6B5FBDE6521BAF3C8EC0A61D183396F8`（原 `4FEB3383…71EF34`），LF、1,641 行。
  - 页头：`LFZ 教程（V2.0.1）` + 「跟着例子学 LFZ。这一页有 42 段代码，每段都能直接复制运行……」
  - 12 章导语/段落/表格说明/提示框改成短句；删「万物皆值 / 值皆可流 / 一种结构，两种面孔 / 无魔法」，改「变量不用声明类型」「函数也能当值传」「struct 两种取法」「不自动转换类型」；第 8 章「V2 亮点」→「枚举、命名实参与调试范围」（侧边栏/上下节同步）；删 12 条纯重复图注。
- `docs/tutorial/evidence.md`：§1 页面字节/SHA 更新；新增 **§8 页面内容修订记录**（改动边界、逐字节校验、42 例重跑、结构校验、字数口径）。
- `docs/tutorial/README.md`：简介改「短句、只说做法和坑，不写口号」；第 8 章条目更名；维护规则新增「说明文字白话、不写口号」「改说明文字不得动实例」；新增 §5 修订记录（新 SHA/验证/字数）。
- 校验脚本与日志（构建辅助，不入交付物）：`Temp/tutorial-gen/{check_blocks,validate_page,verify_v201}.py`、`validation-rewrite.log`；重写前备份 `backup-v201-before-rewrite.html`。

### 校验（证据）
1. **实例未动**（`check_blocks.py`，重写前后按出现顺序逐项比对）：code 44/44、result 42/42、stdin 2/2、cmd 42/42、exit 42/42、data-ex 42/42 全同；`code_total_sha=de58fb2b…`。
2. **42 例重跑**（`verify_v201.py`，`dist/lfz.exe` 1,485,824 B / `E53AB450…49D2` / `lfz 2.0.1`）：42 例 = 28 exit 0 + 14 exit 2，`unexpected=[]`；exit/stdout/stderr SHA 与 `evidence.md` §3 一致 **42/42**；结果框与实跑输出一致 **42/42**；`bad=[]`（mismatch 0）。
3. **结构**（`validate_page.py`，PASS）：HTMLParser 闭合；12 sections；40 个页内锚点全部有目标；外链 0；无 `{{` 占位；代码块 44（42 实例 + 2 输入文件）/结果框 42，一一对应；79 内置与 `src/builtins.rs` 一致；13 错误类齐全；页脚 `V2.0.1`、42（28/14）、`E53AB450…49D2` 保留；口号扫描 0 命中。
4. **字数**：说明文字（段落/提示/注意/列表；不含代码块、结果框、速查表）CJK **3,610 → 2,500（−30.7%）**；全页可读文字（含 79 内置表与 13 错误类表）**5,974 → 4,400（−26.4%）**；页面字节 −10.3%。
5. 行尾/空白：页面 0 个行尾空格/TAB、CRLF=0；`git -c core.whitespace=cr-at-eol diff --check -- docs/tutorial` **exit 0**。

### 口径与边界
- **速查表事实未改**：13 错误类、79 内置的名称/签名/数量、错误消息未改；为缩短，少数冷门边界（如 `pop` 空数组报错）只在正文/规范，不在表格一句话里重复。语法与边界仍以 `docs/spec/` 为准。
- 未改 `docs/spec/`、`src/`、`tests/`、`dist/`、AI skill、PPT、团队看板/状态；未提交、未委派。
- 已追加 ADR（DECISIONS 2026-12-07 22:40）。

## 待处理 / 需 team-lead 知会
1. **verifier 旧报告绑旧字节**：`docs/reports/tutorial-independent-review.md` 的结论对应旧页面（`4FEB3383…`）；答辩前若要重新背书，请 verifier 以新 SHA `9FD7D511…` 复跑 42 例与结构检查（本轮已自测，不代表独立验收）。
2. **仓库级 `git -c core.whitespace=cr-at-eol diff --check` 仍 exit 2**，唯一原因是 `.opencode/team/agents/team-lead/STATUS.md` 末尾空行（非本人文件，按单一写者规则未改）；本人改动范围 `docs/tutorial` 的 scoped 检查 **exit 0**。
3. `Temp/tutorial-gen/gen.py` 与 `part1..5.html` 仍停在旧版式（V2.0.0、无 B-1 修补）：**不要直接重跑**，否则会覆盖本页；本轮是在旧页面上做定向文字替换（`rewrite_a/b.py`、`trim_c..g.py`）。
4. 页面内链指向 `../guide/*.md`、`../spec/*.md`、`evidence.md`，均为相对路径；若移动到别处需同步目录层级。

## 历史
- 2026-12-07：教程页白话重写（42 例未动，−30.7% 说明文字）。
- 2026-12-07：README 新增「如何获得可运行的解释器」。
- 2026-12-07：V2.0.1 口径刷新（README/guide/tutorial），教程页 42 例新 dist 复验。
- 2026-12-07：B-1 修复（输入块末尾 LF）与 O-1/O-2 口径；教程页 42 例。
- 2026-12-07：菜鸟风格单页语法教学网页交付（12 章 / 42 实例 / 79 内置）。
- 2026-12-06：README/交付清单/Linux 报告当前 V2 口径同步；架构导读 `.rs` 计数 26；PPT 13 页同步。
- 2026-12-04：V2 人类向文档绑定最终候选 02（69 次示例：66 exit0 + 3 预期失败）。
- 2026-12-03：T30 记录解构与 CSV 人类向指南（候选 01 → 02 证据）。
- 2026-12-01：T29/Linux 当前状态文档刷新。
- 2026-11-21：架构导读；2026-11-18：T27 findIndex 指南验收。

无阻塞。
