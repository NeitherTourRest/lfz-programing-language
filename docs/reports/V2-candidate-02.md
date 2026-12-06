# V2 工具链候选 02 报告（Cargo 版本 2.0.0）

> **发布后补记（2026-12-06）**：本报告为候选 02 构建快照。发布后已提交、创建 annotated tag `v2.0.0` 并推送 GitHub；最终发布状态以 `docs/reports/delivery-checklist.md` 顶部为准。

> 分支 `v2-language-identity`；任务：`V2-CANDIDATE-02-BRIEF.md`。
> 版本目标：`V2-contract` I8 / 待打标签 `v2.0.0`。
> tooling 本轮只改 `Cargo.toml` 的 `[package] version`，并由 `cargo build` 同步 `Cargo.lock`；未改 `src/**`、`tests/**`、`docs/spec/**`、需求/看板、app/docs/skill/PPT；未提交/委派；未跑性能/Agent。

## 0. 结论

1. 版本：`Temp/V2/candidate-02/lfz.exe --version` → **`lfz 2.0.0`**（stdout，exit 0）。
2. 候选 02：**1,488,384 B**，SHA-256 **`7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`**。
3. Rust 串行/默认并行：**825 passed / 0 failed**，exit 0。
4. 候选 02 `lfz test --json`：**248 / 248**，`failed=0`、`errored=0`，exit 0。
5. 旧 229：229 path 全部存在（missing=0）；唯一 verdict 变化 `tests/lfz/test_dump.lfz` **ERROR→PASS**；新增 19 全 PASS。
6. 28 项源码清单构建前后 **0 变化**；tooling diff 仅 `Cargo.toml` + `Cargo.lock` 的版本行。

## 1. 版本与候选

| 项 | 值 |
|---|---|
| 候选路径 | `Temp/V2/candidate-02/lfz.exe` |
| 字节 | **1,488,384** |
| SHA-256 | **`7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`** |
| `--version` | `lfz 2.0.0`（stdout，exit 0） |
| candidate-01 | 未覆盖，仍 `fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552`（1,484,288 B） |

Cargo diff（仅版本行）：

```diff
--- a/Cargo.toml
+++ b/Cargo.toml
-version = "1.4.0"
+version = "2.0.0"

--- a/Cargo.lock
+++ b/Cargo.lock
-version = "1.4.0"
+version = "2.0.0"
```

> `Cargo.toml` 保持仓库原有 LF 行尾；首次编辑产生的 CRLF 已还原，`git diff` 仅两行版本变化。

### 1.1 与 candidate-01 的差异

- tooling 本轮：`Cargo.toml`/`Cargo.lock` 版本 1.4.0 → 2.0.0。
- 源码基线另有 runtime 已验收 diff：`src/env.rs`、`src/evaluator.rs`（`V2-performance-fix.md`，825/825、248/248），非本轮 tooling 修改。
- 其余 24 个 `.rs` 与 candidate-01 清单 SHA 相同。

## 2. 回归

环境：Windows，Rust 1.90.0，`--offline --release`；`RUSTUP_HOME`/`RUSTUP_TOOLCHAIN` 指向项目内 `Temp/T30/rustup-home`。

| 命令 | 结果 | 日志 |
|---|---|---|
| `cargo test --offline --release -- --test-threads=1` | **825 passed / 0 failed**，exit 0 | `Temp/V2/tooling/candidate02-test-serial-final.txt` |
| `cargo test --offline --release`（默认并行） | **825 passed / 0 failed**，exit 0 | `Temp/V2/tooling/candidate02-test-parallel-final.txt` |
| `cargo build --offline --release` | exit 0（4 条既有 dead-code warning） | `candidate02-build-{1,2,3}.log` |

分项（串行/并行一致）：

```
lib 618 | bin 68 | cli 32 | cli_t12 12 | cli_t14 12
cli_t16b 7 | cli_t16c 5 | cli_t17 9 | cli_t18a 6 | cli_t18b 3
cli_t20 7 | cli_t21 5 | test_runner 15 | unit 26  = 825
```

