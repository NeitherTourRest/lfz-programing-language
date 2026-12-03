# T30 正式功能候选 02（重建与完整功能/旧回归验证，2026-12-03）

> 执行者：tooling-dev ｜ 状态：**功能候选 02 已重建并完成本报告所列实跑**；**非正式发布、非性能冻结、非独立验收**。
> 目的：候选 01 构建于测试设施改动之前，禁止沿用；本报告从**当前源码**重建候选 02，并为冻结性能窗口提供同一字节的功能验证基线。
> 范围：不改 `src/`、`tests/`、`docs/spec/`、需求与看板；不构建 `dist`；不提交/委派；不启动性能窗口。

## 1. 固定候选

| 项 | 值 |
|---|---|
| 仓库相对路径 | `Temp/T30/functional-candidate-02/lfz.exe` |
| 完整路径 | `D:\XUE\2026fall\Program Design\lfz-programing language design\Temp\t30-csv-agent-guard\Temp\T30\functional-candidate-02\lfz.exe` |
| 字节数 | **1,209,344 B** |
| SHA-256 | **`E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`** |
| 来源 | 本项目 `Temp/T30/target/release/lfz.exe`，`cargo build --offline --release` exit 0 后复制；复制源与候选 SHA 一致 |
| 候选 01 | `Temp/T30/functional-candidate-01/lfz.exe` **未被覆盖**，验证前后 SHA 均 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374` |

未复制到 `dist`；未改标签；未 commit。

## 2. 源码快照与 manifest

### 2.1 快照时点

`git status --short -- src tests`（原件 `Temp/T30/functional-candidate-02/git-status-src-tests.txt`，14 行）：

```text
 M src/ast.rs
 M src/builtins.rs
 M src/env.rs
 M src/error.rs
 M src/evaluator.rs
 M src/lib.rs
 M src/modules.rs
 M src/parser.rs
 M src/value.rs
 M tests/cases.json
?? src/csv.rs
?? tests/csv/
?? tests/fixtures/t30/
?? tests/t30_csv_cli.py
```

与本任务背景一致：9 个产品源修改 + 1 个测试清单改动 + CSV 源/测试新增，**未发现非预期写入**；本任务未修改上述任何文件。

### 2.2 manifest

递归枚举 `src/**/*.rs`（26）+ `Cargo.toml` + `Cargo.lock`，共 **28 个文件**，逐项记录相对路径/字节/SHA-256 于
`Temp/T30/functional-candidate-02/source-manifest.json`（首末两次快照）：
`Temp/T30/functional-candidate-02/source-manifest-after.json`（同内容，仅编码/格式不同）。

**构建与全部验证后逐文件重算：28/28 条目字节与 SHA 均未变化（0 变化，无新增/缺失）。**

### 2.3 与候选 01 的生产代码等价性（独立重算）

28 个文件中 **26 个与候选 01 manifest 完全相同**；仅 `src/csv.rs`（37,627→40,754 B）与 `src/evaluator.rs`（285,884→300,935 B）变化，且变化均在测试设施内。本任务独立做了字节级还原：

| 检查 | 方法 | 实测 | 与候选 01 manifest |
|---|---|---|---|
| `src/csv.rs` 生产段 | 取首个 `#[cfg(test)]` 之前字节（14,269 B） | SHA-256 `BC52CFA51CEF77DC740EAC04173CA745DC4A89FFDC566226B9E9D68C3DABC1BB` | 与已复审生产前缀一致（候选 01 构建时生产段同字节） |
| `src/evaluator.rs` 生产段 | 精确移除第 5637–5638 行两条 `use` 与第 5840–6129 行 05D 资源测试块（还原文件留存 `evaluator-reconstructed.rs`） | **285,884 B，SHA-256 `6C046F9D2FCE9E19D8615AD606D0267782A98C28A6185D64330BB8D7E78F2D3E`** | **与候选 01 manifest 的 evaluator 条目逐字节一致** |

结论（限定范围）：**候选 02 的产品代码文本与候选 01 相同，差异只在 `cfg(test)` 代码**；不因此推断 01 的任何运行证据可替代 02，全部功能项均在本报告用 02 重跑。

## 3. 构建

