# ricemathorbit

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

`ricemathorbit` is an R package. You do not need to know Rust or C to use it.
The source folder is at https://github.com/ricemath/ricemath-orbit/tree/main/r.

## Install

You need R 4.0 or later, a C compiler, and the testthat package if you want to run the tests.
The package calls the C library of ricemath-orbit, so first build that library with Rust.
Run these commands in a copy of the repository:

```sh
cargo build --release -p ricemath-orbit-capi
cp capi/include/ricemath_orbit.h r/src/
RICEMATH_ORBIT_LIBDIR=$PWD/target/release R CMD INSTALL r
```

Then load the package:

```r
library(ricemathorbit)
```

Some function names (`scale`, `norm`, `sub`, `add`, `dot`, `cross`) are close to names in base R.
After `library(ricemathorbit)`, `scale` and `norm` hide the base R functions of the same name.
Write `ricemathorbit::norm(x)` when you want to be sure.

## Quick start

This program calculates a Hohmann transfer (a two-burn move between two circular orbits) from a radius of 7000 km to a radius of 42164 km.
It also propagates (moves forward in time) a circular orbit by a quarter period, with radius 1 and `mu` = 1.

```r
library(ricemathorbit)

transfer <- hohmann(7000, 42164, 398600.4418)
cat(sprintf("dv1 = %.4f km/s\n", transfer[["dv1"]]))
cat(sprintf("dv2 = %.4f km/s\n", transfer[["dv2"]]))
cat(sprintf("tof = %.1f s\n", transfer[["tof"]]))

state <- propagate(list(r = c(1, 0, 0), v = c(0, 1, 0)), pi / 2, 1)
cat(sprintf("y = %.6f, vx = %.6f\n", state$r[2], state$v[1]))
```

The example prints:

```text
dv1 = 2.3368 km/s
dv2 = 1.4339 km/s
tof = 19178.2 s
y = 1.000000, vx = -1.000000
```

## Errors

A failed call stops with an R error of class `ricemath_orbit_error`.
You can catch it with `tryCatch`, and your R session goes on.
This program gives an eccentricity that is too large for an ellipse, and reads the error:

```r
library(ricemathorbit)

tryCatch(
  eccentric_from_mean(1.0, 1.5),
  ricemath_orbit_error = function(error) {
    cat(error$kind_name, error$position, error$field, "\n")
    cat(error$reason, "\n")
  }
)
```

```text
invalid_input 1 e 
must be finite, at least 0 and less than 1 
```

The error has these fields:

- `status`: the status number of the C library.
- `kind` and `kind_name`: the kind of the error, for example `1` and `invalid_input`.
  The other kinds are `no_value`, `no_convergence`, `null_pointer`, `panic` and `unknown_error`.
- `position`: the zero-based number of the argument, or `NA`.
- `field`: the name of the argument or field, or an empty text.
- `reason`: a short text.
- `expected`, `found`, `index`, `expected_value` and `found_value`: extra numbers, or `NA` when the library gives none.

If you give the wrong type or length (for example text instead of a number), R stops with an ordinary error before the calculation starts.
`error_kind(code)` and `error_kind_name(code)` turn a status number into its kind.
`orbit_version()` gives the version text of the C library.

## Number types

Give numbers as R numbers. Whole numbers are fine.
A function with the ending `_f32` rounds each number to a 32-bit float, and still returns R numbers.
A vector is a number vector of length 3.
A set of elements (classical, equinoctial or Delaunay) is a named list or a named number vector, with the field names given for each function.
A state is a list with `r` and `v`, each a vector of length 3.
`revs` must be a whole number from 0 to 4294967295.
`right_branch` is `TRUE`, `FALSE`, `1` or `0`.
`direction` is `"prograde"`, `"retrograde"`, `0` or `1`.

A function returns a number, a vector of 3 numbers, a named number vector, or a named list.
`hohmann` and `phasing` give `dv1`, `dv2` and `tof`.
`bielliptic` gives `dv1`, `dv2`, `dv3` and `tof`.
`lambert` and the functions like it give a list with `v1` and `v2`.

## Two-line elements

