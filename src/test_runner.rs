//! `lfz test` 一键黑盒测试 runner（P4.1，评分项 2 的基础设施）。
//!
//! # 单一事实源（只读引用）
//!
//! - `docs/spec/interface-contract.md` §11.2（test-runner 契约 **T-R1 … T-R4**）、§8.1（错误类 + 退出码）。
//! - `docs/spec/semantics.md` §8.2 / §8.3（失败输出的位置信息与格式）、§4.5.10（`assert` / `check` / `fail`）。
//! - `.opencode/team/DECISIONS.md` D-008（退出码 `0` / `1` / `2`）。
//! - 派生说明（发现规则全文 / `cases.json` schema / 裁定与输出格式）：`docs/tooling/runner-contract.md`。
//!
//! # 判定模型（契约裁定见 `docs/tooling/runner-contract.md`）
//!
//! | 情形 | 判定 | 退出码贡献 |
//! |---|---|---|
//! | 无 `LfzError`（`check` 失败非致命，A4） | `PASS` | 0 |
//! | 清单声明 `expect.error` 且实际类名一致（负例，T-R2） | `PASS` | 0 |
//! | 仅 `AssertionError`（`assert` / `fail`） | `FAIL` | 1 |
//! | 其余任一错误类（含缺 `#42` → `CosmosAnswerError`，T-R1） | `ERROR` | 2 |
//! | 清单声明 `expect` 但类名不符 / 未报错 | `FAIL` | 1 |
//!
//! 整体退出码：存在 `ERROR` → `2`；否则存在 `FAIL` → `1`；否则 `0`（`ERROR` 优先于 `FAIL`）。
//!
//! # `--json`（P4.2）
//!
//! stdout 只写**唯一一行 JSON**：`{ok,total,passed,failed,errored,cases:[…]}`；每个用例
//! `{name,path,verdict[,error,message,file,line,col,traceback]}`（错误字段复用 [`cli::push_error_fields`]，
//! 与 `run --json` / §8.4 同源）。字段与示例见 `docs/tooling/runner-contract.md` §9。
//! 环境错误仍写 stderr、stdout 为空、退出码 `2`。
//!
//! # `expect.stdout` / `expect.stderr` / `expect.msg_contains`（V2）
//!
//! 清单可选 `expect.stdout`（UTF-8 字符串）：程序**正常 stdout**（`print`）逐字节相等才
//! PASS；不 trim、不归一换行、不处理 BOM，空串 = 0 字节。`attach: true` 只给已自动发现的
//! `.lfz` 附加期望，不增加 `total`。
//!
//! 清单可选 `expect.stderr`（UTF-8 字符串）：**子进程真 stderr**（`eprint` / `;` 调试日志 /
//! check 警告 / 回收诊断）逐字节相等才 PASS；口径与 `expect.stdout` 相同（空串 = 0 字节）。
//!
//! 清单可选 `expect.msg_contains`（字符串子串）：对实际错误的 `message` 做子串匹配，
//! **只能与 `expect.error` 同时出现**（否则清单非法，exit 2）；类名匹配但子串不含 → FAIL。
//!
//! 三项期望都在**同一 capture-child 子进程**中完成：`test --json <case>` 且
//! `LFZ_TEST_CAPTURE_CHILD=1` 时，子进程改调 `set_stdout_capture(true)`，`print` 进入进程内
//! 缓冲，执行完单用例后 `take_captured_stdout()` 以 **hex**（内部字段 `stdout_hex`）随该用例
//! JSON 返回；程序真 stderr / `;` 调试日志 / check 警告 / 错误渲染仍走子进程 stderr。
//! 正常 `lfz test --json` 不含 `stdout_hex`，行为不变。父 runner 用 `stdout_hex` 解码后的字节
//! 比较 `expect.stdout`，用子进程 stderr 比较 `expect.stderr`；失败归入 `failed`（不是 `errored`），
//! 并输出首差偏移/字节/行列与转义上下文。
//!
//! 本模块属 **bin crate**（`main.rs` 内 `mod test_runner;`），不进库 crate。

use crate::cli::{self, CaseEval};
use crate::json::{self, Json};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// 默认发现根目录（§11.2 T-R4）。
const DEFAULT_ROOT: &str = "tests";
/// 清单文件名（§11.2 T-R2）。
const MANIFEST_NAME: &str = "cases.json";
/// 自动发现时**跳过**的目录名：`tests/fixtures/**` 不得被自动发现（T-R2 / T-R4）。
const EXCLUDED_DIR: &str = "fixtures";
/// 13 个错误类名（§8.1），用于校验清单 `expect.error`。
const ERROR_CLASSES: [&str; 13] = [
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
];

/// capture-child 标记：父 runner 仅在此环境变量存在且 `--json` 时启用进程内 stdout 捕获。
const CAPTURE_CHILD_ENV: &str = "LFZ_TEST_CAPTURE_CHILD";

/// 一个待运行用例。
struct Case {
    /// 传给 `loader::load_file` 的路径（相对 / 绝对均可）。
    path: String,
    /// 报告中显示的用例名（默认 = `path`；清单可用 `name` 覆盖）。
    display: String,
    /// 清单声明的期望错误类名（`None` = 期望正常结束）。
    expect: Option<String>,
    /// 清单声明的期望程序 stdout（逐字节 UTF-8；`None` = 不捕获、不比较）。
    stdout: Option<String>,
    /// 清单声明的期望子进程真 stderr（逐字节 UTF-8；`None` = 不比较）。
    stderr: Option<String>,
    /// 清单声明的实际错误 `message` 子串（仅与 `expect.error` 同条出现）。
    msg_contains: Option<String>,
}

impl Case {
    /// 是否需要 capture-child 子进程（任一逐字节/子串期望存在）。
    fn needs_capture(&self) -> bool {
        self.stdout.is_some() || self.stderr.is_some() || self.msg_contains.is_some()
    }
}

/// 单用例判定。
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    /// 通过。
    Pass,
    /// 测试失败（`assert` / `fail`，或期望未达成）。
    Fail,
    /// 意外错误（非 `AssertionError` 的任一错误类）。
    Error,
}

/// `expect.stdout` / `expect.stderr` 的首个差异信息（用于人类可读报告与 `--json.*_diff`）。
#[derive(Debug, Clone, PartialEq, Eq)]
struct StdoutDiff {
    offset: usize,
    expected_bytes: usize,
    actual_bytes: usize,
    expected_byte: Option<u8>,
    actual_byte: Option<u8>,
    line: Option<usize>,
    col: Option<usize>,
}

/// 哪一路输出产生了首个差异（stdout = 捕获的 `print` 字节；stderr = 子进程真 stderr）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiffStream {
    Stdout,
    Stderr,
}

/// 一次 capture-child 用例执行结果。
///
/// 子进程以 `lfz test --json <case>` 运行同一用例，并带 `LFZ_TEST_CAPTURE_CHILD=1`：
/// `print` 进进程内缓冲、经 JSON `stdout_hex` 返回（逻辑 stdout）；`eprint` / 调试日志 /
/// check 警告 / 错误渲染写子进程真 stderr。因此父 runner 的 JSON 不受污染。
struct CapturedRun {
    verdict: Verdict,
    /// 子进程 `--json` 用例对象的错误字段（不含 `name`/`path`/`verdict`/`stdout_hex`）。
    fields: Vec<(String, Json)>,
    diff: Option<StdoutDiff>,
    /// `diff` 对应的输出流（`None` = 无差异）。
    diff_stream: Option<DiffStream>,
    /// 子进程启动/解析/捕获失败的人类可读信息（此时 verdict=Error）。
    detail: Option<String>,
    /// 解码后的逻辑 stdout 字节（子进程 `stdout_hex`）。
    actual: Vec<u8>,
    /// 子进程真 stderr 字节。
    stderr: Vec<u8>,
}

