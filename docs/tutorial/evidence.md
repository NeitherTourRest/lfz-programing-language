# LFZ 单页教程：实例验证记录

> 生成日期：2026-12-07（B-1 修复后复验：09:52）。§3 的逐例数据由 `Temp/tutorial-gen/gen.py` 根据实际运行结果生成；§6 为 B-1 修复后的输入字节复验（docs-writer 手工同步）。页面中每个「运行结果」框都来自下表记录的同一批运行。

## 1. 环境

| 项目 | 值 |
|---|---|
| 解释器 | `dist/lfz.exe` |
| 版本 | `lfz 2.0.0`（`lfz --version`） |
| 字节数 | 1488384 |
| SHA-256 | `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39` |
| 运行平台 | Windows（标准输入/输出按 UTF-8 解码） |
| 页面 | `docs/tutorial/lfz-tutorial.html`（96450 bytes，SHA-256 `490b51c6175823a853da903b32b445e7c1ca5b77ae17abff9e599472ec91f3de`） |

## 2. 方法与统计

- 每个实例写入独立工作目录 `Temp/tutorial-gen/run/<name>/`，用下表的命令在该目录运行。
- stdout / stderr 分别按 UTF-8 严格解码，不做编码替换；下表 SHA-256 对原始字节计算。
- 成功实例：`exit 0`，结果框展示 **stdout 文本**；展示时**统一去掉末尾换行**（HTML 展示约定，避免结果框底部多出空白），不是删改输出内容。若同时有 stderr（如 `check` 警告），追加在 `— stderr —` 之后。
- 预期错误实例：`exit 2`，结果框展示**真实 stderr 文本**（Traceback + 消息），同样**统一去掉末尾换行**；完整哈希见下表。
- 输入文件：`bad_syntax.lfz`、`orders.csv` 均以 LF 结尾。页面「输入文件」代码块保留该末尾 LF，「复制」按钮复制的是**含末尾 LF 的完整字节**；块下另有「⚠ 输入末尾需含换行」提示。§4 的 SHA-256 即该完整字节的哈希。
- 统计：共 **42** 个实例，`exit 0` **28** 个，`exit 2` **14** 个（全部为标注的预期错误），与预期不符 **0** 个。

## 3. 逐例记录