`tle_checksum(line)` returns the check digit of an ASCII text line as an integer
from 0 to 9. Pass the first 68 characters to calculate the stored digit of a TLE.
`parse_tle(line1, line2)` reads two complete 69-character lines, including their
check digits. It returns a named list with all C TLE fields: `satnum`,
`classification`, `designator`, `epoch_year`, `epoch_day`, `ndot`, `nddot`,
`bstar`, `ephemeris_type`, `element_number`, `inclination`, `raan`, `eccentricity`,
`arg_perigee`, `mean_anomaly`, `mean_motion` and `rev_number`.
Angles are in degrees and mean motion is in revolutions per day.
The classification and eight-byte designator are text; the other fields are numbers.
Invalid lines raise `ricemath_orbit_error` with the native field and reason.

`sgp4_init(tle, gravity = 0)` initializes a near-Earth model from that named list.
Use gravity 0 for WGS-72 or 1 for WGS-84. The result has class `orbit_sgp4` and
holds the opaque C model in an external pointer. R frees the model when it is no
longer used. Use this object only in the R session that created it.
The initializer rejects deep-space orbits (recovered periods of 225 minutes or more)
and invalid gravity codes with `ricemath_orbit_error`.
The R package does not expose propagation of this model.

## Functions

Each function name is also its R name.
Units are in the inputs of each function: lengths in L, time in t, velocities in L/t, `mu` in L^3 / t^2, and angles in radians.

Not in this language: abs, acos, asin, asinh, atan, atan2, atanh, cbrt, copysign, cos, cosh, exp, exp_m1, hypot, is_finite, is_nan, ln, ln_1p, max, min, round, sin, sinh, sqrt, tan, tanh, to_f64

### true_from_eccentric

**In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

**R call:** `true_from_eccentric(eccentric_anomaly, e)`; the single-precision form is `true_from_eccentric_f32`.

**Inputs:**

- `eccentric_anomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** True anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### eccentric_from_true

**In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

**R call:** `eccentric_from_true(true_anomaly, e)`; the single-precision form is `eccentric_from_true_f32`.

**Inputs:**

- `true_anomaly`: true anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### mean_from_eccentric

**In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

**R call:** `mean_from_eccentric(eccentric_anomaly, e)`; the single-precision form is `mean_from_eccentric_f32`.

**Inputs:**

- `eccentric_anomaly`: eccentric anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Elliptic mean anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### true_from_hyperbolic

**In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

**R call:** `true_from_hyperbolic(hyperbolic_anomaly, e)`; the single-precision form is `true_from_hyperbolic_f32`.

**Inputs:**

- `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### hyperbolic_from_true

**In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

**R call:** `hyperbolic_from_true(true_anomaly, e)`; the single-precision form is `hyperbolic_from_true_f32`.

**Inputs:**

- `true_anomaly`: true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted.

### mean_from_hyperbolic

**In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

**R call:** `mean_from_hyperbolic(hyperbolic_anomaly, e)`; the single-precision form is `mean_from_hyperbolic_f32`.

**Inputs:**

- `hyperbolic_anomaly`: dimensionless hyperbolic anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic mean anomaly.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### eccentric_from_mean

**In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

**R call:** `eccentric_from_mean(mean_anomaly, e)`; the single-precision form is `eccentric_from_mean_f32`.

**Inputs:**

- `mean_anomaly`: elliptic mean anomaly in rad; any finite value.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.

**Result:** Eccentric anomaly in rad, with full turns retained.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### hyperbolic_from_mean

**In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

**R call:** `hyperbolic_from_mean(mean_anomaly, e)`; the single-precision form is `hyperbolic_from_mean_f32`.

**Inputs:**

- `mean_anomaly`: dimensionless hyperbolic mean anomaly; any finite value.
- `e`: dimensionless eccentricity; finite and greater than one.

**Result:** Dimensionless hyperbolic anomaly.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### true_from_parabolic_mean

**In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

**R call:** `true_from_parabolic_mean(mean_anomaly)`; the single-precision form is `true_from_parabolic_mean_f32`.

**Inputs:**

- `mean_anomaly`: dimensionless parabolic mean anomaly from Barker's equation; any finite value.

**Result:** True anomaly in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### parabolic_mean_from_true

**In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

**R call:** `parabolic_mean_from_true(true_anomaly)`; the single-precision form is `parabolic_mean_from_true_f32`.

**Inputs:**

- `true_anomaly`: true anomaly, with magnitude less than mathematical pi in rad; any finite value.

