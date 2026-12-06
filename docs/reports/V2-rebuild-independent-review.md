# V2 重建 / 跨平台证据独立复核（verifier）

> 日期：2026-12-06（约 23:00）｜ 分支 `v2-language-identity`（HEAD `aa6c471f54c73e01e088e67b6974833c2e2479c5`）
> 角色：verifier（模拟助教，**只验证不修复**）；完整启动（PROJECT_STATE / TEAM_BOARD / verifier STATUS 已读）。
> 复核对象：①A. 本机 Windows 便携 Rust 工具链独立复跑 825；②B. Linux（WSL2 Ubuntu）789 证据审计。
> 纪律：**未修改任何作者文件 / 未改 src/tests/Cargo.* / 未动 dist / 未提交 / 未委派**；一次性脚本与日志仅存 `Temp/verifier-review/`（gitignore）。
> 最终工作树检查：`git -c core.whitespace=cr-at-eol diff --check` → **exit 0**（仅 LF→CRLF autocrlf 警告，非错误）。

---

## 0. 结论总表

| 节 | 范围 | 结论 | 关键证据 |
|---|---|---|---|
| **A** | Windows 便携工具链独立复跑 `cargo test`（并行 + 串行） | **PASS** | 本机独立复跑 **825 passed / 0 failed**（并行、串行各一遍，分目标计数逐项与作者一致）；exe SHA `57F0163C…20CA6`、`test --json` 248/248 与证据文件**逐字节相同** |
| **B** | Linux 789 证据审计（WSL2 Ubuntu） | **PASS** | 独立重跑 `cargo test` **789 passed / 0 failed**；`lfz test --json` 248/248 与作者 JSON **逐字节相同**、与 Windows golden `missing/extra/verdict_mismatch=0`；`825−789=36` 经源码 `cfg(windows)` 逐项核对完全吻合（27+6+3） |

**总体判定：两项闭合证据均 PASS，与作者报告一致，无阻塞性缺陷单。** 仅 3 条非阻塞注意事项（§3），均为文档叙述/并发会话层面，不影响任何计数或结论。

---

## A. Windows 825 独立复跑

### A.1 环境与工具链事实（独立核对）

| 项 | 实测值 | 与作者 `Temp/rust-toolchain/evidence.md` |
|---|---|---|
| 全局 rustc/cargo | 无（不需要；用项目内便携工具链） | 一致 |
| `RUSTUP_HOME` | `Temp/rust-toolchain/.rustup` | 一致 |
| `CARGO_HOME` | `Temp/rust-toolchain/.cargo` | 一致 |
| `CARGO_TARGET_DIR` | `Temp/rust-toolchain/target` | 一致 |
| rustup-init.exe | SHA-256 `38027D51D69A5D05493627A0634DBEA52D6CD793C8F072D2373D3F4163EEC7DB` | **一致**（`38027D51…EC7DB`） |
| rustc | `rustc 1.100.1 (20ddd0171 2026-11-25)` | 一致 |
| cargo | `cargo 1.100.1 (3acc79c0c 2026-11-05)` | 一致 |
| rustup | `rustup 1.29.3 (edbc831ce 2026-11-02)` | 一致 |
| 工具链类型 | `stable-x86_64-pc-windows-msvc`（唯一） | 一致 |
| junction `Temp/toolchain/cargo` | `LinkType=Junction` → `Temp/rust-toolchain/.cargo` | 一致（无字节复制） |
| 夹具目录 | `Temp/T30`、`Temp/T19-tooling`、`Temp/T18-B-tooling`、`Temp/T18-A-tooling`、`Temp/T16-B-core`、`Temp/T16-B-runtime`、`Temp/T19-runtime`、`Temp/T15-runtime` 均存在 | 一致 |
| 代码基线 | `git status --short -- src tests Cargo.toml Cargo.lock` 为空；HEAD `aa6c471…` | 一致 |

### A.2 复跑命令与真实输出

