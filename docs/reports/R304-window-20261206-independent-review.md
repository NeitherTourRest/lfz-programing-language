# R304 独占窗口（2026-12-06，重建基线）— 独立复核报告

> 复核者：verifier ｜ 日期：2026-12-06 ｜ 性质：**独立复核（只验证、不修复；不重跑窗口、不改任何输入）**
> 复核对象：`docs/reports/R304-window-20261206.md`（作者 perf-engineer 的窗口报告）
> 复核依据：`benchmarks/t13/protocol.json`（冻结）、`benchmarks/t13/protocol-addendum-20261206.json`、`Temp/perf-20261206/r304/window.json` 原始样本
> 输入复核前后 SHA 均未变（见 §2、§11）；本次未修改 protocol / addendum / 运行副本 / 窗口数据 / 作者报告。

---

## 0. 结论摘要

| 项 | 独立结论 |
|---|---|
| 独立复算一致性 | **一致**：19 项每组 2 预热 + 7 正式、每组中位数、阈值比较、ENV 规则、684 样本全部可独立复现 |
| 19 项判定 | **18 PASS / 0 ENVIRONMENT_INDETERMINATE / 1 FAIL**，与作者一致 |
| 唯一 FAIL | `numeric_loop 10000`：new **18.6215 ms** > 线 **17.9676 ms**；contemporaneous old **17.4404 ms** ≤ 线 → 按原规则判 **FAIL，不是 ENV**（规则应用正确） |
| 样本完整性 | **532 正式 + 152 预热 = 684**；独立核对 **0** 条 exit≠0、**0** 条 stdout≠oracle |
| `struct_ops 8000` 30% 目标 | new **22.5382 ms** ≤ **62.62186 ms**（before 89.4598×0.7）→ 目标 PASS，降 **74.8063%** |
| 协议不变性 | 运行副本相对冻结运行器**仅 2 处 diff**；嵌入协议的 19 项/阈值/组序/2+7/5 s/15 s/判定/冻结输入与 protocol.json **仅 baselines 4 个字段不同** |
| 重建基线合理性 | 版本/源码提交/工具链/冒烟 57/57 全部核实；原 SHA 不可恢复声明在可独立检查的范围内成立 |
| quiet 门禁 | CPU **20.5163% < 30%**；重建 old noop 中位 **15.1801 ms ≤ 16.3071 ms** → 门禁成立（口径为重建 old，已如实披露） |
| 口径合规 | 明确「重建基线窗、不与历史 A/B 混算、R304 仍 OPEN、不写本窗 PASS」；单窗、无重跑/挑样本迹象 |
| 缺陷单 | **0**（无高/中/低缺陷；5 项非阻塞观察见 §7） |
| **总体** | **独立复算一致。R304 仍 OPEN（18/19）。** 本窗可作为「重建基线下的完整数据」采用，但不得据此关闭 R304 或宣称 19/19。 |

---

## 1. 独立方法与边界

- **只读复核**：未重跑窗口，未改 protocol/addendum/运行副本/窗口数据/作者报告，未提交、未委派。
- **一次复核脚本**（临时，不入交付物）：`Temp/verifier-r304-20261206/recompute.py`，直接从 `window.json` 的原始 `samples`（`runs` + `warmup_runs`）重算每组样本数、中位数、阈值判定与 ENV 规则；不复制作者 summary。
- **程序化 diff**：对 `window.json.protocol`（嵌入的协议副本）与 `protocol.json` 做递归逐字段 diff；对运行副本与冻结运行器做 `git diff --no-index`。
- **独立抽查**：亲自执行两枚重建基线与候选的 `--version` 与一例 `numeric_loop 10000` 冒烟；核对 worktree HEAD、工具链版本、tag 注解、git 全历史二进制对象、项目内精确大小搜索、quiet 原始样本。
- **未做**：未在 GitHub 网页侧做二进制搜索（本机无法可靠检索 GitHub 附件）；改用「21 个 ref 的可达对象中 `.exe`=0 + `dist/archive` 仅 T29/v1.4.0」作为等价证据（见 §3.5）。

