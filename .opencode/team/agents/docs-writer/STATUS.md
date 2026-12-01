# docs-writer 状态

## 当前（2026-12-01）

已完成“当前状态”类文档到 2026-12-01 实测事实的刷新，历史证据原文（T11–T29 各段）未改。数据源为 `Temp/2026-12-01/facts.md`。

- 改动文件（9）：`README.md`、`docs/guide/README.md`、`docs/guide/reference.md`、`docs/guide/testing.md`、`docs/guide/tutorial.md`、`docs/guide/architecture.md`（未跟踪新文件，新增模块一览表）、`docs/guide/line-processing.md`、`docs/guide/subprocess.md`、`docs/guide/ai/README.md`（仅顶部方块）。
- 核心口径：Windows 726 Rust / 182 黑盒 / 77 内置 / 13 错误类；Linux（WSL2 Ubuntu 24.04）构建成功、693/726（33 项 Windows 专属不参与）、182/182 黑盒、sortviz exit 0、exec/httpRequest Unsupported；T29 性能 19/19 门槛 PASS，struct_ops 8000 中位 15.2285 ms（-82.98%）。
- 新增内容均带 `2026-12-01` 与证据路径；未 commit。

## 待处理 / 需 team-lead 知会

0. **2026-12-01 补丁（R304 口径收口）**：`docs/guide/README.md` §2 首句改为“项目级 R304 已由 T29 于 2026-11-21 通过（19/19），仍属候选、未打正式标签”；§1 末尾加“功能页 R304 OPEN 属 T14–T20 历史口径”提示；`docs/guide/ai/README.md` 第 75 行同口径改写，并在顶部方块补一句“正文中 T14–T20 的 R304 OPEN 为历史口径”。未批量改其他功能页，未动历史报告。
1. **任务书与 spec 冲突**：任务书写 `findIndex` 未命中返回 `-1`、回调收到 `(元素, 下标)`；spec `semantics.md` §28 / `interface-contract.md` §28 与 `src/builtins.rs::h_find_index` 均为“未命中 `nil`、单参回调”。文档按 spec 写 `nil` / 单参，请 team-lead 复核任务书表述。
2. `README.md` 与 guide 已链接 `docs/reports/linux-compatibility.md`，该文件目前尚不存在（facts 称“即将生成”），生成后需确认可达。
3. `docs/guide/ai/README.md` 正文 §10 仍有“76 个内置”当前计数，属 ai-dx-engineer 领地，仅顶部方块已由我更新，未改正文。

## 历史

- 2026-11-21，`docs/guide/architecture.md` 架构导读交付（22 个相对链接核对、3 个函数路由本地实跑）。
- 2026-11-18，T27 findIndex 指南验收完成（team-lead 在候选 4816058d 实跑 3/3，SHA256 初末一致）。

无阻塞。
