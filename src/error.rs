//! Rust 错误类型 `LzError`、子消息枚举、结果别名 `R<T>` 与 traceback 帧。
//!
//! 单一事实源（本模块**只读消费**，不得偏离）：
//! - `docs/spec/interface-contract.md` §8.1（类名 ↔ 变体映射）、§10.3（`TraceFrame`）、
//!   §10.4 / §22.1（`LzError` 变体与用户侧错误类映射）、§10.8（`R<T>` / `#[cold]`）。
//! - `docs/spec/semantics.md` §8.1（各错误类**触发条件**与**中文消息细分表**）、§8.2（Traceback 头规则）。
//!
//! 设计口径：
//! - **无 `E-xxx` 编号**：用户可见输出一律「类名 + 中文消息」。
//! - `class_name()` 返回**类名**（如 `"SyntaxError"`），**不**返回任何错误码。
//! - 子消息枚举承载各类错误的细分场景，`message()` 按基础规范及后续功能契约生成中文消息。
//! - `Display` 仅产出 `<类名>: <中文消息>`（供 CLI 组装）；**Traceback 由显示层拼装**，不在此打印。

use crate::span::Span;
use std::fmt;

/// 解释器统一结果类型，错误值经 `Box<LzError>` 间接存放（§10.8）。
/// 整个 `Result` 的大小取决于成功类型 `T`、对齐与枚举布局。
pub type R<T> = Result<T, Box<LzError>>;

// ===========================================================================
// 子消息枚举
// ===========================================================================

/// `SyntaxError` 的细分消息，涵盖基础语法、模块和 REPL 契约。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SyntaxMsg {
    RecordDuplicate { name: String },
    RecordType { name: String },
    ModuleDeclTopLevel,
    ImportOrder,
    ModulePath,
    ImportConflict { name: String },
    DuplicateExport { name: String },
    MissingExport { name: String },
    ModuleCycle { chain: String },
    ModuleLimit { kind: String, limit: usize },
    ModuleExecutionUnavailable,
    ReplModuleUnsupported,
    /// `非法字符 '{c}'`
    IllegalChar { c: char },
    /// `'#' 只能出现在文件首行的前导位；(字符串 / 注释 / 格式说明符内的 '#' 除外)`
    HashPosition,
    /// `字符串字面量在此处未闭合`
    UnterminatedString,
    /// `块注释在此处未闭合（缺少 '*/'）`
    UnterminatedBlockComment,
    /// `这里期待 {expected}，但得到 {got}`
    UnexpectedToken { expected: String, got: String },
    /// `表达式未结束：行尾不能终止表达式；请用括号跨行`
    IncompleteExpr,
    /// `调试分号 ';' 必须独占一行`（v2.0.0）
    DebugSemiNotAlone,
    /// 迁移消息（v2.0.0）：旧的全量快照式双分号写法；消息字面量在 `message()` 中
    /// **逐字保留**（负例证据；语义是改为 `; … ;` 配对调试范围）。
    LegacyDoubleSemi,
    /// `调试范围未闭合：缺少配对的 ';'`（v2.0.0）
    UnclosedDebugScope,
    /// `枚举声明只能出现在模块顶层`（v2.0.0）
    EnumTopLevelOnly,
    /// `枚举成员名重复：'{name}'`（v2.0.0）
    EnumDuplicateName { name: String },
    /// `枚举成员值重复：'{value}'`（v2.0.0）
    EnumDuplicateValue { value: String },
    /// `枚举成员值必须是字符串字面量`（v2.0.0）
    EnumValueNotString,
    /// `switch 的 default 必须位于最后且至多一个`（v2.0.0）
    SwitchDefaultNotLast,
    /// `switch 不会贯穿，不需要 break`（v2.0.0）
    SwitchBreakInArm,
    /// `case 值必须是常量`（v2.0.0）
    CaseValueNotConst,
    /// `命名实参必须写在位置实参之后`（v2.0.0）
    NamedAfterPositional,
    /// `命名实参名重复：'{name}'`（v2.0.0）
    DuplicateNamedArg { name: String },
    /// `参数名重复：'{name}'`（v2.0.0）
    DuplicateParamName { name: String },
    /// `'self' 不能作为命名实参名`（v2.0.0）
    SelfNamedArg,
    /// `占位符 '_' 不能作为命名实参的值`（v2.0.0）
    NamedValuePlaceholder,
    /// `语句之间必须有换行`
    TwoStatements,
    /// `赋值左侧必须是变量、字段或下标`
    InvalidAssignTarget,
    /// `占位符 '_' 只能出现在管道右侧的调用实参中`
    PlaceholderPosition,
    /// `管道右侧调用最多只能有一个 '_'`
    PipeMultiplePlaceholder,
    /// `'{kw}' 只能出现在循环体内`
    BreakContinueOutsideLoop { kw: String },
    /// `'return' 只能出现在函数体内`
    ReturnOutsideFunction,
    /// `文件不是合法的 UTF-8 编码（首个非法字节位于字节偏移 {off}）`
    NotUtf8 { off: usize },
    /// `字符串中不支持的转义 '\{c}'`
    UnknownEscape { c: char },
    /// `插值表达式不能跨行；请把表达式写在一行内`
    InterpolationNewline,
    /// `整数字面量超出 i64 范围`
    IntegerOutOfRange,
    /// `嵌套深度超限（超过 1000 层）`（**无字段**）—— 解析嵌套深度超过
    /// `PARSE_DEPTH_LIMIT = 1000`（`syntax.md` §3.8 / `semantics.md` §8.1，
    /// `interface-contract.md` §10.8 / §10.9，v1.1 补钉）；**不新增错误类**，
    /// 仍归 `SyntaxError`。
    NestingTooDeep,
    /// `表达式嵌套过深（超过 10000 层）`（**无字段**）—— **AST 节点深度**超过
    /// `AST_DEPTH_LIMIT = 10000`（`syntax.md` §3.9 / `semantics.md` §4.5.5 / §8.1，
    /// `interface-contract.md` §10.8 / §10.9 R-S3，v1.1 补钉）；收口左结合长链
    /// （`1+1+…`、`a[0][0]…`）产出的深左偏 AST。**不新增错误类**，仍归
    /// `SyntaxError`（与 `NestingTooDeep` 口径分离、互不换算）。
    ExprTooDeep,
}

impl SyntaxMsg {
    /// 产出该细分场景的中文消息（`semantics.md` §8.1）。
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            SyntaxMsg::RecordDuplicate { name } => format!("记录解构重复绑定：{name}"),
            SyntaxMsg::RecordType { name } => format!("记录解构不支持类型标签：{name}"),
            SyntaxMsg::ModuleDeclTopLevel => "模块声明只能出现在文件顶层".into(),
            SyntaxMsg::ImportOrder => "import 必须位于其它顶层语句之前".into(),
            SyntaxMsg::ModulePath => "模块路径必须是非空的相对 .lfz 字符串（不含插值或 NUL）".into(),
            SyntaxMsg::ImportConflict { name } => format!("模块导入名冲突：{name}"),
            SyntaxMsg::DuplicateExport { name } => format!("重复导出：{name}"),
            SyntaxMsg::MissingExport { name } => format!("导出名没有顶层声明：{name}"),
            SyntaxMsg::ModuleCycle { chain } => format!("模块循环依赖：{chain}"),
            SyntaxMsg::ModuleLimit { kind, limit } => format!("模块图超限：{kind}（上限 {limit}）"),
            SyntaxMsg::ModuleExecutionUnavailable => "模块执行尚未启用".into(),
            SyntaxMsg::ReplModuleUnsupported => "REPL 暂不支持 import/export".into(),
            SyntaxMsg::IllegalChar { c } => format!("非法字符 '{c}'"),
            SyntaxMsg::HashPosition => {
                "'#' 只能出现在文件首行的前导位；(字符串 / 注释 / 格式说明符内的 '#' 除外)".to_string()
            }
            SyntaxMsg::UnterminatedString => "字符串字面量在此处未闭合".to_string(),
            SyntaxMsg::UnterminatedBlockComment => {
                "块注释在此处未闭合（缺少 '*/'）".to_string()
            }
            SyntaxMsg::UnexpectedToken { expected, got } => {
                format!("这里期待 {expected}，但得到 {got}")
            }
            SyntaxMsg::IncompleteExpr => {
                "表达式未结束：行尾不能终止表达式；请用括号跨行".to_string()
            }
            SyntaxMsg::DebugSemiNotAlone => "调试分号 ';' 必须独占一行".to_string(),
            SyntaxMsg::LegacyDoubleSemi => {
                "';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合".to_string()
            }
            SyntaxMsg::UnclosedDebugScope => "调试范围未闭合：缺少配对的 ';'".to_string(),
            SyntaxMsg::EnumTopLevelOnly => "枚举声明只能出现在模块顶层".to_string(),
            SyntaxMsg::EnumDuplicateName { name } => format!("枚举成员名重复：'{name}'"),
            SyntaxMsg::EnumDuplicateValue { value } => format!("枚举成员值重复：'{value}'"),
            SyntaxMsg::EnumValueNotString => "枚举成员值必须是字符串字面量".to_string(),
            SyntaxMsg::SwitchDefaultNotLast => {
                "switch 的 default 必须位于最后且至多一个".to_string()
            }
            SyntaxMsg::SwitchBreakInArm => "switch 不会贯穿，不需要 break".to_string(),
            SyntaxMsg::CaseValueNotConst => "case 值必须是常量".to_string(),
            SyntaxMsg::NamedAfterPositional => "命名实参必须写在位置实参之后".to_string(),
            SyntaxMsg::DuplicateNamedArg { name } => format!("命名实参名重复：'{name}'"),
            SyntaxMsg::DuplicateParamName { name } => format!("参数名重复：'{name}'"),
            SyntaxMsg::SelfNamedArg => "'self' 不能作为命名实参名".to_string(),
            SyntaxMsg::NamedValuePlaceholder => {
                "占位符 '_' 不能作为命名实参的值".to_string()
            }
            SyntaxMsg::TwoStatements => "语句之间必须有换行".to_string(),
            SyntaxMsg::InvalidAssignTarget => "赋值左侧必须是变量、字段或下标".to_string(),
            SyntaxMsg::PlaceholderPosition => {
                "占位符 '_' 只能出现在管道右侧的调用实参中".to_string()
            }
            SyntaxMsg::PipeMultiplePlaceholder => {
                "管道右侧调用最多只能有一个 '_'".to_string()
            }
            SyntaxMsg::BreakContinueOutsideLoop { kw } => {
                format!("'{kw}' 只能出现在循环体内")
            }
            SyntaxMsg::ReturnOutsideFunction => "'return' 只能出现在函数体内".to_string(),
            SyntaxMsg::NotUtf8 { off } => {
                format!("文件不是合法的 UTF-8 编码（首个非法字节位于字节偏移 {off}）")
            }
            SyntaxMsg::UnknownEscape { c } => format!("字符串中不支持的转义 '\\{c}'"),
            SyntaxMsg::InterpolationNewline => {
                "插值表达式不能跨行；请把表达式写在一行内".to_string()
            }
            SyntaxMsg::IntegerOutOfRange => "整数字面量超出 i64 范围".to_string(),
            SyntaxMsg::NestingTooDeep => "嵌套深度超限（超过 1000 层）".to_string(),
            SyntaxMsg::ExprTooDeep => "表达式嵌套过深（超过 10000 层）".to_string(),
        }
    }
}

