# ricemath-orbit, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

The C library has no formulas of its own. It calls the Rust crate `ricemath-orbit`, and each successful result has the same bits as the Rust result for the same inputs and float type. It stores no state and allocates no memory. The header also works in C++.

## Install

The C library is not in a package registry. Build it from a checkout of the repository. Run each command from the repository root. You need a Rust toolchain (version 1.85 or later) and a C compiler.

- **Supported language versions:** C99 and C++. It compiles with `-std=c99 -Wall -Wextra -Werror -pedantic`.
- **Supported platforms:** Linux is built and tested. A microcontroller build exists for the `thumbv7em-none-eabihf` target.
- **Version:** the library reports the version of the Rust core with `rm_orbit_version()`.

Build the static and shared libraries:

```sh
cargo build --release -p ricemath-orbit-capi
```

Then compile a C99 program against the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_orbit_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set the library search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_orbit_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller, install the `thumbv7em-none-eabihf` target and run:

```sh
cargo rustc --release -p ricemath-orbit-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

This makes `target/thumbv7em-none-eabihf/release/libricemath_orbit_capi.a`. The `no_std` static library has a panic handler that loops. Your firmware links this one Rust static library and gives its own startup code and linker settings.

The import line in your C file is:

```c
#include "ricemath_orbit.h"
```

The header is [capi/include/ricemath_orbit.h](https://github.com/ricemath/ricemath-orbit/blob/main/capi/include/ricemath_orbit.h).

## Prebuilt archives

Prebuilt C archives are on GitHub Releases: https://github.com/ricemath/ricemath-orbit/releases

Each archive is named `ricemath-orbit-capi-<version>-<target>.tar.gz`. On Windows, the archive is `ricemath-orbit-capi-<version>-<target>.zip`. An archive for a fixed processor level has the level at the end of the name: `ricemath-orbit-capi-<version>-<target>-<level>`.

The shared library finds its own name, not the build folder: on Linux it has the SONAME `libricemath_orbit_capi.so`, and on macOS its install name is `@rpath/libricemath_orbit_capi.dylib`. Link with `-lricemath_orbit_capi` and add the `lib` folder of the archive to the search path (for example with `-Wl,-rpath,<folder>/lib`), or install the library in a standard folder.

| Archive | Processor | Use |
| --- | --- | --- |
| `ricemath-orbit-capi-<version>-x86_64-unknown-linux-gnu` | any x86-64 | Normal, recommended |
| `ricemath-orbit-capi-<version>-aarch64-unknown-linux-gnu` | ARM64 | Normal, recommended |
| `ricemath-orbit-capi-<version>-x86_64-apple-darwin` | any x86-64 | Normal, recommended |
| `ricemath-orbit-capi-<version>-aarch64-apple-darwin` | ARM64 | Normal, recommended |
| `ricemath-orbit-capi-<version>-x86_64-pc-windows-msvc` | any x86-64 | Normal, recommended |
| `ricemath-orbit-capi-<version>-aarch64-pc-windows-msvc` | ARM64 | Normal, recommended |
| `ricemath-orbit-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | x86-64-v3 | Fixed level |
| `ricemath-orbit-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | x86-64-v4 | Fixed level |
| `ricemath-orbit-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | x86-64-v3 | Fixed level |
| `ricemath-orbit-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | x86-64-v4 | Fixed level |

Use the normal archive unless you need a fixed level. Every level build turns off fused multiply-add, so the results have the same bits as the normal archive. The release text says `built and not run` for a level archive that the build machine could not run.

A program that uses a level archive stops on a processor below that level. To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`: it lists `x86-64-v3 (supported, searched)` and `x86-64-v4 (supported, searched)` for the levels that the processor has.

Each archive has `include/ricemath_orbit.h`, the shared and static libraries in `lib/`, and the license files.

Download `SHA256SUMS.txt` with the archives. Then verify them:

```sh
sha256sum -c SHA256SUMS.txt
```

## Quick start

This program gets a result. It turns a mean anomaly (a time-like angle) into a true anomaly (a direction angle) for an oval orbit.

```c
#include "ricemath_orbit.h"
#include <stdio.h>

int main(void)
{
    double nu = 0.0;
    int32_t code = rm_orbit_true_from_mean(1.0, 0.3, &nu, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("true anomaly: %.15g rad\n", nu);
    return 0;
}
```

The program prints:

```text
true anomaly: 1.5937661331096 rad
```

This program shows an error. The eccentricity `e = 1.0` is not allowed for an oval path, so the call fails. The status code says which argument is wrong, and the detail struct names the field.

```c
#include "ricemath_orbit.h"
#include <stdio.h>

int main(void)
{
    double value = 0.0;
    rm_orbit_error_detail detail = {0};
    int32_t code = rm_orbit_eccentric_from_true(1.0, 1.0, &value, &detail);
    (void)printf("status %d, kind %s, argument %d, field %s\n", (int)code,
                 rm_orbit_error_kind_name(code), (int)(code / 256 - 1), detail.field);
    return 0;
}
```

The program prints:

```text
status 513, kind invalid_input, argument 1, field e
```

