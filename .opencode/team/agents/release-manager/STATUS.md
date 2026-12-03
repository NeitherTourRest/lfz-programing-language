# release-manager — 工作状态

> 最后更新：2026-12-03 23:52 by release-manager

## 当前状态：T30 本地发布完成（v1.4.0，未 push）

- 分支：`t30-csv-agent-guard`，base `e09dfef`（T29 收口）。本轮在本地完成 T30 逻辑提交、annotated tag、dist 候选与交付清单；**未 push、未 merge `main`、未改主工作区**。
- 发布物：`dist/lfz.exe` = `Temp/T30/functional-candidate-02/lfz.exe` 同字节副本，**1,209,344 B**，SHA-256 **`E7C2CD40CFB721113CC5E33D4956EF2C46E31BEAB70FBCC2B3C3D2264CEA8194`**（`dist/` 被忽略，不入库）。
- 版本锚点：annotated tag **`v1.4.0`**，指向包含交付清单与收工记录的最终提交。tag 对象 SHA 与外层最终回执一致，可用 `git rev-parse v1.4.0` 复核。
- 本机复跑：`dist\lfz.exe test --json` → exit 0、**229/229**、failed/errored=0；`python -B app\t30_orders\verify.py --binary dist\lfz.exe` → exit 0、**15/15**。日志与哈希在 `docs/reports/T30-release-evidence/`。
- 交付清单：`docs/reports/delivery-checklist.md` 顶部新增「2026-12-03 T30 最终交付复核」节（8 项位置/命令/状态、tag/commit、dist SHA、性能/R304/Agent 结论、G1–G7 缺口）。

## 本轮提交结构（按关注点原子拆分）

1. 仓库策略：忽略 21 MB 基准输入、夹具/评估/结果字节保真；后续追加源码字节保真。
2. 源码 + spec（记录解构、CSV 内置、T30 契约）。
3. 黑盒测试与迁移证据（229 默认 / 56 扩展 / 旧 182 保全）。
4. 人类指南与 AI skill。
5. 订单应用与独立复核。
6. CSV benchmark harness、窗口证据、R304。
7. 独立资源见证脚本。
8. Agent 对照材料、评分器与审计。
9. PPT、演示稿、QA。
10. 其余实现/审阅报告。
11. 团队记录与审阅 diff。
12. 最终交付清单与本机发布日志。

完整哈希见交付清单 §D 与 `git log --oneline e09dfef..v1.4.0`。

## 进行中

无。

## 阻塞

无。已知缺口均为口径/环境项，已在清单 G1–G7 记录：Agent 未证实收益（N=4、token 超 32k、顺序/并发未控）、Linux 未在候选 02 复跑、PPT 未逐页目检/未导 PDF、`budget_ok` 恒 true 与 raw transcript、21 MB 输入不入库可重建、dist 不入库、性能限本机 native 融合 API。

## 下一步（需 team-lead 决策）

1. 是否将 `v1.4.0` 与分支推送/合并（我未执行；需明确授权）。
2. 答辩前 PPT 逐页目检并导出 PDF。
3. 如需 Linux 结论，另开候选 02 的 WSL/Linux 复跑与独立记录。

## 关键经验

- **大输入策略**：`benchmarks/t30/results/inputs/` 3 个 CSV 共 21,818,050 B，保留 `generate.py`（seed 20261203）、窗口 freeze/manifest 与报告 SHA；`.gitignore` 明确「可重建」，未删工作区文件。
- **字节保真**：T30 夹具含 BOM、非法 UTF-8、引号内 LF、裸 CR，且 `HIDDEN.sha256`/窗口 manifest 绑字节；对相关目录设 `-text`。候选 02 的 28 文件源码清单按 LF 计算，故对 `src/**`、`Cargo.toml`、`Cargo.lock` 设 `-text`，避免 Windows autocrlf 检出后清单失配。
- **EOL 噪声**：`.opencode/agents/*.md` 与 `opencode.json` 仅 CRLF 统计差异、内容与 HEAD 相同；`git add` 刷新 stat 后即干净，未产生空提交。
- **diff --check**：`-text` CRLF 文件用 `git -c core.whitespace=cr-at-eol diff --check`；审阅 `.diff` 快照含真实空行空格，按目录设 `whitespace=-blank-at-eol`，不改证据内容。
- **提交信息**：长中文正文含 `–`/`…` 时 PowerShell 扫描器可能拒绝整条命令，改用 `Temp` 下消息文件 + `git commit -F` / `git tag -F` 更稳。
- **tag 自指限制**：tag 对象 SHA 不能写进被 tag 的提交本身（会改变提交哈希）；对象 SHA 记录在最终回执，提交内只写 tag 名与指针语义。