/// `TypeError` 的细分消息，见 `semantics.md` §8.1。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TypeMsg {
    RecordSource { actual: String },
    RecordField { name: String, expected: String, actual: String },
    CsvConfigType { name: String, actual: String },
    /// `运算符 '{op}' 不支持 {lt} 与 {rt}`
    BadOperands { op: String, lt: String, rt: String },
    /// `条件必须是 bool，得到 {t}`
    ConditionNotBool { t: String },
    /// `不可调用：{t} 不是函数`
    NotCallable { t: String },
    /// `管道右侧必须是函数，得到 {t}`
    PipeRhsNotFunction { t: String },
    /// `函数 {name} 期待 {n} 个参数，得到 {m}`
    ArgCount { name: String, n: usize, m: usize },
    /// `格式说明符 '{spec}' 不适用于 {t}`
    FormatSpecMismatch { spec: String, t: String },
    /// 重绑定 `let` 变量（v1 补钉，`semantics.md` §4.5.2 / §8.1）：
    /// `不能重新赋值 let 变量 '{name}'；let 只锁重绑定，不锁内容`。
    ImmutableRebind { name: String },
    /// `switch 的被匹配值必须是 int / string / bool / nil，得到 {t}`（v2.0.0）
    SwitchScrutineeNotScalar { t: String },
    /// `case 值必须是字面量或枚举成员（'{name}' 不是枚举）`（v2.0.0）
    CaseBaseNotEnum { name: String },
    /// `枚举 '{enum}' 的成员不可修改`（v2.0.0）
    EnumMemberImmutable { enum_name: String, member: String },
    /// `不能重新赋值枚举 '{name}'`（v2.0.0）
    EnumRebind { name: String },
    /// `不能重新赋值导入名 '{name}'`（v2.0.0）
    ImportRebind { name: String },
    /// `内置函数 {name} 不支持命名参数`（v2.0.0）
    BuiltinNoNamedArgs { name: String },
    /// `函数 {func} 没有名为 '{name}' 的参数`（v2.0.0）
    UnknownNamedArg { func: String, name: String },
    /// `参数 '{name}' 被重复指定`（v2.0.0）
    DuplicateParam { name: String },
    /// `管道注入的参数 '{name}' 已被显式指定`（v2.0.0）
    PipeArgConflict { name: String },
    /// `函数 {name} 期待 {n} 个参数，得到 {m}；缺少：{names}`（v2.0.0，`{names}` 以 `、` 分隔）
    NamedArgArity {
        name: String,
        n: usize,
        m: usize,
        missing: Vec<String>,
    },
}

impl TypeMsg {
    /// 产出该细分场景的中文消息（`semantics.md` §8.1）。
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            TypeMsg::RecordSource { actual } => format!("记录解构需要 struct 实例，得到 {actual}"),
            TypeMsg::RecordField { name, expected, actual } => format!("记录解构字段 '{name}' 期待 {expected}，得到 {actual}"),
            TypeMsg::CsvConfigType { name, actual } => format!("CSV 配置字段 '{name}' 必须是 string，得到 {actual}"),
            TypeMsg::BadOperands { op, lt, rt } => {
                format!("运算符 '{op}' 不支持 {lt} 与 {rt}")
            }
            TypeMsg::ConditionNotBool { t } => format!("条件必须是 bool，得到 {t}"),
            TypeMsg::NotCallable { t } => format!("不可调用：{t} 不是函数"),
            TypeMsg::PipeRhsNotFunction { t } => {
                format!("管道右侧必须是函数，得到 {t}")
            }
            TypeMsg::ArgCount { name, n, m } => {
                format!("函数 {name} 期待 {n} 个参数，得到 {m}")
            }
            TypeMsg::FormatSpecMismatch { spec, t } => {
                format!("格式说明符 '{spec}' 不适用于 {t}")
            }
            TypeMsg::ImmutableRebind { name } => {
                format!("不能重新赋值 let 变量 '{name}'；let 只锁重绑定，不锁内容")
            }
            TypeMsg::SwitchScrutineeNotScalar { t } => {
                format!("switch 的被匹配值必须是 int / string / bool / nil，得到 {t}")
            }
            TypeMsg::CaseBaseNotEnum { name } => {
                format!("case 值必须是字面量或枚举成员（'{name}' 不是枚举）")
            }
            TypeMsg::EnumMemberImmutable { enum_name, .. } => {
                format!("枚举 '{enum_name}' 的成员不可修改")
            }
            TypeMsg::EnumRebind { name } => format!("不能重新赋值枚举 '{name}'"),
            TypeMsg::ImportRebind { name } => format!("不能重新赋值导入名 '{name}'"),
            TypeMsg::BuiltinNoNamedArgs { name } => {
                format!("内置函数 {name} 不支持命名参数")
            }
            TypeMsg::UnknownNamedArg { func, name } => {
                format!("函数 {func} 没有名为 '{name}' 的参数")
            }
            TypeMsg::DuplicateParam { name } => format!("参数 '{name}' 被重复指定"),
            TypeMsg::PipeArgConflict { name } => {
                format!("管道注入的参数 '{name}' 已被显式指定")
            }
            TypeMsg::NamedArgArity { name, n, m, missing } => {
                format!(
                    "函数 {name} 期待 {n} 个参数，得到 {m}；缺少：{}",
                    missing.join("、")
                )
            }
        }
    }
}

/// `OverflowError` 的细分消息，区分整数溢出与容量溢出。
///
/// 保留枚举形态以对齐契约 §10.4 `Overflow { span, msg: OverflowMsg }`。
///
/// v1.1 补钉（`interface-contract.md` §10.8 / `DECISIONS.md` [2026-09-27 21:10] 裁定
/// `bug-20260927-04`）：新增 [`OverflowMsg::Capacity`]——容器 / 字符串构造**所需容量**超出
/// 运行时可分配上限（`range` 超大 `n` / `repeat` 结果过长），与「`i64` 数值溢出」区分。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OverflowMsg {
    CsvSum { offset: u64, line: u64, column: u64, record: u64, field: usize },
    /// `整数溢出：结果超出 i64 范围`（涵盖 `int` 运算溢出与 `int(float)` 的 `±Inf` / 截断超界）。
    IntegerOutOfRange,
    /// `容量溢出：所需容量超出可分配上限`（**无字段**；容器 / 字符串构造所需容量超出可分配上限，
    /// v1.1 补钉——`range` 超大 `n` / `repeat` 结果过长；**任何输入均不得使进程 panic**）。
    Capacity,
}

