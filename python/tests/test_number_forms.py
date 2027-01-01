"""Number forms keep the plain bits and reject silent loss of integer precision."""

import os
import subprocess
import sys
from fractions import Fraction

import pyrmathorbit as orbit
import pytest


def test_rounded_integer_rejects_loss() -> None:
    """Given 2^53+1, when a rounded form receives it, then it raises an error."""
    for call in (
        lambda: orbit.stumpff_c2(2**53 + 1),
        lambda: orbit.mean_from_eccentric(2**53 + 1, 0.5),
        lambda: orbit.constant_acceleration_time(2**53 + 1, 1.0),
    ):
        with pytest.raises(ValueError, match=r"integer|range|ratio|positive|zero|finite"):
            call()


def test_exact_result_and_zero_denominator() -> None:
    """Given exact inputs, when divided, then the result is exact or zero is refused."""
    assert orbit.constant_acceleration_time(2**53 + 1, 1) == Fraction(2**53 + 1)
    assert orbit.constant_acceleration_time(Fraction(1, 3), Fraction(2, 7)) == Fraction(7, 6)
    with pytest.raises(ValueError, match=r"integer|range|ratio|positive|zero|finite"):
        orbit.constant_acceleration_time(Fraction(1), Fraction(0))
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)


@pytest.mark.parametrize("value", [True, False])
def test_bool_is_refused(*, value: bool) -> None:
    """Given a bool real argument, when dispatched, then it is refused."""
    with pytest.raises(TypeError):
        orbit.stumpff_c2(value)


def test_fraction_mixed_with_float_and_single() -> None:
    """Given a float beside exact inputs, when called, then the plain result is used."""
    assert type(orbit.constant_acceleration_time(Fraction(3), 2.0)) is float
    assert orbit.constant_acceleration_time(Fraction(3), 2.0) == 1.5
    numpy = pytest.importorskip("numpy")
    result = orbit.stumpff_c2(numpy.float32(0))
    assert result == orbit.stumpff_c2_f32(0.0)
    with pytest.raises(ValueError, match=r"integer|range|ratio|positive|zero|finite"):
        orbit.constant_acceleration_time_f32(3.5e38, 1.0)
    with pytest.raises(orbit.NoValueError):
        orbit.constant_acceleration_time(numpy.float32(3e38), numpy.float32(0.5))


def test_signed_storage_and_explicit_names() -> None:
    """Given oversized exact integers, when bound, then ctypes cannot wrap them."""
    for value in (2**63, -(2**63) - 1, Fraction(1, 2**63)):
        with pytest.raises(ValueError, match=r"integer|range|ratio|positive|zero|finite"):
            orbit.constant_acceleration_time_ratio(value, 1)
    with pytest.raises(ValueError, match=r"integer|range|ratio|positive|zero|finite"):
        orbit.constant_acceleration_time_i64(2**64, 1)
    with pytest.raises(TypeError):
        orbit.constant_acceleration_time_i64(dv=True, a=1)
    assert orbit.constant_acceleration_time_i64(3, 2) == Fraction(3, 2)


def test_numpy_is_not_imported() -> None:
    """Given a fresh interpreter, when imported and called, then NumPy stays unloaded."""
    subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; import pyrmathorbit as o; "
                'assert "numpy" not in sys.modules; '
                "assert o.constant_acceleration_time(3, 2).numerator == 3; "
                'assert "numpy" not in sys.modules'
            ),
        ],
        env=os.environ.copy(),
        check=True,
        timeout=10,
    )
