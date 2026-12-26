"""Replay every native Rust fixture through Python with identical bits and errors."""

import os
import re
from dataclasses import astuple, is_dataclass
from pathlib import Path
from struct import pack, unpack
from typing import NamedTuple

import pyrmathorbit as orbit
import pytest
from pyrmathorbit._errors import ERRORS, check
from pyrmathorbit._native import ErrorDetail

# In wasm FUNCTION_NAMES order: Python argument widths, then flat integer positions.
# Widths group vectors and records without consulting the ctypes implementation.
_SPEC = (
    "true_from_eccentric 1.1; eccentric_from_true 1.1; mean_from_eccentric 1.1;"
    "true_from_hyperbolic 1.1; hyperbolic_from_true 1.1; mean_from_hyperbolic 1.1;"
    "eccentric_from_mean 1.1; hyperbolic_from_mean 1.1; true_from_parabolic_mean 1;"
    "parabolic_mean_from_true 1; true_from_mean 1.1; stumpff_c2 1; stumpff_c3 1;"
    "classical_to_state 6.1; state_to_classical 6.1; equinoctial_to_state 6.1;"
    "state_to_equinoctial 6.1; classical_to_equinoctial 6; equinoctial_to_classical 6;"
    "propagate 6.1.1; j2_rates 1.1.1.1.1.1; hohmann 1.1.1; bielliptic 1.1.1.1;"
    "plane_change 1.1; combined_plane_change 1.1.1; universal_anomaly 1.1.1.1.1;"
    "sun_synchronous_inclination 1.1.1.1.1.1; lambert 3.3.1.1.1 8; classical_to_delaunay 6.1;"
    "delaunay_to_classical 6.1; flight_path_angle 1.1; radius_at_true 1.1.1;"
    "speed_at_true 1.1.1.1; true_at_radius 1.1.1; mean_longitude_from_true 1.1.1;"
    "eccentric_longitude_from_mean 1.1.1; true_longitude_from_mean 1.1.1;"
    "nodal_period 1.1.1.1.1.1; apsidal_period 1.1.1.1.1.1;"
    "sun_synchronous_semi_major_axis 1.1.1.1.1.1; time_of_flight 1.1.1.1.1;"
    "true_at_time 1.1.1.1.1; lambert_multi 3.3.1.1.1.1.1 8.9.10; lambert_min_energy 3.3.1.1 7;"
    "lambert_parabolic_time 3.3.1.1 7; departure_delta_v 1.1.1; phasing 1.1.1.1 2;"
    "rendezvous_phase_angle 1.1.1; propagate_j2_secular 6.1.1.1.1; add 3.3; sub 3.3;"
    "scale 1.3; dot 3.3; cross 3.3; norm 3; lambert_izzo 3.3.1.1.1 8;"
    "lambert_izzo_multi 3.3.1.1.1.1.1 8.9.10"
)
FUNCTIONS = {
    (f := entry.split())[0]: (
        tuple(map(int, f[1].split("."))),
        tuple(map(int, f[2].split("."))) if len(f) > 2 else (),
    )
    for entry in _SPEC.replace("\n", "").split(";")
    if entry.strip()
}
# Functions the other languages have and the Python package does not offer yet (numbers 62 to 84).
NOT_IN_PYTHON = (
    "cw_state_transition",
    "cw_propagate",
    "cw_two_impulse",
    "hill_drift_per_orbit",
    "hill_drift_rate",
    "edelbaum_delta_v",
    "edelbaum_start_yaw",
    "constant_acceleration_time",
    "oberth_excess_speed",
    "ground_track_shift",
    "repeat_ground_track_semi_major_axis",
    "cr3bp_mass_ratio",
    "cr3bp_acceleration",
    "jacobi_constant",
    "lagrange_points",
    "cr3bp_angular_rate",
    "cr3bp_to_si",
    "cr3bp_from_si",
    "cr3bp_time_to_si",
    "cr3bp_time_from_si",
    "state_transition_matrix",
    "propagate_covariance",
    "propagate_covariance_with_noise",
)
TEXT_NUMBERS = ("tle_checksum", "parse_tle", "sgp4_init", "sgp4_propagate", "sgp4_free")
NAMES = (*FUNCTIONS, *TEXT_NUMBERS, *NOT_IN_PYTHON)
_S, _C, _E = "r_x r_y r_z v_x v_y v_z", "p e i raan argp nu", "p f g h k l"
TUPLE_FIELDS = {
    name: fields.split()
    for names, fields in (
        ("classical_to_state equinoctial_to_state propagate", _S),
        ("state_to_classical equinoctial_to_classical propagate_j2_secular", _C),
        ("delaunay_to_classical", _C),
        ("classical_to_delaunay", "big_l big_g big_h l g h"),
        ("state_to_equinoctial classical_to_equinoctial", _E),
        ("lambert lambert_multi lambert_izzo lambert_izzo_multi", "v1_x v1_y v1_z v2_x v2_y v2_z"),
        ("lambert_min_energy", "semi_major_axis tof"),
    )
    for name in names.split()
}


