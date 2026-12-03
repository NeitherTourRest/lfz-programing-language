# T30-05D 两个 CSV 内置与运行中资源证据 · 独立审阅

> 审阅者：verifier（只验证、不修复）。日期：2026-12-03。
> 依据：`docs/spec/T30-contract.md` §3–7、`.opencode/team/agents/team-lead/T30-05D-BRIEF.md`、`T30-05D-RESOURCE-BRIEF.md`、`docs/reports/T30-csv-builtins.md`（含 22:25 资源补证节）。
> 范围：本切片只审 `csvRead`/`csvGroupSum` 功能、错误/预算/资源边界与新增测试有效性；**不重开 C1/C2、不重审 reader 全量实现**。C1/C2 记录语法已独立双 GO，不在本报告内。
> 独立性：本报告所有结论来自我本人复跑的命令与回读的真实日志，不采信作者自述。未改 `src/`、`tests/`、`docs/spec/`、需求、看板；未提交、未委派。

---

## 0. 两闸门结论

| 闸门 | 结论 | 判据摘要 |
|---|---|---|
| **规范符合性**（对照契约 §3–7） | **GO** | 预检顺序、共享 reader、string 物化、先筛后解析、单遍聚合、i64 两端/中间溢出、空组/零和、`try_object_with_poll` 内部 poll、attempt 白名单、13 错误类/span/source 均符合；无产品缺陷。 |
| **代码质量** | **GO**（含 1 条低危非阻塞观察 O-1） | 生产改动可字节级锚定、资源见证为已审 TLS owned+RAII 复用、无新增裸指针/第二 allocator；新增测试非零且有判别力（变异验证失败）。O-1 仅为测试强度可加强项，非产品缺陷。 |

**最终范围结论：本切片（两内置 + 资源补证）可接受为“已独立验证”，但仍非正式发布/非性能冻结。** 正式发布前必须由 tooling **重建候选**并在当前源码上重跑完整套件（本报告未重跑 789 全套，见 §6）。

---

## 1. 审阅方法与环境

- 工具链：`D:\...\Temp\toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin`（与 `T30-record-runtime.md` 环境块一致，`cargo/rustc` 实际存在）。
- 环境变量：`CARGO_HOME/RUSTUP_HOME/RUSTUP_TOOLCHAIN/CARGO_TARGET_DIR/TEMP/TMP/RUSTC/PATH` 按报告约定设置；日志写项目内 `Temp/T30/`。
- 我本人实际执行：定向 14 条复跑、`--nocapture` 复跑、Temp 变异构建与反例复跑；回读 783/789 原始日志与资源日志。未重跑 789 全套（按任务书授权）。
- 我新增的验证工件（仅项目内 Temp，未入交付目录）：
  - `Temp/T30/csv-builtins-verifier-target-01.txt`
  - `Temp/T30/csv-builtins-verifier-target-nocapture.txt`
  - `Temp/T30/csv-builtins-verifier-mutant-nopoll.txt`
  - `Temp/T30/csv-builtins-verifier-mutant-lastagg.txt`

---

## 2. 规范符合性逐项（契约 §3–7）

> 结论标记：PASS / FAIL。证据 = 源码位置 + 实跑/日志。

### 2.1 名称、遮蔽、管道、非一等

| 项 | 结论 | 证据 |
|---|---|---|
| `BUILTIN_NAMES` 字母序 79；普通表 65 / HOF 8 / 特殊 6 | PASS | `src/builtins.rs:109-117`（79 名，`csvGroupSum`/`csvRead` 按字母序）；`:123` `TABLE[65]`；`:2288-2289` 断言 `TABLE+HOF==73`；`:2281-2282` 两特殊名加入；测试 `builtin_names_are_sorted_unique_and_complete` 在 789 套件通过 |
| 绑定优先、不回落内置；裸名非一等 | PASS | `src/evaluator.rs:1696-1702`（先 `lookup`）；`:1714` 仅在未绑定时进入内置；测试 `csv_config_preflight...` 断言 `csvRead`/`csvGroupSum` 裸名 → NameError、`let csvRead=1; csvRead(...)` → TypeError 不可调用；实跑 14/14 通过 |
| 管道脱糖可用 | PASS | `src/evaluator.rs:1692` `is_pipe_desugared` 路径；测试 `csv_pipeline_shadowing...` 用 `"{path}" |> csvRead()`、`|> csvGroupSum(...)` 实跑通过 |
| 无 context 的 `call`/`call_with` 在 arity 前拒绝 evaluator context | PASS | `src/builtins.rs:282-284`（第一检查即拒绝 forEachLine/csvRead/csvGroupSum）、`:299-303`（`call_with` 非 HOF 回落 `call`）；测试空参调用两入口断言 span=`(8,3)` 且含 “evaluator context” |

