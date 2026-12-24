"""Write the _propagate declarations of capi/src/propagate_c.rs into the uncertainty header.

The block between the two marker lines is replaced; run it again after a change of the exports.
Standard library only.
"""

import re
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BEGIN = "/* BEGIN propagate exports (tools/capi/propagate_header.py) */"
END = "/* END propagate exports */"
DETAIL = "rm_orbit_error_detail *detail);"


def declarations(source: str) -> str:
    """Return the declaration lines for every export named in the Rust source."""
    lines = []
    pat = re.compile(r'both!\("([^"]*)", (\w+), (\w+), (\d+), (\d+),')
    for doc, f64, f32, n, m in pat.findall(source):
        lines.append(f"/* {doc} N={n} inputs, {m} outputs. */")
        for name, c in ((f64, "double"), (f32, "float")):
            lines.append(
                f"int32_t {name}(const {c} *value, const {c} *std_dev, const {c} *corr, "
                f"{c} *out_value, {c} *out_std_dev, int32_t *out_note, {c} *out_grad, {DETAIL}"
            )
    lines.append(
        "/* Propagate phasing: value is r, phase, mu; revs is exact. N=3, 3 outputs. */"
    )
    pair = (
        ("rm_orbit_phasing_propagate", "double"),
        ("rm_orbit_phasing_propagate_f32", "float"),
    )
    for name, c in pair:
        lines.append(
            f"int32_t {name}(const {c} *value, const {c} *std_dev, const {c} *corr, "
            "uint32_t revs, "
            f"{c} *out_value, {c} *out_std_dev, int32_t *out_note, {c} *out_grad, {DETAIL}"
        )
    return "\n".join(lines)


def write_block(
    source_name: str, begin: str, end: str, anchor: str, build: Callable[[str], str]
) -> int:
    """Replace (or insert after anchor) the marked block of the header with build(source)."""
    src = (ROOT / source_name).read_text()
    path = ROOT / "capi/include/ricemath_orbit_uncertain.h"
    text = path.read_text()
    block = f"{begin}\n{build(src)}\n{end}"
    if begin in text:
        pattern = re.escape(begin) + ".*?" + re.escape(end)
        text = re.sub(pattern, lambda _: block, text, flags=re.DOTALL)
    else:
        text = text.replace(anchor, anchor + block + "\n")
    path.write_text(text)
    return 0


def main() -> int:
    """Rewrite the marked block of the header."""
    anchor = "const char *rm_orbit_note_text(int32_t note);\n"
    return write_block("capi/src/propagate_c.rs", BEGIN, END, anchor, declarations)


if __name__ == "__main__":
    sys.exit(main())
