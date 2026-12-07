# tooling-dev — 工作日志
> 只追加，最新条目在最上方。
## [2026-09-27 21:35] T11-CLI 修复：`;;`×`--json` 同通道（bug-B-20260927-01）+ `--help` 文案（obs-A-02）
- 来源: team-lead 任务书「修 CLI 侧缺陷（用户批准全修）：`;;`×`--json` 输出通道 + `--help` 文案」；权威 = `semantics.md` §3.6 #7 / §8.3 / §8.4、`syntax.md` §2.2.0、`interface-contract.md` §10.6。
- 完成:
  - 先复现（修复前，`target\debug\lfz.exe --json run dumpjson.lfz`）：exit 0，stdout **20 B／2 行** = `z ： 5\n{"ok":true}\n`，stderr 0 B（缺陷确认）。
  - `src/builtins.rs`：新增 `pub fn write_dump(text, span) -> R<()>`（`;;` 写通道，复用 `print` 的 `STDOUT_TO_STDERR` 开关）。
  - `src/evaluator.rs`：`Interp::exec_stmt_inner` 的 `StmtKind::Dump` 分支由直写 stdout 改为 `builtins::write_dump(&text, stmt.span)?`；移除随之无用的导入 `std::io::Write` 与 `io as io_error`。
  - `src/cli.rs`：`HELP` 文案对齐 §2.2.0（`.lfz` 要求 `#42`、非 `.lfz` 豁免），去掉一刀切「须以 .lfz 结尾」，明示裸调用等价；流约定文档补 `;;`；+1 单测 `help_text_matches_extension_exemption`。
  - `tests/cli.rs`：+4 e2e（`json_run_dump_success_redirects_to_stderr` / `json_run_dump_and_print_share_channel_in_order` / `json_run_dump_before_error_redirects_to_stderr` / `dump_without_json_still_writes_stdout`）。
  - `OBS-01`/`OBS-02`（`--help` 仅首参生效、`--json --version` 非 JSON）：查证**无 spec 依据**（`--json` 契约仅针对 `run`/`test`），**只汇报不动手**。
- 产出（证据，逐字节）:
  - 修复后 `--json run dumpjson.lfz`：exit 0；stdout **12 B** = `7B 22 6F 6B 22 3A 74 72 75 65 7D 0A`（`{"ok":true}\n` 单行合法 JSON，`ConvertFrom-Json` 解析通过）；stderr **8 B** = `7A 20 EF BC 9A 20 35 0A`（`z ： 5\n`）。
  - `--json` 下 print/;; 同通道有序：stderr `A\nz ： 5\nB\n`（12 B），stdout 仍 12 B；非 `--json`：`;;` 写 stdout（8 B）、stderr 空。
  - `--help` 新文案 stdout **1514 B**（exit 0）：含「裸调用 lfz <file> 等价 lfz run <file>」+「非 .lfz 文件 豁免 #42 前导（§2.2.0）」，**不含**旧句「<file> 须以 .lfz 结尾」。
  - `cargo build` **0 warning**；`cargo test` **456 passed / 0 failed / 0 ignored**（lib 368 + main 48 + tests/cli 28 + tests/test_runner 12）；`lfz test` **87/87 exit 0**。
  - 字节数：`src/cli.rs` 40548 / `src/builtins.rs` 96304 / `src/evaluator.rs` 141770 / `tests/cli.rs` 23476（后三者含 runtime-dev 并发改动）。
- 决策: 写入 ADR `[2026-09-27 21:32] [tooling-dev] CLI 修复…`。
- 下一步: verifier 复验（`--json run` 含 `;;` → stdout 单 JSON、`;;` 落 stderr；`--help` 无旧句）；黑盒可选补 1 条正向用例（test-engineer）。
- 阻塞: 无。附注：默认 `target\` 被另一路只读深度探针脚本间歇占用（`cargo build` `os error 5`），本批曾用隔离 `CARGO_TARGET_DIR` 复现；探针结束后默认 `target\` 亦复跑通过（0 warning / 456 passed）。
## [2026-09-27 17:30] P4.4 打包为可直接执行的 `lfz`（裸文件调用 + release 优化 + 打包/安装脚本）
- 来源: team-lead 任务书「P4.4 — 打包为"可直接执行的 `lfz`"」（用户原话：像 Python 那样 `lfz Hello.lfz` 直接运行）。
- 完成:
  - `src/cli.rs`：新增 `Command::Script`（裸文件调用）。`parse_args` 去掉了「未知命令」分支——非 `-` 开头的首个参数一律视为脚本路径（恰一个参数）；`execute` 分派到新 `run_script`。
  - `run_file` 抽出共用 `report_eval`（json / 人类可读两路），`run_script` 复用；裸文件入口**校验收紧**：须以 `.lfz` 结尾（`is_lfz_path`，大小写不敏感），否则 `IOError: 只支持 .lfz 脚本文件：'<path>'`（退出码 2）；`.lfz` 不存在 → 既有 `IOError: 无法读取：<path>`（退出码 2）。`run` 子命令**不**施加扩展名限制（向后兼容）。
  - `--help` 重写：`lfz <file>` 置于首行；明确 `--json` 位置不限（`lfz --json <f>` / `lfz <f> --json` / `lfz run [--json] <f>`）。
  - `Cargo.toml`：新增 `[profile.release]` = `lto=true` / `codegen-units=1` / `strip=true`。
  - `scripts/build-release.ps1`（新，纯 ASCII 3047 B）：`cargo build --release` → 复制 `target\release\lfz.exe` → `<OutDir>\lfz.exe`（默认 `dist`）→ 打印 `--version` → 冒烟 `examples\hello.lfz`；`-OutDir` 支持；失败非零退出（实测 exit 1）。
  - `scripts/install-lfz.ps1`（新，纯 ASCII 7354 B）：装到 `%LOCALAPPDATA%\Programs\lfz\`；用 `[Environment]::SetEnvironmentVariable('Path',...,'User')`（**非 setx**）追加 PATH；改前备份旧用户 PATH 到 `...\lfz\path-backup.txt`；`-Uninstall`（移目录 + 摘 PATH + 备份保留到 `...\Programs\lfz-path-backup.txt`）；**默认 dry-run**，`-Apply` 才执行。
  - `tests/cli.rs`：+8 e2e（裸文件成功/等价 run、不存在、非 .lfz、无扩展名、`--json` 前置/后置、多参报错、`run` 不限制扩展名）；`src/cli.rs`：+5 单测（裸文件解析、`is_lfz_path`、非 .lfz 拒（含 --json）、裸文件成功），并同步改 1 处旧断言（`frobnicate` 由「未知命令」改为裸文件路径——CLI 契约有意变更）。
- 产出（证据）:
  - `cargo build --all-targets`（先 `cargo clean -p lfz` 全量重编）→ **0 warning**；`cargo build --release` → **0 warning**。
  - `cargo test` → lib 362 + bin 47 + `tests/cli.rs` 24 + `tests/test_runner.rs` 12 = **445 passed / 0 failed**（原 432 零破坏，新增 13）。
  - `cargo run --quiet -- test` → `汇总：共 85 个用例，通过 85，失败 0，错误 0`，exit 0。
  - 裸 vs run：`cargo run --quiet -- examples/hello.lfz` 与 `... -- run examples/hello.lfz` 均 `Hello, LFZ!`，exit 0；裸缺文件 → `IOError: 无法读取：nope.lfz` exit 2；裸 `README.md` → `IOError: 只支持 .lfz 脚本文件：'README.md'` exit 2。
  - `dist\lfz.exe` = **704000 B**；`dist\lfz.exe Hello.lfz` → `Hello, LFZ!` exit 0；`dist\lfz.exe --json Hello.lfz` → stdout 恰 12 B `{"ok":true}`、`Hello, LFZ!` 在 stderr、exit 0。
  - `install-lfz.ps1`（无 `-Apply`）dry-run：打印计划；用户 PATH 前后 SHA256 相同（len=549）、InstallDir 未创建。
- 决策: 写入 ADR `[2026-09-27 17:30] [tooling-dev] P4.4 …`。
- 下一步: README / docs/guide 增补 `lfz <file>` 用法（分别由 release-manager / docs-writer 落地，建议文本见汇报）；PATH 实际修改需用户批准后由 team-lead 执行 `-Apply`。
- 阻塞: 无。
## [2026-09-27 17:05] P4.2-fix：`--json` 下 `print` 重定向 stderr（stdout 恒为单个 JSON）
- 来源: team-lead 任务书「P4.2-fix — 让 `--json` 模式下的 `stdout` 真正只含 JSON」；**唯一一次跨模块授权**（限 `src/builtins.rs` 输出目标切换）。
- 完成:
  - `src/builtins.rs`（**仅**输出目标切换，未触碰其它逻辑）：新增进程级 `static STDOUT_TO_STDERR: AtomicBool`（默认 `false`）+ `pub fn set_stdout_to_stderr(on: bool)` + 私有 `stdout_to_stderr()` + 写行内核 `write_line<T: Write>`；`b_print` / `b_input` 按开关择流（默认 stdout，开关开时 stderr）；**`b_eprint` 保持不变**（恒 stderr）。
  - `src/cli.rs::run_file`：开头 `lfz::builtins::set_stdout_to_stderr(json);`（覆盖 `run --json` 成功/失败两路径）。
  - `src/test_runner.rs::run`：开头 `lfz::builtins::set_stdout_to_stderr(json);`（覆盖 `test --json`）。
  - `tests/cli.rs`：+2 e2e —— `json_run_print_success_redirects_to_stderr`（程序 `print` + `run --json`：stdout **逐字符 = `{"ok":true}`**，print 在 stderr）、`json_run_print_before_error_redirects_to_stderr`（先 print 再 `1/0`：stdout 单行错误 JSON，print 在 stderr）。
  - `tests/test_runner.rs`：+1 e2e —— `json_print_case_stdout_is_single_json`（含 `print` 用例 + `test --json`：stdout **逐字符 = 预期汇总 JSON**，print 在 stderr）。
  - `docs/tooling/runner-contract.md`：§6 与 §9.3 的「已知限制」改为「**已解决**（`--json` 下程序输出重定向到 stderr，stdout 恒为单个 JSON）」；§9.4 增落点；状态 → v1.2。
- 产出（证据）:
  - `cargo build --all-targets` → **0 warning**；`cargo test` → **431 passed / 0 failed**（lib 361 + bin 42 + `tests/cli.rs` 16 + `tests/test_runner.rs` 12；原 428 零破坏，新增 3）。
  - `lfz run --json examples/hello.lfz` → stdout 恰 `{"ok":true}`（`ConvertFrom-Json` 解析通过），**`Hello, LFZ!` 在 stderr**，exit **0**。
  - `lfz run --json <先 print 后 1/0>` → stdout 单行 §8.3 示例 4 形状 JSON（`ZeroDivisionError`/`除以零`/line3/col1），marker 在 stderr，exit **2**；原始字节含 UTF-8 `E9 99 A4…`（= 除以零）。
  - `lfz test --json`（临时目录含会 print 的用例）→ stdout 恰唯一汇总 JSON（`ConvertFrom-Json` 解析通过），marker 在 stderr，exit **0**。
- 决策: 写入 ADR `[2026-09-27 17:05] [tooling-dev] P4.2-fix …`（跨模块影响 test-engineer/verifier → 契约 §9.3 由「已知限制」升为「已解决」）。
- 下一步: 通知 test-engineer（若其用例依赖「print 会污染」的旧假设需知悉）；P4 剩余 REPL / 打包。
- 阻塞: 无。
## [2026-09-27 11:23] P4.2 `--json` 机器可读输出（`lfz run --json` / `lfz test --json`）
- 来源: team-lead 任务书「P4.2 — `--json` 机器可读输出」；权威字段 = `docs/spec/semantics.md` §8.3 示例 4 / §8.4 + `interface-contract.md` §8.1 / §10.6 + D-008。
- 完成:
  - `src/json.rs`：新增 `Json::Int` + `pub fn encode(&Json) -> String`（紧凑单行；转义 `"`/`\`/控制字符；**非 ASCII 原样**，与示例 4 一致）；+4 单测（含示例 4 逐字符）。
  - `src/cli.rs`：`execute` 全局摘除 `--json` → `run_file(path, json, out, err)`；新增 `success_json` / `error_json` / `push_error_fields` / `traceback_json`（字段与顺序对齐 §8.3 示例 4）；`--help` 增 `--json`；+6 单测。
  - `src/test_runner.rs`：`run(args, json, out, err)`；`json` 模式只写一行汇总 JSON（`ok/total/passed/failed/errored/cases`），逐用例 `case_json` 复用 `cli::push_error_fields`；环境错误仍 stderr、stdout 空；+5 单测。
  - `tests/cli.rs`：+7 e2e（成功 / 缺 `#42` / 语法错 / 运行期错示例 2 traceback / 断言失败 / `IOError` null / `--json` 位置）。
  - `tests/test_runner.rs`：+4 e2e（混合 / 全过 / ERROR / 环境错误 stdout 空）。
  - `docs/tooling/runner-contract.md`：新增 §9（`--json` 字段契约 + 流约束 + 已知限制 + 落点）；状态 → v1.1。`src/main.rs` 注释同步。