### 2.2 参数预检顺序与配置

| 项 | 结论 | 证据 |
|---|---|---|
| csvRead：arity→path Str→NUL→native→open | PASS | `src/evaluator.rs:1932-1937` |
| csvGroupSum：arity→config Struct→path Str→必需键→多余 raw 键→四值 Str→NUL→native→open | PASS | `src/evaluator.rs:1957-1982`；必需键顺序 `whereField,equals,groupField,sumField`（`:1962-1965`）；多余键按 UTF-8 字节序 `min_by(as_bytes)` 取首个（`:1966-1969`）；四值 Str 顺序检查（`:1970-1975`）；选中先于文件 IO（测试 `csvGroupSum({},"missing.csv")` → 缺字段，先于 IO） |
| 模板拒绝（StructDef 非实例） | PASS | `:1958` `let Value::Struct(config)=... else BadOperands struct instance`；测试 `struct C{...}; csvGroupSum(C,"bad")` → TypeError struct instance |
| 方法字段不被 A5 数据面过滤 | PASS | 多余键检查用 `object.raw_fields()`（含函数/方法字段，`:1966`）；缺键/取值用 `object.get`（含方法字段）。注：无“函数值多余键”显式用例，见 O-2（低） |
| 空文件不跳参数预检 | PASS | 预检全部在 `CsvReader::open` 之前；测试用空 fixture 断言配置错误先于 MissingHeader |
| 配置 owned 复制后释放借用再 IO | PASS | `:1960-1978` 局部 `config` 块内完成借用与 4 值 `to_string()`，块结束后 `:1979` 才做 NUL、`:1982` 才 open |
| 配置重复键沿原末次覆盖、不新增重复检查 | PASS | 仅读最终对象 `object.get`/`raw_fields`，无重复字面量检查 |

### 2.3 共享 reader、标题/宽度/错误位置

| 项 | 结论 | 证据 |
|---|---|---|
| 两入口共享 `CsvReader<File>` 与 `csv_header`/`csv_width`/位置格式化 | PASS | `csv_read`/`csv_group_sum` 均 `CsvReader::open`（`:1937`/`:1982`）并调用 `self.csv_header`、`self.csv_width` |
| 标题空/重复按字段序、位置为第二同名字段/空字段 start | PASS | `csv_header` `:1913-1918`（先空后重复，`field.start`）；测试断言 `标题重复`/`标题不能为空` 记录1/列3/字段2/偏移2 |
| 列数不符在记录 start（field=1） | PASS | `csv_width` `:1922-1925`；测试 `期待 3，得到 1` 位置 记录2/行2/列1/字段1/偏移6 |
| UTF-8/格式/引号错误精确位置 | PASS | `csv_error`→`csv_data_error`（`:1879-1896`）保留 reader `at`；测试 6 类数据错误逐条断言位置（重复/空标题、列数、AfterQuote、InvalidUtf8、UnclosedQuote） |
| 脚本 span/source 恒为 LFZ 调用点，CSV 位置只进 message | PASS | `csv_data_error(...,span)`（`:5623-5626`）用调用 span；测试断言脚本 span `(1,1)`；资源测试断言调用 span `(1,19)/(2,19)`；CSV 文件从不作为脚本 source |
| 首错不被后错/cleanup cancel 覆盖 | PASS | outcome 闭包立即返回首错，`reader.finish()` 仅 drop（`:1952`/`:2018`）；reader 层 `first_format_error_survives_later_cancel_and_cleanup` 在套件通过 |

