# tooling-dev — 工作状态
> 最后更新：2026-12-03 22:55 by tooling-dev

## 当前状态
T30 **正式功能候选 02** 已从当前源码重建，并在该字节上完成本报告所列完整功能/旧回归验证；源码已停写。**非正式发布、非性能冻结结论、非独立验收**；未改 `src/`、`tests/`、`docs/spec/`、需求/看板，未构建 `dist`，未提交/打标签。

## 本轮产出
- 候选：`Temp/T30/functional-candidate-02/lfz.exe`，**1,209,344 B**，SHA-256 **`E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`**；`target/release/lfz.exe` 同 SHA；**候选 01 未覆盖**（`F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`，前后复核不变）。
- `Temp/T30/functional-candidate-02/`：`source-manifest.json` + `source-manifest-after.json`（28 项，构建/验证后 0 变化）、`build.log`、`cargo-test-serial.log`、`cargo-test-parallel.log`、`evaluator-reconstructed.rs`、`verification-summary.json`、全部候选实跑证据（test JSON/CSV/REPL/fmt/app/orders）。
- 报告：`docs/reports/T30-functional-candidate-02.md`。

## 实测数字（全部候选 02）
- Rust：串行与默认并行各 **789/0**，exit 0（lib 607 + main 58 + 集成/单元 124 + doc 0）。
- `cargo build --offline --release` exit 0（4 条既有 dead-code warning）。
- `test --json`：**229/229**，exit 0（旧 182 + 新 47）。
- `tests/t30_csv_cli.py`：**56/56**，exit 0，候选 SHA 前后一致。
- REPL **37/37**、fmt **27/27**，exit 0。
- 既有 10 套应用：**202/202，10/10 exit 0**（7/38/40/33/37/14/9/6/11/7）；订单示范附加 15/15。
- 与 01：26/28 源相同；csv/evaluator 仅 `cfg(test)`（csv 生产前缀 `BC52CFA5…ABC1BB`，evaluator 重建 285,884 B `6C046F9D…F2D3E`）；二进制 24 B 差异仅在 PE 头/.rdata，`.text` 相同。

## 进行中 / 阻塞
无产品失败。唯一环境问题：`verify_toolplan.py` 硬编码 `Temp/T18-A-tooling/fixture.exe`（SHA `51B83F05…7BEE`）在本工作区缺失；已从父级项目 Temp 只读复制同字节夹具补齐后 7/7 通过，失败原件 17 行保留于 `app/toolplan-missing-fixture.error.log`，来源已在报告/ADR 披露。

## 下一步
perf/AI/verifier 可直接把上述候选路径与 SHA 作为冻结字节；任何源码再变更必须新建 `functional-candidate-03`，禁止覆盖 02。正式发布/`dist`/标签仍由 team-lead 决定。

## 关键经验
1) 重建后必须以**逐文件 SHA** 而非文件大小判定源码是否停写；2) release 重链接会使 PE 时间戳/`.rdata` GUID 变化，SHA 不同不等于代码不同——需按段比对并仍以重跑证据为准；3) 既有 verify 脚本参数接口不统一（`--lfz` vs `--binary`，部分无 `--expected-sha`），必须读源码后逐套传真实 SHA/新输出路径；4) 环境夹具缺失要保留原始失败流、记录来源 SHA，不得用不同副本冒充。
