# ricemath.orbit, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

## Install

This interface is in this repository only. It is not on File Exchange and not in any package registry.
You build it from a checkout of the repository. You need Cargo (the Rust build tool) and a C compiler.

- **Supported versions:** Octave 8 or later, or MATLAB with the R2018a C MEX interface (`-R2018a`).
- **Supported platforms:** the build steps below are the ones that the repository checks on Linux.
  For another operating system or processor, change the system link libraries in the build command.
  Build the Octave package again for each operating system, processor and incompatible Octave version.
- **Import line:** MATLAB and Octave need no import. Add the folders to the path, then call `ricemath.orbit.<function>`.

### Build and use with Octave

With Octave 8 or later, `mkoctfile`, Cargo and Python 3, run these Linux commands from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-orbit-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_orbit_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_orbit_mex.mex
```

For use directly from the checkout, run this in Octave from the repository root:

```matlab
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
ricemath.orbit.version()
```

To build and install a binary Octave package instead, start a fresh Octave session
from the repository root. The builder requires an output directory outside the checkout:

```matlab
addpath(fullfile(pwd, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(pwd, 'target', 'matlab', 'ricemath_orbit_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-orbit');
ricemath.orbit.stumpff_c2(0)
```

`build_pkg(out_dir, mex_file)` returns `ricemath-orbit-<version>.tar.gz` in `out_dir` and removes staging on exit.
It includes `matlab/src`, generated namespace, MEX binary, DESCRIPTION, INDEX from `tools/matlab/gen_mex.py --list`,
and both licenses. Version must match Cargo.toml; no network or checkout writes are needed. Installation uses
Octave's normal prefix; `test_pkg.m` uses a temporary prefix/list in a separate process and cleans up with `onCleanup`.

### Build and use with MATLAB

After building the static library, configure MATLAB's C compiler and run on Linux:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_orbit_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_orbit_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Adjust system link libraries for other platforms. The repository checks run without a MATLAB licence;
MATLAB uses `addpath`; `build_pkg` and `pkg` need Octave.

### What differs between MATLAB and Octave

- MATLAB uses `mex` and `addpath` only. The commands `build_pkg` and `pkg` need Octave.
- Octave can also install a binary package. MATLAB cannot.
- The repository checks run in Octave. They do not run in MATLAB, which needs a licence.
- The calls, the results and the error identifiers are the same in both.

## Quick start

Run this program from the repository root, after the build and the `addpath` line above.
It prints a true anomaly (an angle that shows where a body is on its path), a single-precision result,
a transfer between two circular paths, a propagated state and one error.

```matlab
% Example calls with normalized length and time units; angles are radians.
% Copyright (c) 2026 Kevin J. Rice
nu = ricemath.orbit.true_from_mean(1, 0.3);
fprintf('true_from_mean: %.12g\n', nu);
c2 = ricemath.orbit.stumpff_c2(single(0));
fprintf('stumpff_c2 (single): %.12g\n', c2);
transfer = ricemath.orbit.hohmann(1, 2, 1);
fprintf('hohmann: %.12g %.12g %.12g\n', transfer.dv1, transfer.dv2, transfer.tof);
initial = struct('r', [1; 0; 0], 'v', [0; 1; 0]);
state = ricemath.orbit.propagate(initial, 1, 1);
fprintf('propagate r: %.12g %.12g %.12g\n', state.r);
fprintf('propagate v: %.12g %.12g %.12g\n', state.v);
[value, err] = ricemath.orbit.eccentric_from_true(0, 1);
fprintf('eccentric_from_true error: %.12g %s %s\n', err.code, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
true_from_mean: 1.59376613311
stumpff_c2 (single): 0.5
hohmann: 0.154700538379 0.129756511997 5.77147423573
propagate r: 0.540302305868 0.841470984808 0
propagate v: -0.841470984808 0.540302305868 0
eccentric_from_true error: 513 invalid_input e
```

This second program shows how to catch an error. It gives an eccentricity of 1, which is not valid for an oval path.

```matlab
try
    ricemath.orbit.true_from_eccentric(0, 1);
catch err
    fprintf('%s\n%s\n', err.identifier, err.message);
end
```

<!-- example output -->
```text
ricemath:orbit:invalid_input
invalid input e: must be finite, at least 0 and less than 1
```

## Words to know

- **Orbit:** the path of one body under the pull of another body.
- **Two-body model:** a calculation that includes the gravity between two bodies only.
- **Central body:** the planet, star, or other body that supplies the gravity in the calculation.
- **Frame:** the coordinate axes from which you measure position and motion.
- **Inertial frame:** a frame whose axes do not turn with the central body.
- **Vector:** three numbers that give an amount and a direction along the frame's axes.
- **Position:** the vector from the centre of the central body to the moving body.
- **Velocity:** the vector that gives speed and direction of motion.
- **State:** a position vector `r` and a velocity vector `v` in the same inertial frame.
- **Radius:** the distance from the centre of the central body.
- **Radian (rad):** an angle unit in which one full turn is `2 pi`.
- **Pi:** the circle constant, about 3.14159.
- **Dimensionless:** a number with no physical unit.
- **Finite:** a number that is neither infinite nor the special value `NaN` (not a number).
- **Float:** a computer number with limited precision, here Rust `f32` or `f64`.
- **Overflow:** a calculation whose size exceeds what the selected number type can hold.
- **Conic:** a circle, ellipse, parabola, or hyperbola that can describe a two-body path.
- **Ellipse:** a closed, oval path, which includes a circle as a special case.
- **Parabola:** the open path at the boundary between a bound orbit and escape.
- **Hyperbola:** an open escape or approach path with more energy than a parabola.
- **Eccentricity (`e`):** the shape number, with `0` for a circle, less than `1` for an ellipse, `1` for a parabola, and greater than `1` for a hyperbola.
- **Periapsis:** the point on a path nearest the central body.
- **Apoapsis:** the point on a closed path farthest from the central body.
- **Asymptote:** a limiting direction that an open path approaches but does not reach at a finite distance.
- **True anomaly (`nu`):** the angle from periapsis to the body's position in the orbit plane.
- **Eccentric anomaly (`E`):** an angle on a helper circle used to locate a point on an ellipse.
- **Hyperbolic anomaly (`H`):** a dimensionless coordinate used to locate a point on a hyperbola.
- **Mean anomaly (`M`):** a coordinate that advances at a constant rate with time in two-body motion.
- **Parabolic mean anomaly:** Barker's dimensionless time coordinate for a parabola.
- **Kepler's equation:** the relation between mean anomaly and eccentric or hyperbolic anomaly.
- **Barker's equation:** the relation between parabolic mean anomaly and true anomaly.
- **Mean motion:** the constant rate of the mean anomaly in two-body motion.
- **Semi-major axis (`a`):** half the longest width of an ellipse.
- **Semi-latus rectum (`p`):** an orbit size measured as the radius at a right angle from periapsis.
- **Inclination (`i`):** the tilt of the orbit plane from the reference plane.
- **Ascending node:** the point where the body crosses the reference plane toward positive `z`.
- **Node longitude (`raan`):** the angle in the reference plane from positive `x` to the ascending node.
- **Periapsis argument (`argp`):** the angle in the orbit plane from the ascending node to periapsis.
- **Classical elements:** the six orbit coordinates `p`, `e`, `i`, `raan`, `argp`, and `nu`.
- **Modified equinoctial elements:** the six orbit coordinates `p`, `f`, `g`, `h`, `k`, and `l`, which work smoothly for circular or untilted orbits.
- **True longitude (`l`):** the sum of node longitude, periapsis argument, and true anomaly.
- **Mean longitude:** the sum of node longitude, periapsis argument, and mean anomaly.
- **Eccentric longitude:** the sum of node longitude, periapsis argument, and eccentric anomaly.
- **Delaunay coordinates:** three orbit size and tilt coordinates called actions, plus three angles, for an ellipse.
- **Gravitational parameter (`mu`):** the gravity strength used for the central body in the two-body model.
- **Angular momentum:** the vector that describes the size and direction of orbital motion about the centre.
- **Universal anomaly (`chi`):** a helper coordinate that lets one time calculation handle every conic.
- **Stumpff functions:** two helper functions, `c2` and `c3`, used in universal-anomaly calculations.
- **Propagation:** calculation of a later or earlier state from a known state.
- **Lambert transfer:** a path between two positions with a specified travel time.
- **Prograde / retrograde:** Lambert motion with respectively nonnegative / nonpositive `z` angular momentum.
- **Revolution:** one full trip around the central body.
- **Burn:** a short engine action treated as an instant change in velocity.
- **Delta-v:** the change in velocity needed for a burn.
- **Hohmann transfer:** a two-burn path between two circular orbits in the same plane.
- **Bi-elliptic transfer:** a three-burn path through two ellipses and an intermediate high point.
- **Phasing:** a temporary change of orbit period to change where a body meets another body.
- **J2:** a dimensionless gravity coefficient that describes the main effect of the central body's bulge.
- **Secular rate:** an average change per unit time, without the changes within each orbit.
- **Sun-synchronous orbit:** an orbit whose plane turns at a rate chosen to follow the Sun's apparent motion.
- **Singularity:** a case where a chosen set of coordinates cannot describe a unique orientation.
- **Newton steps:** repeated corrections used to solve an equation, with bounds here to keep the search safe.
- **Bisection:** a search that repeatedly divides an interval to keep the part that contains the answer.
- **Series:** a sum of terms used to calculate a function near a point.
- **Dot product:** multiplication of matching vector parts followed by their sum.
- **Cross product:** a vector product that is perpendicular to both input vectors.
- **Hyperbolic sine, cosine, and tangent:** mathematical functions used for open paths, with inverse functions that recover their arguments.
- **Natural logarithm:** the inverse of the exponential function with base about 2.71828.

- **Coordinate:** a number that describes a location, direction, or path property.
- **Reference plane:** the plane from which orbit tilt and crossing angles are measured.
- **Equatorial:** in the central body's equator plane, here the reference plane.
- **Mean elements:** orbit coordinates that describe average motion rather than changes within an orbit.
- **Energy:** a measure of motion and gravity that helps distinguish a bound path from escape.
- **Lagrange coefficients:** helper numbers that combine the initial position and velocity into a later state.
- **Trigonometric functions:** functions such as sine and cosine that connect angles to direction components.
- **Hypotenuse:** the longest side of a right triangle, calculated here from its two perpendicular sides.
- **Quadrant:** one of four parts of a plane separated by its two axes.
- **Scalar:** a single number rather than a vector.
- **Boolean:** a value that is either `true` or `false`.
- **Denominator:** the number below the division line in a fraction.
- **Reciprocal:** one divided by a number.
- **Pole:** an input location where a mathematical function grows without bound.

## Functions

All functions are in the package `ricemath.orbit`. Use the same length and time units in one call.
Angles are in radians. The library does not change units.
Scalar inputs broadcast over singleton dimensions. A vector has 3 rows (`3-by-N`).
Select a function in the index to go to its section.

| Function | Call | Result |
|---|---|---|
| [`true_from_eccentric`](#true_from_eccentric) | `ricemath.orbit.true_from_eccentric(eccentric_anomaly, e)` | numeric array |
| [`eccentric_from_true`](#eccentric_from_true) | `ricemath.orbit.eccentric_from_true(true_anomaly, e)` | numeric array |
| [`mean_from_eccentric`](#mean_from_eccentric) | `ricemath.orbit.mean_from_eccentric(eccentric_anomaly, e)` | numeric array |
| [`true_from_hyperbolic`](#true_from_hyperbolic) | `ricemath.orbit.true_from_hyperbolic(hyperbolic_anomaly, e)` | numeric array |
| [`hyperbolic_from_true`](#hyperbolic_from_true) | `ricemath.orbit.hyperbolic_from_true(true_anomaly, e)` | numeric array |
| [`mean_from_hyperbolic`](#mean_from_hyperbolic) | `ricemath.orbit.mean_from_hyperbolic(hyperbolic_anomaly, e)` | numeric array |
| [`eccentric_from_mean`](#eccentric_from_mean) | `ricemath.orbit.eccentric_from_mean(mean_anomaly, e)` | numeric array |
| [`hyperbolic_from_mean`](#hyperbolic_from_mean) | `ricemath.orbit.hyperbolic_from_mean(mean_anomaly, e)` | numeric array |
| [`true_from_parabolic_mean`](#true_from_parabolic_mean) | `ricemath.orbit.true_from_parabolic_mean(mean_anomaly)` | numeric array |
| [`parabolic_mean_from_true`](#parabolic_mean_from_true) | `ricemath.orbit.parabolic_mean_from_true(true_anomaly)` | numeric array |
| [`true_from_mean`](#true_from_mean) | `ricemath.orbit.true_from_mean(mean_anomaly, e)` | numeric array |
| [`stumpff_c2`](#stumpff_c2) | `ricemath.orbit.stumpff_c2(psi)` | numeric array |
| [`stumpff_c3`](#stumpff_c3) | `ricemath.orbit.stumpff_c3(psi)` | numeric array |
| [`classical_to_state`](#classical_to_state) | `ricemath.orbit.classical_to_state(elements, mu)` | `r`, `v` |
| [`state_to_classical`](#state_to_classical) | `ricemath.orbit.state_to_classical(state, mu)` | `p`, `e`, `i`, `raan`, `argp`, `nu` |
| [`equinoctial_to_state`](#equinoctial_to_state) | `ricemath.orbit.equinoctial_to_state(elements, mu)` | `r`, `v` |
| [`state_to_equinoctial`](#state_to_equinoctial) | `ricemath.orbit.state_to_equinoctial(state, mu)` | `p`, `f`, `g`, `h`, `k`, `l` |
| [`classical_to_equinoctial`](#classical_to_equinoctial) | `ricemath.orbit.classical_to_equinoctial(elements)` | `p`, `f`, `g`, `h`, `k`, `l` |
| [`equinoctial_to_classical`](#equinoctial_to_classical) | `ricemath.orbit.equinoctial_to_classical(elements)` | `p`, `e`, `i`, `raan`, `argp`, `nu` |
| [`propagate`](#propagate) | `ricemath.orbit.propagate(state, dt, mu)` | `r`, `v` |
| [`j2_rates`](#j2_rates) | `ricemath.orbit.j2_rates(a, e, i, mu, j2, r_eq)` | `raan_dot`, `argp_dot`, `mean_anomaly_dot` |
| [`hohmann`](#hohmann) | `ricemath.orbit.hohmann(r1, r2, mu)` | `dv1`, `dv2`, `tof` |
| [`bielliptic`](#bielliptic) | `ricemath.orbit.bielliptic(r1, rb, r2, mu)` | `dv1`, `dv2`, `dv3`, `tof` |
| [`plane_change`](#plane_change) | `ricemath.orbit.plane_change(v, angle)` | numeric array |
| [`combined_plane_change`](#combined_plane_change) | `ricemath.orbit.combined_plane_change(v1, v2, angle)` | numeric array |
| [`universal_anomaly`](#universal_anomaly) | `ricemath.orbit.universal_anomaly(r0, rv0, alpha, dt, mu)` | numeric array |
| [`sun_synchronous_inclination`](#sun_synchronous_inclination) | `ricemath.orbit.sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq)` | numeric array |
| [`nodal_period`](#nodal_period) | `ricemath.orbit.nodal_period(a, e, i, mu, j2, r_eq)` | numeric array |
| [`apsidal_period`](#apsidal_period) | `ricemath.orbit.apsidal_period(a, e, i, mu, j2, r_eq)` | numeric array |
| [`sun_synchronous_semi_major_axis`](#sun_synchronous_semi_major_axis) | `ricemath.orbit.sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq)` | numeric array |
| [`time_of_flight`](#time_of_flight) | `ricemath.orbit.time_of_flight(p, e, nu1, nu2, mu)` | numeric array |
| [`true_at_time`](#true_at_time) | `ricemath.orbit.true_at_time(p, e, nu0, dt, mu)` | numeric array |
| [`departure_delta_v`](#departure_delta_v) | `ricemath.orbit.departure_delta_v(r, v_inf, mu)` | numeric array |
| [`rendezvous_phase_angle`](#rendezvous_phase_angle) | `ricemath.orbit.rendezvous_phase_angle(r1, r2, mu)` | numeric array |
| [`phasing`](#phasing) | `ricemath.orbit.phasing(r, phase, revs, mu)` | `dv1`, `dv2`, `tof` |
| [`flight_path_angle`](#flight_path_angle) | `ricemath.orbit.flight_path_angle(e, nu)` | numeric array |
| [`radius_at_true`](#radius_at_true) | `ricemath.orbit.radius_at_true(p, e, nu)` | numeric array |
| [`speed_at_true`](#speed_at_true) | `ricemath.orbit.speed_at_true(p, e, nu, mu)` | numeric array |
| [`true_at_radius`](#true_at_radius) | `ricemath.orbit.true_at_radius(p, e, r)` | numeric array |
| [`mean_longitude_from_true`](#mean_longitude_from_true) | `ricemath.orbit.mean_longitude_from_true(f, g, true_longitude)` | numeric array |
| [`eccentric_longitude_from_mean`](#eccentric_longitude_from_mean) | `ricemath.orbit.eccentric_longitude_from_mean(f, g, mean_longitude)` | numeric array |
| [`true_longitude_from_mean`](#true_longitude_from_mean) | `ricemath.orbit.true_longitude_from_mean(f, g, mean_longitude)` | numeric array |
| [`propagate_j2_secular`](#propagate_j2_secular) | `ricemath.orbit.propagate_j2_secular(elements, dt, mu, j2, r_eq)` | `p`, `e`, `i`, `raan`, `argp`, `nu` |
| [`add`](#add) | `ricemath.orbit.add(a, b)` | `v` |
| [`sub`](#sub) | `ricemath.orbit.sub(a, b)` | `v` |
| [`scale`](#scale) | `ricemath.orbit.scale(s, a)` | `v` |
| [`dot`](#dot) | `ricemath.orbit.dot(a, b)` | numeric array |
| [`cross`](#cross) | `ricemath.orbit.cross(a, b)` | `v` |
| [`norm`](#norm) | `ricemath.orbit.norm(a)` | numeric array |
| [`classical_to_delaunay`](#classical_to_delaunay) | `ricemath.orbit.classical_to_delaunay(elements, mu)` | `big_l`, `big_g`, `big_h`, `l`, `g`, `h` |
| [`delaunay_to_classical`](#delaunay_to_classical) | `ricemath.orbit.delaunay_to_classical(d, mu)` | `p`, `e`, `i`, `raan`, `argp`, `nu` |
| [`lambert_multi`](#lambert_multi) | `ricemath.orbit.lambert_multi(r1, r2, tof, mu, direction, revs, right_branch)` | `v1`, `v2` |
| [`lambert_min_energy`](#lambert_min_energy) | `ricemath.orbit.lambert_min_energy(r1, r2, mu, direction)` | `axis`, `time` |
| [`lambert_parabolic_time`](#lambert_parabolic_time) | `ricemath.orbit.lambert_parabolic_time(r1, r2, mu, direction)` | numeric array |
| [`lambert`](#lambert) | `ricemath.orbit.lambert(r1, r2, tof, mu, direction)` | `v1`, `v2` |
| [`lambert_izzo`](#lambert_izzo) | `ricemath.orbit.lambert_izzo(r1, r2, tof, mu, direction)` | `v1`, `v2` |
| [`lambert_izzo_multi`](#lambert_izzo_multi) | `ricemath.orbit.lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch)` | `v1`, `v2` |
<<<<<<< HEAD
| [`cr3bp_mass_ratio`](#cr3bp_mass_ratio) | `ricemath.orbit.cr3bp_mass_ratio(m1, m2)` | see the section |
| [`cr3bp_angular_rate`](#cr3bp_angular_rate) | `ricemath.orbit.cr3bp_angular_rate(a, mu)` | see the section |
| [`cr3bp_time_to_si`](#cr3bp_time_to_si) | `ricemath.orbit.cr3bp_time_to_si(t, n)` | see the section |
| [`cr3bp_time_from_si`](#cr3bp_time_from_si) | `ricemath.orbit.cr3bp_time_from_si(t, n)` | see the section |
| [`cr3bp_to_si`](#cr3bp_to_si) | `ricemath.orbit.cr3bp_to_si(state, a, n)` | see the section |
| [`cr3bp_from_si`](#cr3bp_from_si) | `ricemath.orbit.cr3bp_from_si(state, a, n)` | see the section |
| [`cr3bp_acceleration`](#cr3bp_acceleration) | `ricemath.orbit.cr3bp_acceleration(r, v, m)` | see the section |
| [`jacobi_constant`](#jacobi_constant) | `ricemath.orbit.jacobi_constant(r, v, m)` | see the section |
| [`lagrange_points`](#lagrange_points) | `ricemath.orbit.lagrange_points(m)` | see the section |
| [`state_transition_matrix`](#state_transition_matrix) | `ricemath.orbit.state_transition_matrix(state, dt, mu)` | see the section |
| [`propagate_covariance`](#propagate_covariance) | `ricemath.orbit.propagate_covariance(state, cov, dt, mu)` | see the section |
| [`propagate_covariance_with_noise`](#propagate_covariance_with_noise) | `ricemath.orbit.propagate_covariance_with_noise(state, cov, noise, dt, mu)` | see the section |
=======
| [`hill_drift_per_orbit`](#hill_drift_per_orbit) | `ricemath.orbit.hill_drift_per_orbit(da)` | numeric array |
| [`hill_drift_rate`](#hill_drift_rate) | `ricemath.orbit.hill_drift_rate(n, da)` | numeric array |
| [`edelbaum_delta_v`](#edelbaum_delta_v) | `ricemath.orbit.edelbaum_delta_v(v0, vf, di)` | numeric array |
| [`edelbaum_start_yaw`](#edelbaum_start_yaw) | `ricemath.orbit.edelbaum_start_yaw(v0, vf, di)` | numeric array |
| [`constant_acceleration_time`](#constant_acceleration_time) | `ricemath.orbit.constant_acceleration_time(dv, a)` | numeric array |
| [`oberth_excess_speed`](#oberth_excess_speed) | `ricemath.orbit.oberth_excess_speed(v_inf, dv, rp, mu)` | numeric array |
| [`ground_track_shift`](#ground_track_shift) | `ricemath.orbit.ground_track_shift(period, omega)` | numeric array |
| [`cw_state_transition`](#cw_state_transition) | `ricemath.orbit.cw_state_transition(n, t)` | numeric array |
| [`cw_propagate`](#cw_propagate) | `ricemath.orbit.cw_propagate(state, n, t)` | `r`, `v` |
| [`cw_two_impulse`](#cw_two_impulse) | `ricemath.orbit.cw_two_impulse(state, n, tof)` | `v1`, `v2` |
| [`repeat_ground_track_semi_major_axis`](#repeat_ground_track_semi_major_axis) | `ricemath.orbit.repeat_ground_track_semi_major_axis(revs, days, omega, mu)` | numeric array |
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932
| [`tle_checksum`](#tle_checksum) | `ricemath.orbit.tle_checksum(line)` | numeric array |
| [`parse_tle`](#parse_tle) | `ricemath.orbit.parse_tle(line1, line2)` | struct |
| [`sgp4_init`](#sgp4_init) | `ricemath.orbit.sgp4_init(tle, gravity)` | struct |

<<<<<<< HEAD
Not in this language: abs, acos, asin, asinh, atan, atan2, atanh, cbrt, copysign, cos, cosh, exp, exp_m1, hypot, is_finite, is_nan, ln, ln_1p, max, min, round, sin, sinh, sqrt, tan, tanh, to_f64, cw_state_transition, cw_propagate, cw_two_impulse, hill_drift_per_orbit, hill_drift_rate, edelbaum_delta_v, edelbaum_start_yaw, constant_acceleration_time, oberth_excess_speed, ground_track_shift, repeat_ground_track_semi_major_axis
=======
Not in this language: abs, acos, asin, asinh, atan, atan2, atanh, cbrt, copysign, cos, cosh, exp, exp_m1, hypot, is_finite, is_nan, ln, ln_1p, max, min, round, sin, sinh, sqrt, tan, tanh, to_f64, cr3bp_mass_ratio, cr3bp_acceleration, jacobi_constant, lagrange_points, cr3bp_angular_rate, cr3bp_to_si, cr3bp_from_si, cr3bp_time_to_si, cr3bp_time_from_si, state_transition_matrix, propagate_covariance, propagate_covariance_with_noise
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

### `tle_checksum`

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

Computes the check digit of one two-line element line.

- Input: `line`, a char row of text. Digits count their value, a minus sign counts 1, other characters count 0.
- Result: the sum modulo 10, as a double from 0 to 9.
- Errors: `ricemath:orbit:invalid_input` for text that is not a char row.

```matlab
ricemath.orbit.tle_checksum('-0A14.38+9A19B2.41A 4C A 9Ay6A.05')
% ans = 7
```

### `parse_tle`

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

Reads the two lines of an element set into a record.

- Inputs: `line1`, `line2`, char rows of the two lines.
- Result: a struct with the fields of the C record: `satnum`, `classification`, `designator`, `epoch_year`, `epoch_day`, `ndot`, `nddot`, `bstar`, `ephemeris_type`, `element_number`, `inclination`, `raan`, `eccentricity`, `arg_perigee`, `mean_anomaly`, `mean_motion`, `rev_number`. Angles are in degrees. The mean motion is in revolutions per day.
- Errors: `ricemath:orbit:invalid_input`. The field names the bad part, for example `line1.checksum` or `satnum`.

```matlab
t = ricemath.orbit.parse_tle(line1, line2);
```

The test `matlab/tests/test_tle.m` compares every row of `tests/data/tle.tsv` at 2.3e-16 relative.

### `sgp4_init`

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

Builds an SGP4 model record from a parsed element set. SGP4 propagation is not offered in MATLAB or Octave yet.

- Inputs: `tle`, a struct from `parse_tle`; `gravity`, 0 for WGS-72 or 1 for WGS-84.
- Result: a struct with the field `words`, a 1-by-64 `uint64` array. Treat it as opaque.
- Errors: `ricemath:orbit:invalid_input`, for example for a gravity code other than 0 or 1.

### `version`

- **Call:** `ricemath.orbit.version()`.

- **Result:** character vector with the version of the library, for example `0.1.2`.

- **Errors:** none.

### `true_from_eccentric`

- **In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

- **Call:** `result = ricemath.orbit.true_from_eccentric(eccentric_anomaly, e)`, or `[result, err] = ricemath.orbit.true_from_eccentric(eccentric_anomaly, e)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | real array | rad | eccentric anomaly in rad | any finite value. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite in `[0, 1)`. |