- 产出（证据）:
  - `cargo build --all-targets` → **NO WARNINGS**（exit 0）。
  - `cargo test` → lib 361 + bin 42 + `tests/cli.rs` 14 + `tests/test_runner.rs` 11 = **428 passed / 0 failed**（原 402 零破坏，新增 26）。
  - `run --json <运行期错程序>` → 单行 `{"ok":false,"error":"ZeroDivisionError","message":"除以零",...,"line":3,"col":5,"traceback":[{"...","line":5,"func":"<module>"},{"...","line":3,"func":"half"}]}`，**退出码 2**，stderr 0B（与 §8.3 示例 2 对齐）。
  - `run --json <缺 #42>` → `{"ok":false,"error":"CosmosAnswerError","message":"你忘记了宇宙的答案","file":"...","line":1,"col":1,"traceback":[{"...","line":1,"func":"<module>"}]}`，退出码 2（与示例 4 逐字段一致）。
  - `test --json <临时目录>` → 单行 `{"ok":false,"total":3,"passed":1,"failed":1,"errored":1,"cases":[... PASS/FAIL(AssertionError)/ERROR(ZeroDivisionError) ...]}`，退出码 2；全过目录 → `{"ok":true,"total":1,"passed":1,"failed":0,"errored":0,...}`，退出码 0。全部夹具建于 `%TEMP%`，`tests/` 未留文件。
- 决策（已提 ADR 2026-09-27 11:23）: ① `--json` 全局开关；② 成功 = `{"ok":true}`；③ 加载/解析期 traceback = 合成单帧 `<module>`，`IO` 无 span → `line/col:null`、`traceback:[]`；④ `test --json` 汇总 schema（与 `run` 同源错误字段）；⑤ stdout 只 JSON、诊断转 stderr。均为规范未逐字钉死处的「与示例 4 同源」最小推广。
- 下一步: REPL（可选）+ `scripts/package.ps1` + `scripts/lfz.ps1`/`lfz.bat` 启动器；运行章节与 docs-writer 协作；与 test-engineer 联调。
- 阻塞: 无。**已知限制**：内建 `print`/`check` 直写进程 stdout/stderr，CLI 无法接管（不改 builtins），`--json` 下被运行程序的 `print` 会与 JSON 交错；已写入 runner-contract §9.3。
## [2026-09-27 11:16] P4.1 `lfz test` 一键测试 runner（评分项 2 基础设施）
- 来源: team-lead 任务书「P4.1 — `lfz test` 一键测试 runner」；契约 = `docs/spec/interface-contract.md` §11.2（T-R1…T-R4）+ §8.1（退出码 D-008）。
- 完成:
  - `src/cli.rs`：新增 `lfz test [路径...]` 子命令（`Command::Test`）、更新 `--help`/用法/退出码文案；把执行链抽成 `pub(crate) fn eval_case() -> CaseEval`（`run_file` 改为复用）。
  - `src/test_runner.rs`（新，bin 私有模块）：发现（默认 `tests/**/*.lfz`、跳过 `fixtures/`、显式路径/文件）+ `cases.json` 清单 + 判定 + 报告 + 退出码。
  - `src/json.rs`（新，bin 私有模块）：std-only 递归下降 JSON（含 `\uXXXX`/代理对/BOM），用于读清单；**未引第三方依赖、未动 `lib.rs`**。
  - `tests/test_runner.rs`（新）：7 个 e2e（默认发现/缺前导 ERROR/`check` 非致命/清单负例/显式目录/--help）。
  - `src/test_runner.rs` 内 13 单测 + `src/json.rs` 内 4 单测（全部用系统临时目录，**不在 tests/ 留夹具**）。
  - `docs/tooling/runner-contract.md`（新，派生契约：发现规则全文 / 清单 schema / 判定与退出码裁定 / 输出格式 / T-R1–T-R4 落点对照）。
