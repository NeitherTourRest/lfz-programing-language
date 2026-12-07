//! 内置函数表（`data-last`，已实现 **79 个**；非高阶 65 + 高阶 8 + Interp特殊6；含已授权文件 IO 三项）。
//!
//! 单一事实源（本模块**只读消费**，不得偏离）：
//! - `docs/spec/interface-contract.md` §10.7（内置表 + 「数值内置形参加宽」规范性补钉）、§8.1（错误类 ↔ 变体）、
//!   §10.8（`R<T>` / 冷路径构造）。§10.7 约定：被操作的数据（`array`/`struct`/`string`）**恒为最后一个参数**；
//!   **凡涉及容器更新的内置一律「返回新值、不改原容器」（A1）**；参数个数 / 类型不符 → `TypeError`。
//! - `docs/spec/semantics.md` §3.7（显示）、§4.2（`/` vs `div` vs `%`）、§4.5.6（排序全序：`-Inf < 有限 < +Inf < NaN`）、
//!   §4.5.7（`int→float` 唯一加宽 + `int(float)` 极窄边界）、§4.5.10（`assert`/`check`/`fail`）、§4.5.11（字符串不可变）、
//!   §8.1（错误消息）。
//!
//! # 调用约定（稳定 ABI，供 P3.7 求值器调用）
//!
//! ```text
//! pub type BuiltinFn = fn(&[Value], Span) -> R<Value>;                      // TABLE 中的普通内置
//! pub type Invoke<'a> = &'a mut dyn FnMut(&Value, &[Value], Span) -> R<Value>;
//! pub type HofFn = fn(&[Value], Span, Invoke<'_>) -> R<Value>;              // HOF_TABLE 中的高阶内置
//! pub fn lookup(name: &str) -> Option<Builtin>;   // 非高阶表；名字不在其中 → None
//! pub fn lookup_hof(name: &str) -> Option<Hof>;   // 高阶表；名字不在其中 → None
//! pub fn is_builtin(name: &str) -> bool;          // 两表及求值器专用内置的名字集合
//! pub fn call(name: &str, args: &[Value], span: Span) -> R<Value>;                        // 普通内置及专用内置的上下文拒绝路径
//! pub fn call_with(name, args, span, invoke) -> R<Value>;                                 // 高阶经 Invoke，余者回落 call
//! pub const BUILTIN_NAMES: &[&str];               // 公开内置名字全集，按字母序排列
//! ```
//!
//! - **高阶内置的「调用能力」注入（P3.9b 关键 ABI）**：`map` / `filter` / `reduce` / `sortBy` /
//!   `minBy` / `maxBy` / `each` 必须能调用**用户函数 / 闭包**。求值器的用户函数调用需要
//!   `&mut self`（维护递归深度与 traceback 帧栈），故调用能力以
//!   **[`Invoke`]（`&mut dyn FnMut(&Value, &[Value], Span) -> R<Value>`）** 作为窄接口注入：
//!   求值器在派发内置时提供该闭包（`evaluator::eval_call` → [`call_with`]）。HOF 只依赖此接口，
//!   因而**可脱离完整求值器**做单测（传 stub 回调）。设计裁决见 `DECISIONS.md` P3.9b ADR。
//!
//! - **位置（位置红线）**：`Span` 为**调用点**位置，由求值器在脱糖后的 `Call` 节点处传入；每个内置的
//!   所有 `LfzError` 均携带该 `Span`（`print`/`eprint`/`input` 的 `IOError` 亦然）。
//!   （契约任务书「建议」`fn(&[Value]) -> R<Value>`；本实现**扩展为携带 `Span`**，否则无法满足
//!   「运行时错误必须带位置」红线——见收工汇报「决策」。）
//! - **参数个数**：`Builtin::call` 集中校验 `[min_args, max_args]`，不符 → `TypeError::ArgCount`
//!   （省略型如 `input(prompt?)` / `assert(cond, msg?)` 的 `n` 取越界侧边界）。
//! - **参数类型**：不符 → `TypeError::BadOperands`（§8.1 唯一的通用「类型不符」消息模板；
//!   以 `op = 内置名`、`lt = 实参类型`、`rt = 期望类型` 填槽）。
//!
//! # 范围
//!
//! 普通内置由 [`TABLE`] 注册，高阶内置由 [`HOF_TABLE`] 注册，求值器专用内置由调用上下文处理。
//! 高阶调用的行为与边界见各 `h_*` 实现。
//!
//! `map` `filter` `findIndex` `reduce` `sortBy` `minBy` `maxBy` `each`
//!
//! （`sort` 本身**非**高阶，在 [`TABLE`] 中。高阶的语义 / 边界见各 `h_*` 实现与 §10.7。）

use crate::error::{
    assert_fail, div_zero, field as field_error, index as index_error, io as io_error, name as name_error,
    overflow, type_error, value as value_error, LzError, R, TypeMsg, ValueMsg, OverflowMsg,
};
use crate::span::Span;
use crate::value::{OrderKind, StructObj, Value, TWO_POW_63};
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::io::{BufRead, Write};
use std::rc::Rc;

// ===========================================================================
// 稳定 ABI / 函数表
// ===========================================================================

/// 内置函数统一 ABI：`fn(实参, 调用点 Span) -> R<Value>`。
pub type BuiltinFn = fn(&[Value], Span) -> R<Value>;

/// 一个内置函数的注册条目。
#[derive(Clone, Copy)]
pub struct Builtin {
    /// `§10.7` 中的内置名（`data-last`）。
    pub name: &'static str,
    /// 最少实参数。
    pub min_args: usize,
    /// 最多实参数。
    pub max_args: usize,
    /// 实现；`func` 私有，外部只能经 [`Builtin::call`] 调用（统一做参数个数校验）。
    func: BuiltinFn,
}

impl Builtin {
    /// 校验参数个数后调用本内置。
    ///
    /// 个数不符 → `TypeError::ArgCount`：
    /// - `m < min_args` → `n = min_args`（「期待 `min` 个，得到 `m`」）；
    /// - `m > max_args` → `n = max_args`（可选参数 / 变参越界时给出上界）。
    #[must_use]
    pub fn call(self, args: &[Value], span: Span) -> R<Value> {
        let m = args.len();
        if m < self.min_args || m > self.max_args {
            let n = if m < self.min_args {
                self.min_args
            } else {
                self.max_args
            };
            return Err(type_error(
                TypeMsg::ArgCount {
                    name: self.name.to_string(),
                    n,
                    m,
                },
                span,
            ));
        }
        (self.func)(args, span)
    }
}

/// 按字母序列出 79 个内置名，包括 [`TABLE`] 的 65 个普通内置、[`HOF_TABLE`] 的 8 个高阶内置及 6 个求值器专用内置。
pub const BUILTIN_NAMES: &[&str] = &[
    "abs", "appendFile", "argv", "assert", "attempt", "ceil", "check", "chr", "contains", "cos", "csvGroupSum", "csvRead", "del", "div", "drop", "each",
    "endsWith", "entries", "eprint", "exec", "exp", "fail", "filter", "findIndex", "float", "floor", "forEachLine", "has", "httpRequest", "indexOf",
    "input", "insert", "int", "join", "jsonParse", "jsonStringify", "keys", "len", "log", "lower", "map", "max", "maxBy",
    "min", "minBy", "ord", "padEnd", "padStart", "pop", "pow", "print", "push", "rand", "randInt",
    "range", "readFile", "reduce", "removeAt", "repeat", "replace", "round", "seed", "sin", "slice", "sort", "sortBy",
    "split", "sqrt", "startsWith", "str", "substring", "sum", "swap", "take", "trim", "type", "upper", "values", "writeFile",
];

/// 变参内置的「无上界」哨兵。
const VARIADIC: usize = usize::MAX;

/// 普通内置函数表，按字母序注册；公开全集还包括高阶表和求值器专用内置。
static TABLE: [Builtin; 65] = [
    Builtin { name: "abs", min_args: 1, max_args: 1, func: b_abs },
    Builtin { name: "appendFile", min_args: 2, max_args: 2, func: b_append_file },
    Builtin { name: "argv", min_args: 0, max_args: 0, func: b_argv },
    Builtin { name: "assert", min_args: 1, max_args: 2, func: b_assert },
    Builtin { name: "ceil", min_args: 1, max_args: 1, func: b_ceil },
    Builtin { name: "check", min_args: 1, max_args: 2, func: b_check },
    Builtin { name: "chr", min_args: 1, max_args: 1, func: b_chr },
    Builtin { name: "contains", min_args: 2, max_args: 2, func: b_contains },
    Builtin { name: "cos", min_args: 1, max_args: 1, func: b_cos },
    Builtin { name: "del", min_args: 2, max_args: 2, func: b_del },
    Builtin { name: "div", min_args: 2, max_args: 2, func: b_div },
    Builtin { name: "drop", min_args: 2, max_args: 2, func: b_drop },
    Builtin { name: "endsWith", min_args: 2, max_args: 2, func: b_ends_with },
    Builtin { name: "entries", min_args: 1, max_args: 1, func: b_entries },
    Builtin { name: "eprint", min_args: 0, max_args: VARIADIC, func: b_eprint },
    Builtin { name: "exp", min_args: 1, max_args: 1, func: b_exp },
    Builtin { name: "fail", min_args: 0, max_args: 1, func: b_fail },
    Builtin { name: "float", min_args: 1, max_args: 1, func: b_float },
    Builtin { name: "floor", min_args: 1, max_args: 1, func: b_floor },
    Builtin { name: "has", min_args: 2, max_args: 2, func: b_has },
    Builtin { name: "indexOf", min_args: 2, max_args: 2, func: b_index_of },
    Builtin { name: "input", min_args: 0, max_args: 1, func: b_input },
    Builtin { name: "insert", min_args: 3, max_args: 3, func: b_insert },
    Builtin { name: "int", min_args: 1, max_args: 1, func: b_int },
    Builtin { name: "join", min_args: 2, max_args: 2, func: b_join },
    Builtin { name: "jsonParse", min_args: 1, max_args: 1, func: b_json_parse },
    Builtin { name: "jsonStringify", min_args: 1, max_args: 1, func: b_json_stringify },
    Builtin { name: "keys", min_args: 1, max_args: 1, func: b_keys },
    Builtin { name: "len", min_args: 1, max_args: 1, func: b_len },
    Builtin { name: "log", min_args: 1, max_args: 1, func: b_log },
    Builtin { name: "lower", min_args: 1, max_args: 1, func: b_lower },
    Builtin { name: "max", min_args: 1, max_args: 1, func: b_max },
    Builtin { name: "min", min_args: 1, max_args: 1, func: b_min },
    Builtin { name: "ord", min_args: 1, max_args: 1, func: b_ord },
    Builtin { name: "padEnd", min_args: 3, max_args: 3, func: b_pad_end },
    Builtin { name: "padStart", min_args: 3, max_args: 3, func: b_pad_start },
    Builtin { name: "pop", min_args: 1, max_args: 1, func: b_pop },
    Builtin { name: "pow", min_args: 2, max_args: 2, func: b_pow },
    Builtin { name: "print", min_args: 0, max_args: VARIADIC, func: b_print },
    Builtin { name: "push", min_args: 2, max_args: 2, func: b_push },
    Builtin { name: "rand", min_args: 0, max_args: 0, func: b_rand },
    Builtin { name: "randInt", min_args: 2, max_args: 2, func: b_rand_int },
    Builtin { name: "range", min_args: 1, max_args: 2, func: b_range },
    Builtin { name: "readFile", min_args: 1, max_args: 1, func: b_read_file },
    Builtin { name: "removeAt", min_args: 2, max_args: 2, func: b_remove_at },
    Builtin { name: "repeat", min_args: 2, max_args: 2, func: b_repeat },
    Builtin { name: "replace", min_args: 3, max_args: 3, func: b_replace },
    Builtin { name: "round", min_args: 1, max_args: 1, func: b_round },
    Builtin { name: "seed", min_args: 1, max_args: 1, func: b_seed },
    Builtin { name: "sin", min_args: 1, max_args: 1, func: b_sin },
    Builtin { name: "slice", min_args: 3, max_args: 3, func: b_slice },
    Builtin { name: "sort", min_args: 1, max_args: 1, func: b_sort },
    Builtin { name: "split", min_args: 2, max_args: 2, func: b_split },
    Builtin { name: "sqrt", min_args: 1, max_args: 1, func: b_sqrt },
    Builtin { name: "startsWith", min_args: 2, max_args: 2, func: b_starts_with },
    Builtin { name: "str", min_args: 1, max_args: 1, func: b_str },
    Builtin { name: "substring", min_args: 3, max_args: 3, func: b_substring },
    Builtin { name: "sum", min_args: 1, max_args: 1, func: b_sum },
    Builtin { name: "swap", min_args: 3, max_args: 3, func: b_swap },
    Builtin { name: "take", min_args: 2, max_args: 2, func: b_take },
    Builtin { name: "trim", min_args: 1, max_args: 1, func: b_trim },
    Builtin { name: "type", min_args: 1, max_args: 1, func: b_type },
    Builtin { name: "upper", min_args: 1, max_args: 1, func: b_upper },
    Builtin { name: "values", min_args: 1, max_args: 1, func: b_values },
    Builtin { name: "writeFile", min_args: 2, max_args: 2, func: b_write_file },
];

// ---------------------------------------------------------------------------
// 高阶内置（P3.9b）：调用能力注入 + 独立表
// ---------------------------------------------------------------------------

/// **调用能力**（高阶内置的注入接口）：调用一个函数值 `callee`（实参 `args`，位置 `span`）并返回其值。
///
/// 由**求值器**提供（`evaluator::eval_call`）——它知道如何建调用帧 / 绑定参数 / 执行函数体 / 维护
/// 递归深度与 traceback。因该过程需要 `&mut`（非纯 `Fn`），故类型为 `&mut dyn FnMut(...)`。
///
/// 单测可传入 **stub 回调**（如 `|_, a, _| Ok(a[0].clone())`），从而**无需完整求值器**即可覆盖 HOF。
pub type Invoke<'a> = &'a mut dyn FnMut(&Value, &[Value], Span) -> R<Value>;

/// 高阶内置统一 ABI：`fn(实参, 调用点 Span, 调用能力) -> R<Value>`。
pub type HofFn = fn(&[Value], Span, Invoke<'_>) -> R<Value>;

/// 一个**高阶**内置的注册条目（与 [`Builtin`] 同构，多一项 [`Invoke`]）。
#[derive(Clone, Copy)]
pub struct Hof {
    /// §10.7 中的内置名（`data-last`）。
    pub name: &'static str,
    /// 最少实参数。
    pub min_args: usize,
    /// 最多实参数。
    pub max_args: usize,
    /// 实现；私有，外部只能经 [`Hof::call`] 调用（统一做参数个数校验）。
    func: HofFn,
}

impl Hof {
    /// 校验参数个数后调用本高阶内置。规则与 [`Builtin::call`] 一致（`TypeError::ArgCount`）。
    #[must_use]
    pub fn call(self, args: &[Value], span: Span, invoke: Invoke<'_>) -> R<Value> {
        let m = args.len();
        if m < self.min_args || m > self.max_args {
            let n = if m < self.min_args {
                self.min_args
            } else {
                self.max_args
            };
            return Err(type_error(
                TypeMsg::ArgCount {
                    name: self.name.to_string(),
                    n,
                    m,
                },
                span,
            ));
        }
        (self.func)(args, span, invoke)
    }
}

/// 高阶内置名（字母序；与 [`HOF_TABLE`] 逐项对应）。
pub const HOF_NAMES: &[&str] =
    &["each", "filter", "findIndex", "map", "maxBy", "minBy", "reduce", "sortBy"];

/// 高阶内置函数表（字母序；签名 / 语义见 §10.7）。
static HOF_TABLE: [Hof; 8] = [
    Hof { name: "each", min_args: 2, max_args: 2, func: h_each },
    Hof { name: "filter", min_args: 2, max_args: 2, func: h_filter },
    Hof { name: "findIndex", min_args: 2, max_args: 2, func: h_find_index },
    Hof { name: "map", min_args: 2, max_args: 2, func: h_map },
    Hof { name: "maxBy", min_args: 2, max_args: 2, func: h_max_by },
    Hof { name: "minBy", min_args: 2, max_args: 2, func: h_min_by },
    Hof { name: "reduce", min_args: 3, max_args: 3, func: h_reduce },
    Hof { name: "sortBy", min_args: 2, max_args: 2, func: h_sort_by },
];

/// 线性查找普通内置表，名字不在表中时返回 `None`。
/// （高阶内置见 [`lookup_hof`]）。
#[must_use]
pub fn lookup(name: &str) -> Option<Builtin> {
    TABLE.iter().copied().find(|b| b.name == name)
}

/// 线性查找高阶内置表。
#[must_use]
pub fn lookup_hof(name: &str) -> Option<Hof> {
    HOF_TABLE.iter().copied().find(|h| h.name == name)
}

/// 判断名字是否属于普通表、高阶表或求值器专用内置。
#[must_use]
pub fn is_builtin(name: &str) -> bool {
    matches!(name,"forEachLine"|"httpRequest"|"exec"|"attempt"|"csvRead"|"csvGroupSum") || lookup(name).is_some() || lookup_hof(name).is_some()
}

/// 调用普通内置并校验参数数目，或对需要求值器上下文的专用名字返回相应拒绝错误。
///
/// 高阶内置由调用方通过 Invoke 注入回调能力，使用
/// [`call_with`]。
pub fn call(name: &str, args: &[Value], span: Span) -> R<Value> {
    if matches!(name,"forEachLine"|"csvRead"|"csvGroupSum") {return Err(type_error(TypeMsg::BadOperands{op:name.into(),lt:"function".into(),rt:"evaluator context".into()},span));}
    if name=="httpRequest" {return Err(crate::error::value(crate::error::ValueMsg::HttpDisabled,span));}
    if name=="exec" {return Err(crate::error::value(crate::error::ValueMsg::ProcessDisabled,span));}
    match lookup(name) {
        Some(b) => b.call(args, span),
        None => Err(name_error(name.to_string(), span)),
    }
}

/// 高阶内置分派入口，由求值器提供用户函数调用能力。
///
/// - 名字属高阶表 → 交 [`Hof::call`]（含参数个数校验），并把 `invoke` 传给 HOF 调用回调；
/// - 其余名字回落 [`call`]，沿普通表调用、专用上下文拒绝或 `NameError` 路径处理。
///
/// `invoke` 为求值器提供的**调用能力**（见 [`Invoke`]）：调用一个函数值 `f`、实参 `args`、位置 `span`。
// 高阶内置通过 Invoke 调用户函数，普通内置仍走统一参数数目校验。
pub fn call_with(name: &str, args: &[Value], span: Span, invoke: Invoke<'_>) -> R<Value> {
    match lookup_hof(name) {
        Some(h) => h.call(args, span, invoke),
        None => call(name, args, span),
    }
}

// ===========================================================================
// 参数取值 / 错误构造辅助
// ===========================================================================

/// 取第 `i` 个实参（`&Value`）。缺参 → `TypeError::ArgCount`（防御性；正常路径已被 `Builtin::call` 拦截）。
fn at<'a>(name: &str, args: &'a [Value], i: usize, span: Span) -> R<&'a Value> {
    args.get(i).ok_or_else(|| {
        type_error(
            TypeMsg::ArgCount {
                name: name.to_string(),
                n: i + 1,
                m: args.len(),
            },
            span,
        )
    })
}