### 2.4 csvRead 全 string 物化

| 项 | 结论 | 证据 |
|---|---|---|
| 每条记录一个全新匿名 struct，字段插入序=标题序，值全 `string` | PASS | `:1943-1945` `(head.text.clone(), Value::string(field.text))` |
| 数组按输入记录序、标题后 EOF→`[]` | PASS | `:1940-1950`；测试空/仅标题 → `[]` |
| 每行走 `try_object_with_poll`，不逐字段线性查找 | PASS | `:1945`；value 用 HashMap 索引（见 §3.1） |
| 输出数组前 native poll | PASS | `:1949` 在 `Value::array(rows)` 前 |
| 全量物化、不宣称流式 | PASS | 代码 `Vec<Value> rows` 全存；报告 §限制已声明空间随文件增长 |

### 2.5 csvGroupSum 先筛后解析、单遍、边界

| 项 | 结论 | 证据 |
|---|---|---|
| 选择器只定位一次；按 whereField/groupField/sumField 顺序 | PASS | `:1985-1994` 单次扫描三次，`[&config.where_field,&config.group_field,&config.sum_field]` |
| 逐条先解析/解码/校验列数，再 where 精确比较，才转金额 | PASS | `next_record`（全解码/格式/UTF8）→ `csv_width`（`:1998`）→ `!=config.equals` 跳过（`:1999`）→ 仅匹配行 `csv_decimal_i64`（`:2002`） |
| where 精确比较（无 trim/折叠/归一化） | PASS | `:1999` 直接 `String` 比较 |
| i64 两端与非法/转换越界→CsvData Integer | PASS | `csv_decimal_i64`（`:5627-5632`）trim→一次 `+/-`→ASCII 十进制→`parse::<i64>`；测试 `-9223372036854775808`/`9223372036854775807` 合法，`...8088`/`1_0`/`١`/空 非法→ValueError |
| 中间累计溢出→CsvSum OverflowError（不饱和/wrap/float） | PASS | `checked_add`（`:2008-2010`），位置=sum 字段 start；测试 max+1 触发 OverflowError |
| 空组键合法、零和组保留 | PASS | 空键 `""` 参与键；`{x:0}` 测试（`+0007`/`-7`）通过 |
| 输入序首次插入序（Vec+HashMap），无历史 rows | PASS | `:1995-2007` `by_key`+`totals`，不保留 record/struct 数组 |
| 无匹配/仅标题→`{}` | PASS | 测试空/仅标题断言 `jsonStringify=={}` |
| 结果走 `try_object_with_poll`，JSON 复用旧 codec | PASS | `:2013-2014`；测试 `jsonStringify` UTF-8 键序（含 `""<"a"<"b\nx"`）通过 |

### 2.6 预算控制与 attempt

| 项 | 结论 | 证据 |
|---|---|---|
| native 只共享 cancel/deadline，不扣 AST 步，cancel 优先 | PASS | `line_native_poll`（`:1873-1878`）先 cancel 后 deadline；测试 `csv_native_poll...` 在 `max_steps=0` 下两内置成功且 budget 不变；资源优先级测试 reason=Cancelled |
| 自有长循环（标题/字段/分组/对象构造）各自轮询，不借用 reader 内部 poll | PASS | `csv_charge`（`:1899-1906`）字节/字段计费；`csv_header`/`csv_width` 逐字段 charge+末 poll；构造走 `try_object_with_poll` |
| attempt 仅并列 CsvSum 可恢复；Capacity/ExecutionLimit 不吞 | PASS | `attempt_recoverable`（`:2152-2157`）`Overflow{IntegerOutOfRange|CsvSum{..}}`，无 `Capacity`；ExecutionLimit 不在白名单；测试 `attempt(()=>csvGroupSum(...))` 溢出捕获为 OverflowError；资源构造测试 `attempt(...)` 后接 `assert(false)` 整体仍返回 Err ExecutionLimit，证明不吞且不发布部分结果 |
| 13 错误类保持 | PASS | `src/error.rs:class_name` 13 类（CosmosAnswer/Syntax/Name/Type/Index/Field/DivZero/Overflow/Value/Io/Assert/Recursion/ExecutionLimit），测试 `class_name_all_thirteen_match_spec_exactly` 在套件通过；新增变体均归入既有类 |
| Cancelled→Cancelled / Deadline→Deadline / NotRegular|Io→Io（不泄露平台错） / Data→ValueError | PASS | `csv_error`（`:1881-1894`）；Io 固定 “无法读取 CSV：{path}” |

