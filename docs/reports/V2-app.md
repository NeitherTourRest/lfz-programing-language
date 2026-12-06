# V2 应用迁移报告（app-dev）

> 分支 `v2-language-identity`；**当前绑定 V2.0.0 发布物** `dist/lfz.exe`
> （1,488,384 B，`lfz 2.0.0`），SHA-256
> `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`；
> 旧 v1.4.0 归档在 `dist/archive/lfz-v1.4.0.exe`（`e7c2cd40…8194`）。
> 历史：迁移与首轮 16 项自检在候选 01（`fa351b1d…9a1552`，1,484,288 B）上完成，
> 该段记录保留；候选 02/发布物复核见 §5。
> 范围：`app/sortviz.lfz`、`app/verify_sortviz.py`、`app/README.md`、`app/DEV_RECORD.md`、
> 新增 `app/golden/**`、`app/.gitattributes`、本报告与本人 STATUS/JOURNAL。
> 未改 `src/`、`tests/`、`docs/spec/`、需求矩阵、看板；未测性能、未提交/委派。

## 0. 结论

1. **`;;` 已移除且不是机械替换**：`sortviz` 原 3 处 `;;`（2 注释 + 1 可执行语句）中，可执行
   语句改为 6 行显式 `print` 配置快照。理由：V2 的 `;` 只记录**范围内的数据写入**，
   不打印范围外已有变量；空 `;` 对会静默输出零行（实测见 §3）。
2. **行为不变，输出变化有意且可界定**：默认 stdout 80 行中只有**前 6 行**由
   `NAME ： 值` 变为 `NAME: 值`；第 7–80 行与 V1 **逐字节相同**。5 种算法、150 次
   属性自测（0 失败）、机器通道、8 类坏参数行为均不变。
3. **golden 重建完成且不覆盖历史**：新增 `app/golden/v2/`（默认 4152 B
   `098c6f89…`；自定义 1654 B `88b11430…`，含候选/源码/argv 绑定），V1 输出留档
   `app/golden/v1/`（4170 B `12e40cbd…`，标注非旧 11 项自检复现）。
4. **自检 16/16、0 失败（候选 01 与最终候选 02 均通过）**：默认命令
   `python -B app/verify_sortviz.py --output <新路径>` → `{"passed": 16}`，exit 0
   （V1 历史复跑在归档存在时自动包含；`--no-legacy-v1` 可跳过为 15 项）；候选 SHA
   前后一致；150 次自测在默认与自定义两次运行中均 `失败 0 次`。候选 02 的
   golden 字节与候选 01 **完全一致**，未重录。
5. **`app/t30_orders` 无 `;;`**（grep 0），未改其业务 oracle；`verify.py` 默认 SHA 已改为
   V2 发布物，裸命令 `--binary dist/lfz.exe` → **15/15**。

## 1. 迁移判定（spec 依据）

| 依据 | 内容 |
|---|---|
| `docs/spec/syntax.md` §31 | `;` 独占逻辑行、成对、不建作用域；`;;` → `SyntaxError`（迁移消息） |
| `docs/spec/semantics.md` §3.6 | 只记范围内的数据写入；`<file>.(<scope>).<name>: <value>`；跨函数不追踪 |
| 候选01 实测 | 范围外已有变量**不打印**；`;` 包住声明时打印 6 行；范围内嵌套块 `let` 记 `block L:C` |

旧 `;;` = 全量快照；新 `;` = 写入日志。二者语义不同，`sortviz` 的用法（打印解析后的
6 个配置变量）无法用 `;` 表达，故改显式 `print`。

## 2. 代码与文档变更

```text
app/sortviz.lfz       3 处 ;;（L5/L18 注释、L47 语句）→ 注释同步 + 6 行 print
app/verify_sortviz.py 活体 v1.3 比对 → 固定 golden 模型（16 项 + --record-golden + --legacy-v1-exe）
app/golden/v1/*       V1 ;; 输出历史留档（新增）
app/golden/v2/*       V2 固定 golden + manifest（新增）
app/.gitattributes    golden/** -text（逐字节基准，防 autocrlf）
app/README.md         LFZ v2 说明、命令、golden 自检、特色描述（;; → 显式 print）
app/DEV_RECORD.md     顶部 V2 说明 + 历史段就地标注 + §9 完整迁移记录
```

规模：`app/sortviz.lfz` 370 行 / **316 有效行**（排除空行、纯注释、`#42`），11,764 B
（工作树 CRLF）；CRLF→LF 归一 SHA-256
`235cd338361ef3bd12a9cb55a43e3b4f67406bc021a38480c3febb85f7031f1a`。
语句位旧 `;;` 为 **0**（`^\s*;;` 在 `app/*.lfz` 与 `app/t30_orders/*.lfz` 无命中；
仅 2 处注释保留迁移说明）。

## 3. RED 与语义探针（真实输出）

迁移前源码（`git HEAD:app/sortviz.lfz`）在候选01：

```text
exit=2  stdout=0 字节
SyntaxError: ';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合   (line 47)
```

| 探针 | 结果 |
|---|---|
| `;` 包住 3 个声明（`p1.lfz`） | `p1.lfz.(top).A: hello` / `…n: 8` / `…arr: [1, 2]` |
| 顶层 `;` 包住 `if`，块内 `let v`+`N = v`（`p2.lfz -- 4`） | `p2.lfz.(block 5:20).v: 4` / `p2.lfz.(top).N: 4` |
| SKILL.md §L2 原样（含 `;;`） | exit 2，同迁移消息 |
| SKILL.md §L2 机械替换为两行 `;` | exit 0 但**无任何快照日志行**（静默丢输出） |

