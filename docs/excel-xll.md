# Excel XLL

## Install

This is an add-in for 64-bit Excel for Windows only. It is not signed and not published.
It uses double precision (`f64`) through the C static library. It does not support
32-bit Excel, Excel for Mac or Excel on the web.
To build it, read the "Build" section. To load it, read the "Install and unblock" section.

## Which route

Use the [Office.js add-in](excel.md) on the web, Mac and Windows where the host
supports its required Office.js runtimes. It needs an HTTPS web server and wasm.
Use the XLL on Windows desktop without a web server; native calls can be faster
on large sheets. Both routes register the same names, `ORBIT.<ID>`: load only one
route in an Excel session to avoid name collisions.

## Functions

Enter `=ORBIT.<ID>(...)`. All 57 registered functions are listed below (11 more follow in the section on rendezvous); the final
column names the underlying C function (double precision, no `_f32` suffix).
Use one length unit `L` and time unit `t` throughout: `mu` is L^3/t^2, velocity
is L/t, rates are rad/t and angles are radians. No units are converted.
Dimensionless inputs are marked below. All orbital scalar inputs must be finite;
raw vector operations do not check numerical ranges.

Ranges flatten row by row and must contain exactly three numbers for vectors
or six for records. Numeric and integer cells are accepted; missing cells,
text, booleans and incorrect shapes return `#VALUE!`. All array results are
one row, including the three-component vector results. Keep spill cells free
(or select the output row for an array formula on older Excel versions).

Record order and units:

- State: `rx, ry, rz` (L), `vx, vy, vz` (L/t).
- Classical: `p` (L), `e` (dimensionless), `i, raan, argp, nu` (rad).
- Equinoctial: `p` (L), `f, g, h, k` (dimensionless), `l` (rad).
- Delaunay: `big_l, big_g, big_h` (L^2/t), `l, g, h` (rad).
- Lambert: `v1x, v1y, v1z, v2x, v2y, v2z` (L/t).

Enums/selectors are numbers: `direction = 0` prograde, `1` retrograde;
`right_branch = 0` left, `1` right. `revs` is an exact unsigned 32-bit whole
number (0 through 4294967295 for Lambert; 1 through 4294967295 for phasing).
Nonintegral or out-of-range selectors produce `#NUM!`. Input checks follow the
C API's argument order. See [C API](c-api.md) and [specs](../spec/) for domains.

