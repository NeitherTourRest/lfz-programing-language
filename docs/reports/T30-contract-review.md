# T30-04 独立契约审阅

2026-12-03；verifier；仅静态审阅与字节枚举，未执行新功能、未重跑旧基线。

## 1. 结论总表

| 维度 | 结论 | 依据 |
|---|---|---|
| 已确认提案范围与原需求符合性 | **GO（通过）** | 检查型记录解构、共享解析器、单遍聚合均在范围内；没有 DSL/隐式转换/第三方依赖；两亮点分别测量，旧测试与 R-304 不放宽 |
| 接口可实施性与内部一致性 | **NO-GO（失败）** | G01：现有对象构造 ABI 无法满足契约规定的构造中轮询；G02：局部捕获与全局查名的边界表述冲突 |
| 当前版本冻结为无猜测实施契约 | **NO-GO** | 先关闭 G01/G02，再定向复审；不要求重新验证旧726基线 |

这是**设计闸门**，不是产品验收或性能/Agent收益认证。初审时REQUIREMENTS尚无T30专属R-ID；随后需求owner追加并小修的最终可读版本已补审，见§6。本人旧 STATUS 是 T29/注释审阅记忆，看板 T30-04 是本次任务入口；最新看板已由team-lead更新为“进行中”。

## 2. 审阅范围与逐项证据

完整读取 `T30-contract.md` 214行、三 spec §30及语法§7、原确认提案83行、REQUIREMENTS主体和原需求矩阵；核对真实 ast/parser/modules/evaluator/env/error/builtins/value/formatter/lib 接口及旧捕获、预算、图入口规则。源码没有 `graph.rs`，真实图结构/构建在 `modules.rs`，执行防御在 `evaluator.rs`。

以下“通过”仅指条款在文档中闭合/与现接口相容，不代表新代码运行结果。

| 检查项 | 结论 | 定位、证据 |
|---|---|---|
| 提案范围、两亮点独立验收 | 通过 | 原提案7–12、32–42、57–74行；契约4、174–193、206–214行；R-115/301–304/403/401 |
| 模式文法、四精确标签、语法诊断 | 通过 | syntax559–575、1056–1093；契约10–32、140–143；parser696–712原声明入口可独立分支，既有 IDENT/Soft 模式无需新全局关键字 |
| struct实例/模板、实际字段与方法、单次RHS、失败无半发布 | 通过 | 契约36–44；Value::Struct/StructDef及type_name见value58、128–136，StructObj::get/raw_fields见627–650；Env::define_named138–142追加新槽，批方法可沿此发布，不改旧cell |
| 旧局部cell与全局查名不变 | **失败** | G02；semantics129与515、契约42的范围未闭合 |
| AST消费者与写者交接 | 通过 | 契约28/32/208–214，IC1109–1117；需改parser267深度子节点、modules44–57多名声明/冲突、evaluator199–212图校验、1012执行与1079循环声明识别。formatter36–46复用parser，无独立AST重写；lib模块注册归tooling；env/value/evaluator归runtime，ast/parser/modules/error归core。没有发现必需的独立自由名分析器或迭代析构器被遗漏；现捕获由make_closure动态枚举局部，析构沿旧大栈规则 |
| CSV位置、EOF/BOM、引号/CRLF/裸CR、空行与标题 | 通过 | 契约75–100、154–168，四状态与EOF明定；见下方字节推演 |
| UTF8错误优先、逻辑记录上限与8KiB边界 | 通过 | 契约77–96：原字节列、仅首BOM免预算、终止CR计费/LF不计，N+1前拒绝；格式/长度/IO先锁存，完整记录才UTF8；跨块识别明定。字段元数据内存另计，不误称总内存16MiB |
| config预检、where跳过金额、i64/中间溢出、确定性JSON | 通过 | 契约48–69、100–102、170–193；builtins1247实际使用trim().parse::<i64>()，value617–639存在平均索引路径；JSON继续R-127，不混业务JSON与CLI状态JSON |
| 预算、资源关闭及错误类别 | 通过 | 契约118–134、170、212：native只cancel/deadline、steps共享不增扣、错误锁存、finish/Drop、attempt不吞全局终止；evaluator1794–1828有同类控制/finish路径、1932有旧溢出白名单落点。CSV新实现仍须真实同宿主关闭验证 |
| 最终输出对象构造期间轮询 | **失败** | G01，不能用外围poll冒充构造器内部poll |

