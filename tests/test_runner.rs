//! `lfz test` 端到端集成测试（**无第三方依赖**：`std::process::Command` 调用编译出的二进制）。
//!
//! 覆盖：默认发现（T-R4）、缺 `#42` → error（T-R1）、清单期望（T-R2）、
//! `check` 非致命（T-R3 / A4）、退出码（D-008）。契约见 `docs/spec/interface-contract.md` §11.2
//! 与 `docs/tooling/runner-contract.md`。
//!
//! 所有夹具均建于**系统临时目录**并在 `Drop` 时删除，**不在项目内**留任何文件。

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// 编译出的 `lfz` 二进制（Cargo 为集成测试注入的绝对路径）。
const LFZ_BIN: &str = env!("CARGO_BIN_EXE_lfz");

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
            "lfz_e2e_{}_{}_{}",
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

/// 一次运行的捕获结果。
struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

/// 在 `cwd` 下运行 `lfz <args...>`。
fn run_in(cwd: &Path, args: &[&str]) -> Run {
    let output = Command::new(LFZ_BIN)
        .current_dir(cwd)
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
// T-R4：默认发现 `tests/**/*.lfz`（cwd 下的 tests/）
// ---------------------------------------------------------------------------

#[test]
fn default_discovery_reports_mixed_pass_and_fail() {
    let d = TempDir::new();
    d.file("tests/a_pass.lfz", "#42\nassert(true, \"ok\")\n");
    d.file("tests/b_fail.lfz", "#42\nassert(false, \"boom\")\n");
    let r = run_in(d.path(), &["test"]);

    assert_eq!(r.code, 1, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("PASS"), "stdout={}", r.stdout);
    assert!(r.stdout.contains("FAIL"), "stdout={}", r.stdout);
    assert!(
        r.stdout.contains("通过 1，失败 1，错误 0"),
        "stdout={}",
        r.stdout
    );
}

#[test]
fn nested_and_fixtures_exclusion() {
    let d = TempDir::new();
    d.file("tests/sub/deep.lfz", "#42\nassert(true, \"ok\")\n");
    d.file("tests/fixtures/neg.lfz", "no preamble\n"); // 排除，不得被发现
    let r = run_in(d.path(), &["test"]);

    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    assert_eq!(
        r.stdout.matches("PASS").count(),
        1,
        "仅 sub/deep.lfz 应被运行：{}",
        r.stdout
    );
}

// ---------------------------------------------------------------------------
// T-R1：`.lfz` 缺 `#42` → error（退出码 2）
// ---------------------------------------------------------------------------

#[test]
fn missing_preamble_in_tests_is_error_exit_2() {
    let d = TempDir::new();
    d.file("tests/no_pre.lfz", "print(\"x\")\n");
    let r = run_in(d.path(), &["test"]);

    assert_eq!(r.code, 2, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("ERROR"), "stdout={}", r.stdout);
    assert!(
        r.stdout.contains("CosmosAnswerError"),
        "stdout={}",
        r.stdout
    );
}

// ---------------------------------------------------------------------------
// T-R3 / A4：`check` 失败非致命 → PASS + 退出码 0（警告写 stderr）
// ---------------------------------------------------------------------------

#[test]
fn check_failure_is_non_fatal_pass() {
    let d = TempDir::new();
    d.file(
        "tests/soft.lfz",
        "#42\ncheck(false, \"soft\")\nassert(true, \"still ok\")\n",
    );
    let r = run_in(d.path(), &["test"]);

    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("PASS"), "stdout={}", r.stdout);
    assert!(
        r.stderr.contains("check 失败：soft"),
        "check 警告应写 stderr：stderr={}",
        r.stderr
    );
}

// ---------------------------------------------------------------------------
// T-R2：清单声明期望错误类 → 负例判为 PASS
// ---------------------------------------------------------------------------

#[test]
fn manifest_negative_fixture_passes() {
    let d = TempDir::new();
    d.file("tests/fixtures/neg.lfz", "print(\"no preamble\")\n");
    d.file(
        "tests/cases.json",
        r#"{ "cases": [ { "path": "fixtures/neg.lfz", "expect": { "error": "CosmosAnswerError" } } ] }"#,
    );
    let r = run_in(d.path(), &["test"]);

    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("PASS"), "stdout={}", r.stdout);
}

