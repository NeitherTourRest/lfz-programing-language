# tooling-dev — 工作状态
> 最后更新：2026-12-06 by tooling-dev

## 当前状态
空闲（Linux 复跑缺口已闭合）。V2.0.0 的 Windows 候选 02（`7088db02…`）与 Linux 实测（本轮）均已就绪；源码零改动（HEAD `aa6c471`）。

## 本轮（2026-12-06）Linux V2 复跑 — 闭合「Linux 未复跑」
WSL2 Ubuntu 原地构建（`CARGO_TARGET_DIR=$PWD/Temp/target-wsl`，未复制家目录、未碰 Windows target）：

- Rust 默认并行 **789/0 exit 0**；`-- --test-threads=1` 串行 **789/0 exit 0**；`--offline` 一次成功（无第三方依赖）。
- Windows 825 − Linux 789 = **36**：27 个 `cfg(windows)` 库内单测 + `cli_t18a` 6 + `cli_t18b` 3（编译期平台门禁，非跳过）。
- `cargo build --release` exit 0 → `Temp/target-wsl/release/lfz`，**1,296,752 B**，SHA-256 **`ff6caee6534471ab586cc4aff460bc1eb004f1e1c883ebfc38166e1ff8dc230a`**，ELF x86-64 stripped。
- 功能验证全 exit 0：`--version`=`lfz 2.0.0`；`test --json` **248/248**（`ok=true`）；`debug_scope_story` 标签格式正确且早退不打印；`state_machine` enum/switch/try 正常；`sortviz --small 4 --big 30 --seed 7 --no-frames` 5 算法校验通过、150 次自测 0 失败。
- 与 Windows 候选 02 golden 逐例对比：**missing 0 / extra 0 / verdict_mismatch 0，COMMON=248**；3 个 golden stdout LF 归一化后逐字节相同 → 路径/行尾零差异。
- `exec`/`httpRequest`：未授权 `能力未启用`、已授权 `当前平台不支持…`，均 exit 2（预期）。
- 证据：`Temp/linux-v2-evidence.md` + `Temp/linux-wsl/**`（不入库）。

## 本轮产出
- `Temp/linux-v2-evidence.md`（15,583 B，T29 报告格式；含环境/分目标计数/二进制 SHA/功能输出/T29 693 对比/局限）。
- `Temp/target-wsl/release/lfz`（保留）+ `Temp/linux-wsl/`（日志、JSON、对比、可复现脚本 6 个）。

## 实测数字速记
- Linux 分目标：lib 591 / main 68 / cli 32 / t12 12 / t14 12 / t16b 7 / t16c 5 / t17 9 / t18a 0 / t18b 0 / t20 7 / t21 5 / test_runner 15 / unit 26 = **789**。
- 耗时：并行 14:40:29→14:42:32Z（lib 70.64 s）；串行 14:44:05→14:45:57Z（lib 102.28 s）；build 14:49:04Z 无重编（产物已由 test 构建）。
- 告警：`lfz (lib)` 6 条 dead-code（Windows 控制字段/变体、`Io{operation,message}`、`parser::tok_semi`），未改源码消除。
- T29 对比：Linux 693→789（+96）、Windows 726→825（+99）、黑盒 182→248（+66）、门禁 33→36。

## 关键发现（经验）
1) **WSL 侧 `git status` 全仓 `M` 是行尾假象**：工作树 CRLF、blob LF，Windows git 有 `core.autocrlf=true`，WSL 未设置 → 逐字节比较就整文件"改"。判定内容是否真的变，用 `git -c core.whitespace=cr-at-eol diff --exit-code --ignore-cr-at-eol -- <paths>`。
2) PowerShell → `wsl bash -lc "..."` 传嵌套引号会被 PS 解析器吃掉（`$?`/`"` 冲突）。可靠做法：把命令写成项目内 `.sh`/`.py`（LF），再 `wsl bash Temp/linux-wsl/xxx.sh`。
3) `.lfz` 探针必须带 `#42` 首行；`httpRequest` 是 6 参 `(method,url,headers,body,timeoutMs,maxResponseBytes)`；能力旗标是 `--allow-process` / `--allow-http`。
4) `/mnt/d`（9p）原地 release 构建可用，全量 build+test 约 2 分钟级，不必复制到家目录；但计时不可用于性能主张。

## 进行中 / 阻塞
- 无阻塞。未跑 R304/T25/CSV 性能、未跑 T30 扩展 56 例与 docs/AI 示例（不在本轮范围）。

## 历史（V2.0.0 候选 02 / 发布，2026-12-04~06，保留以备引用）
- 候选：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`；`--version` = `lfz 2.0.0`。candidate-01 未覆盖。
- Windows：Rust 串行/并行 **825/825**（lib 618、bin 68、cli 32、t12 12、t14 12、t16b 7、t16c 5、t17 9、t18a 6、t18b 3、t20 7、t21 5、test_runner 15、unit 26）；`lfz test --json` **248/248**；旧 229 `old_missing=0`（唯一变化 `test_dump` ERROR→PASS，新增 19 全 PASS）。
- 源码清单 28 项构建前后 `MANIFEST_ZERO_DIFF`，manifest SHA-256 `f1982332343648d5708bbd96aeace3d50d363424e863692802333f980ca2c61e`。
- 发布：release-manager 提交 12 个、tag `v2.0.0`（对象 `2a74af32…`→`e9b4519`）、`dist/lfz.exe` = 候选 02、远端 `v2-language-identity` 已 push；`docs/reports/V2-candidate-02.md` 为快照，最终状态以 `docs/reports/delivery-checklist.md` 顶部为准。
- 旧经验：① version 改动后 `cargo build` 会同步 `Cargo.lock`，须先同步再做 build 前后 manifest 对比；② 编辑工具可能把 `-text` 的 `Cargo.toml` 改成 CRLF，必须还原 LF；③ 候选基线含 runtime 已验收热路径修复，tooling 只贡献 Cargo 版本。

## 下一步
- 可请 verifier 用 `Temp/linux-v2-evidence.md` §10 独立复跑（作者实测，非独立验收）。
- 若要把 Linux 结论并入正式交付文档，需 docs-writer/team-lead 决定是否更新 `docs/reports/linux-compatibility.md`（该文件不在我的写权范围，本轮只写 Temp）。
- Windows 侧候选 02 数字（825/248）与 Linux 789/248 口径不同，引用时勿混用。
