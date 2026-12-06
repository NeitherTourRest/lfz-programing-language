# t30_orders 开发记录（T30 订单示范）

> 日期：2026-12-03。作者：app-dev。
> **T30 时点固定候选（历史）**：`Temp/T30/functional-candidate-02/lfz.exe`
> SHA-256：`E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`（1,209,344 字节）
> 候选 01（`F95889A6D71898C961256F9177B78A67F8C188FAF3F80ED2B10049B43BEEA374`）为首次交付，
> 生产代码与 02 等价；01 证据保留在 `Temp/T30-orders/`，02 复核证据在
> `Temp/T30-orders-candidate-02/`（见 §5.6）。
> **当前（2026-12-06 发布清理后）**：默认绑定仓库 V2.0.0 发布物 `dist/lfz.exe`
> （`7088db02…fbd39`）；`verify.py` 默认 `EXPECTED_SHA` 已改为该值。T30 的 temp 候选
> 与旧证据随 `Temp/` 清理删除；审计 v1.4.0 需显式
> `--binary dist/archive/lfz-v1.4.0.exe --expected-sha e7c2cd40…a8194`。
> 本记录只描述实际发生的过程；所有“通过”都附命令与证据路径。未发生的事不写成发生过。

---

## 1. 选题理由

T30 的核心故事是“**记录解构 + 共享 CSV 解析器 + 单遍分组聚合**”，并明确
“小数据可逐行检查，大 CSV 可融合汇总”。订单报表恰好同时落在这两半上：

- 真实业务语义：订单 CSV → 筛 `paid` → 按 `region` 汇总金额 → 机器可读 JSON；
  有输入、有计算、有输出，功能闭环，3 分钟内可完整演示。
- 能同时展示两个亮点而不硬凑：
  - 默认路径调用 `csvGroupSum`，体现单遍聚合、内存不随行数线性膨胀的定位；
  - `--explain` 用 `csvRead` + 记录解构读首条订单，直观看到 CSV 值都是 `string`，
    必须显式 `int()`，正是“依赖字段在源码显式可见”的防错叙事。
- 输出确定性：`jsonStringify` + `writeFile` 给紧凑 UTF-8、无尾换行，便于差分验收。

**范围纪律**：本条不要求新订单应用凑 200 行；课程既有 ≥200 行应用（如
`app/sortviz.lfz`）独立保留。`main.lfz` 实际 155 行、**134 个有效行**（非空、非纯
`//` 注释），够用即可。

---

## 2. 需求分析

### 2.1 功能清单

| # | 功能 | 验收口径 |
|---|---|---|
| F1 | 显式输入 CSV、输出 JSON 路径 | `--input/-i`、`--output/-o`；命令行可复现 |
| F2 | 帮助 | `--help/-h` 打印用法，退出码 0 |
| F3 | 筛选 + 分组求和 | 默认 `status==paid`、按 `region`、求和 `amount` |
| F4 | 可配置列名/值 | `--where/--equals/--group/--sum` |
| F5 | 确定性 JSON | 紧凑、UTF-8 键序、**无尾换行**、i64 精确 |
| F6 | 记录解构小示例 | `--explain` 用 `csvRead` + `let {..}` 展示字段均 string |
| F7 | 坏输入错误 | 参数/坏 CSV/坏金额/输出 IO 失败 → 退出码 2 且消息可读 |
| F8 | 一键独立验收 | `verify.py --binary <固定候选>`，Python stdlib oracle 同输入同字节输出 |

### 2.2 输入 / 输出

- 输入：CSV，首条记录为标题；严格 UTF-8、可一次 BOM、LF/CRLF、引号字段与 `""`
  转义；不 trim、不推断类型，字段值一律 string（`T30-contract.md` §4）。
- 金额：Rust `str::trim` → 可选一次 `+/-` → 至少一个 ASCII `0..9` → i64 范围；
  仅匹配行解析；按输入顺序 `checked_add`；零和组保留；无匹配/仅标题 → `{}`。
- 输出：`{"<group>":<i64>,...}`，键 UTF-8 字节序，紧凑，无尾换行（§7）。

### 2.3 非目标（明确不做）

