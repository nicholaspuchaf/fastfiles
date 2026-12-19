"""Compara tempos visuais pareados ou prepara uma pasta idêntica nos dois sistemas."""
import argparse
import csv
from math import isfinite
from pathlib import Path
from statistics import median


def prepare(folder, count):
    folder.mkdir()
    for index in range(count):
        (folder / f"item-{index:06}.txt").touch(exist_ok=False)


def compare(path):
    with path.open(encoding="utf-8-sig", newline="") as source:
        rows = list(csv.DictReader(source))
    if len(rows) < 5:
        raise ValueError("Registre pelo menos cinco pares de medições.")
    times = {}
    for column in ("rustfiles_ms", "explorer_ms"):
        values = [float(row[column]) for row in rows]
        if not all(isfinite(value) and value > 0 for value in values):
            raise ValueError("Os tempos precisam ser positivos e finitos.")
        times[column] = median(values)
        print(f"Mediana {column}: {times[column]:.2f} ms")
    ratio = times["explorer_ms"] / times["rustfiles_ms"]
    print(f"Tempo Explorer / Rustfiles: {ratio:.3f}×")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--prepare", type=Path)
    action.add_argument("--compare", type=Path)
    parser.add_argument("--count", type=int, default=50000)
    args = parser.parse_args()
    try:
        if args.prepare:
            if args.count < 1:
                parser.error("Informe uma quantidade positiva.")
            prepare(args.prepare, args.count)
        else:
            compare(args.compare)
    except (ValueError, OSError, KeyError, TypeError) as error:
        parser.error(str(error))
