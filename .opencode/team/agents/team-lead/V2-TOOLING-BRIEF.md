# V2-TOOLING：runner `expect.stdout` 与 CLI/formatter 迁移

> 前置：runtime 完成并停写（完整 crate 可编译、全 Rust 测试绿）。权威：`docs/spec/V2-contract.md` v2.0.2、test-engineer `V2-TEST-MIGRATION-PLAN.md` §5.6。目标 v2.0.0。

## 所有权与边界

- tooling-dev 只写：`src/test_runner.rs`、`src/cli.rs`、`src/formatter.rs`、`src/lib.rs`（如需）、`tests/cli*.rs`、`tests/t14_*.py`/`t16b_*.py`/`t21_*.py` 中 CLI/fmt 夹具、`docs/tooling/runner-contract.md`、本人 STATUS/JOURNAL、`docs/reports/V2-tooling.md`。
- 不改 ast/parser/lexer/error/evaluator/env/value/builtins/modules/csv、LFZ 黑盒 `tests/lfz/**`/`tests/csv/**`/`tests/cases.json`（test-engineer 写）、spec/需求/看板；不提交/委派。

## A. `lfz test` 可选 `expect.stdout`

按 test-engineer 计划 §5.6：
- `cases.json` 新增可选 `expect.stdout`（UTF-8 string）；**不新增** `expect.stderr`/`expect.exit`。
- **attach 语义**：用例 `path` 指向已被自动发现的 `.lfz` 时，可带 `attach: true`（或等价 schema）；只附加期望，不增加 `total`/不重复执行。旧 157 条无该字段行为与计数完全不变。
- 比较：捕获解释器正常程序 stdout（print/调试日志），逐字节完全相等；含 `\n`/`\r\n`/空格，不 trim/不归一/不 BOM；空串=0 字节。
- `--json`：runner 自身 JSON 仍是 stdout 唯一一行；必须捕获“逻辑 stdout”比较，程序输出不得混入。若 CLI 在 `--json` 下把 print 重定向 stderr，runner 在用例层关闭重定向或使用捕获 sink。
- 失败：stdout 不等 → `FAIL`（`failed`，不是 `errored`）；输出用例名/path/期望/实际字节数/首个差异偏移/期望/实际字节/行列；`\n\r\t` 转义、不可打印 `\xNN`；每侧差异前后最多 2048 字节。
- 测试：匹配/不匹配/空串/尾换行差异/偏移；attach 不增计数；`--json` 单行与计数；旧用例 zero diff；非法 `stdout` 类型 exit 2。旧 229 条路径/verdict 不变。

## B. CLI/formatter 迁移

- `Token` 新增 `semi_alone`：`formatter.rs` 的整 token 比较/布局测试需同步（同源两次 lex 应相等）；`fmt` 只改空白，不重排 AST，V2 新语法保持原布局。
- REPL `probe_repl_input`：`;` 未闭合=Incomplete，明确非法=Error；`switch/enum/named args/`;` 多行；REPL 伪文件名 `<repl>`。
- CLI help/README? 只更新与 V2 语法/测试命令相关的最小文案；不改产品语义。
- CLI 测试迁移：`tests/cli.rs`、`tests/cli_t14.rs`、`tests/t14_cli_check.py`、`tests/t16b_cli_check.py`、`tests/t21_cli_fmt.py` 中旧 `;;` 夹具改为 V2；不删除旧用例，改为等价/负例。
- 不代 test-engineer 改 `tests/lfz`/`cases.json`；若 runner schema 与 test-engineer 计划冲突，先报告 team-lead。

## C. 验收

- `cargo test --offline --release -- --test-threads=1` 与默认并行 0 失败；`lfz test` 旧 229 路径/verdict 零变化；新增 attach 后总数由 test-engineer 填。
- `git diff --check` 授权文件 exit0；`fmt`/REPL 旧回归全过；不提交。
- 报告 `docs/reports/V2-tooling.md`：schema、命令、真实计数、失败样例、未覆盖；自己 STATUS/JOURNAL。