| # | 实例 | 章 | 源文件 | 命令 | exit | stdout bytes | stdout SHA-256 | stderr SHA-256 |
|---|---|---|---|---|---|---|---|---|
| 1 | `hello` | 1 | `hello.lfz` | `lfz run hello.lfz` | 0 | 12 | `9c6760f7f967cc50` | `e3b0c44298fc1c14` |
| 2 | `no_header` | 1 | `no_header.lfz` | `lfz run no_header.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `ade6cf56240def40` |
| 3 | `repl` | 1 | — | `lfz repl` | 0 | 5 | `76407761987066c1` | `e3b0c44298fc1c14` |
| 4 | `check_bad` | 1 | — | `lfz check bad_syntax.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `ddc602cd56c5fd73` |
| 5 | `vars` | 2 | `vars.lfz` | `lfz run vars.lfz` | 0 | 33 | `bff2d0ab7fcc3472` | `e3b0c44298fc1c14` |
| 6 | `let_rebind` | 2 | `let_rebind.lfz` | `lfz run let_rebind.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `603a64b04dbd14dd` |
| 7 | `cond_int` | 2 | `cond_int.lfz` | `lfz run cond_int.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `c9ff654d4b4b60fd` |
| 8 | `i64_overflow` | 2 | `i64_overflow.lfz` | `lfz run i64_overflow.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `1c39112b43083032` |
| 9 | `array_ref` | 3 | `array_ref.lfz` | `lfz run array_ref.lfz` | 0 | 25 | `778d3e0b5ba2f9da` | `e3b0c44298fc1c14` |
| 10 | `struct_faces` | 3 | `struct_faces.lfz` | `lfz run struct_faces.lfz` | 0 | 29 | `83d6ca726ebb8fdf` | `e3b0c44298fc1c14` |
| 11 | `struct_missing` | 3 | `struct_missing.lfz` | `lfz run struct_missing.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `e9982e64f02828a7` |
| 12 | `operators` | 4 | `operators.lfz` | `lfz run operators.lfz` | 0 | 47 | `5f0d8030957e09e5` | `e3b0c44298fc1c14` |
| 13 | `expr_value` | 4 | `expr_value.lfz` | `lfz run expr_value.lfz` | 0 | 16 | `4f4280d8db1d1ba6` | `e3b0c44298fc1c14` |
| 14 | `if_else` | 5 | `if_else.lfz` | `lfz run if_else.lfz` | 0 | 6 | `3825b9a0ca5428d8` | `e3b0c44298fc1c14` |
| 15 | `loops` | 5 | `loops.lfz` | `lfz run loops.lfz` | 0 | 34 | `9138f776c0ee55ff` | `e3b0c44298fc1c14` |
| 16 | `switch_enum` | 5 | `switch_enum.lfz` | `lfz run switch_enum.lfz` | 0 | 17 | `ab8a40d868bdec89` | `e3b0c44298fc1c14` |
| 17 | `switch_no_match` | 5 | `switch_no_match.lfz` | `lfz run switch_no_match.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `200cdff7840885e4` |
| 18 | `fn_basic` | 6 | `fn_basic.lfz` | `lfz run fn_basic.lfz` | 0 | 21 | `d4b60f1e898dfa85` | `e3b0c44298fc1c14` |
| 19 | `lambda_closure` | 6 | `lambda_closure.lfz` | `lfz run lambda_closure.lfz` | 0 | 16 | `b60a9f4beecdaa2e` | `e3b0c44298fc1c14` |
| 20 | `pipe` | 7 | `pipe.lfz` | `lfz run pipe.lfz` | 0 | 13 | `758f508818ddeaf8` | `e3b0c44298fc1c14` |
| 21 | `hof` | 7 | `hof.lfz` | `lfz run hof.lfz` | 0 | 24 | `02d0c2600b5e9376` | `e3b0c44298fc1c14` |
| 22 | `enum_demo` | 8 | `enum_demo.lfz` | `lfz run enum_demo.lfz` | 0 | 37 | `4d36a3804b2eeb6b` | `e3b0c44298fc1c14` |
| 23 | `named_args` | 8 | `named_args.lfz` | `lfz run named_args.lfz` | 0 | 6 | `0d0830f739a0a589` | `e3b0c44298fc1c14` |
| 24 | `named_builtin` | 8 | `named_builtin.lfz` | `lfz run named_builtin.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `0191851d2a6e7484` |
| 25 | `debug_scope` | 8 | `debug_scope.lfz` | `lfz run debug_scope.lfz` | 0 | 73 | `cefe45d61d628789` | `e3b0c44298fc1c14` |
| 26 | `debug_early` | 8 | `debug_early.lfz` | `lfz run debug_early.lfz` | 0 | 72 | `badd7b9c07683be5` | `e3b0c44298fc1c14` |
| 27 | `debug_container` | 8 | `debug_container.lfz` | `lfz run debug_container.lfz` | 0 | 113 | `900e4df264379081` | `e3b0c44298fc1c14` |
| 28 | `index_error` | 9 | `index_error.lfz` | `lfz run index_error.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `844cc267b0f43655` |
| 29 | `attempt` | 9 | `attempt.lfz` | `lfz run attempt.lfz` | 0 | 50 | `dc6d794df1a909a4` | `e3b0c44298fc1c14` |
| 30 | `check_soft` | 9 | `check_soft.lfz` | `lfz run check_soft.lfz` | 0 | 14 | `1e1c54ca76f6d639` | `ac2783b04066d214` |
| 31 | `assert_fail` | 9 | `assert_fail.lfz` | `lfz run assert_fail.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `ff5f34bfac2b1b79` |
| 32 | `step_limit` | 9 | `step_limit.lfz` | `lfz run step_limit.lfz --max-steps 500` | 2 | 0 | `e3b0c44298fc1c14` | `f58afe511575c56d` |
| 33 | `json_roundtrip` | 10 | `json_roundtrip.lfz` | `lfz run json_roundtrip.lfz` | 0 | 63 | `c1f10d419e83b28c` | `e3b0c44298fc1c14` |
| 34 | `csv_demo` | 10 | `csv_demo.lfz` | `lfz run csv_demo.lfz` | 0 | 38 | `dddc7cae3ccecb5d` | `e3b0c44298fc1c14` |
| 35 | `file_io` | 10 | `file_io.lfz` | `lfz run file_io.lfz` | 0 | 13 | `12b4fcdcf6796382` | `e3b0c44298fc1c14` |
| 36 | `argv_demo` | 10 | `argv_demo.lfz` | `lfz run argv_demo.lfz -- alpha beta` | 0 | 13 | `7dc486e980d7072f` | `e3b0c44298fc1c14` |
| 37 | `stdin_demo` | 10 | `stdin_demo.lfz` | `lfz run stdin_demo.lfz` | 0 | 9 | `5d11005e0860099f` | `e3b0c44298fc1c14` |
| 38 | `builtin_tour` | 11 | `builtin_tour.lfz` | `lfz run builtin_tour.lfz` | 0 | 65 | `9655017d15c18efd` | `e3b0c44298fc1c14` |
| 39 | `old_semicolon` | 12 | `old_semicolon.lfz` | `lfz run old_semicolon.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `ad320082e7867356` |
| 40 | `string_index` | 12 | `string_index.lfz` | `lfz run string_index.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `a00b8f266ccd2bc6` |
| 41 | `enum_iterate` | 12 | `enum_iterate.lfz` | `lfz run enum_iterate.lfz` | 2 | 0 | `e3b0c44298fc1c14` | `8e2c25f7939de947` |
| 42 | `concat_idiom` | 12 | `concat_idiom.lfz` | `lfz run concat_idiom.lfz` | 0 | 39 | `b9ff9a21beeedca7` | `e3b0c44298fc1c14` |

