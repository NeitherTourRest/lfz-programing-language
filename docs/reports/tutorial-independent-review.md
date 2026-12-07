# 菜鸟教程风格 LFZ 教学网页 — 独立复核报告

> 复核人：verifier（只验证、不修复）｜复核日期：2026-12-07
> 复核对象：`docs/tutorial/lfz-tutorial.html`（初版 95900 B / `9c49fb39…9ada`；2026-12-07 B-1 复验版 96450 B / `490b51c6175823a853da903b32b445e7c1ca5b77ae17abff9e599472ec91f3de`）与 `docs/tutorial/evidence.md`
> 解释器：`dist/lfz.exe`，1488384 B，SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`，`lfz 2.0.0`
> 方法：从 HTML 独立提取 42 个实例源码/命令/stdin/输入文件，在 `Temp/verifier-tutorial/run/<name>/` 逐例重跑；未使用作者的 `Temp/tutorial-gen/run/` 结果。

## 0. 结论

**通过（B-1 已闭合）。** 42/42 实例可独立复现 evidence 的 exit 与 stdout/stderr 哈希；HTML 结构、79 内置集合、口径扫描全部通过。初版存在的 B-1（`bad_syntax.lfz` / `orders.csv` 输入块缺末尾 LF）已由 docs-writer 修复并经 2026-12-07 独立复验闭合：两个输入块 SHA 与 evidence 对齐，42/42 页面结果框与实跑逐字符一致。另有 2 项非阻塞观察（O-1、O-2）保持。

| 验收项 | 结论 | 关键证据 |
|---|---|---|
| 42 例独立复跑 vs evidence（exit + stdout/stderr SHA） | **PASS 42/42** | §2 表；28×exit 0、14×exit 2，0 例与预期不符（修复后全量重跑） |
| 页面结果 vs 实跑逐字符一致性 | **PASS 42/42** | §3 + §10；初版 1 FAIL（`check_bad`）已修复复验闭合 |
| HTML 结构（闭合 / 12 section / 锚点 / 自包含） | **PASS** | §4：HTMLParser 0 错误、0 未闭合；12 section；41 个锚点全部命中 |
| 79 内置表 vs `src/builtins.rs` BUILTIN_NAMES | **PASS** | §5：79 行、79 名，集合相等 |
| 口径扫描（ZS / 19:19 / `;;` / 版本 / 日期 / SHA） | **PASS** | §6：错误表述 0 命中，`;;` 仅在「已删除」语境 |
| 未改作者文件 / git diff --check | **PASS** | §8 |

## 1. 复核环境与方法

| 项目 | 值 |
|---|---|
| 平台 | Windows（win32），PowerShell |
| Python | 3.13.9（仅用于一次性复核脚本） |
| 解释器实算 SHA-256 | `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`（与 evidence 一致） |
| `lfz --version` | `lfz 2.0.0`（与 evidence 一致） |
| 页面实算 | 95900 B，SHA-256 `9c49fb3995e48f4ebe1a04aebf33b465f50730c6fcf6830e2b14a21109279ada`（与 evidence 一致） |

方法要点：

1. 用 Python `HTMLParser`/正则从页面提取 `div.demo`：42 个可运行实例（另有 2 个「输入文件」块 `bad_syntax.lfz`、`orders.csv`），逐个取得代码块、命令、exit 标注、stdin、运行结果。
2. 每个实例在**全新独立目录** `Temp/verifier-tutorial/run/<name>/` 落盘页面代码，按页面命令把 `lfz` 替换为 `dist\lfz.exe` 执行；stdout/stderr 按原始字节捕获并计算 SHA-256。
3. 与 `docs/tutorial/evidence.md` 的 42 行逐项核对 `exit`、`stdout bytes`、`stdout SHA-256`、`stderr SHA-256`（evidence 记录前 16 位，本报告沿用前 16 位）。
4. 页面一致性：成功例比对「结果框 = stdout（去末尾换行显示约定）」；预期错误例比对「结果框 = stderr 全文（去末尾 LF）」并另查首行/错误类。
5. 结构、内置、口径均程序化检查；未修改 `docs/tutorial/` 与 `src/` 任何文件。

## 2. 42 例独立复跑结果（vs evidence）

口径：`check_bad` 按 evidence 记录的输入文件字节（`bad_syntax.lfz` 末尾带 LF，`e58e5164…`）复跑；其余 41 例按页面代码块原样落盘。`stdout B` 为原始字节数，SHA 为前 16 位。

| # | 实例 | 命令 | exit | stdout B | stdout SHA-256 | stderr SHA-256 | 复跑 vs evidence | 页面一致性 |
|---|---|---|---|---|---|---|---|---|
| 1 | `hello` | `lfz run hello.lfz` | 0 | 12 | `9c6760f7f967cc50` | `e3b0c44298fc1c14` | PASS | PASS |
| 2 | `no_header` | `lfz run no_header.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `ade6cf56240def40` | PASS | PASS |
| 3 | `repl` | `lfz repl` | 0 | 5 | `76407761987066c1` | `e3b0c44298fc1c14` | PASS | PASS |
| 4 | `check_bad` | `lfz check bad_syntax.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `ddc602cd56c5fd73` | PASS | **FAIL** |
| 5 | `vars` | `lfz run vars.lfz` | 0 | 33 | `bff2d0ab7fcc3472` | `e3b0c44298fc1c14` | PASS | PASS |
| 6 | `let_rebind` | `lfz run let_rebind.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `603a64b04dbd14dd` | PASS | PASS |
| 7 | `cond_int` | `lfz run cond_int.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `c9ff654d4b4b60fd` | PASS | PASS |
| 8 | `i64_overflow` | `lfz run i64_overflow.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `1c39112b43083032` | PASS | PASS |
| 9 | `array_ref` | `lfz run array_ref.lfz` | 0 | 25 | `778d3e0b5ba2f9da` | `e3b0c44298fc1c14` | PASS | PASS |
| 10 | `struct_faces` | `lfz run struct_faces.lfz` | 0 | 29 | `83d6ca726ebb8fdf` | `e3b0c44298fc1c14` | PASS | PASS |
| 11 | `struct_missing` | `lfz run struct_missing.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `e9982e64f02828a7` | PASS | PASS |
| 12 | `operators` | `lfz run operators.lfz` | 0 | 47 | `5f0d8030957e09e5` | `e3b0c44298fc1c14` | PASS | PASS |
| 13 | `expr_value` | `lfz run expr_value.lfz` | 0 | 16 | `4f4280d8db1d1ba6` | `e3b0c44298fc1c14` | PASS | PASS |
| 14 | `if_else` | `lfz run if_else.lfz` | 0 | 6 | `3825b9a0ca5428d8` | `e3b0c44298fc1c14` | PASS | PASS |
| 15 | `loops` | `lfz run loops.lfz` | 0 | 34 | `9138f776c0ee55ff` | `e3b0c44298fc1c14` | PASS | PASS |
| 16 | `switch_enum` | `lfz run switch_enum.lfz` | 0 | 17 | `ab8a40d868bdec89` | `e3b0c44298fc1c14` | PASS | PASS |
| 17 | `switch_no_match` | `lfz run switch_no_match.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `200cdff7840885e4` | PASS | PASS |
| 18 | `fn_basic` | `lfz run fn_basic.lfz` | 0 | 21 | `d4b60f1e898dfa85` | `e3b0c44298fc1c14` | PASS | PASS |
| 19 | `lambda_closure` | `lfz run lambda_closure.lfz` | 0 | 16 | `b60a9f4beecdaa2e` | `e3b0c44298fc1c14` | PASS | PASS |
| 20 | `pipe` | `lfz run pipe.lfz` | 0 | 13 | `758f508818ddeaf8` | `e3b0c44298fc1c14` | PASS | PASS |
| 21 | `hof` | `lfz run hof.lfz` | 0 | 24 | `02d0c2600b5e9376` | `e3b0c44298fc1c14` | PASS | PASS |
| 22 | `enum_demo` | `lfz run enum_demo.lfz` | 0 | 37 | `4d36a3804b2eeb6b` | `e3b0c44298fc1c14` | PASS | PASS |
| 23 | `named_args` | `lfz run named_args.lfz` | 0 | 6 | `0d0830f739a0a589` | `e3b0c44298fc1c14` | PASS | PASS |
| 24 | `named_builtin` | `lfz run named_builtin.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `0191851d2a6e7484` | PASS | PASS |
| 25 | `debug_scope` | `lfz run debug_scope.lfz` | 0 | 73 | `cefe45d61d628789` | `e3b0c44298fc1c14` | PASS | PASS |
| 26 | `debug_early` | `lfz run debug_early.lfz` | 0 | 72 | `badd7b9c07683be5` | `e3b0c44298fc1c14` | PASS | PASS |
| 27 | `debug_container` | `lfz run debug_container.lfz` | 0 | 113 | `900e4df264379081` | `e3b0c44298fc1c14` | PASS | PASS |
| 28 | `index_error` | `lfz run index_error.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `844cc267b0f43655` | PASS | PASS |
| 29 | `attempt` | `lfz run attempt.lfz` | 0 | 50 | `dc6d794df1a909a4` | `e3b0c44298fc1c14` | PASS | PASS |
| 30 | `check_soft` | `lfz run check_soft.lfz` | 0 | 14 | `1e1c54ca76f6d639` | `ac2783b04066d214` | PASS | PASS |
| 31 | `assert_fail` | `lfz run assert_fail.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `ff5f34bfac2b1b79` | PASS | PASS |
| 32 | `step_limit` | `lfz run step_limit.lfz --max-steps 500` | 2 | 0 | `e3b0c44298fc1c14` | `f58afe511575c56d` | PASS | PASS |
| 33 | `json_roundtrip` | `lfz run json_roundtrip.lfz` | 0 | 63 | `c1f10d419e83b28c` | `e3b0c44298fc1c14` | PASS | PASS |
| 34 | `csv_demo` | `lfz run csv_demo.lfz` | 0 | 38 | `dddc7cae3ccecb5d` | `e3b0c44298fc1c14` | PASS | PASS |
| 35 | `file_io` | `lfz run file_io.lfz` | 0 | 13 | `12b4fcdcf6796382` | `e3b0c44298fc1c14` | PASS | PASS |
| 36 | `argv_demo` | `lfz run argv_demo.lfz -- alpha beta` | 0 | 13 | `7dc486e980d7072f` | `e3b0c44298fc1c14` | PASS | PASS |
| 37 | `stdin_demo` | `lfz run stdin_demo.lfz` | 0 | 9 | `5d11005e0860099f` | `e3b0c44298fc1c14` | PASS | PASS |
| 38 | `builtin_tour` | `lfz run builtin_tour.lfz` | 0 | 65 | `9655017d15c18efd` | `e3b0c44298fc1c14` | PASS | PASS |
| 39 | `old_semicolon` | `lfz run old_semicolon.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `ad320082e7867356` | PASS | PASS |
| 40 | `string_index` | `lfz run string_index.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `a00b8f266ccd2bc6` | PASS | PASS |
| 41 | `enum_iterate` | `lfz run enum_iterate.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `8e2c25f7939de947` | PASS | PASS |
| 42 | `concat_idiom` | `lfz run concat_idiom.lfz` | 0 | 39 | `b9ff9a21beeedca7` | `e3b0c44298fc1c14` | PASS | PASS |