- **Result:** real array, same size as the broadcast inputs. True anomaly in rad, with full turns retained. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.true_from_eccentric(1, 0.3);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.27992405471
```

- **Method:** Uses a half-angle correction that stays accurate near a parabola.

### `eccentric_from_true`

- **In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

- **Call:** `result = ricemath.orbit.eccentric_from_true(true_anomaly, e)`, or `[result, err] = ricemath.orbit.eccentric_from_true(true_anomaly, e)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | real array | rad | true anomaly in rad | any finite value. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite in `[0, 1)`. |

- **Result:** real array, same size as the broadcast inputs. Eccentric anomaly in rad, with full turns retained. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.eccentric_from_true(1, 0.3);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.762523386116
```

- **Method:** Uses the inverse half-angle correction.

### `mean_from_eccentric`

- **In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

- **Call:** `result = ricemath.orbit.mean_from_eccentric(eccentric_anomaly, e)`, or `[result, err] = ricemath.orbit.mean_from_eccentric(eccentric_anomaly, e)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | real array | rad | eccentric anomaly in rad | any finite value. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite in `[0, 1)`. |

- **Result:** real array, same size as the broadcast inputs. Elliptic mean anomaly in rad, with full turns retained. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.mean_from_eccentric(1, 0.3);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.747558704558
```

- **Method:** Evaluates Kepler's equation with a series near zero.

### `true_from_hyperbolic`

- **In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

- **Call:** `result = ricemath.orbit.true_from_hyperbolic(hyperbolic_anomaly, e)`, or `[result, err] = ricemath.orbit.true_from_hyperbolic(hyperbolic_anomaly, e)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | real array | dimensionless | dimensionless hyperbolic anomaly | any finite value. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and greater than one. |