### 字节与边界推演（不是解释器运行）

| 输入/边界 | 依契约推演 |
|---|---|
| `a\n"x" \n` | SP offset5、line2、column4、record2、field1，AfterQuote；与契约191一致 |
| `EF BB BF a LF "x LF y" LF` | 标题字段offset3/line1/column4；数据字段start offset5/line2/column1；内部LF推进物理行但不推进记录 |
| 空/仅BOM | EOF MissingHeader，位置分别offset0/3，record1/field1；不是仅标题成功 |
| `a\n` / `a\n\n` | 前者零数据；后者一条空字符串数据；EOF不得多造记录 |
| `a,b\nx,` | 尾空字段start=EOF；两列合法 |
| 数据记录含FF且引号未闭合 | 先UnclosedQuote，不先InvalidUtf8；若完整结束则InvalidUtf8在FF处 |
| N字节后终止LF / 再加终止CRLF | 前者允许；后者CR为N+1字节，RecordLimit；引号内LF仍计入N |

这些推演覆盖关键分支，不是四状态所有组合、所有8KiB拆分点的穷举测试。

## 3. 问题单

### G01（高，实施闸门）对象批构造与分批poll缺少兼容ABI

- 文件行：`docs/spec/T30-contract.md:69,126,212`；实际 `src/value.rs:78–79,617–623`。
- 具体无法实施点：69要求csvRead每条struct和最终合计使用**现 `Value::object` 批量构造索引**；126要求最终输出对象构造每最多8192处理字节或字段轮询。现object直接调用from_fields，后者对全部字段一次性循环、克隆键并建立HashMap，没有控制参数、分批入口或poll回调。
- 最小反例：合法CSV产生8193个不同组，全部匹配且各金额1；最终 `Value::object` 的索引循环必经8193字段却无法中途poll。实际没有运行此新调用；这是由真实函数体确定的ABI障碍。单次哈希/分配的同步豁免不能覆盖整个多字段索引循环；在准备Vec时poll也不能覆盖随后第二遍索引构建。
- 影响：实现者只能违反“现object”要求、漏轮询，或未经契约交接扩展value ABI；宽标题的csvRead同样涉及索引构造。
- 责任人：language-architect裁定；runtime-dev实施（value/evaluator同owner，勿让core/tooling越界）。
- 通过条件：明确允许且交接一个可中断、保持插入序/平均线性索引构造的路径，或明确收窄该同步构造阶段的poll承诺；两处条款一致。不得仅补前后poll后声称满足构造中8192上限。后续须有构造中取消/截止的目标测试，不在本轮代写。

### G02（中，语义冻结闸门）“旧闭包保留旧cell”未排除全局名字

- 文件行：`docs/spec/T30-contract.md:42`，`docs/spec/semantics.md:129,515`；实际 `src/evaluator.rs:794–812,923–950`。
- 最小反例（静态推演，未运行T30）：

  ```lfz
  #42
  let x = 1
  fn old() => x
  let {x: int} = {x: 2}
  print(old())
  ```

- 期望（旧规则保持）：全局变量不参与cell捕获，old按当前globals查名，打印2；若放入函数局部并先创建捕获x的闭包，则旧局部cell仍为1。
- 实际文档：契约42及semantics515无条件写“旧闭包保持/保留旧cell”，同时又规定“普通let不变”“模块home沿原规则”；旧semantics129明确全局不捕获。上述顶层反例因此存在两种读法。现make_closure939–940确实跳过globals；lookup811–812读取当前全局最后槽。
- 影响：可能误改已有全局/REPL行为，或让新语句在全局和普通let有不同捕获语义。不是要求新增全局快照设计，也不是断言当前实现有bug。
- 责任人：language-architect；runtime-dev消费。
- 通过条件：明确旧cell保证只涉及实际捕获的局部/继承捕获；顶层/模块全局及REPL继续动态查名。把上述全局2/局部1的区别写成明确判据，或如确需变更旧语义则先走需求决策，不能由实现者猜测。