**Result:** Dimensionless parabolic mean anomaly.

**It fails when:** The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside.

### true_from_mean

**In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

**R call:** `true_from_mean(mean_anomaly, e)`; the single-precision form is `true_from_mean_f32`.

**Inputs:**

- `mean_anomaly`: finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola.
- `e`: dimensionless eccentricity; finite and at least zero.

**Result:** True anomaly in rad; full turns are retained for an ellipse.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### stumpff_c2

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**R call:** `stumpff_c2(psi)`; the single-precision form is `stumpff_c2_f32`.

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one half.

**It fails when:** The input is not finite or the result overflows the selected float type.

### stumpff_c3

**In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

**R call:** `stumpff_c3(psi)`; the single-precision form is `stumpff_c3_f32`.

**Inputs:**

- `psi`: dimensionless universal-variable argument `alpha * chi^2`; any finite value.

**Result:** Dimensionless helper value; at zero the value is one sixth.

**It fails when:** The input is not finite or the result overflows the selected float type.

### classical_to_state

**In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

**R call:** `classical_to_state(elements, mu)`; the single-precision form is `classical_to_state_f32`.

**Inputs:**

- `elements`: classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite.

### state_to_classical

**In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

**R call:** `state_to_classical(state, mu)`; the single-precision form is `state_to_classical_f32`.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Classical elements with the units and principal angle ranges above.

**It fails when:** An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite.

### equinoctial_to_state

**In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

**R call:** `equinoctial_to_state(elements, mu)`; the single-precision form is `equinoctial_to_state_f32`.

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`.

**It fails when:** An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite.

### state_to_equinoctial

**In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

**R call:** `state_to_equinoctial(state, mu)`; the single-precision form is `state_to_equinoctial_f32`.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad.

**It fails when:** An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite.

### classical_to_equinoctial

**In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

**R call:** `classical_to_equinoctial(elements)`; the single-precision form is `classical_to_equinoctial_f32`.

**Inputs:**

- `elements`: classical input, with the fields and limits above.

**Result:** Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### equinoctial_to_classical

**In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

**R call:** `equinoctial_to_classical(elements)`; the single-precision form is `equinoctial_to_classical_f32`.

**Inputs:**

- `elements`: equinoctial input, with the fields and limits above.

**Result:** Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### propagate

**In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

**R call:** `propagate(state, dt, mu)`; the single-precision form is `propagate_f32`.

**Inputs:**

- `state`: state input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A state with position in `L` and velocity in `L/t`, in the input frame.

**It fails when:** An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails.

### j2_rates

**In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

**R call:** `j2_rates(a, e, i, mu, j2, r_eq)`; the single-precision form is `j2_rates_f32`.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### hohmann

**In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

**R call:** `hohmann(r1, r2, mu)`; the single-precision form is `hohmann_f32`.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### bielliptic

**In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

**R call:** `bielliptic(r1, rb, r2, mu)`; the single-precision form is `bielliptic_f32`.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `rb`: intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`.
- `r2`: ending circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### plane_change

**In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

**R call:** `plane_change(v, angle)`; the single-precision form is `plane_change_f32`.

**Inputs:**

- `v`: speed before and after the turn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### combined_plane_change

**In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

**R call:** `combined_plane_change(v1, v2, angle)`; the single-precision form is `combined_plane_change_f32`.

**Inputs:**

- `v1`: speed before the burn in `L/t`; finite and at least zero.
- `v2`: speed after the burn in `L/t`; finite and at least zero.
- `angle`: angle between the old and new velocity directions in rad; finite in `[0, pi]`.

**Result:** Nonnegative delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### universal_anomaly

**In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

**R call:** `universal_anomaly(r0, rv0, alpha, dt, mu)`; the single-precision form is `universal_anomaly_f32`.

**Inputs:**

- `r0`: starting radius in `L`; finite and greater than zero.
- `rv0`: starting position dot velocity in `L^2/t`; any finite value.
- `alpha`: reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Universal anomaly `chi` in `sqrt(L)`.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### sun_synchronous_inclination

**In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

**R call:** `sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq)`; the single-precision form is `sun_synchronous_inclination_f32`.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `raan_dot`: desired node longitude rate in `rad/t`; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Inclination in `[0, pi]` rad.

**It fails when:** An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite.

### lambert

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

