# T30 AI 指南增量实测证据（记录解构 + CSV）

- 日期：2026-12-03
- 作者：ai-dx-engineer
- 范围：只更新 AI 向指南并实测示例；不改 `docs/spec/`、`src/`、`tests/`、需求、看板或人类指南。
- 固定候选：`Temp/T30/functional-candidate-02/lfz.exe`
- 大小：1,209,344 bytes
- SHA-256：`E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`
- 运行前后 SHA 一致：是（原始流水见 `Temp/T30-skill-candidate-02/transcript.txt`）
- 01 证据保留：`Temp/T30-skill/` 下原用例与 transcript 未被覆盖；本报告改绑候选02。
- 环境：Windows / PowerShell；工作目录为仓库根；失败示例的 stderr 期望非空。

## 1. 结论（只限示例可运行性）

- **16 个主用例**全部完成 `check` + `run`：`check` 成功 15 个，`run` 退出 0 共 **10** 个；其余 6 个为预期失败（3 个记录解构错误、1 个 `.class` 语法错误、1 个缺文件 IO、1 个步数预算终止）。
- **2 个 int 边界探针**：`18_int_matrix` 的 `run` 退出 0；`17_int_strings` 先输出 `12`，随后按预期 `ValueError`、退出 2；两者 `check` 均退出 0。
- **合计 18 例**：`check` 退出 0 为 17/18，`run` 退出 0 为 11/18，预期失败 7/18。
- 与候选01 逐例 stdout/退出码**无差异**；对 01/02 的 16 个主用例 `run` stdout/exit 做逐项比对，`diff_count=0`；17/18 探针也与此前记录一致。本报告未发现需要保留的新差异。
- 指南新增内容绑定候选02 实跑；**没有**派学生/新 Agent，**没有**做收益对照，**不**宣称提高通过率、防错率或性能。任务书说明候选02 生产代码与01 等价、`.text` 无差异；本报告只核二进制 SHA/bytes 与逐例运行结果。

## 2. 改动文件

| 文件 | 改动 |
|---|---|
| `.opencode/skills/lfz-programming/SKILL.md` | 新增 §6.9（记录解构、`csvRead`、`csvGroupSum`、常见坑、错误/attempt、最小任务基线）；顶部版本对齐、内置计数与 CSV 分类指向 §6.9；旧章节与链接保留 |
| `.opencode/skills/lfz-programming/README.md` | 更新概览计数（79/13）与 T30 速览 |
| `.opencode/skills/lfz-programming/prompt-template.md` | 新增 T30 提示补充与最小任务基线；更新内置计数 |
| `.opencode/skills/lfz-programming/VERIFICATION.md` | 更新当前版本行；新增 T30 验证小节 |
| `docs/validation/t30-agent-eval/T30-GUIDE-ADDENDUM.md` | 并入正式指南后同步状态；删除“未实跑”标记（示例已实跑）；保留“未做 Agent 收益实测” |
| `docs/reports/T30-skill-evidence.md` | 本证据报告 |

本轮首修：仅将候选元数据与证据目录改绑候选02，示例/预期未改；候选01 的用例与 transcript 保留在 `Temp/T30-skill/`，未覆盖。

未改：`docs/spec/`、`src/`、`tests/`、`.opencode/team/REQUIREMENTS.md`、`TEAM_BOARD.md`、`docs/guide/`（人类向）、候选二进制。

## 3. 逐例命令与结果

> 下表命令省略公共前缀 `Temp/T30/functional-candidate-02/lfz.exe`，均在仓库根执行。完整绝对路径流水见 `Temp/T30-skill-candidate-02/transcript.txt`。