环境设置（PowerShell）：
```powershell
$env:RUSTUP_HOME = (Resolve-Path 'Temp/rust-toolchain/.rustup').Path
$env:CARGO_HOME  = (Resolve-Path 'Temp/rust-toolchain/.cargo').Path
$env:CARGO_TARGET_DIR = (Resolve-Path 'Temp/rust-toolchain/target').Path
& "$env:CARGO_HOME/bin/cargo.exe" test --release --offline
& "$env:CARGO_HOME/bin/cargo.exe" test --release --offline -- --test-threads=1
```

**独立复跑结果（并行，`Temp/verifier-review/cargo-test-parallel.txt`，exit 0）：**

| 目标 | 本次独立 | 作者 | 一致 |
|---|---:|---:|:--:|
| lib `src/lib.rs` | 618 | 618 | ✓ |
| main `src/main.rs` | 68 | 68 | ✓ |
| cli | 32 | 32 | ✓ |
| cli_t12 | 12 | 12 | ✓ |
| cli_t14 | 12 | 12 | ✓ |
| cli_t16b | 7 | 7 | ✓ |
| cli_t16c | 5 | 5 | ✓ |
| cli_t17 | 9 | 9 | ✓ |
| cli_t18a | 6 | 6 | ✓ |
| cli_t18b | 3 | 3 | ✓ |
| cli_t20 | 7 | 7 | ✓ |
| cli_t21 | 5 | 5 | ✓ |
| test_runner | 15 | 15 | ✓ |
| unit `tests/unit/main.rs` | 26 | 26 | ✓ |
| Doc-tests | 0 | 0 | ✓ |
| **合计** | **825** | **825** | ✓ |

**独立复跑结果（串行 `--test-threads=1`，`Temp/verifier-review/cargo-test-serial.txt`，exit 0）：** 逐目标计数与并行**完全一致**，`sum_passed=825`。

> 真实抽样日志（并行）：
> `test result: ok. 618 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; ...`
> `test result: ok. 68 passed; 0 failed; ...` … `test result: ok. 26 passed; 0 failed; ...` ⇒ 825/0。
> 编译期 4 条 dead_code 警告（Unsupported 变体、Io.operation/message 未读、tok_semi 未用），与作者所述一致，非本次工具链引入。

**判定 A.2：作者计数（618+68+32+12+12+7+5+9+6+3+7+5+15+26=825）与独立复跑**逐项一致**。**

### A.3 功能证据一致性抽查（exe SHA / test --json / sortviz）

| 检查 | 实测 | 作者 `evidence/` | 一致 |
|---|---|---|---|
| 新 exe（target/release 与稳定副本） | 1,472,512 B；SHA `57F0163CA4DEB3FDC39F71072610FE6D6334A013A411DE5D48F668366DB20CA6` | 同尺寸同 SHA `57F0163C…20CA6` | ✓ |
| `lfz.exe --version` | `lfz 2.0.0`（10 B，exit 0） | 10 B，SHA `6E85FB27…1547` | ✓（SHA 相同） |
| `lfz.exe test --json`（stdout） | 25,269 B，SHA `98884AC41E8C2BABB774BF83D047B77148B040079CC77A4D6158165945D33ABF`；`total=248 passed=248 failed=0 errored=0 ok=true` | 25,269 B，SHA `98884AC4…3ABF` | ✓（**逐字节相同**） |
| `lfz.exe test --json`（stderr） | 23 B，SHA `E337B3A2…2A2C` | 23 B，同 SHA | ✓ |
| sortviz 自定义（`--small 4 --big 30 --seed 7 --no-frames`） | 1,654 B，SHA `88B11430B17B3E2FD214589DFCDB7C0BED201774DD26F70EF27568F168F65531`，exit 0，stderr 0 | 1,654 B，同 SHA | ✓（**逐字节相同**） |
| sortviz `verify_sortviz.py` 报告 | 作者 `evidence/sortviz-check.json` 为 `passed=16`，`lfz_sha256_before==after==57f0163c…0ca6` | — | ✓（16/16，二进制自检前后不变） |

