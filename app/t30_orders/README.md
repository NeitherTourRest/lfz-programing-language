# t30_orders — CSV 订单 paid 筛选与地区汇总（LFZ）

用 LFZ 内置 `csvGroupSum` 把 CSV 订单按条件筛选、按地区汇总，再用 `jsonStringify`
写出确定性 JSON；附一个用 `csvRead` + 记录解构检查首条订单的小示例，以及一个
Python 标准库 oracle 驱动的独立验收脚本。

## 功能

- **筛选 + 单遍聚合**：默认 `status == "paid"`、按 `region` 分组、对 `amount` 求和。
  聚合交给内置 `csvGroupSum`，LFZ 侧不保存全部数据行。
- **确定性 JSON**：`jsonStringify` 输出紧凑 JSON，键按 UTF-8 字节序，**无尾随换行**；
  `writeFile` 落盘。
- **记录解构示例**（`--explain`）：用 `csvRead` 取首条订单，
  `let {region: string, amount: string, status: string} = rows[0]` 展示 CSV 字段
  都是 `string`，算术必须显式 `int()`。
- **帮助**（`--help`）与**坏输入错误**：参数错误、坏 CSV、坏金额、输出 IO 失败
  都以退出码 `2` 结束并给出可读消息。

## 运行前提（默认 V2 发布物）

默认绑定仓库发布物：

```
dist/lfz.exe          （LFZ 2.0.0，1,488,384 B）
SHA-256 7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39
```

验收脚本默认 `EXPECTED_SHA` 即该值，并在运行前后核对二进制 SHA，一旦变化立即失败。
`dist/lfz.exe` 请勿替换为可能被重新编译的 target 产物。

**历史 v1.4.0**：T30 固定候选 01/02（`Temp/T30/...`）已在发布清理中移除。旧 v1.4.0
发布物归档在 `dist/archive/lfz-v1.4.0.exe`（SHA-256
`E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`）。要审计旧构建，
必须**显式**同时给旧二进制与旧 SHA（默认是 V2，不会自动回退）：

```powershell
python -B app\t30_orders\verify.py `
  --binary dist\archive\lfz-v1.4.0.exe `
  --expected-sha e7c2cd40cfb721113cc5e33d4956ef2c46e31beab70fbcc2b3c3d2264cea8194 `
  --work Temp\t30-orders-v1.4.0
```

## 文件

| 文件 | 作用 |
|---|---|
| `main.lfz` | 应用主体（134 个有效行：非空、非纯 `//` 注释） |
| `sample_orders.csv` | 演示夹具 |
| `verify.py` | 独立 Python oracle + 一键验收，证据写入 `Temp/T30-orders-candidate-02/`（历史目录名，与 V2 候选无关；可用 `--work` 覆盖） |
| `README.md` | 本说明 |
| `DEV_RECORD.md` | 开发记录（需求/迭代/踩坑/测试） |

## 用法

在仓库根目录执行（PowerShell 示例）：

```powershell
$lfz = "dist\lfz.exe"

# 帮助
& $lfz run app\t30_orders\main.lfz -- --help

# 生成汇总 JSON（默认 status=paid / region / amount）
& $lfz run app\t30_orders\main.lfz -- `
    --input app\t30_orders\sample_orders.csv `
    --output Temp\T30-orders-candidate-02\sample-totals.json

# 记录解构小示例：读取首条订单，展示字段类型
& $lfz run app\t30_orders\main.lfz -- `
    --input app\t30_orders\sample_orders.csv --explain
