# T30-05B 纯 std CSV reader/state machine：切片证据

本任务只新建 `src/csv.rs` 并在同一文件内测试；`src/lib.rs` 由 tooling 后续单独注册，本切片的 Rust 独立测试与当前 Cargo 测试是**不同命令、不同覆盖范围**。依据 `docs/spec/T30-contract.md` §4/§5（不含§5.1）和 `.opencode/team/agents/team-lead/T30-05B-BRIEF.md`；未实现 `csvRead`/`csvGroupSum` 两个 LFZ 内置。

## 工具链与命令

PowerShell 在仓库根；工具链只读取同级目录，编译输出与临时文件在**本项目** `Temp/T30/`：

```powershell
$root=(Get-Location).Path
$bin=Join-Path (Split-Path $root -Parent) 'toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin'
$env:TEMP=Join-Path $root 'Temp\T30\tmp'
$env:TMP=$env:TEMP
& (Join-Path $bin 'rustc.exe') --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-reader-tests.exe
& Temp/T30/csv-reader-tests.exe --test-threads=1
```

每次真实执行 stderr/stdout 单独重定向到下列 `Temp/T30/` 文件；完整环境沿 `docs/reports/T30-environment.md` 项目内修正配置。早期 T30 基线/05A 日志均未覆盖。

## RED→GREEN 阶段证据

| 阶段 | 命令与原始证据 | 实际结果 |
|---|---|---|
| 测试先行：状态/BOM/位置/cap/UTF-8/IO | 同上 `rustc --test`；`Temp/T30/csv-red-initial.txt` | 编译 exit1：缺 `CsvControl` / `CsvReader` / `CsvRecord` 等接口，40 条编译错误。**编译 RED，非运行断言失败**。 |
| 第一实现 | `rustc --test` → `Temp/T30/csv-green-compile-1.txt`，全量 `csv-reader-tests.exe --test-threads=1` → `Temp/T30/csv-green-run-1.txt` | 编译 exit0；初版 7/7、exit0。 |
| 缓冲内原始字节轮询反例 | 在既有 mid-scan 测试新增 `position().offset == 8192` 断言；`Temp/T30/csv-red-internal-compile.txt`、`csv-red-internal-run-exact.txt` | 编译 exit0；**1 failed / exit101**：当时每字节调用 poll，token 在初次缓冲 read 中翻转，实际在 offset=1 提前取消，期望在 8192。修正 `peek` 只在将要读底层缓冲时 poll，仍在每 8192 扫描 raw 字节内部 poll。 |
| 定向筛选误用（无效，不计测试） | `Temp/T30/csv-red-internal-run.txt` | 短名配 `--exact` 得 0 tests/exit0，未作为 RED；随后使用 `tests::mid_scan_cancel_is_observed_inside_buffer --exact` 得真实 1 failed。 |

新增真实文件/独占句柄、Drop spy、跨物理行精确16MiB边界、8192实际读块边界等测试。初次更新为11条时的旧构建中，引号解码逐字符重复验证剩余 UTF-8 子串，16MiB 引号记录变成二次方工作量：旧日志 `Temp/T30/csv-green-compile-2.txt` 编译 exit0，`csv-green-run-2.txt` 运行到第四条 `logical_raw_limit_spans_physical_lines_in_quotes` 后久未结束；**不是11/11通过**。为避免失控进程持续耗资源，依据当前项目内 exe 精确路径定位 PID 35116 并 `Stop-Process -Id 35116 -Force`；后台命令通知 `RUN_EXIT=-1`。保留原始日志。随后在本文件唯一 owner 的代码将已完成 UTF-8 校验的引号内部片段改为一次 `str::from_utf8(...).replace("\"\"", "\"")`；没有删掉或弱化大输入测试。这个纠正仅处理可观测的二次方解码，不是 CSV 性能基准结果。

## 最终独立与未注册 Cargo 回归