| Excel name | Arguments, in order (units and ranges) | Result | C function |
|---|---|---|---|
| `ORBIT.TRUE_FROM_ECCENTRIC` | `eccentric_anomaly`: Eccentric anomaly in radians; any finite angle; `e`: Dimensionless eccentricity, finite in [0, 1). | True anomaly in radians, preserving the input's turns. | `rm_orbit_true_from_eccentric` |
| `ORBIT.ECCENTRIC_FROM_TRUE` | `true_anomaly`: True anomaly in radians; any finite angle; `e`: Dimensionless eccentricity, finite in [0, 1). | Eccentric anomaly in radians, preserving the input's turns. | `rm_orbit_eccentric_from_true` |
| `ORBIT.MEAN_FROM_ECCENTRIC` | `eccentric_anomaly`: Eccentric anomaly in radians; any finite angle; `e`: Dimensionless eccentricity, finite in [0, 1). | Mean anomaly in radians, without turn reduction. | `rm_orbit_mean_from_eccentric` |
| `ORBIT.TRUE_FROM_HYPERBOLIC` | `hyperbolic_anomaly`: Dimensionless hyperbolic anomaly; any finite value; `e`: Dimensionless eccentricity, finite and greater than 1. | True anomaly in radians between the asymptotes, subject to endpoint rounding. | `rm_orbit_true_from_hyperbolic` |
| `ORBIT.HYPERBOLIC_FROM_TRUE` | `true_anomaly`: Finite radians strictly between -acos(-1/e) and acos(-1/e); `e`: Finite dimensionless eccentricity greater than 1. | Dimensionless hyperbolic anomaly. | `rm_orbit_hyperbolic_from_true` |
| `ORBIT.MEAN_FROM_HYPERBOLIC` | `hyperbolic_anomaly`: Any finite dimensionless hyperbolic anomaly; `e`: Finite dimensionless eccentricity greater than 1. | Dimensionless mean anomaly. | `rm_orbit_mean_from_hyperbolic` |
| `ORBIT.J2_RATES` | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | One row: raan_dot, argp_dot, mean_anomaly_dot, all radians/t. | `rm_orbit_j2_rates` |
| `ORBIT.SUN_SYNCHRONOUS_INCLINATION` | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `raan_dot`: Finite nodal rate in radians/t; either sign; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Inclination in [0, pi] radians. | `rm_orbit_sun_synchronous_inclination` |
| `ORBIT.NODAL_PERIOD` | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Period in t. | `rm_orbit_nodal_period` |
| `ORBIT.APSIDAL_PERIOD` | `a`: Finite and positive, in L; `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Period in t. | `rm_orbit_apsidal_period` |
| `ORBIT.SUN_SYNCHRONOUS_SEMI_MAJOR_AXIS` | `e`: Finite dimensionless eccentricity in [0, 1); `i`: Finite inclination in [0, pi] radians; `raan_dot`: Finite nodal rate in radians/t; either sign; `mu`: Finite and positive, in L^3/t^2; `j2`: Finite dimensionless J2; either sign; `r_eq`: Finite and positive, in L. | Semi-major axis in L. | `rm_orbit_sun_synchronous_semi_major_axis` |
| `ORBIT.ECCENTRIC_FROM_MEAN` | `mean_anomaly`: Any finite mean anomaly in radians; `e`: Finite dimensionless eccentricity in [0, 1). | Eccentric anomaly in radians, preserving turns. | `rm_orbit_eccentric_from_mean` |
| `ORBIT.HYPERBOLIC_FROM_MEAN` | `mean_anomaly`: Any finite dimensionless hyperbolic mean anomaly; `e`: Finite dimensionless eccentricity greater than 1. | Dimensionless hyperbolic anomaly. | `rm_orbit_hyperbolic_from_mean` |
| `ORBIT.TRUE_FROM_PARABOLIC_MEAN` | `mean_anomaly`: Any finite dimensionless Barker mean anomaly. | True anomaly in radians. | `rm_orbit_true_from_parabolic_mean` |
| `ORBIT.PARABOLIC_MEAN_FROM_TRUE` | `true_anomaly`: Finite radians with absolute value below mathematical pi. | Dimensionless Barker mean anomaly. | `rm_orbit_parabolic_mean_from_true` |
| `ORBIT.TRUE_FROM_MEAN` | `mean_anomaly`: Finite; radians for an ellipse, dimensionless for hyperbola or Barker parabola; `e`: Finite nonnegative dimensionless eccentricity. | True anomaly in radians; ellipse preserves turns. | `rm_orbit_true_from_mean` |
| `ORBIT.TIME_OF_FLIGHT` | `p`: Finite positive semi-latus rectum in L; `e`: Finite nonnegative dimensionless eccentricity; `nu1`: Finite radians; strictly between asymptotes for an open conic; `nu2`: Finite radians; strictly between asymptotes for an open conic; `mu`: Finite and positive, in L^3/t^2. | Flight time in t; ellipse in [0, period). | `rm_orbit_time_of_flight` |
| `ORBIT.TRUE_AT_TIME` | `p`: Finite positive semi-latus rectum in L; `e`: Finite nonnegative dimensionless eccentricity; `nu0`: Finite radians; strictly between asymptotes for an open conic; `dt`: Any finite time step in t, including negative; `mu`: Finite and positive, in L^3/t^2. | True anomaly in (-pi, pi] radians. | `rm_orbit_true_at_time` |
| `ORBIT.HOHMANN` | `r1`: Finite and positive, in L; `r2`: Finite and positive, in L; `mu`: Finite and positive, in L^3/t^2. | One row: dv1, dv2 in L/t (signed), tof in t. | `rm_orbit_hohmann` |
| `ORBIT.BIELLIPTIC` | `r1`: Finite and positive, in L; `rb`: Finite positive radius in L, at least max(r1, r2); `r2`: Finite and positive, in L; `mu`: Finite and positive, in L^3/t^2. | One row: dv1, dv2, dv3 in L/t (signed), tof in t. | `rm_orbit_bielliptic` |
| `ORBIT.PLANE_CHANGE` | `v`: Finite nonnegative speed in L/t; `angle`: Finite angle in [0, f64 pi] radians. | Burn magnitude in L/t. | `rm_orbit_plane_change` |
| `ORBIT.COMBINED_PLANE_CHANGE` | `v1`: Finite nonnegative speed in L/t; `v2`: Finite nonnegative speed in L/t; `angle`: Finite angle in [0, f64 pi] radians. | Burn magnitude in L/t. | `rm_orbit_combined_plane_change` |
| `ORBIT.DEPARTURE_DELTA_V` | `r`: Finite and positive, in L; `v_inf`: Finite nonnegative speed in L/t; `mu`: Finite and positive, in L^3/t^2. | Burn magnitude in L/t. | `rm_orbit_departure_delta_v` |
| `ORBIT.PHASING` | `r`: Finite and positive, in L; `phase`: Finite target lead in radians, absolute value below 2 pi; `revs`: Dimensionless whole revolution count in [1, 4294967295]; `mu`: Finite and positive, in L^3/t^2. | One row: dv1, dv2 burn magnitudes in L/t, tof in t. | `rm_orbit_phasing` |
| `ORBIT.RENDEZVOUS_PHASE_ANGLE` | `r1`: Finite and positive, in L; `r2`: Finite and positive, in L; `mu`: Finite and positive, in L^3/t^2. | Target lead in radians, without wrapping. | `rm_orbit_rendezvous_phase_angle` |
| `ORBIT.STUMPFF_C2` | `psi`: Any finite dimensionless value, including zero. | Dimensionless coefficient. | `rm_orbit_stumpff_c2` |
| `ORBIT.STUMPFF_C3` | `psi`: Any finite dimensionless value, including zero. | Dimensionless coefficient. | `rm_orbit_stumpff_c3` |
| `ORBIT.ADD` | `a`: Range of three numbers, row by row; same units and frame as b; no range check; `b`: Range of three numbers, row by row; same units and frame as a; no range check. | One row: x, y, z, in the input units. | `rm_orbit_add` |
| `ORBIT.SUB` | `a`: Range of three numbers, row by row; same units and frame as b; no range check; `b`: Range of three numbers, row by row; same units and frame as a; no range check. | One row: x, y, z, in the input units. | `rm_orbit_sub` |
| `ORBIT.SCALE` | `s`: Scalar in any units; no range check; `a`: Range of three numbers, row by row; any units; no range check. | One row: x, y, z, in the product of the scalar and vector units. | `rm_orbit_scale` |
| `ORBIT.DOT` | `a`: Three numbers, row by row; shared frame; no numerical range check; `b`: Three numbers, row by row; shared frame; no numerical range check. | Product of the input units. | `rm_orbit_dot` |
| `ORBIT.CROSS` | `a`: Three numbers, row by row; shared frame; no numerical range check; `b`: Three numbers, row by row; shared frame; no numerical range check. | One row: x, y, z in the product of input units. | `rm_orbit_cross` |
| `ORBIT.NORM` | `a`: Three numbers, row by row; shared frame; no numerical range check. | Length in the input units. | `rm_orbit_norm` |
| `ORBIT.CLASSICAL_TO_STATE` | `elements`: Six numbers, row by row: p positive in L, e nonnegative dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: rx, ry, rz in L, vx, vy, vz in L/t. | `rm_orbit_classical_to_state` |
| `ORBIT.STATE_TO_CLASSICAL` | `state`: Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians. | `rm_orbit_state_to_classical` |
| `ORBIT.CLASSICAL_TO_DELAUNAY` | `elements`: Six numbers, row by row: p positive in L, e in [0, 1) dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: big_l, big_g, big_h in L^2/t, l, g, h in radians. | `rm_orbit_classical_to_delaunay` |
| `ORBIT.DELAUNAY_TO_CLASSICAL` | `d`: Six finite numbers, row by row: big_l > 0, 0 < big_g <= big_l, abs(big_h) <= big_g in L^2/t; l, g, h in radians; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: p in L, e dimensionless, i, raan, argp, nu in radians. | `rm_orbit_delaunay_to_classical` |
| `ORBIT.FLIGHT_PATH_ANGLE` | `e`: Finite nonnegative dimensionless eccentricity; `nu`: Finite true anomaly in radians; inside asymptotes. | Flight-path angle in radians. | `rm_orbit_flight_path_angle` |
| `ORBIT.RADIUS_AT_TRUE` | `p`: Finite positive length in L; `e`: Finite nonnegative dimensionless eccentricity; `nu`: Finite true anomaly in radians; inside asymptotes. | Radius in L. | `rm_orbit_radius_at_true` |
| `ORBIT.SPEED_AT_TRUE` | `p`: Finite positive length in L; `e`: Finite nonnegative dimensionless eccentricity; `nu`: Finite true anomaly in radians; inside asymptotes; `mu`: Finite positive gravitational parameter in L^3/t^2. | Speed in L/t. | `rm_orbit_speed_at_true` |
| `ORBIT.TRUE_AT_RADIUS` | `p`: Finite positive length in L; `e`: Finite nonnegative dimensionless eccentricity; `r`: Finite positive length in L. | True anomaly in [0, pi] radians; circle or unreachable radius gives an error. | `rm_orbit_true_at_radius` |
| `ORBIT.EQUINOCTIAL_TO_STATE` | `elements`: Six finite numbers, row by row: p positive in L, f, g, h, k dimensionless, l in radians; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: rx, ry, rz in L, vx, vy, vz in L/t. | `rm_orbit_equinoctial_to_state` |
| `ORBIT.STATE_TO_EQUINOCTIAL` | `state`: Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: p in L, f, g, h, k dimensionless, l in [0, 2 pi) radians. | `rm_orbit_state_to_equinoctial` |
| `ORBIT.CLASSICAL_TO_EQUINOCTIAL` | `elements`: Six numbers, row by row: p positive in L, e nonnegative dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite. | One row: p in L, f, g, h, k dimensionless, l in radians without reduction. | `rm_orbit_classical_to_equinoctial` |
| `ORBIT.EQUINOCTIAL_TO_CLASSICAL` | `elements`: Six finite numbers, row by row: p positive in L, f, g, h, k dimensionless, l in radians. | One row: p in L, e dimensionless, i in [0, pi], raan and argp in [0, 2 pi), nu in (-pi, pi], radians. | `rm_orbit_equinoctial_to_classical` |
| `ORBIT.MEAN_LONGITUDE_FROM_TRUE` | `f`: Finite dimensionless e cos(argp + raan); hypot(f, g) < 1; `g`: Finite dimensionless e sin(argp + raan); hypot(f, g) < 1; `true_longitude`: Finite true longitude in radians. | Mean longitude in [0, 2 pi) radians. | `rm_orbit_mean_longitude_from_true` |
| `ORBIT.ECCENTRIC_LONGITUDE_FROM_MEAN` | `f`: Finite dimensionless component; hypot(f, g) < 1; `g`: Finite dimensionless component; hypot(f, g) < 1; `mean_longitude`: Finite mean longitude in radians. | Eccentric longitude in [0, 2 pi) radians. | `rm_orbit_eccentric_longitude_from_mean` |
| `ORBIT.TRUE_LONGITUDE_FROM_MEAN` | `f`: Finite dimensionless component; hypot(f, g) < 1; `g`: Finite dimensionless component; hypot(f, g) < 1; `mean_longitude`: Finite mean longitude in radians. | True longitude in [0, 2 pi) radians. | `rm_orbit_true_longitude_from_mean` |
| `ORBIT.LAMBERT` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `rm_orbit_lambert` |
| `ORBIT.LAMBERT_MULTI` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde; `revs`: Dimensionless whole revolution count in [0, 4294967295]; `right_branch`: Dimensionless selector: 0 smaller root, 1 larger root; either for zero revolutions. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `rm_orbit_lambert_multi` |
| `ORBIT.LAMBERT_IZZO` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `rm_orbit_lambert_izzo` |
| `ORBIT.LAMBERT_IZZO_MULTI` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `tof`: Finite positive flight time in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde; `revs`: Dimensionless whole revolution count in [0, 65535]; `right_branch`: Dimensionless selector: 0 smaller root, 1 larger root; the opposite flag of LAMBERT_MULTI. | One row: v1x, v1y, v1z, v2x, v2y, v2z in L/t. | `rm_orbit_lambert_izzo_multi` |
| `ORBIT.LAMBERT_MIN_ENERGY` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | One row: semi_major_axis in L, tof in t. | `rm_orbit_lambert_min_energy` |
| `ORBIT.LAMBERT_PARABOLIC_TIME` | `r1`: Three finite positions in L, row by row; nonzero; `r2`: Three finite positions in L, row by row; nonzero; `mu`: Finite positive gravitational parameter in L^3/t^2; `direction`: Dimensionless selector: 0 prograde, 1 retrograde. | Flight time in t. | `rm_orbit_lambert_parabolic_time` |
| `ORBIT.UNIVERSAL_ANOMALY` | `r0`: Finite positive length in L; `rv0`: Finite position dot velocity in L^2/t; `alpha`: Finite reciprocal semi-major axis in 1/L; `dt`: Finite signed time step in t; `mu`: Finite positive gravitational parameter in L^3/t^2. | Universal anomaly in sqrt(L). | `rm_orbit_universal_anomaly` |
| `ORBIT.PROPAGATE` | `state`: Six finite numbers, row by row: rx, ry, rz in L (nonzero position), vx, vy, vz in L/t; `dt`: Finite signed time step in t; `mu`: Finite positive gravitational parameter in L^3/t^2. | One row: rx, ry, rz in L, vx, vy, vz in L/t. | `rm_orbit_propagate` |
| `ORBIT.PROPAGATE_J2_SECULAR` | `elements`: Six numbers, row by row: p positive in L, e in [0, 1) dimensionless, i in [0, pi] radians, raan, argp, nu in radians; all finite; `dt`: Finite signed time step in t; `mu`: Finite positive gravitational parameter in L^3/t^2; `j2`: Finite dimensionless J2 of either sign; `r_eq`: Finite positive length in L. | One row: p in L, e dimensionless, i, raan, argp, nu in radians; node/periapsis in [0, 2 pi), nu in (-pi, pi]. | `rm_orbit_propagate_j2_secular` |
| `ORBIT.TLE_CHECKSUM` | `line`: Text of one TLE line; digits add their value, each minus adds 1, other characters add 0. | Check digit from 0 to 9, dimensionless. | `rm_orbit_tle_checksum` |
| `ORBIT.PARSE_TLE` | `line1`: Text, the 69-character TLE line 1; `line2`: Text, the 69-character TLE line 2. | One row of 17 cells: satnum, class (text), designator (text), epoch_year, epoch_day, ndot, nddot, bstar, ephemeris_type, element_number, inclination, raan, eccentricity, arg_perigee, mean_anomaly in degrees, mean_motion in rev/day, rev_number. Bad text gives `#NUM!`. | `rm_orbit_parse_tle` |

