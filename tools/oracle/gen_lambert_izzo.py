"""Generate Izzo Lambert references from the independent multi-revolution oracle.

The Izzo and universal-variable methods solve the same transfer, so the 60-digit mpmath
rows of `gen_lambert_multi.py` (routes O, S and X) are the reference. The rows for no complete
revolution are written once, under `lambert_izzo`; the others under `lambert_izzo_multi`.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

import mpmath as mp

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_lambert_multi as gm

ROOT = Path(__file__).resolve().parents[2]
HEADER = (
    "function\tvariant\tr1\tr2\ttof\tmu\tdirection\trevs\tbranch\terror\to\tscale\tk\tx"
)


def convert(rows: list[str]) -> list[str]:
    """Rename the function column and keep one copy of the no-revolution rows."""
    out, seen = [], set()
    for row in rows:
        cells = row.split("\t")
        if cells[7] == "0":
            cells[0] = "lambert_izzo"
            key = tuple(cells[:7] + cells[8:9] * 0 + cells[9:])
            if key in seen:
                continue
            seen.add(key)
        else:
            cells[0] = "lambert_izzo_multi"
        out.append("\t".join(cells))
    return out


def main() -> None:
    """Write the f64 data for the explicitly supplied generation date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    mp.mp.dps = 60
    header = [
        "# gen_lambert_izzo.py version 1; date " + options.date,
        "# rows of gen_lambert_multi.py (O: 60 digits mpmath; S: element propagation;"
        " X: scipy brentq)",
        "# bound: |value-o| <= k eps scale; eps=2^-52",
        HEADER,
    ]
    rows = convert(list(gm.generate(float)))
    output = ROOT / "tests" / "data"
    output.mkdir(exist_ok=True)
    (output / "lambert_izzo.tsv").write_text("\n".join([*header, *rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
