# T30-05A 基础接口任务级代码审阅

2026-12-03 15:05；verifier；与 `T30-contract-review.md` 的设计审阅分开记录。

## 1. 两项结论

| 项目 | 结论 | 依据 |
|---|---|---|
| 规范符合性（实现切片） | **GO** | 三签名及实现符合契约 §2/§5.1；未发现实现反例，逐项见 §2。此结论是代码审阅，不是完整 T30 产品验收。 |
| 代码质量（含本任务必测行为的有效性） | **NO-GO** | F01：字段阈值测试无法区分内部触发与末尾触发；删除字段阈值分支仍能满足现有五条新增测试的断言。须补足有区分力的见证。 |

范围仅 `src/value.rs`、`src/env.rs` 新增切片及其内嵌测试。依据任务 brief、UTF-8 native diff、真实源码与契约 §2/§5.1。复用已有 RED/GREEN/全量日志，不重新编译、不重跑旧测试。未接线 evaluator/CSV、全局捕获及后续性能不构成本次失败理由。

## 2. 实现核对

- **批发布**：`env.rs:145–149` 在同一 `&mut self` 内按序调用原 `define_named(..., false)`，无 poll/用户代码/可恢复错误。原 `define/define_named:125–141` 追加 Direct 槽与名字项，不覆盖旧槽/cell；空列表无操作。现有新增测试实断言槽序、immutable 标志、旧值与 `Rc::ptr_eq`、父环境隔离。这里的原子性不包含 OOM/panic 事务，也不声称已验证尚未接线的 RHS 行为。
- **顺序/first-match/所有权**：`value.rs:643–679` 局部 HashMap 一次预留；遍历原 fields，`entry(owned_key).or_insert(i)`，保留重复项和原字段顺序，不 clone Value、不线性扫描已建字段。成功移入原 Vec；Value 入口直接包装新对象，不二次调用旧构造器。
- **UTF-8/双计数**：`651–676` 每块不超过剩余字节额度，向前收缩到合法字符边界；无法容纳下一标量时先 poll 并重置，UTF-8 标量最多4字节，因此重置后能推进。字节达到8192立即 poll；字段在 entry 后计数，重复/空键亦计；任一阈值成功 poll 同时清零两个计数。实现逻辑符合契约，但字段阈值的测试证据不足，见 F01。
- **错误/借用**：入口和末尾各 poll（空对象亦两次）；所有 `?` 原样返回 E，无额外 trait/lifetime 约束，无 cleanup poll。局部索引/键/owned fields 在错误路径正常 drop，闭包引用不保存、不逃逸，无跨 poll 持有输入 RefCell 借用；内部字节失败已有 Rc/Weak 释放见证。暂借 Interp 的实际接线不在本切片。
- **旧 API**：diff 只追加，旧 `object/from_fields` 不变。未引入新依赖或宿主故障转 E 的路径。

## 3. 复用证据及本次命令

原运行命令（环境详见 `T30-runtime-foundation.md`）：

```powershell
cargo test --offline --release --lib t30_ -- --test-threads=1
cargo test --offline --release -- --test-threads=1
```

本次实际读取与核对（不是重新执行 cargo）：

```powershell
Get-Content Temp/T30/runtime-foundation-red.txt |
  Select-String 'error\[E0599\]|could not compile'
Get-Content Temp/T30/runtime-foundation-green.txt |
  Select-String 'test value::tests::t30_|test env::tests::t30_|test result:'
Select-String -Path Temp/T30/runtime-foundation-full-serial.txt -Pattern 'test result:'
git diff --check -- src/value.rs src/env.rs
git diff --stat -- src/value.rs src/env.rs
```

关键输出原文：

```text
error: could not compile `lfz` (lib test) due to 8 previous errors
test env::tests::t30_batch_publishes_ordered_immutable_slots_without_replacing_captured_cell ... ok
test value::tests::t30_polled_builder_counts_fields_including_empty_and_duplicate_keys ... ok
test value::tests::t30_polled_builder_counts_utf8_bytes_and_crosses_short_remainder ... ok
test value::tests::t30_polled_builder_error_drops_owned_fields_and_propagates_nonclone_error ... ok
test value::tests::t30_polled_object_preserves_order_duplicates_and_old_constructor ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 544 filtered out; finished in 0.00s
test result: ok. 549 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.03s
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
DIFF_CHECK_EXIT=0
 src/env.rs   |  31 ++++++++++++++
 src/value.rs | 130 +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
 2 files changed, 161 insertions(+)
```

全量日志另有12个 integration 目标合计124 passed、全部0 failed/ignored，doc-tests 0；总731。RED 的8条 E0599 已独立读取，明确是缺接口编译失败，不是断言 RED。exit101/exit0沿用任务输入及实现报告的运行记录，本次未重新取得 cargo 退出码。Read 将 GREEN 日志识别为二进制后，改用 PowerShell `Get-Content` 读取成功。Git 的 LF→CRLF 提醒不等于 diff-check 失败。工作树既有大量其它改动，本次未将其归因给实现者。

## 4. 问题与通过条件

