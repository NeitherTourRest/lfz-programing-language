# T30 权威实施契约：记录解构与 CSV→JSON

> 2026-12-03，language-architect。状态：G01/G02 首次修订已交付，待独立定向复审；未通过前不得放行实现，尚未实现/实跑认证。先行 ADR：DECISIONS.md「T30 记录解构与 CSV 权威契约定稿」及「T30 G01/G02 首次闸门修正裁决」。
> 本文是三 spec §30 的规范性细则。无整套 DSL、静态 schema、隐式转型、第三方 crate、新 CLI 选项或旧测试豁免。故事：依赖字段在源码显式可见，小数据可逐行检查，大 CSV 可融合汇总；防错/性能优势各自测量，不能互相代替。

## 1. 文法、AST 与解析交接

ISO EBNF（替换 syntax §7 的 decl_stmt，其余使用原定义）：

```ebnf
decl_stmt = ( "let" | "var" ) , IDENT , "=" , expression | record_decl ;
record_decl = "let" , "{" , record_bindings , "}" , "=" , expression ;
record_bindings = record_binding , { "," , record_binding } , [ "," ] ;
record_binding = IDENT , ":" , record_type ;
record_type = "int" | "float" | "string" | "bool" ;
```

每条规则正反例、Soft/SIG 模式及消歧见 syntax §30。四标签在 token 层仍是 IDENT（不是全局保留字），禁止 `_`、关键字、字符串键、重复名字、别名、嵌套、默认值及空模式；允许末逗号。原优先级、关联性、RHS 表达式/终结/嵌套深度限制不变。

core 在 `src/ast.rs` 增加以下**数据形状**（这是接口描述，不是实现代码）：

| 类型 | 字段/变体 | derive |
|---|---|---|
| StmtKind | `RecordDecl { bindings: Vec<RecordBinding>, init: Expr }` | 沿原 |
| RecordBinding | `pub name: String, pub name_span: Span, pub type_span: Span, pub expected: RecordType` | Clone, Debug, PartialEq |
| RecordType | `Int, Float, String, Bool` | Clone, Copy, Debug, PartialEq, Eq |

Stmt 外包装 span=let；name_span=字段 IDENT 首字符；type_span=标签 IDENT 首字符。沿原 Unicode 标量列、1-based、来源 sidecar；不增加 Span end 字段。RHS 保原 Expr.span，不合成多个 Decl、不将标签保为 Expr。新语句结构深度=1+init 深度，bindings 是叶元数据、不虚增 AST 深度；所有现有迭代遍历/安全析构都必须访问 init。

`let` 后 `{` 唯一进入本模式；`var {` 按原 UnexpectedToken（expected="变量名"）拒绝。读到第二个重复名字立即在该名字处报 RecordDuplicate；标签为不支持的 IDENT 时在标签处报 RecordType（见 §6），标签为其它 token 时沿 UnexpectedToken(expected="类型标签")。其它缺 token 沿原 UnexpectedToken/IncompleteExpr，不另造词法错误。Soft 区间只包模式花括号；EOF 缺必需后续 token 沿原 REPL probe Incomplete，已有明确非法 token 为 Error。

顶层每个名字均参与 parser/modules 的声明集合、export 校验、import 冲突，冲突 Span 使用该名字的 name_span（不是 let）。runtime 的图防御检查也加入全部名字、合法非空模式及去重。函数自由名/捕获分析、调试名字及 while 直接声明识别须把它当声明，防止空环境消除泄漏绑定；逐字段顺序与普通连续 let 相同。

## 2. 单次 RHS 与环境发布

1. 新节点沿原 stmt 入口 poll → 以当前旧环境求值 init 一次。若产生 Err/Return/Break/Continue → 原样传播，无发布。
2. RHS 非 `Value::Struct`（`StructDef` 也拒绝，即使 type_name 为 struct）→ RecordSource，span=let。
3. 实例 → 一次不可变借用，按模式书写序使用实际字段查找（包括函数字段，不能用 A5 data_fields/has 隐去方法）。首个缺失在 name_span 用原 FieldError；首个类型错在 name_span 用 RecordField。精确 Value 变体匹配：Int/Float/Str/Bool；不作数值加宽、不转 string、不调用户函数。
4. 将所有值克隆至有序临时 `Vec<(String, Value)>`，标量沿原值语义；验证结束释放对象借用。此时才调用 `Env::define_immutable_batch`，返回语句值 nil。
5. 批量方法签名：`pub(crate) fn define_immutable_batch(&mut self, bindings: Vec<(String, Value)>)`，返回 `()`。只接受已验证、去重、有序列表；在一个环境可变借用内按输入顺序新增 immutable 槽，等价于逐项 define_named(name,value,false)，不改已有槽/cell。提交期无 poll、用户代码或可恢复错误；分配失败/panic 沿现宿主边界，不承诺 OOM 事务。

