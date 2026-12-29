# First steps with pyrmathorbit

This notebook shows what the library does. It finds where a body is on its orbit. It moves a position and a velocity forward in time. It plans a change from one orbit to another. You do not need to know Rust.

Run the cells one after the other. Each cell shows the text that it prints.

```python
%pip install -q pyrmathorbit==0.1.2
```

Next, load the package. Use one length unit and one time unit for all inputs. Angles are in radians. The package does no unit conversion.

```python
import math

import pyrmathorbit as orbit

orbit.__version__
```

## Task 1: convert a state to orbital elements

A state is a position `r` and a velocity `v`. Here `r = (1, 0, 0)` in length units L, `v = (0, 1.1, 0.1)` in L/t, and `mu = 1` in L^3/t^2. The call gives the classical elements: the semi-latus rectum `p` (L), the eccentricity `e`, and the angles `i`, `raan`, `argp` and `nu` (rad).

```python
state = (1.0, 0.0, 0.0, 0.0, 1.1, 0.1)
p, e, i, raan, argp, nu = orbit.state_to_classical(state, 1.0)
print(f"p = {p:.6f} L, e = {e:.6f}")
print(f"i = {i:.6f} rad, nu = {nu:.6f} rad")
equinoctial = orbit.classical_to_equinoctial((p, e, i, raan, argp, nu))
print("equinoctial p, f, g, h, k, l:", [round(x, 6) for x in equinoctial])
```

## Task 2: solve Kepler's equation

The mean anomaly `M` grows in step with time. The true anomaly `nu` tells where the body is. Give `M` in rad and the eccentricity `e`; the value of `e` picks an ellipse (below 1), a parabola (exactly 1) or a hyperbola (above 1).

```python
nu_ellipse = orbit.true_from_mean(1.0, 0.5)
nu_parabola = orbit.true_from_mean(1.0, 1.0)
nu_hyperbola = orbit.true_from_mean(1.0, 2.0)
print(f"ellipse: nu = {nu_ellipse:.6f} rad")
print(f"parabola: nu = {nu_parabola:.6f} rad")
print(f"hyperbola: nu = {nu_hyperbola:.6f} rad")
big_e = orbit.eccentric_from_mean(1.0, 0.5)
print(f"back to M: {orbit.mean_from_eccentric(big_e, 0.5):.6f} rad")
```

## Task 3: plan a transfer

A Hohmann transfer is a move between two circular orbits with two burns. Here the radii are 7000 km and 42164 km, and `mu` is 398600.4418 km^3/s^2. Speeds are in km/s and the flight time is in s. After that, a bi-elliptic transfer (radii 1, 4 and 2 L, `mu = 1`) and a plane change of 0.1 rad at speed 1 L/t.

```python
transfer = orbit.hohmann(7000.0, 42164.0, 398600.4418)
print(f"dv1 = {transfer.dv1:.4f} km/s")
print(f"dv2 = {transfer.dv2:.4f} km/s")
print(f"tof = {transfer.tof:.1f} s")
via = orbit.bielliptic(1.0, 4.0, 2.0, 1.0)
print(f"bi-elliptic burns: {via.dv1:.6f}, {via.dv2:.6f}, {via.dv3:.6f} L/t")
print(f"plane change: {orbit.plane_change(1.0, 0.1):.6f} L/t")
quarter = orbit.propagate((1.0, 0.0, 0.0, 0.0, 1.0, 0.0), math.pi / 2, 1.0)
print(f"quarter orbit: y = {quarter[1]:.6f}, vx = {quarter[3]:.6f}")
```

## A result with an uncertainty

Often an input is a measurement. Pass a number object that has `nominal` and `std_dev`, and the result has them too. The object here keeps independent parts of the error. The plain call gives the same value as before.

```python
class Number:
    """A value with a standard deviation, kept as a sum of independent parts."""

    def __init__(self, nominal, parts):
        self.nominal, self.parts = nominal, parts

    @property
    def std_dev(self):
        return math.sqrt(sum(part * part for part in self.parts.values()))

    def __add__(self, other):
        parts = dict(self.parts)
        if isinstance(other, Number):
            for key, part in other.parts.items():
                parts[key] = parts.get(key, 0.0) + part
            return Number(self.nominal + other.nominal, parts)
        return Number(self.nominal + other, parts)

    __radd__ = __add__

    def __sub__(self, other):
        return self + (other * -1.0 if isinstance(other, Number) else -other)

    def __mul__(self, factor):
        return Number(self.nominal * factor, {k: v * factor for k, v in self.parts.items()})

    __rmul__ = __mul__


r1 = Number(6778.0, {"r1": 1.0})
plain = orbit.hohmann(6778.0, 42164.0, 398600.4418)
measured = orbit.hohmann(r1, 42164.0, 398600.4418)
print(f"plain dv1 {plain.dv1:.6f}")
print(f"measured dv1 {measured.dv1.nominal:.6f} +- {measured.dv1.std_dev:.6f}")
print(f"true anomaly for M = 1, e = 0.1: {orbit.true_from_mean(1.0, 0.1):.6f} rad")
```

## An error and how to read it

A call with a bad input raises an exception. An ellipse needs an eccentricity below 1, so `1.5` fails. The error names the kind, the position of the input (the first input is 1), the name of the input and the reason.

```python
try:
    orbit.eccentric_from_mean(1.0, 1.5)
except orbit.InvalidInputError as error:
    print(error.kind_name, error.position, error.name)
    print(error.reason)
```

## A table made with a loop

This loop finds the true anomaly for `M = 1` rad at several eccentricities.

```python
print("   e   nu (rad)")
for ecc in (0.0, 0.1, 0.3, 0.5, 0.9):
    print(f"{ecc:4.1f}   {orbit.true_from_mean(1.0, ecc):.6f}")
```

## Exercise

How much speed change (km/s) do both burns of a Hohmann transfer from 6778 km to 42164 km need in all? Use `mu` = 398600.4418 km^3/s^2. Try it, then read the answer in the next cell.

```python
burns = orbit.hohmann(6778.0, 42164.0, 398600.4418)
total = abs(burns.dv1) + abs(burns.dv2)
print(f"total dv = {total:.4f} km/s")
```

If the package matplotlib is installed, the next cell draws a picture. It prints nothing.

```python
try:
    import matplotlib

    matplotlib.use("Agg")
    from matplotlib import pyplot

    anomalies = [orbit.true_from_mean(0.1 * k, 0.5) for k in range(63)]
    figure, axis = pyplot.subplots()
    axis.plot([0.1 * k for k in range(63)], anomalies)
    axis.set_xlabel("mean anomaly (rad)")
    axis.set_ylabel("true anomaly (rad)")
    pyplot.close(figure)
except ImportError:
    pass
```

## Where to go next

Read the [function pages](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/functions.md) for each call, and the [source](https://github.com/ricemath/ricemath-orbit) of the library. The guides on [orbital elements](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/convert-orbital-elements.md), [Kepler's equation](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/solve-kepler-and-barker-equations.md) and [transfers](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/compute-orbit-transfer-maneuvers.md) go further.