> 说明：`*>` 在 PowerShell 会把原生 stderr 包成 error record 导致字节膨胀；改用 `Start-Process -RedirectStandardOutput/-RedirectStandardError` 分离捕获后，stdout 与作者证据文件**逐字节相同**。
> 额外交叉观察：Windows 与 Linux 的 `lfz test --json` stdout SHA 均为 `98884AC4…`——**黑盒 JSON 跨平台逐字节一致**（runner 已把 path 归一为 `/`）。

**判定 A：PASS。** 作者 825 计数与独立复跑一致；exe SHA、248/248、sortviz 16/16 证据均与重跑一致。

---

## B. Linux 789 证据审计（WSL2 Ubuntu）

### B.1 证据文件与身份

| 项 | 实测 | 说明 |
|---|---|---|
| `Temp/linux-v2-evidence.md` | 15,583 B，SHA `B50C437D6BFE057852BAF5E7FC01AF504A44E4405ED4AB185B97824C13357E90` | 与任务书 `b50c437d…7e90` **一致** |
| Linux 二进制 `Temp/target-wsl/release/lfz` | 1,296,752 B，SHA `FF6CAEE6534471AB586CC4AFF460BC1EB004F1E1C883EBFC38166E1FF8DC230A` | 与作者 `binary-sha256.txt` **一致** |
| 环境 | Ubuntu 24.04.1（WSL2，`6.6.87.2-microsoft-standard-WSL2` x86_64），rustc/cargo 1.100.1，24 核 | 与 `env.txt` 一致 |

### B.2 两遍 cargo test（789/0）

**作者日志复核**（读 `Temp/linux-wsl/cargo-test-parallel.txt` / `cargo-test-serial.txt`）：`TEST_EXIT=0`，逐目标计数：

| 目标 | 作者并行 | 作者串行 | 本次独立重跑 |
|---|---:|---:|---:|
| lib | 591 | 591 | 591 |
| main | 68 | 68 | 68 |
| cli | 32 | 32 | 32 |
| cli_t12 | 12 | 12 | 12 |
| cli_t14 | 12 | 12 | 12 |
| cli_t16b | 7 | 7 | 7 |
| cli_t16c | 5 | 5 | 5 |
| cli_t17 | 9 | 9 | 9 |
| cli_t18a | 0 | 0 | 0 |
| cli_t18b | 0 | 0 | 0 |
| cli_t20 | 7 | 7 | 7 |
| cli_t21 | 5 | 5 | 5 |
| test_runner | 15 | 15 | 15 |
| unit | 26 | 26 | 26 |
| Doc-tests | 0 | 0 | 0 |
| **合计** | **789** | **789** | **789** |

**独立重跑**（`wsl -e bash -lc "cd '<root>' && CARGO_TARGET_DIR=<root>/Temp/target-wsl cargo test --release --offline"`，`Temp/verifier-review/cargo-test-linux-rerun.txt`）：
```
EXIT=0
test result: ok. 591 passed; 0 failed; ... (lib)
test result: ok. 68 passed; 0 failed; ...
...
test result: ok. 26 passed; 0 failed; ...
sum=789  targets=15
```
重跑后二进制 SHA 仍为 `FF6CAEE6…230A`（源码不变→产物不变）。

**判定 B.2：两遍日志 789/0 真实、内部一致（parallel==serial 逐目标相同），且被本机独立重跑复现（789/0）。**

### B.3 `lfz test` 248×3 与 golden 逐例对比（抽查重跑）

作者记录：`test --json` ×2 + 人类可读 ×1，均 248/248。脚本 `Temp/linux-wsl/run-functional.sh` 确证三处调用（`run test_json … test --json`、`… test --json > lfz-test.json`、`run test_human … test`）。