impl OverflowMsg {
    /// 产出中文消息（`semantics.md` §8.1）。
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            OverflowMsg::CsvSum { offset, line, column, record, field } => format!("CSV 求和超出 i64 范围（记录 {record}，行 {line}，字节列 {column}，字段 {field}，字节偏移 {offset}）"),
            OverflowMsg::IntegerOutOfRange => "整数溢出：结果超出 i64 范围".to_string(),
            OverflowMsg::Capacity => "容量溢出：所需容量超出可分配上限".to_string(),
        }
    }
}

/// `ValueError` 子消息 —— 既有值/JSON消息及 §23.2/§24.3/§25.3 的子进程、HTTP、逐行消息。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ValueMsg {
    CsvConfig { reason: String, name: String },
    CsvPathNul,
    CsvData { offset: u64, line: u64, column: u64, record: u64, field: usize, reason: String },
    /// `无法把 {src} 转换为 {dst}（'{text}'）`
    Convert {
        src: String,
        dst: String,
        text: String,
    },
    /// `格式说明符非法：'{spec}'`
    BadFormatSpec { spec: String },
    /// `空数组没有极值（{func}）` —— `min` / `max` / `minBy` / `maxBy` 空数组（`semantics.md` §8.1）。
    EmptyExtremum { func: String },
    /// `区间非法：{lo} >= {hi}` —— `randInt(lo, hi)` 且 `lo >= hi`（`semantics.md` §8.1）。
    BadRange { lo: i64, hi: i64 },
    NotSingleScalar { n: usize },
    BadCodepoint { n: i64 },
    EmptyFill,
    JsonParse { offset: usize, reason: String },
    JsonStringify { reason: String },
    /// `子进程能力未启用`（§23.2）。
    ProcessDisabled,
    /// `子进程 argv 不能为空`（§23.2）。
    ProcessArgvEmpty,
    /// `子进程参数不能包含 NUL`（§23.2）。
    ProcessArgNul,
    /// `子进程程序必须是绝对可执行文件路径`（§23.2）。
    ProcessExecutable,
    /// `子进程 timeoutMs 必须在 1..600000 范围内`（§23.2）。
    ProcessTimeoutRange,
    /// `子进程 maxOutputBytes 必须在 0..16777216 范围内`（§23.2）。
    ProcessOutputRange,
    /// `当前平台不支持受控子进程`（§23.2）。
    ProcessUnsupported,
    /// `子进程执行时间上限已到`（§23.2）。
    ProcessTimeout,
    /// `子进程输出超过字节上限`（§23.2）。
    ProcessOutputLimit,
    /// `子进程输出不是合法 UTF-8`（§23.2）。
    ProcessUtf8,
    /// `HTTP 能力未启用`（§24.3）。
    HttpDisabled,
    /// `HTTP method 不受支持`（§24.3）。
    HttpMethod,
    /// `HTTP URL 非法或超出长度上限`（§24.3）。
    HttpUrl,
    /// `HTTP headers 非法或超出上限`（§24.3）。
    HttpHeaders,
    /// `HTTP body 非法或超出上限`（§24.3）。
    HttpBody,
    /// `HTTP timeoutMs 必须在 1..600000 范围内`（§24.3）。
    HttpTimeoutRange,
    /// `HTTP maxResponseBytes 必须在 0..16777216 范围内`（§24.3）。
    HttpResponseRange,
    /// `当前平台不支持受控 HTTP`（§24.3）。
    HttpUnsupported,
    /// `HTTP 请求时间上限已到`（§24.3）。
    HttpTimeout,
    /// `HTTP 响应超过字节上限`（§24.3）。
    HttpResponseLimit,
    /// `HTTP 响应 body 不是合法 UTF-8`（§24.3）。
    HttpUtf8,
    /// `逐行读取 maxLineBytes 必须在 1..16777216 范围内`（§25.3）。
    LineLimitRange,
    /// `逐行读取路径不能包含 NUL`（§25.3）。
    LinePathNul,
    /// `第 {line} 行超过逐行字节上限 {limit}`（§25.3）。
    LineTooLong { line: i64, limit: usize },
    /// `第 {line} 行不是合法 UTF-8`（§25.3）。
    LineUtf8 { line: i64 },
    /// `逐行读取行号超出 i64 范围`（§25.3）。
    LineNumberOverflow,
    /// `switch 没有匹配的 case，且缺少 default（值：{v}）`（v2.0.0；`value` 已按 §3.7 渲染）
    SwitchNoMatch { value: String },
    /// `switch 的 case 值重复：{v}`（v2.0.0；`value` 已按 §3.7 渲染）
    DuplicateCaseValue { value: String },
}

impl ValueMsg {
    /// 产出该细分场景的中文消息（`semantics.md` §8.1）。
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            ValueMsg::CsvConfig { reason, name } => format!("CSV 配置{reason}字段：{name}"),
            ValueMsg::CsvPathNul => "CSV 路径不能包含 NUL".into(),
            ValueMsg::CsvData { offset, line, column, record, field, reason } =>
                format!("CSV 错误（记录 {record}，行 {line}，字节列 {column}，字段 {field}，字节偏移 {offset}）：{reason}"),
            ValueMsg::Convert { src, dst, text } => {
                format!("无法把 {src} 转换为 {dst}（'{text}'）")
            }
            ValueMsg::BadFormatSpec { spec } => format!("格式说明符非法：'{spec}'"),
            ValueMsg::EmptyExtremum { func } => format!("空数组没有极值（{func}）"),
            ValueMsg::BadRange { lo, hi } => format!("区间非法：{lo} >= {hi}"),
            ValueMsg::NotSingleScalar { n } => format!("ord 的参数必须是单个字符（Unicode 标量数 {n}）"),
            ValueMsg::BadCodepoint { n } => format!("chr 的参数不是合法的 Unicode 码点：{n}"),
            ValueMsg::EmptyFill => "填充串不能为空".to_string(),
            ValueMsg::JsonParse { offset, reason } => format!("JSON 解析失败（字节偏移 {offset}）：{reason}"),
            ValueMsg::JsonStringify { reason } => format!("JSON 编码失败：{reason}"),
            ValueMsg::ProcessDisabled => "子进程能力未启用".to_string(),
            ValueMsg::ProcessArgvEmpty => "子进程 argv 不能为空".to_string(),
            ValueMsg::ProcessArgNul => "子进程参数不能包含 NUL".to_string(),
            ValueMsg::ProcessExecutable => "子进程程序必须是绝对可执行文件路径".to_string(),
            ValueMsg::ProcessTimeoutRange => "子进程 timeoutMs 必须在 1..600000 范围内".to_string(),
            ValueMsg::ProcessOutputRange => "子进程 maxOutputBytes 必须在 0..16777216 范围内".to_string(),
            ValueMsg::ProcessUnsupported => "当前平台不支持受控子进程".to_string(),
            ValueMsg::ProcessTimeout => "子进程执行时间上限已到".to_string(),
            ValueMsg::ProcessOutputLimit => "子进程输出超过字节上限".to_string(),
            ValueMsg::ProcessUtf8 => "子进程输出不是合法 UTF-8".to_string(),
            ValueMsg::HttpDisabled => "HTTP 能力未启用".to_string(),
            ValueMsg::HttpMethod => "HTTP method 不受支持".to_string(),
            ValueMsg::HttpUrl => "HTTP URL 非法或超出长度上限".to_string(),
            ValueMsg::HttpHeaders => "HTTP headers 非法或超出上限".to_string(),
            ValueMsg::HttpBody => "HTTP body 非法或超出上限".to_string(),
            ValueMsg::HttpTimeoutRange => "HTTP timeoutMs 必须在 1..600000 范围内".to_string(),
            ValueMsg::HttpResponseRange => "HTTP maxResponseBytes 必须在 0..16777216 范围内".to_string(),
            ValueMsg::HttpUnsupported => "当前平台不支持受控 HTTP".to_string(),
            ValueMsg::HttpTimeout => "HTTP 请求时间上限已到".to_string(),
            ValueMsg::HttpResponseLimit => "HTTP 响应超过字节上限".to_string(),
            ValueMsg::HttpUtf8 => "HTTP 响应 body 不是合法 UTF-8".to_string(),
            ValueMsg::LineLimitRange => "逐行读取 maxLineBytes 必须在 1..16777216 范围内".to_string(),
            ValueMsg::LinePathNul => "逐行读取路径不能包含 NUL".to_string(),
            ValueMsg::LineTooLong { line, limit } => format!("第 {line} 行超过逐行字节上限 {limit}"),
            ValueMsg::LineUtf8 { line } => format!("第 {line} 行不是合法 UTF-8"),
            ValueMsg::LineNumberOverflow => "逐行读取行号超出 i64 范围".to_string(),
            ValueMsg::SwitchNoMatch { value } => {
                format!("switch 没有匹配的 case，且缺少 default（值：{value}）")
            }
            ValueMsg::DuplicateCaseValue { value } => {
                format!("switch 的 case 值重复：{value}")
            }
        }
    }
}

// ===========================================================================
// 主错误枚举
// ===========================================================================

/// 执行终止原因（`interface-contract.md` §22.1）；不属于可恢复业务错误。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionLimitReason {
    StepBudget,
    Cancelled,
    Deadline,
    ReplCapacity,
}

