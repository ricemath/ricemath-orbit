"""Given measured inputs from an offline caller class, verify the uncertainty path of the bindings.

Scenarios of `tests/features/orbit_python.feature`; this project proves them with plain pytest.
"""

import ctypes as c
import math
import warnings
from pathlib import Path

import pyrmathorbit as orbit
import pytest
from pyrmathorbit import _uncertain

ROOT = Path(__file__).resolve().parents[2]


class Lin:
    """A number with a linear form in independent variables (the caller's operators)."""

    covariances: dict[tuple[int, int], float] = {}

    def __init__(self, nominal: float, terms: dict["Lin", float]) -> None:
        self.nominal, self.terms = nominal, terms

    @classmethod
    def var(cls, nominal: float, sd: float) -> "Lin":
        """An input with its own deviation."""
        self = cls(nominal, {})
        self.terms = {self: sd}
        return self

    @property
    def std_dev(self) -> float:
        """Deviation from the terms; variables are independent unless covariances are set."""
        keys = list(self.terms)
        total = 0.0
        for a in keys:
            for b in keys:
                cov = self.cov(a, b)
                total += self.terms[a] * self.terms[b] * cov
        return math.sqrt(total)

    @classmethod
    def cov(cls, a: "Lin", b: "Lin") -> float:
        """Correlation of two variables."""
        if a is b:
            return 1.0
        return cls.covariances.get((id(a), id(b)), cls.covariances.get((id(b), id(a)), 0.0))

    def covariance(self, other: "Lin") -> float:
        """Covariance with another number of the same class."""
        keys = [(a, b) for a in self.terms for b in other.terms]
        return sum(self.terms[a] * other.terms[b] * self.cov(a, b) * a.sd0 * b.sd0 for a, b in keys)

    sd0 = 1.0

    def _combine(self, other: "Lin | float", sign: float) -> "Lin":
        terms = dict(self.terms)
        if isinstance(other, Lin):
            for k, v in other.terms.items():
                terms[k] = terms.get(k, 0.0) + sign * v
            return Lin(self.nominal + sign * other.nominal, terms)
        return Lin(self.nominal + sign * other, terms)

    def __add__(self, other: "Lin | float") -> "Lin":
        return self._combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Lin | float") -> "Lin":
        return self._combine(other, -1.0)

    def __mul__(self, k: float) -> "Lin":
        return Lin(self.nominal * k, {a: v * k for a, v in self.terms.items()})

    __rmul__ = __mul__

    def coefficient(self, variable: "Lin") -> float:
        """Derivative with respect to a variable."""
        return self.terms.get(variable, 0.0) / (variable.terms[variable] or 1.0)


class Fixed(Lin):
    """A number whose deviation is given, however odd."""

    def __init__(self, nominal: float, sd: float) -> None:
        super().__init__(nominal, {})
        self.terms, self.fixed = {self: 1.0}, sd

    @property
    def std_dev(self) -> float:  # type: ignore[override]
        """The given deviation."""
        return self.fixed


def table() -> list[tuple[str, int, list[float], float, float]]:
    rows = []
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        name, slot, inputs, value, derivative = line.split("\t")
        rows.append(
            (
                name,
                int(slot),
                [float(x) for x in inputs.split(",")],
                float(value),
                float(derivative),
            )
        )
    return rows


SINGLE = [r for r in table() if ":" not in r[0] and hasattr(orbit, r[0])]


@pytest.mark.parametrize(("name", "slot", "inputs", "value", "derivative"), SINGLE)
def test_measured_argument_matches_reference(name, slot, inputs, value, derivative):
    """Scenario Python measured arguments."""
    var = Lin.var(inputs[slot], abs(inputs[slot]) * 1e-4 or 1e-6)
    args = [var if i == slot else x for i, x in enumerate(inputs)]
    plain = getattr(orbit, name)(*inputs)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", orbit.NearLimitWarning)
        out = getattr(orbit, name)(*args)
    assert out.nominal == plain
    assert out.coefficient(var) == pytest.approx(derivative, rel=1e-6, abs=1e-9)


def test_zero_deviation_and_all_measured():
    """Scenario Python measured arguments: zero deviations and fully measured inputs."""
    r1, r2, mu = Lin.var(6778.0, 0.0), Lin.var(42164.0, 5.0), Lin.var(398600.4418, 0.0)
    out = orbit.hohmann(r1, r2, mu)
    plain = orbit.hohmann(6778.0, 42164.0, 398600.4418)
    assert out.dv1.nominal == plain.dv1
    assert out.unavailable == {}
    assert orbit.true_from_eccentric(Lin.var(0.5, 0.0), 0.3).std_dev == 0.0


