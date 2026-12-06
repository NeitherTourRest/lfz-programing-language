"""Independent acceptance for app/t30_orders/main.lfz (T30 order report).

Usage:
    python -B app/t30_orders/verify.py --binary dist/lfz.exe

The default --expected-sha is the released V2 binary (lfz 2.0.0,
7088db02...fbd39). To audit an older v1.4.0 build you must pass BOTH the old
binary and its SHA explicitly, e.g.
    --binary dist/archive/lfz-v1.4.0.exe --expected-sha e7c2cd40...a8194

For every fixed fixture this script runs the *given* LFZ binary, then compares
its output byte-for-byte with a Python standard-library implementation of the
T30 contract:
  * one strict CSV reader (BOM, CRLF/LF, quotes, width, header checks),
  * a single-pass group sum that only converts the amount of matching rows,
  * deterministic compact JSON (UTF-8 key order, no trailing newline).

The raw stdout/stderr/exit of each case and an aggregate results.json are saved
under the project directory Temp/T30-orders-candidate-02/ (override with --work;
the directory name is the historical T30 label, unrelated to the V2 candidate).
Any failing case makes this script exit non-zero. It also pins the binary SHA-256
before and after the run so it can never silently use a rebuilt target executable.
"""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MAIN = ROOT / "app" / "t30_orders" / "main.lfz"
# Evidence defaults to a fixed directory; a default run never overwrites the
# historical candidate-01 evidence that once lived in Temp/T30-orders/.
DEFAULT_WORK = ROOT / "Temp" / "T30-orders-candidate-02"
# Released V2 binary (lfz 2.0.0). Older builds must be audited explicitly:
#   --binary dist/archive/lfz-v1.4.0.exe --expected-sha e7c2cd40...a8194  (v1.4.0)
EXPECTED_SHA = "7088db021fd0ab048c013702f5d50788787ddfe27e939bb35bbfc5f3225fbd39"
I64_MIN = -(2 ** 63)
I64_MAX = 2 ** 63 - 1

# Rust str::trim() uses Unicode White_Space; mirror that exact set.
RUST_WS = set("\t\n\x0b\x0c\r \x85\xa0\u1680")
RUST_WS.update(chr(c) for c in range(0x2000, 0x200B))
RUST_WS.update({"\u2028", "\u2029", "\u202f", "\u205f", "\u3000"})


class OracleError(Exception):
    """Raised by the Python oracle for any contract violation."""

    def __init__(self, kind, reason):
        super().__init__(reason)
        self.kind = kind
        self.reason = reason


def rust_trim(text):
    start = 0
    end = len(text)
    while start < end and text[start] in RUST_WS:
        start += 1
    while end > start and text[end - 1] in RUST_WS:
        end -= 1
    return text[start:end]


def parse_i64(text):
    """Contract integer parse: rust trim, one optional sign, ASCII digits, i64."""
    body = rust_trim(text)
    if body == "":
        raise OracleError("Integer", "空字段不是整数")
    negative = False
    if body[0] in "+-":
        negative = body[0] == "-"
        body = body[1:]
    if body == "" or any(ch < "0" or ch > "9" for ch in body):
        raise OracleError("Integer", "字段不是合法 i64 十进制整数")
    value = int(body)
    if negative:
        value = -value
    if value < I64_MIN or value > I64_MAX:
        raise OracleError("Integer", "字段超出 i64 范围")
    return value