统计：`exit 0` **28**、`exit 2` **14**，与标注不符 **0**；与 evidence 逐项比对 **42/42 PASS**（含 stdout 字节数、stdout SHA、stderr SHA）。页面 42 个实例命令与 evidence 命令逐条一致（42/42），exit 标注一致（42/42）。

## 3. 页面「运行结果」与实跑一致性

口径说明：页面 `<pre class="result"><code>` 的展示文本一致地**去掉输出末尾换行**（HTML 展示约定）。因此：

- 成功例 28 个：结果框 = 实跑 stdout 去掉末尾换行；其中 27 例去掉 1 个 LF，`file_io` 去掉 2 个 LF（见观察 O-2）。**28/28 可见文本一致，无任何内部字符增删改。**
- 预期错误例 14 个：13 例结果框 = 实跑 stderr 全文去掉 1 个 LF（首行、错误类、消息全部一致）；`check_bad` **不一致**。
- `check_soft` 同时有 stderr：结果框 = `still running\n— stderr —\ncheck 失败：soft failure`，与「stdout + 分隔行 + stderr」完全对应。

### 3.1 缺陷 B-1：`check_bad` 页面输入块缺末尾换行，照页面复制得到不同报错

- 页面「输入文件」块字节（HTML 原文）：`#42\nlet x =`（**无末尾换行**），SHA-256 `558e48f75c9d6df241c9482ac22bf41ae7248d8aa43dae41c736f54afaeaa485`。
- evidence 记录的输入文件哈希：`e58e5164b6cab8eb80acfa7ad197a14d601fb64cb638b176108d00f0da950f38`，对应 `#42\nlet x =\n`（**末尾带 LF**）。
- 按页面输入块复跑（`dist\lfz.exe check bad_syntax.lfz`）：

  ```text
    File "bad_syntax.lfz", line 2
      let x =
             ^
  SyntaxError: 这里期待 表达式，但得到 '文件末尾'
  ```

  stderr 120 B，SHA-256 `a015c8d7a6f1b7b7…`，exit 2。