## 4. 命令证据、身份与未覆盖范围

### E1：源码基点与改动范围

执行：

```powershell
git rev-parse HEAD
git diff --numstat -- docs/spec
git diff --name-only -- src tests Cargo.toml Cargo.lock
```

输出（Git另有LF→CRLF提示，非失败）：

```text
e09dfefa5a31316c631a2fb0f9e37e75dc2331be
16	0	docs/spec/interface-contract.md
14	0	docs/spec/semantics.md
45	1	docs/spec/syntax.md
```

最后一条无输出。审阅包为UTF-16LE（prefix FF-FE），Read拒绝binary后实际用 `Get-Content -LiteralPath '.opencode/team/agents/team-lead/T30-spec-review.diff' -Encoding Unicode` 读取。包内中文已有乱码，因此行号/语义以另行完整读取的真实规范为准，不把审阅包当权威源码。

### E2：真实ABI与字节枚举

执行（项目根；只读/stdout）：

```powershell
@'
from pathlib import Path
import re
v=Path('src/value.rs').read_text(encoding='utf-8').splitlines()
s='\n'.join(v[77:80]); f='\n'.join(v[616:623])
print('OBJECT_DELEGATES_TO_FROM_FIELDS=', 'StructObj::from_fields(fields)' in s)
print('FROM_FIELDS_FULL_LOOP=', 'for (i, (key, _)) in fields.iter().enumerate()' in f)
print('FROM_FIELDS_HAS_POLL=', bool(re.search(r'poll|control|deadline|cancel',f)))
for label,raw in [('AFTERQUOTE',b'a\n"x" \n'),('BOM_MULTILINE',b'\xef\xbb\xbfa\n"x\ny"\n')]:
 print(label+'_BYTE_WITNESS=',[(i,hex(c)) for i,c in enumerate(raw)])
print('NEW_CSV_IMPLEMENTATION_EXISTS=',Path('src/csv.rs').exists())
print('STATIC_PROBE_ONLY; NO_LFZ_EXECUTION')
'@ | python -B -
```

输出：

```text
OBJECT_DELEGATES_TO_FROM_FIELDS= True
FROM_FIELDS_FULL_LOOP= True
FROM_FIELDS_HAS_POLL= False
AFTERQUOTE_BYTE_WITNESS= [(0, '0x61'), (1, '0xa'), (2, '0x22'), (3, '0x78'), (4, '0x22'), (5, '0x20'), (6, '0xa')]
BOM_MULTILINE_BYTE_WITNESS= [(0, '0xef'), (1, '0xbb'), (2, '0xbf'), (3, '0x61'), (4, '0xa'), (5, '0x22'), (6, '0x78'), (7, '0xa'), (8, '0x79'), (9, '0x22'), (10, '0xa')]
NEW_CSV_IMPLEMENTATION_EXISTS= False
STATIC_PROBE_ONLY; NO_LFZ_EXECUTION
```

前一次只读探针曾用中文注释定位截取函数，在PowerShell管道编码下得到 `ValueError: substring not found`；已改按Read核实的行切片得到上述结果。首失败属于验证脚本，不是产品失败。

收工文档检查也曾因同一管道中文常量编码问题产生 `AssertionError`，不属于报告缺章或产品失败；改为ASCII章节锚点与围栏检查后复核。规范四文件SHA收工再次核对未变。

审阅时SHA256（`Path(...).read_bytes()` + `hashlib.sha256`实际计算）：

```text
T30-contract.md       94fd739389092769cfa9c1d16fdf5c7728ee28ffa04de16b494cd27febc5e31d
syntax.md             61c38b725f8b728c3724ce43a43e3f09099e50852fe809489091e11e60726b81
semantics.md          209ed37e38ab7a24b1ed48b9a56d3b3de94ea4a0d36488341166087fd29615f1
interface-contract.md 92e78bd9774ae1bdc724cc09036d45dbe38c707028b82287ac05bff31d36b715
```

### 未覆盖

