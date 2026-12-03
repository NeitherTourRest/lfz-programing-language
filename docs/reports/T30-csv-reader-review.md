# T30-05B CSV reader 独立切片审阅

时间：2026-12-03 15:46；verifier，轻量启动。仅审新 `src/csv.rs`，不重审05A、不重跑Cargo/旧全套，不把尚未注册lib、未接csvRead/csvGroupSum/evaluator当本切片缺陷。

**规范符合性：NO-GO。代码质量：NO-GO。** 阻塞为F01、F02；不是CSV功能整体无法使用，也不是性能测量结论。依据任务brief与冻结契约§4、§5、§6内部错误。本报告为任务级补充，不替代总体验收报告。

## ① 验收清单与结论总表

以下“通过”仅表示所列切片检查；静态核对、作者历史实跑、本人本轮实跑明确区分。

| ID | 检查 | 结论 | 证据 |
|---|---|---|---|
| B01 | 目标身份、纯std、精确内部ABI、唯一读入口 | 通过 | E1；源码10–92、292–312；无Value/Env/脚本错误或另一套File parser |
| B02 | 四状态、引号/反斜杠、裸CR、空/BOM/末空字段/尾LF | 通过 | E2作者12条真实日志；源码107–130、212–289、345–445静态核对 |
| B03 | raw字节位置、record/field与字段start、跨块语义 | 通过 | E3本人实际CRLF/转义引号8192跨界及完整位置断言；BOM/UTF8位置按E2和源码核对 |
| B04 | 精确16MiB raw cap、跨物理行、capacity | 通过 | E2的N/N+1原件；源码161、216、237、242、278；capacity见下方静态限制说明 |
| B05 | 格式/长度/IO先于记录UTF8、首错不被cleanup覆盖 | 通过 | 源码224–268、186–209、92；E2的UTF8/未闭引号/后行与故障注入用例；不承诺失败后再次next_record恢复 |
| B06 | offset/column/line/field/record计数安全、溢出当前位置 | **失败** | E3：注入field=usize::MAX，逗号被消费后才报CounterOverflow，位置错一字节；F01 |
| B07 | cancel Acquire优先deadline；IO前及已缓冲扫描内轮询 | 通过 | 源码19–28、94–115、166–169、293–311；E4本轮精确8192取消位置1/1；deadline优先级沿E2核对 |
| B08 | 字段解码长循环最多8192字节/字段检查控制 | **失败** | E5：已观测取消后仍作16,385次单字节字段复制才在末尾返回Cancelled；F02 |
| B09 | ownership/finish/Drop，活Windows宿主排他重开正负控 | 通过 | E6本轮1/1；E2的EOF/故障/格式/取消Drop spy及源码78–92、447–575；真实文件正负控仅覆盖成功finish，不扩大为各失败真实文件全路径 |
| B10 | 测试能区分上述错误实现、报告准确披露边界 | **失败** | 作者12/12不能拒绝F01/F02；计数注入缺口真实可构造；行数及块边界描述见质量备注 |

## ② 逐项详细证据

### E1：目标固定与执行范围

实际命令：

```powershell
Get-FileHash src/csv.rs -Algorithm SHA256
Get-Item src/csv.rs | Select-Object Length
(Get-Content src/csv.rs).Count
```

实际输出（验证前后哈希均相同）：

```text
SHA256 A4A0D12920460B4E91DA85E36AE97B04557D85E579A271F7AC02C6A56BF89994
Length
24510
576
```

与任务给定哈希、字节数一致；实际576行，非报告所称542行。本报告源码行号按当前实际文件计数。

本轮从原文生成 `Temp/T30/csv-review-snapshot.rs`：完整 `src/csv.rs` 原文为前缀，仅追加一次性验证模块 `Temp/T30/csv-review-probes.inc.rs`；不改原源码、tests或生产接口。额外验证模块可以按Rust子模块隐私规则安全设置私有pos，无生产测试钩子。v3另有只在探针武装期间使用的测试全局allocator，详见E5。

实际编译环境/生成命令（仓库根，项目外工具链只读）：

