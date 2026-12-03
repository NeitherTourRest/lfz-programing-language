# T30 候选 02 — 原 R304 复验报告（独立窗口）

> 执行者：perf-engineer ｜ 窗口：`R304-20261203` ｜ 状态：**原 19 项绝对门槛 19/19 PASS，0 FAIL，0 ENVIRONMENT_INDETERMINATE；struct_ops 8000 的 30% 降时目标 PASS。**
> 这是作者自测的完整窗口，**不是独立验收**。按原 T13/R304 协议，assessment 仍标记 `R304: REQUIRES_INDEPENDENT_REVIEW`；最终关闭/验收由 verifier 独立复算决定。
> 范围：仅原 R304 协议；未使用 T30 CSV 窗口任何样本，未跑学生，未构建，未改 `src/tests/spec/需求/看板`，未提交/委派。

## 1. 结论摘要

| 项 | 结果 |
|---|---|
| 窗口 ID | `R304-20261203` |
| 候选 | `Temp/T30/functional-candidate-02/lfz.exe`，1,209,344 B，SHA-256 `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194` |
| 原 19 项绝对门槛 | **PASS 19 / FAIL 0 / ENVIRONMENT_INDETERMINATE 0** |
| struct_ops 8000 | 新候选 **17.9315 ms**；原 before **89.4598 ms**；下降 **79.9558%**；原“至少降 30%”对应上限 62.62186 ms → **PASS** |
| 样本完整性 | 19 项 × old/t12/new × (2 预热 + 7 正式) + 9 个能力 × 2 标签 × 9 + dist 探针 9 = **532 正式 + 152 预热**；全部 exit 0、stdout 符合 oracle、stderr 0 B |
| 源码/候选完整性 | 窗口前后 `source_hashes` 一致；候选 SHA 前后一致；候选中途未被替换 |
| R304 状态 | 原协议 assessment：`REQUIRES_INDEPENDENT_REVIEW`；**作者不宣称独立验收通过或 R304 已关闭** |
| 与旧基线 | 19 项全部在原固定绝对线内；但**并非每项都快于 old/t12**（见 §5），绝对线通过不等于所有负载改善 |

## 2. 原协议与冻结输入

本窗口使用 `benchmarks/t13/protocol.json`（`T13-single-candidate-dual-baseline-v1`，19 项）及 `benchmarks/t13/run.py` 的冻结逻辑：

| 项 | 冻结值/实测 |
|---|---|
| protocol SHA-256 | `74934A4EBC1F2ECA5A6EA00E8D6E1C39ED5A4DE5315A6CB8524D076D84C9F1BB` |
| 组序 | 原 19 项顺序；每项 label 块按 case index mod 3 旋转 `old/t12/new` |
| 预热/正式 | 每 label 每 item **2 预热 + 7 正式** |
| settle | 每次复制 subject 后 **5 秒** |
| 超时 | 每进程 **15 秒** |
| 时钟 | `perf_counter_ns`，整进程 wall（启动+解析+求值+输出+退出） |
| 判定 | `new <= original_fixed_limit_ms` → PASS；否则 contemporaneous `old` 也超线 → ENVIRONMENT_INDETERMINATE；否则 FAIL |
| struct 目标 | `new <= original_before_ms × 0.7`（原 before 89.4598 ms → 上限 62.62186 ms） |
| 基线 old | `Temp/t12-perf/lfz-before.exe`，766,464 B，`149B184E…D5AB` |
| 基线 t12 | `Temp/t13-perf/lfz-t12.exe`，759,808 B，`47ED2BFE…261F` |
| 新候选 | 候选 02，1,209,344 B，`E7C2CD40…A8194` |

### 2.1 冻结 t12 输入的路径处理（必须披露）

当前 worktree 的 `benchmarks/t12/process_measure.py`、`before.json`、`before-small.json` 字节与 `protocol.json` 中冻结 SHA **不一致**（当前 worktree 版本不是 T13 冻结原字节）。我没有修改/覆盖这些历史文件，而是：

1. 从父项目只读复制协议要求的原字节到本项目：
   - `Temp/T30-r304/frozen/benchmarks/t12/process_measure.py` → SHA `ce7eacd7…01bf4`（与协议一致）
   - `Temp/T30-r304/frozen/benchmarks/t12/results/before.json` → SHA `ee650be0…d396`（与协议一致）
   - `Temp/T30-r304/frozen/benchmarks/t12/results/before-small.json` → SHA `b85707fe…d334d3`（与协议一致）