---

## 2. 协议不变性（独立 diff 证据）

### 2.1 关键文件 SHA（复核时实算，与作者报告一致）

| 文件 | 字节 | SHA-256（实算） | 作者报告值 |
|---|---:|---|---|
| `benchmarks/t13/protocol.json` | — | `74934A4EBC1F2ECA5A6EA00E8D6E1C39ED5A4DE5315A6CB8524D076D84C9F1BB` | `74934A4E…F1BB` ✓ |
| `benchmarks/t13/protocol-addendum-20261206.json` | 4,927 | `9C7AAC30EE7F68923F6A5330CA9479021B77BA8FA0B5FD5CFA3F0EB931A783F4` | `9C7AAC30…83F4` ✓ |
| `benchmarks/t30/r304_run_rebuilt.py` | 14,454 | `F751740DDA854325B113A37FDEE78B4E44557DE31734C5B94AF9E256A4516262` | `F751740D…6262` ✓ |
| `Temp/perf-20261206/r304/window.json` | 401,381 | `3379B44B75A86906FDE4DF74B50AADFA12F900CD90DFDB82CBF7B0F009CBFA6A` | `3379B44B…FA6A` ✓ |

`protocol.json` 未被修改：`git status` 无该文件变更，SHA 等于冻结值。

### 2.2 运行副本 vs 冻结运行器：仅 2 处 diff

```
$ git -c core.whitespace=cr-at-eol diff --no-index benchmarks/t30/r304_run_frozen.py benchmarks/t30/r304_run_rebuilt.py
 benchmarks/t30/{r304_run_frozen.py => r304_run_rebuilt.py} | 10 +++++++++-
 1 file changed, 9 insertions(+), 1 deletion(-)
```

- **hunk 1**（`@@ -101,6 +101,14 @@`）：读 `protocol.json` 后，断言 addendum 的 `protocol_sha256` 等于当前协议 SHA，并用 addendum 的 `rebuilt_baselines` **仅覆盖 `protocol['baselines']` 的 path/sha256**。
- **hunk 2**（`@@ -122,7 +130,7 @@`）：`preflight` 字典新增 `baseline_addendum` 的 path/sha256 记录。

**未出现**任何对 `cases`、`original_fixed_limit_ms`、`original_before_ms`、`warmup_runs_per_label_case`、`formal_runs_per_label_case`、`settle_after_copy_seconds`、`timeout_seconds`、`label_order`、`case_order`、`anomaly_policy`、`decision`、`original_baseline_files`、`supporting_scripts` 的写入。与作者 §4 声明一致。

### 2.3 嵌入协议 vs protocol.json：仅 baselines 4 个字段不同

对 `window.json.protocol`（运行时实际使用的协议对象）与 `protocol.json` 递归 diff，输出仅 4 条，全部是重建基线绑定：

```
DIFF /baselines/old/path    : Temp/t12-perf/lfz-before.exe  -> Temp/r304-baselines-rebuild/old/lfz.exe
DIFF /baselines/old/sha256  : 149b184e…d5ab -> 8606fbf0…35bc
DIFF /baselines/t12/path    : Temp/t13-perf/lfz-t12.exe     -> Temp/r304-baselines-rebuild/t12/lfz.exe
DIFF /baselines/t12/sha256  : 47ed2bfe…261f -> 547a94bd…a73a
diff count = 4
```

即：**19 个 case 的 `original_before_ms` / `original_fixed_limit_ms` 逐字段相等**，2+7、5 s、15 s、组序、判定规则、冻结输入哈希均未变。

### 2.4 addendum 的「阈值」字段