验证失败 → 目标槽数、名字表、旧绑定、旧捕获 cell 不因**发布**改变。RHS 的旧变量/容器/IO 效果保留；不得为“原子”回滚 RHS。同层重复声明依现 define_named 后槽遮蔽前槽，不能把它误判重复绑定错误（只有模式内部重复为 SyntaxError）。**只有实际捕获的局部或继承捕获**保留旧 cell；在发布后创建的闭包按原规则捕获新局部槽。入口顶层、模块 globals 和 REPL 根环境不参与cell捕获：未由局部/继承捕获遮蔽的名字，仍在调用时按原 home/globals 查当前最新绑定，既有闭包也能看到新的全局同名槽，不改成全局快照。字段检查不额外扣 LFZ 步；提交前一次 native-only cancel/deadline 检查，观测终止则不发布（不额外检查 steps）。成功的 `;;` 按新槽顺序可见；普通 let 不变。

G02 判据（T30实现后验收，非已运行证据）：下面同一程序应依次输出 `2`、`1`，不能因解构改变原捕获边界；模块全局同第一项，REPL将第一项语句依次提交也须得到2。局部的旧cell经父闭包继承给子闭包时仍保留该cell，不回落到新全局/新局部槽。

```lfz
#42
let x = 1
fn old() => x
let {x: int} = {x: 2}
print(old())
fn localCase() {
    let x = 1
    fn oldLocal() => x
    let {x: int} = {x: 2}
    oldLocal()
}
print(localCase())
```

手工构造非法 AST：在 RHS 前拒绝空模式（原 UnexpectedToken expected="记录字段",got="}"）或重复名字（RecordDuplicate）；图入口沿原 InvalidGraph 防御路径拒绝，不执行任何节点；RecordType 枚举本身排除了非法标签。

## 3. 两内置：预检、遮蔽与结果

`csvRead(path) -> array[struct]`，`csvGroupSum(config,path) -> struct`。名称普通 IDENT，按局部/捕获/模块全局绑定优先派发，绑定值不可调用则原 TypeError，不回落内置。仅未绑定直接名字调用/管道脱糖可用；裸名不提供一等值。按原顺序求全部实参一次（副作用保留），然后依下列固定顺序预检，空文件也不能跳过：

| 顺序 | csvRead | csvGroupSum |
|---|---|---|
| 1 | arity=1 | arity=2 |
| 2 | path 必须 Str | config 必须 Struct 实例；再 path 必须 Str |
| 3 | — | 必需键按 whereField,equals,groupField,sumField 顺序查存在性；缺首个即 CsvConfig |
| 4 | — | 所有实际存储字段（raw_fields，含方法）中多余键按 UTF-8 字节序取首个，报 CsvConfig |
| 5 | — | 四键值按上述顺序检查 Str，首错 RecordField 的 CSV 专用变体 CsvConfigType |
| 6 | path 含 NUL 拒绝 | 同左 |
| 7 | native cancel→deadline | 同左 |
| 8 | 普通文件 metadata/open/handle metadata | 同左 |

arity 沿 ArgCount(name=内置名,n=1或2,m=实际)。基础参数类型沿 BadOperands(op=名称,lt=实际 type_name,rt="string"或"struct instance")，模板亦拒。配置的 keys/values 不使用 A5 数据面过滤。配置是已有 struct 表达式，字面量重复键仍沿原末次 set 覆盖，不新发明重复字面量检查；预检只看最终对象。四字符串复制成 owned config 后释放 RefCell 借用，不跨 IO 持有借用。不限制选择器非空/互异：where/group/sum 可同列，equals 可空；空选择器将因空标题禁令在标题校验后报缺列。