**规范符合性小结：无 FAIL。** 唯一测试强度观察见 O-1/O-2（非产品缺陷）。

---

## 3. 代码质量与生产未改核验

### 3.1 `try_object_with_poll` 内部 poll 实现（G01 ABI）

`src/value.rs:637-680`：
- 入口先 poll（`:643`）；按字段书写序建索引，消费完整 owned fields；键复制按 `8192 - bytes` 额度、`is_char_boundary` 回退切分（`:650-654`），额度不足下一标量则先 poll 再复制（`:655-660`）；`bytes==8192` 或 `indexed==8192` 立即 poll 并清零双计数（`:664-676`）；循环后无条件再 poll（`:678`）。
- `Value::try_object_with_poll`（`:83-91`）直接包装成功对象，未重跑 `from_fields`（无第二遍无 poll 构建）。
- `from_fields`（`:628-634`）旧行为（first-match 索引）保留；重复键 `or_insert(i)` 与旧一致。

结论：符合契约 §5.1 的所有权、双阈值、UTF-8 边界、无二遍构建要求。

### 3.2 生产未改——字节级核验（本切片最强证据）

| 文件 | 候选 manifest 记录 | 当前实测 | 判定 |
|---|---|---|---|
| `src/csv.rs` 生产前缀（首个 `#[cfg(test)]` 之前 UTF-8 SHA256） | —（报告称 BC52CFA5…ABC1BB） | **BC52CFA5…ABC1BB**（我独立计算） | **一致** |
| `src/csv.rs` 完整 | `a2d7bf3a…`（37627B，候选时） | `B1012B4A…`（40754B） | 完整值不同（测试区新增），生产前缀不变 |
| `src/evaluator.rs` 完整 | `6c046f9d…`（285884B，候选时） | `3B7D4AEA…`（300935B） | 见下方重建 |

**evaluator 字节级重建（我独立完成）**：把当前 `src/evaluator.rs` 精确去掉两处——(a) 测试模块顶部新增的两行 `use`（当前第 5637–5638 行：`use std::sync::{Arc, atomic::{AtomicBool, Ordering as AtomicOrdering}};` 与 `use std::time::{Duration, Instant};`），(b) 资源补证新增块（当前第 5840–6129 行：`run_armed/parse_program/group_csv/group_sum_src/group_sum_prefix` 及 6 条新测试）——后，得到字节数 **285884**、SHA256 **`6C046F9D2FCE9E19D8615AD606D0267782A98C28A6185D64330BB8D7E78F2D3E`**，与候选 manifest 的 `6c046f9d…` **逐字节一致**。

推论：`src/evaluator.rs` 中 **`t30_csv_builtin_tests` 模块之前的生产代码、以及原 8 条测试均与候选构建时逐字节相同**；本切片对 evaluator 的全部差异仅为“测试模块顶部 2 行 use + 资源测试块”。`src/csv.rs` 生产前缀同样逐字节未变。

- 固定功能候选 `Temp/T30/functional-candidate-01/lfz.exe` SHA256 = **`F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`**（1,209,344B），与报告一致，未重建。
- 由此可证：作者“未改生产逻辑、候选 01 未重建”的自述**与字节级证据一致**，不是仅凭自述。

### 3.3 测试见证仍是 TLS owned + RAII、无新增危险机制

