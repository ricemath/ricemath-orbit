# orbit, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#vb)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

The Fortran module `ricemath_orbit` is a thin layer over the C library of this project.
It uses `iso_c_binding`. It needs a Fortran 2008 compiler, such as gfortran, and the `fpm` build tool.
Every function works with `real(dp)` (double precision) and with `real(sp)` (single precision).
The function name is the same for both; the kind of your numbers picks the right one.

## Install

Build the C library, then build and test the Fortran module from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-orbit
cd ricemath-orbit
cargo build --release -p ricemath-orbit-capi
mkdir -p target/fortran/lib
cp target/release/libricemath_orbit_capi.a target/fortran/lib/
cd fortran
fpm test --link-flag "-L$PWD/../target/fortran/lib"
```

The file `fortran/fpm.toml` already names the libraries to link: `ricemath_orbit_capi`, `dl`, `pthread` and `m`.
Only the folder with `libricemath_orbit_capi.a` must be given with `-L`.
To use the module in your own program, copy `fortran/src/ricemath_orbit.f90` into your project.
Compile it with your program and link it with the same C library.
Run the programs below from the `fortran/` folder: `fpm run --example orbit_example --link-flag "-L$PWD/../target/fortran/lib"`.

## Quick start

Move a satellite forward in time, get a true anomaly, and read an error:

```fortran

program orbit_example
  use ricemath_orbit
  implicit none
  type(orbit_state) :: start, later
  type(orbit_error_detail) :: detail
  integer :: status
  real(dp) :: nu

  ! A satellite 7000 km from the centre of the Earth, moving at 7.5 km/s.
  start = orbit_state([7000.0_dp, 0.0_dp, 0.0_dp], [0.0_dp, 7.5_dp, 0.0_dp])
  call orbit_propagate(start, 600.0_dp, 398600.4418_dp, later, status, detail)
  if (status /= 0) then
    print '(a)', 'error: ' // orbit_error_kind_name(status) // ': ' // orbit_detail_reason(detail)
    error stop 1
  end if
  print '(a,3f12.3)', 'position after 600 s (km):', later%r

  call orbit_true_from_eccentric(1.0_dp, 0.1_dp, nu, status)
  print '(a,f10.6)', 'true anomaly (rad):', nu

  ! A bad input gives a status that is not zero.
  call orbit_true_from_eccentric(1.0_dp, 1.5_dp, nu, status, detail)
  print '(a,a)', 'bad input: ', orbit_error_kind_name(status)
end program orbit_example
```

```text
position after 600 s (km):    5584.428    4192.052       0.000
true anomaly (rad):  1.086653
bad input: invalid_input
```

## How to read an error

Each procedure ends with an integer `status` and an optional `detail`.
`status` is 0 when the call worked. The result argument is then set.
When `status` is not 0, the result argument is not changed. Do not use it.

- `orbit_error_kind(status)` gives the kind: `orbit_invalid_input` (1) when an input is not allowed,
  `orbit_no_value` (2) when the inputs are allowed but no answer exists,
  `orbit_no_convergence` (3) when an iteration did not finish, and a few more for faults of the program.
- `orbit_error_kind_name(status)` gives the kind as text, such as `invalid_input`.
- `detail` is optional. When you give it, `orbit_detail_reason(detail)` gives a short text that names the input that failed.
- `orbit_version()` gives the version text of the C library.

```fortran
call orbit_true_from_eccentric(1.0_dp, 1.5_dp, nu, status, detail)
if (status /= 0) print '(a)', orbit_error_kind_name(status) // ': ' // orbit_detail_reason(detail)
```

## Units and types

Lengths, times and gravity use any one set of units you choose, for example km, s and km^3/s^2.
Angles are in radians. Rates are in radians per unit of time.
A vector is an array of three numbers. A state is `type(orbit_state)` with `r(3)` and `v(3)`.
The element sets are `type(orbit_classical)` (`p`, `e`, `i`, `raan`, `argp`, `nu`),
`type(orbit_equinoctial)` (`p`, `f`, `g`, `h`, `k`, `l`) and `type(orbit_delaunay)`.
Add `_f32` to a type name for the single-precision type, for example `orbit_state_f32`.
A direction for the Lambert functions is `orbit_prograde` or `orbit_retrograde`.
The gravity set for the SGP4 functions is `orbit_wgs72` or `orbit_wgs84`.

## Functions

Each function is a `call` of a subroutine named `orbit_` plus the name below.
The last arguments are always the result, then `status`, then the optional `detail`.

### `true_from_eccentric`

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

**Call:** `call orbit_true_from_eccentric(eccentric_anomaly, e, out, status, detail)`

**Inputs:**

- `eccentric_anomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** True anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses a half-angle correction that stays accurate near a parabola.

