# 评分项 2/3 本轮独立复核报告（2026-12-07）

> 范围仅为 `task-info.md` 第 2 项「LFZ 黑盒测试集：LFZ 写用例、覆盖功能、一个命令跑全部」和第 3 项「LFZ 脚本与同功能 Python 脚本性能对照」。不含应用验收、不含项目自设的 R304 性能门槛。本文件由 team-lead 记录本次新实跑；`tests/REPORT.md`、`tests/coverage-matrix.md`、`docs/reports/performance.md` 是其他角色维护的既有交付物，未被覆盖。历史数字不充当本次结果。

## 环境与被测对象

- Windows 11（`10.0.26200`）、24 逻辑 CPU；Python 3.13.9（`D:\app\ANACONDA\python.exe`）。
- `dist/lfz.exe --version` 为 `lfz 2.0.1`；本轮性能运行前后 SHA-256 均为 `E53AB45077573630E371FBC21CA70CAF47CEB4A5EAD80C9A1091ED2E477349D2`。`dist/lfz.exe` 在 Git 新克隆中须另取发布资产或构建；本报告不声称裸克隆即带可执行文件。
- 本轮结果文件均在项目内 `Temp/score23-20261207/`，不覆写历史报告或原始数据。

## 第 2 项：自动黑盒测试

### 实际命令与结果

在仓库根目录两次执行 `dist/lfz.exe test --json`（Python subprocess 捕获 stdout/stderr 并保存到 `Temp/score23-20261207/blackbox-{1,2}.json`）。两次均 `exit 0`、`total=248`、`passed=248`、`failed=0`、`errored=0`、stderr 为空；两份 stdout **逐字节相同**，SHA-256 均为 `98884AC41E8C2BABB774BF83D047B77148B040079CC77A4D6158165945D33ABF`。

### 完整性与判定力核对

- 自动发现的 LFZ 文件 `tests/lfz/` 47、`tests/csv/` 29，合计 76；76 个文件均以 `#42` 开头，且每个文件均含 `assert(...)`；静态文本匹配计 945 处 `assert(`（**不是**945 个独立执行用例或分支覆盖率）。
- `tests/cases.json` 178 条、路径无重复、所指文件均存在；其中 6 条是 attach、不另加用例；172 条独立清单用例中 171 条声明预期错误且均在 `fixtures/`，另 1 条是非 `.lfz` 的正常夹具。总数 `76+172=248`。声明 12 条 `msg_contains`、3 条 stdout、4 条 stderr oracle（有些同条双流），其余正例主要由 LFZ `assert` 判定。
- 课程要求的整数/字符串、数组/结构体、输入输出、分支循环、函数定义/调用有对应的 `test_literals`、`test_builtins_string`、`test_builtins_array`、`test_structs`、`test_builtins_io`、`test_v11_io`、`test_if_else`、`test_loops`、`test_functions` 等 LFZ 文件；另有管道、闭包、enum/switch、CSV 等测试。**此为需求到用例的核对，不是形式化的全部语义/分支覆盖证明**。
- 为验证 runner 不会把明显错误误判为 PASS，在项目内临时隔离目录创建四个各含单一 LFZ 用例的套件，分别让 `assert(false)`、stdout 错误期望、错误类错误期望、同为 `ValueError` 但消息子串错误；每一套实际均 `exit 1`、`FAIL 1`、`ERROR 0`。该临时目录在验证结束后由 `TemporaryDirectory` 清理；没有修改官方用例。
- **覆盖边界**：`tests/coverage-matrix.md` V2.3 明列部分 CLI（`-e`/stdin/REPL/`--json`）、精确消息/span、成对差分及大输入生成场景未进默认 `lfz test`；它们不能计入上述 248，也不能凭这条命令宣称“解释器所有功能每条路径均经一键黑盒验证”。课程所列基础语言功能已在默认集有对应 LFZ 用例；若要求字面意义的全部 CLI/边界场景都进一键集，当前仍有缺口。

## 第 3 项：LFZ 与 Python 性能对照

### 实际命令与结果

```powershell
python -B benchmarks/v2_python_scratch.py --lfz dist/lfz.exe --expected-sha e53ab45077573630e371fbc21ca70caf47ceb4a5ead80c9a1091ed2e477349d2 --output Temp/score23-20261207/python-comparison-full.json
```

