# LFZ 课程验收讲解大纲（对应 29 页 PPT）

> 展示的是最终语言、解释器、测试、性能、指南与应用；PPT 正文不呈现评分权重、内部任务路径或对演示者的提醒。本大纲供现场讲解使用，命令在 PowerShell 下执行。

## 讲解路线

| 页码 | 展示内容 | 要讲清的判断与证据 |
|---|---|---|
| 1–2 | 项目及交付 | 五类工作和 Git 历史、演示材料均可按目录查验；不过度宣传。 |
| 3–4 | 语言来源与值模型 | F# 管道、Python 动态与换行、C/Rust 块与类型纪律、Elixir 占位的借鉴；LFZ 自身确定的 `data-last`、严格 bool、array 与统一 struct。 |
| 5–6 | 管道、`#42` 与错误 | `xs |> map(f)` 脱糖成 `map(f, xs)`；`#42` 只约束 `.lfz` 文件；loader 消费前导并保存源码行号。 |
| 7 | 调试范围 | **现行是分行成对的单分号 `; … ;`**：只记录范围内数据变量写入；提前退出不打印；旧 `;;` 已废弃。 |
| 8 | `enum`/`switch`/命名实参 | 结合状态机说明为什么需要显式状态集合、分支与清晰的多参数调用。 |
| 9–12 | Rust 解释器内部 | loader→lexer→parser/AST→evaluator/环境→CLI；说明树遍历而非字节码 VM 的理由与代价，位置 Span、作用域链、闭包 cell、递归预绑定、受控执行及 CSV native 内建。 |
| 13–15 | LFZ 黑盒测试 | 从规范行为建立正例、错误例、通道 oracle；76 自动发现 LFZ 文件 + 172 清单独立用例 = 248；4 组故意失败的隔离负控证明 runner 有判定力；说明默认集的边界。 |
| 16–18 | 六对通用性能对照 | 先讲方法：同题、同输入、输出一致、2 次预热 + 5 次正式、整进程 wall 中位数。P17 为数值循环/函数调用/递归；P18 为数组链/结构体/字符串，每组讲任务含义、规模及快慢，不把启动优势当成所有计算的优势。 |
| 19–20 | CSV→JSON 场景 | 同一 CSV 过滤 paid、按 region 求和并序列化 JSON：LFZ 是原生融合 `csvGroupSum`，Python 为 `csv.DictReader` + 用户层循环。P20 图展示当前 **LFZ 2.0.1** 三档实测；这是任务级优势，不是“LFZ 普遍快于 Python”。 |
| 21–22 | 人与 AI 指南 | 人类指南提交为 `submission/人类开发指南/` 的一篇易读 Markdown + 一份离线教学网页；P21 展示两者如何上手、查用和跟练。Agent skill 明确 `#42`、data-last、错误类、24 类陷阱及 check/run/核对步骤。指南是输入约束，真实执行才是验收。 |
| 23–26 | Agent 开发的应用 | `SkillTest/governance.lfz` 恰好 200 行；讲输入、校验、冲突回溯、按 `group_id` 划分、报告与审计。AG News 12,000 → 11,948；没有 `group_id`，不能证明同源文档不跨集合。 |
| 27–28 | Agent Team / Vibe coding | 人提出目标并审查；team-lead 统一调度；13 个专业角色各有写者边界，其中 verifier 独立验证。开发方法是明确事实源→分工实现→真实运行与人工核验。 |
| 29 | 现场核验 | 按下面的命令执行，结束后接受代码、测试和性能结果追问。 |

完整讲解约 **16–20 分钟**（含演示）；若现场限 **10 分钟**，重点讲 P2、P3、P5、P7、P9–11、P13–15、P16、P18、P19–20、P23–27，略过其余页面口述但保留供追问。

## 现场运行顺序

### 解释器与黑盒（仓库根目录）

```powershell
& .\dist\lfz.exe --version
$r = & .\dist\lfz.exe test --json | ConvertFrom-Json
"total=$($r.total) passed=$($r.passed) failed=$($r.failed) errored=$($r.errored)"
```

预期：`lfz 2.0.1`；`248 / 248`、`failed=0`、`errored=0`。`dist/lfz.exe` 是发布物，不在 Git 克隆中自动出现，可从发布资产获取或本机构建。

### 语言设计示例（仓库根目录）