路径相对 host CWD，不相对模块；不增 http/process 能力，不先 canonicalize。空路径沿 IO 失败；NUL 是显式 ValueError。只普通文件，metadata 跟随符号链接、open 后再验证 handle metadata；普通文件符号链接允许。与 T19 相同 TOCTOU、读中变更、同步 OS 阻塞边界，不声称锁/快照/沙箱。

csvRead：每条数据记录一次创建全新匿名 struct，字段插入序为标题序，值全为 string；数组按输入记录序。不跳空行、不推断数字/bool/nil。标题后 EOF → `[]`。全量物化，空间随文件增长。

csvGroupSum：合法标题后，按 whereField/groupField/sumField 顺序找精确标题，不存在报 CsvData MissingColumn（若多选择器相同，只要同一列存在即可）。逐条先解析、解码、校验列数，然后 where 文本与 equals 完全相等（无 trim、大小写折叠、Unicode 归一化）才进行金额转换；不匹配行也验证 CSV，但不解析金额。group 原文作键，空串合法。sum 原文按 §4 转 i64；首次组从 0 起 checked_add，此后按输入顺序 checked_add，任何中间溢出即失败，不等末尾抵消。零和组保留，不排序输入、不调用用户 callback。成功返回全新匿名 struct，内部字段按分组首次出现顺序插入（不依 HashMap 随机遍历）；对外 keys/display/jsonStringify 仍原 UTF-8 字节序。无匹配/仅标题 → `{}`。

runtime 的 owned 配置形状为 `CsvGroupConfig { where_field:String, equals:String, group_field:String, sum_field:String }`（私有，四字段与 camelCase LFZ 键一一映射）。标题校验只做一次、选择器只定位一次；重复标题检查用集合、分组用 HashMap 到首次插入序 Vec 槽位（或同等不逐行线性扫描全部组的结构）。构造每条 csvRead struct/最终合计必须用 §5.1 的新 `Value::try_object_with_poll` 可中断批构造入口，不能用无内部poll的旧 `Value::object`/`StructObj::from_fields` 替代，也不能逐字段线性查找形成 O(k²)。平均扫描/聚合 O(raw输入字节+哈希/比较成本+输出大小)，键索引平均复杂度而非最坏常数，不以时间证明复杂度。

## 4. 唯一 CSV 字节状态机

### 4.1 编码、位置与限额

- 不经 LFZ loader、不要求 #42、不按扩展名处理。文件起始若恰为 EF BB BF → 丢弃一份 BOM；第二份或其它位置 U+FEFF 是普通数据。BOM 不计首记录预算，但 raw offset 与字节列照原文件计（首字段在 offset=3,line=1,column=4）；空或仅 BOM → MissingHeader。
- 严格 UTF-8，不 lossy。NUL 与其它非分隔控制字符作为合法字段数据（原 JSON 会转义）；无注释、无空白 trim。
- 原始位置 `CsvPos { offset:u64, line:u64, column:u64, record:u64, field:usize }`：offset 0-based raw 字节，line/column/record/field 均1-based；column 按**字节**而非 Unicode 标量。每个 LF 后 line+1,column=1；CR 自身只占一列，CRLF 仅 LF 使物理行增长。record 含标题=1；字段在逗号后+1；引号内 LF 增 line 但不增 record。EOF 的位置为下一个待消费字节位置。所有计数 checked，溢出在待推进的当前字节位置报 CounterOverflow，不 wrap；空流也用 record=1,field=1。
- `CSV_MAX_RECORD_BYTES=16777216` 固定；逻辑记录的原始语法字节计费（引号、逗号、转义的两个引号、引号内所有 LF/CRLF 均计；终止 LF 不计，终止 CR 计；EOF无终止符照实际计）。允许 N，在消费 N+1 前拒绝且不累积余下记录。与 T19 共用16MiB数量及终止LF前raw含CR口径，但范围是**逻辑记录**，不能改成每物理行16MiB以绕过跨行上限。
- 固定8KiB缓冲、按需受限分配，不先读取整文件。记录 raw 缓冲 length/capacity 不超过 cap，避免几何扩容超 cap；字段值及字段边界元数据也只属于当前记录。csvGroupSum 不保历史 records/struct 数组，内存 O(标题+当前记录+不同组键/合计+8KiB)，不是任意输入恒定内存；csvRead 额外保存全量输出。字段元数据有明确 O(字段数) 开销，不能宣称总内存恰16MiB。

### 4.2 状态与转换