- 产出（证据）:
  - `cargo build --all-targets`（先 `cargo clean -p lfz` 全量重编）→ **0 warning**。
  - `cargo test` → lib `361 passed` + bin `27 passed` + `tests/cli.rs` `7 passed` + `tests/test_runner.rs` `7 passed`，**0 failed**（合计 402；原有 377 零破坏）。
  - `cargo run -- test`（项目根，`tests/` 暂无 .lfz）→ stderr `未发现任何测试用例`，**退出码 2**。
  - 临时混合套件（pass/assert-fail/1÷0/soft-check + 清单负例）→ `PASS 3 / FAIL(AssertionError,带§8.2位置) / ERROR(ZeroDivisionError)`，汇总 `共 5 通过 3 失败 1 错误 1`，**退出码 2**。
  - 全通过套件 → `共 2 通过 2`，**退出码 0**；仅失败套件 → `共 1 失败 1`，**退出码 1**。
- 决策（已提 ADR）: ① `ERROR` 优先于 `FAIL`（并存 → 退出 2）；② 清单 `expect` 类名不符 / 未报错 → `FAIL`；③ 发现 0 用例 → 环境错误退出 2；④ 报告写 stdout、runner 错误写 stderr；⑤ 自动发现跳过任意 `fixtures` 目录。
- 下一步: 通知 test-engineer 契约就绪；P4 剩余 `--json` / REPL / 打包 / 启动器。
- 阻塞: 无。契约 3 处歧义已按「最贴近原文」裁定并列为「待确认」，上报 team-lead。
## [2026-09-23 23:40] P3.10 最小 CLI + 端到端打通
- 来源: team-lead 任务书「P3.10 — 最小 CLI + 端到端打通」
- 完成:
  - `src/cli.rs`（324 行）：`execute()` 解析 `run <file>` / `--help` / `--version`，按 `loader::load_file → lexer::lex → parser::parse → evaluator::eval_module_traced` 顺序执行。
  - `render_error()` 按 `semantics.md` §8.2/§8.3 精确渲染：`CosmosAnswerError` 仅 `File "<path>", line 1`；`SyntaxError` = `File` 帧 + 源码行 + 插入符；运行期 = `Traceback (most recent call last):` 头 + 逐帧（最外层→最内层，帧名由 `TracedRun::frame_name` 反查）。位置：行号在 `File` 行、列号由插入符表达。
  - 退出码：`0` 成功 / `1` 测试失败（P4 预留）/ `2` 一切错误（CLI 参数、语法、运行、环境）。
  - `src/main.rs`：`mod cli;` + 收集 args + 调用 `cli::execute` + `process::exit(code)`。
  - `examples/hello.lfz`（25 B，UTF-8 无 BOM，首行恰为 `#42`）。
  - `tests/cli.rs`（181 行）：7 个 e2e（`std::process::Command` + `CARGO_BIN_EXE_lfz`，零第三方依赖）+ `cli.rs` 内 8 个单测。
- 产出（证据）:
  - `cargo run -- run examples/hello.lfz` → `Hello, LFZ!`，退出码 `0`。
  - 缺 `#42` 的 `.lfz` → stderr 逐字节 = `File "<path>", line 1\nCosmosAnswerError: 你忘记了宇宙的答案\n`（脚本断言 `EXACT_MATCH=True`，116 B），退出码 `2`。
  - 语法错 `#42\nlet x = 1 $ 2\n` → `  File "<path>", line 2` + `    let x = 1 $ 2` + `              ^` + `SyntaxError: 非法字符 '$'`，退出码 `2`，无 Traceback 头。
  - 运行错 `#42\n1 / 0\n` → `Traceback (most recent call last):` + `  File "...", line 1, in <module>` + 源码行 + 插入符 + `ZeroDivisionError: 除以零`，退出码 `2`。
  - `cargo build` → `Finished`，**0 warning**；`cargo test` → lib `277 passed; 0 failed` + bin `8 passed; 0 failed` + `tests/cli.rs` `7 passed; 0 failed`（合计 292）。
- 决策（已提 ADR）: 错误诊断流 = **stderr**；Traceback 头按**阶段**判定（加载/词法/语法期一律无头，含加载期 `IOError`/`NotUtf8`）；`CosmosAnswerError` 的 `File` 行**无缩进**（照 §8.3 示例 3）。
- 下一步: 等待 team-lead 派 P4；P4 首件事 = runner 契约先行（`docs/tooling/runner-contract.md`）并通知 test-engineer。
- 阻塞: 无。附注：`semantics.md` §8.3 示例 2 内层帧缺 4 空格缩进（与 §8.2 通用帧格式不一致），本实现以 §8.2 规则为准，已提示 language-architect。
## [2026-09-22] 角色初始化
- 来源: 团队初始化（系统构建）
- 完成: 角色定义与活文档建立
- 产出: `.opencode/agents/tooling-dev.md`
- 下一步: 等待 team-lead 调度

## [2026-10-24 13:39] T11-V01：fresh cwd 的 runner 工作目录准备
- 来源：team-lead 调度修复 verifier 的 bug-20261024-V01。
- 完成：先增加真实 IO 用例回归复现失败，再最小新增 runner cwd/Temp 准备；文件冲突受控返回环境错误；契约更新 v1.3。
- 产出：src/test_runner.rs、tests/test_runner.rs（新增3测试）、docs/tooling/runner-contract.md。定向 15/15；cargo test 494/494 exit0；现工作区与独立缺Temp cwd 完整黑盒均130/130 exit0。完整日志及独立cwd路径见 STATUS.md。
- 决策：不改 cwd；仅有效非空集在执行前准备 Temp；IO 语言语义不变。请 team-lead 统一转告 test-engineer 并追加跨角色 ADR。
- 下一步：verifier 重跑原 witness，team-lead 更新看板与计数。
- 阻塞：无；cargo 有环境 hard-link fallback warning，无源码告警结论。
## [2026-10-25 00:57] T12-05 CLI源码入口与脚本参数
- 来源：team-lead任务书；architect冻结syntax §16及interface-contract §16。
- 完成：--字面参数透传、-e与stdin源码入口、统一大栈求值和错误路径；保护CODE/argv里的--json；保持旧文件/runner行为。
- 产出：src/cli.rs、src/main.rs、tests/cli_t12.rs、docs/tooling/runner-contract.md及evidence/T12日志。
- 验证：原cli28+新增12集成全通过，bin原48全通过，均exit0；全部临时文件和cargo环境项目内。
- 决策：无新增语义，按architect契约；原tests/cli.rs未修改，未Git。
- 下一步：全量回归与独立验收由team-lead统筹。
- 阻塞：无。
## [2026-10-27 19:59] T14非执行check命令实现与作者收工
- 来源：team-lead按用户连续全自动推进授权，冻结三spec §17。
- 完成：三来源CheckInput独立load/lex/parse/drop大栈路径；严格机器模式executed:false，CODE保护及usage例外；runner契约§11和帮助同步。未调用求值入口或Interp。
- 证据：新增12组进程测试，旧实现0/12红测；首候选11/12为新测试行号期望错误，既有run/check同为line2,col8，只修新断言后12/12。所有日志保留。完整release542/542，build exit0，最终774656B/hash83f56a194e216862c45377f4c3971b085744a7ba2363163e1edac6af5e85ac79。
- 产出：docs/reports/T14-tooling.md、docs/tooling/evidence/T14/manifest.json及五份原始日志，src/cli.rs、main说明、tests/cli_t14.rs。
- 下一步：独立非执行见证/黑盒、指南及交付复制由team-lead衔接。
- 阻塞：无；性能R304未关闭，不宣布正式发布。无旧测试/核心/spec/profile/dist/Git变更，收工后停止执行。