- addendum 的 `unchanged.thresholds` 是**文字声明**（"all 19 original_fixed_limit_ms unchanged; struct_ops 8000 before*0.7 target unchanged"），并未重新列出 19 个数值数组，因此不存在「addendum 数值数组 vs 协议数值数组」可直接 diff 的对象。
- 等价的**程序化验证**更强：运行器代码只覆盖 `protocol['baselines']`，从不写阈值；且 `window.json.protocol` 的 19 个阈值与 `protocol.json` 逐字段相等（§2.3，diff=4 且无阈值项）。→ **阈值未被改动，PASS**。
- 观察：addendum 的 `unchanged.decision` 是精简改写（省略了原协议 "struct8 ≥30% goal remains; both paired ratios always reported"），属文字精度问题，无功能影响（运行器不读取 addendum 的 decision）。见 §7 O-2。

---

## 3. 基线重建合理性

### 3.1 版本与源码提交（实跑）

| 基线 | `--version`（实跑） | 字节 | SHA-256（实算） | 源码 worktree HEAD | tag |
|---|---|---:|---|---|---|
| old | `lfz 1.0.1`（exit 0） | 732,672 | `8606FBF092B1B9C065E9B2D7C258751F92D2CB15DCB6D846DEEEABC02F0C35BC` | `53e6d88aeb2467f04e0118ee408459eaf86f3a5c` | `v1.3.0`（tag 对象 `39d17f3a…`，peel → `53e6d88`） |
| t12 | `lfz 1.4.0`（exit 0） | 739,840 | `547A94BD3597733CF98B39ACC75DFE9F484A1CE8EB627994103249233FFCA73A` | `9fe5e401ad4cfa7d623ec1e872558165027a9e48` | T12 最终提交 |
| new | `lfz 2.0.0`（exit 0） | 1,488,384 | `7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39` | — | dist |

两侧 worktree 为 detached HEAD、`git status --short` 为空（干净）；`Cargo.toml` 版本分别为 `1.0.1` / `1.4.0`，与 `--version` 一致。

### 3.2 工具链（实跑）

```
rustc 1.98.1 (48a229cea 2026-09-01)
cargo 1.98.1 (797e8a9bc 2026-08-05)
```
位于 `Temp/rust-toolchain/.rustup/toolchains/1.98.1-x86_64-pc-windows-msvc`，与 addendum 记录一致。

### 3.3 源码提交对应性（强证据）

`v1.3.0` 的 **tag 注解本身**冻结了原 old 基线的 SHA：

```
$ git cat-file -p v1.3.0
object 53e6d88aeb2467f04e0118ee408459eaf86f3a5c
type commit
tag v1.3.0
…
… 解释器版本仍为 1.0.1，冻结 SHA256 149B184E442FFBF250590431FA0AEFFAB401EAC526FAF60B4B435F620725D5AB …
```

即源码提交 `53e6d88`（v1.3.0）正是记录中对应 `149B184E…D5AB` 的发布基线。重建 `--version=1.0.1` 与 `T11-v11-release-evidence/artifact.json`（`766,464 B` / `149B184E…` / `lfz 1.0.1`）吻合。

### 3.4 冒烟 57/57 与独立抽查

- `Temp/perf-20261206/r304/smoke.json`（9,970 B，SHA `7BFF3415…F11E`）独立解析：`rows=57`、`all_ok=true`、`failures=[]`；57 = 19 案例 × 3 标签。
- 独立实跑 `numeric_loop 10000`（协议第 2 例源）：

```
old : RESULT total=50005000  (exit 0)
t12 : RESULT total=50005000  (exit 0)
new : RESULT total=50005000  (exit 0)
```
输出与协议 oracle 一致，三枚二进制均可正常执行。

### 3.5 原 SHA「不可恢复」声明（独立抽查）

| 检查 | 结果 |
|---|---|
| 协议路径 `Temp/t12-perf/lfz-before.exe`、`Temp/t13-perf/lfz-t12.exe` | 不存在，父目录亦不存在 |
| 项目内精确大小 766,464 / 759,808 B 搜索 | **0 命中**（`Temp` 与全项目） |
| `D:\XUE` 精确大小 766,464 / 759,808 B 搜索 | **0 命中** |
| `git rev-list --objects --all` 中 `.exe` | **0**（21 个 ref；`.bin` 证据文件不算二进制交付物） |
| `dist/archive` | 仅 `lfz-t29.exe`（1,137,664 / `F0D483F7…`）与 `lfz-v1.4.0.exe`（1,209,344 / `E7C2CD40…`），均非 old/t12 |

