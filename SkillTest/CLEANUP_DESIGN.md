# AG News 输出清理脚本设计（已批准）

只在脚本所在目录内处理 `ag_news_12000_out` 的五个明确文件名：`train.jsonl`、`validation.jsonl`、`test.jsonl`、`report.json`、`audit.jsonl`。使用 PowerShell `-LiteralPath`、仅处理文件；不存在时打印跳过，不递归、不用通配符、不接受路径参数。保留原始 CSV、12,000 行 JSONL、配置、样例、脚本、报告和其他产物。支持重复运行。相较于通配符或删除整个目录，固定清单的误删风险更低。脚本仅在用户运行时清理现有五个结果；测试只在 `SkillTest` 内的独立临时目录运行，不碰实际输出。