**独立重跑**（用现成 Linux 二进制，不重建）：
```
./Temp/target-wsl/release/lfz test --json   → EXIT=0
stdout = 25,269 B, SHA 98884AC41E8C2BABB774BF83D047B77148B040079CC77A4D6158165945D33ABF
stderr = 23 B, SHA E337B3A2…
total=248 passed=248 failed=0 errored=0 ok=True cases=248
```
- 与作者 `Temp/linux-wsl/lfz-test.json` **逐字节相同**（SHA `98884AC4…3ABF`）。
- 与 **Windows golden** `tests/evidence/2026-12-04-v2/candidate-02/lfz-test-run1.json` 对比（按作者 `compare-windows.py` 同口径归一化 name+verdict，我另写一次性脚本 `Temp/verifier-review/compare_fresh.py` 对**新产物**比对）：
```
missing_in_linux: 0
extra_in_linux: 0
verdict_mismatch: 0
COMMON= 248
```
- 3 个 golden stdout（LF 归一化）复核对：`test_dump` 581 B、`test_enum_import` 24 B、`test_switch` 35 B —— **三例 identical=True**（golden 为 CRLF、Linux 为 LF，仅行尾呈现差异，内容逐字节相同）。

**判定 B.3：`lfz test` 248×3 结论成立；golden missing/extra/verdict_mismatch=0 经独立重跑复现。**

### B.4 `825 − 789 = 36 = cfg(windows) 门禁` 构成核对

对源码 `cfg(windows)` 门禁项逐项核对（本机 Windows 侧 `Select-String` 计数）：

| 位置 | 被平台门禁的测试 | 数量 |
|---|---|---:|
| `src/csv.rs` | `#[cfg(windows)] #[test] windows_live_host_exclusive_open_proves_release_after_finish` | 1 |
| `src/evaluator.rs` | `#[cfg(windows)] #[test]`：`csv_builtin_releases_handle_after_success_and_failure_in_same_host`、`csv_group_sum_cancel_holds_and_releases_real_host_file_during_same_call` | 2 |
| `src/line_reader.rs` | 3 个 `#[cfg(windows)] #[test]` 单行测试 + `#[cfg(all(test,windows))] mod resource_spy_tests`（2）+ `mod final_close_paths`（2） | 7 |
| `src/process_control/windows.rs` | 整模块 `#[cfg(windows)] mod windows;`，内含 `#[test]` | 10 |
| `src/http_control/windows.rs` | 整模块 `#[cfg(windows)] mod windows;`，内含 `#[test]` | 7 |
| **lib 小计** | | **27** |
| `tests/cli_t18a.rs` | 整文件 `#![cfg(windows)]` | 6 |
| `tests/cli_t18b.rs` | 整文件 `#![cfg(windows)]` | 3 |
| **总计** | | **36** |

⇒ **27（lib）+ 6 + 3 = 36 = 825（Windows）− 789（Linux）**，与实测差额**完全吻合**；`main.rs`/其余 CLI/`test_runner`/`unit` 平台无关（两侧相等），`Doc-tests` 均为 0。这些均为编译期平台门禁（断言未删、非 skip）。

**判定 B.4：PASS。** 差额 36 的构成经源码逐项核对一致。

### B.5 未改源码 / 未动 dist / git-src-check 真实性

| 检查 | 实测 |
|---|---|
| `git status --short -- src tests Cargo.toml Cargo.lock` | 空（源码零漂移） |
| `git -c core.whitespace=cr-at-eol diff --exit-code --ignore-cr-at-eol -- src tests Cargo.toml Cargo.lock` | **SRC_DIFF_EXIT=0**（独立复算，与作者 `git-src-check.txt` 的 `SRC_DIFF_EXIT=0` 一致） |
| `git status --short -- dist` | 空；`dist/lfz.exe` = 1,488,384 B，SHA `7088DB02…FBD39`（候选 02，未动） |
| 作者 `git-src-check.txt` | HEAD `aa6c471`；全树差异仅团队记录 / `README.md` / `docs/slides/*`，**不含 src/tests**；`STAT_EXIT=0` |
| `git -c core.whitespace=cr-at-eol diff --check`（全仓） | **exit 0**（仅 LF→CRLF autocrlf 提示） |

