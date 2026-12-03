# T30-02 Rust 工具链与未改源码测试基线（2026-12-03）

## 修正：项目内准备真实夹具后完整复测（2026-12-03）

**当前结论**：保留下面首轮 **532/12、exit 101** 原件不变。在当前项目 `Temp/` 下补齐真实工具代理及测试预期目录、项目内隔离 rustup 状态后，同一未改产品源码/测试：`cargo test --offline --release -- --test-threads=1` **726 passed / 0 failed / 0 ignored，exit 0**；随后**另行实际执行**默认并行 `cargo test --offline --release`，同为 **726/0/0，exit 0**。这是本 worktree 的 Windows Rust 基线，不是 T30 新特性验收。原始完整日志依次为 `Temp/T30/cargo-test-offline-release.txt`（首轮）、`Temp/T30/targeted-fixture-validation.txt`（定向）、`Temp/T30/cargo-test-offline-release-serial.txt`（串行）、`Temp/T30/cargo-test-offline-release-parallel-after-fixtures.txt`（默认并行）；均保留、不覆盖。

### 首轮 12 项逐类核因与定向反证

| 首轮失败 | 项数 | 首轮确切失败点 / 缺少什么 | 只准备环境后定向验证 |
|---|---:|---|---|
| `line_reader::final_close_paths::{eof_utf8_toolong_deadline_close_with_living_host,outer_attempt_has_already_released_file_in_same_host}`、`line_reader::resource_spy_tests::injected_metadata_open_handle_metadata_read_release_real_file` | 3 | `src/line_reader.rs:59,64,65` 在直接 `fs::write(root/Temp/T19-tooling/...)` 后 `unwrap()`：缺少父目录 `Temp/T19-tooling`；同文件其他测试有 `create_dir_all`，首次并行谁先建立目录不确定。 | 准备目录后分别以 `--lib <过滤器> -- --test-threads=1`：`final_close_paths` 2/2、`resource_spy_tests::injected...` 1/1，exit 0。 |
| `http_control::windows::tests::public_exact_n_native_witness` | 1 | `src/http_control/windows.rs:103` 直接写 `root/Temp/T18-B-tooling/public-raw-headers.txt`：缺少父目录；同文件另一测试 `:102` 才会创建，首次并行存在初始化顺序竞态。 | 准备目录后该测试 1/1、exit 0。 |
| `process_control::windows::process_tests::{injected_job_assign_pipe_read_wait_and_cleanup,cancel_live_native_process_after_fixture_started,raw_bytes_nonzero_exit_stdin_and_timeout,pre_cancel_and_deadline_priority,descendant_holding_pipe_is_reaped_before_success,fair_dual_pipes_exact_budget_and_zero,args_empty_space_unicode_slash_and_quote}`；`process_control::windows::close_tests::close_failure_on_success_pre_spawn_error_and_locked_cancellation` | 8 | `src/process_control/windows.rs:116–117` 自己创建 `Temp/T18-A-tooling/unit-fixture`，再由 `Command::new(root/Temp/toolchain/cargo/bin/rustc.exe).output().unwrap()` 启动真实 rustc 代理；当前 worktree 首轮无该代理，故 OS code 3；不是这些测试的目录初始化竞态。 | 在项目内复制真实代理且连接项目内 rustup 状态后，定向 `args_empty...` 1/1、`close_failure...` 1/1，exit 0；全量串行及默认并行复测其余 6 项全通过。 |

首轮 12 项均报 `Os { code: 3, kind: NotFound }`，上述结论基于对应源码行、缺失路径、最小定向验证和两次完整复测；**不**把首轮失败伪称为成功或断言源码不存在其他并行风险。后续 `tests/cli_t18a.rs:17` 同样硬编码该代理；本次完整串行和并行均实际跑到该集成测试 **6/6**。`tests/cli_t18b.rs` 夹具自建目录且 **3/3**。其他集成目标也全跑完。

### 项目内恢复步骤与复现命令（PowerShell 5.1）