/// 类型不符的 `TypeError`（`op` = 内置名，`lt` = 实参类型，`rt` = 期望类型）。
fn bad_operands(name: &str, got: &Value, expected: &str, span: Span) -> Box<LzError> {
    type_error(
        TypeMsg::BadOperands {
            op: name.to_string(),
            lt: got.type_name().to_string(),
            rt: expected.to_string(),
        },
        span,
    )
}

/// 第 `i` 个实参须为 `int`。
fn need_int(name: &str, args: &[Value], i: usize, span: Span) -> R<i64> {
    let v = at(name, args, i, span)?;
    v.as_int().ok_or_else(|| bad_operands(name, v, "int", span))
}

/// 第 `i` 个实参须为 `int` / `float`，经 [`Value::as_f64`]（§4.5.7 唯一加宽入口）取 `f64`。
fn need_number(name: &str, args: &[Value], i: usize, span: Span) -> R<f64> {
    let v = at(name, args, i, span)?;
    v.as_f64()
        .ok_or_else(|| bad_operands(name, v, "number（int / float）", span))
}

/// 第 `i` 个实参须为 `array`，返回其共享容器（引用语义）。
fn need_array(name: &str, args: &[Value], i: usize, span: Span) -> R<Rc<RefCell<Vec<Value>>>> {
    let v = at(name, args, i, span)?;
    match v {
        Value::Array(a) => Ok(Rc::clone(a)),
        _ => Err(bad_operands(name, v, "array", span)),
    }
}

/// 第 `i` 个实参须为 `struct` 实例，返回其共享容器。
fn need_struct(name: &str, args: &[Value], i: usize, span: Span) -> R<Rc<RefCell<StructObj>>> {
    let v = at(name, args, i, span)?;
    match v {
        Value::Struct(s) => Ok(Rc::clone(s)),
        _ => Err(bad_operands(name, v, "struct", span)),
    }
}

/// 第 `i` 个实参须为 `string`。
fn need_str<'a>(name: &str, args: &'a [Value], i: usize, span: Span) -> R<&'a str> {
    let v = at(name, args, i, span)?;
    v.as_str().ok_or_else(|| bad_operands(name, v, "string", span))
}

/// 第 `i` 个实参须为 `bool`（`assert` / `check` 的条件）。
///
/// 非 `bool` → `TypeError::ConditionNotBool`（§8.1「条件必须是 bool，得到 {t}」——条件类实参的
/// 专用消息，比通用 `BadOperands` 更贴合规范）。
fn need_bool(name: &str, args: &[Value], i: usize, span: Span) -> R<bool> {
    let v = at(name, args, i, span)?;
    v.as_bool().ok_or_else(|| {
        type_error(
            TypeMsg::ConditionNotBool {
                t: v.type_name().to_string(),
            },
            span,
        )
    })
}

/// 第 `i` 个实参须为**函数值**（高阶内置的回调 `f` / `pred` / `keyFn`）。
///
/// 非函数 → `TypeError::NotCallable`（§8.1「不可调用：{t} 不是函数」）——与求值器调用非函数的
/// 口径一致。**先校验后遍历**：即使容器为空，类型不符也报 `TypeError`（§10.7「参数类型不符 →
/// `TypeError`」）。
fn need_func<'a>(name: &str, args: &'a [Value], i: usize, span: Span) -> R<&'a Value> {
    let v = at(name, args, i, span)?;
    match v {
        Value::Func(_) => Ok(v),
        other => Err(type_error(
            TypeMsg::NotCallable {
                t: other.type_name().to_string(),
            },
            span,
        )),
    }
}

/// 取 `array` 实参的**元素克隆**（浅拷贝；嵌套容器仍共享 `Rc`）——所有「返回新数组」的内置从此起步，
/// 从而**绝不修改原容器**（A1）。
// 回调期间允许修改原数组，因此进入高阶遍历前先固定浅快照并结束数组借用。
fn array_snapshot(name: &str, args: &[Value], i: usize, span: Span) -> R<Vec<Value>> {
    let xs = need_array(name, args, i, span)?;
    let snapshot = xs.borrow().to_vec();
    Ok(snapshot)
}

/// 规范化数组下标（支持负索引）；越界 → `IndexError`（`idx` = **用户传入的原始下标**）。
fn normalize_index(i: i64, len: usize, span: Span) -> R<usize> {
    let n = len as i64;
    let norm = if i < 0 { i + n } else { i };
    if norm < 0 || norm >= n {
        Err(index_error(i, len, span))
    } else {
        Ok(norm as usize)
    }
}

// ===========================================================================
// 数值辅助（§4.5.7 加宽 / 转换；§4.5.6 全序由 `value::Value::total_cmp` 唯一承载）
// ===========================================================================

/// **唯一** `int → float` 加宽（委托 [`Value::as_f64`]，§4.5.7）——禁止在别处散落 `as f64` 转换 `Value`。
fn int_to_float(i: i64) -> f64 {
    Value::Int(i)
        .as_f64()
        .expect("Value::Int 的 as_f64 恒为 Some")
}

/// `float → i64` 的显式转换（§4.5.7 极窄边界；`int` / `floor` / `ceil` / `round` 共用）：
/// `NaN` → `ValueError`；`±Inf` → `OverflowError`；有限值**向零截断**，截断后超出 `i64` → `OverflowError`。
fn float_to_int(x: f64, span: Span) -> R<i64> {
    if x.is_nan() {
        return Err(value_error(
            ValueMsg::Convert {
                src: "float".to_string(),
                dst: "int".to_string(),
                text: "nan".to_string(),
            },
            span,
        ));
    }
    if x.is_infinite() {
        return Err(overflow(span, OverflowMsg::IntegerOutOfRange));
    }
    let t = x.trunc();
    if t >= TWO_POW_63 || t < -TWO_POW_63 {
        return Err(overflow(span, OverflowMsg::IntegerOutOfRange));
    }
    Ok(t as i64)
}

/// 银行家舍入（四舍六入五成双；Python `round`）——先算 `floor`，再按小数部分与偶奇决定进位。
fn banker_round(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let fl = x.floor();
    let diff = x - fl;
    if diff > 0.5 {
        fl + 1.0
    } else if diff < 0.5 {
        fl
    } else if fl % 2.0 == 0.0 {
        fl
    } else {
        fl + 1.0
    }
}

/// 校验 `items` 可全序比较（§4.5.6）：须全部为数值或全部为 `string`，否则 `TypeError`。
///
/// 类别判定走共享的 [`Value::order_kind`]，比较走共享的 [`Value::total_cmp`]（消除内联比较器）。
fn validate_orderable(items: &[Value], name: &str, span: Span) -> R<()> {
    let Some(first) = items.first() else {
        return Ok(());
    };
    let kind = first
        .order_kind()
        .ok_or_else(|| bad_operands(name, first, "number / string", span))?;
    for v in items {
        if v.order_kind() != Some(kind) {
            let expected = match kind {
                OrderKind::Num => "number",
                OrderKind::Str => "string",
            };
            return Err(bad_operands(name, v, expected, span));
        }
    }
    Ok(())
}

// ===========================================================================
// 核心 / 数组
// ===========================================================================

/// `len(x) -> int`：array 元素数；struct **数据字段**数（不含方法，A5）；string 的 Unicode 标量数。
fn b_len(args: &[Value], span: Span) -> R<Value> {
    let v = at("len", args, 0, span)?;
    match v {
        Value::Array(a) => Ok(Value::Int(a.borrow().len() as i64)),
        Value::Struct(s) => Ok(Value::Int(s.borrow().data_len() as i64)),
        Value::Str(s) => Ok(Value::Int(s.chars().count() as i64)),
        Value::EnumNs(d) => Ok(Value::Int(d.members.len() as i64)),
        _ => Err(bad_operands("len", v, "array / struct / string", span)),
    }
}

/// `range(n) -> array[int]`：`[0, 1, …, n-1]`；`n < 0` → 空数组；
/// 构造结果所需容量超出可分配上限 → `OverflowError`（`容量溢出：所需容量超出可分配上限`）；
/// **任何 `n` 均不得使进程 panic**（v1.1 补钉，ADR bug-20260927-04）。
fn b_range(args: &[Value], span: Span) -> R<Value> {
    let first = need_int("range", args, 0, span)?;
    let (lo, hi) = if args.len() == 1 {
        (0, first)
    } else {
        (first, need_int("range", args, 1, span)?)
    };
    if hi <= lo {
        return Ok(Value::array(Vec::new()));
    }
    // i128 差值避免 MIN..MAX 的减法溢出；先检查容量再分配。
    let n = usize::try_from(hi as i128 - lo as i128)
        .map_err(|_| overflow(span, OverflowMsg::Capacity))?;
    let bytes = n
        .checked_mul(std::mem::size_of::<Value>())
        .ok_or_else(|| overflow(span, OverflowMsg::Capacity))?;
    if bytes > isize::MAX as usize {
        return Err(overflow(span, OverflowMsg::Capacity));
    }
    let mut items = Vec::new();
    items.try_reserve_exact(n).map_err(|_| overflow(span, OverflowMsg::Capacity))?;
    items.extend((lo..hi).map(Value::Int));
    Ok(Value::array(items))
}

/// O(n) 线性扫描；完全复用 `==` 的有界、环安全深比较。
fn b_contains(args: &[Value], span: Span) -> R<Value> {
    let xs = need_array("contains", args, 1, span)?;
    for item in xs.borrow().iter() {
        let equal = args[0].deep_eq_bounded(item, crate::evaluator::RECURSION_LIMIT)
            .map_err(|depth| crate::error::recursion(depth, crate::evaluator::RECURSION_LIMIT, span))?;
        if equal { return Ok(Value::Bool(true)); }
    }
    Ok(Value::Bool(false))
}

/// 首次子串位置换算为 Unicode 标量下标，保守最坏 O(n*m)。
fn b_index_of(args: &[Value], span: Span) -> R<Value> {
    let sub = need_str("indexOf", args, 0, span)?;
    let s = need_str("indexOf", args, 1, span)?;
    Ok(Value::Int(s.find(sub).map_or(-1, |byte| s[..byte].chars().count() as i64)))
}

/// O(m)，m 为后缀长度。
fn b_ends_with(args: &[Value], span: Span) -> R<Value> {
    let suffix = need_str("endsWith", args, 0, span)?;
    let s = need_str("endsWith", args, 1, span)?;
    Ok(Value::Bool(s.ends_with(suffix)))
}

/// 标量区间夹取；迭代器至多扫描到 to，不做重复字符定位。
fn b_substring(args: &[Value], span: Span) -> R<Value> {
    let from = need_int("substring", args, 0, span)?.max(0) as usize;
    let to = need_int("substring", args, 1, span)?.max(0) as usize;
    let s = need_str("substring", args, 2, span)?;
    Ok(Value::string(if from >= to { String::new() } else {
        s.chars().take(to).skip(from).collect()
    }))
}

/// O(width) 标量填充；先精确检查 UTF-8 字节容量，再单次分配。
fn pad(args: &[Value], span: Span, name: &str, start: bool) -> R<Value> {
    let width = need_int(name, args, 0, span)?;
    let fill = need_str(name, args, 1, span)?;
    let s = need_str(name, args, 2, span)?;
    if fill.is_empty() { return Err(value_error(ValueMsg::EmptyFill, span)); }
    let len = s.chars().count();
    if width <= 0 || width as u64 <= len as u64 { return Ok(args[2].clone()); }
    let extra = usize::try_from(width).map_err(|_| overflow(span, OverflowMsg::Capacity))? - len;
    let fill_len = fill.chars().count();
    let repeats = extra / fill_len;
    let tail = extra % fill_len;
    let tail_bytes: usize = fill.chars().take(tail).map(char::len_utf8).sum();
    let bytes = repeats.checked_mul(fill.len()).and_then(|n| n.checked_add(tail_bytes))
        .and_then(|n| n.checked_add(s.len())).filter(|n| *n <= isize::MAX as usize)
        .ok_or_else(|| overflow(span, OverflowMsg::Capacity))?;
    let mut result = String::new();
    result.try_reserve_exact(bytes).map_err(|_| overflow(span, OverflowMsg::Capacity))?;
    if !start { result.push_str(s); }
    for _ in 0..repeats { result.push_str(fill); }
    result.extend(fill.chars().take(tail));
    if start { result.push_str(s); }
    Ok(Value::string(result))
}

fn b_pad_end(args: &[Value], span: Span) -> R<Value> { pad(args, span, "padEnd", false) }
fn b_pad_start(args: &[Value], span: Span) -> R<Value> { pad(args, span, "padStart", true) }

fn b_ord(args: &[Value], span: Span) -> R<Value> {
    let s = need_str("ord", args, 0, span)?;
    let mut chars = s.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Ok(Value::Int(c as i64)),
        (None, _) => Err(value_error(ValueMsg::NotSingleScalar { n: 0 }, span)),
        _ => Err(value_error(ValueMsg::NotSingleScalar { n: 2 + chars.count() }, span)),
    }
}

fn b_chr(args: &[Value], span: Span) -> R<Value> {
    let n = need_int("chr", args, 0, span)?;
    let c = u32::try_from(n).ok().and_then(char::from_u32)
        .ok_or_else(|| value_error(ValueMsg::BadCodepoint { n }, span))?;
    Ok(Value::string(c.to_string()))
}

// 超越函数 O(1)，沿用唯一的 int→float 加宽与 IEEE 结果。
fn b_sin(args: &[Value], span: Span) -> R<Value> { Ok(Value::Float(need_number("sin", args, 0, span)?.sin())) }
fn b_cos(args: &[Value], span: Span) -> R<Value> { Ok(Value::Float(need_number("cos", args, 0, span)?.cos())) }
fn b_log(args: &[Value], span: Span) -> R<Value> { Ok(Value::Float(need_number("log", args, 0, span)?.ln())) }
fn b_exp(args: &[Value], span: Span) -> R<Value> { Ok(Value::Float(need_number("exp", args, 0, span)?.exp())) }

/// `push(v, xs) -> array`：追加 `v` 的**新**数组（不改 `xs`，A1）。
// 纯 push 总是产生新数组；赋值上下文的唯一引用缓冲复用由 evaluator 单独证明安全。
fn b_push(args: &[Value], span: Span) -> R<Value> {
    let v = args[0].clone();
    let mut items = array_snapshot("push", args, 1, span)?;
    items.push(v);
    Ok(Value::array(items))
}

/// `pop(xs) -> array`：去掉末元素的**新**数组；空 → `IndexError`。
fn b_pop(args: &[Value], span: Span) -> R<Value> {
    let mut items = array_snapshot("pop", args, 0, span)?;
    if items.is_empty() {
        return Err(index_error(-1, 0, span));
    }
    items.pop();
    Ok(Value::array(items))
}

/// `removeAt(i, xs) -> array`：去掉下标 `i`（支持负索引）的**新**数组；越界 → `IndexError`。
fn b_remove_at(args: &[Value], span: Span) -> R<Value> {
    let i = need_int("removeAt", args, 0, span)?;
    let mut items = array_snapshot("removeAt", args, 1, span)?;
    let idx = normalize_index(i, items.len(), span)?;
    items.remove(idx);
    Ok(Value::array(items))
}

/// `insert(i, v, xs) -> array`：在 `i` 处插入 `v` 的**新**数组；`i ∈ [0, len]`，否则 `IndexError`。
fn b_insert(args: &[Value], span: Span) -> R<Value> {
    let i = need_int("insert", args, 0, span)?;
    let v = args[1].clone();
    let mut items = array_snapshot("insert", args, 2, span)?;
    let n = items.len() as i64;
    if i < 0 || i > n {
        return Err(index_error(i, items.len(), span));
    }
    items.insert(i as usize, v);
    Ok(Value::array(items))
}

