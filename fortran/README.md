# orbit, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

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
The five Lagrange points are `type(orbit_lagrange)` (`l1` to `l5`, each an array of three numbers).
Add `_f32` to a type name for the single-precision type, for example `orbit_state_f32`.
A direction for the Lambert functions is `orbit_prograde` or `orbit_retrograde`.
The gravity set for the SGP4 functions is `orbit_wgs72` or `orbit_wgs84`.


## Functions

Each function is a `call` of a subroutine named `orbit_` plus the name below.
The last arguments are always the result, then `status`, then the optional `detail`.

### `true_from_eccentric`
**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.
**Call:** `call orbit_true_from_eccentric(eccentric_anomaly, e, out, status, detail)` Inputs: `eccentric_anomaly`: eccentric anomaly in rad; any finite value; `e`: dimensionless eccentricity; finite in `[0, 1)`. Result: True anomaly in rad, with full turns retained. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `eccentric_from_true`
**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.
**Call:** `call orbit_eccentric_from_true(true_anomaly, e, out, status, detail)` Inputs: `true_anomaly`: true anomaly in rad; any finite value; `e`: dimensionless eccentricity; finite in `[0, 1)`. Result: Eccentric anomaly in rad, with full turns retained. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `mean_from_eccentric`
**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.
**Call:** `call orbit_mean_from_eccentric(eccentric_anomaly, e, out, status, detail)` Inputs: `eccentric_anomaly`: eccentric anomaly in rad; any finite value; `e`: dimensionless eccentricity; finite in `[0, 1)`. Result: Elliptic mean anomaly in rad, with full turns retained. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `true_from_hyperbolic`
**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.
**Call:** `call orbit_true_from_hyperbolic(hyperbolic_anomaly, e, out, status, detail)` Inputs: `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value; `e`: dimensionless eccentricity; finite and greater than one. Result: True anomaly in rad. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `hyperbolic_from_true`
**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.
**Call:** `call orbit_hyperbolic_from_true(true_anomaly, e, out, status, detail)` Inputs: `true_anomaly`: true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value; `e`: dimensionless eccentricity; finite and greater than one. Result: Dimensionless hyperbolic anomaly. Fails when: An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted.
### `mean_from_hyperbolic`
**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.
**Call:** `call orbit_mean_from_hyperbolic(hyperbolic_anomaly, e, out, status, detail)` Inputs: `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value; `e`: dimensionless eccentricity; finite and greater than one. Result: Dimensionless hyperbolic mean anomaly. Fails when: An input breaks the limits above, or a calculated value is not finite.

## Find a position from time

### `eccentric_from_mean`
**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.
**Call:** `call orbit_eccentric_from_mean(mean_anomaly, e, out, status, detail)` Inputs: `mean_anomaly`: elliptic mean anomaly in rad; any finite value; `e`: dimensionless eccentricity; finite in `[0, 1)`. Result: Eccentric anomaly in rad, with full turns retained. Fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.
### `hyperbolic_from_mean`
**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.
**Call:** `call orbit_hyperbolic_from_mean(mean_anomaly, e, out, status, detail)` Inputs: `mean_anomaly`: dimensionless hyperbolic mean anomaly; any finite value; `e`: dimensionless eccentricity; finite and greater than one. Result: Dimensionless hyperbolic anomaly. Fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.
### `true_from_parabolic_mean`
**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.
**Call:** `call orbit_true_from_parabolic_mean(mean_anomaly, out, status, detail)` Inputs: `mean_anomaly`: dimensionless parabolic mean anomaly from Barker's equation; any finite value. Result: True anomaly in rad. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `parabolic_mean_from_true`
**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.
**Call:** `call orbit_parabolic_mean_from_true(true_anomaly, out, status, detail)` Inputs: `true_anomaly`: true anomaly, with magnitude less than mathematical pi in rad; any finite value. Result: Dimensionless parabolic mean anomaly. Fails when: The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside.
### `true_from_mean`
**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.
**Call:** `call orbit_true_from_mean(mean_anomaly, e, out, status, detail)` Inputs: `mean_anomaly`: finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola; `e`: dimensionless eccentricity; finite and at least zero. Result: True anomaly in rad; full turns are retained for an ellipse. Fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.
### `time_of_flight`
**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.
**Call:** `call orbit_time_of_flight(p, e, nu1, nu2, mu, out, status, detail)` Inputs: `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `nu1`: starting true anomaly in rad; any finite value; `nu2`: ending true anomaly in rad; any finite value; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: Time in `t`; in `[0, period)` for an ellipse, and signed for an open path. Fails when: An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite.
### `true_at_time`
**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.
**Call:** `call orbit_true_at_time(p, e, nu0, dt, mu, out, status, detail)` Inputs: `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `nu0`: starting true anomaly in rad; any finite value; `dt`: time step in `t`; finite, with either sign or zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: True anomaly in `(-pi, pi]` rad. Fails when: An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails.