父级 `..\toolchain` **仅作只读来源**。将其 `cargo/bin/rustc.exe`（**真实 rustup 代理，非伪造 rustc**）复制到当前 worktree 测试硬编码的 `Temp/toolchain/cargo/bin/rustc.exe`；源、目标 SHA256 一致。用项目内 `RUSTUP_HOME` 的 `toolchains/1.90.0-x86_64-pc-windows-msvc` **目录 junction** 指向已有实际工具链：项目内只写链接本身，实际工具链只读。显式 `RUSTUP_TOOLCHAIN` 使代理在项目内状态找到已有真实编译器；该代理 `--version` 输出 `rustc 1.90.0 (1159e78c4 2025-09-14)`、exit 0。不执行 `rustup default`，不修改项目外安装、用户/机器 PATH。**不要把 junction 所指的父级目录当作可写缓存。**

```powershell
$root = (Get-Location).Path
$parent = Join-Path (Split-Path $root -Parent) 'toolchain'
$name = '1.90.0-x86_64-pc-windows-msvc'
$bin = Join-Path $parent "rustup\toolchains\$name\bin"
$env:CARGO_HOME = Join-Path $root 'Temp\T30\cargo-home'
$env:RUSTUP_HOME = Join-Path $root 'Temp\T30\rustup-home'
$env:RUSTUP_TOOLCHAIN = $name
$env:CARGO_TARGET_DIR = Join-Path $root 'Temp\T30\target'
$env:TEMP = Join-Path $root 'Temp\T30\tmp'
$env:TMP = $env:TEMP
$env:RUSTC = Join-Path $bin 'rustc.exe'
$env:PATH = "$bin;$env:PATH"
$proxy = Join-Path $root 'Temp\toolchain\cargo\bin\rustc.exe'
$junction = Join-Path $env:RUSTUP_HOME "toolchains\$name"
New-Item -ItemType Directory -Force -Path $env:CARGO_HOME,$env:TEMP,(Split-Path $proxy -Parent),(Split-Path $junction -Parent),(Join-Path $root 'Temp\T19-tooling'),(Join-Path $root 'Temp\T18-B-tooling') | Out-Null
Copy-Item -LiteralPath (Join-Path $parent 'cargo\bin\rustc.exe') -Destination $proxy
if (-not (Test-Path -LiteralPath $junction)) {
    New-Item -ItemType Junction -Path $junction -Target (Join-Path $parent "rustup\toolchains\$name") | Out-Null
}
& $proxy --version
& (Join-Path $bin 'cargo.exe') test --offline --release -- --test-threads=1
$LASTEXITCODE
```

串行日志 **54,191 字节、851 行**：`src/lib.rs` 544、`src/main.rs` 58、12 个集成目标共 124，合计 **726/0/0**（另 doc-tests 0），**exit 0**。默认并行修正后日志 **54,191 字节**，分目标同为 544 + 58 + 124、doc-tests 0，**exit 0**；执行命令为上例同环境的 `& (Join-Path $bin 'cargo.exe') test --offline --release`，并非将串行结果冒充默认结果。`git status --short -- src tests Cargo.toml Cargo.lock` 为空；本任务未改这些文件、未跳过测试。

## 结论

当前隔离工作区 **找到了已安装的 Windows Rust 1.90.0 工具链**，无需下载；`cargo` 不在 PATH 不等于 Rust 测试失败。使用工具链中的真实二进制和**仅当前命令**的环境变量成功编译并运行 `cargo test --offline --release`，但本次测试实际结果为 **532 passed / 12 failed / 0 ignored，进程退出码 101**（仅运行到 `src/lib.rs` 测试目标；Cargo 遇失败即停，不能声称全套或绿基线）。完整原始输出在 [`Temp/T30/cargo-test-offline-release.txt`](../../Temp/T30/cargo-test-offline-release.txt)（46,258 字节、665 行）。这不是“找不到 cargo”错误，也不证明 12 项产品语义回归。

## 探查命令与事实

均在本工作区根目录执行，项目外只读：

