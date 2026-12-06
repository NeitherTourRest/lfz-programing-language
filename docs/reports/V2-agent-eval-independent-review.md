# V2 Agent 对照独立复核报告（只验证不修复）

> 复核对象：`docs/reports/V2-agent-eval-results.md`（作者 ai-dx-engineer）及其评分物 `Temp/V2-agent-eval/`、`docs/validation/v2-agent-eval/`。
> 复核者：verifier（独立于实现者；未修改任何输入）。
> 日期：2026-12-06。
> 复核依据：`docs/validation/v2-agent-eval/PLAN.md`、`PROTOCOL-v2.md`、`TASKS-v2.md`、`freeze-receipt-v2.json`、`docs/reports/V2-agent-eval-results.md`。

## 0. 结论摘要

**复核判定：PASS。** 作者 6 项关键声明全部被独立复现，且未发现阻断、中、高严重度缺陷：

| 作者声明 | 独立复核结论 |
|---|---|
| 4/4 会话 PASS | **成立**（独立 manifest 评分 exit 0，`sessions_pass=4`） |
| 每会话 12/12 hidden（合计 48/48） | **成立**（6 CSV + 6 函数 probe × 4，逐 case `pass=true`） |
| first_run 4/4 | **成立**（封存首稿在公开 CSV 上 exit 0、stdout 精确 JSON+LF、stderr 空） |
| field_misuse=0 | **成立**（4 会话均 0；拒绝探针与拒绝 CSV 均真实拒绝） |
| OLD 2/2 / NEW 2/2 | **成立** |
| 首稿=终稿 4/4、debug_iterations=0 | **成立**（sealed SHA == solution SHA；每个会话仅 1 次 solution 写入） |

结论口径（“对照执行完毕，结果如实报告；未观察到防错优势；N=4 个案”）**合规**。另有 8 项非阻塞观察（数据建模/文档/环境性），不影响本轮数字与结论，见 §6。

## 1. 复核范围、方法与独立性

### 1.1 方法

1. **独立重建 manifest**：不读取、不复制作者 `manifest-v2.json`。用一次性脚本 `Temp/verifier-v2-eval/build_manifest_independent.py`，从 `freeze-receipt-v2.json` + 材料实际字节 + 四个沙箱的 `solution.lfz`/`sealed/first.lfz`/`ledger.json`/`events/` + `transcripts/*.messages.json` 重新计算全部 SHA，并逐项断言与 freeze receipt 一致；随后写出独立 manifest `Temp/verifier-v2-eval/manifest-independent.json`。
2. **独立评分**：`python -B docs/validation/v2-agent-eval/verify.py --manifest Temp/verifier-v2-eval/manifest-independent.json --binary dist/lfz.exe --work-root Temp/verifier-v2-eval/work`。
3. **逐叶比对**：把独立输出与作者 `verify-v2-output.json` 做递归 leaf diff。
4. **可复现性**：用作者 manifest 复跑 2 次，与作者存档输出逐字节比较；独立 manifest 亦跑 2 次比较确定性。
5. **原件校验**：逐会话核对 `sealed/first.lfz` 与 `solution.lfz` SHA、ledger 事件计数、events 原始字节 SHA、transcript SHA 与 token/tool/step 统计、候选 SHA 前后。
6. **内容抽查**：4 份 `solution.lfz` 静态检查 + 直接实跑若干隐藏 case/函数探针；两份指南快照与 `v1.4.0` blob/当前 SKILL 逐字节比对。

### 1.2 输入只读与不变性

复核前后重算全部输入 SHA，**无变化**（verify.py、oracle、HIDDEN、receipt、manifest、作者输出、dist、4 份 solution/sealed/transcript）。未改学生文件、评分器、hidden、manifest、回执；未重跑学生（只按协议重跑产品评分与抽查程序）；未提交、未委派。

## 2. 独立评分结果

### 2.1 独立评分运行

```
$ python -B docs/validation/v2-agent-eval/verify.py --manifest Temp/verifier-v2-eval/manifest-independent.json \
    --binary dist/lfz.exe --work-root Temp/verifier-v2-eval/work
EXIT=0  OUT_BYTES=11586  STDERR_BYTES=0  OUT_SHA=ded54bfdf3540e9e519c47fe6389ac3d6c41b7e95a1984712e56a27fccc201b7
candidate BEFORE=AFTER=7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39
```

