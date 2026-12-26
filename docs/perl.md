# Math::RiceMath::Orbit, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

`Math::RiceMath::Orbit` is the Perl module of this library. It has one Perl function for each function of the
library. Each function exists for double precision and for single precision.

## Install

Install a prebuilt C library from the [project releases](https://github.com/ricemath/ricemath-orbit/releases).
Set `RICEMATH_ORBIT_LIB` to its full path, or install the library on the system library path. Then install the
Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Orbit):

```sh
cpanm Math::RiceMath::Orbit
```

You can also build the C library from a checkout and load the module from there.

1. Install Perl 5.20 or later. Perl runs on Linux, macOS and Windows, and so does this module.
2. Install the Perl module `FFI::Platypus`, version 2.00 or later. It loads the C library without a C compiler.
   For the tests of the module, also install `Test2::V0`.
3. Install Rust, and then build the C library from the top of the checkout:
   `cargo build --release -p ricemath-orbit-capi`. This makes `target/release/libricemath_orbit_capi.so`
   (`.dylib` on macOS, `.dll` on Windows).
4. Run Perl with the module directory on the path: `perl -Iperl/lib your_program.pl`.
5. To use a library file in another place, set the environment variable `RICEMATH_ORBIT_LIB` to its path.
   Without it, the module loads the release build in the checkout. If no library loads, a call throws
   `Math::RiceMath::Orbit::Error::LibraryNotFound`.

The import line names the functions that you want:

```perl
use Math::RiceMath::Orbit qw(true_from_mean hohmann);
```

## Quick start

The program below gets results from several functions. At the end, it calls `eccentric_from_true` with
`e = 1.0`, which is not allowed for that function, and it prints the error. Run it with
`perl perl/examples/example.pl`. The text block after it is the output of the program.

```perl
package main;

use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/../lib";

# Load at runtime so perl -c works before optional dependencies are installed.
require Math::RiceMath::Orbit;
Math::RiceMath::Orbit->import(
    qw(true_from_mean true_from_mean_f32 classical_to_state propagate hohmann lambert eccentric_from_true)
);

my $mu = 398600.4418;

sub show {
    my ( $label, @values ) = @_;
    return print "$label: ", join( q{ }, map { sprintf '%.15g', $_ } @values ), "\n";
}

printf "true_from_mean: %.15g\n",    true_from_mean( 1.0, 0.3 );
printf "true_from_mean_f32: %.6g\n", true_from_mean_f32( 1.0, 0.3 );
my $state
    = classical_to_state( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 },
    $mu );
show( 'classical_to_state r', @{ $state->{r} } );
show( 'classical_to_state v', @{ $state->{v} } );
my $next = propagate( $state, 600.0, $mu );
show( 'propagate r', @{ $next->{r} } );
show( 'propagate v', @{ $next->{v} } );
my $transfer = hohmann( 7000.0, 42164.0, $mu );
show( 'hohmann', @{$transfer}{qw(dv1 dv2 tof)} );
my $velocities = lambert( [ 1.0, 0.0, 0.0 ], [ 0.0, 1.0, 0.0 ], 1.0, 1.0, 0 );
show( 'lambert v1', @{ $velocities->{v1} } );
show( 'lambert v2', @{ $velocities->{v2} } );
my $done  = eval { eccentric_from_true( 1.0, 1.0 ); 1 };
my $error = $@;

if ( !$done && ref $error && $error->isa('Math::RiceMath::Orbit::Error') ) {
    printf "eccentric_from_true error: code=%d kind=%d name=%s position=%d field=%s\n",
        $error->status, $error->kind, $error->kind_name, $error->position, $error->field;
}
else {
    print "eccentric_from_true: no error\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->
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

The test `perl/t/20-docs.t` runs the program and compares its output with the text block.

## Functions

Use one length unit `L` and one time unit `t` for all inputs of one call. For example, use kilometres and
seconds. Then `mu` is in `L^3/t^2`, a velocity is in `L/t` and an angular rate is in `rad/t`. The library does
no unit conversion. Angles are in radians (`rad`). A radian is an angle unit in which one full turn is
`2 pi`.

Every function exists as `<name>` for double precision and as `<name>_f32` for single precision. Arguments are
positional. The input is copied, and the module does not change it.

### Shared types

- **Vector:** an array reference of three numbers, for example `[7000.0, 0.0, 0.0]`.
- **State hash:** `{ r => [x, y, z], v => [vx, vy, vz] }`. `r` is the position in `L`, and `v` is the velocity in
  `L/t`. All parts are finite. `r` is not the zero vector.
- **Classical hash:** `p e i raan argp nu`. `p` is the semi-latus rectum in `L`; it is finite and greater than
  zero. `e` is the eccentricity; it is finite and not negative. `i` is the inclination in `rad`; it is finite and
  between `0` and pi. `raan`, `argp` and `nu` are finite angles in `rad`.
- **Equinoctial hash:** `p f g h k l`. `p` is finite and greater than zero, in `L`. `f`, `g`, `h` and `k` are
  finite and have no unit. `l` is a finite angle in `rad`.
- **Delaunay hash:** `big_l big_g big_h l g h`. The first three are the actions in `L^2/t`. The last three are
  angles in `rad`.
- **Direction:** the integer `0` for prograde travel or `1` for retrograde travel.

All numbers are Perl numbers. A result that is a hash gives one key for each part.

### How the examples print

Each function section has an example. The example is one call. The text block after it shows the printed result:
a number prints with `%.15g`; a vector prints as `[a b c]`; a hash prints as `key=value` pairs in the order of
the key names, with a space between pairs.
The test `tests/perl_page.rs` runs each call and compares the result with the text block. The test
`perl/t/22-examples.t` does the same through the Perl module.

The Rust float methods are not in the Perl module. Use the Perl operators and functions for the same work.

<<<<<<< HEAD
Not in this language: to_f64, abs, min, max, copysign, round, sqrt, cbrt, hypot, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, atanh, is_nan, is_finite, cw_state_transition, cw_propagate, cw_two_impulse, hill_drift_per_orbit, hill_drift_rate, edelbaum_delta_v, edelbaum_start_yaw, constant_acceleration_time, oberth_excess_speed, ground_track_shift, repeat_ground_track_semi_major_axis
=======
Not in this language: to_f64, abs, min, max, copysign, round, sqrt, cbrt, hypot, exp, exp_m1, ln, ln_1p, sin, cos, tan, asin, acos, atan, atan2, sinh, cosh, tanh, asinh, atanh, is_nan, is_finite, cr3bp_mass_ratio, cr3bp_acceleration, jacobi_constant, lagrange_points, cr3bp_angular_rate, cr3bp_to_si, cr3bp_from_si, cr3bp_time_to_si, cr3bp_time_from_si, state_transition_matrix, propagate_covariance, propagate_covariance_with_noise
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

### Index of functions

| Perl function (f64, f32) | Arguments | Result |
|---|---|---|
| [`true_from_eccentric`](#true_from_eccentric), `true_from_eccentric_f32` | eccentric_anomaly, e | number |
| [`eccentric_from_true`](#eccentric_from_true), `eccentric_from_true_f32` | true_anomaly, e | number |
| [`mean_from_eccentric`](#mean_from_eccentric), `mean_from_eccentric_f32` | eccentric_anomaly, e | number |
| [`true_from_hyperbolic`](#true_from_hyperbolic), `true_from_hyperbolic_f32` | hyperbolic_anomaly, e | number |
| [`hyperbolic_from_true`](#hyperbolic_from_true), `hyperbolic_from_true_f32` | true_anomaly, e | number |
| [`mean_from_hyperbolic`](#mean_from_hyperbolic), `mean_from_hyperbolic_f32` | hyperbolic_anomaly, e | number |
| [`eccentric_from_mean`](#eccentric_from_mean), `eccentric_from_mean_f32` | mean_anomaly, e | number |
| [`hyperbolic_from_mean`](#hyperbolic_from_mean), `hyperbolic_from_mean_f32` | mean_anomaly, e | number |
| [`true_from_parabolic_mean`](#true_from_parabolic_mean), `true_from_parabolic_mean_f32` | mean_anomaly | number |
| [`parabolic_mean_from_true`](#parabolic_mean_from_true), `parabolic_mean_from_true_f32` | true_anomaly | number |
| [`true_from_mean`](#true_from_mean), `true_from_mean_f32` | mean_anomaly, e | number |
| [`stumpff_c2`](#stumpff_c2), `stumpff_c2_f32` | psi | number |
| [`stumpff_c3`](#stumpff_c3), `stumpff_c3_f32` | psi | number |
| [`j2_rates`](#j2_rates), `j2_rates_f32` | a, e, i, mu, j2, r_eq | hash raan_dot, argp_dot, mean_anomaly_dot |
| [`hohmann`](#hohmann), `hohmann_f32` | r1, r2, mu | hash dv1, dv2, tof |
| [`bielliptic`](#bielliptic), `bielliptic_f32` | r1, rb, r2, mu | hash dv1, dv2, dv3, tof |
| [`phasing`](#phasing), `phasing_f32` | r, phase, revs, mu | hash dv1, dv2, tof |
| [`plane_change`](#plane_change), `plane_change_f32` | v, angle | number |
| [`combined_plane_change`](#combined_plane_change), `combined_plane_change_f32` | v1, v2, angle | number |
| [`departure_delta_v`](#departure_delta_v), `departure_delta_v_f32` | r, v_inf, mu | number |
| [`rendezvous_phase_angle`](#rendezvous_phase_angle), `rendezvous_phase_angle_f32` | r1, r2, mu | number |
| [`sun_synchronous_inclination`](#sun_synchronous_inclination), `sun_synchronous_inclination_f32` | a, e, raan_dot, mu, j2, r_eq | number |
| [`sun_synchronous_semi_major_axis`](#sun_synchronous_semi_major_axis), `sun_synchronous_semi_major_axis_f32` | e, i, raan_dot, mu, j2, r_eq | number |
| [`nodal_period`](#nodal_period), `nodal_period_f32` | a, e, i, mu, j2, r_eq | number |
| [`apsidal_period`](#apsidal_period), `apsidal_period_f32` | a, e, i, mu, j2, r_eq | number |
| [`time_of_flight`](#time_of_flight), `time_of_flight_f32` | p, e, nu1, nu2, mu | number |
| [`true_at_time`](#true_at_time), `true_at_time_f32` | p, e, nu0, dt, mu | number |
| [`flight_path_angle`](#flight_path_angle), `flight_path_angle_f32` | e, nu | number |
| [`radius_at_true`](#radius_at_true), `radius_at_true_f32` | p, e, nu | number |
| [`speed_at_true`](#speed_at_true), `speed_at_true_f32` | p, e, nu, mu | number |
| [`true_at_radius`](#true_at_radius), `true_at_radius_f32` | p, e, r | number |
| [`classical_to_state`](#classical_to_state), `classical_to_state_f32` | elements, mu | state hash |
| [`state_to_classical`](#state_to_classical), `state_to_classical_f32` | state, mu | classical hash |
| [`classical_to_delaunay`](#classical_to_delaunay), `classical_to_delaunay_f32` | elements, mu | Delaunay hash |
| [`delaunay_to_classical`](#delaunay_to_classical), `delaunay_to_classical_f32` | d, mu | classical hash |
| [`equinoctial_to_state`](#equinoctial_to_state), `equinoctial_to_state_f32` | elements, mu | state hash |
| [`state_to_equinoctial`](#state_to_equinoctial), `state_to_equinoctial_f32` | state, mu | equinoctial hash |
| [`classical_to_equinoctial`](#classical_to_equinoctial), `classical_to_equinoctial_f32` | elements | equinoctial hash |
| [`equinoctial_to_classical`](#equinoctial_to_classical), `equinoctial_to_classical_f32` | elements | classical hash |
| [`mean_longitude_from_true`](#mean_longitude_from_true), `mean_longitude_from_true_f32` | f, g, true_longitude | number |
| [`eccentric_longitude_from_mean`](#eccentric_longitude_from_mean), `eccentric_longitude_from_mean_f32` | f, g, mean_longitude | number |
| [`true_longitude_from_mean`](#true_longitude_from_mean), `true_longitude_from_mean_f32` | f, g, mean_longitude | number |
| [`lambert`](#lambert), `lambert_f32` | r1, r2, tof, mu, direction | hash v1, v2 (vectors) |
| [`lambert_multi`](#lambert_multi), `lambert_multi_f32` | r1, r2, tof, mu, direction, revs, right_branch | hash v1, v2 (vectors) |
| [`lambert_izzo`](#lambert_izzo), `lambert_izzo_f32` | r1, r2, tof, mu, direction | hash v1, v2 (vectors) |
| [`lambert_izzo_multi`](#lambert_izzo_multi), `lambert_izzo_multi_f32` | r1, r2, tof, mu, direction, revs, right_branch | hash v1, v2 (vectors) |
<<<<<<< HEAD
| [`cr3bp_mass_ratio`](#cr3bp_mass_ratio), `cr3bp_mass_ratio_f32` | m1, m2 | see the section |
| [`cr3bp_angular_rate`](#cr3bp_angular_rate), `cr3bp_angular_rate_f32` | a, mu | see the section |
| [`cr3bp_time_to_si`](#cr3bp_time_to_si), `cr3bp_time_to_si_f32` | t, n | see the section |
| [`cr3bp_time_from_si`](#cr3bp_time_from_si), `cr3bp_time_from_si_f32` | t, n | see the section |
| [`cr3bp_to_si`](#cr3bp_to_si), `cr3bp_to_si_f32` | state, a, n | see the section |
| [`cr3bp_from_si`](#cr3bp_from_si), `cr3bp_from_si_f32` | state, a, n | see the section |
| [`cr3bp_acceleration`](#cr3bp_acceleration), `cr3bp_acceleration_f32` | r, v, m | see the section |
| [`jacobi_constant`](#jacobi_constant), `jacobi_constant_f32` | r, v, m | see the section |
| [`lagrange_points`](#lagrange_points), `lagrange_points_f32` | m | see the section |
| [`state_transition_matrix`](#state_transition_matrix), `state_transition_matrix_f32` | state, dt, mu | see the section |
| [`propagate_covariance`](#propagate_covariance), `propagate_covariance_f32` | state, cov, dt, mu | see the section |
| [`propagate_covariance_with_noise`](#propagate_covariance_with_noise), `propagate_covariance_with_noise_f32` | state, cov, noise, dt, mu | see the section |
=======
| [`hill_drift_per_orbit`](#hill_drift_per_orbit), `hill_drift_per_orbit_f32` | da | number |
| [`hill_drift_rate`](#hill_drift_rate), `hill_drift_rate_f32` | n, da | number |
| [`edelbaum_delta_v`](#edelbaum_delta_v), `edelbaum_delta_v_f32` | v0, vf, di | number |
| [`edelbaum_start_yaw`](#edelbaum_start_yaw), `edelbaum_start_yaw_f32` | v0, vf, di | number |
| [`constant_acceleration_time`](#constant_acceleration_time), `constant_acceleration_time_f32` | dv, a | number |
| [`oberth_excess_speed`](#oberth_excess_speed), `oberth_excess_speed_f32` | v_inf, dv, rp, mu | number |
| [`ground_track_shift`](#ground_track_shift), `ground_track_shift_f32` | period, omega | number |
| [`cw_state_transition`](#cw_state_transition), `cw_state_transition_f32` | n, t | array of 6 arrays |
| [`cw_propagate`](#cw_propagate), `cw_propagate_f32` | state, n, t | hash r, v |
| [`cw_two_impulse`](#cw_two_impulse), `cw_two_impulse_f32` | state, n, tof | hash v1, v2 |
| [`repeat_ground_track_semi_major_axis`](#repeat_ground_track_semi_major_axis), `repeat_ground_track_semi_major_axis_f32` | revs, days, omega, mu | number |
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932
| [`lambert_min_energy`](#lambert_min_energy), `lambert_min_energy_f32` | r1, r2, mu, direction | hash axis, time |
| [`lambert_parabolic_time`](#lambert_parabolic_time), `lambert_parabolic_time_f32` | r1, r2, mu, direction | number |
| [`universal_anomaly`](#universal_anomaly), `universal_anomaly_f32` | r0, rv0, alpha, dt, mu | number |
| [`propagate`](#propagate), `propagate_f32` | state, dt, mu | state hash |
| [`propagate_j2_secular`](#propagate_j2_secular), `propagate_j2_secular_f32` | elements, dt, mu, j2, r_eq | classical hash |
| [`add`](#add), `add_f32` | a, b | vector |
| [`sub`](#sub), `sub_f32` | a, b | vector |
| [`scale`](#scale), `scale_f32` | s, a | vector |
| [`dot`](#dot), `dot_f32` | a, b | number |
| [`cross`](#cross), `cross_f32` | a, b | vector |
| [`norm`](#norm), `norm_f32` | a | number |

### `true_from_eccentric`

- **In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

- **Call:** `true_from_eccentric($eccentric_anomaly, $e)`. For single precision, call `true_from_eccentric_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | number | none | eccentric anomaly in rad | any finite value |
| `e` | number | dimensionless | dimensionless eccentricity | finite in `[0, 1)` |

