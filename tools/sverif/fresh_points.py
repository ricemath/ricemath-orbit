"""Fresh oracle points for SVERIF-2: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
Redirect stdout to tests/sverif/generated/fresh_points.tsv.
Use --check-available-x to cross-check stored O rows with available numpy/scipy routes.

The oracle is tools/oracle/formulas.py (route O, mpmath at 60 digits). The scale of a row is
|o| + sum |a_i do/da_i| (central differences, as in the fixtures). Inputs are drawn with a fixed
seed; a draw that equals a fixture input after rounding to f64 or to f32 is drawn again.
"""

import csv
import datetime as dt
import importlib
import importlib.util
import math
import pathlib
import platform
import struct
import sys
import types
from collections.abc import Callable
from typing import Protocol

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

if importlib.util.find_spec("scipy") is None:
    # formulas.py imports scipy for its route S and route X helpers only; route O (used here)
    # does not call it. Stub the names so the import works, and say so in the header.
    SCIPY = "missing (route O only)"
    for _n in ("scipy", "scipy.integrate", "scipy.optimize"):
        sys.modules[_n] = types.ModuleType(_n)
    vars(sys.modules["scipy"]).update(integrate=sys.modules["scipy.integrate"],
                                      optimize=sys.modules["scipy.optimize"])
    vars(sys.modules["scipy.optimize"]).update(brentq=None)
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


CLASSICAL_RANGES = ((0.8, 3.0), (0.1, 0.85), (0.15, 2.8), (0.2, 5.8),
                    (0.2, 5.8), (-1.5, 1.5))
EQUINOCTIAL_RANGES = ((0.8, 3.0), (0.1, 0.4), (-0.3, -0.1), (0.1, 0.7),
                      (-0.5, -0.1), (0.3, 5.5))
STATE_RANGES = ((0.8, 1.5), (0.1, 0.4), (0.1, 0.4), (-0.3, -0.1),
                (0.8, 1.5), (0.2, 0.7))
MU = ((0.8, 1.3),)
BODY = ((0.8, 1.3), (0.0005, 0.002), (0.3, 0.6))
PHASING = importlib.import_module("gen_phasing")
FLIGHT = importlib.import_module("gen_time_of_flight")
CONIC = importlib.import_module("gen_conic_point")
DELAUNAY = importlib.import_module("gen_delaunay")
LONGITUDE = importlib.import_module("gen_equinoctial_longitude")


def elements(names: tuple, args: tuple) -> dict:
    """Unpack the spec's element field order."""
    return dict(zip(names, args, strict=True))