独立 manifest SHA-256：`0bb4af99f1c94153fd10789dccd348eae2ed7299629eb9ff33e1c80caba54077`。

独立聚合：

```json
{"budget_observable_ok": true, "field_misuse_total": 0, "first_run_pass": 4,
 "functional_pass": true, "sessions_pass": 4, "sessions_total": 4, "status": "PASS"}
```

### 2.2 独立输出 vs 作者输出

- 作者存档 `Temp/V2-agent-eval/verify-v2-output.json`：11,574 B，SHA `4eeda00f956604ca2ac01a66841db4f03f42b1b2beb5025af3d29ff96913a905`，与报告 §6 声明一致。
- 独立输出：11,586 B（差异恰为 manifest 路径字符串长 12 字节），SHA `ded54bfd…c201b7`。
- **递归 leaf diff 只有 2 处不同**：

```
DIFF /manifest/path   'D:\...\Temp\V2-agent-eval\manifest-v2.json'
                    | 'D:\...\Temp\verifier-v2-eval\manifest-independent.json'
DIFF /manifest/sha256 'f1838a1b…f85b64' | '0bb4af99…caba54077'
```

所有 session 的 `functional`（逐 case）、`first_run`、`field_misuse`、`budget`、`status`、`usage_from_manifest`、`product_calls_from_events`、`debug_iterations_from_events`，以及 candidate/materials/hidden 哈希，**逐字段相同**。

### 2.3 可复现性

```
AUTHOR-MANIFEST-RUN1 EXIT 0 OUT 11574 SHA 4eeda00f…a905
AUTHOR-MANIFEST-RUN2 EXIT 0 OUT 11574 SHA 4eeda00f…a905
author stored bytes 11574 SHA 4eeda00f…a905
repro1 == stored? True      repro1 == repro2? True
INDEP-RUN1 == INDEP-RUN2? True   (11586 B, ded54bfd…)
```

即：作者报告“同一 manifest 连续两次运行 11,574 B / `4eeda00f…` 完全一致”**可逐字节复现**；独立 manifest 同样确定性。

## 3. 逐会话对照表（作者 vs 独立）

| 会话 | 任务/条件 | 首稿 = 终稿 | first_run | hidden | field_misuse | 产品调用 | 会话跨度 s | wrapper 最大 s | 工具 | steps | 总/输出 token | 状态 |
|---|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| A-OLD | A / OLD | `ca71d1f0…a94de5` = 同 | RUN exit0 · 27 B · `7bcfac70…` | 12/12 | 0 | 2 | 37 | 1.380 | 10 | 9 | 49,017 / 7,110 | PASS |
| A-NEW | A / NEW | `e3dd6783…c15020` = 同 | RUN exit0 · 27 B · `7bcfac70…` | 12/12 | 0 | 2 | 43 | 1.769 | 11 | 10 | 47,967 / 8,414 | PASS |
| B-OLD | B / OLD | `3bb3a117…f0bf7b` = 同 | RUN exit0 · 26 B · `6250689a…` | 12/12 | 0 | 2 | 26 | 1.241 | 9 | 8 | 45,545 / 5,371 | PASS |
| B-NEW | B / NEW | `a8d4f093…76d8cd` = 同 | RUN exit0 · 26 B · `6250689a…` | 12/12 | 0 | 3 | 44 | 15.859 | 12 | 10 | 40,249 / 8,456 | PASS |

上表数值与作者报告 §2/§3 **逐项一致**；且每个数值均由我独立推导（见 §4 证据），不是抄录作者表格。

## 4. 逐项 PASS/FAIL

### V-1 独立重建 manifest 并从独立目录重新评分

**PASS。** receipt 断言全部匹配：materials 6/6、candidate、oracle、HIDDEN.sha256、14 个 hidden 文件。独立 manifest 写出后评分 exit 0、无 stderr。

材料 SHA（与 receipt/作者声明一致）：OLD SKILL `6ab24e3a…`（93,310 B）、NEW SKILL `53234cb7…`（115,414 B）、addendum `7c5eb89a…`、tasks `80b69965…`、protocol `1374bfa9…`、dispatch `940d3b44…`、candidate `7088db02…`（1,488,384 B）、oracle `dad91ec3…`、HIDDEN `595f2739…`。