- **Result:** A number. True anomaly in rad, with full turns retained.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
true_from_eccentric( 1.0, 0.3 )
```

```text
1.27992405470625
```

- **Method:** Uses a half-angle correction that stays accurate near a parabola.

### `eccentric_from_true`

- **In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

- **Call:** `eccentric_from_true($true_anomaly, $e)`. For single precision, call `eccentric_from_true_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | number | none | true anomaly in rad | any finite value |
| `e` | number | dimensionless | dimensionless eccentricity | finite in `[0, 1)` |

- **Result:** A number. Eccentric anomaly in rad, with full turns retained.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
eccentric_from_true( 1.0, 0.3 )
```

```text
0.76252338611601
```

- **Method:** Uses the inverse half-angle correction.

### `mean_from_eccentric`

- **In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

- **Call:** `mean_from_eccentric($eccentric_anomaly, $e)`. For single precision, call `mean_from_eccentric_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | number | none | eccentric anomaly in rad | any finite value |
| `e` | number | dimensionless | dimensionless eccentricity | finite in `[0, 1)` |

- **Result:** A number. Elliptic mean anomaly in rad, with full turns retained.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
mean_from_eccentric( 1.0, 0.3 )
```

```text
0.747558704557631
```

- **Method:** Evaluates Kepler's equation with a series near zero.

### `true_from_hyperbolic`

- **In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

- **Call:** `true_from_hyperbolic($hyperbolic_anomaly, $e)`. For single precision, call `true_from_hyperbolic_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | number | dimensionless | dimensionless hyperbolic anomaly | any finite value |
| `e` | number | dimensionless | dimensionless eccentricity | finite and greater than one |

- **Result:** A number. True anomaly in rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
true_from_hyperbolic( 1.0, 1.5 )
```

```text
1.60357258003599
```

- **Method:** Uses hyperbolic half-angle functions.

### `hyperbolic_from_true`

- **In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

- **Call:** `hyperbolic_from_true($true_anomaly, $e)`. For single precision, call `hyperbolic_from_true_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | number | none | true anomaly | it must lie strictly between the hyperbola's asymptotes in rad; any finite value |
| `e` | number | dimensionless | dimensionless eccentricity | finite and greater than one |

- **Result:** A number. Dimensionless hyperbolic anomaly.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the direction is at; beyond an asymptote. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: the answer is not finite; full turns are not accepted. Use smaller or less extreme inputs.

- **Example:**

```perl
hyperbolic_from_true( 1.0, 1.5 )
```

```text
0.498713495861416
```

- **Method:** Uses the inverse hyperbolic half-angle relation.

### `mean_from_hyperbolic`

- **In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