## [2026-10-30 02:52] T16-B静态模块图CLI收工
- 来源：team-lead轻量接续，三spec§20冻结含20.9/20.10。
- 完成：check三来源counted读取/根一次parse/无声明legacy例外/有声明移交模块图/真实来源错误渲染，全部大栈析构。
- 产出：src/cli.rs、tests/cli_t16b.rs七组、runner-contract§13、T16-B-tooling作者报告与原始日志manifest。旧dist红见证保留。
- 验证：默认新CLI2/7和全cargo lib439+8失败均因canonicalize沙箱权限，原记录保留；按授权同release harness提权7/7及八程序584/584全过，无改产品/测试或重编译。build exit0，最终859136B/hash8ea375dcd08098ef61d040a57a7b1ad28a28c2fdc25a5ca4921a75b728944480。
- 下一步：独立验收、交付复制、C模块初始化由team-lead接续。
- 阻塞：无CLI实现阻塞；未改core/runtime/spec/旧tests/profile/dist/Git，不宣称模块运行或性能R304完成。收工后停止操作。

## [2026-10-30 08:03] T16-C CLI收工
- 来源：team-lead§21实施/明确B断言迁移及runner宿主异常修复授权。
- 完成：run三来源counted parse once/graph执行，真实跨文件错误与原index折叠诊断，check无初始化。HostFailure不伪造LFZ类且runner提前stderr2，合成红绿并含Located递归。
- 证据：599同release harness提权全过，默认8canonicalize权限失败/修前598/编译误用private字段日志保全；最终902656B/hashcdedc9b980aa207b28bf895ef95ce76fde18e47ef758c19c187b3f9c2da08006。报告及原始manifest已落盘。
- 下一步：独立验证/公开29/交付由team-lead，无实现阻塞。未动core/runtime/spec/profile/dist/Git，收工停止操作，R304不宣布关闭。

## [2026-10-30 12:55] T17只读CLI准备收工
- 来源：root账户限制恢复后的继续任务，先准备不抢runtime编译。
- 完成：读取三spec§22/T17-design、实际scanner/run/check/graph/runner，形成T17-CLI-review.md最小方案与测试矩阵。
- 风险：runner错误注册12→13机械扩；checked_add错误必须usage而非HostFailure；help额外等号简写需精确边界。
- 下一步：runtime库稳定后另GO才实施CLI及新测试，成为唯一完整release编译者。
- 范围：本轮未改源码/未编译/未启动新产品/未Git或dist，Temp项目内，无依赖安装。准备完成停止腾slot，R304仍OPEN。

## [2026-10-30 13:23] T17 CLI阶段与最终编译交接等待
- 来源：root GO唯一CLI实施/编译，runtime库467通过。
- 完成：严格两flag scanner/前端后EvalLimits与checked_add usage、默认unlimited旧路径、13类runner注册、九组CLI新测试。
- 证据：初次默认6/8中的适用性缺陷修复/身份沙箱失败保留；随后同十release harness提权620/620，F487942592B/build0，精确阶段快照与manifest保存。
- 后续：root/architect精确补钉等号文案已仅改源/新断言未编译，root要求等runtime实际并发/HOF/diamond/模板补测试后合一次最终完整编译。当前620不是最新源最终成绩。
- 边界：无runtime/core/spec/旧test/dist/Git修改，暂停编译腾slot等交接，R304保持OPEN。

## [2026-10-30 13:30] T17最终完整编译与作者收工
- 来源：root轻量GO合runtime四unit与等号文案最终编译。
- 验证：交接evaluator a673cca7…前后相同，新十harness提权624/624（471+50+28+12+12+7+5+9+15+15），0失败忽略，build0；真实并发取消/7HOF/diamond/default用例通过。
- 最终：943104B/hash1946ab9ca5162d68f83a9d098424bd0bafdf6feadc6ea90527e0db9e1db12c45，源及日志final-manifest和final2记录保存。F487/620阶段保留不冒充最终。
- 交接：root立即公开121和独立验收；本人停改源/编译/测试，未动dist/Git/profile/core/runtime/spec/旧tests，R304仍OPEN。

## [2026-10-30 17:58] T18-A backend/CLI作者收工
- 来源：用户重置用量后root恢复原任务，限当前T18-A交付后停止。
- 完成：owned Windows Job挂起纳管/继承白名单/公平有界drain/kill-wait及后代回收；能力context与cleanup诊断CLI/runner门禁。无裸spawn fallback，无reader线程。
- 验证：646十一release harness全过，90s外watchdog未触发；真实本地fixture包含后代持pipe/双流/UTF8/非零/EOF/timeout/真实native取消及故障注入。首watchdog缺RUSTUP_HOME环境失败保留，补env重跑同产物。
- 候选：984576B/hashe5f57aa823ad7738fc136ee39b585d7c1db288ff9f28253f3cfa8016f8b34682；递归src/Cargo/测试manifest、精确源码exe-fixture ZIP与原始日志已存。
- 下一步：root处理Linux路径校验/组合消息回执和独立验证；源码/执行停止，任何修订需新hash。未动runtime/core/spec/dist/Git，R304OPEN。

### [2026-10-30 18:26] T18-A关闭诊断补丁收口
run独占Handles注册表显式早关/逆序最终关，Drop仅兜底，CloseHandle失败诊断及真实关闭注入，2unit覆盖正常/启动/Assign/pipe失败及真实取消主因。runtime平台修复1unit同编，release no-run/build0，十一harness649/649，新984064B/SHA4093714B2DC61BB72DBC4F43DB67A798A9BCAF152AD33A11D4D7457D1F7D9C86。docs/tooling/evidence/T18-A-close/递归manifest+ZIP，旧E5/646全部保留。源码静默交root，仅本轮，不HTTP/Git/dist。

### [2026-10-30 23:56] T18-B只读backend review
已读启动文件与现context/backend，查Microsoft官方文档，报告docs/reports/T18-B-backend-review.md。同步分阶段timeout非总时界；异步close后仍callback须HANDLE_CLOSING，有限清理缺口及Job helper备选明确报root。context shape兼容/能力策略待架构，不改产品不编译、不公网/Git。完成腾slot。

### [2026-10-31 00:15] T18-B作者实现收口
owned HTTP backend/CLI/runner双诊断门禁，先红再首4/最终7生命周期，40真实Barrier取消完成race及20normal，TLS自签拒绝12175/appbytes0，API头原件publicN61。唯一release全12harness667/667/build0，新1029120B/SHA18D328D9E48780F8E6AE638F9AD24F53186D94F2207CA24DA8928CBBBA0D0916。永久递归manifest+ZIP，失败/阶段日志保全；源静默交root公开独立，不dist/Git/automation/T19。

### [2026-11-03 21:47] T19只读资源/验收review收口
完整启动后读现项目与官方std/Win32资料，产出docs/reports/T19-tooling-review.md。建议有界chunk+raw行限额、局部RAII/std close错误边界不扩FFI；Windows排他重开负对照及句柄plateau，不拿rename/delete当证明；100MiB独立oracle与10/100/300MiB峰值WS/吞吐方法。未产品/测试/CLI写、未编译/大fixture/外装/公网/Git；交root/architect，等冻结契约，只T19不automation/T20。

### [2026-11-04 01:23] T19实现最终684通过收口
reader/lib实现，reader11+runtime5+core新测试同编全验；首515/1新增测试TwoStatements失败完整保全，仅改新增test换行。最终12harness684/684/build0，新1041920B/SHA5D2219F88DB8B3196CAC259941FC0A8A3B489EF03519BC7E20415F8EDF6388E5。真实同host活句柄负控与全部Outcome返回后排他/Drop spy/故障/plateau通过，有效输入旧红新绿。递归源码Rust测试manifest与精确ZIP落docs/tooling/evidence/T19，源/编译静默交root公开独立/perf，不dist/Git/T20/automation。

### [2026-11-04] T20只读CLI/REPL/formatter review
完整启动读NEXT/现CLI/main/parser/lexer/AST/loader/source/evaluator/input及官方std文档，报告docs/reports/T20-tooling-review.md。推荐显式REPL/cell+runtime持久session同大栈；输入共享Stdin逐次借锁释放后eval，不跨worker持锁/私有预读；来源/预算/权限/reset/模块边界交架构。formatter缺trivia/AST已脱糖，建议有依据暂缓。未产品写/编译/旧test/Git/外装/公网，腾slot，仅T20不automation不替R304。

### [2026-11-04] T20前端实现与首完整回归交接
按§26接REPL/sharedstdin/有界pending/同大栈/typedprobe/session/render/exit/flags与poison门禁，Write+Send仅binary内部获root批准。首2/2+5/2失败保留，修本人assignment新oracle与真实compile-source adapter后2/2+7/7过。完整lib527/1在runtime新增import顺序oracle，精确日志报root，未越权修改，源编译暂停腾slot待owner交接；无最终hash或全套成功声明。formatter独立评估本轮暂缓，真实PTY尚待验，不改旧tests/dist/Git/外装/公网/automation。

