"""Given the reference rows of tests/data/relative.tsv, the Python functions agree with them."""

import math
import sys
from pathlib import Path

import pyrmathorbit as orbit
import pytest

ROOT = Path(__file__).resolve().parents[2]
EPS = sys.float_info.epsilon


def number(text: str) -> float:
    """Read a number of the table, including inf and nan."""
    return float(text)


def call(function: str, variant: str, a: list[float]) -> float:
    """Call the public function for one table row and pick the value the row names."""
    index = [int(ch) if ch.isdigit() else 0 for ch in variant]
    index += [0] * (4 - len(index))
    pair = (*a[2:5], *a[5:8])
    if function == "cw_state_transition":
        return orbit.cw_state_transition(a[0], a[1])[index[0] * 6 + index[1]]
    if function == "cw_propagate":
        return orbit.cw_propagate(pair, a[0], a[1])[index[0]]
    if function == "cw_two_impulse":
        burn = orbit.cw_two_impulse(pair, a[0], a[1])
        return burn[index[3] + (0 if variant.startswith("dv1") else 3)]
    if function == "repeat_ground_track_semi_major_axis":
        return orbit.repeat_ground_track_semi_major_axis(int(a[0]), int(a[1]), a[2], a[3])
    return getattr(orbit, function)(*a)


def rows() -> list[list[str]]:
    """Read the rows of the reference table in place."""
    lines = (ROOT / "tests/data/relative.tsv").read_text().splitlines()
    data = [line.split("\t") for line in lines if not line.startswith("#")]
    return data[1:]


def test_reference_rows() -> None:
    """Given each row, when the function runs, then the value is within k * eps * scale."""
    count = errors = 0
    for f in rows():
        a = [number(x) for x in f[2:10] if x != "-"]
        count += 1
        if f[10] == "-":
            got = call(f[0], f[1], a)
            assert abs(got - float(f[11])) <= float(f[13]) * EPS * float(f[12]), f
        else:
            errors += 1
            with pytest.raises(orbit.OrbitError) as raised:
                call(f[0], f[1], a)
            assert raised.value.kind == (2 if f[10] == "!" else 1), f
    assert count > 500
    assert errors > 10


def test_task_check_value() -> None:
    """Given the check state of the task text, then cw_propagate gives the known position."""
    r = orbit.cw_propagate((100.0, -250.0, 40.0, 0.2, -0.1, 0.05), 0.00113, 1700.0)[:3]
    for got, want in zip(r, (431.46014095872, -1136.9446519209, 27.838508181995), strict=True):
        assert math.isclose(got, want, rel_tol=1e-11)
    single = orbit.cw_propagate_f32((100.0, -250.0, 40.0, 0.2, -0.1, 0.05), 0.00113, 1700.0)
    assert math.isclose(single[0], 431.46, rel_tol=1e-4)
    assert len(orbit.cw_state_transition_f32(0.00113, 1700.0)) == 36


def test_invalid_input_names_the_argument() -> None:
    """Given a negative acceleration, then an invalid-input error names the argument."""
    with pytest.raises(orbit.InvalidInputError) as raised:
        orbit.constant_acceleration_time(1.0, -1.0)
    assert raised.value.name == "a"
    with pytest.raises(ValueError, match="days"):
        orbit.repeat_ground_track_semi_major_axis(15, 1.5, 7.292115e-5, 398600.4418)  # pyright: ignore[reportArgumentType]