/// runner 入口：发现 → 逐用例执行 → 打印报告 → 返回退出码。
///
/// `out` = 测试报告（人类可读文本，或 `json` 模式下**唯一一行 JSON**）；
/// `err` = runner 自身错误（参数 / 环境）。
///
/// `json == true` 时：stdout **只**写一个汇总 JSON 对象（`ok` / `total` / `passed` / `failed` /
/// `errored` / `cases`），逐用例判定与错误字段内嵌于 `cases`；**不**输出人类可读报告。
/// 环境错误（参数 / 缺目录 / 清单非法 / 无用例）仍写 **stderr** 且 stdout 为空、退出码 `2`。
pub fn run(args: &[String], json: bool, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    // capture-child：`--json` + `LFZ_TEST_CAPTURE_CHILD=1` 时 `print` 进进程内缓冲，
    // 由本函数在该用例执行完后取走并以 `stdout_hex` 返回给父 runner。
    // 正常 `--json`：程序输出（`print` / `input` 提示）转 stderr，stdout 恒为单个 JSON（P4.2-fix）。
    let capture_child = json && std::env::var_os(CAPTURE_CHILD_ENV).is_some();
    if capture_child {
        lfz::builtins::set_stdout_capture(true);
    } else {
        lfz::builtins::set_stdout_to_stderr(json);
    }
    let cases = match discover(args, err) {
        Ok(c) => c,
        Err(()) => return cli::EXIT_ERROR,
    };
    if cases.is_empty() {
        let _ = writeln!(err, "lfz test: 未发现任何测试用例");
        return cli::EXIT_ERROR;
    }

    // runner 工作目录准备：发现有效非空用例集后、执行首个用例前创建 cwd/Temp。
    // 不改变 cwd；IO 内置仍按原语义处理调用者给出的路径。
    if let Err(e) = std::fs::create_dir_all("Temp") {
        let _ = writeln!(err, "lfz test: 无法准备测试工作目录 'Temp'：{e}");
        return cli::EXIT_ERROR;
    }

    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut errored = 0usize;
    let mut docs: Vec<Json> = Vec::with_capacity(cases.len());
    for case in &cases {
        // 任一逐字节/子串期望：capture-child 子进程执行；不与 runner JSON/报告混流。
        if case.needs_capture() {
            let captured = capture_case(case);
            match captured.verdict {
                Verdict::Pass => {
                    passed += 1;
                    if json {
                        docs.push(captured_json(case, "PASS", &captured));
                    } else {
                        let _ = writeln!(out, "{:<5} {}", "PASS", case.display);
                    }
                }
                Verdict::Fail => {
                    failed += 1;
                    if json {
                        docs.push(captured_json(case, "FAIL", &captured));
                    } else {
                        report_captured(out, "FAIL", case, &captured);
                    }
                }
                Verdict::Error => {
                    errored += 1;
                    if json {
                        docs.push(captured_json(case, "ERROR", &captured));
                    } else {
                        report_captured(out, "ERROR", case, &captured);
                    }
                }
            }
            continue;
        }
        let eval = cli::eval_case(&case.path);
        // 宿主回收故障与执行上下文失效属于 runner 错误，不能按清单期望伪装成负例通过。
        if eval.has_diagnostics(){
            if eval.passed(){let _=writeln!(err,"{}",eval.cleanup_title());eval.write_diagnostics(err);return cli::EXIT_ERROR;}
            eval.write_diagnostics(err);
        }
        if let Some(detail) = eval.host_failure() {
            let _=writeln!(err, "lfz: 模块执行上下文无效：{detail}");
            return cli::EXIT_ERROR;
        }
        match judge(&eval, case.expect.as_deref()) {
            Verdict::Pass => {
                passed += 1;
                if json {
                    docs.push(case_json(case, "PASS", None));
                } else {
                    let _ = writeln!(out, "{:<5} {}", "PASS", case.display);
                }
            }
            Verdict::Fail => {
                failed += 1;
                if json {
                    docs.push(case_json(case, "FAIL", Some(&eval)));
                } else {
                    report(out, "FAIL", case, &eval);
                }
            }
            Verdict::Error => {
                errored += 1;
                if json {
                    docs.push(case_json(case, "ERROR", Some(&eval)));
                } else {
                    report(out, "ERROR", case, &eval);
                }
            }
        }
    }

    let total = cases.len();
    // capture-child 只承载单用例：执行完后取走缓冲，以 hex 附入该用例 JSON（内部字段）。
    let captured_stdout = if capture_child {
        Some(lfz::builtins::take_captured_stdout())
    } else {
        None
    };
    if json {
        if let (Some(bytes), 1) = (captured_stdout, docs.len()) {
            if let Some(Json::Obj(fields)) = docs.first_mut() {
                fields.push(("stdout_hex".to_string(), Json::Str(hex_encode(&bytes))));
            }
        }
        let ok = errored == 0 && failed == 0;
        let doc = Json::Obj(vec![
            ("ok".to_string(), Json::Bool(ok)),
            ("total".to_string(), Json::Int(total as i64)),
            ("passed".to_string(), Json::Int(passed as i64)),
            ("failed".to_string(), Json::Int(failed as i64)),
            ("errored".to_string(), Json::Int(errored as i64)),
            ("cases".to_string(), Json::Arr(docs)),
        ]);
        let _ = writeln!(out, "{}", json::encode(&doc));
    } else {
        let _ = writeln!(out);
        let _ = writeln!(
            out,
            "汇总：共 {total} 个用例，通过 {passed}，失败 {failed}，错误 {errored}"
        );
    }

    if errored > 0 {
        cli::EXIT_ERROR
    } else if failed > 0 {
        cli::EXIT_TEST_FAIL
    } else {
        cli::EXIT_OK
    }
}

/// 构造一个用例的 `--json` 对象：`name` / `path` / `verdict`，非 `PASS` 时追加 §8.4 错误字段
/// （`error` / `message` / `file` / `line` / `col` / `traceback`，复用 `cli::push_error_fields`）。
fn case_json(case: &Case, verdict: &str, eval: Option<&CaseEval>) -> Json {
    let mut fields = vec![
        ("name".to_string(), Json::Str(case.display.clone())),
        ("path".to_string(), Json::Str(case.path.clone())),
        ("verdict".to_string(), Json::Str(verdict.to_string())),
    ];
    if let Some(eval) = eval {
        cli::push_error_fields(&mut fields, &case.path, eval);
    }
    Json::Obj(fields)
}

