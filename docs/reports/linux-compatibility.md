# LFZ Linux 兼容性实测报告（2026-12-01）

> 范围：WSL2 Ubuntu 24.04.1 上的 release 构建、Rust 测试、LFZ 黑盒测试、应用运行与平台边界。
> 性质：**作者实测**（team-lead 执行，tooling-dev 同步平台门禁）。本轮未由独立 verifier 复跑，结论限定于下表的命令与产物。
> 证据目录：[`linux-compatibility-evidence/`](linux-compatibility-evidence/)

---

## 1. 结论

| 项 | 结果 |
|---|---|
| `cargo build --release` | **成功**（5 条 dead-code 告警，均来自 Windows 专属分支） |
| `cargo test --release --no-fail-fast` | **693 passed / 0 failed / 0 ignored，exit 0** |
| `lfz test`（LFZ 黑盒） | **182/182 PASS，0 FAIL/ERROR，exit 0** |
| `lfz run app/sortviz.lfz` | **exit 0**，5 种算法全部通过正确性校验，150 次自测 0 失败 |
| 中文/emoji、文件 IO、模块 import、`check`、REPL 管道 | 全部 exit 0 |
| `exec` / `httpRequest` | **Unsupported**（Windows 后端；未授权与已授权两种状态都给出明确诊断） |

**一句话**：LFZ 的核心语言、黑盒测试集与应用在 Linux 可用；`exec`/`httpRequest` 是 Windows 专属能力，**不代表 Linux 与 Windows 功能等价**。

---

## 2. 环境

| 项 | 值 |
|---|---|
| 平台 | WSL2，`Linux 6.6.87.2-microsoft-standard-WSL2` x86_64 |
| 发行版 | Ubuntu 24.04.1 LTS（Noble） |
| 编译器 | rustc / cargo **1.100.1** stable |
| Python（仅应用自检） | 3.12.3 |
| 项目位置 | 复制到 WSL 家目录 `~/lfz-verify` 后构建，避免 `/mnt/d` 的 9p 文件系统干扰 |
| 原始环境记录 | [`environment.txt`](linux-compatibility-evidence/environment.txt) |

---

## 3. 方法与原始证据

从当前工作树复制项目（排除 `target/`、`.git/`、`Temp/`、`dist/`），在 WSL 内重新构建并执行全部测试；命令与输出逐条落盘：

| 证据 | 内容 |
|---|---|
| [`build.log`](linux-compatibility-evidence/build.log) | 完整 release 构建日志 + `BUILD_EXIT=0` |
| [`cargo-test.log`](linux-compatibility-evidence/cargo-test.log) | 完整测试日志 + `TEST_EXIT=0` |
| [`cargo-test-summary.txt`](linux-compatibility-evidence/cargo-test-summary.txt) | 每个测试目标的 `test result` 汇总 |
| [`blackbox.log`](linux-compatibility-evidence/blackbox.log) | 182 条 `PASS` + 汇总行 + `BLACKBOX_EXIT=0` |
| [`blackbox-pass-count.txt`](linux-compatibility-evidence/blackbox-pass-count.txt) | `PASS` 行数（182）与汇总 |
| [`probes.log`](linux-compatibility-evidence/probes.log) | 版本、中文/emoji、文件 IO、模块、check、REPL、exec/http 边界 |
| [`sortviz.log`](linux-compatibility-evidence/sortviz.log) | 应用完整输出 + `SORTVIZ_EXIT=0` |
| [`app-jsonflow.log`](linux-compatibility-evidence/app-jsonflow.log) | `verify_jsonflow.py` 37/37 通过 |
| [`binary-sha256.txt`](linux-compatibility-evidence/binary-sha256.txt) | Linux 构建产物 `target/release/lfz` 的 SHA256 |
| [`run.sh`](linux-compatibility-evidence/run.sh) | 本报告使用的复现脚本（路径按仓库根目录） |

Linux 构建产物 SHA256：`0fe8e841ac9c3ed10159aa68f4c69f2997d9f196183a8d76bce936eb8d2c8caa`（与 Windows 候选 `f0d483f7…a4ed9` 不同，属不同平台构建）。

---

## 4. 测试构成

### 4.1 Rust 测试：693 / 726

Windows 侧共 726 项；Linux 侧 693 项，差额 **33**：

| 来源 | 数量 | 说明 |
|---|---:|---|
| Windows 专属单元测试 | 24 | 编译期 `cfg(windows)` 不参与 |
| `tests/cli_t18a.rs` 整文件 | 6 | Windows 受控子进程夹具（`.exe` + Windows rustc 路径） |
| `tests/cli_t18b.rs` 整文件 | 3 | Windows WinHTTP 与 Windows 绝对路径夹具 |
| **合计差额** | **33** | **Windows 侧仍执行全部 726 项，断言一条未减** |

