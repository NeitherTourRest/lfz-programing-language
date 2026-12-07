# verifier 工作状态

> 最新任务（2026-12-07）：**B-1 复验（教学网页）**。结论：**B-1 已闭合，报告结论更新为「通过（B-1 已闭合）」**。修复版页面 96,450 B / `490b51c6…f3de`，evidence 10,358 B / `7f6cd74c…b76c`；两个输入块 SHA 与 evidence 对齐（`bad_syntax.lfz` 12 B / `e58e5164…`、`orders.csv` 92 B / `cab9b122…`）；42 例全量回归 42/42 复现 evidence、页面一致性 42/42。产出 `docs/reports/tutorial-independent-review.md`（18,465 B / SHA-256 `6cd5c089…e6cb`，含 §10 复验小节）。

## 当前状态
- 交付（本任务）：`docs/reports/tutorial-independent-review.md` §10「2026-12-07 B-1 复验」；§0 结论改为「通过（B-1 已闭合）」；§7 B-1 标注 CLOSED；§9 回归记录更新。
- 一次性复核物（Temp，不入交付物）：`Temp/verifier-tutorial/`（脚本 + 修复后 42 例原始 stdout/stderr）。
- 未改作者文件：`docs/tutorial/lfz-tutorial.html`、`docs/tutorial/evidence.md`、`src/builtins.rs` 未动；未提交/未委派。
- `git -c core.whitespace=cr-at-eol diff --check` exit 0。

## 复验证据（独立实跑）
- 修复版页面：96,450 B，SHA-256 `490b51c6175823a853da903b32b445e7c1ca5b77ae17abff9e599472ec91f3de`。
- 输入块：`bad_syntax.lfz` 12 B / `e58e5164b6cab8eb…0f38`；`orders.csv` 92 B / `cab9b122a826dead…5381`（均与 evidence 对齐，末尾 LF 已补）。
- 提示：两个输入块均含「⚠ 输入末尾需含换行（本页「复制」已包含末尾 LF）…」。
- `check_bad`：exit 2，stderr 140 B / `ddc602cd56c5fd73…`，结果框逐字符一致（去末尾 1 LF）。
- `csv_demo`：exit 0，stdout 38 B / `dddc7cae3ccecb5d…`，结果框一致。
- 42 例全量：`exit0=28 exit2=14 unexpected=0`；vs evidence **42/42 PASS**；页面一致性 **42/42 PASS**。
- 结构/内置/口径：HTMLParser 0 错误、12 section、41 锚点全命中、无外链；79 行集合相等；`ZS`/`19/19`/`全面提速` 0 命中，`;;` 仅「已删除」语境。

## 观察（非阻塞，维持）
- O-1（低）：结果框统一去末尾换行，evidence「完整 stdout 未删改」措辞不严谨。
- O-2（低）：`file_io` stdout `line1\nline2\n\n`（13 B），页面少显示一个空行。

## 下一步
- 向 team-lead 汇报：B-1 CLOSED，通过；O-1/O-2 可选修正，不阻断交付。
- 若页面/evidence 再变更，需重新复核 42 例与输入块 SHA。

## 关键经验
- 「输入文件」块必须按字节核对：末尾 LF 足以改变 LFZ 语法错误文案（“文件末尾” vs “行尾不能终止表达式”）。
- 修复复验要重跑全量 42 例，不能只看目标两例；本次其余 40 例 mismatches=[]。
- 结果框普遍去末尾换行，判定「逐字符」需先声明展示口径，并单列空行丢失（file_io）。
