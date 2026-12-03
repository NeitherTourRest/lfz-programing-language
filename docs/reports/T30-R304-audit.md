# T30 候选 02 — R304 独立复算审计（窗口 `R304-20261203`）

> 审计者：verifier（独立，只验证不修复）｜日期：2026-12-03｜对象：`docs/reports/T30-R304-revalidation.md`、`benchmarks/t30/results/R304-20261203/*`、候选 02
> 结论：**GO —— R304-20261203 证据真实、可复算、满足原 19 项协议；0 阻塞缺陷；2 条低危观察 + 1 条无影响格式观察。**
> 本报告未启动任何 LFZ、未重跑正式计时、未修改产品/测试/规范/需求/看板、未提交/委派。独立复算脚本为 verifier 自写，不调用 perf 的 `assess.py`/`run` 逻辑。

---

## 1. 结论（GO / NO-GO）

| 判定项 | 结论 | 依据 |
|---|---|---|
| 原协议未被篡改 | **PASS** | `protocol.json` 当前 SHA = 协议记录 SHA `74934a4e…f1bb`，git HEAD blob 一致、worktree 无改动；T13 独立报告记录同一 SHA |
| 19 项原阈值/组序/2 预热+7 正式/5s settle/15s/JSON 规则 | **PASS** | 协议字段与冻结逻辑逐项核；`r304_run_frozen.py` 相对 `t13/run.py` 仅 3 处路径改动，无阈值/逻辑改动 |
| 684 条独立重算（532 正式 + 152 预热） | **PASS** | 自写脚本逐组重算中位数/净时/占比/new-old/new-t12，19/0/0，与 `assessment.json`、报告逐值一致 |
| struct_ops 8000 降幅与 30% 上限 | **PASS** | 17.9315 ms ≤ 62.62186 ms（89.4598×0.7），降幅 79.9558% |
| 无缺轮/重复/择优/重试到绿 | **PASS（结构证据）** | 每组恰 9 样本(index 0–1 预热 / 2–8 正式)，无重复 (name,n)，窗口 `completed` 非 `aborted`，无第二窗口 |
| 失败/不确定为 0 真实非过滤 | **PASS（结构证据）** | 684 条全部存在且 exit0/stdout=oracle/stderr 空；脚本任一不符即 abort 并写 partial |
| 候选 02 / source 前后 SHA | **PASS** | `source_hashes==end_source_hashes`；当前 28 源逐字节 = 候选 manifest；候选 exe 当前 SHA = 窗口记录 SHA |
| 能力组 9 项 / dist 探针不混入 19 门禁 | **PASS** | `capabilities`、`dist_path_probe` 为独立字段，assessment 仅统计 19 `cases` |
| 无 Python 侧混入被测对象 | **PASS** | old/t12/new 均为 LFZ exe；Python 仅为 harness（process_measure/run/assess），非被测对象 |
| assessment 与报告数字一致 | **PASS** | 程序化比对报告 §4/§4.2 与 assessment/window：19 行 + 9 能力 + 探针 0 处不一致 |
| worktree 输入与协议不符 | **可接受（等价）** | worktree `benchmarks/t12/*` 仅 CRLF/LF 差异、内容逐字节同；冻结副本与父项目及协议 SHA 一致；裁定见 §7 |

**总判定：R304-20261203 复验通过（GO），限候选 02、本机、原 19 项协议、本窗口。**

---

## 2. 审计方法与证据纪律

- 独立脚本：`Temp/t30-r304-audit/recompute.py`（verifier 自写，零 LFZ 启动，不 import `assess.py`）。
- 运行日志：`Temp/t30-r304-audit/recompute.log`。运行退出码 0，末行 `RESULT: PASS (all independent recomputation checks agree)`。
- 命令（项目根）：
  ```powershell
  python -B Temp/t30-r304-audit/recompute.py 2>&1 | Tee-Object -FilePath Temp/t30-r304-audit/recompute.log
  ```
- 证据文件 SHA（实算，`Get-FileHash`）：
  | 文件 | 字节 | SHA-256 |
  |---|---:|---|
  | `window.json` | 401,437 | `9D931894…D247131A` |
  | `preflight.json` | 2,870 | `F577A9F9…D5A1BCD1` |
  | `assessment.json` | 9,872 | `97FFB42E…AC571955` |
  | `instruction protocol.json` | 15,857 | `74934A4E…D84C9F1BB` |
- 环境（窗口自记）：Windows 11 `10.0.26200`；Intel64 Family 6 Model 183；24 逻辑 CPU；Python 3.13.9（Anaconda）；affinity mask `16777215` 未绑核。