> 注意：作者快照全树列 18 个已改文件；我复核时为 `18 个已改 + 3 个未跟踪`（`docs/slides/LFZ-defense.pdf`、`docs/slides/visual-check.md`、`docs/validation/v2-agent-eval/`），系**其他并发会话**在此期间新增，**均非 src/tests/Cargo/dist、非本轮 Linux 产物**。

**判定 B.5：PASS。** 未改 src/tests/Cargo.*、未动 dist，git-src-check 真实。

---

## 3. 缺陷单 / 注意事项

**无阻塞性缺陷单（无 bug-YYYYMMDD-NN 需 owner 修复）。** 以下为如实记录的非阻塞事项：

| 编号 | 类型 | 事项 | 影响 |
|---|---|---|---|
| N-1 | 文档口径 | `Temp/linux-v2-evidence.md` §4.1 对「27 个 lib 门禁测试」的**叙述枚举不全**：文字只列了 csv(1)+line_reader(3)+两个 windows 模块，**未点明 `evaluator.rs` 的 2 个 `#[cfg(windows)] #[test]`，且把 line_reader 实际 7 个（3 单行 + `resource_spy_tests` 2 + `final_close_paths` 2）写成 3 个**。但「27」与「36」的**总数正确**（本报告 §B.4 逐项复核 1+2+7+10+7=27，+6+3=36）。 | 无（仅文字枚举，计数无误） |
| N-2 | 证据呈现 | 「`lfz test` ×3」中，`functional.log` 显式回显的 `$ ... lfz test` 命令只有 2 条（`test --json` 与人类可读 `test`）；第 3 次（`test --json > lfz-test.json` 抓取 golden 的那次）未以 `$` 行回显，但其产物 `lfz-test.json` 存在且与我新跑结果逐字节相同，`run-functional.sh` 亦确有第三处调用。 | 无（×3 成立，仅日志回显方式差异） |
| N-3 | 环境观察 | 复核时全树比作者快照多出 3 个未跟踪文档（见 §B.5 注），来自并发会话，**不属本轮**。 | 无 |
| N-4 | 已披露限制 | 新 exe `57F0163C…` 与候选 02 `7088DB02…` **字节不同**（不同 rustc 1.100.1 构建），作者仅主张**功能等价**、不主张字节等同——与证据一致，非缺陷。 | 无 |

---

## 4. 复核环境与可复现命令

- 平台：Windows 11（本机，无全局 Rust，用项目内便携工具链）；WSL2 Ubuntu 24.04.1（rustc/cargo 1.100.1，24 核）。
- 基线：`HEAD aa6c471f54c73e01e088e67b6974833c2e2479c5`，分支 `v2-language-identity`。
- 一次性工件（不入交付物，gitignored）：`Temp/verifier-review/`。
- 主要命令见 §A.2 / §B.2 / §B.3；独立对比脚本 `Temp/verifier-review/compare_fresh.py`（一次性，复用作者 `compare-windows.py` 的归一化口径，改用我新跑的 JSON 作输入）。

---

## 5. 总结论

- **A. Windows 825 独立复跑：PASS。** 作者分目标计数（825）与独立复跑（并行/串行各一遍）**逐项一致**；exe SHA `57F0163C…`、`test --json` 248/248（与证据文件逐字节相同）、sortviz 16/16 均与重跑一致。
- **B. Linux 789 证据审计：PASS。** 两遍 789/0 真实且被独立重跑复现；`lfz test` 248×3 与 golden `missing/extra/verdict_mismatch=0` 经独立重跑复现；`825−789=36` 经源码 `cfg(windows)` 逐项核对完全吻合（27+6+3）；未改 src/tests/Cargo.*、未动 dist。
- **两项闭合证据真实、可复现，与作者报告一致。** 无阻塞缺陷；仅 §3 三条文档/呈现层面注意事项（N-1/N-2/N-3），不影响任何计数与结论。

> 独立性声明：本报告仅记录验证事实与可复现证据，不替任何角色承诺修复，不修改任何作者文件；结论只对上述命令与输出负责。