环境：Windows + 项目内隔离 `CARGO_HOME/RUSTUP_HOME/RUSTUP_TOOLCHAIN/CARGO_TARGET_DIR/TEMP/TMP`，`RUSTC/PATH` 仅本进程（写法同 `docs/reports/T30-environment.md`），Rust 1.90.0；未重新探查/安装工具链。

```powershell
& $cargo build --offline --release
Copy-Item -LiteralPath 'Temp/T30/target/release/lfz.exe' -Destination 'Temp/T30/functional-candidate-02/lfz.exe'
```

- **exit 0**，原始输出 `Temp/T30/functional-candidate-02/build.log`。
- 4 条 warning（`Unsupported` 变体 ×2、`LineReadError`/`CsvReadError` 字段未读），为既有 dead-code 告警；不声称零警告。
- 说明：两轮 `cargo test` 已把同一 release 目标编译好，随后 `cargo build` 为 up-to-date 校验（Finished 0.01s），复制出的 SHA 与 `target/release/lfz.exe` 相同。

## 4. Rust 全套测试（两次）

```powershell
& $cargo test --offline --release -- --test-threads=1   # 串行
& $cargo test --offline --release                        # 默认并行
```

| 运行 | 结果 | 退出码 | 原始日志 |
|---|---|---|---|
| 串行 `--test-threads=1` | **789 passed / 0 failed / 0 ignored** | **0** | `Temp/T30/functional-candidate-02/cargo-test-serial.log` |
| 默认并行 | **789 passed / 0 failed / 0 ignored** | **0** | `Temp/T30/functional-candidate-02/cargo-test-parallel.log` |

分目标（两次一致）：lib 607、main 58、`tests/cli.rs` 28、`cli_t12` 12、`cli_t14` 12、`cli_t16b` 7、`cli_t16c` 5、`cli_t17` 9、`cli_t18a` 6、`cli_t18b` 3、`cli_t20` 7、`cli_t21` 5、`test_runner` 15、`tests/unit/main.rs` 15、doc-tests 0；合计 789。日志中无非零 failed 记录。

## 5. 候选 01/02 二进制差异（如实记录，不作字节等价宣称）

| 项 | 值 |
|---|---|
| 字节数 | 两者均 1,209,344 B |
| 不同字节 | **24 B**，区间 `248–249`、`1022356–1022357`、`1022384–1022385`、`1022412–1022413`、`1022704–1022719` |
| PE 头时间戳 | 01 `2026-12-03T13:24:43Z`，02 `2026-12-03T14:24:28Z`（0xF8 处的 COFF TimeDateStamp） |
| 16 字节字段 | `.rdata` 内 GUID/链接标识变化（`aa8a8f84…173e` → `d26aa1fe…9a96`） |
| `.text` 段 | 区间 `0x400–0xE3400` **无任何字节差异** |

即：**代码段逐字节相同，差异仅出现在 PE 头与 `.rdata` 的链接时元数据**。因 SHA 不同，本报告不以 01 的任何实测结果替代 02 的实测；下表全部使用候选 02。

## 6. 候选 02 功能与旧回归实跑

### 6.1 一键黑盒（含旧 182 + 新 47）

```powershell
& 'Temp/T30/functional-candidate-02/lfz.exe' test --json
```

- **exit 0**；stdout 单行 JSON：`total=229, passed=229, failed=0, errored=0`（`test-json.stdout.json`，stderr 逐例 37 行 `test-json.stderr.log`）。
- 用例构成（按 `cases[].path` 统计）：`tests/lfz/*` 43 + 其他旧 fixture 139 = **旧 182**；`tests/csv/*` 29 + `tests/fixtures/t30/*` 18 = **新增 47**；合计 229。

### 6.2 扩展 CSV runner 56 项

```powershell
python -B tests/t30_csv_cli.py --binary Temp/T30/functional-candidate-02/lfz.exe --output-dir Temp/T30/functional-candidate-02/csv-cli-run
```

- **exit 0；cases 56，passed 56，failed 0**；`candidate_sha_unchanged=true`（pre/post 均 `e7c2cd40…cea8194`）。
- 证据：`Temp/T30/functional-candidate-02/csv-cli.log`、`csv-cli-run/report.json`。
- 说明：该脚本接口无 `--expected-sha` 参数（实际为 `--binary/--output-dir`），以报告的 SHA 前后一致性作守卫。

### 6.3 REPL / fmt 既有公开脚本