**R call:** `lambert(r1, r2, tof, mu, direction)`; the single-precision form is `lambert_f32`.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish.

### nodal_period

**In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

**R call:** `nodal_period(a, e, i, mu, j2, r_eq)`; the single-precision form is `nodal_period_f32`.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Node-to-node period in `t`.

**It fails when:** An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite.

### apsidal_period

**In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

**R call:** `apsidal_period(a, e, i, mu, j2, r_eq)`; the single-precision form is `apsidal_period_f32`.

**Inputs:**

- `a`: semi-major axis in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Periapsis rotation period in `t`, using the magnitude of its rate.

**It fails when:** An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite.

### sun_synchronous_semi_major_axis

**In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

**R call:** `sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq)`; the single-precision form is `sun_synchronous_semi_major_axis_f32`.

**Inputs:**

- `e`: dimensionless eccentricity; finite in `[0, 1)`.
- `i`: inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound.
- `raan_dot`: desired node longitude rate in `rad/t`; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value, including zero and either sign.
- `r_eq`: equatorial radius of the central body in `L`; finite and greater than zero.

**Result:** Semi-major axis in `L`.

**It fails when:** An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite.

### time_of_flight

**In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

**R call:** `time_of_flight(p, e, nu1, nu2, mu)`; the single-precision form is `time_of_flight_f32`.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu1`: starting true anomaly in rad; any finite value.
- `nu2`: ending true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.

**It fails when:** An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite.

### true_at_time

**In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

**R call:** `true_at_time(p, e, nu0, dt, mu)`; the single-precision form is `true_at_time_f32`.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu0`: starting true anomaly in rad; any finite value.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** True anomaly in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails.

### departure_delta_v

**In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

**R call:** `departure_delta_v(r, v_inf, mu)`; the single-precision form is `departure_delta_v_f32`.

**Inputs:**

- `r`: starting circular radius in `L`; finite and greater than zero.
- `v_inf`: speed remaining far from the central body in `L/t`; finite and at least zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Departure delta-v magnitude in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### hill_drift_per_orbit

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

**R call:** `hill_drift_per_orbit(da)`; the single-precision form is `hill_drift_per_orbit_f32`.

**Inputs:**

- `da`: difference of semi-major axis, chaser minus target, in `L`; finite and not zero is allowed.

**Result:** Along-track drift per orbit in L (negative when the chaser is lower).

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### hill_drift_rate

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

**R call:** `hill_drift_rate(n, da)`; the single-precision form is `hill_drift_rate_f32`.

**Inputs:**

- `n`: mean motion of the target in rad/t; finite and greater than zero.
- `da`: difference of semi-major axis, chaser minus target, in `L`; finite.

**Result:** Along-track drift speed in L/t.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### edelbaum_delta_v

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

**R call:** `edelbaum_delta_v(v0, vf, di)`; the single-precision form is `edelbaum_delta_v_f32`.

**Inputs:**

- `v0`: start circular speed in `L/t`; finite and greater than zero.
- `vf`: end circular speed in `L/t`; finite and greater than zero.
- `di`: change of inclination in rad; finite.

**Result:** Total speed change in L/t.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### edelbaum_start_yaw

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

**R call:** `edelbaum_start_yaw(v0, vf, di)`; the single-precision form is `edelbaum_start_yaw_f32`.

**Inputs:**

- `v0`: start circular speed in `L/t`; finite and greater than zero.
- `vf`: end circular speed in `L/t`; finite and greater than zero.
- `di`: change of inclination in rad; finite.

**Result:** Start yaw angle in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### constant_acceleration_time

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

**R call:** `constant_acceleration_time(dv, a)`; the single-precision form is `constant_acceleration_time_f32`.

**Inputs:**

- `dv`: speed change in `L/t`; finite and greater than zero.
- `a`: acceleration in `L/t^2`; finite and greater than zero.

**Result:** Time in t.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### oberth_excess_speed

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

**R call:** `oberth_excess_speed(v_inf, dv, rp, mu)`; the single-precision form is `oberth_excess_speed_f32`.

**Inputs:**

- `v_inf`: excess speed before the burn in `L/t`; finite and not negative.
- `dv`: speed change of the burn in `L/t`; finite.
- `rp`: distance of the closest point in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Excess speed after the burn in L/t. A burn that leaves a bound orbit gives `RM_ORBIT_NO_VALUE`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### ground_track_shift

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

