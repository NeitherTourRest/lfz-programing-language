# LFZ 离线数据治理工具 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 将 `DESIGN.md` 落实为可运行、可重现、能审计分组防泄漏边界的 LFZ 应用。

**Architecture:** `governance.lfz` 负责配置与逐行校验、全量文本裁决、整组分配和文件输出；`test_governance.ps1` 使用 PATH 中的 LFZ CLI 做黑盒断言。输入输出只允许工作目录下的简单文件名，运行目录固定为 `SkillTest`。

**Tech Stack:** LFZ 2.0.1+；Windows PowerShell 测试脚本；LFZ 标准内置函数，无第三方依赖。

**Spec:** `DESIGN.md`

## Global Constraints

- 只读写 `SkillTest` 内文件；不访问外部 AI 服务、不训练模型、不修改项目其他目录。
- `.lfz` 第一行 `#42`；一行一语句；LFZ `bool` 条件、data-last 内置、`jsonParse/jsonStringify`、`readFile/writeFile`。
- `id/text/label/source` 必须是非空字符串；可选 `group_id` 是非空字符串。
- 冲突默认 `drop_all`，可选 `keep_first`；`source` 不作同源键。
- 组整体划分，缺组只声明精确去重保证；输入行顺序稳定、输出确定。

## Review Focus

1. `text` 仅空白或含 `\t\r\n`：规范化后空文本剔除（Task 1 测试）。
2. 重复 ID 出现在格式不合法样本后：首个格式有效样本才占用 ID（Task 1 测试）。
3. 同一文本不同标签在已读多行后出现：`drop_all` 回溯全部剔除；`keep_first` 保留首条（Task 2 测试）。
4. 两组跨 `group_id` 的精确重复、同组不同文本：去重且完整分组（Task 2 测试）。
5. 缺组、偏斜大组、不合法配置或越界路径：报告告警、近似比例或明确失败（Task 3 测试）。

---

### Task 1: 输入契约与规范化

**Files:**
- Create: `governance.lfz`
- Create: `test_governance.ps1`
- Create: `sample_config.json`
- Create: `sample_input.jsonl`

**Interfaces:**
- Consumes: `argv()` 为 `[INPUT.jsonl, CONFIG.json, OUTPUT_PREFIX]`。
- Produces: `normalize(text)` 返回标准文本；`validate_config(config)` 返回受检配置；每条记录统一用 `{line, id, text, label, source, group_id, status, reason, related_line, split}` 保存。

- [x] **Step 1: 写失败黑盒测试**：PowerShell 建立测试输入并调用 `lfz run governance.lfz -- ...`；断言空白文本、非法标签、错误字段、JSON 解析错误及重复 ID 均有对应的 audit 理由；无效配置及包含 `..` 的路径 exit 2。
- [x] **Step 2: 运行测试确认失败**：`powershell -NoProfile -ExecutionPolicy Bypass -File .\test_governance.ps1`；预期失败，应用尚未实现。
- [x] **Step 3: 实现最小配置/输入/规范化与校验**：严格检查参数为简单文件名，配置标签及比例，按行解析 JSONL；格式有效 ID 才占位。样例用两个标签和三段比例。
- [x] **Step 4: 运行 `lfz check governance.lfz` 与黑盒测试，修至本任务断言通过**。

### Task 2: 冲突裁决与完整分组

**Files:**
- Modify: `governance.lfz`
- Modify: `test_governance.ps1`

**Interfaces:**
- Consumes: Task 1 的候选记录及校验结果。
- Produces: 每条输入行的最终 `status/reason/related_line/split`；保留样本的固定 train/validation/test 归属。

- [x] **Step 1: 写失败测试**：相同标准文本跨组重复及异标签冲突；两种冲突策略分别断言所有行的最终决定；同组不同文本总在一侧。
- [x] **Step 2: 运行测试确认新断言失败**。
- [x] **Step 3: 实现全量文本桶裁决**：按首次候选文本决定，冲突时默认撤销全桶、可选保留首条；审计完整；只对最终保留行建立 group 桶，再按首次出现顺序、分组容量和三项目标差距分配，固定 tie-break 顺序 train/validation/test。
- [x] **Step 4: 运行 `lfz check governance.lfz` 和黑盒测试，确认通过**。

### Task 3: 输出、报告与使用说明

**Files:**
- Modify: `governance.lfz`
- Modify: `test_governance.ps1`
- Create: `README.md`

**Interfaces:**
- Consumes: Task 2 完整审计和分组分配。
- Produces: `PREFIX.{train,validation,test}.jsonl`、`PREFIX.report.json`、`PREFIX.audit.jsonl`；无 group 的限缩保证说明。

- [x] **Step 1: 写失败测试**：断言输出行数/标签计数/报告质量计数、缺组告警和偏斜组实际比例；相同输入配置连续运行后所有输出字节完全一致。
- [x] **Step 2: 运行测试确认新断言失败**。
- [x] **Step 3: 实现数据/审计/报告输出及中文 README**：所有输入行一条最终审计；报告区分剔除原因，报告目标和实际比例；说明内存使用与不可保证的情形。
- [x] **Step 4: 运行 `lfz check governance.lfz`、黑盒脚本和样例 `lfz run governance.lfz -- sample_input.jsonl sample_config.json sample_output`，核对退出码与产物；不修改 `SkillTest` 外内容**。

## Self-review

`DESIGN.md` 的字段校验、规范化、全量冲突处理、按组划分、5 类输出和确定性分别覆盖于 Task 1/2/3。实现顺序为每任务先红后绿；禁止 commit（项目 Git 纪律由专人负责）。任务接口中的字段名和产物后缀与设计一致。