```powershell
$root=(Get-Location).Path
$bin=Join-Path (Split-Path $root -Parent) 'toolchain\rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin'
$env:TEMP=Join-Path $root 'Temp\T30\tmp'
$env:TMP=$env:TEMP
$env:PATH="$bin;$env:PATH"
$src=[IO.File]::ReadAllText((Join-Path $root 'src/csv.rs'))
$extra=[IO.File]::ReadAllText((Join-Path $root 'Temp/T30/csv-review-probes.inc.rs'))
[IO.File]::WriteAllText((Join-Path $root 'Temp/T30/csv-review-snapshot.rs'),$src+$extra,(New-Object Text.UTF8Encoding($false)))
& (Join-Path $bin 'rustc.exe') --edition=2021 --test Temp/T30/csv-review-snapshot.rs -O -o Temp/T30/csv-review-probes-v3.exe
```

控制台原文：`COMPILE_EXIT=0`。不声称原独立12条被本轮重新全跑。

`git diff --check -- src/csv.rs` 的 `DIFF_CHECK_TRACKED_EXIT=0` **不证明未追踪新文件已被diff检查**。本轮只读原产品文件；既有worktree共享改动不是本人变更。

### E2：独立读取历史原件，不冒充本人本轮运行

```powershell
Get-Content Temp/T30/csv-final-prescribed-run.txt
Get-Content Temp/T30/csv-red-internal-run-exact.txt
Get-Content Temp/T30/csv-green-run-2.txt
```

最终原件：

```text
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.91s
```

保留的真实历史RED：

```text
assertion `left == right` failed: poll after the buffered 8192nd raw byte
  left: 1
 right: 8192
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s
```

保留的旧长运行原件最后部分：

```text
running 11 tests
test tests::bare_cr_rejected_and_raw_cap_counts_cr_not_terminal_lf ... ok
test tests::bom_empty_last_field_and_byte_positions ... ok
test tests::cancellation_deadline_priority_and_owner_drop ... ok
test tests::logical_raw_limit_spans_physical_lines_in_quotes ...
```

没有将这个被终止的旧运行算通过，没有重做或从它推断性能。原最终编译日志 `csv-final-prescribed-compile.txt` 当前不存在（本人Get-Content报ObjectNotFound）；无输出的Tee可能不建文件，不能据此推断编译失败。本人本轮独立编译exit0见E1。

作者Cargo732与独立12是分开的覆盖范围；本轮未跑Cargo，不重新认证其总数或LFZ集成。

### E3：计数注入反例及真正8192边界正控

第一版探针编译exit0；实际运行：

```powershell
& Temp/T30/csv-review-probes.exe verifier_05b:: --nocapture --test-threads=1
```

完整输出：`Temp/T30/csv-review-probes-run.txt`。关键原文：

```text
before=CsvPos { offset: 0, line: 1, column: 1, record: 1, field: 18446744073709551615 }; actual_error=CsvPos { offset: 1, line: 1, column: 2, record: 1, field: 18446744073709551615 }; after=CsvPos { offset: 1, line: 1, column: 2, record: 1, field: 18446744073709551615 }
assertion `left == right` failed: overflow must be reported at the byte whose advancement failed
  left: CsvPos { offset: 1, line: 1, column: 2, record: 1, field: 18446744073709551615 }
 right: CsvPos { offset: 0, line: 1, column: 1, record: 1, field: 18446744073709551615 }
test verifier_05b::crlf_and_escape_really_straddle_8192 ... CR at8191/LF8192 and doubled quote at8191/8192: exact positions/text verified
ok
test verifier_05b::offset_column_line_checked_controls ... ok
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 12 filtered out; finished in 0.00s
PROBES_EXIT=101
```

最终v3保留相同三个测试体，可用 `csv-review-probes-v3.exe verifier_05b::counter_overflow_must_point_to_unconsumed_comma --exact --nocapture` 定向复现。

正控同时验证：offset/column/line分别注入u64::MAX时，当前字节不被消费，原位置报CounterOverflow。没有把field错误扩大为所有计数都wrap。

边界正控使用8191字节bare后接CRLF，使CR在8191、LF在8192；引号字段使用开启引号+8190个a，使双引号对恰位于8191/8192。断言结果文本、下一record完整CsvPos和末空字段完整start，不只是“未报错”。

### E4：缓冲内取消，本人定向复跑