FUNCS.update({
    "hyperbolic_from_mean": (F.o_hyperbolic_from_mean, HYP),
    "true_from_parabolic_mean": (F.o_true_from_parabolic_mean, [((-4.0, 4.0),)]),
    "parabolic_mean_from_true": (F.o_parabolic_mean_from_true, [((-2.8, 2.8),)]),
    "true_from_mean": (F.o_true_from_mean, ELL + HYP + [((-2.0, 2.0), (1.0, 1.0))]),
    "classical_to_state": (lambda *a: F.o_classical_to_state(elements(F.CLASSICAL, a[:6]), a[6]),
                           [CLASSICAL_RANGES + MU,
                            (CLASSICAL_RANGES[0], (1.0, 1.0), *CLASSICAL_RANGES[2:], *MU),
                            (CLASSICAL_RANGES[0], (1.1, 2.0), *CLASSICAL_RANGES[2:], *MU)]),
    "state_to_classical": (lambda *a: F.o_state_to_classical(a[:3], a[3:6], a[6]),
                           [STATE_RANGES + MU]),
    "equinoctial_to_state": (lambda *a: F.o_equinoctial_to_state(
        elements(F.EQUINOCTIAL, a[:6]), a[6]),
                             [EQUINOCTIAL_RANGES + MU]),
    "state_to_equinoctial": (lambda *a: F.o_state_to_equinoctial(a[:3], a[3:6], a[6]),
                             [STATE_RANGES + MU]),
    "classical_to_equinoctial": (lambda *a: F.o_classical_to_equinoctial(elements(F.CLASSICAL, a)),
                                 [CLASSICAL_RANGES]),
    "equinoctial_to_classical": (lambda *a: F.o_equinoctial_to_classical(
        elements(F.EQUINOCTIAL, a)),
                                 [EQUINOCTIAL_RANGES]),
    "universal_anomaly": (F.o_universal_anomaly,
                          [((0.8, 1.3), (-0.3, 0.3), alpha, time, *MU)
                           for alpha in ((-0.4, -0.1), (0.0, 0.0), (0.1, 0.8))
                           for time in ((-2.0, -0.1), (0.1, 2.0))]),
    "propagate": (lambda *a: F.o_propagate(a[:3], a[3:6], a[6], a[7]),
                   [(*STATE_RANGES, time, *MU)
                    for time in ((-2.0, -0.1), (1e-8, 1e-6), (0.1, 3.0))]),
    "hohmann": (F.o_hohmann, [((0.7, 1.0), (1.1, 3.0), *MU),
                              ((1.1, 3.0), (0.7, 1.0), *MU)]),
    "bielliptic": (F.o_bielliptic, [((0.7, 1.0), (3.1, 5.0), (1.1, 3.0), *MU)]),
    "j2_rates": (F.o_j2_rates, [((1.0, 3.0), (0.01, 0.8), (0.1, 3.0), *BODY)]),
    "sun_synchronous_inclination": (F.o_sun_synchronous_inclination,
                                    [((1.0, 1.5), (0.01, 0.3), (1e-6, 1e-5), *BODY)]),
    "phasing": (lambda *a: {f: PHASING.evaluate("phasing", f, list(a), mp)
                            for f in ("dv1", "dv2", "tof")},
                [((0.8, 2.0), phase, (3.0, 3.0), *MU)
                          for phase in ((-3.0, -0.1), (0.1, 3.0), (1e-8, 1e-6))]),
    "departure_delta_v": (lambda *a: PHASING.evaluate("departure_delta_v", "-", [*a, 0], mp),
                           [((0.8, 2.0), (0.0, 3.0), *MU)]),
    "rendezvous_phase_angle": (lambda *a: PHASING.evaluate("rendezvous_phase_angle", "-",
                                                         [*a, 0], mp),
                               [((0.8, 2.0), (2.1, 4.0), *MU)]),
})
for _name in ("time_of_flight", "true_at_time"):
    FUNCS[_name] = (lambda *a, name=_name: FLIGHT.evaluate(name, list(a), FLIGHT.MpBackend),
                    [((0.8, 2.0), e, (-1.0, 1.0), (-0.8, 1.5), *MU)
                     for e in ((0.1, 0.8), (1.0, 1.0), (1.1, 2.0))])
for _prograde in (True, False):
    FUNCS[f"lambert:{'prograde' if _prograde else 'retrograde'}"] = (
        lambda *a, prograde=_prograde: F.o_lambert(a[:3], a[3:6], a[6], a[7],
                                                 prograde=prograde),
        [((0.8, 1.4), (0.1, 0.3), (0.1, 0.3), (-0.4, 0.1), (0.8, 1.4),
          (0.3, 0.7), (0.8, 3.0), *MU)])


PERIODS = importlib.import_module("gen_j2_periods")
SECULAR = importlib.import_module("gen_j2_propagation")
BOUNDS = importlib.import_module("gen_lambert_bounds")
MULTI = importlib.import_module("gen_lambert_multi")
for _name in ("nodal_period", "apsidal_period", "sun_synchronous_semi_major_axis"):
    _ranges = ((1.1, 3.2), (0.02, 0.7), (0.2, 1.0), *BODY)
    if _name == "sun_synchronous_semi_major_axis":
        _ranges = ((0.02, 0.7), (1.8, 2.7), (1e-6, 1e-5), *BODY)
    FUNCS[_name] = (lambda *a, name=_name: PERIODS.evaluate(name, list(a), mp), [_ranges])
FUNCS["propagate_j2_secular"] = (
    lambda *a: dict(zip(SECULAR.FIELDS, SECULAR.evaluate(list(a)), strict=True)),
    [(*CLASSICAL_RANGES, time, *BODY) for time in ((-30.0, -0.2), (0.2, 30.0))])
LAMBERT_GEOMETRY = ((0.8, 1.4), (0.1, 0.3), (0.1, 0.3), (-0.4, 0.1),
                    (0.8, 1.4), (0.3, 0.7))