## Rendezvous, low thrust and ground tracks

These 11 functions are also registered. Use one length unit `L` and one time unit `t`. The frame of the rendezvous functions has `x` away from the planet, `y` along the track and `z` normal to the orbit. A state is one range of six cells: `x, y, z, vx, vy, vz`. The XLL has no `float` forms, so each row is for `double` only.

| Excel name | Arguments, in order (units and ranges) | Result | C function |
|---|---|---|---|
| `ORBIT.CW_STATE_TRANSITION` | `n`: Mean motion of the target in rad/t, finite and greater than zero; `t`: Finite time in t, may be negative. | A 6 by 6 matrix, row by row; it moves a relative state forward by `t`. | `rm_orbit_cw_state_transition` |
| `ORBIT.CW_PROPAGATE` | `state`: Six finite numbers, `x, y, z` in L, `vx, vy, vz` in L/t; `n`: Mean motion in rad/t, greater than zero; `t`: Finite time in t. | One row: position in L, velocity in L/t at time `t`. | `rm_orbit_cw_propagate` |
| `ORBIT.CW_TWO_IMPULSE` | `state`: Six finite numbers, `x, y, z` in L, `vx, vy, vz` in L/t; `n`: Mean motion in rad/t, greater than zero; `tof`: Time of flight in t, greater than zero. | One row: first burn dv1 (3 cells), second burn dv2 (3 cells), in L/t. `#NUM!` when `n tof` is a singular value. | `rm_orbit_cw_two_impulse` |
| `ORBIT.HILL_DRIFT_PER_ORBIT` | `da`: Finite difference of the semi-major axis in L. | Along-track drift in L for each orbit. | `rm_orbit_hill_drift_per_orbit` |
| `ORBIT.HILL_DRIFT_RATE` | `n`: Mean motion in rad/t, greater than zero; `da`: Finite difference of the semi-major axis in L. | Along-track drift in L/t. | `rm_orbit_hill_drift_rate` |
| `ORBIT.EDELBAUM_DELTA_V` | `v0`: Start circular speed in L/t, greater than zero; `vf`: End circular speed in L/t, greater than zero; `di`: Inclination change in rad, from 0 to 2. | Total speed change in L/t of the low-thrust transfer. | `rm_orbit_edelbaum_delta_v` |
| `ORBIT.EDELBAUM_START_YAW` | `v0`: Start circular speed in L/t, greater than zero; `vf`: End circular speed in L/t, greater than zero; `di`: Inclination change in rad, from 0 to 2. | Thrust yaw angle at the start, in rad. | `rm_orbit_edelbaum_start_yaw` |
| `ORBIT.CONSTANT_ACCELERATION_TIME` | `dv`: Finite speed change in L/t, at least zero; `a`: Acceleration in L/t^2, greater than zero. | Burn time in t. | `rm_orbit_constant_acceleration_time` |
| `ORBIT.OBERTH_EXCESS_SPEED` | `v_inf`: Speed far away in L/t, at least zero; `dv`: Finite burn along the velocity in L/t, negative for braking; `rp`: Periapsis radius in L, greater than zero; `mu`: Gravitational parameter in L^3/t^2, greater than zero. | Excess speed in L/t after the burn. `#NUM!` when the orbit stays bound. | `rm_orbit_oberth_excess_speed` |
| `ORBIT.GROUND_TRACK_SHIFT` | `period`: Orbit period in t, greater than zero; `omega`: Finite rotation rate of the planet in rad/t. | Shift of the track at the equator in rad for each orbit. | `rm_orbit_ground_track_shift` |
| `ORBIT.REPEAT_GROUND_TRACK_SEMI_MAJOR_AXIS` | `revs`: Whole number of orbits, 1 or more; `days`: Whole number of planet days, 1 or more; `omega`: Rotation rate in rad/t, greater than zero; `mu`: Gravitational parameter in L^3/t^2. | Semi-major axis in L of a track that repeats. `#NUM!` for a number that is not whole. | `rm_orbit_repeat_ground_track_semi_major_axis` |