/// Rust 错误枚举，各变体通过 `class_name()` 映射为用户可见的具体错误类。
/// 用户侧基类名为 `LfzError`，具体错误类见下方映射。
///
/// 变体 ↔ 类名映射见 `interface-contract.md` §8.1 / `semantics.md` §8.1。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum LzError {
    /// 加载期：`.lfz` 文件缺少合法 `#42` 前导。`span` 恒为 `line 1, col 1`；消息固定。
    CosmosAnswer { span: Span },
    /// 加载/解析期：词法 / 语法错误。
    Syntax { msg: SyntaxMsg, span: Span },
    /// 运行期：引用未定义的名字。
    Name { name: String, span: Span },
    /// 运行期：类型不符。
    Type { msg: TypeMsg, span: Span },
    /// 运行期：数组下标越界。
    Index { idx: i64, len: usize, span: Span },
    /// 运行期：struct 不存在该字段。
    Field { name: String, span: Span },
    /// 运行期：enum 不存在该成员（v2.0.0；class 仍 `FieldError`）。
    FieldEnum { enum_name: String, name: String, span: Span },
    /// 运行期：除零 / 对零取模（`modulo == true` 表示 `%`）。
    DivZero { modulo: bool, span: Span },
    /// 运行期：整数溢出。
    Overflow { span: Span, msg: OverflowMsg },
    /// 运行期：显式转换 / 格式说明符错误。
    Value { msg: ValueMsg, span: Span },
    /// 运行期：IO 错误。`span` 可为 `None`（如无源码关联的读文件失败）。
    Io { msg: String, span: Option<Span> },
    /// 运行期：`assert` / `fail`（致命）。
    Assert { msg: String, span: Span },
    /// 运行期：求值帧 / 深结构处理超限（默认 10000 层）。
    Recursion { depth: u32, limit: u32, span: Span },
    /// 运行期：执行预算耗尽、宿主取消或协作截止时间已到（§22.1）。
    ExecutionLimit { reason: ExecutionLimitReason, span: Span },
}

impl LzError {
    /// 返回**类名**（`interface-contract.md` §8.1 第一列）—— 供 `--json` 的 `error` 字段与显示层使用。
    ///
    /// **不**返回任何 `E-xxx` 错误码（编号制已取消）。
    #[must_use]
    pub fn class_name(&self) -> &'static str {
        match self {
            LzError::CosmosAnswer { .. } => "CosmosAnswerError",
            LzError::Syntax { .. } => "SyntaxError",
            LzError::Name { .. } => "NameError",
            LzError::Type { .. } => "TypeError",
            LzError::Index { .. } => "IndexError",
            LzError::Field { .. } => "FieldError",
            LzError::FieldEnum { .. } => "FieldError",
            LzError::DivZero { .. } => "ZeroDivisionError",
            LzError::Overflow { .. } => "OverflowError",
            LzError::Value { .. } => "ValueError",
            LzError::Io { .. } => "IOError",
            LzError::Assert { .. } => "AssertionError",
            LzError::Recursion { .. } => "RecursionError",
            LzError::ExecutionLimit { .. } => "ExecutionLimitError",
        }
    }

    /// 返回**中文消息**（`semantics.md` §8.1）。
    ///
    /// `Assert` / `Io` 的 `msg` 字段承载**已组装完成的最终消息**（`assert` 与 `fail` 的包装差异
    /// 由构造点按 §4.5.10 决定），故此处原样返回。
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            LzError::CosmosAnswer { .. } => "你忘记了宇宙的答案".to_string(),
            LzError::Syntax { msg, .. } => msg.message(),
            LzError::Name { name, .. } => format!("未定义的名字 '{name}'"),
            LzError::Type { msg, .. } => msg.message(),
            LzError::Index { idx, len, .. } => format!("下标 {idx} 越界（长度 {len}）"),
            LzError::Field { name, .. } => format!("结构体没有字段 '{name}'"),
            LzError::FieldEnum { enum_name, name, .. } => {
                format!("枚举 '{enum_name}' 没有成员 '{name}'")
            }
            LzError::DivZero { modulo, .. } => {
                if *modulo {
                    "对零取模".to_string()
                } else {
                    "除以零".to_string()
                }
            }
            LzError::Overflow { msg, .. } => msg.message(),
            LzError::Value { msg, .. } => msg.message(),
            LzError::Io { msg, .. } => msg.clone(),
            LzError::Assert { msg, .. } => msg.clone(),
            LzError::Recursion { .. } => "递归深度超限（超过 10000 层）".to_string(),
            LzError::ExecutionLimit { reason, .. } => match reason {
                ExecutionLimitReason::StepBudget => "执行步数预算已耗尽".to_string(),
                ExecutionLimitReason::Cancelled => "执行已取消".to_string(),
                ExecutionLimitReason::Deadline => "执行时间上限已到".to_string(),
                ExecutionLimitReason::ReplCapacity => "REPL 会话容量已耗尽".to_string(),
            },
        }
    }

    /// 返回源码位置；仅 `Io` 可能为 `None`。
    #[must_use]
    pub fn span(&self) -> Option<Span> {
        match self {
            LzError::CosmosAnswer { span }
            | LzError::Syntax { span, .. }
            | LzError::Name { span, .. }
            | LzError::Type { span, .. }
            | LzError::Index { span, .. }
            | LzError::Field { span, .. }
            | LzError::FieldEnum { span, .. }
            | LzError::DivZero { span, .. }
            | LzError::Overflow { span, .. }
            | LzError::Value { span, .. }
            | LzError::Assert { span, .. }
            | LzError::Recursion { span, .. }
            | LzError::ExecutionLimit { span, .. } => Some(*span),
            LzError::Io { span, .. } => *span,
        }
    }
}

impl fmt::Display for LzError {
    /// `<类名>: <中文消息>`（供 CLI 组装；**Traceback 不在此打印**）。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.class_name(), self.message())
    }
}

// ===========================================================================
// traceback 帧
// ===========================================================================

/// traceback 帧（`interface-contract.md` §10.3）：`func_id` 是**函数表下标**，
/// **不存 `Rc<str>`**（避免每次调用分配）；仅在**报错时**按 `func_id` 反查名字
/// （`<module>` / `<fn 名字>` / 匿名 `<fn>`）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TraceFrame {
    /// 函数表下标。
    pub func_id: u32,
    /// 该帧当前正在求值的最小 AST 节点的 `Span`（§10.3 N1）。
    pub span: Span,
}

// `VmFrame`（执行 / VM 帧）**本阶段不实现**：P3 采用**树遍历求值器**，无字节码 chunk / ip；
// 其等价结构由 runtime-dev 的调用栈持有。契约 §10.3 允许树遍历器使用等价结构。
// （若 P6 决定上 VM，再由 core-dev / runtime-dev 走 ADR 补齐 `VmFrame`。）

// ===========================================================================
// 冷路径构造器（§10.8：`#[cold]` + `#[inline(never)]`，`Box::new` 只在出错时执行）
// ===========================================================================

/// 通用冷路径装箱：把已构造的 `LzError` 放进 `Box`（热路径只走 `Ok(v)`）。
#[cold]
#[inline(never)]
pub fn boxed(err: LzError) -> Box<LzError> {
    Box::new(err)
}

/// `CosmosAnswerError`（`span` 恒为 `Span::START`）。
#[cold]
#[inline(never)]
pub fn cosmos_answer() -> Box<LzError> {
    Box::new(LzError::CosmosAnswer { span: Span::START })
}

/// `SyntaxError`。
#[cold]
#[inline(never)]
pub fn syntax(msg: SyntaxMsg, span: Span) -> Box<LzError> {
    Box::new(LzError::Syntax { msg, span })
}

/// `NameError`。
#[cold]
#[inline(never)]
pub fn name(name: String, span: Span) -> Box<LzError> {
    Box::new(LzError::Name { name, span })
}

/// `TypeError`。
#[cold]
#[inline(never)]
pub fn type_error(msg: TypeMsg, span: Span) -> Box<LzError> {
    Box::new(LzError::Type { msg, span })
}

/// `IndexError`。
#[cold]
#[inline(never)]
pub fn index(idx: i64, len: usize, span: Span) -> Box<LzError> {
    Box::new(LzError::Index { idx, len, span })
}

/// `FieldError`。
#[cold]
#[inline(never)]
pub fn field(name: String, span: Span) -> Box<LzError> {
    Box::new(LzError::Field { name, span })
}

/// `FieldError`（enum 成员缺失，v2.0.0；class 仍 `FieldError`）。
#[cold]
#[inline(never)]
pub fn field_enum(enum_name: String, name: String, span: Span) -> Box<LzError> {
    Box::new(LzError::FieldEnum { enum_name, name, span })
}

/// `ZeroDivisionError`（`modulo == true` 表示 `%`）。
#[cold]
#[inline(never)]
pub fn div_zero(modulo: bool, span: Span) -> Box<LzError> {
    Box::new(LzError::DivZero { modulo, span })
}

/// `OverflowError`。
#[cold]
#[inline(never)]
pub fn overflow(span: Span, msg: OverflowMsg) -> Box<LzError> {
    Box::new(LzError::Overflow { span, msg })
}

