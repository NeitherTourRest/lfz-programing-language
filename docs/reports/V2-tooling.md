# V2 工具链报告（tooling-dev）

> 分支 `v2-language-identity`；入口 HEAD `75faa0d`（core/runtime 已停写）。
> 范围：只改 `src/test_runner.rs`、`src/cli.rs`、`src/formatter.rs`、`tests/cli.rs`、`tests/cli_t14.rs`、`tests/t14_cli_check.py`、`tests/t16b_cli_check.py`、`tests/t21_cli_fmt.py`、`docs/tooling/runner-contract.md`、本报告与本人 STATUS/JOURNAL。
> 未改 `ast/parser/lexer/error/evaluator/env/value/builtins/modules/csv`、`tests/lfz/**`、`tests/csv/**`、`tests/cases.json`、spec/需求/看板；未提交/委派。

## 0. 结论

1. **P1 修复**：`lfz test` 的非模块用例不再输出 `<command>`，调试日志 `file` 为 case basename（实测 `d.lfz.(top).x: 1`）。修法：`eval_case` 对文件输入统一走单文件模块图路径，取得来源元数据；`lfz run`/`-e`/stdin/REPL 保持原入口与语义。
2. **`expect.stdout` + `attach` 已实现**并写入 runner 契约（`docs/tooling/runner-contract.md` §16）：逐字节 UTF-8、含换行/空格、空串 0 字节；attach 不增 `total`；`--json` 仍单行；失败计入 `failed` 并输出首差偏移/字节/行列。
3. **旧 `;;` tooling 测试迁移**：formatter 1 项、`tests/cli.rs` 4 项、`tests/cli_t14.rs` 1 项、`tests/t14/t16b/t21*.py` 夹具改为 V2 单 `;` 配对；未删除/未弱化。
4. **完整 Rust 测试 0 失败**：串行与默认并行均 **822 passed / 0 failed**（含新增 17 项 tooling 测试）。
5. **旧 229 零变化**：`lfz test --json` 仍 `total=229 / passed=228 / errored=1`；逐条 path+verdict 与改动前基线 **0 差异**。唯一 ERROR 仍是 `tests/lfz/test_dump.lfz`（旧 `;;`，owner=test-engineer，本轮不代改）。

## 1. `expect.stdout` 契约（方案 A）

schema 增量（`cases.json`）：

```json
{
  "cases": [
    {
      "path": "lfz/test_dump.lfz",
      "attach": true,
      "expect": { "stdout": "test_dump.lfz.(top).alpha: 2\n" }
    }
  ]
}
```

- `expect.stdout`：可选 UTF-8 字符串；**不新增** `expect.stderr`/`expect.exit`。非字符串 → exit 2。
- `attach`：可选布尔；`true` 只给**已自动发现**的 `.lfz` 附加期望，不增加 `total`、不重复执行；指向未发现文件 → exit 2。
- 同一清单重复 `path` → exit 2。
- 无 `expect.stdout` 的旧条目：不捕获、不比较、计数不变。
- 比较：`print` + 调试日志的**逻辑 stdout** 逐字节相等；不 trim/不归一/不 BOM；空串=0 字节。
- 判定优先级：先按既有规则判 `expect.error`/运行错误；PASS 或 FAIL 后再比 stdout；不等 → FAIL（不是 ERROR）。捕获/宿主失败 → ERROR。
- 失败文本：用例名、path、期望/实际字节数、首差偏移、期望/实际字节（EOF）、UTF-8 行列、首差前后 ≤2048 字节转义上下文。`--json` 可附 `stdout_diff:{offset,expected_bytes,actual_bytes}`。
- **捕获实现**：对带 `expect.stdout` 的用例执行子进程 `lfz test --json <case>`。`--json` 把程序输出重定向到 stderr，因此子进程 stderr 即逻辑 stdout；子进程 stdout 的单行 JSON 由父进程解析，父 runner 的 stdout 始终只有一行 JSON。子进程路径来自 `current_exe()`；单元测试不直接自执行。

真实输出样例（不匹配）：

```text
FAIL  Temp/v2-tooling-manual/a.lfz  (Temp/v2-tooling-manual/a.lfz:stdout)
  stdout 不匹配
    期望 17 字节：
      a.lfz.(top).z: 6\n
    实际 17 字节：
      a.lfz.(top).z: 5\n
    首个差异：字节偏移 15（期望 0x36，实际 0x35）；行 1 列 16
```

`--json`（exit 1）：