---

## 3. 协议与冻结输入完整性

### 3.1 协议 SHA 与阈值

- `benchmarks/t13/protocol.json` SHA-256 = `74934A4EBC1F2ECA5A6EA00E8D6E1C39ED5A4DE5315A6CB8524D076D84C9F1BB`；`git hash-object` 与 `HEAD:benchmarks/t13/protocol.json` 均为 `db3190ef…`（worktree 无改动）。
- 与历史一致：`docs/reports/T13-independent-verification.md` 记录“测前协议 SHA 74934a4e… 不变；19 原 baseline 输入/源码/stdin/oracle/固定阈公式不变”；`T13-performance.md` 记录同一 SHA。
- 冻结常量（协议实读）：`warmup_runs_per_label_case=2`、`formal_runs_per_label_case=7`、`settle_after_copy_seconds=5`、`timeout_seconds=15`、`label_order=[old,t12,new]`、`case_order=原19按 index mod 3 旋转`、`decision` 文本与 `anomaly_policy`（不重试、不替换慢样本、失败即 abort）。
- 19 项固定线公式（`assess.py` 与协议一致，我逐项重算）：`limit=max(before*(1.3 if noop else 1.2), before+5)`，19/19 与 `original_fixed_limit_ms` 相等。关键值：noop 16.3070、numeric_loop 100000 38.7785、struct_ops 8000 107.35176、string_ops 8000 236.35272、struct_small 64 78.31068。
- struct 目标：`original_before_ms=89.4598`，×0.7 = `62.62186`。

### 3.2 old / t12 基线与冻结输入字节

| 对象 | 期望 SHA（协议） | 实算 SHA | 结论 |
|---|---|---|---|
| old `Temp/t12-perf/lfz-before.exe`（766,464 B） | `149b184e…25d5ab` | `149b184e…25d5ab` | PASS |
| t12 `Temp/t13-perf/lfz-t12.exe`（759,808 B） | `47ed2bfe…dd0261f` | `47ed2bfe…dd0261f` | PASS |
| 冻结 `frozen/…/process_measure.py` | `ce7eacd7…a01bf4` | `ce7eacd7…a01bf4` | PASS |
| 冻结 `frozen/…/before.json` | `ee650be0…f9d396` | `ee650be0…f9d396` | PASS |
| 冻结 `frozen/…/before-small.json` | `b85707fe…bd334d3` | `b85707fe…bd334d3` | PASS |
| 父项目 `…/benchmarks/t12/{process_measure.py,before.json,before-small.json}` | 同上 | 同上 | PASS（冻结副本来源为父项目原字节） |
| 父项目 `benchmarks/t13/protocol.json` | `74934a4e…f1bb` | `74934a4e…f1bb` | PASS |

### 3.3 worktree `benchmarks/t12/*` 与协议“字节不符”的真相（重要更正/细化）

报告 §2.1 称“当前 worktree 版本不是 T13 冻结原字节”。复核：**内容完全一致，仅行尾 CRLF/LF 不同**。

| 文件 | 冻结(协议)字节 | worktree 字节 | 归一化后文本相等 | 冻结 CRLF | worktree CRLF |
|---|---:|---:|---|---:|---:|
| `process_measure.py` | 1,396 | 1,416 | **是** | 0 | 20 |
| `before.json` | 32,540 | 33,527 | **是** | 0 | 987 |
| `before-small.json` | 5,992 | 6,199 | **是** | 0 | 207 |

即：worktree 因 `benchmarks/t12/.gitattributes` 的 `*.py -text` / `*.json -text` 与 Windows 检出，呈现 CRLF；协议哈希按 LF 计。**差异是 EOL，不是内容。** 这解释了 perf 为何要用冻结 LF 副本才能通过协议字节断言。

### 3.4 run 副本仅 3 处路径改动

`git diff --no-index benchmarks/t13/run.py benchmarks/t30/r304_run_frozen.py` 仅 3 个 hunk：
1. `sys.path.insert` 指向 `Temp/T30-r304/frozen/benchmarks/t12`（import `process_measure`）；
2. 冻结输入断言 `base = FROZEN if name.startswith('benchmarks/t12/') else ROOT`（t12 输入对冻结副本验 SHA，其余仍对 ROOT）；
3. `temp = ROOT / 'Temp/T30-r304/perf'`。
无阈值、case、oracle、组序、轮数、settle、timeout、标签旋转、能力组、dist 探针、decision 改动。`benchmarks/t13/run.py` 自身 SHA = `667627e3…34cc07`，与协议 `supporting_scripts` 相等，故“协议 run.py + 仅 3 处路径”这条链成立。
（注：副本 `r304_run_frozen.py` 本身未被协议哈希绑定；已用上述 diff 人工证明等价。）

