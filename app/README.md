# LFZ 实用应用

当前应用使用 LFZ **v2.0.0**（V2 语言身份，**最终候选** `Temp/V2/candidate-02/lfz.exe`，1,488,384 B，SHA-256 `7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39`；`--version` = `lfz 2.0.0`）。`sortviz` 已完成 `;;` → v2 的迁移：v1 输出留档在 `app/golden/v1/`，v2 固定期望输出在 `app/golden/v2/`（golden 字节在候选01/02 上一致）。请从仓库根目录使用候选二进制；发布后 `dist/lfz.exe` 会是候选02，v1.4.0 旧 dist 将归档为 `Temp/V2/archive/lfz-v1.4.0.exe`。开发记录见 `app/DEV_RECORD.md`（v2 迁移见 §9），本轮实跑报告见 `docs/reports/V2-app.md`。

## jsonflow：配置驱动的 JSON 数据处理

`app/jsonflow.lfz` 是单文件数据脚本：读取配置与 JSON 记录数组，按字段精确相等筛选，再投影指定字段。它将 `argv`、UTF-8 文件 IO、JSON、管道、闭包与 struct 串成实际工作流，不需要生成一份新源码才能改参数。

```powershell
New-Item -ItemType Directory -Force Temp | Out-Null
./dist/lfz.exe run app/jsonflow.lfz -- app/fixtures/t12/config.json app/fixtures/t12/input.json Temp/result.json
```

夹具配置为 `{"where":{"field":"status","equals":"done"},"select":["id","title"]}`，3条记录中保留2条；输出文件与 `app/fixtures/t12/expected.json` 相同，含中文、emoji与精确大整数。正常stdout是单行业务摘要，例如 `{"input":3,"output":2,"path":"Temp/result.json"}`。

配置约定：

- 顶层必须恰含 `where` 和 `select`，拒绝未知字段。
- `where` 为 `null` 时全选；否则必须恰含非空字符串 `field` 与 JSON 标量 `equals`。使用 LFZ 精确相等语义，bool不等于int，int与float按精确数值比较；不做大小写折叠或隐式字符串转换。
- `select` 为至少一项、无重复的非空字符串数组。记录可以含额外字段，但每条记录必须为object且具备全部所选字段和筛选字段；未匹配记录也验证，不会隐藏坏数据。
- 输入是记录数组，空数组合法。输出保留输入记录顺序；输出对象键按 UTF-8 字节序排列，文件为紧凑 JSON 加一个LF换行。
- 参数必须恰为 `CONFIG INPUT OUTPUT` 三条非空路径，路径相对当前工作目录，不相对脚本目录。输出父目录必须已存在。

程序先验证全部配置、全部记录并完成输出编码，再调用 `writeFile`。验证或编码失败时，已有输出保留；不把这个保证扩大为操作系统写入失败时的原子写保证。输出路径与输入/配置路径字面相同时拒绝。LFZ当前没有路径规范化、真实路径或硬链接识别API，**不同拼写、大小写、符号链接和硬链接别名不会被识别**；调用者必须确保OUTPUT指向独立文件。所有数据整批驻留内存，不是流式处理器。

机器状态模式：

```powershell
./dist/lfz.exe --json run app/jsonflow.lfz -- app/fixtures/t12/config.json app/fixtures/t12/input.json Temp/result.json
```

成功时stdout仅为 `{"ok":true}`，业务摘要进入stderr。错误退出2；正常模式诊断进入stderr，机器模式错误对象进入stdout。业务JSON结果始终写入指定文件。

自检（Python仅使用标准库；37项含独立oracle、失败保留输出、通道隔离与输入不变性）：

```powershell
D:/app/ANACONDA/python.exe -B app/verify_jsonflow.py --lfz dist/lfz.exe --output Temp/jsonflow-check.json
```