分目标统计（Linux）：

```
src/lib.rs            520
src/main.rs            58
tests/cli.rs           28
tests/cli_t12.rs       12
tests/cli_t14.rs       12
tests/cli_t16b.rs       7
tests/cli_t16c.rs       5
tests/cli_t17.rs        9
tests/cli_t18a.rs       0   （#![cfg(windows)]）
tests/cli_t18b.rs       0   （#![cfg(windows)]）
tests/cli_t20.rs        7
tests/cli_t21.rs        5
tests/test_runner.rs   15
tests/unit/main.rs     15
--------------------------
合计                  693
```

### 4.2 平台门禁的处理

首次 Linux 运行是 **696 passed / 6 failed**（总计 702），6 项失败全部来自两个 Windows 专属集成测试文件：`cli_t18a.rs` 依赖 `Temp/toolchain/.../rustc.exe` 与 Windows 子进程夹具；`cli_t18b.rs` 断言 `C:/not-present.exe` 的权限优先级，而 `C:/...` 在 Linux 不是绝对路径。处理方式是在两个文件顶部加 `#![cfg(windows)]`（仅平台门禁，不改任何断言），并把原因写进文件注释：

- Windows：仍为 **726/726**，6 + 3 项照常执行；
- Linux：两个文件显示 `running 0 tests`，其余 **693/693**。

证据：[`cargo-test.log`](linux-compatibility-evidence/cargo-test.log)、Windows 侧对比日志 `Temp/2026-12-01/tooling/windows-cargo-test.txt`（本地记录，不入库）。

### 4.3 黑盒测试：182/182

`./target/release/lfz test` 与 Windows `dist\lfz.exe test` 结果一致：182 条 `PASS`、0 `FAIL`、0 `ERROR`、exit 0。用例集为 LFZ 语言编写，详见 [`tests/REPORT.md`](../../tests/REPORT.md) §0 与 [`tests/coverage-matrix.md`](../../tests/coverage-matrix.md)。

---

## 5. 功能探针

| 探针 | 结果 |
|---|---|
| `lfz --version` | `lfz 1.4.0` |
| 中文 + emoji 输出 | `你好，LFZ Linux 🙂`；`range/map/sum` 结果 55 |
| 文件 IO | `writeFile` + `readFile` 往返正确（UTF-8 中文） |
| 模块 import/export | `lib.square(7)` → `49` |
| `check --json` | `{"ok":true,"mode":"check","executed":false}`，exit 0 |
| REPL（管道输入） | `1+2` → `3`，`x*2` → `10`，持久上下文生效 |
| `sortviz` | exit 0，5 算法全部校验通过 |
| `verify_jsonflow.py` | 37/37 通过 |

---

## 6. 平台边界（Unsupported）

| 调用 | 未授权 | 已授权 |
|---|---|---|
| `exec(["/bin/echo","hi"],1000,100)` | `ValueError: 子进程能力未启用`，exit 2 | `ValueError: 当前平台不支持受控子进程`，exit 2 |
| `httpRequest(...)` | `ValueError: HTTP 能力未启用`，exit 2 | `ValueError: 当前平台不支持 HTTP`，exit 2 |

这是**设计行为**：两项能力的后端目前只有 Windows 实现（Job Object / WinHTTP）。授权检查先于平台检查，因此两条诊断可区分「没开权限」与「平台不支持」。

---

## 7. 局限与未覆盖

1. 仅实测 **WSL2 Ubuntu 24.04.1 x86_64**；未测其他发行版、原生内核、ARM 或 macOS。
2. `exec` / `httpRequest` 在 Linux 为 Unsupported，**不得**据此推断 Linux 与 Windows 功能等价。
3. 33 项 Windows 专属测试不在 Linux 运行；其 Windows 结果仍由 726/726 覆盖。
4. 未在 Linux 重跑性能基准；性能结论仍以 Windows T29 冻结协议为准。
5. emoji 仅验证 UTF-8 管道/文件输出，未验证具体终端字体的图形渲染（与 Windows T23 的结论边界一致）。
6. 本报告为作者实测，**不是**独立 verifier 验收；若需独立结论，应另派无历史会话按 `run.sh` 复跑。

---

## 8. 复现

仓库根目录下执行：

```bash
# 需要 WSL2 Ubuntu + rustup stable
bash docs/reports/linux-compatibility-evidence/run.sh
```

