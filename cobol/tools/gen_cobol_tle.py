"""Make the case file for cobol/tests/TLETEST.cob from tests/data/tle.tsv (read in place).

Usage: python3 -I cobol/tools/gen_cobol_tle.py PATH
Standard library only. One case per line, fixed columns: type (P parse, C checksum), the two
lengths, line 1 (80 columns), line 2 (80 columns), E (error expected) or O, then 14 numbers as the
16 hex digits of their float64 bytes.
"""

import pathlib
import struct
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
DATA = ROOT / "tests/data/tle.tsv"
WIDTH = 80


def hexd(text: str) -> str:
    """Return the 16 hex digits of the float64 bytes of a decimal text."""
    return struct.pack("<d", float(text)).hex()


def build() -> str:
    """Return the case file text."""
    out = []
    for row in DATA.read_text().splitlines():
        if not row or row.startswith("#"):
            continue
        col = row.split("\t")
        if col[0] == "parse_tle":
            flag = "O" if col[1] == "-" else "E"
            nums = [hexd(v) for v in col[4:18]] if flag == "O" else []
            nums += [hexd("0")] * (14 - len(nums))
            line1, line2 = col[2], col[3]
            out.append(
                f"P{len(line1):03d}{len(line2):03d}{line1:<{WIDTH}}{line2:<{WIDTH}}{flag}"
                + "".join(nums)
            )
        elif col[0] == "tle_checksum":
            text, digit = col[2], col[3]
            nums = [hexd(digit)] + [hexd("0")] * 13
            out.append(f"C{len(text):03d}000{text:<{WIDTH}}{'':<{WIDTH}}O" + "".join(nums))
    return "\n".join(out) + "\n"


def main() -> int:
    """Run the command line."""
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    target = pathlib.Path(sys.argv[1])
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(build())
    return 0


if __name__ == "__main__":
    sys.exit(main())
