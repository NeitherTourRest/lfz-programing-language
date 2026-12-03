"""Verify a T30 CSV->JSON performance manifest (schema t30-csv-performance-v1).

This verifier never trusts the manifest's own booleans or hashes. It re-reads
every bound file, re-derives the oracle from the frozen row formula, strips the
single print transport LF from raw stdout, re-parses the JSON payload, and
re-computes medians. It requires the external pre-window freeze receipt so a
self-consistent but rewritten manifest cannot pass.

Usage from the repository root:

  python -B benchmarks/t30/verify_results.py ^
      --manifest benchmarks/t30/results/<window>/manifest.json ^
      --binary Temp/T30/functional-candidate-02/lfz.exe ^
      --freeze   benchmarks/t30/results/<window>/freeze.json

Preparation status: this script is implemented but no measured manifest exists.
It must reject a dry-run result (wrong schema) and does not create a PASS file.
"""
import argparse
import csv
import hashlib
import io
import json
import statistics
import sys
from pathlib import Path

from generate import SEED, SIZES, row
from reference import encode, parse_i64

ROOT = Path(__file__).resolve().parent.parent.parent
SCHEMA_MANIFEST = "t30-csv-performance-v1"
SCHEMA_FREEZE = "t30-csv-performance-freeze-v1"
CONFIG = {
    "whereField": "status",
    "equals": "paid",
    "groupField": "region",
    "sumField": "amount",
}
OUTPUT_TRANSPORT = "print-one-lf"

FROZEN_CASES = (
    (10000, 196578, "2d6d12d2346d3f5e1416b998c070405b7258c83dfd8dd8fec666224673badebb",
     1106, "a35f9e98ae80b97d071b53ee1af4f46940262059ec4d04e93b68faf9e78b2fae", 7142, 2858, 168),
    (100000, 1965709, "5a7dd39da143480df5fd1d0bf24cf11494e9a97a4a8cc48784d861f4f748216a",
     1109, "0e604f1196234ee287c24fac6cec047bc3a9efc4d4badc1c2d9b102e8da210bd", 71428, 28572, 1680),
    (1000000, 19655763, "4838160a10a644e0ca60e800c316783e5281223fa0bc06e91ae8a3ad5e4d0878",
     1114, "a7d488b120a51a3332252b000e3778c5b81caf7997a79a3fd57bcbfc8af808f3", 714286, 285714, 16806),
)


class VerifyError(Exception):
    pass


def require(condition, message: str) -> None:
    if not condition:
        raise VerifyError(message)


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def is_hex64(value) -> bool:
    return isinstance(value, str) and len(value) == 64 and all(c in "0123456789abcdef" for c in value)


def under_root(relative: str) -> Path:
    require(isinstance(relative, str) and relative != "", f"empty path: {relative!r}")
    candidate = Path(relative)
    require(not candidate.is_absolute(), f"absolute manifest path not allowed: {relative!r}")
    require(".." not in candidate.parts, f"'..' in manifest path: {relative!r}")
    resolved = (ROOT / candidate).resolve()
    try:
        resolved.relative_to(ROOT)
    except ValueError:
        raise VerifyError(f"manifest path escapes repository: {relative!r}")
    return resolved


def expect_keys(obj, keys, where: str) -> None:
    require(isinstance(obj, dict), f"{where} must be an object")
    actual = set(obj)
    expected = set(keys)
    require(actual == expected, f"{where} keys differ: missing={sorted(expected - actual)} extra={sorted(actual - expected)}")


