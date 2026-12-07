//! `lfz run` 端到端集成测试（**无第三方依赖**：用 `std::process::Command` 调用编译出的二进制）。
//!
//! 证据口径：`docs/spec/semantics.md` §8.2 / §8.3；`.opencode/team/PLAN-P3.md` 验收命令 3–5；
//! 退出码约定见 `.opencode/team/DECISIONS.md` D-008（`0` 成功 / `1` 测试失败 / `2` 错误）。

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// 编译出的 `lfz` 二进制（Cargo 为集成测试注入的绝对路径）。
const LFZ_BIN: &str = env!("CARGO_BIN_EXE_lfz");

/// 一次运行的捕获结果。
struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

/// 运行 `lfz <args...>`，捕获退出码与两个流。
fn run_lfz(args: &[&str]) -> Run {
    let output = Command::new(LFZ_BIN)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("无法启动 {LFZ_BIN}: {e}"));
    Run {
        code: output.status.code().expect("进程应正常退出（非信号）"),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

// ---------------------------------------------------------------------------
// 临时 `.lfz` 夹具（创建于系统临时目录，`Drop` 时删除；不在项目内留残留）
// ---------------------------------------------------------------------------

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempLfz(PathBuf);

impl TempLfz {
    /// 写一个内容为 `contents` 的临时 `.lfz` 文件，返回其句柄。
    fn new(contents: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let name = format!("lfz_cli_{}_{}_{}.lfz", std::process::id(), nanos, n);
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, contents).unwrap_or_else(|e| panic!("写临时文件失败: {e}"));
        TempLfz(path)
    }

    fn path(&self) -> String {
        self.0
            .to_str()
            .expect("临时路径应为 UTF-8")
            .to_string()
    }
}