```powershell
& Temp/T30/csv-review-probes-v3.exe tests::mid_scan_cancel_is_observed_inside_buffer --exact --nocapture --test-threads=1
```

`Temp/T30/csv-review-midscan.txt`：

```text
test tests::mid_scan_cancel_is_observed_inside_buffer ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 15 filtered out; finished in 0.00s
MIDSCAN_EXIT=0
```

底层Read翻转token，断言取消时offset=8192。删除内部阈值检查将无法保持该精确位置（随后补充read前才检查），不是只在入口设token的弱见证。

### E5：解码内部取消，确定性反例而非时间猜测

完整一次性探针见 `Temp/T30/csv-review-probes.inc.rs` 的 `decode_must_poll_before_8193_more_field_copies`。

构造16,385个单字节 `x` 字段、逗号分隔、LF终止。测试allocator只在武装期间检查allocation size=1：该输入在扫描时raw Vec从8起扩容、pending分配3字节、Boundary Vec按多个元数据分配；首次单字节分配来自解码第一个 `x` String。此时设置真实Arc<AtomicBool> cancel=true，并统计之后单字节字段分配。无线程/时钟竞争，无reader源码改写，无耗时阈值。

实际命令：

```powershell
& Temp/T30/csv-review-probes-v3.exe verifier_05b::decode_must_poll_before_8193_more_field_copies --exact --nocapture --test-threads=1
```

`Temp/T30/csv-review-decode-run-v3.txt`：

```text
cancel at first one-byte field allocation; one-byte field copies through return=16385
```

阈值断言的实际panic消息为：

```text
decode exceeded 8192 processed fields without a poll
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 15 filtered out; finished in 0.00s
DECODE_EXIT=101
```

探针在阈值断言之前已经断言token实际触发、next_record最终确为Cancelled；不是取消丢失，而是所有字段解码结束后才观测。

保留的无效尝试：`csv-review-decode-run.txt`（v2）原先试图在精确输出Vec分配时翻转token，但 `allocation witness must actually fire` 失败；没有取得所假设的分配，不作为产品反例。改为第一个单字节字段分配后，v3真实触发。v2/v3编译控制台均exit0；原件均保留，不把探针失败伪称产品失败。

静态根因：decode(186–209)根本不接收control，201–208的所有字段map/collect内无poll；调用端只在228/249/258解码完后229/250/259检查。因此任何数量字段都先全部decode。每一次单独分配可属同步边界，但不能据此豁免跨16,385字段的自有循环。191–197坏UTF8位置重建也无poll；本轮不另用它推定取消优先级，已锁存UTF8错误不得被清理poll覆盖。

### E6：真实Windows活host排他重开正负控

```powershell
& Temp/T30/csv-review-probes-v3.exe tests::windows_live_host_exclusive_open_proves_release_after_finish --exact --nocapture --test-threads=1
```

`Temp/T30/csv-review-windows-release.txt`：

```text
test tests::windows_live_host_exclusive_open_proves_release_after_finish ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 15 filtered out; finished in 0.00s
WINDOWS_EXIT=0
```

源码569–573在同一测试进程先断言活reader导致share_mode(0)重开失败，finish后重开成功；不是仅删文件或等进程退出。finish(self)返回前释放owned BufReader/File，Drop自然兜底；失败时由调用者finish，符合ABI“不承诺错误后继续”约束，没有要求reader本身在Err前自动关闭。

### 其余静态核对与质量备注