- `WitnessGuard`（`src/csv.rs:689-760`）：`_not_send: PhantomData<Rc<()>>` 禁止跨线程；`Drop` 用 `try_with`+`try_borrow_mut` 在正常与 unwind 时清理并递减计数；状态存 `thread_local! DECODE_WITNESS`。
- 全局 `RECORD_WITNESSES: AtomicUsize`（`:669`）仅作**尺寸预筛选计数**，不携带 token/指针；`#[global_allocator]` 委托 `System.alloc`（`:766-801`）。
- **关键**：该 `#[global_allocator]` 与 `WitnessGuard` 在 05B 已审快照 `Temp/T30/csv-review-fix1-snapshot-v2.rs` 中**已存在**（该快照 L365/667/669 含 GlobalAlloc，L748 有外线程负控测试），本切片新增的仅是 `trigger_at`、`CancelAndDeadline`、`CancelAndPause`、`record_*_at` 辅助（快照中均无这些标记）。即**未新增第二 allocator、未新增裸指针进程全局、未新增生产钩子**。
- 外线程污染负控、正常/失败 unwind 清理、退出后无残留（`WitnessGuard` 既有测试）仍在套件通过；789 默认并行套件通过亦为反证。

---

## 4. 资源证据核验（BRIEF-resource §1–5）

| 要求 | 结论 | 证据（我本人复跑 / 回读） |
|---|---|---|
| 真实文件已打开、处理中触发 cancel（非入口预设） | PASS | `csv_read_cancel_mid_record_decode_after_open...`：`open` 成功后首个 257B 分配（解码字段）注入，`copies=1`，span `(1,19)`；`[05D-read] key_len=257 copies=1` |
| 至少一个在**最终对象构造内部**终止，且拒绝跳过内部检查的实现 | PASS | `csv_group_sum_cancel_inside_final_index_construction...`：`[05D-construct] prefix=30000 copies=30032 total=40000 construction_copies=32`；断言 `copies>pre`、`copies<=pre+8192`、`copies<pre+groups` |
| 前段负控（构造前最后事件） | PASS | `..._at_last_aggregation_copy_never_enters_construction`：`[05D-last-agg] copies=30000 construction_copies=0`，落在构造前最后聚合 clone，未进入构造 |
| copies<total 反例 | PASS | `copies=30032 < total=40000`（模型 `total==4*groups` 运行时断言，防止漂移） |
| 删除内部检查会失败（变异反例） | PASS | 见 §5.3，我构造无内部 poll 变异体，构造测试 FAILED “10000 construction key copies exceed one internal poll window”；同时前段负控仍 PASS，证明判别力针对内部构造 poll |
| deadline 与 cancel 同控制路径、实际中途事件触发 | PASS | `[05D-deadline] copies=30032` reason=Deadline（构造首键，非入口） |
| cancel 优先于 deadline（同事件） | PASS | `..._precedes_deadline_at_the_same_construction_event`：`[05D-priority] reason=Cancelled` |
| attempt 不吞、不发布部分结果 | PASS | 构造/README 用例 `let r=attempt(...)` 后接 `assert(false)`，整体返回 Err ExecutionLimit（若吞会变 AssertionError）；`attempt_recoverable` 不含 ExecutionLimit |
| Windows 同宿主 share_mode(0)：持有中排他重开失败负控、返回后成功正控 | PASS | `csv_builtin_releases_handle_after_success_and_failure...`（既有成功/错误后释放）；`csv_group_sum_cancel_holds_and_releases...`：调用持文件期间 `open().is_ok()==Some(false)`，`[05D-live] mid_call_exclusive_open_ok=Some(false)`，join 后同宿主重开成功 |
| 未用 CLI 退出/删除文件冒充释放 | PASS | 均用 `OpenOptions::share_mode(0)` 真实句柄探测；`csv.rs` 有 `Spy` drop 见证 |
| 长循环轮询实现审计准确（不把 reader poll 当自有循环已验） | PASS | §2.6 逐项；报告 §“轮询实现审计”如实区分单次 std 操作（trim/parse/hash/分配）非硬实时 |

**资源证据小结：无 FAIL。** 构造内部终止、前段负控、deadline/cancel 优先级、attempt 不吞、同宿主释放均被独立复跑/回读确证，且经变异验证具备判别力。