/// `ValueError`。
#[cold]
#[inline(never)]
pub fn value(msg: ValueMsg, span: Span) -> Box<LzError> {
    Box::new(LzError::Value { msg, span })
}

/// `IOError`（`span` 可为 `None`）。
#[cold]
#[inline(never)]
pub fn io(msg: String, span: Option<Span>) -> Box<LzError> {
    Box::new(LzError::Io { msg, span })
}

/// `AssertionError`（`msg` 为**已组装完成的最终消息**，见 `message()` 注释）。
#[cold]
#[inline(never)]
pub fn assert_fail(msg: String, span: Span) -> Box<LzError> {
    Box::new(LzError::Assert { msg, span })
}

/// `RecursionError`。
#[cold]
#[inline(never)]
pub fn recursion(depth: u32, limit: u32, span: Span) -> Box<LzError> {
    Box::new(LzError::Recursion { depth, limit, span })
}

/// `ExecutionLimitError`（位置为发生终止的当前节点，§22.1）。
#[cold]
#[inline(never)]
pub fn execution_limit(reason: ExecutionLimitReason, span: Span) -> Box<LzError> {
    Box::new(LzError::ExecutionLimit { reason, span })
}

// ===========================================================================
// 测试
// ===========================================================================

#[cfg(test)]
mod tests {
    #[test]
    fn t30_record_and_csv_messages() {
        use super::*;
        let call = Span::new(3, 7);
        let rows = [
            (LzError::Syntax { msg: SyntaxMsg::RecordDuplicate { name: "x".into() }, span: Span::new(2, 14) }, "SyntaxError", "记录解构重复绑定：x", Span::new(2, 14)),
            (LzError::Syntax { msg: SyntaxMsg::RecordType { name: "array".into() }, span: Span::new(2, 9) }, "SyntaxError", "记录解构不支持类型标签：array", Span::new(2, 9)),
            (LzError::Type { msg: TypeMsg::RecordSource { actual: "struct definition".into() }, span: call }, "TypeError", "记录解构需要 struct 实例，得到 struct definition", call),
            (LzError::Type { msg: TypeMsg::RecordField { name: "x".into(), expected: "int".into(), actual: "string".into() }, span: Span::new(2, 6) }, "TypeError", "记录解构字段 'x' 期待 int，得到 string", Span::new(2, 6)),
            (LzError::Type { msg: TypeMsg::CsvConfigType { name: "sumField".into(), actual: "int".into() }, span: call }, "TypeError", "CSV 配置字段 'sumField' 必须是 string，得到 int", call),
            (LzError::Value { msg: ValueMsg::CsvConfig { reason: "缺少".into(), name: "whereField".into() }, span: call }, "ValueError", "CSV 配置缺少字段：whereField", call),
            (LzError::Value { msg: ValueMsg::CsvConfig { reason: "含多余".into(), name: "extra".into() }, span: call }, "ValueError", "CSV 配置含多余字段：extra", call),
            (LzError::Value { msg: ValueMsg::CsvPathNul, span: call }, "ValueError", "CSV 路径不能包含 NUL", call),
            (LzError::Value { msg: ValueMsg::CsvData { offset: 5, line: 2, column: 4, record: 2, field: 1, reason: "闭合引号后只能是逗号或记录结束".into() }, span: call }, "ValueError", "CSV 错误（记录 2，行 2，字节列 4，字段 1，字节偏移 5）：闭合引号后只能是逗号或记录结束", call),
            (LzError::Overflow { msg: OverflowMsg::CsvSum { offset: 5, line: 2, column: 4, record: 2, field: 1 }, span: call }, "OverflowError", "CSV 求和超出 i64 范围（记录 2，行 2，字节列 4，字段 1，字节偏移 5）", call),
        ];
        for (error, class, message, span) in rows {
            assert_eq!(error.class_name(), class);
            assert_eq!(error.message(), message);
            assert_eq!(error.span(), Some(span));
        }
    }
    use super::*;

    /// 13 个具体错误类的样本（旧12项顺序不改，§22.1 的第13类追加）。
    fn samples() -> Vec<LzError> {
        vec![
            LzError::CosmosAnswer { span: Span::START },
            LzError::Syntax {
                msg: SyntaxMsg::IllegalChar { c: '$' },
                span: Span::new(2, 11),
            },
            LzError::Name {
                name: "x".to_string(),
                span: Span::new(3, 1),
            },
            LzError::Type {
                msg: TypeMsg::ConditionNotBool {
                    t: "int".to_string(),
                },
                span: Span::new(4, 1),
            },
            LzError::Index {
                idx: 5,
                len: 3,
                span: Span::new(5, 1),
            },
            LzError::Field {
                name: "k".to_string(),
                span: Span::new(6, 1),
            },
            LzError::DivZero {
                modulo: false,
                span: Span::new(7, 1),
            },
            LzError::Overflow {
                span: Span::new(8, 1),
                msg: OverflowMsg::IntegerOutOfRange,
            },
            LzError::Value {
                msg: ValueMsg::BadFormatSpec {
                    spec: "q".to_string(),
                },
                span: Span::new(9, 1),
            },
            LzError::Io {
                msg: "输入结束（EOF）".to_string(),
                span: None,
            },
            LzError::Assert {
                msg: "断言失败：boom".to_string(),
                span: Span::new(10, 1),
            },
            LzError::Recursion {
                depth: 10001,
                limit: 10000,
                span: Span::new(11, 1),
            },
            LzError::ExecutionLimit {
                reason: ExecutionLimitReason::StepBudget,
                span: Span::new(12, 1),
            },
        ]
    }

    #[test]
    fn class_name_all_thirteen_match_spec_exactly() {
        let got: Vec<&str> = samples().iter().map(LzError::class_name).collect();
        assert_eq!(
            got,
            vec![
                "CosmosAnswerError",
                "SyntaxError",
                "NameError",
                "TypeError",
                "IndexError",
                "FieldError",
                "ZeroDivisionError",
                "OverflowError",
                "ValueError",
                "IOError",
                "AssertionError",
                "RecursionError",
                "ExecutionLimitError",
            ],
            "class_name() 必须与 interface-contract.md §8.1 逐字一致"
        );
    }

    #[test]
    fn exactly_thirteen_concrete_classes_and_base_never_thrown() {
        let names: Vec<&str> = samples().iter().map(LzError::class_name).collect();
        // 数量：§22.1 新增后恰好 13 个具体类。
        assert_eq!(names.len(), 13, "必须恰好 13 个具体错误类");
        // 13 个类名互不相同。
        let mut uniq = names.clone();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(uniq.len(), 13, "13 个类名必须互不相同");
        // 基类 LfzError 不直接抛出：无任何变体返回 "LfzError"。
        assert!(
            !names.contains(&"LfzError"),
            "基类 LfzError 不得被直接抛出"
        );
        // 明确禁止 E-xxx 编号：任何类名都不以 "E-" 开头。
        assert!(names.iter().all(|n| !n.starts_with("E-")));
    }

    #[test]
    fn messages_are_the_spec_chinese_text() {
        assert_eq!(
            LzError::CosmosAnswer { span: Span::START }.message(),
            "你忘记了宇宙的答案"
        );
        assert_eq!(
            LzError::Syntax {
                msg: SyntaxMsg::IllegalChar { c: '$' },
                span: Span::START,
            }
            .message(),
            "非法字符 '$'"
        );
        assert_eq!(
            LzError::Name {
                name: "x".to_string(),
                span: Span::START,
            }
            .message(),
            "未定义的名字 'x'"
        );
        assert_eq!(
            LzError::Type {
                msg: TypeMsg::ConditionNotBool {
                    t: "int".to_string(),
                },
                span: Span::START,
            }
            .message(),
            "条件必须是 bool，得到 int"
        );
        assert_eq!(
            LzError::Index {
                idx: 5,
                len: 3,
                span: Span::START,
            }
            .message(),
            "下标 5 越界（长度 3）"
        );
        assert_eq!(
            LzError::Field {
                name: "k".to_string(),
                span: Span::START,
            }
            .message(),
            "结构体没有字段 'k'"
        );
        assert_eq!(
            LzError::DivZero {
                modulo: false,
                span: Span::START,
            }
            .message(),
            "除以零"
        );
        assert_eq!(
            LzError::DivZero {
                modulo: true,
                span: Span::START,
            }
            .message(),
            "对零取模"
        );
        assert_eq!(
            LzError::Overflow {
                span: Span::START,
                msg: OverflowMsg::IntegerOutOfRange,
            }
            .message(),
            "整数溢出：结果超出 i64 范围"
        );
        assert_eq!(
            LzError::Value {
                msg: ValueMsg::Convert {
                    src: "string".to_string(),
                    dst: "int".to_string(),
                    text: "abc".to_string(),
                },
                span: Span::START,
            }
            .message(),
            "无法把 string 转换为 int（'abc'）"
        );
        assert_eq!(
            LzError::Value {
                msg: ValueMsg::BadFormatSpec {
                    spec: "q".to_string(),
                },
                span: Span::START,
            }
            .message(),
            "格式说明符非法：'q'"
        );
        assert_eq!(
            LzError::Io {
                msg: "输入结束（EOF）".to_string(),
                span: None,
            }
            .message(),
            "输入结束（EOF）"
        );
        // Assert 的 msg 承载已组装好的最终消息（assert 与 fail 两种形态）。
        assert_eq!(
            LzError::Assert {
                msg: "断言失败：boom".to_string(),
                span: Span::START,
            }
            .message(),
            "断言失败：boom"
        );
        assert_eq!(
            LzError::Assert {
                msg: "fail()".to_string(),
                span: Span::START,
            }
            .message(),
            "fail()"
        );
        assert_eq!(
            LzError::Recursion {
                depth: 10001,
                limit: 10000,
                span: Span::START,
            }
            .message(),
            "递归深度超限（超过 10000 层）"
        );
    }