- raw cap：raw是Vec<u8>、从空按单字节push，1.90当前增长从8到2的幂，16,777,216恰为2的幂；达到cap先拒绝再push，故本实现路径不越过capacity cap。终止LF单独advance不计raw，CR先入raw；引号内CR/LF均入raw；BOM仅推进位置。未将字段边界/输出String内存算作raw cap，也没有作RSS/性能承诺。capacity当前靠此增长路径满足，已有测试未直接锁定capacity；未来若改reserve/增长方式应补断言。
- utf8先整记录验证，再按已确认边界解码；quoted字段切除首尾引号，`replace("\"\"", "\"")`无重启另一套parser。位置复原中的非checked加法重走已经checked消费的有效前缀，正常可达状态不会新越过原扫描终点；不能只因出现`+=`就声称已有溢出。
- “锁存”按立即返回错误、调用者立即finish语义成立，不要求增加错误缓存以支持禁止的恢复用法；finish无poll，因此不会用取消覆盖原错。
- 作者所谓真实8KiB用例424–434中只有UTF8码点真正跨8192（码点字节8190–8192），其后CRLF/双引号并不跨该读块。tiny chunk=1/2/3已有一般分块覆盖，本轮E3补了真正8192 CRLF/转义引号正控。这是精确覆盖描述问题，不另报生产状态机错误。
- 报告“542行”应由owner更正为576行；哈希与字节数一致，因此不是审错版本。编译空输出日志缺失亦已明示，不据此否认本人成功编译。
- 作者没有record counter安全注入，field注入也缺失；offset/line/column本轮已做正控。记录数u64::MAX实际不可通过有限文件跑到，不妨碍内嵌子模块直接设置私有pos，冻结契约§8.3明确要求安全注入。

## ③ 缺陷单汇总

### 【缺陷单】T30-05B-F01：field溢出消费了触发字节并错报位置

- 交付物：`src/csv.rs:270–274`、152–155。
- 最小复现：按E1生成/编译临时快照；执行E3对应完整测试名。输入一个逗号，将reader.pos.field设置为usize::MAX。
- 期望：契约§4.1/§6，CounterOverflow在待推进的逗号当前位置offset0/column1，不消费该字节。
- 实际：先next_byte消费逗号并advance，再next_field失败；at和position均offset1/column2，field仍MAX。E3真实断言失败、exit101。
- 严重度：中；安全注入/冻结错误位置契约失败，16MiB限制下普通文件无法自然达到usize::MAX字段，不夸大为现实大文件wrap。
- 建议owner：runtime-dev，由team-lead转交。
- 通过条件：溢出在推进前报告原逗号位置，保留已通过的正常字段start/位置行为；补直接field及record溢出安全注入，并核offset/line/column各边界。只修消息不核消费顺序不能闭合。

### 【缺陷单】T30-05B-F02：多字段解码循环缺少冻结的内部轮询

- 交付物：`src/csv.rs:186–209`及228–229、249–250、258–259。
- 最小复现：按E1编译最终v3探针；运行E5完整名。
- 期望：契约§5，字段验证/解码自有长循环最多8192处理字节或字段检查native控制；成功结果返回前检查不能代替内部检查。
- 实际：首次字段复制时翻转cancel后，仍完成16,385个单字节字段复制才在decode之后返回Cancelled。E5真实触发、exit101。
- 严重度：高（阻塞本切片控制契约）；不以毫秒推断性能/硬时限，不指责单次同步OS操作或单次分配。
- 建议owner：runtime-dev，由team-lead转交。
- 通过条件：解码长循环内具有有效的字节/字段阈值检查，定向见证能拒绝“仅解码前后poll”的实现，并覆盖deadline同路径及首错误不被cleanup覆盖；声明应与冻结契约一致，不能只把报告改成“不承诺大字段解码中断”。单个同步std操作不承诺硬时限与跨字段循环需要poll两者应分开。

## ④ 回归记录

| 缺陷 | 初验状态 | 修复后复验 | 证据 |
|---|---|---|---|
| T30-05B-F01 | 打开，失败 | 未收到修复 | E3，2个位置正控通过、field反例失败 |
| T30-05B-F02 | 打开，失败 | 未收到修复 | E5-v3；v2无效探针历史保留 |

05A既有问题和修复结论保持原报告，不在此重复认证。

## ⑤ 总体结论

**不可交付（限05B切片闸门）：规范NO-GO、代码质量NO-GO。** 请求team-lead转runtime-dev处理F01/F02，修复后仅按原反例与相关边界定向复验。未接LFZ业务、不注册lib、未做性能基准均不是本轮阻塞。本人仅写此报告、本人STATUS/JOURNAL与当前worktree的Temp/T30一次性验证工件；未修改任何实现/正式测试/spec/共享看板，未提交或委派。

## ⑥ 2026-12-03 16:00 第一次定向复审：F01/F02关闭，新增测试隔离问题F03

