"""Generate two-line element references; never call the Rust crate.

Each line is built from chosen field values with Python string formatting and an own checksum
(digits plus 1 per minus sign, modulo 10; AIAA 2006-6753 Rev 3, Appendix B note 8). The expected
values are the chosen values, rounded from mpmath at 50 digits; the crate must read them back.
Columns (tab separated): function, error name or "-", line 1, line 2, then 14 expected values.
For `tle_checksum` rows: function, "-", text, expected digit.
"""

from __future__ import annotations

import argparse
import pathlib
import platform

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
DIGITS = 50


class Rng:
    """SplitMix64 generator: small, seeded and reproducible (not for security)."""

    def __init__(self, seed: int) -> None:
        """Start from a seed."""
        self.state = seed

    def next64(self) -> int:
        """Return the next 64-bit value."""
        mask = (1 << 64) - 1
        self.state = (self.state + 0x9E3779B97F4A7C15) & mask
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        return z ^ (z >> 31)

    def randrange(self, lo: int, hi: int | None = None) -> int:
        """Return an integer in [lo, hi), or [0, lo) with one argument."""
        if hi is None:
            lo, hi = 0, lo
        return lo + self.next64() % (hi - lo)

    def random(self) -> float:
        """Return a float in [0, 1)."""
        return (self.next64() >> 11) / 2**53

    def choice(self, seq: str) -> str:
        """Return one item of a sequence."""
        return seq[self.randrange(len(seq))]


def checksum(text: str) -> int:
    """Sum the digits and 1 for each minus sign; modulo 10."""
    return sum(int(c) if c.isdigit() else 1 if c == "-" else 0 for c in text) % 10


def implied(mant: int, exp: int, *, neg: bool) -> str:
    """Format an implied-decimal field of 8 characters."""
    return f"{'-' if neg else ' '}{mant:05d}{'-' if exp < 0 else '+'}{abs(exp):d}"


def apply_fault(fault: str | None, v: tuple[float, ...]) -> tuple[float, ...]:
    """Replace one angle or the mean motion by an invalid value for a fault name."""
    inc, raan, argp, ma, mm = v
    bad = {"inclination": 181.0, "raan": 360.0, "arg_perigee": 360.5, "mean_anomaly": 400.0}
    if fault == "inclination":
        inc = bad[fault]
    if fault == "raan":
        raan = bad[fault]
    if fault == "arg_perigee":
        argp = bad[fault]
    if fault == "mean_anomaly":
        ma = bad[fault]
    if fault == "mean_motion":
        mm = 0.0
    return inc, raan, argp, ma, mm


def make(rng: Rng, fault: str | None = None) -> tuple[str, str, str, list[str]]:
    """Build one pair of lines; return lines, expected error name and expected values."""
    sat = rng.randrange(0, 100000)
    yy = rng.randrange(0, 100)
    day = rng.randrange(100000000, 36700000000) / 10**8 if fault != "epoch_day" else 367.0
    nd_neg, nd = rng.random() < 0.5, rng.randrange(0, 10**8)
    n2m, n2e, n2neg = rng.randrange(0, 10**5), rng.randrange(-9, 1), rng.random() < 0.5
    bm, be, bneg = rng.randrange(0, 10**5), rng.randrange(-9, 1), rng.random() < 0.5
    elnum = rng.randrange(0, 10000)
    inc = rng.randrange(0, 1800000) / 10**4
    raan = rng.randrange(0, 3600000) / 10**4
    ecc = rng.randrange(0, 10**7)
    argp = rng.randrange(0, 3600000) / 10**4
    ma = rng.randrange(0, 3600000) / 10**4
    mm = rng.randrange(1, 2000000000) / 10**8 * 1.0
    rev = rng.randrange(0, 100000)
    inc, raan, argp, ma, mm = apply_fault(fault, (inc, raan, argp, ma, mm))
    sat_s = f"{sat:05d}"
    ndot_s = f"{'-' if nd_neg else ' '}.{nd:08d}"
    ndot_val = (-1 if nd_neg else 1) * mp.mpf(nd) / mp.mpf(10) ** 8
    body1 = (
        f"1 {sat_s if fault != 'satnum' else 'ABCDE'}U 98067A   {yy:02d}{day:012.8f} {ndot_s} "
        f"{implied(n2m, n2e, neg=n2neg)} {implied(bm, be, neg=bneg)} 0 {elnum:4d}"
    )
    body2 = (
        f"2 {sat_s if fault != 'line2.satnum' else '00001'} {inc:8.4f} {raan:8.4f} {ecc:07d} "
        f"{argp:8.4f} {ma:8.4f} {mm:11.8f}{rev:05d}"
    )
    if fault == "eccentricity":
        body2 = body2[:26] + "12x4567" + body2[33:]
    if fault == "line2":
        body2 = "1" + body2[1:]
    l1 = body1 + str(checksum(body1))
    l2 = body2 + str(checksum(body2))
    if fault == "line1":
        l1 = l1[:-2]
    if fault == "line1.checksum":
        l1 = body1 + str((checksum(body1) + 1) % 10)
    if fault == "line2.checksum":
        l2 = body2 + str((checksum(body2) + 3) % 10)
    year = 2000 + yy if yy < 57 else 1900 + yy
    with mp.workdps(DIGITS):
        values: list[str] = [
            str(mp.nstr(mp.mpf(v), 20))
            for v in (
                sat,
                year,
                mp.mpf(f"{day:.8f}"),
                ndot_val,
                (-1 if n2neg else 1) * mp.mpf(n2m) * mp.mpf(10) ** (n2e - 5),
                (-1 if bneg else 1) * mp.mpf(bm) * mp.mpf(10) ** (be - 5),
                mp.mpf(ecc) / 10**7,
                mp.mpf(f"{inc:.4f}"),
                mp.mpf(f"{raan:.4f}"),
                mp.mpf(f"{argp:.4f}"),
                mp.mpf(f"{ma:.4f}"),
                mp.mpf(f"{mm:.8f}"),
                rev,
                elnum,
            )
        ]
    return l1, l2, fault or "-", values


def rows(seed: int) -> list[str]:
    """Return all fixture rows."""
    rng = Rng(seed)
    out = []
    for _ in range(80):
        l1, l2, err, vals = make(rng)
        out.append("\t".join(["parse_tle", err, l1, l2, *vals]))
    faults = [
        "line1",
        "line1.checksum",
        "line2",
        "line2.checksum",
        "satnum",
        "line2.satnum",
        "epoch_day",
        "inclination",
        "raan",
        "arg_perigee",
        "mean_anomaly",
        "eccentricity",
        "mean_motion",
    ]
    for fault in faults:
        for _ in range(2):
            l1, l2, err, vals = make(rng, fault)
            out.append("\t".join(["parse_tle", err, l1, l2, *vals]))
    for _ in range(40):
        text = "".join(rng.choice("0123456789-+. ABCxyz") for _ in range(rng.randrange(0, 68)))
        out.append("\t".join(["tle_checksum", "-", text, str(checksum(text))]))
    return out


def main() -> None:
    """Write tests/data/tle.tsv."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", default=str(ROOT / "tests" / "data" / "tle.tsv"))
    args = parser.parse_args()
    header = [
        "# generator: tools/oracle/gen_tle.py version 1",
        f"# Python {platform.python_version()}; mpmath {mp.__version__}",
        "# columns: function, error, line1 or text, line2 or digit, 14 values",
    ]
    text = "\n".join([*header, *rows(20261222)]) + "\n"
    pathlib.Path(args.out).write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
