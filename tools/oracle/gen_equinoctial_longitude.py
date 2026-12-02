"""Generate equinoctial longitude references without calling the Rust crate."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import platform
import sys
from importlib.metadata import version
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")
mp, np = fm.mp, fm.np
ROOT = HERE.parent.parent
FUNCTIONS = (
    "mean_longitude_from_true",
    "eccentric_longitude_from_mean",
    "true_longitude_from_mean",
)
K = 64


def oracle(function: str, args: list) -> object:
    """Route O: the equinoctial equation and longitude half-angle identities."""
    f, g, angle = args
    s = mp.sqrt(1 - f * f - g * g)
    e = mp.hypot(f, g)
    angle = fm.wrap_pos(angle)
    if function == FUNCTIONS[0]:
        big_f = angle + 2 * mp.atan2(
            g * mp.cos(angle) - f * mp.sin(angle),
            1 + s + f * mp.cos(angle) + g * mp.sin(angle),
        )
        return fm.wrap_pos(big_f - f * mp.sin(big_f) + g * mp.cos(big_f))
    if not e:
        return angle
    big_f = mp.findroot(
        lambda x: x - f * mp.sin(x) + g * mp.cos(x) - angle,
        (angle - e, angle + e), solver="illinois", tol=mp.mpf("1e-57"),
    )
    if function == FUNCTIONS[1]:
        return fm.wrap_pos(big_f)
    return fm.wrap_pos(big_f + 2 * mp.atan2(
        f * mp.sin(big_f) - g * mp.cos(big_f),
        1 + s - f * mp.cos(big_f) - g * mp.sin(big_f),
    ))


def cases() -> Iterator[tuple[str, tuple, str]]:
    """All quadrants, circular and small eccentricity limits, turns, and invalid inputs."""
    for function in FUNCTIONS:
        for e in (0, 1e-12, 0.01, 0.3, 0.7, 0.95):
            for lp, angle in ((0.2, 0.4), (2.1, 2.8), (3.8, 4.7), (5.5, 5.9)):
                yield function, (e * float(mp.cos(lp)), e * float(mp.sin(lp)), angle), "-"
        for f, g, angle in ((0, 0, 0), (0.95, 0, 0), (0.95, 0, 1e-12),
                            (0, -0.95, -9.0), (-0.7, 0, 20.0), (0, 0, -0.0),
                            (1e-12, 1e-12, 0), (1e-12, 1e-12, 1e-12)):
            yield function, (f, g, angle), "-"
        angle_name = "true_longitude" if function == FUNCTIONS[0] else "mean_longitude"
        for index, name in enumerate(("f", "g", angle_name)):
            for bad in (float("nan"), float("inf"), -float("inf")):
                args = [0.2, 0.3, 0.4]
                args[index] = bad
                yield function, tuple(args), name
        for f, g in ((1, 0), (0, -1), (0.8, 0.8), (1e30, 1e30)):
            yield function, (f, g, 0.4), "e"



if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        for dtype, name in (
            (np.float64, "equinoctial_longitude.tsv"),
            (np.float32, "equinoctial_longitude_f32.tsv"),
        ):
            lines = [
                "# generator: tools/oracle/gen_equinoctial_longitude.py version 2",
                (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                 f"numpy {np.__version__}; scipy {version('scipy')}"),
                (f"# date: {date}; precision: 60 digits; "
                 "route O: equinoctial equation, mpmath findroot"),
                "# route X: classical anomaly chain at 60 digits; route P: Rust round trips",
                "# bound: abs(wrapped(y-o)) <= k eps scale; eps = 2^-52 (f64), 2^-23 (f32)",
                ("# scale = abs(o) + sum abs(ai * do/dai); k = 64; "
                 "error = InvalidInput argument name"),
                "# function\tf\tg\tangle\terror\to\tscale\tk\tx",
            ]
            for function, raw, error in cases():
                args = [float(dtype(a)) for a in raw]
                tail = ["0", "0", str(K), "0"]
                if error == "-":
                    numbers = [mp.mpf(a) for a in args]
                    value = mp.mpf(oracle(function, numbers))
                    scale = abs(value)
                    for index, a in enumerate(numbers):
                        if not a:
                            continue
                        step = abs(a) * mp.mpf("1e-22")
                        low, high = numbers.copy(), numbers.copy()
                        low[index], high[index] = a - step, a + step
                        delta = mp.fsub(oracle(function, high), oracle(function, low))
                        scale += abs(a * fm.wrap_sym(delta) / (2 * step))
                    # Route X reuses the classical half-angle chain, independent of route O.
                    f, g, angle = numbers
                    e, lp = mp.hypot(f, g), mp.atan2(g, f)
                    if function == FUNCTIONS[0]:
                        eccentric = fm.s_eccentric_from_true(angle - lp, e)
                        cross = fm.wrap_pos(fm.o_mean_from_eccentric(eccentric, e) + lp)
                    else:
                        eccentric = fm.o_eccentric_from_mean(fm.wrap_sym(angle - lp), e)
                        longitude = (
                            eccentric if function == FUNCTIONS[1]
                            else fm.s_true_from_eccentric(eccentric, e)
                        )
                        cross = fm.wrap_pos(longitude + lp)
                    assert abs(fm.wrap_sym(cross - value)) <= mp.mpf("1e-50") * (1 + scale)
                    # Use the equivalent X angle nearest O so float parsing preserves the seam.
                    cross = value + fm.wrap_sym(cross - value)
                    tail = [mp.nstr(value, 65), mp.nstr(scale, 65), str(K), mp.nstr(cross, 65)]
                lines.append("\t".join([function, *(repr(a) for a in args), error, *tail]))
            output = ROOT / "tests" / "data" / name
            output.write_text("\n".join(lines) + "\n", encoding="utf-8")
