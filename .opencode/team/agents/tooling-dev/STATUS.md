# tooling-dev — 工作状态
> 最后更新：2026-12-06 by tooling-dev

## 发布后补记（2026-12-06）
V2.0.0 已由 release-manager 提交/tag/push：HEAD `b85e42a`（后续另有文档提交），tag `v2.0.0` 对象 `2a74af32…`→`e9b4519`，远端 `v2-language-identity` 已推送。`docs/reports/V2-candidate-02.md` 仅为候选构建快照，已加顶部补记并把“未提交、未打 tag”改为“快照时未提交；发布后已提交/tag/push”。最终发布状态以 `docs/reports/delivery-checklist.md` 顶部为准。

## 当前状态
V2 candidate-02 已构建并验证：Cargo 版本对齐 `2.0.0`，候选 `lfz 2.0.0`；Rust 825/825、`lfz test` 248/248、旧 229 零丢失。源码已停写；未跑 R304/Agent，未改 tests/docs/app/skill/PPT。candidate-01 未覆盖。

## 本轮产出
- 候选：`Temp/V2/candidate-02/lfz.exe`，**1,488,384 B**，SHA-256 **`7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`**；`--version` = `lfz 2.0.0`，exit 0。
- `docs/reports/V2-candidate-02.md`（不覆盖 `V2-candidate.md`）。
- 证据 `Temp/V2/tooling/`：build 日志、串行/并行测试、source manifest before/after、`lfz test` JSON/人类输出、旧 229 对比。
- tooling diff：仅 `Cargo.toml`/`Cargo.lock` 版本 1.4.0→2.0.0（`Cargo.toml` 保持 LF，diff 仅两行）。

## 实测数字
- Rust 串行：**825 / 0**，exit 0（lib 618、bin 68、cli 32、t12 12、t14 12、t16b 7、t16c 5、t17 9、t18a 6、t18b 3、t20 7、t21 5、test_runner 15、unit 26）。
- Rust 默认并行：**825 / 0**，exit 0。
- 候选 02 `lfz test --json`：**248/248**，`failed=0/errored=0`，exit 0；人类输出 exit 0。
- 旧 229：`old_missing=0`；唯一变化 `tests/lfz/test_dump.lfz` ERROR→PASS；新增 19 全 PASS。
- 源码清单 28 项构建前后 `MANIFEST_ZERO_DIFF`，manifest SHA-256 `f1982332343648d5708bbd96aeace3d50d363424e863692802333f980ca2c61e`。
- `git -c core.whitespace=cr-at-eol diff --check` 授权文件 exit 0。

## 进行中 / 阻塞
- 无。
- R304/T25 留给 perf 在 candidate-02 安静窗口；本轮未跑。

## 下一步
perf 可直接绑定候选 02 跑 R304/T25；test-engineer/verifier 可用同一 SHA 复核。任何源码变更须新建候选 03，禁止覆盖 01/02。

## 关键经验
1) version 改动后 `cargo build` 会同步 `Cargo.lock`；需先完成同步，再做 build 前后 manifest 对比，才能证明 0 变化。
2) 编辑工具可能把 `-text` 的 `Cargo.toml` 改成 CRLF；必须还原 LF，否则 diff 会显示整文件重写，违背“仅版本行”。
3) 候选 02 的源码基线包含 runtime 已验收的 env/evaluator 热路径修复；tooling 只贡献 Cargo 版本，报告需分开说明。
