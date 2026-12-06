"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] > tests/sverif/generated/fresh_points.tsv

The oracle is tools/oracle/formulas.py (route O, mpmath at 60 digits). The scale of a row is
|o| + sum |a_i do/da_i| (central differences, as in the fixtures). Inputs are drawn with a fixed
seed; a draw that equals a fixture input after rounding to f64 or to f32 is drawn again.
"""

import datetime
import math
import pathlib
import random
import struct
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

import types  # noqa: E402

try:
    import scipy  # noqa: F401, E402
except ImportError:
    # formulas.py imports scipy for its route S and route P helpers only; route O (used here)
    # does not call it. Stub the names so the import works, and say so in the header.
    SCIPY = "missing (route O only)"
    _sp = types.ModuleType("scipy")
    _sp.integrate = types.ModuleType("scipy.integrate")
    _sp.optimize = types.ModuleType("scipy.optimize")
    sys.modules.update({"scipy": _sp, "scipy.integrate": _sp.integrate, "scipy.optimize": _sp.optimize})
else:
    SCIPY = scipy.__version__

import mpmath as mp  # noqa: E402
import formulas as F  # noqa: E402

mp.mp.dps = 60


def f32(x):
    """Round a float to float32 and back."""
    try:
        return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError:
        return math.copysign(math.inf, x)


def stump(which):
    return lambda psi: F.o_stumpff(psi, which)


# name -> (oracle callable, categories of drawn inputs); each category is a function rng -> args.
def ecc(rng, lo, hi):
    return rng.uniform(lo, hi)


FUNCS = {
    "true_from_eccentric": (F.o_true_from_eccentric, [
        lambda r: (r.uniform(-3.0, 3.0), r.uniform(0.1, 0.9)),
        lambda r: (r.uniform(-3.1, 3.1), r.uniform(0.9, 0.9999)),
        lambda r: (r.uniform(-3.1, 3.1), r.uniform(1e-8, 1e-5)),
        lambda r: (r.uniform(1e-6, 1e-3), r.uniform(0.2, 0.8)),
    ]),
    "eccentric_from_true": (F.o_eccentric_from_true, [
        lambda r: (r.uniform(-3.0, 3.0), r.uniform(0.1, 0.9)),
        lambda r: (r.uniform(-3.1, 3.1), r.uniform(0.9, 0.9999)),
        lambda r: (r.uniform(-3.1, 3.1), r.uniform(1e-8, 1e-5)),
        lambda r: (r.uniform(1e-6, 1e-3), r.uniform(0.2, 0.8)),
    ]),
    "mean_from_eccentric": (F.o_mean_from_eccentric, [
        lambda r: (r.uniform(-3.0, 3.0), r.uniform(0.1, 0.9)),
        lambda r: (r.uniform(-3.1, 3.1), r.uniform(0.9, 0.9999)),
        lambda r: (r.uniform(-3.1, 3.1), r.uniform(1e-8, 1e-5)),
    ]),
    "true_from_hyperbolic": (F.o_true_from_hyperbolic, [
        lambda r: (r.uniform(-3.0, 3.0), r.uniform(1.1, 3.0)),
        lambda r: (r.uniform(-8.0, 8.0), r.uniform(1.0001, 1.01)),
        lambda r: (r.uniform(1e-6, 1e-3), r.uniform(1.5, 4.0)),
    ]),
    "hyperbolic_from_true": (F.o_hyperbolic_from_true, [
        lambda r: (r.uniform(-1.9, 1.9), r.uniform(2.0, 4.0)),
        lambda r: (r.uniform(-1.0, 1.0), r.uniform(1.01, 1.5)),
        lambda r: (r.uniform(1e-6, 1e-3), r.uniform(1.5, 4.0)),
    ]),
    "mean_from_hyperbolic": (F.o_mean_from_hyperbolic, [
        lambda r: (r.uniform(-3.0, 3.0), r.uniform(1.1, 3.0)),
        lambda r: (r.uniform(-8.0, 8.0), r.uniform(1.0001, 1.01)),
        lambda r: (r.uniform(1e-6, 1e-3), r.uniform(1.5, 4.0)),
    ]),
    "eccentric_from_mean": (F.o_eccentric_from_mean, [
        lambda r: (r.uniform(-3.0, 3.0), r.uniform(0.1, 0.9)),
        lambda r: (r.uniform(-3.1, 3.1), r.uniform(0.9, 0.999)),
        lambda r: (r.uniform(1e-6, 1e-3), r.uniform(0.5, 0.99)),
    ]),
    "stumpff_c2": (stump(2), [
        lambda r: (r.uniform(-30.0, 30.0),),
        lambda r: (r.uniform(-1e-3, 1e-3),),
        lambda r: (r.uniform(38.0, 39.4),),
        lambda r: (r.uniform(-200.0, -50.0),),
    ]),
    "stumpff_c3": (stump(3), [
        lambda r: (r.uniform(-30.0, 30.0),),
        lambda r: (r.uniform(-1e-3, 1e-3),),
        lambda r: (r.uniform(38.0, 39.4),),
        lambda r: (r.uniform(-200.0, -50.0),),
    ]),
    "plane_change": (F.o_plane_change, [
        lambda r: (r.uniform(0.5, 12.0), r.uniform(0.05, 3.0)),
        lambda r: (r.uniform(0.5, 12.0), r.uniform(1e-6, 1e-3)),
        lambda r: (r.uniform(0.5, 12.0), r.uniform(3.1, 3.14159)),
    ]),
    "combined_plane_change": (F.o_combined_plane_change, [
        lambda r: (r.uniform(1.0, 9.0), r.uniform(1.0, 9.0), r.uniform(0.05, 3.0)),
        lambda r: (r.uniform(1.0, 9.0), r.uniform(1.0, 9.0), r.uniform(1e-6, 1e-3)),
        lambda r: (r.uniform(1.0, 9.0), r.uniform(1.0, 9.0), r.uniform(3.1, 3.14159)),
    ]),
}


def fixture_inputs():
    """The input rows of tests/fixtures/, as sets of float tuples (f64 and f32 rounding)."""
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
            row = dict(zip(cols, f))
            args = tuple(float(row[c]) for c in cols if c[0] == "a" and c[1:].isdigit() and row[c] != "-")
            d = seen.setdefault(row["function"], set())
            d.add(args)
            d.add(tuple(f32(a) for a in args))
            k.setdefault(row["function"], row["k"])
    return seen, k


def scale_of(fn, args):
    """|o| + sum |a_i do/da_i|, central differences of route O with relative step 1e-25."""
    o = fn(*args)
    s = abs(o)
    for i, a in enumerate(args):
        h = max(abs(a), mp.mpf(1)) * mp.mpf(10) ** -25
        up = list(args)
        dn = list(args)
        up[i] = a + h
        dn[i] = a - h
        s += abs(a * (fn(*up) - fn(*dn)) / (2 * h))
    return o, s


def main():
    upstream = "none"
    if "--upstream-src" in sys.argv:
        path = sys.argv[sys.argv.index("--upstream-src") + 1]
        print(f"SKIPPED: route X from upstream code at {path}: not wired in this script", file=sys.stderr)
    seen, kk = fixture_inputs()
    rng = random.Random(20261206)
    today = datetime.date.today().isoformat()
    print(f"# generator: tools/sverif/fresh_points.py {today} mpmath {mp.__version__} upstream {upstream}")
    print(f"# scipy {SCIPY}")
    print("# inputs not in tests/fixtures/ after rounding to f64 and to f32; o64/o32: oracle of the inputs rounded to the type")
    print("function\ta1\ta2\ta3\to64\tscale64\to32\tscale32\tk\tupstream")
    for name, (fn, cats) in FUNCS.items():
        for cat in cats:
            for _ in range(2):
                while True:
                    args = tuple(float(repr(x)) for x in cat(rng))
                    if tuple(args) not in seen[name] and tuple(f32(a) for a in args) not in seen[name]:
                        break
                try:
                    o64, s64 = scale_of(fn, [mp.mpf(a) for a in args])
                    o32, s32 = scale_of(fn, [mp.mpf(f32(a)) for a in args])
                except (F.NoValueError, ValueError, ZeroDivisionError):
                    continue
                pad = [repr(a) for a in args] + ["-"] * (3 - len(args))
                fmt = lambda v: mp.nstr(v, 17)
                print("\t".join([name, *pad, fmt(o64), fmt(s64), fmt(o32), fmt(s32), kk[name], "-"]))


if __name__ == "__main__":
    main()