    #[test]
    fn syntax_msg_covers_all_nineteen_rows() {
        assert_eq!(
            SyntaxMsg::IllegalChar { c: '$' }.message(),
            "非法字符 '$'"
        );
        assert_eq!(
            SyntaxMsg::HashPosition.message(),
            "'#' 只能出现在文件首行的前导位；(字符串 / 注释 / 格式说明符内的 '#' 除外)"
        );
        assert_eq!(
            SyntaxMsg::UnterminatedString.message(),
            "字符串字面量在此处未闭合"
        );
        assert_eq!(
            SyntaxMsg::UnterminatedBlockComment.message(),
            "块注释在此处未闭合（缺少 '*/'）"
        );
        assert_eq!(
            SyntaxMsg::UnexpectedToken {
                expected: "';'".to_string(),
                got: "')'".to_string(),
            }
            .message(),
            "这里期待 ';'，但得到 ')'"
        );
        assert_eq!(
            SyntaxMsg::IncompleteExpr.message(),
            "表达式未结束：行尾不能终止表达式；请用括号跨行"
        );
        assert_eq!(
            SyntaxMsg::DebugSemiNotAlone.message(),
            "调试分号 ';' 必须独占一行"
        );
        assert_eq!(SyntaxMsg::TwoStatements.message(), "语句之间必须有换行");
        assert_eq!(
            SyntaxMsg::InvalidAssignTarget.message(),
            "赋值左侧必须是变量、字段或下标"
        );
        assert_eq!(
            SyntaxMsg::PlaceholderPosition.message(),
            "占位符 '_' 只能出现在管道右侧的调用实参中"
        );
        assert_eq!(
            SyntaxMsg::PipeMultiplePlaceholder.message(),
            "管道右侧调用最多只能有一个 '_'"
        );
        assert_eq!(
            SyntaxMsg::BreakContinueOutsideLoop {
                kw: "break".to_string(),
            }
            .message(),
            "'break' 只能出现在循环体内"
        );
        assert_eq!(
            SyntaxMsg::BreakContinueOutsideLoop {
                kw: "continue".to_string(),
            }
            .message(),
            "'continue' 只能出现在循环体内"
        );
        assert_eq!(
            SyntaxMsg::ReturnOutsideFunction.message(),
            "'return' 只能出现在函数体内"
        );
        assert_eq!(
            SyntaxMsg::NotUtf8 { off: 42 }.message(),
            "文件不是合法的 UTF-8 编码（首个非法字节位于字节偏移 42）"
        );
        assert_eq!(
            SyntaxMsg::UnknownEscape { c: 'q' }.message(),
            r"字符串中不支持的转义 '\q'"
        );
        assert_eq!(
            SyntaxMsg::InterpolationNewline.message(),
            "插值表达式不能跨行；请把表达式写在一行内"
        );
        assert_eq!(
            SyntaxMsg::IntegerOutOfRange.message(),
            "整数字面量超出 i64 范围"
        );
        assert_eq!(
            SyntaxMsg::NestingTooDeep.message(),
            "嵌套深度超限（超过 1000 层）"
        );
        assert_eq!(
            SyntaxMsg::ExprTooDeep.message(),
            "表达式嵌套过深（超过 10000 层）"
        );
    }

    /// v1.1 补钉（`syntax.md` §3.8 / `interface-contract.md` §10.8）：`NestingTooDeep`
    /// 消息逐字符锁定，且**仍归 `SyntaxError` 类**（该变体的 `class_name()` 映射不改）。
    #[test]
    fn nesting_too_deep_message_is_the_spec_text() {
        assert_chars_eq(
            &SyntaxMsg::NestingTooDeep.message(),
            "嵌套深度超限（超过 1000 层）",
        );
        assert_eq!(
            syntax(SyntaxMsg::NestingTooDeep, Span::START).class_name(),
            "SyntaxError"
        );
        assert_eq!(
            LzError::Syntax {
                msg: SyntaxMsg::NestingTooDeep,
                span: Span::new(1, 1001),
            }
            .to_string(),
            "SyntaxError: 嵌套深度超限（超过 1000 层）"
        );
        // 该变体无字段：构造即用，无参数。
        assert_eq!(
            LzError::Syntax {
                msg: SyntaxMsg::NestingTooDeep,
                span: Span::START,
            }
            .message(),
            "嵌套深度超限（超过 1000 层）"
        );
    }

    /// v1.1 补钉（`syntax.md` §3.9 / `interface-contract.md` §10.8）：`ExprTooDeep`
    /// 消息逐字符锁定，且**仍归 `SyntaxError` 类**（该变体的 `class_name()` 映射不改）。
    #[test]
    fn expr_too_deep_message_is_the_spec_text() {
        assert_chars_eq(
            &SyntaxMsg::ExprTooDeep.message(),
            "表达式嵌套过深（超过 10000 层）",
        );
        assert_eq!(
            syntax(SyntaxMsg::ExprTooDeep, Span::START).class_name(),
            "SyntaxError"
        );
        assert_eq!(
            LzError::Syntax {
                msg: SyntaxMsg::ExprTooDeep,
                span: Span::new(1, 1),
            }
            .to_string(),
            "SyntaxError: 表达式嵌套过深（超过 10000 层）"
        );
        // 该变体无字段：构造即用，无参数。
        assert_eq!(
            LzError::Syntax {
                msg: SyntaxMsg::ExprTooDeep,
                span: Span::START,
            }
            .message(),
            "表达式嵌套过深（超过 10000 层）"
        );
    }

    #[test]
    fn type_msg_covers_all_seven_rows() {
        assert_eq!(
            TypeMsg::BadOperands {
                op: "+".to_string(),
                lt: "int".to_string(),
                rt: "string".to_string(),
            }
            .message(),
            "运算符 '+' 不支持 int 与 string"
        );
        assert_eq!(
            TypeMsg::ConditionNotBool {
                t: "int".to_string(),
            }
            .message(),
            "条件必须是 bool，得到 int"
        );
        assert_eq!(
            TypeMsg::NotCallable {
                t: "int".to_string(),
            }
            .message(),
            "不可调用：int 不是函数"
        );
        assert_eq!(
            TypeMsg::PipeRhsNotFunction {
                t: "int".to_string(),
            }
            .message(),
            "管道右侧必须是函数，得到 int"
        );
        assert_eq!(
            TypeMsg::ArgCount {
                name: "f".to_string(),
                n: 2,
                m: 3,
            }
            .message(),
            "函数 f 期待 2 个参数，得到 3"
        );
        assert_eq!(
            TypeMsg::FormatSpecMismatch {
                spec: "d".to_string(),
                t: "string".to_string(),
            }
            .message(),
            "格式说明符 'd' 不适用于 string"
        );
        assert_eq!(
            TypeMsg::ImmutableRebind {
                name: "a".to_string(),
            }
            .message(),
            "不能重新赋值 let 变量 'a'；let 只锁重绑定，不锁内容"
        );
        // P3.11 裁定 1：`ImmutableRebind` 消息由规范逐字符锁定，再逐字符断言一遍
        // （`semantics.md` §4.5.2 / §8.1，`DECISIONS.md` [2026-09-24 00:30]）。
        assert_chars_eq(
            &TypeMsg::ImmutableRebind {
                name: "a".to_string(),
            }
            .message(),
            "不能重新赋值 let 变量 'a'；let 只锁重绑定，不锁内容",
        );
        // 多字符 / 下划线名字须原样嵌入（不截断、不加引号）。
        assert_chars_eq(
            &TypeMsg::ImmutableRebind {
                name: "counter".to_string(),
            }
            .message(),
            "不能重新赋值 let 变量 'counter'；let 只锁重绑定，不锁内容",
        );
        assert_chars_eq(
            &TypeMsg::ImmutableRebind {
                name: "_tmp".to_string(),
            }
            .message(),
            "不能重新赋值 let 变量 '_tmp'；let 只锁重绑定，不锁内容",
        );
    }

    #[test]
    fn overflow_msg_is_single_message() {
        assert_eq!(
            OverflowMsg::IntegerOutOfRange.message(),
            "整数溢出：结果超出 i64 范围"
        );
    }