### V-2 48/48 hidden、每会话 12（6 CSV + 6 函数）

**PASS。** 独立输出逐会话 case 列表：

```
A-OLD 12 = [A_public ok, A_empty ok, A_valid_all ok, A_illegal R, A_missing R, A_unknown R,
            A_fn_valid ok, A_fn_wrong_type R, A_fn_invalid_state R, A_fn_illegal R,
            A_fn_unknown_strict R, A_fn_unknown_lenient ok]    全部 pass=true
A-NEW 同 A（12/12）   B-OLD 同 B（12/12）   B-NEW 同 B（12/12）
```

隐藏 oracle 24 case 的期望值我不经 oracle 独立手算并逐条一致：例如 A_public `{accepted:3,shipped:1}`、A_valid_all `{accepted:4,shipped:1}`、A_empty `{0,0}`；`A_illegal`(shipped+cancel) / `A_missing`(缺 event) / `A_unknown`(refund) 均 reject；函数层 `pending+pay→paid`、`5`/`lost`/`pending+ship`/`strict 未知事件` reject、`strict=false 未知事件→pending`。B 同构。

### V-3 首稿=终稿（sealed SHA vs solution SHA）

**PASS。** 四组 `sealed/first.lfz` 与 `solution.lfz` SHA 完全相同（`ca71d1f0…`、`e3dd6783…`、`3bb3a117…`、`a8d4f093…`）。ledger 每个事件的 `solution_sha256` 集合大小均为 1，`sealed_sha256` 同值。transcript 中每个会话只有 1 次 solution 写入（B-NEW 另有 1 次 `bad.csv` 写入，非源码）。故 `debug_iterations=0` 属实。

### V-4 产品调用计数

**PASS。** ledger：A-OLD 2（check+run）、A-NEW 2、B-OLD 2、B-NEW 3（第 3 次 `run solution.lfz -- bad.csv`，exit 2）；`product_calls` 字段与 accepted 事件数一致；verify 输出 `product_calls_from_events` 2/2/2/3 与作者一致；`rejects=0`（四份 ledger）。

### V-5 候选 SHA 前后不变

**PASS。** 复核开始、独立评分前后 `dist/lfz.exe` 均为 `7088db02…fbd39`（1,488,384 B）；四份 ledger 记录的 candidate SHA 相同；manifest/receipt 一致；verify.py 仅读取二进制。

### V-6 transcripts 真实存在、SHA 与 manifest 一致

**PASS。** `Temp/V2-agent-eval/transcripts/{A-OLD,A-NEW,B-OLD,B-NEW}.messages.json` 存在（154,879 / 149,534 / 142,172 / 125,575 B），SHA 与作者 manifest 及报告 §6 一致；内容为真实会话事件流（user prompt + assistant 轮次/tool 调用/最终答复），模型均为 `deepseek/deepseek-flash`（provider `deepseek`、variant `default`），agent 名分别为 `t30-student-a-old/a-new/b-old/b-new`。会话 ID 与报告 §7 一致。

### V-7 solution 内容抽查（无调试输出/恰一行 JSON/未用禁止语法）

**PASS。** 4 份均：首行 `#42`、以 LF 结尾、仅最后一行一次 `print(jsonStringify(...))`、`;;`=0、独占行 `;`=0。V2 特性计数：OLD 组 `enum/switch/strict:` = 0/0/0（纯旧写法）；A-NEW 2/5/1；B-NEW 2/3/1（符合 NEW 指定手段；仅描述，不计分）。

实跑抽查（临时目录，`dist/lfz.exe run solution.lfz -- input.csv`）：

