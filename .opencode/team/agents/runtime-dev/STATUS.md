# runtime-dev 状态

2026-12-07 18:01：**builtins 三态输出 sink（Capture）完成，停写**。仅改 `src/builtins.rs`（+ 本 STATUS/JOURNAL）；**未改** `src/test_runner.rs` / `src/cli.rs` / tests/ / spec / 其他 src；未提交、未 push。

## 当前任务

修复评审缺陷 1 的第一步（builtins 侧）：`lfz test` 的 `expect.stdout` 目前靠子进程 `lfz test --json <case>` 的 `set_stdout_to_stderr(true)` 把程序 stdout 并入 stderr，导致纯 `eprint` 假通过、`print`+`eprint` 假失败。新增**第三种去向：进程内捕获缓冲**。

## 新 API（供 tooling-dev 消费）

| 签名 | 语义 |
|---|---|
| `pub fn set_stdout_capture(on: bool)` | `true` → `print` 家族写入捕获缓冲；`false` → 回默认 stdout。与 `set_stdout_to_stderr` **互斥**（每次调用整体覆盖三态） |
| `pub fn take_captured_stdout() -> Vec<u8>` | 取走并**清空**缓冲（原样字节，不清洗、不补换行）；未开捕获返回空 Vec |
| `pub fn set_stdout_to_stderr(on: bool)` | **行为不变**：`true`→Stderr，`false`→Stdout（cli.rs/test_runner.rs 现有调用零改动） |

捕获范围：**仅 `print` 家族**。`eprint`、`;` 调试日志（`write_debug`）、`input` 提示、`check` 警告、错误渲染在 `Stdout` 之外两种状态（Stderr/Capture）下一律写 **stderr**（spec §31 `--json` 语义不变）。

## 实现要点

- `STDOUT_TO_STDERR: AtomicBool` → `STDOUT_SINK: AtomicU8` + 私有 `enum StdoutSink { Stdout, Stderr, Capture }`；`stdout_sink()` 读取，`prompt_goes_to_stderr()` = `sink != Stdout`。
- `static CAPTURED_STDOUT: Mutex<Vec<u8>>`（`Mutex::new(Vec::new())` 常量初始化；中毒 `unwrap_or_else(|e| e.into_inner())` 继续）。
- `b_print` 按三态写出；`write_debug` / `b_input` 改用 `prompt_goes_to_stderr()`；`b_eprint` / `b_check` / 错误渲染**未动**。

## 证据

- RED：`Temp/runtime-capture-red.txt`（先写测试 → `E0425: cannot find function take_captured_stdout / set_stdout_capture / prompt_goes_to_stderr`，23 errors，exit 101）。
- GREEN：`Temp/runtime-capture-green.txt` → `cargo test --release --offline --lib` = **`621 passed; 0 failed; 0 ignored`**（原 lib 618 + 新增 3），连跑 3 次均 621/621（4.87s / 4.47s / 4.57s）。
- 新增测试：`capture_collects_print_lines_only`（print 进缓冲逐字节 `b"a 1\n\n"`、eprint/调试日志不进、`take` 二次为空）、`capture_and_stderr_targets_are_mutually_exclusive`（Capture↔Stderr↔Stdout 互斥覆盖）、`capture_routes_debug_logs_and_input_prompt_to_stderr`（§31 提示/调试走 stderr、缓冲空）。
- `git -c core.whitespace=cr-at-eol diff --check` → exit **0**；`git diff --stat` → 仅 `src/builtins.rs` +209/−16。
- 3 条编译 warning（`parser.rs:2760 tok_semi`、`process_control.rs:8`/`http_control.rs:7 Unsupported`）均在本轮未触碰文件，属既有 warning。
- 环境：便携工具链 `RUSTUP_HOME=Temp/rust-toolchain/.rustup`、`CARGO_HOME=Temp/rust-toolchain/.cargo`、`CARGO_TARGET_DIR=Temp/rust-toolchain/target`（cargo/rustc 1.100.1）。

## 关键经验

- 全局 sink 被同进程 `test_runner` 单测改写（`run` 调 `set_stdout_to_stderr`）：新用例持 `SINK_LOCK` 且仅当场景结束 sink 仍为 `Capture` 才接受结果（有界 64 次重试），避免 flaky。
- `rustfmt` 组件未装（`cargo fmt` 不可用），按现有手写风格格式化。

## 阻塞 / 下一步

- 阻塞：**无**。
- 下一步（tooling-dev，非本人）：`test_runner.rs` 子进程路径改 `set_stdout_capture(true)` + `take_captured_stdout()` 作为 `expect.stdout` 实际 stdout，真 stderr 独立收集；`--json` 旧路径保持字节不变。