```powershell
& .\dist\lfz.exe run .\examples\demos\debug_scope_story.lfz
& .\dist\lfz.exe run .\examples\demos\state_machine.lfz
```

观察：调试范围对 `sumTo` 的 `total` 输出末值，提前返回的范围不打印；状态机演示 `enum`、`switch`、命名实参和错误捕获。现场如时间有限，只执行第一条，第二条展示源码与已存输出。

### Agent 应用（先进入 `SkillTest`）

```powershell
Set-Location .\SkillTest
lfz check governance.lfz
lfz run governance.lfz -- sample_input.jsonl sample_config.json defense_out
Get-Content .\defense_out.report.json -Raw -Encoding UTF8
```

使用新输出前缀 `defense_out`，避免覆盖仓库内的 `sample_output.*`。运行目录必须是 `SkillTest`，参数仅能是当前目录的简单文件名。真实集已有报告可直接展示；如允许运行和覆盖原产物，再执行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\verify_real_dataset.ps1
```

该脚本重新运行应用，**覆盖 `ag_news_12000_out.*`** 后验证五个产物 SHA 不变；验证报告应有 `group_leakage_guarantee=false`。

## 性能结果说明

### 六类通用负载（本轮 LFZ 2.0.1）

| 负载与规模 | LFZ ms | Python ms | 代表什么 |
|---|---:|---:|---|
| 数值循环，1,000,000 | 149.329 | 148.063 | while/算术；两者接近 |
| 短函数调用，1,000,000 | 433.018 | 208.463 | 参数绑定/作用域开销；Python 更短 |
| fib 朴素递归，n=28 | 442.158 | 85.896 | 递归调用开销；Python 更短 |
| 数组链，100,000 | 37.465 | 67.935 | map/filter/sort/reduce；LFZ 更短 |
| struct 字符串键，40,000 | 59.138 | 58.579 | 动态记录写入/枚举；接近 |
| 字符串处理，30,000 | 40.291 | 52.650 | 文本内建；LFZ 更短 |

六对 × 三档 **18/18** 可观察输出一致；LFZ 12/18 档**整进程**较短。本轮逐轮原始计时及限制见 `.opencode/team/agents/team-lead/SCORE2-3-RECHECK-20261207.md` 和 `Temp/score23-20261207/python-comparison-full.json`。数组 LFZ 内建和 Python 惰性链不保证内部操作/分配相同；绝不说“LFZ 通用计算快于 Python”。

### CSV→JSON（2026-12-08 在当前发布物上重跑）

| 输入记录数 | LFZ ms | Python ms | Python/LFZ |
|---:|---:|---:|---:|
| 10,000 | 21.3268 | 92.1548 | 4.32× |
| 100,000 | 63.6709 | 250.6644 | 3.94× |
| 1,000,000 | 512.1014 | 1823.2571 | 3.56× |

冻结生成器 `benchmarks/t30/generate.py` 在 `Temp/ppt-builder/inputs/` 重建三档 CSV；三份输入 SHA 与 `docs/reports/T30-performance.md` 记录一致。`benchmarks/t30/driver.lfz` 与 `reference.py` 逐轮输出字节相等、两侧 exit 0 / stderr 空。每侧每档 2 预热 + 5 正式，交替执行，比较整进程 wall 中位数；当前 `dist/lfz.exe` SHA `E53AB450…49D2`。**新窗口仅测时间和输出**，不复用旧窗口的峰值内存结论，也不宣称独立时钟见证。逐轮原始数据：`docs/slides/csv-v201-20261208.json`（SHA-256 `E3E09CE3…E2B7658`）。

## 追问底线

1. `;;` 不是 LFZ 2.0.1 语法：见 `docs/spec/syntax.md` §31；现行是分行的 `; … ;`。
2. `#42` 属于 loader 对 `.lfz` 文件的前导检查；`-e`、stdin、REPL 不要求。
3. 黑盒 248/248 表示默认集通过；`tests/coverage-matrix.md` V2.3 仍列出默认集外的 CLI/精确诊断/大输入场景。
4. CSV 优势来自融合原生路径对 Python 用户层聚合；通用数值/函数/递归不占优，不能混为一谈。
5. AG News 没有可信 `group_id`，只能保证精确规范化文本不重复；文档级/改写泄漏未证明。
6. Agent Team 是分工与验证机制，不代表 Agent 输出天然正确；人负责需求、语义取舍和最终验收。
