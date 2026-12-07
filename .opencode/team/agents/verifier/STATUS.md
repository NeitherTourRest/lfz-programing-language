# verifier 工作状态

> 最新任务（2026-12-07 18:33）：**runner 通道分离修复独立验收（完整启动）**。结论：**通过（可交付）**，15 PASS / 0 FAIL，无缺陷单（仅 2 条非阻塞低危观察）。产出 `docs/reports/runner-fix-independent-review.md`。

## 当前状态
- 交付（本任务）：`docs/reports/runner-fix-independent-review.md`。
- 一次性复核物（Temp，不入交付物）：`Temp/verifier-runner-fix/`（7 个复现场景 + results.json + 两轮黑盒 + cargo 并行/串行日志）、`Temp/verifier-runner-scripts/`（5 个一次性脚本）。
- 未改作者文件：`src/**`、`tests/**`、`docs/tooling/**`、`docs/spec/**`、`app/**` 均未动；未提交/未委派。
- `git -c core.whitespace=cr-at-eol diff --check` exit 0。

## 本任务独立证据（全部实跑）
- 被测二进制：`Temp/rust-toolchain/target/release/lfz.exe`，1,485,824 B，SHA-256 `27236a1a…bdf3719`，`--version=lfz 2.0.0`，跑完全部测试后 SHA 未变。
- 缺陷方向复现（临时 cwd，不进 tests/）：
  - 方向 A：仅 `eprint("golden")`+`expect.stdout="golden\n"` → **FAIL**（stdout_diff offset0 exp7 act0）——假通过已消除。
  - 方向 B：`print("golden")`+`eprint("diagnostic")`+`expect.stdout="golden\n"` → **PASS**——假失败已消除。
  - `expect.stderr` 命中 PASS / 不命中 FAIL（stderr_diff exp6 act5）。
  - `expect.msg_contains` 命中（`int("abc")` 正确 needle）PASS / 错原因（`JSON 解析失败`）FAIL（类仍 ValueError）——判别力成立。
  - 缺 `expect.error` 的 `msg_contains` → exit 2（stdout 空，诊断 stderr）。
- capture-child 只读审：`stdout_hex` 只收 `print`（`golden\n`→`676f6c64656e0a`），`eprint`/`;` 日志走子进程 stderr；正常全量 `test --json` 无 `stdout_hex`（0 命中）、恒单行；`docs/spec` 零改动（§31 未变）。
- Rust：并行/串行各 **841/841**（lib621/main74/cli32/test_runner22 + cli_t12 12/t14 12/t16b7/t16c5/t17 9/t18a6/t18b3/t20 7/t21 5/unit26/doc0），0 FAILED/0 panic。
- 黑盒：`test --json` 两轮 **248/248** 逐字节同（SHA `98884ac4…`），与作者 run-01.json 逐字节相同；human 248 PASS 与作者 run-human.txt 同 SHA；6 条 attach golden（581/35/24/10+17/21/4 B）逐字节命中；旧 229 零回归（vs 候选02 248：0/0/0；229⊂248）。
- 口径：12 条 msg_contains 分类 1+4+1+1+1+1+1+2、248=76+172、178=172+6 attach 全部与 REPORT/coverage 一致。

## 观察（非阻塞，维持）
- O-1（低，测试设施）：`src/builtins.rs` sink 用例用进程级全局 + `retry_undisturbed`（最多重跑 64 次）规避并行干扰；非产品缺陷，两轮均 841 通过。
- O-2（低，内部协议）：`run` 仅在 `docs.len()==1` 时给首例附 `stdout_hex`；父 runner 恒单文件调用，产品无影响。

## 下一步
- 向 team-lead 汇报：**通过（可交付）**，作者 841/248 结论经独立复跑吻合，建议纳入交付证据。
- 若 `src/tests/契约` 再变更 → 需重建二进制并重跑 248×2 与 841。

## 关键经验
- 用 PowerShell 管道把含中文的脚本喂给 `python -` 会按控制台码页(GBK)编码，导致中文 needle 变成 `???`；必须把脚本写成 UTF-8 文件再 `python file.py`，否则会误判 `expect.msg_contains`。
- 验证 capture-child 要直接以 `LFZ_TEST_CAPTURE_CHILD=1 test --json <单文件>` 观察内部 `stdout_hex`，传目录会触发 expect 递归。
- 旧 229 以「候选02 248 基线的子集」表达；比较 current vs 候选02 248 的 0/0/0 即传递覆盖 229。