def parse_csv(raw):
    """Strict T30 CSV state machine. Returns list[list[str]] of records."""
    if raw.startswith(b"\xef\xbb\xbf"):
        raw = raw[3:]
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        raise OracleError("InvalidUtf8", "不是合法 UTF-8")

    records = []
    fields = []
    chars = []
    state = "Start"  # Start | Bare | Quoted | AfterQuote
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if state == "Start":
            if ch == ",":
                fields.append("")
                i += 1
            elif ch == '"':
                state = "Quoted"
                i += 1
            elif ch == "\n":
                fields.append("")
                records.append(fields)
                fields = []
                i += 1
            elif ch == "\r":
                if i + 1 < n and text[i + 1] == "\n":
                    fields.append("")
                    records.append(fields)
                    fields = []
                    i += 2
                else:
                    raise OracleError("BareCr", "裸 CR 非法")
            else:
                chars = [ch]
                state = "Bare"
                i += 1
        elif state == "Bare":
            if ch == ",":
                fields.append("".join(chars))
                chars = []
                state = "Start"
                i += 1
            elif ch == '"':
                raise OracleError("QuoteInBare", "未加引号字段中出现双引号")
            elif ch == "\n":
                fields.append("".join(chars))
                chars = []
                records.append(fields)
                fields = []
                state = "Start"
                i += 1
            elif ch == "\r":
                if i + 1 < n and text[i + 1] == "\n":
                    fields.append("".join(chars))
                    chars = []
                    records.append(fields)
                    fields = []
                    state = "Start"
                    i += 2
                else:
                    raise OracleError("BareCr", "裸 CR 非法")
            else:
                chars.append(ch)
                i += 1
        elif state == "Quoted":
            if ch == '"':
                state = "AfterQuote"
                i += 1
            elif ch == "\r":
                if i + 1 < n and text[i + 1] == "\n":
                    chars.append("\r")
                    chars.append("\n")
                    i += 2
                else:
                    raise OracleError("BareCr", "裸 CR 非法")
            else:
                chars.append(ch)
                i += 1
        else:  # AfterQuote
            if ch == '"':
                chars.append('"')
                state = "Quoted"
                i += 1
            elif ch == ",":
                fields.append("".join(chars))
                chars = []
                state = "Start"
                i += 1
            elif ch == "\n":
                fields.append("".join(chars))
                chars = []
                records.append(fields)
                fields = []
                state = "Start"
                i += 1
            elif ch == "\r":
                if i + 1 < n and text[i + 1] == "\n":
                    fields.append("".join(chars))
                    chars = []
                    records.append(fields)
                    fields = []
                    state = "Start"
                    i += 2
                else:
                    raise OracleError("BareCr", "裸 CR 非法")
            else:
                raise OracleError("AfterQuote", "闭合引号后只能是逗号或记录结束")

    if state == "Quoted":
        raise OracleError("UnclosedQuote", "引号字段未闭合")
    if state == "Start":
        if fields:  # ended on a comma: one pending empty field
            fields.append("")
            records.append(fields)
    else:  # Bare or AfterQuote: flush the final field/record
        fields.append("".join(chars))
        records.append(fields)
    return records


def oracle_group_sum(raw, config):
    """Return the expected compact JSON text (no trailing newline)."""
    records = parse_csv(raw)
    if not records:
        raise OracleError("MissingHeader", "缺少标题记录")
    header = records[0]
    seen = set()
    for name in header:
        if name == "":
            raise OracleError("EmptyHeader", "标题不能为空")
        if name in seen:
            raise OracleError("DuplicateHeader", "标题重复")
        seen.add(name)

    def column(name):
        if name not in header:
            raise OracleError("MissingColumn", "标题缺少字段：" + name)
        return header.index(name)

    where_col = column(config["where"])
    group_col = column(config["group"])
    sum_col = column(config["sum"])

    totals = {}
    for record in records[1:]:
        if len(record) != len(header):
            raise OracleError("Width", "字段数不匹配")
        if record[where_col] != config["equals"]:
            continue
        amount = parse_i64(record[sum_col])
        key = record[group_col]
        current = totals.get(key, 0) + amount
        if current < I64_MIN or current > I64_MAX:
            raise OracleError("CsvSum", "CSV 求和超出 i64 范围")
        totals[key] = current

    return json.dumps(
        totals, ensure_ascii=False, sort_keys=True, separators=(",", ":")
    )


# --- fixed fixtures -------------------------------------------------------

NORMAL = (
    "region,amount,status\n"
    "东,12,paid\n"
    "西,5,paid\n"
    "东,-2,paid\n"
    "北,7,void\n"
    "南,3,paid\n"
).encode("utf-8")