/// `swap(i, j, xs) -> array`：交换 `i` / `j`（支持负索引）的**新**数组；越界 → `IndexError`。
fn b_swap(args: &[Value], span: Span) -> R<Value> {
    let i = need_int("swap", args, 0, span)?;
    let j = need_int("swap", args, 1, span)?;
    let mut items = array_snapshot("swap", args, 2, span)?;
    let a = normalize_index(i, items.len(), span)?;
    let b = normalize_index(j, items.len(), span)?;
    items.swap(a, b);
    Ok(Value::array(items))
}

/// `slice(from, to, xs) -> array`：`xs[from..to]` 的**新**数组；下标夹取到 `[0, len]`，`from >= to` → 空。
fn b_slice(args: &[Value], span: Span) -> R<Value> {
    let from = need_int("slice", args, 0, span)?;
    let to = need_int("slice", args, 1, span)?;
    let items = array_snapshot("slice", args, 2, span)?;
    let len = items.len() as i64;
    let f = from.clamp(0, len) as usize;
    let t = to.clamp(0, len) as usize;
    let out = if f >= t { Vec::new() } else { items[f..t].to_vec() };
    Ok(Value::array(out))
}

/// `min` / `max` 共用：空 → `ValueError`；否则按 §4.5.6 全序取极值。
fn extremum(args: &[Value], span: Span, want_max: bool, name: &str) -> R<Value> {
    let items = array_snapshot(name, args, 0, span)?;
    let Some(first) = items.first() else {
        return Err(empty_collection_value_error(name, span));
    };
    validate_orderable(&items, name, span)?;
    let mut best = first;
    for v in &items[1..] {
        let ord = v
            .total_cmp(best)
            .expect("已通过 validate_orderable 的全序比较必为 Some");
        let better = if want_max {
            ord == Ordering::Greater
        } else {
            ord == Ordering::Less
        };
        if better {
            best = v;
        }
    }
    Ok(Value::clone(best))
}

/// `min(xs) -> value`：全序（§4.5.6）；空 → `ValueError`。
fn b_min(args: &[Value], span: Span) -> R<Value> {
    extremum(args, span, false, "min")
}

/// `max(xs) -> value`：全序（§4.5.6）；空 → `ValueError`。
fn b_max(args: &[Value], span: Span) -> R<Value> {
    extremum(args, span, true, "max")
}

/// `sum(xs) -> number`：全 `int` → `int`（溢出 → `OverflowError`）；含 `float` → `float`；空 → `int 0`。
fn b_sum(args: &[Value], span: Span) -> R<Value> {
    let items = array_snapshot("sum", args, 0, span)?;
    let mut acc_int: i64 = 0;
    let mut acc_float: f64 = 0.0;
    let mut has_float = false;
    for v in &items {
        match v {
            Value::Int(i) => {
                if has_float {
                    acc_float += int_to_float(*i);
                } else {
                    acc_int = acc_int
                        .checked_add(*i)
                        .ok_or_else(|| overflow(span, OverflowMsg::IntegerOutOfRange))?;
                }
            }
            Value::Float(x) => {
                if !has_float {
                    acc_float = int_to_float(acc_int);
                    has_float = true;
                }
                acc_float += x;
            }
            _ => return Err(bad_operands("sum", v, "number", span)),
        }
    }
    Ok(if has_float {
        Value::Float(acc_float)
    } else {
        Value::Int(acc_int)
    })
}

/// `sort(xs) -> array`：升序**新**数组（**稳定**）；全序（§4.5.6）；元素类型须一致可比，否则 `TypeError`。
fn b_sort(args: &[Value], span: Span) -> R<Value> {
    let mut items = array_snapshot("sort", args, 0, span)?;
    validate_orderable(&items, "sort", span)?;
    items.sort_by(|a, b| {
        a.total_cmp(b)
            .expect("已通过 validate_orderable 的全序比较必为 Some")
    }); // `slice::sort_by` 稳定
    Ok(Value::array(items))
}

/// `take(n, xs) -> array`：前 `n` 个（`n` 夹取到 `[0, len]`）的**新**数组。
fn b_take(args: &[Value], span: Span) -> R<Value> {
    let n = need_int("take", args, 0, span)?;
    let items = array_snapshot("take", args, 1, span)?;
    let k = n.clamp(0, items.len() as i64) as usize;
    Ok(Value::array(items[..k].to_vec()))
}

/// `drop(n, xs) -> array`：去前 `n` 个（`n` 夹取到 `[0, len]`）的**新**数组。
fn b_drop(args: &[Value], span: Span) -> R<Value> {
    let n = need_int("drop", args, 0, span)?;
    let items = array_snapshot("drop", args, 1, span)?;
    let k = n.clamp(0, items.len() as i64) as usize;
    Ok(Value::array(items[k..].to_vec()))
}

// ===========================================================================
// 高阶内置（P3.9b，契约 §10.7）：map / filter / reduce / sortBy / minBy / maxBy / each
//
// 约定：回调经注入的 [`Invoke`] 调用（求值器提供）；data-last（容器恒为末参）；
// 容器更新返回**新值**、不改原容器（A1）；错误均携带**调用点** `span`。
// ===========================================================================

/// `map(f, xs) -> array`：对每个元素调用 `f`，返回结果**新**数组（不改 `xs`，A1）。
fn h_map(args: &[Value], span: Span, call: Invoke<'_>) -> R<Value> {
    let f = need_func("map", args, 0, span)?;
    let xs = array_snapshot("map", args, 1, span)?;
    let mut out = Vec::with_capacity(xs.len());
    for x in &xs {
        out.push(call(f, std::slice::from_ref(x), span)?);
    }
    Ok(Value::array(out))
}

/// `filter(pred, xs) -> array`：保留 `pred` 返回 `true` 的元素（**新**数组）。
///
/// `pred` 结果须为 `bool`，否则 `TypeError::ConditionNotBool`（§8.1 / §10.7）。
fn h_filter(args: &[Value], span: Span, call: Invoke<'_>) -> R<Value> {
    let pred = need_func("filter", args, 0, span)?;
    let xs = array_snapshot("filter", args, 1, span)?;
    let mut out = Vec::new();
    for x in &xs {
        match call(pred, std::slice::from_ref(x), span)? {
            Value::Bool(true) => out.push(x.clone()),
            Value::Bool(false) => {}
            other => {
                return Err(type_error(
                    TypeMsg::ConditionNotBool {
                        t: other.type_name().to_string(),
                    },
                    span,
                ))
            }
        }
    }
    Ok(Value::array(out))
}

/// `findIndex(pred, xs) -> int | nil`：首次匹配的浅快照索引。
// 首个严格布尔 true 立即返回快照下标，后续元素不会再触发用户回调。
fn h_find_index(args: &[Value], span: Span, call: Invoke<'_>) -> R<Value> {
    let pred = need_func("findIndex", args, 0, span)?;
    let snapshot = array_snapshot("findIndex", args, 1, span)?;
    for (index, item) in snapshot.iter().enumerate() {
        match call(pred, std::slice::from_ref(item), span)? {
            Value::Bool(true) => {
                return i64::try_from(index)
                    .map(Value::Int)
                    .map_err(|_| overflow(span, OverflowMsg::IntegerOutOfRange));
            }
            Value::Bool(false) => {}
            other => {
                return Err(type_error(
                    TypeMsg::ConditionNotBool {
                        t: other.type_name().to_string(),
                    },
                    span,
                ));
            }
        }
    }
    Ok(Value::Nil)
}

/// `reduce(f, init, xs) -> value`：左折叠 `acc = f(acc, x)`（**左→右**求值序，B1）。
///
/// 空数组 → 直接返回 `init`（不调用 `f`）。
fn h_reduce(args: &[Value], span: Span, call: Invoke<'_>) -> R<Value> {
    let f = need_func("reduce", args, 0, span)?;
    let init = at("reduce", args, 1, span)?;
    let xs = array_snapshot("reduce", args, 2, span)?;
    let mut acc = init.clone();
    for x in &xs {
        acc = call(f, &[acc, x.clone()], span)?;
    }
    Ok(acc)
}

/// `sortBy(keyFn, xs) -> array`：按 `keyFn` 结果**升序稳定**排序的**新**数组（不改 `xs`，A1）。
///
/// 键须可全序比较且同类（§4.5.6），否则 `TypeError`（承 `sort` 口径）。稳定性由
/// `slice::sort_by`（稳定）+ 初始下标序保证：等键元素保持输入相对次序。
fn h_sort_by(args: &[Value], span: Span, call: Invoke<'_>) -> R<Value> {
    let key_fn = need_func("sortBy", args, 0, span)?;
    let xs = array_snapshot("sortBy", args, 1, span)?;
    let mut keys = Vec::with_capacity(xs.len());
    for x in &xs {
        keys.push(call(key_fn, std::slice::from_ref(x), span)?);
    }
    validate_orderable(&keys, "sortBy", span)?;
    let mut order: Vec<usize> = (0..xs.len()).collect();
    order.sort_by(|&a, &b| {
        keys[a]
            .total_cmp(&keys[b])
            .expect("已通过 validate_orderable 的全序比较必为 Some")
    });
    Ok(Value::array(order.into_iter().map(|i| xs[i].clone()).collect()))
}

/// `minBy` / `maxBy` 共用：空 → `ValueError`（`空数组没有极值（{func}）`）；否则按 `keyFn` 结果取
/// 极值，返回**原元素**（等键取**首个**，与 `min` / `max` 一致）。
fn extremum_by(
    args: &[Value],
    span: Span,
    call: Invoke<'_>,
    want_max: bool,
    name: &str,
) -> R<Value> {
    let key_fn = need_func(name, args, 0, span)?;
    let xs = array_snapshot(name, args, 1, span)?;
    if xs.is_empty() {
        return Err(empty_collection_value_error(name, span));
    }
    let mut keys = Vec::with_capacity(xs.len());
    for x in &xs {
        keys.push(call(key_fn, std::slice::from_ref(x), span)?);
    }
    validate_orderable(&keys, name, span)?;
    let mut best = 0usize;
    for i in 1..xs.len() {
        let ord = keys[i]
            .total_cmp(&keys[best])
            .expect("已通过 validate_orderable 的全序比较必为 Some");
        let better = if want_max {
            ord == Ordering::Greater
        } else {
            ord == Ordering::Less
        };
        if better {
            best = i;
        }
    }
    Ok(xs[best].clone())
}

/// `minBy(keyFn, xs) -> value`：以 `keyFn` 结果为准的最小元素；空 → `ValueError`。
fn h_min_by(args: &[Value], span: Span, call: Invoke<'_>) -> R<Value> {
    extremum_by(args, span, call, false, "minBy")
}

/// `maxBy(keyFn, xs) -> value`：以 `keyFn` 结果为准的最大元素；空 → `ValueError`。
fn h_max_by(args: &[Value], span: Span, call: Invoke<'_>) -> R<Value> {
    extremum_by(args, span, call, true, "maxBy")
}

/// `each(f, xs) -> nil`：仅副作用遍历（逐个调用 `f`，忽略其返回值）；返回 `nil`。
fn h_each(args: &[Value], span: Span, call: Invoke<'_>) -> R<Value> {
    let f = need_func("each", args, 0, span)?;
    let xs = array_snapshot("each", args, 1, span)?;
    for x in &xs {
        let _ = call(f, std::slice::from_ref(x), span)?;
    }
    Ok(Value::Nil)
}

// ===========================================================================
// struct / 字典
// ===========================================================================

/// **数据字段**判定（A5）：值非函数即数据字段——`keys` / `values` / `entries` / `has` / `len` / `del`
/// 共用同一谓词，保证字段集合一致。
fn is_data_field(v: &Value) -> bool {
    !matches!(v, Value::Func(_))
}

/// `keys(s) -> array[string]`：**数据字段**键，**字节序升序**（A5/B3）。
fn b_keys(args: &[Value], span: Span) -> R<Value> {
    let s = need_struct("keys", args, 0, span)?;
    let keys: Vec<Value> = s
        .borrow()
        .data_fields_sorted()
        .iter()
        .map(|&(k, _)| Value::string(k))
        .collect();
    Ok(Value::array(keys))
}

/// `values(s) -> array`：与 `keys` 同序（A5）。
fn b_values(args: &[Value], span: Span) -> R<Value> {
    let s = need_struct("values", args, 0, span)?;
    let values: Vec<Value> = s
        .borrow()
        .data_fields_sorted()
        .iter()
        .map(|&(_, v)| Value::clone(v))
        .collect();
    Ok(Value::array(values))
}

/// `entries(s) -> array[[k,v]]`：元素为 `[key, value]` 二元数组，按 `keys` 序。
fn b_entries(args: &[Value], span: Span) -> R<Value> {
    let s = need_struct("entries", args, 0, span)?;
    let entries: Vec<Value> = s
        .borrow()
        .data_fields_sorted()
        .iter()
        .map(|&(k, v)| Value::array(vec![Value::string(k), Value::clone(v)]))
        .collect();
    Ok(Value::array(entries))
}

/// `has(k, s) -> bool`：仅**数据字段**；方法 → `false`（A5）。
fn b_has(args: &[Value], span: Span) -> R<Value> {
    let k = need_str("has", args, 0, span)?;
    let container = at("has", args, 1, span)?;
    match container {
        Value::EnumNs(d) => Ok(Value::Bool(d.members.iter().any(|(name, _)| name.as_ref() == k))),
        Value::Struct(s) => {
            let present = s.borrow().raw_fields().iter().any(|(key, v)| key == k && is_data_field(v));
            Ok(Value::Bool(present))
        }
        other => Err(bad_operands("has", other, "struct", span)),
    }
}

/// `del(k, s) -> struct`：去掉 `k`（**仅数据字段**）的**新** struct；缺失 → `FieldError`。
///
/// §4.5.9 补钉：`del` 属**数据面**操作，字段集合与 `has` / `keys` / `len` 完全一致；`k` 为
/// **方法字段**（函数值字段）时**视为缺失** → `FieldError`。不变量：**`del(k,s)` 成功 ⟺ `has(k,s)`**。
fn b_del(args: &[Value], span: Span) -> R<Value> {
    let k = need_str("del", args, 0, span)?;
    let s = need_struct("del", args, 1, span)?;
    let raw = s.borrow().raw_fields().to_vec();
    if !raw.iter().any(|(key, v)| key == k && is_data_field(v)) {
        return Err(field_error(k.to_string(), span));
    }
    let fields: Vec<(String, Value)> = raw.into_iter().filter(|(key, _)| key != k).collect();
    Ok(Value::Struct(Rc::new(RefCell::new(StructObj::from_fields(fields)))))
}

// ===========================================================================
// 字符串
// ===========================================================================

/// `split(sep, s) -> array[string]`：`sep` 为空串 → 按字符切分。
fn b_split(args: &[Value], span: Span) -> R<Value> {
    let sep = need_str("split", args, 0, span)?;
    let s = need_str("split", args, 1, span)?;
    let parts: Vec<Value> = if sep.is_empty() {
        s.chars().map(|c| Value::string(c.to_string())).collect()
    } else {
        s.split(sep).map(Value::string).collect()
    };
    Ok(Value::array(parts))
}

/// `join(sep, xs) -> string`：元素须为 string，否则 `TypeError`。
// 拼接期间没有用户回调，可持原数组只读借用取得字符串引用并完成拼接。
fn b_join(args: &[Value], span: Span) -> R<Value> {
    let sep = need_str("join", args, 0, span)?;
    let xs = need_array("join", args, 1, span)?;
    let items = xs.borrow();
    let mut strs: Vec<&str> = Vec::with_capacity(items.len());
    for v in items.iter() {
        match v {
            Value::Str(s) => strs.push(s.as_str()),
            _ => return Err(bad_operands("join", v, "string", span)),
        }
    }
    Ok(Value::string(strs.join(sep)))
}

/// `trim(s) -> string`：去首尾空白。
fn b_trim(args: &[Value], span: Span) -> R<Value> {
    let s = need_str("trim", args, 0, span)?;
    Ok(Value::string(s.trim()))
}

/// `upper(s) -> string`：ASCII 大写（Unicode 折叠见 v1.1）。
fn b_upper(args: &[Value], span: Span) -> R<Value> {
    let s = need_str("upper", args, 0, span)?;
    Ok(Value::string(s.to_ascii_uppercase()))
}

/// `lower(s) -> string`：ASCII 小写（Unicode 折叠见 v1.1）。
fn b_lower(args: &[Value], span: Span) -> R<Value> {
    let s = need_str("lower", args, 0, span)?;
    Ok(Value::string(s.to_ascii_lowercase()))
}

/// `replace(old, new, s) -> string`：全部替换。
fn b_replace(args: &[Value], span: Span) -> R<Value> {
    let old = need_str("replace", args, 0, span)?;
    let new = need_str("replace", args, 1, span)?;
    let s = need_str("replace", args, 2, span)?;
    Ok(Value::string(s.replace(old, new)))
}

