# ricemath-orbit

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orbit/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orbit/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orbit/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-orbit/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-orbit/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orbit/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-orbit/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-orbit/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-orbit/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-orbit/blob/main/cobol/README.md)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

- `no_std`: the crate works without the standard library.
- No allocation: the library allocates nothing. It uses `libm` for transcendental math.
- No unsafe code in the Rust crate.
- `f32` and `f64` through the sealed `Float` trait.
- Every public function returns a `Result` (the vector helpers and `Float` methods return values directly).

The [native Ada 2022 port](docs/ada.md) supports `Float` and `Long_Float`.

## Install

For Perl, install `Math::RiceMath::Orbit` with `cpanm Math::RiceMath::Orbit`. See the
[Perl install guide](docs/perl.md) for the C library requirements.

Add the crate with this command:

```sh
cargo add ricemath-orbit
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-orbit = "0.1"
```

- Versions: release 0.1.2 is the newest on crates.io. Use Rust 1.85 or later (edition 2024).
- Platforms: the crate is plain Rust with no system calls. It builds for each target that Rust supports.
- `no_std`: use `ricemath-orbit = { version = "0.1", default-features = false }`. The crate then needs no standard library and no allocator.

Import a function from its module, or from the crate root for the 28 root functions. For example:

```rust
use ricemath_orbit::propagate;
use ricemath_orbit::kepler::time_of_flight;
```

[Worked examples](docs/pages/examples.md) show common orbit calculations in Rust and Python.

## Quick start

This program propagates a circular orbit by a quarter period. Length, time and `mu` use normalized units.
The example returns `Result<(), ricemath_orbit::Error>`, so `?` sends errors to the caller.

```rust
use ricemath_orbit::{Error, State, propagate};
// A circular orbit with radius 1 and mu = 1 has period 2 pi.
let initial = State {
    r: [1.0_f64, 0.0, 0.0],
    v: [0.0, 1.0, 0.0],
};
let next = propagate(initial, core::f64::consts::FRAC_PI_2, 1.0)?;
assert!(next.r[0].abs() <= 128.0 * f64::EPSILON);
assert!((next.r[1] - 1.0).abs() <= 128.0 * f64::EPSILON);
Ok::<(), Error>(())
```

This program shows an error. An ellipse needs an eccentricity below 1, so the call fails.

```rust
use ricemath_orbit::{Error, kepler::eccentric_from_mean};
// An eccentricity of 1.5 is not valid for an ellipse.
let result = eccentric_from_mean(1.0_f64, 1.5);
assert!(matches!(result, Err(Error::InvalidInput { name: "e", .. })));
if let Err(error) = result {
    println!("{error}");
}
```

Printed result:

```text
invalid input e: must be finite, at least 0 and less than 1
```

## Functions

Use one length unit `L` and one time unit `t` for all inputs. `mu` is the gravitational parameter in `L^3/t^2`.
For example, with km and s, `mu` is in km³/s² and velocities are in km/s.
All angles are in radians. Eccentricity `e`, hyperbolic anomaly `H`, hyperbolic mean anomaly
and parabolic mean anomaly are dimensionless. Elliptic `E`, elliptic `M` and true anomaly `nu`
are angles. The library does no unit conversion.

`State` contains position `r` in `L` and velocity `v` in `L/t`.
`Classical` contains semi-latus rectum `p` in `L`, dimensionless `e`, and angles `i`, `raan`,
`argp`, `nu` in rad. `Equinoctial` contains `p` in `L`, dimensionless `f`, `g`, `h`, `k`,
and true longitude `l` in rad.

To choose a calculation, read the [guide index and question-to-function map](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/index.md).
The [plain-language function guide](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/functions.md) gives the same text for each function in one page.

