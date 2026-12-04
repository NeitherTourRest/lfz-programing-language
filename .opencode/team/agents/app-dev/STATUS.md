# app-dev — 工作状态
> 最后更新：2026-12-04 by app-dev（候选02 绑定刷新）

## 当前状态
**sortviz 与固定 golden 已绑定最终候选02；16/16 自检通过，golden 未重录。**

- 候选：`Temp/V2/candidate-02/lfz.exe`，1,488,384 B，`lfz 2.0.0`，SHA-256
  `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`（前后一致）。
- 自检（默认命令，自动含 V1 复跑→16 项）：
  `python -B app/verify_sortviz.py --output Temp/V2/app-verify/candidate-02-default-16.json`
  → `{"passed": 16}`，exit 0。
- golden 字节与候选01 **逐字节一致**：默认 4152 B `098c6f89…`、自定义 1654 B `88b11430…`
  → 未使用 `--record-golden`；manifest 仅把 `candidate_sha256` 改为 02 并保留
  `candidate_sha256_previous`（01），manifest SHA `d2a2c80d…c95935`。
- 150 次自测：默认/自定义两次运行均 `自测 150 次排序，失败 0 次`；`[校验通过]`×10。
- `app/t30_orders`（候选02）：15/15 PASS（`Temp/V2/app-verify/t30-orders-candidate-02/`），
  `main.lfz`/oracle/断言未改。

## 本轮变更（候选01 → 02）
- `app/verify_sortviz.py`：默认 `--lfz` → `Temp/V2/candidate-02/lfz.exe`；
  `FROZEN_CANDIDATE_SHA` → `7088db02…fbd39`；新增 `LEGACY_V1_SHA`（`e7c2cd40…8194`）守卫：
  `--legacy-v1-exe` 若给 V2 二进制 → **exit 2 明确拒绝**；默认只在
  `Temp/V2/archive/lfz-v1.4.0.exe` 存在时自动复跑 V1（`--no-legacy-v1` 可跳过 → 15 项）。
- `app/golden/v2/manifest.json`：`candidate_sha256` → 02 + `candidate_sha256_previous` + note。
- `app/golden/README.md`：当前绑定 02、历史 01、发布后归档路径说明。
- `app/README.md`：候选路径/SHA/版本（2.0.0）、命令、legacy 规则。
- `app/DEV_RECORD.md`：§9 顶部时点说明（9.1–9.8 为候选01 迁移史）+ 新增 **§9.9 最终候选02 复核**。
- `docs/reports/V2-app.md`：当前候选段 → 02（1,488,384 B / 2.0.0 / 825 / 248），历史段保留。
- **未改** `app/sortviz.lfz`（SHA 不变）、`app/t30_orders/*`、`app/golden/v1/v2` 的 stdout 字节。

## Legacy V1 处理（发布影响）
- 发布时 `dist/lfz.exe` 会换成候选02；旧 dist 由 release-manager 归档到
  `Temp/V2/archive/lfz-v1.4.0.exe`。本轮已按当前 v1.4.0 dist 预放同字节归档
  （1,209,344 B，`e7c2cd40…8194`）用于自检；若 release-manager 覆盖为同字节无影响。
- 脚本**没有**指向 dist 的隐式回退；任何非 v1.4.0 的 `--legacy-v1-exe` 直接拒绝。

## 阻塞 / 需支持
无。未发现候选02 不一致；golden/stdout 完全一致，未触发“停止并报告”条件。

## 下一步
- verifier 用候选02 独立复跑（报告须新路径）；PPT 用候选02 + 新 README 命令。
- 后续候选03 需 `--lfz` + `--expected-sha`；golden 仅在有意变更且评审后重录。

## 关键经验
- 换候选只改“绑定”，golden 字节不动；先预检 golden 相等再改默认值，避免误重录。
- legacy 检查必须绑定 **v1 二进制 SHA**，否则发布后会把 V2 当 V1 跑出误导性失败。
- 默认“归档存在才自动复跑”既保证 16/16，又不让 V1 复跑成为隐式 dist 依赖。