**当前切片：规范符合性GO；代码质量NO-GO。** F01/F02原生产问题已修复；唯一残余阻塞为本次修复新增的test-only全局allocator隔离/裸指针生命周期问题F03。保留上述初审NO-GO及全部原件，不把未注册lib/未接LFZ业务当问题，也不将本次规范GO扩大为产品集成通过。

### 6.1 对象、范围及原始记录核验

本次只核两项原通过条件及修复直接影响。实际 `Get-FileHash src/csv.rs -Algorithm SHA256`：

```text
3E188DAF095B5FB4907B74B2E0085FC7589B54FF42D483FCEE51E5C4B2A92ABC
```

742行，首修报告字节数32,515；不是初审旧字节。实际读取：

```powershell
Get-Content Temp/T30/csv-05b-f01-red.txt,Temp/T30/csv-05b-f01-green.txt,Temp/T30/csv-05b-f02-red.txt,Temp/T30/csv-05b-f02-green.txt,Temp/T30/csv-05b-fix-final-run.txt
Select-String -Path Temp/T30/csv-05b-fix-cargo-serial.txt -Pattern 'test result:' | ForEach-Object {$_.Line}
```

原件关键原文：

```text
# F01 RED
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s
# F01 GREEN
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 13 filtered out; finished in 0.00s
# F02 RED
decoded 16385 fields after injected stop
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 14 filtered out; finished in 0.00s
# F02 GREEN
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 14 filtered out; finished in 2.00s
# 作者最终独立串行
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.99s
```

代码对照说明F02旧RED在cancel分支已失败，未执行旧deadline分支，不能声称两条旧路径都RED。Cargo原件为550 lib+58 main+124 integration=732，各目标0失败；CSV未注册，因此不含16条CSV。以上为本人读取作者原件，不是本轮重跑全套；本轮无Cargo命令。

### 6.2 F01复验：通过/已修复

- 当前317行先checked field+1，再319行next_byte，最后320行发布field；溢出时逗号留在pending、pos不变。
- record预检查158–160行，EOF271行、CRLF292行、LF302行在终止LF消费/EOF交付前执行。CRLF允许先消费计入raw的CR，但LF不消费；记录计数真正发布仍在成功decode/poll后。record MAX且空流不递增；EOF有内容时错误定位EOF。offset/line/column原advance仍先全部checked再发布pos。
- 当前626–658行测试：逗号field MAX断言**完整错误位置及完整position不变**；offset/line/column MAX同样检查；record MAX的`x\n`/`x`/`x\r\n`分别停在offset1/1/2，空EOF不报溢出。record组只断言错误kind及offset，完整位置正确性还由上述调用顺序核对，不夸称该组已有完整CsvPos断言。

本轮在新的临时源码副本中复用作者两条针对性测试，未执行其余全套：

```powershell
& Temp/T30/csv-review-fix1.exe tests::counter_overflow_ --nocapture --test-threads=1
```

`Temp/T30/csv-review-fix1-f01.txt`：

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.00s
F01_EXIT=0
```

F01原反例已消失，关闭。没有因新增F03而继续把F01标成生产缺陷。

### 6.3 F02复验：通过/已修复

- decode现接收control（190–192行）。238–252行decode_charge按UTF8 scalar/双引号对的raw字节额度检查；不足容纳下个scalar/转义对时先poll，达到8192也poll并双计数归零。空字段由228–233行字段计数阈值覆盖，不依赖字符非空。
- 每字段一次from_utf8，再用chars/peekable单向推进（215–225行），双引号对消费两个原始ASCII字节、输出一个引号；不再逐字符验证剩余子串，不作性能时间推断。开启/闭合引号亦计解码字节额度。
- raw非法UTF8仍在193–205行直接返回原数据错，不用清理poll覆盖；finish仍无poll。作者新增716–740行在Read翻转token后先遇QuoteInBare，finish后Drop spy证明释放；作者16/16原件包含该用例。

本轮真实复跑作者cancel/deadline定向见证（同一测试内两分支）：

```powershell
& Temp/T30/csv-review-fix1.exe tests::decoded_field_loop_polls_cancel_and_deadline_before_copying_8193_more_fields --exact --nocapture --test-threads=1
```

`Temp/T30/csv-review-fix1-f02.txt`：

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 2.00s
F02_EXIT=0
```