| # | 文件 | check | run | run stdout（精确） | 预期/说明 |
|---|---|---|---|---|---|
| 01 | `Temp/T30-skill-candidate-02/01_basic.lfz` | 0 | 0 | `1`<br>`a`<br>`{"x":1,"y":"a"}` | 解构四类型中的 int/string，额外字段允许 |
| 02 | `Temp/T30-skill-candidate-02/02_capture.lfz` | 0 | 0 | `2`<br>`1` | 全局动态查新绑定=2；局部旧 cell=1 |
| 03 | `Temp/T30-skill-candidate-02/03_type_error.lfz` | 0 | 2 | — | 预期 `TypeError`：`记录解构字段 'amount' 期待 int，得到 string` |
| 04 | `Temp/T30-skill-candidate-02/04_method.lfz` | 0 | 2 | `7`（错误前） | 先成功解构 `x`；预期方法字段 `m` 为 function → TypeError |
| 05 | `Temp/T30-skill-candidate-02/05_template.lfz` | 0 | 2 | — | 预期模板不能解构：`记录解构需要 struct 实例，得到 struct definition` |
| 06 | `Temp/T30-skill-candidate-02/06_csv_read.lfz` | 0 | 0 | `4`<br>`string`<br>`string`<br>`东 12 paid`<br>`13` | `csvRead` 值全 string；显式 `int` |
| 07 | `Temp/T30-skill-candidate-02/07_csv_group.lfz` | 0 | 0 | `{"A":5,"东":10}`<br>`10`<br>`{}` | 四键 config；不匹配 `not-an-int` 不转换；无匹配 `{}` |
| 08 | `Temp/T30-skill-candidate-02/08_errors.lfz` | 0 | 0 | `false`<br>`ValueError`<br>`CSV 配置缺少字段：whereField`<br>`false`<br>`ValueError`<br>`CSV 错误（记录 2，行 2，字节列 4，字段 1，字节偏移 5）：闭合引号后只能是逗号或记录结束` | 配置预检先于 IO；数据位置在 message |
| 09 | `Temp/T30-skill-candidate-02/09_check_io.lfz` | 0 | 2 | — | check 不执行 IO；run 为 `IOError: 无法读取 CSV：…` |
| 10 | `Temp/T30-skill-candidate-02/10_limit.lfz` | 0 | 2 | — | run 带 `--max-steps 100 --timeout-ms 5000`；`attempt` 不吞 `ExecutionLimitError` |
| 11 | `Temp/T30-skill-candidate-02/11_dot_class.lfz` | 2 | 2 | — | 预期 `SyntaxError: 这里期待 字段名，但得到 'class'` |
| 12 | `Temp/T30-skill-candidate-02/12_atomic.lfz` | 0 | 0 | `false`<br>`TypeError`<br>`1`<br>`FieldError`<br>`结构体没有字段 'z'` | 失败不发布；旧局部绑定仍为 1；缺字段原 FieldError |
| 13 | `Temp/T30-skill-candidate-02/13_pipeline.lfz` | 0 | 0 | `{"A":5,"东":10}`<br>`4`<br>`CSV 配置含多余字段：extra` | data-last 管道；config 多余键报错 |
| 14 | `Temp/T30-skill-candidate-02/14_empty.lfz` | 0 | 0 | `0`<br>`ValueError`<br>`CSV 错误（记录 1，行 1，字节列 1，字段 1，字节偏移 0）：缺少标题记录` | 仅标题→`[]`；空文件→ValueError |
| 15 | `Temp/T30-skill-candidate-02/15_sum.lfz` | 0 | 0 | `OverflowError`<br>`CSV 求和超出 i64 范围（记录 3，行 3，字节列 3，字段 2，字节偏移 28）`<br>`ValueError`<br>`CSV 错误（记录 2，行 2，字节列 3，字段 2，字节偏移 6）：字段不是合法 i64 十进制整数` | 中间累计溢出；非法金额；均可 attempt |
| 16 | `Temp/T30-skill-candidate-02/16_baseline.lfz` | 0 | 0 | `15`<br>`{"A":5,"东":10}` | 最小任务基线：手工聚合与 groupSum 一致 |

### 3.1 关键命令示例（可直接复现）

