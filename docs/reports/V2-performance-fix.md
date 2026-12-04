# V2 runtime 无范围热路径修复（性能复验）

> 日期：2026-12-04 ｜ 执行：runtime-dev ｜ 分支：`v2-language-identity`
> 输入：`docs/reports/V2-performance.md` §7–§8、`Temp/V2/perf/final-tables.md`；候选01 `Temp/V2/candidate-01/lfz.exe` 保持未覆盖（SHA `FA351B1D…A1552`）。
> 范围：仅 `src/env.rs`、`src/evaluator.rs` 及本人报告/STATUS/JOURNAL；不改测试资产/cases.json/spec/需求/看板/app/docs；未提交/委派；未升 Cargo 版本。

## 0. 结论

- 无范围 `numeric_while` 从候选01的 **+11.3%（7/7 变慢）** 收敛到修复后 **−1.6%（7 对中 3 对更慢）**；`map_callback` 从 **+16.3%（7/7）** 收敛到 **−3.7%（3/7）**。
- `for_loop` 亦从 +4.5% 收敛到 −2.8%；`empty_while` 约持平。
- 有范围 `plain vs ranged` 差异仍为日志成本（+31%/+48%/+32%），输出逐字节一致；未删日志/未改标签/未放宽断言。
- 全量 Rust **825/825 pass**（串行/默认并行），黑盒 `lfz test --json` **248/248**，V2 定向 **14/14**（原 13 + 1 条 fast-path 扫描测试）。
- R304 全窗**未跑**（按要求留给 perf-engineer）；`struct_small 4`/`string_map 8000` 的最终闭合需 perf 在安静窗口重跑。

## 1. 根因与实验

### 1.1 静态审查

候选01 的无范围写入路径已跳过日志，但仍保留：

1. `call_user` **每次调用** `Rc::clone(&self.active_file)` 与 `Arc::clone(&cl.label)`；即使 `debug` 栈为空。
2. `exec_block` / `exec_for` **每次块/迭代** `Arc::clone(block.label)`；即使程序完全没有 `;`。
3. `debug_is_active` 每次写入做 `Vec::last` 匹配；`numeric_while` 300k 次写放大了该分支。
4. `call_user` 的 Barrier/`active_file` 恢复等 debug 收尾即使在无 `;` 程序中也逐次执行。

### 1.2 单变量 A/B（T25 interleaved，v1.4.0 old vs 变体）

| 变体 | 内容 | numeric new/old | map new/old | 备注 |
|---|---|---:|---:|---|
| candidate01 | 原候选 | 1.1125（7/7） | 1.1632（7/7） | 复验基线 |
| B0 | 当前源码 + 注释/bug 修复，无优化 | 1.0214 | 1.1314 | 说明 numeric 受窗口影响，map 仍稳定慢 |
| A | 仅 `#[inline(always)] debug_is_active` | 1.0258 | 1.0810 | 有方向，但单独不足 |
| C | 无 `;` 程序 no-debug 快速路径（Env label 不 clone） | 1.0085 | 1.1076 | map 仍高 |
| D | C + `call_user` 的 `active_file`/Barrier 门控 | **1.0084 / 0.9837** | **1.0128 / 0.9630** | 15 对 focus / 7 对标准两次 |
| E | 再把 `Closure.label` 移到 `UserFn` | 1.0437 | 1.0509 | 无收益/更差，已回退 |

> A/B/C/D 为不同窗口的 7 对交替；D 另有 15 对 focus 窗口（`focus-D2`）支持。绝对时间受机器漂移影响，报告以 new/old 配对比值与胜负为主。

### 1.3 修复内容（最小集）

- **Env（`src/env.rs`）**：`label: Option<Arc<str>>`；`child_unlabeled` / `child_after_unlabeled`；`prepare_call` 接收 `impl Into<Option<Arc<str>>>`。仅 no-debug 路径为 `None`；有 `;` 程序仍保存真实 `block L:C` / `fn <名>` 标签。
- **Interp（`src/evaluator.rs`）**：
  - `debug_capable: bool`：程序含任意 `DebugScope`（递归 block/fn/lambda/if/switch/struct 默认值/调用参数/lvalue 索引）时为 true。
  - `eval_module` / `eval_graph`（全部 units）/ REPL cell 入口设置；REPL 一旦某 cell 含 `;` 则后续 cell 保持 true（旧函数仍用真实标签）。
  - `exec_block`/`exec_for`：false 走 `child_unlabeled`，不 clone `Arc`；true 保持原 `block.label`。
  - `call_user`：false 不 clone `active_file`/`cl.label`，不 push Barrier；true 原语义不变。`caller_file` 与 `frame_label` 均门控。
  - `debug_is_active` 改为 `debug_capable && Vec::last` 并 `#[inline(always)]`；无 `;` 程序直接短路。
  - 保持 `DebugScope`/Region/Barrier/Journal、A1、标签、错误语义完全不变。

## 2. 最终 T25 数字（7 对交替，最终构建）

窗口：`Temp/V2/perf/ab-final/window.json`；日志 `ab-final.txt`。

