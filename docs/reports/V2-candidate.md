# V2 工具链候选 01 报告

> 分支 `v2-language-identity`；任务：冻结前最后一步（注释清理 + 完整回归 + 候选构建 + `lfz test` 248 核对）。
> 范围：只读/验证；仅清理 tooling-owned 源码注释（本文件所涉文件未改代码/测试行为）。未改 core/runtime、测试资产、spec/需求/看板；未提交/委派；未跑性能/Agent。

## 0. 结论

1. **注释清理**：`src/cli.rs`、`src/formatter.rs`、`src/test_runner.rs` 中已无旧 `;;` 注释；仅保留 `src/cli.rs` 的一条负例测试字符串 `probe_repl_input(";;\n")`（按要求保留）。
2. **Rust 回归**：串行与默认并行均 **824 passed / 0 failed**、exit 0（lib 617、bin 68、cli 32、t12 12、t14 12、t16b 7、t16c 5、t17 9、t18a 6、t18b 3、t20 7、t21 5、test_runner 15、unit 26）。
3. **候选 01**：`Temp/V2/candidate-01/lfz.exe`，**1,484,288 B**，SHA-256 **`fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552`**；与 `target/release/lfz.exe` 同 SHA。
4. **`lfz test --json`**：**248 / 248**，`failed=0`、`errored=0`，exit 0。
5. **旧 229 对比**：229 个 path **全部存在**（missing=0）；唯一 verdict 变化为 `tests/lfz/test_dump.lfz` **ERROR → PASS**（已按 V2 重写）；新增 19 条，零回归。

## 1. 注释清理

| 文件 | 旧 `;;` 注释 | 保留项 |
|---|---|---|
| `src/cli.rs` | 无 | 负例 `parser::probe_repl_input(";;\n")`（迁移错误测试） |
| `src/formatter.rs` | 无 | 无 |
| `src/test_runner.rs` | 无 | 无 |

- 全局 `git grep -n ";;" -- src` 仍命中：`src/error.rs` 的迁移错误消息、`src/lexer.rs`/`src/parser.rs` 的 core-owned 测试与注释；均不在 tooling 本轮清理范围。
- 本轮**未改**任何源码行为；上述三文件在源码清单中的 SHA 以第 3 节为准。

## 2. 回归命令与结果

环境：Windows，Rust 1.90.0，`--offline --release`；`RUSTUP_HOME`/`RUSTUP_TOOLCHAIN` 指向项目内 `Temp/T30/rustup-home`（否则 process_control 夹具的 rustc 代理会报无默认工具链）。

| 命令 | 结果 | 日志 |
|---|---|---|
| `cargo test --offline --release -- --test-threads=1` | **824 passed / 0 failed**，exit 0 | `Temp/V2/tooling/cargo-test-serial.txt` |
| `cargo test --offline --release`（默认并行） | **824 passed / 0 failed**，exit 0（第二次运行） | `Temp/V2/tooling/cargo-test-parallel-2.txt` |
| `cargo build --offline --release` | exit 0（4 条既有 dead-code warning） | `Temp/V2/tooling/build.log` |

> 并行首次运行出现 1 次既有 `process_control::windows::process_tests::descendant_holding_pipe_is_reaped_before_success` 计时 flake（left 258 / right 0），日志保留为 `cargo-test-parallel.txt`；同命令重跑 824/0（`cargo-test-parallel-2.txt`）。该用例不在本轮改动范围。

分项（串行/并行一致）：

```
lib 617 | bin 68 | cli 32 | cli_t12 12 | cli_t14 12
cli_t16b 7 | cli_t16c 5 | cli_t17 9 | cli_t18a 6 | cli_t18b 3
cli_t20 7 | cli_t21 5 | test_runner 15 | unit 26  = 824
```

## 3. 候选 01

- 路径：`Temp/V2/candidate-01/lfz.exe`
- 字节：**1,484,288**
- SHA-256：**`fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552`**
- `target/release/lfz.exe` 同 SHA；构建后源清单 0 变化。

### 3.1 源码清单

- 清单：`src/**/*.rs` + `Cargo.toml` + `Cargo.lock`，共 **28 项**（26 个 `.rs` + 2 个 Cargo 文件）。
- 构建前：`Temp/V2/tooling/source-manifest-before.json`，SHA-256 `ec5862c2f9eb9d3d42f034d48f5dfa3738a074838aa701c332090de331f81925`。
- 构建后：`Temp/V2/tooling/source-manifest-after.json`，同 SHA-256。
- 对比：`MANIFEST_ZERO_DIFF`（逐项 path/bytes/sha256 无差异）。

逐项 SHA（路径 + SHA-256）：