for _prograde in (True, False):
    _direction = "prograde" if _prograde else "retrograde"
    FUNCS[f"lambert_min_energy:{_direction}"] = (
        lambda *a, prograde=_prograde: dict(zip(
            ("semi_major_axis", "tof"), BOUNDS.defining(list(a), prograde=prograde)[:2],
            strict=True)), [(*LAMBERT_GEOMETRY, *MU)])
    FUNCS[f"lambert_parabolic_time:{_direction}"] = (
        lambda *a, prograde=_prograde: BOUNDS.defining(list(a), prograde=prograde)[2],
        [(*LAMBERT_GEOMETRY, *MU)])
    for _revs in (1, 2, 3):
        for _right in (False, True):
            _branch = "right" if _right else "left"
            # Time is well above each minimum for these unit-scale geometries.
            FUNCS[f"lambert_multi:{_direction}:{_revs}:{_branch}"] = (
                MULTI.Problem(_prograde, _revs, _right),
                [(*LAMBERT_GEOMETRY, (40.0, 50.0), *MU)])


def reference(fn: Callable, args: list[mp.mpf]) -> tuple[dict, dict]:
    """Reuse the independent implicit derivative scale for multi-revolution roots."""
    if isinstance(fn, MULTI.Problem):
        root = fn.solve(args, fn.interval(args))
        return (dict(zip(MULTI.FIELDS, fn.velocities(root, args), strict=True)),
                dict(zip(MULTI.FIELDS, fn.scales(root, args), strict=True)))
    return scale_of(fn, args, discrete=fn is FUNCS["phasing"][0])

def named(fields: tuple, values: tuple) -> dict:
    """Name a tuple of oracle components."""
    return dict(zip(fields, values, strict=True))


# Conic points, Delaunay variables and equinoctial longitudes: fresh O for the nine APIs.
# Ranges stay inside the open domain (0 < e < 1, r between the apsides, |H| < G <= L).
_P, _E, _NU = (0.9, 1.1), (0.3, 0.6), (0.1, 3.0)
FUNCS.update({
    "flight_path_angle": (lambda *a: CONIC.oracle(0, list(a)), [(_E, _NU),
                         ((0.05, 0.3), (-3.0, -0.1))]),
    "radius_at_true": (lambda *a: CONIC.oracle(1, [*a, 1]),
                       [(_P, _E, _NU), (_P, _E, (-3.0, -0.1))]),
    "speed_at_true": (lambda *a: CONIC.oracle(2, list(a)),
                      [(_P, _E, _NU, *MU), (_P, _E, (-3.0, -0.1), *MU)]),
    "true_at_radius": (lambda *a: CONIC.oracle(3, [*a, 1]), [(_P, _E, (0.9, 1.2))]),
    "classical_to_delaunay": (
        lambda *a: named(DELAUNAY.FIELDS[0], DELAUNAY.forward(list(a))),
        [((0.8, 3.0), (0.1, 0.85), (0.2, 2.8), (0.2, 5.8), (0.2, 5.8), _NU, *MU)]),
    "delaunay_to_classical": (
        lambda *a: named(DELAUNAY.FIELDS[1], DELAUNAY.inverse(list(a))),
        [((1.0, 1.5), (0.5, 0.9), (-0.4, 0.4), _NU, (0.2, 5.8), (0.2, 5.8), *MU)]),
})
for _name in LONGITUDE.FUNCTIONS:
    FUNCS[_name] = (lambda *a, name=_name: LONGITUDE.oracle(name, list(a)),
                    [((-0.5, 0.5), (-0.5, 0.5), (0.1, 6.2)),
                     ((-1e-6, 1e-6), (-1e-6, 1e-6), (0.1, 6.2))])


def f32(x: float) -> float:
    """Round a float to float32 and back."""
    try:
        return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError:
        return math.copysign(math.inf, x)


def row_args(row: dict, cols: list[str]) -> tuple[float, ...]:
    """Read the numeric inputs of one fixture row."""
    if "r1" in row:
        keys = ("mu",) if row["function"] in {
            "lambert_min_energy", "lambert_parabolic_time"} else ("tof", "mu")
        return (tuple(float(v) for key in ("r1", "r2") for v in row[key].split(","))
                + tuple(float(row[key]) for key in keys))
    if "p" in row:
        return tuple(float(row[key]) for key in SECULAR.NAMES)
    first = cols.index("function") + 1
    last = cols.index("error") if "error" in cols else cols.index("oracle")
    return tuple(float(row[c]) for c in cols[first:last]
                 if c != "variant" and row[c] != "-")


