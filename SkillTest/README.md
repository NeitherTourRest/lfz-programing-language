# 离线 AI 训练数据治理工具（LFZ）

在 `SkillTest` 中运行，要求 PATH 中有 `lfz`：

```powershell
lfz check governance.lfz
lfz run governance.lfz -- sample_input.jsonl sample_config.json sample_output
powershell -NoProfile -ExecutionPolicy Bypass -File .\test_governance.ps1
```

运行时 stdout 会打印输入行数、校验进度（每 1,000 行及最后一行）、裁决与分组阶段、写出的各文件路径和最终摘要；摘要列出保留/剔除数、非零剔除原因、每个集合的数量/实际比例/组数、每个配置标签的数量及缺少 `group_id` 的防泄漏告警。**终端摘要不截断行数**；每条样本的保留/剔除原因仍记录在 `.audit.jsonl`，不会把全部样本逐条刷到终端。完成提示只在报告写出成功后打印。

样例运行的部分输出：

```text
stage input | file=sample_input.jsonl rows=5 policy=drop_all
stage validation | start
progress 5/5
stage decision | policy=drop_all
stage grouping | retained=4 groups=3
stage output | start
...
stage summary
kept=4 removed=1
quality duplicate_text=1
...
missing_group_id=1 group_leakage_guarantee=false
complete
```

仅接受**当前工作目录下的简单文件名**（英文字母、数字、`_`、`-`、`.`），不接受绝对路径或子目录；请在 `SkillTest` 内运行，避免访问其余目录。用法：`lfz run governance.lfz -- INPUT.jsonl CONFIG.json OUTPUT_PREFIX`。输出不允许覆盖输入/配置文件。数据量大时须留意内存：程序全量读取，且 LFZ 的数组构建可能增加复制开销。无需网络、外部模型或 Python。

## 输入

JSONL 每行一个 JSON 对象。必填 `id`、`text`、`label`、`source`：均为非空字符串，`label` 必须属于配置 `labels`。可选 `group_id`：存在时须为非空字符串；相同原始文档的段落或同一对话的问答必须共用它。多余字段忽略。允许末尾换行，文件中的其他空行算无效记录。

配置 JSON 例如：

```json
{"labels":["positive","negative"],"ratios":{"train":0.8,"validation":0.1,"test":0.1},"conflict_policy":"drop_all"}
```

三个比例均非负、总和为 1；支持 0，按组划分时实际比例可能偏离目标。`conflict_policy` 可省略（默认 `drop_all`），也可设 `keep_first`。不接受空标签或重复标签。

## 裁决与泄漏边界

按行号顺序处理。非法记录、重复 ID（首条格式有效记录占用 ID）、规范化后空文本剔除。规范化会裁剪首尾空白、把制表符/回车/换行变为空格、折叠连续普通空格；保留大小写和标点。相同规范化文本、相同标签只留第一条；不同标签时，`drop_all` 剔除该文本全部候选记录，`keep_first` 留第一条。重复文本即使来自不同 `group_id` 也不跨集合。

最终保留样本按 `group_id` 整组进入同一集合，`source` 只用于溯源（渠道名称不是同源组），不基于语义相似度猜测同源。缺 `group_id` 的每条样本视作单独组：**仅能保证规范化后完全相同的文本不跨集合，不能保证同一原始文档的不同片段不泄漏**。质量报告会标记此限制。即使全有 `group_id`，保证仍依赖上游正确赋值。

## 输出

- `PREFIX.train.jsonl`、`.validation.jsonl`、`.test.jsonl`：`id`、`normalized_text`、`label`、`source`，如有则含 `group_id`。
- `PREFIX.audit.jsonl`：输入每行一条，包含 `line`、`id`（如可解析）、`status`、`reason`、`related_line`、`split`；`kept` 表示保留，其他原因见报告 `quality`。
- `PREFIX.report.json`：总量、剔除原因计数、保留样本的来源计数及组数、缺组数、各集合标签计数/组数及目标数量和实际比例、泄漏保证说明。

相同输入文件、配置文件及原始行顺序生成逐字节相同的结果；采用输入顺序而非随机分组，不能把此功能误当作统计随机抽样。输出文件会覆盖同名已有文件，请使用独立前缀。

## 真实数据实测

参见 [`REAL_DATA_REPORT.md`](REAL_DATA_REPORT.md)：从 AG News 120,000 行原始训练集提取 12,000 行实测，附来源、哈希、转换脚本、复验命令及缺少 `group_id` 时的保证边界。

反复运行 AG News 治理前，可在 `SkillTest` 中清理上次的五个输出文件：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\cleanup_ag_news_outputs.ps1
lfz run governance.lfz -- ag_news_12000.jsonl ag_news_config.json ag_news_12000_out
```

清理脚本只删除 `ag_news_12000_out.{train,validation,test}.jsonl`、`ag_news_12000_out.report.json`、`ag_news_12000_out.audit.jsonl`；不删除原始 CSV、输入 JSONL、配置或其他输出。缺少的文件只提示跳过，可重复执行。隔离验证：`powershell -NoProfile -ExecutionPolicy Bypass -File .\test_cleanup_ag_news.ps1`。