**R call:** `ground_track_shift(period, omega)`; the single-precision form is `ground_track_shift_f32`.

**Inputs:**

- `period`: orbit period in `t`; finite and greater than zero.
- `omega`: rotation rate of the central body in rad/t; finite.

**Result:** Shift of the track per orbit in rad.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### cw_state_transition

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

**R call:** `cw_state_transition(n, t)`; the single-precision form is `cw_state_transition_f32`.

**Inputs:**

- `n`: mean motion of the target in rad/t; finite and greater than zero.
- `t`: time in `t`; finite and not negative.

**Result:** A numeric vector of 36 numbers, row by row.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### cw_propagate

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

**R call:** `cw_propagate(state, n, t)`; the single-precision form is `cw_propagate_f32`.

**Inputs:**

- `state`: start position `r` in `L` and velocity `v` in `L/t` in the frame of the target.
- `n`: mean motion of the target in rad/t; finite and greater than zero.
- `t`: time in `t`; finite and not negative.

**Result:** A list with `r` and `v`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### cw_two_impulse

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

**R call:** `cw_two_impulse(state, n, tof)`; the single-precision form is `cw_two_impulse_f32`.

**Inputs:**

- `state`: start position `r` in `L` and velocity `v` in `L/t` in the frame of the target.
- `n`: mean motion of the target in rad/t; finite and greater than zero.
- `tof`: flight time in `t`; finite and greater than zero. A value near a multiple of half an orbit gives `RM_ORBIT_NO_VALUE`.

**Result:** A list with `r` and `v`: the first burn `r` and the second burn `v`, in `L/t`.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### repeat_ground_track_semi_major_axis

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

**R call:** `repeat_ground_track_semi_major_axis(revs, days, omega, mu)`; the single-precision form is `repeat_ground_track_semi_major_axis_f32`.

**Inputs:**

- `revs`: number of revolutions; greater than zero.
- `days`: number of days; greater than zero.
- `omega`: rotation rate of the central body in rad/t; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Semi-major axis in L.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### rendezvous_phase_angle

**In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

**R call:** `rendezvous_phase_angle(r1, r2, mu)`; the single-precision form is `rendezvous_phase_angle_f32`.

**Inputs:**

- `r1`: starting circular radius in `L`; finite and greater than zero.
- `r2`: target circular radius in `L`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Target lead angle in rad, without wrapping; a negative value means the target is behind.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### phasing

**In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

**R call:** `phasing(r, phase, revs, mu)`; the single-precision form is `phasing_f32`.

**Inputs:**

- `r`: circular radius in `L`; finite and greater than zero.
- `phase`: target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period.
- `revs`: temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`.

**It fails when:** An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite.

### flight_path_angle

**In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

**R call:** `flight_path_angle(e, nu)`; the single-precision form is `flight_path_angle_f32`.

**Inputs:**

- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Flight-path angle in rad; positive for motion away from the centre.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

### radius_at_true

**In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

**R call:** `radius_at_true(p, e, nu)`; the single-precision form is `radius_at_true_f32`.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.

**Result:** Radius in `L`, measured from the centre rather than the surface.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

### speed_at_true

**In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

**R call:** `speed_at_true(p, e, nu, mu)`; the single-precision form is `speed_at_true_f32`.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `nu`: true anomaly in rad; any finite value.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Speed in `L/t`.

**It fails when:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.

### true_at_radius

**In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

**R call:** `true_at_radius(p, e, r)`; the single-precision form is `true_at_radius_f32`.

**Inputs:**

- `p`: semi-latus rectum in `L`; finite and greater than zero.
- `e`: dimensionless eccentricity; finite and at least zero.
- `r`: required radius in `L`; finite and greater than zero.

**Result:** Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.

**It fails when:** An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite.

### mean_longitude_from_true

**In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

**R call:** `mean_longitude_from_true(f, g, true_longitude)`; the single-precision form is `mean_longitude_from_true_f32`.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `true_longitude`: true longitude in rad; any finite value.

**Result:** Mean longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, or the shape is not elliptic.

### eccentric_longitude_from_mean

**In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

**R call:** `eccentric_longitude_from_mean(f, g, mean_longitude)`; the single-precision form is `eccentric_longitude_from_mean_f32`.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `mean_longitude`: mean longitude in rad; any finite value.

**Result:** Eccentric longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

### true_longitude_from_mean

**In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

**R call:** `true_longitude_from_mean(f, g, mean_longitude)`; the single-precision form is `true_longitude_from_mean_f32`.

**Inputs:**

- `f`, `g`: dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`.
- `mean_longitude`: mean longitude in rad; any finite value.