逻辑状态 `Start`（字段起始）、`Bare`、`Quoted`、`AfterQuote`。读记录前 Start、field=1；字段开始位置为其第一个 raw byte（引号字段取开启引号，空字段取逗号/终止符/EOF），在结果中保留。

| 状态 | 逗号 | 双引号 | LF 或 CRLF（完整序列） | 其它合法字节 |
|---|---|---|---|---|
| Start | 结束空字段，下一字段 Start | 开启 Quoted | 结束空字段并交付记录 | 加入字段，转 Bare |
| Bare | 结束字段，下一字段 Start | QuoteInBare 错误 | 结束字段并交付记录 | 加入字段，保持 Bare |
| Quoted | 加入字段 | 转 AfterQuote | 原始 LF 或 CRLF 原样加入字段，不终止记录 | 加入字段 |
| AfterQuote | 结束字段，下一字段 Start | 解码为一个 `"`，回 Quoted | 结束字段并交付记录 | AfterQuote 错误（包括 SP/TAB） |

任何状态 CR 若下一字节不是 LF（含 EOF）→ BareCr，在该 CR 位置报错；不把裸CR当新行或普通数据。需跨8KiB边界识别 CRLF/双引号/BOM/UTF-8，不受缓冲分块影响。反斜杠不转义任何字符。

EOF：Quoted → UnclosedQuote，位置 EOF；其它状态若本记录已经消费至少一个字节/逗号/引号 → 结束当前字段并交付记录；全新未消费记录 → None。尾换行不造额外记录；空物理行会产生一个空字符串字段。例：`a\n` 只有标题无数据；`a\n\n` 有一条空值记录；`a,b\n\n` 数据列数1不符2；`a,b\nx,` 的末字段为空且合法。仅 `""` 是空标题，拒绝。

UTF-8 在完整记录的 raw bytes（去起始 BOM，不包括终止 LF，包含终止 CR）上严格校验，然后从已确认边界解码/去外引号/把 `""` 还原 `"`。不重新运行另一套宽松 CSV parser；可先扫描 raw+边界，再一次 decode。首次非法 UTF-8 位置按 raw `valid_up_to`，field 为该位置所属字段。错误优先：流式遇到的格式/长度/计数/IO错误先锁存；只有成功到记录边界才检查本记录 UTF-8，之后才查标题/列数/业务值。因此未闭引号且含坏 UTF-8 → UnclosedQuote，不因缓冲区预读而改变；不能预先验证整文件 UTF-8 导致后行错误覆盖前行业务错误。

### 4.3 标题与整数

第一逻辑记录为标题。完成格式/UTF-8验证后按字段序检查：空字符串 → EmptyHeader；已见完全相同标题 → DuplicateHeader，定位第二次字段 start。标题不 trim、不限制 LFZ IDENT（空白、中文、换行、逗号等合法且按原文访问）；`" "` 非空合法，`"a"` 与 `" a"` 不重复。数据记录须与标题列数相等，否则 Width 位置为数据记录 start（field=1）。空文件不等于仅标题，MissingHeader 在 EOF。

金额转换刻意对齐现 `builtins::b_int` 的字符串分支：先 Rust `str::trim`（Unicode White_Space：U+0009..000D、0020、0085、00A0、1680、2000..200A、2028、2029、202F、205F、3000），再 `+` 或 `-` 可选且仅一次，再至少一个 ASCII `0..9`；禁止 `_`、小数点、指数、十六进制、非ASCII数字和内部空白。前导零、`+1`、`-0` 合法。范围 -9223372036854775808..9223372036854775807。非法/空/转换越界均 CsvData Integer，ValueError（与现 int(string) 转换失败类一致），位置 sum 字段 start；累计 checked_add 越界为 CsvSum OverflowError，带同一字段位置，不能用饱和/wrap/float。用户显式 `int(amount)` 的旧消息/调用 Span 不改。

## 5. Rust 模块 ABI 与执行控制

runtime 唯一实现新内部 `src/csv.rs`（该文件待创建，路径不是既有实现证据）；tooling 唯一注册 `pub(crate) mod csv;`。以下字段/方法均 pub(crate)，Reader 私有状态，纯 std、无 Value/Env/Invoke/Rc/脚本错误依赖：