The larger program [capi/examples/example.c](https://github.com/ricemath/ricemath-orbit/blob/main/capi/examples/example.c) uses km and s with `mu = 398600.4418`, then a normalized Lambert transfer with `mu = 1`. It also shows an error detail. Build it with the commands above, using `capi/examples/example.c` in place of `prog.c`. It compiles against the static and the shared library, and each output matches this block.

<!-- expected output of capi/examples/example.c -->
```text
true_from_mean: 1.5937661331096
true_from_mean_f32: 1.59377
classical_to_state r: -5818.76144880401 -1323.08041215003 2284.33956674775
classical_to_state v: 0.533606787263951 -7.84531023708158 -2.56098622488421
propagate r: -4042.75364585115 -5293.92412003692 295.844913975469
propagate v: 5.03236900534016 -4.87663001958897 -3.75279597115437
hohmann: 2.3367957823862 1.43393145091793 19178.154205709
lambert v1: -0.509776860526508 1.2868613523315 0
lambert v2: -1.2868613523315 0.509776860526508 0
eccentric_from_true error: code=513 kind=1 name=invalid_input position=1 field=e
```

## Functions

The library has 55 mathematical functions. Each exists in two forms: `rm_orbit_<name>` uses `double`, and `rm_orbit_<name>_f32` uses `float`. The section of each function covers both forms. Click a name to go to its section. Four more functions read two-line element sets and predict a satellite. They have no `_f32` form.

| Function | In short |
|---|---|
| [`rm_orbit_true_from_eccentric`](#rm_orbit_true_from_eccentric) | Tells you where a body is on an oval path from its helper-circle angle. |
| [`rm_orbit_eccentric_from_true`](#rm_orbit_eccentric_from_true) | Finds the helper-circle angle for a known direction on an oval path. |
| [`rm_orbit_mean_from_eccentric`](#rm_orbit_mean_from_eccentric) | Turns an oval path location into a time coordinate. |
| [`rm_orbit_true_from_hyperbolic`](#rm_orbit_true_from_hyperbolic) | Tells you the direction to a body on an open escape path. |
| [`rm_orbit_hyperbolic_from_true`](#rm_orbit_hyperbolic_from_true) | Finds the helper coordinate for a known direction on an open escape path. |
| [`rm_orbit_mean_from_hyperbolic`](#rm_orbit_mean_from_hyperbolic) | Turns a location on an open escape path into a time coordinate. |
| [`rm_orbit_eccentric_from_mean`](#rm_orbit_eccentric_from_mean) | Finds the helper-circle angle after a known amount of progress around an oval path. |
| [`rm_orbit_hyperbolic_from_mean`](#rm_orbit_hyperbolic_from_mean) | Finds the helper coordinate after a known amount of progress along an open escape path. |
| [`rm_orbit_true_from_parabolic_mean`](#rm_orbit_true_from_parabolic_mean) | Tells you the direction to a body on the boundary between a bound orbit and escape. |
| [`rm_orbit_parabolic_mean_from_true`](#rm_orbit_parabolic_mean_from_true) | Finds the time coordinate at a known direction on a parabolic path. |
| [`rm_orbit_true_from_mean`](#rm_orbit_true_from_mean) | Tells you the direction to a body from its time coordinate. |
| [`rm_orbit_stumpff_c2`](#rm_orbit_stumpff_c2) | Calculates a helper value for a calculation of time and position that works for open and closed paths. |
| [`rm_orbit_stumpff_c3`](#rm_orbit_stumpff_c3) | Calculates a helper value for a calculation of time and position that works for open and closed paths. |
| [`rm_orbit_classical_to_state`](#rm_orbit_classical_to_state) | Gives position and velocity from six path coordinates. |
| [`rm_orbit_state_to_classical`](#rm_orbit_state_to_classical) | Finds the size, shape, and orientation of a path from position and velocity. |
| [`rm_orbit_equinoctial_to_state`](#rm_orbit_equinoctial_to_state) | Gives position and velocity from path coordinates that also work for circular or untilted orbits. |
| [`rm_orbit_state_to_equinoctial`](#rm_orbit_state_to_equinoctial) | Describes a measured path with coordinates that stay useful near a circle or an untilted plane. |
| [`rm_orbit_classical_to_equinoctial`](#rm_orbit_classical_to_equinoctial) | Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. |
| [`rm_orbit_equinoctial_to_classical`](#rm_orbit_equinoctial_to_classical) | Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. |
| [`rm_orbit_propagate`](#rm_orbit_propagate) | Tells you where a body will be and how fast it will move after a time step. |
| [`rm_orbit_sgp4_init`](#rm_orbit_sgp4_init) | Prepares an Earth satellite model from a parsed two-line element set. |
| [`rm_orbit_sgp4_propagate`](#rm_orbit_sgp4_propagate) | Predicts an Earth satellite's position and velocity from its prepared model. |
| [`rm_orbit_tle_checksum`](#rm_orbit_tle_checksum) | Gives the check digit of one line of a two-line element set. |
| [`rm_orbit_parse_tle`](#rm_orbit_parse_tle) | Reads the two lines of a two-line element set into named numbers. |
| [`rm_orbit_j2_rates`](#rm_orbit_j2_rates) | Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. |
| [`rm_orbit_hohmann`](#rm_orbit_hohmann) | Tells you the two velocity changes and travel time between circular paths in the same plane. |
| [`rm_orbit_bielliptic`](#rm_orbit_bielliptic) | Tells you the three velocity changes and travel time for a change through an intermediate high point. |
| [`rm_orbit_plane_change`](#rm_orbit_plane_change) | Tells you the velocity change needed to turn the direction of motion without a speed change. |
| [`rm_orbit_combined_plane_change`](#rm_orbit_combined_plane_change) | Tells you the velocity change needed to turn and change speed in one burn. |
| [`rm_orbit_universal_anomaly`](#rm_orbit_universal_anomaly) | Finds the shared helper coordinate for travel during a time step. |
| [`rm_orbit_sun_synchronous_inclination`](#rm_orbit_sun_synchronous_inclination) | Finds the tilt that makes an orbit plane turn at a chosen rate. |
| [`rm_orbit_lambert`](#rm_orbit_lambert) | Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. |
| [`rm_orbit_nodal_period`](#rm_orbit_nodal_period) | Estimates the time between two upward crossings of the reference plane. |
| [`rm_orbit_apsidal_period`](#rm_orbit_apsidal_period) | Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. |
| [`rm_orbit_sun_synchronous_semi_major_axis`](#rm_orbit_sun_synchronous_semi_major_axis) | Finds the size of an oval path whose plane turns at a chosen rate. |
| [`rm_orbit_time_of_flight`](#rm_orbit_time_of_flight) | Tells you how long travel takes between two directions on the same path. |
| [`rm_orbit_true_at_time`](#rm_orbit_true_at_time) | Tells you the direction to a body after a time step. |
| [`rm_orbit_departure_delta_v`](#rm_orbit_departure_delta_v) | Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. |
| [`rm_orbit_rendezvous_phase_angle`](#rm_orbit_rendezvous_phase_angle) | Tells you how far ahead a target must be when a direct two-burn transfer starts. |
| [`rm_orbit_phasing`](#rm_orbit_phasing) | Tells you how to leave a circular path briefly and return at a different time. |
| [`rm_orbit_hill_drift_per_orbit`](#rm_orbit_hill_drift_per_orbit) | Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. |
| [`rm_orbit_hill_drift_rate`](#rm_orbit_hill_drift_rate) | Tells how fast a chaser with a slightly different orbit size slips along the track. |
| [`rm_orbit_edelbaum_delta_v`](#rm_orbit_edelbaum_delta_v) | Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. |
| [`rm_orbit_edelbaum_start_yaw`](#rm_orbit_edelbaum_start_yaw) | Gives the first steering angle of a slow transfer with a plane change. |
| [`rm_orbit_constant_acceleration_time`](#rm_orbit_constant_acceleration_time) | Gives the time of a burn at a steady push. |
| [`rm_orbit_oberth_excess_speed`](#rm_orbit_oberth_excess_speed) | Gives the speed that is left far away after a burn near a planet. |
| [`rm_orbit_ground_track_shift`](#rm_orbit_ground_track_shift) | Gives how far west the ground track moves in one orbit. |
| [`rm_orbit_cw_state_transition`](#rm_orbit_cw_state_transition) | Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. |
| [`rm_orbit_cw_propagate`](#rm_orbit_cw_propagate) | Predicts where a chaser is, relative to a target on a circular orbit, after some time. |
| [`rm_orbit_cw_two_impulse`](#rm_orbit_cw_two_impulse) | Finds the two burns that take a chaser to the target and leave it at rest there. |
| [`rm_orbit_repeat_ground_track_semi_major_axis`](#rm_orbit_repeat_ground_track_semi_major_axis) | Gives the size of a circular orbit whose ground track repeats. |
| [`rm_orbit_flight_path_angle`](#rm_orbit_flight_path_angle) | Tells you how steeply a body moves toward or away from the central body. |
| [`rm_orbit_radius_at_true`](#rm_orbit_radius_at_true) | Tells you the distance from the central body at a chosen direction on a path. |
| [`rm_orbit_speed_at_true`](#rm_orbit_speed_at_true) | Tells you how fast a body moves at a chosen direction on a path. |
| [`rm_orbit_true_at_radius`](#rm_orbit_true_at_radius) | Finds a direction on a path that reaches a chosen distance. |
| [`rm_orbit_mean_longitude_from_true`](#rm_orbit_mean_longitude_from_true) | Turns a current path direction into a mean longitude. |
| [`rm_orbit_eccentric_longitude_from_mean`](#rm_orbit_eccentric_longitude_from_mean) | Finds the helper-circle longitude from a mean longitude. |
| [`rm_orbit_true_longitude_from_mean`](#rm_orbit_true_longitude_from_mean) | Finds the current path direction from a mean longitude. |
| [`rm_orbit_propagate_j2_secular`](#rm_orbit_propagate_j2_secular) | Estimates the later average path when the central body has a bulge. |
| [`rm_orbit_cr3bp_mass_ratio`](#rm_orbit_cr3bp_mass_ratio) | Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls. |
| [`rm_orbit_cr3bp_acceleration`](#rm_orbit_cr3bp_acceleration) | Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon. |
| [`rm_orbit_jacobi_constant`](#rm_orbit_jacobi_constant) | Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves. |
| [`rm_orbit_lagrange_points`](#rm_orbit_lagrange_points) | Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame. |
| [`rm_orbit_cr3bp_angular_rate`](#rm_orbit_cr3bp_angular_rate) | Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds. |
| [`rm_orbit_cr3bp_to_si`](#rm_orbit_cr3bp_to_si) | Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units. |
| [`rm_orbit_cr3bp_from_si`](#rm_orbit_cr3bp_from_si) | Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data. |
| [`rm_orbit_cr3bp_time_to_si`](#rm_orbit_cr3bp_time_to_si) | Changes a time from three-body units to seconds. Use it to read the length of a path. |
| [`rm_orbit_cr3bp_time_from_si`](#rm_orbit_cr3bp_time_from_si) | Changes a time from seconds to three-body units. Use it to set the length of an integration. |
| [`rm_orbit_state_transition_matrix`](#rm_orbit_state_transition_matrix) | Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an uncertainty or a filter forward. |
| [`rm_orbit_propagate_covariance`](#rm_orbit_propagate_covariance) | Gives the covariance of an orbit state after some time. Use it to see how the uncertainty grows. |
| [`rm_orbit_propagate_covariance_with_noise`](#rm_orbit_propagate_covariance_with_noise) | Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter. |
| [`rm_orbit_add`](#rm_orbit_add) | Adds two directed amounts. |
| [`rm_orbit_sub`](#rm_orbit_sub) | Finds the directed change from one amount to another. |
| [`rm_orbit_scale`](#rm_orbit_scale) | Changes the size of a directed amount. |
| [`rm_orbit_dot`](#rm_orbit_dot) | Measures how much two directed amounts point along each other. |
| [`rm_orbit_cross`](#rm_orbit_cross) | Finds a direction perpendicular to two directed amounts. |
| [`rm_orbit_norm`](#rm_orbit_norm) | Tells you the size of a directed amount. |
| [`rm_orbit_classical_to_delaunay`](#rm_orbit_classical_to_delaunay) | Changes an oval path description into size and angle coordinates used in orbit theory. |
| [`rm_orbit_delaunay_to_classical`](#rm_orbit_delaunay_to_classical) | Recovers an oval path description from its Delaunay coordinates. |
| [`rm_orbit_lambert_multi`](#rm_orbit_lambert_multi) | Finds departure and arrival velocities for travel that can include full trips around the central body. |
| [`rm_orbit_lambert_min_energy`](#rm_orbit_lambert_min_energy) | Finds the oval transfer path with the least orbital energy between two positions. |
| [`rm_orbit_lambert_parabolic_time`](#rm_orbit_lambert_parabolic_time) | Finds the travel time at the boundary between a bound transfer and an escape transfer. |

The Rust float methods (such as `sqrt` and `sin`) have no C function. Use the C standard library for them.

Not in this language: abs, acos, asin, asinh, atan, atan2, atanh, cbrt, copysign, cos, cosh, exp, exp_m1, hypot, is_finite, is_nan, ln, ln_1p, max, min, round, sin, sinh, sqrt, tan, tanh, to_f64

Not in this language: lambert_izzo, lambert_izzo_multi

### `rm_orbit_true_from_eccentric`

- **In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

- **Call:**

```c
int32_t rm_orbit_true_from_eccentric(double eccentric_anomaly, double e, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_true_from_eccentric_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `eccentric_anomaly` | `double` | rad | eccentric anomaly in rad; any finite value. |
| `e` | `double` | 1 | dimensionless eccentricity; finite in `[0, 1)`. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. True anomaly in rad, with full turns retained. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_true_from_eccentric(1.0, 0.3, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.27992405470625
```

- **Method:** Uses a half-angle correction that stays accurate near a parabola.

### `rm_orbit_eccentric_from_true`

- **In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

- **Call:**

```c
int32_t rm_orbit_eccentric_from_true(double true_anomaly, double e, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_eccentric_from_true_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `true_anomaly` | `double` | rad | true anomaly in rad; any finite value. |
| `e` | `double` | 1 | dimensionless eccentricity; finite in `[0, 1)`. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Eccentric anomaly in rad, with full turns retained. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_eccentric_from_true(1.0, 0.3, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.76252338611601
```

- **Method:** Uses the inverse half-angle correction.

### `rm_orbit_mean_from_eccentric`

- **In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

- **Call:**

```c
int32_t rm_orbit_mean_from_eccentric(double eccentric_anomaly, double e, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_mean_from_eccentric_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `eccentric_anomaly` | `double` | rad | eccentric anomaly in rad; any finite value. |
| `e` | `double` | 1 | dimensionless eccentricity; finite in `[0, 1)`. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Elliptic mean anomaly in rad, with full turns retained. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_mean_from_eccentric(1.0, 0.3, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.747558704557631
```

- **Method:** Evaluates Kepler's equation with a series near zero.

### `rm_orbit_true_from_hyperbolic`

- **In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

- **Call:**

```c
int32_t rm_orbit_true_from_hyperbolic(double hyperbolic_anomaly, double e, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_true_from_hyperbolic_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `hyperbolic_anomaly` | `double` | 1 | dimensionless hyperbolic anomaly; any finite value. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and greater than one. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. True anomaly in rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_true_from_hyperbolic(1.0, 1.5, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.60357258003599
```

- **Method:** Uses hyperbolic half-angle functions.

### `rm_orbit_hyperbolic_from_true`

- **In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

- **Call:**

```c
int32_t rm_orbit_hyperbolic_from_true(double true_anomaly, double e, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_hyperbolic_from_true_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `true_anomaly` | `double` | rad | true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and greater than one. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Dimensionless hyperbolic anomaly. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_hyperbolic_from_true(1.0, 1.5, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.498713495861416
```

- **Method:** Uses the inverse hyperbolic half-angle relation.

### `rm_orbit_mean_from_hyperbolic`

- **In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

- **Call:**

```c
int32_t rm_orbit_mean_from_hyperbolic(double hyperbolic_anomaly, double e, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_mean_from_hyperbolic_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `hyperbolic_anomaly` | `double` | 1 | dimensionless hyperbolic anomaly; any finite value. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and greater than one. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Dimensionless hyperbolic mean anomaly. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_mean_from_hyperbolic(1.0, 1.5, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.762801790465702
```

- **Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

### `rm_orbit_eccentric_from_mean`

- **In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

- **Call:**

```c
int32_t rm_orbit_eccentric_from_mean(double mean_anomaly, double e, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_eccentric_from_mean_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `mean_anomaly` | `double` | rad | elliptic mean anomaly in rad; any finite value. |
| `e` | `double` | 1 | dimensionless eccentricity; finite in `[0, 1)`. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Eccentric anomaly in rad, with full turns retained. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_eccentric_from_mean(1.0, 0.3, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.28809131321184
```

- **Method:** Solves Kepler's equation with bounded Newton steps.

### `rm_orbit_hyperbolic_from_mean`

- **In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

- **Call:**

```c
int32_t rm_orbit_hyperbolic_from_mean(double mean_anomaly, double e, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_hyperbolic_from_mean_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `mean_anomaly` | `double` | 1 | dimensionless hyperbolic mean anomaly; any finite value. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and greater than one. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Dimensionless hyperbolic anomaly. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_hyperbolic_from_mean(1.0, 1.5, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.16163544450461
```

- **Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.

### `rm_orbit_true_from_parabolic_mean`

- **In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

- **Call:**

```c
int32_t rm_orbit_true_from_parabolic_mean(double mean_anomaly, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_true_from_parabolic_mean_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `mean_anomaly` | `double` | 1 | dimensionless parabolic mean anomaly from Barker's equation; any finite value. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. True anomaly in rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_true_from_parabolic_mean(1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.37091962104645
```

- **Method:** Solves Barker's cubic relation with inverse hyperbolic functions.

### `rm_orbit_parabolic_mean_from_true`

- **In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

- **Call:**

```c
int32_t rm_orbit_parabolic_mean_from_true(double true_anomaly, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_parabolic_mean_from_true_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `true_anomaly` | `double` | rad | true anomaly, with magnitude less than mathematical pi in rad; any finite value. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Dimensionless parabolic mean anomaly. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_parabolic_mean_from_true(1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.600649828874345
```

- **Method:** Evaluates Barker's equation from the tangent of half the angle.

### `rm_orbit_true_from_mean`

- **In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

- **Call:**

```c
int32_t rm_orbit_true_from_mean(double mean_anomaly, double e, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_true_from_mean_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `mean_anomaly` | `double` | rad | finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and at least zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. True anomaly in rad; full turns are retained for an ellipse. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_true_from_mean(1.0, 0.3, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.5937661331096
```

- **Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

### `rm_orbit_stumpff_c2`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:**

```c
int32_t rm_orbit_stumpff_c2(double psi, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_stumpff_c2_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `psi` | `double` | 1 | dimensionless universal-variable argument `alpha * chi^2`; any finite value. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Dimensionless helper value; at zero the value is one half. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: The input is not finite or the result overflows the selected float type. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_stumpff_c2(1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.45969769413186
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `rm_orbit_stumpff_c3`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:**

```c
int32_t rm_orbit_stumpff_c3(double psi, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_stumpff_c3_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `psi` | `double` | 1 | dimensionless universal-variable argument `alpha * chi^2`; any finite value. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Dimensionless helper value; at zero the value is one sixth. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: The input is not finite or the result overflows the selected float type. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_stumpff_c3(1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.158529015192103
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `rm_orbit_classical_to_state`

- **In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

- **Call:**

```c
int32_t rm_orbit_classical_to_state(const rm_orbit_classical *elements, double mu, rm_orbit_state *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_classical_to_state_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `elements` | `const rm_orbit_classical *` | struct | classical input, with the fields and limits above. Pass a pointer to a `rm_orbit_classical`. It must not be null. Fields: `p`, `e`, `i`, `raan`, `argp`, `nu`. `elements.p` is finite and positive in `L`; `elements.e` is finite and nonnegative, dimensionless; `elements.i` is finite in `[0, pi]` rad; `elements.raan`, `elements.argp`, and `elements.nu` are finite angles in rad. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_state *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_state` written to `out`. Fields: `r[3]` position (L), `v[3]` velocity (L/t). A state with position in `L` and velocity in `L/t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_classical elements = {7000.0, 0.01, 0.9, 1.0, 2.0, 0.3};
    rm_orbit_state out;
    int32_t code = rm_orbit_classical_to_state(&elements, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("r: %.15g %.15g %.15g\n", out.r[0], out.r[1], out.r[2]);
    (void)printf("v: %.15g %.15g %.15g\n", out.v[0], out.v[1], out.v[2]);
```

The printed result:

```text
r: -5200.62504958527 -2150.86184050338 4050.22345289584
v: -0.43114858693206 -6.49196093641455 -3.96297383736039
```

- **Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

### `rm_orbit_state_to_classical`

- **In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

- **Call:**

```c
int32_t rm_orbit_state_to_classical(const rm_orbit_state *state, double mu, rm_orbit_classical *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_state_to_classical_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | struct | state input, with the fields and limits above. Pass a pointer to a `rm_orbit_state`. It must not be null. Fields: `r`, `v`. `state.r` has three finite parts in `L` and must be nonzero; `state.v` has three finite parts in `L/t`. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_classical *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_classical` written to `out`. Fields: `p` (L), `e` (1), `i`, `raan`, `argp`, `nu` (rad). Classical elements with the units and principal angle ranges above. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_state state = {{-5818.76, -1323.08, 2284.34}, {0.5336, -7.8453, -2.5610}};
    rm_orbit_classical out;
    int32_t code = rm_orbit_state_to_classical(&state, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("p: %.15g\n", out.p);
    (void)printf("e: %.15g\n", out.e);
    (void)printf("i: %.15g\n", out.i);
    (void)printf("raan: %.15g\n", out.raan);
    (void)printf("argp: %.15g\n", out.argp);
    (void)printf("nu: %.15g\n", out.nu);
```

The printed result:

```text
p: 6999.98735717705
e: 0.0999982525518264
i: 0.500001511239785
raan: 0.999996892385609
argp: 1.99999945113271
nu: 0.300003213747388
```

- **Method:** Uses angular momentum and the eccentricity vector.

### `rm_orbit_equinoctial_to_state`

- **In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

- **Call:**

```c
int32_t rm_orbit_equinoctial_to_state(const rm_orbit_equinoctial *elements, double mu, rm_orbit_state *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_equinoctial_to_state_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `elements` | `const rm_orbit_equinoctial *` | struct | equinoctial input, with the fields and limits above. Pass a pointer to a `rm_orbit_equinoctial`. It must not be null. Fields: `p`, `f`, `g`, `h`, `k`, `l`. `elements.p` is finite and positive in `L`; `elements.f`, `elements.g`, `elements.h`, and `elements.k` are finite and dimensionless; `elements.l` is a finite angle in rad. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_state *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_state` written to `out`. Fields: `r[3]` position (L), `v[3]` velocity (L/t). A state with position in `L` and velocity in `L/t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_equinoctial elements = {7000.0, 0.1, 0.05, 0.2, 0.1, 1.0};
    rm_orbit_state out;
    int32_t code = rm_orbit_equinoctial_to_state(&elements, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("r: %.15g %.15g %.15g\n", out.r[0], out.r[1], out.r[2]);
    (void)printf("v: %.15g %.15g %.15g\n", out.v[0], out.v[1], out.v[2]);
```

The printed result:

```text
r: 3589.50326479448 5095.8614376853 1389.9409706476
v: -6.41488568743714 4.20735158084393 3.12201870507895
```

- **Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

### `rm_orbit_state_to_equinoctial`

- **In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

- **Call:**

```c
int32_t rm_orbit_state_to_equinoctial(const rm_orbit_state *state, double mu, rm_orbit_equinoctial *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_state_to_equinoctial_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | struct | state input, with the fields and limits above. Pass a pointer to a `rm_orbit_state`. It must not be null. Fields: `r`, `v`. `state.r` has three finite parts in `L` and must be nonzero; `state.v` has three finite parts in `L/t`. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_equinoctial *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_equinoctial` written to `out`. Fields: `p` (L), `f`, `g`, `h`, `k` (1), `l` (rad). Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_state state = {{-5818.76, -1323.08, 2284.34}, {0.5336, -7.8453, -2.5610}};
    rm_orbit_equinoctial out;
    int32_t code = rm_orbit_state_to_equinoctial(&state, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("p: %.15g\n", out.p);
    (void)printf("f: %.15g\n", out.f);
    (void)printf("g: %.15g\n", out.g);
    (void)printf("h: %.15g\n", out.h);
    (void)printf("k: %.15g\n", out.k);
    (void)printf("l: %.15g\n", out.l);
```

The printed result:

```text
p: 6999.98735717705
f: -0.0989974680994321
g: 0.0141121161886089
h: 0.137962931414558
k: 0.214863066466338
l: 3.29999955726571
```

- **Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

### `rm_orbit_classical_to_equinoctial`

- **In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

- **Call:**

```c
int32_t rm_orbit_classical_to_equinoctial(const rm_orbit_classical *elements, rm_orbit_equinoctial *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_classical_to_equinoctial_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `elements` | `const rm_orbit_classical *` | struct | classical input, with the fields and limits above. Pass a pointer to a `rm_orbit_classical`. It must not be null. Fields: `p`, `e`, `i`, `raan`, `argp`, `nu`. `elements.p` is finite and positive in `L`; `elements.e` is finite and nonnegative, dimensionless; `elements.i` is finite in `[0, pi]` rad; `elements.raan`, `elements.argp`, and `elements.nu` are finite angles in rad. |
| `out` | `rm_orbit_equinoctial *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_equinoctial` written to `out`. Fields: `p` (L), `f`, `g`, `h`, `k` (1), `l` (rad). Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_classical elements = {7000.0, 0.01, 0.9, 1.0, 2.0, 0.3};
    rm_orbit_equinoctial out;
    int32_t code = rm_orbit_classical_to_equinoctial(&elements, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("p: %.15g\n", out.p);
    (void)printf("f: %.15g\n", out.f);
    (void)printf("g: %.15g\n", out.g);
    (void)printf("h: %.15g\n", out.h);
    (void)printf("k: %.15g\n", out.k);
    (void)printf("l: %.15g\n", out.l);
```

The printed result:

```text
p: 7000
f: -0.00989992496600445
g: 0.00141120008059867
h: 0.260995765813923
k: 0.406476821780825
l: 3.3
```

- **Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

### `rm_orbit_equinoctial_to_classical`

- **In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

- **Call:**

```c
int32_t rm_orbit_equinoctial_to_classical(const rm_orbit_equinoctial *elements, rm_orbit_classical *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_equinoctial_to_classical_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `elements` | `const rm_orbit_equinoctial *` | struct | equinoctial input, with the fields and limits above. Pass a pointer to a `rm_orbit_equinoctial`. It must not be null. Fields: `p`, `f`, `g`, `h`, `k`, `l`. `elements.p` is finite and positive in `L`; `elements.f`, `elements.g`, `elements.h`, and `elements.k` are finite and dimensionless; `elements.l` is a finite angle in rad. |
| `out` | `rm_orbit_classical *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_classical` written to `out`. Fields: `p` (L), `e` (1), `i`, `raan`, `argp`, `nu` (rad). Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_equinoctial elements = {7000.0, 0.1, 0.05, 0.2, 0.1, 1.0};
    rm_orbit_classical out;
    int32_t code = rm_orbit_equinoctial_to_classical(&elements, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("p: %.15g\n", out.p);
    (void)printf("e: %.15g\n", out.e);
    (void)printf("i: %.15g\n", out.i);
    (void)printf("raan: %.15g\n", out.raan);
    (void)printf("argp: %.15g\n", out.argp);
    (void)printf("nu: %.15g\n", out.nu);
```

The printed result:

```text
p: 7000
e: 0.111803398874989
i: 0.439975954790919
raan: 0.463647609000806
argp: 0
nu: 0.536352390999194
```

- **Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

### `rm_orbit_propagate`

- **In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

- **Call:**

```c
int32_t rm_orbit_propagate(const rm_orbit_state *state, double dt, double mu, rm_orbit_state *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_propagate_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | struct | state input, with the fields and limits above. Pass a pointer to a `rm_orbit_state`. It must not be null. Fields: `r`, `v`. `state.r` has three finite parts in `L` and must be nonzero; `state.v` has three finite parts in `L/t`. |
| `dt` | `double` | t | time step in `t`; finite, with either sign or zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_state *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_state` written to `out`. Fields: `r[3]` position (L), `v[3]` velocity (L/t). A state with position in `L` and velocity in `L/t`, in the input frame. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_state state = {{-5818.76, -1323.08, 2284.34}, {0.5336, -7.8453, -2.5610}};
    rm_orbit_state out;
    int32_t code = rm_orbit_propagate(&state, 600.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("r: %.15g %.15g %.15g\n", out.r[0], out.r[1], out.r[2]);
    (void)printf("v: %.15g %.15g %.15g\n", out.v[0], out.v[1], out.v[2]);
```

The printed result:

```text
r: -4042.75503571216 -5293.91745289484 295.837312442464
v: 5.0323674759357 -4.87661882345309 -3.75280779351774
```

- **Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.

### Read two-line element sets

These 4 functions work with a two-line element set (TLE): the 2 lines of text that give the mean orbit of an Earth satellite. They have no `_f32` form. Angles stay in degrees, as in the file. Mean motion is in revolutions per day. Position is in km and velocity is in km/s. Text is passed as a pointer and a byte length, with no end mark needed.

This example uses all 4 functions and shows one error:

```c
#include "ricemath_orbit.h"
#include <stdio.h>
#include <string.h>

int main(void)
{
    const char *line1 = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4731";
    const char *line2 = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 41305";
    uint8_t digit = 0;
    int32_t code = rm_orbit_tle_checksum(line1, 68, &digit, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("checksum: %u\n", (unsigned)digit);
    rm_orbit_tle tle;
    code = rm_orbit_parse_tle(line1, 69, line2, 69, &tle, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("satnum: %u\nepoch year: %u\nmean motion: %.8f\n", (unsigned)tle.satnum, (unsigned)tle.epoch_year, tle.mean_motion);
    rm_orbit_sgp4 model;
    code = rm_orbit_sgp4_init(&tle, RM_ORBIT_GRAVITY_WGS72, &model, NULL);
    (void)printf("init code: %d\n", (int)code);
    rm_orbit_state out;
    code = rm_orbit_sgp4_propagate(&model, 0.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.8f %.8f %.8f\n%.9f %.9f %.9f\n", out.r[0], out.r[1], out.r[2], out.v[0], out.v[1], out.v[2]);
    char bad[70];
    (void)strcpy(bad, line1);
    bad[68] = '0';
    rm_orbit_error_detail detail;
    code = rm_orbit_parse_tle(bad, 69, line2, 69, &tle, &detail);
    (void)printf("bad line: kind %d, field %s\n", (int)rm_orbit_error_kind(code), detail.field);
    return 0;
}
```

The printed result:

```text
checksum: 1
satnum: 5
epoch year: 2000
mean motion: 10.82419157
init code: 0
7022.46529266 -1400.08296755 0.03995155
1.893841015 6.405893759 4.534807250
bad line: kind 1, field line1.checksum
```

### `rm_orbit_sgp4_init`

- **In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

- **Call:**

```c
int32_t rm_orbit_sgp4_init(const rm_orbit_tle *tle, int32_t gravity, rm_orbit_sgp4 *out, rm_orbit_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `tle` | `const rm_orbit_tle *` | degrees; rev/day | The parsed element set from `rm_orbit_parse_tle`. Eccentricity in [0, 1); mean motion positive and finite; recovered period below 225 minutes. It must not be null. |
| `gravity` | `int32_t` | none | `RM_ORBIT_GRAVITY_WGS72` (0, the default of the published cases) or `RM_ORBIT_GRAVITY_WGS84` (1). |
| `out` | `rm_orbit_sgp4 *` | none | Where the model goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_sgp4` written to `out`: an opaque model of 64 words. Pass it to `rm_orbit_sgp4_propagate`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: an element is outside its limits, `gravity` is not 0 or 1, or the recovered period is 225 minutes or more (deep space). Fix the input.
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** The example at the start of this group uses `rm_orbit_sgp4_init`.
- **Method:** Recovers the mean motion and prepares the near-Earth secular, drag and periodic terms of SGP4. SDP4 is not supported.

### `rm_orbit_sgp4_propagate`

- **In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

- **Call:**

```c
int32_t rm_orbit_sgp4_propagate(const rm_orbit_sgp4 *model, double minutes, rm_orbit_state *out, rm_orbit_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | `const rm_orbit_sgp4 *` | none | A model made by `rm_orbit_sgp4_init`. It must not be null. |
| `minutes` | `double` | min | Time from the element set epoch. Finite; positive or negative. |
| `out` | `rm_orbit_state *` | km; km/s | Where the state goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_state` written to `out`: `r` in km and `v` in km/s, in the TEME frame of date. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: `minutes` is not finite, the propagated eccentricity is not valid, the satellite has decayed, or the calculation fails. Fix the input.
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** The example at the start of this group uses `rm_orbit_sgp4_propagate`.
- **Method:** Applies secular gravity and drag, long-period corrections, a bounded Kepler solve and short-period corrections. Each call is independent of the order of the times.

### `rm_orbit_tle_checksum`

- **In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

- **Call:**

```c
int32_t rm_orbit_tle_checksum(const char *line, uint64_t len, uint8_t *out, rm_orbit_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `line` | `const char *` | none | The first 68 characters of one TLE line. It must not be null. |
| `len` | `uint64_t` | bytes | The length of `line`. |
| `out` | `uint8_t *` | none | Where the digit goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `uint8_t` from 0 to 9 written to `out`: the sum of all digits plus 1 for each minus sign, modulo 10. Letters, spaces, periods and plus signs count 0. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: `len` is not valid for the text. Pass the true length.
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** The example at the start of this group uses `rm_orbit_tle_checksum`.
- **Method:** Adds the digits and the minus signs of the text.

### `rm_orbit_parse_tle`

- **In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

- **Call:**

```c
int32_t rm_orbit_parse_tle(const char *line1, uint64_t len1, const char *line2, uint64_t len2, rm_orbit_tle *out, rm_orbit_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `line1` | `const char *` | none | Line 1 of the element set: 69 ASCII characters with a correct check digit. It must not be null. |
| `len1` | `uint64_t` | bytes | The length of `line1`. |
| `line2` | `const char *` | none | Line 2: 69 ASCII characters with a correct check digit and the same satellite number as line 1. It must not be null. |
| `len2` | `uint64_t` | bytes | The length of `line2`. |
| `out` | `rm_orbit_tle *` | see Result | Where the fields go. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_tle` written to `out`, with `satnum`, `classification`, `designator`, `epoch_year` (4 digits), `epoch_day`, `ndot`, `nddot`, `bstar` (1/earth radii), `ephemeris_type`, `element_number`, `inclination`, `raan`, `eccentricity`, `arg_perigee`, `mean_anomaly` (degrees), `mean_motion` (rev/day) and `rev_number`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: a line has the wrong length, line number or check digit, or a field is not a number or is outside its limits. `detail.field` names the first bad field, for example `line1.checksum`.
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** The example at the start of this group uses `rm_orbit_parse_tle`.
- **Method:** Splits each line at fixed columns, checks the digit sum and converts each decimal field.

### `rm_orbit_j2_rates`

- **In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

- **Call:**

```c
int32_t rm_orbit_j2_rates(double a, double e, double i, double mu, double j2, double r_eq, rm_orbit_j2_rates_result *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_j2_rates_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `double` | L | semi-major axis in `L`; finite and greater than zero. |
| `e` | `double` | 1 | dimensionless eccentricity; finite in `[0, 1)`. |
| `i` | `double` | rad | inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `j2` | `double` | 1 | dimensionless bulge coefficient; any finite value, including zero and either sign. |
| `r_eq` | `double` | rad | equatorial radius of the central body in `L`; finite and greater than zero. |
| `out` | `rm_orbit_j2_rates_result *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_j2_rates_result` written to `out`. Fields: `raan_dot`, `argp_dot`, `mean_anomaly_dot`: rates (rad/t). `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    rm_orbit_j2_rates_result out;
    int32_t code = rm_orbit_j2_rates(7000.0, 0.01, 0.9, 398600.4418, 1.08263e-3, 6378.137, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("raan_dot: %.15g\n", out.raan_dot);
    (void)printf("argp_dot: %.15g\n", out.argp_dot);
    (void)printf("mean_anomaly_dot: %.15g\n", out.mean_anomaly_dot);
```

The printed result:

```text
raan_dot: -9.03627802617611e-07
argp_dot: 6.77415439721223e-07
mean_anomaly_dot: 0.0010781233184768
```

- **Method:** Evaluates the first-order secular J2 relations.

### `rm_orbit_hohmann`

- **In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

- **Call:**

```c
int32_t rm_orbit_hohmann(double r1, double r2, double mu, rm_orbit_hohmann_result *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_hohmann_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r1` | `double` | rad | starting circular radius in `L`; finite and greater than zero. |
| `r2` | `double` | rad | ending circular radius in `L`; finite and greater than zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_hohmann_result *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_hohmann_result` written to `out`. Fields: `dv1`, `dv2`: signed burns (L/t); `tof`: transfer time (t). `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    rm_orbit_hohmann_result out;
    int32_t code = rm_orbit_hohmann(7000.0, 42164.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("dv1: %.15g\n", out.dv1);
    (void)printf("dv2: %.15g\n", out.dv2);
    (void)printf("tof: %.15g\n", out.tof);
```

The printed result:

```text
dv1: 2.3367957823862
dv2: 1.43393145091793
tof: 19178.154205709
```

- **Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

### `rm_orbit_bielliptic`

- **In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

- **Call:**

```c
int32_t rm_orbit_bielliptic(double r1, double rb, double r2, double mu, rm_orbit_bielliptic_result *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_bielliptic_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r1` | `double` | rad | starting circular radius in `L`; finite and greater than zero. |
| `rb` | `double` | rad | intermediate apoapsis radius in `L`; finite and greater than zero. It must be at least both `r1` and `r2`. |
| `r2` | `double` | rad | ending circular radius in `L`; finite and greater than zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_bielliptic_result *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_bielliptic_result` written to `out`. Fields: `dv1`, `dv2`, `dv3`: signed burns (L/t); `tof`: total time (t). `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    rm_orbit_bielliptic_result out;
    int32_t code = rm_orbit_bielliptic(7000.0, 70000.0, 42164.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("dv1: %.15g\n", out.dv1);
    (void)printf("dv2: %.15g\n", out.dv2);
    (void)printf("dv3: %.15g\n", out.dv3);
    (void)printf("tof: %.15g\n", out.tof);
```

The printed result:

```text
dv1: 2.62904289055406
dv2: 1.05157867585375
dv3: -0.360401085533485
tof: 103677.007078506
```

- **Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

### `rm_orbit_plane_change`

- **In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

- **Call:**

```c
int32_t rm_orbit_plane_change(double v, double angle, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_plane_change_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `v` | `double` | L/t | speed before and after the turn in `L/t`; finite and at least zero. |
| `angle` | `double` | rad | angle between the old and new velocity directions in rad; finite in `[0, pi]`. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Nonnegative delta-v magnitude in `L/t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_plane_change(7.5, 0.1, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.749687539060175
```

- **Method:** Uses the sine of half the turn angle.

### `rm_orbit_combined_plane_change`

- **In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

- **Call:**

```c
int32_t rm_orbit_combined_plane_change(double v1, double v2, double angle, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_combined_plane_change_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `v1` | `double` | L/t | speed before the burn in `L/t`; finite and at least zero. |
| `v2` | `double` | L/t | speed after the burn in `L/t`; finite and at least zero. |
| `angle` | `double` | rad | angle between the old and new velocity directions in rad; finite in `[0, pi]`. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Nonnegative delta-v magnitude in `L/t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_combined_plane_change(7.5, 7.6, 0.1, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.761265497907965
```

- **Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

### `rm_orbit_universal_anomaly`

- **In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

- **Call:**

```c
int32_t rm_orbit_universal_anomaly(double r0, double rv0, double alpha, double dt, double mu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_universal_anomaly_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r0` | `double` | rad | starting radius in `L`; finite and greater than zero. |
| `rv0` | `double` | see meaning | starting position dot velocity in `L^2/t`; any finite value. |
| `alpha` | `double` | see meaning | reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`; any finite value. |
| `dt` | `double` | t | time step in `t`; finite, with either sign or zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Universal anomaly `chi` in `sqrt(L)`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_universal_anomaly(7000.0, 0.0, 1.0 / 7000.0, 600.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
54.1155526793908
```

- **Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.

### `rm_orbit_sun_synchronous_inclination`

- **In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

- **Call:**

```c
int32_t rm_orbit_sun_synchronous_inclination(double a, double e, double raan_dot, double mu, double j2, double r_eq, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_sun_synchronous_inclination_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `double` | L | semi-major axis in `L`; finite and greater than zero. |
| `e` | `double` | 1 | dimensionless eccentricity; finite in `[0, 1)`. |
| `raan_dot` | `double` | rad/t | desired node longitude rate in `rad/t`; any finite value. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `j2` | `double` | 1 | dimensionless bulge coefficient; any finite value, including zero and either sign. |
| `r_eq` | `double` | rad | equatorial radius of the central body in `L`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Inclination in `[0, pi]` rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_sun_synchronous_inclination(7000.0, 0.01, 1.991e-7, 398600.4418, 1.08263e-3, 6378.137, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.7081900433779
```

- **Method:** Inverts the first-order J2 node rate with inverse cosine.

### `rm_orbit_lambert`

- **In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

- **Call:**

```c
int32_t rm_orbit_lambert(const double *r1, const double *r2, double tof, double mu, int32_t direction, rm_orbit_lambert_result *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_lambert_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r1` | `const double *` | L | starting position vector in `L`; three finite parts and a nonzero vector. Pass a pointer to three `double` values. It must not be null. |
| `r2` | `const double *` | L | ending position vector in `L`; three finite parts and a nonzero vector. Pass a pointer to three `double` values. It must not be null. |
| `tof` | `double` | t | travel time in `t`; finite and greater than zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `direction` | `int32_t` | 1 | `int32_t` code: 0 is `RM_ORBIT_DIRECTION_PROGRADE`, 1 is `RM_ORBIT_DIRECTION_RETROGRADE`; no other value |
| `out` | `rm_orbit_lambert_result *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_lambert_result` written to `out`. Fields: `v1[3]`, `v2[3]`: velocities at the two ends (L/t). `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double r1[3] = {5000.0, 10000.0, 2100.0};
    const double r2[3] = {-14600.0, 2500.0, 7000.0};
    rm_orbit_lambert_result out;
    int32_t code = rm_orbit_lambert(r1, r2, 3600.0, 398600.4418, RM_ORBIT_DIRECTION_PROGRADE, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("v1: %.15g %.15g %.15g\n", out.v1[0], out.v1[1], out.v1[2]);
    (void)printf("v2: %.15g %.15g %.15g\n", out.v2[0], out.v2[1], out.v2[2]);
```

The printed result:

```text
v1: -5.99249502005808 1.9253667141904 3.24563805048897
v2: -3.31245850299409 -4.19661900781148 -0.385289059836177
```

- **Method:** Solves the universal-variable time equation in an interval below the first full revolution.

### `rm_orbit_nodal_period`

- **In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

- **Call:**

```c
int32_t rm_orbit_nodal_period(double a, double e, double i, double mu, double j2, double r_eq, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_nodal_period_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `double` | L | semi-major axis in `L`; finite and greater than zero. |
| `e` | `double` | 1 | dimensionless eccentricity; finite in `[0, 1)`. |
| `i` | `double` | rad | inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `j2` | `double` | 1 | dimensionless bulge coefficient; any finite value, including zero and either sign. |
| `r_eq` | `double` | rad | equatorial radius of the central body in `L`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Node-to-node period in `t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_nodal_period(7000.0, 0.01, 0.9, 398600.4418, 1.08263e-3, 6378.137, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
5824.23158387079
```

- **Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

### `rm_orbit_apsidal_period`

- **In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

- **Call:**

```c
int32_t rm_orbit_apsidal_period(double a, double e, double i, double mu, double j2, double r_eq, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_apsidal_period_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `double` | L | semi-major axis in `L`; finite and greater than zero. |
| `e` | `double` | 1 | dimensionless eccentricity; finite in `[0, 1)`. |
| `i` | `double` | rad | inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `j2` | `double` | 1 | dimensionless bulge coefficient; any finite value, including zero and either sign. |
| `r_eq` | `double` | rad | equatorial radius of the central body in `L`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Periapsis rotation period in `t`, using the magnitude of its rate. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_apsidal_period(7000.0, 0.01, 0.9, 398600.4418, 1.08263e-3, 6378.137, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
9275231.91642238
```

- **Method:** Divides a full turn by the magnitude of the periapsis argument rate.

### `rm_orbit_sun_synchronous_semi_major_axis`

- **In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

- **Call:**

```c
int32_t rm_orbit_sun_synchronous_semi_major_axis(double e, double i, double raan_dot, double mu, double j2, double r_eq, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_sun_synchronous_semi_major_axis_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `e` | `double` | 1 | dimensionless eccentricity; finite in `[0, 1)`. |
| `i` | `double` | rad | inclination in rad; finite in `[0, pi]` with mathematical pi as the upper bound. |
| `raan_dot` | `double` | rad/t | desired node longitude rate in `rad/t`; any finite value. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `j2` | `double` | 1 | dimensionless bulge coefficient; any finite value, including zero and either sign. |
| `r_eq` | `double` | rad | equatorial radius of the central body in `L`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Semi-major axis in `L`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_sun_synchronous_semi_major_axis(0.01, 1.7, 1.991e-7, 398600.4418, 1.08263e-3, 6378.137, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
6878.86774912903
```

- **Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

### `rm_orbit_time_of_flight`

- **In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

- **Call:**

```c
int32_t rm_orbit_time_of_flight(double p, double e, double nu1, double nu2, double mu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_time_of_flight_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` | L | semi-latus rectum in `L`; finite and greater than zero. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and at least zero. |
| `nu1` | `double` | rad | starting true anomaly in rad; any finite value. |
| `nu2` | `double` | rad | ending true anomaly in rad; any finite value. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Time in `t`; in `[0, period)` for an ellipse, and signed for an open path. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_time_of_flight(7000.0, 0.3, 0.2, 1.5, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
872.720651334421
```

- **Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

### `rm_orbit_true_at_time`

- **In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

- **Call:**

```c
int32_t rm_orbit_true_at_time(double p, double e, double nu0, double dt, double mu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_true_at_time_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` | L | semi-latus rectum in `L`; finite and greater than zero. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and at least zero. |
| `nu0` | `double` | rad | starting true anomaly in rad; any finite value. |
| `dt` | `double` | t | time step in `t`; finite, with either sign or zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. True anomaly in `(-pi, pi]` rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_true_at_time(7000.0, 0.3, 0.5, 600.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.3801029626962
```

- **Method:** Advances mean anomaly with time and solves for true anomaly.

### `rm_orbit_departure_delta_v`

- **In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

- **Call:**

```c
int32_t rm_orbit_departure_delta_v(double r, double v_inf, double mu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_departure_delta_v_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `double` | rad | starting circular radius in `L`; finite and greater than zero. |
| `v_inf` | `double` | L/t | speed remaining far from the central body in `L/t`; finite and at least zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Departure delta-v magnitude in `L/t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_departure_delta_v(7000.0, 3.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
3.53933531446044
```

- **Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

### `rm_orbit_rendezvous_phase_angle`

- **In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

- **Call:**

```c
int32_t rm_orbit_rendezvous_phase_angle(double r1, double r2, double mu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_rendezvous_phase_angle_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r1` | `double` | rad | starting circular radius in `L`; finite and greater than zero. |
| `r2` | `double` | rad | target circular radius in `L`; finite and greater than zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Target lead angle in rad, without wrapping; a negative value means the target is behind. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_rendezvous_phase_angle(7000.0, 42164.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.74309099036773
```

- **Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.

### `rm_orbit_phasing`

- **In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

- **Call:**

```c
int32_t rm_orbit_phasing(double r, double phase, uint32_t revs, double mu, rm_orbit_hohmann_result *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_phasing_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `double` | rad | circular radius in `L`; finite and greater than zero. |
| `phase` | `double` | rad | target angular lead in rad; finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period. |
| `revs` | `uint32_t` | 1 | temporary-orbit revolution count; integer in `[1, 4294967295]`, dimensionless. (C type `uint32_t`) |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_hohmann_result *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_hohmann_result` written to `out`. Fields: `dv1`, `dv2`: signed burns (L/t); `tof`: transfer time (t). `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    rm_orbit_hohmann_result out;
    int32_t code = rm_orbit_phasing(7000.0, 0.5, 1u, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("dv1: %.15g\n", out.dv1);
    (void)printf("dv2: %.15g\n", out.dv2);
    (void)printf("tof: %.15g\n", out.tof);
```

The printed result:

```text
dv1: 0.21758915232832
dv2: 0.21758915232832
tof: 5364.69802079547
```

- **Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

### `rm_orbit_hill_drift_per_orbit`

- **In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

- **Call:**

```c
int32_t rm_orbit_hill_drift_per_orbit(double da, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_hill_drift_per_orbit_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `da` | `double` | L | difference of semi-major axis, chaser minus target, in `L`; finite and not zero is allowed. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** Along-track drift per orbit in L (negative when the chaser is lower). The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_hill_drift_per_orbit(1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
-9.42477796076938
```

### `rm_orbit_hill_drift_rate`

- **In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

- **Call:**

```c
int32_t rm_orbit_hill_drift_rate(double n, double da, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_hill_drift_rate_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | `double` | rad/t | mean motion of the target in rad/t; finite and greater than zero. |
| `da` | `double` | L | difference of semi-major axis, chaser minus target, in `L`; finite. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** Along-track drift speed in L/t. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_hill_drift_rate(0.00113, 1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
-0.001695
```

### `rm_orbit_edelbaum_delta_v`

- **In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

- **Call:**

```c
int32_t rm_orbit_edelbaum_delta_v(double v0, double vf, double di, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_edelbaum_delta_v_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `v0` | `double` | L/t | start circular speed in `L/t`; finite and greater than zero. |
| `vf` | `double` | L/t | end circular speed in `L/t`; finite and greater than zero. |
| `di` | `double` | rad | change of inclination in rad; finite. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** Total speed change in L/t. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_edelbaum_delta_v(7.726, 3.0747, 0.497418836818384, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
5.95097410826018
```

### `rm_orbit_edelbaum_start_yaw`

- **In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

- **Call:**

```c
int32_t rm_orbit_edelbaum_start_yaw(double v0, double vf, double di, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_edelbaum_start_yaw_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `v0` | `double` | L/t | start circular speed in `L/t`; finite and greater than zero. |
| `vf` | `double` | L/t | end circular speed in `L/t`; finite and greater than zero. |
| `di` | `double` | rad | change of inclination in rad; finite. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** Start yaw angle in rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_edelbaum_start_yaw(7.726, 3.0747, 0.497418836818384, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.372406256819917
```

### `rm_orbit_constant_acceleration_time`

- **In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

- **Call:**

```c
int32_t rm_orbit_constant_acceleration_time(double dv, double a, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_constant_acceleration_time_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `dv` | `double` | L/t | speed change in `L/t`; finite and greater than zero. |
| `a` | `double` | L/t² | acceleration in `L/t^2`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** Time in t. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_constant_acceleration_time(5.95097410826, 0.0002, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
29754.8705413
```

### `rm_orbit_oberth_excess_speed`

- **In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

- **Call:**

```c
int32_t rm_orbit_oberth_excess_speed(double v_inf, double dv, double rp, double mu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_oberth_excess_speed_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `v_inf` | `double` | L/t | excess speed before the burn in `L/t`; finite and not negative. |
| `dv` | `double` | L/t | speed change of the burn in `L/t`; finite. |
| `rp` | `double` | L | distance of the closest point in `L`; finite and greater than zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** Excess speed after the burn in L/t. A burn that leaves a bound orbit gives `RM_ORBIT_NO_VALUE`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_oberth_excess_speed(3.0, 1.0, 6678.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
5.71495684935734
```

### `rm_orbit_ground_track_shift`

- **In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

- **Call:**

```c
int32_t rm_orbit_ground_track_shift(double period, double omega, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_ground_track_shift_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `period` | `double` | t | orbit period in `t`; finite and greater than zero. |
| `omega` | `double` | rad/t | rotation rate of the central body in rad/t; finite. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** Shift of the track per orbit in rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_ground_track_shift(5400.0, 7.292115e-5, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
-0.39377421
```

### `rm_orbit_cw_state_transition`

- **In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

- **Call:**

```c
int32_t rm_orbit_cw_state_transition(double n, double t, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cw_state_transition_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | `double` | rad/t | mean motion of the target in rad/t; finite and greater than zero. |
| `t` | `double` | t | time in `t`; finite and not negative. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** 36 numbers written to `out`, row by row (`double out[36]`). The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double m[36];
    int32_t code = rm_orbit_cw_state_transition(0.00113, 1700.0, m, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", m[0]);
```

The printed result:

```text
5.02926737617949
```

### `rm_orbit_cw_propagate`

- **In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

- **Call:**

```c
int32_t rm_orbit_cw_propagate(const rm_orbit_state *state, double n, double t, rm_orbit_state *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cw_propagate_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | L, L/t | start position `r` in `L` and velocity `v` in `L/t` in the frame of the target. |
| `n` | `double` | rad/t | mean motion of the target in rad/t; finite and greater than zero. |
| `t` | `double` | t | time in `t`; finite and not negative. |
| `out` | `rm_orbit_state *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** A `rm_orbit_state` with the position and velocity at the time `t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    rm_orbit_state state = {{100.0, -250.0, 40.0}, {0.2, -0.1, 0.05}};
    rm_orbit_state state_out;
    int32_t code = rm_orbit_cw_propagate(&state, 0.00113, 1700.0, &state_out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.14g %.14g %.14g\n", state_out.r[0], state_out.r[1], state_out.r[2]);
```

The printed result:

```text
431.46014095872 -1136.9446519209 27.838508181995
```

### `rm_orbit_cw_two_impulse`

- **In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

- **Call:**

```c
int32_t rm_orbit_cw_two_impulse(const rm_orbit_state *state, double n, double tof, rm_orbit_lambert_result *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cw_two_impulse_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | L, L/t | start position `r` in `L` and velocity `v` in `L/t` in the frame of the target. |
| `n` | `double` | rad/t | mean motion of the target in rad/t; finite and greater than zero. |
| `tof` | `double` | t | flight time in `t`; finite and greater than zero. A value near a multiple of half an orbit gives `RM_ORBIT_NO_VALUE`. |
| `out` | `rm_orbit_lambert_result *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** A `rm_orbit_lambert_result`: `v1` is the first burn and `v2` the second burn, in `L/t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    rm_orbit_state state = {{100.0, -250.0, 40.0}, {0.2, -0.1, 0.05}};
    rm_orbit_lambert_result burns;
    int32_t code = rm_orbit_cw_two_impulse(&state, 0.00113, 2000.0, &burns, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.14g %.14g %.14g %.14g\n", burns.v1[0], burns.v1[1], burns.v1[2], burns.v2[0]);
```

The printed result:

```text
-0.42410655984109 -0.051175530921943 -0.012755280642881 -0.17079839033353
```

### `rm_orbit_repeat_ground_track_semi_major_axis`

- **In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

- **Call:**

```c
int32_t rm_orbit_repeat_ground_track_semi_major_axis(uint32_t revs, uint32_t days, double omega, double mu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_repeat_ground_track_semi_major_axis_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `revs` | `uint32_t` | none | number of revolutions; greater than zero. |
| `days` | `uint32_t` | none | number of days; greater than zero. |
| `omega` | `double` | rad/t | rotation rate of the central body in rad/t; finite and greater than zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** Semi-major axis in L. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_repeat_ground_track_semi_major_axis(15, 1, 7.292115e-5, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
6932.38615913187
```

### `rm_orbit_flight_path_angle`

- **In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

- **Call:**

```c
int32_t rm_orbit_flight_path_angle(double e, double nu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_flight_path_angle_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `e` | `double` | 1 | dimensionless eccentricity; finite and at least zero. |
| `nu` | `double` | rad | true anomaly in rad; any finite value. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Flight-path angle in rad; positive for motion away from the centre. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_flight_path_angle(0.3, 1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.213906927985487
```

- **Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

### `rm_orbit_radius_at_true`

- **In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

- **Call:**

```c
int32_t rm_orbit_radius_at_true(double p, double e, double nu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_radius_at_true_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` | L | semi-latus rectum in `L`; finite and greater than zero. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and at least zero. |
| `nu` | `double` | rad | true anomaly in rad; any finite value. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Radius in `L`, measured from the centre rather than the surface. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_radius_at_true(7000.0, 0.3, 1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
6023.62625364097
```

- **Method:** Evaluates the conic radius relation.

### `rm_orbit_speed_at_true`

- **In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

- **Call:**

```c
int32_t rm_orbit_speed_at_true(double p, double e, double nu, double mu, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_speed_at_true_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` | L | semi-latus rectum in `L`; finite and greater than zero. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and at least zero. |
| `nu` | `double` | rad | true anomaly in rad; any finite value. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Speed in `L/t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_speed_at_true(7000.0, 0.3, 1.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
8.97371816756943
```

- **Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

### `rm_orbit_true_at_radius`

- **In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

- **Call:**

```c
int32_t rm_orbit_true_at_radius(double p, double e, double r, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_true_at_radius_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` | L | semi-latus rectum in `L`; finite and greater than zero. |
| `e` | `double` | 1 | dimensionless eccentricity; finite and at least zero. |
| `r` | `double` | rad | required radius in `L`; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_true_at_radius(7000.0, 0.3, 8000.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
2.00057175809942
```

- **Method:** Inverts the conic radius relation with inverse cosine.

### `rm_orbit_mean_longitude_from_true`

- **In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

- **Call:**

```c
int32_t rm_orbit_mean_longitude_from_true(double f, double g, double true_longitude, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_mean_longitude_from_true_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `double` | 1 | dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`. |
| `g` | `double` | 1 | dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`. |
| `true_longitude` | `double` | rad | true longitude in rad; any finite value. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Mean longitude in `[0, 2 pi)` rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: A shape coordinate or longitude is not finite, or the shape is not elliptic. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_mean_longitude_from_true(0.1, 0.05, 1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
0.893541526759405
```

- **Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.

### `rm_orbit_eccentric_longitude_from_mean`

- **In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

- **Call:**

```c
int32_t rm_orbit_eccentric_longitude_from_mean(double f, double g, double mean_longitude, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_eccentric_longitude_from_mean_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `double` | 1 | dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`. |
| `g` | `double` | 1 | dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`. |
| `mean_longitude` | `double` | rad | mean longitude in rad; any finite value. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Eccentric longitude in `[0, 2 pi)` rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_eccentric_longitude_from_mean(0.1, 0.05, 1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.0630762114788
```

- **Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.

### `rm_orbit_true_longitude_from_mean`

- **In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

- **Call:**

```c
int32_t rm_orbit_true_longitude_from_mean(double f, double g, double mean_longitude, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_true_longitude_from_mean_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `double` | 1 | dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`. |
| `g` | `double` | 1 | dimensionless equinoctial shape coordinates; both finite, with `hypot(f, g) < 1`. |
| `mean_longitude` | `double` | rad | mean longitude in rad; any finite value. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. True longitude in `[0, 2 pi)` rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out = 0.0;
    int32_t code = rm_orbit_true_longitude_from_mean(0.1, 0.05, 1.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
1.12939835332744
```

- **Method:** Solves for eccentric longitude and applies a half-angle correction.

### `rm_orbit_propagate_j2_secular`

- **In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

- **Call:**

```c
int32_t rm_orbit_propagate_j2_secular(const rm_orbit_classical *elements, double dt, double mu, double j2, double r_eq, rm_orbit_classical *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_propagate_j2_secular_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `elements` | `const rm_orbit_classical *` | struct | elliptic classical input, with the fields and limits above. Pass a pointer to a `rm_orbit_classical`. It must not be null. Fields: `p`, `e`, `i`, `raan`, `argp`, `nu`. `elements.p` is finite and positive in `L`; `elements.e` is finite and nonnegative, dimensionless; `elements.i` is finite in `[0, pi]` rad; `elements.raan`, `elements.argp`, and `elements.nu` are finite angles in rad. |
| `dt` | `double` | t | time step in `t`; finite, with either sign or zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `j2` | `double` | 1 | dimensionless bulge coefficient; any finite value. |
| `r_eq` | `double` | rad | central body equatorial radius in `L`; finite and greater than zero. |
| `out` | `rm_orbit_classical *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_classical` written to `out`. Fields: `p` (L), `e` (1), `i`, `raan`, `argp`, `nu` (rad). Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_classical elements = {7000.0, 0.01, 0.9, 1.0, 2.0, 0.3};
    rm_orbit_classical out;
    int32_t code = rm_orbit_propagate_j2_secular(&elements, 3600.0, 398600.4418, 1.08263e-3, 6378.137, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("p: %.15g\n", out.p);
    (void)printf("e: %.15g\n", out.e);
    (void)printf("i: %.15g\n", out.i);
    (void)printf("raan: %.15g\n", out.raan);
    (void)printf("argp: %.15g\n", out.argp);
    (void)printf("nu: %.15g\n", out.nu);
```

The printed result:

```text
p: 7000
e: 0.01
i: 0.9
raan: 0.996748078339294
argp: 2.00243784214623
nu: -2.12546066216139
```

- **Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.

### `rm_orbit_add`

- **In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

- **Call:**

```c
int32_t rm_orbit_add(const double *a, const double *b, rm_orbit_vector *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_add_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `const double *` | see meaning | three-part vectors in the same frame and unit; no range checks. Pass a pointer to three `double` values. It must not be null. |
| `b` | `const double *` | see meaning | three-part vectors in the same frame and unit; no range checks. Pass a pointer to three `double` values. It must not be null. |
| `out` | `rm_orbit_vector *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_vector` written to `out`. Fields: `v[3]`: the three parts, in the unit of the result. Three-part sum in the input unit. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double a[3] = {1.0, 2.0, 3.0};
    const double b[3] = {4.0, 5.0, 6.0};
    rm_orbit_vector out;
    int32_t code = rm_orbit_add(a, b, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("v: %.15g %.15g %.15g\n", out.v[0], out.v[1], out.v[2]);
```

The printed result:

```text
v: 5 7 9
```

- **Method:** Adds matching parts.

### `rm_orbit_sub`

- **In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

- **Call:**

```c
int32_t rm_orbit_sub(const double *a, const double *b, rm_orbit_vector *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_sub_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `const double *` | see meaning | three-part vectors in the same frame and unit; no range checks. Pass a pointer to three `double` values. It must not be null. |
| `b` | `const double *` | see meaning | three-part vectors in the same frame and unit; no range checks. Pass a pointer to three `double` values. It must not be null. |
| `out` | `rm_orbit_vector *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_vector` written to `out`. Fields: `v[3]`: the three parts, in the unit of the result. Three-part difference in the input unit. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double a[3] = {1.0, 2.0, 3.0};
    const double b[3] = {4.0, 5.0, 6.0};
    rm_orbit_vector out;
    int32_t code = rm_orbit_sub(a, b, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("v: %.15g %.15g %.15g\n", out.v[0], out.v[1], out.v[2]);
```

The printed result:

```text
v: -3 -3 -3
```

- **Method:** Subtracts matching parts.

### `rm_orbit_scale`

- **In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

- **Call:**

```c
int32_t rm_orbit_scale(double s, const double *a, rm_orbit_vector *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_scale_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `s` | `double` | see meaning | multiplier; any float value, with the unit needed for the calculation. |
| `a` | `const double *` | see meaning | three-part vector; any float parts in a common unit. Pass a pointer to three `double` values. It must not be null. |
| `out` | `rm_orbit_vector *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_vector` written to `out`. Fields: `v[3]`: the three parts, in the unit of the result. A vector whose unit is the product of the input units. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double a[3] = {1.0, 2.0, 3.0};
    rm_orbit_vector out;
    int32_t code = rm_orbit_scale(2.0, a, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("v: %.15g %.15g %.15g\n", out.v[0], out.v[1], out.v[2]);
```

The printed result:

```text
v: 2 4 6
```

- **Method:** Multiplies each vector part by the scalar.

### `rm_orbit_dot`

- **In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

- **Call:**

```c
int32_t rm_orbit_dot(const double *a, const double *b, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_dot_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `const double *` | see meaning | three-part vectors in the same frame; no range checks. Pass a pointer to three `double` values. It must not be null. |
| `b` | `const double *` | see meaning | three-part vectors in the same frame; no range checks. Pass a pointer to three `double` values. It must not be null. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. One number with the product of the input units. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double a[3] = {1.0, 2.0, 3.0};
    const double b[3] = {4.0, 5.0, 6.0};
    double out = 0.0;
    int32_t code = rm_orbit_dot(a, b, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
32
```

- **Method:** Sums the three matching-part products in a fixed order.

### `rm_orbit_cross`

- **In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

- **Call:**

```c
int32_t rm_orbit_cross(const double *a, const double *b, rm_orbit_vector *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cross_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `const double *` | see meaning | three-part vectors in the same frame; no range checks. Pass a pointer to three `double` values. It must not be null. |
| `b` | `const double *` | see meaning | three-part vectors in the same frame; no range checks. Pass a pointer to three `double` values. It must not be null. |
| `out` | `rm_orbit_vector *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_vector` written to `out`. Fields: `v[3]`: the three parts, in the unit of the result. A perpendicular vector with the product of the input units. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double a[3] = {1.0, 2.0, 3.0};
    const double b[3] = {4.0, 5.0, 6.0};
    rm_orbit_vector out;
    int32_t code = rm_orbit_cross(a, b, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("v: %.15g %.15g %.15g\n", out.v[0], out.v[1], out.v[2]);
```

The printed result:

```text
v: -3 6 -3
```

- **Method:** Uses the three cross-product differences in a fixed order.

### `rm_orbit_norm`

- **In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

- **Call:**

```c
int32_t rm_orbit_norm(const double *a, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_norm_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `const double *` | see meaning | three-part vector with a common unit; no range checks. Pass a pointer to three `double` values. It must not be null. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Nonnegative vector length in the input unit for finite inputs. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double a[3] = {1.0, 2.0, 3.0};
    double out = 0.0;
    int32_t code = rm_orbit_norm(a, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
3.74165738677394
```

- **Method:** Scales by the largest part before calculating the square root.

### `rm_orbit_classical_to_delaunay`

- **In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

- **Call:**

```c
int32_t rm_orbit_classical_to_delaunay(const rm_orbit_classical *elements, double mu, rm_orbit_delaunay *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_classical_to_delaunay_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `elements` | `const rm_orbit_classical *` | struct | elliptic classical input, with the fields and limits above. Pass a pointer to a `rm_orbit_classical`. It must not be null. Fields: `p`, `e`, `i`, `raan`, `argp`, `nu`. `elements.p` is finite and positive in `L`; `elements.e` is finite and nonnegative, dimensionless; `elements.i` is finite in `[0, pi]` rad; `elements.raan`, `elements.argp`, and `elements.nu` are finite angles in rad. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_delaunay *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_delaunay` written to `out`. Fields: `big_l`, `big_g`, `big_h`: action variables (L²/t); `l`, `g`, `h`: angles (rad). Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, or a calculated value is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_classical elements = {7000.0, 0.01, 0.9, 1.0, 2.0, 0.3};
    rm_orbit_delaunay out;
    int32_t code = rm_orbit_classical_to_delaunay(&elements, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("big_l: %.15g\n", out.big_l);
    (void)printf("big_g: %.15g\n", out.big_g);
    (void)printf("big_h: %.15g\n", out.big_h);
    (void)printf("l: %.15g\n", out.l);
    (void)printf("g: %.15g\n", out.g);
    (void)printf("h: %.15g\n", out.h);
```

The printed result:

```text
big_l: 52825.0143475047
big_g: 52822.3730307528
big_h: 32834.9136236274
l: 0.294131685088297
g: 2
h: 1
```

- **Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

### `rm_orbit_delaunay_to_classical`

- **In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

- **Call:**

```c
int32_t rm_orbit_delaunay_to_classical(const rm_orbit_delaunay *d, double mu, rm_orbit_classical *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_delaunay_to_classical_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `d` | `const rm_orbit_delaunay *` | struct |  Pass a pointer to a `rm_orbit_delaunay`. It must not be null. Fields: `big_l`, `big_g`, `big_h`, `l`, `g`, `h`. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_classical *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_classical` written to `out`. Fields: `p` (L), `e` (1), `i`, `raan`, `argp`, `nu` (rad). Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_delaunay d = {52800.0, 52000.0, 40000.0, 0.3, 1.0, 2.0};
    rm_orbit_classical out;
    int32_t code = rm_orbit_delaunay_to_classical(&d, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("p: %.15g\n", out.p);
    (void)printf("e: %.15g\n", out.e);
    (void)printf("i: %.15g\n", out.i);
    (void)printf("raan: %.15g\n", out.raan);
    (void)printf("argp: %.15g\n", out.argp);
    (void)printf("nu: %.15g\n", out.nu);
```

The printed result:

```text
p: 6783.7355819007
e: 0.173417017306964
i: 0.693159907576754
raan: 2
argp: 1
nu: 0.428543391266074
```

- **Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.

### `rm_orbit_lambert_multi`

- **In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:**

```c
int32_t rm_orbit_lambert_multi(const double *r1, const double *r2, double tof, double mu, int32_t direction, uint32_t revs, int32_t right_branch, rm_orbit_lambert_result *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_lambert_multi_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r1` | `const double *` | L | starting position vector in `L`; three finite parts and a nonzero vector. Pass a pointer to three `double` values. It must not be null. |
| `r2` | `const double *` | L | ending position vector in `L`; three finite parts and a nonzero vector. Pass a pointer to three `double` values. It must not be null. |
| `tof` | `double` | t | travel time in `t`; finite and greater than zero. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `direction` | `int32_t` | 1 | `int32_t` code: 0 is `RM_ORBIT_DIRECTION_PROGRADE`, 1 is `RM_ORBIT_DIRECTION_RETROGRADE`; no other value |
| `revs` | `uint32_t` | 1 | number of full revolutions; integer in `[0, 4294967295]`, dimensionless. (C type `uint32_t`) |
| `right_branch` | `int32_t` | 1 | `int32_t` flag: nonzero selects the right branch, zero the left branch. Boolean; `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0`. |
| `out` | `rm_orbit_lambert_result *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_lambert_result` written to `out`. Fields: `v1[3]`, `v2[3]`: velocities at the two ends (L/t). `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double r1[3] = {5000.0, 10000.0, 2100.0};
    const double r2[3] = {-14600.0, 2500.0, 7000.0};
    rm_orbit_lambert_result out;
    int32_t code = rm_orbit_lambert_multi(r1, r2, 40000.0, 398600.4418, RM_ORBIT_DIRECTION_PROGRADE, 1u, 0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("v1: %.15g %.15g %.15g\n", out.v1[0], out.v1[1], out.v1[2]);
    (void)printf("v2: %.15g %.15g %.15g\n", out.v2[0], out.v2[1], out.v2[2]);
```

The printed result:

```text
v1: -6.30544072057559 1.69032773762002 3.2761148637817
v2: -3.69864967228659 -4.26434395295476 -0.255578912747337
```

- **Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.

### `rm_orbit_lambert_min_energy`

- **In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

- **Call:**

```c
int32_t rm_orbit_lambert_min_energy(const double *r1, const double *r2, double mu, int32_t direction, rm_orbit_pair *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_lambert_min_energy_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r1` | `const double *` | L | starting position vector in `L`; three finite parts and a nonzero vector. Pass a pointer to three `double` values. It must not be null. |
| `r2` | `const double *` | L | ending position vector in `L`; three finite parts and a nonzero vector. Pass a pointer to three `double` values. It must not be null. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `direction` | `int32_t` | 1 | `int32_t` code: 0 is `RM_ORBIT_DIRECTION_PROGRADE`, 1 is `RM_ORBIT_DIRECTION_RETROGRADE`; no other value |
| `out` | `rm_orbit_pair *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `rm_orbit_pair` written to `out`. Fields: `axis`: semi-major axis of the minimum-energy path (L); `time`: its travel time (t). A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double r1[3] = {5000.0, 10000.0, 2100.0};
    const double r2[3] = {-14600.0, 2500.0, 7000.0};
    rm_orbit_pair out;
    int32_t code = rm_orbit_lambert_min_energy(r1, r2, 398600.4418, RM_ORBIT_DIRECTION_PROGRADE, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("axis: %.15g\n", out.axis);
    (void)printf("time: %.15g\n", out.time);
```

The printed result:

```text
axis: 12327.3701928107
time: 6676.23801540482
```

- **Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

### `rm_orbit_lambert_parabolic_time`

- **In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

- **Call:**

```c
int32_t rm_orbit_lambert_parabolic_time(const double *r1, const double *r2, double mu, int32_t direction, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_lambert_parabolic_time_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r1` | `const double *` | L | starting position vector in `L`; three finite parts and a nonzero vector. Pass a pointer to three `double` values. It must not be null. |
| `r2` | `const double *` | L | ending position vector in `L`; three finite parts and a nonzero vector. Pass a pointer to three `double` values. It must not be null. |
| `mu` | `double` | L³/t² | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `direction` | `int32_t` | 1 | `int32_t` code: 0 is `RM_ORBIT_DIRECTION_PROGRADE`, 1 is `RM_ORBIT_DIRECTION_RETROGRADE`; no other value |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** One `double` written to `out`. Parabolic transfer time in `t`. The return value is the status code.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`, `RM_ORBIT_NO_VALUE` or `RM_ORBIT_NO_CONVERGENCE`: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. To fix it, keep each argument inside the limits in the table. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double r1[3] = {5000.0, 10000.0, 2100.0};
    const double r2[3] = {-14600.0, 2500.0, 7000.0};
    double out = 0.0;
    int32_t code = rm_orbit_lambert_parabolic_time(r1, r2, 398600.4418, RM_ORBIT_DIRECTION_PROGRADE, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("%.15g\n", out);
```

The printed result:

```text
2761.37185462691
```

- **Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

### `rm_orbit_cr3bp_mass_ratio`

- **In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

- **Call:**

```c
int32_t rm_orbit_cr3bp_mass_ratio(double m1, double m2, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cr3bp_mass_ratio_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `m1` | `double` | see Meaning | mass of the larger body in any one unit; finite and greater than zero. |
| `m2` | `double` | see Meaning | mass of the smaller body in the same unit; finite, greater than zero and at most `m1`. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: `m1` or `m2` breaks the limits above. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out;
    int32_t code = rm_orbit_cr3bp_mass_ratio(1.0, 0.0123, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("ratio: %.9g\n", out);
```

The printed result:

```text
ratio: 0.0121505483
```

### `rm_orbit_cr3bp_angular_rate`

- **In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

- **Call:**

```c
int32_t rm_orbit_cr3bp_angular_rate(double mu_total, double a, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cr3bp_angular_rate_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `mu_total` | `double` | see Meaning | summed gravity strength in `m^3/s^2`; finite and greater than zero. |
| `a` | `double` | see Meaning | distance between the bodies in m; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The angular rate in rad/s. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or the result is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out;
    int32_t code = rm_orbit_cr3bp_angular_rate(398600.4418, 384400.0, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("rate: %.9g\n", out);
```

The printed result:

```text
rate: 2.64907235e-06
```

### `rm_orbit_cr3bp_time_to_si`

- **In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

- **Call:**

```c
int32_t rm_orbit_cr3bp_time_to_si(double t, double n, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cr3bp_time_to_si_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `t` | `double` | see Meaning | time in three-body units; finite. |
| `n` | `double` | see Meaning | angular rate in rad/s; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The time in s. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or the result is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out;
    int32_t code = rm_orbit_cr3bp_time_to_si(1.0, 2.6617e-6, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("t: %.9g\n", out);
```

The printed result:

```text
t: 375699.741
```

### `rm_orbit_cr3bp_time_from_si`

- **In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

- **Call:**

```c
int32_t rm_orbit_cr3bp_time_from_si(double t, double n, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cr3bp_time_from_si_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `t` | `double` | see Meaning | time in s; finite. |
| `n` | `double` | see Meaning | angular rate in rad/s; finite and greater than zero. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The time in three-body units. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or the result is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    double out;
    int32_t code = rm_orbit_cr3bp_time_from_si(375700.0, 2.6617e-6, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("t: %.9g\n", out);
```

The printed result:

```text
t: 1.00000069
```

### `rm_orbit_jacobi_constant`

- **In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

- **Call:**

```c
int32_t rm_orbit_jacobi_constant(const double *r, const double *v, double m, double *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_jacobi_constant_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `const double *` | see Meaning | position in distance units; three finite numbers, not at a body. |
| `v` | `const double *` | see Meaning | velocity in the rotating frame; three finite numbers. |
| `m` | `double` | see Meaning | mass ratio; finite, greater than zero and at most 1/2. |
| `out` | `double *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The Jacobi constant, a number without unit. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or a value is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double r[3] = {0.5, 0.3, 0.1};
    const double v[3] = {0.2, -0.1, 0.05};
    double out;
    int32_t code = rm_orbit_jacobi_constant(r, v, 0.01215058560962404, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("c: %.9g\n", out);
```

The printed result:

```text
c: 3.61167027
```

### `rm_orbit_cr3bp_acceleration`

- **In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

- **Call:**

```c
int32_t rm_orbit_cr3bp_acceleration(const double *r, const double *v, double m, rm_orbit_vector *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cr3bp_acceleration_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `const double *` | see Meaning | position in distance units; three finite numbers, not at a body. |
| `v` | `const double *` | see Meaning | velocity in the rotating frame; three finite numbers. |
| `m` | `double` | see Meaning | mass ratio; finite, greater than zero and at most 1/2. |
| `out` | `rm_orbit_vector *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The acceleration `[ax, ay, az]` in the same units. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or a value is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const double r[3] = {0.5, 0.3, 0.1};
    const double v[3] = {0.2, -0.1, 0.05};
    rm_orbit_vector out;
    int32_t code = rm_orbit_cr3bp_acceleration(r, v, 0.01215058560962404, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("x: %.9g\n", out.v[0]);
    (void)printf("y: %.9g\n", out.v[1]);
    (void)printf("z: %.9g\n", out.v[2]);
```

The printed result:

```text
x: -1.98984033
y: -1.47752907
z: -0.459176356
```

### `rm_orbit_lagrange_points`

- **In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

- **Call:**

```c
int32_t rm_orbit_lagrange_points(double m, rm_orbit_lagrange *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_lagrange_points_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `double` | see Meaning | mass ratio; finite, greater than zero and at most 1/2. |
| `out` | `rm_orbit_lagrange *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The five points `l1` to `l5`, each as `[x, y, z]` in distance units. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: `m` breaks the limits above, or the search does not converge in 200 steps. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    rm_orbit_lagrange out;
    int32_t code = rm_orbit_lagrange_points(0.01215058560962404, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("l1_x: %.9g\n", out.l1[0]);
    (void)printf("l2_x: %.9g\n", out.l2[0]);
    (void)printf("l3_x: %.9g\n", out.l3[0]);
    (void)printf("l4_y: %.9g\n", out.l4[1]);
```

The printed result:

```text
l1_x: 0.836915126
l2_x: 1.15568217
l3_x: -1.00506265
l4_y: 0.866025404
```

### `rm_orbit_cr3bp_to_si`

- **In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

- **Call:**

```c
int32_t rm_orbit_cr3bp_to_si(const rm_orbit_state *state, double a, double n, rm_orbit_state *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cr3bp_to_si_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | see Meaning | position and velocity in three-body units; finite numbers. |
| `a` | `double` | see Meaning | distance between the bodies in m; finite and greater than zero. |
| `n` | `double` | see Meaning | angular rate in rad/s; finite and greater than zero. |
| `out` | `rm_orbit_state *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The state in m and m/s. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or a value is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_state state = {{0.5, 0.3, 0.1}, {0.2, -0.1, 0.05}};
    rm_orbit_state out;
    int32_t code = rm_orbit_cr3bp_to_si(&state, 384400.0, 2.6617e-6, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("x: %.9g\n", out.r[0]);
    (void)printf("vx: %.9g\n", out.v[0]);
```

The printed result:

```text
x: 192200
vx: 0.204631496
```

### `rm_orbit_cr3bp_from_si`

- **In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

- **Call:**

```c
int32_t rm_orbit_cr3bp_from_si(const rm_orbit_state *state, double a, double n, rm_orbit_state *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_cr3bp_from_si_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | see Meaning | position in m and velocity in m/s; finite numbers. |
| `a` | `double` | see Meaning | distance between the bodies in m; finite and greater than zero. |
| `n` | `double` | see Meaning | angular rate in rad/s; finite and greater than zero. |
| `out` | `rm_orbit_state *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The state in three-body units. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or a value is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_state state = {{0.5, 0.3, 0.1}, {0.2, -0.1, 0.05}};
    rm_orbit_state out;
    int32_t code = rm_orbit_cr3bp_from_si(&state, 384400.0, 2.6617e-6, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("x: %.9g\n", out.r[0]);
    (void)printf("vx: %.9g\n", out.v[0]);
```

The printed result:

```text
x: 1.30072841e-06
vx: 0.19547333
```

### `rm_orbit_state_transition_matrix`

- **In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

- **Call:**

```c
int32_t rm_orbit_state_transition_matrix(const rm_orbit_state *state, double dt, double mu, rm_orbit_matrix6 *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_state_transition_matrix_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | see Meaning | position in `L` and velocity in `L/t`; finite, position not zero. |
| `dt` | `double` | see Meaning | time step in `t`; finite, may be negative. |
| `mu` | `double` | see Meaning | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_matrix6 *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** A 6 by 6 matrix of numbers, row by row. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or the propagation or an entry is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_state state = {{7000.0, 0.0, 0.0}, {0.0, 7.5, 1.0}};
    rm_orbit_matrix6 out;
    int32_t code = rm_orbit_state_transition_matrix(&state, 600.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("m00: %.9g\n", out.m[0]);
    (void)printf("m33: %.9g\n", out.m[21]);
```

The printed result:

```text
m00: 1.40179807
m33: 1.32137506
```

### `rm_orbit_propagate_covariance`

- **In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

- **Call:**

```c
int32_t rm_orbit_propagate_covariance(const rm_orbit_state *state, const rm_orbit_matrix6 *cov, double dt, double mu, rm_orbit_matrix6 *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_propagate_covariance_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | see Meaning | position in `L` and velocity in `L/t`; finite, position not zero. |
| `cov` | `const rm_orbit_matrix6 *` | see Meaning | 6 by 6 covariance of the state; finite, symmetric, no negative diagonal. |
| `dt` | `double` | see Meaning | time step in `t`; finite, may be negative. |
| `mu` | `double` | see Meaning | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_matrix6 *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or an entry is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_state state = {{7000.0, 0.0, 0.0}, {0.0, 7.5, 1.0}};
    rm_orbit_matrix6 cov = {{0}};
    cov.m[0] = 1e-6;
    cov.m[7] = 2e-6;
    cov.m[14] = 1.5e-6;
    cov.m[21] = 1e-12;
    cov.m[28] = 3e-12;
    cov.m[35] = 2e-12;
    rm_orbit_matrix6 out;
    int32_t code = rm_orbit_propagate_covariance(&state, &cov, 600.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("p00: %.9g\n", out.m[0]);
    (void)printf("p33: %.9g\n", out.m[21]);
```

The printed result:

```text
p00: 2.4498624e-06
p33: 4.17353249e-12
```

### `rm_orbit_propagate_covariance_with_noise`

- **In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

- **Call:**

```c
int32_t rm_orbit_propagate_covariance_with_noise(const rm_orbit_state *state, const rm_orbit_matrix6 *cov, const rm_orbit_matrix6 *noise, double dt, double mu, rm_orbit_matrix6 *out, rm_orbit_error_detail *detail);
```

The call `rm_orbit_propagate_covariance_with_noise_f32` has the same arguments, with `float` in place of `double`.

- **Inputs:**

| Name | C type | Unit | Meaning and limits |
|---|---|---|---|
| `state` | `const rm_orbit_state *` | see Meaning | position in `L` and velocity in `L/t`; finite, position not zero. |
| `cov` | `const rm_orbit_matrix6 *` | see Meaning | 6 by 6 covariance of the state; finite, symmetric, no negative diagonal. |
| `noise` | `const rm_orbit_matrix6 *` | see Meaning | 6 by 6 process noise to add; finite, symmetric, no negative diagonal. |
| `dt` | `double` | see Meaning | time step in `t`; finite, may be negative. |
| `mu` | `double` | see Meaning | gravity strength in `L^3/t^2`; finite and greater than zero. |
| `out` | `rm_orbit_matrix6 *` | see Result | Where the result goes. It must not be null. |
| `detail` | `rm_orbit_error_detail *` | none | Where the error detail goes. It may be null. |

- **Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. The return value is the status code. A vector, state or point set is one struct; a matrix is 36 numbers, row-major, in the field `m`.
- **Errors:** The function returns zero on success and leaves `out` unchanged on failure. These are the codes:

  - `RM_ORBIT_INVALID_INPUT`: An input breaks the limits above, or an entry is not finite. The status code also names the wrong argument (see [Errors](#errors)).
  - `RM_ORBIT_NULL_POINTER`: a required pointer is null. Pass a valid pointer for each argument except `detail`.

- **Example:** Put this code in `main`, after `#include "ricemath_orbit.h"` and `#include <stdio.h>`.

```c
    const rm_orbit_state state = {{7000.0, 0.0, 0.0}, {0.0, 7.5, 1.0}};
    rm_orbit_matrix6 cov = {{0}};
    cov.m[0] = 1e-6;
    cov.m[7] = 2e-6;
    cov.m[14] = 1.5e-6;
    cov.m[21] = 1e-12;
    cov.m[28] = 3e-12;
    cov.m[35] = 2e-12;
    rm_orbit_matrix6 out;
    int32_t code = rm_orbit_propagate_covariance_with_noise(&state, &cov, &cov, 600.0, 398600.4418, &out, NULL);
    if (code != RM_ORBIT_OK) {
        return 1;
    }
    (void)printf("p00: %.9g\n", out.m[0]);
    (void)printf("p33: %.9g\n", out.m[21]);
```

The printed result:

```text
p00: 3.4498624e-06
p33: 5.17353249e-12
```

## Errors

Zero means success. Otherwise the code is `kind + 256 * (position + 1)` when
an argument is identified, or `kind` alone when none is identified. Positions
start at zero in the C signature. A field of an input struct counts as the
position of that struct argument. For an encoded position, `code / 256 - 1`
recovers it; do not interpret that expression for a kind-only code.

| Kind | Constant | Name |
|---|---|---|
| 0 | `RM_ORBIT_OK` | `ok` |
| 1 | `RM_ORBIT_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_ORBIT_NO_VALUE` | `no_value` |
| 3 | `RM_ORBIT_NO_CONVERGENCE` | `no_convergence` |
| 4 | `RM_ORBIT_NULL_POINTER` | `null_pointer` |
| 5 | `RM_ORBIT_PANIC` | `panic` |
| 6 | `RM_ORBIT_UNKNOWN_ERROR` | `unknown_error` |

`rm_orbit_error_kind(code)` returns the low byte (`code & 255`).
`rm_orbit_error_kind_name(code)` accepts the complete code and returns the name
above, or `unknown` for an unrecognized kind. `rm_orbit_version()` returns the
core version string. The returned strings have static lifetime, end in a zero
byte, and must never be freed or modified.

These status codes and kind names are stable. You can use the integer status without asking for details.

### Error detail

Every mathematical call accepts `rm_orbit_error_detail *detail` as its last
argument. `rm_orbit_error_kind`, `rm_orbit_error_kind_name` and
`rm_orbit_version` have no detail argument. The same detail type serves both
precisions. Its size is 208 bytes, with this layout:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the return code. `set` holds validity bits for numeric fields:

| Bit constant | Value | Valid field |
|---|---|---|
| `RM_ORBIT_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_ORBIT_DETAIL_FOUND` | 2 | `found` |
| `RM_ORBIT_DETAIL_INDEX` | 4 | `index` |
| `RM_ORBIT_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_ORBIT_DETAIL_FOUND_VALUE` | 16 | `found_value` |

This version always writes `set = 0`: no numeric detail field is valid, and
those fields contain zero. `field` is the core input name, including a field
of an input struct (for example `p`); the status code identifies the C argument.
It is empty when no field applies. `reason` carries the core reason, or is empty
when the core has none. Both strings are UTF-8, end with a zero byte and have
zero-filled trailing bytes; truncation preserves a UTF-8 character boundary.
The whole detail struct is zero on success, even if it previously held an error.

A null `detail` is allowed and never produces a `null_pointer` code. Otherwise
it must point to aligned, writable storage for one struct and must not overlap
any other argument, including `out`. `out` may still equal an input struct of
the same type. Use a separate detail struct for each call in progress: never
share one between concurrent threads or tasks. The library stores no error state.

### Pointers, panics and threads

A successful call writes `out` once; errors leave it untouched. The call checks
required pointers for null, invokes the core, writes output on success, writes
details, then returns the status. Null `out` is checked before input evaluation;
a null required input or output gives `null_pointer` with its argument position.
A non-null pointer must be valid and aligned for its type, and Lambert arrays
must each have three readable values. The library cannot validate arbitrary
addresses or detect overlap; callers must satisfy the pointer contract.

With the default `std` feature, an unwinding core panic is caught and reported
as `panic`, leaving output untouched and writing details. Aborting panics cannot
be caught. The `no_std` microcontroller panic handler loops instead of returning.
Normal invalid inputs return status codes.

Concurrent calls are allowed: the library has no shared mutable state. Each
call needs its own output and detail storage, or externally synchronized access;
read-only inputs may be shared.

## Number types

`rm_orbit_NAME` takes `double`. The `_f32` form takes `float`, including
its input and output struct fields. The `_ratio` form takes `rm_ratio`, declared
as `struct { int64_t num; int64_t den; }`, for each real argument. A denominator
of zero is an error; either sign is accepted. Other parameters keep their types.

The `_i64` form takes `int64_t` for each real argument. An `int32_t` fits with
no loss. This form is necessary because C converts an `int64_t` to `double`
without a message, including above 2^53. Rounded forms refuse integers that
`double` cannot represent exactly, including an integer supplied as a ratio
such as `{9007199254740993, 1}`. Other ratios round once to `double`.

The shared [number-form list](number-forms.tsv) selects the available forms.
A formula marked exact returns a reduced `rm_ratio`; numerator or denominator
overflow in that C result is an error. Other forms return the same output type
as the plain function. Errors leave the output untouched. A `float` result
outside its finite range is an error.

For example, these calls all return status 0 (with `detail` set to `NULL`):

```c
double wide;
float single;
rm_ratio exact;
rm_orbit_constant_acceleration_time(3.0, 0.5, &wide, NULL); /* wide = 6 */
rm_orbit_constant_acceleration_time_f32(3.0f, 0.5f, &single, NULL); /* single = 6 */
rm_orbit_constant_acceleration_time_ratio(
    (rm_ratio){3, 1}, (rm_ratio){1, 2}, &exact, NULL); /* exact = {6, 1} */
rm_orbit_constant_acceleration_time_i64(3, 1, &exact, NULL); /* exact = {3, 1} */
```

Functions with floating-point struct or array inputs keep their existing forms:
the ABI has no ratio/integer layout or conversion buffer for those inputs.
The [exclusion list](c-number-form-exclusions.md) names these functions and their
reasons. A dash in the shared list also means that form is absent.

Arguments follow the Rust function's
order. A `State`, `Classical` or `Equinoctial` input is a pointer to a `const`
struct. Lambert's `r1` and `r2` point to three values each; `direction` is an
`int32_t` code. The final arguments are `out`, then `detail`.
All mathematical calls return an `int32_t` status; their value is written to `out`.
The three status/version helpers described below have no `out` or `detail`.

Use one length unit `L` and one time unit `t` throughout: `mu` is in `L^3/t^2`,
velocities are in `L/t`, and angles are in radians. No units are converted.
For example, km and s require `mu` in km³/s². Hyperbolic and parabolic mean
anomalies are dimensionless; elliptic mean and eccentric anomalies are radians.
Hyperbolic anomaly is dimensionless.

The value structs have these fields, in declaration order. The `_f32` variants use `float` in place of `double`. Arrays have three components. All are plain C structs with no owned memory.

| C type (double variant) | Fields and units |
|---|---|
| `rm_orbit_state` | `r[3]`: position (`L`); `v[3]`: velocity (`L/t`) |
| `rm_orbit_classical` | `p`: semi-latus rectum (`L`); `e`: eccentricity (dimensionless); `i`, `raan`, `argp`, `nu`: inclination, node longitude, periapsis argument, true anomaly (rad) |
| `rm_orbit_equinoctial` | `p` (`L`); `f`, `g`: eccentricity components (dimensionless); `h`, `k`: inclination components (dimensionless); `l`: true longitude (rad) |
| `rm_orbit_lambert_result` | `v1[3]`, `v2[3]`: endpoint velocities (`L/t`) |
| `rm_orbit_hohmann_result` | `dv1`, `dv2`: signed burns (`L/t`); `tof`: transfer time (`t`) |
| `rm_orbit_bielliptic_result` | `dv1`, `dv2`, `dv3`: signed burns (`L/t`); `tof`: total transfer time (`t`) |
| `rm_orbit_j2_rates_result` | `raan_dot`, `argp_dot`, `mean_anomaly_dot`: secular angular rates (rad/t), including mean motion in the last field |

`out` may equal an input struct of the same type, for example propagating a
state in place. Inputs are copied before the output write.

### Direction codes

| Direction constant | `int32_t` value |
|---|---|
| `RM_ORBIT_DIRECTION_PROGRADE` | 0 |
| `RM_ORBIT_DIRECTION_RETROGRADE` | 1 |

Any other direction value gives `invalid_input` for the `direction` argument.

## Accuracy

The Rust core was compared with a reference calculation that uses 60 decimal digits (the mpmath package). It was also compared with numpy and scipy values in 64-bit floats for part of the functions, and with round trips and conservation laws. The report covers 2,791 `double` rows and 2,776 `float` rows. The largest error is 49.92 times `eps * scale` for `double` and 4.562 times `eps * scale` for `float`. Here `eps` is the smallest float step and `scale` is the size of the answer. The limit of each row is set per function. It is not one accuracy promise for all inputs.

The C library adds no error. Each successful C result has the same bits as the Rust result. See [the validation report](https://github.com/ricemath/ricemath-orbit/blob/main/docs/validation-report.json).

### `rm_orbit_eccentric_from_mean_batch`

**In plain words:** Finds the helper-circle angles for a table of mean anomalies.

**Call:** `rm_orbit_eccentric_from_mean_batch` takes each input pointer followed by its `uint64_t` length, then `out`, `out_len`, and caller-owned `detail` (which may be NULL).

**Inputs:** Columns of `mean_anomaly` in radians and dimensionless `e` in `[0, 1)`; all lengths must equal `out_len`. Empty buffers may be NULL. Nonempty buffers must be valid and aligned, with output and detail disjoint from inputs and each other.

**Result:** Writes scalar results with identical bits and returns status zero on success. Row failures write NaN and finish the table before returning the first scalar error status, with `detail.index` and its validity bit set.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written. Length errors set `detail.expected` and `detail.found`; null nonempty buffers fail before evaluation.

**Method:** Calls `eccentric_from_mean` once per row, without changing arithmetic order or using fused multiply-add.

### `rm_orbit_true_from_mean_batch`

**In plain words:** Finds the direction angles for a table of mean anomalies.

**Call:** `rm_orbit_true_from_mean_batch` takes each input pointer followed by its `uint64_t` length, then `out`, `out_len`, and caller-owned `detail` (which may be NULL).

**Inputs:** Columns of `mean_anomaly` in radians and dimensionless nonnegative `e`; all lengths must equal `out_len`. Empty buffers may be NULL. Nonempty buffers must be valid and aligned, with output and detail disjoint from inputs and each other.

**Result:** Writes scalar results with identical bits and returns status zero on success. Row failures write NaN and finish the table before returning the first scalar error status, with `detail.index` and its validity bit set.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written. Length errors set `detail.expected` and `detail.found`; null nonempty buffers fail before evaluation.

**Method:** Calls `true_from_mean` once per row, without changing arithmetic order or using fused multiply-add.

### `rm_orbit_stumpff_c2_batch`

**In plain words:** Finds the Stumpff c2 coefficients for a table of universal variables.

**Call:** `rm_orbit_stumpff_c2_batch` takes each input pointer followed by its `uint64_t` length, then `out`, `out_len`, and caller-owned `detail` (which may be NULL).

**Inputs:** Columns of dimensionless `psi`; all lengths must equal `out_len`. Empty buffers may be NULL. Nonempty buffers must be valid and aligned, with output and detail disjoint from inputs and each other.

**Result:** Writes scalar results with identical bits and returns status zero on success. Row failures write NaN and finish the table before returning the first scalar error status, with `detail.index` and its validity bit set.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written. Length errors set `detail.expected` and `detail.found`; null nonempty buffers fail before evaluation.

**Method:** Calls `stumpff_c2` once per row, without changing arithmetic order or using fused multiply-add.

### `rm_orbit_cr3bp_angular_rate_batch`

**In plain words:** Finds the angular rates for a table of gravitational scales.

**Call:** `rm_orbit_cr3bp_angular_rate_batch` takes each input pointer followed by its `uint64_t` length, then `out`, `out_len`, and caller-owned `detail` (which may be NULL).

**Inputs:** Columns of positive `mu_total` in L^3/t^2 and positive separation `a` in L; all lengths must equal `out_len`. Empty buffers may be NULL. Nonempty buffers must be valid and aligned, with output and detail disjoint from inputs and each other.

**Result:** Writes scalar results with identical bits and returns status zero on success. Row failures write NaN and finish the table before returning the first scalar error status, with `detail.index` and its validity bit set.

**It fails when:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written. Length errors set `detail.expected` and `detail.found`; null nonempty buffers fail before evaluation.

**Method:** Calls `cr3bp_angular_rate` once per row, without changing arithmetic order or using fused multiply-add.

## Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u

## Release notes

The C library is in this repository only. It has no package release yet. The notes below show what a C user can see, newest first.

### Unreleased

- Read this page for each C function: plain words, call, inputs, result, errors, an example and the method. The [plain-language function guide](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/functions.md) has the same words.

### Rust 0.1.1 — 2026-12-08

- The core crate is on crates.io as `ricemath-orbit`. The C library calls this core, so its results follow it.

### Rust 0.1.0 — 2026-12-08

- The core calculates positions on circular, oval and open paths, predicts a later position and velocity, converts between state and orbit elements, solves Lambert transfers, plans Hohmann and bi-elliptic transfers and plane changes, and estimates J2 effects. The C library gives all of these in both float sizes.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on [the issues page](https://github.com/ricemath/ricemath-orbit/issues).

## Numbers with an uncertainty

Include `ricemath_orbit_uncertain.h` after `ricemath_orbit.h` to give each input a standard deviation. The plain functions above do not change. Every function of this page, except the 4 functions that read two-line element sets, has two more forms: `rm_orbit_<name>_u` for `double` and `rm_orbit_<name>_f32_u` for `float`. They keep the order of the plain parameters. Inputs are independent of each other.

- A real input becomes an `rm_measured` (`rm_measured_f32`): `{value, std_dev}`, passed by value.
- A struct of reals becomes a struct of measured fields: `rm_orbit_classical_u`, `rm_orbit_equinoctial_u`, `rm_orbit_delaunay_u` (add `_f32` for `float`).
- A result becomes an `rm_measured_out` (value, `std_dev`, `note`) or a struct of them: `rm_orbit_state_out_u`, `rm_orbit_classical_out_u`, `rm_orbit_delaunay_out_u`, `rm_orbit_hohmann_result_u`, `rm_orbit_bielliptic_result_u`, `rm_orbit_j2_rates_result_u`.
- Integer and direction arguments, such as `revs` of `phasing`, stay exact and keep their place.
- The error detail is last, as in the plain call.

```c
#include <stdio.h>
#include "ricemath_orbit.h"
#include "ricemath_orbit_uncertain.h"

int main(void) {
    rm_orbit_error_detail detail;

    /* Plain call and measured call, side by side. */
    rm_orbit_hohmann_result plain;
    if (rm_orbit_hohmann(6778.0, 42164.0, 398600.4418, &plain, &detail) != 0) {
        return 1;
    }

    rm_measured r1 = {6778.0, 1.0};
    rm_measured r2 = {42164.0, 5.0};
    rm_measured mu = {398600.4418, 0.0};
    rm_orbit_hohmann_result_u m;
    if (rm_orbit_hohmann_u(r1, r2, mu, &m, &detail) != 0) {
        return 2;
    }
    printf("plain dv1 %.6f\n", plain.dv1);
    printf("measured dv1 %.6f +- %.6f note %d (%s)\n", m.dv1.value, m.dv1.std_dev, m.dv1.note,
           rm_orbit_note_text(m.dv1.note));

    /* A bad standard deviation is an error; the result memory is not changed. */
    rm_measured bad = {6778.0, -1.0};
    int32_t status = rm_orbit_hohmann_u(bad, r2, mu, &m, &detail);
    printf("bad std_dev: code=%d field=%s\n", status, detail.field);
    return 0;
}
```

Output:

```text
plain dv1 2.397509
measured dv1 2.397509 +- 0.000292 note 0 (none)
bad std_dev: code=513 field=std_dev
```

### Units

`std_dev` has the unit of its value: length, time, speed or radians as in the plain call. For a difference of two temperatures or two angles, give the deviation of the difference in the unit of the difference. Use `0` for an exact input. When all inputs are exact, every `std_dev` is `0`.

### Notes

Read `note` even when the status is 0. A note of 0 means nothing to report. Else `kind = note % 256` and the input position is `note / 256 - 1`. Kind 1 (`RM_ORBIT_NOTE_NEAR_LIMIT`) says that the input is within 2 standard deviations of a limit; the value is valid. Kind 2 (`RM_ORBIT_NOTE_UNAVAILABLE`) says that this one field has no uncertainty value: its `value` and `std_dev` are NaN, while the other fields of the result are valid. `rm_orbit_note_text(note)` gives a static text; never free it.

### Failures

A negative, infinite or NaN `std_dev` gives status 1 with the field `std_dev`. Other errors have the codes of the plain call; a NULL pointer gives kind 4. When every output is unavailable the status is 2. On any error the result memory is not changed. Calls are safe on several threads when each call has its own result and detail.

### Lower-level form

Each function also has a `_propagate` form (and `_propagate_f32`) for inputs that are linked. It takes flat `value` and `std_dev` arrays, an optional row-major correlation matrix `corr` (NULL for independent inputs), and writes `out_value`, `out_std_dev`, `out_note` and, when not NULL, `out_grad`, one row of partial derivatives for each output. The measured `_u` calls give the same values as this form with `corr` set to NULL.

## Numerical precision and provenance

The plain f32 API rounds inputs to f32 before the Rust calculation. Arithmetic and transcendental results remain in the caller float type; libm supplies transcendental functions. The f64 API uses f64 arithmetic. An exact widening of an input for a domain check does not change this rule.

The numerical domains, units, singularities and error rules are those of the corresponding core function and its spec under `spec/`. Each method and its citation status are indexed under `docs/methods/` and `docs/bibliography/`. A binding transport test establishes agreement with the core, not an independent mathematical reference. Fresh oracle tests are identified separately in `docs/sverif/report.md`.

For the original two-body relations, source-text provenance is `read: none`, `locator: missing`. Later methods can have a different recorded read status; consult the method entry rather than assuming a source was read. No citation locator is supplied by this shared binding convention.

## Technical notes

This section is for people who maintain the C library.

- `capi/` is a thin layer over the Rust crate. Unsafe code is only at its C boundary. The core crate forbids unsafe code.
- Generate the header from the Rust C declarations with `python3 -I tools/gen_capi.py`. The gate checks that the committed header equals the generated header.
- The status codes and kind names are stable for bindings, including .NET, Java, Perl and Ada.
- The gate builds the C smoke test, compiles `capi/examples/example.c` against both libraries, and runs `capi/tests/doc_examples.rs`. That test compiles and runs each C block of this page and compares its output with the block after it.
- Tests in `capi/tests/` compare every exported function with the core on all test rows and on invalid inputs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
