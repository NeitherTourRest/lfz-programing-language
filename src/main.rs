//! LFZ 解释器 CLI 入口。
//!
//! 命令行为见 [`cli`]：`lfz run <file>` / `lfz run --json <file>` / `lfz test [路径...]` /
//! `lfz test --json` / `lfz check FILE|-e CODE|-` / `lfz --help` / `lfz --version`。
//! 错误格式化与退出码映射（`0/1/2`）在 [`cli`]；一键测试 runner 在 [`test_runner`]；
//! JSON 状态协议在 [`json`]；支持 `-e CODE` / `-` 源码入口及 `--` 脚本参数。
//!
//! REPL使用同一大栈会话，交替读取共享stdin与求值。

mod cli;
mod json;
mod test_runner;

use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();//收集命令行参数
    let mut out = std::io::stdout();
    let mut err = std::io::stderr();
    let code = cli::execute(&args, &mut out, &mut err);
    let _ = out.flush();
    let _ = err.flush();
    // exit 不执行正常作用域析构，因此先显式刷新两条输出流，再交还 CLI 判定的退出码。
    std::process::exit(code);
}