- 没有cargo构建、LFZ新/旧运行、性能窗口、Agent对照、真实关闭/取消/故障注入或RSS测量；旧726/0只属已有团队证据，不记本人重跑。
- 未证明所有状态拆分/计数溢出注入/任意宿主手造AST均正确；没有新实现可认证。
- 性能题的1万/10万/100万、同题Agent预算/型号/顺序冻结仍须由后续专属计划落实；契约不是测评计划，不因未重复写全提案测量细节而判范围缺陷。
- BOM跳一份、裸CR拒绝、精确类型/Unicode trim、仅普通文件、资源非硬实时均属已授权架构裁决，不自动当缺陷。

## 5. 回归记录与提交建议

| 问题 | 状态 | 复验 |
|---|---|---|
| G01 | 打开 | 待owner裁定/规范修订后定向比对ABI与poll范围 |
| G02 | 打开 | 待明确局部/全局与REPL边界后复审 |

建议team-lead先回language-architect闭合两项；再由core/runtime做各自接口评审。本人不修规范/源码/测试，不代承诺修复时间，不修改共享看板，不提交Git。本次报告交付完成，但当前契约**不可按无歧义冻结版本放行实施**。

## 6. 补审：REQUIREMENTS §T30 最终可读版本

2026-12-03 14:46复读532–556行，绑定整个需求文件SHA256：
`5007e2755d5aa2be9b9e230ad98483c8dbee0f0722ef68f6db8bb24f6dbd8858`。
本节以**小修后版本**为准；首次读到的debug cargo run、新订单≥200行及未声明runner待交付的问题，最终版本已移除，不列为当前缺陷。

**新增需求矩阵静态符合性：GO（通过，作为待交付验收约定）**。不关闭前文G01/G02，不将矩阵通过混成产品实现通过。

| R-ID / 行 | 结论 | 与契约及命令语义核对 |
|---|---|---|
| R-141 / 538 | 通过 | 四标签、单次RHS、原子发布、错误span、旧cell及dump引用契约§1–2/6；明确同一冻结release和对应Rust测试流程，不再隐式启动debug构建。`$lfz=...; & $lfz test`为现CLI合法形态，但目前运行旧候选不能证明新特性 |
| R-142 / 539 | 通过 | 字节/状态机/限额/首错断言覆盖契约§3–4/6，显式`--binary $candidate`，脚本标待交付。两个入口同错须按契约172“消费到同一位置”解释；不得将聚合提前遇业务错但csvRead继续扫描的不同首错误判失败 |
| R-143 / 540 | 通过 | 合法输入两路径等价、未匹配金额跳过、i64/中间溢出、仅标题均符合；结构审计与计时分开；移除原`cargo test ... csv`仅靠filter可零用例成功的弱判据，现要求实际parser/runtime流程证据 |
| R-144 / 541 | 通过 | 同宿主关闭正负控、Drop spy、取消/截止/steps/attempt与原回归均引用正确。未来Python runner须编排对应Rust/lib同宿主见证；不能仅运行CLI、等待子进程退出后重开文件就宣称满足本条 |
| R-306 / 542 | 通过 | 三规模、stdlib、公平轮次与启动/净时/RSS/哈希/字节oracle对应提案及契约193；不强设LFZ更快、不改R304。runner是待交付协议，不存在本身不是本阶段实现缺陷 |
| R-417 / 543 | 通过 | 同题/同预算/模型/指南、随机或交叉顺序、首轮指标及失败原文，对应防错独立主张；无改善则不认证收益，与性能交付分离 |
| R-512 / 544、554 | 通过 | 明确订单端到端示范与DEV_RECORD，不要求新示范凑200行；原课程应用≥200行独立保持，未扩大用户范围；显式候选参数与待交付runner状态明确 |

### 命令核查证据与执行前提

实际执行PowerShell语法解析（仅ParseInput，不调用待测命令）：

