# tooling-dev — 工作状态
> 最后更新：2026-12-07 by tooling-dev

## 当前状态
空闲（评审缺陷 1 修复完成；runner 侧 `expect.stderr` / `expect.msg_contains` 已交付）。工作树含本轮未提交改动：`src/test_runner.rs`、`src/cli.rs`、`tests/test_runner.rs`、`tests/cli.rs`、`docs/tooling/runner-contract.md`、DECISIONS ADR；另有 runtime-dev 的 `src/builtins.rs` 三态 sink（未提交，已由其交付）。

## 本轮（2026-12-07）capture-child：修复评审缺陷 1 + 新期望字段

### 问题
`capture_case` 旧实现把子进程 stderr 当逻辑 stdout；`--json` 下 `print` 被重定向到 stderr，与 `eprint`/调试日志/警告混流 → 纯 `eprint` 假通过、`print`+`eprint` 假失败。

### 实现
1. **子进程侧**（`src/test_runner.rs`）：`test --json <case>` 且 `LFZ_TEST_CAPTURE_CHILD=1` → `set_stdout_capture(true)`；单用例执行完 `take_captured_stdout()`，自写 hex 编码后作为**内部字段 `stdout_hex`** 附入该用例 JSON。真 stderr / `;` 日志 / check 警告 / 错误渲染仍走子进程 stderr。正常 `lfz test --json` 无 `stdout_hex`。
2. **父 runner**：`expect.stdout` 改与 `stdout_hex` 解码字节比较。新增 `expect.stderr`（子进程真 stderr 逐字节）、`expect.msg_contains`（实际错误 `message` 子串；仅与 `expect.error` 同条，否则清单非法 exit 2）。失败计 `failed`；JSON 按流给出 `stdout_diff` / `stderr_diff`；人类报告标签 `stdout` / `stderr`。
3. `attach:true` 对三种期望均不增计数；`second/schema` 校验（非字符串、msg_contains 缺 error）→ exit 2。

### 兼容性迁移（重要，跨角色）
- **官方黑盒 3 条 attach golden 会 FAIL**：`tests/lfz/test_dump.lfz`、`test_switch.lfz`、`test_enum_import.lfz` 的 golden 全是 `;` 调试日志，现在走 stderr → 应改 `expect.stderr`。**这是 test-engineer 的后续任务**；tooling 未改 `tests/cases.json`/`tests/**`。当前 `lfz test --json` = **245/248（3 FAIL，均上述）**，exit 1。
- tooling-owned Rust 测试已最小迁移：`tests/cli.rs` 3 条 `expect.stdout`→`expect.stderr`（同 golden、同 offset 15、同计数断言，仅流标签/字段名调整，未放宽）。

### 证据
- RED：实现前 live 实跑 `--test test_runner` → 17 passed / **5 failed**（方向 A/B、stderr mismatch、msg_contains miss、msg_contains 缺 error）。`Temp/tooling-capture-fix/cargo-test-red.log`。
- GREEN：`cargo test --release --offline` 并行 **841/841**、串行 `-- --test-threads=1` **841/841**，exit 0。分目标：lib 621 / main 74 / cli 32 / t12 12 / t14 12 / t16b 7 / t16c 5 / t17 9 / t18a 6 / t18b 3 / t20 7 / t21 5 / test_runner 22 / unit 26 = 841。日志 `cargo-test-green-{parallel,serial}.log`。
- 增量：825 基线 + runtime 三态 sink 测试 3（lib 618→621） + runner 单测 6（main 68→74） + 新集成 7（test_runner 15→22）。
- release exe：`Temp/rust-toolchain/target/release/lfz.exe`，1,485,824 B，SHA-256 `27236A1AC71CF4F728CDA1FF28FBD73F22D536344458D60E63449C813BDF3719`；`--version=lfz 2.0.0`。
- `lfz test --json`：`{"ok":false,"total":248,"passed":245,"failed":3,"errored":0}`，exit 1；3 FAIL 见上。
- `git -c core.whitespace=cr-at-eol diff --check` exit 0。

### 本轮产出
- `src/test_runner.rs`（capture-child、hex、Case/DiffStream、capture_case、report、manifest、6 单测）
- `src/cli.rs`（help 文案：cases.json 期望字段）
- `tests/test_runner.rs`（+7 集成：方向 A/B、stderr 命中/不命中、msg_contains 命中/未命中/缺 error）
- `tests/cli.rs`（3 条旧通道语义用例最小迁移；helper `stdout_fixture`→`stderr_fixture`）
- `docs/tooling/runner-contract.md` v1.4（§3 schema、§9.2 内部字段、§16 全文重写）
- `.opencode/team/DECISIONS.md` ADR `[2026-12-07 19:05]`
- 证据：`Temp/tooling-capture-fix/{cargo-test-red.log,cargo-test-green-parallel.log,cargo-test-green-serial.log,lfz-test-json.out,lfz-test-json-line.json}`

## 进行中 / 阻塞
- 无阻塞。
- 待办（非 tooling 写权）：test-engineer 把 3 条 attach golden 迁到 `expect.stderr` 后，`lfz test --json` 应恢复 248/248；verifier 可独立复跑 841 + 245/248。

## 历史（保留引用）
- V2.0.0：候选 02 `7088db02…fbd39`、825/248、tag `v2.0.0`；Linux 789/248（WSL，`ff6caee6…`）；Windows 便携工具链 825/825（`57F0163C…`）。
- 旧经验：① `Temp/` 内构建；`RUSTUP_HOME/CARGO_HOME/CARGO_TARGET_DIR` 全部指到 `Temp/rust-toolchain`；② `-text` 文件编辑后须还原 LF；③ 候选构建前先同步 `Cargo.lock`；④ WSL `git status` 全 M 是 CRLF 假象，用 `--ignore-cr-at-eol` 判定；⑤ `;` 调试日志永不进 `print` 捕获缓冲（V2 §31 通道语义）。

## 下一步
1. 等待 team-lead 决定是否让 test-engineer 迁移 3 条 attach golden。
2. 迁移后 tooling 复跑 `lfz test --json` 应 248/248；无需改 src。
3. 若要发布，本轮改动需由 release-manager 纳入后续候选（当前 exe 只是回归构建，非发布物）。