> 表中 SHA-256 为前 16 个十六进制字符；完整值保存在生成器的 `results.json`。`stdout bytes` 为原始字节数，0 表示空 stdout。

## 4. 输入文件

| 实例 | 文件 | 字节数 | SHA-256 | 末尾 |
|---|---|---|---|---|
| `check_bad` | `bad_syntax.lfz` | 12 | `e58e5164b6cab8eb80acfa7ad197a14d601fb64cb638b176108d00f0da950f38` | 含 LF |
| `csv_demo` | `orders.csv` | 92 | `cab9b122a826dead364021256b19468cb999303ad04f5cdea7ccccf0dcff5381` | 含 LF |

页面「输入文件」代码块展示的文本与上表一致（含末尾 LF）；照页面「复制」保存后可直接核对哈希。

## 5. 复现方式

1. 把实例代码保存为表中命令里的文件名（`.lfz` 首行保持 `#42`）。
2. 在文件所在目录执行表中命令；例如：

   ```console
   $ lfz run hello.lfz
   Hello, LFZ!
   ```

3. 期望错误实例的退出码为 2，stderr 含对应错误类；正常实例退出码为 0。

> `lfz` 指 `dist\lfz.exe`（可加入 `PATH`，或直接写 `dist\lfz.exe`）。CSV 实例的 `orders.csv` 内容见页面「输入文件」框。

## 6. B-1 修复复验（2026-12-07 09:52）

**修复内容**：页面两个「输入文件」代码块在 `</code>` 前补末尾 LF，「复制」按钮按 `textContent` 复制完整字节；块下增加「⚠ 输入末尾需含换行」提示。修复前页面 `bad_syntax.lfz` 为 11 B / `558e48f7…`、`orders.csv` 为 91 B / `b0f8c987…`。

复验脚本：`Temp/tutorial-gen/fix_b1.py`（从 `docs/tutorial/lfz-tutorial.html` 解析代码块原文，写入独立目录后实跑）。

| 检查 | 页面输入块字节 | 实跑结果 | 与结果框一致 |
|---|---|---|---|
| `bad_syntax.lfz` | 12 B，SHA-256 `e58e5164b6cab8eb80acfa7ad197a14d601fb64cb638b176108d00f0da950f38` | `lfz check bad_syntax.lfz`，`exit 2`，stderr 140 B，SHA-256 `ddc602cd56c5fd731c1d3f244bf1f7c49e66ab8f48ba385a59b1cbcf8768840a` | **一致**（去末尾 LF 后逐字符相等） |
| `orders.csv` | 92 B，SHA-256 `cab9b122a826dead364021256b19468cb999303ad04f5cdea7ccccf0dcff5381` | `lfz run csv_demo.lfz`，`exit 0`，stdout 38 B，SHA-256 `dddc7cae3ccecb5dfd8f0f83f70f233ba538815956ba382ce9da5b47f58833b5` | **一致**（去末尾 LF 后逐字符相等） |

负控：把 `bad_syntax.lfz` 去掉末尾 LF（即修复前的页面字节）再跑，stderr 120 B、SHA-256 `a015c8d7a6f1b7b7a5581b187373244c091f2947ae046eeadffdd83a1fbde5c0`（`SyntaxError: 这里期待 表达式，但得到 '文件末尾'`）。该路径现在只能由手工删掉末尾 LF 触发，照页面「复制」不会再出现。

**O-1 口径修正**：结果框展示的是 stdout / stderr 文本，**统一去掉末尾换行**，不是「完整输出未删改」；原始字节数与完整 SHA-256 以本文件 §3 为准。

**O-2 说明**：`file_io` 实跑 stdout 为 `line1\nline2\n\n`（13 B，SHA-256 `12b4fcdcf6796382…`），结果框按上述统一口径显示为 `line1\nline2`，故少一个空行。若在结果框保留末尾空行，会破坏 42 例一致采用的「结果框 = 输出去末尾换行」对照口径；因此选择在页面该例下加注说明真实 stdout 字节，不单独改动结果框。