最初尝试单独重建 `Temp/T30/csv-reader-tests-final.exe`：编译 exit0，**11/11、exit0**，原件 `csv-final-compile.txt`、`csv-final-run.txt`。再加真实 8KiB 读块 UTF-8/CRLF/转义引号跨界单测，重建同路径：**12/12、exit0**，原件 `csv-final-compile-12.txt`、`csv-final-run-12.txt`。清理旧进程后，严格按 brief 指定输出名再次实跑完整独立 suite（无测试筛选），最终成绩：

```powershell
& (Join-Path $bin 'rustc.exe') --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-reader-tests.exe 2>&1 |
    Tee-Object -FilePath 'Temp/T30/csv-final-prescribed-compile.txt'
$LASTEXITCODE # 0
& Temp/T30/csv-reader-tests.exe --test-threads=1 2>&1 |
    Tee-Object -FilePath 'Temp/T30/csv-final-prescribed-run.txt'
$LASTEXITCODE # 0: 12 passed, 0 failed, 0 ignored, 0 filtered out
```

独立最终 12 条测试：`states_delimit_quoted_escaped_and_reject_bad_quotes`、`bom_empty_last_field_and_byte_positions`、`bare_cr_rejected_and_raw_cap_counts_cr_not_terminal_lf`、`tiny_reads_utf8_crlf_quote_and_bom_cross_boundaries`、`real_eight_kib_buffer_crosses_multibyte_crlf_and_doubled_quote`、`utf8_validation_waits_for_record_boundary_and_identifies_first_bad_byte`、`cancellation_deadline_priority_and_owner_drop`、`mid_scan_cancel_is_observed_inside_buffer`、`logical_raw_limit_spans_physical_lines_in_quotes`、`read_fault_and_format_error_release_spy_and_keep_first_error`、`open_preflight_rejects_nul_and_nonregular_and_reads_real_file`、`windows_live_host_exclusive_open_proves_release_after_finish`。

同一项目内隔离 Cargo 环境变量按 `docs/reports/T30-runtime-foundation.md`，即项目 `Temp/T30/{cargo-home,rustup-home,target,tmp}`、`RUSTUP_TOOLCHAIN=1.90.0-x86_64-pc-windows-msvc`、外部只读工具链的 `RUSTC` 和 PATH。**在 csv 尚未由 tooling 注册**的状态另运行：

```powershell
& (Join-Path $bin 'cargo.exe') test --offline --release -- --test-threads=1 2>&1 |
    Tee-Object -FilePath 'Temp/T30/csv-current-cargo-serial.txt'
$LASTEXITCODE # 0；550 lib +58 main +124 integration = 732/732，doc-tests 0
```

Cargo 这 **732/732** 含先前 05A F01 新测试，**不含** `csv.rs` 的12条；两项不能相加冒充单命令覆盖 CSV。当前 CSV 最终测试修改后 Cargo 源文件未变（CSV 仍未注册）。未运行 LFZ 脚本端到端或性能测窗。

## 实施边界（待最终运行确认）

`CsvReader<R: Read>` 私有独占 `BufReader`（8192）+ 小型待处理字节队列；UTF-8/BOM/CRLF/双引号拆分可跨读块；只把当前逻辑记录原始字节与当前字段边界保留，字段值在记录边界验 UTF-8 后一次解码。`CsvReader<File>::open` 先路径及普通文件 metadata、后 open 和 handle metadata；读错误保留宿主 message、不映射脚本异常。所有资源由 owned reader 的 `finish(self)` 或 Drop 释放。同步 OS 操作及大字段字符解码不承诺硬实时中断，不把用户代码/AST步骤加入 reader。

精确 N/N+1 记录边界实测 **16,777,216 字节**，含 CR 不含终止 LF，跨两物理行引号记录亦实测；BufReader 固定 8KiB 与原始位置、UTF-8 坏字节、引号未闭优先错误、真实 Windows 排他重开正负控已单测。剩余风险：未用故障注入将所有系统 metadata/open/handle metadata 错误逐条打透；u64/usize 算术溢出依人工位置注入不可现实构造，因此仅静态复核 checked 分支；正常 reader 不承诺 OS 同步 read 硬中断。当前测试覆盖所有进程所运行的实际分支，不宣称最终 API 已被 `lib.rs` 注册或 LFZ 层已验收。