def fixture_inputs() -> tuple[dict[str, set[tuple[float, ...]]], dict[str, str]]:
    """Read fixture inputs rounded to both types, and each function's k."""
    seen = {}
    k = {}
    paths = [ROOT / "tests" / "fixtures" / name
             for name in ("values.tsv", "values_f32.tsv")]
    # tests/uncertain.rs replays uncertain_reference.tsv (derivative rows, not plain results).
    paths.extend(p for p in sorted((ROOT / "tests" / "data").glob("*.tsv"))
                 if p.name not in {"uncertain_reference.tsv", "tle.tsv", "sgp4.tsv",
                                   "lambert_izzo.tsv"})
    for path in paths:
        cols = None
        for line in path.read_text().splitlines():
            if line.startswith("# function"):
                cols = line.removeprefix("# ").split("\t")
            if line.startswith("#"):
                continue
            f = line.split("\t")
            if cols is None:
                cols = f
                continue
            row = dict(zip(cols, f, strict=True))
            args = row_args(row, cols)
            d = seen.setdefault(row["function"], set())
            d.add(args)
            d.add(tuple(f32(a) for a in args))
            # three_body.tsv has no k column: its last column holds the bound factor.
            kval = row.get("k", row.get("scale") if "oracle" in row and "error" not in row
                           else "-")
            if kval != "-":
                k.setdefault(row["function"], kval)
            if row["function"] in ("departure_delta_v", "rendezvous_phase_angle"):
                d.add(args[:3])
                d.add(tuple(f32(a) for a in args[:3]))
    return seen, k


def outputs(fn: Callable, args: list[mp.mpf]) -> dict:
    """Normalize scalar and structured oracle outputs without dropping components."""
    result = fn(*args)
    return result if isinstance(result, dict) else {"-": result}


def scale_of(fn: Callable, args: list[mp.mpf], *, discrete: bool = False) -> tuple[dict, dict]:
    """Component condition scales, excluding only the exact integer revs."""
    oracle = outputs(fn, args)
    scales = {key: abs(value) for key, value in oracle.items()}
    for i, a in enumerate(args):
        if discrete and i == 2:
            continue
        h = max(abs(a), mp.mpf(1)) * mp.mpf(10) ** -25
        up, dn = args.copy(), args.copy()
        up[i], dn[i] = a + h, a - h
        # Conic formulas near e=1 lose digits internally before the derivative division.
        with mp.workdps(110):
            upper, lower = outputs(fn, up), outputs(fn, dn)
        for key in oracle:
            scales[key] += abs(a * (upper[key] - lower[key]) / (2 * h))
    return oracle, scales


class XAdapter(Protocol):
    """The optional independent float64 route exposed by an oracle descriptor."""

    x: Callable[..., float | dict[str, float]] | None


def available_x(name: str, field: str, args: list[float], fn: XAdapter | None,
                option: str = "") -> float | None:
    """Call independent float64 adapters; arithmetic failures mean X is unavailable."""
    try:
        if name in {"phasing", "departure_delta_v", "rendezvous_phase_angle"}:
            packed = args if name == "phasing" else [*args, 0]
            value = PHASING.evaluate(name, field, packed, PHASING.NumpyBackend)
        elif name in {"time_of_flight", "true_at_time"}:
            value = FLIGHT.evaluate(name, args, FLIGHT.NpBackend)
        elif name in {"nodal_period", "apsidal_period", "sun_synchronous_semi_major_axis"}:
            value = PERIODS.evaluate(name, [np.float64(a) for a in args], PERIODS.NUMPY)
        elif name == "propagate_j2_secular":
            value = dict(zip(SECULAR.FIELDS, SECULAR.evaluate(
                [mp.mpf(a) for a in args], bisect=True), strict=True))
        elif name in {"lambert_min_energy", "lambert_parabolic_time"}:
            values = BOUNDS.universal([mp.mpf(a) for a in args],
                                      prograde=option == "prograde")
            value = dict(zip(("semi_major_axis", "tof"), values[:2], strict=True)) \
                if name == "lambert_min_energy" else values[2]
        elif name == "lambert_multi":
            direction, revs, branch = option.split(":")
            problem = MULTI.Problem(direction == "prograde", int(revs), branch == "right")
            numbers = [mp.mpf(a) for a in args]
            value = dict(zip(MULTI.FIELDS, problem.cross_check(
                numbers, problem.interval(numbers)), strict=True))
        else:
            value = fn.x(*args) if fn is not None and fn.x is not None else None
        return value[field] if isinstance(value, dict) else value
    except (ArithmeticError, ValueError):
        return None