不是 schema 系统、事务或 sandbox；不做性能测量；不物化百万行做装饰；不宣称
T30 完整认证（55 新黑盒、运行中资源补证是另一条工作流）。

---

## 3. 提示词与迭代过程（首次交付，候选 01）

> 下面每轮“提示词/工作指令”是我实际用于驱动自己的任务语句（摘自本轮流），
> 不是事后虚构的“完美提示”。每轮都附实际结果与下一轮调整。本节为候选 01 首次
> 交付过程；候选 02 的等价复跑见 §5.6。

### 第 1 轮：读规范、定范围

**指令**：读 `docs/spec/T30-contract.md` §3/§7、`.opencode/skills/lfz-programming/SKILL.md`、
`T30-GUIDE-ADDENDUM.md`；用固定候选写 `main.lfz`：显式 `--input/--output`、`--help`；
`csvGroupSum` 默认 `status=paid` 按 `region` 汇总 `amount`；`jsonStringify` 输出
UTF-8 无尾 LF；合理坏输入错误；可含 `csvRead` + 记录解构的首条订单示例。

**得到**：确定“默认单遍聚合 + `--explain` 小数据解构”两条路径；写出首版
`main.lfz`（参数解析、帮助、两种执行路径）。

**调整**：先 `check` 再 `run`，避免把“检查通过”误当“运行成功”。

### 第 2 轮：首次真实运行

**指令**：按 SKILL §0.5，先 `lfz check`，再 `lfz run ... -- --input sample_orders.csv
--output ...`；核对退出码、输出字节、是否尾换行；再看 `--explain` 和 `--help`。

**实际结果（真实）**：

- `lfz check app\t30_orders\main.lfz` → **exit 0**，stdout/stderr 均空。
- 运行示例 → **exit 0**，输出文件 **26 字节**，末字节 `0x7D`（`}`），**无换行**；
  内容 `{"东":10,"南":3,"西":5}`。
- `--explain` → exit 0，输出首条订单 `region=<东> amount=<12> status=<paid>`，
  `type(...)=string` 三个字段均为 string。
- `--help` → exit 0，打印用法。

**调整**：主逻辑无需返工；转向错误路径。

### 第 3 轮：错误路径探测

**指令**：构造未闭合引号、字段数不符、坏金额、输出到不存在目录、缺 `--output`，
确认实际错误类与退出码。

**实际结果（真实）**：

| 输入 | 实际 |
|---|---|
| 未闭合引号 | `ValueError: CSV 错误（记录 2，…）：引号字段未闭合`，exit 2 |
| 字段数不符 | `ValueError: CSV 错误（...）：字段数不匹配：期待 3，得到 2`，exit 2 |
| 金额 `not-an-int`（匹配 paid） | `ValueError: CSV 错误（...）：字段不是合法 i64 十进制整数`，exit 2 |
| 输出到不存在目录 | `IOError: 无法写入：...`，exit 2 |
| 缺 `--output` | 自身诊断 `t30_orders: missing --output` + `AssertionError`，exit 2 |

**调整（真实摩擦）**：PowerShell 控制台把 CJK 显示成乱码，`2>&1 | Out-String` 还会
产生 `NativeCommandError` 噪声。为拿到干净的 UTF-8 证据，后续一律改用
`subprocess.run(capture_output=True)` 在 Python 里抓字节。详见 §4。

### 第 4 轮：独立 oracle + SHA 守卫

**指令**：用 Python 标准库按同一 contract 实现 CSV 读取 + 单遍聚合 + 紧凑 JSON；
`--binary` 显式传入；运行前后核对候选 SHA；覆盖正常/引号 Unicode/空结果/负数零和/
无效参数/坏 CSV 或金额/输出 IO 失败；失败非零退出；逐例真实流与结果存
`Temp/T30-orders/`。

**实际结果（真实）**：首版用例 **13/13 通过**。随后额外探测两个边界，工具与 oracle
一致，遂加入：

- 空文件（0 字节）→ `ValueError: ...缺少标题记录`，exit 2；
- 仅标题 → `{}`，2 字节，exit 0。

最终 **15/15 通过**，候选 01 的 `results.json` 记录
`sha256_before == sha256_after == f95889a6…beea374`（候选 02 复核见 §5.6）。

