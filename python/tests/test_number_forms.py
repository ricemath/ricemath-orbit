"""Number forms keep the plain bits and reject silent loss of integer precision."""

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
        with pytest.raises(ValueError):
            call()


def test_exact_result_and_zero_denominator() -> None:
    """Given exact inputs, when divided, then the result is exact or zero is refused."""
    assert orbit.constant_acceleration_time(2**53 + 1, 1) == Fraction(2**53 + 1)
    assert orbit.constant_acceleration_time(Fraction(1, 3), Fraction(2, 7)) == Fraction(7, 6)
    with pytest.raises(ValueError):
        orbit.constant_acceleration_time(Fraction(1), Fraction(0))
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)


@pytest.mark.parametrize("value", [True, False])
def test_bool_is_refused(value: bool) -> None:
    """Given a bool real argument, when dispatched, then it is refused."""
    with pytest.raises(TypeError):
        orbit.stumpff_c2(value)