### F01 / bug-20261203-01：字段内部阈值测试存在末尾 poll 假阳性

- **定位**：`src/value.rs:868–879`；关联生产分支 `672–676`。
- **严重度**：中；阻塞本任务代码质量闸门，不是已发现的生产实现错误。
- **最小反例（静态变异推演，未修改或执行变异源码）**：
  1. 假设仅去掉 `if indexed == 8192 { ... }` 字段阈值分支，保留入口、字节和末尾 poll。
  2. 现测试的8193个空键：无字节工作，第二次调用变为末尾 poll，仍返回 `Stop(17)`、`calls == 2`，所有断言成立。
  3. 8193个 `"x"`：字节阈值已在第8192个键处调用第二次 poll，仍满足断言；其余四条新增测试不要求字段阈值，亦不能抓住该变异。
- **期望**：brief §23–29要求实际验证内部字段阈值，不能用入口/末尾失败替代。
- **实际**：当前正确实现确实会内部触发；但测试只证明“存在第二次调用并返回错误”，不能证明该调用来自字段阈值。因此不能把五条 GREEN 当成这一必测行为的独立防回归证据。字节测试的成功分支 `polls == 3` 有区分力，不应一概否定已有覆盖。
- **修复通过条件**：owner 增加有区分力的字段阈值行为见证，例如8193个空键、poll全部成功并断言恰为3次（入口/字段阈值/末尾），保留现有私有错误与释放断言；定向运行并提供真实输出。至少能拒绝上述“仅移除字段阈值分支”的反例。无需修改规范或接线下一任务。
- **建议 owner**：runtime-dev，经 team-lead 转交。

非阻塞覆盖提示：报告已诚实说明只实测余1字节跨3字节标量；余2/3字节及刚好8192字节后的末尾额外 poll 未单独断言。可随补测覆盖，但不据此额外扩大本次任务。

## 5. 回归与交接

| 项目 | 当前状态 |
|---|---|
| 设计 G01/G02 | 沿用先前设计复审关闭状态；本报告不改写历史结论 |
| F01 | 打开；尚无补测/复验证据 |

本切片暂不放行代码质量闸门；仅需定向补证后复审 F01，不要求重跑旧全套。没有生产源码修复建议或整套 CSV 验收结论；本人只写本报告及 STATUS/JOURNAL，无提交、委派、共享看板或他人交付物修改。

## 6. F01 定向复审（2026-12-03 15:12）

**F01 已修复/关闭；当前最终结论：规范符合性 GO、代码质量 GO，仅限 T30-05A 基础接口切片。** 上述初审 NO-GO 和缺陷记录保留为历史，不改写。

本轮仅复核原 §4 通过条件，读取新增测试 `src/value.rs:883–894`、实现报告末尾 F01 节及两份定向日志，并以 `git diff --unified=1 -- src/value.rs` 对照原审阅切片；生产实现和原五条 value 测试未见变化。未重做两文件审阅，未运行 cargo、变异测试或旧全套。

- 新测试构造 **8193 个空键**，每次 poll 均成功；`unwrap()` 后断言 **calls == 3**、原始字段数8193、`get("") == 0`（first-match）及最后字段值8192。
- 空键不复制字节，无字节阈值干扰；三次调用对应入口、第8192次字段 entry 完成后的内部阈值、末尾。只删除字段阈值分支则剩入口/末尾 **2次**，必被 `assert_eq!(calls, 3)` 拒绝，原 F01 的静态反例已被排除。此为源码推演，**未实际实施/运行变异**。
- 这是补覆盖、直接 GREEN；没有新增 RED，也不将旧缺接口编译失败当成本次 RED。

本次实际只读命令：

```powershell
foreach($f in @('Temp/T30/runtime-foundation-f01-targeted.txt',
               'Temp/T30/runtime-foundation-f01-exact.txt')) {
  Get-Content $f | Select-String 'running [0-9]+ test|test value::tests::t30_|test result:'
}
```

按文件顺序输出原文：

```text
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 550 filtered out; finished in 0.00s
running 1 test
test value::tests::t30_polled_builder_empty_keys_poll_at_internal_field_threshold ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 549 filtered out; finished in 0.00s
```

有效运行命令为：

```powershell
cargo test --offline --release --lib value::tests::t30_polled_builder_empty_keys_poll_at_internal_field_threshold -- --exact --test-threads=1
```

首次短名搭配 `--exact` 的0用例日志保留且**不计通过**；有效日志实际运行1条并通过，exit0沿用实现报告记录，本次未重新获取 cargo 退出码。原731全套严格属于此前时点，**未宣称本轮732全套通过**。

| 回归项 | 本轮状态 | 证据 |
|---|---|---|
| F01 / bug-20261203-01 | 已修复/关闭 | 新测试883–894行；`runtime-foundation-f01-exact.txt`实际1/1；三次poll排除原静态反例 |

原 F01 通过条件全部满足，无残余阻塞；非阻塞覆盖提示仍保留。本结论不延伸至后续 CSV/evaluator 接线、捕获或整项 T30 验收。