在可独立检查的范围内，原 old/t12 二进制不可恢复成立。GitHub 侧以「所有可达 ref 无 `.exe`」作为等价证据（见 §1 边界）。

### 3.6 重建未「强行凑字节」

- old：`target-old/release/lfz.exe` SHA = `8606FBF0…35BC`（= 交付副本）；LF 源码版 `target-old-lf/release/lfz.exe` = `7CF7C1388DC3FA025630129CED27FD5CFE55648E99C20797D2F19983D9D5A1DF`（作者 §3 记录值），仍不等于 766,464 → 未凑字节，如实记录。
- t12：`target-t12/release/lfz.exe` = `547A94BD…A73A`（= 交付副本）。
- 结论：重建二进制与协议原 SHA 不同，属**已披露的等价性限制**，不是原基线字节。

---

## 4. 独立复算窗口数据（数字 vs 作者对照）

### 4.1 每组样本数与中位数（独立重算，未复制作者 summary）

- 全部 19 项 × 3 标签：每组 **7 formal + 2 warmup**，无一例外。
- 下表「独立中位」由 `window.json` 的 `runs[].elapsed_ms` 用 `statistics.median` 重算；「作者」为报告 §6 / `table19.md` 值；两者差均 < 0.0001 ms（作者按 4 位小数显示）。

| # | item | n | old | t12 | new（独立） | 线 | 判定（重算） | 与作者 |
|---:|---|---:|---:|---:|---:|---:|:--:|:--:|
| 1 | noop | 0 | 14.4757 | 14.6982 | 15.4016 | 16.3070 | PASS | ✓ |
| 2 | numeric_loop | 10000 | 17.4404 | 17.1745 | **18.6215** | 17.9676 | **FAIL** | ✓ |
| 3 | numeric_loop | 100000 | 31.1811 | 27.0725 | 32.5690 | 38.7785 | PASS | ✓ |
| 4 | numeric_loop | 500000 | 99.7984 | 76.4490 | 102.4328 | 131.4968 | PASS | ✓ |
| 5 | array_builtins | 1000 | 12.8983 | 13.5228 | 13.1109 | 17.2102 | PASS | ✓ |
| 6 | array_builtins | 10000 | 16.9338 | 17.0822 | 16.4366 | 22.7717 | PASS | ✓ |
| 7 | array_builtins | 50000 | 41.0458 | 40.0964 | 28.6526 | 52.3058 | PASS | ✓ |
| 8 | struct_ops | 2000 | 16.8636 | 14.1956 | 16.0843 | 22.4452 | PASS | ✓ |
| 9 | struct_ops | 4000 | 32.3678 | 16.7414 | 15.8951 | 37.8704 | PASS | ✓ |
| 10 | struct_ops | 8000 | 98.2641 | 19.6831 | 22.5382 | 107.3518 | PASS | ✓ |
| 11 | string_ops | 2000 | 30.5521 | 27.6104 | 13.6789 | 28.9022 | PASS | ✓ |
| 12 | string_ops | 4000 | 82.9151 | 95.4100 | 15.9574 | 101.9045 | PASS | ✓ |
| 13 | string_ops | 8000 | 197.8492 | 218.7903 | 20.2334 | 236.3527 | PASS | ✓ |
| 14 | string_map | 2000 | 14.4931 | 14.7415 | 14.2377 | 17.5219 | PASS | ✓ |
| 15 | string_map | 4000 | 14.8454 | 15.3552 | 14.6406 | 23.0626 | PASS | ✓ |
| 16 | string_map | 8000 | 18.7962 | 19.3309 | 18.3405 | 22.5214 | PASS | ✓ |
| 17 | struct_small | 4 | 15.7357 | 18.3529 | 18.5655 | 18.7462 | PASS | ✓ |
| 18 | struct_small | 16 | 27.2284 | 28.0955 | 27.7110 | 34.6339 | PASS | ✓ |
| 19 | struct_small | 64 | 72.7827 | 76.5164 | 67.6499 | 78.3107 | PASS | ✓ |