```
A-OLD/A_public    exit0  b'{"accepted":3,"shipped":1}\n'
A-OLD/A_illegal   exit2  stdout=b''   (AssertionError)
A-NEW/A_valid_all exit0  b'{"accepted":4,"shipped":1}\n'
A-NEW/A_missing   exit2  stdout=b''
B-OLD/B_empty     exit0  b'{"accepted":0,"closed":0}\n'
B-OLD/B_unknown   exit2  stdout=b''
B-NEW/B_public    exit0  b'{"accepted":3,"closed":1}\n'
B-NEW/B_missing   exit2  stdout=b''
A-OLD probe: P0(5)=ok=false  P1(lost)=ok=false  P2(refund,false)=ok=true "pending"
B-NEW probe: P0(5)=ok=false "non-transition: open + 5"  P1(lost)=ok=false "invalid state: lost"  P2(reopen,false)=ok=true "open"
```

首跑 stdout 的 SHA 亦独立复核：A 组 `{"accepted":3,"shipped":1}\n` = 27 B = `7bcfac70…`；B 组 26 B = `6250689a…`，与 ledger 中真实首次 `run` 事件逐字节一致。

### V-8 结论口径与 PLAN §9 一致

**PASS。** 见 §5。

### V-9 B-NEW `bad.csv` 遗留夹具不进入评分路径

**PASS。**
- `bad.csv`（51 B，`ticket,state,event / B1,open,assign / B2,closed,assign`）不在 hidden 目录、不在 manifest hidden 文件表。
- `verify.py` 评分时只 `copyfile(final_solution → workdir/solution.lfz)` 和 `copyfile(HIDDEN_DIR/<case>.csv → workdir/input.csv)`；代码中无 `bad.csv`、无对 session 目录的 glob/copytree。
- 我的独立 manifest 评分不含 `bad.csv`，B-NEW 仍 12/12；第 3 次调用仅作为产品调用计数（3/6），其 exit 2/522 B stderr 不参与 functional。
- 该次调用未改源码：`solution_sha256` 仍为 `a8d4f093…76d8cd`。

## 5. 结论口径合规判定

| PLAN §9 / PROTOCOL 要求 | 作者报告实际 | 判定 |
|---|---|---|
| 唯一总标题“对照执行完毕，结果如实报告” | 标题与 §7 均使用该表述 | 合规 |
| 4/4 全对、OLD/NEW 持平时写“未观察到 V2 指南的防错优势；N=4 个案，不能推断普遍收益” | §1/§3/§7 原样表述；§7 另写“不能作为统计/因果结论” | 合规 |
| 禁止“统计显著/因果/普遍提升/效率 X%” | 全文无此类正向断言；“显著/因果”仅以否定句出现 | 合规 |
| 禁止“V2 没有价值/有害” | §1 明确“该结论不表示 V2 没有价值” | 合规 |
| token `NOT_ENFORCED`、`budget_ok=null`，不写预算 PASS | §1/§5 明示 4 会话 40,249–49,017 均超 32k、输出 3/4 超 6k；`NOT_ENFORCED`/`null`；“不把 token 预算写成 PASS” | 合规 |
| 实际并发/顺序如实披露，不称顺序受控 | “实际为并发派发……不宣称顺序受控”；§5 声明声明顺序≠实际顺序 | 合规（详见 O-4） |
| 指南长度混杂披露 | §3/§5 披露 NEW 115,414 B vs OLD 93,310 B 且含非 V2 更新 | 合规 |
| 逐会话列 SHA/首跑/functional/field_misuse/调用/wall/token/debug | §2 表逐项给出 | 合规 |
| 附 manifest/freeze receipt/transcript/ledger 路径与 SHA | §6 给出全部 SHA | 合规 |

补充核对：报告“N=4（2 任务 × 2 条件）”“两条件均全对、未观察到差异”与实际一致；未发现把首跑当唯一结论、调题或补提示的痕迹。

## 6. 非阻塞观察（不影响本轮数字与结论）