class ReplayRow(NamedTuple):
    """One native call, keeping expected result transport bits untouched."""

    precision: str
    name: str
    case: str
    inputs: tuple[float, ...]
    outputs: str
    status: int
    field: str


def decode(text: str) -> tuple[float, ...]:
    """Decode f64 transport bits, including native f32 values widened to f64."""
    if text == "-":
        return ()
    parts = text.split(",")
    assert all(re.fullmatch("[0-9a-f]{16}", part) for part in parts), text
    return tuple(unpack(">d", bytes.fromhex(part))[0] for part in parts)


def decode_line(line: str) -> ReplayRow:
    """Decode an R line and reject unknown function numbers or malformed transport."""
    tag, precision, number, case, inputs, outputs, status, field = line.split("\t")
    assert tag == "R", tag
    assert precision in {"f64", "f32"}, precision
    assert number.isdecimal(), number
    assert int(number) < len(NAMES), number
    assert status.isdecimal(), status
    decode(outputs)
    return ReplayRow(
        precision, NAMES[int(number)], case, decode(inputs), outputs, int(status), field
    )


def read_replay() -> tuple[list[ReplayRow], int]:
    """Read the required reference, enforcing one final END and unique cases."""
    path = os.environ.get("RICEMATH_ORBIT_RESULTS")
    if not path:
        pytest.fail("RICEMATH_ORBIT_RESULTS must name the native Rust fixture results")
    lines = Path(path).read_text().splitlines()
    assert lines, "native Rust fixture results must not be empty"
    assert re.fullmatch(r"END \d+", lines[-1]), "one final END <count> is required"
    every = [decode_line(line) for line in lines[:-1]]
    assert len({row.case for row in every}) == len(every), "duplicate fixture case"
    rows = [row for row in every if row.name not in NOT_IN_PYTHON]
    return rows, int(lines[-1].split()[1]) - (len(every) - len(rows))


def arguments(row: ReplayRow) -> list:
    """Group record/vector fields and preserve integer options without float rounding."""
    widths, integers = FUNCTIONS[row.name]
    assert sum(widths) == len(row.inputs), row.case
    values = list(row.inputs)
    for position in integers:
        assert values[position].is_integer(), row.case
        values[position] = int(values[position])
    grouped, offset = [], 0
    for width in widths:
        grouped.append(values[offset] if width == 1 else tuple(values[offset : offset + width]))
        offset += width
    return grouped


def expected_status(row: ReplayRow) -> int:
    """Nested record fields belong to C argument 0 (status + 256)."""
    if row.status == 1 and FUNCTIONS[row.name][0][0] == 6:
        return row.status + 256
    return row.status


def compare_row(row: ReplayRow) -> str | None:
    """Call the public package once; return a diagnostic only when the row differs."""
    name = row.name + ("_f32" if row.precision == "f32" else "")
    status, field, bits = 0, "-", "-"
    try:
        result = getattr(orbit, name)(*arguments(row))
    except orbit.OrbitError as error:
        status = error.status
        field = error.name or "-"
    else:
        values = (
            astuple(result) if is_dataclass(result) and not isinstance(result, type) else result
        )
        if not isinstance(values, tuple):
            values = (values,)
        bits = ",".join(pack(">d", value).hex() for value in values) or "-"
    actual, expected = (
        (status, field, bits),
        (expected_status(row), row.field, row.outputs),
    )
    if actual != expected:
        return f"{row.case} {row.precision} {name}: expected {expected}; got {actual}"
    return None