- **Call:** `mean_from_hyperbolic($hyperbolic_anomaly, $e)`. For single precision, call `mean_from_hyperbolic_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | number | dimensionless | dimensionless hyperbolic anomaly | any finite value |
| `e` | number | dimensionless | dimensionless eccentricity | finite and greater than one |

- **Result:** A number. Dimensionless hyperbolic mean anomaly.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
mean_from_hyperbolic( 1.0, 1.5 )
```

```text
0.762801790465702
```

- **Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

### `eccentric_from_mean`

- **In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

- **Call:** `eccentric_from_mean($mean_anomaly, $e)`. For single precision, call `eccentric_from_mean_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | number | none | elliptic mean anomaly in rad | any finite value |
| `e` | number | dimensionless | dimensionless eccentricity | finite in `[0, 1)` |

- **Result:** A number. Eccentric anomaly in rad, with full turns retained.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
eccentric_from_mean( 1.0, 0.3 )
```

```text
1.28809131321184
```

- **Method:** Solves Kepler's equation with bounded Newton steps.

### `hyperbolic_from_mean`

- **In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

- **Call:** `hyperbolic_from_mean($mean_anomaly, $e)`. For single precision, call `hyperbolic_from_mean_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | number | dimensionless | dimensionless hyperbolic mean anomaly | any finite value |
| `e` | number | dimensionless | dimensionless eccentricity | finite and greater than one |

- **Result:** A number. Dimensionless hyperbolic anomaly.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
hyperbolic_from_mean( 1.0, 1.5 )
```

```text
1.16163544450461
```

- **Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.

### `true_from_parabolic_mean`

- **In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

- **Call:** `true_from_parabolic_mean($mean_anomaly)`. For single precision, call `true_from_parabolic_mean_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | number | dimensionless | dimensionless parabolic mean anomaly from Barker's equation | any finite value |

- **Result:** A number. True anomaly in rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
true_from_parabolic_mean( 1.0 )
```

```text
1.37091962104645
```

- **Method:** Solves Barker's cubic relation with inverse hyperbolic functions.

### `parabolic_mean_from_true`

- **In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

- **Call:** `parabolic_mean_from_true($true_anomaly)`. For single precision, call `parabolic_mean_from_true_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | number | none | true anomaly, with magnitude less than mathematical pi in rad | any finite value |

- **Result:** A number. Dimensionless parabolic mean anomaly.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: lies at; beyond the parabolic asymptote; while `f32::PI` lies outside. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: the angle is not finite; gives an answer that is not finite; `f64::PI` lies inside mathematical pi. Use smaller or less extreme inputs.

- **Example:**

```perl
parabolic_mean_from_true( 1.0 )
```

```text
0.600649828874345
```

- **Method:** Evaluates Barker's equation from the tangent of half the angle.

### `true_from_mean`

- **In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

- **Call:** `true_from_mean($mean_anomaly, $e)`. For single precision, call `true_from_mean_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | number | dimensionless | finite mean anomaly | rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola |
| `e` | number | dimensionless | dimensionless eccentricity | finite and at least zero |

- **Result:** A number. True anomaly in rad; full turns are retained for an ellipse.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
true_from_mean( 1.0, 0.3 )
```

```text
1.5937661331096
```

- **Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

### `stumpff_c2`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:** `stumpff_c2($psi)`. For single precision, call `stumpff_c2_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | number | dimensionless | dimensionless universal-variable argument `alpha * chi^2` | any finite value |

- **Result:** A number. Dimensionless helper value; at zero the value is one half.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: the result overflows the selected float type. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: the input is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
stumpff_c2( 1.0 )
```

```text
0.45969769413186
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `stumpff_c3`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:** `stumpff_c3($psi)`. For single precision, call `stumpff_c3_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | number | dimensionless | dimensionless universal-variable argument `alpha * chi^2` | any finite value |

- **Result:** A number. Dimensionless helper value; at zero the value is one sixth.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: the result overflows the selected float type. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: the input is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
stumpff_c3( 1.0 )
```

```text
0.158529015192103
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `j2_rates`

- **In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

- **Call:** `j2_rates($a, $e, $i, $mu, $j2, $r_eq)`. For single precision, call `j2_rates_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | `L` | semi-major axis | finite and greater than zero |
| `e` | number | dimensionless | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | none | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | number | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** Hash reference. `raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
j2_rates( 7000.0, 0.01, 0.9, 398600.4418, 0.00108263, 6378.137 )
```

```text
argp_dot=6.77415439721223e-07 mean_anomaly_dot=0.0010781233184768 raan_dot=-9.03627802617611e-07
```

- **Method:** Evaluates the first-order secular J2 relations.

### `hohmann`

- **In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

- **Call:** `hohmann($r1, $r2, $mu)`. For single precision, call `hohmann_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | number | `L` | starting circular radius | finite and greater than zero |
| `r2` | number | `L` | ending circular radius | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference. `dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
hohmann( 7000.0, 42164.0, 398600.4418 )
```

```text
dv1=2.3367957823862 dv2=1.43393145091793 tof=19178.154205709
```

- **Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

### `bielliptic`

- **In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

- **Call:** `bielliptic($r1, $rb, $r2, $mu)`. For single precision, call `bielliptic_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | number | `L` | starting circular radius | finite and greater than zero |
| `rb` | number | `L` | intermediate apoapsis radius | finite and greater than zero. It must be at least both `r1` and `r2` |
| `r2` | number | `L` | ending circular radius | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference. `dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
bielliptic( 7000.0, 100000.0, 42164.0, 398600.4418 )
```

```text
dv1=2.77069837728381 dv2=0.815486157546644 dv3=-0.572185945888535 tof=155877.926148651
```

- **Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

### `phasing`

- **In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

- **Call:** `phasing($r, $phase, $revs, $mu)`. For single precision, call `phasing_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | `L` | circular radius | finite and greater than zero |
| `phase` | number | none | target angular lead in rad | finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period |
| `revs` | unsigned integer | dimensionless | temporary-orbit revolution count | integer from 0 to 4294967295 |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference. `dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the temporary period; other apsis is not positive. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
phasing( 7000.0, 0.5, 2, 398600.4418 )
```

```text
dv1=0.104242939095984 dv2=0.104242939095984 tof=11193.2146584815
```

- **Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

### `plane_change`

- **In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

- **Call:** `plane_change($v, $angle)`. For single precision, call `plane_change_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number | `L/t` | speed before and after the turn | finite and at least zero |
| `angle` | number | none | angle between the old and new velocity directions in rad | finite in `[0, pi]` |

- **Result:** A number. Nonnegative delta-v magnitude in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
plane_change( 7.5, 0.1 )
```

```text
0.749687539060175
```

- **Method:** Uses the sine of half the turn angle.

### `combined_plane_change`

- **In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

- **Call:** `combined_plane_change($v1, $v2, $angle)`. For single precision, call `combined_plane_change_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v1` | number | `L/t` | speed before the burn | finite and at least zero |
| `v2` | number | `L/t` | speed after the burn | finite and at least zero |
| `angle` | number | none | angle between the old and new velocity directions in rad | finite in `[0, pi]` |

- **Result:** A number. Nonnegative delta-v magnitude in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
combined_plane_change( 7.5, 3.07, 0.5 )
```

```text
5.02615389984711
```

- **Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

### `departure_delta_v`

- **In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

- **Call:** `departure_delta_v($r, $v_inf, $mu)`. For single precision, call `departure_delta_v_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | `L` | starting circular radius | finite and greater than zero |
| `v_inf` | number | `L/t` | speed remaining far from the central body | finite and at least zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** A number. Departure delta-v magnitude in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
departure_delta_v( 7000.0, 3.0, 398600.4418 )
```

```text
3.53933531446044
```

- **Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

### `rendezvous_phase_angle`

- **In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

- **Call:** `rendezvous_phase_angle($r1, $r2, $mu)`. For single precision, call `rendezvous_phase_angle_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | number | `L` | starting circular radius | finite and greater than zero |
| `r2` | number | `L` | target circular radius | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** A number. Target lead angle in rad, without wrapping; a negative value means the target is behind.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
rendezvous_phase_angle( 7000.0, 42164.0, 398600.4418 )
```

```text
1.74309099036773
```

- **Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.

### `sun_synchronous_inclination`

- **In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

- **Call:** `sun_synchronous_inclination($a, $e, $raan_dot, $mu, $j2, $r_eq)`. For single precision, call `sun_synchronous_inclination_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | `L` | semi-major axis | finite and greater than zero |
| `e` | number | dimensionless | dimensionless eccentricity | finite in `[0, 1)` |
| `raan_dot` | number | `rad/t` | desired node longitude rate | any finite value |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | number | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** A number. Inclination in `[0, pi]` rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the J2 rate factor is zero; the desired rate is unreachable. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
sun_synchronous_inclination( 7000.0, 0.01, 1.99e-7, 398600.4418, 0.00108263, 6378.137 )
```

```text
1.70812059879746
```

- **Method:** Inverts the first-order J2 node rate with inverse cosine.

### `sun_synchronous_semi_major_axis`

- **In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

- **Call:** `sun_synchronous_semi_major_axis($e, $i, $raan_dot, $mu, $j2, $r_eq)`. For single precision, call `sun_synchronous_semi_major_axis_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | dimensionless | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | none | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `raan_dot` | number | `rad/t` | desired node longitude rate | any finite value |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | number | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** A number. Semi-major axis in `L`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the desired rate is zero; no positive axis can give that rate. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
sun_synchronous_semi_major_axis( 0.01, 1.7, 1.99e-7, 398600.4418, 0.00108263, 6378.137 )
```

```text
6879.85520549108
```

- **Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

### `nodal_period`

- **In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