**独立计数：PASS=18，ENV=0，FAIL=1** —— 与作者一致。`window.json.assessment.absolute_counts` 亦为 `{PASS:18, ENVIRONMENT_INDETERMINATE:0, FAIL:1}`。

### 4.2 唯一 FAIL 的规则应用（重点核）

`numeric_loop 10000`：
- new 7 个正式样本：`[18.4640, 18.0656, 23.1085, 18.0335, 18.6215, 18.9566, 18.6739]` → 中位 **18.6215**，**全部 > 17.9676**。
- old 7 个正式样本：`[16.6650, 17.5078, 17.8978, 17.3989, 15.3267, 18.6930, 17.4404]` → 中位 **17.4404**，**≤ 17.9676**。
- 原规则：`new<=线 → PASS；否则 contemporaneous old >线 → ENV；否则 FAIL`。
- 独立重算：new 超线且 old 未超线 → **FAIL**。作者 §1/§9/§10 的判定与理由**完全正确**，未把 FAIL 偷改成 ENV。

### 4.3 样本完整性与 oracle

- 主 19 项：399 formal + 114 warmup；能力组：126 formal + 36 warmup；dist 探针：7 formal + 2 warmup。
- **合计 532 formal + 152 warmup = 684**。
- 独立逐样本检查：**exit≠0 = 0 条；stdout（归一 `\r\n→\n`）≠ expected_stdout = 0 条**。
- `window.json`：`status=completed`、`source_hashes == end_source_hashes`（25 项：23 `src/*.rs` + `Cargo.toml` + `Cargo.lock`）、`protocol_sha256` 等于实算、候选 `new` SHA `7088DB02…BD39` 等于当前 `dist/lfz.exe` 实算。

### 4.4 目标与能力组

- `struct_ops 8000`：new 22.5382 ≤ `89.4598 × 0.7 = 62.62186` → **目标 PASS，降 74.8063%**（独立重算一致）。
- 能力组 9 项（json_parse/stringify × 2000/4000/8000、cli_eval/stdin/argv）：仅 t12/new 两侧，162 样本全部 exit0/oracle；中位与作者 §7 一致（如 json_parse 8000：t12 65.156 / new 68.060）。
- dist 路径探针 `numeric_loop 500000`：`dist/lfz.exe` 直跑，中位 **105.8144**，min-max 100.4208–112.1943，7+2 样本全部正确 —— 与作者 105.814 一致。

---

## 5. quiet 门禁（授权口径）

`Temp/perf-20261206/r304/quiet/quiet-r01.json`（1,320 B，SHA `EAF83326…F302`）独立解析：

| 项 | 值 | 阈值 | 结论 |
|---|---:|---:|---|
| `system_cpu_percent_over_500ms` | 20.516304347826086 | < 30 | 通过 |
| 重建 old noop 正式样本中位 | 15.1801 | ≤ 16.3071 | 通过 |
| `ready` | true | — | — |
| `old_sha256` | `8606FBF0…35BC`（= 重建 old） | — | 口径一致 |

- 重建 old 的 7 个正式样本 `[15.1801, 15.8807, 16.1362, 14.6128, 14.1945, 14.9128, 15.3753]`，中位=15.1801，独立复算一致。
- 该门禁测的是**重建 old**，原 old 不可用；报告 §3/§5 已如实标注，符合授权口径。
- 说明：quiet 的 old noop 中位 15.1801 与窗口内 `noop` old 中位 14.4757 不同，因二者为不同时刻的独立测量（quiet 于窗口开始前约 33 s），不构成矛盾。

---

## 6. 口径合规与窗口真实性

