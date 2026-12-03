# T30 功能候选 01（非发布/非性能认证，2026-12-03）

## 固定候选与源码身份

供后续 55 项新黑盒使用的**完整路径**：

`D:\XUE\2026fall\Program Design\lfz-programing language design\Temp\t30-csv-agent-guard\Temp\T30\functional-candidate-01\lfz.exe`

仓库相对路径 `Temp/T30/functional-candidate-01/lfz.exe`；**1,209,344 字节**，SHA-256 **`F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`**。从现有项目内 `Temp/T30/target/release/lfz.exe` 在 `cargo build --offline --release` 成功后复制；复制源和候选当时 SHA 一致，回归后候选 SHA 复核不变。后续 target 发生重编不会改变独立拷贝；**不要覆盖该路径**，下次候选另用 `functional-candidate-02`。未复制到 `dist`，未改 tag。

构建前递归枚举 `src/**/*.rs` + `Cargo.toml` + `Cargo.lock` 共 **28 个文件**，逐一记录相对路径、字节数、SHA-256 于 `Temp/T30/functional-candidate-01/source-manifest.json`（该清单文件本身 SHA-256 `D341AD29D7D091C74C974885534576029E9587C3255750C294F8FC43369AC780`）；构建与验证后逐文件重算 **0 项变化**。此为工作区当前文件快照（包含既有 T30 未提交源码），不冒称 Git 提交身份。`git status --short -- src tests` 仍显示既有 `src/ast.rs,builtins.rs,env.rs,error.rs,evaluator.rs,lib.rs,modules.rs,parser.rs,value.rs` 修改，`src/csv.rs` 和 `tests/t30_csv_cli.py` 未跟踪；本任务未修改这些产物。

## 实际构建命令与既有回归（候选同一 SHA）

复用已配置的 T30 **项目内** `CARGO_HOME/RUSTUP_HOME/RUSTUP_TOOLCHAIN/CARGO_TARGET_DIR/TEMP/TMP` 与仅本进程 `RUSTC/PATH`（环境写法见 `docs/reports/T30-record-runtime.md`）；未重新探查/重建工具链。实际构建：

```powershell
& (Join-Path $bin 'cargo.exe') build --offline --release
Copy-Item -LiteralPath 'Temp/T30/target/release/lfz.exe' `
  -Destination 'Temp/T30/functional-candidate-01/lfz.exe'
```

构建 **exit 0**，原始输出 `Temp/T30/functional-candidate-01/build.log`；`lfz` lib 报 4 条 warning（原有平台分支等），不声称零警告。脚本接口先阅读 `src/cli.rs` 帮助及 `tests/t20_cli_repl.py` / `tests/t21_cli_fmt.py` 的参数解析，未猜测选项。下表都使用上述**固定拷贝**；原始结果在候选目录中，未覆盖旧目录或历史候选：

| 命令 | 实际结果及证据 |
|---|---|
| `& $candidate test --json` | **exit 0**；结果 JSON `{"ok":true,"total":182,"passed":182,"failed":0,"errored":0,...}`，`cases` 182。`legacy-blackbox-json.log` 为 stdout/stderr 合流，包含用例输出共 32 行，不能称整个合流日志为单行 JSON。仅旧黑盒，非 55 项新黑盒。 |
| `python tests/t20_cli_repl.py --binary $candidate --expected-sha f95889a6d71898c961256f9177b78a67f8c188faf3f80ed2b10049b43beea374 --output Temp/T30/functional-candidate-01/repl-regression.json` | **exit 0，37/37**；`repl-regression.log` + JSON 原始逐例结果。 |
| `python tests/t21_cli_fmt.py --binary $candidate --expected-sha f95889a6d71898c961256f9177b78a67f8c188faf3f80ed2b10049b43beea374 --output Temp/T30/functional-candidate-01/fmt-regression.json` | **exit 0，27/27**；`fmt-regression.log` + JSON 原始逐例结果（含精确字节、二次格式化幂等与旧可观察位置等现有断言）。 |

## 新增最小 smoke（与既有回归分开）

项目内独立夹具/运行器 `Temp/T30/functional-candidate-01/{smoke.py,smoke-fixtures/}`，输入 `.lfz` 文件均带 `#42`；**REPL cell 不带文件前导**。执行 `python Temp/T30/functional-candidate-01/smoke.py`，最终 **exit 0**；机器结果 `smoke-results.json`，原始 stdout/stderr 分别为 `smoke-*.stdout` / `smoke-*.stderr`，控制台日志 `smoke-run-v3.log`。首次 smoke 的结果与文件另存 `smoke-v1/`，第二次的另存 `smoke-v2/`：发现**自写 smoke 的 JSON 错误类别键误用 `error_class`**（真实键为 `error`），修正项目内临时运行器并补严格键存在检查、fmt 幂等与双 check 后重跑；不将前两次较弱断言误称强见证，也未改产品/旧测试。

| 新场景 | 实际命令与观测 |
|---|---|
| **check 无 IO** | `$candidate check --json <smoke-fixtures/check-only.lfz>`：**exit 0**、stdout `{"ok":true,"mode":"check","executed":false}`、stderr 空；源码含 `csvRead("orders.csv")`、记录解构和 `writeFile("must-not-exist.txt",...)`；标记文件运行前后均不存在。只证明该次 check 不执行，不是全语义静态分析。 |
| **fmt 字节/语义/诊断位置** | `$candidate fmt <fmt-input.lfz>`：**exit 0**，原文件字节未变；输出仅调整本例 TAB 行首/安全行尾空白，`#42`/字面量保留。再次 `fmt <fmt-output.lfz>` **exit 0** 且输出字节幂等；两份分别 `check --json` **exit 0、executed:false**。分别 `--json run <original/formatted>` **均 exit 2**：先输出相同业务字节 `东\n` 到 stderr，再报相同 `error=TypeError`、`message=记录解构字段 'amount' 期待 int，得到 string`、**line 5 / col 7**；两 JSON 的 `file/traceback.file` 因文件名不同而不同。现 CLI 不暴露直接 token dump；本例的相同可执行结构、精确源字节/幂等/位置及旧 fmt 27 项回归是可观察的保真见证，**不谎称已逐 token 直接比对内部 token**。 |
| **REPL 全局 2 与 CSV** | `$candidate repl`，stdin 原件 `smoke-repl.stdin`：逐 cell `let x=1` → `fn old()=>x` → `let {x:int}={x:2}` → `old()`，随后 `csvRead("orders.csv")` 的第一条记录解构及 `csvGroupSum` 调用。**exit 0，stdout 精确 `2\n东\n{"东":10}\n`，stderr 空**。CSV fixture 中不匹配 `void` 行的金额为 `not-an-int`，按现规范只对匹配 `paid` 的两行聚合得到 10。 |

## 未完成范围

本轮**没有**重跑全套 Cargo（先前 lead 核的 783/0 不冒充本候选实跑），没有证明 CSV 内置运行中取消资源时序，没有执行 55 项新黑盒或性能测窗/同题比较。固定字节候选仅供后续黑盒功能验收，非最终发布或性能冻结；后续任何源码变更需新候选目录与新的 SHA。