- 页面「运行结果」框展示的是：

  ```text
    File "bad_syntax.lfz", line 2
      let x =
             ^
  SyntaxError: 表达式未结束：行尾不能终止表达式；请用括号跨行
  ```

- 按 evidence 输入字节（末尾加 LF）复跑，stderr 140 B、SHA-256 `ddc602cd56c5fd73…`，与页面完全一致（去末尾 LF）。即：**evidence 可复现，但页面自身的「输入文件」代码块与 evidence 输入字节不一致；读者照页面复制会看到不同报错文案。**

同一问题也出现在 `orders.csv` 输入块：页面 91 B / SHA `b0f8c987bc7321cde5ac2210d32be1e9105765bf4d780a9d411c694c92469d2`，evidence 记录 `cab9b122…`（对应末尾多一个 LF）。因 `csvRead` 对末尾换行不敏感，输出不受影响，但输入文件哈希同样对不上。

**严重度：中**（不影响 42 例的 exit 语义与错误类，但页面对外宣称「逐字符一致」不成立；错误文案差异会误导读者）。**建议 owner：docs-writer**。修复方向：在两个「输入文件」代码块末尾补 LF（或改 evidence 的输入哈希口径），二选一并重新生成 evidence。

## 4. HTML 结构检查（HTMLParser）