QUOTED_UNICODE = (
    "region,amount,status\n"
    '"东,区",10,paid\n'
    '"say ""hi""",20,paid\n'
    "🙂区,-5,paid\n"
    '"东,区",5,paid\n'
    '",",1,paid\n'
).encode("utf-8")

EMPTY_RESULT = (
    "region,amount,status\n"
    "东,12,void\n"
    "西,5,void\n"
).encode("utf-8")

NEGATIVES_ZERO = (
    "region,amount,status\n"
    "东,5,paid\n"
    "东,-5,paid\n"
    "西,-3,paid\n"
    "西,3,paid\n"
    "北,-10,paid\n"
).encode("utf-8")

CUSTOM_BOM_CRLF = (
    b"\xef\xbb\xbfstate,zone,cents,ignored\r\n"
    b'PAID,"A,B",100,x\r\n'
    b"PAID,A,250,y\r\n"
    b"paid,A,999,z\r\n"
    b"PAID,A,-50,w\r\n"
)

HEADER_ONLY = "region,amount,status\n".encode("utf-8")
EMPTY_FILE = b""
BAD_UNCLOSED = "region,amount,status\n\"东,12,paid\n".encode("utf-8")
BAD_WIDTH = "region,amount,status\n东,12\n".encode("utf-8")
BAD_DUP_HEADER = "region,region,status\n东,西,paid\n".encode("utf-8")
BAD_AMOUNT = "region,amount,status\n东,not-an-int,paid\n".encode("utf-8")

DEFAULT_CONFIG = {"where": "status", "equals": "paid", "group": "region", "sum": "amount"}

CASES = [
    {"name": "normal", "kind": "success", "csv": NORMAL, "config": DEFAULT_CONFIG},
    {"name": "quoted_unicode", "kind": "success", "csv": QUOTED_UNICODE, "config": DEFAULT_CONFIG},
    {"name": "empty_result", "kind": "success", "csv": EMPTY_RESULT, "config": DEFAULT_CONFIG},
    {"name": "header_only", "kind": "success", "csv": HEADER_ONLY, "config": DEFAULT_CONFIG},
    {"name": "negatives_zero", "kind": "success", "csv": NEGATIVES_ZERO, "config": DEFAULT_CONFIG},
    {
        "name": "custom_columns_bom_crlf",
        "kind": "success",
        "csv": CUSTOM_BOM_CRLF,
        "config": {"where": "state", "equals": "PAID", "group": "zone", "sum": "cents"},
    },
    {"name": "help", "kind": "help"},
    {
        "name": "invalid_missing_output",
        "kind": "fail",
        "csv": NORMAL,
        "config": DEFAULT_CONFIG,
        "omit_output": True,
        "expect_stderr": "missing --output",
    },
    {
        "name": "invalid_unknown_arg",
        "kind": "fail",
        "csv": NORMAL,
        "config": DEFAULT_CONFIG,
        "extra_args": ["--bogus"],
        "expect_stderr": "unknown argument",
    },
    {
        "name": "bad_csv_unclosed",
        "kind": "fail",
        "csv": BAD_UNCLOSED,
        "config": DEFAULT_CONFIG,
        "expect_stderr": "引号字段未闭合",
        "oracle_raises": True,
    },
    {
        "name": "bad_csv_width",
        "kind": "fail",
        "csv": BAD_WIDTH,
        "config": DEFAULT_CONFIG,
        "expect_stderr": "字段数不匹配",
        "oracle_raises": True,
    },
    {
        "name": "bad_header_duplicate",
        "kind": "fail",
        "csv": BAD_DUP_HEADER,
        "config": DEFAULT_CONFIG,
        "expect_stderr": "标题重复",
        "oracle_raises": True,
    },
    {
        "name": "empty_file",
        "kind": "fail",
        "csv": EMPTY_FILE,
        "config": DEFAULT_CONFIG,
        "expect_stderr": "缺少标题记录",
        "oracle_raises": True,
    },
    {
        "name": "bad_amount",
        "kind": "fail",
        "csv": BAD_AMOUNT,
        "config": DEFAULT_CONFIG,
        "expect_stderr": "不是合法 i64",
        "oracle_raises": True,
    },
    {
        "name": "output_io_fail",
        "kind": "fail",
        "csv": NORMAL,
        "config": DEFAULT_CONFIG,
        "output_subpath": "no_such_dir/out.json",
        "expect_stderr": "无法写入",
    },
]


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def decode(data):
    return data.decode("utf-8", errors="replace")


