//! LFZ 解释器库。
//!
//! 提供语言前端、运行时及模块支持；建议先读 main/cli，再沿 loader → lexer → parser → evaluator 阅读执行链。
//! 契约依据：`docs/spec/interface-contract.md` §10（模块与类型契约）。

pub mod span; // Span{line,col}（P3.1）
// LzError 定义语言错误与诊断信息，R<T> 统一可失败操作的返回类型。
pub mod error;
pub mod loader; // 加载器（P3.2）
pub mod lexer; // 词法分析（P3.3）
pub mod ast; // AST 节点（P3.4）
pub mod parser; // 语法分析（P3.4 / P3.5）
pub mod value; // 运行时值模型（P3.6）
pub mod env; // 作用域 / 闭包捕获（P3.6）
pub mod evaluator; // 树遍历求值器（P3.7 / P3.8）
pub mod json_codec; // 严格JSON数据编解码（T12）
pub mod builtins; // 内置函数表（P3.9）

pub mod source; // T16-A 来源身份与定位元数据（不加载模块）。

pub mod modules; // T16-B 静态模块图，不求值。

pub(crate) mod process_control; // T18-A owned受控后端

// HTTP 请求校验与受控平台后端边界，使用独立拥有的请求和响应数据。
pub(crate) mod http_control;

// 有界逐行文件读取，处理 UTF-8、行号以及协作式取消和截止时间。
pub(crate) mod line_reader;
pub(crate) mod csv;

// 保守源码格式化，仅调整允许的空白，并校验 token 与位置保持一致。
pub mod formatter;