## Move a state through time

### `universal_anomaly`
**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.
**Call:** `call orbit_universal_anomaly(r0, rv0, alpha, dt, mu, out, status, detail)` Inputs: `r0`: starting radius in `L`; finite and greater than zero; `rv0`: starting position dot velocity in `L^2/t`; any finite value; `alpha`: reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value; `dt`: time step in `t`; finite, with either sign or zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: Universal anomaly `chi` in `sqrt(L)`. Fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.
### `propagate`
**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.
**Call:** `call orbit_propagate(state, dt, mu, out, status, detail)` Inputs: `state`: state input, with the fields and limits above; `dt`: time step in `t`; finite, with either sign or zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: A state with position in `L` and velocity in `L/t`, in the input frame. Fails when: An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails.
### `propagate_j2_secular`
**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.
**Call:** `call orbit_propagate_j2_secular(elements, dt, mu, j2, r_eq, out, status, detail)` Inputs: `elements`: elliptic classical input, with the fields and limits above; `dt`: time step in `t`; finite, with either sign or zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value; `r_eq`: central body equatorial radius in `L`; finite and greater than zero. Result: Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad. Fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

## Describe the same path in other coordinates

### `classical_to_state`
**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.
**Call:** `call orbit_classical_to_state(elements, mu, out, status, detail)` Inputs: `elements`: classical input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: A state with position in `L` and velocity in `L/t`. Fails when: An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite.
### `state_to_classical`
**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.
**Call:** `call orbit_state_to_classical(state, mu, out, status, detail)` Inputs: `state`: state input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: Classical elements with the units and principal angle ranges above. Fails when: An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite.
### `equinoctial_to_state`
**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.
**Call:** `call orbit_equinoctial_to_state(elements, mu, out, status, detail)` Inputs: `elements`: equinoctial input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: A state with position in `L` and velocity in `L/t`. Fails when: An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite.
### `state_to_equinoctial`
**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.
**Call:** `call orbit_state_to_equinoctial(state, mu, out, status, detail)` Inputs: `state`: state input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad. Fails when: An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite.
### `classical_to_equinoctial`
**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.
**Call:** `call orbit_classical_to_equinoctial(elements, out, status, detail)` Inputs: `elements`: classical input, with the fields and limits above. Result: Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `equinoctial_to_classical`
**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.
**Call:** `call orbit_equinoctial_to_classical(elements, out, status, detail)` Inputs: `elements`: equinoctial input, with the fields and limits above. Result: Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `classical_to_delaunay`
**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.
**Call:** `call orbit_classical_to_delaunay(elements, mu, out, status, detail)` Inputs: `elements`: elliptic classical input, with the fields and limits above; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `delaunay_to_classical`
**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.
**Call:** `call orbit_delaunay_to_classical(d, mu, out, status, detail)` Inputs: `d.big_l`: first action in `L^2/t`; finite and positive; `d.big_g`: angular momentum action in `L^2/t`; finite in `(0, d.big_l]`; `d.big_h`: action along `z` in `L^2/t`; finite in `[-d.big_g, d.big_g]`; `d.l`, `d.g`, `d.h`: mean anomaly, periapsis argument, and node longitude in rad; any finite values; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained. Fails when: An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails.

## Find local distance, speed, and direction