### `eccentric_from_true`

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

**Call:** `call orbit_eccentric_from_true(true_anomaly, e, out, status, detail)`

**Inputs:**

- `true_anomaly`: true anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses the inverse half-angle correction.

### `mean_from_eccentric`

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

**Call:** `call orbit_mean_from_eccentric(eccentric_anomaly, e, out, status, detail)`

**Inputs:**

- `eccentric_anomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Elliptic mean anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Evaluates [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with a series near zero.

### `true_from_hyperbolic`

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

**Call:** `call orbit_true_from_hyperbolic(hyperbolic_anomaly, e, out, status, detail)`

**Inputs:**

- `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses hyperbolic half-angle functions.

### `hyperbolic_from_true`

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

**Call:** `call orbit_hyperbolic_from_true(true_anomaly, e, out, status, detail)`

**Inputs:**

- `true_anomaly`: true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted.

**Method:** Uses the inverse hyperbolic half-angle relation.

### `mean_from_hyperbolic`

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

**Call:** `call orbit_mean_from_hyperbolic(hyperbolic_anomaly, e, out, status, detail)`

**Inputs:**

- `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic mean anomaly.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

## Find a position from time

### `eccentric_from_mean`

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

**Call:** `call orbit_eccentric_from_mean(mean_anomaly, e, out, status, detail)`

**Inputs:**

- `mean_anomaly`: elliptic mean anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Solves [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method).

### `hyperbolic_from_mean`

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

**Call:** `call orbit_hyperbolic_from_mean(mean_anomaly, e, out, status, detail)`

**Inputs:**

- `mean_anomaly`: dimensionless hyperbolic mean anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Solves the hyperbolic [Kepler equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method).

### `true_from_parabolic_mean`

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

**Call:** `call orbit_true_from_parabolic_mean(mean_anomaly, out, status, detail)`

**Inputs:**

- `mean_anomaly`: dimensionless parabolic mean anomaly from Barker's equation; any finite value.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Solves [Barker](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation)'s cubic relation with inverse hyperbolic functions.

### `parabolic_mean_from_true`

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

**Call:** `call orbit_parabolic_mean_from_true(true_anomaly, out, status, detail)`

**Inputs:**

- `true_anomaly`: true anomaly, with magnitude less than mathematical pi in rad; any finite value.

**Result:** Dimensionless parabolic mean anomaly.

**It fails when:** The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside.

**Method:** Evaluates [Barker's equation](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation) from the tangent of half the angle.

### `true_from_mean`

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

**Call:** `call orbit_true_from_mean(mean_anomaly, e, out, status, detail)`

**Inputs:**

- `mean_anomaly`: finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola.
- `e`: dimensionless eccentricity; finite and at least zero.

**Result:** True anomaly in rad; full turns are retained for an ellipse.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

### `time_of_flight`

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

**Call:** `call orbit_time_of_flight(p, e, nu1, nu2, mu, out, status, detail)`

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu1`: starting true anomaly in rad; any finite value.
- `nu2`: ending true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.

**It fails when:** An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite.

**Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

### `true_at_time`

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

**Call:** `call orbit_true_at_time(p, e, nu0, dt, mu, out, status, detail)`

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu0`: starting true anomaly in rad; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** True anomaly in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails.

**Method:** Advances mean anomaly with time and solves for true anomaly.

## Move a state through time

### `universal_anomaly`

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

**Call:** `call orbit_universal_anomaly(r0, rv0, alpha, dt, mu, out, status, detail)`

**Inputs:**

- `r0`: starting radius in `L`; finite and greater than zero.
- `rv0`: starting position dot velocity in `L^2/t`; any finite value.
- `alpha`: reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Universal anomaly `chi` in `sqrt(L)`.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Solves the universal [Kepler equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with a widening interval and bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method).

### `propagate`

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

**Call:** `call orbit_propagate(state, dt, mu, out, status, detail)`

**Inputs:**

- `state`: state input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`, in the input frame.

**It fails when:** An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails.

**Method:** Uses the universal anomaly and [Lagrange position and velocity coefficients](https://en.wikipedia.org/wiki/Orbit_determination).

### `propagate_j2_secular`

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

**Call:** `call orbit_propagate_j2_secular(elements, dt, mu, j2, r_eq, out, status, detail)`

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value.
- `r_eq`: central body equatorial radius in `L`; finite and greater than zero.

**Result:** Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

**Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation).