报告路径必须尚不存在，所有临时材料均在项目 `Temp/T12/`。筛选/投影采用filter/map与字段索引；投影对R条记录、K个所选字段需要平均O(RK)字段访问，JSON编解码及键排序另计，不声称对任意嵌套数据只需常数开销。

## sortviz：排序算法可视化

`app/sortviz.lfz` 保留课程≥200有效行的完整应用：冒泡、选择、插入、归并、快速排序；逐帧字符条形图、结构体计数器、确定性随机数、正确性断言与150次属性自测。默认配置为小规模8、大规模600、种子42、帧宽6、显示逐帧。默认 stdout 的前 6 行是配置快照（v2 起用显式 `print`，格式 `NAME: 值`）；**第 7 行起与 v1.3.0 旧应用逐字节相同**。固定期望输出见 `app/golden/v2/`。

```powershell
./Temp/V2/candidate-02/lfz.exe run app/sortviz.lfz
./Temp/V2/candidate-02/lfz.exe run app/sortviz.lfz -- --small 4 --big 30 --seed 7 --no-frames
./Temp/V2/candidate-02/lfz.exe --json run app/sortviz.lfz -- --small 4 --big 30 --seed 7 --no-frames
```

- `--small N`：1至100；`--big N`：1至2000；`--seed N`：i64整数。缺值、未知选项、重复选项和越界值拒绝，退出2。
- `--no-frames`：关闭排序过程快照，保留一次原始数据条形图及统计/自测。默认运行不依赖stdin。
- `genData`用 `range |> map` 一次构建数组，保持seed与随机调用顺序，避免循环push复制。手写归并仍保留教学实现的返回新数组push，不能将它宣称为运行时最优归并；大规模更适合内置sort。
- 机器模式stdout仅状态JSON，应用显示全部进入stderr。

结构：配置/参数解析 → Stats计数结构体 → 数据生成 → 字符画函数 → 5个算法 → 校验/selfTest → 3阶段驱动。5项语言特色分别体现在管道数据处理、struct方法计数、富插值、assert/check与配置快照输出（v1 的 `;;` 在 v2 已废止，改为显式 `print`；v2 的 `;` 是写入日志，不是全量快照，见 `app/DEV_RECORD.md` §9）。LFZ尚无模块导入，两个应用均为清晰分节的单文件脚本。

固定 golden 自检（16项，含默认/自定义 golden 字节比对、150次自测、机器通道、8项坏参数、候选 SHA 前后一致；V1 历史复跑在归档存在时自动包含）：

```powershell
# 默认候选 = 最终候选02；自动检测 Temp/V2/archive/lfz-v1.4.0.exe → 16/16
python -B app/verify_sortviz.py --output Temp/V2/app-verify/sortviz-check-v2-new.json
# 跳过 V1 历史复跑 → 15 项
python -B app/verify_sortviz.py --no-legacy-v1 --output Temp/V2/app-verify/sortviz-check-v2-new2.json
# 显式指定 v1.4.0 归档（同样 16/16）
python -B app/verify_sortviz.py --legacy-v1-exe Temp/V2/archive/lfz-v1.4.0.exe --output Temp/V2/app-verify/sortviz-check-v2-new3.json
```

默认读 `app/golden/v2/`（候选 SHA 绑定 `7088db02…fbd39`；golden 字节与候选01 `fa351b1d…` 一致）；换候选时用 `--lfz` + `--expected-sha`。报告默认写入 `Temp/V2/app-verify/sortviz-check-v2.json`，目标必须尚不存在；golden 只允许经评审后用 `--record-golden` 重建。`--legacy-v1-exe` **没有隐式 dist 回退**：默认只在 v1.4.0 归档存在时自动用它，且脚本校验其 SHA 必须是 `e7c2cd40…8194`——发布后 `dist/lfz.exe` 已是 V2，**不能**再拿来复跑 V1。V1 历史输出在 `app/golden/v1/`（1.0.1 旧解释器本机无副本，故该文件是 v1.4.0 上的新采集，不冒充旧 11 项报告）。
