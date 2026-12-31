"""Independent Lagrange-coefficient references, rounded inputs in each precision.

Uses the separate mpmath universal propagation in tools/oracle/gen_three_body.py,
then projects its position and velocity onto the initial position/velocity basis.
Never imports or calls the Rust library. Output is generated, not hand edited.
"""

import importlib
import pathlib
import struct
import sys

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
ORACLE = importlib.import_module("gen_three_body")
DESTINATION = ROOT / "tests/sverif/generated/lagrange_coefficients.tsv"


def coefficients(args: list) -> list:
    """Project an independently propagated state using its Gram matrix."""
    state, time, mu = args[:6], args[6], args[7]
    end = ORACLE.propagate(state, time, mu)
    r, v = state[:3], state[3:]
    rr = sum(x * x for x in r)
    vv = sum(x * x for x in v)
    rv = sum(x * y for x, y in zip(r, v, strict=True))
    determinant = rr * vv - rv * rv
    result = []
    for vector in (end[:3], end[3:]):
        rp = sum(x * y for x, y in zip(r, vector, strict=True))
        vp = sum(x * y for x, y in zip(v, vector, strict=True))
        result.extend([(vv * rp - rv * vp) / determinant,
                       (rr * vp - rv * rp) / determinant])
    return result


def reference(args: list) -> tuple[list, list]:
    """Condition scale |o| + sum |a_i do/da_i|, central differences at 60 digits."""
    values = coefficients(args)
    scales = [abs(x) for x in values]
    for index, arg in enumerate(args):
        step = mp.mpf("1e-20") * max(1, abs(arg))
        upper, lower = args.copy(), args.copy()
        upper[index] += step
        lower[index] -= step
        up, down = coefficients(upper), coefficients(lower)
        for field in range(4):
            scales[field] += abs(arg * (up[field] - down[field]) / (2 * step))
    return values, scales


def main() -> None:
    """Write elliptic, near-parabolic and hyperbolic samples at signed times."""
    mp.mp.dps = 60
    lines = ["# generator: tools/sverif/lagrange_coefficients.py version 1",
             f"# mpmath {mp.__version__}; 60 digits; inputs rounded before evaluation",
             "# k=128: projection has two three-term dots and a 2x2 solve; the",
             "# nonparallel basis keeps its Gram determinant away from zero.",
             "precision\tr_x\tr_y\tr_z\tv_x\tv_y\tv_z\tdt\tmu\tf\tg\tfdot\tgdot\ts_f\ts_g\ts_fdot\ts_gdot\tk"]
    for precision in (32, 64):
        for speed in (0.5, 1.0, 1.4, 1.5):
            for time in (-1.0, -0.2, 0.0, 0.2, 1.0):
                args = [1.0, 0.2, 0.1, 0.1, speed, 0.05, time, 1.0]
                if precision == 32:
                    args = [struct.unpack("f", struct.pack("f", x))[0] for x in args]
                rounded = [mp.mpf(x) for x in args]
                values, scales = reference(rounded)
                lines.append("\t".join([str(precision), *[repr(x) for x in args],
                                        *[str(mp.nstr(x, 55)) for x in values + scales], "128"]))
    DESTINATION.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
