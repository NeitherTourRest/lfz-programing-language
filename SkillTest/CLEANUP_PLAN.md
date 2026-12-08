# AG News Output Cleanup Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 提供可重复运行、安全地清理五个 AG News 治理输出文件的 PowerShell 脚本。

**Architecture:** `cleanup_ag_news_outputs.ps1` 依据 `$PSScriptRoot` 定位五个固定文件，逐个检查并删除；测试将脚本复制到 `SkillTest` 内独立目录，核对删除、保留和重复执行。

**Tech Stack:** Windows PowerShell；无第三方依赖。

**Spec:** `CLEANUP_DESIGN.md`

## Global Constraints

- 仅在 `SkillTest` 读写；实际 `ag_news_12000_out.*` 在开发/测试时不得删除。
- 不用通配符、不递归，不接受用户路径；仅固定五个文件名，缺失不报错。

## Review Focus

- 从其他工作目录调用：仍只操作脚本所在目录（Task 1 测试）。
- 五个文件仅部分存在：已存在的删除，缺失的跳过（Task 1 测试）。
- 原始 CSV、输入 JSONL、配置和其他前缀的结果：保持不变（Task 1 测试）。
- 同名目录：不递归删除（Task 1 测试）。
- 第二次运行：成功并全部提示跳过（Task 1 测试）。

---

### Task 1: 实现与复验

**Files:**
- Create: `cleanup_ag_news_outputs.ps1`
- Create: `test_cleanup_ag_news.ps1`
- Modify: `README.md`

**Interfaces:**
- Consumes: 脚本所在目录中的五个指定输出文件。
- Produces: 每个目标的删除或跳过信息；仅删除现存的五个普通文件。

- [x] **Step 1:** 编写隔离黑盒测试：复制待测脚本到新建的 `SkillTest` 测试目录，创建五个目标和受保护文件；断言第一次删除、其余未动、第二次全部跳过；再验证从其他目录调用。
- [x] **Step 2:** 执行 `powershell -NoProfile -ExecutionPolicy Bypass -File .\test_cleanup_ag_news.ps1`，确认因脚本尚不存在而失败。
- [x] **Step 3:** 实现固定清单清理脚本并在 `README.md` 写明运行命令及保留范围。
- [x] **Step 4:** 运行隔离黑盒测试，检查真实的五个 AG News 输出仍存在，并确认其他现有测试不受影响。

## Self-review

唯一交付行为是按固定清单删除五个文件；测试覆盖定位、安全范围、缺失与重复运行，不在开发时操作真实数据。不得自行 commit（项目 Git 纪律由专人负责）。