```powershell
$exe = "Temp/T30/functional-candidate-02/lfz.exe"
& $exe check "Temp/T30-skill-candidate-02/16_baseline.lfz"   # exit 0，stdout/stderr 空
& $exe run   "Temp/T30-skill-candidate-02/16_baseline.lfz"   # stdout: 15 / {"A":5,"东":10}；exit 0
```

```powershell
# 预期失败：类型不符
& $exe run "Temp/T30-skill-candidate-02/03_type_error.lfz"
# stderr: TypeError: 记录解构字段 'amount' 期待 int，得到 string；exit 2

# 预期失败：全局终止不可 attempt
& $exe --max-steps 100 --timeout-ms 5000 run "Temp/T30-skill-candidate-02/10_limit.lfz"
# stderr: ExecutionLimitError: 执行步数预算已耗尽；stdout 空；exit 2
```

### 3.2 补充探针：显式 int 的边界

`Temp/T30-skill-candidate-02/17_int_strings.lfz`（check exit 0）验证指南“`int(" 12 ")` 合法、`int("1.5")` 失败”的表述：

```lfz
#42
print(int(" 12 "))
print(int("1.5"))
```

`run` stdout 先输出 `12`，随后 `ValueError: 无法把 string 转换为 int（'1.5'）`，exit 2。这支持 CSV 金额必须先确认整数字符串、再显式 `int` 的写法；CSV 的 `sum` 字段另有更严格的十进制/trim 规则（见契约 §4.3）。

`Temp/T30-skill-candidate-02/18_int_matrix.lfz` 进一步用 `attempt` 逐项验证（check/run exit 0）：`" 12 " → 12`、`"+1" → 1`；`"1.5"`、`"1e3"`、`"1_000"`、`"0x10"`、`"-2.9"`、`"abc"` 均为 `ValueError`。

## 4. 覆盖点

- 记录解构：四类型精确匹配；额外字段允许；RHS 只求值一次；失败不发布新名字、旧局部绑定保持；全局动态查名与局部旧 cell 的 2/1 判据；方法字段参与类型检查；模板被拒。
- `csvRead`：标题转字段名；值全 string；显式 `int`；仅标题 `[]`；空文件 `缺少标题记录`；缺文件 IOError；不做 LFZ 加载（不要求 `#42`）。
- `csvGroupSum`：四键全 string；缺/多键与预检先于 IO；where 完全相等；不匹配行金额不转换；分组负值/零；无匹配 `{}`；中间溢出 OverflowError；`jsonStringify` 按 UTF-8 字节键序。
- 控制与错误：`attempt` 捕获普通 CSV/配置/数据错误；`ExecutionLimitError` 不可吞；`check` 不执行 IO；`.class` 必须 `["class"]`；CSV 数据错误 message 含记录/行/字节列/字段/字节偏移。

## 5. 未覆盖 / 明确不宣称

- 未派学生或全新 Agent，未做旧字段访问 vs 记录解构的收益对照；本报告不是 R-417/R-512 或任何通过率结论。
- 未运行性能、内存、RSS 或吞吐测量；`csvGroupSum` 单遍/`csvRead` 全量只是规范描述，不据示例推断速度或内存。
- 未重跑默认 229/229、扩展 56/56、订单应用或完整 Rust 测试；这些是其他 owner 的证据。
- 未验证 CSV 读取中的取消/截止、对象构造内部轮询、同宿主文件释放；这些属 runtime/verifier 的资源证据。
- 仅 Windows + 固定候选02；其它候选/平台不自动继承本结果。

## 6. 原始流水

- `Temp/T30-skill-candidate-02/transcript.txt`：18 例（16 主 + 2 探针）的 `check`/`run` 命令、stdout、stderr、退出码，以及运行前后候选 SHA/bytes。
- 用例源码：`Temp/T30-skill-candidate-02/01_basic.lfz` … `18_int_matrix.lfz`（与候选01 用例逐字节相同，全部在项目内临时目录）。