### `flight_path_angle`
**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.
**Call:** `call orbit_flight_path_angle(e, nu, out, status, detail)` Inputs: `e`: dimensionless eccentricity; finite and at least zero; `nu`: true anomaly in rad; any finite value. Result: Flight-path angle in rad; positive for motion away from the centre. Fails when: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.
### `radius_at_true`
**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.
**Call:** `call orbit_radius_at_true(p, e, nu, out, status, detail)` Inputs: `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `nu`: true anomaly in rad; any finite value. Result: Radius in `L`, measured from the centre rather than the surface. Fails when: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.
### `speed_at_true`
**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.
**Call:** `call orbit_speed_at_true(p, e, nu, mu, out, status, detail)` Inputs: `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `nu`: true anomaly in rad; any finite value; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: Speed in `L/t`. Fails when: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.
### `true_at_radius`
**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.
**Call:** `call orbit_true_at_radius(p, e, r, out, status, detail)` Inputs: `p`: semi-latus rectum in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite and at least zero; `r`: required radius in `L`; finite and greater than zero. Result: Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing. Fails when: An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite.

## Convert equinoctial longitudes

### `mean_longitude_from_true`
**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.
**Call:** `call orbit_mean_longitude_from_true(f, g, true_longitude, out, status, detail)` Inputs: `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`; `true_longitude`: true longitude in rad; any finite value. Result: Mean longitude in `[0, 2 pi)` rad. Fails when: A shape coordinate or longitude is not finite, or the shape is not elliptic.
### `eccentric_longitude_from_mean`
**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.
**Call:** `call orbit_eccentric_longitude_from_mean(f, g, mean_longitude, out, status, detail)` Inputs: `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`; `mean_longitude`: mean longitude in rad; any finite value. Result: Eccentric longitude in `[0, 2 pi)` rad. Fails when: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.
### `true_longitude_from_mean`
**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.
**Call:** `call orbit_true_longitude_from_mean(f, g, mean_longitude, out, status, detail)` Inputs: `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`; `mean_longitude`: mean longitude in rad; any finite value. Result: True longitude in `[0, 2 pi)` rad. Fails when: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

## Plan travel between two positions

### `lambert`
**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.
**Call:** `call orbit_lambert(r1, r2, tof, mu, direction, out, status, detail)` Inputs: `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `tof`: travel time in `t`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit. Result: `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. Fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish.
### `lambert_multi`
**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.
**Call:** `call orbit_lambert_multi(r1, r2, tof, mu, direction, revs, right_branch, out, status, detail)` Inputs: `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `tof`: travel time in `t`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit; `revs`: number of full revolutions; integer in `[0, 4294967295]`, dimensionless; `right_branch`: Boolean; `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0`. Result: `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. Fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable.
### `lambert_izzo`
**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.
**Call:** `call orbit_lambert_izzo(r1, r2, tof, mu, direction, out, status, detail)` Inputs: `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `tof`: travel time in `t`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit. Result: `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. Fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite.
### `lambert_izzo_multi`
**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.
**Call:** `call orbit_lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch, out, status, detail)` Inputs: `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `tof`: travel time in `t`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit; `revs`: number of full revolutions; integer in `[0, 65535]`, dimensionless; `right_branch`: Boolean; `true` selects the root with larger `x`, `false` the other; ignored when `revs = 0`. Larger `x` is the low universal-variable branch, so this flag is the opposite of `lambert_multi`. Result: `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. Fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. It also fails if `revs` is above 65535 or travel time is below the minimum.
### `lambert_min_energy`
**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.
**Call:** `call orbit_lambert_min_energy(r1, r2, mu, direction, out, status, detail)` Inputs: `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit. Result: A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`. Fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.
### `lambert_parabolic_time`
**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.
**Call:** `call orbit_lambert_parabolic_time(r1, r2, mu, direction, out, status, detail)` Inputs: `r1`: starting position vector in `L`; three finite parts and a nonzero vector; `r2`: ending position vector in `L`; three finite parts and a nonzero vector; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit. Result: Parabolic transfer time in `t`. Fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

## Plan burns