新文件 `src/csv.rs` **542 行、24,510 字节、SHA-256 `A4A0D12920460B4E91DA85E36AE97B04557D85E579A271F7AC02C6A56BF89994`**；未追踪文件不显示于普通 `git diff --stat/--check`，`git diff --check` 对既有 tracked 改动 exit0，但不将其称为对新文件的校验。旧 `src/value.rs`、`src/env.rs` 在 worktree 已有 05A 改动，本任务没有修改它们；`src/lib.rs`、error/evaluator/builtins 未触碰。

## 2026-12-03 首修：F01/F02 独立 RED→GREEN

复核 `docs/reports/T30-csv-reader-review.md` 全文及其一次性验证附件 `Temp/T30/csv-review-probes.inc.rs`、`Temp/T30/csv-review-snapshot.rs`（只读，没有覆盖 verifier 工件）。**纠错**：上文“542 行”为 `Measure-Object -Line` 统计非空行后的误称；review 在旧哈希下 `(Get-Content src/csv.rs).Count` 为 **576 个实际文件行**、24,510 bytes、SHA256 `A4A0D12920460B4E91DA85E36AE97B04557D85E579A271F7AC02C6A56BF89994`，与 review §E1 一致。旧12项与 Cargo732 是旧字节既有成绩，不追溯改写。

### 先加失败测试与真实 RED

仅 `src/csv.rs` 的测试模块新增计数注入用例及**仅测试模块**的 `#[global_allocator]` 分配见证；无生产钩子。命令均在项目根，先用本报告环境中的 `$bin`、`$env:TEMP`/`$env:TMP`：

```powershell
& (Join-Path $bin 'rustc.exe') --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-05b-fix-red.exe 2>&1 | Tee-Object Temp/T30/csv-05b-fix-red-compile.txt
$LASTEXITCODE # 0
& Temp/T30/csv-05b-fix-red.exe tests::counter_overflow_ --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-f01-red.txt
$LASTEXITCODE # 101：0 passed / 2 failed，均为 CounterOverflow 位置/消费断言
& Temp/T30/csv-05b-fix-red.exe tests::decoded_field_loop_polls_cancel_and_deadline_before_copying_8193_more_fields --exact --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-f02-red.txt
$LASTEXITCODE # 101：0 passed / 1 failed；取消触发后仍复制 16385 字段
```

F01 RED 具体：`field=usize::MAX`、输入 `,`，期望错误和 `position()` 保持 `(offset=0,column=1)`，旧实测 `(offset=1,column=2)`；同一组 record MAX + `x\n` 正控期望终止 LF 处 offset1，旧实测 offset2。offset/column/line 正控先行检查当前字节不消费；EOF `x` 期望报 EOF offset1，空 EOF 不进 record；CRLF `x\r\n` 期望终止 LF 处 offset2。

F02 RED 使用 16,385 个 `x` 单字节字段；测试专用 allocator 在首次1字节字段分配时翻转实际 token，期望内部最多处理8192字节或字段就观测，旧实测 **16385** 个字段全部解码后才返回取消。相同测试在 deadline 分支用到达截止时刻的分配见证，不靠线程竞争将 deadline 偷换为入口过期；在旧代码下先被 cancel 分支断言拦住，不能把该次 RED 冒称旧 deadline 分支也执行失败。

### 最小修复及实跑 GREEN

F01 逗号在调用 `next_byte` 前检查 field 加法，再沿原位置发布 next_field；三种记录边界在消费终止 LF/返回 EOF 前检查 record 加法（空流不推进）；旧 offset/column/line 的 `advance` 顺序保持。F02 完整 raw UTF-8 先严格验证，**有效**字段逐 UTF-8 scalar 前进并处理 `""` 转义；每处理至多8192原始字节或8192字段 poll，重置两个额度，始终线性遍历，不逐字符重复 `from_utf8(剩余子串)`。错误路径无额外 cleanup poll；原样返回首错。额外用例在读时翻转取消后仍保留 `QuoteInBare` 首错，finish 后 Drop spy 确认资源释放。

