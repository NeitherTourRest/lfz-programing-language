# T30 Agent 防错同题对照：仅题包/协议准备

截至 2026-12-03，本轮交付 `docs/validation/t30-agent-eval/{TASKS,DISPATCH,T30-GUIDE-ADDENDUM,PROTOCOL}.md`；同一订单/CSV故事两项同构任务 A/B、每题 OLD 访问/NEW 解构两条件，最多四个独立 `openai/gpt-6-sol#medium` 会话。题面只改变强制字段读取方式；完整旧指南和注明**未实跑**的 T30 规范增量对两组相同。旧组可手写完整校验，隐藏类型和缺字段用同题同探针。首次源码在运行前封存，功能/输入边界/字段误用/首次运行率/调试及定位均保原件；顺序以尚未生成的随机 bit 平衡 A/B。

准备阶段 **未派学生、未执行解释器、未编译、未运行 hidden oracle、未建 manifest、没有成绩或收益结论**。spec 状态及新功能尚未产品级通过，不将 `docs/spec/T30-contract.md` §7 的规范示范当实跑证明；旧 v2/v3 不是本轮的对照组。后续依 `PROTOCOL.md` 先冻候选、完整指南与隐藏 oracle 并审 budget/权限可强制，再由 team-lead 派发和 verifier 独立复核；无实际预算控制就暂停。样本仅描述四个个案；全对、持平或新组未改善须如实报告，不改题谋收益。

本轮只读依据：`docs/spec/T30-contract.md` §1/§2/§7、`docs/spec/{syntax,semantics,interface-contract}.md` §30、`.opencode/team/REQUIREMENTS.md` R-417、`.opencode/skills/lfz-programming/SKILL.md`。包内引用原 SKILL 的现有语法；不改已有指南以免提前冒充新功能认证。请求 team-lead 在候选 GO 后决定 runner 实施及派学生窗口。

准备时只读 SHA-256 快照（不是已派发冻结回执）：完整 SKILL `025BB99F7AEA277D50D0CE5131CA2F283D6392FE52A34E9AC2D30EC62688D5D8`，增量 `7D1039709EC392911CC274B73E7E1EF2648409DAFD7BA23D252560CB3762A0A4`，TASKS `9A93E0D30F5D6BFC75B594B1FBACE951AD7BCEAC168904D385EA10A20D2D71F1`，DISPATCH `F54717F4F9255B047E40D1E849FFF3766142AED3AED4D479489FBE3E3388E18B`，PROTOCOL `55D5BBA6C9FB4856A29E43D4D4B58CE990A1FA3EE047912FC7C49600EC65AA88`。正式派发前由 lead 重新读取文件验证 hash，并另外冻结候选、隐藏 oracle、预算及随机顺序；有变更则重新签收，不拿本快照冒充正式回执。
