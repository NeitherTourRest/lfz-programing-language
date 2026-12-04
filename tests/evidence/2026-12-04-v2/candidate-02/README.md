# V2 最终候选 02 黑盒证据（2026-12-04）

- 二进制：`Temp/V2/candidate-02/lfz.exe`
- 大小：1,488,384 B
- SHA-256：`7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`
- `--version`：`lfz 2.0.0`（stdout，exit 0）
- 命令：`Temp\V2\candidate-02\lfz.exe test --json`（cwd = 仓库根）
- 结果：`total=248 / passed=248 / failed=0 / errored=0`，exit 0；两次逐例 path/verdict 相同。
- 官方 Rust：**825 / 825**（串行/默认并行；824 + runtime fast-path）。
- 构成：76 自动发现（`tests/lfz` 47 + `tests/csv` 29）+ 172 条 `cases.json` = 248；JSON 条目 175（172 用例 + 3 attach）。
- 旧 229：0 path 缺失；仅 `test_dump` `ERROR→PASS`；其余 228 不变；新增 19 全 PASS。
- `expect.stdout` golden：`test_dump` 581 B、`test_switch` 35 B、`test_enum_import` 24 B。
- `test_enum`：PASS；`attempt(() => Status["Missing"])` 三断言仍在（`!ok` / `FieldError` / `value == nil`）。

| 文件 | 内容 |
|---|---|
| `lfz-test-run1.json` | 第 1 次全量 `--json` |
| `lfz-test-run2.json` | 第 2 次全量 `--json` |
| `baseline-compare.txt` | 旧 229 path/verdict 对比 |
| `stdout-test_dump.txt` | `test_dump` golden 实际字节（581 B） |
| `stdout-test_switch.txt` | `test_switch` golden 实际字节（35 B） |
| `stdout-test_enum_import.txt` | `test_enum_import` golden 实际字节（24 B） |