- **Result:** real array, same size as the broadcast inputs. True anomaly in rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.true_from_hyperbolic(1, 1.5);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.60357258004
```

- **Method:** Uses hyperbolic half-angle functions.

### `hyperbolic_from_true`

- **In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

- **Call:** `result = ricemath.orbit.hyperbolic_from_true(true_anomaly, e)`, or `[result, err] = ricemath.orbit.hyperbolic_from_true(true_anomaly, e)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | real array | - | true anomaly | it must lie strictly between the hyperbola's asymptotes in rad; any finite value. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and greater than one. |

- **Result:** real array, same size as the broadcast inputs. Dimensionless hyperbolic anomaly. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.hyperbolic_from_true(1, 1.5);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.498713495861
```

- **Method:** Uses the inverse hyperbolic half-angle relation.

### `mean_from_hyperbolic`

- **In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

- **Call:** `result = ricemath.orbit.mean_from_hyperbolic(hyperbolic_anomaly, e)`, or `[result, err] = ricemath.orbit.mean_from_hyperbolic(hyperbolic_anomaly, e)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | real array | dimensionless | dimensionless hyperbolic anomaly | any finite value. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and greater than one. |

- **Result:** real array, same size as the broadcast inputs. Dimensionless hyperbolic mean anomaly. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.mean_from_hyperbolic(1, 1.5);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.762801790466
```

- **Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

### `eccentric_from_mean`

- **In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

- **Call:** `result = ricemath.orbit.eccentric_from_mean(mean_anomaly, e)`, or `[result, err] = ricemath.orbit.eccentric_from_mean(mean_anomaly, e)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | real array | rad | elliptic mean anomaly in rad | any finite value. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite in `[0, 1)`. |

- **Result:** real array, same size as the broadcast inputs. Eccentric anomaly in rad, with full turns retained. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.eccentric_from_mean(1, 0.3);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.28809131321
```

- **Method:** Solves Kepler's equation with bounded Newton steps.

### `hyperbolic_from_mean`

- **In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

- **Call:** `result = ricemath.orbit.hyperbolic_from_mean(mean_anomaly, e)`, or `[result, err] = ricemath.orbit.hyperbolic_from_mean(mean_anomaly, e)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | real array | dimensionless | dimensionless hyperbolic mean anomaly | any finite value. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and greater than one. |

- **Result:** real array, same size as the broadcast inputs. Dimensionless hyperbolic anomaly. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.hyperbolic_from_mean(1, 1.5);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.1616354445
```

- **Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.

### `true_from_parabolic_mean`

- **In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

- **Call:** `result = ricemath.orbit.true_from_parabolic_mean(mean_anomaly)`, or `[result, err] = ricemath.orbit.true_from_parabolic_mean(mean_anomaly)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | real array | dimensionless | dimensionless parabolic mean anomaly from Barker's equation | any finite value. |

