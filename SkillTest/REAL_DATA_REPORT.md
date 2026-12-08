# AG News 真实数据实测（2026-12-07）

## 数据来源与转换

- 来源：[AG News 训练集 CSV](https://github.com/mhjabreel/CharCnn_Keras/blob/master/data/ag_news_csv/train.csv)，[原始数据说明](https://github.com/mhjabreel/CharCnn_Keras/blob/master/data/ag_news_csv/readme.txt)；已下载到本目录 `ag_news_train.csv`，共 **120,000** 条。
- 原始 CSV SHA-256：`76A0A2D2F92B286371FE4D4044640910A04A803FDD2538E0F3F29A5C6F6B672E`。
- 使用 `prepare_real_dataset.ps1` 从每类按原始顺序各取 3,000 条，共 **12,000** 条，生成 `ag_news_12000.jsonl`，SHA-256：`5518259AC176064EC9E60BD41DFEA9E38338B11AE1FA55086329E005493E7042`。标签按原始 `classes.txt` 映射为 World / Sports / Business / Sci/Tech；`text` 为标题加空格加描述，`id` 为原始训练集 CSV 行号，`source` 为数据集渠道。
- 原始 CSV 未提供可验证的原始文档/对话分组 ID，转换**没有伪造 `group_id`**。AG News 卡片标注许可证 `unknown`；原始说明称供研究等非商业活动使用，本地实测不等于取得其他用途的授权。

## 运行命令

在 `SkillTest` 内执行：

```powershell
curl.exe --ssl-no-revoke --fail --location --output ag_news_train.csv "https://raw.githubusercontent.com/mhjabreel/CharCnn_Keras/master/data/ag_news_csv/train.csv"
powershell -NoProfile -ExecutionPolicy Bypass -File .\prepare_real_dataset.ps1
lfz check governance.lfz
lfz run governance.lfz -- ag_news_12000.jsonl ag_news_config.json ag_news_12000_out
powershell -NoProfile -ExecutionPolicy Bypass -File .\verify_real_dataset.ps1
```

实跑时 `lfz run` 退出码 0；一次命令计时约 **0.97 秒**（仅本机该次运行，不作为性能承诺）。

## 实测结果

| 指标 | 数量 |
|---|---:|
| 输入 JSONL | 12,000 |
| 保留 | 11,948 |
| 剔除：相同规范化文本、相同标签 | 40 |
| 剔除：相同规范化文本、不同标签（`drop_all`） | 12 |
| 其他校验剔除 | 0 |
| 缺少 `group_id` 的保留样本 | 11,948 |
| 审计日志 | 12,000 行 |

| 输出集合 | 数量 | 实际比例 | World | Sports | Business | Sci/Tech |
|---|---:|---:|---:|---:|---:|---:|
| train | 9,558 | 79.9967% | 2,462 | 2,353 | 2,350 | 2,393 |
| validation | 1,195 | 10.0017% | 268 | 327 | 314 | 286 |
| test | 1,195 | 10.0017% | 263 | 314 | 322 | 296 |

`verify_real_dataset.ps1` 独立核对：输入/输出/审计行数；所有保留样本的规范化文本全局不重复；缺组告警存在；同一输入和配置重新运行后，**五个产物的 SHA-256 均不变**。

运行时终端会按每 1,000 行显示进度；复验脚本还检查了最后的 `progress 12000/12000`、`kept=11948 removed=52` 和 `missing_group_id=11948`。

**防泄漏边界：** 这批真实数据没有 `group_id`，只能验证精确规范化重复文本不跨集合，**不能验证同一篇新闻的不同片段或转载改写不跨集合**；报告中的缺组标记为 `false`（`group_leakage_guarantee`），不得把此结果解读为文档级防泄漏已证明。