| 类型 | 精确形状/约束 |
|---|---|
| CsvControl | `deadline: Option<Instant>, cancel: Option<Arc<AtomicBool>>`；Clone,Debug |
| CsvPos | `offset:u64,line:u64,column:u64,record:u64,field:usize`；Clone,Copy,Debug,PartialEq,Eq |
| CsvField | `text:String, start:CsvPos`；Debug |
| CsvRecord | `start:CsvPos, fields:Vec<CsvField>`；Debug |
| CsvIssue | `QuoteInBare, AfterQuote, UnclosedQuote, BareCr, InvalidUtf8, RecordLimit, CounterOverflow`；Clone,Copy,Debug,PartialEq,Eq |
| CsvReadError | `Cancelled, Deadline, Data { at:CsvPos, kind:CsvIssue }, NotRegular, Io { operation:String, message:String }`；Debug |
| CsvReader<R: std::io::Read> | 独占 R、8KiB BufReader/固定缓冲、当前状态与计数；不暴露文件到 LFZ |

精确方法：

- `CsvReader<File>::open(path:&str, control:&CsvControl) -> Result<Self,CsvReadError>`：metadata→open→handle metadata；NUL防御为 Io(operation="请求校验",message="无效 CSV 路径")；其它 operation 为 metadata/open/read，message 内部 OS 原错，不输出给脚本。
- `CsvReader<R>::new(reader:R) -> Self`：不做 IO，只用于共同扫描入口/内存及故障注入验证；open 也构造相同状态机，不能另有文件版 parser。
- `next_record(&mut self, control:&CsvControl) -> Result<Option<CsvRecord>,CsvReadError>`：唯一 CSV 扫描及字段解码入口，不做标题/业务转换。EOF返回 None；失败后不承诺恢复/继续，调用者立即 finish。
- `position(&self) -> CsvPos`：当前待消费位置（None后即EOF），供 MissingHeader；不推进。
- `finish(self)`：消费 owner，drop缓冲/File，返回 `()`；Drop兜底。std不提供 close错误回传，不新造 FFI/cleanup sidecar。

native poll 顺序 cancel Acquire→`Instant::now()>=deadline`，不检查或扣 remaining steps。open 各阻塞操作前、每最多8192个扫描raw字节（即便仍在已缓冲块）、每次返回 record/EOF 前检查；runtime 在预检后/open前、每条记录业务处理后、最终成功返回前检查。标题/字段验证和分组操作的长循环每最多8192处理字节或字段（先达到者）检查；单个字符串比较/trim/哈希/分配仍属同步native，不承诺硬时限。每条csvRead对象和最终输出对象的**索引构造内部**必须按 §5.1 分批poll；准备字段Vec期间或旧构造器前后poll不能替代它。不在持 env 提交借用时poll。

已确定错误优先锁存，不再以 cleanup poll 覆盖它。正常结果成功返回前观测取消 → 取消优先成功。所有路径统一 outcome→finish→返回，错误、UTF8、超限、业务错、EOF、取消/deadline时文件均在外层 attempt 返回前释放。系统同步 open/read、内存分配不可硬取消，不创建脱离线程。每次调用自有 reader，无共享 offset。

runtime evaluator 私有签名 `csv_read(&mut self,args:&[Value],span:Span)->R<Value>` / `csv_group_sum(&mut self,args:&[Value],span:Span)->R<Value>`；重用本会话 limits 的 owned控制快照，映射错误后 note_error_span。两个内置共享 reader、标题校验帮助函数与位置格式，不共用全量 rows 路径来实现聚合。BUILTIN_NAMES 77→79字母序加入 csvGroupSum/csvRead；普通/HOF表仍合计73，HOF8。无上下文 call/call_with 两名称在数量检查前 BadOperands(op=名称,lt="function",rt="evaluator context")，沿 forEachLine 机制；无一等内置值/新公开 evaluator API。

### 5.1 G01：可中断对象批构造的内部 ABI

runtime唯一在 `src/value.rs` 新增下列crate内部入口，不改全局旧API、不把Env/Invoke/Interp/CSV控制类型或脚本错误绑定进value；以下是签名契约，不是实现代码：

```text
pub(crate) fn Value::try_object_with_poll<E, F>(
    fields: Vec<(String, Value)>, poll: &mut F
) -> Result<Value, E>
where F: FnMut() -> Result<(), E>;

pub(crate) fn StructObj::try_from_fields_with_poll<E, F>(
    fields: Vec<(String, Value)>, poll: &mut F
) -> Result<StructObj, E>
where F: FnMut() -> Result<(), E>;
```