### `cw_state_transition`
**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.
**Call:** `call orbit_cw_state_transition(n, t, m, status)` Inputs: `n`: mean motion of the target in rad/s; finite and greater than zero; `t`: elapsed time in s; finite, may be negative. Result: A 6 by 6 matrix of numbers, row by row. Fails when: `n` or `t` breaks the limits above, or an entry is not finite.
### `cw_propagate`
**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.
**Call:** `call orbit_cw_propagate(state, n, t, out, status)` Inputs: `r0`: start position in `L`; three finite numbers; `v0`: start velocity in `L/t`; three finite numbers; `n`: mean motion of the target in rad/s; finite and greater than zero; `t`: elapsed time in s; finite, may be negative. Result: The position in `L` and the velocity in `L/t` at time `t`. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `cw_two_impulse`
**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.
**Call:** `call orbit_cw_two_impulse(state, n, tof, out, status)` Inputs: `r0`: start position in `L`; three finite numbers; `v0`: start velocity in `L/t`; three finite numbers; `n`: mean motion of the target in rad/s; finite and greater than zero; `tof`: flight time in s; finite and greater than zero. Result: Two burns, each three numbers in `L/t`: the first at the start and the second at arrival. Fails when: An input breaks the limits above, the flight time is at a singular time (the function returns an error, not a very large number), or a calculated value is not finite.
### `hill_drift_per_orbit`
**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.
**Call:** `call orbit_hill_drift_per_orbit(da, value, status)` Inputs: `da`: difference in semi-major axis in `L`; finite. Result: The along-track drift per orbit in `L`; negative means the chaser falls behind. Fails when: `da` is not finite, or the result is not finite.
### `hill_drift_rate`
**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.
**Call:** `call orbit_hill_drift_rate(n, da, value, status)` Inputs: `n`: mean motion of the target in rad/s; finite and greater than zero; `da`: difference in semi-major axis in `L`; finite. Result: The along-track speed in `L/t`. Fails when: An input breaks the limits above, or the result is not finite.
### `edelbaum_delta_v`
**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.
**Call:** `call orbit_edelbaum_delta_v(v0, vf, di, value, status)` Inputs: `v0`: speed on the start circular orbit in `L/t`; finite and greater than zero; `vf`: speed on the final circular orbit in `L/t`; finite and greater than zero; `di`: inclination change in rad; finite, from 0 to 2. Result: The total speed change in `L/t`. Fails when: An input breaks the limits above, or the result is not finite.
### `edelbaum_start_yaw`
**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.
**Call:** `call orbit_edelbaum_start_yaw(v0, vf, di, value, status)` Inputs: `v0`: speed on the start circular orbit in `L/t`; finite and greater than zero; `vf`: speed on the final circular orbit in `L/t`; finite and greater than zero; `di`: inclination change in rad; finite, from 0 to 2. Result: The yaw angle in rad. Fails when: An input breaks the limits above, or the result is not finite.
### `constant_acceleration_time`
**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.
**Call:** `call orbit_constant_acceleration_time(dv, a, value, status)` Inputs: `dv`: speed change in `L/t`; finite and at least zero; `a`: acceleration in `L/t^2`; finite and greater than zero. Result: The time in s when `dv` is in `L/s`. Fails when: An input breaks the limits above, or the result is not finite.
### `oberth_excess_speed`
**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.
**Call:** `call orbit_oberth_excess_speed(v_inf, dv, rp, mu, value, status)` Inputs: `v_inf`: speed far away before the burn in `L/t`; finite and at least zero; `dv`: burn along the velocity in `L/t`; finite, negative for a braking burn; `rp`: radius of the lowest point in `L`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: The speed far away after the burn in `L/t`. Fails when: An input breaks the limits above, the path stays closed after the burn, or the result is not finite.
### `ground_track_shift`
**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.
**Call:** `call orbit_ground_track_shift(period, omega, value, status)` Inputs: `period`: orbit period in s; finite and greater than zero; `omega`: rotation rate of the planet in rad/s; finite. Result: The shift in rad; west is negative. Fails when: An input breaks the limits above, or the result is not finite.
### `repeat_ground_track_semi_major_axis`
**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.
**Call:** `call orbit_repeat_ground_track_semi_major_axis(revs, days, omega, mu, value, status)` Inputs: `revs`: orbits in one repeat cycle; integer in `[1, 4294967295]`; `days`: planet turns in one repeat cycle; integer in `[1, 4294967295]`; `omega`: rotation rate of the planet in rad/s; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: The semi-major axis in `L`. Fails when: An input breaks the limits above, or the result is not finite.
### `hohmann`
**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.
**Call:** `call orbit_hohmann(r1, r2, mu, out, status, detail)` Inputs: `r1`: starting circular radius in `L`; finite and greater than zero; `r2`: ending circular radius in `L`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `bielliptic`
**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.
**Call:** `call orbit_bielliptic(r1, rb, r2, mu, out, status, detail)` Inputs: `r1`: starting circular radius in `L`; finite and greater than zero; `rb`: intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`; `r2`: ending circular radius in `L`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `plane_change`
**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.
**Call:** `call orbit_plane_change(v, angle, out, status, detail)` Inputs: `v`: speed before and after the turn in `L/t`; finite and at least zero; `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`. Result: Nonnegative delta-v magnitude in `L/t`. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `combined_plane_change`
**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.
**Call:** `call orbit_combined_plane_change(v1, v2, angle, out, status, detail)` Inputs: `v1`: speed before the burn in `L/t`; finite and at least zero; `v2`: speed after the burn in `L/t`; finite and at least zero; `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`. Result: Nonnegative delta-v magnitude in `L/t`. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `departure_delta_v`
**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.
**Call:** `call orbit_departure_delta_v(r, v_inf, mu, out, status, detail)` Inputs: `r`: starting circular radius in `L`; finite and greater than zero; `v_inf`: speed remaining far from the central body in `L/t`; finite and at least zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: Departure delta-v magnitude in `L/t`. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `phasing`
**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.
**Call:** `call orbit_phasing(r, phase, revs, mu, out, status, detail)` Inputs: `r`: circular radius in `L`; finite and greater than zero; `phase`: target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period; `revs`: temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`. Fails when: An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite.
### `rendezvous_phase_angle`
**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.
**Call:** `call orbit_rendezvous_phase_angle(r1, r2, mu, out, status, detail)` Inputs: `r1`: starting circular radius in `L`; finite and greater than zero; `r2`: target circular radius in `L`; finite and greater than zero; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: Target lead angle in rad, without wrapping; a negative value means the target is behind. Fails when: An input breaks the limits above, or a calculated value is not finite.