```json
{"ok":false,"total":1,"passed":0,"failed":1,"errored":0,"cases":[{"name":"Temp/v2-tooling-manual/a.lfz","path":"Temp/v2-tooling-manual/a.lfz","verdict":"FAIL","stdout_diff":{"offset":15,"expected_bytes":17,"actual_bytes":17}}]}
```

## 2. 修复项

### 2.1 `lfz test` 非模块 debug file（P1）

- `cli::eval_case` 现在以 `graph_single_file=true` 调用 `eval_file_with_args`；无模块声明也构建单文件 `ModuleGraph`，`active_file` 由来源 basename 得出。
- `lfz run` / 裸文件 / `-e` / stdin 仍走原 legacy 入口（`graph_single_file=false`），避免改变既有语义。
- 实测：`lfz test Temp/v2-tooling-debug/d.lfz` 与 `lfz test Temp/v2-tooling-debug` 均输出 `d.lfz.(top).x: 1`。

### 2.2 CLI help 最小文案

- 增加 `lfz test` 的 `expect.error / expect.stdout` 提示。
- 增加 V2 调试范围说明：`;` 必须独占一行、同层下一个 `;` 关闭、格式 `文件名.(作用域).变量名: 值`。
- 删除过时 `;;`/dump 注释，改为单 `;` 与 `write_debug`。

### 2.3 REPL `;`

- `probe_repl_input` 已在 parser 侧区分 `Incomplete`（未闭合 `;`）与明确非法；CLI 无需改逻辑。
- 新增单元测试：`;` / 多行未闭合 = Incomplete；`; ... ;` = Complete；`;;` = Error。
- 新增子进程集成测试：输入 `;\nlet q = 1\n;\n:quit\n`，stdout 逐字 `<repl>.(top).q: 1\n`、stderr 空、exit 0。

### 2.4 formatter

- `preserves_raw_protected_regions_and_mixed_line_endings` 的 `;;` 改为配对 `;`（同行/混合换行、字符串/插值/注释保护区不变）。
- `lex_format_layout` 与 `lex` 的整 token 比较仍由 formatter 内部断言覆盖；`Token.semi_alone` 由 lexer 同源计算，测试通过。

### 2.5 旧 `;;` CLI/脚本夹具

| 文件 | 改动 | V2 断言 |
|---|---|---|
| `tests/cli.rs` 4 个 dump 用例 | `;;` → `;...;` | 日志 `basename.(top).z: 5`；`--json` 下写 stderr；非 json 写 stdout；顺序 A→z→B |
| `tests/cli_t14.rs` | `;;` → `; let z=1 ;` | `check` 仍零执行/零输出 |
| `tests/t14_cli_check.py` | 同上（2 处） | 117/117 |
| `tests/t16b_cli_check.py` | 侧效夹具 `;;` → 配对 `;`；**run-guard 迁移** | 38/38 |
| `tests/t21_cli_fmt.py` | `pipe_dump` 夹具改 V2 配对 `;` | 27/27 |

> **t16b run-guard 说明**：T30 旧断言“`run` 必须拒绝模块执行”在 V2 已不成立（模块执行启用）。现将两个用例改为 V2 等价断言：`run` 成功（`{"ok":true}`）且 `writeFile` 真实生效、无额外文件。属于语义迁移而非删除/弱化；请 team-lead 知会 test-engineer/architect。

## 3. 测试与真实计数

环境：Windows 10/11，Rust 1.90.0，`--offline --release`；`RUSTUP_HOME`/`RUSTUP_TOOLCHAIN` 指向项目内 `Temp/T30/rustup-home`（否则 process_control 夹具调用的 `Temp/toolchain/cargo/bin/rustc.exe` 会报 rustup 无默认工具链）。

### 3.1 Rust

| 目标 | 串行 | 默认并行 |
|---|---:|---:|
| lib | 615 | 615 |
| bin lfz | 68 | 68 |
| cli | 32 | 32 |
| cli_t12 | 12 | 12 |
| cli_t14 | 12 | 12 |
| cli_t16b | 7 | 7 |
| cli_t16c | 5 | 5 |
| cli_t17 | 9 | 9 |
| cli_t18a | 6 | 6 |
| cli_t18b | 3 | 3 |
| cli_t20 | 7 | 7 |
| cli_t21 | 5 | 5 |
| test_runner | 15 | 15 |
| unit | 26 | 26 |
| **合计** | **822 / 0** | **822 / 0** |

