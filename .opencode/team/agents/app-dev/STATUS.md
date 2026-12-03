# app-dev — 工作状态
> 最后更新：2026-12-03 by app-dev

## 当前状态
T30 订单示范已迁移到**固定功能候选 02**并复核通过：
`python -B app/t30_orders/verify.py --binary Temp/T30/functional-candidate-02/lfz.exe`
实跑 **15/15 PASS、退出码 0**；候选 02 SHA 前后一致
`e7c2cd40…cea8194`。候选 01 证据保留在 `Temp/T30-orders/`，未被覆盖；
候选 02 证据在 `Temp/T30-orders-candidate-02/`。

## 本轮变更（候选01 → 候选02）
- `verify.py`：默认 `EXPECTED_SHA` → `e7c2cd40…cea8194`；默认证据目录 →
  `Temp/T30-orders-candidate-02/`（避免默认运行覆盖 01）；docstring 同步。
  **保留 `--expected-sha` 显式覆盖**（例如审计 01：
  `--expected-sha f95889… --work Temp/T30-orders`）。
- `README.md` / `DEV_RECORD.md`：候选路径/SHA/证据目录更新为 02；新增 §5.6 候选 02
  复核记录；候选 01 仅作为首次交付历史与显式覆盖示例保留。
- **未改**：`main.lfz`（SHA `c23a4f4c…`）、`sample_orders.csv`（`4476fafd…`）、
  oracle 逻辑、任何用例期望（示例脚本/预期未动）。

## diff-check（真实）
- 01 vs 02 证据逐文件比较：6 个成功例 `expected.json` **6/6 字节相同**；
  6 个成功例 `output.json` **6/6 字节相同**；15 例 `exit.txt` **15/15 相同**。
- 02 `results.json`：`sha256_before == sha256_after == expected == e7c2cd40…`，
  `status=completed, 15/15`。
- 02 辅助证据：`check-evidence.json` exit 0/空；`sample-run.json` exit 0、26 字节、
  无尾 LF、输出 SHA `44df02e6…`（与 01 相同）；`explain-evidence.json` exit 0。
- 01 `results.json` 仍为候选 01（expected `f95889a6…`），15/15，未改。

## 阻塞 / 需支持
无。未发现解释器/内置缺陷，未提交缺陷单。T30 完整认证仍依赖另一条工作流的
55 项新黑盒与运行中取消/资源时序补证，本示范不代为宣称。

## 下一步
- 交 verifier 按 R-512 独立复核：**传候选 02 路径**
  `Temp/T30/functional-candidate-02/lfz.exe`（或任何 SHA 等于 `e7c2cd40…` 的二进制）。
- 供 ppt-presenter 取 02 演示素材（一命令报表 + `--explain` 记录解构）。
- 后续新候选必须另用新目录/新 SHA，不覆盖 01/02。

## 关键经验
- 迁移候选时只改“候选绑定 + 默认证据目录”，不动 oracle/用例；用 01↔02 逐文件
  比对证明期望与输出不变。
- PowerShell 5 `Set-Content -Encoding utf8` 会写 BOM；夹具统一 `Path.write_bytes()`。
- PowerShell 控制台按 GBK 显示 CJK、`ConvertFrom-Json` 读无 BOM UTF-8 会失败；
  复核用 Python `encoding="utf-8"`。