| 编号 | 观察 | 证据 | 影响与建议 |
|---|---|---|---|
| O-1 | `Temp/V2-agent-eval/build_manifest.py:51` 把所有 ledger 事件硬编码为 `"version": "first"` | 代码行 + 生成 manifest 中 B-NEW 第 3 事件也是 `first` | 若学生改过源码，`debug_iterations` 会被恒置 0。本数据集所有事件 `solution_sha256` 唯一，且每会话仅 1 次 solution 写入，故实际值 0 为真。建议后续从 `solution_sha256` 派生 version（非本轮修复项）。 |
| O-2 | `results/summary.json` 相对完整输出省略了 `warnings` 与 `functional.cases` | 逐键比对 | 属派生摘要；`verify-v2-output.json` 保留逐 case 明细。无影响。 |
| O-3 | freeze receipt 仍为派发前占位：`status=PREPARED_NOT_FROZEN`、`students_run=0`、`v2_agent_eval=NOT_RUN` | receipt 原文 | 报告 §5 已披露；verify.py 不读取该 receipt，只校验材料/隐藏/candidate/提交 hash。属“预派发回执”的定位，非评分依赖。 |
| O-4 | receipt 只记录 `seed/order/created_at`，未记录随机数来源与生成命令（PLAN §7 曾要求“先写下随机数来源/生成命令”） | receipt 字段；`prepare_eval.py` 由 `--seed/--order` 传入 | 时间上 receipt（14:56:19Z）早于首个学生 prompt（14:57:05Z），预注册成立；`order` 与 seed 奇偶性一致（偶数→bit 0）；且顺序未被声明为受控。建议后续回执补 RNG 出处字段。 |
| O-5 | oracle 对“事件非 string”一律拒绝，即便 `strict=false`；而 TASKS 可读作“未知事件 + strict=false 返回原 state” | `oracle.py::transition` 先判 `isinstance(event,str)`；隐藏探针仅在 `strict=true` 下测错类型 | 隐藏套件未覆盖该歧义分支，故无评分影响；建议 spec 明确非 string 是否属“未知事件”。 |
| O-6 | 合法 CSV case 要求 stdout 与 canonical（sorted keys、紧凑、LF）逐字节相等 | `verify.py::score_csv_cases` | 理论上会拒绝“JSON 等价但键序/空白不同”的输出；本轮所有输出经 `jsonStringify` 与规定样例形式一致，无学生受影响。属严格口径选择。 |
| O-7 | 学生曾尝试 wrapper 之外的 shell 动作（A-OLD 列目录、B-OLD 复制 input.csv 造 bad.csv），均被权限拒绝；A-OLD 还读取了自有 ledger | transcript tool 调用 | 未发现读取 `src/tests/spec/hidden/其它条件指南`，未发现直接执行 `dist/lfz.exe`；wrapper `rejects=0`。报告只写“rejects=0、不等于证明没绕过”，未逐一列出被拒尝试，属披露颗粒度问题，无数据影响。 |
| O-8 | 协议 §3 有“超限即协议异常”一句，而本轮 4 会话总 token 均超 32k | PROTOCOL-v2 §3；报告 §5 | 报告如实披露数值并标 `NOT_ENFORCED`，未写预算 PASS；PLAN §7 已预期 token 不可强制。判定披露充分；建议后续统一措辞（“异常”/“不可强制”）。 |

另：`docs/validation/v2-agent-eval/` 当前在 git 中为未跟踪（`?? docs/validation/v2-agent-eval/`），属 release-manager 的提交职责，不在本次只读复核范围。

## 7. 缺陷单

**无。** 未发现阻断/中/高严重度缺陷；§6 的 8 项为观察与后续改进建议，不构成本轮交付物的缺陷（均不改变 4/4、48/48、first_run 4/4、field_misuse=0、OLD/NEW 2/2 与口径合规的结论）。

## 8. 证据与路径

### 8.1 复核输入（SHA 复核前后不变）

| 材料 | 字节 | SHA-256 |
|---|---:|---|
| `dist/lfz.exe` | 1,488,384 | `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39` |
| `docs/validation/v2-agent-eval/verify.py` | 31,474 | `94a6be116c814a953c48c65625430903db54c6eda2161adf7092cce730e85784` |
| `hidden-v2/oracle.py` | 10,090 | `dad91ec39dc538dab6620b3f1da0dbe602a443fe5df23134879e9326c12d1979` |
| `hidden-v2/HIDDEN.sha256` | 1,110 | `595f2739960a65a9366048262901801e86085c1ccf3ce57a0b75880368c267aa` |
| `freeze-receipt-v2.json` | 4,815 | `f92bd8d3936588bd7103e3458b24e3eb5e1a0803213ce7ab31f1d033548625a7` |
| `Temp/V2-agent-eval/manifest-v2.json` | 13,056 | `f1838a1b90d3430d5c750962453e26cdd3da494b5adf781c88aa284639f85b64` |
| `Temp/V2-agent-eval/verify-v2-output.json` | 11,574 | `4eeda00f956604ca2ac01a66841db4f03f42b1b2beb5025af3d29ff96913a905` |
| `docs/reports/V2-agent-eval-results.md` | 10,465 | `a6986ef6fa9124f18c55bb88fffde3df7d3ca5c3d0f90c486dfd8131e05cad0c` |