```

示例输出文件内容（26 字节，结尾是 `}`，无换行）：

```json
{"东":10,"南":3,"西":5}
```

### 选项

| 选项 | 说明 |
|---|---|
| `-i, --input <path>` | 输入 CSV（必填，除 `--help`） |
| `-o, --output <path>` | 输出 JSON（`--explain`/`--help` 之外必填） |
| `--where <name>` | 筛选列（默认 `status`） |
| `--equals <value>` | 筛选值（默认 `paid`，精确相等、区分大小写） |
| `--group <name>` | 分组列（默认 `region`） |
| `--sum <name>` | 求和列（默认 `amount`，i64 十进制） |
| `--explain` | 读首条订单做记录解构演示（小数据） |
| `-h, --help` | 帮助 |

## 输入 / 输出契约

输入 CSV 按 `docs/spec/T30-contract.md` §4：

- 第一条逻辑记录是标题；严格 UTF-8，可有一次 BOM，支持 LF/CRLF、引号字段与
  `""` 转义；不 trim、不做类型推断，**所有字段值都是 string**。
- 只对**匹配筛选值**的行解析金额；不匹配行的金额可以不是整数。
- 金额：先做 Rust `str::trim`（Unicode White_Space），可选一次 `+`/`-`，至少一个
  ASCII `0..9`，范围 i64；按输入顺序 `checked_add`，中间溢出即失败。
- 空结果 / 仅标题 → `{}`；零和组保留；分组首次出现顺序不影响 JSON 顺序。

输出 JSON 按 `docs/spec/T30-contract.md` §7：紧凑、UTF-8 键序、Unicode 不 ASCII 化、
i64 精确十进制、**无尾随换行**。

## 错误行为

| 场景 | 表现 |
|---|---|
| 缺 `--input` / 缺 `--output` / 未知参数 | 自身诊断写 stderr，`AssertionError`，退出码 `2` |
| 坏 CSV（未闭合引号、宽度不符、重复标题、空文件缺标题等） | 内置 `ValueError: CSV 错误（...）`，退出码 `2` |
| 匹配行金额非法 | `ValueError: CSV 错误（...）：字段不是合法 i64 十进制整数`，退出码 `2` |
| 输出路径不可写（父目录不存在等） | `IOError: 无法写入：<path>`，退出码 `2` |

失败时不会留下目标输出文件（`writeFile` 在聚合成功后才执行）。

## 一键验收

```powershell
python -B app\t30_orders\verify.py --binary dist\lfz.exe
```

期望：逐例打印 `[PASS] ...`，最后输出

```json
{"status": "completed", "total": 15, "passed": 15, "results": "Temp\\T30-orders-candidate-02\\results.json"}
```

并以退出码 `0` 结束；任何一例失败脚本以非零退出。逐例输入、真实 stdout/stderr、
退出码、输出字节与 `results.json` 全部保存在 `Temp/T30-orders-candidate-02/`
（目录名沿用 T30 历史标签，与 V2 候选无关；重新生成无需旧证据）。
`--expected-sha` 可显式审计其它冻结构建（v1.4.0 必须显式传旧 SHA）；`--work` 可指定证据目录。

验收覆盖：正常、引号 + Unicode、空结果、仅标题、负数与零和、BOM+CRLF+自定义列、
帮助、缺输出参数、未知参数、未闭合引号、宽度不符、重复标题、空文件、坏金额、
输出 IO 失败。

## 设计结构（文字版）

```
argv()
  └─ parseArgs ──► cfg {help, explain, input, output, whereField, equals, groupField, sumField, error}
        │
        ├─ error != "" ──► die: stderr + fail (exit 2)
        ├─ help        ──► usageText
        ├─ explain     ──► csvRead(input) ──► rows[0] 记录解构 ──► 描述字段类型
        └─ 默认         ──► csvGroupSum(cfg, input) ──► jsonStringify ──► writeFile(output)
```

- 主路径只调用一次 `csvGroupSum`，符合“单遍、内存随标题+当前记录+组数增长”的契约
  定位，不把全部行物化到 LFZ。
- `--explain` 是刻意保留的**小数据**检查路径；`csvRead` 会物化全表，不适合大文件。

## 边界与非目标（如实说明）

- 不是 schema 系统、事务或 sandbox；不对列类型做推断，CSV 值一律 string。
- 不做性能测量；不证明 CSV 内置的取消/资源时序；不宣称 T30 完整认证
  （55 项新黑盒与运行中资源补证属于另一条工作流）。
- `verify.py` 的 oracle 是按契约实现、针对固定夹具的独立实现，不是通用 CSV fuzz。
- 仅在 Windows 当前工作区以固定候选实跑；未测试其它平台或超大输入。
- 既有课程应用（如 `app/sortviz.lfz` 等）的 ≥200 行与既有验收独立保持，本示范不替代。