deadline不是入口过期：allocator见证在解码分配处等待真实截止时刻；串行下可用于此定向证据。其全局隔离问题单列F03，不否认本轮串行路径已执行。

另用一次性子模块直接调用私有decode，避免末尾poll掩盖内部阈值：

1. 8193个空字段、raw只含逗号，decode没有非空字节可触发字节阈值；已设取消必须由**字段阈值**返回Cancelled。
2. 3000个`中`组成单字段，字段数不到阈值；已设取消必须由**字节阈值**返回Cancelled。
3. 大引号字段`"中""…"`准确解码为3000份`中"`，核Unicode/转义处理。
4. 已取消control加非法UTF8，decode仍保留InvalidUtf8首错。

实际命令及 `Temp/T30/csv-review-fix1-probes.txt` 原文：

```powershell
& Temp/T30/csv-review-fix1.exe tests::verifier_fix1:: --nocapture --test-threads=1
```

```text
test tests::verifier_fix1::decode_field_and_byte_thresholds_are_separate_and_unicode_escape_is_exact ... empty-field threshold, one Unicode field byte threshold, exact doubled quotes, locked UTF8 error: ok
ok
```

该日志另一个隔离探针首版因allocation未触发而显示通过，不能据此认为隔离正确，见6.4保留历史。上述阈值/解码测试独立成立，未修改原初审探针。

### 6.4 【缺陷单】T30-05B-F03：新test-only allocator非线程隔离，且裸指针无在途访问保护

- 交付物：`src/csv.rs:660–685、700–706`，仅修复新引入的测试设施。
- 严重度：高（测试隔离及unsafe生命周期风险）；建议owner runtime-dev，由team-lead转交。
- **已实证事实**：DECODE_TOKEN/DECODE_DEADLINE/ONE_BYTE_COPIES/DECODE_HIT均为进程全局。任意线程的一字节分配都读这些状态，没有thread-id/TLS/所有权判断。`#[cfg(test)]`只排除生产构建，不将allocator隔离到这一条测试；`--test-threads=1`仅是当前运行配置，不能证明后续默认并行安全。
- **最小复现**：在临时副本tests子模块内保活一个Arc token，将DECODE_TOKEN武装；不调用reader/decode，只让另一线程作一次真实单字节全局分配，join后再解除武装。使用black_box及volatile读写确保优化构建实际分配。没有运行UAF或依赖概率调度。
- 期望：外线程的分配不触发本测试“decode内部”见证，不修改其token/hit/copies。
- 实际：零reader/decode调用，外线程使hit=true、copies=1、cancel=true。后续默认并行测试可提前触发见证、污染计数或把等待deadline施加到无关线程，串行16/16不能排除此问题。

最终探针源码 `Temp/T30/csv-review-fix1-extra.inc.rs`；实际命令：

```powershell
& Temp/T30/csv-review-fix1-v2.exe tests::verifier_fix1::foreign_thread_allocation_must_not_trigger_decode_witness --exact --nocapture --test-threads=1
```

`Temp/T30/csv-review-fix1-isolation-v2.txt` 原文：

```text
reader/decode calls=0; foreign allocation: hit=true, copies=1, cancel=true
foreign thread changed the supposedly decode-local witness
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.00s
ISOLATION_EXIT=101
```

第一个探针版本直接alloc/dealloc，未用black_box/volatile，得到 `hit=false,copies=0,cancel=false`，没有触发实际allocator，因此不是有效隔离正控；原件 `csv-review-fix1-probes.txt` 保留，不改写。加可观测内存访问后以上v2确定性拒绝当前隔离实现，不需要重跑全套或随机并发压力测试。

**静态unsafe风险（未动态执行，不冒充已发生UAF）**：其他线程allocator在672/673行取得裸指针后可以暂停；见证线程705/706行只写null，不等待先前取得指针的回调，随后循环迭代结束token可drop、deadline局部栈值可失效/复用。旧回调再执行677/679行解引用时并无生命周期保护。SeqCst保证原子读写顺序，不保证指向Arc/栈对象仍活着。单纯给见证测试加mutex、其它测试仍不受锁约束，也不能排除这条在途访问。

