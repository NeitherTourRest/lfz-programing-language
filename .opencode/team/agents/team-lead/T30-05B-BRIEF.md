# T30-05B：共享 CSV 状态机（纯 std 独立切片）

## 先决与范围

契约：`docs/spec/T30-contract.md` §4、§5（不含对象构造§5.1）、§6数据错误枚举映射。按真实定义实施，不自行调整ABI。

- 由 runtime-dev 唯一新增 `src/csv.rs` 与内嵌单元测试，另写 `docs/reports/T30-csv-reader.md` 及本人STATUS/JOURNAL。
- 本切片不写evaluator/builtins/error/lib，不接LFZ错误、Env或Value，不改已有测试。tooling-dev后续唯一注册lib模块；本切片先用 `rustc --edition=2021 --test src/csv.rs` 独立编译执行，防为模块注册越权。
- 只用std，所有构建/缓存/夹具/日志在当前项目Temp/T30内；工具链已存在，只读使用。环境以T30-environment修正后配置为准。不得提交或委派。

## 精确 ABI

原文消费契约§5的类型与方法：CsvControl、CsvPos、CsvField、CsvRecord、CsvIssue、CsvReadError、CsvReader<R:Read>；open/new/next_record/position/finish。新csv.rs只返回内核错误，不返回脚本LzError。

唯一状态机从读R入口工作，File::open也走同一实现。metadata→open→handle metadata；普通文件和符号链接边界依规范；8KiB缓冲、逻辑记录16MiB raw上限，Vec长度及capacity不能无意越界，字段元数据另计。计数checked。native cancel Acquire优先deadline，不扣AST步；所有返回和扫描轮询位置、错误锁存与Drop/finish都按契约。

## 实施与测试先行

按行为小步：先写测试、观察RED、最小实现GREEN，再加下一组。缺接口编译失败必须如实记录。仅失败后写相应生产路径，不先整模块再补测试。

至少覆盖：

1. Start/Bare/Quoted/AfterQuote，逗号、双引号转义、引号内LF/CRLF，合法与非法闭引号后SP/TAB/裸引号；反斜杠不转义。
2. 空文件/仅BOM/一份BOM/第二份BOM普通数据、末LF不造新记录、空行、末空字段、EOF未闭引号，position精确原字节offset/line/column/record/field；标题与业务值不在reader层校验。
3. 裸CR各状态拒绝，终止CR计cap而终止LF不计，引号内换行全部计；精确N/N+1逻辑记录（跨多物理行），不要只测小替代门槛便声称验证16MiB。
4. 8KiB分块边界上的UTF8/CRLF/转义引号/BOM；用可分块Read验证语义不受块划分影响。非法UTF8完整记录报最早raw位置；未闭引号含坏UTF8优先格式错；后行不可覆盖前错。
5. 注入Read故障、取消与deadline，验证cancel先于deadline、每最多8192扫描字节检查及record/EOF前检查、首错误不被cleanup覆盖。不要只在入口设置token就宣称测到中途轮询。
6. 使用自定义Read Drop spy验证EOF/格式错/读取故障/取消后的finish/drop，不加生产专用测试全局钩子。真实文件用Windows share_mode(0)重开正负控证明活host释放，不以进程退出/删除文件替代。对象字段释放属于05A，不重复实现。

## 命令与验收

环境中直接调用已找到的rustc二进制，输出到 `Temp/T30/csv-reader-tests.exe`：

`rustc --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-reader-tests.exe`，然后执行所有新增测试（不filter漏测），预期0失败、exit0。保留编译及运行输出，每次日志取不同名。

再以同一环境运行完整现有 `cargo test --offline --release -- --test-threads=1`，预期731+后续已知新增全部0失败；此时未注册csv所以**CSV独立测试不算进cargo数**，报告两份实际统计不能重复相加冒称单个命令一键覆盖。由后续tooling注册后再统一全套。

`git diff --check`、只授权新csv文件与报告/本人状态，无其它源码改动；未追踪新文件不出现在普通diff，报告必须单独列路径/行数/哈希。

## 完成报告

给出RED/GREEN每组命令/失败类型、最终独立测试数、现有Cargo数、实际边界覆盖与未覆盖点；不得称两内置、LFZ端到端或性能已经通过。