/// 构造逐字节/子串期望用例的 JSON：必需字段顺序不变，附可选 `stdout_diff` / `stderr_diff`。
fn captured_json(case: &Case, verdict: &str, captured: &CapturedRun) -> Json {
    let mut fields = vec![
        ("name".to_string(), Json::Str(case.display.clone())),
        ("path".to_string(), Json::Str(case.path.clone())),
        ("verdict".to_string(), Json::Str(verdict.to_string())),
    ];
    if verdict != "PASS" {
        for (key, value) in &captured.fields {
            fields.push((key.clone(), value.clone()));
        }
        if captured.detail.is_some() && !captured.fields.iter().any(|(k, _)| k == "message") {
            fields.push((
                "message".to_string(),
                Json::Str(captured.detail.clone().unwrap_or_default()),
            ));
        }
        if let Some(diff) = &captured.diff {
            let key = match captured.diff_stream {
                Some(DiffStream::Stderr) => "stderr_diff",
                _ => "stdout_diff",
            };
            fields.push((
                key.to_string(),
                Json::Obj(vec![
                    ("offset".to_string(), Json::Int(diff.offset as i64)),
                    (
                        "expected_bytes".to_string(),
                        Json::Int(diff.expected_bytes as i64),
                    ),
                    (
                        "actual_bytes".to_string(),
                        Json::Int(diff.actual_bytes as i64),
                    ),
                ]),
            ));
        }
    }
    Json::Obj(fields)
}

/// 子进程执行的稳定入口：生产为当前 `lfz`；单元测试可用 `LFZ_TEST_CAPTURE_EXE` 覆盖。
fn capture_executable() -> Result<PathBuf, String> {
    if let Ok(path) = std::env::var("LFZ_TEST_CAPTURE_EXE") {
        if !path.is_empty() {
            return Ok(PathBuf::from(path));
        }
    }
    if cfg!(test) {
        // cargo 单元测试的 `current_exe()` 是 test harness，不是 CLI；禁止误当作 `lfz` 自执行。
        return Err("单元测试未配置 LFZ_TEST_CAPTURE_EXE，无法自执行捕获 stdout".to_string());
    }
    std::env::current_exe().map_err(|e| format!("无法定位 lfz 可执行文件：{e}"))
}