学生提交：`Temp/V2-agent-eval/sessions/<ID>/{solution.lfz,sealed/first.lfz,ledger.json,events/}`；transcripts `Temp/V2-agent-eval/transcripts/<ID>.messages.json`（SHA 见报告 §6，复核一致）。

### 8.2 本次复核产物（一次性，位于 `Temp/verifier-v2-eval/`，不入交付物）

- `build_manifest_independent.py`（独立重建，含 receipt 断言）
- `manifest-independent.json`（SHA `0bb4af99…caba54077`）
- `verify-independent-output.json`（11,586 B，SHA `ded54bfd…c201b7`，exit 0）
- `verify-independent-stderr.txt`（0 B）、`repro-author-run1.json`（与作者存档逐字节同）
- `inspect_solutions.py` / `inspect_ledgers.py` / `inspect_versions.py` / `inspect_tools.py` / `inspect_messages.py` / `dump_prompts.py` / `scan_forbidden.py` / `check_guides.py` / `check_syntax_in_guides.py` / `spot_check.py` 及其文本输出
- 独立评分工作目录 `work*/`（逐 case 临时目录已按 verify.py 逻辑清理）

### 8.3 复核执行的命令（摘要）

```
python -B Temp/verifier-v2-eval/build_manifest_independent.py
python -B docs/validation/v2-agent-eval/verify.py --manifest Temp/verifier-v2-eval/manifest-independent.json --binary dist/lfz.exe --work-root Temp/verifier-v2-eval/work
python -B docs/validation/v2-agent-eval/verify.py --self-check
python -B docs/validation/v2-agent-eval/hidden-v2/oracle.py --self-check
git -c core.whitespace=cr-at-eol diff --check     # exit 0
```

`--self-check` 两个入口均输出 `{"cases":24,"csv_cases":12,"function_cases":12,…,"status":"PASS"}`。

## 9. 限制（复核能证明什么、不能证明什么）

1. **N=4、个案**：本复核只确认“该 4 会话的数据与结论如报告所示”，不能推断统计显著、因果或普遍收益；这不是复核能力问题，而是样本设计本身。
2. **token 预算不可强制**：只能从 transcript 事后核算（我独立核算与报告一致），不能证明运行期未超预算；`budget_ok=null` 是正确口径。
3. **实际并发**：ledger/transcript 时间显示四会话在 14:57:05–14:58:29 窗口内重叠启动（wrapper 依次 14:57:16/26/28/30），声明顺序 A-OLD 第一与实际首启 B-OLD 不同；报告已声明“不受控”，本复核不补作“顺序受控”。
4. **指南长度/内容混杂**：NEW 指南更长且含发布后更新；报告已披露，我仅确认披露存在，不将其归因于 V2 三项。
5. **隐藏套件非穷尽**：24 case 覆盖公开/空/全合法/非法迁移/缺字段/未知事件/错类型/非法 state/strict 两态，不等于穷尽契约（如额外字段、非 struct 行未单独成 case）。
6. **环境**：Windows 本机、发布二进制 `dist/lfz.exe` v2.0.0；未在其它平台复验评分。
7. **未覆盖**：本复核不评审 V2 语言实现本身、性能（R304 OPEN）或产品可用性，只评审本轮 Agent 对照。

## 10. 复核结论与可交付性

- **作者结果可复现、数据真实、评分路径无旁路、结论口径合规。**
- **判定：该对照交付物通过独立复核（PASS）；无阻断缺陷。** §6 的 8 项为低危观察，建议由 owner 在后续迭代处理，不阻塞本轮报告使用。
- 引用口径保持报告原样：**“对照执行完毕，结果如实报告；两条件均全对，未观察到 V2 指南的防错优势；N=4 个案，不能推断普遍收益/因果。”**
