"""Generate multi-revolution Lambert references without calling the Rust crate."""

from __future__ import annotations

import argparse
import platform
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import formulas as fm

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

FIELDS = ("v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z")
ROOT = Path(__file__).resolve().parents[2]


@dataclass
class Problem:
    """Discrete choices held fixed during condition differentiation."""

    prograde: bool
    revs: int
    right: bool

    def parts(self, args: list[mp.mpf]) -> tuple[mp.mpf, mp.mpf, mp.mpf]:
        """Return geometry from the mathematical definitions."""
        return fm.lambert_parts(args[:3], args[3:6], prograde=self.prograde)

    def time(self, psi: mp.mpf, args: list[mp.mpf]) -> mp.mpf:
        """Evaluate the defining universal-variable time equation."""
        n1, n2, a = self.parts(args)
        return fm.lambert_time(psi, n1, n2, a, args[7])

    def velocities(self, psi: mp.mpf, args: list[mp.mpf]) -> list[mp.mpf]:
        """Recover endpoint velocities with the f and g relations."""
        n1, n2, a = self.parts(args)
        c2 = fm.o_stumpff(psi, 2)
        y = n1 + n2 + a * (psi * fm.o_stumpff(psi, 3) - 1) / mp.sqrt(c2)
        g = a * mp.sqrt(y / args[7])
        return [(b - (1 - y / n1) * x) / g for x, b in zip(args[:3], args[3:6], strict=True)] + [
            ((1 - y / n2) * b - x) / g for x, b in zip(args[:3], args[3:6], strict=True)
        ]

    def interval(self, args: list[mp.mpf]) -> tuple[mp.mpf, mp.mpf]:
        """Find the time minimum independently at 60 decimal digits."""
        lo = 4 * mp.pi**2 * self.revs**2 + mp.mpf("1e-25")
        hi = 4 * mp.pi**2 * (self.revs + 1)**2 - mp.mpf("1e-25")
        minimum = mp.findroot(lambda p: mp.diff(lambda q: self.time(q, args), p),
                              (lo, hi), solver="bisect", tol=mp.mpf("1e-55"), maxsteps=240)
        return (minimum, hi) if self.right else (lo, minimum)

    def solve(self, args: list[mp.mpf], interval: tuple[mp.mpf, mp.mpf]) -> mp.mpf:
        """Route O: mpmath findroot on the selected monotone branch."""
        return mp.findroot(lambda p: self.time(p, args) - args[6], interval,
                           solver="bisect", tol=mp.mpf("1e-55"), maxsteps=240)

    def scales(self, psi: mp.mpf, args: list[mp.mpf]) -> list[mp.mpf]:
        """C13: |v| + sum |a_i dv/da_i|, by implicit central differences."""
        delta = mp.mpf("1e-20")
        center = self.velocities(psi, args)
        slope = mp.diff(lambda p: self.time(p, args), psi)
        vp = [mp.diff(lambda p, j=j: self.velocities(p, args)[j], psi) for j in range(6)]
        scales = [abs(v) for v in center]
        for i, ai in enumerate(args):
            plus, minus = list(args), list(args)
            plus[i], minus[i] = ai * (1 + delta), ai * (1 - delta)
            dt = (self.time(psi, plus) - plus[6] - self.time(psi, minus) + minus[6]) / (2 * delta)
            vplus, vminus = self.velocities(psi, plus), self.velocities(psi, minus)
            for j in range(6):
                scales[j] += abs((vplus[j] - vminus[j]) / (2 * delta) - vp[j] * dt / slope)
        return scales

    def cross_check(
        self, args: list[mp.mpf], interval: tuple[mp.mpf, mp.mpf],
    ) -> list[float]:
        """Route X: float64 time equation with scipy brentq."""
        n1, n2, a = map(float, self.parts(args))
        mu, tof = float(args[7]), float(args[6])

        def time(psi: float) -> float:
            s = np.sqrt(psi)
            c2, c3 = (1 - np.cos(s)) / psi, (s - np.sin(s)) / s**3
            y = n1 + n2 + a * (psi * c3 - 1) / np.sqrt(c2)
            return ((y / c2)**1.5 * c3 + a * np.sqrt(y)) / np.sqrt(mu) - tof

        lo, hi = map(float, interval)
        edge = 1e-6
        lo, hi = lo + edge, hi - edge
        psi = brentq(time, lo, hi, xtol=1e-12)
        s = np.sqrt(psi)
        c2, c3 = (1 - np.cos(s)) / psi, (s - np.sin(s)) / s**3
        y = n1 + n2 + a * (psi * c3 - 1) / np.sqrt(c2)
        g = a * np.sqrt(y / mu)
        r1, r2 = np.array(args[:3], dtype=float), np.array(args[3:6], dtype=float)
        return [*list((r2 - (1 - y / n1) * r1) / g),
                *list(((1 - y / n2) * r2 - r1) / g)]


