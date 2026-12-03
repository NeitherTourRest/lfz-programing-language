# T30-05B-register：CSV 模块接入统一构建（2026-12-03）

## 范围与结论

在 reader 独立复审双 GO、F01/F02/F03 关闭后，只在 `src/lib.rs` 的 `line_reader` 后增加 **一行** `pub(crate) mod csv;`。未改 `src/csv.rs`、`src/value.rs`、`src/env.rs`、其他源码或任何测试。统一 Cargo 已**实际列出** CSV 的 18 条测试。完整 Windows Rust release：串行 **750 passed / 0 failed / 0 ignored、exit 0**；默认并行另行运行，**750/0/0、exit 0**。基于同一项目内 release 候选运行既有 `test --json`：**182/182 PASS、0 FAIL/ERROR、exit 0**。这只认证 reader 模块注册及旧回归，**不认证尚未实现的 LFZ 新语法、CSV 内置或 Agent/性能收益**。

## 顺序与可复现命令

工作目录为本隔离工作区根目录，复用已有 T30 项目内环境，不重新安装/重建工具链；项目外工具链只读，未改全局 PATH。每一步的 stdout/stderr 原样保存在 `Temp/T30/register-*.txt`（原件不覆盖；PowerShell 捕获的非终端编码仅影响日志中的终端显示，不影响退出码/结构化数字）。

```powershell
$root = (Get-Location).Path
$bin = Join-Path (Split-Path $root -Parent) 'toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin'
$env:CARGO_HOME = Join-Path $root 'Temp\T30\cargo-home'
$env:RUSTUP_HOME = Join-Path $root 'Temp\T30\rustup-home'
$env:RUSTUP_TOOLCHAIN = '1.90.0-x86_64-pc-windows-msvc'
$env:CARGO_TARGET_DIR = Join-Path $root 'Temp\T30\target'
$env:TEMP = Join-Path $root 'Temp\T30\tmp'
$env:TMP = $env:TEMP
$env:RUSTC = Join-Path $bin 'rustc.exe'
$env:PATH = "$bin;$env:PATH"
$cargo = Join-Path $bin 'cargo.exe'

# 修改 src/lib.rs 之前执行，保留独立证据：
& $cargo test --offline --release --lib -- --list
# 仅此时在 src/lib.rs 插入 pub(crate) mod csv;
& $cargo test --offline --release --lib -- --list
& $cargo test --offline --release -- --test-threads=1
& $cargo test --offline --release
& $cargo build --offline --release
$exe = Join-Path $env:CARGO_TARGET_DIR 'release\lfz.exe'
Get-FileHash -Algorithm SHA256 $exe
& $exe test --json
git diff --check -- src/lib.rs
```

| 阶段 | 原始日志 | 结果 |
|---|---|---|
| 注册前 `--lib -- --list` | `Temp/T30/register-before-list.txt`（36,748 B） | **550 tests, 0 benchmarks**，`csv::tests::` **0 条**，exit 0；这是缺席证据，非失败断言。 |
| 注册后同一命令 | `Temp/T30/register-after-list.txt`（38,271 B） | **568 tests, 0 benchmarks**，精确匹配 `csv::tests::` **18 条**，exit 0。 |
| 全套串行 | `Temp/T30/register-serial.txt`（62,696 B） | lib **568** + main **58** + 12 个集成测试目标合计 **124** + doc-tests **0** = **750**；0 failed/ignored，exit 0。 |
| 全套默认并行 | `Temp/T30/register-parallel.txt`（62,580 B） | 同样 **568+58+124=750**，0 failed/ignored，exit 0；非借用串行结果。 |
| 统一 release 构建 | `Temp/T30/register-build.txt`（7,527 B） | `cargo build --offline --release` exit 0；现有及刚注册但尚未接入内置的 CSV 代码有 dead-code 告警（此轮 lib 显示 21 warnings），并非零告警结论。未复制/覆盖 `dist`。 |
| 候选既有黑盒 | `Temp/T30/register-blackbox-json.txt`（18,757 B） | 实际 `Temp/T30/target/release/lfz.exe test --json`，exit 0；JSON `ok:true,total:182,passed:182,failed:0,errored:0`，`cases` 长度 182。stderr 中仍有既有用例输出，不将整份合流日志误称为纯 JSON stdout。 |

**实际候选**：`Temp/T30/target/release/lfz.exe`，1,137,664 B；运行黑盒前后 SHA-256 均为 `4235D383EBA200574F03CBFD26EC957D6A38F8648362946C69C60FF8D4D470F1`（与 `dist/lfz.exe` 无关）。

### 注册后实际列出的 18 项

从 `Temp/T30/register-after-list.txt` 中以行首 `csv::tests::` 精确提取，非推算：

```text
csv::tests::bare_cr_rejected_and_raw_cap_counts_cr_not_terminal_lf
csv::tests::bom_empty_last_field_and_byte_positions
csv::tests::cancellation_deadline_priority_and_owner_drop
csv::tests::counter_overflow_at_comma_leaves_trigger_byte_and_all_counters_unchanged
csv::tests::counter_overflow_controls_for_offset_column_line_and_record_boundaries
csv::tests::decoded_field_loop_polls_cancel_and_deadline_before_copying_8193_more_fields
csv::tests::first_format_error_survives_later_cancel_and_cleanup
csv::tests::foreign_thread_one_byte_allocation_does_not_arm_decode_witness
csv::tests::logical_raw_limit_spans_physical_lines_in_quotes
csv::tests::mid_scan_cancel_is_observed_inside_buffer
csv::tests::open_preflight_rejects_nul_and_nonregular_and_reads_real_file
csv::tests::read_fault_and_format_error_release_spy_and_keep_first_error
csv::tests::real_eight_kib_buffer_crosses_multibyte_crlf_and_doubled_quote
csv::tests::states_delimit_quoted_escaped_and_reject_bad_quotes
csv::tests::tiny_reads_utf8_crlf_quote_and_bom_cross_boundaries
csv::tests::utf8_validation_waits_for_record_boundary_and_identifies_first_bad_byte
csv::tests::windows_live_host_exclusive_open_proves_release_after_finish
csv::tests::witness_guard_disarms_normally_and_on_unwind_without_residual_allocations
```

## 源码状态与边界

`git diff --check -- src/lib.rs` **exit 0**；`git diff -- src/lib.rs` 只有上述一行。测试后 `git status --short -- src tests`：`M src/lib.rs`、`M src/value.rs`、`M src/env.rs`、`?? src/csv.rs`；后三项为本任务开始前其他 owner 已存在的 T30 文件，本任务未写入。没有修改/覆盖 `dist`、旧测试、旧证据、共享状态或冻结候选；未提交、未推送。当前报告的 **750** 是当前全库实际计数（注册前 lib 已有 550 条），并非把更早 T30-02 的 726 机械加 18。