2. 把两条冻结基线复制到协议路径：
   - `Temp/t12-perf/lfz-before.exe`（766,464 B，SHA `149B184E…D5AB`）
   - `Temp/t13-perf/lfz-t12.exe`（759,808 B，SHA `47ED2BFE…261F`）
3. 使用 `benchmarks/t13/run.py` 的**逐字副本** `benchmarks/t30/r304_run_frozen.py`，仅改三处路径常量：冻结 t12 输入目录、临时目录、protocol 输入断言 base。阈值、19 项、组序、预热/正式轮、5s settle、15s timeout、标签旋转、能力组与 dist 探针**均未改**。副本 SHA `fceef2ba…ef64`；`git diff --no-index` 显示只有这三处路径差异。

因此本窗口是原协议逻辑 + 原冻结基线字节；路径改写不改变门槛或数据口径。R304 原协议本身**没有 Python 侧**；`old`/`t12` 都是 LFZ 历史基线，CSV 窗口的 Python 对照不进入本报告。

## 3. 方法与原始证据

- 每项 `/ 每个 label`：复制基线/新候选为 `Temp/T30-r304/perf/subject.exe`，等 5 秒，跑 2 预热 + 7 正式；每个进程前再次断言 subject SHA 未变。
- 每样本记录：`phase`、`index`、`sha256`、`elapsed_ms`、`user_ms`、`kernel_ms`、`exit`、`stdout`、`stderr`。
- 19 个主项按原 oracle 逐字节检查 stdout；9 个 T12 JSON/CLI 能力组（`json_parse`/`json_stringify` × 2000/4000/8000、`cli_eval`/`cli_stdin`/`cli_argv`）按原 oracle 检查；额外跑 `numeric_loop 500000` 的 dist 路径探针。
- 原始窗口：`benchmarks/t30/results/R304-20261203/window.json`，401,437 B，SHA-256 `9D9318943E221A0E83BAACC657B6F3BBF7C63D940FB70FDCBE9E00A7D247131A`。
- 零启动预检：`preflight.json`，2,870 B，SHA-256 `F577A9F9E119512C422173527288E8F68106E199EC1B853C5AD98E18D5A1BCD1`；记录 protocol/三哈希/source_hashes/affinity，`timing_performed=false`。
- 复算：用冻结 `benchmarks/t13/assess.py` 的只读逻辑（不启动 LFZ）对 window 重算，输出 `assessment.json`，SHA-256 `97FFB42ED9DCB63B51175B83FFB24F68339C655F3EE4FC61EE5C4845AC571955`，状态 `RECOMPUTATION_PASS`。
- 环境：Windows 11 build 10.0.26200；CPU `Intel64 Family 6 Model 183 Stepping 1, GenuineIntel`；24 逻辑 CPU；Python 3.13.9（Anaconda，`D:\app\ANACONDA\python.exe`）；affinity 默认 mask `16777215`，未绑核；`source_hashes`（23 个 `src/*.rs` + `Cargo.toml` + `Cargo.lock` = 25 项）窗口前后一致。
- 候选 02 的 28 项源码 manifest 与当前 `src/Cargo` 逐字节一致（本任务独立重算 28/28），候选 SHA 窗口前后不变。

## 4. 19 项数据（wall 中位 ms；min–max 为 new 的 7 个正式样本）

`net = new_median - new_noop_median`；`启动占比 = new_noop_median / new_median`。new_noop 中位 = **10.9574 ms**。old/t12 的 noop 中位分别为 9.2892 / 10.4964 ms；净时仅作辅助，原判定用整进程 wall 绝对线。