```powershell
$text = [IO.File]::ReadAllText((Join-Path (Get-Location) '.opencode/team/REQUIREMENTS.md'))
$section = ($text -split '(?m)^## T30 ')[1]
$count=0; $bad=0
foreach($m in [regex]::Matches($section,'`([^`\r\n]+)`')) {
  $cmd=$m.Groups[1].Value
  if($cmd -match '^(\$lfz\s*=|\$candidate\s*=|python -B |Test-Path )') {
    $tokens=$null; $errors=$null
    [void][System.Management.Automation.Language.Parser]::ParseInput($cmd,[ref]$tokens,[ref]$errors)
    $count++
    if($errors.Count) {$bad++; Write-Output ('PARSE_ERROR '+$cmd)}
  }
}
Write-Output "T30_COMMAND_FRAGMENTS=$count; POWERSHELL_PARSE_ERRORS=$bad; EXECUTED=0"
Get-FileHash -Algorithm SHA256 '.opencode/team/REQUIREMENTS.md'
Test-Path 'Temp/T30/target/release/lfz.exe'
```

关键原输出：

```text
T30_COMMAND_FRAGMENTS=10; POWERSHELL_PARSE_ERRORS=0; EXECUTED=0
5007E2755D5AA2BE9B9E230AD98483C8DBEE0F0722EF68F6DB8BB24F6DBD8858
True
```

10段为筛选到的候选/runner/Test-Path片段；不包含R-141中禁止使用的`cargo run`，不代表执行10次测试，也未验证不存在runner的argparse。

- R-144/306/417/512的片段复用R-142/143已经定义的`$candidate`。**单条复制到新PowerShell会话时须先赋值**（或传已冻结候选绝对路径），不能让空变量造成`--binary`缺值。此为明确执行前提，不能把片段当独立、自包含的一键命令。
- 相对路径以当前worktree根为CWD；环境报告29行明确`CARGO_TARGET_DIR=Temp/T30/target`，最终路径已与此对齐。冻结时仍需记录实际候选hash及对应源码/构建测试身份；路径存在不等于冻结或T30实现完成。
- 实际用`Path(...).exists()`核到以下均为`False`：`tests/t30_csv_cli.py`、`docs/reports/T30-independent-evidence/verify_resources.py`、`benchmarks/t30/verify_results.py`、`docs/validation/t30-agent-eval/verify.py`、`app/t30_orders/verify.py`、`app/t30_orders/main.lfz`、`app/t30_orders/DEV_RECORD.md`；默认`target/release/lfz.exe`亦为False。待交付协议已如实标注，因此**当前不能声称这些命令已可运行或已通过**。
- ABI/关闭、性能manifest及Agent计分协议尚待各owner交付与实测；本次只验证约定与现存的区分，不创建runner、不启动旧Rust基线。

补审无新增阻塞缺陷；最终闸门仍为§1的工程 **NO-GO（G01/G02打开）**。

## 7. 第一次定向复审：G01/G02（2026-12-03 14:55）

**当前工程契约结论：GO，仅设计闸门。G01、G02均已修复/关闭（规范层）**。前文初审NO-GO及缺陷原文保留，不作历史覆盖。新ABI尚未实现，本结论不认证产品、测试、性能、Agent收益或发布；也不代替team-lead后续core/runtime接口评审与实施授权。

轻量启动，仅恢复本人STATUS；读取架构师修订定位、原问题通过条件、契约§2/§5.1及相关联动。不重复原需求GO、726基线或全CSV审阅。

### 7.1 定向核对

| 问题/通过条件 | 结论 | 修订证据及必要推演 |
|---|---|---|
| G01：可中断ABI可实施 | 通过 | 契约151–165：两个crate内部泛型入口，owned Vec加短期`&mut F`，`F:FnMut()->Result<(),E>`，E无额外约束。value仅传播E、不依赖Interp/CSV类型；evaluator在释放输入RefCell借用后可把暂借self的native poll闭包传入。无需要求E为Send/Clone/'static，无保存闭包导致的生命周期障碍 |
| G01：插入序/first-match与平均线性 | 通过 | 169–170：保留完整原fields、不克隆Value/不排序过滤，HashMap按顺序entry并保首下标，重复项不删除。容量预留一次；与原from_fields617–623的first-match索引及raw_fields序相容 |
| G01：UTF8及双8192计数 | 通过 | 171：统计复制字节与完成字段，自上次poll任一达8192即poll并同时清零，重复键也计字段。按合法字符边界取不超剩余额度的块；剩余额度容不下下一标量则先poll，因此多字节字符不会切坏，也不会因剩1–3字节无法前进 |
| G01：原8193字段反例 | 通过 | 171–172：内部第8192字段完成必poll（若先触字节阈值则更早poll）；8193字段之后仍有末次poll。短键/空键不能绕过字段阈值，单长键不能绕过字节阈值 |
| G01：失败丢弃/无第二遍无poll构造 | 通过 | 172–175：成功对象直接Rc/RefCell包装，禁止再跑object/from_fields；Err丢弃局部索引及owned字段，保原E且cleanup不poll，CSV整次临时输出也丢弃。包装后runtime发布/返回前再次native poll。旧入口及其它调用者不被机械迁移 |
| G01：联动无残留矛盾 | 通过 | 契约86、143明确每行/最终合计走新入口，旧object不可替代；semantics520、IC1113一致；契约257增加原反例、长Unicode键、空对象、重复键、内部取消/截止及丢弃目标验收。单次std哈希/比较/分配豁免没有扩大为整个索引循环豁免 |
| G02：局部/继承旧cell与动态globals | 通过 | 契约42–44、semantics515、IC1120明确区分实际局部/继承捕获与入口/模块/REPL根globals；home规则及局部优先级不变。继承旧cell不会因新同名全局槽而回落查global |
| G02：全局2/局部1例子准确 | 通过 | 契约46–59：顶层old不捕获global，解构追加同名槽后old调用读2；localCase中oldLocal在局部x=1时已捕获该cell，解构只追加新槽，最后表达式oldLocal()返回1。模块全局与REPL根同动态lookup判据已明确；没有把“旧cell”推广为全局快照 |

UTF8目标推演：若已复制8191字节且下一标量为4字节，剩额1不足，先poll清零，再完整复制4字节；不存在越8192复制或切开UTF8的必要。空对象有入口及末尾poll。此处均为**条款推演**，不是新构造器实际执行或取消注入证据。

### 7.2 可复核身份与命令证据

实际执行只读命令：

```powershell
@'
from pathlib import Path
import hashlib
for f in ['docs/spec/T30-contract.md','docs/spec/semantics.md','docs/spec/interface-contract.md']:
 b=Path(f).read_bytes()
 print(f, 'lines='+str(len(b.splitlines())), 'SHA256='+hashlib.sha256(b).hexdigest())
print('STATIC_REVIEW_ONLY; PRODUCT_EXECUTIONS=0')
'@ | python -B -
git diff --name-only -- src tests Cargo.toml Cargo.lock
```

关键原输出：

```text
docs/spec/T30-contract.md lines=259 SHA256=01d001286778c291736a839b5404d4a486cd58f5970b4b2664f2523bee076126
docs/spec/semantics.md lines=520 SHA256=f8a60975c789958152af4a8be99c156c03b597070c9738b88d4ef41e68305c52
docs/spec/interface-contract.md lines=1120 SHA256=564ade95177869a5272e501a623608a1bfd2e6f890b29c928913a68329a063be
STATIC_REVIEW_ONLY; PRODUCT_EXECUTIONS=0
```

Git命令无输出。另按上述Read行号逐条核实实际规范文字；不以架构师自报的PASS替代本人审阅。无新源码实现，因此不运行cargo/新ABI编译或LFZ程序，不把“尚未实现”当作本设计修复失败。

### 7.3 回归记录追加及当前最终状态

| 问题 | 初审 | 第一次定向复审 | 当前状态 |
|---|---|---|---|
| G01 | NO-GO，缺内部poll构造ABI | 新泛型入口、内部双计数、UTF8分块、直接包装及失败丢弃闭合 | **已修复（规范层）/关闭** |
| G02 | NO-GO，局部/全局边界含混 | 局部/继承cell与globals/home动态查名、全局2/局部1闭合 | **已修复（规范层）/关闭** |

本轮无残余阻塞或必要扩看中新发现的设计缺口。**工程契约GO**只关闭这两个原设计问题；实际取消/截止、first-match、插入序、失败释放与各捕获场景仍须实现后RED→GREEN及独立实测，不预记为通过。
