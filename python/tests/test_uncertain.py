"""Given measured inputs from an offline caller class, verify the uncertainty path of the bindings.

Scenarios of `tests/features/orbit_python.feature`; this project proves them with plain pytest.
"""

import ctypes as c
import math
import warnings
from collections.abc import Callable
from pathlib import Path
from typing import Self

import pyrmathorbit as orbit
import pytest
from pyrmathorbit import _uncertain

ROOT = Path(__file__).resolve().parents[2]


class Lin:
    """A number with a linear form in independent unit variables (the caller's operators)."""

    def __init__(self, nominal: float, terms: dict["Lin", float]) -> None:
        """Hold the nominal value and the coefficient of each variable."""
        self.nominal, self.terms = nominal, terms

    @classmethod
    def var(cls, nominal: float, sd: float) -> Self:
        """Make an input with its own deviation."""
        self = cls(nominal, {})
        self.terms = {self: sd}
        return self

    @property
    def std_dev(self) -> float:
        """Give the deviation of the linear form."""
        return math.sqrt(sum(v * v for v in self.terms.values()))

    def combine(self, other: "Lin | float", sign: float) -> "Lin":
        """Add or subtract a number or another form."""
        terms = self.terms.copy()
        if isinstance(other, Lin):
            for key, value in other.terms.items():
                terms[key] = terms.get(key, 0.0) + sign * value
            return Lin(self.nominal + sign * other.nominal, terms)
        return Lin(self.nominal + sign * other, terms)

    def __add__(self, other: "Lin | float") -> "Lin":
        """Add."""
        return self.combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Lin | float") -> "Lin":
        """Subtract."""
        return self.combine(other, -1.0)

    def __mul__(self, k: float) -> "Lin":
        """Scale by a plain number."""
        return Lin(self.nominal * k, {a: v * k for a, v in self.terms.items()})

    __rmul__ = __mul__

    def coefficient(self, variable: "Lin") -> float:
        """Give the derivative with respect to one variable."""
        return self.terms.get(variable, 0.0) / (variable.terms[variable] or 1.0)


class Fixed(Lin):
    """A number whose deviation is given, however odd."""

    def __init__(self, nominal: float, sd: float) -> None:
        """Keep the given deviation."""
        super().__init__(nominal, {})
        self.fixed = sd

    @property
    def std_dev(self) -> float:
        """Give the deviation that was set."""
        return self.fixed


def table() -> list[tuple[str, int, list[float], float]]:
    """Read the single-output rows of the reference file."""
    rows = []
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        name, slot, inputs, _value, derivative = line.split("\t")
        if ":" not in name and hasattr(orbit, name):
            rows.append((name, int(slot), [float(x) for x in inputs.split(",")], float(derivative)))
    return rows


@pytest.mark.parametrize(("name", "slot", "inputs", "derivative"), table())
def test_measured_argument_matches_reference(
    name: str, slot: int, inputs: list[float], derivative: float
) -> None:
    """Scenario Python measured arguments."""
    var = Lin.var(inputs[slot], abs(inputs[slot]) * 1e-4 or 1e-6)
    args = [var if i == slot else x for i, x in enumerate(inputs)]
    plain = getattr(orbit, name)(*inputs)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", orbit.NearLimitWarning)
        out = getattr(orbit, name)(*args)
    assert out.nominal == plain
    assert out.coefficient(var) == pytest.approx(derivative, rel=1e-6, abs=1e-9)


def test_zero_deviation_and_all_measured() -> None:
    """Scenario Python measured arguments: zero deviations and fully measured inputs."""
    r1, r2, mu = Lin.var(6778.0, 0.0), Lin.var(42164.0, 5.0), Lin.var(398600.4418, 0.0)
    out = orbit.hohmann(r1, r2, mu)
    plain = orbit.hohmann(6778.0, 42164.0, 398600.4418)
    assert out.dv1.nominal == plain.dv1
    assert out.unavailable == {}
    assert orbit.true_from_eccentric(Lin.var(0.5, 0.0), 0.3).std_dev == 0.0  # pyright: ignore[reportAttributeAccessIssue]


def test_plain_path_unchanged() -> None:
    """Scenario Python plain compatibility."""
    assert type(orbit.hohmann(6778.0, 42164.0, 398600.4418)) is orbit.Hohmann
    with pytest.raises(orbit.InvalidInputError):
        orbit.true_from_eccentric(0.5, -1.0)
    with pytest.raises((TypeError, c.ArgumentError)):
        orbit.true_from_eccentric("x", 0.3)  # pyright: ignore[reportArgumentType]
    with pytest.raises(TypeError):
        orbit.true_from_eccentric(0.5)