## 3. `lfz test` 248

```powershell
& Temp/V2/candidate-02/lfz.exe test --json
# exit 0
```

```text
total=248 passed=248 failed=0 errored=0 ok=true
```

- JSON：`Temp/V2/tooling/candidate02-test-json.json`；逐例 path/verdict：`candidate02-test-json.tsv`。
- 人类可读：`candidate02-test-human.txt`，exit 0；stderr 仅为用例自身 `print`/`check` 警告。

旧 229 对比（`Temp/v2-runner-before.tsv` vs 候选 02 TSV）：

```text
old_total=229 new_total=248
old_missing=0
verdict_changes=1
tests/lfz/test_dump.lfz  ERROR  PASS
new_cases=19
nonpass_total=0
```

- 228 个旧 PASS 不变；`test_dump` 按 V2 重写后 ERROR→PASS。
- 新增 19 = 4 个正向 `tests/lfz/*.lfz` + 15 条解析期负例，全部 PASS。
- 完整记录：`Temp/V2/tooling/candidate02-old229-compare.txt`。

## 4. 源码清单（28 项）

- 清单：`src/**/*.rs`（26）+ `Cargo.toml` + `Cargo.lock`。
- 构建前：`Temp/V2/tooling/candidate02-source-before.json`，SHA-256 `f1982332343648d5708bbd96aeace3d50d363424e863692802333f980ca2c61e`。
- 构建后：`candidate02-source-after.json`，同 SHA-256；逐项 `MANIFEST_ZERO_DIFF`。

```text
src/ast.rs  3e7726fe116e9eeef33ff7d82199471c603f10ee999b422f3e865a9b6b7eeaff
src/builtins.rs  16329a073e6b963ae76d9c6026f19053a266d0191ba90c054db32aa15054ec85
src/cli.rs  5294aed75a24bf5e04bfad5609a2253ea3b0c1fad9adaa8e104bb1c1747e9071
src/csv.rs  b1012b4a54b4a902dc0d9765756bb93284faabc90310054b081eb5e78ca6d211
src/env.rs  0c4b6d472a00f4bb4b5e223b3a56df4eda420107abad24fb0bd7e2e9580c6a52
src/error.rs  c0823c93f80cddd75a4e0fc3fa63f097da5c68df9e957b6e56b17906fb8435a1
src/evaluator.rs  a212d08aba4cd5d3f95ef16c63a419aa99b9d63f6def2b1d8999cc05f32df563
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
Cargo.toml  a3186909b0e65761ba273ed04f3ee3bab50611171edff8814b49da87eb90b0bb
Cargo.lock  87017b35487b165c48dad950e032f0cbf4b25a9e2a170eefa46e3e321a4b3c09
```

## 5. 未覆盖 / 边界

1. **R304/T25 未跑**：按 brief 留给 perf 在候选 02 安静窗口执行；本报告不声称性能结论。
2. **Agent 测评未跑**；`tests/t30_csv_cli.py` 等补充脚本未在本轮重跑（不在 brief 范围）。
3. **Linux/macOS 未实测**；仅 Windows 本机。
4. 候选 02 为当前工作树（含 runtime 已验收修复）的固定字节；后续任何源码变更须新建候选，禁止覆盖 01/02。
5. `git -c core.whitespace=cr-at-eol diff --check` 仅授权文件 exit 0；快照时未提交；发布后已提交/tag/push（见顶部补记）。

## 6. 证据

- `Temp/V2/candidate-02/lfz.exe`
- `Temp/V2/tooling/candidate02-build-{1,2,3}.log`
- `Temp/V2/tooling/candidate02-test-{serial,parallel}-final.txt`
- `Temp/V2/tooling/candidate02-source-{before,after}.json`
- `Temp/V2/tooling/candidate02-test-json.{json,tsv,err}`、`candidate02-test-human.{txt,err}`
- `Temp/V2/tooling/candidate02-old229-compare.txt`
- 旧基线 `Temp/v2-runner-before.tsv`
