"""Check that each C function the scope page names as in scope has uncertainty forms in the header.

For each row of docs/uncertainty-scope.md of the form `rm_orbit_<name>` | in scope, the file
capi/include/ricemath_orbit_uncertain.h must declare `<name>_u` and `<name>_propagate`, and the
same two for the f32 row. The check fails when one of them is removed. Standard library only.

Run: python3 -I tools/check_scope_header.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROW = re.compile(r"^\| `(rm_orbit_\w+)` \| in scope \|", re.MULTILINE)


def in_scope(page: str) -> list[str]:
    """Return the C names that the scope page marks in scope."""
    return ROW.findall(page)


def forms(name: str) -> tuple[str, str]:
    """Return the measured and the propagate name of one plain C name."""
    if name.endswith("_f32"):
        base = name[: -len("_f32")]
        return f"{base}_f32_u", f"{base}_propagate_f32"
    return f"{name}_u", f"{name}_propagate"


def missing(page: str, header: str) -> list[str]:
    """Return the form names the header lacks for the in-scope functions."""
    declared = set(re.findall(r"\b(rm_orbit_\w+)\(", header))
    return [
        form for name in in_scope(page) for form in forms(name) if form not in declared
    ]


def self_test() -> int:
    """Run the check on a small page: it passes when full and fails when a form is removed."""
    page = "| `rm_orbit_a` | in scope | x |\n| `rm_orbit_a_f32` | in scope | x |\n"
    page += "| `rm_orbit_b` | out: array | x |\n"
    full = (
        "int32_t rm_orbit_a_u(int); int32_t rm_orbit_a_propagate(int);\n"
        "int32_t rm_orbit_a_f32_u(int); int32_t rm_orbit_a_propagate_f32(int);\n"
    )
    if missing(page, full):
        return 1
    if missing(page, full.replace("rm_orbit_a_propagate_f32", "rm_orbit_zz")) != [
        "rm_orbit_a_propagate_f32"
    ]:
        return 1
    return 0 if len(in_scope(page)) == 2 else 1


def main() -> int:
    """Compare the scope page with the header."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    page = (ROOT / "docs/uncertainty-scope.md").read_text(encoding="utf-8")
    header = (ROOT / "capi/include/ricemath_orbit_uncertain.h").read_text(encoding="utf-8")
    names = in_scope(page)
    lost = missing(page, header)
    if not names:
        sys.stderr.write("check_scope_header: no in-scope row found in the scope page\n")
        return 1
    for form in lost:
        sys.stderr.write(f"check_scope_header: {form} is not declared in the C header\n")
    return 1 if lost else 0


if __name__ == "__main__":
    sys.exit(main())
