# test-engineer — 工作状态
> 更新：2026-12-03 22:29

## 当前状态
T30 55 项新黑盒已按 `docs/tooling/runner-contract.md` 的真实发现规则**迁入默认一键 `lfz test`**，并保留扩展进程级 runner。固定功能候选 01（`Temp/T30/functional-candidate-01/lfz.exe`，1,209,344 字节，SHA-256 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`）实跑前后 SHA 一致。

- **默认一键**：`& $candidate test` → **229/229 PASS、0 FAIL、0 ERROR、exit 0**；旧 182 全部保留且全 PASS，新增 47（`tests/csv/` 29 个自动 `.lfz` + `tests/cases.json` 18 条夹具）；连续两次逐例 path/verdict 相同。
- **扩展进程验收**：`python -B tests/t30_csv_cli.py --binary $candidate` → **56/56 PASS、0 FAIL、exit 0、SHA_UNCHANGED true**（路径更新为 `tests/fixtures/t30/ext`，新增第 56 例 `R142-limit_n1_field3-csv_read`）。
- **审计建议补强**：字段 1 N+1 例保留，新增字段 3 例（首个超限字节为 `paid` 的 `d`，record 2/line 2/byte-column 16777217/**field 3**/offset 16777237）；CSV 数据错误脚本侧 span 由默认 `attempt` 用例（line 4/col 23）与扩展 runner 的 `script_pos`（read 2:12、group 2:14）断言。
- **保留**：旧 `tests/cases.json` 139 条 JSON 逐项相等；旧 `tests/lfz/*.lfz` 未改；旧审计与 `Temp/T30-blackbox/run-01/run-02` 未覆盖；`src/` 本任务一行未改；未发现产品缺陷。

## 产出
- `tests/csv/*.lfz`（29）：自包含记录/CSV 正例、边界、限额、span。
- `tests/fixtures/t30/{data,record,csv_neg,ext}/`：23 个小 CSV 数据夹具、18 个负例/依赖脚本、21 个 argv 扩展脚本（逐字节复制）。
- `tests/cases.json`：追加 18 条（139→157），旧条目不动。
- `tests/t30_csv_cli.py`：路径更新、56 例、`script_pos`、内建前后 SHA。
- `docs/reports/T30-blackbox-migration.md`：迁移报告（映射/计数/命令/边界）。
- `docs/reports/T30-blackbox-plan.md`、`T30-blackbox-results.md`：追加迁移注记。
- `Temp/T30-migration/`：`baseline-182.json`、`after-default.json`、`after-default-run2.json`、`default-plain-console-utf8.log`、`ext-56/{report.json,raw/}`、`migration-evidence.json`、`verify_preservation.py`、`make_fixtures.py`、`make_neg_scripts.py`。

## 阻塞 / 下一步
等 team-lead 复核后交 verifier 独立复跑（229 默认 + 56 扩展）。同宿主资源释放、内部 8KiB poll、取消优先级仍归 Rust 与独立 verifier，CLI 成绩不替代。`tests/REPORT.md`/`coverage-matrix.md` 保持 2026-12-01 历史快照未改写，T30 当前口径以迁移报告为准。无产品阻塞。

## 关键经验
- `cases.json` schema 只有 `path`/`name`/`expect.error`，**无 line/col/message/span**；精确位置只能写在 LFZ 脚本（`attempt` 错误对象含 `line`/`col`）或扩展 runner。
- 默认 runner 不改变 cwd：`tests/fixtures/...` 必须按仓库根相对路径引用；运行期临时文件只写 `Temp/t30_mig_*`。
- `argv()` 驱动的 21 个 T30 脚本不能放自动发现域，放 `fixtures/` 下由扩展 runner 显式跑。
- 16MiB 记录可在 LFZ 运行期用 `repeat(n, "x") + writeFile` 生成（约 0.5s），不入库。
- 模块用例用 `import dep from "../fixtures/t30/record/record_module_dep.lfz"` 可在自动发现脚本中工作（依赖在 fixtures 下不被单独发现）。
- `class` 仍是保留 token，attempt 错误只能 `r.error["class"]`。
