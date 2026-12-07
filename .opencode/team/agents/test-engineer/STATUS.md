# test-engineer — 工作状态
> 更新：2026-12-07 21:05（补记 v2.0.1 候选 04 发布基线一句）

## 当前状态
黑盒已切到**评审缺陷 1 修复后的构建**：`Temp/rust-toolchain/target/release/lfz.exe`，1,485,824 B，SHA-256 `27236a1ac71cf4f728cda1ff28fbd73f22d536344458d60e63449c813bdf3719`，`--version=lfz 2.0.0`（tooling 全目标 Rust 841/841 由 tooling 侧记录）。
- **v2.0.1 已发布**：`tests/REPORT.md`「V2 当前状态（2026-12-07）」段末尾补一条 **发布基线**——发布物 `dist\lfz.exe` = v2.0.1 候选 04（1,485,824 B，SHA-256 `E53AB4507757630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`），248/248 两轮一致、golden 字节同；clean 构建 SHA 不可复现（MSVC 链接时间戳/GUID），验收以冻结文件为准。**未改任何数字与历史段落**（diff = 1 file changed, 1 insertion(+)）。
- 证据：`Get-FileHash dist\lfz.exe` → `E53AB450…49D2`，`.Length` = 1,485,824；`git -c core.whitespace=cr-at-eol diff --check` **exit 0**。
- `lfz test --json`：**248 / 248 PASS，0 FAIL，0 ERROR，exit 0**；连续两轮**逐字节相同**（`run-01.json` = `run-02.json`，SHA-256 `98884ac41e8c2babb774bf83d047b77148b040079cc77a4d6158165945d33abf`）；第三轮复跑仍与之相同。
- `lfz test`（人类可读）：**248 行 PASS**、0 FAIL/ERROR，末行「共 248 个用例，通过 248，失败 0，错误 0」，exit 0。
- 构成：**248 = 76 自动发现（`tests/lfz` 47 + `tests/csv` 29）+ 172 清单用例**；`tests/cases.json` 条目 **178** = 172 清单 + **6 条 attach**。attach 不增计数，未新增第 249 例。
- 迁移（tooling ADR 决策 4）：`test_dump` 581 B、`test_switch` 35 B、`test_enum_import` 24 B 的 `expect.stdout` → **`expect.stderr`**，golden 内容/字节原样不变。
- 新增输出 oracle（3 条 attach）：`test_builtins_io`（stdout 10 B 只含 `print`；stderr 17 B 含 `eprint("b")` + `check(false)` 警告）、`test_enum`（stdout 21 B）、`test_named_args`（stdout 4 B）。
- 负例口径：**12 条**关键负例带 `expect.msg_contains`（CosmosAnswerError 1、SyntaxError 4、NameError 1、TypeError 1、ZeroDivisionError 1、OverflowError 1、FieldError 1、ValueError 2）；子串不含行号/列号/偏移。
- 基线对照：与候选 02 已验收基线（248 条）逐条比较 → `old_missing=0`、`new_only=0`、`verdict_changed=0`；旧 229 为其子集。
- 判别力控制：msg_contains 命中 PASS / 换跑 `int("abc")` 后 FAIL；stdout/stderr golden 故意写错均 FAIL（`stdout_diff`/`stderr_diff`）。

## 本轮产出/变更
- `tests/REPORT.md`：「V2 当前状态（2026-12-07）」段末尾**仅新增 1 行**发布基线（候选 04 / 1,485,824 B / `E53AB450…49D2` / clean 构建 SHA 不可复现）；数字与历史段落、历史计数均未改动。
- `tests/cases.json`：3 条 attach 键 `stdout`→`stderr`；12 条负例加 `msg_contains`；新增 3 条 attach 输出 oracle（条目 175→178，attach 3→6）。
- `tests/lfz/test_builtins_io.lfz`：加 `print("a")` / `eprint("b")`，头注释改为「输出 oracle 走 attach」。
- `tests/lfz/test_enum.lfz`：末尾加 3 条 `print`（`str(Status)` / 成员值 / `len`）。
- `tests/lfz/test_named_args.lfz`：末尾加 2 条 `print`（命名实参调用结果）。
- `tests/evidence/2026-12-07-runner-fix/`：`run-01.json`、`run-02.json`、`run-human.txt`、三个 `.err`（0 B）、`golden-inventory.json`、`baseline-compare.txt`、`discriminative-controls.json`、`README.md`。
- `tests/REPORT.md`：顶部新增「V2 当前状态（2026-12-07）」，原 12-04 段降为「V2 上一轮状态（原文保留）」并标注 3 条 attach 已迁移；§2.3 与 §6 #1/#3/#6 加 V2 注。
- `tests/coverage-matrix.md`：头部口径、V2.1 构成表、新增 V2.1b 输出/消息断言一览、V2.2 列名 `stdout attach`→`输出 attach` 并逐行更新、V2.3、§3 断言口径、§4 #3、§0.3 注。
- `.opencode/team/DECISIONS.md`：追加 2026-12-07 20:20 ADR（迁移键选择、负例口径升级、正例 oracle、判别力纪律）。

## 阻塞 / 下一步
- **无阻塞**。v2.0.1 已发布（候选 04 冻结，`dist\lfz.exe` SHA `E53AB450…49D2`），本轮仅补基线说明一句，未重跑、未改断言。
- 待 verifier 独立复跑（针对发布物 `dist\lfz.exe`）：`lfz.exe test --json` 248×2、6 条 attach golden、旧 229 零回归；工具链 clean 构建 SHA 不可复现，比对**以冻结文件为准**、不以重建物哈希为判据。
- `tests/fixtures/v2/stage/**` 是 12-04 的 staging 快照（不参与发现），本轮未同步；如需归档级一致可另行同步（不代表当前用例）。
- T30 扩展 runner 56/56 仍为 fc95 历史证据，本轮未重跑。

## 关键经验
- 新 build 下 `expect.stdout` 只收 `print`：`;` 日志与 `eprint` 一律走 `expect.stderr`，迁移只改键不改 golden 才能证明「内容没变」。
- `msg_contains` 的判别力必须用「换错误原因但保持同类」的负向控制证明，否则等于没断。
- attach 的计数口径：`cases.json` 条目数会随 attach 增长，但 `total` 只按「自动发现 + 非 attach 清单」算；写文档时必须分开两个数字（本轮条目 178 / total 248）。
- PowerShell 5.1 读 UTF-8 无 BOM 脚本会把中文字面量按 GBK 解码 → 含中文的临时验证脚本必须从 `cases.json` 取串或加 BOM，否则 needle 变乱码、假 FAIL。
- `cmd /c ... > out 2> err` 文件重定向可避免 .NET 管道先读 stdout 造成的 stderr 满管道死锁（深递归 traceback 场景实测触发）。