`E`无额外trait/lifetime约束（不要求Error/Clone/Send/'static）；`F`是同步宿主轮询闭包，不是LFZ用户回调。CSV evaluator取 `E=Box<LzError>`，注入仅检查本会话cancel/deadline的闭包；无额外AST步、不调用用户函数。`&mut F`只借到本次调用结束、不保存/逃逸，允许其暂借Interp；调用前fields已经owned且释放所有输入RefCell借用，不将Env传给value。其它内部使用者可用自己的E，但不因此改变T30错误类。

所有权与构造：

1. 消费完整owned fields Vec；不克隆Value、不排序/过滤/修改原字段序。索引初始为空，按字段书写/插入顺序建立；重复键沿旧from_fields的first-match索引行为（fields本身仍保留全部原项）。CSV自身标题/分组唯一性规则不变。
2. 在局部私有builder中保有原fields和新HashMap索引；一次按字段数预留索引容量以避免增长反复重建索引，初次分配与单次HashMap操作仍是同步std边界。每个键复制成索引owned String必须按UTF-8合法边界分块，而不是一次clone整个键或最后再调用旧from_fields。平均时间 O(字段数+键总字节+哈希/比较成本)，额外空间 O(字段数+键总字节)，不逐字段扫描已建字段表。
3. 内部先poll一次（空对象也检查），然后维护自上次成功poll以来的两个计数：已复制的键UTF-8字节数、已完成的字段索引插入数。键复制每块不大于剩余8192字节额度，切点必须为字符边界；若剩余额度不足容纳下一个标量，先poll再复制。字节达到8192或字段达到8192就立即poll并同时清零两计数；字段计数在该字段的索引entry处理完成后增加（重复键也计一次）。禁止把多字段索引循环归为“单次哈希/分配”豁免；单次键哈希/比较及分配本身仍不承诺硬中断。
4. 循环完成后再poll一次（即使刚好阈值也不省略），成功才组成完整StructObj。Value入口必须直接包装此成功对象为 `Value::Struct(Rc<RefCell<StructObj>>)`，不得重新运行from_fields/object而发生第二遍无poll索引构建。包装的固定分配属原同步边界；runtime在将结果加入局部输出数组或返回合计前再次native poll，观测取消则丢弃未发布结果。
5. 任一poll返回Err(E) → 原错误立即向上传播；部分索引、所有owned fields及其中Value引用正常drop，不返回部分对象/输入Vec，不修改已有对象或环境，不在清理中再次poll覆盖错误。csvRead已暂存的整次输出数组及聚合临时表在整次失败时也丢弃；取消不向LFZ发布部分成功值。宿主OOM/panic/析构沿旧边界，不伪装为E。

旧 `Value::object` / `StructObj::from_fields` 的公开签名、调用者和无poll行为保持；不全局重构或机械迁移其它构造路径。T30的每行struct与最终合计显式走新入口；其它既有JSON/普通字面量等路径不因此承诺新轮询点。runtime负责新ABI和evaluator接入，core/tooling不改value。

## 6. 错误模型（精确模板）

保持13类、LzError/Span/TraceFrame、attempt三/五/三字段 shape。以下“标识”是内部变体，不是用户输出 E-xxx。脚本错误 Span 与 source 始终是 LFZ 语句/调用点；CSV 数据位置只嵌入 message，不把数据文件当脚本 source，也不添加 attempt 数据位置字段。

core 独占 error.rs 新增：