def spy(seen: list) -> Callable:
    """Record the correlation that reaches C."""
    real = _uncertain.native_propagate

    def native(name: str, *, single: bool) -> Callable:
        export = real(name, single=single)

        def call(value: object, sd: object, corr: object, *rest: object) -> int:
            seen.append(None if corr is None else list(corr))
            return export(value, sd, corr, *rest)

        return call

    return native


def test_retained_correlations(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario Python retained correlations."""
    x = Lin.var(0.5, 1e-3)
    seen: list = []
    monkeypatch.setattr(_uncertain, "native_propagate", spy(seen))
    first, second = orbit.true_from_eccentric(x, 0.3), orbit.true_from_eccentric(x, 0.3)
    assert (first - second).std_dev == 0.0  # pyright: ignore[reportOperatorIssue, reportAttributeAccessIssue]
    assert seen == [None, None]
    y = Lin.var(0.3, 1e-3)
    x.covariance = lambda _other: 5e-7  # type: ignore[attr-defined]
    orbit.true_from_eccentric(x, y)
    assert seen[-1] == pytest.approx([1.0, 0.5, 0.5, 1.0])
    orbit.mean_from_eccentric(x, x)
    assert seen[-1] == [1.0, 1.0, 1.0, 1.0]


def test_warnings_and_errors() -> None:
    """Scenario Python warnings and errors."""
    assert issubclass(orbit.NearLimitWarning, UserWarning)
    with pytest.warns(orbit.NearLimitWarning, match="input e "):
        out = orbit.true_from_eccentric(0.5, Lin.var(0.999999, 1e-3))
    assert math.isfinite(out.nominal)  # pyright: ignore[reportAttributeAccessIssue]
    for bad in (-1.0, math.inf, math.nan):
        with pytest.raises(orbit.InvalidInputError, match="std_dev"):
            orbit.true_from_eccentric(0.5, Fixed(0.3, bad))
    with pytest.raises(orbit.InvalidInputError):
        orbit.true_from_eccentric(0.5, Fixed(2.0, 1e-3))
    with pytest.raises(orbit.InvalidInputError, match="e"):
        orbit.true_from_eccentric(0.5, Fixed(math.nan, 1e-3))


def test_unavailable_fields(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario Python unavailable fields."""
    with pytest.raises(orbit.NoValueError):
        orbit.apsidal_period(1.3, 0.1, 0.5, 1.0, Lin.var(0.001, 1e-3), 0.7)

    def native(_name: str, *, single: bool) -> Callable:
        assert single

        def call(*args: object) -> int:
            _value, _sd, _corr, out_value, _out_sd, out_note, _out_grad, _detail = args
            for k in range(3):
                out_value[k] = float(k + 1)
                out_note[k] = 2 if k == 1 else 0
            return 0

        return call

    monkeypatch.setattr(_uncertain, "native_propagate", native)
    out = orbit.hohmann(Lin.var(1.0, 0.1), 2.0, 1.0)
    assert out.dv2 is None
    assert out.dv1.nominal == 1.0
    assert set(out.unavailable) == {"dv2"}
    assert out.unavailable["dv2"]
    assert "dv2" in repr(out)
    flat = _uncertain.MeasuredTuple([1.0, None], {"b": "jump"})
    assert flat.unavailable == {"b": "jump"}
    assert "jump" in repr(flat)


def test_batch_rejection() -> None:
    """Scenario Python batch rejection."""
    with pytest.raises(TypeError, match="plain numbers only"):
        orbit.add([Lin.var(1.0, 0.1), 2.0, 3.0], [1.0, 2.0, 3.0])
    with pytest.raises(TypeError, match="plain numbers only"):
        orbit.lambert([Lin.var(1.0, 0.1), 2.0, 3.0], [1.0, 2.0, 3.0], 1.0, 1.0, 0)  # pyright: ignore[reportCallIssue]


def test_package_does_not_import_the_caller_library() -> None:
    """Scenario Python public interface and pages."""
    source = "".join(p.read_text() for p in (ROOT / "python/pyrmathorbit").glob("*.py*"))
    assert "pyrmathuncertain" not in source
    stub = (ROOT / "python/pyrmathorbit/__init__.pyi").read_text()
    plain = "def true_from_eccentric(eccentric_anomaly: float, e: float) -> float: ..."
    assert stub.index(plain) < stub.index("eccentric_anomaly: Measured | float")