---

## 4. 684 条独立重算（自写脚本，非 perf 函数）

`formal_total=532`、`warmup_total=152`、`counts={PASS:19, ENVIRONMENT_INDETERMINATE:0, FAIL:0}`。构成：19 项×3 标签×9 + 9 能力×2 标签×9 + dist 探针 9 = 684；正式 399+126+7=532，预热 114+36+2=152。每组 `runs` 恰 7（index 2–8）、`warmup_runs` 恰 2（index 0–1），无重复 index；每样本 `sha256`=标签期望、`exit==0`、`stdout==oracle`、`stderr==''`。全部通过。

### 4.1 19 项（wall 中位 ms；net=new−new_noop，new_noop=10.9574）

| # | 项 | n | old | t12 | new | new min–max | 原上限 | net | 启动占比 | new/old | new/t12 | 状态 |
|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---|
| 1 | noop | 0 | 9.2892 | 10.4964 | 10.9574 | 10.2402–11.1193 | 16.3070 | 0.0000 | — | 1.1796 | 1.0439 | PASS |
| 2 | numeric_loop | 10000 | 12.0319 | 13.8868 | 12.9629 | 12.1676–13.6093 | 17.9676 | 2.0055 | 84.5% | 1.0774 | 0.9335 | PASS |
| 3 | numeric_loop | 100000 | 28.3187 | 25.9397 | 35.3770 | 33.0778–37.5602 | 38.7785 | 24.4196 | 31.0% | 1.2492 | 1.3638 | PASS |
| 4 | numeric_loop | 500000 | 106.4019 | 92.4127 | 97.3698 | 93.8993–102.0654 | 131.4968 | 86.4124 | 11.3% | 0.9151 | 1.0536 | PASS |
| 5 | array_builtins | 1000 | 10.8043 | 11.1983 | 11.1328 | 10.3228–11.7817 | 17.2102 | 0.1754 | 98.4% | 1.0304 | 0.9942 | PASS |
| 6 | array_builtins | 10000 | 15.9594 | 16.2455 | 14.5649 | 13.9843–15.5515 | 22.7717 | 3.6075 | 75.2% | 0.9126 | 0.8965 | PASS |
| 7 | array_builtins | 50000 | 39.4404 | 38.9708 | 24.8696 | 24.1997–26.1423 | 52.3058 | 13.9122 | 44.1% | 0.6306 | 0.6382 | PASS |
| 8 | struct_ops | 2000 | 16.1048 | 13.7224 | 12.6448 | 12.3854–13.0949 | 22.4452 | 1.6874 | 86.7% | 0.7852 | 0.9215 | PASS |
| 9 | struct_ops | 4000 | 32.9265 | 14.6861 | 14.3739 | 13.0683–15.8429 | 37.8704 | 3.4165 | 76.2% | 0.4365 | 0.9787 | PASS |
| 10 | struct_ops | 8000 | 99.9417 | 19.1157 | 17.9315 | 17.0003–19.2300 | 107.3518 | 6.9741 | 61.1% | 0.1794 | 0.9381 | PASS |
| 11 | string_ops | 2000 | 30.7311 | 30.6530 | 12.6561 | 11.4038–12.8995 | 28.9022 | 1.6987 | 86.6% | 0.4118 | 0.4129 | PASS |
| 12 | string_ops | 4000 | 80.7859 | 88.7443 | 16.0418 | 13.7291–21.9848 | 101.9045 | 5.0844 | 68.3% | 0.1986 | 0.1808 | PASS |
| 13 | string_ops | 8000 | 203.4141 | 199.9214 | 25.0898 | 18.0308–33.4036 | 236.3527 | 14.1324 | 43.7% | 0.1233 | 0.1255 | PASS |
| 14 | string_map | 2000 | 12.1267 | 15.2090 | 12.7534 | 11.6831–13.7747 | 17.5219 | 1.7960 | 85.9% | 1.0517 | 0.8385 | PASS |
| 15 | string_map | 4000 | 13.9191 | 13.7748 | 13.0105 | 12.1141–13.2047 | 23.0626 | 2.0531 | 84.2% | 0.9347 | 0.9445 | PASS |
| 16 | string_map | 8000 | 17.6768 | 18.7894 | 16.5756 | 15.9092–30.1373 | 22.5214 | 5.6182 | 66.1% | 0.9377 | 0.8822 | PASS |
| 17 | struct_small | 4 | 13.9459 | 15.2740 | 16.3449 | 14.5021–16.7878 | 18.7462 | 5.3875 | 67.0% | 1.1720 | 1.0701 | PASS |
| 18 | struct_small | 16 | 22.9669 | 28.1770 | 25.4867 | 24.0706–27.9258 | 34.6339 | 14.5293 | 43.0% | 1.1097 | 0.9045 | PASS |
| 19 | struct_small | 64 | 68.6870 | 74.6075 | 62.6897 | 61.1181–68.2663 | 78.3107 | 51.7323 | 17.5% | 0.9127 | 0.8403 | PASS |