## Read two-line element sets

These functions exist in Rust only for now. Language pages do not list them.

### `sgp4_init`
**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.
**Call:** `call orbit_sgp4_init(tle, gravity, out, status, detail)` Result: An immutable `Sgp4` model for TEME position in km and velocity in km/s. Fails when: Eccentricity is outside [0, 1), mean motion is not positive and finite, another used input is invalid, or the recovered period is 225 minutes or more. Deep-space orbits return `Sgp4Error::DeepSpaceNotSupported`.
### `sgp4_propagate`
**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.
**Call:** `call orbit_sgp4_propagate(model, minutes, out, status, detail)` Result: `State<f64>` in the TEME frame of date, with position in km and velocity in km/s. The supported recovered period is below 225 minutes. Fails when: The time is nonfinite, the propagated eccentricity is invalid, the satellite has decayed, or the numerical solution fails. Errors return no state vector.
### `tle_checksum`
**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.
**Call:** `call orbit_tle_checksum(line, out, status, detail)` Inputs: `line`: the first 68 characters of the line, as text. Result: A digit from 0 to 9: the sum of all digits plus one for each minus sign, modulo 10. Letters, spaces, periods and plus signs count zero. Fails when: It never fails.
### `parse_tle`
**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.
**Call:** `call orbit_parse_tle(line1, line2, out, status, detail)` Inputs: `line1`: line 1, 69 ASCII characters with a correct check digit; `line2`: line 2, 69 ASCII characters with a correct check digit and the same satellite number. Result: The fields in the units of the file: angles in degrees, mean motion in rev/day, drag term `bstar` in 1/earth radii, and the epoch as a four-digit year and a day of the year with fraction. Fails when: A line has the wrong length, line number or check digit, or a field is not a number or is outside its limits. The error names the first bad field.