- **Call:** `nodal_period($a, $e, $i, $mu, $j2, $r_eq)`. For single precision, call `nodal_period_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | `L` | semi-major axis | finite and greater than zero |
| `e` | number | dimensionless | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | none | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | number | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** A number. Node-to-node period in `t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the summed rate is not positive. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
nodal_period( 7000.0, 0.01, 0.9, 398600.4418, 0.00108263, 6378.137 )
```

```text
5824.23158387079
```

- **Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

### `apsidal_period`

- **In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

- **Call:** `apsidal_period($a, $e, $i, $mu, $j2, $r_eq)`. For single precision, call `apsidal_period_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | `L` | semi-major axis | finite and greater than zero |
| `e` | number | dimensionless | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | none | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | number | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** A number. Periapsis rotation period in `t`, using the magnitude of its rate.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the periapsis argument rate is zero. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
apsidal_period( 7000.0, 0.01, 0.9, 398600.4418, 0.00108263, 6378.137 )
```

```text
9275231.91642238
```

- **Method:** Divides a full turn by the magnitude of the periapsis argument rate.

### `time_of_flight`

- **In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

- **Call:** `time_of_flight($p, $e, $nu1, $nu2, $mu)`. For single precision, call `time_of_flight_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | `L` | semi-latus rectum | finite and greater than zero |
| `e` | number | dimensionless | dimensionless eccentricity | finite and at least zero |
| `nu1` | number | none | starting true anomaly in rad | any finite value |
| `nu2` | number | none | ending true anomaly in rad | any finite value |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** A number. Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; an endpoint is at; beyond an open-path asymptote. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
time_of_flight( 7000.0, 0.1, 0.0, 1.0, 398600.4418 )
```

```text
789.61853389862
```

- **Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

### `true_at_time`

- **In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

- **Call:** `true_at_time($p, $e, $nu0, $dt, $mu)`. For single precision, call `true_at_time_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | `L` | semi-latus rectum | finite and greater than zero |
| `e` | number | dimensionless | dimensionless eccentricity | finite and at least zero |
| `nu0` | number | none | starting true anomaly in rad | any finite value |
| `dt` | number | `t` | time step | finite, with either sign or zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** A number. True anomaly in `(-pi, pi]` rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the starting point is beyond an asymptote; a calculation. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: equation search fails. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
true_at_time( 7000.0, 0.1, 0.0, 600.0, 398600.4418 )
```

```text
0.768939511335266
```

- **Method:** Advances mean anomaly with time and solves for true anomaly.

### `flight_path_angle`

- **In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

- **Call:** `flight_path_angle($e, $nu)`. For single precision, call `flight_path_angle_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | dimensionless | dimensionless eccentricity | finite and at least zero |
| `nu` | number | none | true anomaly in rad | any finite value |

- **Result:** A number. Flight-path angle in rad; positive for motion away from the centre.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the conic radius denominator is nonpositive. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
flight_path_angle( 0.1, 1.0 )
```

```text
0.0796647083316253
```

- **Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

### `radius_at_true`

- **In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

- **Call:** `radius_at_true($p, $e, $nu)`. For single precision, call `radius_at_true_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | `L` | semi-latus rectum | finite and greater than zero |
| `e` | number | dimensionless | dimensionless eccentricity | finite and at least zero |
| `nu` | number | none | true anomaly in rad | any finite value |

- **Result:** A number. Radius in `L`, measured from the centre rather than the surface.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the conic radius denominator is nonpositive. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
radius_at_true( 7000.0, 0.1, 1.0 )
```

```text
6641.17574322595
```

- **Method:** Evaluates the conic radius relation.

### `speed_at_true`

- **In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

- **Call:** `speed_at_true($p, $e, $nu, $mu)`. For single precision, call `speed_at_true_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | `L` | semi-latus rectum | finite and greater than zero |
| `e` | number | dimensionless | dimensionless eccentricity | finite and at least zero |
| `nu` | number | none | true anomaly in rad | any finite value |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** A number. Speed in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the conic radius denominator is nonpositive. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
speed_at_true( 7000.0, 0.1, 1.0, 398600.4418 )
```

```text
7.97907436256075
```

- **Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

### `true_at_radius`

- **In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

- **Call:** `true_at_radius($p, $e, $r)`. For single precision, call `true_at_radius_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | `L` | semi-latus rectum | finite and greater than zero |
| `e` | number | dimensionless | dimensionless eccentricity | finite and at least zero |
| `r` | number | `L` | required radius | finite and greater than zero |

