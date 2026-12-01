# tooling-dev — 工作状态
> 最后更新：2026-12-01 by tooling-dev

## 当前状态
完成 Linux 兼容性测试门禁修复（任务范围仅此一项）。只改 `tests/cli_t18a.rs`、`tests/cli_t18b.rs` 两个 Windows 专属集成测试文件；未改产品源码、未改其他测试、未碰 README/文档、未 git commit/push。

## 本轮产出
- `tests/cli_t18a.rs`：文件首新增 2 行——`// Windows 专属能力测试，非 Windows 平台由产品返回 Unsupported` + `#![cfg(windows)]`。6 个测试函数、夹具与断言一字未改。
- `tests/cli_t18b.rs`：同上处理；3 个测试函数、断言一字未改。
- 换行风格按原文件保持：`cli_t18a.rs` 全 LF（现 24 LF / 0 CRLF），`cli_t18b.rs` 全 CRLF（现 18 CRLF / 0 bare LF）；两文件均 UTF-8 无 BOM。

## 验证证据（2026-12-01）
- Windows 本机（`Temp/toolchain/cargo/bin/cargo.exe`，CARGO_HOME/RUSTUP_HOME 指向 `Temp/toolchain/{cargo,rustup}`，TEMP/TMP 指向项目 `Temp`）：`cargo test --release` **exit 0，726 passed / 0 failed / 0 ignored**；`tests/cli_t18a.rs` 6 项与 `tests/cli_t18b.rs` 3 项照常执行并全 ok。
- WSL2 Ubuntu 24.04（cargo/rustc 1.100.1，工作副本 `~/lfz-linux`，md5 与 Windows 侧一致）：`cargo test --release --no-fail-fast` **exit 0，693 passed / 0 failed / 0 ignored**。差额 33 = 24 个 Windows 专属单元测试 + 9 个被整文件跳过的集成测试（6+3），与 facts.md 预期一致。Linux 侧 t18a/t18b 仍作为空 crate 编译并列出 `running 0 tests`，未新增告警（现存 5 条 dead-code 为 Windows 专属分支，修复前既有）。
- 原始日志（UTF-8 无 BOM）：`Temp/2026-12-01/tooling/windows-cargo-test.txt`（54,351 B）、`Temp/2026-12-01/tooling/linux-cargo-test.txt`（52,451 B）；同步/复跑脚本 `Temp/2026-12-01/tooling/wsl-sync-test.sh`。

## 进行中 / 阻塞
无。

## 下一步
- team-lead 转达 verifier / 文档口径：Linux 计数由 696/6 改为 **693/0**，Windows 仍 **726/0**。
- 若后续要在非 Windows 保留部分可测语义，应另立任务与方案（不在本轮范围）。

## 关键经验
- 平台门禁优先用 crate 级 `#![cfg(windows)]`：Windows 侧零改动、断言不减少；逐测试 `cfg_attr` 容易漏改且噪音大。
- 集成测试整文件 cfg 掉后不会消失，cargo 仍会编译该 crate 并输出 `running 0 tests`，因此"运行到的二进制数"不变、只有用例数减少 9。
- 本仓库测试文件换行风格不一致（LF / CRLF 混存），编辑前先按字节统计 CRLF/bare LF，改后复核，避免整文件换行翻转。

## 既有工作提示
此前 T22 私有 Windows ConPTY 六组对照报告：`docs/reports/T22-tooling.md`；证据索引 `docs/tooling/evidence/T22/manifest.json`。三轮源码阅读注释（2026-11-21）已交主调度，未编译/未跑测试，结论以主调度统一验证为准。