| # | 项 | n | old 中位 | t12 中位 | **new 中位** | new min–max | 原上限 | new 净时 | 启动占比 | new/old | new/t12 | 状态 |
|---:|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|---|
| 1 | noop | 0 | 9.2892 | 10.4964 | **10.9574** | 10.2402–11.1193 | 16.3070 | 0.0000 | — | 1.1796 | 1.0439 | PASS |
| 2 | numeric_loop | 10000 | 12.0319 | 13.8868 | **12.9629** | 12.1676–13.6093 | 17.9676 | 2.0055 | 84.5% | 1.0774 | 0.9335 | PASS |
| 3 | numeric_loop | 100000 | 28.3187 | 25.9397 | **35.3770** | 33.0778–37.5602 | 38.7785 | 24.4196 | 31.0% | 1.2492 | 1.3638 | PASS |
| 4 | numeric_loop | 500000 | 106.4019 | 92.4127 | **97.3698** | 93.8993–102.0654 | 131.4968 | 86.4124 | 11.3% | 0.9151 | 1.0536 | PASS |
| 5 | array_builtins | 1000 | 10.8043 | 11.1983 | **11.1328** | 10.3228–11.7817 | 17.2102 | 0.1754 | 98.4% | 1.0304 | 0.9942 | PASS |
| 6 | array_builtins | 10000 | 15.9594 | 16.2455 | **14.5649** | 13.9843–15.5515 | 22.7717 | 3.6075 | 75.2% | 0.9126 | 0.8965 | PASS |
| 7 | array_builtins | 50000 | 39.4404 | 38.9708 | **24.8696** | 24.1997–26.1423 | 52.3058 | 13.9122 | 44.1% | 0.6306 | 0.6382 | PASS |
| 8 | struct_ops | 2000 | 16.1048 | 13.7224 | **12.6448** | 12.3854–13.0949 | 22.4452 | 1.6874 | 86.7% | 0.7852 | 0.9215 | PASS |
| 9 | struct_ops | 4000 | 32.9265 | 14.6861 | **14.3739** | 13.0683–15.8429 | 37.8704 | 3.4165 | 76.2% | 0.4365 | 0.9787 | PASS |
| 10 | struct_ops | 8000 | 99.9417 | 19.1157 | **17.9315** | 17.0003–19.2300 | 107.3518 | 6.9741 | 61.1% | 0.1794 | 0.9381 | PASS |
| 11 | string_ops | 2000 | 30.7311 | 30.6530 | **12.6561** | 11.4038–12.8995 | 28.9022 | 1.6987 | 86.6% | 0.4118 | 0.4129 | PASS |
| 12 | string_ops | 4000 | 80.7859 | 88.7443 | **16.0418** | 13.7291–21.9848 | 101.9045 | 5.0844 | 68.3% | 0.1986 | 0.1808 | PASS |
| 13 | string_ops | 8000 | 203.4141 | 199.9214 | **25.0898** | 18.0308–33.4036 | 236.3527 | 14.1324 | 43.7% | 0.1233 | 0.1255 | PASS |
| 14 | string_map | 2000 | 12.1267 | 15.2090 | **12.7534** | 11.6831–13.7747 | 17.5219 | 1.7960 | 85.9% | 1.0517 | 0.8385 | PASS |
| 15 | string_map | 4000 | 13.9191 | 13.7748 | **13.0105** | 12.1141–13.2047 | 23.0626 | 2.0531 | 84.2% | 0.9347 | 0.9445 | PASS |
| 16 | string_map | 8000 | 17.6768 | 18.7894 | **16.5756** | 15.9092–30.1373 | 22.5214 | 5.6182 | 66.1% | 0.9377 | 0.8822 | PASS |
| 17 | struct_small | 4 | 13.9459 | 15.2740 | **16.3449** | 14.5021–16.7878 | 18.7462 | 5.3875 | 67.0% | 1.1720 | 1.0701 | PASS |
| 18 | struct_small | 16 | 22.9669 | 28.1770 | **25.4867** | 24.0706–27.9258 | 34.6339 | 14.5293 | 43.0% | 1.1097 | 0.9045 | PASS |
| 19 | struct_small | 64 | 68.6870 | 74.6075 | **62.6897** | 61.1181–68.2663 | 78.3107 | 51.7323 | 17.5% | 0.9127 | 0.8403 | PASS |

### 4.1 struct_ops 8000 原目标

- 原 before：**89.4598 ms**
- 30% 降时目标上限：**62.62186 ms**
- 候选 02：**17.9315 ms**
- 降幅：**79.9558%** → **PASS**
- 与 T29 的 15.2285 ms 不是同一窗口/同一候选，不能混用；本窗口只证明候选 02 在本机原协议下达标。

### 4.2 能力组（非 19 门禁，描述性）

| 能力 | n | t12 中位 | new 中位 | new/t12 |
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

能力组全部输出正确；它们不计入 19 项绝对门槛。`dist` 路径探针（numeric_loop 500000）中位 **99.8133 ms**，也输出正确。

## 5. 与旧基线比较（诚实披露）

