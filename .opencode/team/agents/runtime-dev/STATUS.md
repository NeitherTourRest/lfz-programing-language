# runtime-dev 状态

2026-12-03 22:25：T30-05D CSV 两内置资源补证完成，源码停写待独立审阅。仅改 `src/evaluator.rs` 内嵌测试区（`t30_csv_builtin_tests`，新增 6 条）与已审 `src/csv.rs` 的 `#[cfg(test)]` 见证（trigger_at / CancelAndDeadline / CancelAndPause）；未改生产逻辑、旧测试断言、reader/value/env/AST/parser/error/modules/lib/spec/需求/看板。`src/csv.rs` 生产前缀 UTF-8 SHA256 仍 `BC52CFA5…ABC1BB`；固定候选01 `F95889A6…BEEA374` 未重建。

证据（项目内新日志，不覆盖旧/01）：
- `Temp/T30/csv-builtins-resource-target-01.txt`：exit0，模块 14/14（8 旧 + 6 新）。
- `Temp/T30/csv-builtins-resource-target-02-nocapture.txt`：`[05D-construct] groups=10000 prefix=30000 copies=30032 total=40000`；`[05D-last-agg] copies=30000 construction=0`；`[05D-read] copies=1`；deadline/priority 均 copies=30032；Windows `mid_call_exclusive_open_ok=Some(false)`。
- `Temp/T30/csv-builtins-resource-full-serial-01.txt`：exit0，789/789（lib607 + main58 + 集成124），0 failed/ignored/filtered，doc0。
- `Temp/T30/csv-builtins-resource-full-parallel-01.txt`：exit0，789/789（默认并行，无测试污染）。

未证/限制：非 Windows 未测；`csv_decimal_i64` 全量扫描、HashMap 单次表分配、克隆等单次 std 操作按契约非硬实时；csvRead 的构造内注入未单独做（其定向注入在 reader 解码，构造内由 csvGroupSum 覆盖）。不做性能/候选/提交。

进行中：无。下一步：交 team-lead 安排 05D 两内置及新增资源证据统一独立审阅；正式性能窗口仍未 GO。
