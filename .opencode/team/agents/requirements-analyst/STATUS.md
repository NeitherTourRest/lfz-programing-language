# requirements-analyst — 工作状态
> 2026-12-07 v2.0.1 轮：REQUIREMENTS.md 追加 R-616（黑盒 runner oracle 可靠性修复，通过）；R-613 PPT 口径刷新记为待办；未提交/未委派

## 当前状态
- **REQUIREMENTS.md v20（2026-12-07）**：文首新增「2026-12-07 v2.0.1 增量」节（8–26 行）。
  - **R-616 = 通过（v2.0.1；verifier 15 PASS / 0 FAIL）**：`expect.stdout` 只比 `print` 逻辑 stdout、`eprint`/`;` 走 stderr 由 `expect.stderr` 逐字节核对；`msg_contains` 类名相同原因不同必须 FAIL 且须与 `expect.error` 同声明；3 条 attach golden `stdout→stderr` 迁移 + 3 条新增输出 oracle。验收标准 11 条全部可命令执行：方向 A FAIL / 方向 B PASS、stderr 命中不命中、`int("abc")` 判别控制、缺 `error` exit 2、Rust 841/841（并行+串行）、黑盒 248/248 两轮逐字节同（25,269 B / `98884AC4…3ABF`）、6 attach 7 流逐字节、旧 229 零回归（0/0/0）、口径 12 msg_contains / 248=76+172 / 178=172+6、dist 1,485,824 B / `E53AB450…49D2` / `lfz 2.0.1`、tag 对象 `a680eec0…2508` → peel `25df2546…d83e`、diff --check exit 0。
  - **R-613 = 原通过状态不变 + 随 v2.0.1 刷新待办**：原结论绑定 PPT 113,344 B / `011BD11C…32F2`、PDF 398,277 B / `955C0F99…8442`，口径为 v2.0.0（候选 02 / 825 / 248）；截至 2026-12-07 两文件 SHA 未变，刷新未执行 → **不记新通过**，待 ppt-presenter 刷新后重新目检回填。
  - 非阻塞观察：O-1 进程级全局 sink + `retry_undisturbed`；O-2 capture-child 单文件追加 `stdout_hex` 边界。均不入缺陷单。
  - 指针/版本头：v19 → **v20**；R-304 仍 OPEN、R-306 限候选02 结论、历史条目/阈值/评分矩阵原样保留。
- 证据均 `Get-FileHash` 实算：runner 报告 16,655 B / `94982F8C8E35B79137555AB3AA5B7D661531ABA17C3CF50E9E11628DC6212749`；REQUIREMENTS.md 154,699 B（全 CRLF，LF=CRLF=626）/ `49A9DB6B843CF424E8082D1C6692CFC03959778236FE742C91812A09FBD854A4`。
- 本轮**未提交、未委派、未改其他文件**；`git -c core.whitespace=cr-at-eol diff --check` → **exit 0**（仅有他人 STATUS/JOURNAL 的 LF→CRLF 提示）。

## 进行中
无。

## 阻塞
无（PPT 口径刷新属 ppt-presenter 待办，非本角色阻塞）。

## 下一步
- 等 team-lead 更新看板/PROJECT_STATE（v2.0.1 发布结论）。
- PPT 刷新完成后回填 R-613 口径与目检结论，并请 verifier 复核；R-304 最终关闭仍需新的可复现 19/19 窗口与独立复算。

## 关键经验
- 新增条目只追加、不重编号；不在证据未到时预记「通过」（R-613 即按此处理）。
- tag 的「SHA」有两层：annotated tag 对象（`a680eec0…`）与 peel commit（`25df2546…`），引用时必须写清，避免与 release 回执冲突。
- 路径证据要区分交付物与 Temp 冻结文件（候选 04 在 Temp，不入库；dist 与它同字节）。
- 权限边界：作为 subagent 只改 REQUIREMENTS.md 与自己 STATUS/JOURNAL；未提交、未委派。