- **Result:** A number. Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the path is a circle; the radius is unreachable. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
true_at_radius( 7000.0, 0.1, 7500.0 )
```

```text
2.30052398302186
```

- **Method:** Inverts the conic radius relation with inverse cosine.

### `classical_to_state`

- **In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

- **Call:** `classical_to_state($elements, $mu)`. For single precision, call `classical_to_state_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | Classical hash | see Shared types | classical input | every key present; see [Shared types](#shared-types) |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference (state hash). A state hash with position in `L` and velocity in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the angle has no point on the conic. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
classical_to_state( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 }, 398600.4418 )
```

```text
r=[-5818.76144880401 -1323.08041215003 2284.33956674775] v=[0.533606787263951 -7.84531023708158 -2.56098622488421]
```

- **Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

### `state_to_classical`

- **In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

- **Call:** `state_to_classical($state, $mu)`. For single precision, call `state_to_classical_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | State hash | see Shared types | state input | every key present; see [Shared types](#shared-types) |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference (classical hash). Classical elements with the units and principal angle ranges above.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; motion is purely radial and has no orbit plane. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
state_to_classical( { r => [7000.0, 0.0, 0.0], v => [0.0, 7.5, 1.0] }, 398600.4418 )
```

```text
argp=0 e=0.00539276421845658 i=0.132551532296674 nu=0 p=7037.7493495292 raan=0
```

- **Method:** Uses angular momentum and the eccentricity vector.

### `classical_to_delaunay`

- **In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

- **Call:** `classical_to_delaunay($elements, $mu)`. For single precision, call `classical_to_delaunay_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | Classical hash | see Shared types | elliptic classical input | every key present; see [Shared types](#shared-types) |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference (Delaunay hash). Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
classical_to_delaunay( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 }, 398600.4418 )
```

```text
big_g=52822.3730307528 big_h=46355.993449457 big_l=53088.4823876349 g=2 h=1 l=0.244889699818456
```

- **Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

### `delaunay_to_classical`

- **In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

- **Call:** `delaunay_to_classical($d, $mu)`. For single precision, call `delaunay_to_classical_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | Delaunay hash | `L^3/t^2` | gravity strength | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference (classical hash). Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the ellipse is not representable. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search fails. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
delaunay_to_classical( { big_l => 53000.0, big_g => 52000.0, big_h => 45000.0, l => 0.5, g => 1.0, h => 2.0 }, 398600.4418 )
```

```text
argp=1 e=0.193338693697351 i=0.524878933501675 nu=0.732433704331145 p=6783.7355819007 raan=2
```

- **Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.

### `equinoctial_to_state`

- **In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

- **Call:** `equinoctial_to_state($elements, $mu)`. For single precision, call `equinoctial_to_state_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | Equinoctial hash | see Shared types | equinoctial input | every key present; see [Shared types](#shared-types) |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference (state hash). A state hash with position in `L` and velocity in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the longitude gives a nonpositive radius denominator. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
equinoctial_to_state( { p => 7000.0, f => 0.05, g => 0.02, h => 0.1, k => 0.05, l => 1.0 }, 398600.4418 )
```

```text
r=[3661.09575518189 5567.20794023902 756.791911422396] v=[-6.42460911344453 4.30225896575977 1.52193691594573]
```

- **Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

### `state_to_equinoctial`

- **In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

- **Call:** `state_to_equinoctial($state, $mu)`. For single precision, call `state_to_equinoctial_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | State hash | see Shared types | state input | every key present; see [Shared types](#shared-types) |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference (equinoctial hash). Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; motion is radial; inclination is pi. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
state_to_equinoctial( { r => [7000.0, 0.0, 0.0], v => [0.0, 7.5, 1.0] }, 398600.4418 )
```

```text
f=0.00539276421845658 g=0 h=0.066372975210778 k=0 l=0 p=7037.7493495292
```

- **Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

### `classical_to_equinoctial`

- **In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

- **Call:** `classical_to_equinoctial($elements)`. For single precision, call `classical_to_equinoctial_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | Classical hash | see Shared types | classical input | every key present; see [Shared types](#shared-types) |

- **Result:** Hash reference (equinoctial hash). Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
classical_to_equinoctial( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 } )
```

```text
f=-0.0989992496600445 g=0.0141120008059867 h=0.137961828820527 k=0.214862817912606 l=3.3 p=7000
```

- **Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

### `equinoctial_to_classical`

- **In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

- **Call:** `equinoctial_to_classical($elements)`. For single precision, call `equinoctial_to_classical_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | Equinoctial hash | see Shared types | equinoctial input | every key present; see [Shared types](#shared-types) |

- **Result:** Hash reference (classical hash). Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
equinoctial_to_classical( { p => 7000.0, f => 0.05, g => 0.02, h => 0.1, k => 0.05, l => 1.0 } )
```

```text
argp=6.20004407529114 e=0.053851648071345 i=0.222682028681928 nu=0.619493622887635 p=7000 raan=0.463647609000806
```

- **Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

### `mean_longitude_from_true`

- **In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

- **Call:** `mean_longitude_from_true($f, $g, $true_longitude)`. For single precision, call `mean_longitude_from_true_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | number | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `g` | number | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `true_longitude` | number | none | true longitude in rad | any finite value |

- **Result:** A number. Mean longitude in `[0, 2 pi)` rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: a shape coordinate; the shape is not elliptic. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: longitude is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
mean_longitude_from_true( 0.05, 0.02, 1.0 )
```

```text
0.939473189708296
```

- **Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.

### `eccentric_longitude_from_mean`

- **In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

- **Call:** `eccentric_longitude_from_mean($f, $g, $mean_longitude)`. For single precision, call `eccentric_longitude_from_mean_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | number | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `g` | number | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `mean_longitude` | number | none | mean longitude in rad | any finite value |

- **Result:** A number. Eccentric longitude in `[0, 2 pi)` rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: a shape coordinate; the shape is not elliptic. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: longitude is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search reaches its 100-step limit. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
eccentric_longitude_from_mean( 0.05, 0.02, 1.0 )
```

```text
1.03268354409869
```

- **Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.

### `true_longitude_from_mean`

- **In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

- **Call:** `true_longitude_from_mean($f, $g, $mean_longitude)`. For single precision, call `true_longitude_from_mean_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | number | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `g` | number | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1` |
| `mean_longitude` | number | none | mean longitude in rad | any finite value |

- **Result:** A number. True longitude in `[0, 2 pi)` rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: a shape coordinate; the shape is not elliptic. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: longitude is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search reaches its 100-step limit. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
true_longitude_from_mean( 0.05, 0.02, 1.0 )
```

```text
1.06610346902204
```

- **Method:** Solves for eccentric longitude and applies a half-angle correction.

### `lambert`

- **In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

- **Call:** `lambert($r1, $r2, $tof, $mu, $direction)`. For single precision, call `lambert_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | vector | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | vector | `L` | ending position vector | three finite parts and a nonzero vector |
| `tof` | number | `t` | travel time | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | integer, 0 or 1 | none | Direction of travel, `0` for prograde and `1` for retrograde | `0` or `1` |

- **Result:** Hash reference. `v1` and `v2`, each a velocity vector in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the positions are collinear and do not fix a plane. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculation is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search cannot finish. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
lambert( [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, 1.0, 0 )
```

```text
v1=[-0.509776860526508 1.2868613523315 0] v2=[-1.2868613523315 0.509776860526508 0]
```

- **Method:** Solves the universal-variable time equation in an interval below the first full revolution.

### `lambert_multi`

- **In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:** `lambert_multi($r1, $r2, $tof, $mu, $direction, $revs, $right_branch)`. For single precision, call `lambert_multi_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | vector | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | vector | `L` | ending position vector | three finite parts and a nonzero vector |
| `tof` | number | `t` | travel time | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | integer, 0 or 1 | none | Direction of travel, `0` for prograde and `1` for retrograde | `0` or `1` |
| `revs` | unsigned integer | dimensionless | number of full revolutions | integer from 0 to 4294967295 |
| `right_branch` | integer, 0 or 1 | none | Selects the solution | `1` selects the higher universal-variable solution, `0` the lower; ignored when `revs` is `0` |

- **Result:** Hash reference. `v1` and `v2`, each a velocity vector in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the positions are collinear and do not fix a plane. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculation is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search cannot finish. Check that the inputs describe a real orbit, then try nearer values.
  - Also: it also fails if travel time is below the minimum or the revolution interval is not representable. Correct the input and call again.

- **Example:**

```perl
lambert_multi( [7000.0, 0.0, 0.0], [0.0, 8000.0, 0.0], 12000.0, 398600.4418, 0, 1, 0 )
```

```text
v1=[-0.991714566251527 8.65364434582728 0] v2=[-7.57193880259887 2.07342010947994 0]
```

- **Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.

### `lambert_izzo`

**In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

- **Call:** `lambert_izzo($r1, $r2, $tof, $mu, $direction)`. For single precision, call `lambert_izzo_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | vector | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | vector | `L` | ending position vector | three finite parts and a nonzero vector |
| `tof` | number | `t` | travel time | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | integer, 0 or 1 | none | Direction of travel, `0` for prograde and `1` for retrograde | `0` or `1` |

- **Result:** Hash reference. `v1` and `v2`, each a velocity vector in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: the positions are collinear, the time is below the minimum, or a result is not finite. Change the inputs and call again.

- **Example:**

```perl
lambert_izzo( [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, 1.0, 0 )
```

```text
v1=[-0.509776860526512 1.2868613523315 0] v2=[-1.2868613523315 0.509776860526512 0]
```

- **Method:** Izzo method: a bracketed bisection on the time equation.

### `lambert_izzo_multi`

**In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:** `lambert_izzo_multi($r1, $r2, $tof, $mu, $direction, $revs, $right_branch)`. For single precision, call `lambert_izzo_multi_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | vector | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | vector | `L` | ending position vector | three finite parts and a nonzero vector |
| `tof` | number | `t` | travel time | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | integer, 0 or 1 | none | Direction of travel, `0` for prograde and `1` for retrograde | `0` or `1` |
| `revs` | unsigned integer | dimensionless | number of full revolutions | integer from 0 to 65535 |
| `right_branch` | integer, 0 or 1 | none | Selects the solution | `1` selects the larger Izzo x, which is the lower universal-variable solution (the opposite of `lambert_multi`); ignored when `revs` is `0` |

- **Result:** Hash reference. `v1` and `v2`, each a velocity vector in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: the positions are collinear, the time is below the minimum, or a result is not finite. Change the inputs and call again.

- **Example:**

```perl
lambert_izzo_multi( [7000.0, 0.0, 0.0], [0.0, 8000.0, 0.0], 12000.0, 398600.4418, 0, 1, 0 )
```

```text
v1=[5.79053594876524 5.41042817528596 0] v2=[-4.73412465337522 -5.11423242685449 0]
```

- **Method:** Izzo method: finds the time minimum, then bisects the selected side; zero revolutions uses the `lambert_izzo` path.

### `lambert_min_energy`

- **In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

- **Call:** `lambert_min_energy($r1, $r2, $mu, $direction)`. For single precision, call `lambert_min_energy_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | vector | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | vector | `L` | ending position vector | three finite parts and a nonzero vector |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | integer, 0 or 1 | none | Direction of travel, `0` for prograde and `1` for retrograde | `0` or `1` |

- **Result:** Hash reference. A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the positions are collinear and do not fix a plane. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculation is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
lambert_min_energy( [7000.0, 0.0, 0.0], [0.0, 8000.0, 0.0], 398600.4418, 0 )
```

```text
axis=6407.53645318366 time=2471.65836511291
```

- **Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

### `lambert_parabolic_time`

- **In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

- **Call:** `lambert_parabolic_time($r1, $r2, $mu, $direction)`. For single precision, call `lambert_parabolic_time_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | vector | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | vector | `L` | ending position vector | three finite parts and a nonzero vector |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | integer, 0 or 1 | none | Direction of travel, `0` for prograde and `1` for retrograde | `0` or `1` |

- **Result:** A number. Parabolic transfer time in `t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the positions are collinear and do not fix a plane. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculation is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
lambert_parabolic_time( [7000.0, 0.0, 0.0], [0.0, 8000.0, 0.0], 398600.4418, 0 )
```

```text
1006.93747814713
```

- **Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

### `universal_anomaly`

- **In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

- **Call:** `universal_anomaly($r0, $rv0, $alpha, $dt, $mu)`. For single precision, call `universal_anomaly_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r0` | number | `L` | starting radius | finite and greater than zero |
| `rv0` | number | `L^2/t` | starting position dot velocity | any finite value |
| `alpha` | number | `1/L` | reciprocal semi-major axis, calculated as `2/r0 - speed^2/mu` | any finite value |
| `dt` | number | `t` | time step | finite, with either sign or zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** A number. Universal anomaly `chi` in `sqrt(L)`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
universal_anomaly( 7000.0, 0.0, 0.000142857, 600.0, 398600.4418 )
```

```text
54.1155489842758
```

- **Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.

### `propagate`

- **In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

- **Call:** `propagate($state, $dt, $mu)`. For single precision, call `propagate_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | State hash | see Shared types | state input | every key present; see [Shared types](#shared-types) |
| `dt` | number | `t` | time step | finite, with either sign or zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Hash reference (state hash). A state hash with position in `L` and velocity in `L/t`, in the input frame.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table; the new radius is zero. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the universal-anomaly search fails. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
propagate( { r => [7000.0, 0.0, 0.0], v => [0.0, 7.5, 1.0] }, 600.0, 398600.4418 )
```

```text
r=[5586.8311966844 4193.03082864811 559.070777153081] v=[-4.54292879119842 5.98753718315388 0.798338291087184]
```

- **Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.

### `propagate_j2_secular`

- **In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

- **Call:** `propagate_j2_secular($elements, $dt, $mu, $j2, $r_eq)`. For single precision, call `propagate_j2_secular_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | Classical hash | see Shared types | elliptic classical input | every key present; see [Shared types](#shared-types) |
| `dt` | number | `t` | time step | finite, with either sign or zero |
| `mu` | number | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | number | dimensionless | dimensionless bulge coefficient | any finite value |
| `r_eq` | number | `L` | central body equatorial radius | finite and greater than zero |

- **Result:** Hash reference (classical hash). Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
  - `Math::RiceMath::Orbit::Error::NoConvergence`: the equation search cannot finish within its limits. Check that the inputs describe a real orbit, then try nearer values.

- **Example:**

```perl
propagate_j2_secular( { p => 7000.0, e => 0.1, i => 0.5, raan => 1.0, argp => 2.0, nu => 0.3 }, 600.0, 398600.4418, 0.00108263, 6378.137 )
```

```text
argp=2.00122438727973 e=0.1 i=0.5 nu=1.04953737741979 p=7000 raan=0.999246164165302
```

- **Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.

### `add`

- **In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

- **Call:** `add($a, $b)`. For single precision, call `add_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | vector | none | three-part vectors in the same frame and unit | no range checks |
| `b` | vector | none | three-part vectors in the same frame and unit | no range checks |

- **Result:** A vector (array reference of three numbers). Three-part sum in the input unit.

- **Errors:** None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.


- **Example:**

```perl
add( [1.0, 2.0, 3.0], [4.0, 5.0, 6.0] )
```

```text
[5 7 9]
```

- **Method:** Adds matching parts.

### `sub`

- **In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

- **Call:** `sub($a, $b)`. For single precision, call `sub_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | vector | none | three-part vectors in the same frame and unit | no range checks |
| `b` | vector | none | three-part vectors in the same frame and unit | no range checks |

- **Result:** A vector (array reference of three numbers). Three-part difference in the input unit.

- **Errors:** None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.


- **Example:**

```perl
sub( [4.0, 5.0, 6.0], [1.0, 2.0, 3.0] )
```

```text
[3 3 3]
```

- **Method:** Subtracts matching parts.

### `scale`

- **In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

- **Call:** `scale($s, $a)`. For single precision, call `scale_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number | none | multiplier | any float value, with the unit needed for the calculation |
| `a` | vector | none | three-part vector | any float parts in a common unit |

- **Result:** A vector (array reference of three numbers). A vector whose unit is the product of the input units.

- **Errors:** None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.


- **Example:**

```perl
scale( 2.0, [1.0, 2.0, 3.0] )
```

```text
[2 4 6]
```

- **Method:** Multiplies each vector part by the scalar.

### `dot`

- **In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

- **Call:** `dot($a, $b)`. For single precision, call `dot_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | vector | none | three-part vectors in the same frame | no range checks |
| `b` | vector | none | three-part vectors in the same frame | no range checks |

- **Result:** A number. One number with the product of the input units.

- **Errors:** None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.


- **Example:**

```perl
dot( [1.0, 2.0, 3.0], [4.0, 5.0, 6.0] )
```

```text
32
```

- **Method:** Sums the three matching-part products in a fixed order.

### `cross`

- **In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

- **Call:** `cross($a, $b)`. For single precision, call `cross_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | vector | none | three-part vectors in the same frame | no range checks |
| `b` | vector | none | three-part vectors in the same frame | no range checks |

- **Result:** A vector (array reference of three numbers). A perpendicular vector with the product of the input units.

- **Errors:** None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.


- **Example:**

```perl
cross( [1.0, 0.0, 0.0], [0.0, 1.0, 0.0] )
```

```text
[0 0 1]
```

- **Method:** Uses the three cross-product differences in a fixed order.

### `norm`

- **In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

- **Call:** `norm($a)`. For single precision, call `norm_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | vector | none | three-part vector with a common unit | no range checks |

- **Result:** A number. Nonnegative vector length in the input unit for finite inputs.

- **Errors:** None. It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.


- **Example:**

```perl
norm( [3.0, 4.0, 0.0] )
```

```text
5
```

- **Method:** Scales by the largest part before calculating the square root.

<<<<<<< HEAD
### `cr3bp_mass_ratio`

- **In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

- **Call:** `cr3bp_mass_ratio($m1, $m2)`. For single precision, call `cr3bp_mass_ratio_f32` with the same arguments.

- **Inputs:**
  - `m1`: mass of the larger body in any one unit; finite and greater than zero.
  - `m2`: mass of the smaller body in the same unit; finite, greater than zero and at most `m1`.

- **Result:** Number: the mass ratio.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
### `hill_drift_per_orbit`

- **In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

- **Call:** `hill_drift_per_orbit($da)`. For single precision, call `hill_drift_per_orbit_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | number | `L` | difference of semi-major axis, chaser minus target, in `L` | finite and not zero is allowed |

- **Result:** Number. Along-track drift per orbit in `L` (negative when the chaser is lower).

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
cr3bp_mass_ratio( 81.0, 1.0 )
```

```text
0.0121951219512195
```

- **Method:** m2 / (m1 + m2).

### `cr3bp_angular_rate`

- **In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

- **Call:** `cr3bp_angular_rate($a, $mu)`. For single precision, call `cr3bp_angular_rate_f32` with the same arguments.

- **Inputs:**
  - `mu_total`: summed gravity strength in `m^3/s^2`; finite and greater than zero.
  - `a`: distance between the bodies in m; finite and greater than zero.

- **Result:** Number: the rate in radians per time unit.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
hill_drift_per_orbit( 1.0 )
```

```text
-9.42477796076938
```

- **Method:** Multiplies the semi-major axis difference by minus three pi.

### `hill_drift_rate`

- **In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

- **Call:** `hill_drift_rate($n, $da)`. For single precision, call `hill_drift_rate_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | `rad/t` | mean motion of the target in rad/t | finite and greater than zero |
| `da` | number | `L` | difference of semi-major axis, chaser minus target, in `L` | finite |

- **Result:** Number. Along-track drift speed in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
cr3bp_angular_rate( 384400000.0, 4.0350e14 )
```

```text
2.66530369292022e-06
```

- **Method:** sqrt(mu / a^3).

### `cr3bp_time_to_si`

- **In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

- **Call:** `cr3bp_time_to_si($t, $n)`. For single precision, call `cr3bp_time_to_si_f32` with the same arguments.

- **Inputs:**
  - `t`: time in three-body units; finite.
  - `n`: angular rate in rad/s; finite and greater than zero.

- **Result:** Number: the time in seconds.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
hill_drift_rate( 0.00113, 5.0 )
```

```text
-0.008475
```

- **Method:** Multiplies the semi-major axis difference by minus three halves of the mean motion.

### `edelbaum_delta_v`

- **In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

- **Call:** `edelbaum_delta_v($v0, $vf, $di)`. For single precision, call `edelbaum_delta_v_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v0` | number | `L/t` | start circular speed in `L/t` | finite and greater than zero |
| `vf` | number | `L/t` | end circular speed in `L/t` | finite and greater than zero |
| `di` | number | `rad` | change of inclination in rad | finite |

- **Result:** Number. Total speed change in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
cr3bp_time_to_si( 2.0, 2.6653e-06 )
```

```text
750384.572093198
```

- **Method:** t / n.

### `cr3bp_time_from_si`

- **In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

- **Call:** `cr3bp_time_from_si($t, $n)`. For single precision, call `cr3bp_time_from_si_f32` with the same arguments.

- **Inputs:**
  - `t`: time in s; finite.
  - `n`: angular rate in rad/s; finite and greater than zero.

- **Result:** Number: the normalized time.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
edelbaum_delta_v( 7.726, 3.0747, 0.4974188368183839 )
```

```text
5.95097410826018
```

- **Method:** Applies the Edelbaum formula for a transfer with constant thrust and a plane change.

### `edelbaum_start_yaw`

- **In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

- **Call:** `edelbaum_start_yaw($v0, $vf, $di)`. For single precision, call `edelbaum_start_yaw_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v0` | number | `L/t` | start circular speed in `L/t` | finite and greater than zero |
| `vf` | number | `L/t` | end circular speed in `L/t` | finite and greater than zero |
| `di` | number | `rad` | change of inclination in rad | finite |

- **Result:** Number. Start yaw angle in rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
cr3bp_time_from_si( 750384.572093, 2.6653e-06 )
```

```text
1.99999999999947
```

- **Method:** t * n.

### `cr3bp_to_si`

- **In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

- **Call:** `cr3bp_to_si($state, $a, $n)`. For single precision, call `cr3bp_to_si_f32` with the same arguments.

- **Inputs:**
  - `state`: position and velocity in three-body units; finite numbers.
  - `a`: distance between the bodies in m; finite and greater than zero.
  - `n`: angular rate in rad/s; finite and greater than zero.

- **Result:** Hash reference with `r` and `v`, each an array of three numbers.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
edelbaum_start_yaw( 7.726, 3.0747, 0.4974188368183839 )
```

```text
0.372406256819917
```

- **Method:** Applies the Edelbaum formula for the steering angle at the start of the transfer.

### `constant_acceleration_time`

- **In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

- **Call:** `constant_acceleration_time($dv, $a)`. For single precision, call `constant_acceleration_time_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dv` | number | `L/t` | speed change in `L/t` | finite and greater than zero |
| `a` | number | `L/t^2` | acceleration in `L/t^2` | finite and greater than zero |

- **Result:** Number. Time in `t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
cr3bp_to_si( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, 384400000.0, 2.6653e-06 )
```

```text
r=[76880000 115320000 38440000] v=[102.454132 -204.908264 51.227066]
```

- **Method:** Scales positions by `a` and velocities by `a * n`.

### `cr3bp_from_si`

- **In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

- **Call:** `cr3bp_from_si($state, $a, $n)`. For single precision, call `cr3bp_from_si_f32` with the same arguments.

- **Inputs:**
  - `state`: position in m and velocity in m/s; finite numbers.
  - `a`: distance between the bodies in m; finite and greater than zero.
  - `n`: angular rate in rad/s; finite and greater than zero.

- **Result:** Hash reference with `r` and `v`, each an array of three numbers.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
constant_acceleration_time( 0.5, 0.0001 )
```

```text
5000
```

- **Method:** Divides the speed change by the acceleration.

### `oberth_excess_speed`

- **In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

- **Call:** `oberth_excess_speed($v_inf, $dv, $rp, $mu)`. For single precision, call `oberth_excess_speed_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v_inf` | number | `L/t` | excess speed before the burn in `L/t` | finite and not negative |
| `dv` | number | `L/t` | speed change of the burn in `L/t` | finite |
| `rp` | number | `L` | distance of the closest point in `L` | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength in `L^3/t^2` | finite and greater than zero |

- **Result:** Number. Excess speed after the burn in `L/t`. A burn that leaves a bound orbit gives no value.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
cr3bp_from_si( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, 384400000.0, 2.6653e-06 )
```

```text
r=[5.20291363163372e-10 7.80437044745057e-10 2.60145681581686e-10] v=[9.76046529777833e-05 -0.000195209305955567 4.88023264888916e-05]
```

- **Method:** Divides positions by `a` and velocities by `a * n`.

### `cr3bp_acceleration`

- **In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

- **Call:** `cr3bp_acceleration($r, $v, $m)`. For single precision, call `cr3bp_acceleration_f32` with the same arguments.

- **Inputs:**
  - `r`: position in distance units; three finite numbers, not at a body.
  - `v`: velocity in the rotating frame; three finite numbers.
  - `m`: mass ratio; finite, greater than zero and at most 1/2.

- **Result:** Array reference of three numbers: the acceleration.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
oberth_excess_speed( 3.0, 1.0, 6678.0, 398600.4418 )
```

```text
5.71495684935734
```

- **Method:** Keeps the energy of the hyperbola: the speed at the closest point rises by the burn and the escape energy is taken away.

### `ground_track_shift`

- **In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

- **Call:** `ground_track_shift($period, $omega)`. For single precision, call `ground_track_shift_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | number | `t` | orbit period in `t` | finite and greater than zero |
| `omega` | number | `rad/t` | rotation rate of the central body in rad/t | finite |

- **Result:** Number. Shift of the track per orbit in rad.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
cr3bp_acceleration( [0.2, 0.3, 0.1], [0.1, -0.2, 0.05], 0.01215058560962404 )
```

```text
[-3.97966719501566 -5.27287173917374 -1.79095724639125]
```

- **Method:** Gravity of both bodies plus the rotating-frame terms.

### `jacobi_constant`

- **In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

- **Call:** `jacobi_constant($r, $v, $m)`. For single precision, call `jacobi_constant_f32` with the same arguments.

- **Inputs:**
  - `r`: position in distance units; three finite numbers, not at a body.
  - `v`: velocity in the rotating frame; three finite numbers.
  - `m`: mass ratio; finite, greater than zero and at most 1/2.

- **Result:** Number: the Jacobi constant.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
ground_track_shift( 5400.0, 7.2921159e-05 )
```

```text
-0.3937742586
```

- **Method:** Multiplies the period by the rotation rate of the central body.

### `cw_state_transition`

- **In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

- **Call:** `cw_state_transition($n, $t)`. For single precision, call `cw_state_transition_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | `rad/t` | mean motion of the target in rad/t | finite and greater than zero |
| `t` | number | `t` | time in `t` | finite and not negative |

- **Result:** Array reference of 6 array references of 6 numbers each: the matrix, row by row. The state order is `x`, `y`, `z`, `vx`, `vy`, `vz`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
jacobi_constant( [0.2, 0.3, 0.1], [0.1, -0.2, 0.05], 0.01215058560962404 )
```

```text
5.29442365722478
```

- **Method:** Twice the potential minus the squared speed.

### `lagrange_points`

- **In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

- **Call:** `lagrange_points($m)`. For single precision, call `lagrange_points_f32` with the same arguments.

- **Inputs:**
  - `m`: mass ratio; finite, greater than zero and at most 1/2.

- **Result:** Hash reference with `l1` to `l5`, each an array of three numbers.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
cw_state_transition( 0.00113, 1700.0 )
```

```text
[5.02926737617949 0 0 831.241463954426 2377.14889450118 0]
[-5.89018287438899 1 0 -2377.14889450118 -1775.0341441823 0]
[0 0 -0.343089125393164 0 0 831.241463954426]
[0.00318423667597022 0 0 -0.343089125393164 1.878605708537 0]
[-0.00910614427016566 0 0 -1.878605708537 -4.37235650157266 0]
[0 0 -0.00106141222532341 0 0 -0.343089125393164]
```

- **Method:** Builds the closed-form Clohessy-Wiltshire matrix for the time.

### `cw_propagate`

- **In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

- **Call:** `cw_propagate($state, $n, $t)`. For single precision, call `cw_propagate_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | State hash | `L, L/t` | start position `r` in `L` and velocity `v` in `L/t` in the frame of the target | none |
| `n` | number | `rad/t` | mean motion of the target in rad/t | finite and greater than zero |
| `t` | number | `t` | time in `t` | finite and not negative |

- **Result:** Hash reference with the keys `r` (position in `L`) and `v` (velocity in `L/t`) at the time `t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
lagrange_points( 0.01215058560962404 )
```

```text
l1=[0.836915125772357 0 0] l2=[1.15568216544488 0 0] l3=[-1.00506264581028 0 0] l4=[0.487849414390376 0.866025403784439 0] l5=[0.487849414390376 -0.866025403784439 0]
```

- **Method:** Solves the collinear points by root finding; the triangular points have a closed form.

### `state_transition_matrix`

- **In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an uncertainty or a filter forward.

- **Call:** `state_transition_matrix($state, $dt, $mu)`. For single precision, call `state_transition_matrix_f32` with the same arguments.

- **Inputs:**
  - `state`: position in `L` and velocity in `L/t`; finite, position not zero.
  - `dt`: time step in `t`; finite, may be negative.
  - `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

- **Result:** Hash reference with `m`, an array of 36 numbers (6 by 6, row by row).

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
cw_propagate( { r => [100.0, -250.0, 40.0], v => [0.2, -0.1, 0.05] }, 0.00113, 1700.0 )
```

```text
r=[431.460140958717 -1136.9446519209 27.8385081819947] v=[0.0619452716646888 -0.8490999185667 -0.0596109452825945]
```

- **Method:** Multiplies the start state by the Clohessy-Wiltshire transition matrix.

### `cw_two_impulse`

- **In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

- **Call:** `cw_two_impulse($state, $n, $tof)`. For single precision, call `cw_two_impulse_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | State hash | `L, L/t` | start position `r` in `L` and velocity `v` in `L/t` in the frame of the target | none |
| `n` | number | `rad/t` | mean motion of the target in rad/t | finite and greater than zero |
| `tof` | number | `t` | flight time in `t` | finite and greater than zero. A value near a multiple of half an orbit gives no value |

- **Result:** Hash reference. `v1` is the first burn and `v2` the second burn, each an array reference of three numbers in `L/t`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
state_transition_matrix( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, 1.3, 1.0 )
```

```text
m=[-4.29891538144429 -6.71837145325946 -2.28675860948401 -0.369243613086479 0.143032750132351 -0.106710375129364 -7.98057944074206 -11.409298072642 -3.99028972037103 -0.395540481787331 0.0613195988521431 -0.197770240893665 -2.28675860948401 -3.35918572662973 -0.86877746721828 -0.106710375129364 0.0715163750661754 -0.209178050392434 67.5513834163499 84.7029276857389 29.4839786515499 2.53822033107848 -0.0364850963997222 1.88362540855532 174.826811700156 261.453491471959 87.413405850078 10.1523021219021 -2.79333034678637 5.07615106095106 29.4839786515499 42.3514638428695 23.3254154390251 1.88362540855532 -0.0182425481998611 -0.287217781754498]
```

- **Method:** Two-body variational matrix; `m` holds 36 numbers, row by row.

### `propagate_covariance`

- **In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the uncertainty grows.

- **Call:** `propagate_covariance($state, $cov, $dt, $mu)`. For single precision, call `propagate_covariance_f32` with the same arguments.

- **Inputs:**
  - `state`: position in `L` and velocity in `L/t`; finite, position not zero.
  - `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.
  - `dt`: time step in `t`; finite, may be negative.
  - `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

- **Result:** Hash reference with `m`, an array of 36 numbers (6 by 6, row by row).

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.
=======
cw_two_impulse( { r => [100.0, -250.0, 40.0], v => [0.2, -0.1, 0.05] }, 0.00113, 2000.0 )
```

```text
v1=[-0.424106559841086 -0.0511755309219425 -0.0127552806428813] v2=[-0.170798390333529 -0.0748244690780578 0.0585679871601418]
```

- **Method:** Solves the Clohessy-Wiltshire equations for the start velocity that reaches the origin at the flight time.

### `repeat_ground_track_semi_major_axis`

- **In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

- **Call:** `repeat_ground_track_semi_major_axis($revs, $days, $omega, $mu)`. For single precision, call `repeat_ground_track_semi_major_axis_f32` with the same arguments.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `revs` | unsigned integer | none | number of revolutions | greater than zero |
| `days` | unsigned integer | none | number of days | greater than zero |
| `omega` | number | `rad/t` | rotation rate of the central body in rad/t | finite and greater than zero |
| `mu` | number | `L^3/t^2` | gravity strength in `L^3/t^2` | finite and greater than zero |

- **Result:** Number. Semi-major axis in `L`.

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs table. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite, or the case has no answer (see the Result). Use smaller or less extreme inputs.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```perl
<<<<<<< HEAD
propagate_covariance( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, { m => [1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6] }, 1.3, 1.0 )
```

```text
m=[6.9014639696415e-05 0.000120260493200077 3.44574763813319e-05 -0.000928029597184515 -0.00271269059020097 -0.000465289066408149 0.000120260493200077 0.000209983468207005 6.01302466000387e-05 -0.00162452847940208 -0.00473221573425449 -0.000812264239701038 3.44574763813319e-05 6.01302466000387e-05 1.73284251244172e-05 -0.000465289066408149 -0.00135634529510048 -0.000230095997572291 -0.000928029597184515 -0.00162452847940208 -0.000465289066408149 0.0126170722954144 0.0365683964235876 0.00627094328781859 -0.00271269059020097 -0.00473221573425449 -0.00135634529510048 0.0365683964235876 0.106700085056824 0.0182841982117938 -0.000465289066408149 -0.000812264239701038 -0.000230095997572291 0.00627094328781859 0.0182841982117938 0.00321065736368651]
```

- **Method:** Computes `P' = F P F^T` with the state transition matrix `F`.

### `propagate_covariance_with_noise`

- **In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

- **Call:** `propagate_covariance_with_noise($state, $cov, $noise, $dt, $mu)`. For single precision, call `propagate_covariance_with_noise_f32` with the same arguments.

- **Inputs:**
  - `state`: position in `L` and velocity in `L/t`; finite, position not zero.
  - `cov`: 6 by 6 covariance of the state; finite, symmetric, no negative diagonal.
  - `noise`: 6 by 6 process noise to add; finite, symmetric, no negative diagonal.
  - `dt`: time step in `t`; finite, may be negative.
  - `mu`: gravity strength in `L^3/t^2`; finite and greater than zero.

- **Result:** Hash reference with `m`, an array of 36 numbers (6 by 6, row by row).

- **Errors:** The call throws an object that you catch with `eval`; see [Errors](#errors). Each error has a cause and a correction:
  - `Math::RiceMath::Orbit::Error::InvalidInput`: an input breaks a limit in the Inputs list. Correct the input and call again.
  - `Math::RiceMath::Orbit::Error::NoValue`: a calculated value is not finite. Use smaller or less extreme inputs.

- **Example:**

```perl
propagate_covariance_with_noise( { r => [0.2, 0.3, 0.1], v => [0.1, -0.2, 0.05] }, { m => [1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6] }, { m => [1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6, 0, 0, 0, 0, 0, 0, 1e-6] }, 1.3, 1.0 )
```

```text
m=[7.0014639696415e-05 0.000120260493200077 3.44574763813319e-05 -0.000928029597184515 -0.00271269059020097 -0.000465289066408149 0.000120260493200077 0.000210983468207005 6.01302466000387e-05 -0.00162452847940208 -0.00473221573425449 -0.000812264239701038 3.44574763813319e-05 6.01302466000387e-05 1.83284251244172e-05 -0.000465289066408149 -0.00135634529510048 -0.000230095997572291 -0.000928029597184515 -0.00162452847940208 -0.000465289066408149 0.0126180722954144 0.0365683964235876 0.00627094328781859 -0.00271269059020097 -0.00473221573425449 -0.00135634529510048 0.0365683964235876 0.106701085056824 0.0182841982117938 -0.000465289066408149 -0.000812264239701038 -0.000230095997572291 0.00627094328781859 0.0182841982117938 0.00321165736368652]
```

- **Method:** Computes `F P F^T + Q`.
=======
repeat_ground_track_semi_major_axis( 15, 1, 7.2921159e-05, 398600.4418 )
```

```text
6932.38558873065
```

- **Method:** Sets the period to the repeat time divided by the number of revolutions, then solves for the semi-major axis.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

## Measured inputs

Plain calls are the same as before: the same arguments, the same results (to the last bit), the same errors.
This section is only for a caller who has a measured number. The rest of the page does not need it.

Replace any real number by a hash reference `{ value => ..., std_dev => ... }`. Keep the argument order.
Numbers and records can be mixed. A record inside a hash argument, such as the `p` of a Classical hash,
works the same way. Integer arguments such as `revs` stay exact numbers. The functions in scope are listed in
[uncertainty-scope.md](uncertainty-scope.md); functions with array inputs and the text functions do not take
records.

The two calls side by side:

```perl
my $plain    = hohmann( 7000.0, 42164.0, 398600.4418 );
my $measured = hohmann(
    { value => 7000.0,  std_dev => 1.0 },
    { value => 42164.0, std_dev => 2.0 },
    398600.4418
);
```

The plain call returns the hash `dv1 dv2 tof`. The measured call returns a hash with these keys:

- `value`: the same structure as the plain result. Each nominal value is bit for bit the plain result.
- `std_dev`: the standard deviation of each output, in the unit of that output.
- `gradient`: for each output, the array of partial derivatives with respect to the inputs, in the plain
  argument order. A hash argument gives its fields in the order of its Inputs list, and a vector takes three
  places.

An input with `std_dev => 0` adds no variance. When every input is exact, every `std_dev` is 0.

**Independent inputs.** The call treats the inputs as independent: the correlation matrix is the identity.
For correlated inputs, use the returned gradient. For one output, the variance is the sum over all input pairs
of `g[i] * g[j] * u[i] * u[j] * r[i][j]`, where `g` is the gradient row, `u` holds the input standard
deviations (in the units of the inputs) and `r` is your correlation matrix:

```perl
my $g   = $measured->{gradient}{dv1};
my @u   = ( 1.0, 2.0, 0.0 );
my $r   = [ [ 1, 0.5, 0 ], [ 0.5, 1, 0 ], [ 0, 0, 1 ] ];
my $var = 0;
for my $i ( 0 .. 2 ) {
    for my $j ( 0 .. 2 ) {
        $var += $g->[$i] * $g->[$j] * $u[$i] * $u[$j] * $r->[$i][$j];
    }
}
```

**Warnings and unavailable outputs.**

- If the interval of plus or minus two standard deviations leaves the range of an input, the call returns the
  full result and `carp` prints a `near_limit` warning that names the input. The result has a `near_limit`
  hash from output name to input name.
- Near a seam, a corner within 0.01 of the largest deviation returns `near_limit`, a larger deviation and the
  gradient scaled with it. A larger jump gives `undef` for each affected output in `value`, `std_dev` and
  `gradient`, and a reason in the `unavailable` hash. Other outputs stay. If no output is left, the call dies
  with `Math::RiceMath::Orbit::Error::NoValue`.

**Errors.** The call dies with `Math::RiceMath::Orbit::Error::InvalidInput` for:

- an object of a RiceMath `Uncertain` class: its correlations would be lost. Pass records and use the
  gradient;
- a `std_dev` that is missing, negative, infinite or NaN (the message names `std_dev`);
- a nominal value that the plain function rejects. The reason is the plain reason.

## Errors

A nonzero C status throws an object of a subclass of `Math::RiceMath::Orbit::Error`: `InvalidInput`,
`NoValue`, `NoConvergence`, `NullPointer`, `Panic` or `UnknownError`; the library failure is
`LibraryNotFound`. Catch it with `eval` and test it with `->isa`. The accessors are `status`, `kind`,
`kind_name`, `field`, `reason`, `position` (the zero-based argument, or undef) and, when the C detail
sets them, `expected`, `found`, `index`, `expected_value`, `found_value`. The object prints as
`kind_name: field: reason`.

Example:

```perl
my $done = eval { eccentric_from_true( 1.0, 1.0 ); 1 };
if ( !$done && ref $@ && $@->isa('Math::RiceMath::Orbit::Error') ) {
    printf "%s (field %s, argument %d)\n", $@->kind_name, $@->field, $@->position;
}
```

The Quick start program shows the output of this call.

### `tle_checksum`

- **In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

- **Call:** `tle_checksum($line)`. There is no single-precision form.

- **Inputs:** `line`: string, no unit, one TLE line in ASCII.

- **Result:** An integer from 0 to 9.

- **Errors:** The library never fails. A reference or undef input raises `Math::RiceMath::Orbit::Error::InvalidInput`.

- **Example:** `tle_checksum('1 05745U 98067A   77356.54280437  .58790894 -53430-6 -15512-6 0 55604')` returns `8`.

### `parse_tle`

- **In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

- **Call:** `parse_tle($line1, $line2)`. There is no single-precision form.

- **Inputs:** `line1` and `line2`: strings of 69 ASCII characters each.

- **Result:** A hash reference with `satnum`, `classification`, `designator`, `epoch_year`, `epoch_day`, `ndot`, `nddot`, `bstar`, `ephemeris_type`, `element_number`, `inclination`, `raan`, `eccentricity`, `arg_perigee`, `mean_anomaly`, `mean_motion` and `rev_number`. Angles are in degrees and `mean_motion` is in revolutions per day.

- **Errors:** `Math::RiceMath::Orbit::Error::InvalidInput`: a field is bad; its `field` names it.

- **Example:** For the first reference pair, `satnum` is `5745`, `inclination` is `105.5573` and `rev_number` is `19816`.

### `sgp4_init`

- **In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

- **Call:** `sgp4_init($tle, $gravity)`. There is no single-precision form.

- **Inputs:** `tle`: the hash reference from `parse_tle`; `gravity`: `'wgs72'` (default) or `'wgs84'`.

- **Result:** An opaque `Math::RiceMath::Orbit::Sgp4` object. `sgp4_propagate` is not in Perl yet.

- **Errors:** `Math::RiceMath::Orbit::Error::InvalidInput`: bad eccentricity, a deep-space orbit (period 225 minutes or more), or another gravity text.

## Number types

- Double precision (`<name>`): a Perl number is a 64-bit float. The result has about 15 to 16 digits.
- Single precision (`<name>_f32`): the module passes the arguments as 32-bit floats. The result has about 7
  digits. Perl shows it as a 64-bit number, so print it with `%.6g`.
- All numbers of one call have the same precision. Integer arguments (`direction`, `revs`, `right_branch`) are
  whole numbers in both cases.

## Accuracy

The results of the Rust library were compared with a reference that has 60 digits. The comparison covers each
orbit function that has reference rows. The 28 root functions have 2,791 double-precision and 2,776 single-precision values (this includes
error cases). The largest error was 49.92 times the rounding step of the number type for double precision and
4.562 times for single precision. The rounding step is scaled to the size of the result. Each value has its own
bound; this is not one limit for all inputs. The Perl module passes the numbers of the C library through, so
it gives the same values. The test `perl/t/10-replay.t` compares the Perl results with the stored native results.

## Release notes

Install the Perl module from MetaCPAN with `cpanm Math::RiceMath::Orbit`. These notes show what a user of the Perl module can see,
newest first. See the [full CHANGELOG.md](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).

- **Unreleased:** The [function guide](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/functions.md) gives units, limits, results and error
  causes for each function. This page now has one section for each Perl function, with an example.
- **Rust 0.1.1, 2026-12-08:** The Rust library is on crates.io as `ricemath-orbit`. The Perl module calls the
  same calculations through the C library.
- **Rust 0.1.0, 2026-12-08:** First release of the calculations: anomaly conversions, `propagate`, element
  conversions, `lambert`, Hohmann and bi-elliptic transfers, plane changes, J2 rates, Stumpff helpers and the
  vector helpers.

## Help

If you find a fault or have a question, open an issue at
[the issues page](https://github.com/ricemath/ricemath-orbit/issues).

## Technical notes

These notes are for people who work on the module.

### Why this route

The C library (`capi/`, see [c-api.md](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md)) already returns the bits of the Rust result and has
a stable ABI. `FFI::Platypus` loads it with no C compiler and no second implementation of the maths. The Perl
layer only converts arguments, makes the output and detail structs, and throws errors.

### Lint and tests

The gate runs these Perl steps on `perl/`: `perl -c` and `podchecker` on every file; `perlcritic` at severity 3
with `perl/.perlcriticrc`; `perltidy -st` with `perl/.perltidyrc`, which must show no change; and
`prove -I perl/lib -r perl/t` against the release library and the native results. A step that needs a missing
tool or module is skipped with a message.

To allow one policy break, write this comment on the line before it, with a reason:

`## no critic (Policy::Name) -- reason`

`perl/t/20-docs.t` checks the Quick start against `perl/examples/example.pl`. `perl/t/22-examples.t` runs the
example of each function through the module. `perl/t/21-dist.t` runs `perl Makefile.PL`, `make distcheck` and
`make dist` in a copy of `perl/` outside the tree.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
