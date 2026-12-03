# T30-05D CSV 内置接线：运行时记录

## 范围与接线

仅修改 `src/evaluator.rs`、`src/builtins.rs`（含内嵌单测），新增本报告；未修改已审的 reader/value/env、AST/parser/error/modules/lib、旧 LFZ 用例与权威 spec。两个内置由正常未绑定标识符调用或管道脱糖进入，绑定优先；裸名不产生一等内置值。名字全集从 77 扩至 79，旧普通表 65 / HOF 表 8 未变，特殊名字增加 2；原有全集排序/去重/表一致性测试只调整必然的长度和加入两新名，没有删减旧名字。无上下文 `call`/`call_with` 均先拒绝 evaluator context。

参数严格先验：实参左到右求值后，arity、实例/path 类型、配置必需四键、raw 字段多余键按 UTF-8 排序、四值 string、NUL、native 终止、metadata/open/handle metadata；配置字段在借用作用域内复制为 owned 后才读取文件。读取共享 `CsvReader<File>`，标题与字段校验共用 evaluator helper；reader 内的 UTF-8/格式优先权保留。两个入口均聚合业务结果于局部 `outcome`，统一 `finish()` 再返回；CSV 数据错误使用原 `CsvData` 模板和调用 span、文件错误隐藏宿主路径细节。`csvRead` 全量物化，每行调用 `Value::try_object_with_poll`；`csvGroupSum` 按首出现序 `Vec` + `HashMap<String,usize>` 单遍聚合、checked_add 逐项检查，结果同可中断构造入口，JSON 复用 `jsonStringify`。`attempt` 的 CsvSum 白名单已由 05C2 实现，此次保持不变。仅 native cancel/deadline 检查，不动 AST steps。

## 真实 RED / GREEN

环境设置复用 `docs/reports/T30-record-runtime.md` 中 `$root/$bin` 和 `CARGO_HOME/RUSTUP_HOME/RUSTUP_TOOLCHAIN/CARGO_TARGET_DIR/TEMP/TMP/RUSTC/PATH` 代码块，所有日志在本项目 `Temp/T30/`，无外部缓存写入。测试与构建调用形式：

```powershell
& (Join-Path $bin 'cargo.exe') test --offline --release --lib t30_csv_builtin_tests -- --test-threads=1 *> Temp/T30/csv-builtins-red-02.txt
# exit101，真正运行失败：NameError csvRead (line 1,col 10)，未注册内置
& (Join-Path $bin 'cargo.exe') test --offline --release --lib t30_csv_builtin_tests -- --test-threads=1 *> Temp/T30/csv-builtins-green-01.txt
# exit0，初始端到端 1/1 passed
& (Join-Path $bin 'cargo.exe') test --offline --release --lib t30_csv_builtin_tests -- --test-threads=1 *> Temp/T30/csv-builtins-target-04.txt
# exit0，8/8 passed，0 failed
& (Join-Path $bin 'cargo.exe') test --offline --release -- --test-threads=1 *> Temp/T30/csv-builtins-full-serial-01.txt
# exit0；完整无 skip/无 ignored/无 filtered：lib 601、main 58、集成各目标共124；
# 合计 783/783 passed、0 failed；doc-tests 0/0
```

首次 `csv-builtins-red-01.txt` exit101 是测试 fixture 用 `#42` 直接交给 raw lexer 导致 HashPosition，**不是有效产品 RED**；改为正确 raw lexer 输入后重跑 `red-02` 才是有效 RED。扩展测试第一轮 `target-02` exit101、4/6 passed：两条测试数据编码失误（LFZ 不支持 `\0` 转义；JSON 中 LFZ 字符串换行期望需双反斜杠），修正测试为真实 NUL 字符与 `\\n` 后 `target-03` exit0、6/6 passed；增加管道/步骤/8193 组后 `target-04` exit0、8/8 passed。没有把这两条测试失误计为产品缺陷或声称每个新断言各有单独 RED。

覆盖：示范数据 csvRead + 记录解构 + 显式 `int` 与 group 的确定性 JSON；空/BOM reader 既有测试、空 CSV/仅标题、引号跨行、空组键和零和、8193 组、未匹配非法金额不转换；配置缺/多 raw 键/非字符串/模板/遮蔽/NUL/参数数目/裸名/左到右实参副作用；重复空标题、列数、UTF-8 与引号 EOF 的精确数据位置及 LFZ 调用 span；金额 Unicode trim、两端 i64、非法 Unicode 数字/下划线、转换越界与中间溢出，attempt 可捕获 CsvSum；同宿主 Windows `share_mode(0)`：持有句柄排他重开失败负控、释放后成功正控、两内置成功及错误后排他重开成功。native-only 直接调用在 `max_steps=0` 时成功且预算不变，cancel 优先返回 ExecutionLimitError 且不在 attempt 白名单。共享 reader 内部释放、可中断构造键复制/阈值及 RecordDecl 提交见证由已有对应测试持续覆盖，不伪称本轮通过该阶段的特定注入时序。

