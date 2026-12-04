# V2 黑盒证据（2026-12-04）

## 当前：最终候选 02

- 分支：`v2-language-identity`
- 候选：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B
- SHA-256：`7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`
- `--version`：`lfz 2.0.0`（stdout，exit 0）
- 命令：`Temp\V2\candidate-02\lfz.exe test --json`（cwd = 仓库根）
- 结果：`total=248 / passed=248 / failed=0 / errored=0`，exit 0；两次运行逐例 path/verdict 相同。
- 构成：76 个自动发现 `.lfz`（`tests/lfz` 47 + `tests/csv` 29）+ `tests/cases.json` 172 条清单用例（JSON 条目 175，其中 3 条 `attach` 不计数）。
- 官方 Rust：**825 / 825**（串行/并行，824 + runtime fast-path）。
- `expect.stdout` attach（3）：`test_dump` 581 B、`test_switch` 35 B、`test_enum_import` 24 B。
- 旧 229：0 path 缺失；仅 `test_dump` `ERROR→PASS`；其余 228 verdict 不变；新增 19 全 PASS。
- 证据目录：`candidate-02/`（两次 JSON、三个 golden、旧 229 对比、README）。

## 历史

- **候选 01**：`Temp/V2/candidate-01/lfz.exe`，SHA-256 `fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552`；证据见 `candidate-01/`（未覆盖）。
- **tooling runner fc95**：`target/release/lfz.exe`，SHA-256 `fc9544aecde57977ade1e53ce66f058470a2075be2185756d966419b583fce8a`；本目录根下的 `lfz-test-*`、`baseline-compare.txt`、`static-check.txt`、`t30-csv-56-report.json`、`stdout-*.txt` 为该轮历史证据（248/248；56/56 未在候选 02 重跑）。

文件：

| 文件 | 内容 |
|---|---|
| `candidate-02/` | 当前候选 02：两次 `--json`、三个 stdout golden、旧 229 对比、README |
| `candidate-01/` | 历史候选 01：两次 `--json`、单例 `test_enum`、旧 229 对比、README |
| `lfz-test-run1.json` | 历史 fc95 runner 第 1 次全量 `--json`（单行 JSON） |
| `lfz-test-run2.json` | 历史 fc95 runner 第 2 次全量 `--json` |
| `lfz-test-human.txt` | 历史 fc95 非 `--json` 人类可读输出（248 行 PASS + 汇总） |
| `lfz-test-human.stderr.txt` | 历史 fc95 非 `--json` stderr（既有 `check` 非致命警告 15 B） |
| `baseline-compare.txt` | 历史 fc95 与 tooling 旧 229 基线逐 path/verdict 对比 |
| `static-check.txt` | 历史 staging 静态检查（JSON/`#42`/引用/attach） |
| `t30-csv-56-report.json` | 历史 T30 CSV 扩展 runner 56/56 报告（候选 02 未重跑） |
| `bug-20261204-01/` | 历史最小复现（候选 01 起已修复；`test_enum` 断言已回填） |
| `stdout-test_dump.txt` | 历史 fc95 `test_dump` 的 `expect.stdout` 实际字节（581 B，候选 02 相同） |
| `stdout-test_switch.txt` | 历史 fc95 `test_switch` 的 `expect.stdout` 实际字节（35 B，候选 02 相同） |
| `stdout-test_enum_import.txt` | 历史 fc95 `test_enum_import` 的 `expect.stdout` 实际字节（24 B，候选 02 相同） |

说明：`Temp/` 为本地运行目录，本目录是提交用的证据副本；`--json` 下 stdout 均为单行。