**Result:** True longitude in `[0, 2 pi)` rad.

**It fails when:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.

### propagate_j2_secular

**In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

**R call:** `propagate_j2_secular(elements, dt, mu, j2, r_eq)`; the single-precision form is `propagate_j2_secular_f32`.

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `dt`: time step in `t`; finite, with either sign or zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `j2`: dimensionless bulge coefficient; any finite value.
- `r_eq`: central body equatorial radius in `L`; finite and greater than zero.

**Result:** Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad.

**It fails when:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.

### add

**In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

**R call:** `add(a, b)`; the single-precision form is `add_f32`.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part sum in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### sub

**In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

**R call:** `sub(a, b)`; the single-precision form is `sub_f32`.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame and unit; no range checks.

**Result:** Three-part difference in the input unit.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### scale

**In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

**R call:** `scale(s, a)`; the single-precision form is `scale_f32`.

**Inputs:**

- `s`: multiplier; any float value, with the unit needed for the calculation.
- `a`: three-part vector; any float parts in a common unit.

**Result:** A vector whose unit is the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### dot

**In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

**R call:** `dot(a, b)`; the single-precision form is `dot_f32`.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** One number with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### cross

**In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

**R call:** `cross(a, b)`; the single-precision form is `cross_f32`.

**Inputs:**

- `a`, `b`: three-part vectors in the same frame; no range checks.

**Result:** A perpendicular vector with the product of the input units.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### norm

**In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

**R call:** `norm(a)`; the single-precision form is `norm_f32`.

**Inputs:**

- `a`: three-part vector with a common unit; no range checks.

**Result:** Nonnegative vector length in the input unit for finite inputs.

**It fails when:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

### classical_to_delaunay

**In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

**R call:** `classical_to_delaunay(elements, mu)`; the single-precision form is `classical_to_delaunay_f32`.

**Inputs:**

- `elements`: elliptic classical input, with the fields and limits above.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained.

**It fails when:** An input breaks the limits above, or a calculated value is not finite.

### delaunay_to_classical

**In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

**R call:** `delaunay_to_classical(d, mu)`; the single-precision form is `delaunay_to_classical_f32`.

**Inputs:**

- `d.big_l`: first action in `L^2/t`; finite and positive.
- `d.big_g`: angular momentum action in `L^2/t`; finite in `(0, d.big_l]`.
- `d.big_h`: action along `z` in `L^2/t`; finite in `[-d.big_g, d.big_g]`.
- `d.l`, `d.g`, `d.h`: mean anomaly, periapsis argument, and node longitude in rad; any finite values.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained.

**It fails when:** An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails.

### lambert_multi

**In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

**R call:** `lambert_multi(r1, r2, tof, mu, direction, revs, right_branch)`; the single-precision form is `lambert_multi_f32`.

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

### lambert_izzo

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

**R call:** `lambert_izzo(r1, r2, tof, mu, direction)`; the single-precision form is `lambert_izzo_f32`.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `tof`: travel time in `t`; finite and greater than zero.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite.

### lambert_izzo_multi

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

**R call:** `lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch)`; the single-precision form is `lambert_izzo_multi_f32`.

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

### lambert_min_energy

**In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

**R call:** `lambert_min_energy(r1, r2, mu, direction)`; the single-precision form is `lambert_min_energy_f32`.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

### lambert_parabolic_time

**In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

**R call:** `lambert_parabolic_time(r1, r2, mu, direction)`; the single-precision form is `lambert_parabolic_time_f32`.

**Inputs:**

- `r1`: starting position vector in `L`; three finite parts and a nonzero vector.
- `r2`: ending position vector in `L`; three finite parts and a nonzero vector.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.
- `direction`: `Direction::Prograde` or `Direction::Retrograde`; no physical unit.

**Result:** Parabolic transfer time in `t`.

**It fails when:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.

### cr3bp_mass_ratio