def check_available_x() -> None:
    """Audit available X against stored O without calling the crate or changing references."""
    if SCIPY.startswith("missing"):
        message = "SKIPPED: available-X audit requires scipy"
        raise SystemExit(message)
    generator = importlib.import_module("gen_fixtures")
    functions = {fn.name: fn for fn in generator.build()}
    counts = {}
    path = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    with path.open() as stream:
        rows = csv.DictReader((line for line in stream if not line.startswith("#")),
                              delimiter="\t")
        for row in rows:
            name, variant = row["function"], row["variant"]
            args = [float(row[f"a{i}"]) for i in range(1, 11) if row[f"a{i}"] != "-"]
            fn = functions.get(name)
            option, _, field = variant.partition("/")
            field = field or variant
            if name == "lambert":
                fn = generator.lambert_fn(fn, option)
            tally = counts.setdefault(name, {"retained": 0, "dropped": 0, "unavailable": 0})
            for precision in ("64", "32"):
                rounded = args if precision == "64" else [f32(a) for a in args]
                value = available_x(name, field, rounded, fn, option)
                if value is None:
                    tally["unavailable"] += 1
                elif not math.isfinite(value) or abs(value - float(row[f"o{precision}"])) > (
                        1e-6 * float(row[f"scale{precision}"])):
                    tally["dropped"] += 1
                else:
                    tally["retained"] += 1
    for name, tally in sorted(counts.items()):
        print(name, " ".join(f"{key}={value}" for key, value in tally.items()))
    print("X totals:", {key: sum(tally[key] for tally in counts.values())
                         for key in ("retained", "dropped", "unavailable")})


# Added since 2026-12-07: low thrust, Clohessy-Wiltshire, three-body (gen_relative, gen_three_body).
RELATIVE = importlib.import_module("gen_relative")
THREE = importlib.import_module("gen_three_body")
INTEGER_ARGS = {"repeat_ground_track_semi_major_axis": (0, 1)}
EARTH = ((6.0e-5, 8.0e-5), (3.9e5, 4.0e5))
EDELBAUM = [((0.5, 3.0), (0.5, 3.0), (0.05, 1.9)), ((0.5, 3.0), (0.5, 3.0), (1e-6, 1e-3)),
            ((0.5, 3.0), (0.5, 3.0), (1.995, 2.0))]
for _name in ("edelbaum_delta_v", "edelbaum_start_yaw"):
    FUNCS[_name] = (lambda *a, name=_name: RELATIVE.evaluate(name, "-", list(a)), EDELBAUM)