证据：`Temp/V2/app-verify/{red-pre-migration,probe-semicolon,skill-l2-repro}.txt`
（**已在发布清理中删除**；`Temp/` 可重建，持久证据是 spec §31 与本记录的文字转录）。

## 4. 输出差异（有意变化仅 6 行）

| 项 | V1 | V2 |
|---|---|---|
| 默认 stdout | 4,170 B / 80 行 / `12e40cbd…1358` | 4,152 B / 80 行 / `098c6f89…1a79` |
| 第 1–6 行 | `APP_NAME ： LFZ 排序算法可视化` … | `APP_NAME: LFZ 排序算法可视化` … |
| 第 7–80 行 | — | **逐字节相同**（`o[6:] == n[6:]` → True） |

V1 采集：`git show v1.3.0:app/sortviz.lfz`（LF，SHA `5820cbc6…2a`）+ `dist/lfz.exe`
（v1.4.0，`e7c2cd40…8194`）。V1 的 `;;` 语义与 v1.3.0 相同，但旧 11 项自检要求的
1.0.1 解释器（`149b184e…`）本机无副本，故该留档**不冒充**旧报告。

## 5. golden 与自检

**当前（发布清理后，2026-12-06 复核）**：默认解释器为 `dist/lfz.exe`，报告与临时目录在
`Temp/app-verify/`（`Temp/` 可删可重建，不是交付物）。

```powershell
python -B app/verify_sortviz.py --output Temp/audit-sortviz-default.json
# {"passed": 16, "report": "...audit-sortviz-default.json"}  exit=0
```

报告记录 `lfz_path = dist/lfz.exe`、`lfz_sha256_before == after == 7088db02…fbd39`、
源码 SHA `235cd338…1f1a`、golden manifest SHA `780c7b23…ec6f2`；V1 历史复跑自动使用
`dist/archive/lfz-v1.4.0.exe`（`e7c2cd40…8194`），`--legacy-v1-exe` 的 SHA 守卫会拒绝
任何非 v1.4.0 二进制。golden 字节未变：默认 4152 B `098c6f89…`、自定义 1654 B
`88b11430…`，**未重录**。`--no-legacy-v1` 可跳过 V1 复跑（15 项）。

**候选 02 绑定复核（2026-12-04，历史）**：当时默认 `Temp/V2/candidate-02/lfz.exe`
（发布清理时已删除，可在需要时从当前源码重建），16/16，报告
`candidate-02-default-16.json`；迁移时点（候选 01）的 `sortviz-check-v2-final.json`
记录 manifest SHA `b210ed56…b1d0`。这些 `Temp` 报告已随发布清理删除，属可重建证据。

16 项：默认 golden / 默认 150 次自测 0 失败 / 三阶段与 5 算法（`[校验通过]`×10）/
自定义 golden + 两次可复现 / 参数生效 / 机器通道（`{"ok":true}\n`，stderr=业务输出）/
8 项坏参数 exit 2 且 stdout 空 / V1 历史 golden 可复现 / 候选 SHA 前后一致。

## 6. `app/t30_orders`

- `;;` 命中 0 → 未改 `main.lfz`/oracle/断言。
- **当前（发布物 `dist/lfz.exe`，默认 SHA）**：
  `python -B app/t30_orders/verify.py --binary dist/lfz.exe`
  → **15/15 PASS，exit 0**（证据 `Temp/T30-orders-candidate-02/`；目录名是 T30 历史标签）。
  脚本 `EXPECTED_SHA` 默认已是 V2 `7088db02…fbd39`；v1.4.0 必须显式
  `--binary dist/archive/lfz-v1.4.0.exe --expected-sha e7c2cd40…8194`。
- 候选 02/01 时点（历史）：分别在 `Temp/V2/candidate-02`（7088…）与候选 01（fa35…）
  上各 15/15；相关 `Temp` 证据随发布清理删除。

## 7. 指南反馈（评分项 4 实测闭环）

**当前状态（候选 02 刷新时复核）：已关闭。** SKILL.md 已更新到候选 02（§6.10.2 收录
“`;` 不是 `;;` 替代品、机械替换会 exit 0 但静默丢输出”的反例，并引用本应用的证据
`Temp/V2/app-verify/skill-l2-repro.txt`；§8 清单同步）。以下为迁移时点的历史发现：

- §L2（第 676/694 行）示例当时仍写 `;;`，期望输出（706–708 行）仍是全角冒号快照；
  照抄运行 exit 2。**已改为显式 `print` 快照 / 写入日志正例。**
- §8 自检清单（第 875 行）当时仍写“打印变量用 `;;`，独立一行”。**已同步为独占成对的 `;` +
  `print` 规则。**
- 建议的显式警告“`;` 不是 `;;` 的替代品……”**已被采纳**（§6.10.2）。

## 8. 限制与后续

- 应用仍为单文件；未新增 `enum`/`switch`/命名实参用法（超出本次迁移范围，若加入需重录 golden）。
- 未测性能；V2 候选 01/02 的运行时/性能结论不属本报告（候选 02 官方计数：Rust 825/825、
  黑盒 248/248，见 `docs/reports/V2-candidate-02.md`）。
- `Temp/` 证据不入库（发布清理会删除）；入库的是 `app/golden/**`（`-text`）与脚本，
  默认命令可随时重建 `Temp/app-verify/` 报告。
- 后续若再建 V2 候选（03+），需 `--lfz` + `--expected-sha` 显式绑定；golden 只有在
  stdout 有意变化且经评审后才允许 `--record-golden` 重录。