### 4.2 struct_ops 8000 目标

- 原 before 89.4598 ms；上限 62.62186 ms；候选 02 = **17.9315 ms**；降幅 **79.9558%** → **PASS**（远低于上限）。

### 4.3 能力组（非 19 门禁）与 dist 探针

| 能力 | n | t12 | new | new/t12 |
|---|---:|---:|---:|---:|
| json_parse | 2000 | 23.2769 | 23.4092 | 1.0057 |
| json_stringify | 2000 | 13.9948 | 13.9579 | 0.9974 |
| json_parse | 4000 | 35.4520 | 36.0987 | 1.0182 |
| json_stringify | 4000 | 16.8644 | 17.6608 | 1.0472 |
| json_parse | 8000 | 64.2335 | 67.3002 | 1.0477 |
| json_stringify | 8000 | 23.9866 | 23.2466 | 0.9691 |
| cli_eval | 0 | 10.2109 | 10.9316 | 1.0706 |
| cli_stdin | 0 | 10.2517 | 11.3815 | 1.1102 |
| cli_argv | 0 | 11.4623 | 11.0009 | 0.9597 |
| dist 探针 `numeric_loop 500000`（new 实际路径） | 500000 | — | 99.8133 | — |

能力组/探针与 19 项在 JSON 结构中分列；`assessment.json` 仅对 19 个 `cases` 计 PASS/FAIL，未混入。

### 4.4 “失败/不确定为 0 真实非过滤”的结构论证

- 684 条样本全部落盘且结构完整（每组 7+2、index 唯一），无一缺失。
- `window.json.status == completed`（脚本任一 oracle/exit/hash 不符即 `raise` 并写 `status=aborted` 的 partial；本窗口非 aborted、无 `error` 字段）。
- 目录仅此一份 `window.json`，无第二候选/第二窗口可“择优”。
- 局限：无法对文件“创世”做密码学证明；上述为结构与流程一致性的最强可得证据。

---

## 5. 候选 02 / 源码一致性

