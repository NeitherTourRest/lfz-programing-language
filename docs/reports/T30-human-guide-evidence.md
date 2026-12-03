# T30 人类向指南示例证据

> 2026-12-03，docs-writer。范围：`docs/guide/records-csv.md` 及人类向文档中引用的 **记录解构** 与 **CSV 内置** 示例。
> 本文只记录**指南示例的实跑证据**，不是 T30 整体验收、性能报告或 Agent 收益声明。

## 1. 固定候选与运行环境

| 项 | 值 |
|---|---|
| 二进制 | `Temp/T30/functional-candidate-02/lfz.exe` |
| 大小 | 1,209,344 bytes |
| SHA-256（跑前） | `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194` |
| SHA-256（跑后） | `E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194` |
| 版本 | `lfz 1.4.0` |
| 宿主 | Windows，PowerShell；项目根为当前工作目录 |
| 临时夹具 | `Temp/T30-docs/`（项目内，未进入交付源码/测试） |
| 本轮逐例原件 | `Temp/T30-docs/evidence-02/`（新目录，未覆盖 01 证据） |
| 旧证据（候选 01） | `Temp/T30-docs/evidence/`（保留；SHA `F95889A6…BEEA374`） |

跑前跑后 SHA 一致，说明本轮示例运行未重建或替换候选。

候选 02 与 01 的生产代码等价（`.text` 无差异，链接元数据不同）；本轮在 02 上重跑同一批脚本，41 个用例（36 `run` + 4 `check` + 1 REPL）的 stdout/stderr/exit 共 123 个文件与 01 证据**逐字节一致**，无差异需报告。

## 2. 方法

每个示例保存为 `Temp/T30-docs/<name>.lfz`，从仓库根目录执行：

```powershell
$lfz = "Temp\T30\functional-candidate-02\lfz.exe"
& $lfz run Temp\T30-docs\<name>.lfz
```

stdout / stderr / 退出码分别捕获，逐例保存在 `Temp/T30-docs/evidence-02/<name>.out.txt`、`.err.txt`、`.exit.txt`；候选 SHA 与大小另存为 `candidate-sha.txt`、`candidate-sha-after.txt`、`candidate-size.txt`。下表 stdout 按实际换行展示，错误表给出真实错误类与消息行（Traceback 头与源码行省略，完整内容见上述文件）。`check` 与 REPL 用例也单独保存。执行采集脚本为 `Temp/T30-docs/collect-evidence-02.ps1`（只读候选、只写项目内 Temp；脚本与 01 的 `collect-evidence.ps1` 仅在候选路径与输出目录不同，示例脚本/预期未改）。

## 3. 记录解构：成功示例

| # | 脚本 | 目的 | exit | stdout |
|---|---|---|---|---|
| 1 | `rec_basic.lfz` | 订单行解构 + 显式 `int()` | 0 | `east`<br>`13`<br>`true` |
| 2 | `rec_once.lfz` | 证明 RHS 单次求值 | 0 | `1`<br>`12` |
| 3 | `rec_four.lfz` | 四种精确类型 | 0 | `8`<br>`1.5`<br>`ok`<br>`false` |
| 4 | `rec_capture.lfz` | 全局动态查名 2 / 局部旧 cell 1 | 0 | `2`<br>`1` |
| 5 | `rec_trailing.lfz` | 模式末尾逗号合法 | 0 | `east` |

## 4. 记录解构：错误示例

| # | 脚本 | 目的 | exit | 真实错误（stderr 消息行） |
|---|---|---|---|---|
| 6 | `rec_nowiden.lfz` | `float` 不能当 `int`（无加宽） | 2 | `TypeError: 记录解构字段 'f' 期待 int，得到 float` |
| 7 | `rec_type_err.lfz` | `string` 不能当 `int`（无转换） | 2 | `TypeError: 记录解构字段 'amount' 期待 int，得到 string` |
| 8 | `rec_missing_err.lfz` | 缺字段，位置在字段名 | 2 | `FieldError: 结构体没有字段 'note'` |
| 9 | `rec_source_err.lfz` | RHS 非 struct 实例 | 2 | `TypeError: 记录解构需要 struct 实例，得到 array` |
| 10 | `rec_dup.lfz` | 模式内重复名字 | 2 | `SyntaxError: 记录解构重复绑定：x` |
| 11 | `rec_badtype.lfz` | 不支持的标签 | 2 | `SyntaxError: 记录解构不支持类型标签：array` |
| 12 | `rec_empty.lfz` | 空模式 | 2 | `SyntaxError: 这里期待 记录字段，但得到 '}'` |