- **Result:** real array, same size as the broadcast inputs. True anomaly in rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.true_from_parabolic_mean(1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.37091962105
```

- **Method:** Solves Barker's cubic relation with inverse hyperbolic functions.

### `parabolic_mean_from_true`

- **In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

- **Call:** `result = ricemath.orbit.parabolic_mean_from_true(true_anomaly)`, or `[result, err] = ricemath.orbit.parabolic_mean_from_true(true_anomaly)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | real array | rad | true anomaly, with magnitude less than mathematical pi in rad | any finite value. |

- **Result:** real array, same size as the broadcast inputs. Dimensionless parabolic mean anomaly. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.parabolic_mean_from_true(1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.600649828874
```

- **Method:** Evaluates Barker's equation from the tangent of half the angle.

### `true_from_mean`

- **In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

- **Call:** `result = ricemath.orbit.true_from_mean(mean_anomaly, e)`, or `[result, err] = ricemath.orbit.true_from_mean(mean_anomaly, e)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | real array | dimensionless | finite mean anomaly | rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and at least zero. |

- **Result:** real array, same size as the broadcast inputs. True anomaly in rad; full turns are retained for an ellipse. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.true_from_mean(1, 0.3);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.59376613311
```

- **Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

### `stumpff_c2`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:** `result = ricemath.orbit.stumpff_c2(psi)`, or `[result, err] = ricemath.orbit.stumpff_c2(psi)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | real array | dimensionless | dimensionless universal-variable argument `alpha * chi^2` | any finite value. |

- **Result:** real array, same size as the broadcast inputs. Dimensionless helper value; at zero the value is one half. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** The input is not finite or the result overflows the selected float type.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.stumpff_c2(1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.459697694132
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `stumpff_c3`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:** `result = ricemath.orbit.stumpff_c3(psi)`, or `[result, err] = ricemath.orbit.stumpff_c3(psi)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | real array | dimensionless | dimensionless universal-variable argument `alpha * chi^2` | any finite value. |

- **Result:** real array, same size as the broadcast inputs. Dimensionless helper value; at zero the value is one sixth. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** The input is not finite or the result overflows the selected float type.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.stumpff_c3(1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.158529015192
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `classical_to_state`

- **In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

- **Call:** `result = ricemath.orbit.classical_to_state(elements, mu)`, or `[result, err] = ricemath.orbit.classical_to_state(elements, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | scalar struct | - | scalar struct with the classical fields. | - |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `r`, `v`. A state with position in `L` and velocity in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
elements = struct('p', 7000, 'e', 0.01, 'i', 0.9, 'raan', 0.5, 'argp', 1, 'nu', 0.3);
result = ricemath.orbit.classical_to_state(elements, 398600.4418);
fprintf('r:'); fprintf(' %.12g', result.r); fprintf('\n');
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
```

<!-- example output -->
```text
r: -363.350853697 4533.84870035 5233.47013951
v: -7.05039453915 -2.392980494 1.61313010548
```

- **Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

### `state_to_classical`

- **In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

- **Call:** `result = ricemath.orbit.state_to_classical(state, mu)`, or `[result, err] = ricemath.orbit.state_to_classical(state, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | scalar struct | - | scalar struct with the fields `r` and `v`. | - |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `p`, `e`, `i`, `raan`, `argp`, `nu`. Classical elements with the units and principal angle ranges above. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
state = struct('r', [7000; 0; 0], 'v', [0; 7.5; 1]);
result = ricemath.orbit.state_to_classical(state, 398600.4418);
fprintf('p:'); fprintf(' %.12g', result.p); fprintf('\n');
fprintf('e:'); fprintf(' %.12g', result.e); fprintf('\n');
fprintf('i:'); fprintf(' %.12g', result.i); fprintf('\n');
fprintf('raan:'); fprintf(' %.12g', result.raan); fprintf('\n');
fprintf('argp:'); fprintf(' %.12g', result.argp); fprintf('\n');
fprintf('nu:'); fprintf(' %.12g', result.nu); fprintf('\n');
```

<!-- example output -->
```text
p: 7037.74934953
e: 0.00539276421846
i: 0.132551532297
raan: 0
argp: 0
nu: 0
```

- **Method:** Uses angular momentum and the eccentricity vector.

### `equinoctial_to_state`

- **In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

- **Call:** `result = ricemath.orbit.equinoctial_to_state(elements, mu)`, or `[result, err] = ricemath.orbit.equinoctial_to_state(elements, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | scalar struct | - | scalar struct with the equinoctial fields. | - |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `r`, `v`. A state with position in `L` and velocity in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
elements = struct('p', 7000, 'f', 0.01, 'g', 0.02, 'h', 0.1, 'k', 0.05, 'l', 0.3);
result = ricemath.orbit.equinoctial_to_state(elements, 398600.4418);
fprintf('r:'); fprintf(' %.12g', result.r); fprintf('\n');
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
```

<!-- example output -->
```text
r: 6573.11730533 2061.94195405 -248.023635163
v: -2.29722911593 7.11707423454 1.67406355291
```

- **Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

### `state_to_equinoctial`

- **In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

- **Call:** `result = ricemath.orbit.state_to_equinoctial(state, mu)`, or `[result, err] = ricemath.orbit.state_to_equinoctial(state, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | scalar struct | - | scalar struct with the fields `r` and `v`. | - |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `p`, `f`, `g`, `h`, `k`, `l`. Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
state = struct('r', [7000; 0; 0], 'v', [0; 7.5; 1]);
result = ricemath.orbit.state_to_equinoctial(state, 398600.4418);
fprintf('p:'); fprintf(' %.12g', result.p); fprintf('\n');
fprintf('f:'); fprintf(' %.12g', result.f); fprintf('\n');
fprintf('g:'); fprintf(' %.12g', result.g); fprintf('\n');
fprintf('h:'); fprintf(' %.12g', result.h); fprintf('\n');
fprintf('k:'); fprintf(' %.12g', result.k); fprintf('\n');
fprintf('l:'); fprintf(' %.12g', result.l); fprintf('\n');
```

<!-- example output -->
```text
p: 7037.74934953
f: 0.00539276421846
g: 0
h: 0.0663729752108
k: 0
l: 0
```

- **Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

### `classical_to_equinoctial`

- **In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

- **Call:** `result = ricemath.orbit.classical_to_equinoctial(elements)`, or `[result, err] = ricemath.orbit.classical_to_equinoctial(elements)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | scalar struct | - | scalar struct with the classical fields. | - |

- **Result:** scalar struct with the fields `p`, `f`, `g`, `h`, `k`, `l`. Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
elements = struct('p', 7000, 'e', 0.01, 'i', 0.9, 'raan', 0.5, 'argp', 1, 'nu', 0.3);
result = ricemath.orbit.classical_to_equinoctial(elements);
fprintf('p:'); fprintf(' %.12g', result.p); fprintf('\n');
fprintf('f:'); fprintf(' %.12g', result.f); fprintf('\n');
fprintf('g:'); fprintf(' %.12g', result.g); fprintf('\n');
fprintf('h:'); fprintf(' %.12g', result.h); fprintf('\n');
fprintf('k:'); fprintf(' %.12g', result.k); fprintf('\n');
fprintf('l:'); fprintf(' %.12g', result.l); fprintf('\n');
```

<!-- example output -->
```text
p: 7000
f: 0.000707372016677
g: 0.00997494986604
h: 0.423920702018
k: 0.231588935009
l: 1.8
```

- **Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

### `equinoctial_to_classical`

- **In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

- **Call:** `result = ricemath.orbit.equinoctial_to_classical(elements)`, or `[result, err] = ricemath.orbit.equinoctial_to_classical(elements)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | scalar struct | - | scalar struct with the equinoctial fields. | - |

- **Result:** scalar struct with the fields `p`, `e`, `i`, `raan`, `argp`, `nu`. Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
elements = struct('p', 7000, 'f', 0.01, 'g', 0.02, 'h', 0.1, 'k', 0.05, 'l', 0.3);
result = ricemath.orbit.equinoctial_to_classical(elements);
fprintf('p:'); fprintf(' %.12g', result.p); fprintf('\n');
fprintf('e:'); fprintf(' %.12g', result.e); fprintf('\n');
fprintf('i:'); fprintf(' %.12g', result.i); fprintf('\n');
fprintf('raan:'); fprintf(' %.12g', result.raan); fprintf('\n');
fprintf('argp:'); fprintf(' %.12g', result.argp); fprintf('\n');
fprintf('nu:'); fprintf(' %.12g', result.nu); fprintf('\n');
```

<!-- example output -->
```text
p: 7000
e: 0.022360679775
i: 0.222682028682
raan: 0.463647609001
argp: 0.643501108793
nu: -0.807148717794
```

- **Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

### `propagate`

- **In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

- **Call:** `result = ricemath.orbit.propagate(state, dt, mu)`, or `[result, err] = ricemath.orbit.propagate(state, dt, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | scalar struct | - | scalar struct with the fields `r` and `v`. | - |
| `dt` | real array | t | time step in `t` | finite, with either sign or zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `r`, `v`. A state with position in `L` and velocity in `L/t`, in the input frame. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
state = struct('r', [7000; 0; 0], 'v', [0; 7.5; 1]);
result = ricemath.orbit.propagate(state, 600, 398600.4418);
fprintf('r:'); fprintf(' %.12g', result.r); fprintf('\n');
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
```

<!-- example output -->
```text
r: 5586.83119668 4193.03082865 559.070777153
v: -4.5429287912 5.98753718315 0.798338291087
```

- **Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.

### `j2_rates`

- **In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

- **Call:** `result = ricemath.orbit.j2_rates(a, e, i, mu, j2, r_eq)`, or `[result, err] = ricemath.orbit.j2_rates(a, e, i, mu, j2, r_eq)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real array | L | semi-major axis in `L` | finite and greater than zero. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite in `[0, 1)`. |
| `i` | real array | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | real array | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `r_eq` | real array | L | equatorial radius of the central body in `L` | finite and greater than zero. |

- **Result:** scalar struct with the fields `raan_dot`, `argp_dot`, `mean_anomaly_dot`. `raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.j2_rates(7000, 0.01, 0.9, 398600.4418, 1.08263e-3, 6378.137);
fprintf('raan_dot:'); fprintf(' %.12g', result.raan_dot); fprintf('\n');
fprintf('argp_dot:'); fprintf(' %.12g', result.argp_dot); fprintf('\n');
fprintf('mean_anomaly_dot:'); fprintf(' %.12g', result.mean_anomaly_dot); fprintf('\n');
```

<!-- example output -->
```text
raan_dot: -9.03627802618e-07
argp_dot: 6.77415439721e-07
mean_anomaly_dot: 0.00107812331848
```

- **Method:** Evaluates the first-order secular J2 relations.

### `hohmann`

- **In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

- **Call:** `result = ricemath.orbit.hohmann(r1, r2, mu)`, or `[result, err] = ricemath.orbit.hohmann(r1, r2, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | real array | L | starting circular radius in `L` | finite and greater than zero. |
| `r2` | real array | L | ending circular radius in `L` | finite and greater than zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `dv1`, `dv2`, `tof`. `dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.hohmann(6678, 42164, 398600.4418);
fprintf('dv1:'); fprintf(' %.12g', result.dv1); fprintf('\n');
fprintf('dv2:'); fprintf(' %.12g', result.dv2); fprintf('\n');
fprintf('tof:'); fprintf(' %.12g', result.tof); fprintf('\n');
```

<!-- example output -->
```text
dv1: 2.42576902831
dv2: 1.46683871528
tof: 18990.0518385
```

- **Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

### `bielliptic`

- **In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

- **Call:** `result = ricemath.orbit.bielliptic(r1, rb, r2, mu)`, or `[result, err] = ricemath.orbit.bielliptic(r1, rb, r2, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | real array | L | starting circular radius in `L` | finite and greater than zero. |
| `rb` | real array | L | intermediate apoapsis radius in `L` | finite and greater than zero. It must be at least both `r1` and `r2`. |
| `r2` | real array | L | ending circular radius in `L` | finite and greater than zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `dv1`, `dv2`, `dv3`, `tof`. `dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.bielliptic(6678, 90000, 42164, 398600.4418);
fprintf('dv1:'); fprintf(' %.12g', result.dv1); fprintf('\n');
fprintf('dv2:'); fprintf(' %.12g', result.dv2); fprintf('\n');
fprintf('dv3:'); fprintf(' %.12g', result.dv3); fprintf('\n');
fprintf('tof:'); fprintf(' %.12g', result.tof); fprintf('\n');
```

<!-- example output -->
```text
dv1: 2.8160413961
dv2: 0.898828176042
dv3: -0.513542053047
tof: 137413.391549
```

- **Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

### `plane_change`

- **In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

- **Call:** `result = ricemath.orbit.plane_change(v, angle)`, or `[result, err] = ricemath.orbit.plane_change(v, angle)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | real array | L/t | speed before and after the turn in `L/t` | finite and at least zero. |
| `angle` | real array | rad | angle between the old and new velocity directions in rad | finite in `[0, pi]`. |

- **Result:** real array, same size as the broadcast inputs. Nonnegative delta-v magnitude in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.plane_change(7.5, 0.1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.74968753906
```

- **Method:** Uses the sine of half the turn angle.

### `combined_plane_change`

- **In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

- **Call:** `result = ricemath.orbit.combined_plane_change(v1, v2, angle)`, or `[result, err] = ricemath.orbit.combined_plane_change(v1, v2, angle)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v1` | real array | L/t | speed before the burn in `L/t` | finite and at least zero. |
| `v2` | real array | L/t | speed after the burn in `L/t` | finite and at least zero. |
| `angle` | real array | rad | angle between the old and new velocity directions in rad | finite in `[0, pi]`. |

- **Result:** real array, same size as the broadcast inputs. Nonnegative delta-v magnitude in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.combined_plane_change(7.5, 7.0, 0.1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.880092407539
```

- **Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

### `universal_anomaly`

- **In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

- **Call:** `result = ricemath.orbit.universal_anomaly(r0, rv0, alpha, dt, mu)`, or `[result, err] = ricemath.orbit.universal_anomaly(r0, rv0, alpha, dt, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r0` | real array | L | starting radius in `L` | finite and greater than zero. |
| `rv0` | real array | L^2/t | starting position dot velocity in `L^2/t` | any finite value. |
| `alpha` | real array | 1/L | reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu` | any finite value. |
| `dt` | real array | t | time step in `t` | finite, with either sign or zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Universal anomaly `chi` in `sqrt(L)`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.universal_anomaly(7000, 0, 1.446e-4, 600, 398600.4418);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
54.1607329526
```

- **Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.

### `sun_synchronous_inclination`

- **In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

- **Call:** `result = ricemath.orbit.sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq)`, or `[result, err] = ricemath.orbit.sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real array | L | semi-major axis in `L` | finite and greater than zero. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite in `[0, 1)`. |
| `raan_dot` | real array | rad/t | desired node longitude rate in `rad/t` | any finite value. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | real array | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `r_eq` | real array | L | equatorial radius of the central body in `L` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Inclination in `[0, pi]` rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.sun_synchronous_inclination(7000, 0.001, 1.991e-7, 398600.4418, 1.08263e-3, 6378.137);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.70821742396
```

- **Method:** Inverts the first-order J2 node rate with inverse cosine.

### `nodal_period`

- **In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

- **Call:** `result = ricemath.orbit.nodal_period(a, e, i, mu, j2, r_eq)`, or `[result, err] = ricemath.orbit.nodal_period(a, e, i, mu, j2, r_eq)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real array | L | semi-major axis in `L` | finite and greater than zero. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite in `[0, 1)`. |
| `i` | real array | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | real array | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `r_eq` | real array | L | equatorial radius of the central body in `L` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Node-to-node period in `t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.nodal_period(7000, 0.01, 0.9, 398600.4418, 1.08263e-3, 6378.137);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
5824.23158387
```

- **Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

### `apsidal_period`

- **In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

- **Call:** `result = ricemath.orbit.apsidal_period(a, e, i, mu, j2, r_eq)`, or `[result, err] = ricemath.orbit.apsidal_period(a, e, i, mu, j2, r_eq)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real array | L | semi-major axis in `L` | finite and greater than zero. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite in `[0, 1)`. |
| `i` | real array | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | real array | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `r_eq` | real array | L | equatorial radius of the central body in `L` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Periapsis rotation period in `t`, using the magnitude of its rate. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.apsidal_period(7000, 0.01, 0.9, 398600.4418, 1.08263e-3, 6378.137);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
9275231.91642
```

- **Method:** Divides a full turn by the magnitude of the periapsis argument rate.

### `sun_synchronous_semi_major_axis`

- **In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

- **Call:** `result = ricemath.orbit.sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq)`, or `[result, err] = ricemath.orbit.sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real array | dimensionless | dimensionless eccentricity | finite in `[0, 1)`. |
| `i` | real array | rad | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound. |
| `raan_dot` | real array | rad/t | desired node longitude rate in `rad/t` | any finite value. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | real array | dimensionless | dimensionless bulge coefficient | any finite value, including zero and either sign. |
| `r_eq` | real array | L | equatorial radius of the central body in `L` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Semi-major axis in `L`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.sun_synchronous_semi_major_axis(0.001, 1.7, 1.991e-7, 398600.4418, 1.08263e-3, 6378.137);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
6878.47859311
```

- **Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

### `time_of_flight`

- **In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

- **Call:** `result = ricemath.orbit.time_of_flight(p, e, nu1, nu2, mu)`, or `[result, err] = ricemath.orbit.time_of_flight(p, e, nu1, nu2, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real array | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and at least zero. |
| `nu1` | real array | rad | starting true anomaly in rad | any finite value. |
| `nu2` | real array | rad | ending true anomaly in rad | any finite value. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Time in `t`; in `[0, period)` for an ellipse, and signed for an open path. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.time_of_flight(7000, 0.1, 0, 1, 398600.4418);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
789.618533899
```

- **Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

### `true_at_time`

- **In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

- **Call:** `result = ricemath.orbit.true_at_time(p, e, nu0, dt, mu)`, or `[result, err] = ricemath.orbit.true_at_time(p, e, nu0, dt, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real array | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and at least zero. |
| `nu0` | real array | rad | starting true anomaly in rad | any finite value. |
| `dt` | real array | t | time step in `t` | finite, with either sign or zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. True anomaly in `(-pi, pi]` rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.true_at_time(7000, 0.1, 0, 600, 398600.4418);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.768939511335
```

- **Method:** Advances mean anomaly with time and solves for true anomaly.

### `departure_delta_v`

- **In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

- **Call:** `result = ricemath.orbit.departure_delta_v(r, v_inf, mu)`, or `[result, err] = ricemath.orbit.departure_delta_v(r, v_inf, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real array | L | starting circular radius in `L` | finite and greater than zero. |
| `v_inf` | real array | L/t | speed remaining far from the central body in `L/t` | finite and at least zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Departure delta-v magnitude in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.departure_delta_v(6678, 3, 398600.4418);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
3.60452641587
```

- **Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

### `rendezvous_phase_angle`

- **In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

- **Call:** `result = ricemath.orbit.rendezvous_phase_angle(r1, r2, mu)`, or `[result, err] = ricemath.orbit.rendezvous_phase_angle(r1, r2, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | real array | L | starting circular radius in `L` | finite and greater than zero. |
| `r2` | real array | L | target circular radius in `L` | finite and greater than zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Target lead angle in rad, without wrapping; a negative value means the target is behind. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.rendezvous_phase_angle(6678, 42164, 398600.4418);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.75680771569
```

- **Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.

### `phasing`

- **In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

- **Call:** `result = ricemath.orbit.phasing(r, phase, revs, mu)`, or `[result, err] = ricemath.orbit.phasing(r, phase, revs, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real array | L | circular radius in `L` | finite and greater than zero. |
| `phase` | real array | rad | target angular lead in rad | finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period. |
| `revs` | integer-valued `double` | dimensionless | temporary-orbit revolution count | whole number in `[0, 4294967295]` |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `dv1`, `dv2`, `tof`. `dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.phasing(42164, 0.2, 2, 398600.4418);
fprintf('dv1:'); fprintf(' %.12g', result.dv1); fprintf('\n');
fprintf('dv2:'); fprintf(' %.12g', result.dv2); fprintf('\n');
fprintf('tof:'); fprintf(' %.12g', result.tof); fprintf('\n');
```

<!-- example output -->
```text
dv1: 0.0165757370831
dv2: 0.0165757370831
tof: 169584.469468
```

- **Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

### `flight_path_angle`

- **In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

- **Call:** `result = ricemath.orbit.flight_path_angle(e, nu)`, or `[result, err] = ricemath.orbit.flight_path_angle(e, nu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real array | dimensionless | dimensionless eccentricity | finite and at least zero. |
| `nu` | real array | rad | true anomaly in rad | any finite value. |

- **Result:** real array, same size as the broadcast inputs. Flight-path angle in rad; positive for motion away from the centre. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.flight_path_angle(0.3, 1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.213906927985
```

- **Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

### `radius_at_true`

- **In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

- **Call:** `result = ricemath.orbit.radius_at_true(p, e, nu)`, or `[result, err] = ricemath.orbit.radius_at_true(p, e, nu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real array | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and at least zero. |
| `nu` | real array | rad | true anomaly in rad | any finite value. |

- **Result:** real array, same size as the broadcast inputs. Radius in `L`, measured from the centre rather than the surface. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.radius_at_true(7000, 0.1, 1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
6641.17574323
```

- **Method:** Evaluates the conic radius relation.

### `speed_at_true`

- **In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

- **Call:** `result = ricemath.orbit.speed_at_true(p, e, nu, mu)`, or `[result, err] = ricemath.orbit.speed_at_true(p, e, nu, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real array | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and at least zero. |
| `nu` | real array | rad | true anomaly in rad | any finite value. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Speed in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.speed_at_true(7000, 0.1, 1, 398600.4418);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
7.97907436256
```

- **Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

### `true_at_radius`

- **In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

- **Call:** `result = ricemath.orbit.true_at_radius(p, e, r)`, or `[result, err] = ricemath.orbit.true_at_radius(p, e, r)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real array | L | semi-latus rectum in `L` | finite and greater than zero. |
| `e` | real array | dimensionless | dimensionless eccentricity | finite and at least zero. |
| `r` | real array | L | required radius in `L` | finite and greater than zero. |

- **Result:** real array, same size as the broadcast inputs. Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.true_at_radius(7000, 0.1, 7100);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.71211126899
```

- **Method:** Inverts the conic radius relation with inverse cosine.

### `mean_longitude_from_true`

- **In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

- **Call:** `result = ricemath.orbit.mean_longitude_from_true(f, g, true_longitude)`, or `[result, err] = ricemath.orbit.mean_longitude_from_true(f, g, true_longitude)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | real array | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `g` | real array | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `true_longitude` | real array | rad | true longitude in rad | any finite value. |

- **Result:** real array, same size as the broadcast inputs. Mean longitude in `[0, 2 pi)` rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** A shape coordinate or longitude is not finite, or the shape is not elliptic.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.mean_longitude_from_true(0.01, 0.02, 1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1.00470407965
```

- **Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.

### `eccentric_longitude_from_mean`

- **In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

- **Call:** `result = ricemath.orbit.eccentric_longitude_from_mean(f, g, mean_longitude)`, or `[result, err] = ricemath.orbit.eccentric_longitude_from_mean(f, g, mean_longitude)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | real array | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `g` | real array | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `mean_longitude` | real array | rad | mean longitude in rad | any finite value. |

- **Result:** real array, same size as the broadcast inputs. Eccentric longitude in `[0, 2 pi)` rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.eccentric_longitude_from_mean(0.01, 0.02, 1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.997554296984
```

- **Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.

### `true_longitude_from_mean`

- **In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

- **Call:** `result = ricemath.orbit.true_longitude_from_mean(f, g, mean_longitude)`, or `[result, err] = ricemath.orbit.true_longitude_from_mean(f, g, mean_longitude)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | real array | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `g` | real array | dimensionless | dimensionless equinoctial shape coordinates | both finite, with `hypot(f, g) < 1`. |
| `mean_longitude` | real array | rad | mean longitude in rad | any finite value. |

- **Result:** real array, same size as the broadcast inputs. True longitude in `[0, 2 pi)` rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.true_longitude_from_mean(0.01, 0.02, 1);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
0.995080797335
```

- **Method:** Solves for eccentric longitude and applies a half-angle correction.

### `propagate_j2_secular`

- **In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

- **Call:** `result = ricemath.orbit.propagate_j2_secular(elements, dt, mu, j2, r_eq)`, or `[result, err] = ricemath.orbit.propagate_j2_secular(elements, dt, mu, j2, r_eq)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | scalar struct | - | scalar struct with the classical fields; `e` must be in `[0, 1)`. | - |
| `dt` | real array | t | time step in `t` | finite, with either sign or zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `j2` | real array | dimensionless | dimensionless bulge coefficient | any finite value. |
| `r_eq` | real array | L | central body equatorial radius in `L` | finite and greater than zero. |

- **Result:** scalar struct with the fields `p`, `e`, `i`, `raan`, `argp`, `nu`. Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
elements = struct('p', 7000, 'e', 0.01, 'i', 0.9, 'raan', 0.5, 'argp', 1, 'nu', 0.3);
result = ricemath.orbit.propagate_j2_secular(elements, 3600, 398600.4418, 1.08263e-3, 6378.137);
fprintf('p:'); fprintf(' %.12g', result.p); fprintf('\n');
fprintf('e:'); fprintf(' %.12g', result.e); fprintf('\n');
fprintf('i:'); fprintf(' %.12g', result.i); fprintf('\n');
fprintf('raan:'); fprintf(' %.12g', result.raan); fprintf('\n');
fprintf('argp:'); fprintf(' %.12g', result.argp); fprintf('\n');
fprintf('nu:'); fprintf(' %.12g', result.nu); fprintf('\n');
```

<!-- example output -->
```text
p: 7000
e: 0.01
i: 0.9
raan: 0.496748078339
argp: 1.00243784215
nu: -2.12546066216
```

- **Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.

### `add`

- **In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

- **Call:** `result = ricemath.orbit.add(a, b)`, or `[result, err] = ricemath.orbit.add(a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real 3-by-N array | - | three-part vectors in the same frame and unit | no range checks. |
| `b` | real 3-by-N array | - | three-part vectors in the same frame and unit | no range checks. |

- **Result:** scalar struct with the fields `v`. Three-part sum in the input unit. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.add([1; 2; 3], [4; 5; 6]);
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
```

<!-- example output -->
```text
v: 5 7 9
```

- **Method:** Adds matching parts.

### `sub`

- **In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

- **Call:** `result = ricemath.orbit.sub(a, b)`, or `[result, err] = ricemath.orbit.sub(a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real 3-by-N array | - | three-part vectors in the same frame and unit | no range checks. |
| `b` | real 3-by-N array | - | three-part vectors in the same frame and unit | no range checks. |

- **Result:** scalar struct with the fields `v`. Three-part difference in the input unit. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.sub([1; 2; 3], [4; 5; 6]);
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
```

<!-- example output -->
```text
v: -3 -3 -3
```

- **Method:** Subtracts matching parts.

### `scale`

- **In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

- **Call:** `result = ricemath.orbit.scale(s, a)`, or `[result, err] = ricemath.orbit.scale(s, a)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | real array | - | multiplier | any float value, with the unit needed for the calculation. |
| `a` | real 3-by-N array | - | three-part vector | any float parts in a common unit. |

- **Result:** scalar struct with the fields `v`. A vector whose unit is the product of the input units. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.scale(2, [1; 2; 3]);
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
```

<!-- example output -->
```text
v: 2 4 6
```

- **Method:** Multiplies each vector part by the scalar.

### `dot`

- **In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

- **Call:** `result = ricemath.orbit.dot(a, b)`, or `[result, err] = ricemath.orbit.dot(a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real 3-by-N array | - | three-part vectors in the same frame | no range checks. |
| `b` | real 3-by-N array | - | three-part vectors in the same frame | no range checks. |

- **Result:** real array, same size as the broadcast inputs. One number with the product of the input units. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.dot([1; 2; 3], [4; 5; 6]);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
32
```

- **Method:** Sums the three matching-part products in a fixed order.

### `cross`

- **In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

- **Call:** `result = ricemath.orbit.cross(a, b)`, or `[result, err] = ricemath.orbit.cross(a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real 3-by-N array | - | three-part vectors in the same frame | no range checks. |
| `b` | real 3-by-N array | - | three-part vectors in the same frame | no range checks. |

- **Result:** scalar struct with the fields `v`. A perpendicular vector with the product of the input units. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.cross([1; 2; 3], [4; 5; 6]);
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
```

<!-- example output -->
```text
v: -3 6 -3
```

- **Method:** Uses the three cross-product differences in a fixed order.

### `norm`

- **In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

- **Call:** `result = ricemath.orbit.norm(a)`, or `[result, err] = ricemath.orbit.norm(a)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real 3-by-N array | - | three-part vector with a common unit | no range checks. |

- **Result:** real array, same size as the broadcast inputs. Nonnegative vector length in the input unit for finite inputs. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.norm([3; 4; 12]);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
13
```

- **Method:** Scales by the largest part before calculating the square root.

### `classical_to_delaunay`

- **In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

- **Call:** `result = ricemath.orbit.classical_to_delaunay(elements, mu)`, or `[result, err] = ricemath.orbit.classical_to_delaunay(elements, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | scalar struct | - | scalar struct with the classical fields; `e` must be in `[0, 1)`. | - |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `big_l`, `big_g`, `big_h`, `l`, `g`, `h`. Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
elements = struct('p', 7000, 'e', 0.01, 'i', 0.9, 'raan', 0.5, 'argp', 1, 'nu', 0.3);
result = ricemath.orbit.classical_to_delaunay(elements, 398600.4418);
fprintf('big_l:'); fprintf(' %.12g', result.big_l); fprintf('\n');
fprintf('big_g:'); fprintf(' %.12g', result.big_g); fprintf('\n');
fprintf('big_h:'); fprintf(' %.12g', result.big_h); fprintf('\n');
fprintf('l:'); fprintf(' %.12g', result.l); fprintf('\n');
fprintf('g:'); fprintf(' %.12g', result.g); fprintf('\n');
fprintf('h:'); fprintf(' %.12g', result.h); fprintf('\n');
```

<!-- example output -->
```text
big_l: 52825.0143475
big_g: 52822.3730308
big_h: 32834.9136236
l: 0.294131685088
g: 1
h: 0.5
```

- **Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

### `delaunay_to_classical`

- **In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

- **Call:** `result = ricemath.orbit.delaunay_to_classical(d, mu)`, or `[result, err] = ricemath.orbit.delaunay_to_classical(d, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d.big_l` | real array | L^2/t | first action in `L^2/t` | finite and positive. |
| `d.big_g` | real array | L^2/t | angular momentum action in `L^2/t` | finite in `(0, d.big_l]`. |
| `d.big_h` | real array | L^2/t | action along `z` in `L^2/t` | finite in `[-d.big_g, d.big_g]`. |
| `d.l` | real array | rad | mean anomaly, periapsis argument, and node longitude in rad | any finite values. |
| `d.g` | real array | rad | mean anomaly, periapsis argument, and node longitude in rad | any finite values. |
| `d.h` | real array | rad | mean anomaly, periapsis argument, and node longitude in rad | any finite values. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |

- **Result:** scalar struct with the fields `p`, `e`, `i`, `raan`, `argp`, `nu`. Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
d = struct('big_l', 50000, 'big_g', 49000, 'big_h', 30000, 'l', 0.5, 'g', 1, 'h', 0.3);
result = ricemath.orbit.delaunay_to_classical(d, 398600.4418);
fprintf('p:'); fprintf(' %.12g', result.p); fprintf('\n');
fprintf('e:'); fprintf(' %.12g', result.e); fprintf('\n');
fprintf('i:'); fprintf(' %.12g', result.i); fprintf('\n');
fprintf('raan:'); fprintf(' %.12g', result.raan); fprintf('\n');
fprintf('argp:'); fprintf(' %.12g', result.argp); fprintf('\n');
fprintf('nu:'); fprintf(' %.12g', result.nu); fprintf('\n');
```

<!-- example output -->
```text
p: 6023.57586248
e: 0.198997487421
i: 0.911899604785
raan: 0.3
argp: 1
nu: 0.740915938012
```

- **Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.

### `lambert_multi`

- **In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:** `result = ricemath.orbit.lambert_multi(r1, r2, tof, mu, direction, revs, right_branch)`, or `[result, err] = ricemath.orbit.lambert_multi(r1, r2, tof, mu, direction, revs, right_branch)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | real 3-by-N array | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | real 3-by-N array | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `tof` | real array | t | travel time in `t` | finite and greater than zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | integer-valued `double` (0 or 1) | dimensionless | travel direction | `0` for prograde or `1` for retrograde; no other value |
| `revs` | integer-valued `double` | dimensionless | number of full revolutions | whole number in `[0, 4294967295]` |
| `right_branch` | integer-valued `int32` (0 or 1) | - | choice of solution | `1` selects the higher universal-variable solution, `0` the lower; ignored when `revs` is `0` |

- **Result:** scalar struct with the fields `v1`, `v2`. `v1` and `v2`, each a velocity vector in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
r1 = [7000; 0; 0];
r2 = [0; 8000; 1000];
result = ricemath.orbit.lambert_multi(r1, r2, 20000, 398600.4418, 0, 1, 1);
fprintf('v1:'); fprintf(' %.12g', result.v1); fprintf('\n');
fprintf('v2:'); fprintf(' %.12g', result.v2); fprintf('\n');
```

<!-- example output -->
```text
v1: 7.16826855675 4.92346731251 0.615433414064
v2: -4.30803389845 -6.46421372026 -0.808026715032
```

- **Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.

### `lambert_min_energy`

- **In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

- **Call:** `result = ricemath.orbit.lambert_min_energy(r1, r2, mu, direction)`, or `[result, err] = ricemath.orbit.lambert_min_energy(r1, r2, mu, direction)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | real 3-by-N array | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | real 3-by-N array | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | integer-valued `double` (0 or 1) | dimensionless | travel direction | `0` for prograde or `1` for retrograde; no other value |

- **Result:** scalar struct with the fields `axis`, `time`. A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
r1 = [7000; 0; 0];
r2 = [0; 8000; 1000];
result = ricemath.orbit.lambert_min_energy(r1, r2, 398600.4418, 0);
fprintf('axis:'); fprintf(' %.12g', result.axis); fprintf('\n');
fprintf('time:'); fprintf(' %.12g', result.time); fprintf('\n');
```

<!-- example output -->
```text
axis: 6434.83400008
time: 2487.56467892
```

- **Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

### `lambert_parabolic_time`

- **In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

- **Call:** `result = ricemath.orbit.lambert_parabolic_time(r1, r2, mu, direction)`, or `[result, err] = ricemath.orbit.lambert_parabolic_time(r1, r2, mu, direction)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | real 3-by-N array | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | real 3-by-N array | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | integer-valued `double` (0 or 1) | dimensionless | travel direction | `0` for prograde or `1` for retrograde; no other value |

- **Result:** real array, same size as the broadcast inputs. Parabolic transfer time in `t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
r1 = [7000; 0; 0];
r2 = [0; 8000; 1000];
result = ricemath.orbit.lambert_parabolic_time(r1, r2, 398600.4418, 0);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
1013.46531611
```

- **Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

### `lambert`

- **In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

- **Call:** `result = ricemath.orbit.lambert(r1, r2, tof, mu, direction)`, or `[result, err] = ricemath.orbit.lambert(r1, r2, tof, mu, direction)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | real 3-by-N array | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | real 3-by-N array | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `tof` | real array | t | travel time in `t` | finite and greater than zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | integer-valued `double` (0 or 1) | dimensionless | travel direction | `0` for prograde or `1` for retrograde; no other value |

- **Result:** scalar struct with the fields `v1`, `v2`. `v1` and `v2`, each a velocity vector in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
r1 = [7000; 0; 0];
r2 = [0; 8000; 1000];
result = ricemath.orbit.lambert(r1, r2, 3000, 398600.4418, 0);
fprintf('v1:'); fprintf(' %.12g', result.v1); fprintf('\n');
fprintf('v2:'); fprintf(' %.12g', result.v2); fprintf('\n');
```

<!-- example output -->
```text
v1: 3.85861211796 6.12795123958 0.765993904947
v2: -5.36195733463 -3.02141583893 -0.377676979867
```

- **Method:** Solves the universal-variable time equation in an interval below the first full revolution.


### `lambert_izzo`

- **In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

- **Call:** `result = ricemath.orbit.lambert_izzo(r1, r2, tof, mu, direction)`, or `[result, err] = ricemath.orbit.lambert_izzo(r1, r2, tof, mu, direction)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | real 3-by-N array | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | real 3-by-N array | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `tof` | real array | t | travel time in `t` | finite and greater than zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | integer-valued `double` (0 or 1) | dimensionless | travel direction | `0` for prograde or `1` for retrograde; no other value |

- **Result:** scalar struct with the fields `v1`, `v2`. `v1` and `v2`, each a velocity vector in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
r1 = [7000; 0; 0];
r2 = [0; 8000; 1000];
result = ricemath.orbit.lambert_izzo(r1, r2, 3000, 398600.4418, 0);
fprintf('v1:'); fprintf(' %.12g', result.v1); fprintf('\n');
fprintf('v2:'); fprintf(' %.12g', result.v2); fprintf('\n');
```

<!-- example output -->
```text
v1: 3.85861211796 6.12795123958 0.765993904947
v2: -5.36195733463 -3.02141583893 -0.377676979867
```

- **Method:** Izzo's root search on the Lancaster-Blanchard time equation.

### `lambert_izzo_multi`

- **In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:** `result = ricemath.orbit.lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch)`, or `[result, err] = ricemath.orbit.lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | real 3-by-N array | L | starting position vector in `L` | three finite parts and a nonzero vector. |
| `r2` | real 3-by-N array | L | ending position vector in `L` | three finite parts and a nonzero vector. |
| `tof` | real array | t | travel time in `t` | finite and greater than zero. |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero. |
| `direction` | integer-valued `double` (0 or 1) | dimensionless | travel direction | `0` for prograde or `1` for retrograde; no other value |
| `revs` | integer-valued `double` | dimensionless | number of full revolutions | whole number in `[0, 65535]` |
| `right_branch` | integer-valued `int32` (0 or 1) | - | choice of solution | `1` selects the larger `x` (the low universal-variable solution), `0` the other; ignored when `revs` is `0`; opposite of `lambert_multi` |

- **Result:** scalar struct with the fields `v1`, `v2`. `v1` and `v2`, each a velocity vector in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or `revs` is above 65535.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists; `ricemath:orbit:no_convergence` when the search reaches its step limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
r1 = [7000; 0; 0];
r2 = [0; 8000; 1000];
result = ricemath.orbit.lambert_izzo_multi(r1, r2, 20000, 398600.4418, 0, 1, 1);
fprintf('v1:'); fprintf(' %.12g', result.v1); fprintf('\n');
fprintf('v2:'); fprintf(' %.12g', result.v2); fprintf('\n');
```

<!-- example output -->
```text
v1: -1.79416552664 9.12623723012 1.14077965376
v2: -7.98545757635 2.98275510091 0.372844387614
```

- **Method:** Finds the minimum travel time for `revs`, then bisects the selected side; zero revolutions uses `lambert_izzo`.

<<<<<<< HEAD
### `cr3bp_mass_ratio`

- **In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

- **Call:** `result = ricemath.orbit.cr3bp_mass_ratio(m1, m2)`, or `[result, err] = ricemath.orbit.cr3bp_mass_ratio(m1, m2)`.

- **Inputs:** `m1` and `m2`, masses in one unit.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m1` | real array or struct | - | see the list above | finite and greater than zero. |
| `m2` | real array or struct | - | see the list above | finite and greater than zero. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.
=======
### `hill_drift_per_orbit`

- **In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

- **Call:** `result = ricemath.orbit.hill_drift_per_orbit(da)`, or `[result, err] = ricemath.orbit.hill_drift_per_orbit(da)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `da` | real array | L | difference of semi-major axis, chaser minus target, in `L` | finite and not zero is allowed |

- **Result:** real array, same size as the broadcast inputs. Along-track drift per orbit in L (negative when the chaser is lower). Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```matlab
<<<<<<< HEAD
result = ricemath.orbit.cr3bp_mass_ratio(81, 1);
=======
result = ricemath.orbit.hill_drift_per_orbit(1);
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
<<<<<<< HEAD
0.0121951219512
```

- **Method:** m2 / (m1 + m2).

### `cr3bp_angular_rate`

- **In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

- **Call:** `result = ricemath.orbit.cr3bp_angular_rate(a, mu)`, or `[result, err] = ricemath.orbit.cr3bp_angular_rate(a, mu)`.

- **Inputs:** `a` distance in `L`, `mu` gravity strength in `L^3/t^2`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | real array or struct | - | see the list above | finite and greater than zero. |
| `mu` | real array or struct | - | see the list above | finite and greater than zero. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.
=======
-9.42477796077
```

- **Method:** Multiplies the semi-major axis difference by minus three pi.

### `hill_drift_rate`

- **In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

- **Call:** `result = ricemath.orbit.hill_drift_rate(n, da)`, or `[result, err] = ricemath.orbit.hill_drift_rate(n, da)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real array | rad/t | mean motion of the target in rad/t | finite and greater than zero |
| `da` | real array | L | difference of semi-major axis, chaser minus target, in `L` | finite |

- **Result:** real array, same size as the broadcast inputs. Along-track drift speed in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```matlab
<<<<<<< HEAD
result = ricemath.orbit.cr3bp_angular_rate(384400000, 3.986e14 + 4.905e12);
=======
result = ricemath.orbit.hill_drift_rate(0.00113, 5);
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
<<<<<<< HEAD
2.41890219477e-18
```

- **Method:** sqrt(mu / a^3).

### `cr3bp_time_to_si`

- **In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

- **Call:** `result = ricemath.orbit.cr3bp_time_to_si(t, n)`, or `[result, err] = ricemath.orbit.cr3bp_time_to_si(t, n)`.

- **Inputs:** `t` normalized time, `n` angular rate in radians per second.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | real array or struct | - | see the list above | finite; `n` greater than zero. |
| `n` | real array or struct | - | see the list above | finite; `n` greater than zero. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.
=======
-0.008475
```

- **Method:** Multiplies the semi-major axis difference by minus three halves of the mean motion.

### `edelbaum_delta_v`

- **In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

- **Call:** `result = ricemath.orbit.edelbaum_delta_v(v0, vf, di)`, or `[result, err] = ricemath.orbit.edelbaum_delta_v(v0, vf, di)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v0` | real array | L/t | start circular speed in `L/t` | finite and greater than zero |
| `vf` | real array | L/t | end circular speed in `L/t` | finite and greater than zero |
| `di` | real array | rad | change of inclination in rad | finite |

- **Result:** real array, same size as the broadcast inputs. Total speed change in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```matlab
<<<<<<< HEAD
result = ricemath.orbit.cr3bp_time_to_si(2, 2.6653e-06);
=======
result = ricemath.orbit.edelbaum_delta_v(7.726, 3.0747, 0.4974188368183839);
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
<<<<<<< HEAD
750384.572093
```

- **Method:** t / n.

### `cr3bp_time_from_si`

- **In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

- **Call:** `result = ricemath.orbit.cr3bp_time_from_si(t, n)`, or `[result, err] = ricemath.orbit.cr3bp_time_from_si(t, n)`.

- **Inputs:** `t` time in seconds, `n` angular rate in radians per second.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | real array or struct | - | see the list above | finite; `n` greater than zero. |
| `n` | real array or struct | - | see the list above | finite; `n` greater than zero. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.
=======
5.95097410826
```

- **Method:** Applies the Edelbaum formula for a transfer with constant thrust and a plane change.

### `edelbaum_start_yaw`

- **In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

- **Call:** `result = ricemath.orbit.edelbaum_start_yaw(v0, vf, di)`, or `[result, err] = ricemath.orbit.edelbaum_start_yaw(v0, vf, di)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v0` | real array | L/t | start circular speed in `L/t` | finite and greater than zero |
| `vf` | real array | L/t | end circular speed in `L/t` | finite and greater than zero |
| `di` | real array | rad | change of inclination in rad | finite |

- **Result:** real array, same size as the broadcast inputs. Start yaw angle in rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```matlab
<<<<<<< HEAD
result = ricemath.orbit.cr3bp_time_from_si(750384.572093, 2.6653e-06);
=======
result = ricemath.orbit.edelbaum_start_yaw(7.726, 3.0747, 0.4974188368183839);
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
<<<<<<< HEAD
2
```

- **Method:** t * n.

### `cr3bp_to_si`

- **In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

- **Call:** `result = ricemath.orbit.cr3bp_to_si(state, a, n)`, or `[result, err] = ricemath.orbit.cr3bp_to_si(state, a, n)`.

- **Inputs:** `state` struct with `r` and `v`, `a` distance unit, `n` angular rate.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | real array or struct | - | see the list above | finite; `a` and `n` greater than zero. |
| `a` | real array or struct | - | see the list above | finite; `a` and `n` greater than zero. |
| `n` | real array or struct | - | see the list above | finite; `a` and `n` greater than zero. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.
=======
0.37240625682
```

- **Method:** Applies the Edelbaum formula for the steering angle at the start of the transfer.

### `constant_acceleration_time`

- **In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

- **Call:** `result = ricemath.orbit.constant_acceleration_time(dv, a)`, or `[result, err] = ricemath.orbit.constant_acceleration_time(dv, a)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dv` | real array | L/t | speed change in `L/t` | finite and greater than zero |
| `a` | real array | L/t^2 | acceleration in `L/t^2` | finite and greater than zero |

- **Result:** real array, same size as the broadcast inputs. Time in t. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```matlab
<<<<<<< HEAD
state = struct('r', [0.2; 0.3; 0.1], 'v', [0.1; -0.2; 0.05]);
result = ricemath.orbit.cr3bp_to_si(state, 384400000, 2.6653e-06);
=======
result = ricemath.orbit.constant_acceleration_time(0.5, 0.0001);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
5000
```

- **Method:** Divides the speed change by the acceleration.

### `oberth_excess_speed`

- **In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

- **Call:** `result = ricemath.orbit.oberth_excess_speed(v_inf, dv, rp, mu)`, or `[result, err] = ricemath.orbit.oberth_excess_speed(v_inf, dv, rp, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v_inf` | real array | L/t | excess speed before the burn in `L/t` | finite and not negative |
| `dv` | real array | L/t | speed change of the burn in `L/t` | finite |
| `rp` | real array | L | distance of the closest point in `L` | finite and greater than zero |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

- **Result:** real array, same size as the broadcast inputs. Excess speed after the burn in `L/t`. A burn that leaves a bound orbit gives no value. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.oberth_excess_speed(3, 1, 6678, 398600.4418);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
5.71495684936
```

- **Method:** Keeps the energy of the hyperbola: the speed at the closest point rises by the burn and the escape energy is taken away.

### `ground_track_shift`

- **In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

- **Call:** `result = ricemath.orbit.ground_track_shift(period, omega)`, or `[result, err] = ricemath.orbit.ground_track_shift(period, omega)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | real array | t | orbit period in `t` | finite and greater than zero |
| `omega` | real array | rad/t | rotation rate of the central body in rad/t | finite |

- **Result:** real array, same size as the broadcast inputs. Shift of the track per orbit in rad. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.ground_track_shift(5400, 7.2921159e-05);
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
-0.3937742586
```

- **Method:** Multiplies the period by the rotation rate of the central body.

### `cw_state_transition`

- **In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

- **Call:** `result = ricemath.orbit.cw_state_transition(n, t)`, or `[result, err] = ricemath.orbit.cw_state_transition(n, t)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | real array | rad/t | mean motion of the target in rad/t | finite and greater than zero |
| `t` | real array | t | time in `t` | finite and not negative |

- **Result:** numeric array with 36 rows, the matrix row by row. Use `reshape(result, 6, 6).'` to get the 6-by-6 matrix. The state order is `x`, `y`, `z`, `vx`, `vy`, `vz`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.cw_state_transition(0.00113, 1700);
matrix = reshape(result, 6, 6).';
for row = 1:6
    fprintf(' %.12g', matrix(row, :)); fprintf('\n');
end
```

<!-- example output -->
```text
 5.02926737618 0 0 831.241463954 2377.1488945 0
 -5.89018287439 1 0 -2377.1488945 -1775.03414418 0
 0 0 -0.343089125393 0 0 831.241463954
 0.00318423667597 0 0 -0.343089125393 1.87860570854 0
 -0.00910614427017 0 0 -1.87860570854 -4.37235650157 0
 0 0 -0.00106141222532 0 0 -0.343089125393
```

- **Method:** Builds the closed-form Clohessy-Wiltshire matrix for the time.

### `cw_propagate`

- **In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

- **Call:** `result = ricemath.orbit.cw_propagate(state, n, t)`, or `[result, err] = ricemath.orbit.cw_propagate(state, n, t)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | scalar struct | - | scalar struct with the fields `r` and `v` in the frame of the target. | - |
| `n` | real array | rad/t | mean motion of the target in rad/t | finite and greater than zero |
| `t` | real array | t | time in `t` | finite and not negative |

- **Result:** scalar struct with the fields `r` (position in `L`) and `v` (velocity in `L/t`) at the time `t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
state = struct('r', [100; -250; 40], 'v', [0.2; -0.1; 0.05]);
result = ricemath.orbit.cw_propagate(state, 0.00113, 1700);
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932
fprintf('r:'); fprintf(' %.12g', result.r); fprintf('\n');
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
```

<!-- example output -->
```text
<<<<<<< HEAD
r: 76880000 115320000 38440000
v: 102.454132 -204.908264 51.227066
```

- **Method:** Scales positions by `a` and velocities by `a * n`.

### `cr3bp_from_si`

- **In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

- **Call:** `result = ricemath.orbit.cr3bp_from_si(state, a, n)`, or `[result, err] = ricemath.orbit.cr3bp_from_si(state, a, n)`.

- **Inputs:** `state` struct with `r` and `v`, `a` distance unit, `n` angular rate.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | real array or struct | - | see the list above | finite; `a` and `n` greater than zero. |
| `a` | real array or struct | - | see the list above | finite; `a` and `n` greater than zero. |
| `n` | real array or struct | - | see the list above | finite; `a` and `n` greater than zero. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.
=======
r: 431.460140959 -1136.94465192 27.838508182
v: 0.0619452716647 -0.849099918567 -0.0596109452826
```

- **Method:** Multiplies the start state by the Clohessy-Wiltshire transition matrix.

### `cw_two_impulse`

- **In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

- **Call:** `result = ricemath.orbit.cw_two_impulse(state, n, tof)`, or `[result, err] = ricemath.orbit.cw_two_impulse(state, n, tof)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | scalar struct | - | scalar struct with the fields `r` and `v` in the frame of the target. | - |
| `n` | real array | rad/t | mean motion of the target in rad/t | finite and greater than zero |
| `tof` | real array | t | flight time in `t` | finite and greater than zero. A value near a multiple of half an orbit gives no value |

- **Result:** scalar struct with the fields `v1` (first burn) and `v2` (second burn), each a 3-by-1 vector in `L/t`. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. A `tof` near a multiple of half an orbit, or a root of `8 (1 - cos x) - 3 x sin x`, gives no value.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```matlab
<<<<<<< HEAD
state = struct('r', [0.2; 0.3; 0.1], 'v', [0.1; -0.2; 0.05]);
result = ricemath.orbit.cr3bp_from_si(state, 384400000, 2.6653e-06);
fprintf('r:'); fprintf(' %.12g', result.r); fprintf('\n');
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
=======
state = struct('r', [100; -250; 40], 'v', [0.2; -0.1; 0.05]);
result = ricemath.orbit.cw_two_impulse(state, 0.00113, 2000);
fprintf('v1:'); fprintf(' %.12g', result.v1); fprintf('\n');
fprintf('v2:'); fprintf(' %.12g', result.v2); fprintf('\n');
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932
```

<!-- example output -->
```text
<<<<<<< HEAD
r: 5.20291363163e-10 7.80437044745e-10 2.60145681582e-10
v: 9.76046529778e-05 -0.000195209305956 4.88023264889e-05
```

- **Method:** Divides positions by `a` and velocities by `a * n`.

### `cr3bp_acceleration`

- **In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

- **Call:** `result = ricemath.orbit.cr3bp_acceleration(r, v, m)`, or `[result, err] = ricemath.orbit.cr3bp_acceleration(r, v, m)`.

- **Inputs:** `r` and `v` 3-by-N vectors, `m` mass ratio.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real array or struct | - | see the list above | `m` in (0, 1); finite vectors. |
| `v` | real array or struct | - | see the list above | `m` in (0, 1); finite vectors. |
| `m` | real array or struct | - | see the list above | `m` in (0, 1); finite vectors. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.
=======
v1: -0.424106559841 -0.0511755309219 -0.0127552806429
v2: -0.170798390334 -0.0748244690781 0.0585679871601
```

- **Method:** Solves the Clohessy-Wiltshire equations for the start velocity that reaches the origin at the flight time.

### `repeat_ground_track_semi_major_axis`

- **In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

- **Call:** `result = ricemath.orbit.repeat_ground_track_semi_major_axis(revs, days, omega, mu)`, or `[result, err] = ricemath.orbit.repeat_ground_track_semi_major_axis(revs, days, omega, mu)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `revs` | integer-valued `double` | dimensionless | number of revolutions | greater than zero; a whole number in `[0, 4294967295]` |
| `days` | integer-valued `double` | dimensionless | number of days | greater than zero; a whole number in `[0, 4294967295]` |
| `omega` | real array | rad/t | rotation rate of the central body in rad/t | finite and greater than zero |
| `mu` | real array | L^3/t^2 | gravity strength in `L^3/t^2` | finite and greater than zero |

- **Result:** real array, same size as the broadcast inputs. Semi-major axis in L. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit; `ricemath:orbit:no_value` when no finite answer exists. Read `err.field` and `err.reason` and correct that input.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

- **Example:**

```matlab
<<<<<<< HEAD
result = ricemath.orbit.cr3bp_acceleration([0.2; 0.3; 0.1], [0.1; -0.2; 0.05], 0.01215058560962404);
fprintf('v:'); fprintf(' %.12g', result.v); fprintf('\n');
```

<!-- example output -->
```text
v: -3.97966719502 -5.27287173917 -1.79095724639
```

- **Method:** Gravity of both bodies plus the rotating-frame terms.

### `jacobi_constant`

- **In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

- **Call:** `result = ricemath.orbit.jacobi_constant(r, v, m)`, or `[result, err] = ricemath.orbit.jacobi_constant(r, v, m)`.

- **Inputs:** `r` and `v` 3-by-N vectors, `m` mass ratio.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real array or struct | - | see the list above | `m` in (0, 1); finite vectors. |
| `v` | real array or struct | - | see the list above | `m` in (0, 1); finite vectors. |
| `m` | real array or struct | - | see the list above | `m` in (0, 1); finite vectors. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.jacobi_constant([0.2; 0.3; 0.1], [0.1; -0.2; 0.05], 0.01215058560962404);
=======
result = ricemath.orbit.repeat_ground_track_semi_major_axis(15, 1, 7.2921159e-05, 398600.4418);
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932
fprintf('%.12g\n', result);
```

<!-- example output -->
```text
<<<<<<< HEAD
5.29442365722
```

- **Method:** Twice the potential minus the squared speed.

### `lagrange_points`

- **In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

- **Call:** `result = ricemath.orbit.lagrange_points(m)`, or `[result, err] = ricemath.orbit.lagrange_points(m)`.

- **Inputs:** `m` mass ratio.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | real array or struct | - | see the list above | `m` in (0, 0.5]. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
result = ricemath.orbit.lagrange_points(0.01215058560962404);
fprintf('l1:'); fprintf(' %.12g', result.l1); fprintf('\n');
fprintf('l4:'); fprintf(' %.12g', result.l4); fprintf('\n');
```

<!-- example output -->
```text
l1: 0.836915125772 0 0
l4: 0.48784941439 0.866025403784 0
```

- **Method:** Solves the collinear points by root finding; the triangular points have a closed form.

### `state_transition_matrix`

- **In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an uncertainty or a filter forward.

- **Call:** `result = ricemath.orbit.state_transition_matrix(state, dt, mu)`, or `[result, err] = ricemath.orbit.state_transition_matrix(state, dt, mu)`.

- **Inputs:** `state` struct with `r` and `v`, `dt` time step, `mu` gravity strength.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | real array or struct | - | see the list above | finite; `mu` greater than zero. |
| `dt` | real array or struct | - | see the list above | finite; `mu` greater than zero. |
| `mu` | real array or struct | - | see the list above | finite; `mu` greater than zero. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
state = struct('r', [0.2; 0.3; 0.1], 'v', [0.1; -0.2; 0.05]);
result = ricemath.orbit.state_transition_matrix(state, 1.3, 1);
fprintf('m(1:3):'); fprintf(' %.12g', result.m(1:3)); fprintf('\n');
```

<!-- example output -->
```text
m(1:3): -4.29891538144 -6.71837145326 -2.28675860948
```

- **Method:** Two-body variational matrix; `m` holds 36 numbers, row by row.

### `propagate_covariance`

- **In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the uncertainty grows.

- **Call:** `result = ricemath.orbit.propagate_covariance(state, cov, dt, mu)`, or `[result, err] = ricemath.orbit.propagate_covariance(state, cov, dt, mu)`.

- **Inputs:** `state`, `cov` struct with the field `m` (36 numbers), `dt`, `mu`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | real array or struct | - | see the list above | finite; `mu` greater than zero. |
| `cov` | real array or struct | - | see the list above | finite; `mu` greater than zero. |
| `dt` | real array or struct | - | see the list above | finite; `mu` greater than zero. |
| `mu` | real array or struct | - | see the list above | finite; `mu` greater than zero. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
state = struct('r', [0.2; 0.3; 0.1], 'v', [0.1; -0.2; 0.05]);
cov = struct('m', zeros(36, 1));
cov.m([1, 8, 15, 22, 29, 36]) = [1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12];
result = ricemath.orbit.propagate_covariance(state, cov, 1.3, 1);
fprintf('m(1:3):'); fprintf(' %.12g', result.m(1:3)); fprintf('\n');
```

<!-- example output -->
```text
m(1:3): 0.000116597601052 0.00020129888493 5.7947123388e-05
```

- **Method:** Computes `P' = F P F^T` with the state transition matrix `F`.

### `propagate_covariance_with_noise`

- **In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

- **Call:** `result = ricemath.orbit.propagate_covariance_with_noise(state, cov, noise, dt, mu)`, or `[result, err] = ricemath.orbit.propagate_covariance_with_noise(state, cov, noise, dt, mu)`.

- **Inputs:** `state`, `cov` and `noise` structs with the field `m`, `dt`, `mu`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | real array or struct | - | see the list above | finite; `mu` greater than zero. |
| `cov` | real array or struct | - | see the list above | finite; `mu` greater than zero. |
| `noise` | real array or struct | - | see the list above | finite; `mu` greater than zero. |
| `dt` | real array or struct | - | see the list above | finite; `mu` greater than zero. |
| `mu` | real array or struct | - | see the list above | finite; `mu` greater than zero. |

- **Result:** numeric array or scalar struct with the C field names. Pass a `single` input to use single precision for the whole call; the result is then `single`.

- **Errors:** An input breaks the limits above or a calculated value is not finite.
  Identifiers: `ricemath:orbit:invalid_input` when an input breaks a limit. Read `err.field` and `err.reason` and correct that input.

- **Example:**

```matlab
state = struct('r', [0.2; 0.3; 0.1], 'v', [0.1; -0.2; 0.05]);
cov = struct('m', zeros(36, 1));
cov.m([1, 8, 15, 22, 29, 36]) = [1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12];
result = ricemath.orbit.propagate_covariance_with_noise(state, cov, cov, 1.3, 1);
fprintf('m(1:3):'); fprintf(' %.12g', result.m(1:3)); fprintf('\n');
```

<!-- example output -->
```text
m(1:3): 0.000117597601052 0.00020129888493 5.7947123388e-05
```

- **Method:** Computes `F P F^T + Q`.
=======
6932.38558873
```

- **Method:** Sets the period to the repeat time divided by the number of revolutions, then solves for the semi-major axis.
>>>>>>> ad6089ded54e7935331fb75d9f5f1d0a29568932

## Measured inputs

Plain calls are the same as before: the same arguments, the same results (to the last bit), the same errors.
This section is only for a caller who has a measured number. The rest of the page does not need it.

Replace any real scalar number by a scalar struct with the fields `value` and `std_dev`. Keep the argument
order and the original names. Numbers and structs can be mixed. A struct inside a record argument, such as the
`p` field of a classical struct, works the same way. Integer arguments such as `revs` stay exact numbers. The
functions in scope are listed in [uncertainty-scope.md](uncertainty-scope.md); functions with array inputs and
the text functions do not take structs. The gateway looks at a struct only after the numeric check of a plain
call has failed, so a plain call has no extra work.

The two calls side by side:

```matlab
plain    = ricemath.orbit.hohmann(7000, 42164, 398600.4418);
measured = ricemath.orbit.hohmann(struct('value', 7000, 'std_dev', 1), ...
                                  struct('value', 42164, 'std_dev', 2), 398600.4418);
```

The plain call returns the struct `dv1`, `dv2`, `tof`. The measured call returns a scalar struct with these
fields:

- `value`: the same structure as the plain result. Each nominal value is bit for bit the plain result.
- `std_dev`: the standard deviation of each output, in the unit of that output.
- `gradient`: a matrix with one row for each output and one column for each measured input position, in the
  plain argument order. A struct argument gives its fields in the order of its Inputs list. Exact integer
  arguments have no column.

An input with `std_dev` 0 adds no variance. When every input is exact, every `std_dev` is 0. A struct array is an
error.

**Independent inputs.** The call treats the inputs as independent: the correlation matrix is the identity.
For correlated inputs, use the returned gradient. For one output, the variance is the sum over all input pairs
of `g(i) * g(j) * u(i) * u(j) * r(i,j)`, where `g` is the gradient row, `u` holds the input standard
deviations (in the units of the inputs) and `r` is your correlation matrix:

```matlab
g = measured.gradient(1, :);
u = [1, 2, 0];
r = [1 0.5 0; 0.5 1 0; 0 0 1];
variance = (g .* u) * r * (g .* u)';
```

**Warnings and unavailable outputs.**

- If the interval of plus or minus two standard deviations leaves the range of an input, the call returns the
  full result and issues a warning with the identifier `ricemath:orbit:near_limit` that names the input. The
  result has a `near_limit` struct from output name to input name.
- Near a seam, a corner within 0.01 of the largest deviation returns `near_limit`, a larger deviation and the
  gradient scaled with it. A larger jump gives `NaN` for each affected output in `value`, `std_dev` and
  `gradient`, and a reason in the `unavailable` struct. Other outputs stay. If no output is left, the call
  raises `ricemath:orbit:no_value`.

**Errors.** The call raises an error for:

- a struct array;
- a `std_dev` that is missing, negative, infinite or NaN (the message names `std_dev`);
- a nominal value that the plain function rejects. The reason is the plain reason.

**Limitation.** A RiceMath uncertain handle that is stored as a `double` looks like any other number. The
gateway cannot recognise it, and it cannot see the correlations of that handle. Pass the values as structs and
use the returned gradient for correlations.

## Errors

A core error means that the library cannot give a result, for example because an input breaks a limit.
There are two forms.

- `value = ricemath.orbit.<name>(...)` throws an error. Catch it with `try` and `catch err`, then read `err.identifier` and `err.message`.
- `[value, err] = ricemath.orbit.<name>(...)` does not throw a core error. On success, `err` is `[]`. On a core error, `value` is `[]` and `err` is a struct.

The error identifiers are `ricemath:orbit:invalid_input`, `ricemath:orbit:no_value`, `ricemath:orbit:no_convergence`,
`ricemath:orbit:null_pointer`, `ricemath:orbit:panic` and `ricemath:orbit:unknown_error`.
The message uses the wording of the Rust library, for example `invalid input e: must be finite, at least 0 and less than 1`.

The error struct has the fields `code`, `status`, `kind_name`, `field`, `reason`, `set` and `message`.
The fields `expected`, `found`, `index`, `expected_value` and `found_value` appear only when the library sets them.
The kind is `mod(err.status, 256)`. The zero-based position of a named argument is `floor(err.status / 256) - 1`.
A failed broadcast gives no partial result.

A wrong argument count, class or shape always throws `ricemath:orbit:invalid_input`, also in the two-output form.
Inputs must be real, full `double` or `single` arrays.

## Number types

- Inputs are real, full `double` or `single` arrays. Integer selectors need whole values.
- Any `single` input or input field selects single precision for the whole call. Otherwise the call uses `double`.
- Vectors have 3 rows (`3-by-N`). Struct inputs are scalar structs with array fields. A struct result holds arrays in the same layout.
- An empty broadcast gives an empty result.
- `direction` is `0` (prograde) or `1` (retrograde). `revs` is a whole number in the `uint32` range. `right_branch` is an `int32` selector, `0` or `1`.

### Struct inputs

These are the fields of each struct input: state `r`, `v` (three components each); classical `p`, `e`, `i`, `raan`,
`argp`, `nu`; equinoctial `p`, `f`, `g`, `h`, `k`, `l`; Delaunay `big_l`, `big_g`,
`big_h`, `l`, `g`, `h`. Result vector fields have three components; others are scalars.

Choose one length unit `L` and one time unit `t` for a call.
For example, use kilometres and seconds throughout.
Then `mu` uses `L^3/t^2`, velocity uses `L/t`, and angular rates use `rad/t`.
The library does no unit conversion.
All scalar fields in a call use the same float type.

These descriptions apply to the struct inputs of the function sections:

- **State input:** `state.r` has three finite parts in `L` and must be nonzero; `state.v` has three finite parts in `L/t`.
- **Classical input:** `elements.p` is finite and positive in `L`; `elements.e` is finite and nonnegative, dimensionless; `elements.i` is finite in `[0, pi]` rad; `elements.raan`, `elements.argp`, and `elements.nu` are finite angles in rad.
- **Elliptic classical input:** the classical input rules apply, with `0 <= elements.e < 1`.
- **Equinoctial input:** `elements.p` is finite and positive in `L`; `elements.f`, `elements.g`, `elements.h`, and `elements.k` are finite and dimensionless; `elements.l` is a finite angle in rad.
- **Equinoctial shape:** `f` and `g` describe eccentricity and periapsis direction; `h` and `k` describe plane tilt and node direction.

An inclination bound uses mathematical pi: the `single` value of pi is above that bound and is rejected.
Classical results from a state use `i` in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`, and `nu` in `(-pi, pi]`.
An equatorial state uses `raan = 0`.
A circular state uses `argp = 0`.
An equinoctial result from a state uses `l` in `[0, 2 pi)`.
`invalid_input` identifies a bad input; `no_value` means no finite answer exists in the calculation; `no_convergence` means a search reached its step limit.

## Accuracy

The library was compared with a reference that uses high-precision arithmetic (60 digits).
Each result is compared with a bound of the form `k * eps * scale`, where `eps` is the smallest relative step of the number type.
The largest measured error is 49.92 times that step and scale for `double`, and 4.562 times for `single`.
The check has 2,791 `double` rows and 2,776 `single` rows. Some rows check that an error is reported.
The MATLAB and Octave interface adds no mathematics. It returns the bits of the C library result, in both precisions.
This is not a guarantee of accuracy for every input.

## Release notes

Newest first. Only changes that a MATLAB or Octave user can see are listed.
The [full change log](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md) lists all changes.

- **Not released.** No MATLAB or Octave release exists. Build the interface from a checkout, as in [Install](#install).
- **Library 0.1.1 (Rust, 2026-12-08).** The calculations that the interface calls are the same as in the Rust crate `ricemath-orbit` 0.1.1.
- **Library 0.1.0 (Rust, 2026-12-08).** The calculations include anomaly conversions, Kepler and Barker solvers, propagation, conversion between state, classical and equinoctial coordinates, Lambert transfers, Hohmann and bi-elliptic transfers, plane changes and first-order J2 estimates.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-orbit/issues).

## Technical notes

These notes are for maintainers.

### Status

Not published, including on File Exchange. `ricemath.orbit` calls the Rust core through
the C library and one stateless MEX gateway. Rebuild the Octave package's prebuilt gateway
for a different operating system, architecture or incompatible Octave ABI.

### Binding rules

Any `single` input or input field selects `_f32` for the whole call; otherwise double
is used. Inputs are real, full `double` or `single` arrays. Integer selectors require
exact values: `direction` is 0 (prograde) or 1 (retrograde), `revs` is in uint32 range,
and `right_branch` is an int32 selector.

Scalar channels broadcast over singleton dimensions; vectors have leading size 3
(`3-by-...`) and broadcast trailing dimensions. Input structs are scalar, with array
fields; result structs hold arrays in the same layout. Numeric results include empty
arrays for empty broadcasts. Use consistent length/time units and radians as in
[the C API](c-api.md); units are not converted.

`ricemath_orbit_mex('functions')` lists bound function names. C's `rm_orbit_error_kind` and `rm_orbit_error_kind_name` use the error record instead of wrappers.
Messages use Rust Display wording; later calls cannot change an earlier error record.

### Bits

The gateway preserves C library and Rust core result bits, status and detail fields, with no mathematical implementation.
Single inputs select single precision for the whole call. `test_replay.m` compares every native fixture result in both
precisions, including errors, by bits. This contract covers numerical channels, not printed decimal representations.

### Lint and tests

Run `nice -n 10 tools/gate.sh`; success ends with `GATE GREEN`. It checks generated files with
`python3 -I tools/matlab/gen_mex.py --check`, runs miss_hit `mh_style`, `mh_lint`, `mh_metric --ci` on `matlab/`,
and lints the C gateway with GCC, clang-tidy and cppcheck when available. Exceptions use only
`% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");`.

The gate builds the gateway and native replay data, then runs every
`matlab/tests/test_*.m` through `matlab/tests/run_tests.m`. To repeat that step:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-orbit-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ORBIT_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks example source, output and every `--list` function, and proves a
changed output line fails with its line number. `test_pkg.m` builds, installs, loads and
removes the binary package in temporary directories. Octave tests run in under one minute.

`test_docs.m` also runs each `matlab` example block of this page that is followed by the marker `<!-- example output -->`, and compares its printed output with the text block after the marker.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