### [2026-11-13 00:34] T21 格式化作者验收
格式化 API、原始参数分派与新测试已完成。旧候选红测保留，定向 8 项及完整 715 项通过。候选 1117184B，SHA256 `76ac4cb51fe8ff1a67cd697540e483f50759e4fd67dce00636781481d492f11e`。真实脚本前后错误位置、traceback 与文件效果一致。递归清单与候选 ZIP 保全，源冻结交 root 独立验收。

### [2026-11-14 23:41] T22 中文终端验证收口
封存私有 ConPTY 六组对照。正常可读写三组通过中文输入、回显与诊断，437/936 仅写输出复现乱码，65001 仅写通过。独立原生控制台结果互证。报告与 SHA 索引落盘，产品源与二进制沿交付版。

## [2026-11-21 00:00] 工具链中文阅读注释（日期记录，具体时分未采集）
- 来源：team-lead 轻量启动任务；追加授权更正 lib 过时骨架说明与同类失效头注释。
- 完成：6 个职责内源码文件新增18条独立普通注释；替换lib/cli两条过时文档注释。覆盖短阅读顺序、命令调度、REPL、check/run/fmt/test入口和输出协议、formatter保守规则。
- 产出：src/lib.rs、main.rs、cli.rs、formatter.rs、json.rs、test_runner.rs；写入时移除新增注释后的原字节严格还原比较均通过；未格式化、未编译/跑测试，统一交主调度。
- 决策：无新增设计决策；仅注释维护。
- 下一步：主调度统一检查。
- 阻塞：无。
## [2026-11-21 10:30:05] CLI 头部生命周期说明收口
- 来源：team-lead 追加任务。
- 完成：仅替换 cli.rs 顶部过时的最小CLI/只做两件事/本批范围说明，改为当前命令生命周期与职责边界，保留权威契约、后续裸调用、流协议、退出码说明。
- 验证：从裸文件调用章节起原文本后缀严格比较未变；未编译、未测试。
- 源码停止：2026-11-21 10:30:05 Asia/Shanghai。
- 下一步：交主调度统一检查；无阻塞。

## [2026-11-21 10:35:57] 库模块索引注释订正
- 来源：team-lead 最终复读反馈。
- 完成：仅改 src/lib.rs；移除 error 模块的旧尾注，用独立前置注释准确说明 LzError / R<T>，不保留易过时的变体计数；为 http_control、line_reader、formatter 各补一句职责。
- 验证：逐项匹配原注释与模块声明；保留原换行，未编译/跑测试；只改注释。
- 源码停止：2026-11-21 10:35:57 Asia/Shanghai；下一步交主调度统一验证，无阻塞。