- 候选 exe：`Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，SHA-256 `E7C2CD40…CEA8194`；= 窗口 `hashes.new` = `binary_sources.new.sha256` = 每样本 `sha256`。
- 窗口 `source_hashes`（25 项 = 23 `src/*.rs` + `Cargo.toml` + `Cargo.lock`）`== end_source_hashes`。
- 当前源逐字节 = 候选 `source-manifest.json` **28/28**（含 `src/http_control/windows.rs`、`src/process_control/fixture.rs`、`src/process_control/windows.rs` 三个嵌套文件）；窗口 25 项全部在 manifest 中且相等。即窗口后源码未变、且与候选构建清单一致。
- 未重构建验证“exe 由这 28 源确定性产出”（超出本任务；由 tooling 候选构建证据覆盖）。

---

## 6. assessment / preflight 交叉核对

- `assessment.json`：`status=RECOMPUTATION_PASS`、`interpreter_launches=0`、`raw_sha256=9D93…`（=window SHA）、`protocol_sha256=74934a…`、`absolute_counts=19/0/0`、`formal_runs_checked=532`、`warmup_runs_checked=152`、`struct8…=true`、`R304=REQUIRES_INDEPENDENT_REVIEW`。
- 程序化比对：`assessment.cases` 与我的 19 行重算字段全等；报告 §4 的 19 行（old/t12/new/limit/new-old/new-t12/status）与 assessment 0 处不一致；报告 §4.2 的 9 能力与 window 0 处不一致；报告探针 99.8133 = window。
- `preflight.json`：`timing_performed=false`；`protocol_sha256`、`hashes`、`source_hashes` 与 window 三者相等；`new_bytes=1209344`；affinity 未改。

---

## 7. 裁定：worktree 原输入与协议不符、改用父项目冻结副本

**裁定：可接受（等价），满足原协议实质；不需重跑；建议 team-lead 记录为已披露的等价偏差，无需用户/架构单独裁决。**

理由：
1. 协议绑定的是“冻结输入字节”。冻结副本 SHA 与协议 `original_baseline_files`/`supporting_scripts` **逐字节相等**，并经父项目同路径原文件三方核对一致。
2. worktree `benchmarks/t12/*` 与冻结副本**内容逐字节相同，仅 CRLF/LF 不同**（§3.3）；字节哈希不符纯属 Windows 检出 EOL，不是数据/口径差异。
3. `before.json`/`before-small.json` 在本窗口只被 SHA 断言、不参与计时取值；阈值权威在 `protocol.cases.original_before_ms`。故即使存在 EOL 差异也不影响任何测量数。
4. run 副本仅 3 处路径改动（§3.4），无逻辑/阈值/样本/统计改动。
5. 由此得到的 19 项 PASS/FAIL 判定链与原 `assess.py` 冻结逻辑一致，且经我独立重算复现。

**附带建议（不阻塞，非本轮缺陷）**：
- 协议对 LF 字节敏感，但 `benchmarks/t12/.gitattributes` 为 `-text`，全新 Windows 检出会得到 CRLF，导致 `t13/run.py` 直接跑会断言失败。建议 release-manager/tooling 评估将 t12 冻结输入以 LF 形式可复现（例如改 attributes 或随协议存 LF 副本），以免未来复跑踩坑。
- 若评分/审阅要求“协议字段路径上的字面字节”，则以本裁定 + 冻结副本 SHA 作为等价说明即可，无需新窗口。

---

## 8. 缺陷与观察

无高/中危缺陷。以下为低危/无影响观察：

```
【观察 O-1】低 —— 协议输入在 Windows 检出下不可字节复现（EOL）
- 交付物：benchmarks/t12/{process_measure.py,results/before.json,results/before-small.json}
- 现象：worktree 为 CRLF、协议哈希按 LF；内容相同（§3.3）。
- 影响：不影响本窗口测量（已用冻结 LF 副本），但未来直接跑 t13/run.py 会断言失败。
- 建议 owner：release-manager / tooling-dev；通过条件：提供 LF 可复现路径或文档化“须用冻结副本”。

【观察 O-2】低 —— 窗口 source_hashes 仅覆盖 25/28 源
- 现象：`src` glob 非递归，未含 3 个嵌套模块（http_control/windows.rs、process_control/{fixture,windows}.rs）。
- 影响：窗口前后“源码不变”只强证 25 项；嵌套模块仅由候选 exe SHA（每样本断言）间接约束，不影响计时有效性。
- 建议 owner：perf-engineer（下窗口可选增强，非追责）。

【观察 O-3】无影响 —— preflight.json 为 UTF-8 BOM + CRLF
- 现象：仅 preflight 带 BOM（PowerShell 重定向产物），window/assessment 为无 BOM UTF-8。
- 影响：数值内容一致、SHA 与报告相符；仅个别严格 JSON 读取需 utf-8-sig。建议后续统一写出方式。
```

---

## 9. 未覆盖 / 边界

- 未重跑正式计时、未启动 LFZ（遵守“不重跑正式计时”）；复算只读 JSON。
- 未重构建候选 exe 与源码的确定性映射（由 tooling 构建证据覆盖）。
- 无法 OS 级独立监测每次 5 s settle 与 15 s timeout 的落实（仅能由脚本源码 + diff 证明逻辑未改；与 T13 历史审计同一局限）。
- 无法密码学证明窗口文件“创世”未被人工编辑；仅给结构/流程一致性证据。
- 仅 Windows 同宿主、默认 affinity；未测峰值 RSS（协议本身不测）。
- 结论限候选 02、本机、原 19 项协议、本窗口；任何候选/机器/协议变化须另开窗口。
- 与 T30 CSV 正式窗口（`window-20261203-04`）无样本混用；本审计不评价 CSV 窗口。

---

## 10. 证据文件

- 本报告：`docs/reports/T30-R304-audit.md`
- 独立脚本 + 日志：`Temp/t30-r304-audit/recompute.py`、`Temp/t30-r304-audit/recompute.log`
- 被审证据：`benchmarks/t30/results/R304-20261203/{window.json,preflight.json,assessment.json}`、`benchmarks/t30/r304_run_frozen.py`、`Temp/T30-r304/frozen/**`、候选 `Temp/T30/functional-candidate-02/{lfz.exe,source-manifest.json}`。