## Describe the same path in other coordinates

### `classical_to_state`

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

**Call:** `call orbit_classical_to_state(elements, mu, out, status, detail)`

**Inputs:**

- `elements`: classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite.

**Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

### `state_to_classical`

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

**Call:** `call orbit_state_to_classical(state, mu, out, status, detail)`

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Classical elements with the units and principal angle ranges above.

**It fails when:** An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite.

**Method:** Uses angular momentum and the eccentricity vector.

### `equinoctial_to_state`

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

**Call:** `call orbit_equinoctial_to_state(elements, mu, out, status, detail)`

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite.

**Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

### `state_to_equinoctial`

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

**Call:** `call orbit_state_to_equinoctial(state, mu, out, status, detail)`

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad.

**It fails when:** An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite.

**Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

### `classical_to_equinoctial`

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

**Call:** `call orbit_classical_to_equinoctial(elements, out, status, detail)`

**Inputs:**

- `elements`: classical input, with the fields and limits above.

**Result:** Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

### `equinoctial_to_classical`

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

**Call:** `call orbit_equinoctial_to_classical(elements, out, status, detail)`

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.

**Result:** Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

### `classical_to_delaunay`

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

**Call:** `call orbit_classical_to_delaunay(elements, mu, out, status, detail)`

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

### `delaunay_to_classical`

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

**Call:** `call orbit_delaunay_to_classical(d, mu, out, status, detail)`

**Inputs:**

- `d.big_l`: first action in `L^2/t`; finite and positive.
- `d.big_g`: angular momentum action in `L^2/t`; finite in `(0, d.big_l]`.
- `d.big_h`: action along `z` in `L^2/t`; finite in `[-d.big_g, d.big_g]`.
- `d.l`, `d.g`, `d.h`: mean anomaly, periapsis argument, and node longitude in rad; any finite values.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained.

**It fails when:** An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails.

**Method:** Recovers eccentricity and inclination from action ratios, then solves [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation).

## Find local distance, speed, and direction

### `flight_path_angle`

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

**Call:** `call orbit_flight_path_angle(e, nu, out, status, detail)`

**Inputs:**

- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Flight-path angle in rad; positive for motion away from the centre.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

### `radius_at_true`

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

**Call:** `call orbit_radius_at_true(p, e, nu, out, status, detail)`

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Radius in `L`, measured from the centre rather than the surface.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Method:** Evaluates the conic radius relation.

### `speed_at_true`

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

**Call:** `call orbit_speed_at_true(p, e, nu, mu, out, status, detail)`

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Speed in `L/t`.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

**Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

### `true_at_radius`

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

**Call:** `call orbit_true_at_radius(p, e, r, out, status, detail)`

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `r`: required radius in `L`; finite and greater than zero.

**Result:** Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.

**It fails when:** An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite.

**Method:** Inverts the conic radius relation with inverse cosine.

## Convert equinoctial longitudes

### `mean_longitude_from_true`

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

**Call:** `call orbit_mean_longitude_from_true(f, g, true_longitude, out, status, detail)`

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `true_longitude`: true longitude in rad; any finite value.

**Result:** Mean longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, or the shape is not elliptic.

**Method:** Converts true to eccentric longitude and evaluates the longitude form of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation).

### `eccentric_longitude_from_mean`

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

**Call:** `call orbit_eccentric_longitude_from_mean(f, g, mean_longitude, out, status, detail)`

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `mean_longitude`: mean longitude in rad; any finite value.

**Result:** Eccentric longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

**Method:** Solves the longitude form of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) with bounded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method).

### `true_longitude_from_mean`

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

**Call:** `call orbit_true_longitude_from_mean(f, g, mean_longitude, out, status, detail)`

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `mean_longitude`: mean longitude in rad; any finite value.

**Result:** True longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

**Method:** Solves for eccentric longitude and applies a half-angle correction.

## Plan travel between two positions

### `lambert`

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

**Call:** `call orbit_lambert(r1, r2, tof, mu, direction, out, status, detail)`

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish.

**Method:** Solves the universal-variable time equation in an interval below the first full revolution.

### `lambert_multi`

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

**Call:** `call orbit_lambert_multi(r1, r2, tof, mu, direction, revs, right_branch, out, status, detail)`

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.
- `revs`: number of full revolutions; integer in `[0, 4294967295]`, dimensionless.
- `right_branch`: Boolean; `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0`.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable.

**Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.

### `lambert_izzo`

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

**Call:** `call orbit_lambert_izzo(r1, r2, tof, mu, direction, out, status, detail)`

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite.

**Method:** Izzo's root search on the [Lancaster-Blanchard](https://en.wikipedia.org/wiki/Lambert%27s_problem) time equation.

### `lambert_izzo_multi`

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

**Call:** `call orbit_lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch, out, status, detail)`

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.
- `revs`: number of full revolutions; integer in `[0, 65535]`, dimensionless.
- `right_branch`: Boolean; `true` selects the root with larger `x`, `false` the other; ignored when `revs = 0`. Larger `x` is the low universal-variable branch, so this flag is the opposite of `lambert_multi`.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. It also fails if `revs` is above 65535 or travel time is below the minimum.

**Method:** Finds the minimum travel time for `revs`, then bisects the selected side; zero revolutions uses `lambert_izzo`.

### `lambert_min_energy`

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

**Call:** `call orbit_lambert_min_energy(r1, r2, mu, direction, out, status, detail)`

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

**Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

### `lambert_parabolic_time`

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

**Call:** `call orbit_lambert_parabolic_time(r1, r2, mu, direction, out, status, detail)`

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** Parabolic transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

**Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

## Plan burns

### `hohmann`

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

**Call:** `call orbit_hohmann(r1, r2, mu, out, status, detail)`

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

### `bielliptic`

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

**Call:** `call orbit_bielliptic(r1, rb, r2, mu, out, status, detail)`

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `rb`: intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

### `plane_change`

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

**Call:** `call orbit_plane_change(v, angle, out, status, detail)`

**Inputs:**

- `v`: speed before and after the turn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Uses the sine of half the turn angle.

### `combined_plane_change`

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

**Call:** `call orbit_combined_plane_change(v1, v2, angle, out, status, detail)`

**Inputs:**

- `v1`: speed before the burn in `L/t`; finite and at least zero.
- `v2`: speed after the burn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

### `departure_delta_v`

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

**Call:** `call orbit_departure_delta_v(r, v_inf, mu, out, status, detail)`

**Inputs:**

- `r`: starting circular radius in `L`; finite and greater than zero.
- `v_inf`: speed remaining far from the central body in `L/t`; finite and at least zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Departure delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

### `phasing`

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

**Call:** `call orbit_phasing(r, phase, revs, mu, out, status, detail)`

**Inputs:**