exit 0；日志 `Temp/V2-tooling/cargo-test-serial-final3.txt`、`cargo-test-parallel-final2.txt`。首次串行复跑出现 1 次既有 `process_control::windows::process_tests::descendant_holding_pipe_is_reaped_before_success` 计时 flake（left 258 / right 0），同命令重跑 822/0；并行运行 822/0。该用例不在本轮改动范围。

新增测试（17）：
- `test_runner` 8：byte-exact、diff offset/line-col、escape/context、attach 不增计数、`stdout` 非字符串、重复 path、`attach:true` 缺文件、旧条目无 stdout。
- `tests/cli.rs` 4：`expect.stdout` match（不回显）、`--json` 单行/计数、mismatch（exit1 + 偏移 15 + `stdout_diff`）、REPL 多行 `;`。
- `src/cli.rs` 2：REPL `;` probe 状态、REPL 多行会话成功。
- 迁移后原有断言保留（4 个 dump + 1 个 check + formatter 1）。

### 3.2 `lfz test`

- 二进制 SHA-256 `fc9544aecde57977ade1e53ce66f058470a2075be2185756d966419b583fce8a`。
- `lfz test --json`：`total=229 / passed=228 / failed=0 / errored=1`，exit 2。
- 与改动前基线逐条 `path<TAB>verdict` 比较：**0 差异**（`Temp/v2-runner-before.tsv` vs `v2-runner-final.tsv`）。
- 唯一 ERROR：`tests/lfz/test_dump.lfz`（line 16 col 1，`SyntaxError: ';;' 已废弃`）。该文件归 test-engineer。

### 3.3 补充 CLI 脚本（同一 SHA）

| 脚本 | 结果 |
|---|---|
| `tests/t14_cli_check.py` | 117/117，exit 0 |
| `tests/t16b_cli_check.py` | 38/38，exit 0 |
| `tests/t21_cli_fmt.py` | 27/27，exit 0 |

证据目录 `Temp/V2-tooling/final2/`。

### 3.4 手工证据

- 默认/显式 `lfz test` 非模块 debug file：`d.lfz.(top).x: 1`（不再是 `<command>`）。
- attach 匹配：`PASS`、`total=1`、程序输出不回显、stderr 空。
- attach 不匹配：exit 1、FAIL、偏移 15、`stdout_diff`；`--json` 仍单行。
- REPL：`<repl>.(top).q: 1`。

## 4. 未覆盖 / 残余

1. **`tests/lfz/test_dump.lfz` 仍是旧 `;;`**：`lfz test` 中为 ERROR；test_dump 重写与 3 条 `expect.stdout` attach（test_dump/test_switch/test_enum_import）由 test-engineer 完成。工具链部分已就绪，**不代改**。因此“默认集 248”未在本轮产生，不能把 229 冒充 V2 最终数。
2. **`expect.stdout` 捕获使用子进程**：父进程对每个带该字段的用例多一次 `lfz test --json` 子进程。当前 3 项量级可接受；若未来数百项 attach，需要改为 builtins 捕获 sink（跨 owner，需 team-lead 分配）。
3. **`eprint` 不属于逻辑 stdout**：子进程 `--json` 只把 `print`/调试日志转到 stderr；用例若同时 `eprint`，会混入捕获的 stderr，导致误判。当前契约为“程序正常 stdout”，文档已注明；不希望 `eprint` 进入 golden 的用例应避免。
4. **未实测 Linux/macOS**：本轮仅 Windows；路径/换行代码使用 pathlib 风格与 UTF-8，但未在 Linux 运行。
5. **t16b run-guard 语义迁移** 已如 §2.5 披露，需 architect/test-engineer 确认口径。
6. **未跑性能/黑盒新 19 例**：不属 tooling 本轮；`lfz test` 新总数由 test-engineer 迁移后填。

## 5. 变更文件

- `src/test_runner.rs`：`expect.stdout`/`attach`/重复 path/子进程捕获/首差报告 + 8 单测。
- `src/cli.rs`：`eval_case` 单文件图路径、help 文案、REPL 测试。
- `src/formatter.rs`：迁移 formatter 旧 `;;` 测试。
- `tests/cli.rs`：4 dump 迁移 + 3 `expect.stdout` e2e + REPL e2e。
- `tests/cli_t14.rs`、`tests/t14_cli_check.py`、`tests/t16b_cli_check.py`、`tests/t21_cli_fmt.py`：V2 夹具/语义迁移。
- `docs/tooling/runner-contract.md`：schema §3 与新增 §16。
- 本报告；STATUS/JOURNAL。

`git -c core.whitespace=cr-at-eol diff --check`（授权文件与全仓）exit 0。未提交。
