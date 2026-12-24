"""Write the measured `_u` declarations of capi/src/measured_c.rs into the uncertainty header.

The block between the two marker lines is replaced; run it again after a change of the exports.
Standard library only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BEGIN = "/* BEGIN measured exports (tools/capi/measured_header.py) */"
END = "/* END measured exports */"
DETAIL = "rm_orbit_error_detail *detail);"
OUT = {
    "scalar": "rm_measured_out",
    "state": "rm_orbit_state_out_u",
    "classical": "rm_orbit_classical_out_u",
    "delaunay": "rm_orbit_delaunay_out_u",
    "hohmann": "rm_orbit_hohmann_result_u",
    "bielliptic": "rm_orbit_bielliptic_result_u",
    "j2rates": "rm_orbit_j2_rates_result_u",
}


def ctype(kind: str, f32: bool) -> str:
    """Return the C type of one parameter kind."""
    sfx = "_f32" if f32 else ""
    if kind == "m":
        return "rm_measured" + sfx
    if kind == "revs":
        return "uint32_t"
    return f"const rm_orbit_{kind}_u{sfx} *"


def declarations(source: str) -> str:
    """Return the declaration lines for every export named in the Rust source."""
    lines = []
    pat = re.compile(
        r'    mboth!\("([^"]*)", (\w+), (\w+), (\d+), (\d+), .*?\(([^()]*)\), (\w+)\);\n'
    )
    for doc, f64, f32, n, m, params, ok in pat.findall(source + "\n"):
        lines.append(f"/* {doc} N={n} measured inputs, {m} measured outputs. */")
        for name, f in ((f64, False), (f32, True)):
            args = []
            for part in params.split(","):
                pn, pk = (x.strip() for x in part.split(":"))
                t = ctype(pk, f)
                args.append(f"{t}{pn}" if t.endswith("*") else f"{t} {pn}")
            out = OUT[ok] + ("_f32" if f and ok != "scalar" else "") + ("_f32" if f and ok == "scalar" else "")
            args.append(f"{out} *out")
            lines.append(f"int32_t {name}({', '.join(args)}, {DETAIL}")
    return "\n".join(lines)


def main() -> int:
    """Rewrite the marked block of the header."""
    src = (ROOT / "capi/src/measured_c.rs").read_text()
    path = ROOT / "capi/include/ricemath_orbit_uncertain.h"
    text = path.read_text()
    block = f"{BEGIN}\n{declarations(src)}\n{END}"
    if BEGIN in text:
        pattern = re.escape(BEGIN) + ".*?" + re.escape(END)
        text = re.sub(pattern, lambda _: block, text, flags=re.DOTALL)
    else:
        anchor = "/* END propagate exports */\n"
        text = text.replace(anchor, anchor + block + "\n")
    path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
