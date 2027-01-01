"""Buffer batches preserve scalar bits, including partial output on row failures."""

import ctypes as c
from array import array
from struct import pack

import pyrmathorbit as orbit
import pytest

CALLS = [
    ("eccentric_from_mean", 2),
    ("true_from_mean", 2),
    ("stumpff_c2", 1),
    ("cr3bp_angular_rate", 2),
]


@pytest.mark.parametrize(("name", "arity"), CALLS)
def test_batch_bits_and_buffers(name: str, arity: int) -> None:
    """Given double buffers, all table sizes have scalar bits and support strides."""
    for n in (0, 1, 63, 64, 65, 200):
        a = array("d", (0.25 + i / 256 for i in range(n)))
        b = array("d", [0.4] * n)
        out = array("d", [0.0] * n)
        args = [memoryview(a).toreadonly(), b][:arity]
        getattr(orbit, name + "_batch")(*args, out=out)
        expected = (
            [getattr(orbit, name)(*row) for row in zip(a, b, strict=True)]
            if arity == 2
            else [getattr(orbit, name)(x) for x in a]
        )
        assert out.tobytes() == b"".join(pack("d", x) for x in expected)
        # Noncontiguous buffers exercise both input copying and output scattering.
        dest = array("d", [42.0] * (n * 2))
        getattr(orbit, name + "_batch")(
            *[memoryview(v)[::2] for v in [a, b][:arity]], memoryview(dest)[::4]
        )
        assert list(dest)[1::2] == [42.0] * n
        assert list(dest)[::4] == expected[::2]


@pytest.mark.parametrize(("name", "arity"), CALLS)
def test_batch_errors_and_lengths(name: str, arity: int) -> None:
    """Given invalid rows or lengths, report details and preserve valid output."""
    batch = getattr(orbit, name + "_batch")
    for bad in (float("nan"), float("inf"), -1e300):
        args = [array("d", [0.25] * 3), array("d", [0.4] * 3)][:arity]
        args[-1][1] = bad
        out = array("d", [42.0] * 3)
        with pytest.raises(orbit.OrbitError) as error:
            batch(*args, out)
        assert error.value.index == 1
        assert out[1] != out[1]
        assert out[2] != 42.0
    for column in range(arity + 1):
        args = [array("d", [0.25] * 3) for _ in range(arity + 1)]
        args[column] = array("d", [42.0])
        before = args[-1].tobytes()
        with pytest.raises(orbit.OrbitError) as error:
            batch(*args)
        assert error.value.expected is not None
        assert args[-1].tobytes() == before
    with pytest.raises(TypeError):
        batch(
            *[array("d", [0.25]) for _ in range(arity)],
            memoryview(array("d", [0.0])).toreadonly(),
        )
    with pytest.raises(TypeError):
        batch(*[array("f", [0.25]) for _ in range(arity)], array("d", [0.0]))


def test_alias_and_ctypes_buffers() -> None:
    """Given an aliased ctypes double buffer, input is preserved before native writes."""
    values = (c.c_double * 3)(0.25, 0.5, 0.75)
    expected = [orbit.stumpff_c2(x) for x in values]
    orbit.stumpff_c2_batch(values, values)
    assert bytes(values) == b"".join(pack("d", x) for x in expected)
