# app-dev — 工作状态
> 最后更新：2026-12-07 22:24 by app-dev（SkillTest 用户原样样例 + 时间线稳定排序修复）

## 当前状态
**已完成纯 LFZ「项目排期与关键路径分析器」并按用户原始样例修正**；未改解释器、现有测试、spec 或其他角色交付物，未 git commit。

- 产品：`SkillTest/scheduler.lfz`，**436 有效行**（总 521，排除空行/纯注释/`#42`）；`lfz check` exit 0。
- 样例：`SkillTest/sample.csv` = 用户原始数据：
  `A 需求设计3`、`B 界面设计2(A)`、`C 核心开发4(A, in_progress)`、`D 集成测试2(B|C)`、`E 发布1(D)`；其余 status `planned`。
- 样例结果：总工期 **10**，关键路径 **A -> C -> D -> E**；B EF5/slack2、C EF7、D ES7/EF9、E ES9/EF10。
- 验证：`SkillTest/verify.lfz` **15/15 PASS，exit 0**（原 15 组场景不变；sample 场景内嵌同 ES 保序与大 ES 回归）。
  命令：`$exe=(Resolve-Path .\dist\lfz.exe).Path; .\dist\lfz.exe run SkillTest\verify.lfz --allow-process -- $exe`
- 时间线排序修复：`renderTimeline` 由 `sortBy((i) => earliest_start * 100000 + i)` 改为 `sortBy((i) => earliest_start, range(n))`；LFZ `sortBy` 已实测稳定，同 ES 保持 CSV 顺序；大 ES（1e14）不再溢出。
- 运行环境：`dist/lfz.exe` = **lfz 2.0.1**；`exec` 已实测可用，但必须 `--allow-process` 且 exe 为绝对路径。

## 本轮 RED→GREEN
1. **RED-1（样例原样）**：先只改 `verify.lfz` 的 sample 预期（A EF3、C EF7、D ES7/EF9、E ES9/EF10、E deps=[D]、状态 planned/in_progress、时间线 [0,3)…[9,10)），旧 sample 实跑失败：
   `AssertionError: sample/stdout-timeline-start：未找到 [[0,3)]`（exit 2，`Temp/sched-red-sample-*.txt`）。
2. 修改 `sample.csv` 为原始数据后，sample 通过，但暴露排序缺陷：`large_es.csv` 场景在旧 key 下
   `OverflowError: 整数溢出：结果超出 i64 范围`（`Temp/sched-red-sort-*.txt`）。
3. **GREEN**：改为只按 `earliest_start` 稳定排序；`check` 两份 exit 0，`verify.lfz` **15/15 PASS**（`Temp/sched-green-final.txt`）。

## 本轮产出（全部在 SkillTest/）
- `scheduler.lfz`（产品；新增 `oneLine`、大 ES 安全时间线排序）
- `sample.csv`（改为用户原始任务/工期/依赖/状态）
- `verify.lfz`（sample 原样断言、同 ES 保序、大 ES 回归）
- `fixtures/*.csv`，新增 `large_es.csv`（1e14 工期）
- `README.md`（输入/交互/JSON 全部换为用户原样真实输出；补稳定排序与大 ES 说明；行数 436/521）
- 任务书限定目录/文件类型，未建 `DEV_RECORD.md`；记录在 README 验证节与 STATUS/JOURNAL。

## 关键决策
- 时间线不再用 `ES * 100000 + i` 复合 key：它会在大 ES 溢出，也会在任务数 >100000 时与索引混叠；改用稳定排序 + 仅 ES key。
- 样例以用户原始数据为唯一事实源，不使用此前的自拟任务；README 输出逐字取自实跑。
- 大 ES 回归内嵌在 sample 场景，保持原有 15 组场景计数，不虚增。
- 产品/断言仍全部 LFZ；`exec` 只驱动真实 CLI，不引入 Python 等宿主实现。

## 阻塞 / 需支持
无。

## 下一步
- team-lead 复核后可交 verifier 独立复跑；可给 ppt-presenter 提供 3 分钟演示路径。
- 若需并入正式评分项 5，请确认是否补 `DEV_RECORD.md`（当前任务书限定目录/文件类型）。

## 关键经验
- LFZ `sortBy` 对相同 key 稳定（用 `[5,1,3,2,4,0] |> sortBy((i) => 0)` 实测原序）。
- 排序 key 不要做“放大 + 索引”的复合整数，容易溢出/混叠；稳定排序 + 单字段 key 更安全。
- 0 字节 CSV 的 `csvRead` 会报“缺少标题记录”而非返回 `[]`，需先 `readFile` 判空。
- 表格需按东亚宽字符 2 列对齐；字段内换行在表格/时间线用 `oneLine` 清洗，JSON 保留原值。
- Windows 控制台显示中文前设 `[Console]::OutputEncoding=[Text.Encoding]::UTF8`。