| 检查项 | 结果 | 证据 |
|---|---|---|
| 标签闭合 | **PASS** | HTMLParser 全文档解析：`parser errors = []`，`unclosed at EOF = []` |
| section 数量 | **PASS** | 12 个：`c1…c12` |
| `#锚点` 有效性 | **PASS** | 41 个 `href="#…"`，去重 12 个目标；逐一在 `id` 集合中命中，缺失 0；文档 id 共 16 个 |
| 无外链/CDN、自包含 | **PASS** | `http(s)://` 0 处；`<link>` 0；`<script src>` 0（仅 1 段内联脚本，用 `navigator.clipboard`）；`<img>/<iframe>/<object>/<embed>` 0；`@import`/`url()`/`fetch()` 0；无 `data:` 资源 |
| 字符集/文档类型 | **PASS** | `<!DOCTYPE html>`、`<meta charset="UTF-8">` |

说明：页面有 14 个相对链接指向 `../guide/*.md`、`../spec/*.md`、`../reports/*.md` 与 `evidence.md`；均为本地文档相对路径（非外链），逐一抽查 10 个目标文件均存在。

## 5. 79 内置速查表 vs 源码

- 页面 `#builtins` 表：**79 行，79 个唯一内置名**（按类别分组）。
- `src/builtins.rs` 的 `pub const BUILTIN_NAMES: &[&str]`：**79 个名**，按字母序；源码自带单测 `assert_eq!(BUILTIN_NAMES.len(), 79)`。
- 集合比对：`page-only = []`、`source-only = []`，**集合完全相等**。
- 顺序：页面按类别分组，源码按字母序，顺序不同属预期，不影响一致性判定。
- 页面文案「LFZ 共有 79 个内置函数」与源码一致；源码注释说明 65 普通 + 8 高阶 + 6 求值器专用 = 79，与表一致。