/// 在 capture-child 子进程中运行单个用例，取回逻辑 stdout 与真 stderr，并按清单期望判定。
///
/// 子进程协议：`lfz test --json <case>` + `LFZ_TEST_CAPTURE_CHILD=1` → stdout 恒为单行 runner
/// JSON（含内部字段 `stdout_hex`），程序真 stderr 保持独立。先按既有规则判错误类 / `expect.error`
/// / `expect.msg_contains`，再逐字节比较 `expect.stdout`（`stdout_hex` 解码）与
/// `expect.stderr`（子进程 stderr）。
fn capture_case(case: &Case) -> CapturedRun {
    let fail = |detail: String| CapturedRun {
        verdict: Verdict::Error,
        fields: Vec::new(),
        diff: None,
        diff_stream: None,
        detail: Some(detail),
        actual: Vec::new(),
        stderr: Vec::new(),
    };
    let exe = match capture_executable() {
        Ok(exe) => exe,
        Err(detail) => return fail(detail),
    };
    let output = match Command::new(&exe)
        .arg("test")
        .arg("--json")
        .arg(&case.path)
        .env(CAPTURE_CHILD_ENV, "1")
        .stdin(Stdio::null())
        .output()
    {
        Ok(output) => output,
        Err(e) => return fail(format!("无法启动子进程 {}：{e}", exe.display())),
    };
    let stdout_text = match std::str::from_utf8(&output.stdout) {
        Ok(text) => text,
        Err(_) => return fail("子进程 stdout 不是合法 UTF-8 JSON".to_string()),
    };
    let doc = match json::parse(stdout_text) {
        Ok(doc) => doc,
        Err(e) => {
            return fail(format!(
                "子进程未返回合法 runner JSON：{e}；stderr={}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    };
    let Some(items) = doc.get("cases").and_then(Json::as_array) else {
        return fail("子进程 JSON 缺少 'cases' 数组".to_string());
    };
    let Some(case_doc) = items.first() else {
        return fail("子进程 JSON 未包含用例结果".to_string());
    };
    if items.len() != 1 {
        return fail(format!("子进程用例数异常：{}", items.len()));
    }
    let child_verdict = match case_doc.get("verdict").and_then(Json::as_str) {
        Some("PASS") => Verdict::Pass,
        Some("FAIL") => Verdict::Fail,
        Some("ERROR") => Verdict::Error,
        other => return fail(format!("子进程 verdict 非法：{other:?}")),
    };
    let mut fields = Vec::new();
    if let Json::Obj(map) = case_doc {
        for (key, value) in map {
            // `stdout_hex` 是 capture-child 内部协议字段，不进入 runner 输出。
            if !matches!(
                key.as_str(),
                "name" | "path" | "verdict" | "stdout_hex"
            ) {
                fields.push((key.clone(), value.clone()));
            }
        }
    }
    let field_str = |key: &str| {
        fields
            .iter()
            .find(|(k, _)| k == key)
            .and_then(|(_, value)| value.as_str())
            .map(str::to_string)
    };
    let child_class = field_str("error");
    let child_message = field_str("message");
    // 先按既有规则判定加载/解析/运行错误与 expect.error（§5.6.3 第 1 步），
    // 再叠加 `expect.msg_contains`（错误原因子串，清单已保证与 expect.error 同条）。
    let base = match case.expect.as_deref() {
        Some(exp) => {
            if child_class.as_deref() == Some(exp) {
                match case.msg_contains.as_deref() {
                    Some(needle)
                        if !child_message
                            .as_deref()
                            .is_some_and(|message| message.contains(needle)) =>
                    {
                        Verdict::Fail
                    }
                    _ => Verdict::Pass,
                }
            } else {
                Verdict::Fail
            }
        }
        None => match child_verdict {
            // 子进程 ERROR 且没有错误类 → 宿主/上下文故障，保持 ERROR。
            Verdict::Error if child_class.is_none() => Verdict::Error,
            other => other,
        },
    };
    // 逻辑 stdout 只来自 capture-child 的 `stdout_hex`；真 stderr 即子进程 stderr。
    let actual = match case_doc.get("stdout_hex").and_then(Json::as_str) {
        Some(hex) => match hex_decode(hex) {
            Some(bytes) => bytes,
            None => return fail("子进程 stdout_hex 不是合法 hex".to_string()),
        },
        None => {
            return fail(format!(
                "子进程 JSON 缺少 'stdout_hex'（capture-child 协议违规）；stderr={}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    };
    let actual_stderr = output.stderr;
    if base == Verdict::Error {
        return CapturedRun {
            verdict: Verdict::Error,
            fields,
            diff: None,
            diff_stream: None,
            detail: None,
            actual,
            stderr: actual_stderr,
        };
    }
    // `expect.stdout`：逐字节比较捕获的 print 字节（非 UTF-8 → ERROR，沿用旧口径）。
    if let Some(expected) = case.stdout.as_deref() {
        if std::str::from_utf8(&actual).is_err() {
            return fail("程序 stdout 不是合法 UTF-8".to_string());
        }
        if let Some(offset) = first_diff(expected.as_bytes(), &actual) {
            let diff = stdout_diff(expected.as_bytes(), &actual, offset);
            return CapturedRun {
                verdict: Verdict::Fail,
                fields,
                diff: Some(diff),
                diff_stream: Some(DiffStream::Stdout),
                detail: None,
                actual,
                stderr: actual_stderr,
            };
        }
    }
    // `expect.stderr`：与子进程真 stderr 逐字节比较；失败归 failed（复用同一差异/报告逻辑）。
    if let Some(expected) = case.stderr.as_deref() {
        if let Some(offset) = first_diff(expected.as_bytes(), &actual_stderr) {
            let diff = stdout_diff(expected.as_bytes(), &actual_stderr, offset);
            return CapturedRun {
                verdict: Verdict::Fail,
                fields,
                diff: Some(diff),
                diff_stream: Some(DiffStream::Stderr),
                detail: None,
                actual,
                stderr: actual_stderr,
            };
        }
    }
    CapturedRun {
        verdict: base,
        fields,
        diff: None,
        diff_stream: None,
        detail: None,
        actual,
        stderr: actual_stderr,
    }
}

/// 字节 → 小写 hex（`stdout_hex` 内部字段；std-only，无第三方 crate）。
fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// 小写/大写 hex → 字节；奇数长度或非 hex 字符 → `None`。
fn hex_decode(text: &str) -> Option<Vec<u8>> {
    fn nibble(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }
    let raw = text.as_bytes();
    if raw.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(raw.len() / 2);
    for pair in raw.chunks_exact(2) {
        out.push((nibble(pair[0])? << 4) | nibble(pair[1])?);
    }
    Some(out)
}

/// 首个不一致字节偏移；长度不同且前缀相同 → 较短者长度。
fn first_diff(expected: &[u8], actual: &[u8]) -> Option<usize> {
    let common = expected.len().min(actual.len());
    if let Some(index) = (0..common).find(|&index| expected[index] != actual[index]) {
        return Some(index);
    }
    if expected.len() != actual.len() {
        Some(common)
    } else {
        None
    }
}

fn stdout_diff(expected: &[u8], actual: &[u8], offset: usize) -> StdoutDiff {
    let byte = |bytes: &[u8]| bytes.get(offset).copied();
    let (line, col) = line_col(actual, offset);
    StdoutDiff {
        offset,
        expected_bytes: expected.len(),
        actual_bytes: actual.len(),
        expected_byte: byte(expected),
        actual_byte: byte(actual),
        line,
        col,
    }
}

/// 按 UTF-8 解码后的字符计算行列（无法定位 → `None`）。
fn line_col(bytes: &[u8], offset: usize) -> (Option<usize>, Option<usize>) {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return (None, None);
    };
    let mut boundary = 0usize;
    for ch in text.chars() {
        let next = boundary + ch.len_utf8();
        if next > offset {
            break;
        }
        boundary = next;
    }
    let prefix = &text[..boundary];
    let line = prefix.matches('\n').count() + 1;
    let col = prefix.rsplit('\n').next().map_or(1, |tail| tail.chars().count() + 1);
    (Some(line), Some(col))
}

/// 人类可读的逐字节失败块（§5.6.4）：字节数、首差偏移、期望/实际字节、行列、转义上下文。
/// `stdout` / `stderr` 复用同一格式，仅标签与数据源不同。
fn report_captured(out: &mut dyn Write, status: &str, case: &Case, captured: &CapturedRun) {
    if let Some(diff) = &captured.diff {
        let (label, expected, actual): (&str, &[u8], &[u8]) = match captured.diff_stream {
            Some(DiffStream::Stderr) => (
                "stderr",
                case.stderr.as_deref().unwrap_or_default().as_bytes(),
                &captured.stderr,
            ),
            _ => (
                "stdout",
                case.stdout.as_deref().unwrap_or_default().as_bytes(),
                &captured.actual,
            ),
        };
        let _ = writeln!(out, "{status:<5} {}  ({}:{label})", case.display, case.path);
        let _ = writeln!(out, "  {label} 不匹配");
        let _ = writeln!(out, "    期望 {} 字节：", diff.expected_bytes);
        let _ = writeln!(out, "      {}", context_bytes(expected, diff.offset));
        let _ = writeln!(out, "    实际 {} 字节：", diff.actual_bytes);
        let _ = writeln!(out, "      {}", context_bytes(actual, diff.offset));
        let expected_byte = diff
            .expected_byte
            .map_or_else(|| "EOF".to_string(), |b| format!("0x{b:02X}"));
        let actual_byte = diff
            .actual_byte
            .map_or_else(|| "EOF".to_string(), |b| format!("0x{b:02X}"));
        let position = match (diff.line, diff.col) {
            (Some(line), Some(col)) => format!("；行 {line} 列 {col}"),
            _ => String::new(),
        };
        let _ = writeln!(
            out,
            "    首个差异：字节偏移 {}（期望 {expected_byte}，实际 {actual_byte}）{position}",
            diff.offset
        );
        return;
    }
    let mut line = format!("{status:<5} {}", case.display);
    let line_no = captured
        .fields
        .iter()
        .find(|(key, _)| key == "line")
        .and_then(|(_, value)| match value {
            Json::Int(n) => Some(*n),
            _ => None,
        });
    let col_no = captured
        .fields
        .iter()
        .find(|(key, _)| key == "col")
        .and_then(|(_, value)| match value {
            Json::Int(n) => Some(*n),
            _ => None,
        });
    if let (Some(line_no), Some(col_no)) = (line_no, col_no) {
        line.push_str(&format!("  ({}:{line_no}:{col_no})", case.path));
    }
    let _ = writeln!(out, "{line}");
    if let Some(detail) = &captured.detail {
        let _ = writeln!(out, "  {detail}");
        return;
    }
    let class = captured
        .fields
        .iter()
        .find(|(key, _)| key == "error")
        .and_then(|(_, value)| value.as_str())
        .unwrap_or(status);
    let message = captured
        .fields
        .iter()
        .find(|(key, _)| key == "message")
        .and_then(|(_, value)| value.as_str())
        .unwrap_or("");
    let _ = writeln!(out, "  {class}: {message}");
}

/// 首个差异前后各最多 2048 字节的转义片段；截断处加 `...`。
fn context_bytes(bytes: &[u8], offset: usize) -> String {
    let start = offset.saturating_sub(2048);
    let end = offset.saturating_add(2048).min(bytes.len());
    let mut out = String::new();
    if start > 0 {
        out.push_str("...");
    }
    out.push_str(&escape_bytes(&bytes[start..end]));
    if end < bytes.len() {
        out.push_str("...");
    }
    out
}

/// `\n`/`\r`/`\t` 转义；不可打印字节 `\xNN`；正常 UTF-8 原样。
fn escape_bytes(bytes: &[u8]) -> String {
    fn push_char(out: &mut String, ch: char) {
        match ch {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let mut buf = [0u8; 4];
                for b in c.encode_utf8(&mut buf).bytes() {
                    out.push_str(&format!("\\x{b:02X}"));
                }
            }
            c => out.push(c),
        }
    }
    let mut out = String::new();
    let mut index = 0usize;
    while index < bytes.len() {
        match std::str::from_utf8(&bytes[index..]) {
            Ok(text) => {
                for ch in text.chars() {
                    push_char(&mut out, ch);
                }
                break;
            }
            Err(error) => {
                let valid = error.valid_up_to();
                if valid > 0 {
                    if let Ok(text) = std::str::from_utf8(&bytes[index..index + valid]) {
                        for ch in text.chars() {
                            push_char(&mut out, ch);
                        }
                    }
                    index += valid;
                }
                let bad = error.error_len().unwrap_or(bytes.len() - index);
                for byte in &bytes[index..(index + bad).min(bytes.len())] {
                    out.push_str(&format!("\\x{byte:02X}"));
                }
                index += bad.max(1);
            }
        }
    }
    out
}

/// 判定单用例（契约见模块头表）。
fn judge(eval: &CaseEval, expect: Option<&str>) -> Verdict {
    if eval.host_failure().is_some() || eval.has_diagnostics() { return Verdict::Error; }
    let class = eval.error_class();
    match expect {
        // 负例（T-R2）：类名一致 → 通过；未报错或类名不符 → 失败。
        Some(exp) => {
            if class == Some(exp) {
                Verdict::Pass
            } else {
                Verdict::Fail
            }
        }
        // 正例：无错 → 通过；仅 AssertionError → 失败；其余错误类 → error（D-008）。
        None => match class {
            None => Verdict::Pass,
            Some("AssertionError") => Verdict::Fail,
            Some(_) => Verdict::Error,
        },
    }
}

/// 输出一个非 `PASS` 用例：状态行 + `(路径:行:列)` + 缩进的 §8.2 错误块。
fn report(out: &mut dyn Write, status: &str, case: &Case, eval: &CaseEval) {
    let mut line = format!("{status:<5} {}", case.display);
    if let Some(span) = eval.error().and_then(|e| e.span()) {
        line.push_str(&format!("  ({}:{}:{})", case.path, span.line, span.col));
    }
    let _ = writeln!(out, "{line}");
    if let Some(block) = eval.render(&case.path) {
        for l in block.lines() {
            let _ = writeln!(out, "  {l}");
        }
    }
}

/// 发现用例集（T-R4）：
/// - 无参数 → 根 = `tests`，递归发现 `*.lfz`（按 `loader::is_lfz`），**跳过 `fixtures/`**；
/// - 目录参数 → 同上（相对该目录）；
/// - 文件参数 → 直接作为用例（不做扩展名过滤）。
///
/// 每个被扫描的目录根若含 `cases.json`，则据清单附加 `expect` 或新增夹具用例（T-R2）。
fn discover(args: &[String], err: &mut dyn Write) -> Result<Vec<Case>, ()> {
    let mut cases: Vec<Case> = Vec::new();
    if args.is_empty() {
        let root = PathBuf::from(DEFAULT_ROOT);
        if !root.is_dir() {
            let _ = writeln!(err, "lfz test: 未发现测试目录 '{DEFAULT_ROOT}'");
            return Err(());
        }
        add_dir(&root, &mut cases, err)?;
    } else {
        for arg in args {
            let p = PathBuf::from(arg);
            if p.is_dir() {
                add_dir(&p, &mut cases, err)?;
            } else if p.is_file() {
                push_case(&mut cases, &p, None, None, None, None, None);
            } else {
                let _ = writeln!(err, "lfz test: 路径不存在：{arg}");
                return Err(());
            }
        }
    }
    // 稳定排序 → 输出可复现。
    cases.sort_by(|a, b| norm(&a.path).cmp(&norm(&b.path)));
    Ok(cases)
}

/// 扫描一个目录根：递归收集 `.lfz` + 应用同目录 `cases.json`。
fn add_dir(root: &Path, cases: &mut Vec<Case>, err: &mut dyn Write) -> Result<(), ()> {
    let mut files = Vec::new();
    collect_lfz(root, &mut files);
    for f in files {
        push_case(cases, &f, None, None, None, None, None);
    }
    let manifest = root.join(MANIFEST_NAME);
    if manifest.is_file() {
        apply_manifest(&manifest, root, cases, err)?;
    }
    Ok(())
}

/// 递归收集 `*.lfz`（`loader::is_lfz`，ASCII 大小写不敏感），跳过名为 `fixtures` 的目录。
///
/// 子目录按路径排序后访问 → 结果确定。
fn collect_lfz(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            let excluded = p
                .file_name()
                .is_some_and(|n| n == std::ffi::OsStr::new(EXCLUDED_DIR));
            if excluded {
                continue;
            }
            collect_lfz(&p, out);
        } else if lfz::loader::is_lfz(&p.to_string_lossy()) {
            out.push(p);
        }
    }
}

/// 把一个路径推入用例集（路径统一规范化为 `/` 分隔，跨平台输出一致）。
fn push_case(
    cases: &mut Vec<Case>,
    path: &Path,
    display: Option<String>,
    expect: Option<String>,
    stdout: Option<String>,
    stderr: Option<String>,
    msg_contains: Option<String>,
) {
    let p = norm(&path.to_string_lossy());
    cases.push(Case {
        display: display.unwrap_or_else(|| p.clone()),
        path: p,
        expect,
        stdout,
        stderr,
        msg_contains,
    });
}

/// 读取并应用 `cases.json`（T-R2）：`expect` 附加到已发现用例，或新增非自动发现的夹具。
fn apply_manifest(
    manifest: &Path,
    root: &Path,
    cases: &mut Vec<Case>,
    err: &mut dyn Write,
) -> Result<(), ()> {
    let text = match std::fs::read_to_string(manifest) {
        Ok(t) => t,
        Err(e) => {
            let _ = writeln!(err, "lfz test: 无法读取清单 {}：{e}", manifest.display());
            return Err(());
        }
    };
    let doc = match json::parse(&text) {
        Ok(v) => v,
        Err(e) => {
            let _ = writeln!(err, "lfz test: 清单 {} 不是合法 JSON：{e}", manifest.display());
            return Err(());
        }
    };
    let list = match doc.get("cases").and_then(Json::as_array) {
        Some(a) => a,
        None => {
            let _ = writeln!(err, "lfz test: 清单 {} 缺少 'cases' 数组", manifest.display());
            return Err(());
        }
    };

    let mut seen_paths: HashSet<String> = HashSet::new();
    for (i, item) in list.iter().enumerate() {
        let no = i + 1;
        let rel = match item.get("path").and_then(Json::as_str) {
            Some(s) => s,
            None => {
                let _ = writeln!(
                    err,
                    "lfz test: 清单 {} 第 {no} 项缺少字符串 'path'",
                    manifest.display()
                );
                return Err(());
            }
        };
        let expect = match item
            .get("expect")
            .and_then(|e| e.get("error"))
            .and_then(Json::as_str)
        {
            Some(cls) => {
                if !ERROR_CLASSES.contains(&cls) {
                    let _ = writeln!(
                        err,
                        "lfz test: 清单 {} 第 {no} 项 'expect.error' 未知错误类 '{cls}'",
                        manifest.display()
                    );
                    return Err(());
                }
                Some(cls.to_string())
            }
            None => None,
        };
        let stdout = match item.get("expect").and_then(|e| e.get("stdout")) {
            Some(Json::Str(text)) => Some(text.clone()),
            Some(_) => {
                let _ = writeln!(
                    err,
                    "lfz test: 清单 {} 第 {no} 项 'expect.stdout' 必须是 UTF-8 字符串",
                    manifest.display()
                );
                return Err(());
            }
            None => None,
        };
        let stderr = match item.get("expect").and_then(|e| e.get("stderr")) {
            Some(Json::Str(text)) => Some(text.clone()),
            Some(_) => {
                let _ = writeln!(
                    err,
                    "lfz test: 清单 {} 第 {no} 项 'expect.stderr' 必须是 UTF-8 字符串",
                    manifest.display()
                );
                return Err(());
            }
            None => None,
        };
        let msg_contains = match item.get("expect").and_then(|e| e.get("msg_contains")) {
            Some(Json::Str(text)) => Some(text.clone()),
            Some(_) => {
                let _ = writeln!(
                    err,
                    "lfz test: 清单 {} 第 {no} 项 'expect.msg_contains' 必须是 UTF-8 字符串",
                    manifest.display()
                );
                return Err(());
            }
            None => None,
        };
        if msg_contains.is_some() && expect.is_none() {
            let _ = writeln!(
                err,
                "lfz test: 清单 {} 第 {no} 项 'expect.msg_contains' 必须与 'expect.error' 同时声明",
                manifest.display()
            );
            return Err(());
        }
        let attach = match item.get("attach") {
            Some(Json::Bool(value)) => Some(*value),
            Some(_) => {
                let _ = writeln!(
                    err,
                    "lfz test: 清单 {} 第 {no} 项 'attach' 必须是布尔值",
                    manifest.display()
                );
                return Err(());
            }
            None => None,
        };
        let name = item.get("name").and_then(Json::as_str).map(str::to_string);

        // 清单路径相对清单所在目录（= root）。
        let full = root.join(rel);
        let full_str = norm(&full.to_string_lossy());
        if !seen_paths.insert(full_str.clone()) {
            let _ = writeln!(
                err,
                "lfz test: 清单 {} 中同一 path 出现多次：{rel}",
                manifest.display()
            );
            return Err(());
        }
        if let Some(existing) = cases.iter_mut().find(|c| c.path == full_str) {
            // attach：只附加期望，不新增 case、不重复执行（§5.6.1）。
            existing.expect = expect;
            existing.stdout = stdout;
            existing.stderr = stderr;
            existing.msg_contains = msg_contains;
            if let Some(n) = name {
                existing.display = n;
            }
        } else if attach == Some(true) {
            let _ = writeln!(
                err,
                "lfz test: 清单 {} 第 {no} 项 attach:true 指向未自动发现的文件：{rel}",
                manifest.display()
            );
            return Err(());
        } else {
            push_case(cases, &full, name, expect, stdout, stderr, msg_contains);
        }
    }
    Ok(())
}

/// 路径规范化（`\` → `/`），用于发现结果与清单路径的比较（Windows 友好）。
fn norm(p: &str) -> String {
    p.replace('\\', "/")
}

// ===========================================================================
// 测试（全部使用系统临时目录，**不在项目内**留任何夹具）
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    /// 系统临时目录下的一次性目录，`Drop` 时递归删除。
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let p = std::env::temp_dir().join(format!(
                "lfz_tr_{}_{}_{}",
                std::process::id(),
                nanos,
                n
            ));
            std::fs::create_dir_all(&p).expect("建临时目录");
            TempDir(p)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn str(&self) -> String {
            self.0.to_string_lossy().into_owned()
        }

        /// 写一个（可含子目录的）文件。
        fn file(&self, rel: &str, contents: &str) {
            let p = self.0.join(rel);
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent).expect("建父目录");
            }
            std::fs::write(&p, contents).expect("写文件");
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// 以内存缓冲运行 runner（人类可读模式），返回 `(退出码, stdout, stderr)`。
    fn run(args: &[&str]) -> (i32, String, String) {
        run_with(args, false)
    }

    /// 以内存缓冲运行 runner（`--json` 模式），返回 `(退出码, stdout, stderr)`。
    fn run_json(args: &[&str]) -> (i32, String, String) {
        run_with(args, true)
    }

    fn run_with(args: &[&str], json: bool) -> (i32, String, String) {
        let argv: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = super::run(&argv, json, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).expect("stdout UTF-8"),
            String::from_utf8(err).expect("stderr UTF-8"),
        )
    }

    // ---- T-R1：缺 `#42` 前导 → error（退出码 2） -------------------------

    #[test]
    fn tr1_missing_preamble_is_error_exit_2() {
        let d = TempDir::new();
        d.file("a.lfz", "print(\"hi\")\n"); // .lfz 但无 #42
        let (code, out, _err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR, "out={out}");
        assert!(out.contains("ERROR"), "out={out}");
        assert!(out.contains("CosmosAnswerError"), "out={out}");
        assert!(out.contains("通过 0，失败 0，错误 1"), "out={out}");
    }

    // ---- T-R4：自动发现排除 fixtures/ ------------------------------------

    #[test]
    fn tr4_fixtures_dir_excluded_from_discovery() {
        let d = TempDir::new();
        d.file("ok.lfz", "#42\nassert(true, \"ok\")\n");
        d.file("fixtures/bad.lfz", "no preamble\n"); // 不得被发现
        let (code, out, _err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_OK, "out={out}");
        assert_eq!(out.matches("PASS").count(), 1, "out={out}");
        assert!(!out.contains("ERROR"), "fixtures 不应被发现：{out}");
    }

    // ---- T-R2：清单声明期望错误类 → 负例判为通过；夹具非自动发现 ---------

    #[test]
    fn tr2_manifest_negative_fixture_passes() {
        let d = TempDir::new();
        d.file("fixtures/neg.lfz", "print(\"x\")\n"); // 无 #42，被 fixtures 排除
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "fixtures/neg.lfz", "expect": { "error": "CosmosAnswerError" } } ] }"#,
        );
        let (code, out, _err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_OK, "out={out}");
        assert!(out.contains("PASS"), "out={out}");
    }

    #[test]
    fn tr2_manifest_expect_mismatch_is_fail() {
        let d = TempDir::new();
        d.file("fixtures/neg.lfz", "no preamble\n"); // 实际 CosmosAnswerError
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "fixtures/neg.lfz", "expect": { "error": "SyntaxError" } } ] }"#,
        );
        let (code, out, _err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_TEST_FAIL, "out={out}");
        assert!(out.contains("FAIL"), "out={out}");
    }

    #[test]
    fn manifest_unknown_error_class_is_env_error() {
        let d = TempDir::new();
        d.file("ok.lfz", "#42\nassert(true, \"ok\")\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "ok.lfz", "expect": { "error": "NopeError" } } ] }"#,
        );
        let (code, _out, err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(err.contains("未知错误类 'NopeError'"), "err={err}");
    }

    #[test]
    fn malformed_manifest_is_env_error() {
        let d = TempDir::new();
        d.file("ok.lfz", "#42\nassert(true, \"ok\")\n");
        d.file("cases.json", "{ not json ");
        let (code, _out, err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(err.contains("不是合法 JSON"), "err={err}");
    }

    // ---- T-R3：仅 `AssertionError` → failure；位置信息按 §8.2 -------------

    #[test]
    fn tr3_assert_failure_is_fail_exit_1_with_position() {
        let d = TempDir::new();
        d.file("bad.lfz", "#42\nassert(false, \"1+1==2\")\n");
        let (code, out, _err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_TEST_FAIL, "out={out}");
        assert!(out.contains("FAIL"), "out={out}");
        assert!(out.contains("AssertionError: 断言失败：1+1==2"), "out={out}");
        // §8.2 位置信息：`line 2`（文件行）+ 插入符行。
        assert!(out.contains("line 2"), "out={out}");
        assert!(out.contains('^'), "out={out}");
    }

    #[test]
    fn tr3_other_error_class_is_error_exit_2() {
        let d = TempDir::new();
        d.file("boom.lfz", "#42\n1 / 0\n");
        let (code, out, _err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR, "out={out}");
        assert!(out.contains("ERROR"), "out={out}");
        assert!(out.contains("ZeroDivisionError: 除以零"), "out={out}");
    }

    // ---- 端到端（内存）：混合通过 / 失败 ---------------------------------

    #[test]
    fn mixed_pass_and_fail_reports_counts_exit_1() {
        let d = TempDir::new();
        d.file("a_pass.lfz", "#42\nassert(true, \"ok\")\n");
        d.file("b_fail.lfz", "#42\nassert(false, \"boom\")\n");
        let (code, out, _err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_TEST_FAIL, "out={out}");
        assert_eq!(out.matches("PASS").count(), 1, "out={out}");
        assert_eq!(out.matches("FAIL").count(), 1, "out={out}");
        assert!(out.contains("通过 1，失败 1，错误 0"), "out={out}");
    }

    #[test]
    fn error_dominates_fail_in_exit_code() {
        let d = TempDir::new();
        d.file("a_fail.lfz", "#42\nassert(false, \"boom\")\n");
        d.file("b_err.lfz", "#42\n1 / 0\n");
        let (code, out, _err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR, "out={out}");
        assert!(out.contains("通过 0，失败 1，错误 1"), "out={out}");
    }

    // ---- 其它：空目录 / 显式文件 / 缺目录 ---------------------------------

    #[test]
    fn empty_dir_is_env_error() {
        let d = TempDir::new();
        let (code, _out, err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(err.contains("未发现任何测试用例"), "err={err}");
    }

    #[test]
    fn explicit_file_is_run() {
        let d = TempDir::new();
        d.file("one.lfz", "#42\nassert(true, \"ok\")\n");
        let f = d.path().join("one.lfz").to_string_lossy().into_owned();
        let (code, out, _err) = run(&[&f]);
        assert_eq!(code, cli::EXIT_OK, "out={out}");
        assert!(out.contains("PASS"), "out={out}");
    }

    #[test]
    fn missing_path_is_env_error() {
        let d = TempDir::new();
        let missing = d.path().join("nope").to_string_lossy().into_owned();
        let (code, _out, err) = run(&[&missing]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(err.contains("路径不存在"), "err={err}");
    }

    // ---- `--json`：逐用例判定 + 汇总（stdout 只一行 JSON） ----------------

    #[test]
    fn json_all_pass_is_ok_true_exit_0() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\nassert(true, \"ok\")\n");
        let (code, out, err) = run_json(&[&d.str()]);
        assert_eq!(code, cli::EXIT_OK, "err={err}");
        assert_eq!(out.lines().count(), 1, "stdout 应只有一行 JSON：{out}");
        assert!(out.contains(r#""ok":true"#), "out={out}");
        assert!(out.contains(r#""total":1"#), "out={out}");
        assert!(out.contains(r#""passed":1"#), "out={out}");
        assert!(out.contains(r#""verdict":"PASS""#), "out={out}");
        assert!(!out.contains("汇总"), "JSON 模式不得有人类可读报告：{out}");
        assert!(err.is_empty(), "err={err}");
    }

    #[test]
    fn json_assert_failure_has_error_fields_exit_1() {
        let d = TempDir::new();
        d.file("bad.lfz", "#42\nassert(false, \"1+1==2\")\n");
        let (code, out, _err) = run_json(&[&d.str()]);
        assert_eq!(code, cli::EXIT_TEST_FAIL, "out={out}");
        assert!(out.contains(r#""ok":false"#), "out={out}");
        assert!(out.contains(r#""failed":1"#), "out={out}");
        assert!(out.contains(r#""verdict":"FAIL""#), "out={out}");
        assert!(out.contains(r#""error":"AssertionError""#), "out={out}");
        assert!(out.contains(r#""message":"断言失败：1+1==2""#), "out={out}");
        // §8.2 位置：`assert` 语句首 = line 2 / col 1。
        assert!(out.contains(r#""line":2"#), "out={out}");
        assert!(out.contains(r#""col":1"#), "out={out}");
    }

    #[test]
    fn json_other_error_class_is_error_exit_2() {
        let d = TempDir::new();
        d.file("boom.lfz", "#42\n1 / 0\n");
        let (code, out, _err) = run_json(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR, "out={out}");
        assert!(out.contains(r#""errored":1"#), "out={out}");
        assert!(out.contains(r#""verdict":"ERROR""#), "out={out}");
        assert!(out.contains(r#""error":"ZeroDivisionError""#), "out={out}");
        assert!(out.contains(r#""message":"除以零""#), "out={out}");
    }

    #[test]
    fn json_missing_preamble_is_error_exit_2() {
        let d = TempDir::new();
        d.file("no_pre.lfz", "print(\"x\")\n"); // 无 #42 → 加载期失败，print 不会执行
        let (code, out, _err) = run_json(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR, "out={out}");
        assert!(out.contains(r#""error":"CosmosAnswerError""#), "out={out}");
        assert!(out.contains(r#""line":1"#), "out={out}");
    }

    #[test]
    fn json_env_error_keeps_stdout_empty() {
        let d = TempDir::new();
        let (code, out, err) = run_json(&[&d.str()]); // 空目录 → 无用例
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(out.is_empty(), "环境错误时 stdout 应为空：out={out}");
        assert!(err.contains("未发现任何测试用例"), "err={err}");
    }

    // ---- V2：`expect.stdout` 纯比较 / attach / schema 校验 -----------------

    #[test]
    fn v2_stdout_compare_is_byte_exact() {
        assert_eq!(first_diff(b"", b""), None);
        assert_eq!(first_diff(b"abc\n", b"abc\n"), None);
        assert_eq!(first_diff(b"abc\n", b"abc"), Some(3), "尾换行必须参与比较");
        assert_eq!(first_diff(b"abc", b"abc\r\n"), Some(3));
        assert_eq!(first_diff(b"a b", b"a  b"), Some(2), "空格不归一");
        assert_eq!(first_diff(b"", b"x"), Some(0), "空串 = 0 字节");
        assert_eq!(first_diff("中".as_bytes(), "中".as_bytes()), None);
        assert_eq!(first_diff("中".as_bytes(), "串".as_bytes()), Some(2));
    }

    #[test]
    fn v2_stdout_diff_reports_offset_bytes_and_line_col() {
        let expected = b"a\nb";
        let actual = b"a\nc";
        let offset = first_diff(expected, actual).expect("应存在差异");
        assert_eq!(offset, 2);
        let diff = stdout_diff(expected, actual, offset);
        assert_eq!(diff.expected_bytes, 3);
        assert_eq!(diff.actual_bytes, 3);
        assert_eq!(diff.expected_byte, Some(b'b'));
        assert_eq!(diff.actual_byte, Some(b'c'));
        assert_eq!(diff.offset, 2);
        assert_eq!((diff.line, diff.col), (Some(2), Some(1)));
        // 期望一侧先结束 → EOF。
        let diff = stdout_diff(b"ab", b"abc", 2);
        assert_eq!(diff.expected_byte, None);
        assert_eq!(diff.actual_byte, Some(b'c'));
        // CRLF 不被归一：`\r` 与 `\n` 在偏移 1 处已不同。
        let diff = stdout_diff(b"a\r\n", b"a\n", 1);
        assert_eq!(diff.expected_byte, Some(b'\r'));
        assert_eq!(diff.actual_byte, Some(b'\n'));
    }

    #[test]
    fn v2_stdout_escape_and_context() {
        assert_eq!(escape_bytes(b"a\n\r\tb"), "a\\n\\r\\tb");
        assert_eq!(escape_bytes(b"\x00\x1f"), "\\x00\\x1F");
        assert_eq!(escape_bytes("中文".as_bytes()), "中文");
        assert!(context_bytes(&vec![b'x'; 5000], 2500).starts_with("...x"));
        assert!(context_bytes(&vec![b'x'; 5000], 2500).ends_with("x..."));
    }

    #[test]
    fn v2_manifest_attach_stdout_does_not_increase_total() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\n;\nlet z = 1\n;\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "a.lfz", "attach": true, "expect": { "stdout": "a.lfz.(top).z: 1\n" } } ] }"#,
        );
        let mut err = Vec::new();
        let args = vec![d.str()];
        let cases = discover(&args, &mut err).expect("清单合法");
        assert_eq!(cases.len(), 1, "attach 不得增加用例数");
        assert_eq!(cases[0].stdout.as_deref(), Some("a.lfz.(top).z: 1\n"));
    }

    #[test]
    fn v2_manifest_stdout_non_string_is_env_error() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\nprint(1)\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "a.lfz", "expect": { "stdout": 1 } } ] }"#,
        );
        let (code, _out, err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(err.contains("'expect.stdout' 必须是 UTF-8 字符串"), "err={err}");
    }

    #[test]
    fn v2_manifest_duplicate_path_is_env_error() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\nprint(1)\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "a.lfz" }, { "path": "a.lfz" } ] }"#,
        );
        let (code, _out, err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(err.contains("同一 path 出现多次"), "err={err}");
    }

    #[test]
    fn v2_manifest_attach_missing_file_is_env_error() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\nprint(1)\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "missing.lfz", "attach": true } ] }"#,
        );
        let (code, _out, err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(err.contains("attach:true 指向未自动发现的文件"), "err={err}");
    }

    #[test]
    fn v2_old_manifest_without_stdout_has_none() {
        let d = TempDir::new();
        d.file("fixtures/neg.lfz", "print(\"x\")\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "fixtures/neg.lfz", "expect": { "error": "CosmosAnswerError" } } ] }"#,
        );
        let (code, out, _err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_OK, "out={out}");
        assert_eq!(out.matches("PASS").count(), 1);
    }

    // ---- V3：`stdout_hex` 内部编码 / `expect.stderr` / `expect.msg_contains` ----

    #[test]
    fn v3_hex_roundtrip_and_invalid_input() {
        assert_eq!(hex_encode(b""), "");
        assert_eq!(hex_encode(b"golden\n"), "676f6c64656e0a");
        assert_eq!(hex_encode("中".as_bytes()), "e4b8ad");
        assert_eq!(hex_decode(""), Some(Vec::new()));
        assert_eq!(hex_decode("676f6c64656e0a"), Some(b"golden\n".to_vec()));
        assert_eq!(hex_decode("ABCD"), Some(vec![0xAB, 0xCD]), "大写 hex 亦接受");
        assert_eq!(hex_decode("abc"), None, "奇数长度非法");
        assert_eq!(hex_decode("zz"), None, "非 hex 字符非法");
    }

    #[test]
    fn v3_manifest_parses_stderr_and_msg_contains() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\n1 / 0\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "a.lfz", "expect": { "error": "ZeroDivisionError", "msg_contains": "除以零", "stderr": "" } } ] }"#,
        );
        let mut err = Vec::new();
        let args = vec![d.str()];
        let cases = discover(&args, &mut err).expect("清单合法");
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].expect.as_deref(), Some("ZeroDivisionError"));
        assert_eq!(cases[0].msg_contains.as_deref(), Some("除以零"));
        assert_eq!(cases[0].stderr.as_deref(), Some(""), "空串 = 0 字节");
        assert!(cases[0].needs_capture());
    }

    #[test]
    fn v3_manifest_stderr_non_string_is_env_error() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\nprint(1)\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "a.lfz", "expect": { "stderr": 1 } } ] }"#,
        );
        let (code, _out, err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(err.contains("'expect.stderr' 必须是 UTF-8 字符串"), "err={err}");
    }

    #[test]
    fn v3_manifest_msg_contains_non_string_is_env_error() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\n1 / 0\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "a.lfz", "expect": { "error": "ZeroDivisionError", "msg_contains": true } } ] }"#,
        );
        let (code, _out, err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(
            err.contains("'expect.msg_contains' 必须是 UTF-8 字符串"),
            "err={err}"
        );
    }

    #[test]
    fn v3_manifest_msg_contains_requires_error() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\nprint(1)\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "a.lfz", "expect": { "msg_contains": "x" } } ] }"#,
        );
        let (code, _out, err) = run(&[&d.str()]);
        assert_eq!(code, cli::EXIT_ERROR);
        assert!(
            err.contains("'expect.msg_contains' 必须与 'expect.error' 同时声明"),
            "err={err}"
        );
    }

    #[test]
    fn v3_attach_stderr_does_not_increase_total() {
        let d = TempDir::new();
        d.file("a.lfz", "#42\n;\nlet z = 1\n;\n");
        d.file(
            "cases.json",
            r#"{ "cases": [ { "path": "a.lfz", "attach": true, "expect": { "stderr": "a.lfz.(top).z: 1\n" } } ] }"#,
        );
        let mut err = Vec::new();
        let args = vec![d.str()];
        let cases = discover(&args, &mut err).expect("清单合法");
        assert_eq!(cases.len(), 1, "attach 不得增加用例数");
        assert_eq!(cases[0].stderr.as_deref(), Some("a.lfz.(top).z: 1\n"));
    }
}