FUNCS.update({
    "constant_acceleration_time": (lambda *a: RELATIVE.evaluate(
        "constant_acceleration_time", "-", list(a)), [((0.1, 5.0), (1e-4, 1e-2))]),
    "oberth_excess_speed": (lambda *a: RELATIVE.evaluate("oberth_excess_speed", "-", list(a)),
                            [((0.0, 2.0), (0.1, 2.0), (1.1, 3.0), *MU),
                             ((1e-6, 1e-3), (0.1, 2.0), (1.1, 3.0), *MU)]),
    "ground_track_shift": (lambda *a: RELATIVE.evaluate("ground_track_shift", "-", list(a)),
                           [((1.0, 5.0), (-1e-2, 1e-2))]),
    "repeat_ground_track_semi_major_axis": (
        lambda *a: RELATIVE.evaluate("repeat_ground_track_semi_major_axis", "-", list(a)),
        [((3.0, 15.0), (1.0, 4.0), *EARTH)]),
    "hill_drift_per_orbit": (lambda *a: RELATIVE.evaluate("hill_drift_per_orbit", "-", list(a)),
                             [((-5.0, 5.0),)]),
    "hill_drift_rate": (lambda *a: RELATIVE.evaluate("hill_drift_rate", "-", list(a)),
                        [((0.001, 0.01), (-5.0, 5.0))]),
    "cw_state_transition": (
        lambda *a: {v: RELATIVE.evaluate("cw_state_transition", v, list(a))
                    for v in ("00", "01", "03", "04", "10", "13", "14", "22", "25", "41", "52")},
        [((0.5, 2.0), (0.1, 3.0)), ((0.5, 2.0), (1e-6, 1e-3)), ((0.5, 2.0), (50.0, 100.0))]),
    "cw_propagate": (
        lambda *a: {str(i): RELATIVE.evaluate("cw_propagate", str(i), list(a)) for i in range(6)},
        [((0.5, 2.0), (0.1, 3.0), *((-1.0, 1.0),) * 6)]),
})
_R = ((0.2, 0.8), (-0.4, 0.4), (-0.3, 0.3))
FUNCS.update({
    "jacobi_constant": (lambda *a: THREE.jacobi(list(a[:3]), list(a[3:6]), a[6]),
                        [(*_R, *((-0.5, 0.5),) * 3, (0.001, 0.5)),
                         (*_R, *((-0.5, 0.5),) * 3, (1e-6, 1e-4))]),
    "cr3bp_acceleration": (lambda *a: named(("0", "1", "2"), tuple(
        THREE.acceleration(list(a[:3]), list(a[3:6]), a[6]))),
                           [(*_R, *((-0.5, 0.5),) * 3, (0.001, 0.5))]),
    "lagrange_points": (lambda m: {f"x{i + 1}": p[0] for i, p in enumerate(THREE.lagrange(m))}
                        | {"y4": THREE.lagrange(m)[3][1]}, [((0.001, 0.5),), ((1e-6, 1e-4),)]),
})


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
          f"version 3 Python {platform.python_version()} mpmath {mp.__version__} "
          f"numpy {np.__version__} upstream {upstream}")
    print(f"# scipy {SCIPY}; oracle digits {DIGITS}")
    print("# inputs not in tests/fixtures/ after rounding to f64 and to f32; "
          "o64/o32: oracle of the inputs rounded to the type")
    print("function\tvariant\t" + "\t".join(f"a{i}" for i in range(1, 11))
          + "\to64\tscale64\to32\tscale32\tk\tupstream")
    for entry, (fn, cats) in FUNCS.items():
        name, _, option = entry.partition(":")
        for cat in cats:
            for _ in range(2):
                while True:
                    args = tuple(float(repr(rng.uniform(*r))) for r in cat)
                    existing = seen.get(name, set())
                    if args not in existing and tuple(f32(a) for a in args) not in existing:
                        break
                for _i in INTEGER_ARGS.get(name, ()):
                    args = (*args[:_i], float(round(args[_i])), *args[_i + 1:])
                o64, s64 = reference(fn, [mp.mpf(a) for a in args])
                o32, s32 = reference(fn, [mp.mpf(f32(a)) for a in args])
                pad = [repr(a) for a in args] + ["-"] * (10 - len(args))
                for field in o64:
                    vals = [mp.nstr(v[field], 17) for v in (o64, s64, o32, s32)]
                    variant = f"{option}/{field}" if option else field
                    print("\t".join([name, variant, *pad, *vals, kk[name], "-"]))
    extra_rows(rng_extra=np.random.default_rng(20261226), kk=kk)


# F6/F7 closing check: cw_state_transition at n t on both sides of each change of method
# (series below 1/2, direct form above) and exactly retrograde Delaunay variables.
NT_WINDOWS = ((1e-8, 1e-6), (1e-6, 1e-4), (1e-4, 1e-2), (1e-2, 0.3), (0.45, 0.4999),
              (0.5001, 0.55), (0.55, 0.9), (0.9, 1.0))


def extra_rows(rng_extra: "np.random.Generator", kk: "dict[str, str]") -> None:
    """Print rows with extra inputs drawn from a second generator; earlier rows stay as they are."""
    cw_fn = FUNCS["cw_state_transition"][0]
    dl_fn = FUNCS["delaunay_to_classical"][0]
    cases = []
    for lo, hi in NT_WINDOWS:
        for _ in range(2):
            n = float(repr(rng_extra.uniform(0.5, 2.0)))
            nt = float(np.exp(rng_extra.uniform(np.log(lo), np.log(hi))))
            cases.append(("cw_state_transition", cw_fn, (n, float(repr(nt / n)))))
    for _ in range(12):
        big_g = float(repr(rng_extra.uniform(0.5, 0.9)))
        cases.append(("delaunay_to_classical", dl_fn,
                      (float(repr(rng_extra.uniform(1.0, 1.5))), big_g, -big_g,
                       float(repr(rng_extra.uniform(0.1, 3.0))),
                       float(repr(rng_extra.uniform(0.2, 5.8))),
                       float(repr(rng_extra.uniform(0.2, 5.8))), 1.0)))
    for name, fn, args in cases:
        o64, s64 = reference(fn, [mp.mpf(a) for a in args])
        o32, s32 = reference(fn, [mp.mpf(f32(a)) for a in args])
        pad = [repr(a) for a in args] + ["-"] * (10 - len(args))
        for field in o64:
            vals = [str(mp.nstr(v[field], 17)) for v in (o64, s64, o32, s32)]
            print("\t".join([name, str(field), *pad, *vals, kk[name], "-"]))


if __name__ == "__main__":
    with mp.workdps(DIGITS):
        if "--check-available-x" in sys.argv:
            check_available_x()
        else:
            main()