- 19 项绝对线全部通过；但**不是所有项都快于 old/t12**。例如：
  - `noop`：new 10.9574 ms，old 9.2892 / t12 10.4964，new 比 old 慢 17.96%，比 t12 慢 4.39%；仍在原上限 16.3070 ms 内。
  - `numeric_loop 100000`：new 35.3770 ms，old 28.3187 / t12 25.9397，new 比 old 慢 24.92%、比 t12 慢 36.38%；原上限 38.7785 ms，仍 PASS。这是本窗口最明显的成对回归，不能因绝对线通过而隐藏。
  - `struct_small 4`：new 16.3449 ms，old 13.9459 / t12 15.2740，new 比两者慢；上限 18.7462 ms，仍 PASS。
  - `numeric_loop 10000`、`array_builtins 1000`、`string_map 2000`、`struct_small 16` 也出现 new 比 old 慢（但有的比 t12 快/慢不一）；表中 new/old、new/t12 已逐项给出。
- 显著改善项：`string_ops` 三档（new/old 0.41/0.20/0.12）、`struct_ops` 四/八千（new/old 0.44/0.18）、`array_builtins 50000`（0.63）等；这些是候选 02 相对旧基线的实际优势。
- 绝对门槛是原协议的唯一 PASS/FAIL 判据；成对比值是描述性的，不能用来重设阈值或择优。原 `decision` 规则未改。

## 6. 完整性与验证状态

- `window.json` 状态 `completed`；`assessment.json` 状态 `RECOMPUTATION_PASS`；`absolute_counts = {PASS:19, ENVIRONMENT_INDETERMINATE:0, FAIL:0}`；`struct8_original_30pct_target_pass=true`；`all_outputs_correct=true`；`sources_unchanged_in_window=true`；`R304=REQUIRES_INDEPENDENT_REVIEW`。
- 532 正式 + 152 预热样本逐项检查：index/phase/sha/exit/stdout 正确；全部 684 样本 exit 0、stderr 0 B；`source_hashes == end_source_hashes`；候选 SHA 未变。
- 本窗口**没有** FAIL/ENVIRONMENT_INDETERMINATE 需要保留；所有原始样本都在 `window.json`，未删除、未重试、未择优。
- **独立复算仍待 verifier**：本报告是作者自测，不能自称独立验收通过，也不能据此宣布 R304 正式关闭。原协议要求独立复核 684 条记录、阈值、基线与源码不变性。

## 7. 复现命令（项目根目录）

```powershell
$cand = 'Temp/T30/functional-candidate-02/lfz.exe'
$sha  = 'E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194'

# 预检（零启动；本窗口 preflight.json 已保存）
python -B benchmarks/t30/r304_run_frozen.py `
  --new-binary $cand --expected-new-sha $sha `
  --output benchmarks/t30/results/R304-20261203/window.json --preflight

# 唯一完整窗口（会拒绝已存在的 output；新窗口须换新目录）
python -B benchmarks/t30/r304_run_frozen.py `
  --new-binary $cand --expected-new-sha $sha `
  --output benchmarks/t30/results/R304-20261203/window.json

# 只读重算（不启动 LFZ；输出 assessment 必须为新路径）
python -B -c "import importlib.util,sys; from pathlib import Path; root=Path('.').resolve(); spec=importlib.util.spec_from_file_location('a',root/'benchmarks/t13/assess.py'); a=importlib.util.module_from_spec(spec); spec.loader.exec_module(a); a.RAW=root/'benchmarks/t30/results/R304-20261203/window.json'; sys.argv=['assess.py','--output',str(root/'benchmarks/t30/results/R304-20261203/assessment.json')]; a.main()"
```

## 8. 变更、边界与未覆盖

- 新增：`benchmarks/t30/r304_run_frozen.py`（原 run.py 路径改写副本）、`Temp/T30-r304/frozen/**`、`Temp/t12-perf/lfz-before.exe`、`Temp/t13-perf/lfz-t12.exe`、`benchmarks/t30/results/R304-20261203/{preflight.json,window.json,assessment.json}`、本报告。
- 未改：`src/`、`tests/`、`docs/spec/`、需求、看板、历史 `benchmarks/t12`/`t13` 原文件、T29/T28 证据；未构建、未提交、未委派；未跑学生/CSV 正式窗口。
- 仅 Windows 同宿主；默认 affinity（mask 16777215），未绑核；整进程 wall 含启动/解析/IO/执行；原始协议未测峰值 RSS；CPU user/kernel 可能对短任务量化到 0，不作为门槛。
- 结论限本候选、本机、原 19 项协议、本窗口；任何候选/机器/协议变化须另开窗口。R304 的最终独立结论由 verifier 给出。