```powershell
& (Join-Path $bin 'rustc.exe') --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-05b-fix-green.exe 2>&1 | Tee-Object Temp/T30/csv-05b-fix-green-compile.txt
# exit0
& Temp/T30/csv-05b-fix-green.exe tests::counter_overflow_ --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-f01-green.txt
# 2 passed / 0 failed / exit0
& Temp/T30/csv-05b-fix-green.exe tests::decoded_field_loop_polls_cancel_and_deadline_before_copying_8193_more_fields --exact --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-f02-green.txt
# 1 passed / 0 failed / exit0，测试内 cancel 与 deadline 两条真实路径
& (Join-Path $bin 'rustc.exe') --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-05b-fix-final.exe 2>&1 | Tee-Object Temp/T30/csv-05b-fix-final-compile.txt
# exit0
& Temp/T30/csv-05b-fix-final.exe --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-fix-final-run.txt
# 16 passed / 0 failed / 0 filtered / exit0
```

此前中途完整套 `csv-05b-fix-full-*` 为15/15（增加首错取消用例之前），未被当作最终16/16。最后在本项目隔离 Cargo 环境（`T30-environment.md` 修正配置，`CARGO_HOME/RUSTUP_HOME/CARGO_TARGET_DIR/TEMP/TMP` 指向当前项目，外部只读编译器）实跑：

```powershell
& (Join-Path $bin 'cargo.exe') test --offline --release -- --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-fix-cargo-serial.txt
$LASTEXITCODE # 0：550 lib + 58 main + 124 integration = 732/732
```

**此时 `src/lib.rs` 仍未注册 csv**：Cargo 的732/732不包含独立CSV16条，不能冒充产品已一键集成。`src/csv.rs` 当前 `(Get-Content).Count` **742 行**、**32,515 bytes**、SHA256 `3E188DAF095B5FB4907B74B2E0085FC7589B54FF42D483FCEE51E5C4B2A92ABC`；新文件未追踪，普通 `git diff --check -- src/csv.rs` exit0 对它不产生验证，新文件实际尾随空白扫描为0行。未修改 verifier 的 snapshot/probes/v3、其他源码或旧测试。

未覆盖：系统操作无硬时限、极大记录一次 `str::from_utf8` 验证作为单次 std 边界；无法自然达到 usize/u64 计数上限，依赖本模块测试安全注入；同一独立 suite 的测试 allocator 见证跑在串行 `--test-threads=1`，尚未经 Cargo 注册后默认并行单测验证。仅针对 F01/F02；不宣称 CSV 两内置或性能已通过，待 verifier 定向复审。

## 2026-12-03 第二次收窄修正：F03 测试分配见证线程隔离

依 `docs/reports/T30-csv-reader-review.md` §6.4，**仅修改 `src/csv.rs` 的 `#[cfg(test)] mod tests`**，保留已复审关闭的 F01/F02 生产路径。未修改 verifier 只读工件 `Temp/T30/csv-review-fix1-extra.inc.rs`、快照或其可执行文件；本轮日志全部新名。

测试先行：正式新增 `tests::foreign_thread_one_byte_allocation_does_not_arm_decode_witness`，武装后仅外线程做一次真实1字节分配；使用 `black_box` 与 volatile 读写并保留 token owner 至 join，不运行悬空指针负例。旧设施实跑：

```powershell
$bin=Join-Path (Split-Path (Get-Location).Path -Parent) 'toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin'
$env:TEMP=Join-Path (Get-Location).Path 'Temp\T30\tmp'; $env:TMP=$env:TEMP
& (Join-Path $bin 'rustc.exe') --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-05b-f03-red.exe 2>&1 | Tee-Object Temp/T30/csv-05b-f03-red-compile.txt
# BUILD_EXIT=0
& Temp/T30/csv-05b-f03-red.exe tests::foreign_thread_one_byte_allocation_does_not_arm_decode_witness --exact --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-f03-red-run.txt
# RUN_EXIT=101，1 failed：copies 实际1，期望0（不是0用例）
```