### 4.1 失败不半发布（REPL 实跑）

输入（管道喂给 `lfz repl`，逐行）：

```text
let x = 1
let {x: int, y: string} = {x: 2, y: 3}
;;
:quit
```

实际结果：

- stderr：`TypeError: 记录解构字段 'y' 期待 string，得到 int`
- stdout：`x ： 1`
- exit：`2`（REPL 会话曾出错）

即：第二个字段失败后，`x` 仍为 `1`，`y` 未出现；没有半套绑定。

### 4.2 其它模式写法的真实错误

| # | 脚本 | 目的 | exit | 真实错误（stderr 消息行） |
|---|---|---|---|---|
| 37 | `rec_stringkey.lfz` | 字符串键不能作字段名 | 2 | `SyntaxError: 这里期待 记录字段，但得到 '"'` |
| 38 | `rec_default.lfz` | 不支持默认值 | 2 | `SyntaxError: 这里期待 '}'，但得到 '='` |
| 39 | `rec_var.lfz` | `var` 不能做记录解构 | 2 | `SyntaxError: 这里期待 变量名，但得到 '{'` |

## 5. CSV：成功示例

夹具（`Temp/T30-docs/`）：

`orders.csv`：

```csv
region,amount,status
东,12,paid
西,not-an-int,void
东,-2,paid
南,3,paid
```

`order2.csv`：

```csv
region,amount,status
西,1,paid
东,2,paid
南,3,paid
```

`zero.csv`：

```csv
region,amount,status
north,5,paid
north,-5,paid
```

`header_only.csv`：

```csv
region,amount,status
```

`empty.csv`（0 字节）：

| # | 脚本 | 目的 | exit | stdout |
|---|---|---|---|---|
| 13 | `csv_read.lfz` | `csvRead` 返回 struct 数组、值全 `string` | 0 | `array`<br>`4`<br>`东`<br>`string`<br>`13`<br>`paid` |
| 14 | `csv_group.lfz` | 筛选 paid、分组求和；未匹配坏金额被跳过 | 0 | `{"东":10,"南":3}` |
| 15 | `csv_order.lfz` | 返回 struct 与确定性 JSON 键序（输入序 西,东,南） | 0 | `{"东":2,"南":3,"西":1}` |
| 16 | `csv_zero.lfz` | 零和组保留 | 0 | `{"north":0}` |
| 17 | `csv_empty.lfz` | 仅标题：`csvRead` → `[]`，`csvGroupSum` → `{}` | 0 | `[]`<br>`{}` |
| 18 | `csv_attempt.lfz` | `attempt` 捕获 CSV `ValueError` | 0 | `false`<br>`ValueError` |
| 19 | `csv_write.lfz` | `csvGroupSum` → `jsonStringify` → `writeFile` → `readFile` | 0 | `{"东":10,"南":3}`（写入文件 18 字节，无尾换行） |
| 20 | `csv_pipe.lfz` | data-last 管道 `"x.csv" \|> csvRead` / `\|> csvGroupSum(cfg)` | 0 | `4`<br>`{"东":10,"南":3}` |

## 6. CSV：错误示例

