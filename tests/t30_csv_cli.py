#!/usr/bin/env python3
"""T30 public black-box staging runner. --self-check never launches LFZ or writes data."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = ROOT / "tests/fixtures/t30/ext"
WORK = ROOT / "Temp/T30-blackbox"
EVIDENCE = None
CONFIG = '{"whereField":"status","equals":"paid","groupField":"region","sumField":"amount"}'
ORDERS = "region,amount,status\n东,12,paid\n西,not-an-int,void\n东,-2,paid\n".encode()
CAP = 16777216


def fixture(kind):
    """Only called in execution mode; stream large records, never commit their bytes."""
    samples = {
        "orders": ORDERS,
        "bom": b"\xef\xbb\xbf" + ORDERS,
        "double_bom": b"\xef\xbb\xbf\xef\xbb\xbf" + ORDERS,
        "crlf": ORDERS.replace(b"\n", b"\r\n"),
        "multiline": b'region,amount,status\n"east\nwest",5,paid\n',
        "quotes": b'region,amount,status\n"e""f",5,paid\n',
        "bare_cr": b"region,amount,status\nx,3,paid\rY",
        "bad_utf8": b"region,amount,status\nx,\xff,paid\n",
        "empty": b"",
        "only_header": b"region,amount,status\n",
        "blank_header": b"region,,status\n",
        "duplicate": b"region,amount,region\n",
        "width": b"region,amount,status\nx,3\n",
        "eight_k": b"region,amount,status\n" + b"x" * 8192 + b",3,paid\n",
        "skip": b"region,amount,status\nx,nonsense,void\nx,1,paid\n",
        "bad_amount": b"region,amount,status\nx,1_0,paid\n",
        "max_plus": b"region,amount,status\nx,9223372036854775808,paid\n",
        "min_minus": b"region,amount,status\nx,-9223372036854775809,paid\n",
        "i64_ends": b"region,amount,status\nhi,9223372036854775807,paid\nlo,-9223372036854775808,paid\n",
        "overflow": b"region,amount,status\nx,9223372036854775807,paid\nx,1,paid\nx,-1,paid\n",
        "zero": b"region,amount,status\nx,2,paid\nx,-2,paid\n",
        "no_match": b"region,amount,status\nx,bad,void\n",
        "missing_column": b"region,amount,state\nx,2,paid\n",
    }
    if kind in samples:
        return samples[kind]
    if kind == "limit_n":
        # Three valid selectors, one logical record; terminal LF is not charged.
        return (b"region,amount,status\n" + b"x" * (CAP - 7)
                + b",1,paid\n")
    if kind == "limit_n1":
        # Keep the fixed offset oracle: overflow byte must be in field 1.
        # One logical record of CAP+1 bytes before the terminal LF.
        return b"region,amount,status\n" + b"x" * (CAP + 1) + b"\n"
    if kind == "limit_n1_field3":
        # Regression discriminator: the first over-limit byte is the final
        # 'd' of field 3 ("paid"), not an early field-1 byte. Same record
        # length, byte column and offset as limit_n1, different field.
        return b"region,amount,status\n" + b"x" * (CAP - 6) + b",1,paid\n"
    raise ValueError(kind)


def cases():
    result = []
    def add(cid, script, oracle, *, data=None, value=None, error=None, reason=None, pos=None, script_pos=None, flag=()):
        result.append(dict(id=cid, script=script, oracle=oracle, data=data,
                           value=value, error=error, reason=reason, pos=pos,
                           script_pos=script_pos, flag=flag))
    for cid, script, text in [
        ("R141-four", "record_four_types", "record_four_types_ok\n"),
        ("R141-atomic", "record_atomic", "record_atomic_ok\n"),
        ("R141-capture", "record_capture", "record_capture_ok\n"),
        ("R141-module", "record_module", "record_module_ok\n"),
    ]:
        add(cid, script, "stdout", value=text)
    for cid, script, cls, message, col in [
        ("R141-source", "record_source_error", "TypeError", "记录解构需要 struct 实例", 1),
        ("R141-missing", "record_missing_error", "FieldError", "字段 'x'", 6),
        ("R141-type", "record_type_error", "TypeError", "字段 'x' 期待 int", 6),
        ("R141-duplicate", "record_duplicate_error", "SyntaxError", "重复绑定", 14),
        ("R141-tag", "record_tag_error", "SyntaxError", "不支持类型标签", 9),
        ("R141-var", "record_var_error", "SyntaxError", None, 5),
    ]:
        add(cid, script, "error", error=cls, reason=message, pos=(2, col))
    for kind, expected in [
        ("orders", '[{"amount":"12","region":"东","status":"paid"},{"amount":"not-an-int","region":"西","status":"void"},{"amount":"-2","region":"东","status":"paid"}]\n'),
        ("bom", '[{"amount":"12","region":"东","status":"paid"},{"amount":"not-an-int","region":"西","status":"void"},{"amount":"-2","region":"东","status":"paid"}]\n'),
        ("crlf", '[{"amount":"12","region":"东","status":"paid"},{"amount":"not-an-int","region":"西","status":"void"},{"amount":"-2","region":"东","status":"paid"}]\n'),
        ("double_bom", '[{"amount":"12","status":"paid","\ufeffregion":"东"},{"amount":"not-an-int","status":"void","\ufeffregion":"西"},{"amount":"-2","status":"paid","\ufeffregion":"东"}]\n'),
        ("multiline", '[{"amount":"5","region":"east\\nwest","status":"paid"}]\n'),
        ("quotes", '[{"amount":"5","region":"e\\"f","status":"paid"}]\n'),
        ("only_header", "[]\n"),
    ]:
        add("R142-read-" + kind, "csv_read", "stdout", data=kind, value=expected)
    for kind, expected in [
        ("orders", '{"东":10}\n'), ("bom", '{"东":10}\n'),
        ("crlf", '{"东":10}\n'), ("only_header", "{}\n"),
        ("skip", '{"x":1}\n'), ("i64_ends", '{"hi":9223372036854775807,"lo":-9223372036854775808}\n'),
        ("zero", '{"x":0}\n'), ("no_match", "{}\n"),
        ("eight_k", '{"' + "x" * 8192 + '":3}\n'),
    ]:
        add("R143-group-" + kind, "csv_group", "stdout", data=kind, value=expected)
    add("R143-equivalence", "csv_compare", "stdout", data="orders", value='{"东":10}\n')
    add("R143-pipe", "csv_pipe", "stdout", data="orders", value='{"东":10}\n')
    add("R143-shadow", "csv_shadow", "stdout", data="orders", value="shadow_ok\n")
    for kind, reason, pos in [
        ("empty", "缺少标题记录", (0, 1, 1, 1, 1)),
        ("blank_header", "标题不能为空", (7, 1, 8, 1, 2)),
        ("duplicate", "标题重复", (14, 1, 15, 1, 3)),
        ("width", "字段数不匹配", (21, 2, 1, 2, 1)),
        ("bare_cr", "裸 CR 非法", None),
        ("bad_utf8", "不是合法 UTF-8", None),
        ("limit_n1", "记录超过 16777216 字节上限", (CAP + 21, 2, CAP + 1, 2, 1)),
    ]:
        for entry in ("csv_read", "csv_group"):
            add("R142-" + kind + "-" + entry, entry, "error", data=kind,
                error="ValueError", reason=reason, pos=pos,
                script_pos=(2, 12 if entry == "csv_read" else 14))
    add("R142-limit_n1_field3-csv_read", "csv_read", "error", data="limit_n1_field3",
        error="ValueError", reason="记录超过 16777216 字节上限",
        pos=(CAP + 21, 2, CAP + 1, 2, 3), script_pos=(2, 12))
    add("R142-limit-n", "csv_limit_n", "limit_n", data="limit_n")
    add("R143-missing-column", "csv_group", "error", data="missing_column",
        error="ValueError", reason="标题缺少字段：status")
    for kind in ("bad_amount", "max_plus", "min_minus"):
        add("R143-" + kind, "csv_bad_amount", "attempt", data=kind,
            error="ValueError", reason="字段不是合法 i64 十进制整数")
    add("R143-intermediate-overflow", "csv_overflow", "attempt", data="overflow",
        error="OverflowError", reason="CSV 求和超出 i64 范围")
    for cid, config, cls, reason in [
        ("missing", "{}", "ValueError", "缺少字段：whereField"),
        ("extra", '{"whereField":"status","equals":"paid","groupField":"region","sumField":"amount","z":0}', "ValueError", "含多余字段：z"),
        ("wrong-type", '{"whereField":3,"equals":"paid","groupField":"region","sumField":"amount"}', "TypeError", "whereField"),
    ]:
        add("R143-config-" + cid, "csv_config", "attempt_config", value=config,
            error=cls, reason=reason)
    add("R144-attempt-timeout", "csv_termination", "error", data="orders",
        error="ExecutionLimitError", flag=("--timeout-ms", "0"))
    add("R141-check-only", "record_source_error", "check")
    add("R141-repl-global", "record_capture", "repl")
    return result


def launch(case, args, *, stdin=None, timeout=35):
    """Preserve raw bytes even when the oracle throws or UTF-8 decoding fails."""
    p = subprocess.run(args, input=stdin, cwd=ROOT, capture_output=True,
                       timeout=timeout, check=False)
    if EVIDENCE is not None:
        stem = case["id"]
        (EVIDENCE / (stem + ".stdout")).write_bytes(p.stdout)
        (EVIDENCE / (stem + ".stderr")).write_bytes(p.stderr)
        (EVIDENCE / (stem + ".json")).write_text(json.dumps({
            "id": stem, "args": args, "cwd": str(ROOT), "exit": p.returncode,
            "stdin_sha256": hashlib.sha256(stdin).hexdigest() if stdin is not None else None,
            "stdin_bytes": len(stdin) if stdin is not None else None,
            "stdout_sha256": hashlib.sha256(p.stdout).hexdigest(),
            "stderr_sha256": hashlib.sha256(p.stderr).hexdigest()
        }, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        if stdin is not None:
            (EVIDENCE / (stem + ".stdin")).write_bytes(stdin)
    return p


def run_one(binary, case):
    name = case["script"] + ".lfz"
    script = SCRIPTS / name
    if case["oracle"] == "repl":
        data = (b"let x=1\nfn old() => x\nlet {x: int} = {x: 2}\n"
                b"assert(old() == 2, \"global dynamic\")\nprint(\"REPL_T30_OK\")\n:quit\n")
        p = launch(case, [str(binary), "repl"], stdin=data, timeout=20)
        out = p.stdout.decode("utf-8", "strict")
        err = p.stderr.decode("utf-8", "strict")
        if p.returncode != 0 or out.count("REPL_T30_OK") != 1 or err:
            raise AssertionError(f"REPL expected one marker/exit0, actual exit={p.returncode} out={out[:300]!r} err={err[:300]!r}")
        return {"exit": 0, "stdout": out, "stderr": err, "repl_marker": "REPL_T30_OK"}
    if case["oracle"] == "check":
        p = launch(case, [str(binary), "check", "--json", str(script)], timeout=20)
        out = p.stdout.decode("utf-8", "strict")
        err = p.stderr.decode("utf-8", "strict")
        if p.returncode != 0 or json.loads(out) != {"ok": True, "mode": "check", "executed": False} or err:
            raise AssertionError(f"check expected no execution, actual exit={p.returncode} out={out!r} err={err!r}")
        return {"exit": 0, "stdout": out, "stderr": err, "check": "frontend-only"}
    args = [str(binary), "run", "--json", str(script)]
    if case["flag"]:
        args += list(case["flag"])
    if case["oracle"] == "attempt_config":
        args += ["--", case["value"], str(WORK / "nonexistent.csv")]
    elif case["data"]:
        args += ["--", str(WORK / (case["data"] + ".csv"))]
    completed = launch(case, args)
    stdout = completed.stdout.decode("utf-8", "strict")
    stderr = completed.stderr.decode("utf-8", "strict")
    lines = stdout.splitlines()
    if len(lines) != 1:
        raise AssertionError(f"JSON stdout must be one line, actual={stdout[:300]!r}")
    payload = json.loads(lines[0])
    if case["oracle"] in ("error",):
        if completed.returncode != 2 or payload.get("ok") is not False:
            raise AssertionError(f"expected exit2/error, actual exit={completed.returncode}, json={payload}")
        if payload.get("error") != case["error"]:
            raise AssertionError(f"expected {case['error']}, actual {payload}")
        if case["reason"] and case["reason"] not in payload.get("message", ""):
            raise AssertionError(f"expected reason {case['reason']!r}, actual {payload}")
        if case["pos"] and len(case["pos"]) == 2:
            if (payload.get("line"), payload.get("col")) != case["pos"]:
                raise AssertionError(f"expected script span {case['pos']}, actual {payload}")
        if case["pos"] and len(case["pos"]) == 5:
            nums = tuple(int(x) for x in re.search(
                r"记录 (\d+)，行 (\d+)，字节列 (\d+)，字段 (\d+)，字节偏移 (\d+)",
                payload.get("message", "")).groups())
            offset, line, col, record, field = case["pos"]
            if nums != (record, line, col, field, offset):
                raise AssertionError(f"expected CSV position {case['pos']}, actual {nums}")
        if case["script_pos"]:
            got = (payload.get("line"), payload.get("col"))
            if got != case["script_pos"]:
                raise AssertionError(f"expected script span {case['script_pos']}, actual {got}")
        if stderr:
            raise AssertionError(f"unexpected stderr={stderr[:300]!r}")
    else:
        if completed.returncode != 0 or payload != {"ok": True}:
            raise AssertionError(f"expected success, actual exit={completed.returncode} json={payload}")
        if case["oracle"] == "limit_n":
            # csvRead materializes one record; avoid transmitting 16MiB by using the
            # LFZ assertion fixture below instead of stdout.
            if stderr != "limit_n_ok\n":
                raise AssertionError(f"expected limit_n_ok, actual length={len(stderr)}")
        elif case["oracle"] in ("attempt", "attempt_config"):
            captured = json.loads(stderr.strip())
            if captured.get("class") != case["error"] or case["reason"] not in captured.get("message", ""):
                raise AssertionError(f"expected {case['error']}/{case['reason']}, actual {captured}")
        elif stderr != case["value"]:
            raise AssertionError(f"expected stdout body {str(case['value'])[:120]!r}, actual {stderr[:120]!r}")
    return {"exit": completed.returncode, "stdout": stdout, "stderr": stderr, "json": payload}


def self_check():
    all_cases = cases()
    ids = [c["id"] for c in all_cases]
    assert len(ids) == len(set(ids)), "duplicate case ID"
    for c in all_cases:
        f = SCRIPTS / (c["script"] + ".lfz")
        assert f.is_file() and f.read_bytes().startswith(b"#42\n"), f
        assert c["data"] is None or c["data"] in {
            "orders", "bom", "double_bom", "crlf", "multiline", "quotes", "only_header",
            "eight_k", "skip", "i64_ends", "zero", "no_match", "empty",
            "blank_header", "duplicate", "width", "bare_cr", "bad_utf8",
            "limit_n", "limit_n1", "limit_n1_field3", "missing_column", "bad_amount",
            "max_plus", "min_minus", "overflow"
        }, c
    print(f"STATIC ONLY: {len(all_cases)} cases / {len({c['script'] for c in all_cases})} scripts; LFZ NOT RUN")


def file_sha256(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def main():
    global WORK, EVIDENCE
    p = argparse.ArgumentParser()
    p.add_argument("--binary", type=Path, help="explicit frozen release candidate")
    p.add_argument("--output-dir", type=Path, help="new, never-overwritten project Temp run directory")
    p.add_argument("--self-check", action="store_true", help="no LFZ/no fixture generation")
    opts = p.parse_args()
    self_check()
    if opts.self_check:
        return 0
    if not opts.binary:
        p.error("--binary is required for execution")
    binary = opts.binary.resolve(strict=True)
    if not binary.is_file():
        p.error("candidate must be a regular file")
    candidate_pre = file_sha256(binary)
    if opts.output_dir:
        WORK = opts.output_dir.resolve()
        if not WORK.is_relative_to(ROOT / "Temp"):
            p.error("--output-dir must be within this project's Temp")
        WORK.mkdir(parents=True, exist_ok=False)
    else:
        WORK.mkdir(parents=True, exist_ok=True)
    EVIDENCE = WORK / "raw"
    EVIDENCE.mkdir(exist_ok=True)
    all_cases = cases()
    (WORK / "case-spec.json").write_text(
        json.dumps(all_cases, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    snapshots = WORK / "sources"
    snapshots.mkdir(exist_ok=True)
    source_hashes = {}
    for f in sorted(SCRIPTS.glob("*.lfz")):
        data = f.read_bytes()
        (snapshots / f.name).write_bytes(data)
        source_hashes[f.name] = hashlib.sha256(data).hexdigest()
    (WORK / "source-sha256.json").write_text(json.dumps(source_hashes, indent=2) + "\n", encoding="utf-8")
    input_hashes = {}
    for kind in sorted({c["data"] for c in all_cases if c["data"]}):
        data = fixture(kind)
        (WORK / (kind + ".csv")).write_bytes(data)
        input_hashes[kind] = {"sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data)}
    (WORK / "input-sha256.json").write_text(
        json.dumps(input_hashes, indent=2) + "\n", encoding="utf-8")
    report = {"candidate": str(binary), "status": "EXECUTED",
              "candidate_sha256_pre": candidate_pre, "cases": []}
    for c in all_cases:
        try:
            observed = run_one(binary, c)
            row = {"id": c["id"], "status": "PASS", "observed": observed}
        except Exception as exc:
            row = {"id": c["id"], "status": "FAIL", "expected": c["oracle"],
                   "detail": str(exc)}
        report["cases"].append(row)
        print(f"{row['status']} {c['id']} {row.get('detail', '')}")
    by_id = {r["id"]: r for r in report["cases"]}
    for kind in ("empty", "blank_header", "duplicate", "width", "bare_cr",
                 "bad_utf8", "limit_n1"):
        a = by_id["R142-" + kind + "-csv_read"]
        b = by_id["R142-" + kind + "-csv_group"]
        if a["status"] == b["status"] == "PASS":
            first = a["observed"]["json"]
            second = b["observed"]["json"]
            if (first.get("message"), first.get("error")) != (second.get("message"), second.get("error")):
                a["status"] = b["status"] = "FAIL"
                a["detail"] = b["detail"] = "shared parser produced different errors"
    report["passed"] = sum(c["status"] == "PASS" for c in report["cases"])
    report["failed"] = len(all_cases) - report["passed"]
    candidate_post = file_sha256(binary)
    report["candidate_sha256_post"] = candidate_post
    report["candidate_sha_unchanged"] = candidate_pre == candidate_post
    path = WORK / "report.json"
    path.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"SUMMARY {report['passed']}/{len(all_cases)} FAIL {report['failed']} "
          f"SHA_UNCHANGED {str(report['candidate_sha_unchanged']).lower()} report={path}")
    return 1 if report["failed"] or not report["candidate_sha_unchanged"] else 0


if __name__ == "__main__":
    sys.exit(main())
