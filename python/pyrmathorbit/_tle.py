"""Two-line element functions: text in, immutable records out, one fresh C output per call."""

import ctypes as c
from dataclasses import dataclass

from ._errors import check
from ._native import LIB, TYPES, ErrorDetail

GRAVITY = {"wgs72": 0, "wgs84": 1}
_TLE = TYPES["rm_orbit_tle"]
_SGP4 = TYPES["rm_orbit_sgp4"]
_NUMBERS = [
    "epoch_day",
    "ndot",
    "nddot",
    "bstar",
    "inclination",
    "raan",
    "eccentricity",
    "arg_perigee",
    "mean_anomaly",
    "mean_motion",
]


@dataclass(frozen=True)
class Tle:
    """Parsed two-line element set; angles in degrees, mean motion in revolutions per day."""

    satnum: int
    classification: str
    designator: str
    epoch_year: int
    epoch_day: float  # noqa: V107
    ndot: float  # noqa: V107
    nddot: float  # noqa: V107
    bstar: float  # noqa: V107
    ephemeris_type: int
    element_number: int
    inclination: float  # noqa: V107
    raan: float  # noqa: V107
    eccentricity: float  # noqa: V107
    arg_perigee: float  # noqa: V107
    mean_anomaly: float  # noqa: V107
    mean_motion: float  # noqa: V107
    rev_number: int


class Sgp4:
    """Opaque initialized SGP4 model; it is immutable and holds its own copy of the C state."""

    __slots__ = ("_words",)

    def __init__(self, words: tuple[int, ...]) -> None:
        """Keep the C words of an initialized model."""
        self._words = words

    def __eq__(self, other: object) -> bool:
        """Two models are equal when their C words are equal."""
        return isinstance(other, Sgp4) and self._words == other._words

    def __hash__(self) -> int:
        """Hash the C words."""
        return hash(self._words)


def _text(line: str, name: str) -> tuple[bytes, int]:
    if not isinstance(line, str):
        message = f"{name} must be a str"
        raise TypeError(message)
    data = line.encode("utf-8")
    return data, len(data)


def tle_checksum(line: str) -> int:
    """Return the modulo 10 checksum of the text before the last column of one TLE line."""
    data, size = _text(line, "line")
    out, detail = c.c_uint8(), ErrorDetail()
    check(LIB.rm_orbit_tle_checksum(data, size, c.byref(out), c.byref(detail)), detail)
    return out.value


def _record(tle: Tle) -> c.Structure:
    values = {f: getattr(tle, f) for f in (x[0] for x in _TLE._fields_)}
    values["classification"] = ord(tle.classification[:1] or " ")
    values["designator"] = (c.c_uint8 * 8)(*tle.designator.ljust(8).encode("ascii")[:8])
    return _TLE(**values)


def parse_tle(line1: str, line2: str) -> Tle:
    """Parse the two lines of a TLE. Raises InvalidInputError that names the bad field."""
    first, n1 = _text(line1, "line1")
    second, n2 = _text(line2, "line2")
    out, detail = _TLE(), ErrorDetail()
    check(
        LIB.rm_orbit_parse_tle(first, n1, second, n2, c.byref(out), c.byref(detail)),
        detail,
    )
    fields = {name: getattr(out, name) for name in _NUMBERS}
    return Tle(
        satnum=out.satnum,
        classification=chr(out.classification),
        designator=bytes(out.designator).decode("ascii").rstrip(),
        epoch_year=out.epoch_year,
        ephemeris_type=out.ephemeris_type,
        element_number=out.element_number,
        rev_number=out.rev_number,
        **fields,
    )


def sgp4_init(tle: Tle, gravity: str = "wgs72") -> Sgp4:
    """Start the SGP4 model of a Tle. gravity is "wgs72" (default) or "wgs84"."""
    if gravity not in GRAVITY:
        message = 'gravity must be "wgs72" or "wgs84"'
        raise ValueError(message)
    out, detail = _SGP4(), ErrorDetail()
    status = LIB.rm_orbit_sgp4_init(
        c.byref(_record(tle)), GRAVITY[gravity], c.byref(out), c.byref(detail)
    )
    check(status, detail)
    return Sgp4(tuple(out.words))


CUSTOM = {"parse_tle": parse_tle, "sgp4_init": sgp4_init, "tle_checksum": tle_checksum}