/// `repeat(n, s) -> string`：`n <= 0` → 空串；结果所需容量（`n * len(s)` 字节）超出可分配
/// 上限 → `OverflowError`（`容量溢出：所需容量超出可分配上限`，v1.1 补钉）；
/// **任何 `n` / `s` 均不得使进程 panic**（§10.7 / ADR bug-20260927-04）。
fn b_repeat(args: &[Value], span: Span) -> R<Value> {
    let n = need_int("repeat", args, 0, span)?;
    let s = need_str("repeat", args, 1, span)?;
    if n <= 0 {
        return Ok(Value::string(""));
    }
    let total = s
        .len()
        .checked_mul(n as usize)
        .ok_or_else(|| overflow(span, OverflowMsg::Capacity))?;
    // 修复 bug-20260927-03：`String` / `Vec` 的最大可分配字节数受 `isize::MAX` 约束。
    // 当 `len * n` 落在 `(isize::MAX, usize::MAX]` 区间时，`usize` 乘法**不**溢出
    // （故 `checked_mul` 通过），但 `str::repeat` 内部会以 `capacity overflow`
    // **panic**（进程崩溃、退出码 101）。v1.1 补钉统一报容量溢出的 `OverflowError`。
    if total > isize::MAX as usize {
        return Err(overflow(span, OverflowMsg::Capacity));
    }
    Ok(Value::string(s.repeat(n as usize)))
}

/// `startsWith(prefix, s) -> bool`。
fn b_starts_with(args: &[Value], span: Span) -> R<Value> {
    let prefix = need_str("startsWith", args, 0, span)?;
    let s = need_str("startsWith", args, 1, span)?;
    Ok(Value::Bool(s.starts_with(prefix)))
}

// ===========================================================================
// 数学
// ===========================================================================

/// `abs(x) -> number`：**参数与返回同型、绝不加宽**；`int` 的 `i64::MIN` → `OverflowError`。
fn b_abs(args: &[Value], span: Span) -> R<Value> {
    let v = at("abs", args, 0, span)?;
    match v {
        Value::Int(i) => i
            .checked_abs()
            .map(Value::Int)
            .ok_or_else(|| overflow(span, OverflowMsg::IntegerOutOfRange)),
        Value::Float(x) => Ok(Value::Float(x.abs())),
        _ => Err(bad_operands("abs", v, "number", span)),
    }
}

/// `floor(f) -> int`：向下取整；`int` 实参按 [`Value::as_f64`] 加宽（§10.7）。
fn b_floor(args: &[Value], span: Span) -> R<Value> {
    let x = need_number("floor", args, 0, span)?;
    Ok(Value::Int(float_to_int(x.floor(), span)?))
}

/// `ceil(f) -> int`：向上取整；`int` 实参加宽（§10.7）。
fn b_ceil(args: &[Value], span: Span) -> R<Value> {
    let x = need_number("ceil", args, 0, span)?;
    Ok(Value::Int(float_to_int(x.ceil(), span)?))
}

/// `round(f) -> int`：**四舍六入五成双**（Python banker's rounding）；`int` 实参加宽（§10.7）。
fn b_round(args: &[Value], span: Span) -> R<Value> {
    let x = need_number("round", args, 0, span)?;
    Ok(Value::Int(float_to_int(banker_round(x), span)?))
}

/// `sqrt(f) -> float`：`f < 0` → `NaN`；`int` 实参加宽（§10.7）。
fn b_sqrt(args: &[Value], span: Span) -> R<Value> {
    let x = need_number("sqrt", args, 0, span)?;
    Ok(Value::Float(x.sqrt()))
}

/// `pow(a, b) -> float`：数值幂；溢出 → `±Inf`；`int` 实参加宽（§10.7）。
fn b_pow(args: &[Value], span: Span) -> R<Value> {
    let a = need_number("pow", args, 0, span)?;
    let b = need_number("pow", args, 1, span)?;
    Ok(Value::Float(a.powf(b)))
}

/// `div(a, b) -> int`：两参须 `int`；**向下取整**；`b == 0` → `ZeroDivisionError`（§4.2）。
fn b_div(args: &[Value], span: Span) -> R<Value> {
    let a = need_int("div", args, 0, span)?;
    let b = need_int("div", args, 1, span)?;
    if b == 0 {
        return Err(div_zero(false, span));
    }
    let q = a
        .checked_div(b)
        .ok_or_else(|| overflow(span, OverflowMsg::IntegerOutOfRange))?;
    let r = a % b;
    let floor_q = if r != 0 && ((r < 0) != (b < 0)) { q - 1 } else { q };
    Ok(Value::Int(floor_q))
}

// ===========================================================================
// 随机（自实现 PRNG，无第三方依赖）
// ===========================================================================

thread_local! {
    /// 全局随机状态（`splitmix64`，64 位）。默认以时间播种；`seed(n)` 可固定（§10.7）。
    static RNG_STATE: Cell<u64> = Cell::new(seed_from_time());
}

/// 时间种子（唯一非确定源，§10.7 `seed` 行）。
fn seed_from_time() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x2545_F491_4F6C_DD1D)
}

/// `splitmix64`：一次状态推进 + 输出混合（无外部 crate）。
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 取下一个 64 位随机数。
fn next_u64() -> u64 {
    RNG_STATE.with(|s| {
        let mut x = s.get();
        let r = splitmix64(&mut x);
        s.set(x);
        r
    })
}

/// `rand() -> float`：`[0.0, 1.0)`。
fn b_rand(_args: &[Value], _span: Span) -> R<Value> {
    let r = next_u64() >> 11; // 高 53 位
    Ok(Value::Float(r as f64 * (1.0 / 9_007_199_254_740_992.0))) // / 2^53
}

/// `randInt(lo, hi) -> int`：`[lo, hi)`；`lo >= hi` → `ValueError`。
fn b_rand_int(args: &[Value], span: Span) -> R<Value> {
    let lo = need_int("randInt", args, 0, span)?;
    let hi = need_int("randInt", args, 1, span)?;
    if lo >= hi {
        return Err(value_error(ValueMsg::BadRange { lo, hi }, span));
    }
    let width = (hi as i128 - lo as i128) as u128; // > 0
    let r = (next_u64() as u128) % width;
    Ok(Value::Int((lo as i128 + r as i128) as i64))
}

/// `seed(n) -> nil`：固定随机序列（唯一非确定源）。
fn b_seed(args: &[Value], span: Span) -> R<Value> {
    let n = need_int("seed", args, 0, span)?;
    RNG_STATE.with(|s| s.set(n as u64));
    Ok(Value::Nil)
}

// ===========================================================================
// 转换 / 类型
// ===========================================================================

/// `str(x) -> string`：显示形式（§3.7，顶层字符串裸输出）。
fn b_str(args: &[Value], span: Span) -> R<Value> {
    let v = at("str", args, 0, span)?;
    Ok(Value::string(v.to_string()))
}

/// `int(x) -> int`：`string`/`float`/`bool` → `int`；`float` **向零截断**（§4.5.7 边界）；
/// 非法串 → `ValueError`。
fn b_int(args: &[Value], span: Span) -> R<Value> {
    let v = at("int", args, 0, span)?;
    match v {
        Value::Int(i) => Ok(Value::Int(*i)),
        Value::Float(f) => Ok(Value::Int(float_to_int(*f, span)?)),
        Value::Bool(b) => Ok(Value::Int(i64::from(*b))),
        Value::Str(s) => match s.trim().parse::<i64>() {
            Ok(parsed) => Ok(Value::Int(parsed)),
            Err(_) => Err(value_error(
                ValueMsg::Convert {
                    src: "string".to_string(),
                    dst: "int".to_string(),
                    text: s.to_string(),
                },
                span,
            )),
        },
        _ => Err(bad_operands("int", v, "int / float / string / bool", span)),
    }
}

/// `float(x) -> float`：`int`/`string`/`bool` → `float`；非法串 → `ValueError`；
/// 支持 `"inf"`/`"-inf"`/`"nan"`。
fn b_float(args: &[Value], span: Span) -> R<Value> {
    let v = at("float", args, 0, span)?;
    match v {
        Value::Float(x) => Ok(Value::Float(*x)),
        Value::Int(i) => Ok(Value::Float(int_to_float(*i))),
        Value::Bool(b) => Ok(Value::Float(if *b { 1.0 } else { 0.0 })),
        Value::Str(s) => match s.trim().parse::<f64>() {
            Ok(parsed) => Ok(Value::Float(parsed)),
            Err(_) => Err(value_error(
                ValueMsg::Convert {
                    src: "string".to_string(),
                    dst: "float".to_string(),
                    text: s.to_string(),
                },
                span,
            )),
        },
        _ => Err(bad_operands("float", v, "int / float / string / bool", span)),
    }
}

/// `type(x) -> string`：`"int"`/`"float"`/`"string"`/`"bool"`/`"nil"`/`"array"`/`"struct"`/`"function"`。
fn b_type(args: &[Value], span: Span) -> R<Value> {
    let v = at("type", args, 0, span)?;
    Ok(Value::string(v.type_name()))
}

// ===========================================================================
// IO
// ===========================================================================

/// UTF-8 整文件读取，路径原样交给 OS，O(文件大小)。
// 既有 readFile 按整文件读取并严格检查 UTF-8，大文件逐行任务使用独立 reader。
fn b_read_file(args: &[Value], span: Span) -> R<Value> {
    let path = need_str("readFile", args, 0, span)?;
    let bytes = std::fs::read(path)
        .map_err(|_| io_error(format!("无法读取：{path}"), Some(span)))?;
    let text = String::from_utf8(bytes)
        .map_err(|_| io_error(format!("无法读取：{path}（不是合法的 UTF-8 编码）"), Some(span)))?;
    Ok(Value::string(text))
}

fn b_write_file(args: &[Value], span: Span) -> R<Value> {
    let path = need_str("writeFile", args, 0, span)?;
    let contents = need_str("writeFile", args, 1, span)?;
    std::fs::write(path, contents.as_bytes())
        .map_err(|_| io_error(format!("无法写入：{path}"), Some(span)))?;
    Ok(Value::Nil)
}

fn b_append_file(args: &[Value], span: Span) -> R<Value> {
    let path = need_str("appendFile", args, 0, span)?;
    let contents = need_str("appendFile", args, 1, span)?;
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path)
        .map_err(|_| io_error(format!("无法追加：{path}"), Some(span)))?;
    file.write_all(contents.as_bytes())
        .map_err(|_| io_error(format!("无法追加：{path}"), Some(span)))?;
    Ok(Value::Nil)
}

/// 各实参按显示形式（§3.7）拼接、空格连接。
fn display_join(args: &[Value]) -> String {
    let parts: Vec<String> = args.iter().map(ToString::to_string).collect();
    parts.join(" ")
}

/// `print` 家族（**仅程序输出**）的三态去向。
///
/// - `Stdout`（默认）：写进程 **stdout**；
/// - `Stderr`：写进程 **stderr**（CLI `--json` 模式，保证 stdout 只含唯一一行 JSON）；
/// - `Capture`：写入进程内捕获缓冲，由 [`take_captured_stdout`] 取走（`lfz test --json`
///   校验 `expect.stdout` 用，避免程序 stdout 与真 stderr 混流）。
///
/// `eprint` / `;` 调试日志 / `input` 提示 / `check` 警告 / 错误渲染**都不走**该三态中的
/// `Capture`：它们在 `Stdout` 之外的两种状态下一律写 stderr（§31：`--json` 下与 `print` 同通道）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StdoutSink {
    Stdout,
    Stderr,
    Capture,
}

const SINK_STDOUT: u8 = 0;
const SINK_STDERR: u8 = 1;
const SINK_CAPTURE: u8 = 2;

/// 进程级输出目标状态（P4.2-fix；三态见 [`StdoutSink`]）。**仅**由 CLI / test runner 置位。
static STDOUT_SINK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(SINK_STDOUT);

/// 捕获缓冲：`Capture` 态下 `print` 家族的落点；[`take_captured_stdout`] 取走并清空。
///
/// 单线程求值，但沿用进程级 `static` + 互斥锁与原子量同风格（捕获态可能被库使用者在
/// 其它线程取走，锁只保护极短的追加 / `take`）。
static CAPTURED_STDOUT: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());

/// 当前 `print` 家族的输出目标。
fn stdout_sink() -> StdoutSink {
    match STDOUT_SINK.load(std::sync::atomic::Ordering::Relaxed) {
        SINK_STDERR => StdoutSink::Stderr,
        SINK_CAPTURE => StdoutSink::Capture,
        _ => StdoutSink::Stdout,
    }
}

/// 切换 `print` / `input` 提示的输出目标：`on == true` → 写 stderr；默认写 stdout。
/// 进程级生效，供 CLI（`--json`）调用。（P4.2-fix）
///
/// 与 [`set_stdout_capture`] **互斥**：任何一次调用都整体覆盖三态（不做叠加）。
pub fn set_stdout_to_stderr(on: bool) {
    let sink = if on { SINK_STDERR } else { SINK_STDOUT };
    STDOUT_SINK.store(sink, std::sync::atomic::Ordering::Relaxed);
}

/// 切换 `print` 家族的输出到**进程内捕获缓冲**：`on == true` → `Capture`；`false` → 回默认 stdout。
///
/// 供 `lfz test --json` 逐字节比对 `expect.stdout`：程序 `print` 的字节被缓冲，不再与
/// stderr 混流。`eprint` / `;` 调试日志 / `input` 提示 / `check` 警告 / 错误仍写 stderr。
///
/// 与 [`set_stdout_to_stderr`] **互斥**：任何一次调用都整体覆盖三态。
pub fn set_stdout_capture(on: bool) {
    let sink = if on { SINK_CAPTURE } else { SINK_STDOUT };
    STDOUT_SINK.store(sink, std::sync::atomic::Ordering::Relaxed);
}

/// 取走并**清空**捕获缓冲（原样字节，不清洗、不补换行）；未开启捕获时返回空 `Vec`。
pub fn take_captured_stdout() -> Vec<u8> {
    std::mem::take(&mut *captured_stdout())
}

/// 捕获缓冲的互斥锁；中毒时继续使用内部缓冲（被保护的只是 `Vec<u8>`）。
fn captured_stdout() -> std::sync::MutexGuard<'static, Vec<u8>> {
    CAPTURED_STDOUT.lock().unwrap_or_else(|e| e.into_inner())
}

/// `input` 提示 / `;` 调试日志是否写 stderr（`Stdout` 态之外一律 stderr，`bug-B-20260927-01`）。
fn prompt_goes_to_stderr() -> bool {
    stdout_sink() != StdoutSink::Stdout
}

/// 向 `target` 写 `text` + 末尾 `\n`（`print` 内核）；写入失败 → `IOError`（带调用点 span）。
fn write_line<T: Write>(mut target: T, text: &str, span: Span) -> R<Value> {
    writeln!(target, "{text}").map_err(|e| io_error(format!("无法写入：{e}"), Some(span)))?;
    Ok(Value::Nil)
}

/// V2 `; … ;` 调试日志输出通道（`docs/spec/semantics.md` §3.6 第 8 条）：**与 `print` 同通道** ——
/// 默认 stdout；CLI 在 `--json` 下置 [`set_stdout_to_stderr`]`(true)` 后，与 `print` 一起改写
/// **stderr**，使 stdout 恒为**单个 JSON**（`bug-B-20260927-01` 修复点）。
/// 捕获模式（[`set_stdout_capture`]）同属 `--json` 语义：调试日志**写 stderr、不进捕获缓冲**。
/// 行内容由 `Journal`/`render_debug` 生成：`<file>.(<scope>).<name>: <value>`。
///
/// `text` 由 [`crate::evaluator::render_dump`] 生成（行尾已含 `\n`，此处原样写出、不附加换行）。
/// 写入失败 → `IOError`（带调用点 `span`）。
pub fn write_debug(text: &str, span: Span) -> R<()> {
    let res = if prompt_goes_to_stderr() {
        std::io::stderr().write_all(text.as_bytes())
    } else {
        std::io::stdout().write_all(text.as_bytes())
    };
    res.map_err(|e| io_error(format!("无法写入：{e}"), Some(span)))?;
    Ok(())
}

/// `print(...) -> nil`：各参数显示形式、**空格连接** + 末尾 `\n`。
/// 目标默认 stdout；`set_stdout_to_stderr(true)` 时改写 stderr（P4.2-fix）；
/// `set_stdout_capture(true)` 时写进程内捕获缓冲（等待 [`take_captured_stdout`] 取走）。
fn b_print(args: &[Value], span: Span) -> R<Value> {
    let text = display_join(args);
    match stdout_sink() {
        StdoutSink::Stdout => write_line(std::io::stdout(), &text, span),
        StdoutSink::Stderr => write_line(std::io::stderr(), &text, span),
        StdoutSink::Capture => {
            let mut buf = captured_stdout();
            write_line(&mut *buf, &text, span)
        }
    }
}

/// `eprint(...) -> nil`：同 `print`，但写 **stderr**。
fn b_eprint(args: &[Value], span: Span) -> R<Value> {
    let text = display_join(args);
    let mut out = std::io::stderr();
    writeln!(out, "{text}").map_err(|e| io_error(format!("无法写入：{e}"), Some(span)))?;
    Ok(Value::Nil)
}

/// `input` 的可测内核：先打印 `prompt`（无换行）并 flush，再读一行；
/// **EOF → `IOError`**；去掉行尾 `\n` / `\r\n`。
fn input_with<Rd: BufRead, W: Write>(
    prompt: Option<&str>,
    out: &mut W,
    input: &mut Rd,
    span: Span,
) -> R<String> {
    if let Some(p) = prompt {
        out.write_all(p.as_bytes())
            .and_then(|()| out.flush())
            .map_err(|e| io_error(format!("无法写入：{e}"), Some(span)))?;
    }
    let mut line = String::new();
    let n = input
        .read_line(&mut line)
        .map_err(|e| io_error(format!("无法读取：{e}"), Some(span)))?;
    if n == 0 {
        return Err(io_error("输入结束（EOF）".to_string(), Some(span)));
    }
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    Ok(line)
}

