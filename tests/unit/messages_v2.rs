//! v2.0.0 前端错误消息（V2-contract §8 / semantics.md §8.1）。
//!
//! 只断言**逐字符消息 + 错误类 + span/字段**；不执行 LFZ 程序。
//! 本文件归 core-dev（`tests/unit/`）。

use lfz::error::{field_enum, syntax, LzError, SyntaxMsg, TypeMsg, ValueMsg};
use lfz::span::Span;

fn syntax_msg(msg: SyntaxMsg) -> String {
    match *syntax(msg, Span::new(2, 3)) {
        LzError::Syntax { msg, span } => {
            assert_eq!(span, Span::new(2, 3));
            msg.message()
        }
        other => panic!("应为 SyntaxError，得到 {}", other.class_name()),
    }
}

fn type_msg(msg: TypeMsg) -> String {
    match *lfz::error::type_error(msg, Span::new(2, 3)) {
        LzError::Type { msg, .. } => msg.message(),
        other => panic!("应为 TypeError，得到 {}", other.class_name()),
    }
}

fn value_msg(msg: ValueMsg) -> String {
    match *lfz::error::value(msg, Span::new(2, 3)) {
        LzError::Value { msg, .. } => msg.message(),
        other => panic!("应为 ValueError，得到 {}", other.class_name()),
    }
}

#[test]
fn debug_scope_syntax_messages_are_exact() {
    assert_eq!(syntax_msg(SyntaxMsg::DebugSemiNotAlone), "调试分号 ';' 必须独占一行");
    assert_eq!(
        syntax_msg(SyntaxMsg::LegacyDoubleSemi),
        "';;' 已废弃：调试范围请用独占一行的单个 ';' 开启与闭合"
    );
    assert_eq!(
        syntax_msg(SyntaxMsg::UnclosedDebugScope),
        "调试范围未闭合：缺少配对的 ';'"
    );
}

#[test]
fn enum_syntax_messages_are_exact() {
    assert_eq!(syntax_msg(SyntaxMsg::EnumTopLevelOnly), "枚举声明只能出现在模块顶层");
    assert_eq!(
        syntax_msg(SyntaxMsg::EnumDuplicateName { name: "A".into() }),
        "枚举成员名重复：'A'"
    );
    assert_eq!(
        syntax_msg(SyntaxMsg::EnumDuplicateValue { value: "a".into() }),
        "枚举成员值重复：'a'"
    );
    assert_eq!(syntax_msg(SyntaxMsg::EnumValueNotString), "枚举成员值必须是字符串字面量");
}

#[test]
fn switch_syntax_messages_are_exact() {
    assert_eq!(
        syntax_msg(SyntaxMsg::SwitchDefaultNotLast),
        "switch 的 default 必须位于最后且至多一个"
    );
    assert_eq!(syntax_msg(SyntaxMsg::SwitchBreakInArm), "switch 不会贯穿，不需要 break");
    assert_eq!(syntax_msg(SyntaxMsg::CaseValueNotConst), "case 值必须是常量");
}

#[test]
fn named_arg_syntax_messages_are_exact() {
    assert_eq!(syntax_msg(SyntaxMsg::NamedAfterPositional), "命名实参必须写在位置实参之后");
    assert_eq!(
        syntax_msg(SyntaxMsg::DuplicateNamedArg { name: "a".into() }),
        "命名实参名重复：'a'"
    );
    assert_eq!(
        syntax_msg(SyntaxMsg::DuplicateParamName { name: "a".into() }),
        "参数名重复：'a'"
    );
    assert_eq!(syntax_msg(SyntaxMsg::SelfNamedArg), "'self' 不能作为命名实参名");
    assert_eq!(
        syntax_msg(SyntaxMsg::NamedValuePlaceholder),
        "占位符 '_' 不能作为命名实参的值"
    );
}

#[test]
fn switch_type_messages_are_exact() {
    assert_eq!(
        type_msg(TypeMsg::SwitchScrutineeNotScalar { t: "float".into() }),
        "switch 的被匹配值必须是 int / string / bool / nil，得到 float"
    );
    assert_eq!(
        type_msg(TypeMsg::CaseBaseNotEnum { name: "m".into() }),
        "case 值必须是字面量或枚举成员（'m' 不是枚举）"
    );
}

#[test]
fn enum_type_messages_are_exact() {
    assert_eq!(
        type_msg(TypeMsg::EnumMemberImmutable { enum_name: "E".into(), member: "A".into() }),
        "枚举 'E' 的成员不可修改"
    );
    assert_eq!(type_msg(TypeMsg::EnumRebind { name: "E".into() }), "不能重新赋值枚举 'E'");
    assert_eq!(
        type_msg(TypeMsg::ImportRebind { name: "m".into() }),
        "不能重新赋值导入名 'm'"
    );
}

#[test]
fn named_arg_type_messages_are_exact() {
    assert_eq!(
        type_msg(TypeMsg::BuiltinNoNamedArgs { name: "len".into() }),
        "内置函数 len 不支持命名参数"
    );
    assert_eq!(
        type_msg(TypeMsg::UnknownNamedArg { func: "f".into(), name: "z".into() }),
        "函数 f 没有名为 'z' 的参数"
    );
    assert_eq!(
        type_msg(TypeMsg::DuplicateParam { name: "a".into() }),
        "参数 'a' 被重复指定"
    );
    assert_eq!(
        type_msg(TypeMsg::PipeArgConflict { name: "b".into() }),
        "管道注入的参数 'b' 已被显式指定"
    );
}

#[test]
fn named_arg_arity_uses_ideographic_comma_in_declaration_order() {
    let msg = TypeMsg::NamedArgArity {
        name: "f".into(),
        n: 3,
        m: 1,
        missing: vec!["b".into(), "c".into()],
    };
    assert_eq!(type_msg(msg), "函数 f 期待 3 个参数，得到 1；缺少：b、c");
}

#[test]
fn switch_value_messages_are_exact() {
    assert_eq!(
        value_msg(ValueMsg::SwitchNoMatch { value: "paid".into() }),
        "switch 没有匹配的 case，且缺少 default（值：paid）"
    );
    assert_eq!(
        value_msg(ValueMsg::DuplicateCaseValue { value: "paid".into() }),
        "switch 的 case 值重复：paid"
    );
}

#[test]
fn field_enum_is_field_error_class_and_message() {
    let err = field_enum("E".to_string(), "M".to_string(), Span::new(5, 7));
    assert_eq!(err.class_name(), "FieldError");
    assert_eq!(err.message(), "枚举 'E' 没有成员 'M'");
    assert_eq!(err.span(), Some(Span::new(5, 7)));
}

#[test]
fn v2_variants_do_not_add_error_classes() {
    // v2 新增的都是内部变体；类名仍为既有 13 类。
    assert_eq!(syntax(SyntaxMsg::CaseValueNotConst, Span::START).class_name(), "SyntaxError");
    assert_eq!(
        lfz::error::type_error(TypeMsg::EnumRebind { name: "E".into() }, Span::START).class_name(),
        "TypeError"
    );
    assert_eq!(
        lfz::error::value(ValueMsg::SwitchNoMatch { value: "x".into() }, Span::START)
            .class_name(),
        "ValueError"
    );
}