**通过条件**：测试设施确实隔离到拥有它的见证执行上下文，无关线程分配不改控制/计数/等待；解除武装、退出或失败路径不允许悬空裸指针被在途allocator回调解引用。提供能拒绝当前错误实现的外线程负控及见证自身正控，保留F02 cancel/deadline有效性；不以“目前只串行跑”或“尚未注册Cargo”关闭问题。本轮不要求现在注册模块/跑Cargo。

### 6.5 本轮一次性工件与复现生成

未覆盖初审 `csv-review-probes.inc.rs`、`csv-review-snapshot.rs` 或v3二进制。新副本只在最后tests闭括号前插入验证子模块，生产部分保持当前原文：

```powershell
# $root/$bin/TEMP/TMP/PATH 同E1
$src=[IO.File]::ReadAllText((Join-Path $root 'src/csv.rs'))
$extra=[IO.File]::ReadAllText((Join-Path $root 'Temp/T30/csv-review-fix1-extra.inc.rs'))
$last=$src.LastIndexOf('}')
[IO.File]::WriteAllText((Join-Path $root 'Temp/T30/csv-review-fix1-snapshot-v2.rs'),$src.Substring(0,$last)+$extra+$src.Substring($last),(New-Object Text.UTF8Encoding($false)))
& (Join-Path $bin 'rustc.exe') --edition=2021 --test Temp/T30/csv-review-fix1-snapshot-v2.rs -O -o Temp/T30/csv-review-fix1-v2.exe
```

实际v1/v2编译控制台均 `COMPILE_EXIT=0`。只定向执行2条counter、1条cancel/deadline、2条新增探针及修正后的外线程单条探针；没有全套/Cargo运行。源码最终哈希与6.1一致。

### 6.6 累计回归与当前结论

| 缺陷 | 本次状态 | 证据 |
|---|---|---|
| T30-05B-F01 | **已修复/关闭** | 本轮counter 2/2，修复前后RED/GREEN及调用顺序 |
| T30-05B-F02 | **已修复/关闭** | 本轮cancel/deadline 1/1；独立字段/字节阈值、Unicode/转义及首错正控 |
| T30-05B-F03 | **打开** | 本轮外线程分配负控1 failed/exit101；unsafe在途指针风险静态说明 |

**最终当前结论：规范GO、代码质量NO-GO；05B切片仍不可交付，唯一阻塞F03。** 请求team-lead转owner定向处理新增测试设施隔离，不重开已关闭的生产F01/F02，不扩大到未来lib注册、LFZ内置或性能验收。原初审失败历史保持。

## ⑦ 2026-12-03 16:09 F03定向复审：关闭，当前reader切片双GO

**当前规范符合性GO、代码质量GO，仅限05B reader切片。** F03已修复/关闭，无本切片残余阻塞；不重新审阅F01/F02，不认证未来lib注册、LFZ两内置或性能。此前NO-GO与全部失败原件保留。

### 7.1 版本与生产前缀未变

本轮 `Get-FileHash src/csv.rs -Algorithm SHA256` 前后均：

```text
F045FED09502D01AD26B750622B7545C0E5174251DF4BC0896C8F15F411854B9
```

实际用ReadAllText截取首次 `#[cfg(test)]` 前的UTF8前缀，分别计算当前源码和原只读 `Temp/T30/csv-review-fix1-snapshot-v2.rs`，控制台：

```text
PRODUCTION_CURRENT=BC52CFA51CEF77DC740EAC04173CA745DC4A89FFDC566226B9E9D68C3DABC1BB
PRODUCTION_PRIOR=BC52CFA51CEF77DC740EAC04173CA745DC4A89FFDC566226B9E9D68C3DABC1BB
PREFIX_EQUAL=True
```

F01/F02生产路径保持不变；本轮只读cfg(test)见证及其三项相关测试，无旧分支重审。

### 7.2 F03原通过条件逐项结论

