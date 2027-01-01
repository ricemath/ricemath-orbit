# pyrmathorbit

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

`pyrmathorbit` is a Python package. You do not need to know Rust to use it.

[Try it in a notebook](https://colab.research.google.com/github/ricemath/ricemath-orbit/blob/main/notebooks/first_steps.ipynb)

## Install

```sh
pip install pyrmathorbit
```

You need Python 3.11 or later.
There are wheels (ready-to-install files) for these platforms:

- Linux: x86_64 and aarch64 (manylinux).
- macOS: x86_64 and arm64.
- Windows: x64.

A wheel has no runtime dependency.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS, Windows (listed above) | wheel (abi3, Python 3.11 or later) | on PyPI |
| Other systems with Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | wheel for 3.14t | built on release tags, not on PyPI yet |

Import the package like this:

```python
import pyrmathorbit as orbit
```

See also [Install](https://github.com/ricemath/ricemath-orbit/blob/main/docs/python-install.md),
[Wheels](https://github.com/ricemath/ricemath-orbit/blob/main/docs/python-wheels.md) and
[Python notes](https://github.com/ricemath/ricemath-orbit/blob/main/docs/python-notes.md).
The [Python API document](https://github.com/ricemath/ricemath-orbit/blob/main/docs/python.md) explains how the package loads the calculation library.

## Quick start

This program calculates a Hohmann transfer (a two-burn move between two circular orbits) from a radius of 7000 km to a radius of 42164 km.
It also propagates (moves forward in time) a circular orbit by a quarter period, with radius 1 and `mu` = 1.

```python
import math

import pyrmathorbit as orbit

transfer = orbit.hohmann(7000.0, 42164.0, 398600.4418)
print(f"dv1 = {transfer.dv1:.4f} km/s")
print(f"dv2 = {transfer.dv2:.4f} km/s")
print(f"tof = {transfer.tof:.1f} s")

state = (1.0, 0.0, 0.0, 0.0, 1.0, 0.0)
x, y, z, vx, vy, vz = orbit.propagate(state, math.pi / 2, 1.0)
print(f"y = {y:.6f}, vx = {vx:.6f}")
```

The example prints:

```text
dv1 = 2.3368 km/s
dv2 = 1.4339 km/s
tof = 19178.2 s
y = 1.000000, vx = -1.000000
```

A failed call raises an exception.
This program gives an eccentricity that is too large for an ellipse, and reads the error:

```python
import pyrmathorbit as orbit

try:
    orbit.eccentric_from_mean(1.0, 1.5)
except orbit.InvalidInputError as error:
    print(error.kind_name, error.position, error.name)
    print(error.reason)
```

```text
invalid_input 1 e
must be finite, at least 0 and less than 1
```

## Functions

Use one length unit `L` and one time unit `t` for all inputs. For example, use kilometres and seconds.
Angles are in radians (rad). The package does no unit conversion.
Each function name below has a section with its call, inputs, result, errors, example and method.
The Rust float methods are not part of this package.

Not in this language: abs, acos, asin, asinh, atan, atan2, atanh, cbrt, copysign, cos, cosh, exp, exp_m1, hypot, is_finite, is_nan, ln, ln_1p, max, min, round, sin, sinh, sqrt, tan, tanh, to_f64

Words to know:

- **`mu`:** the gravity strength of the central body, in `L^3/t^2`.
- **Eccentricity (`e`):** the shape number of a path. It is 0 for a circle, below 1 for an ellipse, 1 for a parabola and above 1 for a hyperbola.
- **Anomaly:** an angle that tells where a body is on its path. The true anomaly (`nu`) is the real direction from the central body.
- **State:** a position and a velocity, given as 6 numbers `(x, y, z, vx, vy, vz)`.
- **Semi-latus rectum (`p`):** a length that sets the size of a path.
- **Delta-v:** the change of speed that a burn gives.
- **J2:** a number for the bulge of a planet at its equator. It makes the orbit turn slowly.

| Function | Group |
|---|---|
| [`true_from_eccentric`](#true_from_eccentric) | Convert positions on a path |
| [`eccentric_from_true`](#eccentric_from_true) | Convert positions on a path |
| [`mean_from_eccentric`](#mean_from_eccentric) | Convert positions on a path |
| [`true_from_hyperbolic`](#true_from_hyperbolic) | Convert positions on a path |
| [`hyperbolic_from_true`](#hyperbolic_from_true) | Convert positions on a path |
| [`mean_from_hyperbolic`](#mean_from_hyperbolic) | Convert positions on a path |
| [`eccentric_from_mean`](#eccentric_from_mean) | Find a position from time |
| [`hyperbolic_from_mean`](#hyperbolic_from_mean) | Find a position from time |
| [`true_from_parabolic_mean`](#true_from_parabolic_mean) | Find a position from time |
| [`parabolic_mean_from_true`](#parabolic_mean_from_true) | Find a position from time |
| [`true_from_mean`](#true_from_mean) | Find a position from time |
| [`time_of_flight`](#time_of_flight) | Find a position from time |
| [`true_at_time`](#true_at_time) | Find a position from time |
| [`universal_anomaly`](#universal_anomaly) | Move a state through time |
| [`propagate`](#propagate) | Move a state through time |
| [`propagate_j2_secular`](#propagate_j2_secular) | Move a state through time |
| [`classical_to_state`](#classical_to_state) | Describe the same path in other coordinates |
| [`state_to_classical`](#state_to_classical) | Describe the same path in other coordinates |
| [`equinoctial_to_state`](#equinoctial_to_state) | Describe the same path in other coordinates |
| [`state_to_equinoctial`](#state_to_equinoctial) | Describe the same path in other coordinates |
| [`classical_to_equinoctial`](#classical_to_equinoctial) | Describe the same path in other coordinates |
| [`equinoctial_to_classical`](#equinoctial_to_classical) | Describe the same path in other coordinates |
| [`classical_to_delaunay`](#classical_to_delaunay) | Describe the same path in other coordinates |
| [`delaunay_to_classical`](#delaunay_to_classical) | Describe the same path in other coordinates |
| [`flight_path_angle`](#flight_path_angle) | Find local distance, speed, and direction |
| [`radius_at_true`](#radius_at_true) | Find local distance, speed, and direction |
| [`speed_at_true`](#speed_at_true) | Find local distance, speed, and direction |
| [`true_at_radius`](#true_at_radius) | Find local distance, speed, and direction |
| [`mean_longitude_from_true`](#mean_longitude_from_true) | Convert equinoctial longitudes |
| [`eccentric_longitude_from_mean`](#eccentric_longitude_from_mean) | Convert equinoctial longitudes |
| [`true_longitude_from_mean`](#true_longitude_from_mean) | Convert equinoctial longitudes |
| [`lambert`](#lambert) | Plan travel between two positions |
| [`lambert_multi`](#lambert_multi) | Plan travel between two positions |
| [`lambert_min_energy`](#lambert_min_energy) | Plan travel between two positions |
| [`lambert_parabolic_time`](#lambert_parabolic_time) | Plan travel between two positions |
| [`lambert_izzo`](#lambert_izzo) | Plan travel between two positions |
| [`lambert_izzo_multi`](#lambert_izzo_multi) | Plan travel between two positions |
| [`cw_state_transition`](#cw_state_transition) | Plan burns |
| [`cw_propagate`](#cw_propagate) | Plan burns |
| [`cw_two_impulse`](#cw_two_impulse) | Plan burns |
| [`hill_drift_per_orbit`](#hill_drift_per_orbit) | Plan burns |
| [`hill_drift_rate`](#hill_drift_rate) | Plan burns |
| [`edelbaum_delta_v`](#edelbaum_delta_v) | Plan burns |
| [`edelbaum_start_yaw`](#edelbaum_start_yaw) | Plan burns |
| [`constant_acceleration_time`](#constant_acceleration_time) | Plan burns |
| [`oberth_excess_speed`](#oberth_excess_speed) | Plan burns |
| [`ground_track_shift`](#ground_track_shift) | Plan burns |
| [`repeat_ground_track_semi_major_axis`](#repeat_ground_track_semi_major_axis) | Plan burns |
| [`hohmann`](#hohmann) | Plan burns |
| [`bielliptic`](#bielliptic) | Plan burns |
| [`plane_change`](#plane_change) | Plan burns |
| [`combined_plane_change`](#combined_plane_change) | Plan burns |
| [`departure_delta_v`](#departure_delta_v) | Plan burns |
| [`phasing`](#phasing) | Plan burns |
| [`rendezvous_phase_angle`](#rendezvous_phase_angle) | Plan burns |
| [`sgp4_init`](#sgp4_init) | Read two-line element sets |
| [`tle_checksum`](#tle_checksum) | Read two-line element sets |
| [`parse_tle`](#parse_tle) | Read two-line element sets |
| [`j2_rates`](#j2_rates) | Estimate the effect of a central body bulge |
| [`sun_synchronous_inclination`](#sun_synchronous_inclination) | Estimate the effect of a central body bulge |
| [`nodal_period`](#nodal_period) | Estimate the effect of a central body bulge |
| [`apsidal_period`](#apsidal_period) | Estimate the effect of a central body bulge |
| [`sun_synchronous_semi_major_axis`](#sun_synchronous_semi_major_axis) | Estimate the effect of a central body bulge |
| [`stumpff_c2`](#stumpff_c2) | Universal-motion helper functions |
| [`stumpff_c3`](#stumpff_c3) | Universal-motion helper functions |
| [`add`](#add) | Vector helpers |
| [`sub`](#sub) | Vector helpers |
| [`scale`](#scale) | Vector helpers |
| [`dot`](#dot) | Vector helpers |
| [`cross`](#cross) | Vector helpers |
| [`norm`](#norm) | Vector helpers |
| [`cr3bp_mass_ratio`](#cr3bp_mass_ratio) | Work with the three-body problem |
| [`cr3bp_acceleration`](#cr3bp_acceleration) | Work with the three-body problem |
| [`jacobi_constant`](#jacobi_constant) | Work with the three-body problem |
| [`lagrange_points`](#lagrange_points) | Work with the three-body problem |
| [`cr3bp_angular_rate`](#cr3bp_angular_rate) | Work with the three-body problem |
| [`cr3bp_to_si`](#cr3bp_to_si) | Work with the three-body problem |
| [`cr3bp_from_si`](#cr3bp_from_si) | Work with the three-body problem |
| [`cr3bp_time_to_si`](#cr3bp_time_to_si) | Work with the three-body problem |
| [`cr3bp_time_from_si`](#cr3bp_time_from_si) | Work with the three-body problem |
| [`state_transition_matrix`](#state_transition_matrix) | Propagate an uncertainty |
| [`propagate_covariance`](#propagate_covariance) | Propagate an uncertainty |
| [`propagate_covariance_with_noise`](#propagate_covariance_with_noise) | Propagate an uncertainty |

### `true_from_eccentric`

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

- **Call:** `def true_from_eccentric(eccentric_anomaly: float, e: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | float | rad | Eccentric anomaly. | Any finite value. |
| `e` | float | none | Eccentricity. | Finite in `[0, 1)`. |

- **Result:** True anomaly in rad, with full turns retained.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.true_from_eccentric(1.0, 0.1)
print(round(result, 6))
```

```text
1.086653
```

- **Method:** Uses a half-angle correction that stays accurate near a parabola.
- **Other form:** `true_from_eccentric_f32` is the same function; it rounds each input to `f32` first.

### `eccentric_from_true`

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

- **Call:** `def eccentric_from_true(true_anomaly: float, e: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | float | rad | True anomaly. | Any finite value. |
| `e` | float | none | Eccentricity. | Finite in `[0, 1)`. |

- **Result:** Eccentric anomaly in rad, with full turns retained.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.eccentric_from_true(1.0, 0.1)
print(round(result, 6))
```

```text
0.917912
```

- **Method:** Uses the inverse half-angle correction.
- **Other form:** `eccentric_from_true_f32` is the same function; it rounds each input to `f32` first.

### `mean_from_eccentric`

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

- **Call:** `def mean_from_eccentric(eccentric_anomaly: float, e: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | float | rad | Eccentric anomaly. | Any finite value. |
| `e` | float | none | Eccentricity. | Finite in `[0, 1)`. |

- **Result:** Elliptic mean anomaly in rad, with full turns retained.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.mean_from_eccentric(1.0, 0.1)
print(round(result, 6))
```

```text
0.915853
```

- **Method:** Evaluates Kepler's equation with a series near zero.
- **Other form:** `mean_from_eccentric_f32` is the same function; it rounds each input to `f32` first.

### `true_from_hyperbolic`

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

- **Call:** `def true_from_hyperbolic(hyperbolic_anomaly: float, e: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | float | none | Hyperbolic anomaly. | Any finite value. |
| `e` | float | none | Eccentricity. | Finite and greater than one. |

- **Result:** True anomaly in rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.true_from_hyperbolic(1.0, 1.5)
print(round(result, 6))
```

```text
1.603573
```

- **Method:** Uses hyperbolic half-angle functions.
- **Other form:** `true_from_hyperbolic_f32` is the same function; it rounds each input to `f32` first.

### `hyperbolic_from_true`

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

- **Call:** `def hyperbolic_from_true(true_anomaly: float, e: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | float | rad | True anomaly; it must lie strictly between the hyperbola's asymptotes. | Any finite value. |
| `e` | float | none | Eccentricity. | Finite and greater than one. |

- **Result:** Dimensionless hyperbolic anomaly.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.hyperbolic_from_true(1.0, 1.5)
print(round(result, 6))
```

```text
0.498713
```

- **Method:** Uses the inverse hyperbolic half-angle relation.
- **Other form:** `hyperbolic_from_true_f32` is the same function; it rounds each input to `f32` first.

### `mean_from_hyperbolic`

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

- **Call:** `def mean_from_hyperbolic(hyperbolic_anomaly: float, e: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | float | none | Hyperbolic anomaly. | Any finite value. |
| `e` | float | none | Eccentricity. | Finite and greater than one. |

- **Result:** Dimensionless hyperbolic mean anomaly.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.mean_from_hyperbolic(1.0, 1.5)
print(round(result, 6))
```

```text
0.762802
```

- **Method:** Evaluates the hyperbolic Kepler relation with a series near zero.
- **Other form:** `mean_from_hyperbolic_f32` is the same function; it rounds each input to `f32` first.

### `eccentric_from_mean`

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

- **Call:** `def eccentric_from_mean(mean_anomaly: float, e: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | float | rad | Elliptic mean anomaly. | Any finite value. |
| `e` | float | none | Eccentricity. | Finite in `[0, 1)`. |

- **Result:** Eccentric anomaly in rad, with full turns retained.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite, or the equation search cannot finish within its limits. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.eccentric_from_mean(1.0, 0.1)
print(round(result, 6))
```

```text
1.088598
```

- **Method:** Solves Kepler's equation with bounded Newton steps.
- **Other form:** `eccentric_from_mean_f32` is the same function; it rounds each input to `f32` first.

### `hyperbolic_from_mean`

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

- **Call:** `def hyperbolic_from_mean(mean_anomaly: float, e: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | float | none | Hyperbolic mean anomaly. | Any finite value. |
| `e` | float | none | Eccentricity. | Finite and greater than one. |

- **Result:** Dimensionless hyperbolic anomaly.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite, or the equation search cannot finish within its limits. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.hyperbolic_from_mean(1.0, 1.5)
print(round(result, 6))
```

```text
1.161635
```

- **Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.
- **Other form:** `hyperbolic_from_mean_f32` is the same function; it rounds each input to `f32` first.

### `true_from_parabolic_mean`

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

- **Call:** `def true_from_parabolic_mean(mean_anomaly: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | float | none | Parabolic mean anomaly from Barker's equation. | Any finite value. |

- **Result:** True anomaly in rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.true_from_parabolic_mean(1.0)
print(round(result, 6))
```

```text
1.37092
```

- **Method:** Solves Barker's cubic relation with inverse hyperbolic functions.
- **Other form:** `true_from_parabolic_mean_f32` is the same function; it rounds each input to `f32` first.

### `parabolic_mean_from_true`

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

- **Call:** `def parabolic_mean_from_true(true_anomaly: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | float | rad | True anomaly, with magnitude less than mathematical pi. | Any finite value. |

- **Result:** Dimensionless parabolic mean anomaly.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.parabolic_mean_from_true(1.0)
print(round(result, 6))
```

```text
0.60065
```

- **Method:** Evaluates Barker's equation from the tangent of half the angle.
- **Other form:** `parabolic_mean_from_true_f32` is the same function; it rounds each input to `f32` first.

### `true_from_mean`

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

- **Call:** `def true_from_mean(mean_anomaly: float, e: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | float | rad (ellipse); none (hyperbola, parabola) | Mean anomaly. For a hyperbola use the hyperbolic mean anomaly; for a parabola use Barker's mean anomaly. | Finite. |
| `e` | float | none | Eccentricity. | Finite and at least zero. |

- **Result:** True anomaly in rad; full turns are retained for an ellipse.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite, or the equation search cannot finish within its limits. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.true_from_mean(1.0, 0.1)
print(round(result, 6))
```

```text
1.179469
```

- **Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.
- **Other form:** `true_from_mean_f32` is the same function; it rounds each input to `f32` first.

### `time_of_flight`

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

- **Call:** `def time_of_flight(p: float, e: float, nu1: float, nu2: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | float | L | Semi-latus rectum. | Finite and greater than zero. |
| `e` | float | none | Eccentricity. | Finite and at least zero. |
| `nu1` | float | rad | Starting true anomaly. | Any finite value. |
| `nu2` | float | rad | Ending true anomaly. | Any finite value. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.time_of_flight(7000.0, 0.1, 0.0, 1.0, 398600.4418)
print(round(result, 6))
```

```text
789.618534
```

- **Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.
- **Other form:** `time_of_flight_f32` is the same function; it rounds each input to `f32` first.

### `true_at_time`

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

- **Call:** `def true_at_time(p: float, e: float, nu0: float, dt: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | float | L | Semi-latus rectum. | Finite and greater than zero. |
| `e` | float | none | Eccentricity. | Finite and at least zero. |
| `nu0` | float | rad | Starting true anomaly. | Any finite value. |
| `dt` | float | t | Time step. | Finite, with either sign or zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** True anomaly in `(-pi, pi]` rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the starting point is beyond an asymptote, or a calculation or equation search fails. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.true_at_time(7000.0, 0.1, 0.0, 1000.0, 398600.4418)
print(round(result, 6))
```

```text
1.246761
```

- **Method:** Advances mean anomaly with time and solves for true anomaly.
- **Other form:** `true_at_time_f32` is the same function; it rounds each input to `f32` first.

### `universal_anomaly`

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

- **Call:** `def universal_anomaly(r0: float, rv0: float, alpha: float, dt: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r0` | float | L | Starting radius. | Finite and greater than zero. |
| `rv0` | float | L^2/t | Starting position dot velocity. | Any finite value. |
| `alpha` | float | 1/L | Reciprocal semi-major axis, calculated as `2/r0 - speed^2/mu`. | Any finite value. |
| `dt` | float | t | Time step. | Finite, with either sign or zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** Universal anomaly `chi` in `sqrt(L)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite, or the equation search cannot finish within its limits. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.universal_anomaly(7000.0, 0.0, 1 / 7000.0, 1000.0, 398600.4418)
print(round(result, 6))
```

```text
90.192588
```

- **Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.
- **Other form:** `universal_anomaly_f32` is the same function; it rounds each input to `f32` first.

### `propagate`

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

- **Call:** `def propagate(state: Sequence[float], dt: float, mu: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | sequence of 6 floats `(x, y, z, vx, vy, vz)` | position in L, velocity in L/t | Position and velocity in one inertial frame. | All finite; position not zero. |
| `dt` | float | t | Time step. | Finite, with either sign or zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A tuple of 6 floats `(x, y, z, vx, vy, vz)`: position in `L`, velocity in `L/t`, in the input frame.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.propagate((7000.0, 0.0, 0.0, 0.0, 7.5, 1.0), 600.0, 398600.4418)
print([round(x, 6) for x in result])
```

```text
[5586.831197, 4193.030829, 559.070777, -4.542929, 5.987537, 0.798338]
```

- **Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.
- **Other form:** `propagate_f32` is the same function; it rounds each input to `f32` first.

### `propagate_j2_secular`

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

- **Call:** `def propagate_j2_secular(elements: Sequence[float], dt: float, mu: float, j2: float, r_eq: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | sequence of 6 floats `(p, e, i, raan, argp, nu)` | p in L; e none; i, raan, argp, nu in rad | Classical orbit elements of an ellipse. | `p` > 0; `0 <= e < 1`; `i` in `[0, pi]`; angles finite. |
| `dt` | float | t | Time step. | Finite, with either sign or zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `j2` | float | none | Bulge coefficient. | Any finite value. |
| `r_eq` | float | L | Central body equatorial radius. | Finite and greater than zero. |

- **Result:** A tuple of 6 floats `(p, e, i, raan, argp, nu)` of mean elements. `p`, `e` and `i` do not change. `raan` and `argp` are in `[0, 2 pi)` rad and `nu` is in `(-pi, pi]` rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite, or the equation search cannot finish within its limits. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.propagate_j2_secular(
    (7000.0, 0.01, 0.9, 0.5, 1.0, 0.3), 3600.0, 398600.4418, 1.08263e-3, 6378.137
)
print([round(x, 6) for x in result])
```

```text
[7000.0, 0.01, 0.9, 0.496748, 1.002438, -2.125461]
```

- **Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.
- **Other form:** `propagate_j2_secular_f32` is the same function; it rounds each input to `f32` first.

### `classical_to_state`

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

- **Call:** `def classical_to_state(elements: Sequence[float], mu: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | sequence of 6 floats `(p, e, i, raan, argp, nu)` | p in L; e none; i, raan, argp, nu in rad | Classical orbit elements. | `p` > 0; `e` >= 0; `i` in `[0, pi]`; angles finite. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A tuple of 6 floats `(x, y, z, vx, vy, vz)`: position in `L`, velocity in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the angle has no point on the conic, or a calculated value is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.classical_to_state((7000.0, 0.01, 0.9, 0.5, 1.0, 0.3), 398600.4418)
print([round(x, 6) for x in result])
```

```text
[-363.350854, 4533.8487, 5233.47014, -7.050395, -2.39298, 1.61313]
```

- **Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.
- **Other form:** `classical_to_state_f32` is the same function; it rounds each input to `f32` first.

### `state_to_classical`

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

- **Call:** `def state_to_classical(state: Sequence[float], mu: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | sequence of 6 floats `(x, y, z, vx, vy, vz)` | position in L, velocity in L/t | Position and velocity in one inertial frame. | All finite; position not zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A tuple of 6 floats `(p, e, i, raan, argp, nu)`: `p` in `L`, `e` none, angles in rad. `i` is in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: motion is purely radial and has no orbit plane, or a calculated value is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.state_to_classical((7000.0, 0.0, 0.0, 0.0, 6.0, 3.0), 398600.4418)
print([round(x, 6) for x in result])
```

```text
[5531.855384, 0.209735, 0.463648, 0.0, 3.141593, 3.141593]
```

- **Method:** Uses angular momentum and the eccentricity vector.
- **Other form:** `state_to_classical_f32` is the same function; it rounds each input to `f32` first.

### `equinoctial_to_state`

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

- **Call:** `def equinoctial_to_state(elements: Sequence[float], mu: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | sequence of 6 floats `(p, f, g, h, k, l)` | p in L; f, g, h, k none; l in rad | Modified equinoctial elements. | `p` > 0; `f`, `g`, `h`, `k`, `l` finite. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A tuple of 6 floats `(x, y, z, vx, vy, vz)`: position in `L`, velocity in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the longitude gives a nonpositive radius denominator, or a calculated value is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.equinoctial_to_state((7000.0, 0.01, 0.02, 0.1, 0.2, 0.5), 398600.4418)
print([round(x, 6) for x in result])
```

```text
[5698.236381, 3462.491032, -1670.311943, -3.226401, 6.4266, 2.711453]
```

- **Method:** Builds the equinoctial frame and evaluates the position and velocity in it.
- **Other form:** `equinoctial_to_state_f32` is the same function; it rounds each input to `f32` first.

### `state_to_equinoctial`

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

- **Call:** `def state_to_equinoctial(state: Sequence[float], mu: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | sequence of 6 floats `(x, y, z, vx, vy, vz)` | position in L, velocity in L/t | Position and velocity in one inertial frame. | All finite; position not zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A tuple of 6 floats `(p, f, g, h, k, l)`: `p` in `L`, `f`, `g`, `h`, `k` none, `l` in `[0, 2 pi)` rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: motion is radial, inclination is pi, or a calculated value is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.state_to_equinoctial((7000.0, 0.0, 0.0, 0.0, 6.0, 3.0), 398600.4418)
print([round(x, 6) for x in result])
```

```text
[5531.855384, -0.209735, 0.0, 0.236068, 0.0, 0.0]
```

- **Method:** Builds an equinoctial frame from angular momentum and projects the state into it.
- **Other form:** `state_to_equinoctial_f32` is the same function; it rounds each input to `f32` first.

### `classical_to_equinoctial`

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

- **Call:** `def classical_to_equinoctial(elements: Sequence[float]) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | sequence of 6 floats `(p, e, i, raan, argp, nu)` | p in L; e none; i, raan, argp, nu in rad | Classical orbit elements. | `p` > 0; `e` >= 0; `i` in `[0, pi]`; angles finite. |

- **Result:** A tuple of 6 floats `(p, f, g, h, k, l)`: `p` in `L`, `f`, `g`, `h`, `k` none, `l` in rad (full turns stay).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.classical_to_equinoctial((7000.0, 0.01, 0.9, 0.5, 1.0, 0.3))
print([round(x, 6) for x in result])
```

```text
[7000.0, 0.000707, 0.009975, 0.423921, 0.231589, 1.8]
```

- **Method:** Combines node and periapsis angles and uses the tangent of half the inclination.
- **Other form:** `classical_to_equinoctial_f32` is the same function; it rounds each input to `f32` first.

### `equinoctial_to_classical`

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

- **Call:** `def equinoctial_to_classical(elements: Sequence[float]) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | sequence of 6 floats `(p, f, g, h, k, l)` | p in L; f, g, h, k none; l in rad | Modified equinoctial elements. | `p` > 0; `f`, `g`, `h`, `k`, `l` finite. |

- **Result:** A tuple of 6 floats `(p, e, i, raan, argp, nu)`: `p` in `L`, `e` none, angles in rad. `i` is in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`. Zero tilt or zero eccentricity gives a zero node or periapsis angle.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.equinoctial_to_classical((7000.0, 0.01, 0.02, 0.1, 0.2, 0.5))
print([round(x, 6) for x in result])
```

```text
[7000.0, 0.022361, 0.439976, 1.107149, 0.0, -0.607149]
```

- **Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.
- **Other form:** `equinoctial_to_classical_f32` is the same function; it rounds each input to `f32` first.

### `classical_to_delaunay`

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

- **Call:** `def classical_to_delaunay(elements: Sequence[float], mu: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | sequence of 6 floats `(p, e, i, raan, argp, nu)` | p in L; e none; i, raan, argp, nu in rad | Classical orbit elements of an ellipse. | `p` > 0; `0 <= e < 1`; `i` in `[0, pi]`; angles finite. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A tuple of 6 floats `(big_l, big_g, big_h, l, g, h)`: `big_l`, `big_g`, `big_h` in `L^2/t`, and `l` (mean anomaly), `g` (argument of periapsis), `h` (node longitude) in rad. Full turns of the input angles stay.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.classical_to_delaunay((7000.0, 0.01, 0.9, 0.5, 1.0, 0.3), 398600.4418)
print([round(x, 6) for x in result])
```

```text
[52825.014348, 52822.373031, 32834.913624, 0.294132, 1.0, 0.5]
```

- **Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.
- **Other form:** `classical_to_delaunay_f32` is the same function; it rounds each input to `f32` first.

### `delaunay_to_classical`

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

- **Call:** `def delaunay_to_classical(d: Sequence[float], mu: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | sequence of 6 floats `(big_l, big_g, big_h, l, g, h)` | big_l, big_g, big_h in L^2/t; l, g, h in rad | Delaunay actions and angles. | `big_l` > 0; `0 < big_g <= big_l`; `-big_g <= big_h <= big_g`; angles finite. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A tuple of 6 floats `(p, e, i, raan, argp, nu)` of an ellipse: `p` in `L`, `e` none, angles in rad. Full turns of the input angles stay.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the ellipse is not representable, a calculated value is not finite, or the equation search fails. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.delaunay_to_classical((52000.0, 50000.0, 30000.0, 0.3, 1.0, 0.5), 398600.4418)
print([round(x, 6) for x in result])
```

```text
[6271.94488, 0.27467, 0.927295, 0.5, 1.0, 0.537024]
```

- **Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.
- **Other form:** `delaunay_to_classical_f32` is the same function; it rounds each input to `f32` first.

### `flight_path_angle`

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

- **Call:** `def flight_path_angle(e: float, nu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | float | none | Eccentricity. | Finite and at least zero. |
| `nu` | float | rad | True anomaly. | Any finite value. |

- **Result:** Flight-path angle in rad; positive for motion away from the centre.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the conic radius denominator is nonpositive, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.flight_path_angle(0.1, 1.0)
print(round(result, 6))
```

```text
0.079665
```

- **Method:** Uses the two-argument arctangent of radial and sideways velocity factors.
- **Other form:** `flight_path_angle_f32` is the same function; it rounds each input to `f32` first.

### `radius_at_true`

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

- **Call:** `def radius_at_true(p: float, e: float, nu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | float | L | Semi-latus rectum. | Finite and greater than zero. |
| `e` | float | none | Eccentricity. | Finite and at least zero. |
| `nu` | float | rad | True anomaly. | Any finite value. |

- **Result:** Radius in `L`, measured from the centre rather than the surface.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the conic radius denominator is nonpositive, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.radius_at_true(7000.0, 0.1, 1.0)
print(round(result, 6))
```

```text
6641.175743
```

- **Method:** Evaluates the conic radius relation.
- **Other form:** `radius_at_true_f32` is the same function; it rounds each input to `f32` first.

### `speed_at_true`

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

- **Call:** `def speed_at_true(p: float, e: float, nu: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | float | L | Semi-latus rectum. | Finite and greater than zero. |
| `e` | float | none | Eccentricity. | Finite and at least zero. |
| `nu` | float | rad | True anomaly. | Any finite value. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** Speed in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the conic radius denominator is nonpositive, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.speed_at_true(7000.0, 0.1, 1.0, 398600.4418)
print(round(result, 6))
```

```text
7.979074
```

- **Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.
- **Other form:** `speed_at_true_f32` is the same function; it rounds each input to `f32` first.

### `true_at_radius`

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

- **Call:** `def true_at_radius(p: float, e: float, r: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | float | L | Semi-latus rectum. | Finite and greater than zero. |
| `e` | float | none | Eccentricity. | Finite and at least zero. |
| `r` | float | L | Required radius. | Finite and greater than zero. |

- **Result:** Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the path is a circle, the radius is unreachable, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.true_at_radius(7000.0, 0.1, 7200.0)
print(round(result, 6))
```

```text
1.852276
```

- **Method:** Inverts the conic radius relation with inverse cosine.
- **Other form:** `true_at_radius_f32` is the same function; it rounds each input to `f32` first.

### `mean_longitude_from_true`

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

- **Call:** `def mean_longitude_from_true(f: float, g: float, true_longitude: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | float | none | Equinoctial shape coordinates. | Both finite, with `hypot(f, g) < 1`. |
| `g` | float | none | Equinoctial shape coordinates. | Both finite, with `hypot(f, g) < 1`. |
| `true_longitude` | float | rad | True longitude. | Any finite value. |

- **Result:** Mean longitude in `[0, 2 pi)` rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a shape coordinate or longitude is not finite, or the shape is not elliptic. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.mean_longitude_from_true(0.05, 0.02, 1.0)
print(round(result, 6))
```

```text
0.939473
```

- **Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.
- **Other form:** `mean_longitude_from_true_f32` is the same function; it rounds each input to `f32` first.

### `eccentric_longitude_from_mean`

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

- **Call:** `def eccentric_longitude_from_mean(f: float, g: float, mean_longitude: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | float | none | Equinoctial shape coordinates. | Both finite, with `hypot(f, g) < 1`. |
| `g` | float | none | Equinoctial shape coordinates. | Both finite, with `hypot(f, g) < 1`. |
| `mean_longitude` | float | rad | Mean longitude. | Any finite value. |

- **Result:** Eccentric longitude in `[0, 2 pi)` rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.eccentric_longitude_from_mean(0.05, 0.02, 1.0)
print(round(result, 6))
```

```text
1.032684
```

- **Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.
- **Other form:** `eccentric_longitude_from_mean_f32` is the same function; it rounds each input to `f32` first.

### `true_longitude_from_mean`

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

- **Call:** `def true_longitude_from_mean(f: float, g: float, mean_longitude: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | float | none | Equinoctial shape coordinates. | Both finite, with `hypot(f, g) < 1`. |
| `g` | float | none | Equinoctial shape coordinates. | Both finite, with `hypot(f, g) < 1`. |
| `mean_longitude` | float | rad | Mean longitude. | Any finite value. |

- **Result:** True longitude in `[0, 2 pi)` rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.true_longitude_from_mean(0.05, 0.02, 1.0)
print(round(result, 6))
```

```text
1.066103
```

- **Method:** Solves for eccentric longitude and applies a half-angle correction.
- **Other form:** `true_longitude_from_mean_f32` is the same function; it rounds each input to `f32` first.

### `lambert`

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

- **Call:** `def lambert(r1: Sequence[float], r2: Sequence[float], tof: float, mu: float, direction: int) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | sequence of 3 floats `(x, y, z)` | L | Starting position. | Finite; not the zero vector. |
| `r2` | sequence of 3 floats `(x, y, z)` | L | Ending position. | Finite; not the zero vector. |
| `tof` | float | t | Travel time. | Finite and greater than zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `direction` | int | none | Travel direction. | `Direction.PROGRADE` (0) or `Direction.RETROGRADE` (1). |

- **Result:** A tuple of 6 floats `(v1x, v1y, v1z, v2x, v2y, v2z)`: the departure velocity `v1` and the arrival velocity `v2`, in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.lambert(
    (7000.0, 0.0, 0.0), (0.0, 8000.0, 0.0), 3000.0, 398600.4418, orbit.Direction.PROGRADE
)
print([round(x, 6) for x in result])
```

```text
[3.869512, 6.153466, 0.0, -5.384283, -3.100329, -0.0]
```

- **Method:** Solves the universal-variable time equation in an interval below the first full revolution.
- **Other form:** `lambert_f32` is the same function; it rounds each input to `f32` first.

### `lambert_multi`

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:** `def lambert_multi(r1: Sequence[float], r2: Sequence[float], tof: float, mu: float, direction: int, revs: int, right_branch: int) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | sequence of 3 floats `(x, y, z)` | L | Starting position. | Finite; not the zero vector. |
| `r2` | sequence of 3 floats `(x, y, z)` | L | Ending position. | Finite; not the zero vector. |
| `tof` | float | t | Travel time. | Finite and greater than zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `direction` | int | none | Travel direction. | `Direction.PROGRADE` (0) or `Direction.RETROGRADE` (1). |
| `revs` | int | none | Number of full revolutions. | Whole number in `[0, 4294967295]`. |
| `right_branch` | int | none | Choice of solution when `revs` > 0: 1 is the higher universal-variable solution, 0 the lower. | 0 or 1; not used when `revs` = 0. |

- **Result:** A tuple of 6 floats `(v1x, v1y, v1z, v2x, v2y, v2z)`: the departure velocity `v1` and the arrival velocity `v2`, in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable. Change the inputs so that this case does not occur.
  - `NoConvergenceError` (also an `ArithmeticError`): the equation search reaches its step limit. Check the inputs, for example `e` near 1 or a very large angle.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
  - `ValueError`: `revs` is outside the `uint32_t` range.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.lambert_multi(
    (7000.0, 0.0, 0.0), (0.0, 8000.0, 0.0), 20000.0, 398600.4418, orbit.Direction.PROGRADE, 1, 0
)
print([round(x, 6) for x in result])
```

```text
[-1.842259, 9.188187, 0.0, -8.039664, 2.990782, 0.0]
```

- **Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.
- **Other form:** `lambert_multi_f32` is the same function; it rounds each input to `f32` first.

### `lambert_min_energy`

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

- **Call:** `def lambert_min_energy(r1: Sequence[float], r2: Sequence[float], mu: float, direction: int) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | sequence of 3 floats `(x, y, z)` | L | Starting position. | Finite; not the zero vector. |
| `r2` | sequence of 3 floats `(x, y, z)` | L | Ending position. | Finite; not the zero vector. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `direction` | int | none | Travel direction. | `Direction.PROGRADE` (0) or `Direction.RETROGRADE` (1). |

- **Result:** A tuple of 2 floats `(axis, time)`: the semi-major axis in `L` and the transfer time in `t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the positions are collinear and do not fix a plane, a calculation is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.lambert_min_energy(
    (7000.0, 0.0, 0.0), (0.0, 8000.0, 0.0), 398600.4418, orbit.Direction.PROGRADE
)
print([round(x, 6) for x in result])
```

```text
[6407.536453, 2471.658365]
```

- **Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.
- **Other form:** `lambert_min_energy_f32` is the same function; it rounds each input to `f32` first.

### `lambert_parabolic_time`

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

- **Call:** `def lambert_parabolic_time(r1: Sequence[float], r2: Sequence[float], mu: float, direction: int) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | sequence of 3 floats `(x, y, z)` | L | Starting position. | Finite; not the zero vector. |
| `r2` | sequence of 3 floats `(x, y, z)` | L | Ending position. | Finite; not the zero vector. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `direction` | int | none | Travel direction. | `Direction.PROGRADE` (0) or `Direction.RETROGRADE` (1). |

- **Result:** Parabolic transfer time in `t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the positions are collinear and do not fix a plane, a calculation is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: a sequence has the wrong length. Give 3 numbers for a vector and 6 for a state or an element set.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.lambert_parabolic_time(
    (7000.0, 0.0, 0.0), (0.0, 8000.0, 0.0), 398600.4418, orbit.Direction.PROGRADE
)
print(round(result, 6))
```

```text
1006.937478
```

- **Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.
- **Other form:** `lambert_parabolic_time_f32` is the same function; it rounds each input to `f32` first.

### `lambert_izzo`

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

- **Call:** `def lambert_izzo(r1: Sequence[float], r2: Sequence[float], tof: float, mu: float, direction: int) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | sequence of 3 floats `(x, y, z)` | L | Starting position. | Finite; not the zero vector. |
| `r2` | sequence of 3 floats `(x, y, z)` | L | Ending position. | Finite; not the zero vector. |
| `tof` | float | t | Travel time. | Finite and greater than zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `direction` | int | none | Travel direction. | `Direction.PROGRADE` (0) or `Direction.RETROGRADE` (1). |

- **Result:** A tuple of 6 floats `(v1x, v1y, v1z, v2x, v2y, v2z)`: the departure velocity `v1` and the arrival velocity `v2`, in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the positions are collinear and do not fix a plane, or a calculation is not finite. Change the inputs.
  - `ValueError`: a vector does not have 3 numbers.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.lambert_izzo(
    (7000.0, 0.0, 0.0), (0.0, 8000.0, 0.0), 2000.0, 398600.4418, orbit.Direction.PROGRADE
)
print([round(x, 6) for x in result])
```

```text
[1.832591, 7.08756, 0.0, -6.201615, -0.946646, 0.0]
```

- **Method:** Izzo (2015): a root search on the Lancaster-Blanchard time equation.
- **Other form:** `lambert_izzo_f32` is the same function; it rounds each input to `f32` first.

### `lambert_izzo_multi`

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:** `def lambert_izzo_multi(r1: Sequence[float], r2: Sequence[float], tof: float, mu: float, direction: int, revs: int, right_branch: int) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | sequence of 3 floats `(x, y, z)` | L | Starting position. | Finite; not the zero vector. |
| `r2` | sequence of 3 floats `(x, y, z)` | L | Ending position. | Finite; not the zero vector. |
| `tof` | float | t | Travel time. | Finite and greater than zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `direction` | int | none | Travel direction. | `Direction.PROGRADE` (0) or `Direction.RETROGRADE` (1). |
| `revs` | int | none | Number of full revolutions. | Whole number in `[0, 65535]`. |
| `right_branch` | int | none | Choice of solution when `revs` > 0: 1 is the root with the larger `x`, 0 the other. This is the opposite of `lambert_multi`. | 0 or 1; not used when `revs` = 0. |

- **Result:** A tuple of 6 floats `(v1x, v1y, v1z, v2x, v2y, v2z)`: the departure velocity `v1` and the arrival velocity `v2`, in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the positions are collinear, a calculation is not finite, or the travel time is below the minimum for `revs`. Change the inputs.
  - `ValueError`: a vector does not have 3 numbers.
  - `ValueError`: `revs` is outside the `uint32_t` range.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.lambert_izzo_multi(
    (7000.0, 0.0, 0.0), (0.0, 8000.0, 0.0), 10000.0, 398600.4418, orbit.Direction.PROGRADE, 1, 1
)
print([round(x, 6) for x in result])
```

```text
[-0.483931, 8.348341, 0.0, -7.304798, 1.527474, 0.0]
```

- **Method:** Finds the minimum travel time for `revs`, then bisects the selected side; zero revolutions uses `lambert_izzo`.
- **Other form:** `lambert_izzo_multi_f32` is the same function; it rounds each input to `f32` first.

### `cw_state_transition`

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

- **Call:** `def cw_state_transition(n: float, t: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | float | rad/t | Mean motion of the target in rad/s. | Finite and greater than zero. |
| `t` | float | t | Elapsed time in s. | Finite, may be negative. |

- **Result:** A 6 by 6 matrix of numbers, row by row.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: `n` or `t` breaks the limits above, or an entry is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.cw_state_transition(0.00113, 1700.0)
print(round(result[0], 6))
```

```text
5.029267
```

- **Method:** Writes the closed-form Clohessy-Wiltshire solution as matrix rows.
- **Other form:** `cw_state_transition_f32` is the same function; it rounds each input to `f32` first.

### `cw_propagate`

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

- **Call:** `def cw_propagate(state: Sequence[float], n: float, t: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | sequence of 6 floats | L, L/t | Start position r (three numbers, `L`) then velocity v (three numbers, `L/t`) in the frame of the target. | Finite. |
| `n` | float | rad/t | Mean motion of the target in rad/s. | Finite and greater than zero. |
| `t` | float | t | Elapsed time in s. | Finite, may be negative. |

- **Result:** The position in `L` and the velocity in `L/t` at time `t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: An input breaks the limits above, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.cw_propagate([100.0, -250.0, 40.0, 0.2, -0.1, 0.05], 0.00113, 1700.0)
print([round(x, 6) for x in result[:3]])
```

```text
[431.460141, -1136.944652, 27.838508]
```

- **Method:** Multiplies the transition matrix with the start state.
- **Other form:** `cw_propagate_f32` is the same function; it rounds each input to `f32` first.

### `cw_two_impulse`

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

- **Call:** `def cw_two_impulse(state: Sequence[float], n: float, tof: float) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | sequence of 6 floats | L, L/t | Start position r (three numbers, `L`) then velocity v (three numbers, `L/t`) in the frame of the target. | Finite. |
| `n` | float | rad/t | Mean motion of the target in rad/s. | Finite and greater than zero. |
| `tof` | float | t | Flight time in s. | Finite and greater than zero. |

- **Result:** Two burns, each three numbers in `L/t`: the first at the start and the second at arrival.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: An input breaks the limits above, the flight time is at a singular time (the function returns an error, not a very large number), or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.cw_two_impulse([100.0, -250.0, 40.0, 0.2, -0.1, 0.05], 0.00113, 2000.0)
print([round(x, 6) for x in result[:3]])
```

```text
[-0.424107, -0.051176, -0.012755]
```

- **Method:** Solves the position block of the transition matrix for the start velocity.
- **Other form:** `cw_two_impulse_f32` is the same function; it rounds each input to `f32` first.

### `hill_drift_per_orbit`

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

- **Call:** `def hill_drift_per_orbit(da: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | float | L | Difference in semi-major axis in `L`. | Finite. |

- **Result:** The along-track drift per orbit in `L`; negative means the chaser falls behind.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: `da` is not finite, or the result is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.hill_drift_per_orbit(1.0)
print(round(result, 6))
```

```text
-9.424778
```

- **Method:** Multiplies the difference by `-3 pi`.
- **Other form:** `hill_drift_per_orbit_f32` is the same function; it rounds each input to `f32` first.

### `hill_drift_rate`

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

- **Call:** `def hill_drift_rate(n: float, da: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | float | rad/t | Mean motion of the target in rad/s. | Finite and greater than zero. |
| `da` | float | L | Difference in semi-major axis in `L`. | Finite. |

- **Result:** The along-track speed in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: An input breaks the limits above, or the result is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.hill_drift_rate(0.00113, 1.0)
print(round(result, 6))
```

```text
-0.001695
```

- **Method:** Multiplies the difference by `-(3/2) n`.
- **Other form:** `hill_drift_rate_f32` is the same function; it rounds each input to `f32` first.

### `edelbaum_delta_v`

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

- **Call:** `def edelbaum_delta_v(v0: float, vf: float, di: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v0` | float | L/t | Speed on the start circular orbit in `L/t`. | Finite and greater than zero. |
| `vf` | float | L/t | Speed on the final circular orbit in `L/t`. | Finite and greater than zero. |
| `di` | float | rad | Inclination change in rad. | Finite, from 0 to 2. |

- **Result:** The total speed change in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: An input breaks the limits above, or the result is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.edelbaum_delta_v(7.726, 3.0747, 0.497418836818384)
print(round(result, 6))
```

```text
5.950974
```

- **Method:** Writes the law of cosines as the length of a hypotenuse.
- **Other form:** `edelbaum_delta_v_f32` is the same function; it rounds each input to `f32` first.

### `edelbaum_start_yaw`

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

- **Call:** `def edelbaum_start_yaw(v0: float, vf: float, di: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v0` | float | L/t | Speed on the start circular orbit in `L/t`. | Finite and greater than zero. |
| `vf` | float | L/t | Speed on the final circular orbit in `L/t`. | Finite and greater than zero. |
| `di` | float | rad | Inclination change in rad. | Finite, from 0 to 2. |

- **Result:** The yaw angle in rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: An input breaks the limits above, or the result is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.edelbaum_start_yaw(7.726, 3.0747, 0.497418836818384)
print(round(result, 6))
```

```text
0.372406
```

- **Method:** Evaluates the tangent formula with `atan2`.
- **Other form:** `edelbaum_start_yaw_f32` is the same function; it rounds each input to `f32` first.

### `constant_acceleration_time`

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

- **Call:** `def constant_acceleration_time(dv: float, a: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dv` | float | L/t | Speed change in `L/t`. | Finite and at least zero. |
| `a` | float | L/t^2 | Acceleration in `L/t^2`. | Finite and greater than zero. |

- **Result:** The time in s when `dv` is in `L/s`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: An input breaks the limits above, or the result is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.constant_acceleration_time(5.95097410826, 0.0002)
print(round(result, 6))
```

```text
29754.870541
```

- **Method:** Divides the speed change by the acceleration.
- **Other form:** `constant_acceleration_time_f32` is the same function; it rounds each input to `f32` first.

### `oberth_excess_speed`

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

- **Call:** `def oberth_excess_speed(v_inf: float, dv: float, rp: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v_inf` | float | L/t | Speed far away before the burn in `L/t`. | Finite and at least zero. |
| `dv` | float | L/t | Burn along the velocity in `L/t`. | Finite, negative for a braking burn. |
| `rp` | float | L | Radius of the lowest point in `L`. | Finite and greater than zero. |
| `mu` | float | L^3/t^2 | Gravity strength in `L^3/t^2`. | Finite and greater than zero. |

- **Result:** The speed far away after the burn in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: An input breaks the limits above, the path stays closed after the burn, or the result is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.oberth_excess_speed(3.0, 1.0, 6678.0, 398600.4418)
print(round(result, 6))
```

```text
5.714957
```

- **Method:** Uses the energy at the lowest point, written without cancellation.
- **Other form:** `oberth_excess_speed_f32` is the same function; it rounds each input to `f32` first.

### `ground_track_shift`

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

- **Call:** `def ground_track_shift(period: float, omega: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | float | t | Orbit period in s. | Finite and greater than zero. |
| `omega` | float | rad/t | Rotation rate of the planet in rad/s. | Finite. |

- **Result:** The shift in rad; west is negative.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: An input breaks the limits above, or the result is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.ground_track_shift(5400.0, 7.292115e-5)
print(round(result, 6))
```

```text
-0.393774
```

- **Method:** Multiplies the rotation rate by the period and changes the sign.
- **Other form:** `ground_track_shift_f32` is the same function; it rounds each input to `f32` first.

### `repeat_ground_track_semi_major_axis`

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

- **Call:** `def repeat_ground_track_semi_major_axis(revs: int, days: int, omega: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `revs` | int | count | Orbits in one repeat cycle. | Integer in `[1, 4294967295]`. |
| `days` | int | count | Planet turns in one repeat cycle. | Integer in `[1, 4294967295]`. |
| `omega` | float | rad/t | Rotation rate of the planet in rad/s. | Finite and greater than zero. |
| `mu` | float | L^3/t^2 | Gravity strength in `L^3/t^2`. | Finite and greater than zero. |

- **Result:** The semi-major axis in `L`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: An input breaks the limits above, or the result is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.repeat_ground_track_semi_major_axis(15, 1, 7.292115e-5, 398600.4418)
print(round(result, 6))
```

```text
6932.386159
```

- **Method:** Finds the period from `days` and `revs`, then uses the third law of Kepler.
- **Other form:** `repeat_ground_track_semi_major_axis_f32` is the same function; it rounds each input to `f32` first.

### `hohmann`

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

- **Call:** `def hohmann(r1: float, r2: float, mu: float) -> Hohmann`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | float | L | Starting circular radius. | Finite and greater than zero. |
| `r2` | float | L | Ending circular radius. | Finite and greater than zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A `Hohmann` object with three `float` fields: `dv1` (first burn, `L/t`), `dv2` (second burn, `L/t`) and `tof` (transfer time, `t`). A change to an inner orbit gives negative burns.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.hohmann(7000.0, 42164.0, 398600.4418)
print({key: round(value, 6) for key, value in vars(result).items()})
```

```text
{'dv1': 2.336796, 'dv2': 1.433931, 'tof': 19178.154206}
```

- **Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.
- **Other form:** `hohmann_f32` is the same function; it rounds each input to `f32` first.

### `bielliptic`

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

- **Call:** `def bielliptic(r1: float, rb: float, r2: float, mu: float) -> BiElliptic`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | float | L | Starting circular radius. | Finite and greater than zero. |
| `rb` | float | L | Intermediate apoapsis radius. | Finite and greater than zero. It must be at least both `r1` and `r2`. |
| `r2` | float | L | Ending circular radius. | Finite and greater than zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A `BiElliptic` object with four `float` fields: `dv1` (outward burn), `dv2` (burn at the far point), `dv3` (braking burn), all in `L/t`, and `tof` (total time, `t`).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.bielliptic(7000.0, 100000.0, 42164.0, 398600.4418)
print({key: round(value, 6) for key, value in vars(result).items()})
```

```text
{'dv1': 2.770698, 'dv2': 0.815486, 'dv3': -0.572186, 'tof': 155877.926149}
```

- **Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.
- **Other form:** `bielliptic_f32` is the same function; it rounds each input to `f32` first.

### `plane_change`

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

- **Call:** `def plane_change(v: float, angle: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | float | L/t | Speed before and after the turn. | Finite and at least zero. |
| `angle` | float | rad | Angle between the old and new velocity directions. | Finite in `[0, pi]`. |

- **Result:** Nonnegative delta-v magnitude in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.plane_change(7.5, 0.1)
print(round(result, 6))
```

```text
0.749688
```

- **Method:** Uses the sine of half the turn angle.
- **Other form:** `plane_change_f32` is the same function; it rounds each input to `f32` first.

### `combined_plane_change`

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

- **Call:** `def combined_plane_change(v1: float, v2: float, angle: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v1` | float | L/t | Speed before the burn. | Finite and at least zero. |
| `v2` | float | L/t | Speed after the burn. | Finite and at least zero. |
| `angle` | float | rad | Angle between the old and new velocity directions. | Finite in `[0, pi]`. |

- **Result:** Nonnegative delta-v magnitude in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.combined_plane_change(7.5, 3.07, 0.5)
print(round(result, 6))
```

```text
5.026154
```

- **Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.
- **Other form:** `combined_plane_change_f32` is the same function; it rounds each input to `f32` first.

### `departure_delta_v`

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

- **Call:** `def departure_delta_v(r: float, v_inf: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | float | L | Starting circular radius. | Finite and greater than zero. |
| `v_inf` | float | L/t | Speed remaining far from the central body. | Finite and at least zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** Departure delta-v magnitude in `L/t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.departure_delta_v(7000.0, 2.5, 398600.4418)
print(round(result, 6))
```

```text
3.414596
```

- **Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.
- **Other form:** `departure_delta_v_f32` is the same function; it rounds each input to `f32` first.

### `phasing`

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

- **Call:** `def phasing(r: float, phase: float, revs: int, mu: float) -> Hohmann`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | float | L | Circular radius. | Finite and greater than zero. |
| `phase` | float | rad | Target angular lead; finite with magnitude less than mathematical `2 pi`. | Positive shortens the temporary period. |
| `revs` | int | none | Number of full revolutions. | Whole number in `[0, 4294967295]`. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** A `Hohmann` object (fields `dv1`, `dv2`, `tof`; see `hohmann`). `dv1` and `dv2` are equal burn sizes in `L/t`. `tof` is the total time in `t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the temporary period or other apsis is not positive, or a calculated value is not finite. Change the inputs so that this case does not occur.
  - `ValueError`: `revs` is outside the `uint32_t` range.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.phasing(42164.0, 0.5, 2, 398600.4418)
print({key: round(value, 6) for key, value in vars(result).items()})
```

```text
{'dv1': 0.042474, 'dv2': 0.042474, 'tof': 165470.462017}
```

- **Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.
- **Other form:** `phasing_f32` is the same function; it rounds each input to `f32` first.

### `rendezvous_phase_angle`

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

- **Call:** `def rendezvous_phase_angle(r1: float, r2: float, mu: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | float | L | Starting circular radius. | Finite and greater than zero. |
| `r2` | float | L | Target circular radius. | Finite and greater than zero. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |

- **Result:** Target lead angle in rad, without wrapping; a negative value means the target is behind.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.rendezvous_phase_angle(7000.0, 42164.0, 398600.4418)
print(round(result, 6))
```

```text
1.743091
```

- **Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.
- **Other form:** `rendezvous_phase_angle_f32` is the same function; it rounds each input to `f32` first.

### Read two-line element sets

These functions work with a two-line element set (TLE): the 2 lines of text that give the mean orbit of an Earth satellite. Angles stay in degrees, as in the file. Mean motion is in revolutions per day. Position is in km and velocity is in km/s.

This example reads a TLE, checks one check digit, prepares the model and shows one error:

```python
import pyrmathorbit as orbit

line1 = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4731"
line2 = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 41305"
print(orbit.tle_checksum(line1[:68]))
tle = orbit.parse_tle(line1, line2)
print(tle.satnum, tle.epoch_year, tle.mean_motion)
model = orbit.sgp4_init(tle)
print(type(model).__name__)
try:
    orbit.parse_tle(line1[:68] + "0", line2)
except orbit.InvalidInputError as error:
    print(error.name)
```

```text
1
5 2000 10.82419157
Sgp4
line1.checksum
```

### `sgp4_init`

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

- **Call:** `def sgp4_init(tle: Tle, gravity: str = "wgs72") -> Sgp4`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tle` | `Tle` | degrees; rev/day | The parsed element set from `parse_tle`. | Eccentricity in [0, 1); mean motion positive and finite; recovered period below 225 minutes. |
| `gravity` | `str` | none | The gravity model. | `"wgs72"` (default) or `"wgs84"`. Other text raises `ValueError`. |

- **Result:** An immutable `Sgp4` model object. It holds its own copy of the state. You cannot read its fields. The model gives TEME position in km and velocity in km/s.
- **Errors:**
  - `InvalidInputError` when an element is outside its limits. A deep-space orbit, with a recovered period of 225 minutes or more, also raises `InvalidInputError`.
- **Example:** The example at the start of this group uses `sgp4_init`.
- **Method:** Recovers the mean motion and prepares the near-Earth secular, drag and periodic terms of SGP4. SDP4 is not supported.

### `tle_checksum`

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

- **Call:** `def tle_checksum(line: str) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line` | `str` | none | The first 68 characters of one TLE line. | Text. A value that is not `str` raises `TypeError`. |

- **Result:** An `int` from 0 to 9: the sum of all digits plus 1 for each minus sign, modulo 10. Letters, spaces, periods and plus signs count 0.
- **Errors:**
  - No `OrbitError` for text input.
- **Example:** The example at the start of this group uses `tle_checksum`.
- **Method:** Adds the digits and the minus signs of the text.

### `parse_tle`

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

- **Call:** `def parse_tle(line1: str, line2: str) -> Tle`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line1` | `str` | none | Line 1 of the element set. | 69 ASCII characters with a correct check digit. |
| `line2` | `str` | none | Line 2 of the element set. | 69 ASCII characters with a correct check digit and the same satellite number as line 1. |

- **Result:** A frozen `Tle` data class. Its fields are `satnum`, `classification`, `designator`, `epoch_year` (4 digits), `epoch_day` (day of the year with fraction), `ndot`, `nddot`, `bstar` (1/earth radii), `ephemeris_type`, `element_number`, `inclination`, `raan`, `eccentricity`, `arg_perigee`, `mean_anomaly` (angles in degrees), `mean_motion` (rev/day) and `rev_number`.
- **Errors:**
  - `InvalidInputError` when a line has the wrong length, line number or check digit, or a field is not a number or is outside its limits. Its `name` attribute names the first bad field, for example `line1.checksum`.
- **Example:** The example at the start of this group uses `parse_tle`.
- **Method:** Splits each line at fixed columns, checks the digit sum and converts each decimal field.

Not in this language: sgp4_propagate

### `j2_rates`

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

- **Call:** `def j2_rates(a: float, e: float, i: float, mu: float, j2: float, r_eq: float) -> J2Rates`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | float | L | Semi-major axis. | Finite and greater than zero. |
| `e` | float | none | Eccentricity. | Finite in `[0, 1)`. |
| `i` | float | rad | Inclination. | Finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `j2` | float | none | Bulge coefficient. | Any finite value, including zero and either sign. |
| `r_eq` | float | L | Equatorial radius of the central body. | Finite and greater than zero. |

- **Result:** A `J2Rates` object with three `float` fields in `rad/t`: `raan_dot` (node rate), `argp_dot` (periapsis rate) and `mean_anomaly_dot` (mean anomaly rate, which includes the normal mean motion).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.j2_rates(7000.0, 0.01, 0.9, 398600.4418, 1.08263e-3, 6378.137)
print({key: round(value, 6) for key, value in vars(result).items()})
```

```text
{'raan_dot': -1e-06, 'argp_dot': 1e-06, 'mean_anomaly_dot': 0.001078}
```

- **Method:** Evaluates the first-order secular J2 relations.
- **Other form:** `j2_rates_f32` is the same function; it rounds each input to `f32` first.

### `sun_synchronous_inclination`

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

- **Call:** `def sun_synchronous_inclination(a: float, e: float, raan_dot: float, mu: float, j2: float, r_eq: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | float | L | Semi-major axis. | Finite and greater than zero. |
| `e` | float | none | Eccentricity. | Finite in `[0, 1)`. |
| `raan_dot` | float | rad/t | Desired node longitude rate. | Any finite value. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `j2` | float | none | Bulge coefficient. | Any finite value, including zero and either sign. |
| `r_eq` | float | L | Equatorial radius of the central body. | Finite and greater than zero. |

- **Result:** Inclination in `[0, pi]` rad.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.sun_synchronous_inclination(7000.0, 0.01, 1.99e-7, 398600.4418, 1.08263e-3, 6378.137)
print(round(result, 6))
```

```text
1.708121
```

- **Method:** Inverts the first-order J2 node rate with inverse cosine.
- **Other form:** `sun_synchronous_inclination_f32` is the same function; it rounds each input to `f32` first.

### `nodal_period`

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

- **Call:** `def nodal_period(a: float, e: float, i: float, mu: float, j2: float, r_eq: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | float | L | Semi-major axis. | Finite and greater than zero. |
| `e` | float | none | Eccentricity. | Finite in `[0, 1)`. |
| `i` | float | rad | Inclination. | Finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `j2` | float | none | Bulge coefficient. | Any finite value, including zero and either sign. |
| `r_eq` | float | L | Equatorial radius of the central body. | Finite and greater than zero. |

- **Result:** Node-to-node period in `t`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the summed rate is not positive, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.nodal_period(7000.0, 0.01, 0.9, 398600.4418, 1.08263e-3, 6378.137)
print(round(result, 6))
```

```text
5824.231584
```

- **Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.
- **Other form:** `nodal_period_f32` is the same function; it rounds each input to `f32` first.

### `apsidal_period`

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

- **Call:** `def apsidal_period(a: float, e: float, i: float, mu: float, j2: float, r_eq: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | float | L | Semi-major axis. | Finite and greater than zero. |
| `e` | float | none | Eccentricity. | Finite in `[0, 1)`. |
| `i` | float | rad | Inclination. | Finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `j2` | float | none | Bulge coefficient. | Any finite value, including zero and either sign. |
| `r_eq` | float | L | Equatorial radius of the central body. | Finite and greater than zero. |

- **Result:** Periapsis rotation period in `t`, using the magnitude of its rate.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the periapsis argument rate is zero, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.apsidal_period(7000.0, 0.01, 0.9, 398600.4418, 1.08263e-3, 6378.137)
print(round(result, 6))
```

```text
9275231.916422
```

- **Method:** Divides a full turn by the magnitude of the periapsis argument rate.
- **Other form:** `apsidal_period_f32` is the same function; it rounds each input to `f32` first.

### `sun_synchronous_semi_major_axis`

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

- **Call:** `def sun_synchronous_semi_major_axis(e: float, i: float, raan_dot: float, mu: float, j2: float, r_eq: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | float | none | Eccentricity. | Finite in `[0, 1)`. |
| `i` | float | rad | Inclination. | Finite in `[0, pi]` with mathematical pi as the upper bound. |
| `raan_dot` | float | rad/t | Desired node longitude rate. | Any finite value. |
| `mu` | float | L^3/t^2 | Gravity strength of the central body. | Finite and greater than zero. |
| `j2` | float | none | Bulge coefficient. | Any finite value, including zero and either sign. |
| `r_eq` | float | L | Equatorial radius of the central body. | Finite and greater than zero. |

- **Result:** Semi-major axis in `L`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.sun_synchronous_semi_major_axis(
    0.01, 1.7, 1.99e-7, 398600.4418, 1.08263e-3, 6378.137
)
print(round(result, 6))
```

```text
6879.855205
```

- **Method:** Inverts the first-order J2 node rate with a logarithm and exponential.
- **Other form:** `sun_synchronous_semi_major_axis_f32` is the same function; it rounds each input to `f32` first.

### `stumpff_c2`

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:** `def stumpff_c2(psi: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | float | none | Universal-variable argument `alpha * chi^2`. | Any finite value. |

- **Result:** Dimensionless helper value; at zero the value is one half.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the input is not finite or the result overflows the selected float type. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.stumpff_c2(1.0)
print(round(result, 6))
```

```text
0.459698
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.
- **Other form:** `stumpff_c2_f32` is the same function; it rounds each input to `f32` first.

### `stumpff_c3`

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:** `def stumpff_c3(psi: float) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | float | none | Universal-variable argument `alpha * chi^2`. | Any finite value. |

- **Result:** Dimensionless helper value; at zero the value is one sixth.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is outside the limits in the Inputs table. Correct the input.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid, but no answer exists. Cause: the input is not finite or the result overflows the selected float type. Change the inputs so that this case does not occur.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.stumpff_c3(1.0)
print(round(result, 6))
```

```text
0.158529
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.
- **Other form:** `stumpff_c3_f32` is the same function; it rounds each input to `f32` first.

### `add`

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

- **Call:** `def add(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | sequence of 3 floats `(x, y, z)` | common unit | First vector. | Three numbers; no range check. |
| `b` | sequence of 3 floats `(x, y, z)` | same unit as `a` | Second vector. | Three numbers; no range check. |

- **Result:** A tuple of 3 floats `(x, y, z)`, the sum, in the unit of the inputs.
- **Errors:**
  - No `OrbitError`. A sequence with a length other than 3 raises `ValueError`. A number that is not valid follows float arithmetic and can give `inf` or `nan`.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.add((1.0, 2.0, 3.0), (4.0, 5.0, 6.0))
print([round(x, 6) for x in result])
```

```text
[5.0, 7.0, 9.0]
```

- **Method:** Adds matching parts.
- **Other form:** `add_f32` is the same function; it rounds each input to `f32` first.

### `sub`

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

- **Call:** `def sub(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | sequence of 3 floats `(x, y, z)` | common unit | First vector. | Three numbers; no range check. |
| `b` | sequence of 3 floats `(x, y, z)` | same unit as `a` | Second vector. | Three numbers; no range check. |

- **Result:** A tuple of 3 floats `(x, y, z)`, the difference `a - b`, in the unit of the inputs.
- **Errors:**
  - No `OrbitError`. A sequence with a length other than 3 raises `ValueError`. A number that is not valid follows float arithmetic and can give `inf` or `nan`.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.sub((4.0, 5.0, 6.0), (1.0, 2.0, 3.0))
print([round(x, 6) for x in result])
```

```text
[3.0, 3.0, 3.0]
```

- **Method:** Subtracts matching parts.
- **Other form:** `sub_f32` is the same function; it rounds each input to `f32` first.

### `scale`

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

- **Call:** `def scale(s: float, a: Sequence[float]) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | float | none | Multiplier. | Any float value, with the unit needed for the calculation. |
| `a` | sequence of 3 floats `(x, y, z)` | common unit | The vector. | Three numbers. |

- **Result:** A tuple of 3 floats `(x, y, z)`: each part of `a` times `s`.
- **Errors:**
  - No `OrbitError`. A sequence with a length other than 3 raises `ValueError`. A number that is not valid follows float arithmetic and can give `inf` or `nan`.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.scale(2.0, (1.0, 2.0, 3.0))
print([round(x, 6) for x in result])
```

```text
[2.0, 4.0, 6.0]
```

- **Method:** Multiplies each vector part by the scalar.
- **Other form:** `scale_f32` is the same function; it rounds each input to `f32` first.

### `dot`

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

- **Call:** `def dot(a: Sequence[float], b: Sequence[float]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | sequence of 3 floats `(x, y, z)` | common unit | First vector. | Three numbers; no range check. |
| `b` | sequence of 3 floats `(x, y, z)` | same unit as `a` | Second vector. | Three numbers; no range check. |

- **Result:** One number with the product of the input units.
- **Errors:**
  - No `OrbitError`. A sequence with a length other than 3 raises `ValueError`. A number that is not valid follows float arithmetic and can give `inf` or `nan`.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.dot((1.0, 2.0, 3.0), (4.0, 5.0, 6.0))
print(round(result, 6))
```

```text
32.0
```

- **Method:** Sums the three matching-part products in a fixed order.
- **Other form:** `dot_f32` is the same function; it rounds each input to `f32` first.

### `cross`

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

- **Call:** `def cross(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | sequence of 3 floats `(x, y, z)` | common unit | First vector. | Three numbers; no range check. |
| `b` | sequence of 3 floats `(x, y, z)` | same unit as `a` | Second vector. | Three numbers; no range check. |

- **Result:** A tuple of 3 floats `(x, y, z)`, perpendicular to both inputs, in the product of the input units.
- **Errors:**
  - No `OrbitError`. A sequence with a length other than 3 raises `ValueError`. A number that is not valid follows float arithmetic and can give `inf` or `nan`.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.cross((1.0, 0.0, 0.0), (0.0, 1.0, 0.0))
print([round(x, 6) for x in result])
```

```text
[0.0, 0.0, 1.0]
```

- **Method:** Uses the three cross-product differences in a fixed order.
- **Other form:** `cross_f32` is the same function; it rounds each input to `f32` first.

### `norm`

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

- **Call:** `def norm(a: Sequence[float]) -> float`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | sequence of 3 floats `(x, y, z)` | common unit | The vector. | Three numbers; no range check. |

- **Result:** Nonnegative vector length in the input unit for finite inputs.
- **Errors:**
  - No `OrbitError`. A sequence with a length other than 3 raises `ValueError`. A number that is not valid follows float arithmetic and can give `inf` or `nan`.
- **Example:**

```python
import pyrmathorbit as orbit

result = orbit.norm((3.0, 4.0, 12.0))
print(round(result, 6))
```

```text
13.0
```

- **Method:** Scales by the largest part before calculating the square root.
- **Other form:** `norm_f32` is the same function; it rounds each input to `f32` first.

### `cr3bp_mass_ratio`

**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

- **Call:** `def cr3bp_mass_ratio(m1: float, m2: float) -> float`
- **Inputs:** `m1`, `m2`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`. A float.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m1` or `m2` breaks the limits above. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.cr3bp_mass_ratio(1.0, 0.0123)
print("ratio: %.9g" % (result))
```

```text
ratio: 0.0121505483
```

- **Method:** Divides the smaller mass by the sum of both masses.
- **Other form:** `cr3bp_mass_ratio_f32` is the same function; it rounds each input to `f32` first.

### `cr3bp_angular_rate`

**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

- **Call:** `def cr3bp_angular_rate(mu_total: float, a: float) -> float`
- **Inputs:** `mu_total`, `a`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The angular rate in rad/s. A float.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or the result is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.cr3bp_angular_rate(398600.4418, 384400.0)
print("rate: %.9g" % (result))
```

```text
rate: 2.64907235e-06
```

- **Method:** Takes the square root of `mu_total` over `a` cubed.
- **Other form:** `cr3bp_angular_rate_f32` is the same function; it rounds each input to `f32` first.

### `cr3bp_time_to_si`

**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

- **Call:** `def cr3bp_time_to_si(t: float, n: float) -> float`
- **Inputs:** `t`, `n`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The time in s. A float.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or the result is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.cr3bp_time_to_si(1.0, 2.6617e-6)
print("t: %.9g" % (result))
```

```text
t: 375699.741
```

- **Method:** Divides the time by `n`.
- **Other form:** `cr3bp_time_to_si_f32` is the same function; it rounds each input to `f32` first.

### `cr3bp_time_from_si`

**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

- **Call:** `def cr3bp_time_from_si(t: float, n: float) -> float`
- **Inputs:** `t`, `n`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The time in three-body units. A float.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or the result is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.cr3bp_time_from_si(375700.0, 2.6617e-6)
print("t: %.9g" % (result))
```

```text
t: 1.00000069
```

- **Method:** Multiplies the time by `n`.
- **Other form:** `cr3bp_time_from_si_f32` is the same function; it rounds each input to `f32` first.

### `jacobi_constant`

**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

- **Call:** `def jacobi_constant(r: Sequence[float], v: Sequence[float], m: float) -> float`
- **Inputs:** `r`, `v`, `m`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The Jacobi constant, a number without unit. A float.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or a value is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.jacobi_constant((0.5, 0.3, 0.1), (0.2, -0.1, 0.05), 0.01215058560962404)
print("c: %.9g" % (result))
```

```text
c: 3.61167027
```

- **Method:** Takes twice the effective potential minus the speed squared.
- **Other form:** `jacobi_constant_f32` is the same function; it rounds each input to `f32` first.

### `cr3bp_acceleration`

**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

- **Call:** `def cr3bp_acceleration(r: Sequence[float], v: Sequence[float], m: float) -> tuple[float, ...]`
- **Inputs:** `r`, `v`, `m`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The acceleration `[ax, ay, az]` in the same units. A tuple of floats: a vector is 3 numbers, a state is 6, the five points are 15 (l1 to l5, each x y z), a matrix is 36 (row-major).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or a value is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.cr3bp_acceleration((0.5, 0.3, 0.1), (0.2, -0.1, 0.05), 0.01215058560962404)
print("x: %.9g" % (result[0]))
print("y: %.9g" % (result[1]))
print("z: %.9g" % (result[2]))
```

```text
x: -1.98984033
y: -1.47752907
z: -0.459176356
```

- **Method:** Adds the pull of the two bodies, the centrifugal term and the Coriolis term in the rotating frame.
- **Other form:** `cr3bp_acceleration_f32` is the same function; it rounds each input to `f32` first.

### `lagrange_points`

**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

- **Call:** `def lagrange_points(m: float) -> tuple[float, ...]`
- **Inputs:** `m`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The five points `l1` to `l5`, each as `[x, y, z]` in distance units. A tuple of floats: a vector is 3 numbers, a state is 6, the five points are 15 (l1 to l5, each x y z), a matrix is 36 (row-major).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` breaks the limits above, or the search does not converge in 200 steps. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.lagrange_points(0.01215058560962404)
print("l1_x: %.9g" % (result[0]))
print("l2_x: %.9g" % (result[3]))
print("l3_x: %.9g" % (result[6]))
print("l4_y: %.9g" % (result[10]))
```

```text
l1_x: 0.836915126
l2_x: 1.15568217
l3_x: -1.00506265
l4_y: 0.866025404
```

- **Method:** Solves the collinear points in the distance from the near body, and places L4 and L5 at the triangle points.
- **Other form:** `lagrange_points_f32` is the same function; it rounds each input to `f32` first.

### `cr3bp_to_si`

**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

- **Call:** `def cr3bp_to_si(state: Sequence[float], a: float, n: float) -> tuple[float, ...]`
- **Inputs:** `state`, `a`, `n`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The state in m and m/s. A tuple of floats: a vector is 3 numbers, a state is 6, the five points are 15 (l1 to l5, each x y z), a matrix is 36 (row-major).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or a value is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.cr3bp_to_si((0.5, 0.3, 0.1, 0.2, -0.1, 0.05), 384400.0, 2.6617e-6)
print("x: %.9g" % (result[0]))
print("vx: %.9g" % (result[3]))
```

```text
x: 192200
vx: 0.204631496
```

- **Method:** Scales the position by `a` and the speed by `a` times `n`.
- **Other form:** `cr3bp_to_si_f32` is the same function; it rounds each input to `f32` first.

### `cr3bp_from_si`

**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

- **Call:** `def cr3bp_from_si(state: Sequence[float], a: float, n: float) -> tuple[float, ...]`
- **Inputs:** `state`, `a`, `n`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The state in three-body units. A tuple of floats: a vector is 3 numbers, a state is 6, the five points are 15 (l1 to l5, each x y z), a matrix is 36 (row-major).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or a value is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.cr3bp_from_si((0.5, 0.3, 0.1, 0.2, -0.1, 0.05), 384400.0, 2.6617e-6)
print("x: %.9g" % (result[0]))
print("vx: %.9g" % (result[3]))
```

```text
x: 1.30072841e-06
vx: 0.19547333
```

- **Method:** Divides the position by `a` and the speed by `a` times `n`.
- **Other form:** `cr3bp_from_si_f32` is the same function; it rounds each input to `f32` first.

### `state_transition_matrix`

**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

- **Call:** `def state_transition_matrix(state: Sequence[float], dt: float, mu: float) -> tuple[float, ...]`
- **Inputs:** `state`, `dt`, `mu`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** A 6 by 6 matrix of numbers, row by row. A tuple of floats: a vector is 3 numbers, a state is 6, the five points are 15 (l1 to l5, each x y z), a matrix is 36 (row-major).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or the propagation or an entry is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.state_transition_matrix((7000.0, 0.0, 0.0, 0.0, 7.5, 1.0), 600.0, 398600.4418)
print("m00: %.9g" % (result[0]))
print("m33: %.9g" % (result[21]))
```

```text
m00: 1.40179807
m33: 1.32137506
```

- **Method:** Differentiates the universal-variable step; the anomaly derivative comes from the implicit rule of the Kepler equation.
- **Other form:** `state_transition_matrix_f32` is the same function; it rounds each input to `f32` first.

### `propagate_covariance`

**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

- **Call:** `def propagate_covariance(state: Sequence[float], cov: Sequence[float], dt: float, mu: float) -> tuple[float, ...]`
- **Inputs:** `state`, `cov`, `dt`, `mu`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. A tuple of floats: a vector is 3 numbers, a state is 6, the five points are 15 (l1 to l5, each x y z), a matrix is 36 (row-major).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or an entry is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.propagate_covariance(
    (7000.0, 0.0, 0.0, 0.0, 7.5, 1.0),
    [
        1e-6,
        0,
        0,
        0,
        0,
        0,
        0,
        2e-6,
        0,
        0,
        0,
        0,
        0,
        0,
        1.5e-6,
        0,
        0,
        0,
        0,
        0,
        0,
        1e-12,
        0,
        0,
        0,
        0,
        0,
        0,
        3e-12,
        0,
        0,
        0,
        0,
        0,
        0,
        2e-12,
    ],
    600.0,
    398600.4418,
)
print("p00: %.9g" % (result[0]))
print("p33: %.9g" % (result[21]))
```

```text
p00: 2.4498624e-06
p33: 4.17353249e-12
```

- **Method:** Applies the first-order rule `M C M^T`, with `M` the state transition matrix.
- **Other form:** `propagate_covariance_f32` is the same function; it rounds each input to `f32` first.

### `propagate_covariance_with_noise`

**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

- **Call:** `def propagate_covariance_with_noise(state: Sequence[float], cov: Sequence[float], noise: Sequence[float], dt: float, mu: float) -> tuple[float, ...]`
- **Inputs:** `state`, `cov`, `noise`, `dt`, `mu`. Units and limits are as in the C page (`docs/c-api.md`). A state is a sequence of 6 floats, a covariance or noise matrix is a sequence of 36 floats (row-major), a position or velocity is 3 floats.
- **Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. A tuple of floats: a vector is 3 numbers, a state is 6, the five points are 15 (l1 to l5, each x y z), a matrix is 36 (row-major).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input breaks the limits above, or an entry is not finite. Correct the input.
  - `ValueError`: a sequence has the wrong length.
- **Example:**

```python
import pyrmathorbit as po

result = po.propagate_covariance_with_noise(
    (7000.0, 0.0, 0.0, 0.0, 7.5, 1.0),
    [
        1e-6,
        0,
        0,
        0,
        0,
        0,
        0,
        2e-6,
        0,
        0,
        0,
        0,
        0,
        0,
        1.5e-6,
        0,
        0,
        0,
        0,
        0,
        0,
        1e-12,
        0,
        0,
        0,
        0,
        0,
        0,
        3e-12,
        0,
        0,
        0,
        0,
        0,
        0,
        2e-12,
    ],
    [
        1e-6,
        0,
        0,
        0,
        0,
        0,
        0,
        2e-6,
        0,
        0,
        0,
        0,
        0,
        0,
        1.5e-6,
        0,
        0,
        0,
        0,
        0,
        0,
        1e-12,
        0,
        0,
        0,
        0,
        0,
        0,
        3e-12,
        0,
        0,
        0,
        0,
        0,
        0,
        2e-12,
    ],
    600.0,
    398600.4418,
)
print("p00: %.9g" % (result[0]))
print("p33: %.9g" % (result[21]))
```

```text
p00: 3.4498624e-06
p33: 5.17353249e-12
```

- **Method:** Applies the first-order rule `M C M^T` and adds the noise matrix.
- **Other form:** `propagate_covariance_with_noise_f32` is the same function; it rounds each input to `f32` first.

## Errors

A failed calculation raises a subclass of `OrbitError`:

| Exception | Also a subclass of | Meaning |
|---|---|---|
| `InvalidInputError` | `ValueError` | An input is not finite or is outside its domain. |
| `NoValueError` | `ArithmeticError` | The inputs are valid, but there is no finite answer. |
| `NoConvergenceError` | `ArithmeticError` | An iteration reaches its limit. |
| `NullPointerError` | `ValueError` | The C library receives a null pointer. |
| `PanicError` | `ArithmeticError` | The Rust code stops with a panic. |
| `UnknownError` | `ArithmeticError` | The error kind is not known. |

An error has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
`position` is the zero-based argument, or `None`. `name` is the field.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`.
Each of these five fields is `None` when the library does not set it.

```python
import pyrmathorbit as orbit

try:
    orbit.hohmann(-7000.0, 42164.0, 398600.4418)
except orbit.OrbitError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.status, error.kind, error.kind_name)
    print(error.position, error.name, error.reason)
    print(error.expected, error.found, error.index, error.expected_value, error.found_value)
```

```text
InvalidInputError True
257 1 invalid_input
0 r1 must be finite and greater than 0
None None None None None
```

The import raises `LibraryNotFoundError`, an `OSError`, if no library loads.

## Number types

The plain name accepts Python `float`, `int` and `fractions.Fraction` values. All `float`
arguments use the same double-precision calculation. With only integers or fractions in the
real arguments, the call uses the ratio form. An exact result is a `Fraction`; other results
are rounded to a `float` (or the existing result record or tuple).

```python
from fractions import Fraction
import pyrmathorbit as orbit

print(orbit.constant_acceleration_time(3.0, 2.0))
print(orbit.constant_acceleration_time(3, 2))
print(orbit.constant_acceleration_time(Fraction(1, 3), Fraction(2, 7)))
print(orbit.constant_acceleration_time_f32(3.0, 2.0))
```

```text
1.5
3/2
7/6
1.5
```

If any real argument is a `float`, integers and fractions beside it convert to double
precision first. An integer that a `float` cannot hold exactly raises `ValueError`.
The rounded ratio forms also reject such integers, including `2**53 + 1`. Exact forms
can keep that integer exactly. The C ratio numerator and denominator must each fit in
a signed 64-bit integer. A zero denominator is refused by `Fraction`; division by a zero
ratio raises `InvalidInputError`. `bool` values are refused as real arguments.

If you already imported NumPy, passing `numpy.float32` in every real argument selects
the single-precision calculation. For example, after `import numpy as np`,
`orbit.constant_acceleration_time(np.float32(3), np.float32(2))` returns `1.5`.
The package does not import NumPy. The existing `_f32` names also select single precision,
including without NumPy. A finite result outside its range raises an error.

The explicit endings `_ratio` and `_i64` are available for scalar-input ratio and integer
calls, such as `orbit.constant_acceleration_time_ratio(Fraction(3), Fraction(2))`, which
returns `Fraction(3, 2)`. `_i64` accepts only signed 64-bit integers. Count and direction
arguments keep their existing integer meanings and do not select the real-number form.
Type hints describe the accepted number types, including the structural `Float32` type.

States, vectors and element sets keep the existing flat sequence input and tuple output.
Structures and arrays have no ratio layout in the current C interface, so their calls
keep the plain and `_f32` forms. Their integer members are checked before conversion.
The following functions have no ratio or integer form: `eccentric_from_mean_batch_ratio`, `eccentric_from_mean_batch_i64`,
`true_from_mean_batch_ratio`, `true_from_mean_batch_i64`,
`stumpff_c2_batch_ratio`, `stumpff_c2_batch_i64`,
`cr3bp_angular_rate_batch_ratio`, `cr3bp_angular_rate_batch_i64`,
`classical_to_state_ratio`, `classical_to_state_i64`,
`state_to_classical_ratio`, `state_to_classical_i64`,
`classical_to_delaunay_ratio`, `classical_to_delaunay_i64`,
`delaunay_to_classical_ratio`, `delaunay_to_classical_i64`,
`state_transition_matrix_ratio`, `state_transition_matrix_i64`,
`propagate_covariance_ratio`, `propagate_covariance_i64`,
`propagate_covariance_with_noise_ratio`, `propagate_covariance_with_noise_i64`,
`equinoctial_to_state_ratio`, `equinoctial_to_state_i64`,
`state_to_equinoctial_ratio`, `state_to_equinoctial_i64`,
`classical_to_equinoctial_ratio`, `classical_to_equinoctial_i64`,
`equinoctial_to_classical_ratio`, `equinoctial_to_classical_i64`,
`lambert_ratio`, `lambert_i64`,
`lambert_multi_ratio`, `lambert_multi_i64`,
`lambert_min_energy_ratio`, `lambert_min_energy_i64`,
`lambert_parabolic_time_ratio`, `lambert_parabolic_time_i64`,
`lambert_izzo_ratio`, `lambert_izzo_i64`,
`lambert_izzo_multi_ratio`, `lambert_izzo_multi_i64`,
`propagate_ratio`, `propagate_i64`,
`propagate_j2_secular_ratio`, `propagate_j2_secular_i64`,
`cw_propagate_ratio`, `cw_propagate_i64`,
`cw_two_impulse_ratio`, `cw_two_impulse_i64`,
`cr3bp_acceleration_ratio`, `cr3bp_acceleration_i64`,
`jacobi_constant_ratio`, `jacobi_constant_i64`,
`cr3bp_to_si_ratio`, `cr3bp_to_si_i64`,
`cr3bp_from_si_ratio`, `cr3bp_from_si_i64`,
`add_ratio`, `add_i64`,
`sub_ratio`, `sub_i64`,
`scale_ratio`, `scale_i64`,
`dot_ratio`, `dot_i64`,
`cross_ratio`, `cross_i64`,
`norm_ratio`, `norm_i64`.
Batch calls keep their f64 buffer interface and do not select scalar number forms.
Their dedicated buffer tests cover the table examples and scalar bit parity.
No single or ratio forms exist for `parse_tle`, `tle_checksum`, or `sgp4_init`;
`sgp4_propagate` is not bound in this language. These use text or an opaque model rather
than the real-number interface.

`revs` and `right_branch` remain integers. `direction` is `Direction.PROGRADE` or
`Direction.RETROGRADE`. A sequence with the wrong length raises `ValueError`.
`hohmann` and `phasing` return `Hohmann`; `bielliptic` returns `BiElliptic`;
`j2_rates` returns `J2Rates`. Other rounded results are a `float` or tuple of floats.

## Numbers with an uncertainty

The calls above take plain numbers, and plain calls do not change. A function with a standard
deviation on an input has a second form of the same call: pass your own number object in place of a
plain number. The object needs the attributes `nominal` and `std_dev`, and the operators `-`, `+` and `*`
with a plain number. The package never imports a number library; it looks at `nominal` and `std_dev`
only when the plain call finds a value that is not a number.

Plain call and measured call, side by side:

```python
import math

import pyrmathorbit as orbit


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
```

```text
plain dv1 2.397509
measured dv1 2.397509 +- 0.000280
```

- Each output is `value + sum(g[i] * (x[i] - x[i].nominal))`, worked out with your operators; `g` is the
  derivative of that output with respect to input `i`. `value` has the bits of the plain result.
- A function with several outputs gives `Hohmann`, `BiElliptic`, `J2Rates` or a tuple whose fields
  hold your numbers. A field with no standard deviation is `None`, and `unavailable` maps its name to the
  reason. If every output is lost, `NoValueError` names the output.
- If your objects have a `covariance(other)` method, or the same object is passed twice, the package
  passes the correlation to the C library.
- An input within 2 standard deviations of a limit gives a `NearLimitWarning` (a `UserWarning`) that
  names the input; the result is complete. A negative, infinite or `NaN` standard deviation, or a bad
  nominal value, raises `InvalidInputError` with the field name.
- The array functions (`lambert*`, `add`, `sub`, `scale`, `dot`, `cross`, `norm` and the functions that
  take a state) raise `TypeError` for a measured number.
- `classical_to_equinoctial` and `equinoctial_to_classical` have no measured form yet.

The guide [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side, warnings, unavailable outputs and correlated inputs. Without uncertainty nothing changes: the plain calls above stay as they are.

### Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u

## Accuracy

Each function returns the same bits as the Rust function.
The [validation report](https://github.com/ricemath/ricemath-orbit/blob/main/docs/validation-report.json)
compares each function of the Rust crate that has reference rows with reference values, for `f64` and, where the library has both, for `f32`.
The 28 root functions have 2,791 `f64` rows (405 error rows) and 2,776 `f32` rows (706 error rows).
The reference values come from mpmath at 60 digits.
For the 28 root functions the largest error divided by `eps * scale` is 49.92 for `f64` and 4.562 for `f32`.
Each row has its own bound `k * eps * scale`. These numbers do not guarantee a global accuracy.

### `eccentric_from_mean_batch`

**In plain words:** Finds the helper-circle angles for a table of mean anomalies.

**Call:** `eccentric_from_mean_batch(..., out)` takes one double buffer per scalar input, then a writable output buffer. `out` can also be a keyword argument.

**Inputs:** Columns of `mean_anomaly` in radians and dimensionless `e` in `[0, 1)`; all lengths must equal the output length. Native double buffers can be read-only or strided for inputs; output must be writable.

**Result:** Writes scalar results with identical bits and returns `None`. Empty buffers succeed. Input copies permit aliases; strided output is copied back.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written. An `OrbitError` reports `.index` for a failed row; an unsupported buffer raises `TypeError`.

**Method:** Calls `eccentric_from_mean` once per row, without changing arithmetic order or using fused multiply-add.

### `true_from_mean_batch`

**In plain words:** Finds the direction angles for a table of mean anomalies.

**Call:** `true_from_mean_batch(..., out)` takes one double buffer per scalar input, then a writable output buffer. `out` can also be a keyword argument.

**Inputs:** Columns of `mean_anomaly` in radians and dimensionless nonnegative `e`; all lengths must equal the output length. Native double buffers can be read-only or strided for inputs; output must be writable.

**Result:** Writes scalar results with identical bits and returns `None`. Empty buffers succeed. Input copies permit aliases; strided output is copied back.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written. An `OrbitError` reports `.index` for a failed row; an unsupported buffer raises `TypeError`.

**Method:** Calls `true_from_mean` once per row, without changing arithmetic order or using fused multiply-add.

### `stumpff_c2_batch`

**In plain words:** Finds the Stumpff c2 coefficients for a table of universal variables.

**Call:** `stumpff_c2_batch(..., out)` takes one double buffer per scalar input, then a writable output buffer. `out` can also be a keyword argument.

**Inputs:** Columns of dimensionless `psi`; all lengths must equal the output length. Native double buffers can be read-only or strided for inputs; output must be writable.

**Result:** Writes scalar results with identical bits and returns `None`. Empty buffers succeed. Input copies permit aliases; strided output is copied back.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written. An `OrbitError` reports `.index` for a failed row; an unsupported buffer raises `TypeError`.

**Method:** Calls `stumpff_c2` once per row, without changing arithmetic order or using fused multiply-add.

### `cr3bp_angular_rate_batch`

**In plain words:** Finds the angular rates for a table of gravitational scales.

**Call:** `cr3bp_angular_rate_batch(..., out)` takes one double buffer per scalar input, then a writable output buffer. `out` can also be a keyword argument.

**Inputs:** Columns of positive `mu_total` in L^3/t^2 and positive separation `a` in L; all lengths must equal the output length. Native double buffers can be read-only or strided for inputs; output must be writable.

**Result:** Writes scalar results with identical bits and returns `None`. Empty buffers succeed. Input copies permit aliases; strided output is copied back.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written. An `OrbitError` reports `.index` for a failed row; an unsupported buffer raises `TypeError`.

**Method:** Calls `cr3bp_angular_rate` once per row, without changing arithmetic order or using fused multiply-add.

## Release notes

Newest first. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).

### Python 0.1.2, 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1, 2026-12-11

- Install `pyrmathorbit` from PyPI to calculate two-body orbits from Python.
- Use the Python interface to the Rust calculations through the C library.
  See [the Python page](https://github.com/ricemath/ricemath-orbit/blob/main/docs/python.md) for installation, examples, and error handling.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-orbit/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