| 枚举::变体（字段） | 用户消息（不含类名前缀） | 类/Span |
|---|---|---|
| SyntaxMsg::RecordDuplicate { name:String } | `记录解构重复绑定：{name}` | SyntaxError/第二名字 |
| SyntaxMsg::RecordType { name:String } | `记录解构不支持类型标签：{name}` | SyntaxError/标签 |
| TypeMsg::RecordSource { actual:String } | `记录解构需要 struct 实例，得到 {actual}` | TypeError/let |
| TypeMsg::RecordField { name:String, expected:String, actual:String } | `记录解构字段 '{name}' 期待 {expected}，得到 {actual}` | TypeError/name_span |
| TypeMsg::CsvConfigType { name:String, actual:String } | `CSV 配置字段 '{name}' 必须是 string，得到 {actual}` | TypeError/调用 |
| ValueMsg::CsvConfig { reason:String, name:String } | `CSV 配置{reason}字段：{name}` | ValueError/调用 |
| ValueMsg::CsvPathNul | `CSV 路径不能包含 NUL` | ValueError/调用 |
| ValueMsg::CsvData { offset:u64,line:u64,column:u64,record:u64,field:usize,reason:String } | `CSV 错误（记录 {record}，行 {line}，字节列 {column}，字段 {field}，字节偏移 {offset}）：{reason}` | ValueError/调用 |
| OverflowMsg::CsvSum { offset:u64,line:u64,column:u64,record:u64,field:usize } | `CSV 求和超出 i64 范围（记录 {record}，行 {line}，字节列 {column}，字段 {field}，字节偏移 {offset}）` | OverflowError/调用 |

CsvConfig.reason 只能为 `缺少`/`含多余`，name 为首错原键。RecordSource.actual 对 StructDef 固定为 `struct definition`，其它沿 type_name；RecordField/CsvConfigType actual 沿 type_name。缺失解构字段直接沿原 `LzError::Field {name,span}` 及原消息，不新增 Field 变体。

CsvData.reason 固定映射：

| 场景/内部 issue | reason | at |
|---|---|---|
| QuoteInBare | `未加引号字段中出现双引号` | 非法引号 |
| AfterQuote | `闭合引号后只能是逗号或记录结束` | 首非法字符 |
| UnclosedQuote | `引号字段未闭合` | EOF |
| BareCr | `裸 CR 非法，必须使用 LF 或 CRLF` | CR |
| InvalidUtf8 | `不是合法 UTF-8` | 首个非法raw字节 |
| RecordLimit | `记录超过 16777216 字节上限` | 首个超限byte |
| CounterOverflow | `CSV 位置计数超出范围` | 待推进byte |
| MissingHeader | `缺少标题记录` | EOF |
| EmptyHeader | `标题不能为空` | 空字段start |
| DuplicateHeader | `标题重复` | 第二同名字段start |
| Width | `字段数不匹配：期待 {n}，得到 {m}` | 记录start |
| MissingColumn | `标题缺少字段：{name}` | 标题记录start |
| Integer | `字段不是合法 i64 十进制整数` | sum字段start |

NotRegular/Io → 原 `LzError::Io {msg:format!("无法读取 CSV：{path}"),span:Some(call_span)}`，不泄露随机平台错误或改 readFile 旧错误；数据UTF8仍为 ValueError。Cancelled/Deadline → 原 ExecutionLimit 对应原因，不能 attempt 捕获。所有普通 T30 Type/Field/Value/Io 可捕获；runtime 在原 attempt 对 OverflowMsg::IntegerOutOfRange 的白名单**仅并列增加 CsvSum**，Capacity仍不可捕获。不增加运行错误类或吞分配/宿主故障。

检查顺序：§3参数预检→每记录§4流式/UTF8→标题空/重复→聚合必需列→数据列数→where比较→金额→累计；首错立即终止，不扫描尾部。两个内置对共同 CSV 缺陷在消费到同一位置时给同一 CsvData；配置缺列/金额错误是聚合独有，不保证 csvRead 的全文件尾错与聚合较早业务错相同。

## 7. 确定性示范与测量边界

下例为 T30 完成后的规范正例（未实跑），LFZ 字符串中的转义仅负责创建 CSV fixture：

```lfz
#42
writeFile("orders.csv", "region,amount,status\n东,12,paid\n西,not-an-int,void\n东,-2,paid\n")
let rows = csvRead("orders.csv")
let {region: string, amount: string, status: string} = rows[0]
assert(int(amount) == 12)
let totals = csvGroupSum(
    {whereField: "status", equals: "paid", groupField: "region", sumField: "amount"},
    "orders.csv"
)
assert(jsonStringify(totals) == "{\"东\":10}")
```

类型反例：`let {amount: int} = {amount: "12"}` → RecordField，不自动 int；配置反例 `csvGroupSum({}, "missing.csv")` → 缺 whereField，不能先 IO。CSV bytes反例 `a\n"x" \n` → AfterQuote，数据文件 line=2,column=4,offset=5,record=2,field=1。UTF8/BOM/多行字段的列是byte口径，与源码 Unicode 列刻意分离。