| 命令 | 结果 | 证据 |
|---|---|---|
| `python -B tests/t20_cli_repl.py --binary $cand --expected-sha e7c2cd40… --output …/repl-regression.json` | **exit 0，37/37** | `repl-regression.json`、`repl-regression.log` |
| `python -B tests/t21_cli_fmt.py --binary $cand --expected-sha e7c2cd40… --output …/fmt-regression.json` | **exit 0，27/27** | `fmt-regression.json`、`fmt-regression.log` |

### 6.4 既有 10 套应用 verify（逐套真实结果）

均以候选 02 为 `--lfz`/`--binary` 并传其真实 SHA；输出均为新路径（`Temp/T30/functional-candidate-02/app/*.json`，原始流 `app/*.log`）。

| # | 套件 | 命令要点 | 结果 | 退出码 |
|---|---|---|---:|---:|
| 1 | httpplan | `verify_httpplan.py --lfz $cand --expected-sha … --output …` | 7/7 | 0 |
| 2 | jsonbatch | `verify_jsonbatch.py --lfz $cand --expected-sha … --output …` | 38/38 | 0 |
| 3 | jsonbatch_budgets | `verify_jsonbatch_budgets.py --lfz $cand --expected-sha … --output …` | 40/40 | 0 |
| 4 | jsonbatch_modules | `verify_jsonbatch_modules.py --lfz $cand --expected-sha … --output …` | 33/33 | 0 |
| 5 | jsonflow | `verify_jsonflow.py --lfz $cand --output …` | 37/37 | 0 |
| 6 | jsonlstream | `verify_jsonlstream.py --binary $cand --expected-sha … --output …` | 14/14 | 0 |
| 7 | jsonroute | `verify_jsonroute.py --binary $cand --expected-sha … --output …` | 9/9 | 0 |
| 8 | repl_jsondesk | `verify_repl_jsondesk.py --binary $cand --expected-sha … --output …` | 6/6 | 0 |
| 9 | sortviz | `verify_sortviz.py --lfz $cand --before-exe <候选01> --output …` | 11/11 | 0 |
| 10 | toolplan | `verify_toolplan.py --lfz $cand --expected-sha … --output …` | 7/7（见 6.5 环境前置） | 0 |

**小计 202/202 checks，10/10 exit 0。**（httpplan 使用 127.0.0.1 本地服务，报告 `server_shutdown_complete=true`；sortviz 的 `--before-exe` 取候选 01，报告同时记录两者 SHA。）

### 6.5 唯一一次环境缺失与恢复（非产品问题，如实披露）

首次运行 toolplan 时 **exit 1**，原始流保留于
`Temp/T30/functional-candidate-02/app/toolplan-missing-fixture.error.log`（17 行）：

```text
FileNotFoundError: [Errno 2] No such file or directory:
'…\Temp\t30-csv-agent-guard\Temp\T18-A-tooling\fixture.exe'
```

根因：脚本硬编码 `Temp/T18-A-tooling/fixture.exe` 且要求固定 SHA `51b83f05…7bee`；该文件在本工作区缺失（经全区递归 SHA 搜索无匹配；`T18-A-tooling/cli-fixture`、`unit-fixture` 下两个同名文件 SHA 均不匹配）。
处理：从**父级项目 Temp**（只读来源）复制字节完全一致的夹具到本工作区 `Temp/T18-A-tooling/fixture.exe`
（262,144 B，SHA-256 `51B83F054F128E381FA034ADBE980D6398F24F76621703BA27DA4D7E54D27BEE`，与脚本常量一致）。
随后重跑 toolplan **7/7 exit 0**（`app/toolplan.log`；恢复后复跑 `app/toolplan-after-restore.json` 亦 7/7）。
该操作只补环境夹具，未改产品源码/测试；失败原件未被覆盖。

### 6.6 附加：T30 订单示范（第 11 套，非任务要求的 10 套）

`python -B app/t30_orders/verify.py --binary $cand --expected-sha e7c2cd40… --work …/orders-run`
（该脚本默认期望候选 01 的 SHA，故显式传入 02 的真实 SHA；使用新证据目录，未覆盖 01 的 `Temp/T30-orders`）
→ **exit 0，15/15**（`app/orders.log`、`orders-run/results.json`）。

## 7. 与候选 01 的关系、旧回归与完整性