`exit 0`，6 对同名 LFZ/Python 程序 × 各 3 档输入 = **18/18 单元有效**；每侧每单元 **2 次预热 + 5 次正式**，启动 noop 各 2 次预热 + 7 次正式。每次输出在 LFZ/Python 两侧逐字节相等（只做 CRLF→LF 归一），每次退出码均为 0；发布物 SHA 前后不变。原始每轮计时及所有轮的输出、退出码保存于 `Temp/score23-20261207/python-comparison-full.json`，SHA-256 `194DB7CAD68D4760704B45B314A5EB7CD20F5BFCB177FCEDCE682E03A8DCF703`。

整进程 wall 中位数（毫秒，**含启动、读入、解释和输出**）：

| 负载 | N | LFZ | Python |
|---|---:|---:|---:|
| numeric_loop | 10,000 / 100,000 / 1,000,000 | 12.841 / 24.485 / 149.329 | 40.737 / 49.885 / 148.063 |
| function_calls | 10,000 / 100,000 / 1,000,000 | 16.605 / 63.313 / 433.018 | 42.274 / 56.767 / 208.463 |
| recursion_fib | 20 / 24 / 28 | 21.034 / 73.523 / 442.158 | 43.680 / 45.904 / 85.896 |
| array_builtins | 1,000 / 10,000 / 100,000 | 15.595 / 14.919 / 37.465 | 49.044 / 49.648 / 67.935 |
| struct_ops | 5,000 / 15,000 / 40,000 | 18.039 / 30.141 / 59.138 | 41.980 / 46.788 / 58.579 |
| string_ops | 3,000 / 10,000 / 30,000 | 14.969 / 20.667 / 40.291 | 40.903 / 47.938 / 52.650 |

启动 noop 中位：LFZ **11.719 ms**、Python **41.377 ms**。LFZ 整进程中位数更短 **12/18**；较慢 6 格为 numeric 1M、function 100k/1M、fib 24/28、struct 40k。**这不表示 LFZ 计算吞吐整体领先**：启动占比显著，fib(28) 为 442.158 vs 85.896 ms，需同列呈现。

### 方法正确性与限制

- 六对程序均存在，LFZ 文件带 `#42`；同一 N 由标准输入提供。检查六对源码：循环求和、函数调用、递归、数组链、结构写入/求和、字符串处理意图对应；每轮最终结果由 harness 校验一致。这证明所选输入上的**可观察输出**一致，并非对内部操作严格等价的形式证明：例如 Python 数组链的 `map/filter` 为惰性迭代器，而 LFZ 为数组内建操作；两侧算法目标相同但分配方式不同。
- `benchmarks/v2_python_scratch.py` 校验所有预热/正式的 stdout 和退出码，**未把 stderr 为空作为有效性条件**；也未独立核对中间容器内容。`string_ops` 只输出长度等摘要，内部 `replace` 的等价性不能仅由最终摘要证明。不要把 18/18 输出一致表述为所有内部步骤的严格等价证明。
- 计时受同机进程调度与 Python 发行版影响；未绑核，未测 RSS；本轮仅单窗口。`docs/reports/performance.md`、`docs/reports/V2-python-comparison.md` 顶部仍是 v2.0.0 的历史正式对照，不可直接当作本次 v2.0.1 的数字；本报告和上述原始 JSON 是本次最新实测记录。

## 结论（严格按 `task-info.md`）

1. 第 2 项：**一条命令可执行默认完整黑盒集，248/248 通过；基础语言功能有 LFZ 用例对应。**不能声称全部可选 CLI/生成边界都由这一条命令覆盖，需向验收者说明 V2.3 列出的范围外项目。
2. 第 3 项：**LFZ 与同题 Python 的完整 6 对 × 3 档基准本次运行完成，18/18 输出一致、退出码 0，预热/多轮/中位数与原始数据齐备。**报告如实披露相对性能、对照语义边界与历史正式报告版本差异。
3. 以上不评价应用、不复用旧计时，也不把 R304 内部门槛纳入课程第 3 项通过条件；未改写其他角色维护的正式报告、测试或基准程序。