// ---------------------------------------------------------------------------
// 显式路径参数：目录名 → 发现；文件 → 直接运行
// ---------------------------------------------------------------------------

#[test]
fn explicit_directory_argument() {
    let d = TempDir::new();
    d.file("cases/one.lfz", "#42\nassert(true, \"ok\")\n");
    let sub = d.path().join("cases");
    let sub = sub.to_str().expect("路径应为 UTF-8");
    let r = run_in(d.path(), &["test", sub]);

    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("PASS"), "stdout={}", r.stdout);
}

// ---------------------------------------------------------------------------
// CLI：`--help` 必须列出 `lfz test`
// ---------------------------------------------------------------------------

#[test]
fn help_mentions_test_subcommand() {
    let r = run_in(std::env::temp_dir().as_path(), &["--help"]);
    assert_eq!(r.code, 0, "stderr={}", r.stderr);
    assert!(r.stdout.contains("lfz test"), "stdout={}", r.stdout);
}

// ---------------------------------------------------------------------------
// `--json`（P4.2）：stdout 只写一行 JSON；人类可读报告不出现；退出码同 D-008
// ---------------------------------------------------------------------------

/// 汇总结论之前的顶层标量区（避免与 `cases` 内嵌字段混淆）。
fn head(json: &str) -> &str {
    json.find("\"cases\"").map_or(json, |i| &json[..i])
}