    /// v1.1 补钉：`OverflowMsg::Capacity` 的第二条消息模板，逐字符固定，且仍归 `OverflowError`。
    #[test]
    fn overflow_msg_capacity_is_the_second_template() {
        assert_chars_eq(
            &OverflowMsg::Capacity.message(),
            "容量溢出：所需容量超出可分配上限",
        );
        assert_eq!(
            overflow(Span::START, OverflowMsg::Capacity).class_name(),
            "OverflowError"
        );
        assert_eq!(
            LzError::Overflow {
                span: Span::START,
                msg: OverflowMsg::Capacity,
            }
            .to_string(),
            "OverflowError: 容量溢出：所需容量超出可分配上限"
        );
    }

    /// 逐字符断言两个字符串完全一致（失败时指出首个不符的字符下标）。
    fn assert_chars_eq(got: &str, expected: &str) {
        let actual: Vec<char> = got.chars().collect();
        let want: Vec<char> = expected.chars().collect();
        assert_eq!(
            actual.len(),
            want.len(),
            "字符数不符：得到 {actual:?}（{got:?}），期望 {want:?}（{expected:?}）"
        );
        for (i, (a, e)) in actual.iter().zip(want.iter()).enumerate() {
            assert_eq!(
                a, e,
                "第 {i} 个字符不符：得到 {a:?}，期望 {e:?}（整串 {got:?}）"
            );
        }
    }

    #[test]
    fn value_msg_covers_all_seven_rows() {
        assert_eq!(
            ValueMsg::Convert {
                src: "string".to_string(),
                dst: "int".to_string(),
                text: "abc".to_string(),
            }
            .message(),
            "无法把 string 转换为 int（'abc'）"
        );
        assert_eq!(
            ValueMsg::BadFormatSpec {
                spec: "q".to_string(),
            }
            .message(),
            "格式说明符非法：'q'"
        );
        assert_eq!(
            ValueMsg::EmptyExtremum {
                func: "min".to_string(),
            }
            .message(),
            "空数组没有极值（min）"
        );
        assert_eq!(
            ValueMsg::BadRange { lo: 3, hi: 3 }.message(),
            "区间非法：3 >= 3"
        );
    }

    /// §23.2：十项均为既有 ValueError，消息、位置和 helper 不丢失。
    #[test]
    fn process_value_messages_match_contract() {
        let cases = [
            (ValueMsg::ProcessDisabled, "子进程能力未启用"),
            (ValueMsg::ProcessArgvEmpty, "子进程 argv 不能为空"),
            (ValueMsg::ProcessArgNul, "子进程参数不能包含 NUL"),
            (ValueMsg::ProcessExecutable, "子进程程序必须是绝对可执行文件路径"),
            (ValueMsg::ProcessTimeoutRange, "子进程 timeoutMs 必须在 1..600000 范围内"),
            (ValueMsg::ProcessOutputRange, "子进程 maxOutputBytes 必须在 0..16777216 范围内"),
            (ValueMsg::ProcessUnsupported, "当前平台不支持受控子进程"),
            (ValueMsg::ProcessTimeout, "子进程执行时间上限已到"),
            (ValueMsg::ProcessOutputLimit, "子进程输出超过字节上限"),
            (ValueMsg::ProcessUtf8, "子进程输出不是合法 UTF-8"),
        ];
        assert_eq!(cases.len(), 10);
        for (msg, expected) in cases {
            assert_chars_eq(&msg.message(), expected);
            let span = Span::new(41, 23);
            let error = LzError::Value { msg: msg.clone(), span };
            assert_eq!(error.class_name(), "ValueError");
            assert_chars_eq(&error.message(), expected);
            assert_eq!(error.span(), Some(span));
            assert_eq!(error.to_string(), format!("ValueError: {expected}"));
            let boxed = value(msg, span);
            assert_eq!(*boxed, error);
            assert_eq!(boxed.class_name(), "ValueError");
            assert_eq!(boxed.span(), Some(span));
            assert_chars_eq(&boxed.message(), expected);
            assert_eq!(boxed.to_string(), format!("ValueError: {expected}"));
        }
    }

    /// §24.3：HTTP 细分保持 ValueError，精确消息及非默认位置不丢失。
    #[test]
    fn http_value_messages_match_contract() {
        let cases = [
            (ValueMsg::HttpDisabled, "HTTP 能力未启用"),
            (ValueMsg::HttpMethod, "HTTP method 不受支持"),
            (ValueMsg::HttpUrl, "HTTP URL 非法或超出长度上限"),
            (ValueMsg::HttpHeaders, "HTTP headers 非法或超出上限"),
            (ValueMsg::HttpBody, "HTTP body 非法或超出上限"),
            (ValueMsg::HttpTimeoutRange, "HTTP timeoutMs 必须在 1..600000 范围内"),
            (ValueMsg::HttpResponseRange, "HTTP maxResponseBytes 必须在 0..16777216 范围内"),
            (ValueMsg::HttpUnsupported, "当前平台不支持受控 HTTP"),
            (ValueMsg::HttpTimeout, "HTTP 请求时间上限已到"),
            (ValueMsg::HttpResponseLimit, "HTTP 响应超过字节上限"),
            (ValueMsg::HttpUtf8, "HTTP 响应 body 不是合法 UTF-8"),
        ];
        assert_eq!(cases.len(), 11);
        for (msg, expected) in cases {
            assert_chars_eq(&msg.message(), expected);
            let span = Span::new(43, 29);
            let error = LzError::Value { msg: msg.clone(), span };
            assert_eq!(error.class_name(), "ValueError");
            assert_chars_eq(&error.message(), expected);
            assert_eq!(error.span(), Some(span));
            assert_eq!(error.to_string(), format!("ValueError: {expected}"));
            let boxed = value(msg, span);
            assert_eq!(*boxed, error);
            assert_eq!(boxed.class_name(), "ValueError");
            assert_eq!(boxed.span(), Some(span));
            assert_chars_eq(&boxed.message(), expected);
            assert_eq!(boxed.to_string(), format!("ValueError: {expected}"));
        }
    }

    /// §25.3：固定消息与动态行号/字节上限均保持 ValueError。
    #[test]
    fn line_value_messages_match_contract() {
        let cases = [
            (ValueMsg::LineLimitRange, "逐行读取 maxLineBytes 必须在 1..16777216 范围内"),
            (ValueMsg::LinePathNul, "逐行读取路径不能包含 NUL"),
            (ValueMsg::LineNumberOverflow, "逐行读取行号超出 i64 范围"),
            (ValueMsg::LineTooLong { line: 1, limit: 1 }, "第 1 行超过逐行字节上限 1"),
            (ValueMsg::LineTooLong { line: 42, limit: 16777216 }, "第 42 行超过逐行字节上限 16777216"),
            (ValueMsg::LineTooLong { line: i64::MAX, limit: 4096 }, "第 9223372036854775807 行超过逐行字节上限 4096"),
            (ValueMsg::LineUtf8 { line: 1 }, "第 1 行不是合法 UTF-8"),
            (ValueMsg::LineUtf8 { line: i64::MAX }, "第 9223372036854775807 行不是合法 UTF-8"),
        ];
        assert_eq!(cases.len(), 8);
        for (msg, expected) in cases {
            assert_chars_eq(&msg.message(), expected);
            let span = Span::new(47, 31);
            let error = LzError::Value { msg: msg.clone(), span };
            assert_eq!(error.class_name(), "ValueError");
            assert_chars_eq(&error.message(), expected);
            assert_eq!(error.span(), Some(span));
            assert_eq!(error.to_string(), format!("ValueError: {expected}"));
            let boxed = value(msg, span);
            assert_eq!(*boxed, error);
            assert_eq!(boxed.class_name(), "ValueError");
            assert_eq!(boxed.span(), Some(span));
            assert_chars_eq(&boxed.message(), expected);
            assert_eq!(boxed.to_string(), format!("ValueError: {expected}"));
        }
    }

    #[test]
    fn v11_value_messages_match_contract() {
        let cases = [
            (ValueMsg::NotSingleScalar { n: 0 }, "ord 的参数必须是单个字符（Unicode 标量数 0）"),
            (ValueMsg::NotSingleScalar { n: 2 }, "ord 的参数必须是单个字符（Unicode 标量数 2）"),
            (ValueMsg::BadCodepoint { n: -1 }, "chr 的参数不是合法的 Unicode 码点：-1"),
            (ValueMsg::BadCodepoint { n: 55296 }, "chr 的参数不是合法的 Unicode 码点：55296"),
            (ValueMsg::EmptyFill, "填充串不能为空"),
        ];
        for (msg, text) in cases {
            assert_chars_eq(&msg.message(), text);
            assert_eq!(value(msg, Span::START).class_name(), "ValueError");
        }
    }
    /// P3.9a 裁定 1：`EmptyExtremum` 消息 `空数组没有极值（{func}）`，逐字符断言。
    #[test]
    fn empty_extremum_message_char_by_char() {
        assert_chars_eq(
            &ValueMsg::EmptyExtremum {
                func: "min".to_string(),
            }
            .message(),
            "空数组没有极值（min）",
        );
        // 其余三个函数名。
        assert_chars_eq(
            &ValueMsg::EmptyExtremum {
                func: "max".to_string(),
            }
            .message(),
            "空数组没有极值（max）",
        );
        assert_chars_eq(
            &ValueMsg::EmptyExtremum {
                func: "minBy".to_string(),
            }
            .message(),
            "空数组没有极值（minBy）",
        );
        assert_chars_eq(
            &ValueMsg::EmptyExtremum {
                func: "maxBy".to_string(),
            }
            .message(),
            "空数组没有极值（maxBy）",
        );
    }