## Estimate the effect of a central body bulge

### `j2_rates`
**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.
**Call:** `call orbit_j2_rates(a, e, i, mu, j2, r_eq, out, status, detail)` Inputs: `a`: semi-major axis in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite in `[0, 1)`; `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. Result: `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion. Fails when: An input breaks the limits above, or a calculated value is not finite.
### `sun_synchronous_inclination`
**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.
**Call:** `call orbit_sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq, out, status, detail)` Inputs: `a`: semi-major axis in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite in `[0, 1)`; `raan_dot`: desired node longitude rate in `rad/t`; any finite value; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. Result: Inclination in `[0, pi]` rad. Fails when: An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite.
### `nodal_period`
**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.
**Call:** `call orbit_nodal_period(a, e, i, mu, j2, r_eq, out, status, detail)` Inputs: `a`: semi-major axis in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite in `[0, 1)`; `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. Result: Node-to-node period in `t`. Fails when: An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite.
### `apsidal_period`
**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.
**Call:** `call orbit_apsidal_period(a, e, i, mu, j2, r_eq, out, status, detail)` Inputs: `a`: semi-major axis in `L`; finite and greater than zero; `e`: dimensionless eccentricity; finite in `[0, 1)`; `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. Result: Periapsis rotation period in `t`, using the magnitude of its rate. Fails when: An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite.
### `sun_synchronous_semi_major_axis`
**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.
**Call:** `call orbit_sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq, out, status, detail)` Inputs: `e`: dimensionless eccentricity; finite in `[0, 1)`; `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound; `raan_dot`: desired node longitude rate in `rad/t`; any finite value; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero; `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign; `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero. Result: Semi-major axis in `L`. Fails when: An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite.

## Universal-motion helper functions

### `stumpff_c2`
**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
**Call:** `call orbit_stumpff_c2(psi, out, status, detail)` Inputs: `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value. Result: Dimensionless helper value; at zero the value is one half. Fails when: The input is not finite or the result overflows the selected float type.
### `stumpff_c3`
**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.
**Call:** `call orbit_stumpff_c3(psi, out, status, detail)` Inputs: `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value. Result: Dimensionless helper value; at zero the value is one sixth. Fails when: The input is not finite or the result overflows the selected float type.

## Three-body problem and uncertainty

The three-body calls work in units where the two large bodies are 1 apart and turn once in 2 pi. The covariance calls carry a 6 by 6 matrix as an array of 36 numbers, row by row.

### `cr3bp_mass_ratio`
**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.
**Call:** `call orbit_cr3bp_mass_ratio(m1, m2, value, status, detail)` Inputs: `m1`: mass of the larger body in any one unit; finite and greater than zero; `m2`: mass of the smaller body in the same unit; finite, greater than zero and at most `m1`. Result: The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`. Fails when: `m1` or `m2` breaks the limits above.
### `cr3bp_angular_rate`
**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.
**Call:** `call orbit_cr3bp_angular_rate(mu_total, a, value, status, detail)` Inputs: `mu_total`: summed gravity strength in `m^3/s^2`; finite and greater than zero; `a`: distance between the bodies in m; finite and greater than zero. Result: The angular rate in rad/s. Fails when: An input breaks the limits above, or the result is not finite.
### `cr3bp_time_to_si`
**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.
**Call:** `call orbit_cr3bp_time_to_si(t, n, value, status, detail)` Inputs: `t`: time in three-body units; finite; `n`: angular rate in rad/s; finite and greater than zero. Result: The time in s. Fails when: An input breaks the limits above, or the result is not finite.
### `cr3bp_time_from_si`
**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.
**Call:** `call orbit_cr3bp_time_from_si(t, n, value, status, detail)` Inputs: `t`: time in s; finite; `n`: angular rate in rad/s; finite and greater than zero. Result: The time in three-body units. Fails when: An input breaks the limits above, or the result is not finite.
### `lagrange_points`
**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.
**Call:** `call orbit_lagrange_points(m, out, status, detail)` Inputs: `m`: mass ratio; finite, greater than zero and at most 1/2. Result: The five points `l1` to `l5`, each as `[x, y, z]` in distance units. The result is a `type(orbit_lagrange)` with the points `l1` to `l5`, each as three numbers. Fails when: `m` breaks the limits above, or the search does not converge in 200 steps.
### `cr3bp_to_si`
**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.
**Call:** `call orbit_cr3bp_to_si(state, a, n, out, status, detail)` Inputs: `state`: position and velocity in three-body units; finite numbers; `a`: distance between the bodies in m; finite and greater than zero; `n`: angular rate in rad/s; finite and greater than zero. Result: The state in m and m/s. Fails when: An input breaks the limits above, or a value is not finite.
### `cr3bp_from_si`
**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.
**Call:** `call orbit_cr3bp_from_si(state, a, n, out, status, detail)` Inputs: `state`: position in m and velocity in m/s; finite numbers; `a`: distance between the bodies in m; finite and greater than zero; `n`: angular rate in rad/s; finite and greater than zero. Result: The state in three-body units. Fails when: An input breaks the limits above, or a value is not finite.
### `cr3bp_acceleration`
**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.
**Call:** `call orbit_cr3bp_acceleration(r, v, m, out, status, detail)` Inputs: `r`: position in distance units; three finite numbers, not at a body; `v`: velocity in the rotating frame; three finite numbers; `m`: mass ratio; finite, greater than zero and at most 1/2. Result: The acceleration `[ax, ay, az]` in the same units. The result is a `type(orbit_vector)`; read it as `out%v`. Fails when: An input breaks the limits above, or a value is not finite.
### `jacobi_constant`
**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.
**Call:** `call orbit_jacobi_constant(r, v, m, value, status, detail)` Inputs: `r`: position in distance units; three finite numbers, not at a body; `v`: velocity in the rotating frame; three finite numbers; `m`: mass ratio; finite, greater than zero and at most 1/2. Result: The Jacobi constant, a number without unit. Fails when: An input breaks the limits above, or a value is not finite.
### `state_transition_matrix`
**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.
**Call:** `call orbit_state_transition_matrix(state, dt, mu, out, status, detail)` Inputs: `state`: position in `L` and velocity in `L/t`; finite, position not zero; `dt`: time step in `t`; finite, may be negative; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: A 6 by 6 matrix of numbers, row by row. The result is `real(dp) :: out(36)`, row by row: entry `(i, j)` counted from 0 is `out(6*i + j + 1)`. Fails when: An input breaks the limits above, or the propagation or an entry is not finite.
### `propagate_covariance`
**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.
**Call:** `call orbit_propagate_covariance(state, cov, dt, mu, out, status, detail)` Inputs: `state`: position in `L` and velocity in `L/t`; finite, position not zero; `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal; `dt`: time step in `t`; finite, may be negative; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: The 6 by 6 covariance after `dt`, symmetric to the last bit. `cov` and the result are `real(dp)` arrays of 36 numbers, row by row. Fails when: An input breaks the limits above, or an entry is not finite.
### `propagate_covariance_with_noise`
**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.
**Call:** `call orbit_propagate_covariance_with_noise(state, cov, noise, dt, mu, out, status, detail)` Inputs: `state`: position in `L` and velocity in `L/t`; finite, position not zero; `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal; `noise`: 6 by 6 process noise to add; finite, symmetric, no negative diagonal; `dt`: time step in `t`; finite, may be negative; `mu`: gravity strength in `L^3/t^2`; finite and greater than zero. Result: The 6 by 6 covariance after `dt`, symmetric to the last bit. `cov`, `noise` and the result are `real(dp)` arrays of 36 numbers, row by row. Fails when: An input breaks the limits above, or an entry is not finite.