/// 混合通过 / 失败：逐用例判定内嵌 `cases`，汇总计数正确，退出码 1。
#[test]
fn json_mixed_pass_and_fail() {
    let d = TempDir::new();
    d.file("tests/a_pass.lfz", "#42\nassert(true, \"ok\")\n");
    d.file("tests/b_fail.lfz", "#42\nassert(false, \"boom\")\n");
    let r = run_in(d.path(), &["test", "--json"]);

    assert_eq!(r.code, 1, "stdout={} stderr={}", r.stdout, r.stderr);
    assert_eq!(r.stdout.lines().count(), 1, "stdout 应只有一行 JSON：{}", r.stdout);
    let h = head(&r.stdout);
    assert!(h.contains(r#""ok":false"#), "{}", r.stdout);
    assert!(h.contains(r#""total":2"#), "{}", r.stdout);
    assert!(h.contains(r#""passed":1"#), "{}", r.stdout);
    assert!(h.contains(r#""failed":1"#), "{}", r.stdout);
    assert!(h.contains(r#""errored":0"#), "{}", r.stdout);
    assert!(r.stdout.contains(r#""verdict":"PASS""#), "{}", r.stdout);
    assert!(r.stdout.contains(r#""verdict":"FAIL""#), "{}", r.stdout);
    assert!(r.stdout.contains(r#""error":"AssertionError""#), "{}", r.stdout);
    assert!(r.stdout.contains(r#""message":"断言失败：boom""#), "{}", r.stdout);
    // 人类可读报告不得混入 stdout。
    assert!(!r.stdout.contains("汇总"), "{}", r.stdout);
}

/// 全部通过：`ok:true`、退出码 0。
#[test]
fn json_all_pass_exit_0() {
    let d = TempDir::new();
    d.file("tests/a.lfz", "#42\nassert(true, \"ok\")\n");
    let r = run_in(d.path(), &["test", "--json"]);

    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(head(&r.stdout).contains(r#""ok":true"#), "{}", r.stdout);
}

/// 缺 `#42` → ERROR：`errored:1`、`error:"CosmosAnswerError"`、退出码 2。
#[test]
fn json_error_case_reports_class_and_exit_2() {
    let d = TempDir::new();
    d.file("tests/no_pre.lfz", "print(\"x\")\n"); // 加载期失败，print 不执行
    let r = run_in(d.path(), &["test", "--json"]);

    assert_eq!(r.code, 2, "stdout={} stderr={}", r.stdout, r.stderr);
    let h = head(&r.stdout);
    assert!(h.contains(r#""errored":1"#), "{}", r.stdout);
    assert!(r.stdout.contains(r#""verdict":"ERROR""#), "{}", r.stdout);
    assert!(r.stdout.contains(r#""error":"CosmosAnswerError""#), "{}", r.stdout);
    assert!(r.stdout.contains(r#""line":1"#), "{}", r.stdout);
}

/// 环境错误（`tests/` 存在但无用例）→ stdout 为空、诊断写 stderr、退出码 2。
#[test]
fn json_env_error_keeps_stdout_empty() {
    let d = TempDir::new();
    std::fs::create_dir_all(d.path().join("tests")).expect("建空 tests 目录");
    let r = run_in(d.path(), &["test", "--json"]);

    assert_eq!(r.code, 2, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.is_empty(), "环境错误 stdout 应为空：{}", r.stdout);
    assert!(r.stderr.contains("未发现任何测试用例"), "stderr={}", r.stderr);
}

// ---------------------------------------------------------------------------
// P4.2-fix：用例正文 `print` 在 `test --json` 下重定向到 stderr，stdout 恒为唯一合法 JSON
// ---------------------------------------------------------------------------

/// 用例目录含会 `print` 的用例 + `test --json` → stdout **恰为**唯一一个合法 JSON
/// （逐字符等于预期汇总对象），`print` 内容只出现在 **stderr**。
#[test]
fn json_print_case_stdout_is_single_json() {
    const MARK: &str = "__LFZ_PRINT_MARKER__";
    let d = TempDir::new();
    // 默认发现根 = cwd 下 `tests/`，故用例路径恒为相对 `tests/marker.lfz`（与临时目录无关）。
    d.file("tests/marker.lfz", &format!("#42\nprint(\"{MARK}\")\nassert(true, \"ok\")\n"));
    let r = run_in(d.path(), &["test", "--json"]);

    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    // stdout 逐字符 = 预期汇总 JSON（唯一一行、合法 JSON），无任何程序输出污染。
    assert_eq!(
        r.stdout,
        concat!(
            r#"{"ok":true,"total":1,"passed":1,"failed":0,"errored":0,"cases":["#,
            r#"{"name":"tests/marker.lfz","path":"tests/marker.lfz","verdict":"PASS"}]}"#,
            "\n"
        ),
        "stdout={:?}",
        r.stdout
    );
    assert!(
        !r.stdout.contains(MARK),
        "print 不得写 stdout：stdout={:?}",
        r.stdout
    );
    assert!(
        r.stderr.contains(MARK),
        "print 应重定向到 stderr：stderr={:?}",
        r.stderr
    );
}

// bug-20261024-V01：有效非空测试集执行前准备 cwd/Temp，不改变 cwd。
#[test]
fn fresh_cwd_io_suite_prepares_temp() {
    for args in [vec!["test"], vec!["test", "--json", "tests"]] {
        let d = TempDir::new();
        d.file(
            "tests/test_v11_io.lfz",
            include_str!("lfz/test_v11_io.lfz"),
        );
        assert!(!d.path().join("Temp").exists());
        let r = run_in(d.path(), &args);
        assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
        assert!(r.stderr.is_empty(), "stderr={}", r.stderr);
        assert_eq!(
            std::fs::read(d.path().join("Temp/v11_io_roundtrip.txt")).unwrap(),
            b"",
            "IO 路径必须相对原 cwd，且现有 IO 用例应执行至最后"
        );
        assert!(!d.path().join("tests/Temp").exists());
        if args.contains(&"--json") {
            assert!(head(&r.stdout).contains(r#""passed":1"#), "{}", r.stdout);
            assert_eq!(r.stdout.lines().count(), 1);
        } else {
            assert!(r.stdout.contains("PASS"), "{}", r.stdout);
        }
    }
}

#[test]
fn temp_file_conflict_is_runner_environment_error() {
    for args in [vec!["test"], vec!["test", "--json"]] {
        let d = TempDir::new();
        d.file("Temp", "preserve this file");
        d.file("tests/must_not_run.lfz", "#42\nprint(\"MUST_NOT_RUN\")\n");
        let r = run_in(d.path(), &args);
        assert_eq!(r.code, 2, "stdout={} stderr={}", r.stdout, r.stderr);
        assert!(r.stdout.is_empty(), "stdout={}", r.stdout);
        assert!(r.stderr.contains("lfz test: 无法准备测试工作目录 'Temp'"), "{}", r.stderr);
        assert!(!r.stderr.contains("MUST_NOT_RUN"), "{}", r.stderr);
        assert_eq!(std::fs::read_to_string(d.path().join("Temp")).unwrap(), "preserve this file");
    }
}

#[test]
fn invalid_or_empty_suite_does_not_prepare_temp() {
    for args in [vec!["test", "missing"], vec!["test", "--json"]] {
        let d = TempDir::new();
        std::fs::create_dir_all(d.path().join("tests")).unwrap();
        let r = run_in(d.path(), &args);
        assert_eq!(r.code, 2, "stdout={} stderr={}", r.stdout, r.stderr);
        assert!(r.stdout.is_empty(), "{}", r.stdout);
        assert!(!d.path().join("Temp").exists());
    }
}

// ---------------------------------------------------------------------------
// V2 缺陷修复：capture-child 三态捕获（`expect.stdout` / `expect.stderr` / `expect.msg_contains`）
//
// 程序 `print` 在 capture-child 子进程里进进程内缓冲，经 `stdout_hex` 交给父进程；
// `eprint` / `;` 调试日志 / check 警告走子进程真 stderr。以下用例覆盖评审的两个方向
// （防假通过 / 防假失败）与新增的两个期望字段。
// ---------------------------------------------------------------------------

/// 在临时目录的 `tests/` 下放夹具与清单，运行 `lfz test`。
fn manifest_suite(cases: &[(&str, &str)], manifest: &str) -> TempDir {
    let d = TempDir::new();
    for (rel, body) in cases {
        d.file(&format!("tests/{rel}"), body);
    }
    d.file("tests/cases.json", manifest);
    d
}

/// 方向 A（防假通过）：程序只有 `eprint("golden")`，`expect.stdout` 必须判 FAIL——
/// 真 stderr 不再被当作逻辑 stdout。
#[test]
fn capture_child_eprint_only_never_satisfies_stdout_expectation() {
    let d = manifest_suite(
        &[("fixtures/eprint_only.lfz", "#42\neprint(\"golden\")\n")],
        r#"{ "cases": [ { "path": "fixtures/eprint_only.lfz", "expect": { "stdout": "golden\n" } } ] }"#,
    );
    let r = run_in(d.path(), &["test", "--json"]);
    assert_eq!(r.code, 1, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains(r#""verdict":"FAIL""#), "stdout={}", r.stdout);
    assert!(r.stdout.contains(r#""failed":1"#), "stdout={}", r.stdout);
    assert!(r.stdout.contains(r#""errored":0"#), "stdout={}", r.stdout);
    assert!(!r.stdout.contains("stdout_hex"), "内部字段不得泄漏：{}", r.stdout);
}

/// 方向 B（防假失败）：`print("golden")` + `eprint("diagnostic")`，`expect.stdout` 必须判 PASS——
/// 真 stderr 的噪声不得污染 stdout 比较。
#[test]
fn capture_child_print_with_eprint_noise_still_passes() {
    let d = manifest_suite(
        &[(
            "fixtures/print_noise.lfz",
            "#42\nprint(\"golden\")\neprint(\"diagnostic\")\n",
        )],
        r#"{ "cases": [ { "path": "fixtures/print_noise.lfz", "expect": { "stdout": "golden\n" } } ] }"#,
    );
    let r = run_in(d.path(), &["test"]);
    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("PASS"), "stdout={}", r.stdout);
    assert!(r.stdout.contains("通过 1，失败 0，错误 0"), "stdout={}", r.stdout);
    // 父 runner 的 JSON 仍为单行，且不含内部 `stdout_hex`。
    let j = run_in(d.path(), &["test", "--json"]);
    assert_eq!(j.code, 0, "stdout={} stderr={}", j.stdout, j.stderr);
    assert_eq!(j.stdout.lines().count(), 1, "stdout={}", j.stdout);
    assert!(j.stdout.contains(r#""verdict":"PASS""#), "stdout={}", j.stdout);
    assert!(!j.stdout.contains("stdout_hex"), "内部字段不得泄漏：{}", j.stdout);
}

/// `expect.stderr` 命中：`;` 调试日志走子进程真 stderr，逐字节匹配。
#[test]
fn expect_stderr_matches_debug_log() {
    let d = manifest_suite(
        &[("fixtures/debug_log.lfz", "#42\n;\nlet z = 1\n;\n")],
        r#"{ "cases": [ { "path": "fixtures/debug_log.lfz", "expect": { "stderr": "debug_log.lfz.(top).z: 1\n" } } ] }"#,
    );
    let r = run_in(d.path(), &["test"]);
    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("PASS"), "stdout={}", r.stdout);
}

/// `expect.stderr` 不匹配：首个差异偏移指向值字节，判 FAIL 且计入 failed。
#[test]
fn expect_stderr_mismatch_is_fail_not_error() {
    let d = manifest_suite(
        &[("fixtures/debug_log.lfz", "#42\n;\nlet z = 1\n;\n")],
        r#"{ "cases": [ { "path": "fixtures/debug_log.lfz", "expect": { "stderr": "debug_log.lfz.(top).z: 2\n" } } ] }"#,
    );
    let r = run_in(d.path(), &["test"]);
    assert_eq!(r.code, 1, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("FAIL"), "stdout={}", r.stdout);
    assert!(r.stdout.contains("stderr 不匹配"), "stdout={}", r.stdout);
    assert!(r.stdout.contains("首个差异：字节偏移 23"), "stdout={}", r.stdout);
    assert!(r.stdout.contains("通过 0，失败 1，错误 0"), "stdout={}", r.stdout);

    let j = run_in(d.path(), &["test", "--json"]);
    assert_eq!(j.code, 1, "stdout={}", j.stdout);
    assert!(j.stdout.contains(r#""stderr_diff":{"offset":23"#), "stdout={}", j.stdout);
    assert!(j.stdout.contains(r#""errored":0"#), "stdout={}", j.stdout);
}

/// `expect.msg_contains` 命中：`expect.error` 类 + 错误原因子串双核对。
#[test]
fn expect_msg_contains_hit_passes() {
    let d = manifest_suite(
        &[("fixtures/divzero.lfz", "#42\n1 / 0\n")],
        r#"{ "cases": [ { "path": "fixtures/divzero.lfz", "expect": { "error": "ZeroDivisionError", "msg_contains": "除以零" } } ] }"#,
    );
    let r = run_in(d.path(), &["test"]);
    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("PASS"), "stdout={}", r.stdout);
}

/// `expect.msg_contains` 未命中：类名匹配但原因不符 → FAIL（不是 ERROR）。
#[test]
fn expect_msg_contains_miss_is_fail() {
    let d = manifest_suite(
        &[("fixtures/divzero.lfz", "#42\n1 / 0\n")],
        r#"{ "cases": [ { "path": "fixtures/divzero.lfz", "expect": { "error": "ZeroDivisionError", "msg_contains": "不存在的错误原因" } } ] }"#,
    );
    let r = run_in(d.path(), &["test"]);
    assert_eq!(r.code, 1, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("FAIL"), "stdout={}", r.stdout);
    assert!(r.stdout.contains("通过 0，失败 1，错误 0"), "stdout={}", r.stdout);
}

/// 未声明 `expect.error` 的 `msg_contains` → 清单非法（exit 2），不执行任何用例。
#[test]
fn msg_contains_without_expect_error_is_manifest_error() {
    let d = manifest_suite(
        &[("fixtures/divzero.lfz", "#42\n1 / 0\n")],
        r#"{ "cases": [ { "path": "fixtures/divzero.lfz", "expect": { "msg_contains": "除以零" } } ] }"#,
    );
    let r = run_in(d.path(), &["test"]);
    assert_eq!(r.code, 2, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.is_empty(), "stdout={}", r.stdout);
    assert!(
        r.stderr.contains("'expect.msg_contains' 必须与 'expect.error' 同时声明"),
        "stderr={}",
        r.stderr
    );
}