## 限制与移交

未建立 CSV 内置**运行中**精确注入取消（已打开文件后/标题循环内部/长金额字段内部/8193 组结果对象构造内部）的定向同步见证；已有 reader/value 层内部 poll 实测不等价于两个内置整个调用的端到端注入。Windows 重开证明成功和业务失败后的句柄释放，不单独证明运行中取消后的释放。T30 文件读取按文件大小占空间，不能宣称流式常量内存。同步 OS 调用和单次标准库操作不承诺硬实时。未测性能/未发布；交独立审阅与 tooling/公开黑盒。若独立验收要求上述定向注入，应在后续受权切片补充，不把未证区域写成已覆盖。

## 2026-12-03 22:25 05D 资源补证：运行中终止 / 构造内终止 / 同宿主释放

> 上文「限制与移交」是补证前时点；以下新增确定性证据只补原 05D 必测项，不改生产逻辑，也不把未列区域写成已覆盖。

### 范围与生产不变

仅修改 `src/evaluator.rs` 的 `#[cfg(test)] mod t30_csv_builtin_tests`（新增 6 条测试与局部 helper），并在已审 `src/csv.rs` 的 `#[cfg(test)] pub(crate) mod tests` 内最小扩展分配见证（新增 1-based `trigger_at`、`CancelAndDeadline`、`CancelAndPause`）。未改任何生产逻辑、旧测试断言或前端/reader/value/env/AST/parser/error/modules/lib/spec/需求/看板。`src/csv.rs` 生产前缀（`#[cfg(test)]` 之前）UTF-8 SHA256 仍为 `BC52CFA51CEF77DC740EAC04173CA745DC4A89FFDC566226B9E9D68C3DABC1BB`；固定功能候选01 `Temp/T30/functional-candidate-01/lfz.exe` 保持 `F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`，未重建/未改动。

### 确定性注入机制（无睡眠/概率）

`WitnessGuard` 仍是线程本地 owned + RAII：只在武装线程的分配上命中，`Drop` 清理 TLS 并递减 257 字节尺寸预筛选计数；无第二个 allocator、无进程全局裸指针。新增 `trigger_at` 使见证只在第 N 个指定字节数分配时触发，`usize::MAX` 为纯计数不触发。`CancelAndPause` 在命中分配处置 cancel、置 `entered`、并自旋到观察线程置 `release`，宿主探测发生在真实调用仍持文件的窗口内；`CancelAndDeadline` 在命中处同时置 cancel 并自旋到 deadline 到期，用于优先级见证。全程不靠线程睡眠或概率，deadline 等待由实际中途分配事件触发。

### 端到端场景与实测数字

全部经真实 `lex → parse → eval_module_traced_on_thread_with_args_and_limits`、真实文件、真实 `CsvReader<File>`，在 evaluator 大栈线程武装见证。CSV 为 10000 个 257 字节 ASCII 组键（每行 `,1,yes`）。计数模型经校准断言 `total == 4*10000 = 40000`：reader 每行 1 次 257 分配 + 聚合两次 `key.clone()` = 每行 3 次，最终构造每键 `String::with_capacity(257)` 1 次；故构造前前缀 `pre = 30000`。

| 测试 | 注入点 | reason / span | 实测 |
|---|---|---|---|
| `csv_group_sum_cancel_inside_final_index_construction_stops_at_internal_poll` | 第 `pre+1` 个 257 分配 = 第一个最终对象索引键复制 | Cancelled / (2,19) | prefix=30000，copies=30032，total=40000；构造内仅 32 次键复制后由构造器 8192 字节累计轮询中止，`copies < total` 拒绝跳过内部检查 |
| `csv_group_sum_cancel_at_last_aggregation_copy_never_enters_construction`（前段负控） | 第 `pre` 个 257 分配 = 最后一行第 2 次聚合 clone | Cancelled / (2,19) | copies=30000，构造键复制=0，证明 `pre` 确为构造前最后事件 |
| `csv_read_cancel_mid_record_decode_after_open_terminates_before_publish` | 第 1 个 257 分配 = `open` 成功后首行组字段解码 | Cancelled / (1,19) | copies=1；未返回任何记录 |
| `csv_group_sum_deadline_inside_final_index_construction` | 同构造首键 | Deadline / (2,19) | prefix=30000，copies=30032 |
| `csv_group_sum_cancel_precedes_deadline_at_the_same_construction_event` | 同一构造首键同时置 cancel 与到期 | Cancelled / (2,19) | copies=30032；未报 Deadline |
| `csv_group_sum_cancel_holds_and_releases_real_host_file_during_same_call`（Windows） | 构造首键暂停 | Cancelled / (2,19) | 调用持文件期间 `share_mode(0)` 重开 `Some(false)`；join 后同宿主重开成功 |