### Example: Lagrange points and a covariance

Run it from the `fortran/` folder: `fpm run --example three_body_example --link-flag "-L$PWD/../target/fortran/lib"`.

```fortran
program three_body_example
  use ricemath_orbit
  implicit none
  type(orbit_lagrange) :: points
  type(orbit_state) :: start
  real(dp) :: mass_ratio, jacobi, cov(36), later(36)
  integer :: status, i

  ! The Earth and the Moon: masses in kg.
  call orbit_cr3bp_mass_ratio(5.972e24_dp, 7.342e22_dp, mass_ratio, status)
  print '(a,f10.6)', 'mass ratio:', mass_ratio

  ! The five Lagrange points, then the Jacobi constant of a body at rest at L1.
  call orbit_lagrange_points(mass_ratio, points, status)
  print '(a,f10.6)', 'L1 x:', points%l1(1)
  call orbit_jacobi_constant(points%l1, [0.0_dp, 0.0_dp, 0.0_dp], mass_ratio, jacobi, status)
  print '(a,f10.6)', 'Jacobi constant at L1:', jacobi

  ! A covariance of 1e-6 on each position part and 1e-12 on each velocity part, after a quarter orbit.
  start = orbit_state([1.0_dp, 0.0_dp, 0.0_dp], [0.0_dp, 1.0_dp, 0.0_dp])
  cov = 0.0_dp
  do i = 0, 2
    cov(7 * i + 1) = 1.0e-6_dp
    cov(7 * (i + 3) + 1) = 1.0e-12_dp
  end do
  call orbit_propagate_covariance(start, cov, 1.5707963267948966_dp, 1.0_dp, later, status)
  print '(a,es12.4)', 'position variance x:', later(1)

  ! A bad input gives a status that is not zero.
  call orbit_cr3bp_mass_ratio(1.0_dp, 2.0_dp, mass_ratio, status)
  print '(a,a)', 'bad input: ', orbit_error_kind_name(status)
end program three_body_example
```