## 6. 口径扫描

| 扫描项 | 结果 |
|---|---|
| `ZS` | 0 命中 |
| `19/19`、`19:19`、`全面提速` | 均 0 命中 |
| `;;` | 仅出现在第 12.1 节「旧 `;;` 已删除」、danger 提示框与 `old_semicolon`（预期错误）实例中，全部为「已删除/旧写法」语境；无任何把 `;;` 当合法语法的表述 |
| 版本 | 标题与页脚均为 `V2.0.0`（`V2.0.0` 4 处、`2.0.0` 6 处） |
| 生成日期 | `2026-12-07`（2 处，页脚） |
| dist SHA 标注 | 页脚 `7088db02…fbd39`，与实算 `7088db02…fbd39` 一致 |
| 实例统计文案 | 页脚「42 个实例（成功 28 / 预期错误 14）」与实测一致 |
| 结果框末尾换行 | 观察 O-1：页面统一去掉末尾 LF；evidence 写「完整 stdout（未删改）」属措辞不精确，非功能错误 |
| `file_io` 空行 | 观察 O-2：stdout 为 `line1\nline2\n\n`（13 B），页面展示 `line1\nline2`，少一个空行 |

## 7. 缺陷单与观察

### 缺陷 B-1（中）——【2026-12-07 复验：已修复 / CLOSED】
- 交付物：`docs/tutorial/lfz-tutorial.html` 的 `bad_syntax.lfz` / `orders.csv`「输入文件」代码块。
- 最小复现：把页面 `bad_syntax.lfz` 代码块原样保存（`#42\nlet x =`，无末尾 LF），执行 `dist\lfz.exe check bad_syntax.lfz`。
- 期望（按页面结果框）：`SyntaxError: 表达式未结束：行尾不能终止表达式；请用括号跨行`。
- 实际：`SyntaxError: 这里期待 表达式，但得到 '文件末尾'`（exit 仍为 2）。
- 证据：页面输入 SHA `558e48f7…` vs evidence `e58e5164…`；页面输入复跑 stderr SHA `a015c8d7…` vs 页面/evidence `ddc602cd…`。
- 建议 owner：docs-writer。
- 复验：2026-12-07 修复版两个输入块 SHA 已对齐，详见 §10。

### 观察 O-1（低，非缺陷）
- 所有「运行结果」框都去掉输出末尾换行，属 HTML 展示约定；evidence 文案「完整 stdout（未删改）」不严谨，建议改为「stdout 文本（展示时去末尾换行）」。

### 观察 O-2（低，非缺陷）
- `file_io` 实跑 stdout 为 `line1\nline2\n\n`（`print(readFile(...))`，文件内容自带末尾换行，print 再加一个），页面展示 `line1\nline2`，少一个可见空行。若追求「逐字符」，建议结果框保留该空行。

## 8. 未改声明与证据留存