- `attempt` 边界：触发用例的 LFZ 程序为 `let r=attempt(()=>csv…(…))` 后接 `assert(false)`；ExecutionLimit 不可恢复，整体运行结果必须是 `Err(ExecutionLimitError)`；若被 attempt 吞掉则程序会继续到 `assert(false)` 并给出不同错误。故该断言同时证明“不吞、不发布部分结果”。
- 错误位置：调用 span 取 LFZ Call 节点（`csvGroupSum`/`csvRead` 标识符起点，分别为 (2,19)/(1,19)），与内置创建错误所用 `span` 一致。
- Windows 同宿主：既有成功/业务错误后释放正控 `csv_builtin_releases_handle_after_success_and_failure_in_same_host` 原样保留；新增用例还包含外部活句柄 `share_mode(0)` 失败负控与 drop 后成功正控。未用删除文件、CLI 退出或 DropSpy 推断释放。
- `csvRead` 的定向注入点在 reader 解码（`open` 已成功、实际处理中）；“最终对象索引构造内部终止”由 `csvGroupSum` 的组结果对象覆盖。`csvRead` 每行的 `try_object_with_poll` 仍由既有实现与完整套件覆盖，本切片未单独在其构造内部注入。

### 轮询实现审计（如实）

- reader（`src/csv.rs`）：`next_record` 入口 poll；`decode_charge` 按累计 8192 字节与 8192 字段轮询；`decode` 每 8192 字段轮询；原始字节读取按 8192 计费。
- `csv_header`：逐标题字段 `csv_charge`（累计 8192 字节）后 `line_native_poll`；`csv_width`：逐记录字段 `csv_charge`（累计）后 poll。
- `csv_group_sum` 标题索引搜索：三键扫描共用 `charged` 累计器并按 8192 字节 poll（无单独收尾 poll，但紧接着的 `next_record` 入口 poll 覆盖）；聚合行：`csv_charge(key.len())` 后每匹配行 `line_native_poll`。
- 最终对象构造 `try_object_with_poll`：入口 poll；每键按 8192 字节 UTF-8 合法边界分块 poll；键内剩余字节回卷 poll；每 8192 个已索引字段 poll；结束 poll。257 字节键在累计 32 键后命中 8192 字节阈值（实测 32），而非 8192 索引阈值；测试按此真实时序断言，不把 reader 内部 poll 当作这些循环已覆盖。
- 非硬实时边界（按契约）：`csv_decimal_i64` 的 `trim` + `is_ascii_digit` 全量扫描 + `parse::<i64>` 是单次标准库操作；`try_object_with_poll` 的 `HashMap::with_capacity` 是单次表分配；`head.text.clone()`/`Value::string`/`HashMap` 哈希与增长亦为单次操作。它们受 16 MiB 记录上限约束，但不承诺硬时限。`csvRead` 每行的标题键/值克隆发生在 `try_object_with_poll` 之前，单次分配同样按此边界记录。

### 命令与结果（新日志，不覆盖01/旧证据）

```powershell
# 环境同 T30-record-runtime.md 的 $bin / CARGO_HOME / RUSTUP_HOME /
# RUSTUP_TOOLCHAIN / CARGO_TARGET_DIR / TEMP / TMP / RUSTC / PATH
& (Join-Path $bin 'cargo.exe') test --offline --release --lib t30_csv_builtin_tests -- --test-threads=1 *> Temp/T30/csv-builtins-resource-target-01.txt
# exit0，14/14 passed（8 旧 + 6 新），0 failed
& ... -- --test-threads=1 --nocapture *> Temp/T30/csv-builtins-resource-target-02-nocapture.txt
# exit0，14/14；实测 [05D-construct] prefix=30000 copies=30032 total=40000
& ... test --offline --release -- --test-threads=1 *> Temp/T30/csv-builtins-resource-full-serial-01.txt
# exit0：lib 607 + main 58 + 集成 124 = 789/789，0 failed/ignored/filtered；doc 0
& ... test --offline --release *> Temp/T30/csv-builtins-resource-full-parallel-01.txt
# exit0：同 789/789（默认并行，无测试污染）
```

计数：783 基线 + 6 新增 = 789；与 05D 报告 783 一致，未预记。

### 未覆盖/限制

- 新增证据是当前实现已正确时的直接 GREEN 补覆盖；未伪造 RED、未改生产。计数校准 `total==4*groups` 首次即通过，无新增 fixture 失败原件；此前 05D 的 `red-01`/`target-02` 原件仍保留、未覆盖。
- Windows 专属释放探测在真实宿主实测；非 Windows 未测（与既有平台声明一致）。
- deadline/优先级在最终构造首键实测；reader 内部 deadline 已由 05B `decode` 测试与 reader poll 覆盖，不重复。
- 未测性能、未构建候选、未改工作区外文件；T30 仍按文件大小占空间，不是流式常量内存。交 team-lead 安排 05D 独立审阅。