---

## 5. 测试有效性核验

### 5.1 日志回读

| 日志 | 内容 | 结论 |
|---|---|---|
| `Temp/T30/csv-builtins-target-04.txt` | 初始 8/8（8 旧测试名与当前 8 旧一致） | 与报告相符 |
| `Temp/T30/csv-builtins-full-serial-01.txt` | lib 601 + main 58 + 集成 124 = **783/783**，0 failed/ignored/filtered，doc 0 | 与报告 783 相符 |
| `Temp/T30/csv-builtins-resource-target-01.txt` | **14/14**（8 旧 + 6 新），0 failed，593 filtered | 与报告相符 |
| `Temp/T30/csv-builtins-resource-full-serial-01.txt` | lib 607 + main 58 + 集成 124 = **789/789**，0 failed/ignored/filtered | 与报告相符 |
| `Temp/T30/csv-builtins-resource-full-parallel-01.txt` | 默认并行同 **789/789** | 与报告相符，无测试污染 |

### 5.2 我本人定向复跑（未重跑 789 全套）

```
cargo test --offline --release --lib t30_csv_builtin_tests -- --test-threads=1
# exit=0；14 passed; 0 failed; 593 filtered out
```
`--nocapture` 复跑实测打印：
```
[05D-construct] groups=10000 prefix=30000 copies=30032 total=40000 construction_copies=32
[05D-last-agg]  groups=10000 prefix=30000 copies=30000 construction_copies=0
[05D-read]      key_len=257 copies=1
[05D-deadline]  groups=10000 prefix=30000 copies=30032 construction_copies=32
[05D-priority]  groups=10000 prefix=30000 copies=30032 reason=Cancelled
[05D-live]      groups=10000 prefix=30000 mid_call_exclusive_open_ok=Some(false)
```
与作者日志数字逐项一致，非零、非只入口。

### 5.3 变异验证（我构造，未改真实源，用完删除）

在项目内 Temp 复制 `Cargo.toml/Cargo.lock/src` 到 `Temp/T30/mutation-nopoll/`，仅把 `value.rs::try_from_fields_with_poll` 改为**无任何内部 poll** 的等价建索引实现，用独立 target 构建：

| 变异体测试 | 结果 | 证据 |
|---|---|---|
| `csv_group_sum_cancel_inside_final_index_construction_stops_at_internal_poll` | **FAILED / exit101** | `panicked ... 10000 construction key copies exceed one internal poll window`（应停在 32 键窗口，实测复制全部 10000 键） |
| `csv_group_sum_cancel_at_last_aggregation_copy_never_enters_construction`（负控） | **通过** | `[05D-last-agg] copies=30000 construction_copies=0` |

结论：新增构造测试确实**拒绝“跳过内部 poll”的错误实现**，且判别力**针对内部构造轮询**（负控仍通过）；非摆设断言。变异工件（源码副本 + target）已在验证后清理，仅保留日志 `Temp/T30/csv-builtins-verifier-mutant-*.txt`，真实 `src/` 未改。

### 5.4 测试有效性小结

- 6 新测试均非零、含具体数值/原因/span/负控断言，断言有判别力（变异验证失败）。
- **观察 O-1（低，非阻塞）**：构造/deadline 测试的上界为 `copies <= pre + 8192`。以 257B 键、10000 组时，一个**只按“8192 字段”轮询、却删掉“8192 字节”阈值**的实现会复制 8192 键后 poll，得 `copies=pre+8192`，恰好满足上界而不被本测试抓到。产品代码 `value.rs` 同时实现字节与字段双阈值（`:664-676`，正确），故非产品缺陷；仅该测试未单独判别字节阈值分支。建议（可选，owner: runtime-dev）将构造用例收紧为 `copies - pre <= 64`（实测 32）即可钉住字节阈值。不影响本闸门 GO。
- **观察 O-2（低，非阻塞）**：无“函数值/方法字段作为配置多余键”的显式 LFZ 用例；实现用 `raw_fields()` 已正确处理，属覆盖补强建议，非缺陷。

