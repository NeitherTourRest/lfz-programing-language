# V2 candidate-01 黑盒证据（2026-12-04）

- 二进制：`Temp/V2/candidate-01/lfz.exe`
- SHA-256：`fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552`
- 命令：`Temp\V2\candidate-01\lfz.exe test --json`（cwd = 仓库根）
- 结果：`total=248 / passed=248 / failed=0 / errored=0`，exit 0；两次逐例 path/verdict 相同。
- `test_enum`：PASS；`bug-20261204-01` 断言已回填（`attempt(() => Status["Missing"])` → `!ok` / `FieldError` / `value == nil`）。
- 旧 229：0 path 缺失；仅 `test_dump` `ERROR→PASS`；其余 228 verdict 不变；新增 19 条全 PASS。
- `tests/cases.json` 条目仍 175（172 用例 + 3 attach），默认总数仍 **248**，未新增第 249 例。

| 文件 | 内容 |
|---|---|
| `lfz-test-run1.json` | 第 1 次全量 `--json` |
| `lfz-test-run2.json` | 第 2 次全量 `--json` |
| `test_enum-only.json` | `test_enum.lfz` 单例 PASS |
| `baseline-compare.txt` | 旧 229 path/verdict 对比 |