## [2026-12-01 11:44] Linux 兼容性测试门禁：两个 Windows 专属集成测试加 crate 级 cfg
- 来源：team-lead 轻量启动任务，范围仅限 Linux 门禁修复，不做其他重构、不 git commit/push。
- 完成：`tests/cli_t18a.rs`（6 项，Windows 受控子进程 + `Temp/toolchain/.../rustc.exe` 夹具）与 `tests/cli_t18b.rs`（3 项，Windows WinHTTP）文件首加 `#![cfg(windows)]`，并各加一行中文注释「Windows 专属能力测试，非 Windows 平台由产品返回 Unsupported」。断言与用例名一条未改。
- 证据：Windows 本机 `cargo test --release` exit 0，**726 passed / 0 failed / 0 ignored**（t18a 6 项、t18b 3 项照常执行并 ok）；WSL2 Ubuntu 24.04（cargo 1.100.1）`cargo test --release --no-fail-fast` exit 0，**693 passed / 0 failed / 0 ignored**（差 33 = 24 个 Windows 专属单测 + 9 个跳过的集成测试）。原始日志 `Temp/2026-12-01/tooling/windows-cargo-test.txt`、`Temp/2026-12-01/tooling/linux-cargo-test.txt`。
- 决策：平台门禁用 crate 级属性而非逐测试 `cfg_attr`，保证 Windows 侧零改动、Linux 侧整文件不参与；如需在 Linux 保留可测部分须另提方案，不在本轮范围。
- 下一步：交主调度转达 verifier / 文档口径（Linux 计数改为 693）；WSL 侧复验 `lfz test` 与 build 结论沿用 facts.md。
- 阻塞：无。
## [2026-12-03 14:32] T30-02 定位 Rust 工具链并运行未改源码基线
- 来源: team-lead 派发的 T30-02 隔离工作区环境探查任务。
- 完成: 完整启动后核对项目历史、Cargo、构建脚本、PATH 与 WSL；找到父级已有 Rust 1.90.0 直连二进制。将全部 Cargo/临时写入定位本项目 `Temp/T30`，未改全局环境，实际运行 `cargo test --offline --release`。
- 产出: `docs/reports/T30-environment.md`；`Temp/T30/cargo-test-offline-release.txt`（46,258 B，665 行）：编译成功，lib 532 passed / 12 failed，exit 101；后续测试目标未运行。`git status --short -- src tests Cargo.toml Cargo.lock` 为空。
- 决策: 无跨角色契约改动；保持首次失败原件，不把工具缺 PATH 或旧 726/0 冒充当前绿基线。
- 下一步: 请求 team-lead 确认项目内夹具路径准备后完整复测。
- 阻塞: 当前工作区不含既有测试硬编码的 `Temp/toolchain/cargo/bin/rustc.exe`；12 项表现为 OS code 3 NotFound，原因需复核。
## [2026-12-03 14:36] T30-02 第一次修正：项目内真实夹具与完整基线
- 来源: team-lead 授权在当前项目内恢复真实测试夹具路径、先定向后完整串行及默认并行复测。
- 完成: 核对首轮 12 项的真实源码失败点：T19 父目录 3、T18-B 父目录 1、硬编码 rustc 代理 8；仅项目内准备目录、复制已装真实 rustup 代理（源目标 SHA256 一致）并在项目内 RUSTUP_HOME 建指向已有工具链的 junction。定向验证 5 命令全 exit 0；真实全套串行与默认并行各 exit 0。
- 产出: `docs/reports/T30-environment.md`；原 `Temp/T30/cargo-test-offline-release.txt` 保持不变；新增 `Temp/T30/{targeted-fixture-validation,cargo-test-offline-release-serial,cargo-test-offline-release-parallel-after-fixtures}.txt`。串行 `cargo test --offline --release -- --test-threads=1` 和默认 `cargo test --offline --release` 均 726 passed/0 failed/0 ignored，涵盖 lib 544、main 58、集成 124，doc-tests 0；`git status --short -- src tests Cargo.toml Cargo.lock` 空。
- 决策: 无跨角色契约或产品修改；保留首轮失败及测试间目录初始化依赖的边界。
- 下一步: team-lead 可采用当前隔离工作区的实际绿基线；新的空 worktree 需按报告重建项目内路径。
- 阻塞: 无；未下载/安装、未改项目外文件或全局 PATH。
## [2026-12-03 16:14] T30-05B-register：CSV reader 接入统一 Cargo
- 来源: team-lead `T30-05B-REGISTER-BRIEF.md`；reader 独立复审双 GO、F01/F02/F03 已关闭。
- 完成: 先以 `cargo test --offline --release --lib -- --list` 保存 CSV 缺席证据（550 项、0 CSV），再仅为 `src/lib.rs` 加 `pub(crate) mod csv;`；注册后实际列出 `csv::tests::` 18 条（lib 568）；全套串行 750/0/0 exit 0、默认并行另跑 750/0/0 exit 0；`cargo build --offline --release` exit 0；同项目内候选跑既有 `test --json`，182/182 exit 0。
- 产出: `src/lib.rs`、`docs/reports/T30-csv-registration.md`、`Temp/T30/register-{before-list,after-list,serial,parallel,build,blackbox-json}.txt`。实际 release exe SHA-256 `4235D383EBA200574F03CBFD26EC957D6A38F8648362946C69C60FF8D4D470F1`；`git diff --check -- src/lib.rs` exit 0。
- 决策: 只认证模块注册、18 个 reader 测试和原有黑盒；不把新语法/内置/性能视为已验收；没有跨角色契约变更。
- 下一步: team-lead 可转 runtime-dev 接入后续内置；另立新功能验收，不复用本次旧黑盒当新特性证明。
- 阻塞: 无；构建中存在 dead-code 警告（尚未接入内置），未动其他 owner 的 `src/csv.rs`、`src/value.rs`、`src/env.rs`。
## [2026-12-03 21:32] T30 固定字节功能候选 01 与既有回归
- 来源: team-lead T30 功能候选准备；所有源码 writer 停写，仅授权工具链构建与验证。
- 完成: 先将 `src/**/*.rs` + Cargo 两文件的路径/长度/SHA 冻结为项目内 28 项源码清单；配置原有 T30 项目内缓存执行 `cargo build --offline --release` exit 0，只复制到未存在的 `Temp/T30/functional-candidate-01/lfz.exe`；构建后清单逐项不变。使用该拷贝实跑旧 `test --json` 182/182、REPL 既有公开脚本37/37、fmt公开脚本27/27，全部 exit 0；最小新check/fmt/REPL/CSV smoke 最终 exit 0。
- 产出: `docs/reports/T30-functional-candidate.md`；候选 1,209,344 B，SHA-256 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`；清单 SHA-256 `D341AD29D7D091C74C974885534576029E9587C3255750C294F8FC43369AC780`；候选目录原始日志与 `smoke-results.json`。smoke 自写 JSON 键误用首次/第二次原件备份后修项目内临时运行器，最终验证真实 `error/message/line/col` 字段。
- 决策: 功能候选仅用于后续黑盒，不是正式发布或性能认证；CLI 无 token dump，报告只列可观察 fmt 保真，不伪造内部 token 逐项比较。无跨角色契约变更。
- 下一步: team-lead 提供固定候选完整路径给新 55 黑盒负责人；后续重编另建 02，保护 01。
- 阻塞: 无本轮阻塞；运行中取消资源定向证明及 55 新黑盒仍待其负责人。

## [2026-12-03 22:55] T30 正式功能候选 02 重建与完整验证
- 来源: 用户任务书（team-lead 调度），源码 writer 全停后重建候选 02 供性能窗口冻结。
- 完成:
  1. 记录 `git status --short -- src tests`（14 行，均为预期 T30 改动）与 28 项源码 manifest（src/**/*.rs + Cargo.toml/lock）。
  2. 独立验证生产代码与候选 01 等价：csv 生产前缀 14,269 B / `BC52CFA5…ABC1BB`；evaluator 删 5637–5638、5840–6129 后 285,884 B / `6C046F9D…F2D3E`（与 01 manifest 一致）。
  3. `cargo test --offline --release -- --test-threads=1` 789/0 exit0；默认并行同为 789/0 exit0，日志分别保存。
  4. `cargo build --offline --release` exit0；复制候选 02（1,209,344 B，SHA `E7C2CD40…CEA8194`）；01 未覆盖。
  5. 候选 02 实跑：`test --json` 229/229（182 旧+47 新）、扩展 CSV 56/56、REPL 37/37、fmt 27/27、10 套应用 202/202、订单示范 15/15，全部 exit0。
  6. 构建/验证后 28 项源码 0 变化；git status 不变；01 SHA 复核对齐；target 与候选同 SHA。
- 产出: `Temp/T30/functional-candidate-02/{lfz.exe,source-manifest.json,source-manifest-after.json,verification-summary.json,*.log,evaluator-reconstructed.rs,app/**,csv-cli-run/**}`；`docs/reports/T30-functional-candidate-02.md`。
- 决策: 候选 02 为该源码状态唯一固定字节；与 01 的二进制 24 B 差异仅在 PE 头/.rdata，`.text` 相同但不得沿用 01 运行证据。追加 ADR。
- 风险披露: toolplan 首跑因缺 `Temp/T18-A-tooling/fixture.exe`（需 SHA 51B83F05…7BEE）exit1，原始 17 行流保留；从父级项目 Temp 只读复制同字节夹具后 7/7 通过并通过恢复后复跑。
- 下一步: 停写，供 perf/AI/verifier 绑定 02；后续源码变更须新建候选 03。
- 阻塞: 无（未做性能计时、独立验收、Linux，均已在报告边界列明）。

## [2026-12-04 18:40] V2 runner expect.stdout + CLI/formatter 旧 `;;` 迁移
- 来源: team-lead `V2-TOOLING-BRIEF.md`（V2-TEST-MIGRATION-PLAN.md §5.6）。
- 完成: ① `lfz test` 非模块 debug file 改走单文件模块图，实测 `d.lfz.(top).x: 1`；`lfz run`/`-e`/stdin 保持原入口。② 实现 `expect.stdout`+`attach`（逐字节 UTF-8、不增 total、`--json` 单行、首差偏移/字节/行列、失败计 failed）。③ 迁移 formatter 1、`tests/cli.rs` 4 dump、`tests/cli_t14.rs` 1、t14/t16b/t21 脚本旧夹具；t16b 两个 run-guard 由“run 拒绝模块”改为 V2“run 成功且副作用生效”。④ REPL `;` Incomplete/Error 测试与 CLI help 最小文案。
- 产出: `docs/reports/V2-tooling.md`；`docs/tooling/runner-contract.md` §3/§16；`src/{test_runner,cli,formatter}.rs`；上述 tests。
- 证据: SHA `fc9544ae…fce8a`；Rust 串行/默认并行各 822/0；`lfz test --json` 229（228 pass/1 error）与基线逐条 0 差异；t14 117/117、t16b 38/38、t21 27/27；diff-check exit 0。日志 `Temp/V2-tooling/`。
- 决策: `expect.stdout` 用子进程 `lfz test --json <case>` 捕获逻辑 stdout（json 模式程序输出→stderr）；不修改 builtins。
- 下一步: test-engineer 重写 `tests/lfz/test_dump.lfz` 并加 3 条 attach；tooling 只复跑核对 248。
- 阻塞: 无工具链阻塞；test_dump 残余不由本角色代改。

## [2026-12-04 19:05] V2 候选 01：824/824 与 `lfz test` 248/248
- 来源: team-lead 轻量任务「V2 冻结前最后一步」。
- 完成: ① 核对 `src/{cli,formatter,test_runner}.rs` 注释无旧 `;;`；仅保留 `cli.rs` 负例 `probe_repl_input(";;")`。② 串行/默认并行 `cargo test --offline --release` 各 824/0 exit0；保存日志（并行首跑 1 次既有 process_control 计时 flake，重跑通过）。③ `cargo build --offline --release` exit0；候选复制到 `Temp/V2/candidate-01/lfz.exe`，1,484,288 B / SHA `fa351b1d…9a1552`；28 项源清单 before/after 逐项 0 变化。④ 候选 `lfz test --json` 248/248 exit0；旧 229 path 全在、missing=0，唯一 verdict 变化 `tests/lfz/test_dump.lfz` ERROR→PASS，新增 19。
- 产出: `docs/reports/V2-candidate.md`；`Temp/V2/tooling/{cargo-test-serial,cargo-test-parallel-2,build}.log`、`source-manifest-{before,after}.json`、`test-json.*`、`old229-compare.txt`。
- 决策: 候选 01 为当前源码固定字节；任何源码再改新建候选。未跑性能/Agent/Linux。
- 下一步: 交 team-lead/test-engineer/verifier；test-engineer 回填 enum 断言与 docs/app/PPT。
- 阻塞: 无。

## [2026-12-04 19:35] V2 candidate-02：Cargo 2.0.0、825/825、248/248
- 来源: team-lead `V2-CANDIDATE-02-BRIEF.md`；前置 runtime `V2-performance-fix.md` 已验收（825/825、248/248）。
- 完成: ① 仅改 `Cargo.toml` version=2.0.0，cargo 同步 `Cargo.lock`；还原首次编辑引入的 CRLF，最终 diff 仅两行版本。② `cargo build --offline --release` exit0，`--version` = `lfz 2.0.0`。③ 新建 `Temp/V2/candidate-02/lfz.exe`（1,488,384 B / SHA `7088db02…fbd39`），candidate-01 未覆盖。④ 串行/默认并行各 825/0 exit0。⑤ 候选 `lfz test --json` 248/248 exit0；旧 229 missing=0，唯一变化 test_dump ERROR→PASS，19 新增全 PASS。⑥ 28 项 manifest build 前后 0 变化。
- 产出: `docs/reports/V2-candidate-02.md`；`Temp/V2/tooling/candidate02-{build-*.log,test-*-final.txt,source-{before,after}.json,test-json.*,test-human.*,old229-compare.txt}`。
- 决策: candidate-02 = 当前工作树（含 runtime 已验收修复）+ Cargo 2.0.0；任何源码再改新建候选 03。未跑 R304/T25/Agent。
- 下一步: perf 在候选02安静窗口跑 R304/T25；test-engineer/verifier 用同 SHA 复核。
- 阻塞: 无。

## [2026-12-06] V2.0.0 发布后补记：candidate-02 报告状态更新
- 来源: team-lead 轻量任务；V2.0.0 已提交/tag/push（HEAD b85e42a，tag v2.0.0 对象 2a74af32…→e9b4519，远端 v2-language-identity 已推送）。
- 完成: 仅在 docs/reports/V2-candidate-02.md 顶部加“发布后补记（2026-12-06）”，并把第 138 行“未提交、未打 tag”改为“快照时未提交；发布后已提交/tag/push（见顶部补记）”。未改 825/248/旧229/候选 SHA 或其它文件。
- 产出: docs/reports/V2-candidate-02.md（+3/−1）；STATUS 增加发布后补记；JOURNAL 本条。
- 验证: git -c core.whitespace=cr-at-eol diff --check -- docs/reports/V2-candidate-02.md exit 0。
- 下一步: 最终发布状态以 docs/reports/delivery-checklist.md 顶部为准。
- 阻塞: 无。

## [2026-12-06 22:45] 本机 Windows 便携 Rust 工具链：825/825 复跑 + 新 exe 功能验证
- 来源: team-lead 子任务「闭合缺口：825 Rust 测试本次环境未复跑」（本机无全局 Rust；只用项目 Temp，禁写项目外）。
- 完成: ① 下载官方 `rustup-init.exe`（12,839,424 B，SHA `38027D51…C7DB`）到 `Temp/rust-toolchain/`。② 以 `RUSTUP_HOME=.rustup`、`CARGO_HOME=.cargo`、`--no-modify-path --profile minimal --default-toolchain stable-x86_64-pc-windows-msvc` 安装；探测到 VS 在 `D:\app\VS`，MSVC link.exe 14.44.35207 可用，故保持 **MSVC**（未退 GNU）；链接探针 `link-ok`。③ 首次 `cargo test` 589/29，全部 `Os code 3 NotFound`（缺 Temp 夹具目录 + 8 项硬编码 `Temp/toolchain/cargo/bin/rustc.exe`）；补 Temp 目录并建 junction `Temp/toolchain/cargo` → `Temp/rust-toolchain/.cargo`。④ `cargo test --release --offline` 默认并行 **825/825**、串行 `-- --test-threads=1` **825/825**，均 exit 0。⑤ `cargo build --release` 得新 exe 1,472,512 B / SHA `57F0163C…20CA6`。⑥ 新 exe 实跑：`--version=lfz 2.0.0`、`test --json` 248/248、debug_scope_story、state_machine、sortviz 自定义、`verify_sortviz.py` 16/16。
- 产出: `Temp/rust-toolchain/evidence.md`；`Temp/rust-toolchain/{cargo-test-parallel-offline.txt,cargo-test-serial-offline.txt,cargo-build-release.txt}`；`Temp/rust-toolchain/evidence/`（原始 stdout/stderr + sortviz-check.json）；`Temp/rust-toolchain/lfz.exe`。
- 证据: 并行/串行均 `825 passed; 0 failed`，分目标 618/68/32/12/12/7/5/9/6/3/7/5/15/26；`test --json` = `{"ok":true,"total":248,"passed":248,"failed":0,"errored":0}`；sortviz custom 1,654 B SHA `88b11430…5531`；`git status --short -- src tests Cargo.toml Cargo.lock` 为空。
- 决策: 新 exe 与候选 02 字节不同（rustc 1.100.1 全新构建），只主张功能等价；junction 为零字节 reparse point、项目内、作为既有测试夹具依赖披露（撤销则 817/825）。ADR 已追加 DECISIONS.md。
- 下一步: verifier 可用 evidence.md 中命令独立复跑；发布级构建应另建候选 03。
- 阻塞: 无（`Temp/target-wsl` 由并发 WSL 会话 22:40:29 创建，本会话未触碰）。

## [2026-12-06 23:00] Linux V2 复跑：789/0 + 248/248 + 三演示（闭合「Linux 未复跑」）
- 来源: team-lead 子任务「闭合缺口：Linux 未复跑」；WSL2 Ubuntu root，cargo/rustc 1.100.1；项目在 /mnt/d 原地构建，target 隔离到 Temp/target-wsl。
- 完成: ① 核 HEAD `aa6c471`；发现 WSL 侧 git status 全仓 M 是 CRLF/autocrlf 假象，用 `diff --exit-code --ignore-cr-at-eol -- src tests Cargo.toml Cargo.lock` 证明源码内容零漂移（exit 0）。② `cargo test --release --offline` 默认并行 **789/0 exit 0**（14:40:29→14:42:32Z）；`-- --test-threads=1` 串行 **789/0 exit 0**（14:44:05→14:45:57Z）；offline 一次成功（无三方依赖）。③ `cargo build --release --offline` exit 0 → Temp/target-wsl/release/lfz 1,296,752 B SHA `ff6caee6534471ab586cc4aff460bc1eb004f1e1c883ebfc38166e1ff8dc230a`。④ 功能：`--version=lfz 2.0.0`、`test --json` 248/248（ok=true）、debug_scope_story（标签 `文件名.(作用域).变量名`，早退不打印）、state_machine、sortviz `--small 4 --big 30 --seed 7 --no-frames`（5 算法校验通过、150 次自测 0 失败）全 exit 0。⑤ 与 Windows 候选 02 golden 逐例对比 missing/extra/mismatch 全 0（COMMON=248），3 个 golden stdout LF 归一化后逐字节同。⑥ exec/httpRequest：未授权「能力未启用」、已授权「当前平台不支持…」，exit 2（预期）。
- 产出: `Temp/linux-v2-evidence.md`（15,583 B，T29 报告格式）；`Temp/linux-wsl/`（env、两遍 cargo-test 日志与分目标、build、functional、probes、windows-compare、git-src-check、6 个可复现脚本）；`Temp/target-wsl/release/lfz` 保留。
- 证据: 789 = lib 591 + main 68 + cli 32 + t12 12 + t14 12 + t16b 7 + t16c 5 + t17 9 + t18a 0 + t18b 0 + t20 7 + t21 5 + test_runner 15 + unit 26；Windows 825 − Linux 789 = 36 = 27 个 cfg(windows) 库内单测 + cli_t18a 6 + cli_t18b 3。T29：Linux 693→789（+96）、Windows 726→825（+99）、黑盒 182→248、门禁 33→36。
- 决策: 只在 Temp 写证据，不把 Linux 结论写进 `docs/reports/linux-compatibility.md`（非本角色写权，交 team-lead/docs-writer 决定）；Linux 产物不进 dist、不动 Windows 候选与 dist/lfz.exe、不 commit/push/tag。
- 下一步: verifier 可按 evidence.md §10 独立复跑；引用时区分 Windows 825/248 与 Linux 789/248 口径。
- 阻塞: 无。未跑 Linux 性能（R304/T25/CSV）、未跑 T30 扩展 56 例与 docs/AI 示例，已在证据 §11 披露。

## [2026-12-07 19:10] capture-child 修复评审缺陷 1：`expect.stdout` 只比 `print` + 新增 `expect.stderr` / `expect.msg_contains`
- 来源: team-lead 子任务「修复评审缺陷 1（并顺带支持缺陷 2/3 的 runner 侧能力）」；依赖 runtime-dev 三态 sink ADR（2026-12-07 18:05）。跨角色影响 test-engineer（3 条 attach golden）与 verifier（计数）。
- 完成:
  - ① 先写 RED：`tests/test_runner.rs` 新增 7 条集成（方向 A `eprint` 误通过、方向 B `print`+`eprint` 误失败、`expect.stderr` 命中/不命中、`expect.msg_contains` 命中/未命中、msg_contains 缺 error → 清单非法），实现前实跑 `--test test_runner` = 17 passed / **5 failed**，保存 `Temp/tooling-capture-fix/cargo-test-red.log`（用 git stash 临时还原源码复跑，随后恢复并校验 SHA 一致）。
  - ② 子进程侧：`test --json` + `LFZ_TEST_CAPTURE_CHILD=1` → `set_stdout_capture(true)`；单用例后 `take_captured_stdout()`，自写 hex 编码为内部字段 `stdout_hex`。真 stderr / `;` 日志 / check 警告 / 错误渲染仍走子进程 stderr。正常 `--json` 不含该字段。
  - ③ 父 runner：`expect.stdout` 与 `stdout_hex` 解码字节比较；新增 `expect.stderr`（子进程真 stderr 逐字节，空串=0 字节）与 `expect.msg_contains`（`message` 子串，仅与 `expect.error` 同条，否则 exit 2）；`first_diff`/`stdout_diff`/报告对 stderr 复用；失败计 `failed`，JSON 给 `stdout_diff`/`stderr_diff`。
  - ④ 最小迁移 tooling-owned Rust 用例：`tests/cli.rs` 3 条 `expect.stdout`→`expect.stderr`（同 golden、同偏移 15、同计数断言，仅标签/字段名变化）；helpers 改名 `stderr_fixture`。**未改** `tests/cases.json`/`tests/**/*.lfz`。
  - ⑤ 契约 v1.4：`docs/tooling/runner-contract.md` §3 schema、§9.2 内部字段、§16 全文重写（语义/机制/失败输出/回归）。
- 产出/证据: `Temp/tooling-capture-fix/{cargo-test-red.log,cargo-test-green-parallel.log,cargo-test-green-serial.log,lfz-test-json.out,lfz-test-json-line.json}`；源码 `src/{test_runner,cli}.rs`、`tests/{test_runner,cli}.rs`、契约文档、DECISIONS ADR。
- 证据: GREEN 并行/串行各 **841/841** exit 0（分目标 lib 621 / main 74 / cli 32 / t12 12 / t14 12 / t16b 7 / t16c 5 / t17 9 / t18a 6 / t18b 3 / t20 7 / t21 5 / test_runner 22 / unit 26）；release exe `Temp/rust-toolchain/target/release/lfz.exe` 1,485,824 B SHA `27236A1AC71CF4F728CDA1FF28FBD73F22D536344458D60E63449C813BDF3719`；`lfz test --json` = **245/248**（FAIL：`test_dump`/`test_switch`/`test_enum_import`，均为 `;` 日志 golden，应迁 `expect.stderr`）；`git -c core.whitespace=cr-at-eol diff --check` exit 0。
- 决策: 官方黑盒 3 条 FAIL 是**预期语义变化**，不代 test-engineer 修改清单；正常 `lfz test --json` 行为不变；`stdout_hex` 仅内部协议字段。
- 下一步: test-engineer 把 3 条 attach golden 改 `expect.stderr` → 应恢复 248/248；verifier 独立复跑 841 + 245/248。
- 阻塞: 无。未提交/未 push；不改 builtins.rs、tests/cases.json、tests/**/*.lfz。

## [2026-12-07 21:20] 候选 03 构建 + 完整发布电池（v2.0.1 重建候选）
- 来源: team-lead 子任务「用户已批准发布 v2.0.1：重建发布候选（runner 通道修复 + 全部黑盒增强后源码，HEAD `002dc2c`）」；发布/切 dist/打 tag 归 release-manager。
- 完成:
  - 核工作树：`git status --short` 仅 `.mineru-service.lock*`/`blobs/`；HEAD `002dc2c1f6…`；`git -c core.whitespace=cr-at-eol diff --check` exit 0。
  - 便携工具链 rustc/cargo 1.100.1（MSVC，`Temp/rust-toolchain`）：`cargo test --release --offline` **841/841**、`-- --test-threads=1` **841/841**（lib 621/main 74/cli 32/t12 12/t14 12/t16b 7/t16c 5/t17 9/t18a 6/t18b 3/t20 7/t21 5/test_runner 22/unit 26）。
  - `cargo clean -p lfz --release` 后 `cargo build --release --locked --offline`（26.44s）→ 候选 03 `Temp/V2/candidate-03/lfz.exe`，**1,485,824 B**，SHA **`F240F434…8D16`**，`--version=lfz 2.0.0`；未改 `Cargo.toml` 版本。
  - 电池（全部候选 03）：`test --json` ×2 **248/248**（25,269 B/SHA `98884AC4…33ABF`，两轮同且与 `tests/evidence/2026-12-07-runner-fix/run-01.json` 字节同）；T30 CSV **56/56**（SHA_UNCHANGED）；sortviz **16/16**；订单 **15/15**；4 演示 exit 0（tic_tac_toe 输入 1/4/2/5/3 → `X 获胜！`；sortviz 1654 B ≡ `app/golden/v2/custom.stdout`）。
  - 构建后 `git status --short -- src tests Cargo.toml Cargo.lock` 空。
- 产出: `Temp/V2/candidate-03/{lfz.exe,evidence.md,cargo-test-{parallel,serial}.log,cargo-build-release.log,lfz-test-run-0{1,2}.json,csv56/,sortviz-check.json,t30-orders/,demo-*.out}`；DECISIONS ADR `[2026-12-07 21:20]`；本 STATUS。
- 决策: ① 候选 03 冻结，落盘后不再改源码；② 版本号是否升 2.0.1 归 release-manager（若升需重建候选 04，因版本串进二进制）；③ 记录两条复现坑：`lfz test` 须在仓库根目录跑；PS 5.1 `>` 写 UTF-16LE 会造出假字节，必须用 `cmd /c`/字节级写。
- 下一步: release-manager 定版本 → 切 dist / tag / 提交；verifier 用 `cmd /c` 口径独立复跑。
- 阻塞: 无。未触碰 `dist/`、全局 PATH、`Cargo.toml` 版本、tag；未提交/未 push；未删 Temp 旧物。

## [2026-12-07 22:15] 候选 04：Cargo 版本升 2.0.1 + 完整电池重跑（v2.0.1 发布物）
- 来源: team-lead 子任务「轻量启动（接上一轮候选 03 会话）。决定发布 v2.0.1：升 Cargo.toml version 到 2.0.1，重建候选 04 并重跑完整电池」；发布/切 dist/打 tag 归 release-manager。
- 完成:
  - 版本：`Cargo.toml:3` 2.0.0→2.0.1（仅此行），`Cargo.lock` 由 cargo 自动刷同一行；`git diff --stat` = 2 files changed, 2 insertions(+), 2 deletions(-)。
  - 构建（rustc/cargo 1.100.1 MSVC，`Temp/rust-toolchain`）：`cargo build --release --offline`（刷 lock）→ `cargo clean -p lfz --release` → `cargo build --release --locked --offline`（29.42s，exit 0）→ 候选 04 `Temp/V2/candidate-04/lfz.exe`，**1,485,824 B**，SHA **`E53AB450…49D2`**，`--version=lfz 2.0.1`。
  - 电池：cargo test 并行 **841/841**、串行 **841/841**；`lfz test --json` ×2 **248/248**（25,269 B/`98884AC4…33ABF`，两轮同且等于 golden run-01.json）；T30 CSV **56/56**（SHA_UNCHANGED）；sortviz **16/16**；订单 **15/15**；4 演示 exit 0、stderr 0 B（tic_tac_toe 1/4/2/5/3→`X 获胜！`；sortviz 1654 B ≡ `app/golden/v2/custom.stdout`）。
  - 不变性：`git status --short -- src tests` 空；`Cargo.toml`/`Cargo.lock` 仅 version 行。
- 产出: `Temp/V2/candidate-04/{lfz.exe,evidence.md,adr.md,cargo-build-release.log,cargo-test-{parallel,serial}.log,lfz-test-run-0{1,2}.json,csv56/,sortviz-check.json,t30-orders/,demo-*.out}`；DECISIONS ADR `[2026-12-07 22:15]`；STATUS 覆盖更新。
- 决策: ① 候选 04 = v2.0.1 发布物，候选 03 转历史；② 披露「clean 构建 SHA 不可复现」——三次构建三 SHA，两枚 clean 产物仅差 20 字节/5 段（PE 头 + 调试 GUID），`.text` 相同；验收只认冻结文件 SHA，不得重建后比 SHA；③ `--locked` 前必须先非 locked 构建刷新 lock。
- 下一步: release-manager 切 `dist/lfz.exe` ← 候选 04、打 `v2.0.1` tag、连同 `Cargo.toml`/`Cargo.lock` 版本行提交；verifier 用 `cmd /c` + `--expected-sha E53AB450…49D2` 独立复跑。
- 阻塞: 无。未触碰 `dist/`、全局 PATH、tag；未提交、未 push。