def load_json(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8-sig"))
    except Exception as error:
        raise VerifyError(f"cannot parse JSON {path}: {error}")


def expect_file(entry: dict, where: str) -> Path:
    expect_keys(entry, ("path", "bytes", "sha256"), where)
    require(isinstance(entry["bytes"], int) and entry["bytes"] >= 0, f"{where}.bytes invalid")
    require(is_hex64(entry["sha256"]), f"{where}.sha256 invalid")
    path = under_root(entry["path"])
    require(path.is_file(), f"{where} missing file: {entry['path']}")
    data = path.read_bytes()
    require(len(data) == entry["bytes"], f"{where} byte count drifted: {entry['path']}")
    require(sha256_bytes(data) == entry["sha256"], f"{where} SHA-256 drifted: {entry['path']}")
    return path


def strip_one_lf(raw: bytes) -> bytes:
    require(not raw.endswith(b"\r\n"), "raw stdout uses CRLF instead of LF transport")
    require(raw.endswith(b"\n"), "raw stdout lacks the single print LF")
    return raw[:-1]


def validate_schema(manifest: dict) -> None:
    expect_keys(
        manifest,
        ("schema", "window_id", "status", "environment", "sources", "candidate",
         "protocol", "cases", "negative_control"),
        "manifest",
    )
    require(manifest["schema"] == SCHEMA_MANIFEST, "manifest schema mismatch")
    require(manifest["status"] == "measured", "manifest status is not measured")
    require(isinstance(manifest["window_id"], str) and manifest["window_id"].strip() != "",
            "window_id must be a nonempty string")

    expect_keys(manifest["environment"],
                ("os", "os_build", "cpu", "ram_bytes", "python_version", "lfz_version",
                 "cwd", "env_overrides"),
                "environment")
    require(isinstance(manifest["environment"]["env_overrides"], dict), "env_overrides must be an object")
    require(Path(manifest["environment"]["cwd"]).resolve() == ROOT.resolve(),
            "environment.cwd is not the repository root")

    sources = manifest["sources"]
    require(isinstance(sources, list) and len(sources) >= 8, "sources list too short")
    seen_sources = set()
    for index, entry in enumerate(sources):
        expect_keys(entry, ("path", "bytes", "sha256"), f"sources[{index}]")
        require(entry["path"] not in seen_sources, f"duplicate source path {entry['path']}")
        seen_sources.add(entry["path"])
        under_root(entry["path"])
    require(any(entry["path"].endswith("driver.lfz") for entry in sources), "driver.lfz not bound in sources")
    require(any(entry["path"].endswith("harness.py") for entry in sources), "harness.py not bound in sources")
    require(any(entry["path"].endswith("verify_results.py") for entry in sources), "verify_results.py not bound in sources")
    require(any(entry["path"].endswith("source-manifest.json") for entry in sources),
            "candidate source manifest not bound in sources")

    candidate = manifest["candidate"]
    expect_keys(candidate, ("path", "bytes", "sha256", "source_manifest_sha256"), "candidate")
    require(is_hex64(candidate["sha256"]), "candidate.sha256 invalid")
    require(is_hex64(candidate["source_manifest_sha256"]), "candidate.source_manifest_sha256 invalid")
    under_root(candidate["path"])

    protocol = manifest["protocol"]
    expect_keys(protocol,
                ("seed", "sizes", "config", "output_transport", "warmups_per_side",
                 "formal_per_side", "clock", "ordering"),
                "protocol")
    require(protocol["seed"] == SEED, "seed differs from frozen 20261203")
    require(protocol["sizes"] == list(SIZES), "sizes differ from frozen 10000/100000/1000000")
    require(protocol["config"] == CONFIG, "config differs from frozen four-key config")
    require(protocol["output_transport"] == OUTPUT_TRANSPORT, "output_transport mismatch")
    require(protocol["warmups_per_side"] in (1, 2), "warmups_per_side must be 1 or 2")
    require(isinstance(protocol["formal_per_side"], int) and protocol["formal_per_side"] >= 7,
            "formal_per_side must be >= 7")
    require(protocol["clock"] == "perf_counter_ns", "clock mismatch")
    require(protocol["ordering"] == "alternating-balanced", "ordering mismatch")

    cases = manifest["cases"]
    require(isinstance(cases, list) and len(cases) == 3, "exactly three cases are required")
    require([case.get("records") for case in cases] == list(SIZES),
            "case records/order must be 10000,100000,1000000")
    paths = []
    for case_index, case in enumerate(cases):
        expect_keys(case, ("records", "input", "oracle", "samples", "startup_samples",
                           "memory_samples", "summary"),
                    f"cases[{case_index}]")
        expect_keys(case["input"], ("path", "bytes", "sha256"), f"cases[{case_index}].input")
        expect_keys(case["oracle"], ("payload_bytes", "payload_sha256"), f"cases[{case_index}].oracle")
        require(case["oracle"]["payload_bytes"] >= 0, "oracle payload_bytes invalid")
        require(is_hex64(case["oracle"]["payload_sha256"]), "oracle payload_sha256 invalid")
        under_root(case["input"]["path"])
        paths.append(case["input"]["path"])

        samples = case["samples"]
        require(isinstance(samples, list), "samples must be a list")
        formal_counts = {"lfz": 0, "python": 0}
        warm_counts = {"lfz": 0, "python": 0}
        rounds = {}
        for sample_index, sample in enumerate(samples):
            where = f"cases[{case_index}].samples[{sample_index}]"
            expect_keys(sample,
                        ("round", "phase", "side", "argv", "cwd", "exit_code", "wall_ns",
                         "stdout", "stderr", "normalized_payload_sha256", "oracle_equal"),
                        where)
            require(sample["phase"] in ("warmup", "formal"), f"{where}.phase invalid")
            require(sample["side"] in ("lfz", "python"), f"{where}.side invalid")
            require(isinstance(sample["round"], int) and sample["round"] >= 1, f"{where}.round invalid")
            require(isinstance(sample["argv"], list) and sample["argv"], f"{where}.argv invalid")
            require(Path(sample["cwd"]).resolve() == ROOT.resolve(), f"{where}.cwd is not root")
            require(isinstance(sample["exit_code"], int), f"{where}.exit_code invalid")
            require(isinstance(sample["wall_ns"], int) and sample["wall_ns"] >= 0, f"{where}.wall_ns invalid")
            expect_keys(sample["stdout"], ("path", "bytes", "sha256"), f"{where}.stdout")
            expect_keys(sample["stderr"], ("path", "bytes", "sha256"), f"{where}.stderr")
            under_root(sample["stdout"]["path"])
            under_root(sample["stderr"]["path"])
            paths.extend([sample["stdout"]["path"], sample["stderr"]["path"]])
            require(isinstance(sample["oracle_equal"], bool), f"{where}.oracle_equal invalid")
            normal = sample["normalized_payload_sha256"]
            require(normal is None or is_hex64(normal), f"{where}.normalized_payload_sha256 invalid")
            key = (sample["round"], sample["side"], sample["phase"])
            require(key not in rounds, f"duplicate sample {key}")
            rounds[key] = sample
            if sample["phase"] == "formal":
                formal_counts[sample["side"]] += 1
            else:
                warm_counts[sample["side"]] += 1
        for side in ("lfz", "python"):
            require(formal_counts[side] == protocol["formal_per_side"],
                    f"formal samples for {side} = {formal_counts[side]}, expected {protocol['formal_per_side']}")
            require(warm_counts[side] == protocol["warmups_per_side"],
                    f"warmup samples for {side} = {warm_counts[side]}, expected {protocol['warmups_per_side']}")
        formal_rounds = sorted({sample["round"] for sample in samples if sample["phase"] == "formal"})
        require(formal_rounds == list(range(1, protocol["formal_per_side"] + 1)),
                "formal rounds must be contiguous 1..N without gaps")
        for round_no in formal_rounds:
            lfz = rounds.get((round_no, "lfz", "formal"))
            py = rounds.get((round_no, "python", "formal"))
            require(lfz is not None and py is not None, f"formal round {round_no} lacks one side")
        for round_no in range(1, protocol["formal_per_side"] + 1):
            first = rounds.get((round_no, "lfz", "formal"))
            second = rounds.get((round_no, "python", "formal"))
            require(first is not None and second is not None, f"missing formal pair round {round_no}")
        # The manifest stores samples in execution order. Rebuild the exact
        # alternating-balanced sequence (odd L,P; even P,L) from that order.
        formal_sequence = [(sample["side"], sample["round"]) for sample in samples
                           if sample["phase"] == "formal"]
        expected_sequence = []
        for round_no in range(1, protocol["formal_per_side"] + 1):
            order = ["lfz", "python"] if round_no % 2 == 1 else ["python", "lfz"]
            expected_sequence.extend((side, round_no) for side in order)
        require(formal_sequence == expected_sequence,
                "formal samples are not in alternating-balanced execution order")
        warm_rounds = sorted({sample["round"] for sample in samples if sample["phase"] == "warmup"})
        require(warm_rounds == list(range(1, protocol["warmups_per_side"] + 1)),
                "warmup rounds must be contiguous 1..W")

        startup = case["startup_samples"]
        require(isinstance(startup, list), "startup_samples must be a list")
        startup_counts = {"lfz": 0, "python": 0}
        startup_keys = set()
        for sample_index, sample in enumerate(startup):
            where = f"cases[{case_index}].startup_samples[{sample_index}]"
            expect_keys(sample,
                        ("round", "phase", "side", "argv", "cwd", "exit_code", "wall_ns",
                         "stdout", "stderr", "normalized_payload_sha256", "oracle_equal"),
                        where)
            require(sample["phase"] == "startup", f"{where}.phase must be startup")
            require(sample["side"] in ("lfz", "python"), f"{where}.side invalid")
            require(isinstance(sample["round"], int) and sample["round"] >= 1, f"{where}.round invalid")
            require(Path(sample["cwd"]).resolve() == ROOT.resolve(), f"{where}.cwd is not root")
            require(isinstance(sample["exit_code"], int), f"{where}.exit_code invalid")
            require(isinstance(sample["wall_ns"], int) and sample["wall_ns"] >= 0, f"{where}.wall_ns invalid")
            expect_keys(sample["stdout"], ("path", "bytes", "sha256"), f"{where}.stdout")
            expect_keys(sample["stderr"], ("path", "bytes", "sha256"), f"{where}.stderr")
            under_root(sample["stdout"]["path"])
            under_root(sample["stderr"]["path"])
            paths.extend([sample["stdout"]["path"], sample["stderr"]["path"]])
            require(isinstance(sample["oracle_equal"], bool), f"{where}.oracle_equal invalid")
            key = (sample["round"], sample["side"])
            require(key not in startup_keys, f"duplicate startup sample {key}")
            startup_keys.add(key)
            startup_counts[sample["side"]] += 1
        for side in ("lfz", "python"):
            require(startup_counts[side] == protocol["formal_per_side"],
                    f"startup samples for {side} = {startup_counts[side]}, expected {protocol['formal_per_side']}")

        memory = case["memory_samples"]
        require(isinstance(memory, list) and memory, "memory_samples must be nonempty")
        memory_keys = set()
        for sample_index, sample in enumerate(memory):
            where = f"cases[{case_index}].memory_samples[{sample_index}]"
            expect_keys(sample,
                        ("side", "round", "argv", "exit_code", "os_api", "unit", "peak_bytes",
                         "marker_seen_while_alive", "raw_evidence_path", "raw_evidence_sha256"),
                        where)
            require(sample["side"] in ("lfz", "python"), f"{where}.side invalid")
            require(isinstance(sample["round"], int) and sample["round"] >= 1, f"{where}.round invalid")
            require(sample["os_api"] == "GetProcessMemoryInfo.PeakWorkingSetSize", f"{where}.os_api mismatch")
            require(sample["unit"] == "bytes", f"{where}.unit mismatch")
            require(isinstance(sample["peak_bytes"], int) and sample["peak_bytes"] >= 0,
                    f"{where}.peak_bytes unresolved")
            require(sample["marker_seen_while_alive"] is True, f"{where} marker not observed while alive")
            require(is_hex64(sample["raw_evidence_sha256"]), f"{where}.raw_evidence_sha256 invalid")
            under_root(sample["raw_evidence_path"])
            paths.append(sample["raw_evidence_path"])
            key = (sample["side"], sample["round"])
            require(key not in memory_keys, f"duplicate memory sample {key}")
            memory_keys.add(key)
        for side in ("lfz", "python"):
            require(sum(1 for sample in memory if sample["side"] == side) >= 1,
                    f"missing memory sample for {side}")

        summary = case["summary"]
        expect_keys(summary,
                    ("lfz_wall_median_ns", "python_wall_median_ns",
                     "lfz_startup_median_ns", "python_startup_median_ns",
                     "lfz_estimated_net_ns", "python_estimated_net_ns",
                     "lfz_peak_median_bytes", "python_peak_median_bytes"),
                    f"cases[{case_index}].summary")
        for key, value in summary.items():
            require(isinstance(value, int) and value >= 0, f"summary.{key} must be a nonnegative int")

    control = manifest["negative_control"]
    expect_keys(control,
                ("os_api", "unit", "touched_bytes", "peak_bytes", "current_bytes",
                 "marker_seen_while_alive", "raw_evidence_path", "raw_evidence_sha256"),
                "negative_control")
    require(control["os_api"] == "GetProcessMemoryInfo.PeakWorkingSetSize", "negative_control os_api mismatch")
    require(control["unit"] == "bytes", "negative_control unit mismatch")
    require(control["touched_bytes"] == 67108864, "negative_control must touch 64MiB")
    require(isinstance(control["peak_bytes"], int) and control["peak_bytes"] >= 0, "negative_control peak invalid")
    require(isinstance(control["current_bytes"], int) and control["current_bytes"] >= 0, "negative_control current invalid")
    require(control["peak_bytes"] > control["current_bytes"], "negative_control peak must exceed instantaneous working set")
    require(control["peak_bytes"] >= control["touched_bytes"], "negative_control peak below touched bytes")
    require(control["marker_seen_while_alive"] is True, "negative_control marker not observed")
    require(is_hex64(control["raw_evidence_sha256"]), "negative_control evidence sha invalid")
    under_root(control["raw_evidence_path"])
    paths.append(control["raw_evidence_path"])

    require(len(paths) == len(set(paths)), "duplicate evidence/output path in manifest")


def validate_freeze(manifest: dict, freeze: dict) -> None:
    expect_keys(freeze,
                ("schema", "created_utc", "mode", "candidate", "inputs", "driver", "sources", "protocol"),
                "freeze")
    require(freeze["schema"] == SCHEMA_FREEZE, "freeze schema mismatch")
    require(freeze["mode"] == "formal", "freeze is not a formal freeze")
    expect_keys(freeze["candidate"],
                ("path", "bytes", "sha256", "source_manifest_sha256"), "freeze.candidate")
    require(freeze["candidate"]["path"] == manifest["candidate"]["path"], "candidate path differs from freeze")
    require(freeze["candidate"]["bytes"] == manifest["candidate"]["bytes"], "candidate bytes differ from freeze")
    require(freeze["candidate"]["sha256"] == manifest["candidate"]["sha256"], "candidate SHA differs from freeze")
    require(freeze["candidate"]["source_manifest_sha256"] == manifest["candidate"]["source_manifest_sha256"],
            "source manifest SHA differs from freeze")
    require(freeze["protocol"] == manifest["protocol"], "protocol differs from freeze")
    require(len(freeze["inputs"]) == 3, "freeze must bind exactly three inputs")
    for case, frozen in zip(manifest["cases"], freeze["inputs"]):
        require(case["records"] == frozen["records"], "freeze records differ")
        require(case["input"] == frozen["input"], "freeze input binding differs")
        require(case["oracle"] == frozen["oracle"], "freeze oracle binding differs")
    require(freeze["driver"]["path"].endswith("driver.lfz"), "freeze driver missing")
    require(isinstance(freeze["sources"], list) and freeze["sources"], "freeze sources missing")


def validate_sources(manifest: dict, freeze: dict) -> Path:
    bound = {}
    for index, entry in enumerate(manifest["sources"]):
        path = expect_file(entry, f"sources[{index}]")
        bound[entry["path"]] = entry
    freeze_bound = {entry["path"]: entry for entry in freeze["sources"]}
    for path, entry in bound.items():
        require(path in freeze_bound, f"source not present in freeze: {path}")
        require(entry == freeze_bound[path], f"source differs from freeze: {path}")
    for entry in freeze["sources"]:
        require(entry["path"] in bound, f"frozen source missing from manifest: {entry['path']}")

    source_manifest_entries = [entry for entry in manifest["sources"]
                               if entry["path"].endswith("source-manifest.json")]
    require(len(source_manifest_entries) == 1, "exactly one candidate source manifest is required")
    source_manifest_entry = source_manifest_entries[0]
    source_manifest_path = under_root(source_manifest_entry["path"])
    actual_sha = sha256_file(source_manifest_path)
    require(actual_sha == manifest["candidate"]["source_manifest_sha256"],
            "candidate source manifest SHA drifted")
    source_manifest = load_json(source_manifest_path)
    expect_keys(source_manifest, ("schema", "sources"), "source-manifest")
    require(source_manifest["schema"] == "T30-functional-source-manifest-1",
            "candidate source manifest schema mismatch")
    require(len(source_manifest["sources"]) == 28, "candidate source manifest must list 28 files")
    for index, entry in enumerate(source_manifest["sources"]):
        expect_keys(entry, ("path", "bytes", "sha256"), f"source-manifest.sources[{index}]")
        path = under_root(entry["path"])
        require(path.is_file(), f"candidate source missing: {entry['path']}")
        require(path.stat().st_size == entry["bytes"], f"candidate source bytes drifted: {entry['path']}")
        require(sha256_file(path) == entry["sha256"].lower(), f"candidate source SHA drifted: {entry['path']}")
    return source_manifest_path


def independent_oracle(case: dict, frozen: tuple) -> bytes:
    records, input_bytes, input_sha, payload_bytes, payload_sha, paid_expected, void_expected, skipped_expected = frozen
    require(case["records"] == records, "frozen records mismatch")
    input_path = under_root(case["input"]["path"])
    data = input_path.read_bytes()
    require(len(data) == input_bytes, f"input byte count differs from frozen: {input_path}")
    require(sha256_bytes(data) == input_sha, f"input SHA differs from frozen: {input_path}")
    require(data.startswith(b"\xef\xbb\xbf"), "input lacks the single UTF-8 BOM")
    require(not data[3:].startswith(b"\xef\xbb\xbf"), "input has more than one BOM")
    text = data[3:].decode("utf-8")  # strict UTF-8
    stream = io.StringIO(text, newline="")
    reader = csv.reader(stream, strict=True)
    header = next(reader)
    require(header == ["region", "amount", "status"], "unexpected CSV header")
    totals = {}
    paid = void = skipped = 0
    seen = 0
    for index, parsed in enumerate(reader):
        seen += 1
        require(len(parsed) == 3, f"row {index} has {len(parsed)} fields")
        expected = list(row(index, SEED))
        require(parsed == expected, f"row {index} differs from the frozen generator formula")
        key, amount_text, status = parsed
        if status == "paid":
            paid += 1
            value = parse_i64(amount_text)
            next_value = totals.get(key, 0) + value
            require(-(1 << 63) <= next_value <= (1 << 63) - 1, f"row {index} i64 overflow")
            totals[key] = next_value
        else:
            void += 1
            skipped += amount_text == "not-an-int"
    require(seen == records, f"CSV record count is {seen}, expected {records}")
    require(paid == paid_expected and void == void_expected and skipped == skipped_expected,
            "paid/void/skipped counts differ from frozen values")
    require(len(totals) == 64, "group count differs from 64")
    payload = encode(totals)
    require(len(payload) == payload_bytes, "independently recomputed payload byte count differs")
    require(sha256_bytes(payload) == payload_sha, "independently recomputed payload SHA differs")
    require(payload == encode_json_sorted(totals), "payload re-encode instability")
    require(payload == encode_oracle_payload(case), "manifest oracle payload differs from independent payload")
    require(not payload.endswith(b"\n"), "frozen payload must not end with LF")
    return payload


def encode_json_sorted(totals: dict) -> bytes:
    import json as json_module
    return json_module.dumps(totals, ensure_ascii=False, sort_keys=True,
                             separators=(",", ":")).encode("utf-8")


def encode_oracle_payload(case: dict) -> bytes:
    # Recompute the oracle from the case's own input, then compare to the
    # independent formula total in independent_oracle. This prevents the
    # manifest from binding a self-consistent but wrong oracle.
    from reference import aggregate
    return encode(aggregate(under_root(case["input"]["path"])))


def verify_evidence(case: dict, oracle: bytes, formal_per_side: int) -> None:
    for index, sample in enumerate(case["samples"]):
        where = f"case {case['records']} sample {index}"
        stdout = expect_file(sample["stdout"], f"{where}.stdout")
        expect_file(sample["stderr"], f"{where}.stderr")
        raw = stdout.read_bytes()
        require(sample["exit_code"] == 0, f"{where} exit code is not 0")
        require(sample["oracle_equal"] is True, f"{where} oracle_equal is not true")
        payload = strip_one_lf(raw)
        require(payload == oracle, f"{where} normalized payload differs from oracle")
        require(sample["normalized_payload_sha256"] == sha256_bytes(payload),
                f"{where} normalized SHA does not match raw stdout")
        parsed = json.loads(payload.decode("utf-8"))
        reencoded = json.dumps(parsed, ensure_ascii=False, sort_keys=True,
                               separators=(",", ":")).encode("utf-8")
        require(reencoded == payload, f"{where} JSON re-encode differs")
        require(sample["phase"] in ("warmup", "formal"), f"{where} phase invalid")
        require(sample["wall_ns"] >= 0, f"{where} negative wall time")


def verify_startup(case: dict) -> None:
    for index, sample in enumerate(case["startup_samples"]):
        where = f"case {case['records']} startup {index}"
        stdout = expect_file(sample["stdout"], f"{where}.stdout")
        expect_file(sample["stderr"], f"{where}.stderr")
        require(sample["exit_code"] == 0, f"{where} exit code is not 0")
        require(stdout.read_bytes() == b"\n", f"{where} noop stdout is not exactly one LF")
        require(sample["normalized_payload_sha256"] == sha256_bytes(b""),
                f"{where} startup normalized payload must be empty")
        require(sample["oracle_equal"] is True, f"{where} startup transport check failed")


def verify_memory(case: dict) -> None:
    for index, sample in enumerate(case["memory_samples"]):
        where = f"case {case['records']} memory {index}"
        evidence_path = under_root(sample["raw_evidence_path"])
        require(evidence_path.is_file(), f"{where} evidence missing")
        require(sha256_file(evidence_path) == sample["raw_evidence_sha256"],
                f"{where} evidence SHA drifted")
        evidence = load_json(evidence_path)
        require(evidence.get("peak_bytes") == sample["peak_bytes"], f"{where} evidence peak mismatch")
        require(evidence.get("marker_seen_while_alive") is True, f"{where} evidence marker false")


def recompute_summary(case: dict, formal_per_side: int) -> None:
    samples = case["samples"]
    formal = {
        side: [sample for sample in samples
               if sample["phase"] == "formal" and sample["side"] == side]
        for side in ("lfz", "python")
    }
    startup = {
        side: [sample for sample in case["startup_samples"] if sample["side"] == side]
        for side in ("lfz", "python")
    }
    require(all(len(formal[side]) == formal_per_side for side in formal),
            "formal sample count changed during median recomputation")
    lfz_median = int(statistics.median([sample["wall_ns"] for sample in formal["lfz"]]))
    py_median = int(statistics.median([sample["wall_ns"] for sample in formal["python"]]))
    lfz_start = int(statistics.median([sample["wall_ns"] for sample in startup["lfz"]]))
    py_start = int(statistics.median([sample["wall_ns"] for sample in startup["python"]]))
    peaks = {
        side: [sample["peak_bytes"] for sample in case["memory_samples"] if sample["side"] == side]
        for side in ("lfz", "python")
    }
    summary = case["summary"]
    require(summary["lfz_wall_median_ns"] == lfz_median, "lfz wall median does not recompute")
    require(summary["python_wall_median_ns"] == py_median, "python wall median does not recompute")
    require(summary["lfz_startup_median_ns"] == lfz_start, "lfz startup median does not recompute")
    require(summary["python_startup_median_ns"] == py_start, "python startup median does not recompute")
    require(summary["lfz_estimated_net_ns"] == max(0, lfz_median - lfz_start),
            "lfz estimated net does not recompute")
    require(summary["python_estimated_net_ns"] == max(0, py_median - py_start),
            "python estimated net does not recompute")
    require(summary["lfz_peak_median_bytes"] == int(statistics.median(peaks["lfz"])),
            "lfz peak median does not recompute")
    require(summary["python_peak_median_bytes"] == int(statistics.median(peaks["python"])),
            "python peak median does not recompute")


def verify(manifest_path: Path, binary_path: Path, freeze_path: Path) -> None:
    manifest = load_json(manifest_path)
    validate_schema(manifest)

    freeze = load_json(freeze_path)
    validate_freeze(manifest, freeze)

    candidate_path = under_root(manifest["candidate"]["path"])
    require(candidate_path.resolve() == binary_path.resolve(),
            "--binary does not match the candidate path in the manifest")
    require(binary_path.is_file(), "--binary does not exist")
    candidate_before = sha256_file(binary_path)
    require(binary_path.stat().st_size == manifest["candidate"]["bytes"],
            "candidate byte count differs from manifest")
    require(candidate_before == manifest["candidate"]["sha256"],
            "candidate SHA differs from manifest")
    require(freeze["candidate"]["sha256"] == candidate_before,
            "candidate SHA differs from external freeze")

    validate_sources(manifest, freeze)
    for index, case in enumerate(manifest["cases"]):
        independent_oracle(case, FROZEN_CASES[index])
        verify_evidence(case, encode_oracle_payload(case), manifest["protocol"]["formal_per_side"])
        verify_startup(case)
        verify_memory(case)
        recompute_summary(case, manifest["protocol"]["formal_per_side"])

    control = manifest["negative_control"]
    control_path = under_root(control["raw_evidence_path"])
    require(sha256_file(control_path) == control["raw_evidence_sha256"],
            "negative control evidence SHA drifted")
    control_evidence = load_json(control_path)
    require(control_evidence.get("peak_bytes") == control["peak_bytes"],
            "negative control evidence peak mismatch")
    require(control_evidence.get("marker_seen_while_alive") is True,
            "negative control evidence marker false")

    candidate_after = sha256_file(binary_path)
    require(candidate_after == candidate_before, "candidate changed during verification")
    for case in manifest["cases"]:
        input_path = under_root(case["input"]["path"])
        require(sha256_file(input_path) == case["input"]["sha256"],
                "input changed during verification")
    print(f"verify: OK  window={manifest['window_id']}  candidate={candidate_before}")
    for case in manifest["cases"]:
        summary = case["summary"]
        print(
            f"  records={case['records']} "
            f"lfz_median_ns={summary['lfz_wall_median_ns']} "
            f"python_median_ns={summary['python_wall_median_ns']} "
            f"ratio={summary['lfz_wall_median_ns'] / summary['python_wall_median_ns']:.4f}"
        )
    print("note: verification proves bound bytes/records are internally consistent; "
          "it cannot prove the clock was observed on trusted hardware without the "
          "independent supervisor's raw OS logs.")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", required=True)
    parser.add_argument("--binary", required=True)
    parser.add_argument("--freeze")
    args = parser.parse_args()
    manifest_path = Path(args.manifest).resolve()
    binary_path = Path(args.binary).resolve()
    if args.freeze:
        freeze_path = Path(args.freeze).resolve()
    else:
        freeze_path = manifest_path.parent / "freeze.json"
    try:
        require(manifest_path.is_file(), f"manifest not found: {manifest_path}")
        require(freeze_path.is_file(), f"external freeze receipt not found: {freeze_path}")
        verify(manifest_path, binary_path, freeze_path)
    except VerifyError as error:
        print(f"verify: FAIL  {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
