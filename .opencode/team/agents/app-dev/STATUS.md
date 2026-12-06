# app-dev — 工作状态
> 最后更新：2026-12-06 by app-dev（清理后路径收尾）

## 当前状态
**应用默认命令开箱即用；当前/演示文档不再引用已清理的 `Temp/V2` 路径（历史段已标注）。**

- 发布物：`dist/lfz.exe`，1,488,384 B，`lfz 2.0.0`，SHA-256
  `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`（前后一致）。
- `python -B app/verify_sortviz.py --output <新路径>` → **16/16**，exit 0
  （最新：`Temp/audit-sortviz-manifest-note.json`，manifest 改动后复跑）。
- `python -B app/t30_orders/verify.py --binary dist/lfz.exe` → **15/15**，exit 0。
- golden 字节不变：默认 4152 B `098c6f89…`、自定义 1654 B `88b11430…`；
  manifest 因 `candidate_note` 改写，SHA 变为 `780c7b23…ec6f2`（文档引用已同步）。
- `app/sortviz.lfz` 未改（归一 SHA `235cd338…1f1a`）。

## 本轮变更（路径收尾）
- `app/golden/v2/manifest.json`：`candidate_note` 的 V1 复跑路径 →
  `dist/archive/lfz-v1.4.0.exe`；绑定描述改为 V2.0.0 发布物。
- `app/DEV_RECORD.md`：
  - 演示命令 `./Temp/V2/candidate-02/lfz.exe` → `./dist/lfz.exe`（§7；指向 §9.10）。
  - §9 前言与 §9.9 增加“历史路径已随发布清理删除，证据见 `docs/reports/V2-app.md`
    与文字转录”；§9.1–§9.9 的 Temp 路径保留为历史。
  - 引用 manifest SHA 更新为 `780c7b23…`。
- `docs/reports/V2-app.md`：manifest SHA 同步。
- 上一轮已完成：脚本默认 `dist/lfz.exe`/`Temp/app-verify`/`dist/archive`；
  t30_orders 默认 SHA → V2；README/golden README 当前段同步。
- 未改：`app/sortviz.lfz`、golden 字节、oracle；未提交/委派。

## 复核
- `git grep -n 'Temp/V2' -- app` 剩余命中全部位于 §9 历史段（含“已随发布清理删除”
  前言/§9.9 免责）与 `app/golden/README.md` 的历史采集说明；当前/演示段为 0。
- `git -c core.whitespace=cr-at-eol diff --check`（我的文件）exit 0。

## 阻塞 / 需支持
无。观察（不代改）：SKILL.md §6.10.2 引用的 `Temp/V2/app-verify/skill-l2-repro.txt`
已随清理删除，建议 ai-dx 改引 `app/DEV_RECORD.md` §9.7 或重建到 `Temp/app-verify/`。

## 下一步
- verifier 用默认命令独立复跑；新候选需 `--lfz` + `--expected-sha` 绑定。

## 关键经验
- 当前/演示路径必须指向发布物（`dist/...`）；历史 Temp 路径保留时要有明确免责句。
- 改 manifest 任何字段都会改 manifest SHA，需同步所有引用点。