| 合规点 | 证据 | 结论 |
|---|---|---|
| 明确「重建基线窗」 | 标题、§1、§3；addendum `window_separation` | ✓ |
| 与历史 A/B 不混算 | §8「基线不同，不混算」；§9 明确 new/old、new/t12 只在本窗内部有效 | ✓ |
| R304 仍 OPEN | §1「R304 状态 OPEN」；§10「不能写本窗 PASS，也不能关闭 R304」；`assessment.R304=OPEN` | ✓ |
| 不宣称本窗 PASS | §10 明示；`all_19_absolute_pass=false` | ✓ |
| 单窗、无重跑/挑样本 | `Temp/perf-20261206/r304/` 仅一份 `window.json`；`window-run.log` 单窗；运行器 `out.exists()` 拒绝覆盖；`facts.json` 记录 BLOCKED 时 `timing_samples=0`（早于计时，非废窗） | ✓ |
| 失败样本保留 | `numeric_loop 10000` 的 7 formal + 2 warmup 原样在 `window.json`；无替换/剔除 | ✓ |
| 行尾检查 | `git -c core.whitespace=cr-at-eol diff --check` → **exit 0**（仅 CRLF 提示，无空白错误） | ✓ |

补充：窗口时间戳 `timestamp_utc=2026-12-06T15:40:55Z` → `finished_utc=15:47:40Z`，约 405 s；57 组×5 s settle=285 s + 能力组×5 s=45 s + 探针 5 s + 运行耗时，量级自洽，无跳过 settle 迹象。

---

## 7. 非阻塞观察（不构成缺陷）

- **O-1｜作者报告 SHA 与任务书不一致（需 team-lead 重钉）**：任务书给出的作者报告 SHA 为 `8BADE1A1…24AF`，而当前 `docs/reports/R304-window-20261206.md` 实算为 `B8E69F151CBFA8E58E7289CD9928914E735FE48D430CB2EB85EBA34B0138F369`（17,992 B）。perf-engineer `JOURNAL.md:181` 显示该文件曾处于「19/19 NOT_RUN（尚未开窗）」版本，`STATUS.md`/`JOURNAL.md:185` 记录 23:48 更新为「18/19 完成」版本。**推断 O-1 是任务书钉了中间版本**：当前文件内容即本报告所审的完成版，数据自洽。建议 team-lead 以 `B8E69F15…8F369` 重钉；不影响数据结论。
- **O-2｜addendum 阈值/判定为文字改写**：`unchanged.thresholds` 为散文、`unchanged.decision` 精简了「struct8 ≥30% 目标、两条比值均报告」。运行器只读 `rebuilt_baselines`，不读这两字段；嵌入协议保留完整原文（§2.3），故无功能影响。建议后续若再开窗，addendum 直接内嵌 19 个数值数组以便逐项 diff。
- **O-3｜重建 old 源码树与原构建树非字节可证等价**：`artifact.json` 记原 old 构建自「`91b65c3` + T11-12/13/14/16 working tree」，重建用 v1.3.0 tag 树 `53e6d88`。等价性由 tag 注解冻结 `149B184E…` 佐证，但原字节已失，无法强证。addendum/report 已披露为残余限制。
- **O-4｜§8 历史表未列 2026-12-04 候选-01「d 窗」17/19**：`V2-performance-final.md` 记有 `R304-20261204d`（候选 01，17/19）。报告 §8 限定「与历史 A/B 窗对照」，列 2026-12-03 + A + B，未列 d 窗。因 §8 明确不作跨窗比较，不影响本窗判定；如需「全历史窗清单」可补一行。
- **O-5｜dist 探针与主路径数值差异**：`dist` 直跑 `numeric_loop 500000` 中位 105.8144，主路径（临时 `subject.exe` 副本）new 中位 102.4328。二者相差约 3.4 ms，属不同执行路径/时点，报告已分别披露，未混用。

---

## 8. 缺陷单汇总

**无。** 未发现高/中/低缺陷。§7 五项为文档精度/钉版本/历史完整性观察，均不阻塞本窗数据采用。

---

## 9. 回归记录