def build_args(case, input_path, output_path):
    if case["kind"] == "help":
        return ["--help"]
    args = ["--input", str(input_path)]
    if not case.get("omit_output"):
        args += ["--output", str(output_path)]
    config = case.get("config") or DEFAULT_CONFIG
    if config != DEFAULT_CONFIG:
        args += [
            "--where", config["where"],
            "--equals", config["equals"],
            "--group", config["group"],
            "--sum", config["sum"],
        ]
    args += case.get("extra_args", [])
    return args


def run_case(binary, work, case, shared_env):
    name = case["name"]
    case_dir = work / "cases" / name
    case_dir.mkdir(parents=True, exist_ok=True)
    input_path = case_dir / "input.csv"
    output_path = case_dir / case.get("output_subpath", "output.json")
    if case.get("csv") is not None:
        input_path.write_bytes(case["csv"])

    expected_text = None
    oracle_error = None
    if case["kind"] == "success":
        expected_text = oracle_group_sum(case["csv"], case["config"])
        (case_dir / "expected.json").write_text(expected_text, encoding="utf-8")
    elif case.get("oracle_raises"):
        try:
            oracle_group_sum(case["csv"], case["config"])
        except OracleError as exc:
            oracle_error = f"{exc.kind}: {exc.reason}"
        else:
            raise AssertionError(f"{name}: oracle expected a CSV error but parsed cleanly")

    args = build_args(case, input_path, output_path)
    command = [str(binary), "run", str(MAIN), "--"] + args
    timeout = 60
    try:
        proc = subprocess.run(
            command,
            capture_output=True,
            cwd=str(ROOT),
            timeout=timeout,
            env=shared_env,
            creationflags=0x08000000 if os.name == "nt" else 0,
        )
        timed_out = False
    except subprocess.TimeoutExpired as exc:
        proc = None
        stdout = exc.stdout or b""
        stderr = exc.stderr or b""
        exit_code = None
        timed_out = True

    if proc is not None:
        stdout, stderr, exit_code = proc.stdout, proc.stderr, proc.returncode

    (case_dir / "argv.json").write_text(
        json.dumps(command, ensure_ascii=False, indent=2), encoding="utf-8"
    )
    (case_dir / "stdout.bin").write_bytes(stdout)
    (case_dir / "stderr.bin").write_bytes(stderr)
    (case_dir / "stdout.txt").write_text(decode(stdout), encoding="utf-8")
    (case_dir / "stderr.txt").write_text(decode(stderr), encoding="utf-8")
    (case_dir / "exit.txt").write_text(str(exit_code), encoding="utf-8")

    out_text = decode(stdout)
    err_text = decode(stderr)
    record = {
        "name": name,
        "kind": case["kind"],
        "argv": command,
        "exit": exit_code,
        "timed_out": timed_out,
        "passed": False,
        "oracle_error": oracle_error,
    }

    if timed_out:
        record["error"] = f"timeout after {timeout}s"
        return record

    if case["kind"] == "success":
        if exit_code != 0:
            raise AssertionError(f"{name}: expected exit 0, got {exit_code}: {err_text}")
        if not output_path.is_file():
            raise AssertionError(f"{name}: output file was not created")
        actual = output_path.read_bytes()
        (case_dir / "output.json").write_bytes(actual)
        expected_bytes = expected_text.encode("utf-8")
        if actual != expected_bytes:
            raise AssertionError(
                f"{name}: output mismatch\n  expected={expected_bytes!r}\n  actual  ={actual!r}"
            )
        if actual.endswith(b"\n") or actual.endswith(b"\r"):
            raise AssertionError(f"{name}: output must not end with a newline")
        record.update(output_bytes=len(actual), output_sha256=hashlib.sha256(actual).hexdigest())
    elif case["kind"] == "help":
        if exit_code != 0:
            raise AssertionError(f"{name}: expected exit 0, got {exit_code}: {err_text}")
        if "usage:" not in out_text:
            raise AssertionError(f"{name}: help output missing 'usage:'")
        if output_path.exists():
            raise AssertionError(f"{name}: help must not create an output file")
    else:  # fail
        if exit_code == 0:
            raise AssertionError(f"{name}: expected non-zero exit, got 0")
        if output_path.exists():
            raise AssertionError(f"{name}: failed run must not leave an output file")
        if case["expect_stderr"] not in err_text:
            raise AssertionError(
                f"{name}: stderr missing {case['expect_stderr']!r}; got {err_text!r}"
            )
        record["stderr_has"] = case["expect_stderr"]

    record["passed"] = True
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path,
                        help="LFZ binary to audit (default in docs: dist/lfz.exe)")
    parser.add_argument("--expected-sha", default=EXPECTED_SHA,
                        help="expected binary SHA-256 (default: released V2; v1.4.0 must be explicit)")
    parser.add_argument("--work", type=Path, default=DEFAULT_WORK, help="evidence directory")
    args = parser.parse_args()

    binary = args.binary.resolve()
    if not binary.is_file():
        print(f"error: binary not found: {binary}", file=sys.stderr)
        return 2

    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    cases_dir = work / "cases"
    if cases_dir.exists():
        shutil.rmtree(cases_dir)
    cases_dir.mkdir(parents=True)
    tmp_dir = work / "tmp"
    tmp_dir.mkdir(parents=True, exist_ok=True)
    if not MAIN.is_file():
        print(f"error: app not found: {MAIN}", file=sys.stderr)
        return 2

    sha_before = sha256(binary)
    results = {
        "binary": str(binary),
        "binary_bytes": binary.stat().st_size,
        "sha256_before": sha_before,
        "sha256_after": None,
        "expected_sha256": args.expected_sha.lower(),
        "main": str(MAIN.relative_to(ROOT)),
        "cases": [],
        "status": "running",
    }
    results_path = work / "results.json"

    def save():
        results_path.write_text(
            json.dumps(results, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
        )

    save()
    if sha_before != args.expected_sha.lower():
        results.update(status="failed", error="binary SHA does not match expected")
        save()
        print(
            f"error: binary SHA {sha_before} != expected {args.expected_sha.lower()}",
            file=sys.stderr,
        )
        return 2

    shared_env = dict(os.environ)
    shared_env["TEMP"] = str(tmp_dir)
    shared_env["TMP"] = str(tmp_dir)

    failed = False
    try:
        for case in CASES:
            try:
                record = run_case(binary, work, case, shared_env)
            except AssertionError as exc:
                failed = True
                record = {
                    "name": case["name"],
                    "kind": case["kind"],
                    "passed": False,
                    "error": str(exc),
                }
            except BaseException as exc:  # noqa: BLE001 - record unexpected failures
                failed = True
                record = {
                    "name": case["name"],
                    "kind": case["kind"],
                    "passed": False,
                    "error": repr(exc),
                }
            results["cases"].append(record)
            save()
            flag = "PASS" if record["passed"] else "FAIL"
            print(f"[{flag}] {record['name']}")

        sha_after = sha256(binary)
        results["sha256_after"] = sha_after
        if sha_after != sha_before:
            failed = True
            results["error"] = "binary SHA changed during the run"
        results["status"] = "failed" if failed else "completed"
    finally:
        results["passed"] = sum(1 for c in results["cases"] if c.get("passed"))
        results["total"] = len(results["cases"])
        save()

    print(
        json.dumps(
            {
                "status": results["status"],
                "total": results["total"],
                "passed": results["passed"],
                "results": str(results_path.relative_to(ROOT)),
            },
            ensure_ascii=False,
        )
    )
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