- `r`: circular radius in `L`; finite and greater than zero.
- `phase`: target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period.
- `revs`: temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`.

**It fails when:** An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite.

**Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

### `rendezvous_phase_angle`

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

**Call:** `call orbit_rendezvous_phase_angle(r1, r2, mu, out, status, detail)`

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: target circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Target lead angle in rad, without wrapping; a negative value means the target is behind.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Compares the target's circular motion during a [Hohmann transfer](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) with half a turn.

## Read two-line element sets

These functions exist in Rust only for now. Language pages do not list them.

### `sgp4_init`

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**Call:** `call orbit_sgp4_init(tle, gravity, out, status, detail)`

**Inputs:**

A parsed `Tle` with angles in degrees and mean motion in rev/day, and `GravityConstants::Wgs72` (the default) or `Wgs84`.

**Result:** An immutable `Sgp4` model for TEME position in km and velocity in km/s.

**It fails when:** Eccentricity is outside [0, 1), mean motion is not positive and finite, another used input is invalid, or the recovered period is 225 minutes or more. Deep-space orbits return `Sgp4Error::DeepSpaceNotSupported`.

**Method:** Recovers mean motion and initializes the near-Earth secular gravity, drag and periodic coefficients of SGP4. SDP4 is not supported.

### `sgp4_propagate`

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**Call:** `call orbit_sgp4_propagate(model, minutes, out, status, detail)`

**Inputs:**

An initialized `Sgp4` model and a finite time in minutes from the TLE epoch.

**Result:** `State<f64>` in the TEME frame of date, with position in km and velocity in km/s. The supported recovered period is below 225 minutes.

**It fails when:** The time is nonfinite, the propagated eccentricity is invalid, the satellite has decayed, or the numerical solution fails. Errors return no state vector.

**Method:** Applies secular gravity and drag, long-period corrections, a bounded [Kepler solve](https://en.wikipedia.org/wiki/Kepler%27s_equation) and short-period corrections. Calls are independent of time order. No deep-space/SDP4 propagation is provided.

### `tle_checksum`

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**Call:** `call orbit_tle_checksum(line, out, status, detail)`

**Inputs:**

- `line`: the first 68 characters of the line, as text.

**Result:** A digit from 0 to 9: the sum of all digits plus one for each minus sign, modulo 10. Letters, spaces, periods and plus signs count zero.

**It fails when:** It never fails.

**Method:** Adds the digits and minus signs of the text.

### `parse_tle`

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**Call:** `call orbit_parse_tle(line1, line2, out, status, detail)`

**Inputs:**

- `line1`: line 1, 69 ASCII characters with a correct check digit.
- `line2`: line 2, 69 ASCII characters with a correct check digit and the same satellite number.

**Result:** The fields in the units of the file: angles in degrees, mean motion in rev/day, drag term `bstar` in 1/earth radii, and the epoch as a four-digit year and a day of the year with fraction.

**It fails when:** A line has the wrong length, line number or check digit, or a field is not a number or is outside its limits. The error names the first bad field.

**Method:** Splits each line at fixed columns, checks the digit sum, and converts each decimal field.

## Estimate the effect of a central body bulge

### `j2_rates`

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

**Call:** `call orbit_j2_rates(a, e, i, mu, j2, r_eq, out, status, detail)`

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

**Method:** Evaluates the first-order secular J2 relations.

### `sun_synchronous_inclination`

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

**Call:** `call orbit_sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq, out, status, detail)`

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `raan_dot`: desired node longitude rate in `rad/t`; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Inclination in `[0, pi]` rad.

**It fails when:** An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite.

**Method:** Inverts the first-order J2 node rate with inverse cosine.

### `nodal_period`

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

**Call:** `call orbit_nodal_period(a, e, i, mu, j2, r_eq, out, status, detail)`

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Node-to-node period in `t`.

**It fails when:** An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite.

**Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

### `apsidal_period`

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

**Call:** `call orbit_apsidal_period(a, e, i, mu, j2, r_eq, out, status, detail)`

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Periapsis rotation period in `t`, using the magnitude of its rate.

**It fails when:** An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite.

**Method:** Divides a full turn by the magnitude of the periapsis argument rate.

### `sun_synchronous_semi_major_axis`

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

**Call:** `call orbit_sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq, out, status, detail)`

**Inputs:**

- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `raan_dot`: desired node longitude rate in `rad/t`; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Semi-major axis in `L`.

**It fails when:** An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite.

**Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

## Universal-motion helper functions

### `stumpff_c2`

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Call:** `call orbit_stumpff_c2(psi, out, status, detail)`

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one half.

**It fails when:** The input is not finite or the result overflows the selected float type.

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `stumpff_c3`

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**Call:** `call orbit_stumpff_c3(psi, out, status, detail)`

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one sixth.

**It fails when:** The input is not finite or the result overflows the selected float type.

**Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

## Vector helpers

### `add`

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

**Call:** `call orbit_add(a, b, out, status, detail)`

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part sum in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Adds matching parts.

### `sub`

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

**Call:** `call orbit_sub(a, b, out, status, detail)`

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part difference in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Subtracts matching parts.

### `scale`

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

**Call:** `call orbit_scale(s, a, out, status, detail)`

**Inputs:**

- `s`: multiplier; any float value, with the unit needed for the calculation.
- `a`: three-part vector; any float parts in a common unit.

**Result:** A vector whose unit is the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Multiplies each vector part by the scalar.

### `dot`

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

**Call:** `call orbit_dot(a, b, out, status, detail)`

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** One number with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Sums the three matching-part products in a fixed order.

### `cross`

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

**Call:** `call orbit_cross(a, b, out, status, detail)`

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** A perpendicular vector with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Uses the three cross-product differences in a fixed order.

### `norm`

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

**Call:** `call orbit_norm(a, out, status, detail)`

**Inputs:**

- `a`: three-part vector with a common unit; no range checks.

**Result:** Nonnegative vector length in the input unit for finite inputs.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

**Method:** Scales by the largest part before calculating the square root.

## Float methods

Call these methods through the public `Float` trait.
They operate on `f32` and `f64` without an orbit input check.
Unless stated otherwise, a result has the same float type as `self`.

Not in this language: to_f64, abs, min, max, copysign, round, sqrt, cbrt, hypot, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, atanh, is_nan, is_finite

## Release notes

- 0.1.0: first release of the Fortran module. It has one procedure for each function of the C library,
  in double and single precision, with the TLE and SGP4 functions.

Source: https://github.com/ricemath/ricemath-orbit/tree/main/fortran


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
