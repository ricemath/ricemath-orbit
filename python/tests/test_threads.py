"""Calls from 8 threads give the same bits as serial calls."""

from concurrent.futures import ThreadPoolExecutor
from dataclasses import fields, is_dataclass

import ricemath_orbit as orbit
from test_replay import ReplayRow, arguments, read_replay

# The C library has no state, each call makes its own output and detail struct,
# and ctypes releases the interpreter lock during the call, so calls may overlap.


def call(row: ReplayRow) -> tuple:
    """Call one row once; return the value, or the error class, status and name."""
    name = row.name + ("_f32" if row.precision == "f32" else "")
    try:
        result = getattr(orbit, name)(*arguments(row))
    except orbit.OrbitError as error:
        return ("error", type(error), error.status, error.name)
    return ("value", result)


def same(left: tuple, right: tuple) -> bool:
    """Compare results bit for bit (floats by their hex form)."""
    if left[0] != right[0] or left[0] == "error":
        return left == right
    return repr(_bits(left[1])) == repr(_bits(right[1]))


def _bits(value: object) -> object:
    if isinstance(value, float):
        return value.hex()
    if isinstance(value, tuple):
        return tuple(_bits(v) for v in value)
    if is_dataclass(value):
        return tuple(_bits(getattr(value, f.name)) for f in fields(value))
    return value


def test_threads_equal_serial() -> None:
    """Given 8 threads, when each function runs 4 times, then all equal the serial run."""
    rows, _ = read_replay()
    serial = [call(row) for row in rows]
    with ThreadPoolExecutor(max_workers=8) as pool:
        jobs = [(i, pool.submit(call, row)) for _ in range(4) for i, row in enumerate(rows)]
        results = [(i, job.result()) for i, job in jobs]
    assert len(results) == 4 * len(rows)
    bad = [rows[i].case for i, got in results if not same(got, serial[i])]
    assert not bad, f"{len(bad)} calls differ from the serial run: {bad[:5]}"