```text
src/ast.rs  3e7726fe116e9eeef33ff7d82199471c603f10ee999b422f3e865a9b6b7eeaff
src/builtins.rs  16329a073e6b963ae76d9c6026f19053a266d0191ba90c054db32aa15054ec85
src/cli.rs  5294aed75a24bf5e04bfad5609a2253ea3b0c1fad9adaa8e104bb1c1747e9071
src/csv.rs  b1012b4a54b4a902dc0d9765756bb93284faabc90310054b081eb5e78ca6d211
src/env.rs  bd93cef43bb5079ee042dd8334ba20a2bd03768c44644b75df28f3bead349629
src/error.rs  c0823c93f80cddd75a4e0fc3fa63f097da5c68df9e957b6e56b17906fb8435a1
src/evaluator.rs  e25d847d8af81287edeb0e35ae2aa457591d7369e4b76dadde8bbd6728843582
src/formatter.rs  c5044eaa3ce95035df6e416f8162e319bab4896537ca1516bfc56d86b8640001
src/http_control.rs  b66ba32b2b29b7feb89bf2e9c056a7b845300a2bb8d2bfecd029b2875c2cee20
src/http_control/windows.rs  ab1a2a48e5cb07503c554cebcc1ff6833c557f3380e794888ff3e51d732977bc
src/json.rs  81f16662ee47695c9cc6730a1af0f1ab0efa837f052e34d615becec626a6b149
src/json_codec.rs  c9dd8189d70e2f639163e02372b851c1784e6c3ad838e1a0dcd043179b44cecb
src/lexer.rs  1221ebbe5139f0dd7ab6abfe98ce2abcf965ff38e355a438e53ccf58a4b7f761
src/lib.rs  11f17548ee887f56ef55afa9910ecba2daabfbdd211148ebc4657f92822c5a79
src/line_reader.rs  271d9895b253b181928afabd756d4a5d289de914eb8262a7ea5960c917a23720
src/loader.rs  0b5483232dc0dc7d9f764a8c7832007e6b9bc27f94bfa60b0fd7be52d7dd8137
src/main.rs  21abf320c4b3fe69ecffd46a5caa1c7a163fb249a5c6b3d49467f971000382fe
src/modules.rs  405cd88d8b0d1da77f0eb6343fba8a42fec4cdd05a186bfb608e06cdf3508afb
src/parser.rs  1ab0b1028cb69f4ebba0cd2a34571e67185074f9d1c3067714ea8b9dd175af69
src/process_control.rs  8cbac288b3e4f779626d410dedf74397f4a1be3a8c8a3d6c9c8c4733eba0512d
src/process_control/fixture.rs  d8e54fdb543cdaede3fa6fb9e335e4c4a17d0f080c24e93938220a6fe277f654
src/process_control/windows.rs  2ffd5e9b4bc1e592ebf3bc4bae287a5137d8e03c4d62820572d9a6546f8d4719
src/source.rs  a30ecba9d58361e2e08f84ff0852d3285a380bec787126415576d19d4583a604
src/span.rs  b8b393294a025535b865ba6f6cf985f4107fe8df4b3b670b990dbbc74b8c29bc
src/test_runner.rs  44ba7d5cc456984cfaa5274d413e17c0f224087233a6e615b48c6136f681a19f
src/value.rs  08f2a8db0d8aa0fb6287f75e42c92622f90b18f730fbc916a1b0ce19749ddb30
Cargo.toml  3de5889ee15dd28bfa94615521f841318cf4fdb1aaf53a0fc989a4087b5f1b2c
Cargo.lock  f08605b7de0d2364bc44634eeb4da3b323c450bd936305b9060ad21181dd256c
```

## 4. `lfz test` 248 与旧 229

命令（cwd=项目根，候选字节不变）：

```powershell
& Temp/V2/candidate-01/lfz.exe test --json
# exit 0
```

结果：

```text
total=248 passed=248 failed=0 errored=0 ok=true
```

- JSON：`Temp/V2/tooling/test-json.json`；逐例 path/verdict：`test-json.tsv`。
- 人类可读：`Temp/V2/tooling/test-human.txt`，exit 0，汇总 248/248；stderr 为用例自身 `print`/`check` 警告，不是 runner 错误。
- 构成：47 `tests/lfz/*.lfz` + 29 `tests/csv/*.lfz` + 172 清单用例（`cases.json` 175 条 − 3 条 attach）= 248；3 条 attach（test_dump/test_switch/test_enum_import）不增计数。

旧 229 对比（`Temp/v2-runner-before.tsv` vs `Temp/V2/tooling/test-json.tsv`）：

```text
old_total=229 new_total=248
old_missing=0
verdict_changes=1
tests/lfz/test_dump.lfz  ERROR  PASS
new_cases=19
```

- 229 个旧 path 全部出现在新集合；唯一 verdict 变化是 `test_dump` 从旧 `;;` 的 ERROR 变为 V2 PASS。
- 新增 19 = 4 个正向 `tests/lfz/*.lfz`（enum/enum_import/switch/named_args）+ 15 条解析期负例（`tests/fixtures/v2/neg/*.lfz`）。
- 完整对比日志：`Temp/V2/tooling/old229-compare.txt`。

## 5. 未覆盖 / 边界

1. **未跑性能（R-304/T25）与 Agent 对照**；本报告只覆盖构建、Rust 回归与 `lfz test`。
2. **未实测 Linux/macOS**；仅 Windows 本机。
3. **enum 断言回填**：任务书要求交 test-engineer 回填 enum 断言；本轮未改测试资产。
4. **并行首跑 flake**：既有 `process_control` 计时用例 1 次失败已保留原始日志，重跑 824/0；不属本轮改动。
5. `git -c core.whitespace=cr-at-eol diff --check` 全仓 exit 0（仓库为 CRLF 工作树；默认 `git diff --check` 会把 CR 当行尾空白，团队既有口径使用 `cr-at-eol`）。
6. 候选 01 为当前源码字节的固定副本；后续任何源码变更需新建候选，禁止覆盖。

## 6. 证据路径

- `Temp/V2/candidate-01/lfz.exe`
- `Temp/V2/tooling/{build.log,cargo-test-serial.txt,cargo-test-parallel.txt,cargo-test-parallel-2.txt}`
- `Temp/V2/tooling/{source-manifest-before.json,source-manifest-after.json}`
- `Temp/V2/tooling/{test-json.json,test-json.tsv,test-json.err,test-human.txt,test-human.err,old229-compare.txt}`
- 旧基线 `Temp/v2-runner-before.tsv`