脚本会重新复制当前工作树到 `~/lfz-verify`、构建、跑 693 项 Rust 测试、182 项黑盒、sortviz 与探针，并把日志写回本目录（覆盖同名文件）。

---

## 9. 2026-12-06 V2 Linux 复跑（补充）

> 本节为 2026-12-06 收尾轮补记：V2.0.0 源码（HEAD `aa6c471`）在 WSL2 Ubuntu 上重新构建并复跑。上文 §1–§8 是 **2026-12-01 T29 基线**记录，保留原文；本节 **789/248** 与上文 **693/182** 口径不同，不可混用。
> 性质：作者实测（WSL 脚本 + 日志），并已由 verifier 独立复核（[`V2-rebuild-independent-review.md`](V2-rebuild-independent-review.md) §B，结论 **PASS**）。

### 9.1 结果

| 项 | 结果 |
|---|---|
| 平台 / 工具链 | WSL2 Ubuntu 24.04.1（`6.6.87.2-microsoft-standard-WSL2` x86_64），rustc / cargo **1.100.1**，24 核 |
| `cargo test`（默认并行） | **789 passed / 0 failed / exit 0** |
| `cargo test -- --test-threads=1`（串行） | **789 passed / 0 failed / exit 0**（逐目标计数与并行一致） |
| `lfz test`（黑盒） | **248/248 PASS**、`failed=0`、`errored=0`、exit 0；共执行 3 次（`test --json` ×2 + 人类可读 ×1） |
| 与 Windows golden 逐例对比 | **missing=0、extra=0、verdict_mismatch=0**（COMMON=248） |
| Linux 构建产物 | 1,296,752 B，SHA-256 `FF6CAEE6534471AB586CC4AFF460BC1EB004F1E1C883EBFC38166E1FF8DC230A` |
| `exec` / `httpRequest` | Linux **Unsupported**（设计行为）：未授权 → `能力未启用`；已授权 → `当前平台不支持…`，均 exit 2 |
| 演示脚本 | `debug_scope_story`、`state_machine` 与 `sortviz`（150 次自测 0 失败）正常运行（见 `Temp/linux-v2-evidence.md`） |

### 9.2 789 与 825 的差额构成

`825（Windows）− 789（Linux）= 36`，全部是编译期 `cfg(windows)` 门禁，**断言未删、不是 skip**：

| 来源 | 数量 |
|---|---:|
| lib 内 `cfg(windows)` 测试（`csv.rs` 1 + `evaluator.rs` 2 + `line_reader.rs` 7 + `process_control/windows.rs` 10 + `http_control/windows.rs` 7） | 27 |
| `tests/cli_t18a.rs` 整文件 `#![cfg(windows)]` | 6 |
| `tests/cli_t18b.rs` 整文件 `#![cfg(windows)]` | 3 |
| **合计** | **36** |

该构成已由 verifier 按源码逐项核对，与实测差额完全吻合；`main.rs`、其余 CLI、`test_runner`、`unit` 两侧相等，Doc-tests 均为 0。

### 9.3 证据

- `Temp/linux-v2-evidence.md`（15,583 B，SHA-256 `B50C437D6BFE057852BAF5E7FC01AF504A44E4405ED4AB185B97824C13357E90`）
- `Temp/linux-wsl/{cargo-test-parallel.txt,cargo-test-serial.txt,lfz-test.json,compare-windows.py,run-functional.sh,git-src-check.txt}`
- 独立复核：[`V2-rebuild-independent-review.md`](V2-rebuild-independent-review.md) §B（独立重跑 789/0、248×3、golden 0 差异、36 项门禁逐项核对）

### 9.4 行尾注意事项（WSL 侧 `git status` 全 `M` 假象）

在 WSL 内执行 `git status --short` 可能显示整仓文件为 ` M`，这是**行尾呈现差异，不是内容变更**：Windows 检出为 CRLF、Git blob 为 LF，WSL 侧 `core.autocrlf` 未设置，逐字节比较即判定整文件修改。判定真实改动应使用：

```bash
git -c core.whitespace=cr-at-eol diff --exit-code --ignore-cr-at-eol -- src tests Cargo.toml Cargo.lock
```

本次该命令 **exit 0**（`Temp/linux-wsl/git-src-check.txt`），证明源码零漂移；忽略 CR 后 diff 仅剩团队记录/文档文件。不要因全 `M` 误判为「复跑改了源码」。

> 边界不变：仅实测该 WSL2 环境；`exec`/`httpRequest` 为 Windows 专属后端，Linux 的 Unsupported 是设计行为，**不代表 Linux 与 Windows 功能等价**。