Each input that is not allowed gives `#NUM!`. A state range that does not hold six numbers gives `#VALUE!`. Example:

```excel
=ORBIT.HILL_DRIFT_RATE(0.00113,10)
=ORBIT.EDELBAUM_DELTA_V(7.5,7.3,0.1)
=ORBIT.HILL_DRIFT_RATE(-1,10)
```

<!-- expected output of the XLL relative example -->
```text
ORBIT.HILL_DRIFT_RATE(0.00113,10) = -0.01695
ORBIT.EDELBAUM_DELTA_V(7.5,7.3,0.1) = 1.17818789029
ORBIT.HILL_DRIFT_RATE(-1,10) = #NUM!
```

## Functions the add-in does not offer

`sgp4_init` is not offered. It returns an initialized model (an opaque
struct, `rm_orbit_sgp4`), and one Excel cell cannot hold that value. A cell
function that re-runs the init on each call would be a different function
(`sgp4_propagate` with TLE text), which is not part of this row.
`ORBIT.PARSE_TLE` and `ORBIT.TLE_CHECKSUM` are present.

## Uncertainty

Existing formulas do not change. A formula that you wrote before keeps its name, arguments and result.

Beside each function there is a function with `_U` at the end. The arguments are the inputs in the same order, then one standard deviation for each input in the same order. The same name cannot work, because a cell holds one number and the uncertain result is a row of cells.