- **源码**：26/28 与 01 manifest 完全相同；2 个差异文件仅 `cfg(test)`（见 §2.3）。
- **二进制**：同尺寸；24 B 差异均在 PE 头/`.rdata`，`.text` 相同（见 §5）。
- **无法沿用 01 运行证据**：01 构建于测试迁移前，其旧套件为 182/37/27（未跑 229/56）；本报告用 02 重跑：
  - 一键黑盒 **229/229**（内含旧 182，旧用例未删改）
  - 扩展 CSV **56/56**
  - REPL **37/37**、fmt **27/27**
  - 应用 10 套 **202/202**、订单示范 **15/15**
- **完整性**：验证后 `source-manifest` 重算 28/28 无变化；`git status --short -- src tests` 仍为同样 14 行；候选 01 SHA 复核不变；`target/release/lfz.exe` 与候选 02 SHA 相同。

## 8. 未覆盖 / 边界

1. **未测性能**：无任何计时、预热、多轮或中位数；未启动性能窗口，本候选不等于性能冻结结论。
2. **无独立验收**：本报告是作者（tooling）自测；独立 verifier 复核仍待派发。
3. **仅 Windows**：本工作区 Windows 实测；未在 Linux/macOS 运行候选 02。
4. **未做 AI/学生对照**、未跑隐藏 oracle/预算 wrapper。
5. **未构建 `dist`**、未打标签、未 commit/推送；`Temp/T30/functional-candidate-01` 及历史证据全部保留未动。
6. **toolplan 依赖环境夹具**：见 §6.5；夹具来源为父级项目 Temp 的只读副本，若在其他工作区复现需先准备同 SHA 文件（脚本自校验，不符即失败）。
7. 未对 `check`/`fmt` 新增专项语义做超出既有 27 项与 229 套件的扩展断言；不宣称逐 token 内部等价。

## 9. 复现命令（PowerShell 5.1，仓库根目录）

```powershell
$root = (Get-Location).Path
$tool = Join-Path (Split-Path $root -Parent) 'toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin'
$env:CARGO_HOME = Join-Path $root 'Temp\T30\cargo-home'
$env:RUSTUP_HOME = Join-Path $root 'Temp\T30\rustup-home'
$env:RUSTUP_TOOLCHAIN = '1.90.0-x86_64-pc-windows-msvc'
$env:CARGO_TARGET_DIR = Join-Path $root 'Temp\T30\target'
$env:TEMP = Join-Path $root 'Temp\T30\tmp'; $env:TMP = $env:TEMP
$env:RUSTC = Join-Path $tool 'rustc.exe'; $env:PATH = "$tool;$env:PATH"

& (Join-Path $tool 'cargo.exe') test --offline --release -- --test-threads=1
& (Join-Path $tool 'cargo.exe') test --offline --release
& (Join-Path $tool 'cargo.exe') build --offline --release
Copy-Item -LiteralPath 'Temp/T30/target/release/lfz.exe' -Destination 'Temp/T30/functional-candidate-02/lfz.exe'

$cand = 'Temp/T30/functional-candidate-02/lfz.exe'
$sha  = 'e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194'
& $cand test --json
python -B tests/t30_csv_cli.py --binary $cand --output-dir Temp/T30/functional-candidate-02/csv-cli-run
python -B tests/t20_cli_repl.py --binary $cand --expected-sha $sha --output Temp/T30/functional-candidate-02/repl-regression.json
python -B tests/t21_cli_fmt.py  --binary $cand --expected-sha $sha --output Temp/T30/functional-candidate-02/fmt-regression.json
```

## 10. 结论

候选 02 已由当前源码重建，SHA-256 `E7C2CD40…CEA8194`；产品代码文本与候选 01 相同（测试设施差异已字节级还原验证），`.text` 段相同；在 02 上复跑 789/0 Rust（串行与默认并行）、229/229 一键黑盒、56/56 CSV 扩展、37/37 REPL、27/27 fmt、10 套应用 202/202 与订单示范 15/15，全部 exit 0，源码清单 0 变化，候选 01 未被覆盖。除 toolplan 的一次环境夹具缺失（已恢复并复跑通过）外无失败。**该候选可供 perf/AI/verifier 在同一冻结字节上使用；本报告不构成发布或性能结论。**
