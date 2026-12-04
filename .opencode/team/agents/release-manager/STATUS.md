# release-manager — 工作状态

> 最后更新：2026-12-04 21:05 by release-manager

## 当前状态：V2.0.0 本地发布完成（tag `v2.0.0` 已打；post-tag 回执已提交）

- 分支：`v2-language-identity`，base `75faa0d`（V2 设计冻结）。**12 个原子提交**，最终 commit **`e9b45197fee67cda40c49f136fe5592112d2a8a4`**（HEAD）。
- 版本锚点：annotated tag **`v2.0.0`**，tag 对象 SHA **`2a74af32bd9a32b76ed2a4156ea61ab85943c9de`**，peeled commit = `e9b4519`。**`v1.4.0` 未移动/未覆盖**（对象 `8e100317fb6a063c88f6b6d35b8849f588c15705`，指向 `448e6ba`）。
- 发布物：`dist/lfz.exe` = `Temp/V2/candidate-02/lfz.exe` 同字节，**1,488,384 B**，SHA-256 **`7088DB021FD0AB048C013702F5D50788787DDFE27E939BB35BBFC5F3225FBD39`**，`--version=lfz 2.0.0`。
- 旧发布物：`Temp/V2/archive/lfz-v1.4.0.exe`，1,209,344 B，SHA **`E7C2CD40…A8194`**，与替换前 `dist` 字节一致（已核验）。`dist/`、`Temp/` 不入库。
- 本机复跑（Windows 11 / Python 3.13.9）：
  - `dist\lfz.exe --version` → `lfz 2.0.0`，exit 0
  - `dist\lfz.exe test --json` → exit 0，**248/248**，failed/errored 0（JSON 50,542 B，SHA `0B3F1348…F227`）
  - `python -B app\verify_sortviz.py --lfz dist\lfz.exe --expected-sha 7088db…fbd39 --output …/dist-sortviz.json` → exit 0，**16/16**，150 次排序 0 失败
  - `python -B app\t30_orders\verify.py --binary dist\lfz.exe --expected-sha 7088db…fbd39 --work Temp/V2-release/orders-verify` → exit 0，**15/15**
- 证据目录：`docs/reports/V2-release-evidence/`（含 test/sortviz/orders 原始输出与 README）。
- 交付清单：`docs/reports/delivery-checklist.md` 顶部新增「2026-12-04 V2.0.0 最终交付」节（8 项/命令/状态、tag、候选 02/dist SHA、825/248、R304 两窗 16/19 OPEN、T25 残余、缺口、提交分组）；T30 历史节保留。

## 提交结构（按关注点原子拆分，`75faa0d..v2.0.0`）

1. `docs(spec): align v2 contract with implementation`
2. `feat(core): implement v2 front-end and diagnostics`
3. `feat(runtime): implement v2 evaluation and fast paths`
4. `feat(tooling): support v2 runner, cli and formatter`
5. `test(blackbox): add v2 suite and migration evidence`
6. `feat(app): migrate sortviz to v2 with golden baselines`
7. `docs(guide): update human guide and ai skill for v2`
8. `docs(reports): add v2 reports, benchmarks and release evidence`
9. `chore(release): bump lfz version to 2.0.0`
10. `docs(slides): update defense deck for v2`
11. `chore(team): record v2 implementation and release state`
12. `docs(reports): add v2.0.0 delivery checklist`

## 进行中

- 无。post-tag 回执 `chore(release): record v2.0.0 receipt` 已提交（本提交）；tag 仍指向 `e9b4519`。

## 阻塞

- 无。已知缺口均为口径/环境项：R304 两窗 16/19 **OPEN**、T25 残余（recursion/noop、O(k) 非严格线性）、V2 Agent 对照未跑、Linux 未跑、PPT 未视觉目检/PDF、`t30_orders` 默认 SHA 仍绑 v1.4.0（V2 复跑须显式传 02）。

## 下一步（需 team-lead / 用户决策）

1. 是否 push `v2-language-identity` 与 `v2.0.0` / merge `main`（我未执行，需明确授权）。

## 关键经验

- **版本对齐**：`Cargo.toml`/`Cargo.lock` 2.0.0 是候选 02 的唯一版本差异；候选 01 未覆盖，旧 v1.4.0 归档后再替换 `dist`。
- **t30_orders 默认 SHA**：`app/t30_orders/verify.py` 的 `EXPECTED_SHA` 仍为 v1.4.0（`e7c2cd40…`）；裸命令会被 SHA 守卫拒绝（exit 2），V2 复跑必须 `--expected-sha 7088db…`。
- **sortviz 输出路径**：`verify_sortviz.py --output` 必须是**尚不存在**的新路径，否则拒绝覆盖。
- **tag 自指限制**：tag 对象 SHA 不写入被 tag 的提交；先 tag，再在 post-tag 提交中记录对象 SHA。
- **EOL/字节**：`src/**`、`Cargo.toml/lock`、`app/golden/**` 保持 `-text`；全仓 `git -c core.whitespace=cr-at-eol diff --check` 通过。
- **原子提交**：按 spec/core/runtime/tooling/黑盒/应用/文档+skill/报告+证据/版本/PPT/团队记录/清单拆分，未 `git add .`，`Temp/`、`dist/`、benchmark 大输入均未入库。