- 未修改 `docs/tutorial/lfz-tutorial.html`、`docs/tutorial/evidence.md`、`src/builtins.rs` 或任何作者文件。
- 一次性复核脚本与原始输出仅在 `Temp/verifier-tutorial/`：`extract.py`、`run_all.py`、`results.json`、`evidence_compare.py`、`page_compare.py`、`structure.py`、`scan.py`、`run/<name>/_stdout.bin|_stderr.bin`。
- 关键命令输出：42 例运行汇总（`exit0=28 exit2=14 unexpected=0`）、evidence 比对（`PASS 42/42`）、结构检查（`parser errors: []`、`sections: 12`、`missing targets: []`）、内置比对（`builtin rows: 79`、`set equal: True`）。
- `git -c core.whitespace=cr-at-eol diff --check`：exit 0（见收工汇报）。

## 9. 回归记录

- 首轮复核（初版页面 95900 B / `9c49fb39…`）：B-1 OPEN（`bad_syntax.lfz` / `orders.csv` 输入块缺末尾 LF；页面一致性 41/42）。
- 2026-12-07 B-1 复验（修复版页面 96450 B / `490b51c6…`）：**B-1 CLOSED**，页面一致性 42/42；42 例全量回归复现 evidence 42/42（详见 §10）。O-1、O-2 仍为低优先级非阻塞观察，不阻断交付。

## 10. 2026-12-07 B-1 复验

**结论：B-1 已闭合，报告结论更新为「通过（B-1 已闭合）」。**

| 复验项 | 结果 | 证据 |
|---|---|---|
| 修复版页面 | 96450 B，SHA-256 `490b51c6175823a853da903b32b445e7c1ca5b77ae17abff9e599472ec91f3de` | 实算 |
| 修复版 evidence | 10358 B，SHA-256 `7f6cd74c03ca3fc611bd3b2d6ed4b9add0360a35498dcf725549843c819bb76c`；页头已同步新页面 SHA | 实算 |
| `bad_syntax.lfz` 输入块 | **12 B / `e58e5164b6cab8eb80acfa7ad197a14d601fb64cb638b176108d00f0da950f38`**，末尾 LF 已补 | 从新页面独立提取后计算 |
| `orders.csv` 输入块 | **92 B / `cab9b122a826dead364021256b19468cb999303ad04f5cdea7ccccf0dcff5381`**，末尾 LF 已补 | 独立提取后计算 |
| 输入块提示 | 两个输入块均带「⚠ 输入末尾需含换行（本页「复制」已包含末尾 LF）…」 | 页面文本扫描，2 处 |
| `check_bad` 独立复跑 | exit 2；stderr 140 B / `ddc602cd56c5fd73…`，与页面结果框逐字符一致（去末尾 1 个 LF） | `Temp/verifier-tutorial/run/check_bad/` |
| `csv_demo` 独立复跑 | exit 0；stdout 38 B / `dddc7cae3ccecb5d…`，与页面结果框一致（去末尾 1 个 LF） | `Temp/verifier-tutorial/run/csv_demo/` |
| 42 例全量回归 | `exit0=28 exit2=14 unexpected=0`；exit / stdout bytes / stdout/stderr SHA 与 evidence **42/42 PASS**；页面结果框一致性 **42/42 PASS** | 重跑 `run_all.py`、`evidence_compare.py`、`page_compare.py` |
| HTML 结构 / 内置 / 口径 | 结构 0 错误、12 section、41 锚点全命中、无外链；79 内置集合相等；`ZS`/`19/19`/`全面提速` 0 命中，`;;` 仍仅「已删除」语境 | 重跑 `structure.py`、`scan.py` |

复验方法：重新从修复版 HTML 独立提取 42 个实例与 2 个输入文件块，全部在全新 `Temp/verifier-tutorial/run/<name>/` 目录复跑；未使用作者生成器的运行结果，未修改任何作者文件。O-1（结果框去末尾换行）、O-2（`file_io` 少一个空行）维持原观察，不阻断交付。