| # | 脚本 | 目的 | exit | 真实错误（stderr 消息行） |
|---|---|---|---|---|
| 21 | `csv_firstclass.lfz` | 裸名不是一等值 | 2 | `NameError: 未定义的名字 'csvRead'` |
| 22 | `csv_missing_cfg.lfz` | 配置缺键，先于 IO（路径不存在也不报 IO） | 2 | `ValueError: CSV 配置缺少字段：whereField` |
| 23 | `csv_extra_cfg.lfz` | 配置多余键 | 2 | `ValueError: CSV 配置含多余字段：debug` |
| 24 | `csv_cfg_type.lfz` | 配置值类型错 | 2 | `TypeError: CSV 配置字段 'whereField' 必须是 string，得到 int` |
| 25 | `csv_width.lfz` | 数据列数不匹配 | 2 | `ValueError: CSV 错误（记录 2，行 2，字节列 1，字段 1，字节偏移 4）：字段数不匹配：期待 2，得到 1` |
| 26 | `csv_afterquote.lfz` | 闭合引号后非法字符 | 2 | `ValueError: CSV 错误（记录 2，行 2，字节列 4，字段 1，字节偏移 7）：闭合引号后只能是逗号或记录结束` |
| 27 | `csv_unclosed.lfz` | 引号未闭合 | 2 | `ValueError: CSV 错误（记录 2，行 3，字节列 1，字段 1，字节偏移 7）：引号字段未闭合` |
| 28 | `csv_bad_amount.lfz` | 匹配行金额非法 | 2 | `ValueError: CSV 错误（记录 3，行 3，字节列 6，字段 2，字节偏移 39）：字段不是合法 i64 十进制整数` |
| 29 | `csv_overflow.lfz` | 求和中间溢出（不等末尾抵消） | 2 | `OverflowError: CSV 求和超出 i64 范围（记录 3，行 3，字节列 3，字段 2，字节偏移 50）` |
| 30 | `csv_missing_col.lfz` | 标题缺少选择列 | 2 | `ValueError: CSV 错误（记录 1，行 1，字节列 1，字段 1，字节偏移 0）：标题缺少字段：total` |
| 31 | `csv_missing_file.lfz` | 文件不存在 | 2 | `IOError: 无法读取 CSV：Temp/T30-docs/does-not-exist.csv` |
| 32 | `csv_nul_path.lfz` | 路径含 NUL（用 `chr(0)` 构造） | 2 | `ValueError: CSV 路径不能包含 NUL` |
| 40 | `csv_empty_file.lfz` | 空文件不是 `[]`，而是缺标题 | 2 | `ValueError: CSV 错误（记录 1，行 1，字节列 1，字段 1，字节偏移 0）：缺少标题记录` |

## 7. `check` 不执行 IO / 不验证 RHS

| # | 命令 | exit | 结果 |
|---|---|---|---|
| 33 | `& $lfz check Temp\T30-docs\csv_check_noio.lfz` | 0 | stdout 空、stderr 空；脚本内 `csvRead("...does-not-exist.csv")` 未执行 |
| 34 | `& $lfz check --json Temp\T30-docs\csv_check_noio.lfz` | 0 | stdout 恰 `{"ok":true,"mode":"check","executed":false}` |
| 35 | `& $lfz check Temp\T30-docs\rec_type_err.lfz` | 0 | 双流空；模式与 RHS 语法合法，检查不验证 RHS 值类型 |
| 36 | `& $lfz check Temp\T30-docs\rec_dup.lfz` | 2 | stderr：`SyntaxError: 记录解构重复绑定：x`，说明模式本身的重复名在 check 阶段即拒绝 |

## 8. 与文档的对应关系

| 文档位置 | 使用示例 |
|---|---|
| `docs/guide/records-csv.md` §3 | #1 |
| §4 | #3、#6 |
| §5.1 | #2 |
| §5.2 | #7、#8、#9 |
| §5.3 | REPL 用例 |
| §6 | #4 |
| §2 | #39 |
| §7 | #10、#11、#12、#5、#37、#38 |
| §9 | #13、#17、#40 |
| §10 / §10.1 / §10.2 / §10.3 | #14、#15、#16、#17、#28、#29 |
| §11.1 | #21、#22、#23、#24、#25、#26、#27、#30、#31、#32；空文件 #40 |
| §11.2 | #33、#34、#35、#36 |
| §12 | #19 |

## 9. 结论与边界

- 本报告覆盖的 36 个 `run` 示例 + 4 个 `check` 用例 + 1 个 REPL 会话，均在固定候选 02 上实际执行，结果如上；**没有手写输出**。
- 候选 02 的 123 个 out/err/exit 文件与候选 01 旧证据逐字节一致；01 证据保留未覆盖，02 为正式交付引用。
- **未**测量 LFZ 性能，**未**运行 Agent 对照，**不**声明 CSV 速度、内存优势或 Agent 收益。
- 文档明确如实说明：`csvRead` 全量物化、`csvGroupSum` 内存随不同分组数增长而非流式恒定、同步 OS IO 不可硬中断、不承诺硬实时/沙箱、`check` 不执行 IO。
- 本证据只针对 Windows 当前工作区与固定候选 02；其它平台、正式发布候选与 T30 全套验收不在本报告范围。