| 命令 | 实际结果 |
|---|---|
| `Get-Command cargo,rustc,rustup -ErrorAction SilentlyContinue` | 无；当前 PATH 虽含用户 `.cargo\bin`，该目录中 `cargo.exe` 不存在。 |
| `Test-Path "$HOME\.cargo\bin\cargo.exe"` | `False`。 |
| `Test-Path "Temp\toolchain\cargo\bin\cargo.exe"` | `False`（当前隔离工作区没有旧工具链）。 |
| `Test-Path "..\toolchain\cargo\bin\cargo.exe"` | `True`；同级父目录 `Temp\toolchain` 为已有工具链，**不修改**。 |
| `Get-ChildItem "..\toolchain\rustup\toolchains"` | `1.90.0-x86_64-pc-windows-msvc`；其 `bin\cargo.exe` 和 `bin\rustc.exe` 均存在。 |
| `& "..\toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin\cargo.exe" --version`（隔离环境） | `cargo 1.90.0 (840b83a10 2025-07-30)`，exit 0；`rustc --version` 为 `rustc 1.90.0 (1159e78c4 2025-09-14)`，exit 0。 |
| `wsl.exe --list --quiet`、`wsl.exe --status` | 存在 Ubuntu 发行版，默认 WSL 版本 2；**本次未在 WSL 构建或测试**，不挪用历史 Linux 成绩。 |
| `git status --short -- src tests Cargo.toml Cargo.lock` | 空；本任务未改产品源码、测试或 Cargo 配置。 |

`scripts/build-release.ps1` 直接调用 PATH 中的 `cargo build --release`；历史 `tooling-dev/STATUS.md` 与 `docs/reports/linux-compatibility.md` 记录过旧工作区 `Temp/toolchain` 路径和旧候选的 Windows 726 / Linux 693 项，这些都**不是**当前工作区的新成绩。`Cargo.toml` 无第三方依赖；本次 `--offline` 构建未请求下载。父目录 `..\toolchain\cargo\bin\cargo.exe` 是 rustup 代理：在隔离的空 `RUSTUP_HOME` 下运行 `--version` 报“no default configured”，exit 1；**应直接使用上述 toolchains 下的 cargo**，不执行 `rustup default`。

## 可复现运行方式（PowerShell 5.1，仓库根目录）

以下变量只影响当前 PowerShell 进程；关闭 shell 后不会改全局 PATH。工具链保持项目外只读；所有 Cargo、编译产物和临时文件落在**当前工作区**。

```powershell
$root = (Get-Location).Path
$bin = Join-Path (Split-Path $root -Parent) 'toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin'
$env:CARGO_HOME       = Join-Path $root 'Temp\T30\cargo-home'
$env:RUSTUP_HOME      = Join-Path $root 'Temp\T30\rustup-home'
$env:CARGO_TARGET_DIR = Join-Path $root 'Temp\T30\target'
$env:TEMP             = Join-Path $root 'Temp\T30\tmp'
$env:TMP              = $env:TEMP
New-Item -ItemType Directory -Force -Path $env:CARGO_HOME,$env:RUSTUP_HOME,$env:CARGO_TARGET_DIR,$env:TEMP | Out-Null
$env:RUSTC = Join-Path $bin 'rustc.exe'
$env:PATH = "$bin;$env:PATH"
& (Join-Path $bin 'cargo.exe') test --offline --release
$LASTEXITCODE
```

本次同配置执行：编译成功（release 46.73 秒；库相关现有 dead-code 警告），测试运行 4.23 秒；`src/lib.rs`：**532 成功、12 失败、0 ignored，exit 101**。失败条目为 `line_reader` 3 项、`http_control::windows` 1 项、`process_control::windows` 8 项；日志 589–646 行均显示 `Os { code: 3, kind: NotFound }` 的 `unwrap()` 失败。检查源码发现 Windows 子进程测试夹具把 `Temp/toolchain/cargo/bin/rustc.exe` **硬编码为当前仓库路径**（`src/process_control/windows.rs:117`），而此隔离工作区没有该文件；其他失败涉及 `Temp/T19-tooling` / `Temp/T18-B-tooling` 下夹具文件及目录创建顺序。不能仅凭共同 OS 错误断定每项根因，亦不能将结果改写为通过。本任务没有为追绿修改源码/测试、创建项目外缓存、复制/安装工具链或静默跳过失败。若要获得全量 Windows 绿基线，请由 team-lead 决定如何在当前项目内准备既有测试所要求的夹具路径后重新**完整**运行并保留首轮失败记录。

历史 Linux 兼容性报告说明 WSL2 可用，但旧脚本会写入 WSL 家目录并覆盖报告证据，本任务禁写项目外，**未执行**该脚本。
