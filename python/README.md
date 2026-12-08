# pyrmathorbit

`pyrmathorbit` calculates two-body orbits in Python.
It is for engineers and scientists.
It solves the Kepler and Barker equations and propagates states with universal variables.
It also calculates orbital elements, Lambert transfers, maneuvers and first-order J2 rates.

## Install

```sh
pip install pyrmathorbit
```

You need Python 3.11 or later.
There are wheels for these platforms:

- Linux: x86_64 and aarch64 (manylinux).
- macOS: x86_64 and arm64.
- Windows: x64.

A wheel has no runtime dependency.

See also [Install](https://github.com/ricemath/ricemath-orbit/blob/main/docs/python-install.md),
[Wheels](https://github.com/ricemath/ricemath-orbit/blob/main/docs/python-wheels.md) and
[Python notes](https://github.com/ricemath/ricemath-orbit/blob/main/docs/python-notes.md).

## Example

This example calculates a Hohmann transfer from a radius of 7000 km to a radius of 42164 km.
It also propagates a circular orbit by a quarter period, with radius 1 and `mu` = 1.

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

## What you can calculate

Use one length unit and one time unit for all inputs. Angles are in radians.
`mu` is the gravitational parameter in length³/time². The package does no unit conversion.

Each name below is an `f64` function. Add the suffix `_f32` for the `f32` function.

- Anomaly conversions: `true_from_eccentric`, `eccentric_from_true`, `mean_from_eccentric`,
  `true_from_hyperbolic`, `hyperbolic_from_true`, `mean_from_hyperbolic`.
- Kepler and Barker solutions: `eccentric_from_mean`, `hyperbolic_from_mean`,
  `true_from_parabolic_mean`, `parabolic_mean_from_true`, `true_from_mean`.
- Time along an orbit: `time_of_flight`, `true_at_time`.
- Points on a conic: `flight_path_angle`, `radius_at_true`, `speed_at_true`, `true_at_radius`.
- Element and state conversions: `classical_to_state`, `state_to_classical`,
  `classical_to_delaunay`, `delaunay_to_classical`, `equinoctial_to_state`,
  `state_to_equinoctial`, `classical_to_equinoctial`, `equinoctial_to_classical`.
- Equinoctial longitudes: `mean_longitude_from_true`, `eccentric_longitude_from_mean`,
  `true_longitude_from_mean`.
- Propagation: `propagate`, `universal_anomaly`, `propagate_j2_secular`.
- Stumpff functions: `stumpff_c2`, `stumpff_c3`.
- Lambert transfers: `lambert`, `lambert_multi`, `lambert_min_energy`, `lambert_parabolic_time`.
- Maneuvers: `hohmann`, `bielliptic`, `phasing`, `plane_change`, `combined_plane_change`,
  `departure_delta_v`, `rendezvous_phase_angle`.
- J2 effects: `j2_rates`, `sun_synchronous_inclination`, `sun_synchronous_semi_major_axis`,
  `nodal_period`, `apsidal_period`.
- Vectors: `add`, `sub`, `scale`, `dot`, `cross`, `norm`.

The [Python API document](https://github.com/ricemath/ricemath-orbit/blob/main/docs/python.md)
gives the result of each function.

## Errors and number types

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

The import raises `LibraryNotFoundError`, an `OSError`, if no library loads.

Give numbers as `float` or `int`. An `f32` function rounds each number to `f32`.
Scalar results are Python `float` values.
A vector, an element set or a state is a sequence of numbers. A state is position, then velocity.
`revs` and `right_branch` are integers. `revs` must be in the `uint32_t` range, or you get a `ValueError`.
A sequence with the wrong length also raises `ValueError`.
`direction` is `Direction.PROGRADE` or `Direction.RETROGRADE`.

`hohmann` and `phasing` return a `Hohmann`. `bielliptic` returns a `BiElliptic`.
`j2_rates` returns a `J2Rates`. Other results are a `float` or a tuple of floats.

## Accuracy

Each function returns the same bits as the Rust function.
The [validation report](https://github.com/ricemath/ricemath-orbit/blob/main/docs/validation-report.json)
covers 28 functions of the Rust crate for `f64` and `f32`.
It has 2,791 `f64` rows (405 error rows) and 2,776 `f32` rows (706 error rows).
The reference values come from mpmath at 60 digits.
The largest error divided by `eps * scale` is 49.92 for `f64` and 4.562 for `f32`.
Each row has its own bound `k * eps * scale`. These numbers do not guarantee a global accuracy.

## Rust core

The package calls the Rust crate [`ricemath-orbit`](https://crates.io/crates/ricemath-orbit).

## Licence

`MIT OR Apache-2.0`