def rows(problem: Problem, args: list[mp.mpf], interval: tuple[mp.mpf, mp.mpf]) -> Iterator[str]:
    """Generate all six components after checking independent propagation."""
    psi = problem.solve(args, interval)
    values, scales = problem.velocities(psi, args), problem.scales(psi, args)
    end = fm.element_propagate(args[:3], values[:3], args[6], args[7])
    assert end is not None
    expected = zip(fm.STATE, [*args[3:6], *values[3:]], strict=True)
    assert all(abs(end[k] - v) < mp.mpf("1e-40") for k, v in expected)
    cross = problem.cross_check(args, interval)
    prefix = ["lambert_multi", "", ",".join(map(str, args[:3])), ",".join(map(str, args[3:6])),
              str(args[6]), str(args[7]), "prograde" if problem.prograde else "retrograde",
              str(problem.revs), str(int(problem.right))]
    for field, o, scale, x in zip(FIELDS, values, scales, cross, strict=True):
        assert abs(x - o) <= mp.mpf("1e-6") * scale
        prefix[1] = prefix[6] + "/" + field
        yield "\t".join([*prefix, "-", mp.nstr(o, 55), mp.nstr(scale, 55), "128", mp.nstr(x, 18)])


def generate(dtype: Callable) -> Iterator[str]:
    """Cover six geometries, both directions, revolutions 0..3 and both branches."""
    for index, degrees in enumerate((30, 60, 90, 120, 150, 170)):
        angle = mp.pi * degrees / 180
        radius = 1 + mp.mpf(index) / 10
        raw = [1, 0, 0, radius * mp.cos(angle), radius * mp.sin(angle) * mp.mpf("0.8"),
               radius * mp.sin(angle) * mp.mpf("0.6"), 0, mp.mpf("1.3")]
        args = [mp.mpf(float(dtype(v))) for v in raw]
        for prograde in (True, False):
            for revs in range(4):
                for right in (False, True):
                    problem = Problem(prograde, revs, right)
                    if revs == 0:
                        # Positive-psi zero-revolution roots are identical on both branches.
                        interval = (mp.mpf("1e-20"), 4 * mp.pi**2 - mp.mpf("1e-20"))
                        minimum_time = problem.time(interval[0], args)
                    else:
                        interval = problem.interval(args)
                        minimum_time = problem.time(interval[0] if right else interval[1], args)
                    for factor in (mp.mpf("1.2"), mp.mpf("2.0")):
                        args[6] = mp.mpf(float(dtype(minimum_time * factor)))
                        yield from rows(problem, args, interval)
                    if revs:
                        args[6] = mp.mpf(float(dtype(minimum_time / 2)))
                        direction = "prograde" if prograde else "retrograde"
                        yield "\t".join(["lambert_multi", direction + "/v1_x",
                                         ",".join(map(str, args[:3])),
                                         ",".join(map(str, args[3:6])),
                                         str(args[6]), str(args[7]), direction,
                                         str(revs), str(int(right)),
                                         "NoValue", "-", "-", "128", "-"])


def main() -> None:
    """Write deterministic data for the explicitly supplied generation date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    mp.mp.dps = 60
    output = ROOT / "tests" / "data"
    output.mkdir(exist_ok=True)
    for dtype, suffix in ((float, ""), (np.float32, "_f32")):
        header = ["# gen_lambert_multi.py version 1; date " + options.date,
                  (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}"),
                  "# O: 60 digits findroot; S: element propagation; X: float64 scipy brentq",
                  "# bound: |value-o| <= k eps scale; C13 implicit central differences",
                  "# eps=2^-52 (f64) or 2^-23 (f32)",
                  "function\tvariant\tr1\tr2\ttof\tmu\tdirection\trevs\tbranch\terror\to\tscale\tk\tx"]
        data = "\n".join([*header, *generate(dtype)]) + "\n"
        (output / f"lambert_multi{suffix}.tsv").write_text(data, encoding="utf-8")


if __name__ == "__main__":
    main()