#[cfg(test)]
mod t16c_host_tests {
    use super::*;
    #[test]
    fn host_failure_is_not_a_passing_case_even_without_lfz_error_class() {
        let result=CaseEval::HostFailure("synthetic bad graph".to_string());
        assert_eq!(result.error_class(),None);
        assert!(matches!(judge(&result,None),Verdict::Error));
        assert!(matches!(judge(&result,Some("SyntaxError")),Verdict::Error));
        assert_eq!(result.host_failure(),Some("synthetic bad graph"));
        let located=CaseEval::Located { path:"dependency.lfz".into(), inner:Box::new(result) };
        assert_eq!(located.host_failure(),Some("synthetic bad graph"));
        assert!(matches!(judge(&located,None),Verdict::Error));
    }
}

#[cfg(test)] mod t17_registration_tests { use super::*; #[test] fn execution_limit_registration_preserves_existing_classes(){ assert_eq!(ERROR_CLASSES.len(),13);assert!(ERROR_CLASSES.contains(&"ExecutionLimitError"));for name in ["CosmosAnswerError","SyntaxError","NameError","TypeError","IndexError","FieldError","ZeroDivisionError","OverflowError","ValueError","IOError","AssertionError","RecursionError"]{assert!(ERROR_CLASSES.contains(&name));} } }