### 第 5 轮：证据与文档收口

**指令**：用 Python 严格 UTF-8 复核 `results.json` 与各 `stderr.bin`；补 `check`/
示例运行/`--explain` 证据；做一次 SHA 守卫负控；然后写 README/DEV_RECORD。

**实际结果（真实）**：

- `results.json` 合法，15/15；5 个错误用例的 `stderr.bin` 均严格 UTF-8 解码成功且
  含期望中文子串。
- `check-evidence.json`：exit 0，stdout/stderr 均空。
- `sample-run.json`：exit 0，26 字节，`ends_with_newline=false`，
  `output_sha256=44df02e64407bca457f168373d57b5ad7ac385a4eefd522bc038a3bdb8d5244c`。
- SHA 守卫负控：给固定候选传全 0 的 `--expected-sha` → 立即报
  `binary SHA ... != expected 000…` 并以 **exit 2** 退出，未执行任何用例。

---

## 4. 踩坑与修复（首次交付期间的真实记录）

> 本节是候选 01 首次交付时的真实摩擦；候选 02 复核未新增产品问题（§5.6）。

### 4.1 设计修正：主路径不能为了“秀解构”而物化全表

- **问题**：最初想法是主路径也先 `csvRead` 拿 `rows[0]` 做记录解构，再聚合。但
  `csvRead` 会物化全部行，与契约“大 CSV 融合汇总、内存不随行数线性增长”的定位
  冲突，也违背任务“不物化百万行点缀”。
- **修复**：拆成两条路径——默认只调用一次 `csvGroupSum`（单遍聚合）；`--explain`
  才用 `csvRead`，并在 README/DEV_RECORD 明示仅适合小数据。
- **性质**：设计修正，不是解释器缺陷。

### 4.2 PowerShell `Set-Content -Encoding utf8` 会写 BOM（真实）

- **现象**：用 Windows PowerShell 5 的 `Set-Content -Encoding utf8` 造原型 CSV 时，
  文件带 UTF-8 BOM。内置 CSV 读取按契约“丢弃一次 BOM”，所以原型仍能跑通，但夹具
  字节不再精确可控。
- **修复**：`verify.py` 用 `Path.write_bytes()` 写**精确字节**；只在一个用例
  （`custom_columns_bom_crlf`）里**故意**加 BOM，专门验证 BOM 丢弃。
- **性质**：环境/工具坑，非产品缺陷。

### 4.3 PowerShell 控制台把 CJK 显示成乱码，`ConvertFrom-Json` 读 UTF-8 失败（真实）

- **现象**：直接看 `results.json` 或 stderr 时中文变 `�`；`Get-Content -Raw |
  ConvertFrom-Json` 报“JSON 无效”。这不是文件坏了，而是 Windows PowerShell 5 的
  控制台/默认解码按 GBK 处理无 BOM 的 UTF-8。
- **修复**：改用 Python `pathlib.Path.read_text(encoding="utf-8")` 与
  `json.loads` 复核；用 ASCII 安全的 `json.dumps(..., ensure_ascii=True)` 打印。
  严格解码 5 个错误用例的 `stderr.bin` 均成功且含期望中文。
- **性质**：查看工具的编码坑，非产品缺陷。

### 4.4 `Tee-Object` 对“成功的空 check 输出”不生成日志（真实）

- **现象**：`lfz check` 成功时 stdout/stderr 均为空，`... | Tee-Object -FilePath
  check.log` 没有产生文件，随后读取报 `FileNotFoundError`。
- **修复**：改用 Python `subprocess.run` 抓 exit/stdout/stderr，写入
  `check-evidence.json`。
- **性质**：取证方式坑，非产品缺陷。

### 4.5 诚实声明：未出现的失败

- `main.lfz` **首次** `check` 与 `run` 即通过，**没有**出现 LFZ 语法/类型错误需要
  返工。`fn ... => ({ ... })` 的括号化结构体返回、`let` 绑定结构体后改字段，都是
  按 SKILL §4-7 / §4-4 预先规避的写法；全程未用 `;`、未对 string 取下标。
- 本轮**未发现解释器/内置缺陷**，因此**未提交缺陷单**；不虚构“修了某个 bug”。