def test_module_in_use() -> None:
    """Given RICEMATH_ORBIT_PYO3=1 (the gate's wheel step), then the pyo3 module answers."""
    if os.environ.get("RICEMATH_ORBIT_PYO3") == "1":
        assert orbit.BACKEND == "pyrmathorbit._native_pyo3"
        assert orbit.stumpff_c2.__module__ == "pyrmathorbit._native_pyo3"


def test_fixture_rows_replay() -> None:
    """Given native rows, when Python replays them, then status, detail and bits match."""
    rows, _ = read_replay()
    differences, first = 0, []
    for row in rows:
        difference = compare_row(row)
        if difference:
            differences += 1
            if len(first) < 10:
                first.append(difference)
    assert differences == 0, f"{differences} differing fixture rows:\n" + "\n".join(first)


def test_every_function_covered() -> None:
    """Given the file, when counted, then END and the complete function table agree."""
    rows, count = read_replay()
    assert len(rows) == count > 0
    for precision in ("f64", "f32"):
        assert {r.name for r in rows if r.precision == precision} == set(FUNCTIONS)


def test_fresh_independent_o() -> None:
    """Given fresh O rows, when both precisions run, then every component meets its bound."""
    path = Path(__file__).resolve().parents[2] / "tests/sverif/generated/fresh_points.tsv"
    lines = [line for line in path.read_text().splitlines() if not line.startswith("#")]
    columns = lines.pop(0).split("\t")
    count = skipped = 0
    for line in lines:
        row = dict(zip(columns, line.split("\t"), strict=True))
        if row["function"] not in FUNCTIONS:  # the Python package does not offer it yet
            skipped += 1
            continue
        values = [float(row[f"a{i}"]) for i in range(1, 11) if row[f"a{i}"] != "-"]
        if row["function"].startswith("lambert"):
            direction, revs, branch = [*row["variant"].split("/")[0].split(":"), "", ""][:3]
            values.append(int(direction == "retrograde"))
            if row["function"] == "lambert_multi":
                values += [int(revs), int(branch == "right")]
        for precision in ("64", "32"):
            replay = ReplayRow(
                "f" + precision, row["function"], "fresh", tuple(values), "-", 0, "-"
            )
            name = row["function"] + ("_f32" if precision == "32" else "")
            result = getattr(orbit, name)(*arguments(replay))
            component = row["variant"].split("/")[-1]
            if component != "-":
                result = (
                    result[TUPLE_FIELDS[row["function"]].index(component)]
                    if isinstance(result, tuple)
                    else getattr(result, component)
                )
            bound = (
                float(row["k"])
                * 2 ** (-23 if precision == "32" else -52)
                * float(row["scale" + precision])
            )
            assert abs(result - float(row["o" + precision])) <= bound, (name, component)
            count += 1
    assert count == 2 * (len(lines) - skipped) > 0


@pytest.mark.parametrize("kind", [1, 2, 3, 4, 5, 6, 99])
def test_error_translation_fallback_and_snapshot(kind: int) -> None:
    """Given synthetic C details, when translated, then categories and copied metadata persist."""
    detail = ErrorDetail()
    detail.field, detail.reason = b"e", b"synthetic transport failure"
    detail.set = 31
    detail.expected, detail.found, detail.index = 4, 3, 2
    detail.expected_value, detail.found_value = 1.5, 2.5
    with pytest.raises(ERRORS.get(kind, ERRORS[6])) as caught:
        check(512 + kind, detail)
    error = caught.value
    assert error.status == 512 + kind
    assert error.kind == kind
    assert error.position == 1
    assert error.name == "e"
    assert (error.expected, error.found, error.index) == (4, 3, 2)
    assert (error.expected_value, error.found_value) == (1.5, 2.5)
    detail.field, detail.reason, detail.set = b"changed", b"changed", 0
    check(0, detail)
    assert orbit.stumpff_c2(0) == 0.5
    assert error.name == "e"
    assert error.reason == "synthetic transport failure"
    with pytest.raises(ERRORS[1]) as unset:
        check(257, detail)
    assert unset.value.expected is unset.value.found_value is None