| workload | old median ms | fixed median ms | fixed/old | old 更快 / 7 | 结论 |
|---|---:|---:|---:|---:|---|
| noop_plain | 11.7534 | 11.5531 | 0.9830 | 3/7 | 启动相近 |
| empty_while | 50.7573 | 50.6977 | 0.9988 | 2/7 | 持平 |
| **numeric_while** | 69.1972 | 68.0671 | **0.9837** | **3/7** | 收敛 |
| for_loop | 76.2972 | 74.1548 | 0.9719 | 2/7 | 收敛 |
| recursion | 43.2768 | 47.0121 | 1.0863 | 6/7 | 仍有约 8.6% 慢，详见 §5 |
| **map_callback** | 36.9076 | 35.5418 | **0.9630** | **3/7** | 收敛 |

修复前后关键对比（候选01 原表 → fixed）：

- `numeric_while`：1.1125（7/7 变慢）→ **0.9837**（3/7 变慢）
- `map_callback`：1.1632（7/7）→ **0.9630**（3/7）
- `for_loop`：1.0453 → 0.9719

## 3. 有范围语义/输出

`plain vs ranged` 仍保持日志成本，且每个 case 输出逐字节通过：

| workload | plain | ranged | ranged/plain | 7 对 ranged 慢 |
|---|---:|---:|---:|---:|
| empty_while | 49.2775 | 73.0096 | 1.4816 | 7/7 |
| numeric_while | 71.4411 | 107.7344 | 1.5080 | 7/7 |
| for_loop | 77.6830 | 102.1592 | 1.3151 | 7/7 |
| recursion | 48.3597 | 50.6741 | 1.0479 | 4/7 |
| map_callback | 43.5270 | 39.7630 | 0.9135 | 3/7 |

结论：无范围优化**没有**降低日志成本，也没有改变有范围输出；高写入 ranged 慢仍是预期。O(k) 仍随 distinct k 增长且 k=8000 超线性（本轮未主攻，见 §5）。

## 4. 回归与语义证据

| 项 | 结果 | 日志 |
|---|---|---|
| Rust 串行 | **825/825 pass，0 fail，exit 0** | `Temp/V2/runtime/perf-fix-full-serial.txt` |
| Rust 默认并行 | **825/825 pass，0 fail，exit 0** | `Temp/V2/runtime/perf-fix-full-parallel.txt` |
| 黑盒 `lfz test --json` | **248/248 pass，0 fail，0 error** | `Temp/V2/perf/fix-blackbox-248.json` |
| V2 定向 | **14/14**（含新增 fast-path 扫描测试） | `Temp/V2/runtime/perf-fix-v2-tests.txt` |

- 新增 `v2_debug_capability_scan_covers_nested_scopes`：无 `;` 程序 false；fn/lambda/switch/struct 默认值内的 `;` 均 true，保证 no-debug 快速路径不会漏掉真实日志。
- 手工回归：`basic.lfz` 的 `fn clamp`/`top`、双模块 `lib.lfz`/`main.lfz`、闭包 home label、REPL、`-e`、stdin 输出与修复前一致（`Temp/V2/runtime` 旧证据仍成立）。
- `lfz test` 248 的 stderr 只有测试资产预期 `check 失败` 警告；stdout JSON 单行。

## 5. 残余

1. **recursion 仍约 +8.6%（6/7）**：40k 次用户函数调用仍有可测成本；本轮只以 label/active_file/Barrier 门控为主，未实现调用帧复用，未改变 A2/T26 语义。R304 19 项不含递归项，暂不阻塞；若后续要求，可单独做帧复用 A/B。
2. **R304 全窗未跑**：按要求不占 quiet 窗口；`struct_small 4` / `string_map 8000` 预期受 while/map 改善，但必须由 perf 在新候选安静窗口重跑，不以 T25 替代。
3. **有范围日志成本**仍高（尤其高写入），O(k) k=8000 超线性；属于日志/渲染/输出固有成本，本轮不改变，未宣称线性。
4. 未跑 Linux/Agent；未改阈值或断言。

## 6. 变更

- `src/env.rs`：`Env.label: Option<Arc<str>>`、`child_unlabeled`/`child_after_unlabeled`、`prepare_call` Option 入口。
- `src/evaluator.rs`：`debug_capable`、程序级 `DebugScope` 扫描、无 `;` 的 block/for/call 快路径、`call_user` active_file/Barrier 门控、`debug_is_active` 短路、1 条定向单测。
- 报告/STATUS/JOURNAL。
- `git diff --check -- src/env.rs src/evaluator.rs` → **exit 0**；候选01 SHA 仍 `FA351B1D…A1552`，未覆盖；未升版本、未提交。

## 7. 复现命令

```powershell
$env:V2_T25_WORK='Temp/V2/perf/ab-final'
python -B Temp/V2/perf/t25_ab.py `
  --output Temp/V2/perf/ab-final/window.json `
  --new-binary Temp/T30/target/release/lfz.exe `
  --new-sha <修复后 target/release SHA>
```

（`Temp/V2/perf/t25_ab.py` 是 scratch 副本，仅用于本轮 A/B；未改 `benchmarks/t25` 历史文件。）
