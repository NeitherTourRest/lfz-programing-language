# test-engineer — 工作状态
> 更新：2026-12-04 20:36（最终候选 02 证据刷新）

## 当前状态
V2 黑盒已绑定**最终候选 02**：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`，`--version=lfz 2.0.0`。
- `lfz test --json`：**248 / 248 PASS，0 FAIL，0 ERROR，exit 0**；两次逐例 path/verdict 相同。
- 官方 Rust：**825 / 825**（串行/并行；824 + runtime fast-path），当前发布候选计数。
- 构成：**76 自动发现（`tests/lfz` 47 + `tests/csv` 29）+ 172 条 `cases.json` = 248**；JSON 条目 175，3 attach 不计数。**未新增第 249 例**。
- attach golden（候选 02 实测）：`test_dump` **581 B**、`test_switch` **35 B**、`test_enum_import` **24 B**；逐字节匹配。
- 旧 229：0 path 缺失；仅 `test_dump` `ERROR→PASS`；其余 228 verdict 不变；新增 19 全 PASS。
- `test_enum`：PASS；`attempt(() => Status["Missing"])` 三断言仍在（`!ok` / `FieldError` / `value == nil`），`bug-20261204-01` 关闭。
- `;;`：`tests/lfz`、`tests/csv`、`tests/cases.json` 0 命中；仅负例 `tests/fixtures/v2/neg/legacy_double_semi.lfz` 含 `;;`（`stage-manifest.json` 文本除外）。
- **文档计数修正（2026-12-04 20:54）**：`docs/reports/V2-blackbox.md §9` 的 `822/0` 已改为 **825/825**（历史 tooling 中间态 822 标注）；`tests/REPORT.md`/`coverage-matrix.md` 当前段无 822/824 残留（仅 824+fast-path 说明）。
- T30 CSV 56/56 为 fc95 历史证据，**候选 02 未重跑**。

## 本轮产出/变更
- `tests/evidence/2026-12-04-v2/candidate-02/`：两次全量 JSON、三个 golden、旧 229 对比、README。
- `tests/evidence/2026-12-04-v2/README.md`：当前段改为候选 02；候选 01 与 fc95 标为历史。
- `tests/REPORT.md`：V2 段候选 02 SHA/路径/版本、Rust 825、证据目录。
- `tests/coverage-matrix.md`：顶部候选 02 + Rust 825；enum 证据目录改 candidate-02。
- `docs/reports/V2-blackbox.md`：当前候选 02 SHA/路径/版本、Rust 825；bug 标记已修复（历史单）。
- 本 STATUS/JOURNAL；`git diff --check`（本人文件）exit 0。

## 阻塞 / 下一步
- **无阻塞**。
- 历史保留：`candidate-01/`、父目录 fc95、`V2-candidate-01/02` 等历史证据未覆盖；当前文档中的旧引用均已标历史。
- 待 verifier 独立复跑候选 02 的 248 / 三个 golden / 旧 229。
- 外部补充 harness（T12/T13/T14/T15/T19/T34/T35/T33）仍待 tooling/verifier；其他 owner 清 `;;`。

## 关键经验
- 候选 02 与 01 的黑盒结果一致（248、golden 字节、旧 229），差异仅在 Cargo 版本与 runtime fast-path（Rust 824→825）。
- 文档中当前候选只写 candidate-02；candidate-01/fc95 必须明确标“历史”，避免把旧证据当最终候选。
- 56/56 未在候选 02 重跑，不能写成候选 02 结果；只能标 fc95 历史。