测试设施改为 `thread_local! RefCell<Option<DecodeWitness>>`：每线程仅本线程的1字节分配能访问见证；`DecodeWitness` **持有**取消 `Arc<AtomicBool>` 或 deadline 的 `Instant` 值，不再保存裸指针。`WitnessGuard` 在正常/解码 `?`/测试 panic unwind 中 Drop 解除武装，并用 `PhantomData<Rc<()>>` 禁止跨线程移动。allocator 回调仅对1字节调用 `try_with`、`try_borrow_mut`；TLS teardown 或回调重入时不借用，不分配、不 `unwrap`/断言、不持有跨线程指针；copies 使用 `saturating_add`。仅测试模块含 allocator，生产段无全局钩子。新增 guard 生命周期测试：拥有线程真实1字节分配正控；正常 drop、`catch_unwind` 中 intentional panic 及解除后再分配负控。原 cancel/deadline 见证改由 guard 武装，仍在首次解码字段分配时触发，并断言最多8192字段。

针对性 GREEN 原件（同一编译环境；均实际 `--exact` 且每次 **1 passed**）：

```powershell
& (Join-Path $bin 'rustc.exe') --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-05b-f03-green-target.exe 2>&1 | Tee-Object Temp/T30/csv-05b-f03-green-target-compile.txt
& Temp/T30/csv-05b-f03-green-target.exe tests::foreign_thread_one_byte_allocation_does_not_arm_decode_witness --exact --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-f03-green-foreign.txt
& Temp/T30/csv-05b-f03-green-target.exe tests::witness_guard_disarms_normally_and_on_unwind_without_residual_allocations --exact --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-f03-green-guard.txt
& Temp/T30/csv-05b-f03-green-target.exe tests::decoded_field_loop_polls_cancel_and_deadline_before_copying_8193_more_fields --exact --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-f03-green-decode.txt
# BUILD_EXIT=0；FOREIGN_EXIT=0、GUARD_EXIT=0、DECODE_EXIT=0
```

将测试回调计数改 `saturating_add` 避免 allocator 回调整数溢出 panic 后，用**新最终二进制**不带筛选分别执行完整独立 suite；没有伪用前一版同样18/18的原件：

```powershell
& (Join-Path $bin 'rustc.exe') --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-05b-f03-final-saturated.exe 2>&1 | Tee-Object Temp/T30/csv-05b-f03-saturated-compile.txt
# BUILD_EXIT=0
& Temp/T30/csv-05b-f03-final-saturated.exe --test-threads=1 2>&1 | Tee-Object Temp/T30/csv-05b-f03-saturated-serial.txt
# SERIAL_EXIT=0，18 passed、0 failed、0 filtered
& Temp/T30/csv-05b-f03-final-saturated.exe 2>&1 | Tee-Object Temp/T30/csv-05b-f03-saturated-parallel.txt
# PARALLEL_EXIT=0，18 passed、0 failed、0 filtered
```

本轮未运行 Cargo；原 **732/732** 为前一阶段旧时点且**不包含**未注册的 CSV 测试，绝非本轮全量结果。生产段证据：截取 `#[cfg(test)]\nmod tests {` 之前前缀，和只读 verifier `Temp/T30/csv-review-fix1-snapshot-v2.rs` 同段逐字符相同；两者 UTF-8 SHA256 同为 `BC52CFA51CEF77DC740EAC04173CA745DC4A89FFDC566226B9E9D68C3DABC1BB`。上一版完整 csv SHA256 `3E188DAF095B5FB4907B74B2E0085FC7589B54FF42D483FCEE51E5C4B2A92ABC`；新完整文件 **839物理行、36,166 bytes、SHA256 `F045FED09502D01AD26B750622B7545C0E5174251DF4BC0896C8F15F411854B9`**（改动仅测试区）；尾随空白行0。请 verifier 独立审阅 F03 结论，不以本人绿测代替其闸门。