```text
mass ratio:  0.012145
L1 x:  0.836944
Jacobi constant at L1:  3.188287
position variance x:  8.3571E-06
bad input: invalid_input
```

## Vector helpers

### `add`
**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.
**Call:** `call orbit_add(a, b, out, status, detail)` Inputs: `a`, `b`: three-part vectors in the same frame and unit; no range checks. Result: Three-part sum in the input unit. Fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
### `sub`
**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.
**Call:** `call orbit_sub(a, b, out, status, detail)` Inputs: `a`, `b`: three-part vectors in the same frame and unit; no range checks. Result: Three-part difference in the input unit. Fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
### `scale`
**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.
**Call:** `call orbit_scale(s, a, out, status, detail)` Inputs: `s`: multiplier; any float value, with the unit needed for the calculation; `a`: three-part vector; any float parts in a common unit. Result: A vector whose unit is the product of the input units. Fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
### `dot`
**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.
**Call:** `call orbit_dot(a, b, out, status, detail)` Inputs: `a`, `b`: three-part vectors in the same frame; no range checks. Result: One number with the product of the input units. Fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
### `cross`
**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.
**Call:** `call orbit_cross(a, b, out, status, detail)` Inputs: `a`, `b`: three-part vectors in the same frame; no range checks. Result: A perpendicular vector with the product of the input units. Fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
### `norm`
**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.
**Call:** `call orbit_norm(a, out, status, detail)` Inputs: `a`: three-part vector with a common unit; no range checks. Result: Nonnegative vector length in the input unit for finite inputs. Fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

## Float methods

Call these methods through the public `Float` trait.
They operate on `f32` and `f64` without an orbit input check.
Unless stated otherwise, a result has the same float type as `self`.

Not in this language: to_f64, abs, min, max, copysign, round, sqrt, cbrt, hypot, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, atanh, is_nan, is_finite

These functions are not in the C library, so this language cannot call them yet.



## Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

<<<<<<< HEAD
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_batch, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, eccentric_from_mean_batch, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, stumpff_c2_batch, true_from_mean_batch
=======
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u
>>>>>>> origin/dev-001

## Release notes

- 0.1.0: first release of the Fortran module. It has one procedure for each function of the C library,
  in double and single precision, with the TLE and SGP4 functions.

Source: https://github.com/ricemath/ricemath-orbit/tree/main/fortran

## Technical notes

### Tests

The gate runs the example `three_body_example` and checks each output line against this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