/// `input(prompt?) -> string`：先打印 `prompt`（无换行）并 flush；EOF → `IOError`。
fn b_input(args: &[Value], span: Span) -> R<Value> {
    let prompt = match args.first() {
        Some(v) => Some(
            v.as_str()
                .ok_or_else(|| bad_operands("input", v, "string", span))?,
        ),
        None => None,
    };
    let stdin = std::io::stdin();
    let mut lock = stdin.lock();
    // P4.2-fix：`--json` 下提示输出重定向到 stderr；默认仍为 stdout。
    // 捕获模式下提示同样写 stderr（不进捕获缓冲，捕获只收 `print` 家族）。
    if prompt_goes_to_stderr() {
        let mut out = std::io::stderr();
        input_with(prompt, &mut out, &mut lock, span).map(Value::string)
    } else {
        let mut out = std::io::stdout();
        input_with(prompt, &mut out, &mut lock, span).map(Value::string)
    }
}

// ===========================================================================
// 断言
// ===========================================================================

/// `assert(cond, msg?) -> nil`：`cond` 须 `bool`；`false` → `AssertionError`（致命）；
/// 消息 `断言失败：{msg}`（省略 `msg` 时 `断言失败`）（§4.5.10）。
fn b_assert(args: &[Value], span: Span) -> R<Value> {
    let cond = need_bool("assert", args, 0, span)?;
    if cond {
        return Ok(Value::Nil);
    }
    let msg = match args.get(1) {
        Some(_) => format!("断言失败：{}", need_str("assert", args, 1, span)?),
        None => "断言失败".to_string(),
    };
    Err(assert_fail(msg, span))
}

/// `check(cond, msg?) -> bool`：`cond` 须 `bool`；`false` → stderr 一行警告 + 返回 `false`，
/// **不中断、不产生 `LzError`**（A4 / §4.5.10）。
fn b_check(args: &[Value], span: Span) -> R<Value> {
    let cond = need_bool("check", args, 0, span)?;
    if cond {
        return Ok(Value::Bool(true));
    }
    let warn = match args.get(1) {
        Some(_) => format!("check 失败：{}", need_str("check", args, 1, span)?),
        None => "check 失败".to_string(),
    };
    eprintln!("{warn}");
    Ok(Value::Bool(false))
}

/// `fail(msg?) -> never`：抛 `AssertionError`（致命）；消息 `{msg}`（省略时 `fail()`）（§4.5.10）。
fn b_fail(args: &[Value], span: Span) -> R<Value> {
    let msg = match args.first() {
        Some(_) => need_str("fail", args, 0, span)?.to_string(),
        None => "fail()".to_string(),
    };
    Err(assert_fail(msg, span))
}

// ===========================================================================
// 契约缺口（非阻塞）辅助
// ===========================================================================

/// `min` / `max` 空数组的 `ValueError`（§8.1 补钉：`空数组没有极值（{func}）`）。
///
/// `name` = 内置名（`min` / `max`；P3.9b 的 `minBy` / `maxBy` 同此口径）。
fn empty_collection_value_error(name: &str, span: Span) -> Box<LzError> {
    value_error(
        ValueMsg::EmptyExtremum {
            func: name.to_string(),
        },
        span,
    )
}

// ===========================================================================
// 测试
// ===========================================================================

#[cfg(test)]
mod tests {
    #[test]
    fn v11_file_io_utf8_overwrite_append_and_errors() {
        // 仅项目 Temp/，不使用 OS 临时目录；不改变全局 cwd。
        let dir = format!("Temp/runtime-v11-io-{}", std::process::id());
        std::fs::create_dir_all(&dir).unwrap();
        let path = format!("{dir}/unicode.txt");
        let invalid = format!("{dir}/invalid.txt");
        assert!(matches!(ok("writeFile", &[s(&path), s("中文\r\n🦀")]), Value::Nil));
        assert_eq!(ok("readFile", &[s(&path)]).as_str(), Some("中文\r\n🦀"));
        assert_eq!(std::fs::read(&path).unwrap(), "中文\r\n🦀".as_bytes());
        assert!(matches!(ok("writeFile", &[s(&path), s("a")]), Value::Nil));
        assert!(matches!(ok("appendFile", &[s(&path), s("中")]), Value::Nil));
        assert_eq!(ok("readFile", &[s(&path)]).as_str(), Some("a中"));
        std::fs::remove_file(&path).unwrap();
        ok("appendFile", &[s(&path), s("created")]);
        assert_eq!(ok("readFile", &[s(&path)]).as_str(), Some("created"));
        std::fs::write(&invalid, [0xff, 0xfe]).unwrap();
        assert_eq!(msg("readFile", &[s(&invalid)]), format!("无法读取：{invalid}（不是合法的 UTF-8 编码）"));
        let missing = format!("{dir}/missing-parent/file.txt");
        for (name, args, text) in [
            ("readFile", vec![s(&missing)], format!("无法读取：{missing}")),
            ("writeFile", vec![s(&missing), s("x")], format!("无法写入：{missing}")),
            ("appendFile", vec![s(&missing), s("x")], format!("无法追加：{missing}")),
        ] {
            let e = super::call(name, &args, Span::new(9, 2)).unwrap_err();
            assert_eq!(e.class_name(), "IOError");
            assert_eq!(e.message(), text);
            assert_eq!(e.span(), Some(Span::new(9, 2)));
            assert_eq!(cls(name, &[i(1)]), "TypeError");
        }
        for name in ["writeFile", "appendFile"] {
            assert_eq!(cls(name, &[s(&path), i(42)]), "TypeError");
        }
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(invalid).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn v11_range_two_args_and_extreme_capacity() {
        assert_eq!(ok("range", &[i(-2), i(2)]).to_string(), "[-2, -1, 0, 1]");
        assert_eq!(ok("range", &[i(2), i(2)]).to_string(), "[]");
        assert_eq!(ok("range", &[i(3), i(-2)]).to_string(), "[]");
        assert_eq!(ok("range", &[i(i64::MAX - 1), i(i64::MAX)]).to_string(), "[9223372036854775806]");
        assert_eq!(cls("range", &[i(i64::MIN), i(i64::MAX)]), "OverflowError");
        assert_eq!(cls("range", &[i(0), s("x")]), "TypeError");
        assert_eq!(msg("range", &[i(0), i(1), i(2)]), "函数 range 期待 2 个参数，得到 3");
    }

    #[test]
    fn v11_string_scalar_operations() {
        assert_eq!(ok("indexOf", &[s("🦀"), s("中a🦀中")]).to_string(), "2");
        assert_eq!(ok("indexOf", &[s(""), s("中")]).to_string(), "0");
        assert_eq!(ok("indexOf", &[s("x"), s("中")]).to_string(), "-1");
        assert_eq!(ok("endsWith", &[s("🦀"), s("中🦀")]).to_string(), "true");
        assert_eq!(ok("endsWith", &[s(""), s("")]).to_string(), "true");
        assert_eq!(ok("endsWith", &[s("中"), s("中🦀")]).to_string(), "false");
        assert_eq!(ok("substring", &[i(1), i(3), s("中a🦀尾")]).to_string(), "a🦀");
        assert_eq!(ok("substring", &[i(-1), i(99), s("中🦀")]).to_string(), "中🦀");
        assert_eq!(ok("substring", &[i(3), i(1), s("abc")]).to_string(), "");
        assert_eq!(ok("substring", &[i(i64::MAX), i(i64::MAX), s("中")]).to_string(), "");
    }

    #[test]
    fn v11_padding_unicode_and_validation() {
        assert_eq!(ok("padEnd", &[i(6), s("中🦀"), s("a")]).to_string(), "a中🦀中🦀中");
        assert_eq!(ok("padStart", &[i(4), s("中🦀"), s("ab")]).to_string(), "中🦀ab");
        assert_eq!(ok("padEnd", &[i(-2), s("x"), s("中")]).to_string(), "中");
        assert_eq!(ok("padStart", &[i(1), s("x"), s("中文")]).to_string(), "中文");
        for name in ["padEnd", "padStart"] {
            assert_eq!(msg(name, &[i(0), s(""), s("abc")]), "填充串不能为空");
            assert_eq!(cls(name, &[i(i64::MAX), s("🦀"), s("")]), "OverflowError");
        }
    }

    #[test]
    fn v11_unicode_codepoints() {
        for (text, code) in [("A", 65), ("中", 0x4e2d), ("🦀", 0x1f980), ("\0", 0), ("\u{10ffff}", 0x10ffff)] {
            assert_eq!(ok("ord", &[s(text)]).as_int(), Some(code));
            assert_eq!(ok("chr", &[i(code)]).as_str(), Some(text));
        }
        assert_eq!(msg("ord", &[s("")]), "ord 的参数必须是单个字符（Unicode 标量数 0）");
        assert_eq!(msg("ord", &[s("abc")]), "ord 的参数必须是单个字符（Unicode 标量数 3）");
        for n in [-1, 0xd800, 0xdfff, 0x110000, i64::MAX] {
            assert_eq!(msg("chr", &[i(n)]), format!("chr 的参数不是合法的 Unicode 码点：{n}"));
        }
    }

    #[test]
    fn v11_transcendentals_ieee_and_widening() {
        assert_eq!(ok("sin", &[i(0)]).as_float(), Some(0.0));
        assert_eq!(ok("cos", &[i(0)]).as_float(), Some(1.0));
        assert_eq!(ok("log", &[i(1)]).as_float(), Some(0.0));
        assert_eq!(ok("exp", &[i(0)]).as_float(), Some(1.0));
        assert_eq!(ok("log", &[i(0)]).as_float(), Some(f64::NEG_INFINITY));
        assert!(ok("log", &[i(-1)]).as_float().unwrap().is_nan());
        assert_eq!(ok("exp", &[i(1000)]).as_float(), Some(f64::INFINITY));
        for name in ["sin", "cos"] {
            for x in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
                assert!(ok(name, &[f(x)]).as_float().unwrap().is_nan());
            }
        }
    }

    #[test]
    fn v11_contains_uses_equality_and_cycles() {
        assert_eq!(ok("contains", &[i(1), arr(vec![f(1.0)])]).to_string(), "true");
        assert_eq!(ok("contains", &[f(f64::NAN), arr(vec![f(f64::NAN)])]).to_string(), "false");
        assert_eq!(ok("contains", &[arr(vec![i(1)]), arr(vec![arr(vec![i(1)])])]).to_string(), "true");
        assert_eq!(ok("contains", &[i(1), arr(vec![])]).to_string(), "false");
        let a = arr(vec![]);
        let b = arr(vec![]);
        a.as_array().unwrap().borrow_mut().push(a.clone());
        b.as_array().unwrap().borrow_mut().push(b.clone());
        assert_eq!(ok("contains", &[a.clone(), arr(vec![b.clone()])]).to_string(), "true");
        a.as_array().unwrap().borrow_mut().clear();
        b.as_array().unwrap().borrow_mut().clear();
        assert_eq!(cls("contains", &[s("a"), s("abc")]), "TypeError");
    }

    #[test]
    fn v11_new_builtin_errors_have_type_and_span() {
        let cases = [
            ("indexOf", vec![i(1), s("x")]), ("endsWith", vec![s("x"), i(1)]),
            ("substring", vec![f(1.0), i(2), s("x")]),
            ("padEnd", vec![i(3), i(0), s("x")]), ("padStart", vec![i(3), s("x"), i(0)]),
            ("ord", vec![i(1)]), ("chr", vec![f(65.0)]),
            ("sin", vec![Value::Bool(true)]), ("cos", vec![s("1")]),
            ("log", vec![Value::Nil]), ("exp", vec![arr(vec![])]),
            ("contains", vec![i(1), Value::Nil]),
        ];
        for (name, args) in cases {
            let e = super::call(name, &args, Span::new(8, 4)).unwrap_err();
            assert_eq!(e.class_name(), "TypeError", "{name}");
            assert_eq!(e.span(), Some(Span::new(8, 4)));
            assert_eq!(cls(name, &[]), "TypeError");
        }
    }
    use super::*;
    use crate::env::ScopeChain;
    use crate::error::R;
    use crate::span::Span;
    use crate::value::Closure;

    // ---- 辅助 -------------------------------------------------------------