JSON 复用 §16：UTF-8字节键序、紧凑、无尾换行、Unicode不ASCII化；i64精确十进制，字符串控制符按原codec转义。不另造 serializer；分组首次顺序不决定 JSON 顺序。公平 Python 对照应使用 newline=""、UTF-8 BOM策略对齐、ASCII十进制/i64/中间溢出限制对齐及 `json.dumps(..., ensure_ascii=False, sort_keys=True, separators=(",", ":"))`；Python默认分隔空格不同，不可声称字节同输出。Python csv 默认宽松/重复标题覆盖不可作为非法输入oracle，须按本契约显式检查。报告启动/净时/RSS与失败，不从T28/T29数字推断CSV收益；防错Agent同题对照独立，R304 原协议门槛/旧测试和历史失败保留。

## 8. 结构自查与交付审阅清单

本次文档级闭合检查（不是产品测试通过声明）：

- [x] 新文法引用全部闭合：五产生式使用原 IDENT/expression，其余仅定义内 record_*；三spec的EBNF一致，每新增规则都有正反例。
- [x] 唯一新语句一一映射 RecordDecl，RHS Expr、字段/标签 Span、环境批发布及 nil/控制流结果已定义；两内置仍为原 Call，不添加隐含 AST。
- [x] 四标签、旧同名/新槽、单次求值、失败无半发布、局部/继承捕获旧cell与全局/REPL动态查名区别、while优化/模块export/import/图防御和check/fmt已覆盖；§2给出全局2/局部1判据。
- [x] 共享状态机覆盖四状态×输入类别、EOF、BOM、空白/NUL、LF/CRLF/裸CR、引号转义/内换行、标题重复空/列数、UTF8及错误优先；位置与限额逐字节定义。
- [x] CSV原值string、配置全量预检、where跳过金额、trim/十进制/i64边界/中间溢出、确定性JSON已定义。
- [x] 参数/类型/格式/IO/溢出/资源终止均有错误类及模板；native-only poll、同会话steps、§5.1对象索引内部可中断ABI、RAII/同宿主关闭验证与阻塞/TOCTOU/OOM边界已明确。G01/G02修订仍待独立复审，不据本自查放行。

开发/独立验收尚需执行，按 owner 分工，不由本架构交付代写源码/测试：

1. core：先 RED→GREEN parser/AST/error/声明分析，跨度与非法标签/重复名精确断言，所有AST消费者、模块顶层解构导出/冲突、check无IO、REPL续行/错误、fmt原布局回归。
2. runtime：先 RED→GREEN batch发布/单次RHS（含失败前旧效果、同层实际局部旧cell）、捕获/循环作用域、§2全局2/局部1及模块全局/REPL/继承捕获判据、四精确标签及字段span；配置缺/多/非字符串/模板/函数额外字段、空文件预检与遮蔽。
3. runtime：共享 reader 单测两入口一致，8KiB各类边界、BOM0/1/2份、空/仅标题/空行、重复空标题、引号多行/转义/裸CR、UTF8/格式多错优先、精确N与N+1、字段/位置counter安全注入。
4. runtime/test：csvRead显式循环汇总与csvGroupSum同合法输入同结果；跳过无效未匹配金额、带符号/Unicode trim/非法下划线/两端i64/转换越界/中间累计溢出、空组键/零和；错误message与LFZ调用span/source/attempt白名单。
5. runtime/tooling/verifier：真实同宿主成功/失败/取消后文件释放（Windows share_mode(0)重开负控与正控、Drop spy、故障注入），不可仅以删除文件/进程退出证明关闭；native不扣步、全局cancel优先deadline、长记录和输出构造轮询、attempt不吞终止。构造专测须覆盖8193个不同组/宽标题、超过8192字节Unicode长键、空对象、重复键first-match与插入序、内部阈值处取消/截止及部分对象释放；不能只在进入/离开构造器时设取消就声称验证了内部poll。
6. tooling：唯一lib注册/构建协调；未获源码齐备GO不自行并发整编。test追加黑盒，不删改旧用例；保原Rust/LFZ/CLI/应用回归及R304旧门槛。
7. team-lead：安排独立/core/runtime逐条审阅；任何发现的缺口先由架构追加ADR再修spec。perf/AI/docs/app/requirements按这份接口消费；本文件不宣称Agent收益、CSV速度、内存实测或发布完成。