---

## 6. 未覆盖 / 残余限制（如实保留，不冒称已证）

1. **非 Windows 释放未测**：所有 `share_mode(0)` 句柄探测为 `#[cfg(windows)]`；非 Windows 平台释放行为未验证（与既有平台声明一致）。
2. **单次 std 硬实时不承诺**：`trim`/`is_ascii_digit`/`parse`/`HashMap` 哈希与分配为同步 std 单次操作，受 16MiB 记录上限约束但不保证硬时限——符合契约边界。
3. **`csvRead` 构造内部单独注入未做**：`csvRead` 每行 `try_object_with_poll` 由既有实现与完整套件覆盖；“最终对象索引构造内部终止”由 `csvGroupSum` 组结果对象代表覆盖；本切片未对 csvRead 单行构造内部单独注入（任务书允许）。
4. **未重跑 789 全套**：按任务书授权，我只回读原始 789 日志 + 定向复跑 14 条 + 变异；789 全套数据以作者日志为证据来源。
5. **候选未重建**：候选 `F958…BEEA374` 未重建；我以字节级重建证明当前源码的生产段与候选一致，但**最终发布仍必须重建候选并在最终源码上重跑全套**（本报告不替代该发布复验）。
6. 未测性能、未做 Python 对照、未做 Agent 测评——不在本切片。

---

## 7. 问题清单（无生产缺陷；仅观察项）

| 编号 | 类型 | 严重度 | 内容 | owner | 通过条件 |
|---|---|---|---|---|---|
| O-1 | 测试强度 | 低（非阻塞） | 构造/deadline 用例上界 `<= pre+8192` 不能单独判别“仅字段阈值、缺字节阈值”的回归 | runtime-dev | 可选：收紧为 `copies-pre<=64`；不改生产 |
| O-2 | 测试覆盖 | 低（非阻塞） | 缺“函数值/方法字段作配置多余键”显式用例 | runtime-dev | 可选：补一例；实现已正确 |

**无高/中危缺陷；无产品逻辑缺陷；无阻塞项。**

---

## 8. 总体结论

- **规范符合性：GO。** 契约 §3–7 的功能、预检顺序、共享 reader、string 物化、先筛后解析、单遍聚合、i64 边界/中间溢出、空组/零和、`try_object_with_poll` 内部 poll、attempt 白名单、13 错误类/span/source 均符合；无产品缺陷。
- **代码质量：GO。** 生产改动可字节级锚定（evaluator 重建至候选 `6c046f9d…`、csv 生产前缀 `BC52CFA5…` 不变），资源见证为已审 TLS owned+RAII 复用、无新增危险机制；新增测试非零且有判别力（变异反例失败），789 串行/默认并行均 0 失败。
- **交付态**：本切片可作为“已独立验证”并入 T30-05D；**仍非正式发布/非性能冻结**。正式发布前必须由 tooling 重建候选并在最终源码上重跑完整套件。O-1/O-2 为可选测试补强，不阻塞。

---

## 附：证据文件索引

- 功能/契约源码：`src/evaluator.rs:1690-2020,5617-5632`；`src/builtins.rs:109-117,123,2281-2289,282-303`；`src/value.rs:83-91,637-680`；`src/error.rs:198-224,226-310,class_name`
- 资源见证：`src/csv.rs:362-913`（尤其 `636-913`），对照 `Temp/T30/csv-review-fix1-snapshot-v2.rs`
- 作者日志：`Temp/T30/csv-builtins-{target-04,full-serial-01,resource-target-01,resource-target-02-nocapture,resource-full-serial-01,resource-full-parallel-01}.txt`
- 我的证据：`Temp/T30/csv-builtins-verifier-{target-01,target-nocapture,mutant-nopoll,mutant-lastagg}.txt`
- 候选：`Temp/T30/functional-candidate-01/{lfz.exe,source-manifest.json}`
- 契约/任务书：`docs/spec/T30-contract.md` §3–7；`.opencode/team/agents/team-lead/T30-05D-BRIEF.md`、`T30-05D-RESOURCE-BRIEF.md`
