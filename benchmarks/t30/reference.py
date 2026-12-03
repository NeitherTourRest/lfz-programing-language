"""Python stdlib counterpart of csvGroupSum -> jsonStringify for valid T30 input."""
import argparse
import csv
import json
import re
import sys
from pathlib import Path

HEADER = ("region", "amount", "status")
I64_MIN, I64_MAX = -(1 << 63), (1 << 63) - 1
# Rust str::trim() White_Space (explicit, not Python's potentially broader strip).
WHITE_SPACE = "\u0009\u000a\u000b\u000c\u000d\u0020\u0085\u00a0\u1680" + "".join(
    chr(c) for c in range(0x2000, 0x200B)
) + "\u2028\u2029\u202f\u205f\u3000"
ASCII_DECIMAL = re.compile(r"[+-]?[0-9]+\Z", re.ASCII)


def parse_i64(text: str) -> int:
    stripped = text.strip(WHITE_SPACE)
    if not ASCII_DECIMAL.fullmatch(stripped):
        raise ValueError("invalid T30 i64")
    value = int(stripped)
    if not I64_MIN <= value <= I64_MAX:
        raise ValueError("T30 i64 out of range")
    return value


def aggregate(path: Path) -> dict[str, int]:
    totals: dict[str, int] = {}
    # DictReader is intentional standard-library row decoding; strict=True does
    # not make its error model equivalent to LFZ for malformed input.
    with path.open("r", encoding="utf-8-sig", newline="") as source:
        reader = csv.DictReader(source, strict=True, restkey="__EXTRA_T30__",
                                restval=None)
        names = reader.fieldnames
        if names is None or not names or any(not name for name in names):
            raise ValueError("missing/empty header")
        if len(names) != len(set(names)):
            raise ValueError("duplicate header")
        for name in HEADER:
            if name not in names:
                raise ValueError(f"missing column {name}")
        for record in reader:
            if "__EXTRA_T30__" in record or any(v is None for v in record.values()):
                raise ValueError("wrong number of CSV columns")
            if record["status"] != "paid":
                continue
            key = record["region"]
            value = parse_i64(record["amount"])
            next_value = totals.get(key, 0) + value
            if not I64_MIN <= next_value <= I64_MAX:
                raise OverflowError("T30 intermediate i64 sum out of range")
            totals[key] = next_value  # preserve zero-valued groups
    return totals


def encode(totals: dict[str, int]) -> bytes:
    # Keys are Unicode scalar sequences; UTF-8 lexicographic order agrees with
    # Python str order for valid Unicode. No trailing LF.
    return json.dumps(totals, ensure_ascii=False, sort_keys=True,
                      separators=(",", ":")).encode("utf-8")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("--print-line", action="store_true",
                        help="match LFZ print transport: one LF after JSON payload")
    args = parser.parse_args()
    sys.stdout.buffer.write(encode(aggregate(args.input)))
    if args.print_line:
        sys.stdout.buffer.write(b"\n")


if __name__ == "__main__":
    main()