---

## 5. 测试验证

### 5.1 固定候选与前后 SHA（候选 02，T30 历史）

```
binary : Temp/T30/functional-candidate-02/lfz.exe   （已随 Temp 清理删除）
bytes  : 1,209,344
SHA-256: e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194
before == after == expected : True   （见 Temp/T30-orders-candidate-02/results.json）
```

候选 01（`Temp/T30/functional-candidate-01/lfz.exe`，SHA `f95889a6…beea374`）的首次
交付证据仍保留在 `Temp/T30-orders/`，未被覆盖。

> 2026-12-06：以上是 T30 时点记录。当前默认验收对象是 `dist/lfz.exe`（V2，
> `7088db02…fbd39`），见 §5.2 后的“发布清理后复核”。

### 5.2 一键验收命令与结果（真实，候选 02）

```powershell
python -B app\t30_orders\verify.py --binary Temp\T30\functional-candidate-02\lfz.exe
```

实际输出（逐例 `[PASS]`，末行）：

```json
{"status": "completed", "total": 15, "passed": 15, "results": "Temp\\T30-orders-candidate-02\\results.json"}
```

退出码 **0**。默认 `EXPECTED_SHA` 已绑定候选 02；`--expected-sha` 仍可显式覆盖以
审计其它冻结候选。

#### 发布清理后复核（2026-12-06，当前）

```powershell
python -B app\t30_orders\verify.py --binary dist\lfz.exe
# {"status":"completed","total":15,"passed":15,"results":"Temp\\T30-orders-candidate-02\\results.json"}   exit=0
```

脚本默认 `EXPECTED_SHA = 7088db02…fbd39`（V2.0.0 发布物），`main.lfz`/oracle/断言未改；
v1.4.0 需显式 `--binary dist/archive/lfz-v1.4.0.exe --expected-sha e7c2cd40…a8194`。

### 5.3 需求覆盖对照表（每条 → 用例 → 实际结果）

| 覆盖要求 | 用例 | 实际结果 |
|---|---|---|
| 正常端到端 | `normal` | exit 0，26 字节，`{"东":10,"南":3,"西":5}`，无尾 LF |
| 引号 + Unicode | `quoted_unicode` | exit 0，49 字节，逗号/引号/emoji 组键正确，JSON 内 `\"` 转义正确 |
| 空结果 | `empty_result` | exit 0，2 字节，`{}` |
| 仅标题 | `header_only` | exit 0，2 字节，`{}` |
| 负数与零和 | `negatives_zero` | exit 0，27 字节，`{"东":0,"北":-10,"西":0}` |
| BOM + CRLF + 自定义列 | `custom_columns_bom_crlf` | exit 0，19 字节，`{"A":200,"A,B":100}`，`paid` 小写不匹配 `PAID` |
| 帮助 | `help` | exit 0，含 `usage:`，不产生输出文件 |
| 无效参数（缺输出） | `invalid_missing_output` | exit 2，stderr 含 `missing --output`，无输出文件 |
| 无效参数（未知） | `invalid_unknown_arg` | exit 2，stderr 含 `unknown argument`，无输出文件 |
| 坏 CSV：未闭合引号 | `bad_csv_unclosed` | exit 2，stderr 含 `引号字段未闭合`；oracle 同判 |
| 坏 CSV：宽度不符 | `bad_csv_width` | exit 2，stderr 含 `字段数不匹配`；oracle 同判 |
| 坏 CSV：重复标题 | `bad_header_duplicate` | exit 2，stderr 含 `标题重复`；oracle 同判 |
| 坏 CSV：空文件 | `empty_file` | exit 2，stderr 含 `缺少标题记录`；oracle 同判 |
| 坏金额 | `bad_amount` | exit 2，stderr 含 `不是合法 i64`；oracle 同判 |
| 输出 IO 失败 | `output_io_fail` | exit 2，stderr 含 `无法写入`，无输出文件 |

成功用例均由 Python oracle 逐字节比对（不是只看退出码）。

### 5.4 逐例证据位置（候选 02，均在本工作区）