**In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

**R call:** `cr3bp_mass_ratio(m1, m2)`; the single-precision form is `cr3bp_mass_ratio_f32`.

**Inputs:**

- `m1`: mass of the larger body in any one unit; finite and greater than zero.
- `m2`: mass of the smaller body in the same unit; finite, greater than zero and at most `m1`.

**Result:** The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** `m1` or `m2` breaks the limits above.

### cr3bp_acceleration

**In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

**R call:** `cr3bp_acceleration(r, v, m)`; the single-precision form is `cr3bp_acceleration_f32`.

**Inputs:**

- `r`: position in distance units; three finite numbers, not at a body.
- `v`: velocity in the rotating frame; three finite numbers.
- `m`: mass ratio; finite, greater than zero and at most 1/2.

**Result:** The acceleration `[ax, ay, az]` in the same units. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or a value is not finite.

### jacobi_constant

**In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

**R call:** `jacobi_constant(r, v, m)`; the single-precision form is `jacobi_constant_f32`.

**Inputs:**

- `r`: position in distance units; three finite numbers, not at a body.
- `v`: velocity in the rotating frame; three finite numbers.
- `m`: mass ratio; finite, greater than zero and at most 1/2.

**Result:** The Jacobi constant, a number without unit. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or a value is not finite.

### lagrange_points

**In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

**R call:** `lagrange_points(m)`; the single-precision form is `lagrange_points_f32`.

**Inputs:**

- `m`: mass ratio; finite, greater than zero and at most 1/2.

**Result:** The five points `l1` to `l5`, each as `[x, y, z]` in distance units. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** `m` breaks the limits above, or the search does not converge in 200 steps.

### cr3bp_angular_rate

**In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

**R call:** `cr3bp_angular_rate(mu_total, a)`; the single-precision form is `cr3bp_angular_rate_f32`.

**Inputs:**

- `mu_total`: summed gravity strength in `m^3/s^2`; finite and greater than zero.
- `a`: distance between the bodies in m; finite and greater than zero.

**Result:** The angular rate in rad/s. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or the result is not finite.

### cr3bp_to_si

**In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

**R call:** `cr3bp_to_si(state, a, n)`; the single-precision form is `cr3bp_to_si_f32`.

**Inputs:**

- `state`: position and velocity in three-body units; finite numbers.
- `a`: distance between the bodies in m; finite and greater than zero.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The state in m and m/s. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or a value is not finite.

### cr3bp_from_si

**In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

**R call:** `cr3bp_from_si(state, a, n)`; the single-precision form is `cr3bp_from_si_f32`.

**Inputs:**

- `state`: position in m and velocity in m/s; finite numbers.
- `a`: distance between the bodies in m; finite and greater than zero.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The state in three-body units. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or a value is not finite.

### cr3bp_time_to_si

**In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

**R call:** `cr3bp_time_to_si(t, n)`; the single-precision form is `cr3bp_time_to_si_f32`.

**Inputs:**

- `t`: time in three-body units; finite.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The time in s. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or the result is not finite.

### cr3bp_time_from_si

**In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

**R call:** `cr3bp_time_from_si(t, n)`; the single-precision form is `cr3bp_time_from_si_f32`.

**Inputs:**

- `t`: time in s; finite.
- `n`: angular rate in rad/s; finite and greater than zero.

**Result:** The time in three-body units. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or the result is not finite.

### state_transition_matrix

**In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

**R call:** `state_transition_matrix(state, dt, mu)`; the single-precision form is `state_transition_matrix_f32`.

**Inputs:**

- `state`: position in `L` and velocity in `L/t`; finite, position not zero.
- `dt`: time step in `t`; finite, may be negative.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** A 6 by 6 matrix of numbers, row by row. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or the propagation or an entry is not finite.

### propagate_covariance

**In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

**R call:** `propagate_covariance(state, cov, dt, mu)`; the single-precision form is `propagate_covariance_f32`.

**Inputs:**