    /// P3.9a 裁定 2：`BadRange` 消息 `区间非法：{lo} >= {hi}`，逐字符断言。
    #[test]
    fn bad_range_message_char_by_char() {
        assert_chars_eq(
            &ValueMsg::BadRange { lo: 3, hi: 3 }.message(),
            "区间非法：3 >= 3",
        );
        assert_chars_eq(
            &ValueMsg::BadRange { lo: 5, hi: 2 }.message(),
            "区间非法：5 >= 2",
        );
        // 负数与 i64 边界。
        assert_chars_eq(
            &ValueMsg::BadRange { lo: -1, hi: -4 }.message(),
            "区间非法：-1 >= -4",
        );
        assert_chars_eq(
            &ValueMsg::BadRange {
                lo: 0,
                hi: i64::MIN,
            }
            .message(),
            "区间非法：0 >= -9223372036854775808",
        );
    }

    /// 新变体仍归 `ValueError` 类（`class_name()` 映射**不改**）。
    #[test]
    fn new_value_variants_still_map_to_value_error() {
        assert_eq!(
            value(
                ValueMsg::EmptyExtremum {
                    func: "min".to_string(),
                },
                Span::START,
            )
            .class_name(),
            "ValueError"
        );
        assert_eq!(
            value(ValueMsg::BadRange { lo: 3, hi: 3 }, Span::START).class_name(),
            "ValueError"
        );
        assert_eq!(
            LzError::Value {
                msg: ValueMsg::EmptyExtremum {
                    func: "max".to_string(),
                },
                span: Span::START,
            }
            .message(),
            "空数组没有极值（max）"
        );
        assert_eq!(
            LzError::Value {
                msg: ValueMsg::BadRange { lo: 7, hi: 7 },
                span: Span::START,
            }
            .to_string(),
            "ValueError: 区间非法：7 >= 7"
        );
    }

    #[test]
    fn span_io_none_others_some() {
        for e in samples() {
            match &e {
                LzError::Io { span, .. } => assert!(span.is_none(), "Io 样本应为 None"),
                other => assert!(
                    other.span().is_some(),
                    "{} 的位置应为 Some",
                    other.class_name()
                ),
            }
        }
        // 具体位置值正确。
        assert_eq!(
            LzError::Name {
                name: "x".to_string(),
                span: Span::new(3, 5),
            }
            .span(),
            Some(Span::new(3, 5))
        );
        assert_eq!(LzError::CosmosAnswer { span: Span::START }.span(), Some(Span::START));
        // Io 带位置时返回 Some。
        let io = LzError::Io {
            msg: "无法读取：a.txt".to_string(),
            span: Some(Span::new(1, 1)),
        };
        assert_eq!(io.span(), Some(Span::new(1, 1)));
    }

    #[test]
    fn r_is_pointer_sized() {
        // 此处检查当前目标上 R<()> 的大小，成功类型为零大小的 ()。
        assert_eq!(
            std::mem::size_of::<R<()>>(),
            std::mem::size_of::<usize>()
        );
    }

    #[test]
    fn display_is_class_colon_message() {
        let e = LzError::Name {
            name: "x".to_string(),
            span: Span::new(1, 1),
        };
        assert_eq!(e.to_string(), "NameError: 未定义的名字 'x'");

        let c = LzError::CosmosAnswer { span: Span::START };
        assert_eq!(c.to_string(), "CosmosAnswerError: 你忘记了宇宙的答案");

        let z = LzError::DivZero {
            modulo: true,
            span: Span::START,
        };
        assert_eq!(z.to_string(), "ZeroDivisionError: 对零取模");
    }

    #[test]
    fn cold_constructors_build_correct_class() {
        assert_eq!(cosmos_answer().class_name(), "CosmosAnswerError");
        assert_eq!(syntax(SyntaxMsg::DebugSemiNotAlone, Span::START).class_name(), "SyntaxError");
        assert_eq!(name("x".to_string(), Span::START).class_name(), "NameError");
        assert_eq!(
            type_error(
                TypeMsg::NotCallable {
                    t: "int".to_string()
                },
                Span::START
            )
            .class_name(),
            "TypeError"
        );
        // P3.11 裁定 1：新变体 `ImmutableRebind` 仍归 `TypeError` 类（`class_name()` 映射**不改**）。
        assert_eq!(
            type_error(
                TypeMsg::ImmutableRebind {
                    name: "a".to_string()
                },
                Span::START
            )
            .class_name(),
            "TypeError"
        );
        assert_eq!(
            LzError::Type {
                msg: TypeMsg::ImmutableRebind {
                    name: "counter".to_string()
                },
                span: Span::START,
            }
            .to_string(),
            "TypeError: 不能重新赋值 let 变量 'counter'；let 只锁重绑定，不锁内容"
        );
        assert_eq!(index(9, 1, Span::START).class_name(), "IndexError");
        assert_eq!(field("k".to_string(), Span::START).class_name(), "FieldError");
        assert_eq!(div_zero(false, Span::START).class_name(), "ZeroDivisionError");
        assert_eq!(
            overflow(Span::START, OverflowMsg::IntegerOutOfRange).class_name(),
            "OverflowError"
        );
        assert_eq!(
            value(ValueMsg::BadFormatSpec { spec: "q".to_string() }, Span::START).class_name(),
            "ValueError"
        );
        assert_eq!(io("输入结束（EOF）".to_string(), None).class_name(), "IOError");
        assert_eq!(assert_fail("x".to_string(), Span::START).class_name(), "AssertionError");
        assert_eq!(recursion(10001, 10000, Span::START).class_name(), "RecursionError");
        // 通用装箱器。
        assert_eq!(
            boxed(LzError::CosmosAnswer { span: Span::START }).class_name(),
            "CosmosAnswerError"
        );
    }

    fn assert_execution_limit(reason: ExecutionLimitReason, text: &str) {
        let span = Span::new(37, 19);
        let error = LzError::ExecutionLimit { reason, span };
        assert_eq!(error.class_name(), "ExecutionLimitError");
        assert_chars_eq(&error.message(), text);
        assert_eq!(error.span(), Some(span));
        assert_eq!(error.to_string(), format!("ExecutionLimitError: {text}"));
        let boxed = execution_limit(reason, span);
        assert_eq!(*boxed, error);
        assert_eq!(boxed.class_name(), "ExecutionLimitError");
        assert_eq!(boxed.span(), Some(span));
        assert_chars_eq(&boxed.message(), text);
        assert_eq!(boxed.to_string(), format!("ExecutionLimitError: {text}"));
    }

    #[test]
    fn execution_limit_step_budget_matches_contract() {
        assert_execution_limit(ExecutionLimitReason::StepBudget, "执行步数预算已耗尽");
    }

    #[test]
    fn execution_limit_cancelled_matches_contract() {
        assert_execution_limit(ExecutionLimitReason::Cancelled, "执行已取消");
    }

    #[test]
    fn execution_limit_deadline_matches_contract() {
        assert_execution_limit(ExecutionLimitReason::Deadline, "执行时间上限已到");
    }

    #[test]
    fn repl_errors_match_contract() {
        assert_execution_limit(ExecutionLimitReason::ReplCapacity, "REPL 会话容量已耗尽");
        let error = syntax(SyntaxMsg::ReplModuleUnsupported, Span::new(7, 9));
        assert_eq!(error.class_name(), "SyntaxError");
        assert_chars_eq(&error.message(), "REPL 暂不支持 import/export");
        assert_eq!(error.span(), Some(Span::new(7, 9)));
        assert_eq!(error.to_string(), "SyntaxError: REPL 暂不支持 import/export");
    }

    #[test]
    fn execution_limit_reason_has_required_value_traits() {
        fn requires_traits<T: Clone + Copy + fmt::Debug + PartialEq + Eq>() {}
        requires_traits::<ExecutionLimitReason>();
        let reasons = [ExecutionLimitReason::StepBudget, ExecutionLimitReason::Cancelled,
                       ExecutionLimitReason::Deadline, ExecutionLimitReason::ReplCapacity];
        for (i, reason) in reasons.iter().enumerate() {
            for (j, other) in reasons.iter().enumerate() {
                assert_eq!(reason == other, i == j);
            }
        }
    }

    #[test]
    fn trace_frame_holds_func_id_and_span() {
        let f = TraceFrame {
            func_id: 7,
            span: Span::new(3, 5),
        };
        assert_eq!(f.func_id, 7);
        assert_eq!(f.span, Span::new(3, 5));
        // TraceFrame 不持有 Rc<str>：仅 u32 + Span（易 Copy）。
        let g = f;
        assert_eq!(g.func_id, f.func_id);
    }
}