The table is the index of the 28 functions that [the crate root](https://github.com/ricemath/ricemath-orbit/blob/main/src/lib.rs) exports. Each name links to its section.

- [`true_from_eccentric`](#true_from_eccentric): returns `nu` (rad); inputs `E` (rad), `e` (dimensionless). Ellipse; keeps turns.
- [`eccentric_from_true`](#eccentric_from_true): returns `E` (rad); inputs `nu` (rad), `e` (dimensionless). Ellipse; keeps turns.
- [`mean_from_eccentric`](#mean_from_eccentric): returns `M` (rad); inputs `E` (rad), `e` (dimensionless). Stable form of Kepler's equation.
- [`true_from_hyperbolic`](#true_from_hyperbolic): returns `nu` (rad); inputs `H`, `e` (dimensionless). Hyperbolic half-angle map.
- [`hyperbolic_from_true`](#hyperbolic_from_true): returns `H` (dimensionless); inputs `nu` (rad), `e` (dimensionless). Requires a point inside the asymptotes.
- [`mean_from_hyperbolic`](#mean_from_hyperbolic): returns `M` (dimensionless); inputs `H`, `e` (dimensionless). Hyperbolic Kepler equation.
- [`classical_to_state`](#classical_to_state): returns `State` (`L`, `L/t`); inputs `Classical` (units above), `mu` (`L^3/t^2`). Semi-latus rectum allows every conic.
- [`state_to_classical`](#state_to_classical): returns `Classical` (units above); inputs `State` (`L`, `L/t`), `mu` (`L^3/t^2`). Radial motion has no element set.
- [`classical_to_equinoctial`](#classical_to_equinoctial): returns `Equinoctial` (units above); inputs `Classical` (units above). True longitude keeps turns.
- [`equinoctial_to_classical`](#equinoctial_to_classical): returns `Classical` (units above); inputs `Equinoctial` (units above). Returns principal angular ranges.
- [`equinoctial_to_state`](#equinoctial_to_state): returns `State` (`L`, `L/t`); inputs `Equinoctial` (units above), `mu` (`L^3/t^2`). Requires positive conic radius.
- [`state_to_equinoctial`](#state_to_equinoctial): returns `Equinoctial` (units above); inputs `State` (`L`, `L/t`), `mu` (`L^3/t^2`). Singular for radial motion or inclination pi.
- [`j2_rates`](#j2_rates): returns Node, periapsis, mean-anomaly rates (rad/t); inputs `a`, `r_eq` (`L`), `e`, `j2` (dimensionless), `i` (rad), `mu` (`L^3/t^2`). First-order J2; mean-anomaly rate includes mean motion.
- [`sun_synchronous_inclination`](#sun_synchronous_inclination): returns Inclination (rad); inputs `a`, `r_eq` (`L`), `e`, `j2` (dimensionless), `raan_dot` (rad/t), `mu` (`L^3/t^2`). Caller supplies desired node rate.
- [`eccentric_from_mean`](#eccentric_from_mean): returns `E` (rad); inputs `M` (rad), `e` (dimensionless). Elliptic Kepler equation; safeguarded Newton steps.
- [`hyperbolic_from_mean`](#hyperbolic_from_mean): returns `H` (dimensionless); inputs `M`, `e` (dimensionless). Hyperbolic Kepler equation; safeguarded Newton steps.
- [`true_from_parabolic_mean`](#true_from_parabolic_mean): returns `nu` (rad); inputs Parabolic `M` (dimensionless). Solves Barker's equation.
- [`parabolic_mean_from_true`](#parabolic_mean_from_true): returns Parabolic `M` (dimensionless); inputs `nu` (rad). Barker map: `D + D^3/3`, `D = tan(nu/2)`.
- [`true_from_mean`](#true_from_mean): returns `nu` (rad); inputs `M` (rad for ellipse, dimensionless otherwise), `e` (dimensionless). Selects the conic; `e = 1` uses Barker's equation.
- [`lambert`](#lambert): returns Endpoint velocities `v1`, `v2` (`L/t`); inputs `r1`, `r2` (`L`), `tof` (`t`), `mu` (`L^3/t^2`), `Direction`. Universal variables; no full revolution.
- [`hohmann`](#hohmann): returns Signed `dv1`, `dv2` (`L/t`), `tof` (`t`); inputs Circular radii `r1`, `r2` (`L`), `mu` (`L^3/t^2`). Coplanar circular orbits; inward burns are negative.
- [`bielliptic`](#bielliptic): returns Signed `dv1`, `dv2`, `dv3` (`L/t`), `tof` (`t`); inputs `r1`, `rb`, `r2` (`L`), `mu` (`L^3/t^2`). Intermediate apoapsis `rb` must reach both radii.
- [`plane_change`](#plane_change): returns Delta-v magnitude (`L/t`); inputs Speed `v` (`L/t`), `angle` (rad). Equal speeds before and after.
- [`combined_plane_change`](#combined_plane_change): returns Delta-v magnitude (`L/t`); inputs Speeds `v1`, `v2` (`L/t`), `angle` (rad). Changes speed and plane together.
- [`universal_anomaly`](#universal_anomaly): returns `chi` (`sqrt(L)`); inputs `r0` (`L`), `rv0 = r·v` (`L^2/t`), `alpha` (`1/L`), `dt` (`t`), `mu` (`L^3/t^2`). `alpha = 2/r0 - v^2/mu`; all conics.
- [`propagate`](#propagate): returns `State` (`L`, `L/t`); inputs `State` (`L`, `L/t`), `dt` (`t`), `mu` (`L^3/t^2`). Universal-variable f and g propagation; negative steps allowed.
- [`sgp4_init`](#sgp4_init): prepares a near-Earth satellite model from a `Tle`; recovered period below 225 minutes; WGS-72 default or WGS-84.
- [`sgp4_propagate`](#sgp4_propagate): returns TEME position (km) and velocity (km/s) at minutes from the TLE epoch. Deep-space SDP4 is unsupported.
- [`stumpff_c2`](#stumpff_c2): returns `c2` (dimensionless); inputs `psi = alpha chi^2` (dimensionless). Series near zero; `c2(0) = 1/2`.
- [`stumpff_c3`](#stumpff_c3): returns `c3` (dimensionless); inputs `psi = alpha chi^2` (dimensionless). Series near zero; `c3(0) = 1/6`.

These functions are in modules and have a section below: [`time_of_flight`](#time_of_flight), [`true_at_time`](#true_at_time), [`propagate_j2_secular`](#propagate_j2_secular), [`classical_to_delaunay`](#classical_to_delaunay), [`delaunay_to_classical`](#delaunay_to_classical), [`flight_path_angle`](#flight_path_angle), [`radius_at_true`](#radius_at_true), [`speed_at_true`](#speed_at_true), [`true_at_radius`](#true_at_radius), [`mean_longitude_from_true`](#mean_longitude_from_true), [`eccentric_longitude_from_mean`](#eccentric_longitude_from_mean), [`true_longitude_from_mean`](#true_longitude_from_mean), [`lambert_multi`](#lambert_multi), [`lambert_izzo`](#lambert_izzo), [`lambert_izzo_multi`](#lambert_izzo_multi), [`lambert_min_energy`](#lambert_min_energy), [`lambert_parabolic_time`](#lambert_parabolic_time), [`departure_delta_v`](#departure_delta_v), [`phasing`](#phasing), [`rendezvous_phase_angle`](#rendezvous_phase_angle), [`nodal_period`](#nodal_period), [`apsidal_period`](#apsidal_period), [`sun_synchronous_semi_major_axis`](#sun_synchronous_semi_major_axis), [`add`](#add), [`sub`](#sub), [`scale`](#scale), [`dot`](#dot), [`cross`](#cross), [`norm`](#norm), [`to_f64`](#to_f64), [`abs`](#abs), [`min`](#min), [`max`](#max), [`copysign`](#copysign), [`round`](#round), [`sqrt`](#sqrt), [`cbrt`](#cbrt), [`hypot`](#hypot), [`exp`](#exp), [`exp_m1`](#exp_m1), [`ln`](#ln), [`ln_1p`](#ln_1p), [`sin`](#sin), [`cos`](#cos), [`tan`](#tan), [`asin`](#asin), [`acos`](#acos), [`atan`](#atan), [`atan2`](#atan2), [`sinh`](#sinh), [`cosh`](#cosh), [`tanh`](#tanh), [`asinh`](#asinh), [`atanh`](#atanh), [`is_nan`](#is_nan), [`is_finite`](#is_finite).

### `true_from_eccentric`

- **In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

- **Call:**

```rust
pub fn true_from_eccentric<T: Float>(
    eccentric_anomaly: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

- `eccentric_anomaly` (type `T`, unit rad): Eccentric anomaly in rad. Limits: Any finite value.
- `e` (type `T`, unit [0, 1)): Dimensionless eccentricity. Limits: Finite in `[0, 1)`.

- **Result:** True anomaly in rad, with full turns retained. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::anomaly::true_from_eccentric;
let result = true_from_eccentric(1.0_f64, 0.5)?;
println!("{result:?}");
```

Printed result:

```text
1.515548152879973
```

- **Method:** Uses a half-angle correction that stays accurate near a parabola.

### `eccentric_from_true`

- **In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

- **Call:**

```rust
pub fn eccentric_from_true<T: Float>(
    true_anomaly: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

- `true_anomaly` (type `T`, unit rad): True anomaly in rad. Limits: Any finite value.
- `e` (type `T`, unit [0, 1)): Dimensionless eccentricity. Limits: Finite in `[0, 1)`.

- **Result:** Eccentric anomaly in rad, with full turns retained. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::anomaly::eccentric_from_true;
let result = eccentric_from_true(1.0_f64, 0.5)?;
println!("{result:?}");
```

Printed result:

```text
0.6110637027332448
```

- **Method:** Uses the inverse half-angle correction.

### `mean_from_eccentric`

- **In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

- **Call:**

```rust
pub fn mean_from_eccentric<T: Float>(
    eccentric_anomaly: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

- `eccentric_anomaly` (type `T`, unit rad): Eccentric anomaly in rad. Limits: Any finite value.
- `e` (type `T`, unit [0, 1)): Dimensionless eccentricity. Limits: Finite in `[0, 1)`.

- **Result:** Elliptic mean anomaly in rad, with full turns retained. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::anomaly::mean_from_eccentric;
let result = mean_from_eccentric(1.0_f64, 0.5)?;
println!("{result:?}");
```

Printed result:

```text
0.5792645075960517
```

- **Method:** Evaluates Kepler's equation with a series near zero.

### `true_from_hyperbolic`

- **In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

- **Call:**

```rust
pub fn true_from_hyperbolic<T: Float>(
    hyperbolic_anomaly: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

- `hyperbolic_anomaly` (type `T`, unit dimensionless): Dimensionless hyperbolic anomaly. Limits: Any finite value.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and greater than one.

- **Result:** True anomaly in rad. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::anomaly::true_from_hyperbolic;
let result = true_from_hyperbolic(1.0_f64, 1.5)?;
println!("{result:?}");
```

Printed result:

```text
1.6035725800359886
```

- **Method:** Uses hyperbolic half-angle functions.

### `hyperbolic_from_true`

- **In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

- **Call:**

```rust
pub fn hyperbolic_from_true<T: Float>(
    true_anomaly: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

- `true_anomaly` (type `T`, unit rad): True anomaly. Limits: It must lie strictly between the hyperbola's asymptotes in rad; any finite value.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and greater than one.

- **Result:** Dimensionless hyperbolic anomaly. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::anomaly::hyperbolic_from_true;
let result = hyperbolic_from_true(1.0_f64, 1.5)?;
println!("{result:?}");
```

Printed result:

```text
0.49871349586141556
```

- **Method:** Uses the inverse hyperbolic half-angle relation.

### `mean_from_hyperbolic`

- **In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

- **Call:**

```rust
pub fn mean_from_hyperbolic<T: Float>(
    hyperbolic_anomaly: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

- `hyperbolic_anomaly` (type `T`, unit dimensionless): Dimensionless hyperbolic anomaly. Limits: Any finite value.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and greater than one.

- **Result:** Dimensionless hyperbolic mean anomaly. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::anomaly::mean_from_hyperbolic;
let result = mean_from_hyperbolic(1.0_f64, 1.5)?;
println!("{result:?}");
```

Printed result:

```text
0.7628017904657022
```

- **Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

### `eccentric_from_mean`

- **In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

- **Call:**

```rust
pub fn eccentric_from_mean<T: Float>(
    mean_anomaly: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

- `mean_anomaly` (type `T`, unit rad): Elliptic mean anomaly in rad. Limits: Any finite value.
- `e` (type `T`, unit [0, 1)): Dimensionless eccentricity. Limits: Finite in `[0, 1)`.

- **Result:** Eccentric anomaly in rad, with full turns retained. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::kepler::eccentric_from_mean;
let result = eccentric_from_mean(1.0_f64, 0.5)?;
println!("{result:?}");
```

Printed result:

```text
1.4987011335178484
```

- **Method:** Solves Kepler's equation with bounded Newton steps.

### `hyperbolic_from_mean`

- **In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

- **Call:**

```rust
pub fn hyperbolic_from_mean<T: Float>(
    mean_anomaly: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

- `mean_anomaly` (type `T`, unit dimensionless): Dimensionless hyperbolic mean anomaly. Limits: Any finite value.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and greater than one.

- **Result:** Dimensionless hyperbolic anomaly. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::kepler::hyperbolic_from_mean;
let result = hyperbolic_from_mean(1.0_f64, 1.5)?;
println!("{result:?}");
```

Printed result:

```text
1.1616354445046073
```

- **Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.

### `true_from_parabolic_mean`

- **In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

- **Call:**

```rust
pub fn true_from_parabolic_mean<T: Float>(
    mean_anomaly: T,
) -> Result<T, Error>
```

- **Inputs:**

- `mean_anomaly` (type `T`, unit dimensionless): Dimensionless parabolic mean anomaly from Barker's equation. Limits: Any finite value.

- **Result:** True anomaly in rad. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::kepler::true_from_parabolic_mean;
let result = true_from_parabolic_mean(1.0_f64)?;
println!("{result:?}");
```

Printed result:

```text
1.3709196210464487
```

- **Method:** Solves Barker's cubic relation with inverse hyperbolic functions.

### `parabolic_mean_from_true`

- **In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

- **Call:**

```rust
pub fn parabolic_mean_from_true<T: Float>(
    true_anomaly: T,
) -> Result<T, Error>
```

- **Inputs:**

- `true_anomaly` (type `T`, unit rad): True anomaly, with magnitude less than mathematical pi in rad. Limits: Any finite value.

- **Result:** Dimensionless parabolic mean anomaly. The Rust type is `Result<T, Error>`.

- **Errors:** The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::kepler::parabolic_mean_from_true;
let result = parabolic_mean_from_true(1.0_f64)?;
println!("{result:?}");
```

Printed result:

```text
0.6006498288743455
```

- **Method:** Evaluates Barker's equation from the tangent of half the angle.

### `true_from_mean`

- **In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

- **Call:**

```rust
pub fn true_from_mean<T: Float>(
    mean_anomaly: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

- `mean_anomaly` (type `T`, unit dimensionless): Finite mean anomaly. Limits: Rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or barker's parabolic mean anomaly for a parabola.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and at least zero.

- **Result:** True anomaly in rad; full turns are retained for an ellipse. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::kepler::true_from_mean;
let result = true_from_mean(1.0_f64, 0.5)?;
println!("{result:?}");
```

Printed result:

```text
2.030806214849156
```

- **Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

### `time_of_flight`

- **In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

- **Call:**

```rust
pub fn time_of_flight<T: Float>(
    p: T,
    e: T,
    nu1: T,
    nu2: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

- `p` (type `T`, unit L): Semi-latus rectum in `L`. Limits: Finite and greater than zero.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and at least zero.
- `nu1` (type `T`, unit rad): Starting true anomaly in rad. Limits: Any finite value.
- `nu2` (type `T`, unit rad): Ending true anomaly in rad. Limits: Any finite value.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** Time in `t`; in `[0, period)` for an ellipse, and signed for an open path. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::kepler::time_of_flight;
let mu = 398_600.441_8_f64;
let result = time_of_flight(7200.0_f64, 0.1, 0.0, 1.0, mu)?;
println!("{result:?}");
```

Printed result:

```text
823.6999092798462
```

- **Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

### `true_at_time`

- **In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

- **Call:**

```rust
pub fn true_at_time<T: Float>(
    p: T,
    e: T,
    nu0: T,
    dt: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

- `p` (type `T`, unit L): Semi-latus rectum in `L`. Limits: Finite and greater than zero.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and at least zero.
- `nu0` (type `T`, unit rad): Starting true anomaly in rad. Limits: Any finite value.
- `dt` (type `T`, unit t): Time step in `t`. Limits: Finite, with either sign or zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** True anomaly in `(-pi, pi]` rad. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::kepler::true_at_time;
let mu = 398_600.441_8_f64;
let result = true_at_time(7200.0_f64, 0.1, 0.0, 600.0, mu)?;
println!("{result:?}");
```

Printed result:

```text
0.7381318230061061
```

- **Method:** Advances mean anomaly with time and solves for true anomaly.

### `universal_anomaly`

- **In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

- **Call:**

```rust
pub fn universal_anomaly<T: Float>(
    r0: T,
    rv0: T,
    alpha: T,
    dt: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

- `r0` (type `T`, unit L): Starting radius in `L`. Limits: Finite and greater than zero.
- `rv0` (type `T`, unit L^2/t): Starting position dot velocity in `L^2/t`. Limits: Any finite value.
- `alpha` (type `T`, unit 1/L): Reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu`. Limits: Any finite value.
- `dt` (type `T`, unit t): Time step in `t`. Limits: Finite, with either sign or zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** Universal anomaly `chi` in `sqrt(L)`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::propagate::universal_anomaly;
let mu = 398_600.441_8_f64;
let r0 = 7000.0_f64;
let alpha = 2.0 / r0 - 7.5 * 7.5 / mu;
let result = universal_anomaly(r0, 0.0, alpha, 600.0, mu)?;
println!("{result:?}");
```

Printed result:

```text
54.16061671412601
```

- **Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.

### `propagate`

- **In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

- **Call:**

```rust
pub fn propagate<T: Float>(
    state: State<T>,
    dt: T,
    mu: T,
) -> Result<State<T>, Error>
```

- **Inputs:**

- `state` (type `State<T>`, unit -): State input, with the fields and limits above.
- `dt` (type `T`, unit t): Time step in `t`. Limits: Finite, with either sign or zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** A state with position in `L` and velocity in `L/t`, in the input frame. The Rust type is `Result<State<T>, Error>`.

- **Errors:** An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

The struct or enum `State` first appears here. Its fields:

- `r` (type `[T; 3]`, unit L): Position vector. Limits: Three finite parts; not all zero when used as input.
- `v` (type `[T; 3]`, unit L/t): Velocity vector. Limits: Three finite parts.

- **Example:**

```rust
use ricemath_orbit::State;
use ricemath_orbit::propagate::propagate;
let state = State {
    r: [7000.0_f64, 0.0, 0.0],
    v: [0.0, 7.5, 0.0],
};
let mu = 398_600.441_8_f64;
let result = propagate(state, 600.0, mu)?;
println!("{result:?}");
```

Printed result:

```text
State { r: [5584.427921162198, 4192.052298881907, 0.0], v: [-4.558029758313239, 5.9795741559757465, 0.0] }
```

- **Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.

### `propagate_j2_secular`

- **In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

- **Call:**

```rust
pub fn propagate_j2_secular<T: Float>(
    elements: Classical<T>,
    dt: T,
    mu: T,
    j2: T,
    r_eq: T,
) -> Result<Classical<T>, Error>
```

- **Inputs:**

- `elements` (type `Classical<T>`, unit -): Elliptic classical input, with the fields and limits above.
- `dt` (type `T`, unit t): Time step in `t`. Limits: Finite, with either sign or zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `j2` (type `T`, unit dimensionless): Dimensionless bulge coefficient. Limits: Any finite value.
- `r_eq` (type `T`, unit L): Central body equatorial radius in `L`. Limits: Finite and greater than zero.

- **Result:** Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad. The Rust type is `Result<Classical<T>, Error>`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

The struct or enum `Classical` first appears here. Its fields:

- `p` (type `T`, unit L): Semi-latus rectum. Limits: Finite, greater than 0.
- `e` (type `T`, unit dimensionless): Eccentricity. Limits: Finite, 0 or more.
- `i` (type `T`, unit rad): Inclination. Limits: Finite, in `[0, pi]`.
- `raan` (type `T`, unit rad): Node longitude. Limits: Finite.
- `argp` (type `T`, unit rad): Argument of periapsis. Limits: Finite.
- `nu` (type `T`, unit rad): True anomaly. Limits: Finite.

- **Example:**

```rust
use ricemath_orbit::Classical;
use ricemath_orbit::propagate::propagate_j2_secular;
let elements = Classical {
    p: 7200.0_f64,
    e: 0.1,
    i: 0.9,
    raan: 1.0,
    argp: 0.5,
    nu: 0.3,
};
let mu = 398_600.441_8_f64;
let j2 = 1.08263e-3_f64;
let r_eq = 6378.137_f64;
let result = propagate_j2_secular(elements, 3600.0, mu, j2, r_eq)?;
println!("{result:?}");
```

Printed result:

```text
Classical { p: 7200.0, e: 0.1, i: 0.9, raan: 0.9970970642974981, argp: 0.5021762206294409, nu: -2.50047768881941 }
```

- **Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.

### `classical_to_state`

- **In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

- **Call:**

```rust
pub fn classical_to_state<T: Float>(
    elements: Classical<T>,
    mu: T,
) -> Result<State<T>, Error>
```

- **Inputs:**

- `elements` (type `Classical<T>`, unit -): Classical input, with the fields and limits above.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** A state with position in `L` and velocity in `L/t`. The Rust type is `Result<State<T>, Error>`.

- **Errors:** An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::Classical;
use ricemath_orbit::classical::classical_to_state;
let elements = Classical {
    p: 7200.0_f64,
    e: 0.1,
    i: 0.9,
    raan: 1.0,
    argp: 0.5,
    nu: 0.3,
};
let mu = 398_600.441_8_f64;
let result = classical_to_state(elements, mu)?;
println!("{result:?}");
```

Printed result:

```text
State { r: [7.9333673779454355, 5436.393376509334, 3693.045100422744], v: [-6.129641251272893, -2.831175533141835, 4.572137033912605] }
```

- **Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

### `state_to_classical`

- **In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

- **Call:**

```rust
pub fn state_to_classical<T: Float>(
    state: State<T>,
    mu: T,
) -> Result<Classical<T>, Error>
```

- **Inputs:**

- `state` (type `State<T>`, unit -): State input, with the fields and limits above.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** Classical elements with the units and principal angle ranges above. The Rust type is `Result<Classical<T>, Error>`.

- **Errors:** An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::State;
use ricemath_orbit::classical::state_to_classical;
let state = State {
    r: [7000.0_f64, 0.0, 0.0],
    v: [0.0, 7.5, 0.0],
};
let mu = 398_600.441_8_f64;
let result = state_to_classical(state, mu)?;
println!("{result:?}");
```

Printed result:

```text
Classical { p: 6914.819229886764, e: 0.01216868144474792, i: 0.0, raan: 0.0, argp: 3.141592653589793, nu: 3.141592653589793 }
```

- **Method:** Uses angular momentum and the eccentricity vector.

### `equinoctial_to_state`

- **In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

- **Call:**

```rust
pub fn equinoctial_to_state<T: Float>(
    elements: Equinoctial<T>,
    mu: T,
) -> Result<State<T>, Error>
```

- **Inputs:**

- `elements` (type `Equinoctial<T>`, unit -): Equinoctial input, with the fields and limits above.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** A state with position in `L` and velocity in `L/t`. The Rust type is `Result<State<T>, Error>`.

- **Errors:** An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

The struct or enum `Equinoctial` first appears here. Its fields:

- `p` (type `T`, unit L): Semi-latus rectum. Limits: Finite, greater than 0.
- `f` (type `T`, unit dimensionless): Eccentricity part along the node-periapsis frame. Limits: Finite.
- `g` (type `T`, unit dimensionless): Eccentricity part at a right angle to `f`. Limits: Finite.
- `h` (type `T`, unit dimensionless): Plane tilt part. Limits: Finite.
- `k` (type `T`, unit dimensionless): Plane tilt part at a right angle to `h`. Limits: Finite.
- `l` (type `T`, unit rad): True longitude. Limits: Finite.

- **Example:**

```rust
use ricemath_orbit::Equinoctial;
use ricemath_orbit::equinoctial::equinoctial_to_state;
let elements = Equinoctial {
    p: 7200.0_f64,
    f: 0.05,
    g: 0.02,
    h: 0.1,
    k: 0.05,
    l: 1.0,
};
let mu = 398_600.441_8_f64;
let result = equinoctial_to_state(elements, mu)?;
println!("{result:?}");
```

Printed result:

```text
State { r: [3765.6984910442266, 5726.271024245853, 778.4145374630359], v: [-6.334750015061117, 4.242084548165075, 1.5006500365965842] }
```

- **Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

### `state_to_equinoctial`

- **In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

- **Call:**

```rust
pub fn state_to_equinoctial<T: Float>(
    state: State<T>,
    mu: T,
) -> Result<Equinoctial<T>, Error>
```

- **Inputs:**

- `state` (type `State<T>`, unit -): State input, with the fields and limits above.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad. The Rust type is `Result<Equinoctial<T>, Error>`.

- **Errors:** An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::State;
use ricemath_orbit::equinoctial::state_to_equinoctial;
let state = State {
    r: [7000.0_f64, 0.0, 0.0],
    v: [0.0, 7.5, 0.0],
};
let mu = 398_600.441_8_f64;
let result = state_to_equinoctial(state, mu)?;
println!("{result:?}");
```

Printed result:

```text
Equinoctial { p: 6914.819229886764, f: -0.01216868144474792, g: 0.0, h: -0.0, k: 0.0, l: 0.0 }
```

- **Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

### `classical_to_equinoctial`

- **In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

- **Call:**

```rust
pub fn classical_to_equinoctial<T: Float>(
    elements: Classical<T>,
) -> Result<Equinoctial<T>, Error>
```

- **Inputs:**

- `elements` (type `Classical<T>`, unit -): Classical input, with the fields and limits above.

- **Result:** Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained. The Rust type is `Result<Equinoctial<T>, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::Classical;
use ricemath_orbit::equinoctial::classical_to_equinoctial;
let elements = Classical {
    p: 7200.0_f64,
    e: 0.1,
    i: 0.9,
    raan: 1.0,
    argp: 0.5,
    nu: 0.3,
};
let result = classical_to_equinoctial(elements)?;
println!("{result:?}");
```

Printed result:

```text
Equinoctial { p: 7200.0, f: 0.007073720166770291, g: 0.09974949866040544, h: 0.26099576581392286, k: 0.4064768217808253, l: 1.8 }
```

- **Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

### `equinoctial_to_classical`

- **In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

- **Call:**

```rust
pub fn equinoctial_to_classical<T: Float>(
    elements: Equinoctial<T>,
) -> Result<Classical<T>, Error>
```

- **Inputs:**

- `elements` (type `Equinoctial<T>`, unit -): Equinoctial input, with the fields and limits above.

- **Result:** Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude. The Rust type is `Result<Classical<T>, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::Equinoctial;
use ricemath_orbit::equinoctial::equinoctial_to_classical;
let elements = Equinoctial {
    p: 7200.0_f64,
    f: 0.05,
    g: 0.02,
    h: 0.1,
    k: 0.05,
    l: 1.0,
};
let result = equinoctial_to_classical(elements)?;
println!("{result:?}");
```

Printed result:

```text
Classical { p: 7200.0, e: 0.05385164807134504, i: 0.22268202868192777, raan: 0.4636476090008061, argp: 6.200044075291145, nu: 0.6194936228876351 }
```

- **Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

### `classical_to_delaunay`

- **In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

- **Call:**

```rust
pub fn classical_to_delaunay<T: Float>(
    elements: Classical<T>,
    mu: T,
) -> Result<Delaunay<T>, Error>
```

- **Inputs:**

- `elements` (type `Classical<T>`, unit -): Elliptic classical input, with the fields and limits above.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained. The Rust type is `Result<Delaunay<T>, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

The struct or enum `Delaunay` first appears here. Its fields:

- `big_l` (type `T`, unit L^2/t): Action `sqrt(mu a)`.
- `big_g` (type `T`, unit L^2/t): Action `sqrt(mu p)`.
- `big_h` (type `T`, unit L^2/t): Signed action `G cos(i)`.
- `l` (type `T`, unit rad): Mean anomaly; it keeps the turns of the true anomaly.
- `g` (type `T`, unit rad): Argument of periapsis.
- `h` (type `T`, unit rad): Node longitude.

- **Example:**

```rust
use ricemath_orbit::Classical;
use ricemath_orbit::classical::classical_to_delaunay;
let elements = Classical {
    p: 7200.0_f64,
    e: 0.1,
    i: 0.9,
    raan: 1.0,
    argp: 0.5,
    nu: 0.3,
};
let mu = 398_600.441_8_f64;
let result = classical_to_delaunay(elements, mu)?;
println!("{result:?}");
```

Printed result:

```text
Delaunay { big_l: 53841.54812038747, big_g: 53571.66397415708, big_h: 33300.68034318248, l: 0.2448896998184557, g: 0.5, h: 1.0 }
```

- **Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

### `delaunay_to_classical`

- **In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

- **Call:**

```rust
pub fn delaunay_to_classical<T: Float>(
    d: Delaunay<T>,
    mu: T,
) -> Result<Classical<T>, Error>
```

- **Inputs:**

- `d.big_l` (type `Delaunay<T>`, unit L^2/t): First action in `L^2/t`. Limits: Finite and positive.
- `d.big_g` (type `Delaunay<T>`, unit L^2/t): Angular momentum action in `L^2/t`. Limits: Finite in `(0, d.big_l]`.
- `d.big_h` (type `Delaunay<T>`, unit L^2/t): Action along `z` in `L^2/t`. Limits: Finite in `[-d.big_g, d.big_g]`.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained. The Rust type is `Result<Classical<T>, Error>`.

- **Errors:** An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::Classical;
use ricemath_orbit::classical::{
    classical_to_delaunay,
    delaunay_to_classical,
};
let elements = Classical {
    p: 7200.0_f64,
    e: 0.1,
    i: 0.9,
    raan: 1.0,
    argp: 0.5,
    nu: 0.3,
};
let mu = 398_600.441_8_f64;
let delaunay = classical_to_delaunay(elements, mu)?;
let result = delaunay_to_classical(delaunay, mu)?;
println!("{result:?}");
```

Printed result:

```text
Classical { p: 7200.000000000001, e: 0.09999999999999991, i: 0.9000000000000001, raan: 1.0, argp: 0.5, nu: 0.29999999999999993 }
```

- **Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.

### `flight_path_angle`

- **In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

- **Call:**

```rust
pub fn flight_path_angle<T: Float>(e: T, nu: T) -> Result<T, Error>
```

- **Inputs:**

- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and at least zero.
- `nu` (type `T`, unit rad): True anomaly in rad. Limits: Any finite value.

- **Result:** Flight-path angle in rad; positive for motion away from the centre. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::classical::flight_path_angle;
let result = flight_path_angle(0.1_f64, 0.3)?;
println!("{result:?}");
```

Printed result:

```text
0.026968460507117754
```

- **Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

### `radius_at_true`

- **In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

- **Call:**

```rust
pub fn radius_at_true<T: Float>(p: T, e: T, nu: T) -> Result<T, Error>
```

- **Inputs:**

- `p` (type `T`, unit L): Semi-latus rectum in `L`. Limits: Finite and greater than zero.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and at least zero.
- `nu` (type `T`, unit rad): True anomaly in rad. Limits: Any finite value.

- **Result:** Radius in `L`, measured from the centre rather than the surface. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::classical::radius_at_true;
let result = radius_at_true(7200.0_f64, 0.1, 0.3)?;
println!("{result:?}");
```

Printed result:

```text
6572.139529577027
```

- **Method:** Evaluates the conic radius relation.

### `speed_at_true`

- **In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

- **Call:**

```rust
pub fn speed_at_true<T: Float>(
    p: T,
    e: T,
    nu: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

- `p` (type `T`, unit L): Semi-latus rectum in `L`. Limits: Finite and greater than zero.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and at least zero.
- `nu` (type `T`, unit rad): True anomaly in rad. Limits: Any finite value.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** Speed in `L/t`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::classical::speed_at_true;
let mu = 398_600.441_8_f64;
let result = speed_at_true(7200.0_f64, 0.1, 0.3, mu)?;
println!("{result:?}");
```

Printed result:

```text
8.154292969083368
```

- **Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

### `true_at_radius`

- **In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

- **Call:**

```rust
pub fn true_at_radius<T: Float>(p: T, e: T, r: T) -> Result<T, Error>
```

- **Inputs:**

- `p` (type `T`, unit L): Semi-latus rectum in `L`. Limits: Finite and greater than zero.
- `e` (type `T`, unit dimensionless): Dimensionless eccentricity. Limits: Finite and at least zero.
- `r` (type `T`, unit L): Required radius in `L`. Limits: Finite and greater than zero.

- **Result:** Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::classical::true_at_radius;
let result = true_at_radius(7200.0_f64, 0.1, 7000.0)?;
println!("{result:?}");
```

Printed result:

```text
1.28104462535885
```

- **Method:** Inverts the conic radius relation with inverse cosine.

### `mean_longitude_from_true`

- **In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

- **Call:**

```rust
pub fn mean_longitude_from_true<T: Float>(
    f: T,
    g: T,
    true_longitude: T,
) -> Result<T, Error>
```

- **Inputs:**

- `true_longitude` (type `T`, unit rad): True longitude in rad. Limits: Any finite value.

- **Result:** Mean longitude in `[0, 2 pi)` rad. The Rust type is `Result<T, Error>`.

- **Errors:** A shape coordinate or longitude is not finite, or the shape is not elliptic. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::equinoctial::mean_longitude_from_true;
let result = mean_longitude_from_true(0.05_f64, 0.02, 1.0)?;
println!("{result:?}");
```

Printed result:

```text
0.9394731897082959
```

- **Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.

### `eccentric_longitude_from_mean`

- **In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

- **Call:**

```rust
pub fn eccentric_longitude_from_mean<T: Float>(
    f: T,
    g: T,
    mean_longitude: T,
) -> Result<T, Error>
```

- **Inputs:**

- `mean_longitude` (type `T`, unit rad): Mean longitude in rad. Limits: Any finite value.

- **Result:** Eccentric longitude in `[0, 2 pi)` rad. The Rust type is `Result<T, Error>`.

- **Errors:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::equinoctial::eccentric_longitude_from_mean;
let result = eccentric_longitude_from_mean(0.05_f64, 0.02, 1.0)?;
println!("{result:?}");
```

Printed result:

```text
1.032683544098694
```

- **Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.

### `true_longitude_from_mean`

- **In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

- **Call:**

```rust
pub fn true_longitude_from_mean<T: Float>(
    f: T,
    g: T,
    mean_longitude: T,
) -> Result<T, Error>
```

- **Inputs:**

- `mean_longitude` (type `T`, unit rad): Mean longitude in rad. Limits: Any finite value.

- **Result:** True longitude in `[0, 2 pi)` rad. The Rust type is `Result<T, Error>`.

- **Errors:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::equinoctial::true_longitude_from_mean;
let result = true_longitude_from_mean(0.05_f64, 0.02, 1.0)?;
println!("{result:?}");
```

Printed result:

```text
1.0661034690220432
```

- **Method:** Solves for eccentric longitude and applies a half-angle correction.

### `lambert`

- **In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

- **Call:**

```rust
pub fn lambert<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
) -> Result<Lambert<T>, Error>
```

- **Inputs:**

- `r1` (type `[T; 3]`, unit L): Starting position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `r2` (type `[T; 3]`, unit L): Ending position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `tof` (type `T`, unit t): Travel time in `t`. Limits: Finite and greater than zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `direction` (type `Direction`, unit none): `Direction::Prograde` or `Direction::Retrograde`. Limits: No physical unit.

- **Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. The Rust type is `Result<Lambert<T>, Error>`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

The struct or enum `Direction` first appears here. Its fields:

- `Prograde` (type variant, unit none): Motion with nonnegative `z` angular momentum.
- `Retrograde` (type variant, unit none): Motion with nonpositive `z` angular momentum.

The struct or enum `Lambert` first appears here. Its fields:

- `v1` (type `[T; 3]`, unit L/t): Velocity at the start position.
- `v2` (type `[T; 3]`, unit L/t): Velocity at the end position.

- **Example:**

```rust
use ricemath_orbit::Direction;
use ricemath_orbit::lambert::lambert;
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 8000.0, 0.0];
let mu = 398_600.441_8_f64;
let result = lambert(r1, r2, 2000.0, mu, Direction::Prograde)?;
println!("{result:?}");
```

Printed result:

```text
Lambert { v1: [1.8325909598504506, 7.087560243354082, 0.0], v2: [-6.201615212934821, -0.9466459294311911, -0.0] }
```

- **Method:** Solves the universal-variable time equation in an interval below the first full revolution.

### `lambert_multi`

- **In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:**

```rust
pub fn lambert_multi<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
    revs: u32,
    right_branch: bool,
) -> Result<Lambert<T>, Error>
```

- **Inputs:**

- `r1` (type `[T; 3]`, unit L): Starting position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `r2` (type `[T; 3]`, unit L): Ending position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `tof` (type `T`, unit t): Travel time in `t`. Limits: Finite and greater than zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `direction` (type `Direction`, unit none): `Direction::Prograde` or `Direction::Retrograde`. Limits: No physical unit.
- `revs` (type `u32`, unit [0, 4294967295]): Number of full revolutions. Limits: Integer in `[0, 4294967295]`, dimensionless.
- `right_branch` (type `bool`, unit -): Boolean. Limits: `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0`.

- **Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. The Rust type is `Result<Lambert<T>, Error>`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::Direction;
use ricemath_orbit::lambert::lambert_multi;
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 8000.0, 0.0];
let mu = 398_600.441_8_f64;
let result =
    lambert_multi(r1, r2, 10_000.0, mu, Direction::Prograde, 1, true)?;
println!("{result:?}");
```

Printed result:

```text
Lambert { v1: [5.03558482385957, 5.687422097856831, 0.0], v2: [-4.976494335624727, -4.324657061627466, -0.0] }
```

- **Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.

### `lambert_izzo`

- **In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

- **Call:**

```rust
pub fn lambert_izzo<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
) -> Result<Lambert<T>, Error>
```

- **Inputs:**

- `r1` (type `[T; 3]`, unit L): Starting position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `r2` (type `[T; 3]`, unit L): Ending position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `tof` (type `T`, unit t): Travel time in `t`. Limits: Finite and greater than zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `direction` (type `Direction`, unit none): `Direction::Prograde` or `Direction::Retrograde`. Limits: No physical unit.

- **Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. The Rust type is `Result<Lambert<T>, Error>`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::Direction;
use ricemath_orbit::lambert_izzo::lambert_izzo;
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 8000.0, 0.0];
let mu = 398_600.441_8_f64;
let result = lambert_izzo(r1, r2, 2_000.0, mu, Direction::Prograde)?;
println!("{result:?}");
```

Printed result:

```text
Lambert { v1: [1.832590959850453, 7.087560243354079, 0.0], v2: [-6.201615212934819, -0.9466459294311933, 0.0] }
```

- **Method:** Izzo, "Revisiting Lambert's problem", Celest. Mech. Dyn. Astron. 121 (2015): a root search on the Lancaster-Blanchard time equation.

### `lambert_izzo_multi`

- **In plain words:** Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:**

```rust
pub fn lambert_izzo_multi<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
    revs: u32,
    right_branch: bool,
) -> Result<Lambert<T>, Error>
```

- **Inputs:**

- `r1` (type `[T; 3]`, unit L): Starting position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `r2` (type `[T; 3]`, unit L): Ending position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `tof` (type `T`, unit t): Travel time in `t`. Limits: Finite and greater than zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `direction` (type `Direction`, unit none): `Direction::Prograde` or `Direction::Retrograde`. Limits: No physical unit.
- `revs` (type `u32`, unit [0, 65535]): Number of full revolutions. Limits: Integer in `[0, 65535]`, dimensionless.
- `right_branch` (type `bool`, unit -): Boolean. Limits: `true` selects the root with larger `x`, `false` the other; ignored when `revs = 0`. Larger `x` is the low universal-variable branch, so this flag is the opposite of `lambert_multi`.

- **Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`. The Rust type is `Result<Lambert<T>, Error>`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. It also fails if `revs` is above 65535 or travel time is below the minimum for `revs`. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::Direction;
use ricemath_orbit::lambert_izzo::lambert_izzo_multi;
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 8000.0, 0.0];
let mu = 398_600.441_8_f64;
let result = lambert_izzo_multi(r1, r2, 10_000.0, mu, Direction::Prograde, 1, true)?;
println!("{result:?}");
```

Printed result:

```text
Lambert { v1: [-0.48393143915953496, 8.348340799026914, 0.0], v2: [-7.304798199148551, 1.5274740390378994, 0.0] }
```

- **Method:** Finds the minimum travel time for `revs` by golden-section search, then bisects the selected side; zero revolutions uses `lambert_izzo`.

### `lambert_min_energy`

- **In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

- **Call:**

```rust
pub fn lambert_min_energy<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    mu: T,
    direction: Direction,
) -> Result<(T, T), Error>
```

- **Inputs:**

- `r1` (type `[T; 3]`, unit L): Starting position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `r2` (type `[T; 3]`, unit L): Ending position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `direction` (type `Direction`, unit none): `Direction::Prograde` or `Direction::Retrograde`. Limits: No physical unit.

- **Result:** A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`. The Rust type is `Result<(T, T), Error>`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::Direction;
use ricemath_orbit::lambert::lambert_min_energy;
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 8000.0, 0.0];
let mu = 398_600.441_8_f64;
let result = lambert_min_energy(r1, r2, mu, Direction::Prograde)?;
println!("{result:?}");
```

Printed result:

```text
(6407.536453183662, 2471.658365112909)
```

- **Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

### `lambert_parabolic_time`

- **In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

- **Call:**

```rust
pub fn lambert_parabolic_time<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    mu: T,
    direction: Direction,
) -> Result<T, Error>
```

- **Inputs:**

- `r1` (type `[T; 3]`, unit L): Starting position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `r2` (type `[T; 3]`, unit L): Ending position vector in `L`. Limits: Three finite parts and a nonzero vector.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `direction` (type `Direction`, unit none): `Direction::Prograde` or `Direction::Retrograde`. Limits: No physical unit.

- **Result:** Parabolic transfer time in `t`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::Direction;
use ricemath_orbit::lambert::lambert_parabolic_time;
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 8000.0, 0.0];
let mu = 398_600.441_8_f64;
let result = lambert_parabolic_time(r1, r2, mu, Direction::Prograde)?;
println!("{result:?}");
```

Printed result:

```text
1006.9374781471275
```

- **Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

### `hohmann`

- **In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

- **Call:**

```rust
pub fn hohmann<T: Float>(
    r1: T,
    r2: T,
    mu: T,
) -> Result<Hohmann<T>, Error>
```

- **Inputs:**

- `r1` (type `T`, unit L): Starting circular radius in `L`. Limits: Finite and greater than zero.
- `r2` (type `T`, unit L): Ending circular radius in `L`. Limits: Finite and greater than zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative. The Rust type is `Result<Hohmann<T>, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

The struct or enum `Hohmann` first appears here. Its fields:

- `dv1` (type `T`, unit L/t): Signed first burn.
- `dv2` (type `T`, unit L/t): Signed second burn.
- `tof` (type `T`, unit t): Travel time of the transfer.

- **Example:**

```rust
use ricemath_orbit::maneuver::hohmann;
let mu = 398_600.441_8_f64;
let result = hohmann(6678.0_f64, 42_164.0, mu)?;
println!("{result:?}");
```

Printed result:

```text
Hohmann { dv1: 2.4257690283068585, dv2: 1.4668387152844524, tof: 18990.051838481286 }
```

- **Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

### `bielliptic`

- **In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

- **Call:**

```rust
pub fn bielliptic<T: Float>(
    r1: T,
    rb: T,
    r2: T,
    mu: T,
) -> Result<BiElliptic<T>, Error>
```

- **Inputs:**

- `r1` (type `T`, unit L): Starting circular radius in `L`. Limits: Finite and greater than zero.
- `rb` (type `T`, unit L): Intermediate apoapsis radius in `L`. Limits: Finite and greater than zero. it must be at least both `r1` and `r2`.
- `r2` (type `T`, unit L): Ending circular radius in `L`. Limits: Finite and greater than zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking. The Rust type is `Result<BiElliptic<T>, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

The struct or enum `BiElliptic` first appears here. Its fields:

- `dv1` (type `T`, unit L/t): Signed first burn.
- `dv2` (type `T`, unit L/t): Signed second burn.
- `dv3` (type `T`, unit L/t): Signed third burn.
- `tof` (type `T`, unit t): Total travel time.

- **Example:**

```rust
use ricemath_orbit::maneuver::bielliptic;
let mu = 398_600.441_8_f64;
let result = bielliptic(6678.0_f64, 100_000.0, 42_164.0, mu)?;
println!("{result:?}");
```

Printed result:

```text
BiElliptic { dv1: 2.8526399500381916, dv2: 0.83122791798376, dv3: -0.5721859458885347, tof: 155600.18003666613 }
```

- **Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

### `plane_change`

- **In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

- **Call:**

```rust
pub fn plane_change<T: Float>(v: T, angle: T) -> Result<T, Error>
```

- **Inputs:**

- `v` (type `T`, unit L/t): Speed before and after the turn in `L/t`. Limits: Finite and at least zero.
- `angle` (type `T`, unit rad): Angle between the old and new velocity directions in rad. Limits: Finite in `[0, pi]`.

- **Result:** Nonnegative delta-v magnitude in `L/t`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::maneuver::plane_change;
let result = plane_change(7.5_f64, 0.1)?;
println!("{result:?}");
```

Printed result:

```text
0.7496875390601749
```

- **Method:** Uses the sine of half the turn angle.

### `combined_plane_change`

- **In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

- **Call:**

```rust
pub fn combined_plane_change<T: Float>(
    v1: T,
    v2: T,
    angle: T,
) -> Result<T, Error>
```

- **Inputs:**

- `v1` (type `T`, unit L/t): Speed before the burn in `L/t`. Limits: Finite and at least zero.
- `v2` (type `T`, unit L/t): Speed after the burn in `L/t`. Limits: Finite and at least zero.
- `angle` (type `T`, unit rad): Angle between the old and new velocity directions in rad. Limits: Finite in `[0, pi]`.

- **Result:** Nonnegative delta-v magnitude in `L/t`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::maneuver::combined_plane_change;
let result = combined_plane_change(1.5_f64, 3.0, 0.5)?;
println!("{result:?}");
```

Printed result:

```text
1.830780419107285
```

- **Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

### `departure_delta_v`

- **In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

- **Call:**

```rust
pub fn departure_delta_v<T: Float>(
    r: T,
    v_inf: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

- `r` (type `T`, unit L): Starting circular radius in `L`. Limits: Finite and greater than zero.
- `v_inf` (type `T`, unit L/t): Speed remaining far from the central body in `L/t`. Limits: Finite and at least zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** Departure delta-v magnitude in `L/t`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::maneuver::departure_delta_v;
let mu = 398_600.441_8_f64;
let result = departure_delta_v(6678.0_f64, 3.0, mu)?;
println!("{result:?}");
```

Printed result:

```text
3.6045264158718058
```

- **Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

### `phasing`

- **In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

- **Call:**

```rust
pub fn phasing<T: Float>(
    r: T,
    phase: T,
    revs: u32,
    mu: T,
) -> Result<Hohmann<T>, Error>
```

- **Inputs:**

- `r` (type `T`, unit L): Circular radius in `L`. Limits: Finite and greater than zero.
- `phase` (type `T`, unit rad): Target angular lead in rad. Limits: Finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period.
- `revs` (type `u32`, unit [1, 4294967295]): Temporary-orbit revolution count. Limits: Integer in `[1, 4294967295]`, dimensionless.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`. The Rust type is `Result<Hohmann<T>, Error>`.

- **Errors:** An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::maneuver::phasing;
let mu = 398_600.441_8_f64;
let result = phasing(42_164.0_f64, 0.1, 1, mu)?;
println!("{result:?}");
```

Printed result:

```text
Hohmann { dv1: 0.016575737083141206, dv2: 0.016575737083141206, tof: 84792.2347338211 }
```

- **Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

### `rendezvous_phase_angle`

- **In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

- **Call:**

```rust
pub fn rendezvous_phase_angle<T: Float>(
    r1: T,
    r2: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

- `r1` (type `T`, unit L): Starting circular radius in `L`. Limits: Finite and greater than zero.
- `r2` (type `T`, unit L): Target circular radius in `L`. Limits: Finite and greater than zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.

- **Result:** Target lead angle in rad, without wrapping; a negative value means the target is behind. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::maneuver::rendezvous_phase_angle;
let mu = 398_600.441_8_f64;
let result = rendezvous_phase_angle(6678.0_f64, 42_164.0, mu)?;
println!("{result:?}");
```

Printed result:

```text
1.7568077156897992
```

- **Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.

### `cw_state_transition`

- **In plain words:** Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

- **Call:**

```rust
pub fn cw_state_transition<T: Float>(
    n: T,
    t: T,
) -> Result<Matrix6<T>, Error>
```

- **Inputs:**

- `n` (type `T`, unit rad/s): Mean motion of the target in rad/s. Limits: finite and greater than zero.
- `t` (type `T`, unit t): Elapsed time in s. Limits: finite, may be negative.

- **Result:** A 6 by 6 matrix of numbers, row by row. The Rust type is `Result<Matrix6<T>, Error>`.

- **Errors:** `n` or `t` breaks the limits above, or an entry is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::relative::cw_state_transition;
let m = cw_state_transition(0.00113_f64, 1700.0)?;
println!("{:?}", m[0]);
```

Printed result:

```text
[5.029267376179494, 0.0, 0.0, 831.2414639544261, 2377.148894501176, 0.0]
```

- **Method:** Writes the closed-form Clohessy-Wiltshire solution as matrix rows.

### `cw_propagate`

- **In plain words:** Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

- **Call:**

```rust
pub fn cw_propagate<T: Float>(
    r0: [T; 3],
    v0: [T; 3],
    n: T,
    t: T,
) -> Result<RelativeState<T>, Error>
```

- **Inputs:**

- `r0` (type `[T; 3]`, unit L): Start position in `L`. Limits: three finite numbers.
- `v0` (type `[T; 3]`, unit L/t): Start velocity in `L/t`. Limits: three finite numbers.
- `n` (type `T`, unit rad/s): Mean motion of the target in rad/s. Limits: finite and greater than zero.
- `t` (type `T`, unit t): Elapsed time in s. Limits: finite, may be negative.

- **Result:** The position in `L` and the velocity in `L/t` at time `t`. The Rust type is `Result<RelativeState<T>, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::relative::cw_propagate;
let (r, v) = cw_propagate([100.0_f64, -250.0, 40.0], [0.2, -0.1, 0.05], 0.00113, 1700.0)?;
println!("{r:?} {v:?}");
```

Printed result:

```text
[431.4601409587169, -1136.9446519209048, 27.838508181994726] [0.06194527166468877, -0.8490999185667003, -0.05961094528259449]
```

- **Method:** Multiplies the transition matrix with the start state.

### `cw_two_impulse`

- **In plain words:** Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

- **Call:**

```rust
pub fn cw_two_impulse<T: Float>(
    r0: [T; 3],
    v0: [T; 3],
    n: T,
    tof: T,
) -> Result<([T; 3], [T; 3]), Error>
```

- **Inputs:**

- `r0` (type `[T; 3]`, unit L): Start position in `L`. Limits: three finite numbers.
- `v0` (type `[T; 3]`, unit L/t): Start velocity in `L/t`. Limits: three finite numbers.
- `n` (type `T`, unit rad/s): Mean motion of the target in rad/s. Limits: finite and greater than zero.
- `tof` (type `T`, unit t): Flight time in s. Limits: finite and greater than zero.

- **Result:** Two burns, each three numbers in `L/t`: the first at the start and the second at arrival. The Rust type is `Result<([T; 3], [T; 3]), Error>`.

- **Errors:** An input breaks the limits above, the flight time is at a singular time (the function returns an error, not a very large number), or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::relative::cw_two_impulse;
let (dv1, dv2) = cw_two_impulse([100.0_f64, -250.0, 40.0], [0.2, -0.1, 0.05], 0.00113, 1700.0)?;
println!("{dv1:?} {dv2:?}");
```

Printed result:

```text
[-0.4638720044705329, -0.019296434052265193, -0.03349027856425724] [-0.18484432080786475, -0.10670356594773456, 0.048120794900810025]
```

- **Method:** Solves the position block of the transition matrix for the start velocity.

### `hill_drift_per_orbit`

- **In plain words:** Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

- **Call:**

```rust
pub fn hill_drift_per_orbit<T: Float>(
    da: T,
) -> Result<T, Error>
```

- **Inputs:**

- `da` (type `T`, unit L): Difference in semi-major axis in `L`. Limits: finite.

- **Result:** The along-track drift per orbit in `L`; negative means the chaser falls behind. The Rust type is `Result<T, Error>`.

- **Errors:** `da` is not finite, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::relative::hill_drift_per_orbit;
let drift = hill_drift_per_orbit(10.0_f64)?;
println!("{drift:?}");
```

Printed result:

```text
-94.24777960769379
```

- **Method:** Multiplies the difference by `-3 pi`.

### `hill_drift_rate`

- **In plain words:** Tells how fast a chaser with a slightly different orbit size slips along the track. Use it with a drift time.

- **Call:**

```rust
pub fn hill_drift_rate<T: Float>(
    n: T,
    da: T,
) -> Result<T, Error>
```

- **Inputs:**

- `n` (type `T`, unit rad/s): Mean motion of the target in rad/s. Limits: finite and greater than zero.
- `da` (type `T`, unit L): Difference in semi-major axis in `L`. Limits: finite.

- **Result:** The along-track speed in `L/t`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::relative::hill_drift_rate;
let rate = hill_drift_rate(0.00113_f64, 10.0)?;
println!("{rate:?}");
```

Printed result:

```text
-0.01695
```

- **Method:** Multiplies the difference by `-(3/2) n`.

### `edelbaum_delta_v`

- **In plain words:** Gives the total speed change of a slow transfer with a small engine push between two circular orbits and a tilt of the plane. Use it to size an electric-propulsion orbit raise.

- **Call:**

```rust
pub fn edelbaum_delta_v<T: Float>(
    v0: T,
    vf: T,
    di: T,
) -> Result<T, Error>
```

- **Inputs:**

- `v0` (type `T`, unit L/t): Speed on the start circular orbit in `L/t`. Limits: finite and greater than zero.
- `vf` (type `T`, unit L/t): Speed on the final circular orbit in `L/t`. Limits: finite and greater than zero.
- `di` (type `T`, unit rad): Inclination change in rad. Limits: finite, from 0 to 2.

- **Result:** The total speed change in `L/t`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::low_thrust::edelbaum_delta_v;
let dv = edelbaum_delta_v(7.726_f64, 3.0747, 0.497_418_836_818_383_9)?;
println!("{dv:?}");
```

Printed result:

```text
5.950974108260178
```

- **Method:** Writes the law of cosines as the length of a hypotenuse.

### `edelbaum_start_yaw`

- **In plain words:** Gives the first steering angle of a slow transfer with a plane change. Use it with the total speed change.

- **Call:**

```rust
pub fn edelbaum_start_yaw<T: Float>(
    v0: T,
    vf: T,
    di: T,
) -> Result<T, Error>
```

- **Inputs:**

- `v0` (type `T`, unit L/t): Speed on the start circular orbit in `L/t`. Limits: finite and greater than zero.
- `vf` (type `T`, unit L/t): Speed on the final circular orbit in `L/t`. Limits: finite and greater than zero.
- `di` (type `T`, unit rad): Inclination change in rad. Limits: finite, from 0 to 2.

- **Result:** The yaw angle in rad. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::low_thrust::edelbaum_start_yaw;
let yaw = edelbaum_start_yaw(7.726_f64, 3.0747, 0.497_418_836_818_383_9)?;
println!("{yaw:?}");
```

Printed result:

```text
0.3724062568199166
```

- **Method:** Evaluates the tangent formula with `atan2`.

### `constant_acceleration_time`

- **In plain words:** Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

- **Call:**

```rust
pub fn constant_acceleration_time<T: Float>(
    dv: T,
    a: T,
) -> Result<T, Error>
```

- **Inputs:**

- `dv` (type `T`, unit L/t): Speed change in `L/t`. Limits: finite and at least zero.
- `a` (type `T`, unit L/t^2): Acceleration in `L/t^2`. Limits: finite and greater than zero.

- **Result:** The time in s when `dv` is in `L/s`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::low_thrust::constant_acceleration_time;
let t = constant_acceleration_time(5.95_f64, 0.000_1)?;
println!("{t:?}");
```

Printed result:

```text
59500.0
```

- **Method:** Divides the speed change by the acceleration.

### `oberth_excess_speed`

- **In plain words:** Gives the speed that is left far away after a burn near a planet. Use it to see why a burn at the lowest point of a path gains more.

- **Call:**

```rust
pub fn oberth_excess_speed<T: Float>(
    v_inf: T,
    dv: T,
    rp: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

- `v_inf` (type `T`, unit L/t): Speed far away before the burn in `L/t`. Limits: finite and at least zero.
- `dv` (type `T`, unit L/t): Burn along the velocity in `L/t`. Limits: finite, negative for a braking burn.
- `rp` (type `T`, unit L): Radius of the lowest point in `L`. Limits: finite and greater than zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: finite and greater than zero.

- **Result:** The speed far away after the burn in `L/t`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the path stays closed after the burn, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::low_thrust::oberth_excess_speed;
let mu = 398_600.441_8_f64;
let v = oberth_excess_speed(0.0_f64, 1.0, 7000.0, mu)?;
println!("{v:?}");
```

Printed result:

```text
4.72688711632935
```

- **Method:** Uses the energy at the lowest point, written without cancellation.

### `ground_track_shift`

- **In plain words:** Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

- **Call:**

```rust
pub fn ground_track_shift<T: Float>(
    period: T,
    omega: T,
) -> Result<T, Error>
```

- **Inputs:**

- `period` (type `T`, unit t): Orbit period in s. Limits: finite and greater than zero.
- `omega` (type `T`, unit rad/s): Rotation rate of the planet in rad/s. Limits: finite.

- **Result:** The shift in rad; west is negative. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::low_thrust::ground_track_shift;
let shift = ground_track_shift(5400.0_f64, 7.292_115_9e-5)?;
println!("{shift:?}");
```

Printed result:

```text
-0.39377425860000004
```

- **Method:** Multiplies the rotation rate by the period and changes the sign.

### `repeat_ground_track_semi_major_axis`

- **In plain words:** Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

- **Call:**

```rust
pub fn repeat_ground_track_semi_major_axis<T: Float>(
    revs: u32,
    days: u32,
    omega: T,
    mu: T,
) -> Result<T, Error>
```

- **Inputs:**

- `revs` (type `u32`, unit [1, 4294967295]): Orbits in one repeat cycle. Limits: integer in `[1, 4294967295]`.
- `days` (type `u32`, unit [1, 4294967295]): Planet turns in one repeat cycle. Limits: integer in `[1, 4294967295]`.
- `omega` (type `T`, unit rad/s): Rotation rate of the planet in rad/s. Limits: finite and greater than zero.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: finite and greater than zero.

- **Result:** The semi-major axis in `L`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::low_thrust::repeat_ground_track_semi_major_axis;
let mu = 398_600.441_8_f64;
let a = repeat_ground_track_semi_major_axis(15, 1, 7.292_115_9e-5_f64, mu)?;
println!("{a:?}");
```

Printed result:

```text
6932.385588730652
```

- **Method:** Finds the period from `days` and `revs`, then uses the third law of Kepler.

### `j2_rates`

- **In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

- **Call:**

```rust
pub fn j2_rates<T: Float>(
    a: T,
    e: T,
    i: T,
    mu: T,
    j2: T,
    r_eq: T,
) -> Result<J2Rates<T>, Error>
```

- **Inputs:**

- `a` (type `T`, unit L): Semi-major axis in `L`. Limits: Finite and greater than zero.
- `e` (type `T`, unit [0, 1)): Dimensionless eccentricity. Limits: Finite in `[0, 1)`.
- `i` (type `T`, unit rad): Inclination in rad. Limits: Finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `j2` (type `T`, unit dimensionless): Dimensionless bulge coefficient. Limits: Any finite value, including zero and either sign.
- `r_eq` (type `T`, unit L): Equatorial radius of the central body in `L`. Limits: Finite and greater than zero.

- **Result:** `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion. The Rust type is `Result<J2Rates<T>, Error>`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

The struct or enum `J2Rates` first appears here. Its fields:

- `raan_dot` (type `T`, unit rad/t): Rate of the node longitude.
- `argp_dot` (type `T`, unit rad/t): Rate of the argument of periapsis.
- `mean_anomaly_dot` (type `T`, unit rad/t): Rate of the mean anomaly, with the mean motion.

- **Example:**

```rust
use ricemath_orbit::j2::j2_rates;
let mu = 398_600.441_8_f64;
let j2 = 1.08263e-3_f64;
let r_eq = 6378.137_f64;
let result = j2_rates(7000.0_f64, 0.01, 1.7, mu, j2, r_eq)?;
println!("{result:?}");
```

Printed result:

```text
J2Rates { raan_dot: 1.8729987162777754e-7, argp_dot: -6.665132914590921e-7, mean_anomaly_dot: 0.001077317001556961 }
```

- **Method:** Evaluates the first-order secular J2 relations.

### `sun_synchronous_inclination`

- **In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

- **Call:**

```rust
pub fn sun_synchronous_inclination<T: Float>(
    a: T,
    e: T,
    raan_dot: T,
    mu: T,
    j2: T,
    r_eq: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a` (type `T`, unit L): Semi-major axis in `L`. Limits: Finite and greater than zero.
- `e` (type `T`, unit [0, 1)): Dimensionless eccentricity. Limits: Finite in `[0, 1)`.
- `raan_dot` (type `T`, unit rad/t): Desired node longitude rate in `rad/t`. Limits: Any finite value.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `j2` (type `T`, unit dimensionless): Dimensionless bulge coefficient. Limits: Any finite value, including zero and either sign.
- `r_eq` (type `T`, unit L): Equatorial radius of the central body in `L`. Limits: Finite and greater than zero.

- **Result:** Inclination in `[0, pi]` rad. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::j2::sun_synchronous_inclination;
let mu = 398_600.441_8_f64;
let j2 = 1.08263e-3_f64;
let r_eq = 6378.137_f64;
let result = sun_synchronous_inclination(
    7000.0_f64, 0.01, 1.991e-7, mu, j2, r_eq,
)?;
println!("{result:?}");
```

Printed result:

```text
1.7081900433779016
```

- **Method:** Inverts the first-order J2 node rate with inverse cosine.

### `nodal_period`

- **In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

- **Call:**

```rust
pub fn nodal_period<T: Float>(
    a: T,
    e: T,
    i: T,
    mu: T,
    j2: T,
    r_eq: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a` (type `T`, unit L): Semi-major axis in `L`. Limits: Finite and greater than zero.
- `e` (type `T`, unit [0, 1)): Dimensionless eccentricity. Limits: Finite in `[0, 1)`.
- `i` (type `T`, unit rad): Inclination in rad. Limits: Finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `j2` (type `T`, unit dimensionless): Dimensionless bulge coefficient. Limits: Any finite value, including zero and either sign.
- `r_eq` (type `T`, unit L): Equatorial radius of the central body in `L`. Limits: Finite and greater than zero.

- **Result:** Node-to-node period in `t`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::j2::nodal_period;
let mu = 398_600.441_8_f64;
let j2 = 1.08263e-3_f64;
let r_eq = 6378.137_f64;
let result = nodal_period(7000.0_f64, 0.01, 1.7, mu, j2, r_eq)?;
println!("{result:?}");
```

Printed result:

```text
5835.86351899759
```

- **Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

### `apsidal_period`

- **In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

- **Call:**

```rust
pub fn apsidal_period<T: Float>(
    a: T,
    e: T,
    i: T,
    mu: T,
    j2: T,
    r_eq: T,
) -> Result<T, Error>
```

- **Inputs:**

- `a` (type `T`, unit L): Semi-major axis in `L`. Limits: Finite and greater than zero.
- `e` (type `T`, unit [0, 1)): Dimensionless eccentricity. Limits: Finite in `[0, 1)`.
- `i` (type `T`, unit rad): Inclination in rad. Limits: Finite in `[0, pi]` with mathematical pi as the upper bound.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `j2` (type `T`, unit dimensionless): Dimensionless bulge coefficient. Limits: Any finite value, including zero and either sign.
- `r_eq` (type `T`, unit L): Equatorial radius of the central body in `L`. Limits: Finite and greater than zero.

- **Result:** Periapsis rotation period in `t`, using the magnitude of its rate. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::j2::apsidal_period;
let mu = 398_600.441_8_f64;
let j2 = 1.08263e-3_f64;
let r_eq = 6378.137_f64;
let result = apsidal_period(7000.0_f64, 0.01, 1.7, mu, j2, r_eq)?;
println!("{result:?}");
```

Printed result:

```text
9426946.75064139
```

- **Method:** Divides a full turn by the magnitude of the periapsis argument rate.

### `sun_synchronous_semi_major_axis`

- **In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

- **Call:**

```rust
pub fn sun_synchronous_semi_major_axis<T: Float>(
    e: T,
    i: T,
    raan_dot: T,
    mu: T,
    j2: T,
    r_eq: T,
) -> Result<T, Error>
```

- **Inputs:**

- `e` (type `T`, unit [0, 1)): Dimensionless eccentricity. Limits: Finite in `[0, 1)`.
- `i` (type `T`, unit rad): Inclination in rad. Limits: Finite in `[0, pi]` with mathematical pi as the upper bound.
- `raan_dot` (type `T`, unit rad/t): Desired node longitude rate in `rad/t`. Limits: Any finite value.
- `mu` (type `T`, unit L^3/t^2): Gravity strength in `L^3/t^2`. Limits: Finite and greater than zero.
- `j2` (type `T`, unit dimensionless): Dimensionless bulge coefficient. Limits: Any finite value, including zero and either sign.
- `r_eq` (type `T`, unit L): Equatorial radius of the central body in `L`. Limits: Finite and greater than zero.

- **Result:** Semi-major axis in `L`. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::j2::sun_synchronous_semi_major_axis;
let mu = 398_600.441_8_f64;
let j2 = 1.08263e-3_f64;
let r_eq = 6378.137_f64;
let result = sun_synchronous_semi_major_axis(
    0.01_f64, 1.7, 1.991e-7, mu, j2, r_eq,
)?;
println!("{result:?}");
```

Printed result:

```text
6878.867749129035
```

- **Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

### `stumpff_c2`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:**

```rust
pub fn stumpff_c2<T: Float>(psi: T) -> Result<T, Error>
```

- **Inputs:**

- `psi` (type `T`, unit dimensionless): Dimensionless universal-variable argument `alpha * chi^2`. Limits: Any finite value.

- **Result:** Dimensionless helper value; at zero the value is one half. The Rust type is `Result<T, Error>`.

- **Errors:** The input is not finite or the result overflows the selected float type. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::stumpff::stumpff_c2;
let result = stumpff_c2(0.5_f64)?;
println!("{result:?}");
```

Printed result:

```text
0.4795108058487397
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `stumpff_c3`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:**

```rust
pub fn stumpff_c3<T: Float>(psi: T) -> Result<T, Error>
```

- **Inputs:**

- `psi` (type `T`, unit dimensionless): Dimensionless universal-variable argument `alpha * chi^2`. Limits: Any finite value.

- **Result:** Dimensionless helper value; at zero the value is one sixth. The Rust type is `Result<T, Error>`.

- **Errors:** The input is not finite or the result overflows the selected float type. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::stumpff::stumpff_c3;
let result = stumpff_c3(0.5_f64)?;
println!("{result:?}");
```

Printed result:

```text
0.16254926026886307
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `add`

- **In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

- **Call:**

```rust
pub fn add<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3]
```

- **Inputs:**


- **Result:** Three-part sum in the input unit. The Rust type is `[T; 3]`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

- **Example:**

```rust
use ricemath_orbit::vector::add;
let result = add([1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]);
println!("{result:?}");
```

Printed result:

```text
[5.0, 7.0, 9.0]
```

- **Method:** Adds matching parts.

### `sub`

- **In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

- **Call:**

```rust
pub fn sub<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3]
```

- **Inputs:**


- **Result:** Three-part difference in the input unit. The Rust type is `[T; 3]`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

- **Example:**

```rust
use ricemath_orbit::vector::sub;
let result = sub([4.0_f64, 5.0, 6.0], [1.0, 2.0, 3.0]);
println!("{result:?}");
```

Printed result:

```text
[3.0, 3.0, 3.0]
```

- **Method:** Subtracts matching parts.

### `scale`

- **In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

- **Call:**

```rust
pub fn scale<T: Float>(s: T, a: [T; 3]) -> [T; 3]
```

- **Inputs:**

- `s` (type `T`, unit -): Multiplier. Limits: Any float value, with the unit needed for the calculation.
- `a` (type `[T; 3]`, unit -): Three-part vector. Limits: Any float parts in a common unit.

- **Result:** A vector whose unit is the product of the input units. The Rust type is `[T; 3]`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

- **Example:**

```rust
use ricemath_orbit::vector::scale;
let result = scale(2.0_f64, [1.0, 2.0, 3.0]);
println!("{result:?}");
```

Printed result:

```text
[2.0, 4.0, 6.0]
```

- **Method:** Multiplies each vector part by the scalar.

### `dot`

- **In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

- **Call:**

```rust
pub fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T
```

- **Inputs:**


- **Result:** One number with the product of the input units. The Rust type is `T`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

- **Example:**

```rust
use ricemath_orbit::vector::dot;
let result = dot([1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]);
println!("{result:?}");
```

Printed result:

```text
32.0
```

- **Method:** Sums the three matching-part products in a fixed order.

### `cross`

- **In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

- **Call:**

```rust
pub fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3]
```

- **Inputs:**


- **Result:** A perpendicular vector with the product of the input units. The Rust type is `[T; 3]`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

- **Example:**

```rust
use ricemath_orbit::vector::cross;
let result = cross([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0]);
println!("{result:?}");
```

Printed result:

```text
[0.0, 0.0, 1.0]
```

- **Method:** Uses the three cross-product differences in a fixed order.

### `norm`

- **In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

- **Call:**

```rust
pub fn norm<T: Float>(a: [T; 3]) -> T
```

- **Inputs:**

- `a` (type `[T; 3]`, unit -): Three-part vector with a common unit. Limits: No range checks.

- **Result:** Nonnegative vector length in the input unit for finite inputs. The Rust type is `T`.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN.

- **Example:**

```rust
use ricemath_orbit::vector::norm;
let result = norm([3.0_f64, 4.0, 12.0]);
println!("{result:?}");
```

Printed result:

```text
13.0
```

- **Method:** Scales by the largest part before calculating the square root.

### `to_f64`

- **In plain words:** Copies a number into the wider float type. Use it when you need an exact wider copy.

- **Call:**

```rust
fn to_f64(self) -> f64  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.

- **Result:** The same value as `f64`. The Rust type is `f64`.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::to_f64(2.5_f32);
println!("{result:?}");
```

Printed result:

```text
2.5
```

- **Method:** Uses the exact float conversion.

### `abs`

- **In plain words:** Gives the size of a signed number. Use it when the sign does not matter.

- **Call:**

```rust
fn abs(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.

- **Result:** The absolute value, in the input unit. The Rust type is `Self`.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::abs(-2.5_f64);
println!("{result:?}");
```

Printed result:

```text
2.5
```

- **Method:** Calls the libm absolute-value function.

### `min`

- **In plain words:** Selects the smaller of two numbers. Use it to apply an upper limit.

- **Call:**

```rust
fn min(self, other: Self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.
- `other` (type `Self`, unit -): Any float value in the same unit as `self`.

- **Result:** The smaller value; `other` is returned when comparison is false, including a NaN input. The Rust type is `Self`.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::min(1.0_f64, 2.0);
println!("{result:?}");
```

Printed result:

```text
1.0
```

- **Method:** Compares the two inputs.

### `max`

- **In plain words:** Selects the larger of two numbers. Use it to apply a lower limit.

- **Call:**

```rust
fn max(self, other: Self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.
- `other` (type `Self`, unit -): Any float value in the same unit as `self`.

- **Result:** The larger value; `other` is returned when comparison is false, including a NaN input. The Rust type is `Self`.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::max(1.0_f64, 2.0);
println!("{result:?}");
```

Printed result:

```text
2.0
```

- **Method:** Compares the two inputs.

### `copysign`

- **In plain words:** Gives one number the sign of another. Use it to retain a direction after a size calculation.

- **Call:**

```rust
fn copysign(self, sign: Self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.
- `sign` (type `Self`, unit -): Any float value. Limits: Only its sign is used, so its unit does not matter.

- **Result:** The magnitude of `self` with the sign of `sign`, in the unit of `self`. The Rust type is `Self`.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::copysign(3.0_f64, -1.0);
println!("{result:?}");
```

Printed result:

```text
-3.0
```

- **Method:** Calls the libm sign-copy function.

### `round`

- **In plain words:** Finds the nearest whole number. Use it to count full turns in an angle calculation.

- **Call:**

```rust
fn round(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.

- **Result:** The nearest integer-valued float; halfway values round away from zero. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::round(2.5_f64);
println!("{result:?}");
```

Printed result:

```text
3.0
```

- **Method:** Calls the libm rounding function.

### `sqrt`

- **In plain words:** Finds the nonnegative number whose square gives the input. Use it to recover a length from a squared length.

- **Call:**

```rust
fn sqrt(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Nonnegative for a real result. Limits: Any physical unit is accepted, and no input check is made.

- **Result:** The square root; its unit is the square root of the input unit. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::sqrt(2.0_f64);
println!("{result:?}");
```

Printed result:

```text
1.4142135623730951
```

- **Method:** Calls the libm square-root function.

### `cbrt`

- **In plain words:** Finds the number whose cube gives the input. Use it to recover a length from a volume.

- **Call:**

```rust
fn cbrt(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.

- **Result:** The real cube root; its unit is the cube root of the input unit. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::cbrt(27.0_f64);
println!("{result:?}");
```

Printed result:

```text
3.0
```

- **Method:** Calls the libm cube-root function.

### `hypot`

- **In plain words:** Finds the length from two perpendicular parts. Use it to combine two components without first squaring large numbers.

- **Call:**

```rust
fn hypot(self, other: Self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.
- `other` (type `Self`, unit -): Any float value in the same unit as `self`.

- **Result:** The nonnegative hypotenuse in the input unit. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::hypot(3.0_f64, 4.0);
println!("{result:?}");
```

Printed result:

```text
5.0
```

- **Method:** Calls the libm scaled hypotenuse function.

### `exp`

- **In plain words:** Calculates exponential growth from a number. Use it for a mathematical growth factor.

- **Call:**

```rust
fn exp(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless. Limits: Any float value; no input check is made.

- **Result:** The dimensionless natural exponential. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::exp(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
2.7182818284590455
```

- **Method:** Calls the libm exponential function.

### `exp_m1`

- **In plain words:** Calculates exponential growth minus its starting value. Use it when the change is small.

- **Call:**

```rust
fn exp_m1(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless. Limits: Any float value; no input check is made.

- **Result:** The dimensionless natural exponential minus one. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::exp_m1(1.0e-5_f64);
println!("{result:?}");
```

Printed result:

```text
1.0000050000166668e-5
```

- **Method:** Calls libm expm1 to retain small differences.

### `ln`

- **In plain words:** Finds the number that gives the input through natural exponential growth. Use it to undo an exponential.

- **Call:**

```rust
fn ln(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless and positive for a finite real result. Limits: No input check is made.

- **Result:** The dimensionless natural logarithm. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::ln(10.0_f64);
println!("{result:?}");
```

Printed result:

```text
2.302585092994046
```

- **Method:** Calls the libm natural-logarithm function.

### `ln_1p`

- **In plain words:** Finds the logarithm of one plus a change. Use it when that change is small.

- **Call:**

```rust
fn ln_1p(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless and greater than -1 for a finite real result. Limits: No input check is made.

- **Result:** The dimensionless natural logarithm of one plus the input. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::ln_1p(1.0e-5_f64);
println!("{result:?}");
```

Printed result:

```text
9.999950000333332e-6
```

- **Method:** Calls libm log1p to retain small changes.

### `sin`

- **In plain words:** Finds the sine of an angle. Use it to find a sideways part of a direction.

- **Call:**

```rust
fn sin(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit rad): Angle in rad. Limits: Finite for a real result; no input check is made.

- **Result:** The dimensionless sine. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::sin(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
0.8414709848078965
```

- **Method:** Calls the libm sine function.

### `cos`

- **In plain words:** Finds the cosine of an angle. Use it to find the part of a direction along a reference axis.

- **Call:**

```rust
fn cos(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit rad): Angle in rad. Limits: Finite for a real result; no input check is made.

- **Result:** The dimensionless cosine. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::cos(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
0.5403023058681398
```

- **Method:** Calls the libm cosine function.

### `tan`

- **In plain words:** Finds the tangent of an angle. Use it to connect a slope to an angle.

- **Call:**

```rust
fn tan(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit rad): Angle in rad. Limits: Finite and away from odd multiples of pi/2 for a bounded real result; no input check is made.

- **Result:** The dimensionless tangent. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::tan(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
1.5574077246549023
```

- **Method:** Calls the libm tangent function.

### `asin`

- **In plain words:** Finds an angle from its sine. Use it when a known component ratio gives the direction.

- **Call:**

```rust
fn asin(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless in [-1, 1] for a real result. Limits: No input check is made.

- **Result:** An angle in [-pi/2, pi/2] rad. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::asin(0.5_f64);
println!("{result:?}");
```

Printed result:

```text
0.5235987755982989
```

- **Method:** Calls the libm inverse-sine function.

### `acos`

- **In plain words:** Finds an angle from its cosine. Use it to recover a direction from a known ratio.

- **Call:**

```rust
fn acos(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless in [-1, 1] for a real result. Limits: No input check is made.

- **Result:** An angle in [0, pi] rad. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::acos(0.5_f64);
println!("{result:?}");
```

Printed result:

```text
1.0471975511965979
```

- **Method:** Calls the libm inverse-cosine function.

### `atan`

- **In plain words:** Finds an angle from a slope. Use it when you only need a direction within half a turn.

- **Call:**

```rust
fn atan(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless. Limits: Any float value; no input check is made.

- **Result:** An angle in [-pi/2, pi/2] rad. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::atan(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
0.7853981633974483
```

- **Method:** Calls the libm inverse-tangent function.

### `atan2`

- **In plain words:** Finds a full direction from two components. Use it to keep the correct quadrant of an angle.

- **Call:**

```rust
fn atan2(self, other: Self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit -): The y component, in the same unit as `other`. Limits: Any float value; no input check is made.
- `other` (type `Self`, unit -): X component in the same unit as `self`. Limits: Any float value.

- **Result:** An angle in [-pi, pi] rad, including signed-zero rules. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::atan2(1.0_f64, -1.0);
println!("{result:?}");
```

Printed result:

```text
2.356194490192345
```

- **Method:** Calls the libm two-argument inverse-tangent function.

### `sinh`

- **In plain words:** Calculates the hyperbolic sine of a helper coordinate. Use it in an open-path calculation.

- **Call:**

```rust
fn sinh(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless. Limits: Any float value; no input check is made.

- **Result:** The dimensionless hyperbolic sine. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::sinh(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
1.1752011936438014
```

- **Method:** Calls the libm hyperbolic-sine function.

### `cosh`

- **In plain words:** Calculates the hyperbolic cosine of a helper coordinate. Use it in an open-path calculation.

- **Call:**

```rust
fn cosh(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless. Limits: Any float value; no input check is made.

- **Result:** The dimensionless hyperbolic cosine. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::cosh(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
1.543080634815244
```

- **Method:** Calls the libm hyperbolic-cosine function.

### `tanh`

- **In plain words:** Calculates the hyperbolic tangent of a helper coordinate. Use it to connect an open-path coordinate to an angle.

- **Call:**

```rust
fn tanh(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless. Limits: Any float value; no input check is made.

- **Result:** The dimensionless hyperbolic tangent in [-1, 1]. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::tanh(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
0.7615941559557649
```

- **Method:** Calls the libm hyperbolic-tangent function.

### `asinh`

- **In plain words:** Finds a helper coordinate from its hyperbolic sine. Use it to undo an open-path relation.

- **Call:**

```rust
fn asinh(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless. Limits: Any float value; no input check is made.

- **Result:** The dimensionless inverse hyperbolic sine. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::asinh(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
0.881373587019543
```

- **Method:** Calls the libm inverse-hyperbolic-sine function.

### `atanh`

- **In plain words:** Finds a helper coordinate from its hyperbolic tangent. Use it to undo a bounded open-path relation.

- **Call:**

```rust
fn atanh(self) -> Self  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit dimensionless): Dimensionless in (-1, 1) for a finite real result. Limits: No input check is made.

- **Result:** The dimensionless inverse hyperbolic tangent. The Rust type is `Self`.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::atanh(0.5_f64);
println!("{result:?}");
```

Printed result:

```text
0.5493061443340548
```

- **Method:** Calls the libm inverse-hyperbolic-tangent function.

### `is_nan`

- **In plain words:** Checks whether a number marks an invalid numerical result. Use it to detect NaN.

- **Call:**

```rust
fn is_nan(self) -> bool  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.

- **Result:** A Boolean, true only for NaN; no physical unit. The Rust type is `bool`.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::is_nan(f64::NAN);
println!("{result:?}");
```

Printed result:

```text
true
```

- **Method:** Uses the primitive float NaN check.

### `is_finite`

- **In plain words:** Checks whether a number has an ordinary finite value. Use it to reject infinity and NaN.

- **Call:**

```rust
fn is_finite(self) -> bool  // method of the Float trait
```

- **Inputs:**

- `self` (type `Self`, unit none): Any float value. Limits: Any physical unit is accepted, and no input check is made.

- **Result:** A Boolean, true for finite numbers; no physical unit. The Rust type is `bool`.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
let result = Float::is_finite(1.0_f64);
println!("{result:?}");
```

Printed result:

```text
true
```

- **Method:** Uses the primitive float finiteness check.

### `sgp4_init`

**In plain words:** Prepares an Earth satellite model from a parsed two-line element set. Use it for orbits whose recovered period is below 225 minutes.

**Call:**

```rust
pub fn sgp4_init(tle: &Tle, constants: GravityConstants) -> Result<Sgp4, Sgp4Error>
```

**Inputs:** A parsed `Tle` with angles in degrees and mean motion in rev/day, and `GravityConstants::Wgs72` (the default) or `Wgs84`.

**Result:** An immutable `Sgp4` model for TEME position in km and velocity in km/s.

**Errors:** Eccentricity is outside [0, 1), mean motion is not positive and finite, another used input is invalid, or the recovered period is 225 minutes or more. Deep-space orbits return `Sgp4Error::DeepSpaceNotSupported`.

**Example:**

```rust
use ricemath_orbit::{GravityConstants, sgp4_init, tle::parse_tle};
let tle = parse_tle(
    "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
    "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667",
)?;
let result = sgp4_init(&tle, GravityConstants::default());
println!("{}", result.is_ok());
```

Printed result:

```text
true
```

**Method:** Recovers mean motion and initializes the near-Earth secular gravity, drag and periodic coefficients of SGP4. SDP4 is not supported.

### `sgp4_propagate`

**In plain words:** Predicts an Earth satellite's position and velocity from its prepared model. Use positive or negative minutes from the element set's epoch.

**Call:**

```rust
pub fn sgp4_propagate(model: &Sgp4, minutes: f64) -> Result<State<f64>, Sgp4Error>
```

**Inputs:** An initialized `Sgp4` model and a finite time in minutes from the TLE epoch.

**Result:** `State<f64>` in the TEME frame of date, with position in km and velocity in km/s. The supported recovered period is below 225 minutes.

**Errors:** The time is nonfinite, the propagated eccentricity is invalid, the satellite has decayed, or the numerical solution fails. Errors return no state vector.

**Example:**

```rust
use ricemath_orbit::{GravityConstants, sgp4_init, tle::parse_tle};
let tle = parse_tle(
    "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
    "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667",
)?;
let model = sgp4_init(&tle, GravityConstants::default())?;
let state = ricemath_orbit::sgp4_propagate(&model, 360.0)?;
println!(
    "{}",
    state.r.iter().chain(state.v.iter()).all(|x| x.is_finite())
);
```

Printed result:

```text
true
```

**Method:** Applies secular gravity and drag, long-period corrections, a bounded Kepler solve and short-period corrections. Calls are independent of time order. No deep-space/SDP4 propagation is provided.

### `tle_checksum`

- **In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

- **Call:**

```rust
fn tle_checksum(line: &str) -> u8
```

- **Inputs:**

- `line` (type `&str`, unit text): the first 68 characters of the line. Limits: No input check is made; non-ASCII bytes count zero.

- **Result:** A digit from 0 to 9: the sum of all digits plus one for each minus sign, modulo 10. The Rust type is `u8`.

- **Errors:** It never fails.

- **Example:**

```rust
let digit = ricemath_orbit::tle::tle_checksum("1 -5-");
println!("{digit}");
```

Printed result:

```text
8
```

- **Method:** Adds the digits and minus signs of the text.

### `parse_tle`

- **In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

- **Call:**

```rust
fn parse_tle(line1: &str, line2: &str) -> Result<Tle, Error>
```

- **Inputs:**

- `line1` (type `&str`, unit text): line 1, 69 ASCII characters with a correct check digit.
- `line2` (type `&str`, unit text): line 2, 69 ASCII characters with a correct check digit and the same satellite number.

- **Result:** The fields in the units of the file: angles in degrees, mean motion in rev/day, drag term `bstar` in 1/earth radii, and the epoch as a four-digit year and a day of the year with fraction. The Rust type is `Tle`.

- **Errors:** `Error::InvalidInput` naming the first bad field, when a line has the wrong length, line number or check digit, or a field is not a number or is outside its limits.

- **Example:**

```rust
use ricemath_orbit::tle::{parse_tle, tle_checksum};
let b1 = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473";
let b2 = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130";
let l1 = format!("{b1}{}", tle_checksum(b1));
let l2 = format!("{b2}{}", tle_checksum(b2));
let tle = parse_tle(&l1, &l2).unwrap();
println!("{} {}", tle.satnum, tle.epoch_year);
```

Printed result:

```text
5 2000
```

- **Method:** Splits each line at fixed columns, checks the digit sum, and converts each decimal field.

### `cr3bp_mass_ratio`

- **In plain words:** Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

- **Call:**

```rust
pub fn cr3bp_mass_ratio<T: Float>(
    m1: T,
    m2: T,
) -> Result<T, Error>
```

- **Inputs:**

- `m1` (type `T`, unit see the description): mass of the larger body in any one unit. Limits: finite and greater than zero.
- `m2` (type `T`, unit see the description): mass of the smaller body in the same unit. Limits: finite, greater than zero and at most `m1`.

- **Result:** The ratio `m2/(m1+m2)`, a number in `(0, 1/2]`. The Rust type is `Result<T, Error>`.

- **Errors:** `m1` or `m2` breaks the limits above. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::three_body::cr3bp_mass_ratio;
let m = cr3bp_mass_ratio(81.0_f64, 1.0)?;
println!("{:?}", m);
```

Printed result:

```text
0.012195121951219513
```

- **Method:** Divides the smaller mass by the total mass.

### `cr3bp_acceleration`

- **In plain words:** Gives the acceleration of a small body in the rotating frame of two large bodies. Use it to integrate a path near the Earth and the Moon.

- **Call:**

```rust
pub fn cr3bp_acceleration<T: Float>(
    r: [T; 3],
    v: [T; 3],
    m: T,
) -> Result<[T; 3], Error>
```

- **Inputs:**

- `r` (type `[T; 3]`, unit see the description): position in distance units. Limits: three finite numbers, not at a body.
- `v` (type `[T; 3]`, unit see the description): velocity in the rotating frame. Limits: three finite numbers.
- `m` (type `T`, unit see the description): mass ratio. Limits: finite, greater than zero and at most 1/2.

- **Result:** The acceleration `[ax, ay, az]` in the same units. The Rust type is `Result<[T; 3], Error>`.

- **Errors:** An input breaks the limits above, or a value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::three_body::cr3bp_acceleration;
let a = cr3bp_acceleration([0.5_f64, 0.0, 0.0], [0.0, 0.0, 0.0], 0.012_150_585_609_624_04_f64)?;
println!("{:?}", a);
```

Printed result:

```text
[-3.2150772884349186, -0.0, -0.0]
```

- **Method:** Adds the two gravity terms, the centrifugal term and the Coriolis term.

### `jacobi_constant`

- **In plain words:** Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

- **Call:**

```rust
pub fn jacobi_constant<T: Float>(
    r: [T; 3],
    v: [T; 3],
    m: T,
) -> Result<T, Error>
```

- **Inputs:**

- `r` (type `[T; 3]`, unit see the description): position in distance units. Limits: three finite numbers, not at a body.
- `v` (type `[T; 3]`, unit see the description): velocity in the rotating frame. Limits: three finite numbers.
- `m` (type `T`, unit see the description): mass ratio. Limits: finite, greater than zero and at most 1/2.

- **Result:** The Jacobi constant, a number without unit. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or a value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::three_body::jacobi_constant;
let c = jacobi_constant([0.5_f64, 0.0, 0.0], [0.0, 0.0, 0.0], 0.012_150_585_609_624_04_f64)?;
println!("{:?}", c);
```

Printed result:

```text
4.157465044270684
```

- **Method:** Evaluates the closed form of the constant.

### `lagrange_points`

- **In plain words:** Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

- **Call:**

```rust
pub fn lagrange_points<T: Float>(
    m: T,
) -> Result<LagrangePoints<T>, Error>
```

- **Inputs:**

- `m` (type `T`, unit see the description): mass ratio. Limits: finite, greater than zero and at most 1/2.

- **Result:** The five points `l1` to `l5`, each as `[x, y, z]` in distance units. The Rust type is `Result<LagrangePoints<T>, Error>`.

- **Errors:** `m` breaks the limits above, or the search does not converge in 200 steps. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::three_body::lagrange_points;
let p = lagrange_points(0.012_150_585_609_624_04_f64)?;
println!("{:?}", p.l1);
```

Printed result:

```text
[0.8369151257723573, 0.0, 0.0]
```

- **Method:** Solves the x-axis acceleration for the three line points with Newton steps kept in a bracket.

### `cr3bp_angular_rate`

- **In plain words:** Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

- **Call:**

```rust
pub fn cr3bp_angular_rate<T: Float>(
    mu_total: T,
    a: T,
) -> Result<T, Error>
```

- **Inputs:**

- `mu_total` (type `T`, unit see the description): summed gravity strength in `m^3/s^2`. Limits: finite and greater than zero.
- `a` (type `T`, unit see the description): distance between the bodies in m. Limits: finite and greater than zero.

- **Result:** The angular rate in rad/s. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::three_body::cr3bp_angular_rate;
let n = cr3bp_angular_rate(4.035e14_f64, 3.844e8)?;
println!("{:?}", n);
```

Printed result:

```text
2.6653036929202187e-6
```

- **Method:** Takes the square root of `mu_total / a^3`.

### `cr3bp_to_si`

- **In plain words:** Changes a state from three-body units to metres and metres per second. Use it to show a result in SI units.

- **Call:**

```rust
pub fn cr3bp_to_si<T: Float>(
    state: State<T>,
    a: T,
    n: T,
) -> Result<State<T>, Error>
```

- **Inputs:**

- `state` (type `State<T>`, unit see the description): position and velocity in three-body units. Limits: finite numbers.
- `a` (type `T`, unit see the description): distance between the bodies in m. Limits: finite and greater than zero.
- `n` (type `T`, unit see the description): angular rate in rad/s. Limits: finite and greater than zero.

- **Result:** The state in m and m/s. The Rust type is `Result<State<T>, Error>`.

- **Errors:** An input breaks the limits above, or a value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::State;
use ricemath_orbit::three_body::cr3bp_to_si;
let s = cr3bp_to_si(State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] }, 3.844e8, 2.6653e-6)?;
println!("{:?}", s.v);
```

Printed result:

```text
[0.0, 1024.54132, 0.0]
```

- **Method:** Multiplies each part by its unit factor.

### `cr3bp_from_si`

- **In plain words:** Changes a state from metres and metres per second to three-body units. Use it to start an integration from SI data.

- **Call:**

```rust
pub fn cr3bp_from_si<T: Float>(
    state: State<T>,
    a: T,
    n: T,
) -> Result<State<T>, Error>
```

- **Inputs:**

- `state` (type `State<T>`, unit see the description): position in m and velocity in m/s. Limits: finite numbers.
- `a` (type `T`, unit see the description): distance between the bodies in m. Limits: finite and greater than zero.
- `n` (type `T`, unit see the description): angular rate in rad/s. Limits: finite and greater than zero.

- **Result:** The state in three-body units. The Rust type is `Result<State<T>, Error>`.

- **Errors:** An input breaks the limits above, or a value is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::State;
use ricemath_orbit::three_body::cr3bp_from_si;
let s = cr3bp_from_si(State { r: [3.844e8_f64, 0.0, 0.0], v: [0.0, 1000.0, 0.0] }, 3.844e8, 2.6653e-6)?;
println!("{:?}", s.v);
```

Printed result:

```text
[0.0, 0.9760465297778327, 0.0]
```

- **Method:** Divides each part by its unit factor.

### `cr3bp_time_to_si`

- **In plain words:** Changes a time from three-body units to seconds. Use it to read the length of a path.

- **Call:**

```rust
pub fn cr3bp_time_to_si<T: Float>(
    t: T,
    n: T,
) -> Result<T, Error>
```

- **Inputs:**

- `t` (type `T`, unit see the description): time in three-body units. Limits: finite.
- `n` (type `T`, unit see the description): angular rate in rad/s. Limits: finite and greater than zero.

- **Result:** The time in s. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::three_body::cr3bp_time_to_si;
let t = cr3bp_time_to_si(2.0_f64, 2.6653e-6)?;
println!("{:?}", t);
```

Printed result:

```text
750384.5720931977
```

- **Method:** Divides the time by the angular rate.

### `cr3bp_time_from_si`

- **In plain words:** Changes a time from seconds to three-body units. Use it to set the length of an integration.

- **Call:**

```rust
pub fn cr3bp_time_from_si<T: Float>(
    t: T,
    n: T,
) -> Result<T, Error>
```

- **Inputs:**

- `t` (type `T`, unit see the description): time in s. Limits: finite.
- `n` (type `T`, unit see the description): angular rate in rad/s. Limits: finite and greater than zero.

- **Result:** The time in three-body units. The Rust type is `Result<T, Error>`.

- **Errors:** An input breaks the limits above, or the result is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::three_body::cr3bp_time_from_si;
let t = cr3bp_time_from_si(750_000.0_f64, 2.6653e-6)?;
println!("{:?}", t);
```

Printed result:

```text
1.9989750000000002
```

- **Method:** Multiplies the time by the angular rate.

### `state_transition_matrix`

- **In plain words:** Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

- **Call:**

```rust
pub fn state_transition_matrix<T: Float>(
    state: State<T>,
    dt: T,
    mu: T,
) -> Result<Matrix6<T>, Error>
```

- **Inputs:**

- `state` (type `State<T>`, unit see the description): position in `L` and velocity in `L/t`. Limits: finite, position not zero.
- `dt` (type `T`, unit see the description): time step in `t`. Limits: finite, may be negative.
- `mu` (type `T`, unit see the description): gravity strength in `L^3/t^2`. Limits: finite and greater than zero.

- **Result:** A 6 by 6 matrix of numbers, row by row. The Rust type is `Result<Matrix6<T>, Error>`.

- **Errors:** An input breaks the limits above, or the propagation or an entry is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::State;
use ricemath_orbit::covariance::state_transition_matrix;
let m = state_transition_matrix(State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] }, 1.0, 1.0)?;
println!("{:?}", m[0]);
```

Printed result:

```text
[1.8969441478863978, 0.38682227139505565, 0.0, 1.228293256202952, 0.18887072961282655, 0.0]
```

- **Method:** Takes forward derivatives of the universal-variable step with the implicit derivative of the Kepler equation.

### `propagate_covariance`

- **In plain words:** Gives the covariance of an orbit state after some time. Use it to see how the error margin grows.

- **Call:**

```rust
pub fn propagate_covariance<T: Float>(
    state: State<T>,
    cov: Matrix6<T>,
    dt: T,
    mu: T,
) -> Result<Matrix6<T>, Error>
```

- **Inputs:**

- `state` (type `State<T>`, unit see the description): position in `L` and velocity in `L/t`. Limits: finite, position not zero.
- `cov` (type `Matrix6<T>`, unit see the description): 6 by 6 covariance of the state. Limits: finite, symmetric, no negative diagonal.
- `dt` (type `T`, unit see the description): time step in `t`. Limits: finite, may be negative.
- `mu` (type `T`, unit see the description): gravity strength in `L^3/t^2`. Limits: finite and greater than zero.

- **Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. The Rust type is `Result<Matrix6<T>, Error>`.

- **Errors:** An input breaks the limits above, or an entry is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::State;
use ricemath_orbit::covariance::propagate_covariance;
let p = [[1e-6_f64, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 1e-6, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1e-6, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1e-12, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0, 1e-12, 0.0], [0.0, 0.0, 0.0, 0.0, 0.0, 1e-12]];
let c = propagate_covariance(State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] }, p, 1.0, 1.0)?;
println!("{:?}", c[0]);
```

Printed result:

```text
[3.7480301142241572e-6, 1.2708656977741643e-6, 0.0, 3.3160847091451067e-6, 2.9481041667319185e-6, 0.0]
```

- **Method:** Multiplies the matrix, the covariance and the transposed matrix.

### `propagate_covariance_with_noise`

- **In plain words:** Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

- **Call:**

```rust
pub fn propagate_covariance_with_noise<T: Float>(
    state: State<T>,
    cov: Matrix6<T>,
    noise: Matrix6<T>,
    dt: T,
    mu: T,
) -> Result<Matrix6<T>, Error>
```

- **Inputs:**

- `state` (type `State<T>`, unit see the description): position in `L` and velocity in `L/t`. Limits: finite, position not zero.
- `cov` (type `Matrix6<T>`, unit see the description): 6 by 6 covariance of the state. Limits: finite, symmetric, no negative diagonal.
- `noise` (type `Matrix6<T>`, unit see the description): 6 by 6 process noise to add. Limits: finite, symmetric, no negative diagonal.
- `dt` (type `T`, unit see the description): time step in `t`. Limits: finite, may be negative.
- `mu` (type `T`, unit see the description): gravity strength in `L^3/t^2`. Limits: finite and greater than zero.

- **Result:** The 6 by 6 covariance after `dt`, symmetric to the last bit. The Rust type is `Result<Matrix6<T>, Error>`.

- **Errors:** An input breaks the limits above, or an entry is not finite. To correct it, change the input that the error names (`InvalidInput { name, reason }` gives the input name), or use values inside the limits above.

- **Example:**

```rust
use ricemath_orbit::State;
use ricemath_orbit::covariance::propagate_covariance_with_noise;
let p = [[1e-6_f64, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, 1e-6, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1e-6, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1e-12, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0, 1e-12, 0.0], [0.0, 0.0, 0.0, 0.0, 0.0, 1e-12]];
let c = propagate_covariance_with_noise(State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] }, p, p, 1.0, 1.0)?;
println!("{:?}", c[0]);
```

Printed result:

```text
[4.748030114224157e-6, 1.2708656977741643e-6, 0.0, 3.3160847091451067e-6, 2.9481041667319185e-6, 0.0]
```

- **Method:** Adds the noise matrix to `M P M^T`.

### `eccentric_from_mean_batch`

**In plain words:** Finds the helper-circle angles for a table of mean anomalies.

**Call:** `ricemath_orbit::batch::eccentric_from_mean_batch` takes one f64 slice per scalar input and a mutable output slice.

**Inputs:** Columns of `mean_anomaly` in radians and dimensionless `e` in `[0, 1)`; all lengths must equal the output length.

**Result:** Writes scalar results, with identical bits; returns `Result<(), BatchError>`.

**Errors:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written.

**Example:**

```rust
let mut out = [0.0; 2];
println!("{:?}", ricemath_orbit::batch::eccentric_from_mean_batch(&[0.25, 0.5], &[0.4, 0.4], &mut out));
```

```text
Ok(())
```

**Method:** Calls `eccentric_from_mean` once per row, without changing arithmetic order or using fused multiply-add.

### `true_from_mean_batch`

**In plain words:** Finds the direction angles for a table of mean anomalies.

**Call:** `ricemath_orbit::batch::true_from_mean_batch` takes one f64 slice per scalar input and a mutable output slice.

**Inputs:** Columns of `mean_anomaly` in radians and dimensionless nonnegative `e`; all lengths must equal the output length.

**Result:** Writes scalar results, with identical bits; returns `Result<(), BatchError>`.

**Errors:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written.

**Example:**

```rust
let mut out = [0.0; 2];
println!("{:?}", ricemath_orbit::batch::true_from_mean_batch(&[0.25, 0.5], &[0.4, 0.4], &mut out));
```

```text
Ok(())
```

**Method:** Calls `true_from_mean` once per row, without changing arithmetic order or using fused multiply-add.

### `stumpff_c2_batch`

**In plain words:** Finds the Stumpff c2 coefficients for a table of universal variables.

**Call:** `ricemath_orbit::batch::stumpff_c2_batch` takes one f64 slice per scalar input and a mutable output slice.

**Inputs:** Columns of dimensionless `psi`; all lengths must equal the output length.

**Result:** Writes scalar results, with identical bits; returns `Result<(), BatchError>`.

**Errors:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written.

**Example:**

```rust
let mut out = [0.0; 2];
println!("{:?}", ricemath_orbit::batch::stumpff_c2_batch(&[0.25, 0.5], &mut out));
```

```text
Ok(())
```

**Method:** Calls `stumpff_c2` once per row, without changing arithmetic order or using fused multiply-add.

### `cr3bp_angular_rate_batch`

**In plain words:** Finds the angular rates for a table of gravitational scales.

**Call:** `ricemath_orbit::batch::cr3bp_angular_rate_batch` takes one f64 slice per scalar input and a mutable output slice.

**Inputs:** Columns of positive `mu_total` in L^3/t^2 and positive separation `a` in L; all lengths must equal the output length.

**Result:** Writes scalar results, with identical bits; returns `Result<(), BatchError>`.

**Errors:** Input and output lengths differ, or a scalar row fails its input or calculation checks. Length errors leave the output untouched; row errors return the first failed index after the complete table is written.

**Example:**

```rust
let mut out = [0.0; 2];
println!("{:?}", ricemath_orbit::batch::cr3bp_angular_rate_batch(&[1.0, 2.0], &[0.5, 0.75], &mut out));
```

```text
Ok(())
```

**Method:** Calls `cr3bp_angular_rate` once per row, without changing arithmetic order or using fused multiply-add.

## Errors

All orbital functions return `Result<T, Error>` or a result struct wrapped in `Result`.
[Error](https://github.com/ricemath/ricemath-orbit/blob/main/src/error.rs) is non-exhaustive and implements `Display` and `core::error::Error`.

- `InvalidInput { name, reason }`: a nonfinite input or an input outside its domain.
  Checks run in argument order and report the first failure. Elliptic functions require
  `0 <= e < 1`; hyperbolic functions require `e > 1`; `true_from_mean` accepts `e >= 0`.
  Lengths such as radii and `p`, and `mu`, must be positive. Plane-change speeds must be
  nonnegative and their angle in `[0, pi]`. J2 rates require an ellipse.
- `NoValue { reason }`: valid inputs with no finite answer. Examples include a hyperbolic
  asymptote, an overflowing result, radial motion in state-to-element conversion, collinear
  Lambert endpoints, or an unattainable sun-synchronous node rate.
- `NoConvergence { reason }`: Kepler, universal-anomaly or Lambert iterations reach their limit.
  Propagation and `true_from_mean` pass through their solver errors.

See [the specs](https://github.com/ricemath/ricemath-orbit/blob/main/spec/) and each public function's rustdoc for exact domains and error rules.
Classical angles returned from a state use `i` in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`,
and `nu` in `(-pi, pi]`. Circular states use `argp = 0`; equatorial states use `raan = 0`.
Modified equinoctial elements avoid circular and equatorial singularities but are singular at `i = pi`.
Bounds involving mathematical pi can reject `f32::PI`, which lies above pi; see the function's spec.

## Number types

The sealed `Float` trait supports `f32` and `f64`. Choose the type with a suffix, such as `1.0_f64`
or `1.0_f32`. All scalar inputs to one call use the same type. Overflow limits are different for each type.
Each section above covers `f32` and `f64` together.

### The forms of a function

- `name` takes `f64`.
- `name_f32` takes `f32` and rounds one time, at the result.
- `name_u` takes measured numbers: a value and a `std_dev` for each input.
- `name_ratio` takes integers and exact ratios. The result is exact when the inputs are exact ratios; the result is `f64` otherwise. A 64-bit integer that `f64` cannot hold is an error, not a rounded value.

The list of the forms of every function is in `docs/number-forms.tsv`.

Example, the plain form and the `f32` form of `eccentric_from_mean`:

```rust
use ricemath_orbit::kepler::eccentric_from_mean;

println!("{:?}", eccentric_from_mean(1.0_f64, 0.5));   // Ok(1.4987011335178484)
println!("{:?}", eccentric_from_mean(1.0_f32, 0.5_f32)); // Ok(1.4987011)
```

Example, the ratio form, where `(1, 2)` is the ratio 1/2:

```rust
use ricemath_orbit::kepler::eccentric_from_mean_ratio;

println!("{:?}", eccentric_from_mean_ratio((1_i64, 2_i64), (1_i64, 2_i64))); // Ok(0.887862211570866)
```

## Numbers with an uncertainty

This section is optional. Everything above works without it.

Plain call:

```rust
let nu = true_from_mean(1.0_f64, 0.1)?;
```

The `Measured` type is shared by the ricemath libraries: it is the type `ricemath_core::measured::Measured`, and `ricemath_orbit::uncertain::Measured` is the same type, so a value goes from one library to another with no conversion.

Call with a measured number (value and standard deviation) for each input, in the same order:

```rust
let nu_u = true_from_mean_u(Measured::new(1.0_f64, 0.01)?, Measured::new(0.1_f64, 0.005)?)?;
```

The value is the same as the plain result, bit for bit. The guide [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side, warnings, unavailable outputs and correlated inputs.

## Accuracy

The authors compared the library with independent reference values.
[The validation report](https://github.com/ricemath/ricemath-orbit/blob/main/docs/validation-report.json) covers each function that has reference rows, for `f64` and, where the library has both, for `f32`.
A row is one scalar output, such as a field of a struct, or one error case.
The 28 root functions have 2,791 `f64` rows (405 error rows) and 2,776 `f32` rows (706 error rows).

- The main check compares each result with a value that the mpmath library calculated with 60 digits.
  The error is measured in units of the machine epsilon of the float type times the size of the result.
  For the 28 root functions the largest error is 49.92 of these units for `f64` and 4.562 for `f32`.
  Each row has its own bound. This is not a promise for every input.
- A second check compares some values with numerical integration at 35 digits.
- A third check compares 2,055 `f64` rows and 1,763 `f32` rows with numpy and scipy in `f64`. It covers some functions only.
- Round trips, conservation laws and limit cases are tested in [the Rust tests](https://github.com/ricemath/ricemath-orbit/blob/main/tests/).

## Sources

The library code is new. It is written from the mathematical relations of two-body motion, not from other code.

- Kepler's equation and Barker's equation, solved with safeguarded Newton steps.
- Universal variables with Stumpff functions, and the f and g functions, for propagation and for the Lambert transfer.
- The perifocal and equinoctial frames for the conversions between a state and orbit elements.
- Vis-viva, Hohmann and bi-elliptic burns, and first-order secular J2 rates.

The books and papers that the project names (Vallado; Izzo; Walker, Ireland and Owens) were not read for the code. The `Read` column of the citation table says `none` for them.
The libraries mpmath, numpy and scipy supply reference values for the checks. No source text of them was copied.
See [PROVENANCE.md](https://github.com/ricemath/ricemath-orbit/blob/main/PROVENANCE.md) for the citation table and the details.

### `edelbaum_delta_v_u`
**In plain words:** Estimates the uncertainty in `edelbaum_delta_v` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`edelbaum_delta_v`](#edelbaum_delta_v) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`edelbaum_delta_v`](#edelbaum_delta_v) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::edelbaum_delta_v_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn edelbaum_delta_v_u(
    v0: Measured<f64>,
    vf: Measured<f64>,
    di: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::edelbaum_delta_v_u(m(7.0, 0.01), m(7.0, 0.01), m(0.1, 0.0005)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `edelbaum_start_yaw_u`
**In plain words:** Estimates the uncertainty in `edelbaum_start_yaw` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`edelbaum_start_yaw`](#edelbaum_start_yaw) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`edelbaum_start_yaw`](#edelbaum_start_yaw) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::edelbaum_start_yaw_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn edelbaum_start_yaw_u(
    v0: Measured<f64>,
    vf: Measured<f64>,
    di: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::edelbaum_start_yaw_u(m(7.0, 0.01), m(7.0, 0.01), m(0.1, 0.0005)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `constant_acceleration_time_u`
**In plain words:** Estimates the uncertainty in `constant_acceleration_time` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`constant_acceleration_time`](#constant_acceleration_time) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`constant_acceleration_time`](#constant_acceleration_time) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::constant_acceleration_time_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn constant_acceleration_time_u(
    dv: Measured<f64>,
    a: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::constant_acceleration_time_u(m(3.0, 0.01), m(1.0e-3, 0.000_003)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `oberth_excess_speed_u`
**In plain words:** Estimates the uncertainty in `oberth_excess_speed` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`oberth_excess_speed`](#oberth_excess_speed) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`oberth_excess_speed`](#oberth_excess_speed) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::oberth_excess_speed_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn oberth_excess_speed_u(
    v_inf: Measured<f64>,
    dv: Measured<f64>,
    rp: Measured<f64>,
    mu: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::oberth_excess_speed_u(m(1.0, 0.002), m(1.0, 0.002), m(7000.0, 7.0), m(398_600.441_8, 0.4)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `ground_track_shift_u`
**In plain words:** Estimates the uncertainty in `ground_track_shift` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`ground_track_shift`](#ground_track_shift) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`ground_track_shift`](#ground_track_shift) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::ground_track_shift_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn ground_track_shift_u(
    period: Measured<f64>,
    omega: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::ground_track_shift_u(m(5400.0, 10.0), m(7.292_115_9e-5, 1.0e-7)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `repeat_ground_track_semi_major_axis_u`
**In plain words:** Estimates the uncertainty in `repeat_ground_track_semi_major_axis` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`repeat_ground_track_semi_major_axis`](#repeat_ground_track_semi_major_axis) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`repeat_ground_track_semi_major_axis`](#repeat_ground_track_semi_major_axis) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::repeat_ground_track_semi_major_axis_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn repeat_ground_track_semi_major_axis_u(
    revs: u32,
    days: u32,
    omega: Measured<f64>,
    mu: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::repeat_ground_track_semi_major_axis_u(15, 1, m(7.292_115_9e-5, 1.0e-8), m(398_600.441_8, 0.4)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `hill_drift_per_orbit_u`
**In plain words:** Estimates the uncertainty in `hill_drift_per_orbit` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`hill_drift_per_orbit`](#hill_drift_per_orbit) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`hill_drift_per_orbit`](#hill_drift_per_orbit) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::hill_drift_per_orbit_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn hill_drift_per_orbit_u(da: Measured<f64>) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::hill_drift_per_orbit_u(m(1.0, 0.003)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `hill_drift_rate_u`
**In plain words:** Estimates the uncertainty in `hill_drift_rate` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`hill_drift_rate`](#hill_drift_rate) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`hill_drift_rate`](#hill_drift_rate) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::hill_drift_rate_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn hill_drift_rate_u(
    n: Measured<f64>,
    da: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::hill_drift_rate_u(m(0.001, 0.000_003), m(10.0, 0.03)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `cr3bp_mass_ratio_u`
**In plain words:** Estimates the uncertainty in `cr3bp_mass_ratio` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`cr3bp_mass_ratio`](#cr3bp_mass_ratio) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`cr3bp_mass_ratio`](#cr3bp_mass_ratio) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::cr3bp_mass_ratio_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn cr3bp_mass_ratio_u(
    m1: Measured<f64>,
    m2: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::cr3bp_mass_ratio_u(m(81.0, 0.2), m(1.0, 0.003)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `cr3bp_angular_rate_u`
**In plain words:** Estimates the uncertainty in `cr3bp_angular_rate` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`cr3bp_angular_rate`](#cr3bp_angular_rate) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`cr3bp_angular_rate`](#cr3bp_angular_rate) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::cr3bp_angular_rate_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn cr3bp_angular_rate_u(
    mu_total: Measured<f64>,
    a: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::cr3bp_angular_rate_u(m(4.0e14, 1.0e12), m(3.84e8, 1.0e6)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `cr3bp_time_to_si_u`
**In plain words:** Estimates the uncertainty in `cr3bp_time_to_si` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`cr3bp_time_to_si`](#cr3bp_time_to_si) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`cr3bp_time_to_si`](#cr3bp_time_to_si) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::cr3bp_time_to_si_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn cr3bp_time_to_si_u(
    t: Measured<f64>,
    n: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::cr3bp_time_to_si_u(m(2.0, 0.005), m(0.5, 0.001)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `cr3bp_time_from_si_u`
**In plain words:** Estimates the uncertainty in `cr3bp_time_from_si` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`cr3bp_time_from_si`](#cr3bp_time_from_si) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`cr3bp_time_from_si`](#cr3bp_time_from_si) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_rest::cr3bp_time_from_si_u`. See the runnable Rust API example for this form.
**Call:**
```rust
pub fn cr3bp_time_from_si_u(
    t: Measured<f64>,
    n: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = ricemath_orbit::uncertain_rest::cr3bp_time_from_si_u(m(4.0, 0.01), m(0.5, 0.001)).unwrap();
assert!(r.std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `add_u`
**In plain words:** Estimates the uncertainty in `add` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`add`](#add) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of both vectors, in the units and frame of [`add`](#add).
**Result:** Three marginal results with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::add_u`.
**Sources:** [Method](https://github.com/ricemath/ricemath-orbit/blob/main/docs/methods/vector.md#add_u); complete.
**Call:**
```rust
pub fn add_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v| Measured::new(v, 0.01).unwrap();
let a = [m(3.0), m(4.0), m(1.0)];
let r = ricemath_orbit::uncertain_vectors::add_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
assert!(r[0].std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `sub_u`
**In plain words:** Estimates the uncertainty in `sub` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`sub`](#sub) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of both vectors, in the units and frame of [`sub`](#sub).
**Result:** Three marginal results with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::sub_u`.
**Sources:** [Method](https://github.com/ricemath/ricemath-orbit/blob/main/docs/methods/vector.md#sub_u); complete.
**Call:**
```rust
pub fn sub_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v| Measured::new(v, 0.01).unwrap();
let a = [m(3.0), m(4.0), m(1.0)];
let r = ricemath_orbit::uncertain_vectors::sub_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
assert!(r[0].std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `dot_u`
**In plain words:** Estimates the uncertainty in `dot` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`dot`](#dot) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of both vectors, in the units and frame of [`dot`](#dot).
**Result:** One result with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::dot_u`.
**Sources:** [Method](https://github.com/ricemath/ricemath-orbit/blob/main/docs/methods/vector.md#dot_u); complete.
**Call:**
```rust
pub fn dot_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v| Measured::new(v, 0.01).unwrap();
let a = [m(3.0), m(4.0), m(1.0)];
let r = ricemath_orbit::uncertain_vectors::dot_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
assert!(r.std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `cross_u`
**In plain words:** Estimates the uncertainty in `cross` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`cross`](#cross) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of both vectors, in the units and frame of [`cross`](#cross).
**Result:** Three marginal results with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::cross_u`.
**Sources:** [Method](https://github.com/ricemath/ricemath-orbit/blob/main/docs/methods/vector.md#cross_u); complete.
**Call:**
```rust
pub fn cross_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v| Measured::new(v, 0.01).unwrap();
let a = [m(3.0), m(4.0), m(1.0)];
let r = ricemath_orbit::uncertain_vectors::cross_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
assert!(r[0].std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `norm_u`
**In plain words:** Estimates the uncertainty in `norm` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; correlations between output components are not returned.
**How it fits:** Use [`norm`](#norm) for the value without uncertainty.
**Inputs:** A measured value and nonnegative standard deviation for each component of the vector, in the units and frame of [`norm`](#norm).
**Result:** One result with the plain value and its standard deviation in the same units.
**It fails when:** A result or standard deviation is not finite. At zero norm, any uncertain component has no single derivative.
**Method:** Analytic derivatives of the elementary vector identity, accumulated with `libm::hypot` for independent inputs.
**Precision:** Values match the plain call bit for bit. Standard deviations are local first-order approximations; use a full covariance calculation when correlations matter.
**Rust:** `ricemath_orbit::uncertain_vectors::norm_u`.
**Sources:** [Method](https://github.com/ricemath/ricemath-orbit/blob/main/docs/methods/vector.md#norm_u); complete.
**Call:**
```rust
pub fn norm_u(
    a: [Measured<f64>; 3],
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v| Measured::new(v, 0.01).unwrap();
let a = [m(3.0), m(4.0), m(1.0)];
let r = ricemath_orbit::uncertain_vectors::norm_u(a).unwrap();
assert!(r.std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `scale_u`
**In plain words:** Estimates the uncertainty in `scale` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`scale`](#scale) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`scale`](#scale) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_vectors::scale_u`. See the runnable Rust API example for this form.
**Sources:** [scale_u method](docs/methods/vector.md#scale); complete.
**Call:**
```rust
pub fn scale_u(
    s: Measured<f64>,
    a: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let a = [m(0.0, 0.0), m(7.5, 0.01), m(-0.5, 0.01)];
let r = ricemath_orbit::uncertain_vectors::scale_u(m(10.0, 0.1), a).unwrap();
assert!(r[1].std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `jacobi_constant_u`
**In plain words:** Estimates the uncertainty in `jacobi_constant` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`jacobi_constant`](#jacobi_constant) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`jacobi_constant`](#jacobi_constant) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_vectors::jacobi_constant_u`. See the runnable Rust API example for this form.
**Sources:** [jacobi_constant_u method](docs/methods/three_body.md#jacobi_constant); complete.
**Call:**
```rust
pub fn jacobi_constant_u(
    r: [Measured<f64>; 3],
    v: [Measured<f64>; 3],
    m: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = [m(0.5, 0.001), m(0.1, 0.001), m(0.0, 0.0)];
let v = [m(0.0, 0.001), m(0.5, 0.001), m(0.0, 0.0)];
let c = ricemath_orbit::uncertain_vectors::jacobi_constant_u(r, v, m(0.01215, 1e-5)).unwrap();
assert!(c.std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `cr3bp_acceleration_u`
**In plain words:** Estimates the uncertainty in `cr3bp_acceleration` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`cr3bp_acceleration`](#cr3bp_acceleration) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`cr3bp_acceleration`](#cr3bp_acceleration) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_vectors::cr3bp_acceleration_u`. See the runnable Rust API example for this form.
**Sources:** [cr3bp_acceleration_u method](docs/methods/three_body.md#cr3bp_acceleration); complete.
**Call:**
```rust
pub fn cr3bp_acceleration_u(
    r: [Measured<f64>; 3],
    v: [Measured<f64>; 3],
    m: Measured<f64>,
) -> Result<[Uncertain<f64>; 3], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = [m(0.5, 0.001), m(0.1, 0.001), m(0.0, 0.0)];
let v = [m(0.0, 0.001), m(0.5, 0.001), m(0.0, 0.0)];
let a = ricemath_orbit::uncertain_vectors::cr3bp_acceleration_u(r, v, m(0.01215, 1e-5)).unwrap();
assert!(a[0].std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `cw_propagate_u`
**In plain words:** Estimates the uncertainty in `cw_propagate` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`cw_propagate`](#cw_propagate) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`cw_propagate`](#cw_propagate) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_vectors::cw_propagate_u`. See the runnable Rust API example for this form.
**Sources:** [cw_propagate_u method](docs/methods/relative.md#cw_propagate); complete.
**Call:**
```rust
pub fn cw_propagate_u(
    r0: [Measured<f64>; 3],
    v0: [Measured<f64>; 3],
    n: Measured<f64>,
    t: Measured<f64>,
) -> Result<[Uncertain<f64>; 6], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r0 = [m(100.0, 0.1), m(-250.0, 0.1), m(40.0, 0.1)];
let v0 = [m(0.2, 0.001), m(-0.1, 0.001), m(0.05, 0.001)];
let s = ricemath_orbit::uncertain_vectors::cw_propagate_u(r0, v0, m(0.00113, 1e-6), m(1700.0, 1.0)).unwrap();
assert!(s[0].std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `cw_two_impulse_u`
**In plain words:** Estimates the uncertainty in `cw_two_impulse` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`cw_two_impulse`](#cw_two_impulse) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`cw_two_impulse`](#cw_two_impulse) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_vectors::cw_two_impulse_u`. See the runnable Rust API example for this form.
**Sources:** [cw_two_impulse_u method](docs/methods/relative.md#cw_two_impulse); complete.
**Call:**
```rust
pub fn cw_two_impulse_u(
    r0: [Measured<f64>; 3],
    v0: [Measured<f64>; 3],
    n: Measured<f64>,
    tof: Measured<f64>,
) -> Result<[Uncertain<f64>; 6], UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::uncertain::Measured;
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r0 = [m(100.0, 0.1), m(0.0, 0.1), m(0.0, 0.0)];
let v0 = [m(0.0, 0.001), m(0.0, 0.001), m(0.0, 0.0)];
let s = ricemath_orbit::uncertain_vectors::cw_two_impulse_u(r0, v0, m(0.0011, 1e-6), m(2000.0, 1.0)).unwrap();
assert!(s[0].std_dev >= 0.0);
println!("ok");
```
Printed result:
```text
ok
```

### `lambert_parabolic_time_u`
**In plain words:** Estimates the uncertainty in `lambert_parabolic_time` from independent measured inputs.
**More detail:** The returned value matches the plain calculation bit for bit. The standard deviation follows the first-order rule for independent inputs; it does not describe correlations between output components.
**How it fits:** Use [`lambert_parabolic_time`](#lambert_parabolic_time) when inputs are exact or when you propagate a full covariance separately.
**Inputs:** The real inputs of [`lambert_parabolic_time`](#lambert_parabolic_time) as `Measured<f64>` values with nonnegative standard deviations; settings retain their plain types and units.
**Result:** `Uncertain<f64>` for each output, containing the plain value, standard deviation in the same units, and an optional near-limit warning.
**It fails when:** The plain calculation fails, or a varied input has no single finite slope. `scale_u` uses the analytic derivative.
**Method:** First-order propagation for independent inputs, using checked central differences; `scale_u` uses `d(s a_i) = a_i ds + s da_i`.
**Precision:** The value is bit-identical to the plain call. Standard deviations are local linear approximations; use caller Monte Carlo for large input spreads, branch changes, or output correlations.
**Rust:** `ricemath_orbit::uncertain_vectors::lambert_parabolic_time_u`. See the runnable Rust API example for this form.
**Sources:** [lambert_parabolic_time_u method](docs/methods/lambert.md#lambert_parabolic_time); complete.
**Call:**
```rust
pub fn lambert_parabolic_time_u(
    r1: [Measured<f64>; 3],
    r2: [Measured<f64>; 3],
    mu: Measured<f64>,
    direction: Direction,
) -> Result<Uncertain<f64>, UncertainError>;
```
**Errors:** See **It fails when** above.
**Example:**
```rust
use ricemath_orbit::{Direction, uncertain::Measured, uncertain_vectors::lambert_parabolic_time_u};
let m = |v, s| Measured::new(v, s).unwrap();
let r1 = [m(7000.0, 7.0), m(0.0, 0.0), m(0.0, 0.0)];
let r2 = [m(0.0, 0.0), m(7000.0, 7.0), m(0.0, 0.0)];
let time = lambert_parabolic_time_u(r1, r2, m(398_600.441_8, 400.0), Direction::Prograde).unwrap();
assert!(time.std_dev > 0.0);
println!("ok");
```
Printed result:
```text
ok
```

## Release notes

**0.1.2 (2026-12-14)**

- Read the [plain-language function guide](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/functions.md) for input units, limits, results, and error causes for each public Rust function and float method.

**0.1.1 (2026-12-08)**

- This release provides the Rust two-body orbit API on crates.io as `ricemath-orbit`.
- Calculate with `f32` or `f64` values and handle invalid inputs through the `Error` type.

**0.1.0 (2026-12-08)**

- Calculate positions on circular, oval, and open paths with anomaly conversions and the Kepler and Barker equation solvers.
- Predict a later or earlier position and velocity with `propagate`.
- Convert position and velocity to classical or modified equinoctial orbit coordinates, and convert those coordinates back to position and velocity.
- Find departure and arrival velocities between two positions with `lambert`, for travel without a full revolution.
- Plan two-burn Hohmann transfers, three-burn bi-elliptic transfers, and changes of orbit plane.
- Estimate slow orbit changes from the central body's bulge with the first-order J2 calculations.
- Use all 28 orbital functions from the crate root, plus vector helpers and shared input and result types. Stumpff helper functions support universal-variable calculations.
- Use the Rust crate without the standard library through `no_std`. The crate allocates no memory and uses `libm` as its only dependency.
See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-orbit/issues).

Licence: `MIT OR Apache-2.0`. See [LICENSE-MIT](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE).

The [bibliography](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/bibliography.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
