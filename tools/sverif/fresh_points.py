"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
Redirect stdout to tests/sverif/generated/fresh_points.tsv.

The oracle is tools/oracle/formulas.py (route O, mpmath at 60 digits). The scale of a row is
|o| + sum |a_i do/da_i| (central differences, as in the fixtures). Inputs are drawn with a fixed
seed; a draw that equals a fixture input after rounding to f64 or to f32 is drawn again.
"""

import datetime as dt
import importlib
import importlib.util
import math
import pathlib
import struct
import sys
import types
from collections.abc import Callable

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

if importlib.util.find_spec("scipy") is None:
    # formulas.py imports scipy for its route S and route P helpers only; route O (used here)
    # does not call it. Stub the names so the import works, and say so in the header.
    SCIPY = "missing (route O only)"
    for _n in ("scipy", "scipy.integrate", "scipy.optimize"):
        sys.modules[_n] = types.ModuleType(_n)
    vars(sys.modules["scipy"]).update(integrate=sys.modules["scipy.integrate"],
                                      optimize=sys.modules["scipy.optimize"])
else:
    SCIPY = importlib.import_module("scipy").__version__

F = importlib.import_module("formulas")
DIGITS = 60

# Ranges: inside the main range, near each range end, each side of a regime change.
ELL = [((-3.0, 3.0), (0.1, 0.9)), ((-3.1, 3.1), (0.9, 0.9999)), ((-3.1, 3.1), (1e-8, 1e-5)),
       ((1e-6, 1e-3), (0.2, 0.8))]
HYP = [((-3.0, 3.0), (1.1, 3.0)), ((-8.0, 8.0), (1.0001, 1.01)), ((1e-6, 1e-3), (1.5, 4.0))]
STU = [((-30.0, 30.0),), ((-1e-3, 1e-3),), ((38.0, 39.4),), ((-200.0, -50.0),)]
PLN = [((0.5, 12.0), (0.05, 3.0)), ((0.5, 12.0), (1e-6, 1e-3)), ((0.5, 12.0), (3.1, math.pi))]
CMB = [((1.0, 9.0), (1.0, 9.0), (0.05, 3.0)), ((1.0, 9.0), (1.0, 9.0), (1e-6, 1e-3)),
       ((1.0, 9.0), (1.0, 9.0), (3.1, math.pi))]

FUNCS = {
    "true_from_eccentric": (F.o_true_from_eccentric, ELL),
    "eccentric_from_true": (F.o_eccentric_from_true, ELL),
    "mean_from_eccentric": (F.o_mean_from_eccentric, ELL[:3]),
    "true_from_hyperbolic": (F.o_true_from_hyperbolic, HYP),
    "hyperbolic_from_true": (F.o_hyperbolic_from_true,
                             [((-1.9, 1.9), (2.0, 4.0)), ((-1.0, 1.0), (1.01, 1.5)), HYP[2]]),
    "mean_from_hyperbolic": (F.o_mean_from_hyperbolic, HYP),
    "eccentric_from_mean": (F.o_eccentric_from_mean,
                            [ELL[0], ((-3.1, 3.1), (0.9, 0.999)), ((1e-6, 1e-3), (0.5, 0.99))]),
    "stumpff_c2": (lambda p: F.o_stumpff(p, 2), STU),
    "stumpff_c3": (lambda p: F.o_stumpff(p, 3), STU),
    "plane_change": (F.o_plane_change, PLN),
    "combined_plane_change": (F.o_combined_plane_change, CMB),
}


def f32(x: float) -> float:
    """Round a float to float32 and back."""
    try:
        return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError:
        return math.copysign(math.inf, x)


def fixture_inputs() -> tuple[dict[str, set[tuple[float, ...]]], dict[str, str]]:
    """Read fixture inputs rounded to both types, and each function's k."""
    seen = {}
    k = {}
    for name in ("values.tsv", "values_f32.tsv"):
        cols = None
        for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
            if line.startswith("#"):
                continue
            f = line.split("\t")
            if cols is None:
                cols = f
                continue
            row = dict(zip(cols, f, strict=False))
            args = tuple(float(row[c]) for c in cols
                         if c[0] == "a" and c[1:].isdigit() and row[c] != "-")
            d = seen.setdefault(row["function"], set())
            d.add(args)
            d.add(tuple(f32(a) for a in args))
            k.setdefault(row["function"], row["k"])
    return seen, k


def scale_of(fn: Callable[..., mp.mpf], args: list[mp.mpf]) -> tuple[mp.mpf, mp.mpf]:
    """|o| + sum |a_i do/da_i|, central differences of route O with relative step 1e-25."""
    o = fn(*args)
    s = abs(o)
    for i, a in enumerate(args):
        h = max(abs(a), mp.mpf(1)) * mp.mpf(10) ** -25
        up = args.copy()
        dn = args.copy()
        up[i] = a + h
        dn[i] = a - h
        s += abs(a * (fn(*up) - fn(*dn)) / (2 * h))
    return o, s


def main() -> None:
    """Write deterministic fresh route O rows to stdout."""
    upstream = "none"
    if "--upstream-src" in sys.argv:
        path = sys.argv[sys.argv.index("--upstream-src") + 1]
        print(f"SKIPPED: route X from {path}: not wired in this script", file=sys.stderr)
    seen, kk = fixture_inputs()
    rng = np.random.default_rng(20261206)
    today = dt.datetime.now(dt.UTC).date().isoformat()
    print(f"# generator: tools/sverif/fresh_points.py {today} "
          f"mpmath {mp.__version__} upstream {upstream}")
    print(f"# scipy {SCIPY}; oracle digits {DIGITS}")
    print("# inputs not in tests/fixtures/ after rounding to f64 and to f32; "
          "o64/o32: oracle of the inputs rounded to the type")
    print("function\ta1\ta2\ta3\to64\tscale64\to32\tscale32\tk\tupstream")
    for name, (fn, cats) in FUNCS.items():
        for cat in cats:
            for _ in range(2):
                while True:
                    args = tuple(float(repr(rng.uniform(*r))) for r in cat)
                    if args not in seen[name] and tuple(f32(a) for a in args) not in seen[name]:
                        break
                try:
                    o64, s64 = scale_of(fn, [mp.mpf(a) for a in args])
                    o32, s32 = scale_of(fn, [mp.mpf(f32(a)) for a in args])
                except (F.NoValueError, ValueError, ZeroDivisionError):
                    continue
                pad = [repr(a) for a in args] + ["-"] * (3 - len(args))
                vals = [mp.nstr(v, 17) for v in (o64, s64, o32, s32)]
                print("\t".join([name, *pad, *vals, kk[name], "-"]))


if __name__ == "__main__":
    with mp.workdps(DIGITS):
        main()