```
Temp/T30-orders-candidate-02/
  results.json                 # 15 例汇总 + 前后 SHA + 每例 exit/字节/输出 SHA
  verify-console.log           # 一键验收控制台记录
  check-evidence.json          # lfz check exit 0，stdout/stderr 空
  sample-run.json              # 示例运行 exit 0、26 字节、无尾 LF、输出 SHA
  explain-evidence.json        # --explain 记录解构输出
  cases/<name>/input.csv       # 每例真实输入字节
  cases/<name>/argv.json       # 每例实际命令行
  cases/<name>/stdout.bin/.txt # 每例真实 stdout
  cases/<name>/stderr.bin/.txt # 每例真实 stderr
  cases/<name>/exit.txt        # 每例退出码
  cases/<name>/expected.json   # 成功例的 oracle 期望
  cases/<name>/output.json     # 成功例的实际输出字节
```

候选 01 的同结构证据在 `Temp/T30-orders/`，两份都保留。

### 5.5 源码 / 夹具指纹（供复核）

| 文件 | 字节 | SHA-256 |
|---|---|---|
| `app/t30_orders/main.lfz` | 5,544 | `c23a4f4cedd218ac6e66f135183b95bea19afaa2f5ae6549f431a8dc7d0bbf49`（未变） |
| `app/t30_orders/sample_orders.csv` | 78 | `4476fafdec68dc5cbc91fd41a8aaa12001991f421ef60c2b26bf6ed5959eb555`（未变） |
| `app/t30_orders/verify.py` | 20,664 | `680581b3a9e8e8887ad7d53efe2845784a02f3e6182bd77e1f966dc1d1cb54e2` |

### 5.6 候选 02 复核记录（2026-12-03，真实）

- **变更范围（diff-check）**：候选 02 冻结后，仅把 `verify.py` 的默认 `EXPECTED_SHA`
  改为 `e7c2cd40…a8194`，并把默认证据目录改为 `Temp/T30-orders-candidate-02/`（避免
  默认运行覆盖 01），同步更新 docstring/本 README/DEV_RECORD 的候选引用；
  `--expected-sha` 覆盖保留。**未改** `main.lfz`、`sample_orders.csv`、oracle 逻辑与
  任何用例期望。
- **未改证明**：`main.lfz` SHA 仍为 `c23a4f4c…`、`sample_orders.csv` 仍为
  `4476fafd…`，与首次交付指纹一致。
- **期望/输出等价对照**：对 01 与 02 两份证据逐文件比较——
  - 6 个成功用例的 `expected.json`：**6/6 字节相同**，0 差异；
  - 6 个成功用例的 `output.json`：**6/6 字节相同**，0 差异；
  - 15 个用例的 `exit.txt`：**15/15 相同**。
- **02 实跑结果**：15/15 PASS，exit 0；`results.json` 记录
  `sha256_before == sha256_after == expected == e7c2cd40…a8194`。
- **辅助证据（02）**：`check-evidence.json` exit 0、stdout/stderr 空；
  `sample-run.json` exit 0、26 字节、无尾 LF、
  `output_sha256=44df02e64407bca457f168373d57b5ad7ac385a4eefd522bc038a3bdb8d5244c`
  （与 01 相同）；`explain-evidence.json` exit 0。
- **01 证据**：`Temp/T30-orders/results.json` 仍为候选 01（expected `f95889a6…`），
  15/15，未被覆盖。
- **结论**：候选 02 与 01 生产代码等价；迁移后示例行为、oracle 期望与输出字节均不变。

---

## 6. 边界与未覆盖（如实）

- **非 T30 完整认证**：55 项新黑盒、CSV 运行中取消/资源时序、性能窗口都在另一条
  工作流；本记录只证明“这个订单示范在固定候选上端到端正确”。
- **oracle 范围**：`verify.py` 的 Python 实现按 contract 覆盖固定夹具所需分支，不是
  通用 CSV 模糊测试；未穷举全部状态机/嵌套限额/计数器溢出注入。
- **`--explain` 会物化全表**：仅用于小数据检查；大文件请用默认聚合路径。
- **未测**：超大输入、内存峰值、取消/截止、非 Windows 平台。
- **不替代既有应用**：课程既有 ≥200 行应用及其验收独立保留。