    fn run(name: &str, args: &[Value]) -> R<Value> {
        super::call(name, args, Span::START)
    }
    fn ok(name: &str, args: &[Value]) -> Value {
        run(name, args).unwrap_or_else(|e| panic!("{name} 应成功，却得到 {}：{e}", e.class_name()))
    }
    fn cls(name: &str, args: &[Value]) -> &'static str {
        run(name, args).unwrap_err().class_name()
    }
    fn msg(name: &str, args: &[Value]) -> String {
        run(name, args).unwrap_err().message()
    }
    fn arr(vs: Vec<Value>) -> Value {
        Value::array(vs)
    }
    fn s(x: &str) -> Value {
        Value::string(x)
    }
    fn i(x: i64) -> Value {
        Value::Int(x)
    }
    fn f(x: f64) -> Value {
        Value::Float(x)
    }
    fn fnval() -> Value {
        Value::function(Closure::anonymous(Rc::new(ScopeChain::empty())))
    }
    fn st(fields: Vec<(&str, Value)>) -> Value {
        Value::object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }

    /// 调用高阶内置并注入 `stub` 回调（**无需完整求值器**，P3.9b 可测性要求）。
    fn hof(
        name: &str,
        args: &[Value],
        mut stub: impl FnMut(&Value, &[Value], Span) -> R<Value>,
    ) -> R<Value> {
        call_with(name, args, Span::START, &mut stub)
    }
    fn cls_hof(
        name: &str,
        args: &[Value],
        stub: impl FnMut(&Value, &[Value], Span) -> R<Value>,
    ) -> &'static str {
        hof(name, args, stub).unwrap_err().class_name()
    }
    fn msg_hof(
        name: &str,
        args: &[Value],
        stub: impl FnMut(&Value, &[Value], Span) -> R<Value>,
    ) -> String {
        hof(name, args, stub).unwrap_err().message()
    }

    /// stub 回调：`key = -x`（`int`）；fn item 可 Copy 复用。
    fn neg_int_key(_: &Value, a: &[Value], _: Span) -> R<Value> {
        Ok(i(-a[0].as_int().unwrap()))
    }

    // ---- 核心 / 数组 ------------------------------------------------------

    #[test]
    fn len_covers_array_struct_string_and_rejects() {
        assert_eq!(ok("len", &[arr(vec![i(1), i(2), i(3)])]).to_string(), "3");
        assert_eq!(ok("len", &[arr(vec![])]).to_string(), "0");
        // struct 只数数据字段（不含方法，A5）。
        assert_eq!(ok("len", &[st(vec![("a", i(1)), ("m", fnval())])]).to_string(), "1");
        // string 数 Unicode 标量。
        assert_eq!(ok("len", &[s("héllo")]).to_string(), "5");
        assert_eq!(ok("len", &[s("你好")]).to_string(), "2");
        assert_eq!(cls("len", &[i(5)]), "TypeError");
    }

    #[test]
    fn range_basic_and_negative() {
        assert_eq!(ok("range", &[i(4)]).to_string(), "[0, 1, 2, 3]");
        assert_eq!(ok("range", &[i(0)]).to_string(), "[]");
        assert_eq!(ok("range", &[i(-3)]).to_string(), "[]");
        assert_eq!(cls("range", &[s("x")]), "TypeError");
    }

    #[test]
    fn a1_push_returns_new_array_original_unchanged() {
        let xs = arr(vec![i(1), i(2)]);
        let out = ok("push", &[i(3), xs.clone()]);
        assert_eq!(out.to_string(), "[1, 2, 3]");
        assert_eq!(xs.to_string(), "[1, 2]"); // 原容器不变（A1）
        match (&out, &xs) {
            (Value::Array(a), Value::Array(b)) => assert!(!Rc::ptr_eq(a, b)),
            _ => panic!("应为 array"),
        }
        assert_eq!(cls("push", &[i(3), i(5)]), "TypeError");
    }

    #[test]
    fn pop_removes_last_and_empty_errors() {
        let xs = arr(vec![i(1), i(2), i(3)]);
        assert_eq!(ok("pop", &[xs.clone()]).to_string(), "[1, 2]");
        assert_eq!(xs.to_string(), "[1, 2, 3]"); // 原容器不变
        assert_eq!(cls("pop", &[arr(vec![])]), "IndexError");
        assert_eq!(msg("pop", &[arr(vec![])]), "下标 -1 越界（长度 0）");
        assert_eq!(cls("pop", &[i(5)]), "TypeError");
    }

    #[test]
    fn remove_at_negative_and_out_of_bounds() {
        let xs = arr(vec![i(1), i(2), i(3)]);
        assert_eq!(ok("removeAt", &[i(1), xs.clone()]).to_string(), "[1, 3]");
        assert_eq!(ok("removeAt", &[i(-1), xs.clone()]).to_string(), "[1, 2]"); // 负索引
        assert_eq!(xs.to_string(), "[1, 2, 3]");
        assert_eq!(cls("removeAt", &[i(5), xs.clone()]), "IndexError");
        assert_eq!(cls("removeAt", &[i(-5), xs.clone()]), "IndexError");
        assert_eq!(cls("removeAt", &[s("a"), xs]), "TypeError");
    }

    #[test]
    fn insert_bounds_and_new_array() {
        let xs = arr(vec![i(1), i(2)]);
        assert_eq!(ok("insert", &[i(1), i(9), xs.clone()]).to_string(), "[1, 9, 2]");
        assert_eq!(ok("insert", &[i(2), i(9), xs.clone()]).to_string(), "[1, 2, 9]"); // i == len
        assert_eq!(xs.to_string(), "[1, 2]");
        assert_eq!(cls("insert", &[i(3), i(9), xs.clone()]), "IndexError"); // i > len
        assert_eq!(msg("insert", &[i(3), i(9), xs.clone()]), "下标 3 越界（长度 2）");
        assert_eq!(cls("insert", &[i(-1), i(9), xs.clone()]), "IndexError"); // 负索引不支持
        assert_eq!(msg("insert", &[i(-1), i(9), xs]), "下标 -1 越界（长度 2）"); // idx = 实参原值
    }

    #[test]
    fn swap_supports_negative_and_errors() {
        let xs = arr(vec![i(1), i(2), i(3)]);
        assert_eq!(ok("swap", &[i(0), i(1), xs.clone()]).to_string(), "[2, 1, 3]");
        assert_eq!(ok("swap", &[i(-1), i(0), xs.clone()]).to_string(), "[3, 2, 1]");
        assert_eq!(xs.to_string(), "[1, 2, 3]");
        assert_eq!(cls("swap", &[i(0), i(5), xs]), "IndexError");
    }

    #[test]
    fn slice_clamps_and_empty() {
        let xs = arr(vec![i(1), i(2), i(3), i(4)]);
        assert_eq!(ok("slice", &[i(1), i(3), xs.clone()]).to_string(), "[2, 3]");
        assert_eq!(ok("slice", &[i(-5), i(99), xs.clone()]).to_string(), "[1, 2, 3, 4]"); // 夹取
        assert_eq!(ok("slice", &[i(2), i(2), xs.clone()]).to_string(), "[]");
        assert_eq!(ok("slice", &[i(3), i(1), xs.clone()]).to_string(), "[]"); // from >= to
        assert_eq!(xs.to_string(), "[1, 2, 3, 4]");
        assert_eq!(cls("slice", &[i(0), i(1), i(5)]), "TypeError");
    }

    #[test]
    fn min_max_total_order_and_empty() {
        assert_eq!(ok("min", &[arr(vec![i(3), i(1), i(2)])]).to_string(), "1");
        assert_eq!(ok("max", &[arr(vec![i(3), i(1), i(2)])]).to_string(), "3");
        // int / float 混合：按数学精确值（§4.5.7）。
        assert_eq!(ok("min", &[arr(vec![i(3), f(1.5), i(2)])]).to_string(), "1.5");
        // string：UTF-8 字节序（§4.2）。
        assert_eq!(ok("min", &[arr(vec![s("b"), s("a"), s("c")])]).to_string(), "a");
        // 全序：NaN 排最后（§4.5.6）。
        assert_eq!(ok("max", &[arr(vec![f(1.0), f(f64::NAN), f(2.0)])]).to_string(), "nan");
        assert_eq!(ok("min", &[arr(vec![f(f64::NAN), f(1.0)])]).to_string(), "1.0");
        // 空 → ValueError（§8.1 补钉：`空数组没有极值（{func}）`）。
        assert_eq!(cls("min", &[arr(vec![])]), "ValueError");
        assert_eq!(cls("max", &[arr(vec![])]), "ValueError");
        assert_eq!(msg("min", &[arr(vec![])]), "空数组没有极值（min）");
        assert_eq!(msg("max", &[arr(vec![])]), "空数组没有极值（max）");
        // 类型不一致 → TypeError。
        assert_eq!(cls("min", &[arr(vec![i(1), s("a")])]), "TypeError");
        assert_eq!(cls("max", &[arr(vec![Value::Bool(true), Value::Bool(false)])]), "TypeError");
    }

    #[test]
    fn sum_int_float_and_overflow() {
        assert!(matches!(ok("sum", &[arr(vec![i(1), i(2), i(3)])]), Value::Int(6)));
        assert_eq!(ok("sum", &[arr(vec![i(1), i(2), i(3)])]).to_string(), "6");
        assert!(matches!(ok("sum", &[arr(vec![i(1), f(2.5)])]), Value::Float(_)));
        assert_eq!(ok("sum", &[arr(vec![i(1), f(2.5)])]).to_string(), "3.5");
        assert_eq!(ok("sum", &[arr(vec![])]).to_string(), "0"); // 空 → int 0
        assert_eq!(cls("sum", &[arr(vec![i(i64::MAX), i(1)])]), "OverflowError");
        assert_eq!(cls("sum", &[arr(vec![i(1), s("a")])]), "TypeError");
    }

    #[test]
    fn sort_stable_total_order_and_type_error() {
        assert_eq!(ok("sort", &[arr(vec![i(3), i(1), i(2), i(1)])]).to_string(), "[1, 1, 2, 3]");
        // 全序：-inf < 有限 < +inf < NaN（§4.5.6）。
        let sorted = ok(
            "sort",
            &[arr(vec![
                f(f64::NAN),
                f(f64::INFINITY),
                f(f64::NEG_INFINITY),
                f(1.0),
                f(-1.0),
                f(0.0),
            ])],
        );
        assert_eq!(sorted.to_string(), "[-inf, -1.0, 0.0, 1.0, inf, nan]");
        // 混合数值：按精确值（§4.5.7）。
        assert_eq!(ok("sort", &[arr(vec![i(3), f(1.5), i(2)])]).to_string(), "[1.5, 2, 3]");
        // 大整数精确比较：9007199254740993 > 9007199254740992.0（加宽会误判相等）。
        assert_eq!(
            ok("sort", &[arr(vec![f(9007199254740992.0), i(9007199254740993)])]).to_string(),
            "[9007199254740992.0, 9007199254740993]"
        );
        assert_eq!(ok("sort", &[arr(vec![])]).to_string(), "[]");
        // 原容器不变。
        let xs = arr(vec![i(3), i(1)]);
        assert_eq!(ok("sort", &[xs.clone()]).to_string(), "[1, 3]");
        assert_eq!(xs.to_string(), "[3, 1]");
        // 类型不一致 → TypeError。
        assert_eq!(cls("sort", &[arr(vec![i(1), s("a")])]), "TypeError");
    }

    #[test]
    fn sort_is_stable() {
        // `-0.0` 与 `0.0` 在全序下相等（`partial_cmp == Equal`）但**可区分**（符号位），
        // 故等值元素的相对次序可观测 —— 稳定排序须保持输入序。
        assert_eq!(ok("sort", &[arr(vec![f(-0.0), f(0.0)])]).to_string(), "[-0.0, 0.0]");
        assert_eq!(ok("sort", &[arr(vec![f(0.0), f(-0.0)])]).to_string(), "[0.0, -0.0]");
    }

    #[test]
    fn take_drop_clamp() {
        let xs = arr(vec![i(1), i(2), i(3)]);
        assert_eq!(ok("take", &[i(2), xs.clone()]).to_string(), "[1, 2]");
        assert_eq!(ok("take", &[i(9), xs.clone()]).to_string(), "[1, 2, 3]");
        assert_eq!(ok("take", &[i(-1), xs.clone()]).to_string(), "[]");
        assert_eq!(ok("drop", &[i(1), xs.clone()]).to_string(), "[2, 3]");
        assert_eq!(ok("drop", &[i(0), xs.clone()]).to_string(), "[1, 2, 3]");
        assert_eq!(ok("drop", &[i(9), xs.clone()]).to_string(), "[]");
        assert_eq!(xs.to_string(), "[1, 2, 3]");
        assert_eq!(cls("take", &[s("a"), xs.clone()]), "TypeError");
        assert_eq!(cls("drop", &[s("a"), xs]), "TypeError");
    }

    #[test]
    fn a1_all_array_ops_leave_original_unchanged() {
        let xs = arr(vec![i(1), i(2), i(3)]);
        let _ = ok("push", &[i(4), xs.clone()]);
        let _ = ok("pop", &[xs.clone()]);
        let _ = ok("removeAt", &[i(0), xs.clone()]);
        let _ = ok("insert", &[i(0), i(0), xs.clone()]);
        let _ = ok("swap", &[i(0), i(1), xs.clone()]);
        let _ = ok("slice", &[i(0), i(1), xs.clone()]);
        let _ = ok("sort", &[xs.clone()]);
        let _ = ok("take", &[i(1), xs.clone()]);
        let _ = ok("drop", &[i(1), xs.clone()]);
        assert_eq!(xs.to_string(), "[1, 2, 3]", "所有数组内置都不得修改原容器（A1）");
    }

    // ---- struct / 字典 ----------------------------------------------------

    #[test]
    fn a5_keys_values_entries_skip_methods() {
        let v = st(vec![("b", i(2)), ("a", i(1)), ("m", fnval())]);
        assert_eq!(ok("keys", &[v.clone()]).to_string(), "[\"a\", \"b\"]"); // 字节序升序
        assert_eq!(ok("values", &[v.clone()]).to_string(), "[1, 2]");
        assert_eq!(ok("entries", &[v.clone()]).to_string(), "[[\"a\", 1], [\"b\", 2]]");
        assert_eq!(ok("has", &[s("a"), v.clone()]).to_string(), "true");
        assert_eq!(ok("has", &[s("m"), v.clone()]).to_string(), "false"); // 方法不算数据字段
        assert_eq!(ok("has", &[s("z"), v.clone()]).to_string(), "false");
        assert_eq!(ok("len", &[v]).to_string(), "2");
    }

    #[test]
    fn del_returns_new_struct_and_missing_field() {
        let v = st(vec![("a", i(1)), ("b", i(2))]);
        let out = ok("del", &[s("a"), v.clone()]);
        assert_eq!(out.to_string(), "{b: 2}");
        assert_eq!(v.to_string(), "{a: 1, b: 2}"); // 原 struct 不变（A1）
        match (&out, &v) {
            (Value::Struct(a), Value::Struct(b)) => assert!(!Rc::ptr_eq(a, b)),
            _ => panic!("应为 struct"),
        }
        assert_eq!(cls("del", &[s("z"), v.clone()]), "FieldError");
        assert_eq!(msg("del", &[s("z"), v.clone()]), "结构体没有字段 'z'");
        // §4.5.9 补钉：`del` 仅作用于**数据字段**；方法字段视为缺失 → FieldError。
        let with_method = st(vec![("a", i(1)), ("m", fnval())]);
        assert_eq!(cls("del", &[s("m"), with_method.clone()]), "FieldError");
        assert_eq!(msg("del", &[s("m"), with_method.clone()]), "结构体没有字段 'm'");
        assert_eq!(ok("del", &[s("a"), with_method]).to_string(), "{}"); // 数据字段可删
    }

    /// §4.5.9 不变量：**`del(k, s)` 成功 ⟺ `has(k, s) == true`**（对数据字段 / 方法字段 / 缺失键逐例验证）。
    #[test]
    fn del_succeeds_iff_has_is_true() {
        let v = st(vec![("a", i(1)), ("m", fnval())]);
        for k in ["a", "m", "z"] {
            let has = ok("has", &[s(k), v.clone()]).to_string();
            let del_ok = run("del", &[s(k), v.clone()]).is_ok();
            assert_eq!(
                del_ok,
                has == "true",
                "不变量破坏：has({k})={has}, del({k}) 成功={del_ok}"
            );
        }
    }

    #[test]
    fn struct_ops_require_struct() {
        assert_eq!(cls("keys", &[i(5)]), "TypeError");
        assert_eq!(cls("values", &[arr(vec![])]), "TypeError");
        assert_eq!(cls("entries", &[s("x")]), "TypeError");
        assert_eq!(cls("has", &[i(1), i(5)]), "TypeError");
        assert_eq!(cls("has", &[s("k"), i(5)]), "TypeError");
        assert_eq!(cls("del", &[s("k"), i(5)]), "TypeError");
    }

    // ---- 字符串 -----------------------------------------------------------

    #[test]
    fn split_join_and_type_errors() {
        assert_eq!(ok("split", &[s(","), s("a,b,c")]).to_string(), "[\"a\", \"b\", \"c\"]");
        assert_eq!(ok("split", &[s(""), s("ab")]).to_string(), "[\"a\", \"b\"]"); // 空分隔 → 按字符
        assert_eq!(ok("split", &[s(""), s("")]).to_string(), "[]");
        assert_eq!(ok("split", &[s(","), s("")]).to_string(), "[\"\"]");
        assert_eq!(ok("join", &[s("-"), arr(vec![s("a"), s("b")])]).to_string(), "a-b");
        assert_eq!(ok("join", &[s("-"), arr(vec![])]).to_string(), "");
        assert_eq!(cls("join", &[s("-"), arr(vec![i(1)])]), "TypeError"); // 元素须 string
        assert_eq!(cls("split", &[i(1), s("a")]), "TypeError");
    }

    #[test]
    fn trim_upper_lower_replace_repeat_starts_with() {
        assert_eq!(ok("trim", &[s("  hi \n\t")]).to_string(), "hi");
        assert_eq!(ok("upper", &[s("aBc")]).to_string(), "ABC");
        assert_eq!(ok("lower", &[s("AbC")]).to_string(), "abc");
        // ASCII-only：非 ASCII 不变。
        assert_eq!(ok("upper", &[s("é")]).to_string(), "é");
        assert_eq!(ok("replace", &[s("a"), s("X"), s("banana")]).to_string(), "bXnXnX");
        assert_eq!(ok("repeat", &[i(3), s("ab")]).to_string(), "ababab");
        assert_eq!(ok("repeat", &[i(0), s("ab")]).to_string(), "");
        assert_eq!(ok("repeat", &[i(-2), s("ab")]).to_string(), "");
        assert_eq!(ok("startsWith", &[s("ba"), s("banana")]).to_string(), "true");
        assert_eq!(ok("startsWith", &[s("na"), s("banana")]).to_string(), "false");
        assert_eq!(cls("trim", &[i(1)]), "TypeError");
        assert_eq!(cls("upper", &[i(1)]), "TypeError");
        assert_eq!(cls("lower", &[i(1)]), "TypeError");
        assert_eq!(cls("replace", &[i(1), s("a"), s("b")]), "TypeError");
        assert_eq!(cls("repeat", &[s("a"), s("b")]), "TypeError");
        assert_eq!(cls("startsWith", &[i(1), s("b")]), "TypeError");
    }

    /// bug-20260927-03 回归：`repeat(n, s)` 的 `len * n` 落在 `(isize::MAX, usize::MAX]`
    /// 时**不得**触发 `str::repeat` 的 `capacity overflow` panic（进程崩溃）；
    /// 须报受控 `OverflowError`（`容量溢出：所需容量超出可分配上限`，v1.1 补钉）。
    #[test]
    fn repeat_overflow_is_controlled_overflow_error() {
        // 复现输入（`2 * 2^62 = 2^63 > isize::MAX`，但 `usize` 乘法不溢出）。
        let n_bad = 4_611_686_018_427_387_904i64;
        assert_eq!(cls("repeat", &[i(n_bad), s("ab")]), "OverflowError");
        assert_eq!(
            msg("repeat", &[i(n_bad), s("ab")]),
            "容量溢出：所需容量超出可分配上限"
        );
        // `usize` 乘法本身溢出 → 仍为受控 OverflowError。
        assert_eq!(cls("repeat", &[i(i64::MAX), s("abc")]), "OverflowError");
        assert_eq!(msg("repeat", &[i(i64::MAX), s("abc")]), "容量溢出：所需容量超出可分配上限");
        // 空串 / 非正 n / 正常路径不受影响。
        assert_eq!(ok("repeat", &[i(n_bad), s("")]).to_string(), "");
        assert_eq!(ok("repeat", &[i(3), s("ab")]).to_string(), "ababab");
        assert_eq!(ok("repeat", &[i(0), s("ab")]).to_string(), "");
        assert_eq!(ok("repeat", &[i(-2), s("ab")]).to_string(), "");
    }

    /// bug-20260927-04 回归（ADR [2026-09-27 21:10]）：`range` 超大 `n` 不得 panic，
    /// 须报容量溢出的受控 `OverflowError`；正常 / 非正路径不变。
    #[test]
    fn range_huge_n_is_controlled_capacity_overflow_error() {
        let n_bad = 4_611_686_018_427_387_904i64; // 2^62（×16B = 2^66 > isize::MAX）
        assert_eq!(cls("range", &[i(n_bad)]), "OverflowError");
        assert_eq!(msg("range", &[i(n_bad)]), "容量溢出：所需容量超出可分配上限");
        assert_eq!(cls("range", &[i(i64::MAX)]), "OverflowError");
        assert_eq!(ok("range", &[i(4)]).to_string(), "[0, 1, 2, 3]");
        assert_eq!(ok("range", &[i(0)]).to_string(), "[]");
        assert_eq!(ok("range", &[i(-3)]).to_string(), "[]");
    }

    // ---- 数学 -------------------------------------------------------------

    #[test]
    fn abs_same_type_never_widens() {
        assert!(matches!(ok("abs", &[i(-3)]), Value::Int(3)));
        assert!(matches!(ok("abs", &[f(-3.0)]), Value::Float(x) if x == 3.0));
        assert_eq!(ok("abs", &[i(-3)]).to_string(), "3");
        assert_eq!(ok("abs", &[f(-3.0)]).to_string(), "3.0");
        assert_eq!(ok("abs", &[f(-0.0)]).to_string(), "0.0");
        assert_eq!(cls("abs", &[i(i64::MIN)]), "OverflowError");
        assert_eq!(cls("abs", &[s("x")]), "TypeError");
    }

    #[test]
    fn floor_ceil_round_widen_and_banker() {
        // int 实参按 as_f64 加宽（§10.7）；返回 int。
        assert_eq!(ok("floor", &[i(3)]).to_string(), "3"); // floor(3) == floor(3.0)
        assert_eq!(ok("floor", &[f(3.7)]).to_string(), "3");
        assert_eq!(ok("floor", &[f(-3.2)]).to_string(), "-4");
        assert_eq!(ok("ceil", &[f(3.2)]).to_string(), "4");
        assert_eq!(ok("ceil", &[i(3)]).to_string(), "3");
        // 银行家舍入（四舍六入五成双）。
        assert_eq!(ok("round", &[f(2.5)]).to_string(), "2");
        assert_eq!(ok("round", &[f(3.5)]).to_string(), "4");
        assert_eq!(ok("round", &[f(-2.5)]).to_string(), "-2");
        assert_eq!(ok("round", &[f(0.5)]).to_string(), "0");
        assert_eq!(ok("round", &[f(2.4)]).to_string(), "2");
        assert_eq!(ok("round", &[i(3)]).to_string(), "3");
        assert_eq!(cls("floor", &[s("x")]), "TypeError");
        assert_eq!(cls("ceil", &[arr(vec![])]), "TypeError");
        assert_eq!(cls("round", &[Value::Nil]), "TypeError");
        // §10.7 补钉：`NaN` / `±Inf` / 超界复用 `int(float)` 口径（§4.5.7）。
        for name in ["floor", "ceil", "round"] {
            assert_eq!(cls(name, &[f(f64::NAN)]), "ValueError", "{name}(NaN)");
            assert_eq!(msg(name, &[f(f64::NAN)]), "无法把 float 转换为 int（'nan'）", "{name}(NaN)");
            assert_eq!(cls(name, &[f(f64::INFINITY)]), "OverflowError", "{name}(+inf)");
            assert_eq!(cls(name, &[f(f64::NEG_INFINITY)]), "OverflowError", "{name}(-inf)");
            assert_eq!(cls(name, &[f(1e30)]), "OverflowError", "{name}(超 i64)");
            assert_eq!(cls(name, &[f(-1e30)]), "OverflowError", "{name}(超 i64 负)");
        }
    }

    #[test]
    fn sqrt_pow_and_div() {
        assert_eq!(ok("sqrt", &[i(4)]).to_string(), "2.0"); // int 加宽
        assert_eq!(ok("sqrt", &[f(4.0)]).to_string(), "2.0");
        assert_eq!(ok("sqrt", &[f(-1.0)]).to_string(), "nan"); // f < 0 → NaN
        assert_eq!(ok("pow", &[i(2), i(10)]).to_string(), "1024.0");
        assert_eq!(ok("pow", &[f(2.0), f(0.5)]).to_string(), "1.4142135623730951");
        // div：向下取整，符号随数学地板。
        assert_eq!(ok("div", &[i(7), i(2)]).to_string(), "3");
        assert_eq!(ok("div", &[i(-7), i(2)]).to_string(), "-4");
        assert_eq!(ok("div", &[i(7), i(-2)]).to_string(), "-4");
        assert_eq!(ok("div", &[i(-7), i(-2)]).to_string(), "3");
        assert_eq!(cls("div", &[i(1), i(0)]), "ZeroDivisionError");
        assert_eq!(msg("div", &[i(1), i(0)]), "除以零");
        assert_eq!(cls("div", &[i(i64::MIN), i(-1)]), "OverflowError");
        assert_eq!(cls("div", &[f(1.0), i(2)]), "TypeError"); // 两参须 int
        assert_eq!(cls("sqrt", &[s("x")]), "TypeError");
        assert_eq!(cls("pow", &[s("a"), i(2)]), "TypeError");
    }

    // ---- 随机 -------------------------------------------------------------

    #[test]
    fn rand_seed_deterministic_and_rand_int() {
        assert_eq!(ok("seed", &[i(42)]).to_string(), "nil");
        let a = ok("rand", &[]);
        let b = ok("rand", &[]);
        assert_eq!(ok("seed", &[i(42)]).to_string(), "nil");
        let c = ok("rand", &[]);
        assert_eq!(a.to_string(), c.to_string()); // 同种子 → 同序列
        assert_ne!(a.to_string(), b.to_string());
        match a {
            Value::Float(x) => assert!((0.0..1.0).contains(&x), "rand 须在 [0,1)，得到 {x}"),
            _ => panic!("rand 应返回 float"),
        }
        for _ in 0..32 {
            match ok("randInt", &[i(3), i(7)]) {
                Value::Int(v) => assert!((3..7).contains(&v), "randInt 须在 [3,7)，得到 {v}"),
                _ => panic!("randInt 应返回 int"),
            }
        }
        // randInt(i64::MIN, i64::MAX) 不应溢出。
        assert!(matches!(ok("randInt", &[i(i64::MIN), i(i64::MAX)]), Value::Int(_)));
        assert_eq!(cls("randInt", &[i(5), i(5)]), "ValueError");
        assert_eq!(cls("randInt", &[i(7), i(3)]), "ValueError");
        assert_eq!(msg("randInt", &[i(5), i(5)]), "区间非法：5 >= 5");
        assert_eq!(msg("randInt", &[i(7), i(3)]), "区间非法：7 >= 3");
        assert_eq!(msg("randInt", &[i(-1), i(-4)]), "区间非法：-1 >= -4");
        assert_eq!(cls("randInt", &[s("a"), i(3)]), "TypeError");
        assert_eq!(cls("rand", &[i(1)]), "TypeError"); // 0 参
        assert_eq!(cls("seed", &[]), "TypeError"); // 1 参
        assert_eq!(cls("seed", &[s("a")]), "TypeError");
    }

    // ---- 转换 / 类型 ------------------------------------------------------

    #[test]
    fn int_conversion_boundaries() {
        assert_eq!(ok("int", &[i(5)]).to_string(), "5");
        assert_eq!(ok("int", &[f(2.9)]).to_string(), "2"); // 向零截断
        assert_eq!(ok("int", &[f(-2.9)]).to_string(), "-2"); // 向零，非向下取整
        assert_eq!(ok("int", &[Value::Bool(true)]).to_string(), "1");
        assert_eq!(ok("int", &[Value::Bool(false)]).to_string(), "0");
        assert_eq!(ok("int", &[s("42")]).to_string(), "42");
        assert_eq!(ok("int", &[s(" 7 ")]).to_string(), "7");
        // 极窄边界（§4.5.7）。
        assert_eq!(cls("int", &[f(f64::NAN)]), "ValueError");
        assert_eq!(cls("int", &[f(f64::INFINITY)]), "OverflowError");
        assert_eq!(cls("int", &[f(f64::NEG_INFINITY)]), "OverflowError");
        assert_eq!(cls("int", &[f(1e30)]), "OverflowError");
        assert_eq!(msg("int", &[f(f64::NAN)]), "无法把 float 转换为 int（'nan'）");
        assert_eq!(cls("int", &[s("abc")]), "ValueError");
        assert_eq!(msg("int", &[s("abc")]), "无法把 string 转换为 int（'abc'）");
        assert_eq!(cls("int", &[Value::Nil]), "TypeError");
        assert_eq!(cls("int", &[arr(vec![])]), "TypeError");
    }

    #[test]
    fn float_conversion_including_specials() {
        assert_eq!(ok("float", &[i(3)]).to_string(), "3.0");
        assert_eq!(ok("float", &[f(1.5)]).to_string(), "1.5");
        assert_eq!(ok("float", &[Value::Bool(true)]).to_string(), "1.0");
        assert_eq!(ok("float", &[s("1.5")]).to_string(), "1.5");
        assert_eq!(ok("float", &[s("inf")]).to_string(), "inf");
        assert_eq!(ok("float", &[s("-inf")]).to_string(), "-inf");
        assert_eq!(ok("float", &[s("nan")]).to_string(), "nan");
        assert_eq!(cls("float", &[s("x")]), "ValueError");
        assert_eq!(cls("float", &[arr(vec![])]), "TypeError");
    }

    #[test]
    fn str_and_type() {
        assert_eq!(ok("str", &[i(1)]).to_string(), "1");
        assert_eq!(ok("str", &[f(1.0)]).to_string(), "1.0");
        assert_eq!(ok("str", &[arr(vec![i(1), i(2)])]).to_string(), "[1, 2]");
        assert_eq!(ok("str", &[s("hi")]).to_string(), "hi"); // 顶层字符串裸输出
        assert_eq!(ok("str", &[Value::Nil]).to_string(), "nil");
        assert_eq!(ok("type", &[i(1)]).to_string(), "int");
        assert_eq!(ok("type", &[f(1.0)]).to_string(), "float");
        assert_eq!(ok("type", &[s("x")]).to_string(), "string");
        assert_eq!(ok("type", &[Value::Bool(true)]).to_string(), "bool");
        assert_eq!(ok("type", &[Value::Nil]).to_string(), "nil");
        assert_eq!(ok("type", &[arr(vec![])]).to_string(), "array");
        assert_eq!(ok("type", &[st(vec![])]).to_string(), "struct");
        assert_eq!(ok("type", &[Value::struct_def("Point")]).to_string(), "struct");
        assert_eq!(ok("type", &[fnval()]).to_string(), "function");
        assert_eq!(cls("str", &[]), "TypeError");
        assert_eq!(cls("type", &[]), "TypeError");
    }

    // ---- IO ---------------------------------------------------------------

    /// 进程级输出 sink 在测试进程内共享：凡触碰 `print` / `eprint` / `;` 调试日志的用例
    /// 必须持此锁，避免并行执行时互相改写 sink、污染捕获缓冲。
    static SINK_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// 取得 sink 锁；此前用例 panic 导致的锁中毒不影响后续用例（被保护的是原子量 / 缓冲）。
    fn sink_guard() -> std::sync::MutexGuard<'static, ()> {
        SINK_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 把进程级输出 sink 复位为默认（stdout）并清空捕获缓冲。
    fn reset_sink() {
        set_stdout_to_stderr(false);
        take_captured_stdout();
    }

    /// 同进程内 `test_runner` 的单测会调用 `set_stdout_to_stderr`（`src/test_runner.rs::run`），
    /// 与本模块用例并行时可能改写 sink。故：仅在“全程 sink 仍是本用例设定状态”时接受结果，
    /// 否则整段重跑（有界）。`lfz test` 的 setter 只会置 `Stdout` / `Stderr`、不会置回
    /// `Capture`，因此场景结尾仍为 `Capture` 即证明期间未被改写。
    fn retry_undisturbed(mut scenario: impl FnMut() -> Result<(), String>) {
        let mut last = String::new();
        for _ in 0..64 {
            reset_sink();
            match scenario() {
                Ok(()) => return,
                Err(e) => last = e,
            }
        }
        panic!("sink 用例持续被同进程其它用例改写：{last}");
    }

    #[test]
    fn print_eprint_return_nil() {
        let _g = sink_guard();
        reset_sink();
        assert_eq!(ok("print", &[s("a"), i(1)]).to_string(), "nil");
        assert_eq!(ok("print", &[]).to_string(), "nil");
        assert_eq!(ok("eprint", &[s("e")]).to_string(), "nil");
        assert_eq!(ok("eprint", &[]).to_string(), "nil");
    }

    #[test]
    fn capture_collects_print_lines_only() {
        let _g = sink_guard();
        retry_undisturbed(|| {
            set_stdout_capture(true);
            ok("print", &[s("a"), i(1)]);
            ok("print", &[]);
            // `eprint` 恒走 stderr；`;` 调试日志在 `--json` 语义下也走 stderr —— 均不进捕获缓冲。
            ok("eprint", &[s("e")]);
            write_debug("f.(top).x: 1\n", Span::START).unwrap();
            let bytes = take_captured_stdout();
            if stdout_sink() != StdoutSink::Capture {
                return Err("捕获期间 sink 被并发改写".to_string());
            }
            if bytes != b"a 1\n\n" {
                return Err(format!("捕获内容不符（应只含 print 行）：{bytes:?}"));
            }
            // 取走即清空：第二次返回空。
            if !take_captured_stdout().is_empty() {
                return Err("`take_captured_stdout` 未清空缓冲".to_string());
            }
            Ok(())
        });
    }

    #[test]
    fn capture_and_stderr_targets_are_mutually_exclusive() {
        let _g = sink_guard();
        retry_undisturbed(|| {
            if stdout_sink() != StdoutSink::Stdout {
                return Err("默认 sink 应为 stdout".to_string());
            }
            set_stdout_capture(true);
            if stdout_sink() != StdoutSink::Capture {
                return Err("capture(true) 未生效".to_string());
            }
            ok("print", &[s("cap")]);
            // `set_stdout_to_stderr(true)` 覆盖 capture：此后的 `print` 不再进缓冲。
            set_stdout_to_stderr(true);
            if stdout_sink() != StdoutSink::Stderr {
                return Err("stderr(true) 未覆盖 capture".to_string());
            }
            ok("print", &[s("err")]);
            let got = take_captured_stdout();
            if got != b"cap\n" {
                return Err(format!("stderr 态仍写入缓冲 / 丢行：{got:?}"));
            }
            // 再开 capture 覆盖 stderr：`print` 回到缓冲。
            set_stdout_capture(true);
            ok("print", &[s("cap2")]);
            let got = take_captured_stdout();
            if stdout_sink() != StdoutSink::Capture {
                return Err("capture(true) 未覆盖 stderr".to_string());
            }
            if got != b"cap2\n" {
                return Err(format!("capture 覆盖后未收行：{got:?}"));
            }
            // 关闭 capture → 回默认 stdout。
            set_stdout_capture(false);
            if stdout_sink() != StdoutSink::Stdout {
                return Err("capture(false) 未回到默认 stdout".to_string());
            }
            ok("print", &[s("out")]);
            if !take_captured_stdout().is_empty() {
                return Err("capture 关闭后仍进缓冲".to_string());
            }
            Ok(())
        });
    }

    #[test]
    fn capture_routes_debug_logs_and_input_prompt_to_stderr() {
        let _g = sink_guard();
        retry_undisturbed(|| {
            if prompt_goes_to_stderr() {
                return Err("默认：`input` 提示应写 stdout".to_string());
            }
            set_stdout_to_stderr(true);
            if !prompt_goes_to_stderr() {
                return Err("`--json`：提示应与 print 同去 stderr".to_string());
            }
            set_stdout_capture(true);
            if !prompt_goes_to_stderr() {
                return Err("捕获模式：提示不走缓冲、应写 stderr".to_string());
            }
            // `;` 调试日志同 `--json` 语义（§31）：stderr，不进缓冲。
            write_debug("g.(top).y: 2\n", Span::START).unwrap();
            let bytes = take_captured_stdout();
            if stdout_sink() != StdoutSink::Capture {
                return Err("捕获期间 sink 被并发改写".to_string());
            }
            if !bytes.is_empty() {
                return Err(format!("调试日志进了捕获缓冲：{bytes:?}"));
            }
            Ok(())
        });
    }

    #[test]
    fn input_reads_line_crlf_and_eof() {
        // 正常一行 + prompt 原样写出。
        let mut out = Vec::new();
        let mut input = std::io::Cursor::new(b"hello\n".to_vec());
        assert_eq!(
            input_with(Some("P> "), &mut out, &mut input, Span::START).unwrap(),
            "hello"
        );
        assert_eq!(out, b"P> ");
        // CRLF：去掉尾 \r\n。
        let mut out = Vec::new();
        let mut input = std::io::Cursor::new(b"hi\r\n".to_vec());
        assert_eq!(
            input_with(None, &mut out, &mut input, Span::START).unwrap(),
            "hi"
        );
        // EOF → IOError。
        let mut out = Vec::new();
        let mut input = std::io::Cursor::new(Vec::new());
        let e = input_with(None, &mut out, &mut input, Span::START).unwrap_err();
        assert_eq!(e.class_name(), "IOError");
        assert_eq!(e.message(), "输入结束（EOF）");
        // 可选 prompt 的实参类型 / 个数。
        assert_eq!(cls("input", &[i(1)]), "TypeError");
        assert_eq!(cls("input", &[s("a"), s("b")]), "TypeError");
    }

    // ---- 断言 -------------------------------------------------------------

    #[test]
    fn assert_fatal_check_nonfatal_fail() {
        assert_eq!(ok("assert", &[Value::Bool(true)]).to_string(), "nil");

        let e = run("assert", &[Value::Bool(false)]).unwrap_err();
        assert_eq!(e.class_name(), "AssertionError");
        assert_eq!(e.message(), "断言失败");
        let e = run("assert", &[Value::Bool(false), s("boom")]).unwrap_err();
        assert_eq!(e.message(), "断言失败：boom");

        // check 非致命：返回 false，不产生 LzError。
        assert!(matches!(ok("check", &[Value::Bool(true)]), Value::Bool(true)));
        assert!(matches!(ok("check", &[Value::Bool(false)]), Value::Bool(false)));
        assert!(matches!(
            ok("check", &[Value::Bool(false), s("soft")]),
            Value::Bool(false)
        ));

        // fail 致命。
        let e = run("fail", &[]).unwrap_err();
        assert_eq!(e.class_name(), "AssertionError");
        assert_eq!(e.message(), "fail()");
        let e = run("fail", &[s("boom")]).unwrap_err();
        assert_eq!(e.message(), "boom");

        // cond 非 bool → TypeError（ConditionNotBool）。
        assert_eq!(cls("assert", &[i(1)]), "TypeError");
        assert_eq!(cls("check", &[i(1)]), "TypeError");
        assert_eq!(msg("assert", &[i(1)]), "条件必须是 bool，得到 int");
    }

    // ---- 调用约定 / 注册表 ------------------------------------------------

    #[test]
    fn arg_count_errors() {
        assert_eq!(msg("len", &[]), "函数 len 期待 1 个参数，得到 0");
        assert_eq!(msg("len", &[i(1), i(2)]), "函数 len 期待 1 个参数，得到 2");
        assert_eq!(msg("input", &[s("a"), s("b")]), "函数 input 期待 1 个参数，得到 2");
        assert_eq!(msg("rand", &[i(1)]), "函数 rand 期待 0 个参数，得到 1");
        assert_eq!(msg("fail", &[s("a"), s("b")]), "函数 fail 期待 1 个参数，得到 2");
        assert_eq!(cls("pow", &[i(2)]), "TypeError");
        assert_eq!(cls("slice", &[i(0), i(1)]), "TypeError");
    }

    #[test]
    fn lookup_table_names_consistency() {
        assert!(lookup("len").is_some());
        assert!(is_builtin("push"));
        assert!(!is_builtin("nope"));
        assert!(lookup("nope").is_none());
        assert_eq!(BUILTIN_NAMES.len(), 79);
        // 字母序。
        let mut sorted = BUILTIN_NAMES.to_vec();
        sorted.sort_unstable();
        assert_eq!(sorted.as_slice(), BUILTIN_NAMES);
        // 无重复。
        let mut dedup = sorted.clone();
        dedup.dedup();
        assert_eq!(dedup.len(), 79);
        // 两张表加求值器专用名字，与公开全集逐项一致。
        let mut table_names: Vec<&str> = TABLE.iter().map(|b| b.name).collect();
        table_names.extend(HOF_TABLE.iter().map(|h| h.name));
        table_names.push("forEachLine");
        table_names.push("httpRequest");
        table_names.push("exec");
        table_names.push("attempt"); // Interp特殊内置，非通用表。
        table_names.push("csvRead");
        table_names.push("csvGroupSum");
        table_names.sort_unstable();
        assert_eq!(table_names.as_slice(), BUILTIN_NAMES);
        // HOF_NAMES 与 HOF_TABLE 逐项一致。
        let hof_names: Vec<&str> = HOF_TABLE.iter().map(|h| h.name).collect();
        assert_eq!(hof_names.as_slice(), HOF_NAMES);
        // 65 个普通内置加 8 个高阶内置。
        assert_eq!(TABLE.len() + HOF_TABLE.len(), 73);
    }

    #[test]
    fn hof_names_are_registered() {
        for name in HOF_NAMES {
            assert!(lookup_hof(name).is_some(), "{name} 应已实现（高阶表，P3.9b）");
            assert!(is_builtin(name), "{name} 应为内置");
            assert!(lookup(name).is_none(), "{name} 属高阶表，不在非高阶表");
        }
        assert_eq!(HOF_NAMES.len(), 8);
    }

    #[test]
    fn unknown_builtin_call_is_name_error() {
        assert_eq!(super::call("nope", &[], Span::START).unwrap_err().class_name(), "NameError");
    }

    #[test]
    fn builtin_errors_carry_call_site_span() {
        let sp = Span::new(7, 3);
        let e = super::call("len", &[], sp).unwrap_err();
        assert_eq!(e.span(), Some(sp));
        let e = super::call("div", &[i(1), i(0)], sp).unwrap_err();
        assert_eq!(e.span(), Some(sp));
    }

    #[test]
    fn bad_argument_types_are_type_errors() {
        // 覆盖各内置的「类型不符」负例（§10.7：参数类型不符 → TypeError）。
        assert_eq!(cls("len", &[i(1)]), "TypeError");
        assert_eq!(cls("range", &[s("x")]), "TypeError");
        assert_eq!(cls("push", &[i(1), i(2)]), "TypeError");
        assert_eq!(cls("pop", &[s("x")]), "TypeError");
        assert_eq!(cls("removeAt", &[i(0), s("x")]), "TypeError");
        assert_eq!(cls("insert", &[i(0), i(1), s("x")]), "TypeError");
        assert_eq!(cls("swap", &[i(0), i(1), s("x")]), "TypeError");
        assert_eq!(cls("slice", &[i(0), i(1), s("x")]), "TypeError");
        assert_eq!(cls("min", &[s("x")]), "TypeError");
        assert_eq!(cls("max", &[i(1)]), "TypeError");
        assert_eq!(cls("sum", &[i(1)]), "TypeError");
        assert_eq!(cls("sort", &[i(1)]), "TypeError");
        assert_eq!(cls("take", &[i(1), i(2)]), "TypeError");
        assert_eq!(cls("drop", &[i(1), i(2)]), "TypeError");
        assert_eq!(cls("keys", &[i(1)]), "TypeError");
        assert_eq!(cls("values", &[i(1)]), "TypeError");
        assert_eq!(cls("entries", &[i(1)]), "TypeError");
        assert_eq!(cls("has", &[i(1), st(vec![])]), "TypeError");
        assert_eq!(cls("del", &[i(1), st(vec![])]), "TypeError");
        assert_eq!(cls("split", &[s(","), i(1)]), "TypeError");
        assert_eq!(cls("join", &[i(1), arr(vec![])]), "TypeError");
        assert_eq!(cls("trim", &[Value::Nil]), "TypeError");
        assert_eq!(cls("upper", &[Value::Bool(true)]), "TypeError");
        assert_eq!(cls("lower", &[Value::Bool(true)]), "TypeError");
        assert_eq!(cls("replace", &[s("a"), i(1), s("b")]), "TypeError");
        assert_eq!(cls("repeat", &[i(1), i(2)]), "TypeError");
        assert_eq!(cls("startsWith", &[s("a"), i(1)]), "TypeError");
        assert_eq!(cls("abs", &[Value::Nil]), "TypeError");
        assert_eq!(cls("floor", &[Value::Bool(true)]), "TypeError");
        assert_eq!(cls("ceil", &[s("x")]), "TypeError");
        assert_eq!(cls("round", &[s("x")]), "TypeError");
        assert_eq!(cls("sqrt", &[arr(vec![])]), "TypeError");
        assert_eq!(cls("pow", &[i(2), s("x")]), "TypeError");
        assert_eq!(cls("div", &[i(1), s("x")]), "TypeError");
        assert_eq!(cls("randInt", &[i(1), s("x")]), "TypeError");
        assert_eq!(cls("seed", &[Value::Bool(true)]), "TypeError");
        assert_eq!(cls("float", &[Value::Nil]), "TypeError");
        assert_eq!(cls("assert", &[Value::Nil]), "TypeError");
        assert_eq!(cls("check", &[Value::Nil]), "TypeError");
        assert_eq!(cls("fail", &[i(1)]), "TypeError");
        assert_eq!(cls("input", &[Value::Nil]), "TypeError");
    }

    // ---- 高阶内置（P3.9b，§10.7） ----------------------------------------

    #[test]
    fn hof_map_returns_new_array_and_leaves_original() {
        let xs = arr(vec![i(1), i(2), i(3)]);
        let out = hof("map", &[fnval(), xs.clone()], |_, a, _| {
            Ok(i(a[0].as_int().unwrap() * 2))
        })
        .unwrap();
        assert_eq!(out.to_string(), "[2, 4, 6]");
        assert_eq!(xs.to_string(), "[1, 2, 3]"); // 原容器不变（A1）
        match (&out, &xs) {
            (Value::Array(a), Value::Array(b)) => assert!(!Rc::ptr_eq(a, b)),
            _ => panic!("应为 array"),
        }
        // 空数组 → 空新数组（不调用回调）。
        assert_eq!(
            hof("map", &[fnval(), arr(vec![])], |_, _, _| panic!("空数组不应调用 f"))
                .unwrap()
                .to_string(),
            "[]"
        );
    }

    #[test]
    fn hof_filter_requires_bool_predicate() {
        let xs = arr(vec![i(1), i(2), i(3), i(4)]);
        let evens = hof("filter", &[fnval(), xs.clone()], |_, a, _| {
            Ok(Value::Bool(a[0].as_int().unwrap() % 2 == 0))
        })
        .unwrap();
        assert_eq!(evens.to_string(), "[2, 4]");
        assert_eq!(xs.to_string(), "[1, 2, 3, 4]"); // 原容器不变（A1）
        // 谓词返回非 bool → TypeError（ConditionNotBool，§8.1 / §10.7）。
        let e = hof("filter", &[fnval(), arr(vec![i(1)])], |_, _, _| Ok(i(1))).unwrap_err();
        assert_eq!(e.class_name(), "TypeError");
        assert_eq!(e.message(), "条件必须是 bool，得到 int");
    }

    #[test]
    fn hof_find_index_uses_snapshot_and_stops_at_first_match() {
        let original = arr(vec![i(5), i(7), i(7)]);
        let shared = original.as_array().unwrap();
        let mut seen = Vec::new();
        let found = hof("findIndex", &[fnval(), original.clone()], |_, args, _| {
            let item = args[0].as_int().unwrap();
            seen.push(item);
            shared.borrow_mut().clear();
            Ok(Value::Bool(item == 7))
        })
        .unwrap();
        assert_eq!(found.as_int(), Some(1));
        assert_eq!(seen, vec![5, 7]);
        assert!(shared.borrow().is_empty());
    }

    #[test]
    fn hof_find_index_handles_first_match_and_nil_results() {
        let first = hof("findIndex", &[fnval(), arr(vec![i(9)])], |_, _, _| {
            Ok(Value::Bool(true))
        })
        .unwrap();
        assert_eq!(first.as_int(), Some(0));
        let missing = hof("findIndex", &[fnval(), arr(vec![i(9)])], |_, _, _| {
            Ok(Value::Bool(false))
        })
        .unwrap();
        assert!(matches!(missing, Value::Nil));
        let empty = hof("findIndex", &[fnval(), arr(vec![])], |_, _, _| {
            panic!("空数组不应调用谓词")
        })
        .unwrap();
        assert!(matches!(empty, Value::Nil));
    }

    #[test]
    fn hof_find_index_preserves_callback_error_and_checks_bool() {
        let args = [fnval(), arr(vec![i(1)])];
        let non_bool = hof("findIndex", &args, |_, _, _| Ok(i(1))).unwrap_err();
        assert_eq!(non_bool.message(), "条件必须是 bool，得到 int");
        assert_eq!(non_bool.span(), Some(Span::START));
        let callback_span = Span::new(9, 4);
        let failure = hof("findIndex", &args, |_, _, _| {
            Err(crate::error::execution_limit(
                crate::error::ExecutionLimitReason::StepBudget,
                callback_span,
            ))
        })
        .unwrap_err();
        assert!(matches!(
            *failure,
            crate::error::LzError::ExecutionLimit {
                reason: crate::error::ExecutionLimitReason::StepBudget,
                span,
            } if span == callback_span
        ));
    }

    #[test]
    fn hof_reduce_folds_left_to_right() {
        // 左折叠 ((0-1)-2)-3 = -6；右折叠会得 2，故锁定求值序（B1）。
        let xs = arr(vec![i(1), i(2), i(3)]);
        let out = hof("reduce", &[fnval(), i(0), xs.clone()], |_, a, _| {
            Ok(i(a[0].as_int().unwrap() - a[1].as_int().unwrap()))
        })
        .unwrap();
        assert_eq!(out.to_string(), "-6");
        assert_eq!(xs.to_string(), "[1, 2, 3]"); // 原容器不变（A1）
        // 空数组 → 直接返回 init（不调用 f）。
        let out = hof("reduce", &[fnval(), i(7), arr(vec![])], |_, _, _| {
            panic!("空数组不应调用 f")
        })
        .unwrap();
        assert_eq!(out.to_string(), "7");
    }

    #[test]
    fn hof_sort_by_is_stable_and_uses_key() {
        // key = -x → 升序 key 即降序 x；证明使用 keyFn 结果而非元素本身。
        let xs = arr(vec![i(3), i(1), i(2)]);
        let out = hof("sortBy", &[fnval(), xs.clone()], neg_int_key).unwrap();
        assert_eq!(out.to_string(), "[3, 2, 1]");
        assert_eq!(xs.to_string(), "[3, 1, 2]"); // 原容器不变（A1）
        // 稳定性：`-0.0` 与 `0.0` 全序相等但可区分 → 须保持输入序（同 `sort` 口径）。
        let a = arr(vec![f(-0.0), f(0.0)]);
        let b = arr(vec![f(0.0), f(-0.0)]);
        assert_eq!(
            hof("sortBy", &[fnval(), a], |_, x, _| Ok(x[0].clone()))
                .unwrap()
                .to_string(),
            "[-0.0, 0.0]"
        );
        assert_eq!(
            hof("sortBy", &[fnval(), b], |_, x, _| Ok(x[0].clone()))
                .unwrap()
                .to_string(),
            "[0.0, -0.0]"
        );
        // 键不可全序 → TypeError。
        assert_eq!(
            cls_hof("sortBy", &[fnval(), arr(vec![Value::Bool(true)])], |_, x, _| Ok(x[0].clone())),
            "TypeError"
        );
    }

    #[test]
    fn hof_min_by_max_by_and_empty_value_error() {
        // key = -x：元素 3,1,2 → 键 -3,-1,-2；minBy → 3，maxBy → 1。
        let xs = arr(vec![i(3), i(1), i(2)]);
        assert_eq!(hof("minBy", &[fnval(), xs.clone()], neg_int_key).unwrap().to_string(), "3");
        assert_eq!(hof("maxBy", &[fnval(), xs.clone()], neg_int_key).unwrap().to_string(), "1");
        assert_eq!(xs.to_string(), "[3, 1, 2]"); // 原容器不变（A1）
        // 空 → ValueError，且用**新消息** `空数组没有极值（{func}）`（§8.1 / §10.7 补钉）。
        let e = hof("minBy", &[fnval(), arr(vec![])], neg_int_key).unwrap_err();
        assert_eq!(e.class_name(), "ValueError");
        assert_eq!(e.message(), "空数组没有极值（minBy）");
        let e = hof("maxBy", &[fnval(), arr(vec![])], neg_int_key).unwrap_err();
        assert_eq!(e.class_name(), "ValueError");
        assert_eq!(e.message(), "空数组没有极值（maxBy）");
    }

    #[test]
    fn hof_each_visits_all_and_returns_nil() {
        let seen = RefCell::new(Vec::new());
        let xs = arr(vec![i(1), i(2), i(3)]);
        let out = hof("each", &[fnval(), xs.clone()], |_, a, _| {
            seen.borrow_mut().push(a[0].as_int().unwrap());
            Ok(Value::Nil)
        })
        .unwrap();
        assert_eq!(out.to_string(), "nil"); // 仅副作用遍历，返回 nil
        assert_eq!(*seen.borrow(), vec![1, 2, 3]); // 左→右访问全部元素
        assert_eq!(xs.to_string(), "[1, 2, 3]"); // 原容器不变（A1）
    }

    #[test]
    fn hof_callback_type_and_arg_count_checks() {
        // 回调非函数 → TypeError（NotCallable）；**先校验**，即使容器为空也报错。
        assert_eq!(cls_hof("map", &[i(1), arr(vec![])], |_, _, _| Ok(Value::Nil)), "TypeError");
        assert_eq!(
            msg_hof("map", &[i(1), arr(vec![])], |_, _, _| Ok(Value::Nil)),
            "不可调用：int 不是函数"
        );
        // 容器非 array → TypeError。
        assert_eq!(
            cls_hof("reduce", &[fnval(), i(0), i(1)], |_, _, _| Ok(Value::Nil)),
            "TypeError"
        );
        // 参数个数（data-last：f 在前、容器在末）。
        assert_eq!(cls_hof("map", &[fnval()], |_, _, _| Ok(Value::Nil)), "TypeError");
        assert_eq!(
            msg_hof("map", &[fnval()], |_, _, _| Ok(Value::Nil)),
            "函数 map 期待 2 个参数，得到 1"
        );
        assert_eq!(
            msg_hof("reduce", &[fnval(), i(0)], |_, _, _| Ok(Value::Nil)),
            "函数 reduce 期待 3 个参数，得到 2"
        );
    }
}

// T12：无上下文调用argv为空；解释器经自身快照派发。
fn b_argv(_args: &[Value], _span: Span) -> R<Value> { Ok(Value::array(Vec::new())) }
fn b_json_parse(args: &[Value], span: Span) -> R<Value> {
    crate::json_codec::parse(need_str("jsonParse", args, 0, span)?, span)
}
fn b_json_stringify(args: &[Value], span: Span) -> R<Value> {
    crate::json_codec::stringify(&args[0], span).map(Value::string)
}

#[cfg(test)]
mod t13_join_cycle_tests {
    use super::*;

    #[test]
    fn t13_join_non_string_self_cycle_reports_type_without_reborrowing() {
        let cyclic = Value::array(Vec::new());
        cyclic.as_array().unwrap().borrow_mut().push(cyclic.clone());
        let span = Span::new(11, 5);
        let error = call("join", &[Value::string(","), cyclic.clone()], span).unwrap_err();
        assert_eq!(error.class_name(), "TypeError");
        assert!(error.message().contains("array"));
        assert_eq!(error.span(), Some(span));
        cyclic.as_array().unwrap().borrow_mut().clear();
    }
}
