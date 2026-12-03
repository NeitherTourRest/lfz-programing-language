# T30-05A 运行时基础接口：RED / GREEN / 全量回归

2026-12-03；仅 `src/value.rs`、`src/env.rs` 及其内嵌测试。依据 `docs/spec/T30-contract.md` §2/§5.1、team-lead `T30-05A-BRIEF.md`。未修改 AST、evaluator、CSV、旧测试或 spec；该结果不是 CSV/整项 T30 验收。

## 可复现环境

PowerShell 5.1，在当前项目根目录执行；沿用 `docs/reports/T30-environment.md` 修正后的真实夹具及项目内 rustup junction（已经准备好，**不能改用空的 RUSTUP_HOME**）。工具链二进制在同级 `..\toolchain` 仅读；所有 Cargo 缓存、构建和临时目录在本项目 `Temp/T30`；未覆盖 `Temp/T30/cargo-test-offline-release*.txt` 基线日志。

```powershell
$root=(Get-Location).Path
$bin=Join-Path (Split-Path $root -Parent) 'toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin'
$env:CARGO_HOME=Join-Path $root 'Temp\T30\cargo-home'
$env:RUSTUP_HOME=Join-Path $root 'Temp\T30\rustup-home'
$env:RUSTUP_TOOLCHAIN='1.90.0-x86_64-pc-windows-msvc'
$env:CARGO_TARGET_DIR=Join-Path $root 'Temp\T30\target'
$env:TEMP=Join-Path $root 'Temp\T30\tmp'
$env:TMP=$env:TEMP
$env:RUSTC=Join-Path $bin 'rustc.exe'
$env:PATH="$bin;$env:PATH"
New-Item -ItemType Directory -Force -Path $env:CARGO_HOME,$env:TEMP | Out-Null
# 每次分别运行下面的 cargo 命令，合并 stderr/stdout 到不同日志；结束后核 $LASTEXITCODE
```

## 先红后绿

先只加入 5 条真正测试，不加接口，运行：

```powershell
& (Join-Path $bin 'cargo.exe') test --offline --release --lib t30_ -- --test-threads=1 2>&1 | Tee-Object -FilePath 'Temp/T30/runtime-foundation-red.txt'
$LASTEXITCODE
```

真实结果 **exit 101**，编译失败 **8 × E0599**：`Value::try_object_with_poll`、`StructObj::try_from_fields_with_poll`、`Env::define_immutable_batch` 缺失；**不是**测试断言失败。完整日志 `Temp/T30/runtime-foundation-red.txt`（14,912 bytes）。

最小实现三个约定签名后，同命令将日志路径改为 `Temp/T30/runtime-foundation-green.txt`：**5 passed / 0 failed / exit 0**，544 旧 lib 测试被筛选而非声称已跑。五条名：

- `env::tests::t30_batch_publishes_ordered_immutable_slots_without_replacing_captured_cell`
- `value::tests::t30_polled_object_preserves_order_duplicates_and_old_constructor`
- `value::tests::t30_polled_builder_counts_fields_including_empty_and_duplicate_keys`
- `value::tests::t30_polled_builder_counts_utf8_bytes_and_crosses_short_remainder`
- `value::tests::t30_polled_builder_error_drops_owned_fields_and_propagates_nonclone_error`

覆盖当前环境有序 immutable 新槽、空批及旧共享 cell 不被覆盖；新旧对象字段序、重复键 first-match 和空对象双 poll；8193 空/短键字段阈值、长 UTF-8 键的内部字节阈值、剩 1 字节但下一标量占 3 字节时轮询并保存字符；内部第 2 次 poll 返回私有非 Clone 错误，错误值原样上抛，Rc/Weak 证明失败字段释放。无测试专用生产钩子。新对象用成功的已建索引直接包装，未再调用旧无轮询构造器。

## 全套 Rust 回归与结构

```powershell
& (Join-Path $bin 'cargo.exe') test --offline --release -- --test-threads=1 2>&1 | Tee-Object -FilePath 'Temp/T30/runtime-foundation-full-serial.txt'
$LASTEXITCODE
git diff --check -- src/value.rs src/env.rs
git diff --stat -- src/value.rs src/env.rs
```

真实运行：lib **549/0**、main **58/0**、12 个 integration 目标 **124/0**，doc-tests 0；总 **731 passed / 0 failed / 0 ignored、exit 0**；完整 `Temp/T30/runtime-foundation-full-serial.txt`（112,796 bytes）。diff check **exit 0**（Git 提醒 LF→CRLF 非 diff-check 失败）。stat：`src/env.rs | 31 +`、`src/value.rs | 130 +`，合计 **161 insertions**，两个源码文件之外没有改动生产文件。编译时存在旧 `Unsupported` dead-code warnings，本切片未增例外或压警。

## 范围与风险

仅基础 API，无 evaluator 接线、CSV 解析、脚本功能、性能或独立审阅证据。轮询不保证同步标准库单次哈希、分配或 OOM 可硬中断；失败分配/panic 仍走旧宿主边界。已观测 UTF-8 额度余 1 字节跨 3 字节标量；其余余量组合未单独单测。BOARD 仍为此前复审中/待实现快照，本次以 team-lead 新 brief 中的设计 GO 为准，请 team-lead 同步共享状态。

## 2026-12-03 F01 首次修正：字段阈值防回归见证

依据 `docs/reports/T30-foundation-review.md` §4 F01，仅在 `src/value.rs` **新增独立单测** `value::tests::t30_polled_builder_empty_keys_poll_at_internal_field_threshold`，原有五条测试与所有生产代码保持不变。构造 8193 个空键字段，poll 全成功并断言 **恰 3 次**（入口、完成第 8192 字段索引后的内部阈值、末尾）；还检查完整 8193 原始字段、重复空键读取 first-match 为 0 及最后字段为 8192。由于每键 0 字节，无字节阈值干扰。静态反例：只删 `if indexed == 8192` 分支而保留其它生产实现，则只有入口/末尾共 **2 次**，新断言会失败；**未实施或运行该变异**，未虚构 RED。本轮实现本就正确，新增测试直接 GREEN。

环境同本报告“可复现环境”块。实际先误以仅短测试名搭配 `--exact` 会匹配，运行下列首命令得到 **0 tests / exit0**；保留原始 `Temp/T30/runtime-foundation-f01-targeted.txt`，**不算验收**。随后改用完整测试名：

```powershell
& (Join-Path $bin 'cargo.exe') test --offline --release --lib t30_polled_builder_empty_keys_poll_at_internal_field_threshold -- --exact --test-threads=1 2>&1 | Tee-Object -FilePath 'Temp/T30/runtime-foundation-f01-targeted.txt'
$LASTEXITCODE  # 0 tests / exit0，未作为有效通过
& (Join-Path $bin 'cargo.exe') test --offline --release --lib value::tests::t30_polled_builder_empty_keys_poll_at_internal_field_threshold -- --exact --test-threads=1 2>&1 | Tee-Object -FilePath 'Temp/T30/runtime-foundation-f01-exact.txt'
$LASTEXITCODE  # 1 passed / 0 failed，exit0
```

本次**仅定向新增测试 1/1、exit0**，没有执行新的全量回归。前文 **731/731** 严格属于首次切片（当时只有五条新增测试）的旧时点，不改写为 732/732；全套待后续 CSV 集成统一运行。此次新增测试未改生产逻辑，后续需 verifier 定向复核 F01。
