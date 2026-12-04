# V2 candidate-02 brief（Cargo 版本对齐 2.0.0）

> 派发对象：tooling-dev。启动档位：完整启动（读 PROJECT_STATE/TEAM_BOARD/自己 STATUS）。
> 前置：candidate-01 已冻结（`Temp/V2/candidate-01/lfz.exe`，1,484,288 B，SHA `fa351b1d3f0543d5cf478e2aad087b4070722ac9403a2e2106d55aa1619a1552`）；全量 824/824、黑盒 248/248、旧 229 零回归。perf 的 R304 窗口结束后才允许构建，避免干扰计时。

## 背景
V2-contract I8 规定版本为 **v2.0.0**，待打标签也是 `v2.0.0`；但 candidate-01 的 `lfz --version` 仍输出 `lfz 1.4.0`（`Cargo.toml` version=1.4.0）。同时 runtime-dev 已修无范围热路径（`V2-performance-fix.md`；825/825、248/248）。candidate-02 = 当前工作树（含 runtime 修复）+ Cargo 版本 2.0.0。除版本字符串外，tooling 不允许再改任何源码/语义；runtime 修复是已验收的既有 diff。

## 任务
1. 只改 `Cargo.toml` 的 `[package] version` 为 `2.0.0`；用 `cargo build --offline --release` 让 `Cargo.lock` 的 lfz 包版本同步。确认 tooling 本轮 diff 仅这两个文件；若出现其它**新增**源码 diff，停止并报告。
2. 构建 `cargo build --offline --release`；运行 `target/release/lfz.exe --version`，必须输出 `lfz 2.0.0`（stdout、exit 0）。
3. 新建 **`Temp/V2/candidate-02/lfz.exe`**（复制 target/release，不改 candidate-01）；记录字节、SHA-256、`--version` stdout/exit。
4. 完整回归：
   - `cargo test --offline --release -- --test-threads=1` → 期望 **825/825**（824 + runtime 新增 fast-path 测试），exit 0；
   - `cargo test --offline --release` 默认并行 → 期望 **825/825**，exit 0；
   - 候选02 `lfz test --json` → 期望 248/248、failed=0/errored=0、exit 0；另跑一次人类输出；
   - 旧 229 path/verdict 对比（沿用 `Temp/V2/tooling/old229-compare` 方法）→ missing=0，唯一变化仍为 `test_dump ERROR→PASS`，其余 228 不变，19 新增全 PASS。
5. 源码清单：28 项（26 `.rs` + `Cargo.toml`/`Cargo.lock`）逐项 SHA；构建前后 0 变化。
6. 报告：新建 `docs/reports/V2-candidate-02.md`（不要覆盖 `V2-candidate.md`），写候选路径/字节/SHA、版本输出、824/248、旧229对比、28项清单、命令/exit、与 candidate-01 的唯一差异（Cargo version）、未覆盖。
7. 更新自己 STATUS/JOURNAL；`git -c core.whitespace=cr-at-eol diff --check` 仅授权文件 exit 0。

## 禁区
- 不改 `src/**`、`tests/**`、`docs/spec/**`、需求/看板、app/docs/skill/PPT；不改任何语义/测试/字符串（版本字符串由 Cargo 环境变量生成）。
- 不提交/不 tag/不委派；不跑性能/Agent（perf 另行在候选02复跑）。
- 不覆盖 candidate-01 或历史证据。

## 产出与交接
- 报告 + 候选02 + 证据日志；给 team-lead 的简报必须含：字节/SHA、`--version`、824/248、旧229结论、Cargo diff 仅版本。