#[cfg(test)]mod t18_runner_cleanup_tests{use super::*;#[test]fn diagnostic_success_is_never_a_passing_case(){let e=CaseEval::WithDiagnostics{inner:Box::new(CaseEval::Passed),diagnostics:vec!["fault injection".into()]};assert!(matches!(judge(&e,None),Verdict::Error));assert!(matches!(judge(&e,Some("IOError")),Verdict::Error));}}

#[cfg(test)]mod t18b_runner_tests{use super::*;#[test]fn http_and_mixed_diagnostics_never_pass(){let http=CaseEval::HttpDiagnostics{inner:Box::new(CaseEval::Passed),diagnostics:vec!["HTTP fault".into()]};assert!(matches!(judge(&http,None),Verdict::Error));assert_eq!(http.cleanup_title(),"lfz: HTTP 资源回收失败");let mixed=CaseEval::WithDiagnostics{inner:Box::new(http),diagnostics:vec!["process fault".into()]};assert_eq!(mixed.cleanup_title(),"lfz: 子进程资源回收失败");let mut out=vec![];mixed.write_diagnostics(&mut out);assert_eq!(String::from_utf8(out).unwrap(),"lfz: 子进程回收诊断：process fault\nlfz: HTTP 回收诊断：HTTP fault\n");assert!(matches!(judge(&mixed,None),Verdict::Error));}}
