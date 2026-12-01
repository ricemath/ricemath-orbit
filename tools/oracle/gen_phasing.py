"""Generate independent departure and phasing references; never call the Rust crate."""

from __future__ import annotations

import argparse
import itertools
import pathlib
import platform
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy

if TYPE_CHECKING:
    from collections.abc import Iterator
    from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[2]
MU = 398600.4418


def evaluate(
    function: str, variant: str, args: list, backend: ModuleType | type[NumpyBackend]
) -> mp.mpf | np.float64:
    """Evaluate the defining closed forms in either numerical backend."""
    r, second, third, fourth = args
    pi = backend.pi
    if function == "departure_delta_v":
        return backend.sqrt(second**2 + 2 * third / r) - backend.sqrt(third / r)
    if function == "rendezvous_phase_angle":
        return pi * (1 - ((r + second) / (2 * second)) ** backend.mpf("1.5"))
    period = (2 * pi * third - second) / (third * backend.sqrt(fourth / r**3))
    if variant == "tof":
        return third * period
    if second == 0:
        return backend.mpf(0)
    axis = (fourth * (period / (2 * pi)) ** 2) ** (backend.mpf(1) / 3)
    return abs(backend.sqrt(fourth * (2 / r - 1 / axis)) - backend.sqrt(fourth / r))


class NumpyBackend:
    """Float64 operations for route X, independent of route O arithmetic."""

    pi = np.pi
    sqrt = staticmethod(np.sqrt)
    mpf = staticmethod(np.float64)


def cases() -> Iterator[tuple]:
    """Thirty physical cases per function, plus cancellation and domain edges."""
    radii = (6678, 7000, 10000, 20000, 30000, 42164)
    for r, speed in itertools.product(radii, (0, 1e-9, 1, 5, 10)):
        yield "departure_delta_v", "-", (r, speed, MU, 0), "-"
    for i, (r, phase) in enumerate(itertools.product(radii, (-3, -1, 0, 1, 3))):
        for variant in ("dv1", "dv2", "tof"):
            yield "phasing", variant, (r, phase, i % 5 + 1, MU), "-"
    for r1, r2 in itertools.product(radii, radii[:5]):
        yield "rendezvous_phase_angle", "-", (r1, r2, MU, 0), "-"
    for phase in (-1e-12, 1e-12):
        for variant in ("dv1", "dv2", "tof"):
            yield "phasing", variant, (7000, phase, 1, MU), "-"
    for variant in ("dv1", "dv2", "tof"):
        yield "phasing", variant, (7000, 1, 4294967295, MU), "-"
    yield from error_cases()


def error_cases() -> Iterator[tuple]:
    """Invalid arguments and an ellipse whose other apsis is negative."""
    for function, base, names in (
        ("departure_delta_v", (7000, 1, MU, 0), ("r", "v_inf", "mu")),
        ("phasing", (7000, 1, 1, MU), ("r", "phase", "revs", "mu")),
        ("rendezvous_phase_angle", (7000, 42164, MU, 0), ("r1", "r2", "mu")),
    ):
        for index, name in enumerate(names):
            bad_values = (0,) if name == "revs" else (-1, 0, float("nan"), float("inf"))
            if name == "phase":
                bad_values = (
                    -7,
                    7,
                    -2 * np.pi,
                    2 * np.pi,
                    6,
                    float("nan"),
                    float("inf"),
                )
            for bad in bad_values:
                if name == "v_inf" and bad == 0:
                    continue
                args = list(base)
                args[index] = bad
                yield function, "dv1" if function == "phasing" else "-", args, name


def reference(function: str, variant: str, args: list[float | int]) -> list[str]:
    """Route O and its relative-input condition scale at 60 decimal digits."""
    numbers = [mp.mpf(float(a)) for a in args]
    oracle = evaluate(function, variant, numbers, mp)
    scale = abs(oracle)
    for index, a in enumerate(numbers):
        if a == 0 or (function == "phasing" and index == 2):
            continue
        step = abs(a) * mp.mpf("1e-20")
        lower, upper = numbers.copy(), numbers.copy()
        lower[index], upper[index] = a - step, a + step
        derivative = (
            evaluate(function, variant, upper, mp)
            - evaluate(function, variant, lower, mp)
        ) / (2 * step)
        scale += abs(a * derivative)
    cross = evaluate(function, variant, [np.float64(a) for a in args], NumpyBackend)
    cross_text = (
        str(cross)
        if abs(mp.mpf(float(cross)) - oracle) <= mp.mpf("1e-6") * scale
        else "-"
    )
    return [mp.nstr(oracle, 65), mp.nstr(scale, 65), "32", cross_text]


def generate(date: str, dtype: type[np.float32 | np.float64], name: str) -> None:
    """Round inputs first, then calculate references for those exact inputs."""
    lines = [
        "# generator: tools/oracle/gen_phasing.py version 1",
        (
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        f"# date: {date}; route O: 60 digits; route X: numpy float64 closed forms",
        "# bound: abs(y-o) <= 32 eps scale; scale = abs(o) + sum abs(ai * doi/dai)",
        "# X is omitted (-) when the textbook form exceeds 1e-6 scale, per PLAN C13",
        "# revs is an exact integer, excluded from input rounding condition; X bound: 1e-6 scale",
        "# function\tvariant\ta1\ta2\ta3\ta4\terror\to\tscale\tk\tx",
    ]
    for function, variant, raw, error in cases():
        args = [
            float(dtype(a)) if not (function == "phasing" and i == 2) else int(a)
            for i, a in enumerate(raw)
        ]
        tail = (
            reference(function, variant, args)
            if error == "-"
            else ["0", "0", "32", "0"]
        )
        lines.append(
            "\t".join([function, variant, *(str(a) for a in args), error, *tail])
        )
    output = ROOT / "tests" / "data" / name
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Write the f64 and f32 files for an explicitly supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    generate(args.date, np.float64, "phasing.tsv")
    generate(args.date, np.float32, "phasing_f32.tsv")


if __name__ == "__main__":
    main()
