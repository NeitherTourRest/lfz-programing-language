# docs-writer 状态

## 当前（2026-12-03，T30 人类向文档首修：候选 02）

已将 T30 人类向指南证据从候选 01 切换到**固定候选 02**，同一批脚本/同一预期全部重跑；证据写入新目录，不覆盖 01。

### 本轮改动
- `docs/reports/T30-human-guide-evidence.md`：候选路径/SHA/大小改为候选 02；逐例原件目录改为 `Temp/T30-docs/evidence-02/`；新增 01 旧证据保留说明；结论注明 123 个 out/err/exit 文件与 01 逐字节一致。
- `README.md`、`docs/guide/records-csv.md`、`docs/guide/README.md`、`docs/guide/errors.md`：所有指向候选 01 的**当前**说明改为候选 02 与 SHA `E7C2CD40…CEA8194`。
- 示例脚本、示例内容与预期均未改。

### 证据
- 候选 02：`Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 bytes，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`；跑前跑后一致。
- 实跑：36 个 `run` + 4 个 `check` + 1 个 REPL，全部在候选 02 上执行；退出码/输出与 01 证据 **123/123 文件逐字节一致**，无差异需报告。
- 采集脚本：`Temp/T30-docs/collect-evidence-02.ps1`（与 01 脚本仅候选路径/输出目录不同）。

### 行尾空白核查
- 逐行检查本轮 7 个文件：**无真实行尾空格/TAB**（加行 `[ \t]+$` = 0）。
- `git -c core.safecrlf=false diff --check` 仍对 `docs/guide/README.md`、`docs/guide/errors.md`、`docs/guide/reference.md` 报 `trailing whitespace`：这三个文件在 `.gitattributes` 中为 `-text` 且为 CRLF，警告来自 CR-at-EOL，不是空格/TAB；按任务「Git LF/CRLF 提示不算」未做行尾转换（改写会让整文件全行变更并破坏既有字节绑定意图）。
- 加 `-c core.whitespace=cr-at-eol`（显式忽略 CRLF）后，对上述 7 个文件 `diff --check` 退出 0。

### 范围与红线
- 仅改人类向文档、证据报告、本人 STATUS/JOURNAL；未改 `docs/spec/`、`src/`、`tests/`、需求/看板、AI SKILL。
- 未提交、未委派、未测性能、未宣称 Agent 收益。

## 待处理 / 需 team-lead 知会
1. 本轮为**候选 02 的指南示例证据**；正式发布前仍以 tooling 的最终候选为准。
2. `docs/guide/{README,errors,reference}.md` 为 `-text` CRLF 文件；若 team-lead 要求全仓 `diff --check` 完全无 CRLF 警告，需要统一决定是否改 `.gitattributes`/换行策略（超出文档内容清理范围）。
3. `docs/guide/ai/` 与 `app/t30_orders/` 仍引用候选 01，属对应 owner 领地，未改。

## 历史
- 2026-12-03，T30 记录解构与 CSV 人类向指南首版（候选 01 实跑）。
- 2026-12-01，T29/Linux 当前状态文档刷新。
- 2026-11-21，架构导读；2026-11-18，T27 findIndex 指南验收。

无阻塞。
