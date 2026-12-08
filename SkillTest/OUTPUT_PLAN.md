# LFZ Console Output Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 运行时输出可读的阶段进度和完整结果，保留原有数据产物与确定性。

**Architecture:** 在既有 `governance.lfz` 的关键阶段 `print`；复用已计算的 `quality`、`split_stats` 和 `warning`，不另算独立统计。PowerShell 黑盒测试检查 stdout 和输出文件。

**Tech Stack:** LFZ 2.0.1+，PowerShell；不引入依赖。

**Spec:** `OUTPUT_DESIGN.md`

## Global Constraints

- 只修改/读写 `SkillTest` 内文件，保留原有 JSONL/报告/审计的内容、命名和行为。
- 输出每 1,000 输入行一次进度，最后不足 1,000 行再打印一次；0 行要有结束进度。
- 最终摘要含原因、实际集合数/比例、每个配置标签数、缺组告警和五个产物路径，无行数上限、无时间戳。

## Review Focus

- 空输入：必须打印 0/0 且不除零（Task 1 测试）。
- 1,001 行：1,000/1,001 与 1,001/1,001，终点不重复（Task 1 测试）。
- 整千行：最终进度仅一次（Task 1 测试）。
- 标签或原因计数为零：打印全部配置标签，非零原因才显示（Task 1 测试）。
- 输出写入报错：不能提前打印“全部完成”（Task 1 测试或代码复核）。

---

### Task 1: 阶段进度及结果摘要

**Files:**
- Modify: `governance.lfz`
- Modify: `test_governance.ps1`
- Modify: `verify_real_dataset.ps1`
- Modify: `README.md`

**Interfaces:**
- Consumes: 现有 `rows`、`cfg`、`quality`、`split_stats`、`warning` 和五个输出路径。
- Produces: `lfz run governance.lfz -- ...` 的 stdout 为阶段进度及摘要；文件格式保持原样。

- [x] **Step 1:** 先在 `test_governance.ps1` 增加 5 行、空文件、1,001 行和 1,000 行的 stdout 断言；在真实数据复验脚本断言 12,000/12,000、保留数、缺组数。
- [x] **Step 2:** 运行 `powershell -NoProfile -ExecutionPolicy Bypass -File .\test_governance.ps1`，确认因缺失终端信息失败。
- [x] **Step 3:** 在 `governance.lfz` 添加阶段提示、每千行/末尾进度，以及只使用最终报告已计算值的完整摘要；成功写出每个文件后再打印对应路径。
- [x] **Step 4:** 更新 `README.md`，用 `lfz check governance.lfz`、黑盒脚本、`verify_real_dataset.ps1` 和样例运行复验；核对原报告及审计输出没有变。

## Self-review

设计唯一新增行为是终端输出，测试同时钉住周期进度、收尾统计、缺组边界及原文件确定性；无交叉任务接口，保持原实现原地增量修改。
