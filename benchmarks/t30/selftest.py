"""Oracle-only structural self-check; NOT an LFZ benchmark or performance run."""
import csv
import hashlib
import json
import subprocess
import sys
from pathlib import Path

from generate import SEED, SIZES, group_name, row, write_fixture
from reference import I64_MAX, I64_MIN, aggregate, encode, parse_i64

ROOT = Path(__file__).resolve().parent
INPUTS = ROOT / "results" / "inputs"


def main() -> None:
    assert parse_i64("\u00a0+00012\u00a0") == 12
    for bad in ("", "  ", "1_0", "٣", "1.0", "++1", str(I64_MAX + 1),
                str(I64_MIN - 1)):
        try:
            parse_i64(bad)
        except ValueError:
            pass
        else:
            raise AssertionError(f"accepted illegal integer {bad!r}")
    assert parse_i64(str(I64_MIN)) == I64_MIN
    assert parse_i64(str(I64_MAX)) == I64_MAX
    manifests = []
    for n in SIZES:
        path = INPUTS / f"orders-{n}.csv"
        entry = write_fixture(path, n)
        # Independent index-based expectation; not a second csv parsing path.
        expected: dict[str, int] = {}
        paid = void = malformed_skipped = 0
        for index in range(n):
            key, amount, status = row(index, SEED)
            if status == "paid":
                paid += 1
                expected[key] = expected.get(key, 0) + parse_i64(amount)
            else:
                void += 1
                malformed_skipped += amount == "not-an-int"
        assert paid + void == n and malformed_skipped > 0
        assert aggregate(path) == expected
        encoded = encode(expected)
        assert not encoded.endswith(b"\n") and json.loads(encoded) == expected
        assert len(expected) == 64 and b'\\"' in encoded and b"\\n" in encoded
        # Check actual CSV syntax/UTF8/BOM and stable bytes, not just Python output.
        assert path.open("rb").read(3) == b"\xef\xbb\xbf"
        with path.open(encoding="utf-8-sig", newline="") as source:
            reader = csv.reader(source, strict=True)
            assert next(reader) == ["region", "amount", "status"]
            assert sum(1 for record in reader if len(record) == 3) == n
        actual_stdout = subprocess.run(
            [sys.executable, "-B", str(ROOT / "reference.py"), str(path)],
            check=True, capture_output=True,
        ).stdout
        assert actual_stdout == encoded
        printed = subprocess.run(
            [sys.executable, "-B", str(ROOT / "reference.py"),
             str(path), "--print-line"], check=True, capture_output=True,
        ).stdout
        assert printed == encoded + b"\n"
        entry.update({
            "paid": paid, "void": void, "skipped_bad_amount": malformed_skipped,
            "groups": len(expected),
            "output_bytes": len(encoded),
            "output_sha256": hashlib.sha256(encoded).hexdigest(),
        })
        manifests.append(entry)
    print(json.dumps(manifests, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
