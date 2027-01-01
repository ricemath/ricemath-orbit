# ricemath-orbit, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

In Excel you type a formula such as `=ORBIT.HOHMANN(6678,42164,398600.4418)` in a cell.
The library has 57 functions. Each one starts with `ORBIT.`. All of them use double precision.
There are two ways to add the functions to Excel: the Office add-in and the XLL.
The text below explains both. Nothing is published to a package registry; you build both from a checkout of the repository.

## Install

### Which one to choose

- The **Office add-in** runs in Excel on Windows, on a Mac and on the web.
  Excel must support the `CustomFunctionsRuntime` and `SharedRuntime` 1.1 requirement sets.
  It needs a small local web server with HTTPS. Choose it when you do not use Windows desktop Excel.
- The **XLL** is a native add-in for 64-bit Excel on Windows. It needs no web server.
  It can be faster on big sheets. It is not signed. It does not work in 32-bit Excel, Excel for Mac or Excel on the web.
- Both give the same names and the same results. Load only one of them in an Excel session, or the names collide.

### Install the Office add-in

You need a checkout of the repository, Rust with the `wasm32-unknown-unknown` target, Node 22 or later, the TypeScript compiler `tsc`, and a trusted local HTTPS certificate.
Do these steps by hand on your computer.

1. Follow [the wasm build steps](https://github.com/ricemath/ricemath-orbit/blob/main/docs/wasm.md#build), then copy the module:

   ```sh
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm target/wasm/ricemath_orbit_wasm.wasm
   ```

2. From the repository root, with `tsc` on `PATH`, build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build checks metadata and manifest, compiles TypeScript and copies assets.
   If it prints `SKIPPED: wasm module is not built`, complete step 1 and rebuild.

3. Serve `target/excel/dist` as the HTTPS web root on `localhost:3000`, using an
   HTTPS server from the maker of this library and a certificate trusted by the Excel host.
   URLs in `excel/manifest.xml` are sideload placeholders; preserve the built
   directory layout, including `/excel/src/ricemath_orbit_wasm.wasm`.

4. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Allow the runtime page to load, then
   enter `=ORBIT.STUMPFF_C2(0)`; the cell should show `0.5`.

5. `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an
   optional check that you can run with that tool installed separately.

### Install the XLL

Read the [XLL page](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel-xll.md) for the full steps. In short:

1. Build `ricemath_orbit.xll` on a host that has Rust with the `x86_64-pc-windows-gnu` target, `x86_64-w64-mingw32-gcc` and Wine.
2. Copy `target/xll/ricemath_orbit.xll` to a trusted folder on the Windows host. Keep it there.
3. Unblock the file: right-click it, choose **Properties**, tick **Unblock**, then choose **Apply**.
4. In Excel choose **File > Options > Add-ins > Excel Add-ins > Browse**, select the XLL and enable it.
5. Enter `=ORBIT.STUMPFF_C2(0)`. The result is `0.5`.

### Supported versions and import line

- Platforms: Excel with the Office add-in (Windows, Mac, web) or 64-bit Excel on Windows (XLL).
- There is no import line. After the add-in loads, type `=ORBIT.<NAME>(...)` in any cell.

## Quick start

Each block below shows the formula and the output of a test that replays the formula.
The output shows 12 significant digits. Excel shows the number with the format of the cell.

A formula that gives a result: the true anomaly (the angle of the satellite on its path) for a mean anomaly of 1 radian and an eccentricity of 0.5.

```excel
=ORBIT.TRUE_FROM_MEAN(1,0.5)
```

```text
2.03080621485
```

A formula that gives an error: an eccentricity below 0 is not valid.

```excel
=ORBIT.TRUE_FROM_MEAN(0,-1)
```

```text
#NUM!: invalid_input (e): must be finite and at least 0
```

## Functions

Type `=ORBIT.<NAME>(...)` in a cell. All 57 functions use double precision (Rust `f64`).
Use the same length unit `L` and time unit `t` in all inputs: `mu` is in L³/t², a speed is in L/t, a rate is in radians per `t`.
Angles are in radians. The library does not convert units.
Scalar inputs must be finite numbers.
The vector helpers `ADD`, `SUB`, `SCALE`, `DOT`, `CROSS` and `NORM` do no range check.

How cells and ranges work:

- A range is read row by row. A vector is a range of 3 numbers. Elements and states are ranges of 6 numbers.
- A result of 3 numbers spills down 3 cells. A record spills across one row, in the order listed. Keep the cells below and to the right free.
- Classical records use `p, e, i, raan, argp, nu`. Equinoctial records use `p, f, g, h, k, l`. States use `rx, ry, rz, vx, vy, vz`. Delaunay records use `big_l, big_g, big_h, l, g, h`.
- An open path (parabola or hyperbola) needs a true anomaly inside its asymptotes. Element-to-state calls need a positive radius. State-to-element calls reject a radial path. Equinoctial coordinates fail at an inclination of pi.
- A circular classical state has `argp = 0`. An equatorial state has `raan = 0`.

Index of the functions. Click a name to go to its section.

| Excel name | Arguments, in order (units and ranges) | Result | Rust function |
|---|---|---|---|
| [`ORBIT.TRUE_FROM_ECCENTRIC`](#true_from_eccentric) | `eccentric_anomaly`: Eccentric anomaly in radians; any finite angle; `e`: Dimensionless eccentricity, finite in [0, 1). | True anomaly in radians, preserving the input's turns. | `true_from_eccentric` |
| [`ORBIT.ECCENTRIC_FROM_TRUE`](#eccentric_from_true) | `true_anomaly`: True anomaly in radians; any finite angle; `e`: Dimensionless eccentricity, finite in [0, 1). | Eccentric anomaly in radians, preserving the input's turns. | `eccentric_from_true` |
| [`ORBIT.MEAN_FROM_ECCENTRIC`](#mean_from_eccentric) | `eccentric_anomaly`: Eccentric anomaly in radians; any finite angle; `e`: Dimensionless eccentricity, finite in [0, 1). | Mean anomaly in radians, without turn reduction. | `mean_from_eccentric` |
| [`ORBIT.TRUE_FROM_HYPERBOLIC`](#true_from_hyperbolic) | `hyperbolic_anomaly`: Dimensionless hyperbolic anomaly; any finite value; `e`: Dimensionless eccentricity, finite and greater than 1. | True anomaly in radians between the asymptotes, subject to endpoint rounding. | `true_from_hyperbolic` |
| [`ORBIT.HYPERBOLIC_FROM_TRUE`](#hyperbolic_from_true) | `true_anomaly`: Finite radians strictly between -acos(-1/e) and acos(-1/e); `e`: Finite dimensionless eccentricity greater than 1. | Dimensionless hyperbolic anomaly. | `hyperbolic_from_true` |
| [`ORBIT.MEAN_FROM_HYPERBOLIC`](#mean_from_hyperbolic) | `hyperbolic_anomaly`: Any finite dimensionless hyperbolic anomaly; `e`: Finite dimensionless eccentricity greater than 1. | Dimensionless mean anomaly. | `mean_from_hyperbolic` |
| [`ORBIT.J2_RATES`](#j2_rates) | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | One row: raan_dot, argp_dot, mean_anomaly_dot, all radians/t. | `j2_rates` |
| [`ORBIT.SUN_SYNCHRONOUS_INCLINATION`](#sun_synchronous_inclination) | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `raan_dot`: Finite nodal rate in radians/t; either sign; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Inclination in [0, pi] radians. | `sun_synchronous_inclination` |
| [`ORBIT.NODAL_PERIOD`](#nodal_period) | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Period in t. | `nodal_period` |
| [`ORBIT.APSIDAL_PERIOD`](#apsidal_period) | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Period in t. | `apsidal_period` |
| [`ORBIT.SUN_SYNCHRONOUS_SEMI_MAJOR_AXIS`](#sun_synchronous_semi_major_axis) | `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `raan_dot`: Finite nodal rate in radians/t; either sign; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Semi-major axis in L. | `sun_synchronous_semi_major_axis` |
| [`ORBIT.ECCENTRIC_FROM_MEAN`](#eccentric_from_mean) | `mean_anomaly`: Any finite mean anomaly in radians; `e`: Finite dimensionless eccentricity in [0, 1). | Eccentric anomaly in radians, preserving turns. | `eccentric_from_mean` |
| [`ORBIT.HYPERBOLIC_FROM_MEAN`](#hyperbolic_from_mean) | `mean_anomaly`: Any finite dimensionless hyperbolic mean anomaly; `e`: Finite dimensionless eccentricity greater than 1. | Dimensionless hyperbolic anomaly. | `hyperbolic_from_mean` |
| [`ORBIT.TRUE_FROM_PARABOLIC_MEAN`](#true_from_parabolic_mean) | `mean_anomaly`: Any finite dimensionless Barker mean anomaly. | True anomaly in radians. | `true_from_parabolic_mean` |
| [`ORBIT.PARABOLIC_MEAN_FROM_TRUE`](#parabolic_mean_from_true) | `true_anomaly`: Finite radians with absolute value below mathematical pi. | Dimensionless Barker mean anomaly. | `parabolic_mean_from_true` |
| [`ORBIT.TRUE_FROM_MEAN`](#true_from_mean) | `mean_anomaly`: Finite; radians for an ellipse, dimensionless for hyperbola or Barker parabola; `e`: Finite nonnegative dimensionless eccentricity. | True anomaly in radians; ellipse preserves turns. | `true_from_mean` |
| [`ORBIT.TIME_OF_FLIGHT`](#time_of_flight) | `p`: Finite positive semi-latus rectum in L; `e`: Finite nonnegative dimensionless eccentricity; `nu1`: Finite radians; strictly between asymptotes for an open conic; `nu2`: Finite radians; strictly between asymptotes for an open conic; `mu`: Finite and positive, in L^3/t^2. | Flight time in t; ellipse in [0, period). | `time_of_flight` |
| [`ORBIT.TRUE_AT_TIME`](#true_at_time) | `p`: Finite positive semi-latus rectum in L; `e`: Finite nonnegative dimensionless eccentricity; `nu0`: Finite radians; strictly between asymptotes for an open conic; `dt`: Any finite time step in t, including negative; `mu`: Finite and positive, in L^3/t^2. | True anomaly in (-pi, pi] radians. | `true_at_time` |
| [`ORBIT.HOHMANN`](#hohmann) | `r1`: Finite and positive, in L; `r2`: Finite and positive, in L; `mu`: Finite and positive, in L^3/t^2. | One row: dv1, dv2 in L/t (signed), tof in t. | `hohmann` |
| [`ORBIT.BIELLIPTIC`](#bielliptic) | `r1`: Finite and positive, in L; `rb`: Finite positive radius in L, at least max(r1, r2); `r2`: Finite and positive, in L; `mu`: Finite and positive, in L^3/t^2. | One row: dv1, dv2, dv3 in L/t (signed), tof in t. | `bielliptic` |
| [`ORBIT.PLANE_CHANGE`](#plane_change) | `v`: Finite nonnegative speed in L/t; `angle`: Finite angle in [0, f64 pi] radians. | Burn magnitude in L/t. | `plane_change` |
| [`ORBIT.COMBINED_PLANE_CHANGE`](#combined_plane_change) | `v1`: Finite nonnegative speed in L/t; `v2`: Finite nonnegative speed in L/t; `angle`: Finite angle in [0, f64 pi] radians. | Burn magnitude in L/t. | `combined_plane_change` |
| [`ORBIT.DEPARTURE_DELTA_V`](#departure_delta_v) | `r`: Finite and positive, in L; `v_inf`: Finite nonnegative speed in L/t; `mu`: Finite and positive, in L^3/t^2. | Burn magnitude in L/t. | `departure_delta_v` |
| [`ORBIT.PHASING`](#phasing) | `r`: Finite and positive, in L; `phase`: Finite target lead in radians, absolute value below 2 pi; `revs`: Dimensionless whole revolution count in [1, 4294967295]; `mu`: Finite and positive, in L^3/t^2. | One row: dv1, dv2 burn magnitudes in L/t, tof in t. | `phasing` |
| [`ORBIT.RENDEZVOUS_PHASE_ANGLE`](#rendezvous_phase_angle) | `r1`: Finite and positive, in L; `r2`: Finite and positive, in L; `mu`: Finite and positive, in L^3/t^2. | Target lead in radians, without wrapping. | `rendezvous_phase_angle` |
| [`ORBIT.STUMPFF_C2`](#stumpff_c2) | `psi`: Any finite dimensionless value, including zero. | Dimensionless coefficient. | `stumpff_c2` |
| [`ORBIT.STUMPFF_C3`](#stumpff_c3) | `psi`: Any finite dimensionless value, including zero. | Dimensionless coefficient. | `stumpff_c3` |
| [`ORBIT.ADD`](#add) | `a`: Range of three numbers, row by row; same units and frame as b; no range check; `b`: Range of three numbers, row by row; same units and frame as a; no range check. | Column of x, y, z, in the input units. | `add` |
| [`ORBIT.SUB`](#sub) | `a`: Range of three numbers, row by row; same units and frame as b; no range check; `b`: Range of three numbers, row by row; same units and frame as a; no range check. | Column of x, y, z, in the input units. | `sub` |
| [`ORBIT.SCALE`](#scale) | `s`: Scalar in any units; no range check; `a`: Range of three numbers, row by row; any units; no range check. | Column of x, y, z, in the product of the scalar and vector units. | `scale` |
| [`ORBIT.DOT`](#dot) | `a`: Three numbers, row by row; shared frame; no numerical range check; `b`: Three numbers, row by row; shared frame; no numerical range check. | Product of the input units. | `dot` |
| [`ORBIT.CROSS`](#cross) | `a`: Three numbers, row by row; shared frame; no numerical range check; `b`: Three numbers, row by row; shared frame; no numerical range check. | Column x, y, z in the product of input units. | `cross` |
| [`ORBIT.NORM`](#norm) | `a`: Three numbers, row by row; shared frame; no numerical range check. | Length in the input units. | `norm` |
| [`ORBIT.CLASSICAL_TO_STATE`](#classical_to_state) | `elements`: Six numbers, row by row: p positive in L, e nonnegative dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: rx, ry, rz in L, vx, vy, vz in L/t. | `classical_to_state` |
| [`ORBIT.STATE_TO_CLASSICAL`](#state_to_classical) | `state`: Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians. | `state_to_classical` |
| [`ORBIT.CLASSICAL_TO_DELAUNAY`](#classical_to_delaunay) | `elements`: Six numbers, row by row: p positive in L, e in [0, 1) dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: big_l, big_g, big_h in L^2/t, l, g, h in radians. | `classical_to_delaunay` |
| [`ORBIT.DELAUNAY_TO_CLASSICAL`](#delaunay_to_classical) | `d`: Six finite numbers, row by row: big_l > 0, 0 < big_g <= big_l, abs(big_h) <= big_g in L^2/t; l, g, h in radians; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: p in L, e dimensionless, i, raan, argp, nu in radians. | `delaunay_to_classical` |
| [`ORBIT.FLIGHT_PATH_ANGLE`](#flight_path_angle) | `e`: Finite nonnegative dimensionless eccentricity; `nu`: Finite true anomaly in radians; inside asymptotes. | Flight-path angle in radians. | `flight_path_angle` |
| [`ORBIT.RADIUS_AT_TRUE`](#radius_at_true) | `p`: Finite positive length in L; `e`: Finite nonnegative dimensionless eccentricity; `nu`: Finite true anomaly in radians; inside asymptotes. | Radius in L. | `radius_at_true` |
| [`ORBIT.SPEED_AT_TRUE`](#speed_at_true) | `p`: Finite positive length in L; `e`: Finite nonnegative dimensionless eccentricity; `nu`: Finite true anomaly in radians; inside asymptotes; `mu`: Finite positive gravitational parameter in L^3/t^2. | Speed in L/t. | `speed_at_true` |
| [`ORBIT.TRUE_AT_RADIUS`](#true_at_radius) | `p`: Finite positive length in L; `e`: Finite nonnegative dimensionless eccentricity; `r`: Finite positive length in L. | True anomaly in [0, pi] radians; circle or unreachable radius gives an error. | `true_at_radius` |
| [`ORBIT.EQUINOCTIAL_TO_STATE`](#equinoctial_to_state) | `elements`: Six finite numbers, row by row: p positive in L, f, g, h, k dimensionless, l in radians; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: rx, ry, rz in L, vx, vy, vz in L/t. | `equinoctial_to_state` |
| [`ORBIT.STATE_TO_EQUINOCTIAL`](#state_to_equinoctial) | `state`: Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: p in L, f, g, h, k dimensionless, l in [0, 2 pi) radians. | `state_to_equinoctial` |
| [`ORBIT.CLASSICAL_TO_EQUINOCTIAL`](#classical_to_equinoctial) | `elements`: Six numbers, row by row: p positive in L, e nonnegative dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite. | One row: p in L, f, g, h, k dimensionless, l in radians without reduction. | `classical_to_equinoctial` |
| [`ORBIT.EQUINOCTIAL_TO_CLASSICAL`](#equinoctial_to_classical) | `elements`: Six finite numbers, row by row: p positive in L, f, g, h, k dimensionless, l in radians. | One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians. | `equinoctial_to_classical` |
| [`ORBIT.MEAN_LONGITUDE_FROM_TRUE`](#mean_longitude_from_true) | `f`: Finite dimensionless e cos(argp + raan); hypot(f, g) < 1; `g`: Finite dimensionless e sin(argp + raan); hypot(f, g) < 1; `true_longitude`: Finite true longitude in radians. | Mean longitude in [0, 2 pi) radians. | `mean_longitude_from_true` |
| [`ORBIT.ECCENTRIC_LONGITUDE_FROM_MEAN`](#eccentric_longitude_from_mean) | `f`: Finite dimensionless component; hypot(f, g) < 1; `g`: Finite dimensionless component; hypot(f, g) < 1; `mean_longitude`: Finite mean longitude in radians. | Eccentric longitude in [0, 2 pi) radians. | `eccentric_longitude_from_mean` |
| [`ORBIT.TRUE_LONGITUDE_FROM_MEAN`](#true_longitude_from_mean) | `f`: Finite dimensionless component; hypot(f, g) < 1; `g`: Finite dimensionless component; hypot(f, g) < 1; `mean_longitude`: Finite mean longitude in radians. | True longitude in [0, 2 pi) radians. | `true_longitude_from_mean` |
| [`ORBIT.LAMBERT`](#lambert) | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `lambert` |
| [`ORBIT.LAMBERT_MULTI`](#lambert_multi) | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde; `revs`: Dimensionless whole revolution count in [0, 4294967295]; `right_branch`: Dimensionless selector: 0 smaller root, 1 larger root; either for zero revolutions. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `lambert_multi` |
| [`ORBIT.LAMBERT_IZZO`](#lambert_izzo) | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `lambert_izzo` |
| [`ORBIT.LAMBERT_IZZO_MULTI`](#lambert_izzo_multi) | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde; `revs`: Dimensionless whole revolution count in [0, 65535]; `right_branch`: Dimensionless selector: 0 smaller root, 1 larger root; the opposite flag of lambert_multi. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `lambert_izzo_multi` |
| [`ORBIT.LAMBERT_MIN_ENERGY`](#lambert_min_energy) | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | One row: semi_major_axis in L, tof in t. | `lambert_min_energy` |
| [`ORBIT.LAMBERT_PARABOLIC_TIME`](#lambert_parabolic_time) | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | Flight time in t. | `lambert_parabolic_time` |
| [`ORBIT.UNIVERSAL_ANOMALY`](#universal_anomaly) | `r0`: Finite positive length in L; `rv0`: Finite position dot velocity in L^2/t; `alpha`: Finite reciprocal semi-major axis in 1/L; `dt`: Finite signed time step in t; `mu`: Finite positive gravitational parameter in L^3/t^2. | Universal anomaly in sqrt(L). | `universal_anomaly` |
| [`ORBIT.PROPAGATE`](#propagate) | `state`: Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t; `dt`: Finite signed time step in t; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: rx, ry, rz in L, vx, vy, vz in L/t. | `propagate` |
| [`ORBIT.PROPAGATE_J2_SECULAR`](#propagate_j2_secular) | `elements`: Six numbers, row by row: p positive in L, e in [0, 1) dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite; `dt`: Finite signed time step in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `j2`: Finite dimensionless J2 of either sign; `r_eq`: Finite positive length in L. | One row: p in L, e dimensionless, i, raan, argp, nu in radians; node/periapsis in [0, 2 pi), nu in (-pi, pi]. | `propagate_j2_secular` |
| [`ORBIT.CW_STATE_TRANSITION`](#cw_state_transition) | `n`, `t` | `cw_state_transition` |
| [`ORBIT.CW_PROPAGATE`](#cw_propagate) | `r0`, `v0`, `n`, `t` | `cw_propagate` |
| [`ORBIT.CW_TWO_IMPULSE`](#cw_two_impulse) | `r0`, `v0`, `n`, `tof` | `cw_two_impulse` |
| [`ORBIT.HILL_DRIFT_PER_ORBIT`](#hill_drift_per_orbit) | `da` | `hill_drift_per_orbit` |
| [`ORBIT.HILL_DRIFT_RATE`](#hill_drift_rate) | `n`, `da` | `hill_drift_rate` |
| [`ORBIT.EDELBAUM_DELTA_V`](#edelbaum_delta_v) | `v0`, `vf`, `di` | `edelbaum_delta_v` |
| [`ORBIT.EDELBAUM_START_YAW`](#edelbaum_start_yaw) | `v0`, `vf`, `di` | `edelbaum_start_yaw` |
| [`ORBIT.CONSTANT_ACCELERATION_TIME`](#constant_acceleration_time) | `dv`, `a` | `constant_acceleration_time` |
| [`ORBIT.OBERTH_EXCESS_SPEED`](#oberth_excess_speed) | `v_inf`, `dv`, `rp`, `mu` | `oberth_excess_speed` |
| [`ORBIT.GROUND_TRACK_SHIFT`](#ground_track_shift) | `period`, `omega` | `ground_track_shift` |
| [`ORBIT.REPEAT_GROUND_TRACK_SEMI_MAJOR_AXIS`](#repeat_ground_track_semi_major_axis) | `revs`, `days`, `omega`, `mu` | `repeat_ground_track_semi_major_axis` |
| [`ORBIT.CR3BP_MASS_RATIO`](#cr3bp_mass_ratio) | `m1`: mass of the larger body; `m2`: mass of the smaller body. | The ratio m2/(m1+m2), dimensionless, in (0, 1/2]. | `cr3bp_mass_ratio` |
| [`ORBIT.CR3BP_ACCELERATION`](#cr3bp_acceleration) | `state`: position (rx, ry, rz) then rotating-frame velocity (vx, vy, vz); `m`: mass ratio. | ax, ay, az in three-body units. | `cr3bp_acceleration` |
| [`ORBIT.JACOBI_CONSTANT`](#jacobi_constant) | `state`: position (rx, ry, rz) then rotating-frame velocity (vx, vy, vz); `m`: mass ratio. | The Jacobi constant, dimensionless. | `jacobi_constant` |
| [`ORBIT.LAGRANGE_POINTS`](#lagrange_points) | `m`: mass ratio. | Rows L1 to L5, each x, y, z in three-body units. | `lagrange_points` |
| [`ORBIT.CR3BP_ANGULAR_RATE`](#cr3bp_angular_rate) | `mu_total`: summed gravity strength of both bodies; `a`: distance between the bodies. | Angular rate in radians/t. | `cr3bp_angular_rate` |
| [`ORBIT.CR3BP_TO_SI`](#cr3bp_to_si) | `state`: position then velocity; `a`: distance between the bodies; `n`: angular rate. | rx, ry, rz in L, vx, vy, vz in L/t. | `cr3bp_to_si` |
| [`ORBIT.CR3BP_FROM_SI`](#cr3bp_from_si) | `state`: position then velocity; `a`: distance between the bodies; `n`: angular rate. | Position and velocity in three-body units. | `cr3bp_from_si` |
| [`ORBIT.CR3BP_TIME_TO_SI`](#cr3bp_time_to_si) | `t`: time; `n`: angular rate. | Time in t. | `cr3bp_time_to_si` |
| [`ORBIT.CR3BP_TIME_FROM_SI`](#cr3bp_time_from_si) | `t`: time; `n`: angular rate. | Time in three-body units. | `cr3bp_time_from_si` |
| [`ORBIT.STATE_TRANSITION_MATRIX`](#state_transition_matrix) | `state`: start position then velocity; `dt`: time step; `mu`: gravity strength. | Order rx, ry, rz, vx, vy, vz. | `state_transition_matrix` |
| [`ORBIT.PROPAGATE_COVARIANCE`](#propagate_covariance) | `state`: start position then velocity; `cov`: covariance at the start; `dt`: time step; `mu`: gravity strength. | The covariance after the step. | `propagate_covariance` |
| [`ORBIT.PROPAGATE_COVARIANCE_WITH_NOISE`](#propagate_covariance_with_noise) | `state`: start position then velocity; `cov`: covariance at the start; `noise`: process noise added after the step; `dt`: time step; `mu`: gravity strength. | The covariance after the step plus the noise. | `propagate_covariance_with_noise` |
Not in this language: abs, acos, asin, asinh, atan, atan2, atanh, cbrt, copysign, cos, cosh, exp, exp_m1, hypot, is_finite, is_nan, ln, ln_1p, max, min, round, sin, sinh, sqrt, tan, tanh, to_f64


### `TRUE_FROM_ECCENTRIC`

- **In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

- **Call:** `=ORBIT.TRUE_FROM_ECCENTRIC(eccentric_anomaly, e)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | number | see meaning | eccentric anomaly in rad | any finite value |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |

- **Result:** number (one cell). True anomaly in radians, preserving the input's turns.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.TRUE_FROM_ECCENTRIC(0.25,0.5)
```

```text
0.428598352253
```

- **Method:** Uses a half-angle correction that stays accurate near a parabola.

### `ECCENTRIC_FROM_TRUE`

- **In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

- **Call:** `=ORBIT.ECCENTRIC_FROM_TRUE(true_anomaly, e)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | number | see meaning | true anomaly in rad | any finite value |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |

- **Result:** number (one cell). Eccentric anomaly in radians, preserving the input's turns.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.ECCENTRIC_FROM_TRUE(0.5,0.3)
```

```text
0.370444231442
```

- **Method:** Uses the inverse half-angle correction.

### `MEAN_FROM_ECCENTRIC`

- **In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

- **Call:** `=ORBIT.MEAN_FROM_ECCENTRIC(eccentric_anomaly, e)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | number | see meaning | eccentric anomaly in rad | any finite value |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |

- **Result:** number (one cell). Mean anomaly in radians, without turn reduction.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.MEAN_FROM_ECCENTRIC(0.25,0.5)
```

```text
0.126298020373
```

- **Method:** Evaluates Kepler's equation with a series near zero.

### `TRUE_FROM_HYPERBOLIC`

- **In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

- **Call:** `=ORBIT.TRUE_FROM_HYPERBOLIC(hyperbolic_anomaly, e)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | number | none | dimensionless hyperbolic anomaly | any finite value |
| `e` | number | none | dimensionless eccentricity | finite and greater than one |

- **Result:** number (one cell). True anomaly in radians between the asymptotes, subject to endpoint rounding.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.TRUE_FROM_HYPERBOLIC(1,1.5)
```

```text
1.60357258004
```

- **Method:** Uses hyperbolic half-angle functions.

### `HYPERBOLIC_FROM_TRUE`

- **In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

- **Call:** `=ORBIT.HYPERBOLIC_FROM_TRUE(true_anomaly, e)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | number | see meaning | true anomaly | it must lie strictly between the hyperbola's asymptotes in rad; any finite value |
| `e` | number | none | dimensionless eccentricity | finite and greater than one |

- **Result:** number (one cell). Dimensionless hyperbolic anomaly.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.HYPERBOLIC_FROM_TRUE(1,1.5)
```

```text
0.498713495861
```

- **Method:** Uses the inverse hyperbolic half-angle relation.

### `MEAN_FROM_HYPERBOLIC`

- **In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

- **Call:** `=ORBIT.MEAN_FROM_HYPERBOLIC(hyperbolic_anomaly, e)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | number | none | dimensionless hyperbolic anomaly | any finite value |
| `e` | number | none | dimensionless eccentricity | finite and greater than one |

- **Result:** number (one cell). Dimensionless mean anomaly.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.MEAN_FROM_HYPERBOLIC(1,1.5)
```

```text
0.762801790466
```

- **Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

### `J2_RATES`

- **In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

- **Call:** `=ORBIT.J2_RATES(a, e, i, mu, j2, r_eq)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | L | semi-major axis | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | see meaning | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body | finite and greater than zero |

- **Result:** row of 3 numbers (spills across 3 cells). One row: raan_dot, argp_dot, mean_anomaly_dot, all radians/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.J2_RATES(7000,0.01,0.9,398600.4418,0.00108263,6378.137)
```

```text
-9.03627802618e-7  6.77415439721e-7  0.00107812331848
```

- **Method:** Evaluates the first-order secular J2 relations.

### `SUN_SYNCHRONOUS_INCLINATION`

- **In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

- **Call:** `=ORBIT.SUN_SYNCHRONOUS_INCLINATION(a, e, raan_dot, mu, j2, r_eq)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | L | semi-major axis | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `raan_dot` | number | rad/t | desired node longitude rate | any finite value |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body | finite and greater than zero |

- **Result:** number (one cell). Inclination in [0, pi] radians.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.SUN_SYNCHRONOUS_INCLINATION(7000,0.01,0.000000199,398600.4418,0.00108263,6378.137)
```

```text
1.70812059880
```

- **Method:** Inverts the first-order J2 node rate with inverse cosine.

### `NODAL_PERIOD`

- **In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

- **Call:** `=ORBIT.NODAL_PERIOD(a, e, i, mu, j2, r_eq)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | L | semi-major axis | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | see meaning | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body | finite and greater than zero |

- **Result:** number (one cell). Period in t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.NODAL_PERIOD(7000,0.01,0.9,398600.4418,0.00108263,6378.137)
```

```text
5824.23158387
```

- **Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

### `APSIDAL_PERIOD`

- **In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

- **Call:** `=ORBIT.APSIDAL_PERIOD(a, e, i, mu, j2, r_eq)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | L | semi-major axis | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | see meaning | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body | finite and greater than zero |

- **Result:** number (one cell). Period in t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.APSIDAL_PERIOD(7000,0.01,0.9,398600.4418,0.00108263,6378.137)
```

```text
9275231.91642
```

- **Method:** Divides a full turn by the magnitude of the periapsis argument rate.

### `SUN_SYNCHRONOUS_SEMI_MAJOR_AXIS`

- **In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

- **Call:** `=ORBIT.SUN_SYNCHRONOUS_SEMI_MAJOR_AXIS(e, i, raan_dot, mu, j2, r_eq)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |
| `i` | number | see meaning | inclination in rad | finite in `[0, pi]` with mathematical pi as the upper bound |
| `raan_dot` | number | rad/t | desired node longitude rate | any finite value |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | number | L | equatorial radius of the central body | finite and greater than zero |

- **Result:** number (one cell). Semi-major axis in L.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.SUN_SYNCHRONOUS_SEMI_MAJOR_AXIS(0.01,1.7,0.000000199,398600.4418,0.00108263,6378.137)
```

```text
6879.85520549
```

- **Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

### `ECCENTRIC_FROM_MEAN`

- **In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

- **Call:** `=ORBIT.ECCENTRIC_FROM_MEAN(mean_anomaly, e)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | number | see meaning | elliptic mean anomaly in rad | any finite value |
| `e` | number | none | dimensionless eccentricity | finite in `[0, 1)` |

- **Result:** number (one cell). Eccentric anomaly in radians, preserving turns.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.ECCENTRIC_FROM_MEAN(1,0.5)
```

```text
1.49870113352
```

- **Method:** Solves Kepler's equation with bounded Newton steps.

### `HYPERBOLIC_FROM_MEAN`

- **In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

- **Call:** `=ORBIT.HYPERBOLIC_FROM_MEAN(mean_anomaly, e)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | number | none | dimensionless hyperbolic mean anomaly | any finite value |
| `e` | number | none | dimensionless eccentricity | finite and greater than one |

- **Result:** number (one cell). Dimensionless hyperbolic anomaly.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.HYPERBOLIC_FROM_MEAN(1,1.5)
```

```text
1.16163544450
```

- **Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.

### `TRUE_FROM_PARABOLIC_MEAN`

- **In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

- **Call:** `=ORBIT.TRUE_FROM_PARABOLIC_MEAN(mean_anomaly)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | number | none | dimensionless parabolic mean anomaly from Barker's equation | any finite value |

- **Result:** number (one cell). True anomaly in radians.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.TRUE_FROM_PARABOLIC_MEAN(1)
```

```text
1.37091962105
```

- **Method:** Solves Barker's cubic relation with inverse hyperbolic functions.

### `PARABOLIC_MEAN_FROM_TRUE`

- **In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

- **Call:** `=ORBIT.PARABOLIC_MEAN_FROM_TRUE(true_anomaly)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | number | see meaning | true anomaly, with magnitude less than mathematical pi in rad | any finite value |

- **Result:** number (one cell). Dimensionless Barker mean anomaly.

- **Errors:**
  - `#NUM!`: The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.PARABOLIC_MEAN_FROM_TRUE(1)
```

```text
0.600649828874
```

- **Method:** Evaluates Barker's equation from the tangent of half the angle.

### `TRUE_FROM_MEAN`

- **In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

- **Call:** `=ORBIT.TRUE_FROM_MEAN(mean_anomaly, e)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | number | see meaning | finite mean anomaly | rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |

- **Result:** number (one cell). True anomaly in radians; ellipse preserves turns.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.TRUE_FROM_MEAN(1,0.5)
```

```text
2.03080621485
```

- **Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

### `TIME_OF_FLIGHT`

- **In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

- **Call:** `=ORBIT.TIME_OF_FLIGHT(p, e, nu1, nu2, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | L | semi-latus rectum | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu1` | number | see meaning | starting true anomaly in rad | any finite value |
| `nu2` | number | see meaning | ending true anomaly in rad | any finite value |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** number (one cell). Flight time in t; ellipse in [0, period).

- **Errors:**
  - `#NUM!`: An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.TIME_OF_FLIGHT(10000,0.2,0,2,398600.4418)
```

```text
2718.61408928
```

- **Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

### `TRUE_AT_TIME`

- **In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

- **Call:** `=ORBIT.TRUE_AT_TIME(p, e, nu0, dt, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | L | semi-latus rectum | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu0` | number | see meaning | starting true anomaly in rad | any finite value |
| `dt` | number | t | time step | finite, with either sign or zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** number (one cell). True anomaly in (-pi, pi] radians.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.TRUE_AT_TIME(10000,0.2,0,1000,398600.4418)
```

```text
0.871686348925
```

- **Method:** Advances mean anomaly with time and solves for true anomaly.

### `HOHMANN`

- **In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

- **Call:** `=ORBIT.HOHMANN(r1, r2, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | number | L | starting circular radius | finite and greater than zero |
| `r2` | number | L | ending circular radius | finite and greater than zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 3 numbers (spills across 3 cells). One row: dv1, dv2 in L/t (signed), tof in t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.HOHMANN(6678,42164,398600.4418)
```

```text
2.42576902831  1.46683871528  18990.0518385
```

- **Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

### `BIELLIPTIC`

- **In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

- **Call:** `=ORBIT.BIELLIPTIC(r1, rb, r2, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | number | L | starting circular radius | finite and greater than zero |
| `rb` | number | L | intermediate apoapsis radius | finite and greater than zero. It must be at least both `r1` and `r2` |
| `r2` | number | L | ending circular radius | finite and greater than zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 4 numbers (spills across 4 cells). One row: dv1, dv2, dv3 in L/t (signed), tof in t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.BIELLIPTIC(6678,100000,42164,398600.4418)
```

```text
2.85263995004  0.831227917984  -0.572185945889  155600.180037
```

- **Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

### `PLANE_CHANGE`

- **In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

- **Call:** `=ORBIT.PLANE_CHANGE(v, angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | number | L/t | speed before and after the turn | finite and at least zero |
| `angle` | number | see meaning | angle between the old and new velocity directions in rad | finite in `[0, pi]` |

- **Result:** number (one cell). Burn magnitude in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.PLANE_CHANGE(7.5,0.1)
```

```text
0.749687539060
```

- **Method:** Uses the sine of half the turn angle.

### `COMBINED_PLANE_CHANGE`

- **In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

- **Call:** `=ORBIT.COMBINED_PLANE_CHANGE(v1, v2, angle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v1` | number | L/t | speed before the burn | finite and at least zero |
| `v2` | number | L/t | speed after the burn | finite and at least zero |
| `angle` | number | see meaning | angle between the old and new velocity directions in rad | finite in `[0, pi]` |

- **Result:** number (one cell). Burn magnitude in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.COMBINED_PLANE_CHANGE(7.5,10,0.1)
```

```text
2.64563323390
```

- **Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

### `DEPARTURE_DELTA_V`

- **In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

- **Call:** `=ORBIT.DEPARTURE_DELTA_V(r, v_inf, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | L | starting circular radius | finite and greater than zero |
| `v_inf` | number | L/t | speed remaining far from the central body | finite and at least zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** number (one cell). Burn magnitude in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.DEPARTURE_DELTA_V(6678,3,398600.4418)
```

```text
3.60452641587
```

- **Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

### `PHASING`

- **In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

- **Call:** `=ORBIT.PHASING(r, phase, revs, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | L | circular radius | finite and greater than zero |
| `phase` | number | see meaning | target angular lead in rad | finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period |
| `revs` | number | none | temporary-orbit revolution count | integer in `[1, 4294967295]`, dimensionless |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 3 numbers (spills across 3 cells). One row: dv1, dv2 burn magnitudes in L/t, tof in t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a selector or count (`direction`, `revs`, `right_branch`) is not a whole number in its range. Use 0 or 1 for a selector.

- **Example:**

```excel
=ORBIT.PHASING(7000,0.5,2,398600.4418)
```

```text
0.104242939096  0.104242939096  11193.2146585
```

- **Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

### `RENDEZVOUS_PHASE_ANGLE`

- **In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

- **Call:** `=ORBIT.RENDEZVOUS_PHASE_ANGLE(r1, r2, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | number | L | starting circular radius | finite and greater than zero |
| `r2` | number | L | target circular radius | finite and greater than zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** number (one cell). Target lead in radians, without wrapping.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.RENDEZVOUS_PHASE_ANGLE(7000,42164,398600.4418)
```

```text
1.74309099037
```

- **Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.

### `STUMPFF_C2`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:** `=ORBIT.STUMPFF_C2(psi)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | number | none | dimensionless universal-variable argument `alpha * chi^2` | any finite value |

- **Result:** number (one cell). Dimensionless coefficient.

- **Errors:**
  - `#NUM!`: The input is not finite or the result overflows the selected float type. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.STUMPFF_C2(1)
```

```text
0.459697694132
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `STUMPFF_C3`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:** `=ORBIT.STUMPFF_C3(psi)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | number | none | dimensionless universal-variable argument `alpha * chi^2` | any finite value |

- **Result:** number (one cell). Dimensionless coefficient.

- **Errors:**
  - `#NUM!`: The input is not finite or the result overflows the selected float type. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.STUMPFF_C3(1)
```

```text
0.158529015192
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `ADD`

- **In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

- **Call:** `=ORBIT.ADD(a, b)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of 3 numbers (one column or one row) | see meaning | Range of three numbers, row by row | same units and frame as b; no range check |
| `b` | range of 3 numbers (one column or one row) | see meaning | Range of three numbers, row by row | same units and frame as a; no range check |

- **Result:** column of 3 numbers (spills down 3 cells). Column of x, y, z, in the input units.

- **Errors:**
  - `#NUM!`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.ADD(A1:A3,B1:B3)
A1:A3 = 1, 2, 3
B1:B3 = 4, 5, 6
```

```text
5.00000000000; 7.00000000000; 9.00000000000
```

- **Method:** Adds matching parts.

### `SUB`

- **In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

- **Call:** `=ORBIT.SUB(a, b)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of 3 numbers (one column or one row) | see meaning | Range of three numbers, row by row | same units and frame as b; no range check |
| `b` | range of 3 numbers (one column or one row) | see meaning | Range of three numbers, row by row | same units and frame as a; no range check |

- **Result:** column of 3 numbers (spills down 3 cells). Column of x, y, z, in the input units.

- **Errors:**
  - `#NUM!`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.SUB(B1:B3,A1:A3)
B1:B3 = 4, 5, 6
A1:A3 = 1, 2, 3
```

```text
3.00000000000; 3.00000000000; 3.00000000000
```

- **Method:** Subtracts matching parts.

### `SCALE`

- **In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

- **Call:** `=ORBIT.SCALE(s, a)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number | see meaning | multiplier | any float value, with the unit needed for the calculation |
| `a` | range of 3 numbers (one column or one row) | see meaning | three-part vector | any float parts in a common unit |

- **Result:** column of 3 numbers (spills down 3 cells). Column of x, y, z, in the product of the scalar and vector units.

- **Errors:**
  - `#NUM!`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.SCALE(2,A1:A3)
A1:A3 = 1, 2, 3
```

```text
2.00000000000; 4.00000000000; 6.00000000000
```

- **Method:** Multiplies each vector part by the scalar.

### `DOT`

- **In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

- **Call:** `=ORBIT.DOT(a, b)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of 3 numbers (one column or one row) | see meaning | Three numbers, row by row | shared frame; no numerical range check |
| `b` | range of 3 numbers (one column or one row) | see meaning | Three numbers, row by row | shared frame; no numerical range check |

- **Result:** number (one cell). Product of the input units.

- **Errors:**
  - `#NUM!`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.DOT(A1:A3,B1:B3)
A1:A3 = 1, 2, 3
B1:B3 = 4, 5, 6
```

```text
32.0000000000
```

- **Method:** Sums the three matching-part products in a fixed order.

### `CROSS`

- **In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

- **Call:** `=ORBIT.CROSS(a, b)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of 3 numbers (one column or one row) | see meaning | Three numbers, row by row | shared frame; no numerical range check |
| `b` | range of 3 numbers (one column or one row) | see meaning | Three numbers, row by row | shared frame; no numerical range check |

- **Result:** column of 3 numbers (spills down 3 cells). Column x, y, z in the product of input units.

- **Errors:**
  - `#NUM!`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CROSS(A1:A3,B1:B3)
A1:A3 = 1, 2, 3
B1:B3 = 4, 5, 6
```

```text
-3.00000000000; 6.00000000000; -3.00000000000
```

- **Method:** Uses the three cross-product differences in a fixed order.

### `NORM`

- **In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

- **Call:** `=ORBIT.NORM(a)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | range of 3 numbers (one column or one row) | see meaning | three-part vector with a common unit | no range checks |

- **Result:** number (one cell). Length in the input units.

- **Errors:**
  - `#NUM!`: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.NORM(A1:A3)
A1:A3 = 3, 4, 12
```

```text
13.0000000000
```

- **Method:** Scales by the largest part before calculating the square root.

### `CLASSICAL_TO_STATE`

- **In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

- **Call:** `=ORBIT.CLASSICAL_TO_STATE(elements, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | range of 6 numbers (one column or one row) | see meaning | classical input, with the fields and limits above. | finite |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). One row: rx, ry, rz in L, vx, vy, vz in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CLASSICAL_TO_STATE(A1:A6,398600.4418)
A1:A6 = 7000, 0.01, 0.9, 0.5, 0.3, 0.2
```

```text
4348.30742108  4729.52954109  2603.31426582  -5.18949144059  1.90673283860  5.24388406424
```

- **Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

### `STATE_TO_CLASSICAL`

- **In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

- **Call:** `=ORBIT.STATE_TO_CLASSICAL(state, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | see meaning | state input, with the fields and limits above. | finite |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.STATE_TO_CLASSICAL(A1:A6,398600.4418)
A1:A6 = 7000, 0, 0, 0, 7.5, 1
```

```text
7037.74934953  0.00539276421846  0.132551532297  0.00000000000  0.00000000000  0.00000000000
```

- **Method:** Uses angular momentum and the eccentricity vector.

### `CLASSICAL_TO_DELAUNAY`

- **In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

- **Call:** `=ORBIT.CLASSICAL_TO_DELAUNAY(elements, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | range of 6 numbers (one column or one row) | see meaning | elliptic classical input, with the fields and limits above. | finite |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). One row: big_l, big_g, big_h in L^2/t, l, g, h in radians.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CLASSICAL_TO_DELAUNAY(A1:A6,398600.4418)
A1:A6 = 7000, 0.01, 0.9, 0.5, 0.3, 0.2
```

```text
52825.0143475  52822.3730308  32834.9136236  0.196055633140  0.300000000000  0.500000000000
```

- **Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

### `DELAUNAY_TO_CLASSICAL`

- **In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

- **Call:** `=ORBIT.DELAUNAY_TO_CLASSICAL(d, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | range of 6 numbers (one column or one row) | see meaning | Six finite numbers, row by row: big_l > 0, 0 < big_g <= big_l, abs(big_h) <= big_g in L^2/t | l, g, h in radians |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). One row: p in L, e dimensionless, i, raan, argp, nu in radians.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.DELAUNAY_TO_CLASSICAL(A1:A6,398600.4418)
A1:A6 = 53000, 52000, 30000, 0.1, 0.2, 0.3
```

```text
6783.73558190  0.193338693697  0.955839722940  0.300000000000  0.200000000000  0.150595902568
```

- **Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.

### `FLIGHT_PATH_ANGLE`

- **In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

- **Call:** `=ORBIT.FLIGHT_PATH_ANGLE(e, nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu` | number | see meaning | true anomaly in rad | any finite value |

- **Result:** number (one cell). Flight-path angle in radians.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.FLIGHT_PATH_ANGLE(0.2,1)
```

```text
0.150729810829
```

- **Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

### `RADIUS_AT_TRUE`

- **In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

- **Call:** `=ORBIT.RADIUS_AT_TRUE(p, e, nu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | L | semi-latus rectum | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu` | number | see meaning | true anomaly in rad | any finite value |

- **Result:** number (one cell). Radius in L.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.RADIUS_AT_TRUE(7000,0.01,1)
```

```text
6962.38208903
```

- **Method:** Evaluates the conic radius relation.

### `SPEED_AT_TRUE`

- **In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

- **Call:** `=ORBIT.SPEED_AT_TRUE(p, e, nu, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | L | semi-latus rectum | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `nu` | number | see meaning | true anomaly in rad | any finite value |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** number (one cell). Speed in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.SPEED_AT_TRUE(7000,0.01,1,398600.4418)
```

```text
7.58709050767
```

- **Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

### `TRUE_AT_RADIUS`

- **In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

- **Call:** `=ORBIT.TRUE_AT_RADIUS(p, e, r)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | L | semi-latus rectum | finite and greater than zero |
| `e` | number | none | dimensionless eccentricity | finite and at least zero |
| `r` | number | L | required radius | finite and greater than zero |

- **Result:** number (one cell). True anomaly in [0, pi] radians; circle or unreachable radius gives an error.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.TRUE_AT_RADIUS(7000,0.2,7100)
```

```text
1.64127720043
```

- **Method:** Inverts the conic radius relation with inverse cosine.

### `EQUINOCTIAL_TO_STATE`

- **In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

- **Call:** `=ORBIT.EQUINOCTIAL_TO_STATE(elements, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | range of 6 numbers (one column or one row) | see meaning | equinoctial input, with the fields and limits above. | finite |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). One row: rx, ry, rz in L, vx, vy, vz in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.EQUINOCTIAL_TO_STATE(A1:A6,398600.4418)
A1:A6 = 7000, 0.01, 0.02, 0.1, 0.05, 0.5
```

```text
6035.05739117  3289.94259371  55.1724350629  -3.68393033442  6.52822252274  1.69522788657
```

- **Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

### `STATE_TO_EQUINOCTIAL`

- **In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

- **Call:** `=ORBIT.STATE_TO_EQUINOCTIAL(state, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | see meaning | state input, with the fields and limits above. | finite |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). One row: p in L, f, g, h, k dimensionless, l in [0, 2 pi) radians.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.STATE_TO_EQUINOCTIAL(A1:A6,398600.4418)
A1:A6 = 7000, 0, 0, 0, 7.5, 1
```

```text
7037.74934953  0.00539276421846  0.00000000000  0.0663729752108  0.00000000000  0.00000000000
```

- **Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

### `CLASSICAL_TO_EQUINOCTIAL`

- **In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

- **Call:** `=ORBIT.CLASSICAL_TO_EQUINOCTIAL(elements)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | range of 6 numbers (one column or one row) | see meaning | classical input, with the fields and limits above. | finite |

- **Result:** row of 6 numbers (spills across 6 cells). One row: p in L, f, g, h, k dimensionless, l in radians without reduction.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CLASSICAL_TO_EQUINOCTIAL(A1:A6)
A1:A6 = 7000, 0.01, 0.9, 0.5, 0.3, 0.2
```

```text
7000.00000000  0.00696706709347  0.00717356090900  0.423920702018  0.231588935009  1.00000000000
```

- **Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

### `EQUINOCTIAL_TO_CLASSICAL`

- **In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

- **Call:** `=ORBIT.EQUINOCTIAL_TO_CLASSICAL(elements)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | range of 6 numbers (one column or one row) | see meaning | equinoctial input, with the fields and limits above. | finite |

- **Result:** row of 6 numbers (spills across 6 cells). One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.EQUINOCTIAL_TO_CLASSICAL(A1:A6)
A1:A6 = 7000, 0.01, 0.02, 0.1, 0.05, 0.5
```

```text
7000.00000000  0.0223606797750  0.222682028682  0.463647609001  0.643501108793  -0.607148717794
```

- **Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

### `MEAN_LONGITUDE_FROM_TRUE`

- **In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

- **Call:** `=ORBIT.MEAN_LONGITUDE_FROM_TRUE(f, g, true_longitude)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | number | none | Finite dimensionless e cos(argp + raan) | hypot(f, g) < 1 |
| `g` | number | none | Finite dimensionless e sin(argp + raan) | hypot(f, g) < 1 |
| `true_longitude` | number | see meaning | true longitude in rad | any finite value |

- **Result:** number (one cell). Mean longitude in [0, 2 pi) radians.

- **Errors:**
  - `#NUM!`: A shape coordinate or longitude is not finite, or the shape is not elliptic. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.MEAN_LONGITUDE_FROM_TRUE(0.01,0.02,1)
```

```text
1.00470407965
```

- **Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.

### `ECCENTRIC_LONGITUDE_FROM_MEAN`

- **In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

- **Call:** `=ORBIT.ECCENTRIC_LONGITUDE_FROM_MEAN(f, g, mean_longitude)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | number | none | Finite dimensionless component | hypot(f, g) < 1 |
| `g` | number | none | Finite dimensionless component | hypot(f, g) < 1 |
| `mean_longitude` | number | see meaning | mean longitude in rad | any finite value |

- **Result:** number (one cell). Eccentric longitude in [0, 2 pi) radians.

- **Errors:**
  - `#NUM!`: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.ECCENTRIC_LONGITUDE_FROM_MEAN(0.01,0.02,1)
```

```text
0.997554296984
```

- **Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.

### `TRUE_LONGITUDE_FROM_MEAN`

- **In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

- **Call:** `=ORBIT.TRUE_LONGITUDE_FROM_MEAN(f, g, mean_longitude)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | number | none | Finite dimensionless component | hypot(f, g) < 1 |
| `g` | number | none | Finite dimensionless component | hypot(f, g) < 1 |
| `mean_longitude` | number | see meaning | mean longitude in rad | any finite value |

- **Result:** number (one cell). True longitude in [0, 2 pi) radians.

- **Errors:**
  - `#NUM!`: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.TRUE_LONGITUDE_FROM_MEAN(0.01,0.02,1)
```

```text
0.995080797335
```

- **Method:** Solves for eccentric longitude and applies a half-angle correction.

### `LAMBERT`

- **In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

- **Call:** `=ORBIT.LAMBERT(r1, r2, tof, mu, direction)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | range of 3 numbers (one column or one row) | L | starting position vector | three finite parts and a nonzero vector |
| `r2` | range of 3 numbers (one column or one row) | L | ending position vector | three finite parts and a nonzero vector |
| `tof` | number | t | travel time | finite and greater than zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `direction` | number | see meaning | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |

- **Result:** row of 6 numbers (spills across 6 cells). One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.
  - `#VALUE!`: a selector or count (`direction`, `revs`, `right_branch`) is not a whole number in its range. Use 0 or 1 for a selector.

- **Example:**

```excel
=ORBIT.LAMBERT(A1:A3,B1:B3,3600,398600.4418,0)
A1:A3 = 5000, 10000, 2100
B1:B3 = -14600, 2500, 7000
```

```text
-5.99249502006  1.92536671419  3.24563805049  -3.31245850299  -4.19661900781  -0.385289059836
```

- **Method:** Solves the universal-variable time equation in an interval below the first full revolution.

### `LAMBERT_MULTI`

- **In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:** `=ORBIT.LAMBERT_MULTI(r1, r2, tof, mu, direction, revs, right_branch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | range of 3 numbers (one column or one row) | L | starting position vector | three finite parts and a nonzero vector |
| `r2` | range of 3 numbers (one column or one row) | L | ending position vector | three finite parts and a nonzero vector |
| `tof` | number | t | travel time | finite and greater than zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `direction` | number | see meaning | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |
| `revs` | number | none | number of full revolutions | integer in `[0, 4294967295]`, dimensionless |
| `right_branch` | number | see meaning | Boolean | `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0` |

- **Result:** row of 6 numbers (spills across 6 cells). One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.
  - `#VALUE!`: a selector or count (`direction`, `revs`, `right_branch`) is not a whole number in its range. Use 0 or 1 for a selector.

- **Example:**

```excel
=ORBIT.LAMBERT_MULTI(A1:A3,B1:B3,40000,398600.4418,0,1,0)
A1:A3 = 5000, 10000, 2100
B1:B3 = -14600, 2500, 7000
```

```text
-6.30544072058  1.69032773762  3.27611486378  -3.69864967229  -4.26434395295  -0.255578912747
```

- **Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.

### `LAMBERT_IZZO`

- **In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

- **Call:** `=ORBIT.LAMBERT_IZZO(r1, r2, tof, mu, direction)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | range of 3 numbers (one column or one row) | L | starting position vector | three finite parts and a nonzero vector |
| `r2` | range of 3 numbers (one column or one row) | L | ending position vector | three finite parts and a nonzero vector |
| `tof` | number | t | travel time | finite and greater than zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `direction` | number | see meaning | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |

- **Result:** row of 6 numbers (spills across 6 cells). One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.
  - `#VALUE!`: a selector or count (`direction`, `revs`, `right_branch`) is not a whole number in its range. Use 0 or 1 for a selector.

- **Example:**

```excel
=ORBIT.LAMBERT_IZZO(A1:A3,B1:B3,2000,398600.4418,0)
A1:A3 = 7000, 0, 0
B1:B3 = 0, 8000, 0
```

```text
1.83259095985  7.08756024335  0  -6.20161521293  -0.946645929431  0
```

- **Method:** Izzo's root search on the Lancaster-Blanchard time equation.

### `LAMBERT_IZZO_MULTI`

- **In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:** `=ORBIT.LAMBERT_IZZO_MULTI(r1, r2, tof, mu, direction, revs, right_branch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | range of 3 numbers (one column or one row) | L | starting position vector | three finite parts and a nonzero vector |
| `r2` | range of 3 numbers (one column or one row) | L | ending position vector | three finite parts and a nonzero vector |
| `tof` | number | t | travel time | finite and greater than zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `direction` | number | see meaning | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |
| `revs` | number | none | number of full revolutions | integer in `[0, 65535]`, dimensionless |
| `right_branch` | number | see meaning | Boolean | `1` selects the root with larger `x`, `0` the other; ignored when `revs = 0`. Larger `x` is the low universal-variable branch, so this flag is the opposite of `LAMBERT_MULTI` |

- **Result:** row of 6 numbers (spills across 6 cells). One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. It also fails if travel time is below the minimum. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.
  - `#VALUE!`: a selector or count (`direction`, `revs`, `right_branch`) is not a whole number in its range. `revs` above 65535 is out of range. Use 0 or 1 for a selector.

- **Example:**

```excel
=ORBIT.LAMBERT_IZZO_MULTI(A1:A3,B1:B3,10000,398600.4418,0,1,1)
A1:A3 = 7000, 0, 0
B1:B3 = 0, 8000, 0
```

```text
-0.48393143916  8.34834079903  0  -7.30479819915  1.52747403904  0
```

- **Method:** Finds the minimum travel time for `revs`, then bisects the selected side; zero revolutions uses `lambert_izzo`.

### `LAMBERT_MIN_ENERGY`

- **In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

- **Call:** `=ORBIT.LAMBERT_MIN_ENERGY(r1, r2, mu, direction)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | range of 3 numbers (one column or one row) | L | starting position vector | three finite parts and a nonzero vector |
| `r2` | range of 3 numbers (one column or one row) | L | ending position vector | three finite parts and a nonzero vector |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `direction` | number | see meaning | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |

- **Result:** row of 2 numbers (spills across 2 cells). One row: semi_major_axis in L, tof in t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.
  - `#VALUE!`: a selector or count (`direction`, `revs`, `right_branch`) is not a whole number in its range. Use 0 or 1 for a selector.

- **Example:**

```excel
=ORBIT.LAMBERT_MIN_ENERGY(A1:A3,B1:B3,398600.4418,0)
A1:A3 = 5000, 10000, 2100
B1:B3 = -14600, 2500, 7000
```

```text
12327.3701928  6676.23801540
```

- **Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

### `LAMBERT_PARABOLIC_TIME`

- **In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

- **Call:** `=ORBIT.LAMBERT_PARABOLIC_TIME(r1, r2, mu, direction)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | range of 3 numbers (one column or one row) | L | starting position vector | three finite parts and a nonzero vector |
| `r2` | range of 3 numbers (one column or one row) | L | ending position vector | three finite parts and a nonzero vector |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `direction` | number | see meaning | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |

- **Result:** number (one cell). Flight time in t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.
  - `#VALUE!`: a selector or count (`direction`, `revs`, `right_branch`) is not a whole number in its range. Use 0 or 1 for a selector.

- **Example:**

```excel
=ORBIT.LAMBERT_PARABOLIC_TIME(A1:A3,B1:B3,398600.4418,0)
A1:A3 = 5000, 10000, 2100
B1:B3 = -14600, 2500, 7000
```

```text
2761.37185463
```

- **Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

### `UNIVERSAL_ANOMALY`

- **In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

- **Call:** `=ORBIT.UNIVERSAL_ANOMALY(r0, rv0, alpha, dt, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r0` | number | L | starting radius | finite and greater than zero |
| `rv0` | number | L²/t | starting position dot velocity | any finite value |
| `alpha` | number | 1/L | reciprocal semi-major axis, calculated as `2/r0 - speed^2/mu` | any finite value |
| `dt` | number | t | time step | finite, with either sign or zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** number (one cell). Universal anomaly in sqrt(L).

- **Errors:**
  - `#NUM!`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. Correct the input that breaks a limit in the Inputs table.

- **Example:**

```excel
=ORBIT.UNIVERSAL_ANOMALY(7000,0,0.000142857,600,398600.4418)
```

```text
54.1155489843
```

- **Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.

### `PROPAGATE`

- **In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

- **Call:** `=ORBIT.PROPAGATE(state, dt, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | see meaning | state input, with the fields and limits above. | finite |
| `dt` | number | t | time step | finite, with either sign or zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). One row: rx, ry, rz in L, vx, vy, vz in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.PROPAGATE(A1:A6,600,398600.4418)
A1:A6 = 7000, 0, 0, 0, 7.5, 1
```

```text
5586.83119668  4193.03082865  559.070777153  -4.54292879120  5.98753718315  0.798338291087
```

- **Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.

### `PROPAGATE_J2_SECULAR`

- **In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

- **Call:** `=ORBIT.PROPAGATE_J2_SECULAR(elements, dt, mu, j2, r_eq)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | range of 6 numbers (one column or one row) | see meaning | elliptic classical input, with the fields and limits above. | finite |
| `dt` | number | t | time step | finite, with either sign or zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |
| `j2` | number | none | dimensionless bulge coefficient | any finite value |
| `r_eq` | number | L | central body equatorial radius | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). One row: p in L, e dimensionless, i, raan, argp, nu in radians; node/periapsis in [0, 2 pi), nu in (-pi, pi].

- **Errors:**
  - `#NUM!`: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.PROPAGATE_J2_SECULAR(A1:A6,3600,398600.4418,0.00108263,6378.137)
A1:A6 = 7000, 0.01, 0.9, 0.5, 0.3, 0.2
```

```text
7000.00000000  0.0100000000000  0.900000000000  0.496748078339  0.302437842146  -2.22244217422
```

- **Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.

### `CR3BP_MASS_RATIO`

- **In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

- **Call:** `=ORBIT.CR3BP_MASS_RATIO(m1, m2)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m1` | number | any one mass unit | mass of the larger body | finite and greater than zero |
| `m2` | number | same as m1 | mass of the smaller body | finite, greater than zero and at most m1 |

- **Result:** number. The ratio m2/(m1+m2), dimensionless, in (0, 1/2].

- **Errors:**
  - `#NUM!`: `m1` or `m2` breaks the limits above. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CR3BP_MASS_RATIO(5.972E24,7.342E22)
```

```text
0.0121447310526
```

- **Method:** Divides the smaller mass by the total mass.

### `CR3BP_ACCELERATION`

- **In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

- **Call:** `=ORBIT.CR3BP_ACCELERATION(state, m)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | three-body units | position (rx, ry, rz) then rotating-frame velocity (vx, vy, vz) | finite; position not at a body |
| `m` | number | none | mass ratio | finite, greater than zero and at most 1/2 |

- **Result:** row of 3 numbers (spills across 3 cells). ax, ay, az in three-body units.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CR3BP_ACCELERATION(A1:A6,0.01)
A1:A6 = 0.8, 0, 0.1, 0, 0.2, 0
```

```text
-0.0831084458571  0.00000000000  -0.283136345136
```

- **Method:** Adds the two gravity terms, the centrifugal term and the Coriolis term.

### `JACOBI_CONSTANT`

- **In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

- **Call:** `=ORBIT.JACOBI_CONSTANT(state, m)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | three-body units | position (rx, ry, rz) then rotating-frame velocity (vx, vy, vz) | finite; position not at a body |
| `m` | number | none | mass ratio | finite, greater than zero and at most 1/2 |

- **Result:** number. The Jacobi constant, dimensionless.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.JACOBI_CONSTANT(A1:A6,0.01)
A1:A6 = 0.8, 0, 0.1, 0, 0.2, 0
```

```text
3.11917541222
```

- **Method:** Evaluates the closed form x² + y² + 2(1-m)/r1 + 2m/r2 - v².

### `LAGRANGE_POINTS`

- **In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

- **Call:** `=ORBIT.LAGRANGE_POINTS(m)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | none | mass ratio | finite, greater than zero and at most 1/2 |

- **Result:** 5 rows of 3 numbers (spills across 15 cells). Rows L1 to L5, each x, y, z in three-body units.

- **Errors:**
  - `#NUM!`: `m` breaks the limits above, or the search does not converge. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.LAGRANGE_POINTS(0.01215058560962404)
```

```text
0.836915125772  0.00000000000  0.00000000000
1.15568216544  0.00000000000  0.00000000000
-1.00506264581  0.00000000000  0.00000000000
0.487849414390  0.866025403784  0.00000000000
0.487849414390  -0.866025403784  0.00000000000
```

- **Method:** Solves the line points with bracketed Newton steps; L4 and L5 are in closed form.

### `CR3BP_ANGULAR_RATE`

- **In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

- **Call:** `=ORBIT.CR3BP_ANGULAR_RATE(mu_total, a)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu_total` | number | L³/t² | summed gravity strength of both bodies | finite and greater than zero |
| `a` | number | L | distance between the bodies | finite and greater than zero |

- **Result:** number. Angular rate in radians/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or the result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CR3BP_ANGULAR_RATE(4.0350323550225981E14,384400000)
```

```text
0.00000266531437889
```

- **Method:** Takes the square root of mu_total / a³.

### `CR3BP_TO_SI`

- **In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

- **Call:** `=ORBIT.CR3BP_TO_SI(state, a, n)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | three-body units | position then velocity | finite |
| `a` | number | L | distance between the bodies | finite and greater than zero |
| `n` | number | radians/t | angular rate | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). rx, ry, rz in L, vx, vy, vz in L/t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CR3BP_TO_SI(A1:A6,384400000,2.6617E-6)
A1:A6 = 0.8, 0, 0.1, 0, 0.2, 0
```

```text
307520000.000  0.00000000000  38440000.0000  0.00000000000  204.631496000  0.00000000000
```

- **Method:** Multiplies positions by a and velocities by a n.

### `CR3BP_FROM_SI`

- **In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

- **Call:** `=ORBIT.CR3BP_FROM_SI(state, a, n)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | L and L/t | position then velocity | finite |
| `a` | number | L | distance between the bodies | finite and greater than zero |
| `n` | number | radians/t | angular rate | finite and greater than zero |

- **Result:** row of 6 numbers (spills across 6 cells). Position and velocity in three-body units.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CR3BP_FROM_SI(A1:A6,384400000,2.6617E-6)
A1:A6 = 307520000, 0, 38440000, 0, 204.1, 0
```

```text
0.800000000000  0.00000000000  0.100000000000  0.00000000000  0.199480533534  0.00000000000
```

- **Method:** Divides positions by a and velocities by a n.

### `CR3BP_TIME_TO_SI`

- **In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

- **Call:** `=ORBIT.CR3BP_TIME_TO_SI(t, n)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | three-body time | time | finite |
| `n` | number | radians/t | angular rate | finite and greater than zero |

- **Result:** number. Time in t.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or the result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CR3BP_TIME_TO_SI(1,2.6617E-6)
```

```text
375699.740767
```

- **Method:** Divides the time by the angular rate.

### `CR3BP_TIME_FROM_SI`

- **In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

- **Call:** `=ORBIT.CR3BP_TIME_FROM_SI(t, n)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | t | time | finite |
| `n` | number | radians/t | angular rate | finite and greater than zero |

- **Result:** number. Time in three-body units.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or the result is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.CR3BP_TIME_FROM_SI(86400,2.6617E-6)
```

```text
0.229970880000
```

- **Method:** Multiplies the time by the angular rate.

### `STATE_TRANSITION_MATRIX`

- **In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

- **Call:** `=ORBIT.STATE_TRANSITION_MATRIX(state, dt, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | L and L/t | start position then velocity | finite; position nonzero |
| `dt` | number | t | time step | finite, with either sign or zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** 6 rows of 6 numbers (spills across 36 cells). Order rx, ry, rz, vx, vy, vz.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.STATE_TRANSITION_MATRIX(A1:A6,600,398600.4418)
A1:A6 = 7000, 0, 0, 0, 7.5, 1
```

```text
1.40179806568  0.120796251776  0.0161061669034  671.813945477  35.9264675031  4.79019566708
0.136650037706  0.838335053847  0.00536217486185  37.5352240329  573.687585662  1.94890780125
0.0182200050275  0.00536217486185  0.798833699032  5.00469653773  1.94890780125  559.330631527
0.00127939820650  0.000560396541591  0.0000747195388787  1.32137506324  0.225367623119  0.0300490164159
0.000689200470589  -0.000390562816364  0.0000344569347933  0.241198543553  0.917092409104  0.0158338824022
0.0000918933960786  0.0000344569347933  -0.000644395569342  0.0321598058071  0.0158338824022  0.800449475407
```

- **Method:** Differentiates the universal-variable step with the implicit rule of the Kepler equation.

### `PROPAGATE_COVARIANCE`

- **In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

- **Call:** `=ORBIT.PROPAGATE_COVARIANCE(state, cov, dt, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | L and L/t | start position then velocity | finite; position nonzero |
| `cov` | range of 6 by 6 numbers | L and L/t squared | covariance at the start | finite and symmetric |
| `dt` | number | t | time step | finite, with either sign or zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** 6 rows of 6 numbers (spills across 36 cells). The covariance after the step.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.PROPAGATE_COVARIANCE(A1:A6,C1:H6,600,398600.4418)
A1:A6 = 7000, 0, 0, 0, 7.5, 1; C1:H6 = diagonal 1, 1, 1, 0.0001, 0.0001, 0.0001
```

```text
47.2446523979  4.87656895534  0.650209194045  0.0914582349728  0.0204259246529  0.00272345662039
4.87656895534  33.7745213710  0.250868594325  0.0185397584759  0.0532878245501  0.00122307128160
0.650209194045  0.250868594325  31.9264560595  0.00247196779679  0.00122307128160  0.0442778661090
0.0914582349728  0.0185397584759  0.00247196779679  0.000181729043733  0.0000532527133760  0.00000710036178347
0.0204259246529  0.0532878245501  0.00122307128160  0.0000532527133760  0.0000905773174906  0.00000352289693240
0.00272345662039  0.00122307128160  0.0442778661090  0.00000710036178347  0.00000352289693240  0.0000646253100885
```

- **Method:** Computes M P Mᵀ with the state transition matrix M. The rule is first order.

### `PROPAGATE_COVARIANCE_WITH_NOISE`

- **In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

- **Call:** `=ORBIT.PROPAGATE_COVARIANCE_WITH_NOISE(state, cov, noise, dt, mu)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | range of 6 numbers (one column or one row) | L and L/t | start position then velocity | finite; position nonzero |
| `cov` | range of 6 by 6 numbers | L and L/t squared | covariance at the start | finite and symmetric |
| `noise` | range of 6 by 6 numbers | L and L/t squared | process noise added after the step | finite and symmetric |
| `dt` | number | t | time step | finite, with either sign or zero |
| `mu` | number | L³/t² | gravity strength | finite and greater than zero |

- **Result:** 6 rows of 6 numbers (spills across 36 cells). The covariance after the step plus the noise.

- **Errors:**
  - `#NUM!`: An input breaks the limits above, or a calculated value is not finite. Correct the input that breaks a limit in the Inputs table.
  - `#VALUE!`: a range does not hold exactly the number of values in the Inputs table. Give a range of the right size.

- **Example:**

```excel
=ORBIT.PROPAGATE_COVARIANCE_WITH_NOISE(A1:A6,C1:H6,J1:O6,600,398600.4418)
A1:A6 = 7000, 0, 0, 0, 7.5, 1; C1:H6 = diagonal 1, 1, 1, 0.0001, 0.0001, 0.0001; J1:O6 = diagonal 0.5, 0.5, 0.5, 0.00005, 0.00005, 0.00005
```

```text
47.7446523979  4.87656895534  0.650209194045  0.0914582349728  0.0204259246529  0.00272345662039
4.87656895534  34.2745213710  0.250868594325  0.0185397584759  0.0532878245501  0.00122307128160
0.650209194045  0.250868594325  32.4264560595  0.00247196779679  0.00122307128160  0.0442778661090
0.0914582349728  0.0185397584759  0.00247196779679  0.000231729043733  0.0000532527133760  0.00000710036178347
0.0204259246529  0.0532878245501  0.00122307128160  0.0000532527133760  0.000140577317491  0.00000352289693240
0.00272345662039  0.00122307128160  0.0442778661090  0.00000710036178347  0.00000352289693240  0.000114625310089
```

- **Method:** Computes M P Mᵀ + Q.

## Uncertainty

Existing formulas do not change. A formula that you wrote before keeps its name, arguments and result.

To carry the standard deviation of each measured input, use the function with `_U` at the end. The arguments are the inputs in the same order, then one standard deviation for each input in the same order. The same name cannot work, because a cell holds one number and the uncertain result is a row of cells.

Plain formula and uncertain formula, side by side:

```excel
=ORBIT.TRUE_FROM_ECCENTRIC(0.25,0.5)
=ORBIT.TRUE_FROM_ECCENTRIC_U(0.25,0.5,0.01,0.02)
```

The `_U` formula spills a row of three cells: the value (the same number as the plain formula), the standard deviation, and a note. The note is empty, or it holds the text of the near_limit warning that names the input. A function with more than one output gives one row for each output. An output that is not available shows `#N/A` in the first two cells and the reason in the note cell. An empty standard deviation cell counts as 0, which means an exact input. A standard deviation that is negative, infinite or not a number gives the error of bad input, and the text names `std_dev`.

Every function of [docs/uncertainty-scope.md](uncertainty-scope.md) that is in scope is already in Excel today, so no in-scope function is left out of this list.

## Errors

An error shows in the cell as an Excel error. Hover over the cell to read the message. It names the input and the reason.

| Cell | Cause | What to do |
|---|---|---|
| `#NUM!` | An input is outside its limits, or there is no finite result. | Read the Inputs table of the function and correct the input. |
| `#VALUE!` | A range has the wrong shape, a selector or count is not a valid whole number, or a solver does not converge. | Give the range the right size. Use a whole number for a selector. |

- The Office add-in gives `#NUM!` for invalid input and for a valid input with no value, and `#VALUE!` for no convergence, a bad call, a bad range or a bad selector.
- The XLL gives `#NUM!` for a bad selector, branch or revolution count. It gives `#VALUE!` for a malformed range, no convergence or a C failure. It shows no hover message.
- The plain functions never give `#N/A`. A `_U` function shows `#N/A` only for an output that is not available, with the reason in the note cell.

## Number types

- Every function uses double precision (`f64`, 64-bit floating point). Excel numbers are already double precision.
- There is no single-precision (`f32`) function in Excel.
- JavaScript wrapper members ending in `F32` or `Ratio` have no separate custom function: Excel cells hold double-precision numbers, with no `bigint` or exact ratio type. Use the plain numeric custom functions.
- `revs`, `direction` and `right_branch` are whole numbers in a cell. `direction` and `right_branch` are 0 or 1. `revs` is 0 or more (1 or more for `PHASING`) and at most 4294967295. `LAMBERT_IZZO_MULTI` stops at 65535 revolutions.
- Angles are in radians. A cell with degrees must be converted first, for example with `RADIANS`.

## Accuracy

Each function returns the same bits as the Rust function. A test replays all 57 functions and compares them with the native results, including errors and spill shapes.
The [validation report](https://github.com/ricemath/ricemath-orbit/blob/main/docs/validation-report.json) covers each function of the Rust crate that has reference rows, for `f64` and, where the library has both, for `f32`.
The 28 root functions have 2,791 `f64` rows (405 error rows) and 2,776 `f32` rows (706 error rows).
The reference values come from mpmath at 60 digits.
For the 28 root functions the largest error divided by `eps * scale` is 49.92 for `f64`. Each row has its own bound `k * eps * scale`. These numbers do not guarantee a global accuracy.

## Forms with uncertainty

The following Rust forms are not exported in this language. The binding requires its own measured-value interface.

<<<<<<< HEAD
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_batch, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, eccentric_from_mean_batch, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, stumpff_c2_batch, true_from_mean_batch
=======
Not in this language: constant_acceleration_time_u, cr3bp_acceleration_u, cr3bp_angular_rate_u, cr3bp_mass_ratio_u, cr3bp_time_from_si_u, cr3bp_time_to_si_u, cw_propagate_u, cw_two_impulse_u, edelbaum_delta_v_u, edelbaum_start_yaw_u, ground_track_shift_u, hill_drift_per_orbit_u, hill_drift_rate_u, jacobi_constant_u, lambert_parabolic_time_u, oberth_excess_speed_u, repeat_ground_track_semi_major_axis_u, scale_u, add_u, sub_u, dot_u, cross_u, norm_u
>>>>>>> origin/dev-001

## Release notes

Excel has no release in a package registry. These notes list what an Excel user can see. The newest is first.

- **Unreleased:** the Office add-in and the XLL give 57 functions with the names `ORBIT.<NAME>`. You build them from a checkout of the repository. The two added names are `ORBIT.LAMBERT_IZZO` and `ORBIT.LAMBERT_IZZO_MULTI`.
- **Unreleased:** `ORBIT.CW_STATE_TRANSITION`, `ORBIT.CW_PROPAGATE`, `ORBIT.CW_TWO_IMPULSE`, `ORBIT.HILL_DRIFT_PER_ORBIT`, `ORBIT.HILL_DRIFT_RATE`, `ORBIT.EDELBAUM_DELTA_V`, `ORBIT.EDELBAUM_START_YAW`, `ORBIT.CONSTANT_ACCELERATION_TIME`, `ORBIT.OBERTH_EXCESS_SPEED`, `ORBIT.GROUND_TRACK_SHIFT` and `ORBIT.REPEAT_GROUND_TRACK_SEMI_MAJOR_AXIS` are added.
- **Unreleased:** read the [plain-language function guide](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/functions.md) for input units, limits, results and error causes.
- The Rust (0.1.0 and 0.1.1, 2026-12-08), Python (0.1.1, 2026-12-11) and JavaScript (0.1.1, 2026-12-10) releases do not change the Excel files.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-orbit/issues).

## Two-line element text

[tle_checksum](#tle_checksum) | [parse_tle](#parse_tle) | [sgp4_init](#sgp4_init) | [sgp4_propagate](#sgp4_propagate)

These functions read mean elements. `SGP4_INIT` and `SGP4_PROPAGATE` give a TEME position and velocity.

### tle_checksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**Call:** `=ORBIT.TLE_CHECKSUM("1 -5-")`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line` | text | none | Text without the stored check digit | Normally 68 characters |

**Result:** A check digit from 0 to 9.

**Errors:** None for text input.

**Example:**

`=ORBIT.TLE_CHECKSUM("1 -5-")` returns `8`.

**Method:** Adds decimal digits and minus signs modulo ten.

### parse_tle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**Call:** `=ORBIT.PARSE_TLE(A1,A2)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line1`, `line2` | text | none | The two TLE lines | 69 ASCII characters each, with valid check digits and matching satellite numbers |

**Result:** A Tle record with satellite number, classification, eight-character designator (blanks kept), epoch year and day, ndot, nddot, bstar, ephemeris type, element number, inclination, node, eccentricity, argument of perigee, mean anomaly, mean motion and revolution number. Angles use degrees, mean motion uses rev/day, and bstar uses inverse Earth radii. Ndot and nddot retain the file divisions by two and six. The two-digit year cutoff is 57.

The result spills one row: satnum, classification, designator, epoch_year, epoch_day, ndot, nddot, bstar, ephemeris_type, element_number, inclination, raan, eccentricity, arg_perigee, mean_anomaly, mean_motion, rev_number.

**Errors:** `#NUM!` for bad text. The first bad field is named. Trailing CR and LF are removed; other characters are checked as in Rust.

**Example:**

Use these line bodies and append the digit from `tle_checksum` to each:

```text
1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473
2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130
```

`=ORBIT.PARSE_TLE(A1,A2)` returns satellite number `5` and epoch year `2000`. Put the completed lines in A1 and A2; the first and fourth output cells hold those numbers.

**Method:** Calls the Rust fixed-column parser through WebAssembly.

| Function | Parameters | Rust function |
|---|---|---|
| [`ORBIT.SGP4_INIT`](#sgp4_init) | `line1`, `line2`, `gravity` | `sgp4_init` |
| [`ORBIT.SGP4_PROPAGATE`](#sgp4_propagate) | `model`, `minutes` | `sgp4_propagate` |
| [`ORBIT.TLE_CHECKSUM`](#tle_checksum) | `line` | `tle_checksum` |
| [`ORBIT.PARSE_TLE`](#parse_tle) | `line1`, `line2` | `parse_tle` |

### sgp4_init

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**Call:** `=ORBIT.SGP4_INIT(A1,A2,0)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line1` | text | none | First line of the element set | 69 ASCII characters, valid check digit |
| `line2` | text | none | Second line of the element set | 69 ASCII characters, valid check digit |
| `gravity` | number | none | 0 for WGS-72, 1 for WGS-84 | 0 or 1 |

**Result:** A whole-number model handle for `sgp4_propagate`. The same lines and gravity give the same handle.

**It fails when:** A line is not valid, the recovered period is 225 minutes or more, or gravity is not 0 or 1.

**Example:**

Put the satellite 5 lines of `tests/data/sgp4.tsv` in A1 and A2. `=ORBIT.SGP4_INIT(A1,A2,0)` returns a whole-number handle; call it twice and you get the same number. Test: `excel/tests/sgp4.test.ts`.

`sgp4_free` is not offered in Excel: a cell cannot call a function to release a handle, so the add-in keeps each model until the workbook closes.

**Method:** Calls the Rust SGP4 initializer and keeps the model for the handle.

### sgp4_propagate

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**Call:** `=ORBIT.SGP4_PROPAGATE(B1,0)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | number | none | Handle from `sgp4_init` | A handle that exists |
| `minutes` | number | min | Time from the element set epoch | Finite, either sign |

**Result:** x, y, z in km, then vx, vy, vz in km/s, in the TEME frame.

**It fails when:** The handle is unknown or minutes is not finite.

**Example:**

With the handle in B1, `=ORBIT.SGP4_PROPAGATE(B1,0)` returns x 7022.46529266, y -1400.08296755, z 0.03995155 km; vx 1.893841015, vy 6.405893759, vz 4.534807250 km/s (reference row of tests/data/sgp4.tsv, satellite 5, minute 0).

**Method:** Calls the Rust SGP4 propagator with the stored model.

## Relative motion and low thrust

[cw_state_transition](#cw_state_transition) | [cw_propagate](#cw_propagate) | [cw_two_impulse](#cw_two_impulse) | [hill_drift_per_orbit](#hill_drift_per_orbit) | [hill_drift_rate](#hill_drift_rate) | [edelbaum_delta_v](#edelbaum_delta_v) | [edelbaum_start_yaw](#edelbaum_start_yaw) | [constant_acceleration_time](#constant_acceleration_time) | [oberth_excess_speed](#oberth_excess_speed) | [ground_track_shift](#ground_track_shift) | [repeat_ground_track_semi_major_axis](#repeat_ground_track_semi_major_axis)

These functions describe a chaser near a target on a circular orbit, a slow transfer with a small engine and a ground track that repeats. Each has the same inputs as the Rust function, and `#NUM!` for a value out of range. Each is tested in `excel/tests/relative.test.ts` against `tests/data/relative.tsv`.

### cw_state_transition

**In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

**Call:** `=ORBIT.CW_STATE_TRANSITION(0.00113,1700)`.

**Inputs:** `n`: mean motion in rad/s, finite and greater than zero. `t`: time in s, finite, either sign.

**Result:** Six rows of six numbers; the state order is x, y, z, vx, vy, vz.

**It fails when:** `n` or `t` breaks the limits (`#NUM!`).

**Example:** The matrix has determinant 1; its first row starts with 4 - 3 cos(n t).

**Method:** Calls the Rust function through WebAssembly.

### cw_propagate

**In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

**Call:** `=ORBIT.CW_PROPAGATE(A1:C1,D1:F1,0.00113,1700)`.

**Inputs:** `r0`: x, y, z in L (three cells). `v0`: vx, vy, vz in L/t (three cells). `n`: mean motion in rad/s, greater than zero. `t`: time in s.

**Result:** One row: x, y, z, vx, vy, vz.

**It fails when:** An input breaks the limits (`#NUM!`), or a range does not hold three numbers (`#VALUE!`).

**Example:** With r0 = (100, -250, 40), v0 = (0.2, -0.1, 0.05), n = 0.00113 and t = 1700 the first three cells are 431.46014095872, -1136.9446519209, 27.838508181995.

**Method:** Calls the Rust function through WebAssembly.

### cw_two_impulse

**In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

**Call:** `=ORBIT.CW_TWO_IMPULSE(A1:C1,D1:F1,0.00113,1700)`.

**Inputs:** `r0`, `v0`: as for `cw_propagate`. `n`: mean motion in rad/s. `tof`: transfer time in s, greater than zero.

**Result:** One row: the first burn dv1 x, y, z, then the second burn dv2 x, y, z, in L/t.

**It fails when:** An input breaks the limits, or `n` times `tof` is at a singular value such as a multiple of pi (`#NUM!`).

**Example:** The rows of tests/data/relative.tsv check this function in `excel/tests/relative.test.ts`.

**Method:** Calls the Rust function through WebAssembly.

### hill_drift_per_orbit

**In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

**Call:** `=ORBIT.HILL_DRIFT_PER_ORBIT(1000)`.

**Inputs:** `da`: difference in L, finite.

**Result:** Drift in L; negative for a larger orbit.

**It fails when:** `da` is not finite (`#NUM!`).

**Example:** `=ORBIT.HILL_DRIFT_PER_ORBIT(1000)` returns -3 pi times 1000, about -9424.78.

**Method:** Calls the Rust function through WebAssembly.

### hill_drift_rate

**In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

**Call:** `=ORBIT.HILL_DRIFT_RATE(0.00113,1000)`.

**Inputs:** `n`: mean motion in rad/s, greater than zero. `da`: difference in L.

**Result:** Drift rate in L/s.

**It fails when:** An input breaks the limits (`#NUM!`).

**Example:** `=ORBIT.HILL_DRIFT_RATE(0.00113,1000)` returns about -1.695 L/s.

**Method:** Calls the Rust function through WebAssembly.

### edelbaum_delta_v

**In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

**Call:** `=ORBIT.EDELBAUM_DELTA_V(7.726,3.0747,0.4974188368)`.

**Inputs:** `v0`, `vf`: circular speeds in L/t, greater than zero. `di`: inclination change in rad.

**Result:** Velocity change in L/t.

**It fails when:** An input breaks the limits (`#NUM!`).

**Example:** With v0 = 7.726, vf = 3.0747 and di = 28.5 degrees (0.4974188368 rad) the result is 5.95097410826.

**Method:** Calls the Rust function through WebAssembly.

### edelbaum_start_yaw

**In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

**Call:** `=ORBIT.EDELBAUM_START_YAW(7.726,3.0747,0.4974188368)`.

**Inputs:** `v0`, `vf`, `di`: as for `edelbaum_delta_v`.

**Result:** Yaw angle in rad.

**It fails when:** An input breaks the limits (`#NUM!`).

**Example:** The rows of tests/data/relative.tsv check this function in `excel/tests/relative.test.ts`.

**Method:** Calls the Rust function through WebAssembly.

### constant_acceleration_time

**In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

**Call:** `=ORBIT.CONSTANT_ACCELERATION_TIME(5.95,0.0001)`.

**Inputs:** `dv`: velocity change in L/t. `a`: acceleration in L/t^2, greater than zero.

**Result:** Time in t.

**It fails when:** An input breaks the limits (`#NUM!`).

**Example:** `=ORBIT.CONSTANT_ACCELERATION_TIME(5.95,0.0001)` returns 59500.

**Method:** Calls the Rust function through WebAssembly.

### oberth_excess_speed

**In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

**Call:** `=ORBIT.OBERTH_EXCESS_SPEED(2,0.5,6678,398600.4418)`.

**Inputs:** `v_inf`: excess speed before the burn in L/t. `dv`: burn in L/t. `rp`: periapsis radius in L. `mu`: gravitational parameter in L^3/t^2.

**Result:** Excess speed after the burn in L/t.

**It fails when:** An input breaks the limits, or the orbit is still bound after the burn (`#NUM!`).

**Example:** The rows of tests/data/relative.tsv check this function in `excel/tests/relative.test.ts`.

**Method:** Calls the Rust function through WebAssembly.

### ground_track_shift

**In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

**Call:** `=ORBIT.GROUND_TRACK_SHIFT(5400,0.00007292115)`.

**Inputs:** `period`: orbit period in s, greater than zero. `omega`: rotation rate of the planet in rad/s.

**Result:** Shift in rad; negative when the planet turns eastward under the orbit.

**It fails when:** An input breaks the limits (`#NUM!`).

**Example:** `=ORBIT.GROUND_TRACK_SHIFT(5400,0.00007292115)` returns -0.39377421 rad (minus 5400 times 0.00007292115).

**Method:** Calls the Rust function through WebAssembly.

### repeat_ground_track_semi_major_axis

**In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

**Call:** `=ORBIT.REPEAT_GROUND_TRACK_SEMI_MAJOR_AXIS(15,1,0.00007292115,398600.4418)`.

**Inputs:** `revs`, `days`: whole numbers of at least 1. `omega`: rotation rate in rad/s. `mu`: gravitational parameter in L^3/t^2.

**Result:** Semi-major axis in L, without J2.

**It fails when:** An input breaks the limits (`#NUM!`).

**Example:** The rows of tests/data/relative.tsv check this function in `excel/tests/relative.test.ts`.

**Method:** Calls the Rust function through WebAssembly.

## Technical notes

The text below is for people who maintain the binding. The [XLL page](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel-xll.md) holds the XLL build and its technical text.

### How it works

The shared runtime page `excel/src/functions.html` loads Office.js and `register.js`.
On `Office.onReady`, registration loads the adjacent `ricemath_orbit_wasm.wasm`, calls
`setEngine`, sets the Office error factory and associates every uppercase id.
The host must support `CustomFunctionsRuntime` and `SharedRuntime` 1.1.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the JSDoc in `excel/src/functions.ts`; `functions-json --check` detects drift.
Do not edit it by hand. It supplies names, argument descriptions and result shapes.

Calculations call f64 members of [the wasm wrapper](https://github.com/ricemath/ricemath-orbit/blob/main/docs/wasm.md). The Excel
boundary reshapes ranges; the wrapper preserves Rust result bits. The core uses
`libm` and allocates nothing; the boundaries use their own storage. Node replay checks
all 57 functions against native results, plus errors and spill shapes. Runtime
dependencies are Office.js and the local wrapper/module assets.

### Lint and tests

The owner installs host tools outside the repository (never in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that host tool prefix. Node 22 or later with
`--experimental-strip-types` runs the erasable TypeScript directly. No npm install
or Excel session is part of the gate. Run the project check from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate's Excel steps are:

- `functions-json --check`: generated metadata matches the JSDoc.
- `tsc --strict --noEmit`: checks the runtime and, with `@types/node`, test types.
- ESLint with typescript-eslint strict rules, and `prettier --check excel`.
  Exceptions use only `// eslint-disable-next-line <rule> -- <reason>`.
- `node excel/tools/addin.mjs check-manifest`: offline manifest checks.
- `node --experimental-strip-types --test excel/tests/*.test.ts`: Node tests with
  `RICEMATH_ORBIT_WASM` pointing to the built module and `RICEMATH_ORBIT_RESULTS`
  to native fixture replay. Tests cover every binding, f64 bits, shapes, invalid
  selectors, error mapping, metadata drift, runtime registration and build assets.
  The documentation test runs the example, compares each output line with the
  block below, checks the embedded source, and requires every metadata id.
- `node excel/tools/addin.mjs build target/excel/dist`: verifies the add-in build.

Missing optional tools produce `SKIPPED:`; Node tests require Node and the wasm
target. A successful complete gate ends with `GATE GREEN`.

### Example program

The [example](https://github.com/ricemath/ricemath-orbit/blob/main/excel/examples/example.ts) loads its first argument and calls
`setEngine`. Five valid formulas cover Kepler, Stumpff, classical, maneuver and J2,
using normalized units. The last formula assumes A1 = 3 and A2 = 4; two cells fail
the three-number vector requirement. Results have 12 significant digits; spaces
separate spilled cells. Excel uses the worksheet's number format. Text after an
error code is its hover message. Run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_orbit_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (12 significant digits; spilled cells separated by spaces)
=ORBIT.TRUE_FROM_MEAN(1,0.5) | 2.03080621485
=ORBIT.STUMPFF_C2(0) | 0.500000000000
=ORBIT.RADIUS_AT_TRUE(2,0.5,0) | 1.33333333333
=ORBIT.HOHMANN(1,2,1) | 0.154700538379  0.129756511997  5.77147423573
=ORBIT.J2_RATES(1,0,0,1,0.001,1) | -0.00150000000000  0.00300000000000  1.00150000000
=ORBIT.TRUE_FROM_MEAN(0,-1) | #NUM!: invalid_input (e): must be finite and at least 0
=ORBIT.NORM(A1:A2) | #VALUE!: bad_call: expected a range of three numbers
=ORBIT.CR3BP_MASS_RATIO(1,0.5) | 0.333333333333
=ORBIT.JACOBI_CONSTANT(A1:A6,0.01) | 3.11917541222
=ORBIT.LAGRANGE_POINTS(0.01) | 0.848078712976  0.00000000000  0.00000000000; 1.14676504212  0.00000000000  0.00000000000; -1.00416661200  0.00000000000  0.00000000000; 0.490000000000  0.866025403784  0.00000000000; 0.490000000000  -0.866025403784  0.00000000000
=ORBIT.CR3BP_MASS_RATIO(1,2) | #NUM!: invalid_input (m2): must not exceed m1
```

The complete source, kept equal to the file by `excel/tests/docs.test.ts`:

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/orbit.js";
import { setEngine } from "../src/engine.ts";
import * as orbit from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: example.ts <ricemath_orbit_wasm.wasm>");
setEngine(await load(readFileSync(modulePath)));

type Cell = number | number[][];
function display(value: Cell): string {
  if (typeof value === "number") return value.toPrecision(12);
  return value.map((row: number[]): string => row.map(display).join("  ")).join("; ");
}
function print(formula: string, calculate: () => Cell): void {
  try {
    console.log(`${formula} | ${display(calculate())}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/u.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result (12 significant digits; spilled cells separated by spaces)");
print("=ORBIT.TRUE_FROM_MEAN(1,0.5)", (): Cell => orbit.true_from_mean(1, 0.5));
print("=ORBIT.STUMPFF_C2(0)", (): Cell => orbit.stumpff_c2(0));
print("=ORBIT.RADIUS_AT_TRUE(2,0.5,0)", (): Cell => orbit.radius_at_true(2, 0.5, 0));
print("=ORBIT.HOHMANN(1,2,1)", (): Cell => orbit.hohmann(1, 2, 1));
print("=ORBIT.J2_RATES(1,0,0,1,0.001,1)", (): Cell => orbit.j2_rates(1, 0, 0, 1, 0.001, 1));
print("=ORBIT.TRUE_FROM_MEAN(0,-1)", (): Cell => orbit.true_from_mean(0, -1));
print("=ORBIT.NORM(A1:A2)", (): Cell => orbit.norm([[3], [4]]));
print("=ORBIT.CR3BP_MASS_RATIO(1,0.5)", (): Cell => orbit.cr3bp_mass_ratio(1, 0.5));
print("=ORBIT.JACOBI_CONSTANT(A1:A6,0.01)", (): Cell =>
  orbit.jacobi_constant([[0.8], [0], [0.1], [0], [0.2], [0]], 0.01),
);
print("=ORBIT.LAGRANGE_POINTS(0.01)", (): Cell => orbit.lagrange_points(0.01));
print("=ORBIT.CR3BP_MASS_RATIO(1,2)", (): Cell => orbit.cr3bp_mass_ratio(1, 2));
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