impl Drop for TempLfz {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

// ---------------------------------------------------------------------------
// 验收命令 3：`lfz run examples/hello.lfz` → 退出码 0 + 正确输出
// ---------------------------------------------------------------------------

#[test]
fn hello_example_runs_and_prints() {
    let hello = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("hello.lfz");
    let hello = hello.to_str().expect("路径应为 UTF-8");

    let r = run_lfz(&["run", hello]);
    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    assert!(
        r.stdout.contains("Hello, LFZ!"),
        "stdout={:?} stderr={:?}",
        r.stdout,
        r.stderr
    );
    assert!(r.stderr.is_empty(), "成功运行不应有 stderr：{:?}", r.stderr);
}

// ---------------------------------------------------------------------------
// 验收命令 4：缺 `#42` 的 `.lfz` → 退出码 2 + CosmosAnswerError（无源码行 / 无 Traceback）
// ---------------------------------------------------------------------------

#[test]
fn missing_preamble_exits_2_with_cosmos_answer() {
    let f = TempLfz::new("print(\"hi\")\n");
    let r = run_lfz(&["run", &f.path()]);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    let err = &r.stderr;
    assert!(
        err.contains("CosmosAnswerError: 你忘记了宇宙的答案"),
        "stderr={err:?}"
    );
    assert!(err.contains("File \""), "应含 File 行：{err:?}");
    assert!(
        !err.contains("Traceback"),
        "加载期错误不得有 Traceback 头：{err:?}"
    );
    // §8.3 示例 3：无源码行 / 无插入符。
    assert!(!err.contains('^'), "CosmosAnswerError 不得有插入符：{err:?}");
}

// ---------------------------------------------------------------------------
// 验收命令 5：语法 / 运行错误 → 退出码 2
// ---------------------------------------------------------------------------

#[test]
fn syntax_error_exits_2_with_position_and_no_traceback() {
    // `$` 位于第 2 行第 11 列（1-based）。
    let f = TempLfz::new("#42\nlet x = 1 $ 2\n");
    let r = run_lfz(&["run", &f.path()]);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    let err = &r.stderr;
    assert!(err.contains("SyntaxError: 非法字符 '$'"), "stderr={err:?}");
    assert!(err.contains("line 2"), "应含位置行号：{err:?}");
    assert!(err.contains('^'), "应含插入符：{err:?}");
    assert!(
        !err.contains("Traceback"),
        "解析期错误不得有 Traceback 头：{err:?}"
    );
}

#[test]
fn runtime_error_exits_2_with_traceback() {
    let f = TempLfz::new("#42\n1 / 0\n");
    let r = run_lfz(&["run", &f.path()]);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    let err = &r.stderr;
    assert!(
        err.contains("Traceback (most recent call last):"),
        "运行期错误必须有 Traceback 头：{err:?}"
    );
    assert!(
        err.contains("ZeroDivisionError: 除以零"),
        "stderr={err:?}"
    );
    assert!(err.contains(", in <module>"), "顶层帧应显示 <module>：{err:?}");
}

// ---------------------------------------------------------------------------
// CLI 自身：`--help` / `--version` / 缺文件 / 参数错误
// ---------------------------------------------------------------------------

#[test]
fn help_and_version_exit_0() {
    let h = run_lfz(&["--help"]);
    assert_eq!(h.code, 0, "stderr={}", h.stderr);
    assert!(h.stdout.contains("lfz run <file>"), "stdout={:?}", h.stdout);

    let v = run_lfz(&["--version"]);
    assert_eq!(v.code, 0, "stderr={}", v.stderr);
    assert!(
        v.stdout.contains(env!("CARGO_PKG_VERSION")),
        "stdout={:?}",
        v.stdout
    );
}

#[test]
fn missing_file_is_io_error_exit_2() {
    let missing = std::env::temp_dir()
        .join("lfz_cli_definitely_missing_12345.lfz")
        .to_str()
        .expect("路径应为 UTF-8")
        .to_string();
    // 确保确实不存在。
    let _ = std::fs::remove_file(&missing);

    let r = run_lfz(&["run", &missing]);
    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    assert!(r.stderr.contains("IOError: 无法读取："), "stderr={:?}", r.stderr);
}

#[test]
fn no_args_is_usage_error_exit_2() {
    let r = run_lfz(&[]);
    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    assert!(r.stderr.contains("缺少子命令"), "stderr={:?}", r.stderr);
}

// ---------------------------------------------------------------------------
// `--json`（P4.2）：stdout 只写一行 JSON；退出码仍 D-008（错误 → 2）
// 权威字段：`docs/spec/semantics.md` §8.3 示例 4 / §8.4。
// ---------------------------------------------------------------------------

/// JSON 顶层标量区（`traceback` 之前），避免与 traceback 内嵌字段混淆。
fn head(json: &str) -> &str {
    json.find("\"traceback\"").map_or(json, |i| &json[..i])
}

/// 成功：`{"ok":true}`（单行）、stderr 空、退出码 0。
#[test]
fn json_run_success_is_ok_true_exit_0() {
    let f = TempLfz::new("#42\nlet x = 1\n");
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    assert_eq!(r.stdout, "{\"ok\":true}\n", "stdout={:?}", r.stdout);
    assert!(r.stderr.is_empty(), "成功不应有 stderr：{:?}", r.stderr);
}

/// 缺 `#42`：`CosmosAnswerError`，`ok:false`，`line:1`/`col:1`，单帧 `<module>`，退出码 2。
#[test]
fn json_run_missing_preamble_shape() {
    let f = TempLfz::new("print(\"hi\")\n");
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    assert_eq!(r.stdout.lines().count(), 1, "stdout={:?}", r.stdout);
    let h = head(&r.stdout);
    assert!(h.starts_with("{\"ok\":false"), "stdout={:?}", r.stdout);
    assert!(h.contains(r#""error":"CosmosAnswerError""#), "{:?}", r.stdout);
    assert!(
        h.contains(r#""message":"你忘记了宇宙的答案""#),
        "{:?}",
        r.stdout
    );
    assert!(h.contains(r#""line":1"#), "{:?}", r.stdout);
    assert!(h.contains(r#""col":1"#), "{:?}", r.stdout);
    assert!(
        r.stdout
            .contains(r#""traceback":[{"file":"#)
            && r.stdout.contains(r#""line":1,"func":"<module>"}]"#),
        "traceback 应为单帧 <module>：{:?}",
        r.stdout
    );
    // JSON 模式不写人类可读块到 stdout。
    assert!(!r.stdout.contains("Traceback"), "{:?}", r.stdout);
    assert!(r.stderr.is_empty(), "JSON 模式失败也不写 stderr：{:?}", r.stderr);
}

/// 语法错：`SyntaxError`，位置 `line:2`/`col:11`，退出码 2。
#[test]
fn json_run_syntax_error_shape() {
    let f = TempLfz::new("#42\nlet x = 1 $ 2\n");
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    let h = head(&r.stdout);
    assert!(h.contains(r#""error":"SyntaxError""#), "{:?}", r.stdout);
    assert!(h.contains(r#""message":"非法字符 '$'""#), "{:?}", r.stdout);
    assert!(h.contains(r#""line":2"#), "{:?}", r.stdout);
    assert!(h.contains(r#""col":11"#), "{:?}", r.stdout);
    assert!(r.stderr.is_empty(), "{:?}", r.stderr);
}

/// 运行期错：`ZeroDivisionError`，`line:3`/`col:5`，traceback 自外→内（§8.3 示例 2）。
#[test]
fn json_run_runtime_error_matches_example2_traceback() {
    let f = TempLfz::new("#42\nfn half(n) {\n    n / 0\n}\nlet r = half(10)\nprint(r)\n");
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    let h = head(&r.stdout);
    assert!(h.contains(r#""error":"ZeroDivisionError""#), "{:?}", r.stdout);
    assert!(h.contains(r#""message":"除以零""#), "{:?}", r.stdout);
    assert!(h.contains(r#""line":3"#), "{:?}", r.stdout);
    assert!(h.contains(r#""col":5"#), "{:?}", r.stdout);
    // 帧表：外层 `<module>`@5 → 内层 `half`@3。
    assert!(r.stdout.contains(r#""line":5,"func":"<module>""#), "{:?}", r.stdout);
    assert!(r.stdout.contains(r#""line":3,"func":"half""#), "{:?}", r.stdout);
    // `print(r)` 未执行 → stdout 无程序输出污染。
    assert_eq!(r.stdout.lines().count(), 1, "stdout={:?}", r.stdout);
}

/// 断言失败：`AssertionError`，`line:2`/`col:1`，退出码 2（`run` 不区分 1）。
#[test]
fn json_run_assert_failure_shape() {
    let f = TempLfz::new("#42\nassert(false, \"boom\")\n");
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    let h = head(&r.stdout);
    assert!(h.contains(r#""error":"AssertionError""#), "{:?}", r.stdout);
    assert!(h.contains(r#""message":"断言失败：boom""#), "{:?}", r.stdout);
    assert!(h.contains(r#""line":2"#), "{:?}", r.stdout);
    assert!(h.contains(r#""col":1"#), "{:?}", r.stdout);
    assert!(r.stderr.is_empty(), "{:?}", r.stderr);
}

/// 缺文件 → `IOError`（无 span）：`line`/`col` 为 `null`、`traceback` 为 `[]`，退出码 2。
#[test]
fn json_run_missing_file_io_error_shape() {
    let missing = std::env::temp_dir()
        .join("lfz_cli_json_definitely_missing_54321.lfz")
        .to_str()
        .expect("路径应为 UTF-8")
        .to_string();
    let _ = std::fs::remove_file(&missing);

    let r = run_lfz(&["run", "--json", &missing]);
    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    let h = head(&r.stdout);
    assert!(h.contains(r#""error":"IOError""#), "{:?}", r.stdout);
    assert!(h.contains(r#""line":null"#), "{:?}", r.stdout);
    assert!(h.contains(r#""col":null"#), "{:?}", r.stdout);
    assert!(r.stdout.contains(r#""traceback":[]"#), "{:?}", r.stdout);
}

/// `--json` 出现在 file 之后同样被识别。
#[test]
fn json_flag_accepted_after_file() {
    let f = TempLfz::new("#42\nlet x = 1\n");
    let r = run_lfz(&["run", &f.path(), "--json"]);
    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    assert_eq!(r.stdout, "{\"ok\":true}\n", "stdout={:?}", r.stdout);
}

// ---------------------------------------------------------------------------
// P4.2-fix：`print` 在 `--json` 下重定向到 stderr，stdout 恒为唯一合法 JSON
// ---------------------------------------------------------------------------

/// 程序输出标记（避免与临时路径等偶然子串混淆）。
const PRINT_MARK: &str = "__LFZ_PRINT_MARKER__";

/// 成功路径：程序 `print("x")` + `run --json` → stdout **恰为** `{"ok":true}`
/// （合法 JSON，可被任意解析器解析），`x` 出现在 **stderr**、不在 stdout。
#[test]
fn json_run_print_success_redirects_to_stderr() {
    let f = TempLfz::new(&format!("#42\nprint(\"{PRINT_MARK}\")\n"));
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    // stdout 恰为一个合法 JSON 对象（逐字符），证明未混入程序输出。
    assert_eq!(r.stdout, "{\"ok\":true}\n", "stdout={:?}", r.stdout);
    assert!(
        !r.stdout.contains(PRINT_MARK),
        "print 不得写 stdout：stdout={:?}",
        r.stdout
    );
    assert!(
        r.stderr.contains(PRINT_MARK),
        "print 应重定向到 stderr：stderr={:?}",
        r.stderr
    );
}

/// 失败路径：程序先 `print("x")` 再运行期报错 + `run --json` → stdout 仍是**唯一一行合法 JSON**
/// （§8.3 示例 4 形状），`x` 只在 stderr。
#[test]
fn json_run_print_before_error_redirects_to_stderr() {
    let f = TempLfz::new(&format!("#42\nprint(\"{PRINT_MARK}\")\n1 / 0\n"));
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    assert_eq!(r.stdout.lines().count(), 1, "stdout={:?}", r.stdout);
    // 单行且为 `{...}` 对象（合法 JSON），且为错误形状。
    let s = r.stdout.trim_end();
    assert!(
        s.starts_with("{\"ok\":false") && s.ends_with('}'),
        "stdout 应为单个 JSON 对象：{:?}",
        r.stdout
    );
    let h = head(&r.stdout);
    assert!(h.contains(r#""error":"ZeroDivisionError""#), "{:?}", r.stdout);
    assert!(h.contains(r#""message":"除以零""#), "{:?}", r.stdout);
    assert!(
        !r.stdout.contains(PRINT_MARK),
        "print 不得写 stdout：stdout={:?}",
        r.stdout
    );
    assert!(
        r.stderr.contains(PRINT_MARK),
        "print 应重定向到 stderr：stderr={:?}",
        r.stderr
    );
}

// ---------------------------------------------------------------------------
// P4.4：裸文件调用 `lfz <file>`（等价 `lfz run <file>`）
// ---------------------------------------------------------------------------

/// `lfz <file>` 与 `lfz run <file>` 行为一致：退出码 0 + 相同 stdout。
#[test]
fn bare_file_runs_like_run() {
    let hello = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("hello.lfz");
    let hello = hello.to_str().expect("路径应为 UTF-8");

    let bare = run_lfz(&[hello]);
    assert_eq!(bare.code, 0, "stderr={}", bare.stderr);
    assert!(
        bare.stdout.contains("Hello, LFZ!"),
        "stdout={:?}",
        bare.stdout
    );
    assert!(bare.stderr.is_empty(), "stderr={:?}", bare.stderr);

    let explicit = run_lfz(&["run", hello]);
    assert_eq!(bare.code, explicit.code);
    assert_eq!(bare.stdout, explicit.stdout);
}

/// 裸文件不存在（`.lfz`）→ 退出码 2 + 友好中文消息（IOError）。
#[test]
fn bare_missing_file_exits_2_with_friendly_message() {
    let missing = std::env::temp_dir()
        .join("lfz_bare_definitely_missing_24680.lfz")
        .to_str()
        .expect("路径应为 UTF-8")
        .to_string();
    let _ = std::fs::remove_file(&missing);

    let r = run_lfz(&[&missing]);
    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    assert!(
        r.stderr.contains("IOError: 无法读取："),
        "stderr={:?}",
        r.stderr
    );
    assert!(r.stdout.is_empty(), "stdout={:?}", r.stdout);
}

/// 裸文件为非 `.lfz` 扩展名 → 退出码 2 + 友好中文「只支持 .lfz」消息（不执行）。
#[test]
fn bare_non_lfz_extension_rejected_exit_2() {
    let p = std::env::temp_dir().join(format!("lfz_bare_nonlfz_{}.txt", std::process::id()));
    std::fs::write(&p, "#42\nprint(\"should-not-run\")\n").expect("写文件");
    let ps = p.to_str().expect("路径应为 UTF-8");

    let r = run_lfz(&[ps]);
    let _ = std::fs::remove_file(&p);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    assert!(r.stderr.contains("只支持 .lfz"), "stderr={:?}", r.stderr);
    assert!(
        !r.stdout.contains("should-not-run"),
        "非 .lfz 不得被执行：stdout={:?}",
        r.stdout
    );
}

/// 裸文件无扩展名 → 退出码 2 + 友好中文「只支持 .lfz」消息。
#[test]
fn bare_no_extension_rejected_exit_2() {
    let p = std::env::temp_dir().join(format!("lfz_bare_noext_{}", std::process::id()));
    std::fs::write(&p, "#42\nprint(\"should-not-run\")\n").expect("写文件");
    let ps = p.to_str().expect("路径应为 UTF-8");

    let r = run_lfz(&[ps]);
    let _ = std::fs::remove_file(&p);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    assert!(r.stderr.contains("只支持 .lfz"), "stderr={:?}", r.stderr);
    assert!(
        !r.stdout.contains("should-not-run"),
        "无扩展名不得被执行：stdout={:?}",
        r.stdout
    );
}

/// 裸文件 + `--json` 位于文件**之前**：stdout 恰 `{"ok":true}`、退出码 0。
#[test]
fn bare_json_before_file_works() {
    let f = TempLfz::new("#42\nlet x = 1\n");
    let r = run_lfz(&["--json", &f.path()]);
    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    assert_eq!(r.stdout, "{\"ok\":true}\n", "stdout={:?}", r.stdout);
    assert!(r.stderr.is_empty(), "stderr={:?}", r.stderr);
}

/// 裸文件 + `--json` 位于文件**之后**：stdout 恰 `{"ok":true}`、退出码 0。
#[test]
fn bare_json_after_file_works() {
    let f = TempLfz::new("#42\nlet x = 1\n");
    let r = run_lfz(&[&f.path(), "--json"]);
    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    assert_eq!(r.stdout, "{\"ok\":true}\n", "stdout={:?}", r.stdout);
    assert!(r.stderr.is_empty(), "stderr={:?}", r.stderr);
}

/// 裸文件调用多参（`lfz a.lfz b.lfz`）→ CLI 参数错误，退出码 2。
#[test]
fn bare_two_files_is_usage_error_exit_2() {
    let a = TempLfz::new("#42\nlet x = 1\n");
    let b = TempLfz::new("#42\nlet y = 2\n");
    let r = run_lfz(&[&a.path(), &b.path()]);
    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    assert!(
        r.stderr.contains("只接受一个 <file> 参数"),
        "stderr={:?}",
        r.stderr
    );
}

// ---------------------------------------------------------------------------
// V2 调试范围（`;` 独占行）与 print 同通道
// 规范：`docs/spec/V2-contract.md` §31（格式 `文件.(作用域).变量: 值`）
//       + §8.3/§8.4（`--json` 下 stdout 恒为单个 JSON）
// ---------------------------------------------------------------------------

/// 临时 `.lfz` 的 basename（V2 调试日志的 `file` 字段）。
fn base_name(path: &str) -> String {
    PathBuf::from(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .expect("临时文件应有 basename")
}

/// 成功路径：程序 `let z = 5` 位于 `;` 范围内 + `run --json` → stdout **恰为** `{"ok":true}\n`，
/// `z` 调试行出现在 **stderr**、不在 stdout。
#[test]
fn json_run_dump_success_redirects_to_stderr() {
    let f = TempLfz::new("#42\n;\nlet z = 5\n;\n");
    let expected = format!("{}.(top).z: 5", base_name(&f.path()));
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    // stdout 恰为一个合法 JSON 对象（逐字符），证明调试日志未污染 stdout。
    assert_eq!(r.stdout, "{\"ok\":true}\n", "stdout={:?}", r.stdout);
    assert!(
        !r.stdout.contains(&expected),
        "调试日志不得写 stdout：stdout={:?}",
        r.stdout
    );
    // 与 `print` 同通道 → 在 `--json` 下落 stderr。
    assert!(
        r.stderr.contains(&expected),
        "调试日志应随 `print` 一起重定向到 stderr：stderr={:?}",
        r.stderr
    );
}

/// 通道一致性：`print` 与调试日志在 `--json` 下**同通道**（均 stderr），
/// 且保持程序执行顺序（A → z → B）；stdout 仍恰为单个 JSON。
#[test]
fn json_run_dump_and_print_share_channel_in_order() {
    let f = TempLfz::new("#42\nprint(\"A\")\n;\nlet z = 5\n;\nprint(\"B\")\n");
    let expected = format!("{}.(top).z: 5", base_name(&f.path()));
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    assert_eq!(r.stdout, "{\"ok\":true}\n", "stdout={:?}", r.stdout);
    // 三者均在 stderr，且按执行序交织（证明同通道）。
    let (a, d, b) = (
        r.stderr.find('A').expect("stderr 应含 print A"),
        r.stderr.find(&expected).expect("stderr 应含调试日志行"),
        r.stderr.find('B').expect("stderr 应含 print B"),
    );
    assert!(a < d && d < b, "print/调试日志应按执行序交织于 stderr：{:?}", r.stderr);
    assert!(
        !r.stdout.contains('A') && !r.stdout.contains('B') && !r.stdout.contains(&expected),
        "stdout 不得含任何程序输出：stdout={:?}",
        r.stdout
    );
}

/// 失败路径：程序先关闭调试范围再运行期报错 + `run --json` → stdout 仍是**唯一一行合法 JSON**
/// （§8.3 示例 4 形状），调试行只在 stderr。
#[test]
fn json_run_dump_before_error_redirects_to_stderr() {
    let f = TempLfz::new("#42\n;\nlet z = 5\n;\n1 / 0\n");
    let expected = format!("{}.(top).z: 5", base_name(&f.path()));
    let r = run_lfz(&["run", "--json", &f.path()]);

    assert_eq!(r.code, 2, "stderr={}", r.stderr);
    assert_eq!(r.stdout.lines().count(), 1, "stdout={:?}", r.stdout);
    let s = r.stdout.trim_end();
    assert!(
        s.starts_with("{\"ok\":false") && s.ends_with('}'),
        "stdout 应为单个 JSON 对象：{:?}",
        r.stdout
    );
    assert!(
        !r.stdout.contains(&expected),
        "调试日志不得写 stdout：stdout={:?}",
        r.stdout
    );
    assert!(
        r.stderr.contains(&expected),
        "调试日志应重定向到 stderr：stderr={:?}",
        r.stderr
    );
}

/// 回归保护：**非** `--json` 模式下调试日志仍写 **stdout**（默认通道），不属于重定向目标。
#[test]
fn dump_without_json_still_writes_stdout() {
    let f = TempLfz::new("#42\n;\nlet z = 5\n;\n");
    let expected = format!("{}.(top).z: 5", base_name(&f.path()));
    let r = run_lfz(&["run", &f.path()]);

    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    assert!(r.stdout.contains(&expected), "stdout={:?}", r.stdout);
    assert!(
        !r.stderr.contains(&expected),
        "非 json 模式调试日志不应改写 stderr：stderr={:?}",
        r.stderr
    );
}

// ---------------------------------------------------------------------------
// V2：`lfz test` 的 `expect.stdout`（attach 不增计数、逐字节比较、单行 JSON）
// ---------------------------------------------------------------------------

/// 临时目录夹具：`Drop` 时递归删除。
struct TempTestDir(PathBuf);

impl TempTestDir {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "lfz_test_stdout_{}_{}",
            std::process::id(),
            nanos
        ));
        std::fs::create_dir_all(&path).expect("建临时测试目录");
        TempTestDir(path)
    }

    fn path(&self) -> String {
        self.0.to_str().expect("临时路径应为 UTF-8").to_string()
    }

    fn file(&self, rel: &str, contents: &str) {
        std::fs::write(self.0.join(rel), contents).expect("写临时测试文件");
    }
}

impl Drop for TempTestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn stderr_fixture(expected: &str) -> TempTestDir {
    let d = TempTestDir::new();
    d.file("a.lfz", "#42\n;\nlet z = 5\n;\n");
    let manifest = format!(
        r#"{{"cases":[{{"path":"a.lfz","attach":true,"expect":{{"stderr":"{expected}"}}}}]}}"#
    );
    d.file("cases.json", &manifest);
    d
}

#[test]
fn test_expect_stderr_match_passes_without_echo_or_count_change() {
    let d = stderr_fixture(r"a.lfz.(top).z: 5\n");
    let r = run_lfz(&["test", &d.path()]);
    assert_eq!(r.code, 0, "stdout={:?} stderr={:?}", r.stdout, r.stderr);
    assert!(r.stdout.contains("PASS"), "stdout={:?}", r.stdout);
    assert!(r.stdout.contains("共 1 个用例，通过 1"), "stdout={:?}", r.stdout);
    assert!(
        !r.stdout.contains("a.lfz.(top).z: 5"),
        "期望 stderr 已被捕获，不得回显：stdout={:?}",
        r.stdout
    );
    assert!(r.stderr.is_empty(), "stderr={:?}", r.stderr);
}

#[test]
fn test_expect_stderr_json_stays_single_line_and_counts() {
    let d = stderr_fixture(r"a.lfz.(top).z: 5\n");
    let r = run_lfz(&["test", "--json", &d.path()]);
    assert_eq!(r.code, 0, "stdout={:?} stderr={:?}", r.stdout, r.stderr);
    assert_eq!(r.stdout.lines().count(), 1, "stdout={:?}", r.stdout);
    assert!(r.stdout.contains(r#""total":1"#), "stdout={:?}", r.stdout);
    assert!(r.stdout.contains(r#""passed":1"#), "stdout={:?}", r.stdout);
    assert!(r.stdout.contains(r#""verdict":"PASS""#), "stdout={:?}", r.stdout);
    assert!(
        !r.stdout.contains("a.lfz.(top).z"),
        "程序输出不得混入 runner JSON：stdout={:?}",
        r.stdout
    );
}

#[test]
fn test_expect_stderr_mismatch_is_fail_with_diff_and_offset() {
    let d = stderr_fixture(r"a.lfz.(top).z: 6\n");
    let r = run_lfz(&["test", &d.path()]);
    assert_eq!(r.code, 1, "stdout={:?} stderr={:?}", r.stdout, r.stderr);
    assert!(r.stdout.contains("FAIL"), "stdout={:?}", r.stdout);
    assert!(r.stdout.contains("stderr 不匹配"), "stdout={:?}", r.stdout);
    assert!(r.stdout.contains("首个差异：字节偏移 15"), "stdout={:?}", r.stdout);
    assert!(r.stdout.contains("期望 17 字节"), "stdout={:?}", r.stdout);
    assert!(r.stdout.contains("实际 17 字节"), "stdout={:?}", r.stdout);
    assert!(
        r.stdout.contains("通过 0，失败 1，错误 0"),
        "stderr 失败必须计入 failed 而非 errored：{:?}",
        r.stdout
    );

    let j = run_lfz(&["test", "--json", &d.path()]);
    assert_eq!(j.code, 1, "stdout={:?}", j.stdout);
    assert_eq!(j.stdout.lines().count(), 1, "stdout={:?}", j.stdout);
    assert!(j.stdout.contains(r#""failed":1"#), "stdout={:?}", j.stdout);
    assert!(j.stdout.contains(r#""errored":0"#), "stdout={:?}", j.stdout);
    assert!(j.stdout.contains(r#""stderr_diff":{"offset":15"#), "stdout={:?}", j.stdout);
}

/// V2 REPL：`;` 独占行跨多行累积，闭合后打印 `<repl>.(top).变量: 值`。
#[test]
fn repl_semicolon_scope_prints_multiline_with_repl_name() {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new(LFZ_BIN)
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("无法启动 {LFZ_BIN}: {e}"));
    child
        .stdin
        .as_mut()
        .expect("stdin 管道")
        .write_all(b";\nlet q = 1\n;\n:quit\n")
        .expect("写 REPL stdin");
    let output = child.wait_with_output().expect("等待 REPL");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stdout={stdout:?} stderr={stderr:?}");
    assert!(stdout.contains("<repl>.(top).q: 1\n"), "stdout={stdout:?}");
    assert!(stderr.is_empty(), "stderr={stderr:?}");
}

/// `run` 后跟非 `.lfz` 文件仍按旧行为读取（不校验扩展名；非 `.lfz` 无 `#42` 要求）→ 正常执行。
/// 证明裸文件入口的扩展名收紧**没有**波及 `run` 子命令（向后兼容）。
#[test]
fn run_subcommand_does_not_restrict_extension() {
    let p = std::env::temp_dir().join(format!("lfz_run_nonlfz_{}.txt", std::process::id()));
    std::fs::write(&p, "print(\"hi\")\n").expect("写文件");
    let ps = p.to_str().expect("路径应为 UTF-8");

    let r = run_lfz(&["run", ps]);
    let _ = std::fs::remove_file(&p);

    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    assert!(r.stdout.contains("hi"), "stdout={:?}", r.stdout);
    assert!(
        !r.stderr.contains("只支持 .lfz"),
        "run 不应施加扩展名限制：stderr={:?}",
        r.stderr
    );
}