def test_plain_path_unchanged():
    """Scenario Python plain compatibility."""
    assert type(orbit.hohmann(6778.0, 42164.0, 398600.4418)) is orbit.Hohmann
    with pytest.raises(orbit.InvalidInputError):
        orbit.true_from_eccentric(0.5, -1.0)
    with pytest.raises((TypeError, c.ArgumentError)):
        orbit.true_from_eccentric("x", 0.3)
    with pytest.raises(TypeError):
        orbit.true_from_eccentric(0.5)


def test_retained_correlations(monkeypatch):
    """Scenario Python retained correlations."""
    x = Lin.var(0.5, 1e-3)
    seen = []
    real = _uncertain.native_propagate

    def spy(name, single):
        export = real(name, single)

        def call(value, sd, corr, *rest):
            seen.append(None if corr is None else list(corr))
            return export(value, sd, corr, *rest)

        return call

    monkeypatch.setattr(_uncertain, "native_propagate", spy)
    first, second = orbit.true_from_eccentric(x, 0.3), orbit.true_from_eccentric(x, 0.3)
    assert (first - second).std_dev == 0.0
    assert seen == [None, None]
    y = Lin.var(0.3, 1e-3)
    y.covariance = lambda other: 5e-7  # type: ignore[method-assign]
    x.covariance = lambda other: 5e-7  # type: ignore[method-assign]
    orbit.true_from_eccentric(x, y)
    assert seen[-1] == pytest.approx([1.0, 0.5, 0.5, 1.0])
    orbit.mean_from_eccentric(x, x)
    assert seen[-1] == [1.0, 1.0, 1.0, 1.0]


def test_warnings_and_errors():
    """Scenario Python warnings and errors."""
    assert issubclass(orbit.NearLimitWarning, UserWarning)
    with pytest.warns(orbit.NearLimitWarning, match="e"):
        out = orbit.true_from_eccentric(0.5, Lin.var(0.999999, 1e-3))
    assert math.isfinite(out.nominal)
    with pytest.raises(orbit.InvalidInputError, match="std_dev"):
        orbit.true_from_eccentric(0.5, Fixed(0.3, -1.0))
    for bad in (math.inf, math.nan):
        with pytest.raises(orbit.InvalidInputError, match="std_dev"):
            orbit.true_from_eccentric(0.5, Fixed(0.3, bad))
    with pytest.raises(orbit.InvalidInputError):
        orbit.true_from_eccentric(0.5, Fixed(2.0, 1e-3))
    with pytest.raises(orbit.InvalidInputError, match="e"):
        orbit.true_from_eccentric(0.5, Fixed(math.nan, 1e-3))


def test_unavailable_fields(monkeypatch):
    """Scenario Python unavailable fields."""
    inputs = [1.3, 0.1, 0.5, 1.0, 0.001, 0.7]
    with pytest.raises(orbit.NoValueError):
        orbit.apsidal_period(*inputs[:4], Lin.var(0.001, 1e-3), 0.7)

    def lose(*, second):
        def native(name, single):
            def call(value, sd, corr, out_value, out_sd, out_note, out_grad, detail):
                for k in range(3):
                    out_value[k], out_note[k] = float(k + 1), 0
                    out_note[k] = 2 if k == 1 and second else 0
                return 0

            return call

        return native

    monkeypatch.setattr(_uncertain, "native_propagate", lose(second=True))
    out = orbit.hohmann(Lin.var(1.0, 0.1), 2.0, 1.0)
    assert out.dv2 is None
    assert out.dv1.nominal == 1.0
    assert set(out.unavailable) == {"dv2"}
    assert out.unavailable["dv2"]
    assert "dv2" in repr(out)


def test_batch_rejection():
    """Scenario Python batch rejection."""
    with pytest.raises(TypeError, match="plain numbers only"):
        orbit.add([Lin.var(1.0, 0.1), 2.0, 3.0], [1.0, 2.0, 3.0])
    with pytest.raises(TypeError, match="plain numbers only"):
        orbit.lambert([Lin.var(1.0, 0.1), 2.0, 3.0], [1.0, 2.0, 3.0], 1.0, 1.0, 0)


def test_package_does_not_import_the_caller_library():
    """Scenario Python public interface and pages."""
    source = "".join(p.read_text() for p in (ROOT / "python/pyrmathorbit").glob("*.py*"))
    assert "pyrmathuncertain" not in source
    stub = (ROOT / "python/pyrmathorbit/__init__.pyi").read_text()
    plain = "def true_from_eccentric(eccentric_anomaly: float, e: float) -> float: ..."
    assert stub.index(plain) < stub.index("eccentric_anomaly: Measured | float")
