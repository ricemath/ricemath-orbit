#!/usr/bin/env python3
"""Write the case file of cobol/tests/THREEBODY.cob from tests/data/three_body.tsv (read in place).

Usage: python3 -I cobol/tools/gen_cobol_three_body.py target/cobol/three_body.dat
A case line is: name, selector, eight inputs, oracle, bound. Numbers are the 16 hex digits of the
float64 bytes, as in the other COBOL case files. The bound is the one of the Rust test; the COBOL
program accepts |got - oracle| <= 64 eps bound.
"""
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def hexd(text: str) -> str:
    """Return the 16 hex digits of the float64 bytes of a decimal text."""
    return struct.pack("<d", float(text)).hex()


def selector(name: str, variant: str) -> int:
    """Return the output index (0 based), the Lagrange point (1 to 5) or minus the point for jacobi."""
    lead = int(variant[0]) if variant[:1].isdigit() else 0
    cell = 6 * lead + (int(variant[1]) if len(variant) > 1 and variant[1].isdigit() else 0)
    if name == "lagrange_points":
        return int(variant[1])
    if name == "jacobi_constant":
        return -int(variant[1]) if variant.startswith("L") else 0
    if name in ("state_transition_matrix", "propagate_covariance", "propagate_covariance_with_noise"):
        return cell
    return lead


def main(dest: str) -> None:
    """Write the case lines."""
    out = []
    for row in (ROOT / "tests/data/three_body.tsv").read_text().splitlines():
        if row.startswith(("#", "function\t")) or not row:
            continue
        f = row.split("\t")
        name, oracle, scale = f[0], f[10], f[11]
        args = [hexd(x if x != "-" else "0") for x in f[2:10]]
        if name in ("state_transition_matrix", "propagate_covariance", "propagate_covariance_with_noise"):
            bound = float(scale)
        elif name in ("lagrange_points", "jacobi_constant", "cr3bp_acceleration"):
            bound = max(abs(float(oracle)), 1.0)
        else:
            bound = abs(float(oracle))
        bound_hex = struct.pack("<d", bound).hex()
        out.append(" ".join([name, str(selector(name, f[1])), *args, hexd(oracle), bound_hex]))
    Path(dest).write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