```excel
=ORBIT.TRUE_FROM_ECCENTRIC(0.25,0.5)
=ORBIT.TRUE_FROM_ECCENTRIC_U(0.25,0.5,0.01,0.02)
```

The `_U` formula gives a row: value, std_dev, note. The note is empty or holds the near_limit warning. An output that is not available has `#N/A` in the first two cells and the reason in the note cell. An empty standard deviation cell counts as 0. A refused call gives `#NUM!`.

## Errors

| Condition | Excel result |
|---|---|
| Core invalid input or no finite value | `#NUM!` |
| Invalid numeric enum, branch or revolution count | `#NUM!` |
| Malformed/non-numeric range or failed range coercion | `#VALUE!` |
| Solver nonconvergence, null pointer, panic or other C failure | `#VALUE!` |

The XLL exposes the cell error, without the C detail struct or an error message.
For argument-level diagnosis use the [C API error details](c-api.md#caller-owned-error-details).

## Build

Run from the repository root with Rust's `x86_64-pc-windows-gnu` target,
`x86_64-w64-mingw32-gcc` (mingw-w64), and Wine installed. Install the
host tools separately.

The static library command and native linker-library discovery are:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-orbit-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-orbit-capi --lib --crate-type staticlib -- --print native-static-libs
```

`excel-xll/src/xll.c` is linked as a shared library against
`target/x86_64-pc-windows-gnu/release/libricemath_orbit_capi.a` and the reported
native libraries. The output is `target/xll/ricemath_orbit.xll`.
There is no signing step or certificate placeholder in the build.

## Install and unblock

Do these steps by hand on your computer:

1. Copy `target/xll/ricemath_orbit.xll` to a trusted folder on the Windows host.
   If mingw links its runtime dynamically, place the matching runtime DLLs
   (such as `libgcc_s_seh-1.dll` and `libwinpthread-1.dll`) beside the XLL.
   Keep the file there after loading it. Check that Excel is the 64-bit edition.
2. The add-in is never code-signed. For a downloaded file, right-click the XLL,
   choose **Properties**, tick **Unblock**, then choose **Apply** and **OK**
   before adding it to Excel. If Unblock is absent, the file may already be
   unblocked. Unblock only the copy whose origin you trust.
3. In Excel choose **File > Options > Add-ins > Excel Add-ins > Browse**
   (use **Manage: Excel Add-ins > Go** to reach Browse), select the XLL and
   enable its checkbox. Unload the Office.js route first if it is loaded.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Review the
   file's origin before accepting a warning. If organizational policy blocks
   unsigned add-ins, ask the administrator; this project supplies no certificate.
5. Enter `=ORBIT.STUMPFF_C2(0)` to check loading; the result is `0.5`.

## The declarations

`excel-xll/src/xll_abi.h` contains the project's own interface text for the
public reference's Excel C API layout and constants. It contains no Microsoft SDK file;
none is in the tree or fetched by the build. These declarations carry the project's
MIT OR Apache-2.0 licence, not an imported SDK licence. No SDK licence grant is
claimed. This document adds no external source citation or claim of reading one.

Compile-time size checks pin the Win64 layout: `XCHAR` is 2 bytes, `XLOPER12`
is 32 bytes and its `xltype` field starts at byte 24. The value union occupies
24 bytes with 8-byte alignment. Registration and callback tests exercise that
layout under Wine. This boundary is deliberately limited to 64-bit Windows.

## Example

The harness invokes three exported UDFs from anomaly, Stumpff and maneuver modules
and one invalid-input case. In Excel prefix each call with `=`. Length and time
use consistent normalized units. Numbers print with `%.12g` (12 significant digits,
without trailing zero padding). The block contains only the four example lines;
the harness also prints fixture replay and registration summaries.

<!-- expected output of the XLL harness example -->
```text
ORBIT.TRUE_FROM_ECCENTRIC(0.25,0.5) = 0.428598352253
ORBIT.STUMPFF_C2(1) = 0.459697694132
ORBIT.COMBINED_PLANE_CHANGE(1,2,0.5) = 1.2205202794
ORBIT.TRUE_FROM_ECCENTRIC(0.25,-1) = #NUM!
```

## Technical notes

### Build and gate

The gate builds with two jobs and uses offline, locked Cargo:

```sh
nice -n 10 tools/gate.sh
```

Its four XLL steps build the C static library for Windows, cross-build the XLL
and harness, run clang-tidy and cppcheck, then run the harness under Wine.
The harness is `target/xll/harness.exe`. Missing optional tools or target cause explicit
`SKIPPED` messages; a skipped XLL step is not validation of the Windows binding.
A complete successful gate ends with `GATE GREEN`.
The gate links the harness against the same static library.

### Lint and tests

The gate compiles both XLL and harness with GCC flags:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
-Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
-Icapi/include -Iexcel-xll/src
```

clang-tidy uses `excel-xll/.clang-tidy`, all configured warnings as errors,
`--target=x86_64-w64-mingw32 -std=c11` and the mingw system include directory.
cppcheck uses `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11 -D_WIN64` and the same project includes.
Both inspect `xll.c` and `harness.c`; the harness includes `replay.h` and `docs.h`
so the existing build and lint commands cover them too.

Allowed exception syntax is `// NOLINT(<check>): <reason>` for clang-tidy or
`// cppcheck-suppress <id> ; <reason>` for cppcheck. Keep exceptions local and justified.

The Wine prefix is `target/xll/wine`. From the repository root, the gate runs:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-orbit-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_orbit.xll target/xll/fixture_results.tsv tests/fixtures
```

The DLL overrides disable `mscoree` and `mshtml`. The harness supplies the Excel
callback, verifies all 57 registrations and signatures, replays fixture results
through exported UDFs with equal f64 bits, and checks malformed ranges and counts.
It does not read logfiles. `docs.h` checks every registered Excel id has one table
row, required install/declaration statements, and the example below. A changed
example line fails with its document line number and the expected and actual text;
missing/extra output lines and duplicate/missing markers fail as well.

The Wine harness checks ABI calls and registration; it does not install Excel
or prove Excel's security-policy, trust-folder or interactive loading behavior.