- `state`: position in `L` and velocity in `L/t`; finite, position not zero.
- `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.
- `dt`: time step in `t`; finite, may be negative.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or an entry is not finite.

### propagate_covariance_with_noise

**In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

**R call:** `propagate_covariance_with_noise(state, cov, noise, dt, mu)`; the single-precision form is `propagate_covariance_with_noise_f32`.

**Inputs:**

- `state`: position in `L` and velocity in `L/t`; finite, position not zero.
- `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.
- `noise`: 6 by 6 process noise to add; finite, symmetric, no negative diagonal.
- `dt`: time step in `t`; finite, may be negative.
- `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

**Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. Pass a state as `list(r = c(x, y, z), v = c(vx, vy, vz))` and a matrix as `list(m = <36 numbers, row-major>)`. A result that is a state, a matrix or the five points is a named list of the same form (`l1` to `l5` for the points).

**It fails when:** An input breaks the limits above, or an entry is not finite.

## Numbers with an uncertainty

The calls above take plain numbers, and plain calls do not change. A function with a standard
deviation on an input has a second form of the same call: pass your own object in place of a plain
number. The object has the S3 class `uncertain`. You supply the functions `nominal(x)` and `std_dev(x)`,
and the operators `-`, `+` and `*` with a plain number. The package has no new `Imports` entry; it reads
`nominal` and `std_dev` only when a call finds an object of class `uncertain`.

Plain call and measured call, side by side:

```r
library(ricemathorbit)

nominal <- function(x) x$nominal
std_dev <- function(x) abs(x$slope)
Ops.uncertain <- function(e1, e2) {
  value <- function(x) if (inherits(x, "uncertain")) x$nominal else x
  slope <- function(x) if (inherits(x, "uncertain")) x$slope else 0
  sign <- if (.Generic == "-") -1 else 1
  if (.Generic == "*") {
    k <- if (inherits(e1, "uncertain")) e2 else e1
    u <- if (inherits(e1, "uncertain")) e1 else e2
    return(structure(list(nominal = u$nominal * k, slope = u$slope * k), class = "uncertain"))
  }
  structure(list(nominal = value(e1) + sign * value(e2),
                 slope = slope(e1) + sign * slope(e2)), class = "uncertain")
}

r1 <- structure(list(nominal = 6778, slope = 1), class = "uncertain")
plain <- hohmann(6778, 42164, 398600.4418)
measured <- hohmann(r1, 42164, 398600.4418)
cat(sprintf("plain dv1 %.6f\n", plain$dv1))
cat(sprintf("measured dv1 %.6f +- %.6f\n", nominal(measured$dv1), std_dev(measured$dv1)))
```

```text
plain dv1 2.397509
measured dv1 2.397509 +- 0.000280
```

- Each output is `value + sum(g[i] * (x[i] - nominal(x[i])))`, worked out with your operators; `g` is
  the derivative of that output with respect to input `i`. `value` has the bits of the plain result.
- A function with several outputs gives a list whose fields hold your objects. A field with no standard
  deviation is `NA`, and the attribute `unavailable` maps its name to the reason. If every output is
  lost, the call raises an error of class `ricemath_orbit_error` that names the output.
- If you supply a `covariance(a, b)` function, or the same object is passed twice, the package passes
  the correlation to the C library.
- An input within 2 standard deviations of a limit gives a warning of class `near_limit` that names the
  input; the result is complete. A negative, infinite or `NaN` standard deviation, or a bad nominal
  value, raises `ricemath_orbit_error` with the field name.
- The array functions (`lambert*`, `add`, `sub`, `scale`, `dot`, `cross`, `norm` and the functions that
  take a state) raise an error of class `ricemath_orbit_type_error` for a measured number.

The guide [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side, warnings, unavailable outputs and correlated inputs. Without uncertainty nothing changes: the plain calls above stay as they are.

## Accuracy

Each function returns the same bits as the Rust function.
The [validation report](https://github.com/ricemath/ricemath-orbit/blob/main/docs/validation-report.json)
compares functions of the Rust crate for `f64` and `f32` with reference values.
Each row has its own bound `k * eps * scale`. These numbers do not guarantee a global accuracy.

## Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

<<<<<<< HEAD
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_batch, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, eccentric_from_mean_batch, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, stumpff_c2_batch, true_from_mean_batch
=======
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u
>>>>>>> origin/dev-001

## Release notes

Newest first. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).

### R 0.1.1, 2026-12-16

- Use the new R package `ricemathorbit` to calculate two-body orbits from R.
- Each function of the C library has an R function, and an `_f32` form for single precision.
- A failed call raises an R error of class `ricemath_orbit_error`.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-orbit/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
