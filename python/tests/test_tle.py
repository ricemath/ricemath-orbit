"""Given the reference TLE file, the Python functions agree at the tolerance of tests/tle.rs."""

from dataclasses import replace
from pathlib import Path

import pyrmathorbit as orbit
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests/data/tle.tsv"
ROWS = [r.split("\t") for r in DATA.read_text().splitlines() if not r.startswith("#")]
FIELDS = [
    "epoch_day",
    "ndot",
    "nddot",
    "bstar",
    "eccentricity",
    "inclination",
    "raan",
    "arg_perigee",
    "mean_anomaly",
    "mean_motion",
]


def test_checksum_matches_reference() -> None:
    """Given reference rows, when checksummed, then digits match."""
    rows = [r for r in ROWS if r[0] == "tle_checksum"]
    assert rows
    for r in rows:
        assert orbit.tle_checksum(r[2]) == int(r[3]), r


def test_parse_matches_reference_or_names_field() -> None:
    """Given reference rows, when parsed, then fields or error names match."""
    good = bad = 0
    for r in (r for r in ROWS if r[0] == "parse_tle"):
        if r[1] != "-":
            with pytest.raises(orbit.InvalidInputError) as info:
                orbit.parse_tle(r[2], r[3])
            assert info.value.name == r[1], r
            bad += 1
            continue
        want = [float(v) for v in r[4:]]
        t = orbit.parse_tle(r[2], r[3])
        assert t.satnum == want[0]
        assert t.epoch_year == want[1]
        for i, name in enumerate(FIELDS):
            assert abs(getattr(t, name) - want[2 + i]) <= 2.3e-16 * abs(want[2 + i]), (
                r,
                name,
            )
        assert t.rev_number == want[12]
        assert t.element_number == want[13]
        good += 1
    assert good
    assert bad


def test_invalid_input_gives_error() -> None:
    """Given bad input, when used, then the language error is raised."""
    with pytest.raises(orbit.InvalidInputError):
        orbit.parse_tle("1 short", "2 short")
    with pytest.raises(TypeError):
        orbit.tle_checksum(5)  # pyright: ignore[reportArgumentType]


def test_sgp4_init_accepts_parsed_and_rejects_bad_eccentricity() -> None:
    """Given a parsed TLE, when initialised, then Sgp4 or an error results."""
    near_earth = [r for r in ROWS if r[0] == "parse_tle" and r[1] == "-" and float(r[-3]) >= 11.0]
    t = orbit.parse_tle(near_earth[0][2], near_earth[0][3])
    assert isinstance(orbit.sgp4_init(t, "wgs84"), orbit.Sgp4)
    with pytest.raises(orbit.InvalidInputError):
        orbit.sgp4_init(replace(t, eccentricity=1.5))
    with pytest.raises(ValueError, match="gravity"):
        orbit.sgp4_init(t, "mars")
