"""T30 deterministic, valid CSV fixtures; this program never starts LFZ."""
import argparse
import csv
import hashlib
import json
from pathlib import Path

SEED = 20261203
SIZES = (10_000, 100_000, 1_000_000)
HEADER = ("region", "amount", "status")
I64_MIN, I64_MAX = -(1 << 63), (1 << 63) - 1


def group_name(group: int) -> str:
    return {0: '华"东,区', 1: "北\n区", 2: "西\u00a0区"}.get(
        group, f"地区{group:02d}"
    )


def row(index: int, seed: int = SEED) -> tuple[str, str, str]:
    group = (index * 17 + seed) % 64
    paid = (index + seed) % 7 < 5
    # No long-running RNG dependency: every row is independently reproducible.
    amount = ((index * 1103515245 + seed * 12345) % 10001) - 5000
    text = str(amount)
    if index % 11 == 0 and amount >= 0:
        text = "+" + text
    if index % 31 == 0:
        text = "\u00a0" + text + "\u00a0"  # Rust trim White_Space
    if not paid and index % 17 == 0:
        text = "not-an-int"  # valid CSV; deliberately skipped by where filter
    return group_name(group), text, "paid" if paid else "void"


def write_fixture(path: Path, size: int, seed: int = SEED) -> dict:
    path.parent.mkdir(parents=True, exist_ok=True)
    # newline="" preserves quoted LF; utf-8-sig writes precisely one initial BOM.
    with path.open("w", encoding="utf-8-sig", newline="") as target:
        writer = csv.writer(target, lineterminator="\n", quoting=csv.QUOTE_MINIMAL)
        writer.writerow(HEADER)
        for index in range(size):
            writer.writerow(row(index, seed))
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return {
        "records": size,
        "seed": seed,
        "bytes": path.stat().st_size,
        "sha256": digest.hexdigest(),
        "relative_path": path.name,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=Path("benchmarks/t30/results/inputs"))
    parser.add_argument("--sizes", type=int, nargs="+", default=SIZES)
    args = parser.parse_args()
    if tuple(args.sizes) != SIZES:
        parser.error("T30 frozen sizes are 10000 100000 1000000")
    entries = [write_fixture(args.out / f"orders-{n}.csv", n) for n in SIZES]
    print(json.dumps(entries, ensure_ascii=False, sort_keys=True, indent=2))


if __name__ == "__main__":
    main()