- 本任务为**重建基线新窗**的独立复核，不是缺陷修复后的回归（无对应缺陷单）。
- R304 历史状态保持：2026-12-03（原基线 19/19 GO）、2026-12-04 A/B（16/19 ×2）、2026-12-06（重建基线 **18/19，OPEN**）。本窗**不改变**任何历史窗口数据或结论。
- 本窗 `numeric_loop 10000` 的 FAIL 与 2026-12-04 B 的 ENV 不是同一判定，且基线不同，**不可合并解释**。

---

## 10. 总体结论

**独立复算一致（CONSISTENT）。** 作者报告的以下核心声明全部被独立复现：18 PASS / 0 ENV / 1 FAIL；`numeric_loop 10000` 因 old 未超线而判 FAIL 而非 ENV；684 样本（532+152）全部 exit0/oracle；`struct_ops 8000` 目标 PASS 降 74.8063%；quiet 门禁成立；协议仅基线绑定被替换；重建基线的版本/源码/工具链/冒烟均属实；窗口单份、无重跑/挑样本；口径明确「重建基线、不混算、R304 OPEN、不写 PASS」。

**交付判定：** 本窗可作为「重建基线下的第一份完整 R304 数据」采用；**R304 仍 OPEN（18/19）**，不得据此宣称通过或关闭 R304。O-1 建议 team-lead 重钉报告 SHA。

---

## 11. 证据与复现（本报告引用的实算）

| 文件 | 字节 | SHA-256 |
|---|---:|---|
| `Temp/perf-20261206/r304/window.json` | 401,381 | `3379B44B…FA6A` |
| `Temp/perf-20261206/r304/summary.json` | 18,926 | `6CF8A3D3…26D7` |
| `Temp/perf-20261206/r304/table19.md` | 3,248 | `68E53619…4D35` |
| `Temp/perf-20261206/r304/window-run.log` | 3,354 | `3FC4729F…A446` |
| `Temp/perf-20261206/r304/smoke.json` | 9,970 | `7BFF3415…F11E` |
| `Temp/perf-20261206/r304/preflight-rebuilt.log` | 6,064 | `D8552F15…5D55` |
| `Temp/perf-20261206/r304/quiet/quiet-r01.json` | 1,320 | `EAF83326…F302` |
| `Temp/r304-baselines-rebuild/old/lfz.exe` | 732,672 | `8606FBF0…35BC` |
| `Temp/r304-baselines-rebuild/t12/lfz.exe` | 739,840 | `547A94BD…A73A` |
| `dist/lfz.exe` | 1,488,384 | `7088DB02…BD39` |
| `benchmarks/t13/protocol-addendum-20261206.json` | 4,927 | `9C7AAC30…83F4` |
| `benchmarks/t30/r304_run_rebuilt.py` | 14,454 | `F751740D…6262` |

复核脚本（临时，不入交付物）：`Temp/verifier-r304-20261206/recompute.py`。

关键命令：
```powershell
python -B Temp/verifier-r304-20261206/recompute.py
git -c core.whitespace=cr-at-eol diff --no-index benchmarks/t30/r304_run_frozen.py benchmarks/t30/r304_run_rebuilt.py
& Temp/r304-baselines-rebuild/old/lfz.exe --version      # lfz 1.0.1
& Temp/r304-baselines-rebuild/t12/lfz.exe --version      # lfz 1.4.0
git -C Temp/r304-baselines-rebuild/old-src rev-parse HEAD # 53e6d88…（v1.3.0）
git -C Temp/r304-baselines-rebuild/t12-src rev-parse HEAD # 9fe5e40…
git rev-list --objects --all | Select-String '\.exe$'     # 0
git -c core.whitespace=cr-at-eol diff --check             # exit 0
```

---

## 12. 未改声明

- 未修改：`protocol.json`、`protocol-addendum-20261206.json`、`r304_run_rebuilt.py`、`window.json` 及 `Temp/perf-20261206/r304/**`、作者报告、`src/`、`tests/`、`docs/spec/`、`dist/`。
- 未重跑窗口；未提交；未委派。
- 新增：本报告 `docs/reports/R304-window-20261206-independent-review.md`；临时复核物 `Temp/verifier-r304-20261206/`。
