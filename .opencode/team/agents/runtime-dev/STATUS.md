# runtime-dev 状态

2026-12-04 20:10：**V2 无范围热路径性能修复完成，停写**。仅改 `src/env.rs`、`src/evaluator.rs`、本报告/STATUS/JOURNAL；未改测试资产/cases.json/spec/需求/看板/app/docs；候选01未覆盖；未提交/委派，未升 Cargo 版本。

- **根因**：无 `;` 程序仍每次 block/for/user-call `Arc::clone(label)`；`call_user` 每次 clone `active_file` 并执行 Barrier/标签分支；`debug_is_active` 每次写走 Vec 末端判断。
- **修复**：`Env.label: Option<Arc<str>>` + `child_unlabeled`；程序级 `debug_capable`（递归扫描全部 DebugScope），无 `;` 时 block/for/call 走无标签快路径、`call_user` 不 clone active_file/label、不压 Barrier；`debug_is_active` 由 `debug_capable` 短路并 inline。有 `;` 程序标签/日志/错误语义不变。
- **T25（7对交替，最终构建）**：numeric_while **69.1972→68.0671（0.9837，3/7 变慢）**；map_callback **36.9076→35.5418（0.9630，3/7）**；for_loop 0.9719；empty 0.9988；recursion 1.0863（6/7，残余）；ranged 输出逐字节一致。
- **回归**：Rust 串行/并行均 **825/825 pass，0 fail**（lib618/main68/cli32/t12 12/t14 12/t16b7/t16c5/t17 9/t18a6/t18b3/t20 7/t21 5/test_runner15/unit26）；黑盒 `lfz test --json` **248/248**；V2 定向 **14/14**（原 13 + 1 条扫描测试）。证据 `Temp/V2/runtime/perf-fix-full-{serial,parallel}.txt`、`Temp/V2/perf/fix-blackbox-248.json`、`Temp/V2/perf/ab-final/`。
- **残余**：recursion +8.6%（6/7，未做帧复用，R304 19项不含递归）；R304 全窗未跑（按要求留 quiet 给 perf，struct_small/string_map 需复验）；ranged/O(k) 日志成本未改。
- **下一步**：perf 在修复后候选安静窗口重跑 R304；tooling 版本 bump/候选02；**阻塞：无**。