| 原通过条件 | 结论 | 本轮证据/源码 |
|---|---|---|
| 外线程真实分配不影响拥有者控制/计数/等待 | 通过 | 662–673行TLS owned状态；784–801行有black_box/volatile实际分配、join后copies仍0/token仍false；本人定向1/1 |
| 自身见证有效，不以从未武装/未实际分配换取通过 | 通过 | 804–818行拥有线程同型实际分配，copies>=1且token=true；本人guard定向1/1 |
| 无跨线程在途裸指针悬空 | 通过 | WitnessTrigger拥有Arc或Instant值，不再保存指向局部/Arc内部的裸指针；allocator只借本线程TLS，回调结束即释放借用 |
| guard同线程解除，正常/失败/unwind不留残留 | 通过 | 674–697行PhantomData<Rc<()>>使guard为!Send/!Sync；Drop取走TLS Option；正常drop、catch_unwind及解除后实际分配负控通过 |
| allocator重入及TLS teardown安全 | 通过 | const RefCell<Option>；711–723行try_with/try_borrow_mut失败则跳过，不unwrap/断言；计数saturating_add，不在回调构造堆对象/clone Arc；仅原子写、时间查询/yield；不跨回调保存借用 |
| 原cancel/deadline解码见证仍有效 | 通过 | 731–753行guard拥有控制副本，copies>0且<=8192，两分支真实执行；本人定向1/1、exit0 |

生命周期说明：guard正常drop时无逃逸的RefCell借用；allocator内不调用可panic的借用/计数断言。若发生重入，try_borrow_mut不成功即跳过；TLS析构期间try_with不可用则不再访问见证。TLS自身最终持有并释放owned状态，即使teardown阶段guard不能访问TLS，也不存在旧方案的跨线程悬空目标。guard销毁与在途allocator访问不再跨线程竞态。本轮未新增unsafe故障注入，也不把这些代码级安全判据描述成已跑过Miri或所有平台。

### 7.3 原件与本人定向实跑

实际读取作者 `csv-05b-f03-red-run.txt`、`green-{foreign,guard,decode}.txt`、`csv-05b-f03-saturated-{serial,parallel}.txt`。旧外线程RED为实际1条、copies实际1/期望0；三个GREEN各1 passed，最终独立串行/默认并行原件：

```text
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.02s
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s
```

这两项18/18仅为本人回读作者证据，**本轮没有重跑全套或Cargo**。为复现原F03闭合，本人以E1同一项目内环境独立编译当前字节：

```powershell
& (Join-Path $bin 'rustc.exe') --edition=2021 --test src/csv.rs -O -o Temp/T30/csv-review-f03-final.exe
# COMPILE_EXIT=0
& Temp/T30/csv-review-f03-final.exe tests::foreign_thread_one_byte_allocation_does_not_arm_decode_witness --exact --test-threads=1
& Temp/T30/csv-review-f03-final.exe tests::witness_guard_disarms_normally_and_on_unwind_without_residual_allocations --exact --test-threads=1
& Temp/T30/csv-review-f03-final.exe tests::decoded_field_loop_polls_cancel_and_deadline_before_copying_8193_more_fields --exact --test-threads=1
```

各命令原文均 `1 passed; 0 failed; ... 17 filtered out`，控制台三次 `TARGET_EXIT=0`；decode见证实际2.00s。完整输出分别保存在：

- `Temp/T30/csv-review-f03-foreign_thread_one_byte_allocation_does_not_arm_decode_witness.txt`
- `Temp/T30/csv-review-f03-witness_guard_disarms_normally_and_on_unwind_without_residual_allocations.txt`
- `Temp/T30/csv-review-f03-decoded_field_loop_polls_cancel_and_deadline_before_copying_8193_more_fields.txt`

### 7.4 最终回归状态与交接

| 缺陷 | 当前状态 |
|---|---|
| T30-05B-F01 | 已修复/关闭，沿§6结论，生产前缀未变 |
| T30-05B-F02 | 已修复/关闭，沿§6结论，仅复核见证自身仍有效 |
| T30-05B-F03 | **已修复/关闭**，原外线程负控不再复现，自身/guard/控制正控有效 |

**可交付（仅reader切片闸门）：当前规范GO、代码质量GO。** 后续注册与LFZ业务须另行验证，本次未作通过声明。本人仅追加本报告、更新本人STATUS/JOURNAL、生成当前项目Temp/T30新定向构建/日志；未改源码/正式测试/spec/共享状态或原验证工件，未提交/委派。
