# ricemath-orbit

**Languages:** [Rust](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orbit/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orbit/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orbit/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orbit/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-orbit/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orbit/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-orbit/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orbit/blob/main/docs/pages/under-construction.md#vb)

This library helps you calculate how a satellite moves around a planet.
It can tell you where the satellite will be after a given time.
It can also help you plan a change from one path to another.
Engineers, scientists, and students can use it in their programs.
For example, you can estimate where a satellite will be ten minutes after a measured position and speed.
Most calculations use gravity from one central body and ignore air resistance.
Some calculations also estimate the slow effect of a planet's bulge.

`ricemath-orbit` calculates two-body orbits in Rust. It is for engineers and scientists.
It solves the Kepler and Barker equations and propagates states with universal variables.
It also solves Lambert transfers, Hohmann and bi-elliptic maneuvers, plane changes and first-order J2 rates.
You use one length unit and one time unit, and angles in radians.

- `no_std`: the crate works without the standard library.
- No allocation: the library allocates nothing. It uses `libm` for transcendental math.
- No unsafe code in the Rust crate.
- `f32` and `f64` through the sealed `Float` trait.
- Every public function returns a `Result`, except the vector helpers and the `Float` methods.

## Install

Add the crate with Cargo:

```sh
cargo add ricemath-orbit
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-orbit = "0.1"
```

- **Versions:** the crate needs Rust 1.85 or later (edition 2024). The newest release is 0.1.1.
- **Platforms:** the crate has no platform-specific code. It works on every platform that Rust supports.
- **`no_std`:** use `ricemath-orbit = { version = "0.1", default-features = false }`. The default feature `std` is then off.
- **Import:** `use ricemath_orbit::{State, propagate};` Import other functions and types by name in the same way.

## Quick start

The first program propagates a circular orbit by a quarter period. Length, time and `mu` use normalized units.
The program prints the new state.

```rust
use ricemath_orbit::{State, propagate};

fn main() {
    // A circular orbit with radius 1 and mu = 1 has period 2 pi.
    let initial = State {
        r: [1.0_f64, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    match propagate(initial, core::f64::consts::FRAC_PI_2, 1.0) {
        Ok(next) => println!("{:?}", next),
        Err(error) => println!("error: {error}"),
    }
}
```

```text
State { r: [1.1102230246251565e-16, 1.0, 0.0], v: [-1.0, 1.1102230246251565e-16, 0.0] }
```

The second program shows an error. The eccentricity 1.5 is not valid for an oval path, so the call gives an `Error`.

```rust
use ricemath_orbit::true_from_eccentric;

fn main() {
    // An oval path needs 0 <= e < 1, so e = 1.5 is not valid.
    match true_from_eccentric(1.0_f64, 1.5) {
        Ok(nu) => println!("true anomaly: {nu}"),
        Err(error) => println!("error: {error}"),
    }
}
```

```text
error: invalid input e: must be finite, at least 0 and less than 1
```

## Functions

Use the [guide index and question-to-function map](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/index.md) to choose a calculation.

- [Convert anomalies and solve Kepler and Barker equations](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/solve-kepler-and-barker-equations.md).
- [Compute Stumpff functions c2 and c3](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/compute-stumpff-functions.md).
- [Propagate a Cartesian state with universal variables](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/propagate-orbit-with-universal-variables.md).
- [Convert Cartesian states, classical and modified equinoctial elements](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/convert-orbital-elements.md).
- [Solve a Lambert transfer with universal variables](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/solve-lambert-transfer.md).
- [Compute Hohmann, bi-elliptic transfers and plane changes](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/compute-orbit-transfer-maneuvers.md).
- [Compute J2 secular rates and sun-synchronous inclination](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/compute-j2-rates-and-sun-synchronous-inclination.md).

Each function that [the crate root](https://github.com/ricemath/ricemath-orbit/blob/main/src/lib.rs) exports is in the table below. Each function returns a `Result`.
Use one length unit `L` and one time unit `t` for all inputs. `mu` is the gravitational parameter in `L^3/t^2`.
For example, with km and s, `mu` is in km³/s² and velocities are in km/s.
All angles are in radians. Eccentricity `e`, hyperbolic anomaly `H`, hyperbolic mean anomaly
and parabolic mean anomaly are dimensionless. Elliptic `E`, elliptic `M` and true anomaly `nu`
are angles. The library does no unit conversion.

`State` contains position `r` in `L` and velocity `v` in `L/t`.
`Classical` contains semi-latus rectum `p` in `L`, dimensionless `e`, and angles `i`, `raan`,
`argp`, `nu` in rad. `Equinoctial` contains `p` in `L`, dimensionless `f`, `g`, `h`, `k`,
and true longitude `l` in rad. The table uses these units wherever those types appear.


The table lists the functions that the crate root exports. Each name links to its section.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`true_from_eccentric`](#true_from_eccentric) | `nu` (rad) | `E` (rad), `e` (dimensionless) | Ellipse; keeps turns. |
| [`eccentric_from_true`](#eccentric_from_true) | `E` (rad) | `nu` (rad), `e` (dimensionless) | Ellipse; keeps turns. |
| [`mean_from_eccentric`](#mean_from_eccentric) | `M` (rad) | `E` (rad), `e` (dimensionless) | Stable form of Kepler's equation. |
| [`true_from_hyperbolic`](#true_from_hyperbolic) | `nu` (rad) | `H`, `e` (dimensionless) | Hyperbolic half-angle map. |
| [`hyperbolic_from_true`](#hyperbolic_from_true) | `H` (dimensionless) | `nu` (rad), `e` (dimensionless) | Requires a point inside the asymptotes. |
| [`mean_from_hyperbolic`](#mean_from_hyperbolic) | `M` (dimensionless) | `H`, `e` (dimensionless) | Hyperbolic Kepler equation. |
| [`eccentric_from_mean`](#eccentric_from_mean) | `E` (rad) | `M` (rad), `e` (dimensionless) | Elliptic Kepler equation; safeguarded Newton steps. |
| [`hyperbolic_from_mean`](#hyperbolic_from_mean) | `H` (dimensionless) | `M`, `e` (dimensionless) | Hyperbolic Kepler equation; safeguarded Newton steps. |
| [`true_from_parabolic_mean`](#true_from_parabolic_mean) | `nu` (rad) | Parabolic `M` (dimensionless) | Solves Barker's equation. |
| [`parabolic_mean_from_true`](#parabolic_mean_from_true) | Parabolic `M` (dimensionless) | `nu` (rad) | Barker map: `D + D^3/3`, `D = tan(nu/2)`. |
| [`true_from_mean`](#true_from_mean) | `nu` (rad) | `M` (rad for ellipse, dimensionless otherwise), `e` (dimensionless) | Selects the conic; `e = 1` uses Barker's equation. |
| [`universal_anomaly`](#universal_anomaly) | `chi` (`sqrt(L)`) | `r0` (`L`), `rv0 = r·v` (`L^2/t`), `alpha` (`1/L`), `dt` (`t`), `mu` (`L^3/t^2`) | `alpha = 2/r0 - v^2/mu`; all conics. |
| [`propagate`](#propagate) | `State` (`L`, `L/t`) | `State` (`L`, `L/t`), `dt` (`t`), `mu` (`L^3/t^2`) | Universal-variable f and g propagation; negative steps allowed. |
| [`classical_to_state`](#classical_to_state) | `State` (`L`, `L/t`) | `Classical` (units above), `mu` (`L^3/t^2`) | Semi-latus rectum allows every conic. |
| [`state_to_classical`](#state_to_classical) | `Classical` (units above) | `State` (`L`, `L/t`), `mu` (`L^3/t^2`) | Radial motion has no element set. |
| [`equinoctial_to_state`](#equinoctial_to_state) | `State` (`L`, `L/t`) | `Equinoctial` (units above), `mu` (`L^3/t^2`) | Requires positive conic radius. |
| [`state_to_equinoctial`](#state_to_equinoctial) | `Equinoctial` (units above) | `State` (`L`, `L/t`), `mu` (`L^3/t^2`) | Singular for radial motion or inclination pi. |
| [`classical_to_equinoctial`](#classical_to_equinoctial) | `Equinoctial` (units above) | `Classical` (units above) | True longitude keeps turns. |
| [`equinoctial_to_classical`](#equinoctial_to_classical) | `Classical` (units above) | `Equinoctial` (units above) | Returns principal angular ranges. |
| [`lambert`](#lambert) | Endpoint velocities `v1`, `v2` (`L/t`) | `r1`, `r2` (`L`), `tof` (`t`), `mu` (`L^3/t^2`), `Direction` | Universal variables; no full revolution. |
| [`hohmann`](#hohmann) | Signed `dv1`, `dv2` (`L/t`), `tof` (`t`) | Circular radii `r1`, `r2` (`L`), `mu` (`L^3/t^2`) | Coplanar circular orbits; inward burns are negative. |
| [`bielliptic`](#bielliptic) | Signed `dv1`, `dv2`, `dv3` (`L/t`), `tof` (`t`) | `r1`, `rb`, `r2` (`L`), `mu` (`L^3/t^2`) | Intermediate apoapsis `rb` must reach both radii. |
| [`plane_change`](#plane_change) | Delta-v magnitude (`L/t`) | Speed `v` (`L/t`), `angle` (rad) | Equal speeds before and after. |
| [`combined_plane_change`](#combined_plane_change) | Delta-v magnitude (`L/t`) | Speeds `v1`, `v2` (`L/t`), `angle` (rad) | Changes speed and plane together. |
| [`j2_rates`](#j2_rates) | Node, periapsis, mean-anomaly rates (rad/t) | `a`, `r_eq` (`L`), `e`, `j2` (dimensionless), `i` (rad), `mu` (`L^3/t^2`) | First-order J2; mean-anomaly rate includes mean motion. |
| [`sun_synchronous_inclination`](#sun_synchronous_inclination) | Inclination (rad) | `a`, `r_eq` (`L`), `e`, `j2` (dimensionless), `raan_dot` (rad/t), `mu` (`L^3/t^2`) | Caller supplies desired node rate. |
| [`stumpff_c2`](#stumpff_c2) | `c2` (dimensionless) | `psi = alpha chi^2` (dimensionless) | Series near zero; `c2(0) = 1/2`. |
| [`stumpff_c3`](#stumpff_c3) | `c3` (dimensionless) | `psi = alpha chi^2` (dimensionless) | Series near zero; `c3(0) = 1/6`. |

These functions are in modules, not at the crate root: [`time_of_flight`](#time_of_flight), [`true_at_time`](#true_at_time), [`propagate_j2_secular`](#propagate_j2_secular), [`classical_to_delaunay`](#classical_to_delaunay), [`delaunay_to_classical`](#delaunay_to_classical), [`flight_path_angle`](#flight_path_angle), [`radius_at_true`](#radius_at_true), [`speed_at_true`](#speed_at_true), [`true_at_radius`](#true_at_radius), [`mean_longitude_from_true`](#mean_longitude_from_true), [`eccentric_longitude_from_mean`](#eccentric_longitude_from_mean), [`true_longitude_from_mean`](#true_longitude_from_mean), [`lambert_multi`](#lambert_multi), [`lambert_min_energy`](#lambert_min_energy), [`lambert_parabolic_time`](#lambert_parabolic_time), [`departure_delta_v`](#departure_delta_v), [`phasing`](#phasing), [`rendezvous_phase_angle`](#rendezvous_phase_angle), [`nodal_period`](#nodal_period), [`apsidal_period`](#apsidal_period), [`sun_synchronous_semi_major_axis`](#sun_synchronous_semi_major_axis), [`add`](#add), [`sub`](#sub), [`scale`](#scale), [`dot`](#dot), [`cross`](#cross), [`norm`](#norm), [`to_f64`](#to_f64), [`abs`](#abs), [`min`](#min), [`max`](#max), [`copysign`](#copysign), [`round`](#round), [`sqrt`](#sqrt), [`cbrt`](#cbrt), [`hypot`](#hypot), [`exp`](#exp), [`exp_m1`](#exp_m1), [`ln`](#ln), [`ln_1p`](#ln_1p), [`sin`](#sin), [`cos`](#cos), [`tan`](#tan), [`asin`](#asin), [`acos`](#acos), [`atan`](#atan), [`atan2`](#atan2), [`sinh`](#sinh), [`cosh`](#cosh), [`tanh`](#tanh), [`asinh`](#asinh), [`atanh`](#atanh), [`is_nan`](#is_nan), [`is_finite`](#is_finite).

### `true_from_eccentric`

- **In plain words:** Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

- **Call:**

```rust,ignore
pub fn true_from_eccentric<T: Float>(eccentric_anomaly: T, e: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | `T` | rad | eccentric anomaly | any finite value |
| `e` | `T` | dimensionless | eccentricity | finite in `[0, 1)` |

- **Result:** True anomaly in rad, with full turns retained.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::true_from_eccentric;
println!("{:?}", true_from_eccentric(1.0_f64, 0.5));
```

```text
Ok(1.515548152879973)
```

- **Method:** Uses a half-angle correction that stays accurate near a parabola.

### `eccentric_from_true`

- **In plain words:** Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

- **Call:**

```rust,ignore
pub fn eccentric_from_true<T: Float>(true_anomaly: T, e: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | `T` | rad | true anomaly | any finite value |
| `e` | `T` | dimensionless | eccentricity | finite in `[0, 1)` |

- **Result:** Eccentric anomaly in rad, with full turns retained.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::eccentric_from_true;
println!("{:?}", eccentric_from_true(1.0_f64, 0.5));
```

```text
Ok(0.6110637027332448)
```

- **Method:** Uses the inverse half-angle correction.

### `mean_from_eccentric`

- **In plain words:** Turns an oval path location into a time coordinate. Use it to connect that location to time.

- **Call:**

```rust,ignore
pub fn mean_from_eccentric<T: Float>(eccentric_anomaly: T, e: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `eccentric_anomaly` | `T` | rad | eccentric anomaly | any finite value |
| `e` | `T` | dimensionless | eccentricity | finite in `[0, 1)` |

- **Result:** Elliptic mean anomaly in rad, with full turns retained.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::mean_from_eccentric;
println!("{:?}", mean_from_eccentric(1.0_f64, 0.5));
```

```text
Ok(0.5792645075960517)
```

- **Method:** Evaluates Kepler's equation with a series near zero.

### `true_from_hyperbolic`

- **In plain words:** Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

- **Call:**

```rust,ignore
pub fn true_from_hyperbolic<T: Float>(hyperbolic_anomaly: T, e: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | `T` | dimensionless | hyperbolic anomaly | any finite value |
| `e` | `T` | dimensionless | eccentricity | finite and greater than one |

- **Result:** True anomaly in rad.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::true_from_hyperbolic;
println!("{:?}", true_from_hyperbolic(1.0_f64, 1.5));
```

```text
Ok(1.6035725800359886)
```

- **Method:** Uses hyperbolic half-angle functions.

### `hyperbolic_from_true`

- **In plain words:** Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

- **Call:**

```rust,ignore
pub fn hyperbolic_from_true<T: Float>(true_anomaly: T, e: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | `T` | none | true anomaly | it must lie strictly between the hyperbola's asymptotes in rad; any finite value |
| `e` | `T` | dimensionless | eccentricity | finite and greater than one |

- **Result:** Dimensionless hyperbolic anomaly.

- **Errors:** An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::hyperbolic_from_true;
println!("{:?}", hyperbolic_from_true(1.0_f64, 1.5));
```

```text
Ok(0.49871349586141556)
```

- **Method:** Uses the inverse hyperbolic half-angle relation.

### `mean_from_hyperbolic`

- **In plain words:** Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

- **Call:**

```rust,ignore
pub fn mean_from_hyperbolic<T: Float>(hyperbolic_anomaly: T, e: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hyperbolic_anomaly` | `T` | dimensionless | hyperbolic anomaly | any finite value |
| `e` | `T` | dimensionless | eccentricity | finite and greater than one |

- **Result:** Dimensionless hyperbolic mean anomaly.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::mean_from_hyperbolic;
println!("{:?}", mean_from_hyperbolic(1.0_f64, 1.5));
```

```text
Ok(0.7628017904657022)
```

- **Method:** Evaluates the hyperbolic Kepler relation with a series near zero.

### `eccentric_from_mean`

- **In plain words:** Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

- **Call:**

```rust,ignore
pub fn eccentric_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | `T` | rad | elliptic mean anomaly | any finite value |
| `e` | `T` | dimensionless | eccentricity | finite in `[0, 1)` |

- **Result:** Eccentric anomaly in rad, with full turns retained.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::eccentric_from_mean;
println!("{:?}", eccentric_from_mean(1.0_f64, 0.5));
```

```text
Ok(1.4987011335178484)
```

- **Method:** Solves Kepler's equation with bounded Newton steps.

### `hyperbolic_from_mean`

- **In plain words:** Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

- **Call:**

```rust,ignore
pub fn hyperbolic_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | `T` | dimensionless | hyperbolic mean anomaly | any finite value |
| `e` | `T` | dimensionless | eccentricity | finite and greater than one |

- **Result:** Dimensionless hyperbolic anomaly.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::hyperbolic_from_mean;
println!("{:?}", hyperbolic_from_mean(1.0_f64, 1.5));
```

```text
Ok(1.1616354445046073)
```

- **Method:** Solves the hyperbolic Kepler equation with bounded Newton steps.

### `true_from_parabolic_mean`

- **In plain words:** Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

- **Call:**

```rust,ignore
pub fn true_from_parabolic_mean<T: Float>(mean_anomaly: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | `T` | dimensionless | parabolic mean anomaly from Barker's equation | any finite value |

- **Result:** True anomaly in rad.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::true_from_parabolic_mean;
println!("{:?}", true_from_parabolic_mean(1.0_f64));
```

```text
Ok(1.3709196210464487)
```

- **Method:** Solves Barker's cubic relation with inverse hyperbolic functions.

### `parabolic_mean_from_true`

- **In plain words:** Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

- **Call:**

```rust,ignore
pub fn parabolic_mean_from_true<T: Float>(true_anomaly: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_anomaly` | `T` | rad | true anomaly, with magnitude less than mathematical pi | any finite value |

- **Result:** Dimensionless parabolic mean anomaly.

- **Errors:** The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; `f64::PI` lies inside mathematical pi, while `f32::PI` lies outside. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::parabolic_mean_from_true;
println!("{:?}", parabolic_mean_from_true(1.0_f64));
```

```text
Ok(0.6006498288743455)
```

- **Method:** Evaluates Barker's equation from the tangent of half the angle.

### `true_from_mean`

- **In plain words:** Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

- **Call:**

```rust,ignore
pub fn true_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_anomaly` | `T` | none | finite mean anomaly | rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola |
| `e` | `T` | dimensionless | eccentricity | finite and at least zero |

- **Result:** True anomaly in rad; full turns are retained for an ellipse.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::true_from_mean;
println!("{:?}", true_from_mean(1.0_f64, 0.5));
```

```text
Ok(2.030806214849156)
```

- **Method:** Selects the elliptic, parabolic, or hyperbolic solver from eccentricity.

### `time_of_flight`

- **In plain words:** Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

- **Call:**

```rust,ignore
pub fn time_of_flight<T: Float>(p: T, e: T, nu1: T, nu2: T, mu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | `L` | semi-latus rectum | finite and greater than zero |
| `e` | `T` | dimensionless | eccentricity | finite and at least zero |
| `nu1` | `T` | rad | starting true anomaly | any finite value |
| `nu2` | `T` | rad | ending true anomaly | any finite value |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Time in `t`; in `[0, period)` for an ellipse, and signed for an open path.

- **Errors:** An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::kepler::time_of_flight;
println!(
    "{:?}",
    time_of_flight(7000.0_f64, 0.01, 0.0, 1.0, 398_600.441_8_f64)
);
```

```text
Ok(912.2256865676876)
```

- **Method:** Converts endpoint angles to mean anomalies and divides their difference by mean motion.

### `true_at_time`

- **In plain words:** Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

- **Call:**

```rust,ignore
pub fn true_at_time<T: Float>(p: T, e: T, nu0: T, dt: T, mu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | `L` | semi-latus rectum | finite and greater than zero |
| `e` | `T` | dimensionless | eccentricity | finite and at least zero |
| `nu0` | `T` | rad | starting true anomaly | any finite value |
| `dt` | `T` | `t` | time step | finite, with either sign or zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** True anomaly in `(-pi, pi]` rad.

- **Errors:** An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::kepler::true_at_time;
println!(
    "{:?}",
    true_at_time(7000.0_f64, 0.01, 0.0, 600.0, 398_600.441_8_f64)
);
```

```text
Ok(0.6588798735375457)
```

- **Method:** Advances mean anomaly with time and solves for true anomaly.

### `universal_anomaly`

- **In plain words:** Finds the shared helper coordinate for travel during a time step. Use it when you build a position calculation that must handle every path shape.

- **Call:**

```rust,ignore
pub fn universal_anomaly<T: Float>(r0: T, rv0: T, alpha: T, dt: T, mu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r0` | `T` | `L` | starting radius | finite and greater than zero |
| `rv0` | `T` | `L^2/t` | starting position dot velocity | any finite value |
| `alpha` | `T` | none | reciprocal semi-major axis in `1/L`, calculated as `2/r0 - speed^2/mu` | any finite value |
| `dt` | `T` | `t` | time step | finite, with either sign or zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Universal anomaly `chi` in `sqrt(L)`.

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::universal_anomaly;
println!(
    "{:?}",
    universal_anomaly(7000.0_f64, 0.0, 1.0 / 7000.0, 600.0, 398_600.441_8_f64)
);
```

```text
Ok(54.115552679390774)
```

- **Method:** Solves the universal Kepler equation with a widening interval and bounded Newton steps.

### `propagate`

- **In plain words:** Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

- **Call:**

```rust,ignore
pub fn propagate<T: Float>(state: State<T>, dt: T, mu: T) -> Result<State<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `State<T>` | none | state input, with the fields and limits above | none |
| `dt` | `T` | `t` | time step | finite, with either sign or zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** A state with position in `L` and velocity in `L/t`, in the input frame.

  - `State<T>`: a position and a velocity. Fields:

| Field | Type | Meaning |
|---|---|---|
| `r` | `[T; 3]` | position `[x, y, z]`, in `L` |
| `v` | `[T; 3]` | velocity `[vx, vy, vz]`, in `L/t` |

- **Errors:** An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::{State, propagate};
let state = State {
    r: [7000.0_f64, 0.0, 0.0],
    v: [0.0, 7.5, 1.0],
};
println!("{:?}", propagate(state, 600.0, 398_600.441_8_f64));
```

```text
Ok(State { r: [5586.831196684403, 4193.030828648108, 559.070777153081], v: [-4.542928791198423, 5.9875371831538775, 0.7983382910871837] })
```

- **Method:** Uses the universal anomaly and Lagrange position and velocity coefficients.

### `propagate_j2_secular`

- **In plain words:** Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

- **Call:**

```rust,ignore
pub fn propagate_j2_secular<T: Float>(elements: Classical<T>, dt: T, mu: T, j2: T, r_eq: T) -> Result<Classical<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Classical<T>` | none | elliptic classical input, with the fields and limits above | none |
| `dt` | `T` | `t` | time step | finite, with either sign or zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | `T` | dimensionless | bulge coefficient | any finite value |
| `r_eq` | `T` | `L` | central body equatorial radius | finite and greater than zero |

- **Result:** Classical mean elements; `p`, `e`, and `i` stay fixed; `raan` and `argp` are in `[0, 2 pi)`, and `nu` is in `(-pi, pi]` rad.

  - `Classical<T>`: classical orbit elements. They use the semi-latus rectum `p`, so they work for every conic. Fields:

| Field | Type | Meaning |
|---|---|---|
| `p` | `T` | semi-latus rectum, in `L`; greater than 0 |
| `e` | `T` | eccentricity; dimensionless; at least 0 |
| `i` | `T` | inclination, in rad |
| `raan` | `T` | right ascension of the ascending node, in rad |
| `argp` | `T` | argument of periapsis, in rad |
| `nu` | `T` | true anomaly, in rad |

- **Errors:** An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::Classical;
use ricemath_orbit::propagate::propagate_j2_secular;
let elements = Classical {
    p: 7000.0_f64,
    e: 0.01,
    i: 0.9,
    raan: 0.5,
    argp: 1.0,
    nu: 0.3,
};
println!(
    "{:?}",
    propagate_j2_secular(
        elements,
        600.0,
        398_600.441_8_f64,
        1.082_63e-3_f64,
        6_378.137_f64
    )
);
```

```text
Ok(Classical { p: 7000.0, e: 0.01, i: 0.9, raan: 0.49945801305654897, argp: 1.0004063070243716, nu: 0.9571896365318096 })
```

- **Method:** Advances node, periapsis, and mean anomaly with first-order J2 rates, then solves Kepler's equation.

### `classical_to_state`

- **In plain words:** Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

- **Call:**

```rust,ignore
pub fn classical_to_state<T: Float>(elements: Classical<T>, mu: T) -> Result<State<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Classical<T>` | none | classical input, with the fields and limits above | none |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** A state with position in `L` and velocity in `L/t`.

- **Errors:** An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::{Classical, classical_to_state};
let elements = Classical {
    p: 7000.0_f64,
    e: 0.01,
    i: 0.9,
    raan: 0.5,
    argp: 1.0,
    nu: 0.3,
};
println!("{:?}", classical_to_state(elements, 398_600.441_8_f64));
```

```text
Ok(State { r: [-363.3508536973764, 4533.848700346367, 5233.470139513543], v: [-7.0503945391489555, -2.3929804940048434, 1.613130105478119] })
```

- **Method:** Builds radial and sideways vectors in the orbit plane and rotates them into the reference frame.

### `state_to_classical`

- **In plain words:** Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

- **Call:**

```rust,ignore
pub fn state_to_classical<T: Float>(state: State<T>, mu: T) -> Result<Classical<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `State<T>` | none | state input, with the fields and limits above | none |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Classical elements with the units and principal angle ranges above.

- **Errors:** An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::{State, state_to_classical};
let state = State {
    r: [7000.0_f64, 0.0, 0.0],
    v: [0.0, 7.5, 1.0],
};
println!("{:?}", state_to_classical(state, 398_600.441_8_f64));
```

```text
Ok(Classical { p: 7037.7493495291965, e: 0.0053927642184565805, i: 0.13255153229667402, raan: 0.0, argp: 0.0, nu: 0.0 })
```

- **Method:** Uses angular momentum and the eccentricity vector.

### `equinoctial_to_state`

- **In plain words:** Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

- **Call:**

```rust,ignore
pub fn equinoctial_to_state<T: Float>(elements: Equinoctial<T>, mu: T) -> Result<State<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Equinoctial<T>` | none | equinoctial input, with the fields and limits above | none |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** A state with position in `L` and velocity in `L/t`.

  - `Equinoctial<T>`: modified equinoctial elements. They have no singularity at `e = 0` or `i = 0`. They are singular at `i = pi`. Fields:

| Field | Type | Meaning |
|---|---|---|
| `p` | `T` | semi-latus rectum, in `L`; greater than 0 |
| `f` | `T` | `x` part of the eccentricity vector; dimensionless |
| `g` | `T` | `y` part of the eccentricity vector; dimensionless |
| `h` | `T` | `x` part of the node vector `tan(i/2) (cos(raan), sin(raan))`; dimensionless |
| `k` | `T` | `y` part of the node vector; dimensionless |
| `l` | `T` | true longitude `raan + argp + nu`, in rad |

- **Errors:** An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::{Equinoctial, equinoctial_to_state};
let elements = Equinoctial {
    p: 7000.0_f64,
    f: 0.01,
    g: 0.02,
    h: 0.1,
    k: 0.05,
    l: 0.3,
};
println!("{:?}", equinoctial_to_state(elements, 398_600.441_8_f64));
```

```text
Ok(State { r: [6573.117305330287, 2061.9419540470944, -248.02363516314924], v: [-2.29722911592665, 7.117074234536016, 1.674063552911259] })
```

- **Method:** Builds the equinoctial frame and evaluates the position and velocity in it.

### `state_to_equinoctial`

- **In plain words:** Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

- **Call:**

```rust,ignore
pub fn state_to_equinoctial<T: Float>(state: State<T>, mu: T) -> Result<Equinoctial<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `state` | `State<T>` | none | state input, with the fields and limits above | none |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Modified equinoctial elements, with `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in `[0, 2 pi)` rad.

- **Errors:** An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::{State, state_to_equinoctial};
let state = State {
    r: [7000.0_f64, 0.0, 0.0],
    v: [0.0, 7.5, 1.0],
};
println!("{:?}", state_to_equinoctial(state, 398_600.441_8_f64));
```

```text
Ok(Equinoctial { p: 7037.7493495291965, f: 0.0053927642184565805, g: 0.0, h: 0.06637297521077797, k: 0.0, l: 0.0 })
```

- **Method:** Builds an equinoctial frame from angular momentum and projects the state into it.

### `classical_to_equinoctial`

- **In plain words:** Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

- **Call:**

```rust,ignore
pub fn classical_to_equinoctial<T: Float>(elements: Classical<T>) -> Result<Equinoctial<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Classical<T>` | none | classical input, with the fields and limits above | none |

- **Result:** Modified equinoctial elements; `p` in `L`, `f`, `g`, `h`, `k` dimensionless, and `l` in rad with turns retained.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::{Classical, classical_to_equinoctial};
let elements = Classical {
    p: 7000.0_f64,
    e: 0.01,
    i: 0.9,
    raan: 0.5,
    argp: 1.0,
    nu: 0.3,
};
println!("{:?}", classical_to_equinoctial(elements));
```

```text
Ok(Equinoctial { p: 7000.0, f: 0.0007073720166770291, g: 0.009974949866040545, h: 0.423920702017919, k: 0.23158893500871672, l: 1.8 })
```

- **Method:** Combines node and periapsis angles and uses the tangent of half the inclination.

### `equinoctial_to_classical`

- **In plain words:** Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

- **Call:**

```rust,ignore
pub fn equinoctial_to_classical<T: Float>(elements: Equinoctial<T>) -> Result<Classical<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Equinoctial<T>` | none | equinoctial input, with the fields and limits above | none |

- **Result:** Classical elements; `raan` and `argp` in `[0, 2 pi)`, `nu` in `(-pi, pi]`, `i` in `[0, pi]` rad; zero tilt or eccentricity uses zero node or periapsis longitude.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::{Equinoctial, equinoctial_to_classical};
let elements = Equinoctial {
    p: 7000.0_f64,
    f: 0.01,
    g: 0.02,
    h: 0.1,
    k: 0.05,
    l: 0.3,
};
println!("{:?}", equinoctial_to_classical(elements));
```

```text
Ok(Classical { p: 7000.0, e: 0.022360679774997897, i: 0.22268202868192777, raan: 0.4636476090008061, argp: 0.6435011087932843, nu: -0.8071487177940904 })
```

- **Method:** Recovers lengths and directions of the shape and tilt coordinate pairs.

### `classical_to_delaunay`

- **In plain words:** Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

- **Call:**

```rust,ignore
pub fn classical_to_delaunay<T: Float>(elements: Classical<T>, mu: T) -> Result<Delaunay<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Classical<T>` | none | elliptic classical input, with the fields and limits above | none |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Delaunay actions `big_l`, `big_g`, `big_h` in `L^2/t`, and angles `l` (mean anomaly), `g` (periapsis argument), `h` (node longitude) in rad; supplied angle turns are retained.

  - `Delaunay<T>` (in the `classical` module): Delaunay actions and angles of an elliptic orbit. Fields:

| Field | Type | Meaning |
|---|---|---|
| `big_l` | `T` | action `sqrt(mu a)`, in `L^2/t` |
| `big_g` | `T` | action `sqrt(mu p)`, in `L^2/t` |
| `big_h` | `T` | signed action `G cos(i)`, in `L^2/t` |
| `l` | `T` | mean anomaly, in rad |
| `g` | `T` | argument of periapsis, in rad |
| `h` | `T` | longitude of the ascending node, in rad |

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::Classical;
use ricemath_orbit::classical::classical_to_delaunay;
let elements = Classical {
    p: 7000.0_f64,
    e: 0.01,
    i: 0.9,
    raan: 0.5,
    argp: 1.0,
    nu: 0.3,
};
println!("{:?}", classical_to_delaunay(elements, 398_600.441_8_f64));
```

```text
Ok(Delaunay { big_l: 52825.01434750473, big_g: 52822.37303075279, big_h: 32834.913623627435, l: 0.29413168508829746, g: 1.0, h: 0.5 })
```

- **Method:** Forms the actions from orbit size and angular momentum and converts true to mean anomaly.

### `delaunay_to_classical`

- **In plain words:** Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

- **Call:**

```rust,ignore
pub fn delaunay_to_classical<T: Float>(d: Delaunay<T>, mu: T) -> Result<Classical<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d.big_l` | `Delaunay<T>` | `L^2/t` | first action | finite and positive |
| `d.big_g` | `Delaunay<T>` | `L^2/t` | angular momentum action | finite in `(0, d.big_l]` |
| `d.big_h` | `Delaunay<T>` | `L^2/t` | action along `z` | finite in `[-d.big_g, d.big_g]` |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Elliptic classical elements; `p` in `L`, `e` dimensionless, angles in rad, with supplied angle turns retained.

- **Errors:** An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::classical::{Delaunay, delaunay_to_classical};
let d = Delaunay {
    big_l: 52_821.0_f64,
    big_g: 52_800.0,
    big_h: 32_000.0,
    l: 0.3,
    g: 1.0,
    h: 0.5,
};
println!("{:?}", delaunay_to_classical(d, 398_600.441_8_f64));
```

```text
Ok(Classical { p: 6994.071525386857, e: 0.028195393879855382, i: 0.9196977418237786, raan: 0.5, argp: 1.0, nu: 0.3172435618867246 })
```

- **Method:** Recovers eccentricity and inclination from action ratios, then solves Kepler's equation.

### `flight_path_angle`

- **In plain words:** Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

- **Call:**

```rust,ignore
pub fn flight_path_angle<T: Float>(e: T, nu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | dimensionless | eccentricity | finite and at least zero |
| `nu` | `T` | rad | true anomaly | any finite value |

- **Result:** Flight-path angle in rad; positive for motion away from the centre.

- **Errors:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::classical::flight_path_angle;
println!("{:?}", flight_path_angle(0.1_f64, 0.5));
```

```text
Ok(0.04404613408903712)
```

- **Method:** Uses the two-argument arctangent of radial and sideways velocity factors.

### `radius_at_true`

- **In plain words:** Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

- **Call:**

```rust,ignore
pub fn radius_at_true<T: Float>(p: T, e: T, nu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | `L` | semi-latus rectum | finite and greater than zero |
| `e` | `T` | dimensionless | eccentricity | finite and at least zero |
| `nu` | `T` | rad | true anomaly | any finite value |

- **Result:** Radius in `L`, measured from the centre rather than the surface.

- **Errors:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::classical::radius_at_true;
println!("{:?}", radius_at_true(7000.0_f64, 0.01, 0.3));
```

```text
Ok(6933.75926764803)
```

- **Method:** Evaluates the conic radius relation.

### `speed_at_true`

- **In plain words:** Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

- **Call:**

```rust,ignore
pub fn speed_at_true<T: Float>(p: T, e: T, nu: T, mu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | `L` | semi-latus rectum | finite and greater than zero |
| `e` | `T` | dimensionless | eccentricity | finite and at least zero |
| `nu` | `T` | rad | true anomaly | any finite value |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Speed in `L/t`.

- **Errors:** An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::classical::speed_at_true;
println!(
    "{:?}",
    speed_at_true(7000.0_f64, 0.01, 0.3, 398_600.441_8_f64)
);
```

```text
Ok(7.618176129464908)
```

- **Method:** Combines radial and sideways velocity factors with a scaled hypotenuse.

### `true_at_radius`

- **In plain words:** Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

- **Call:**

```rust,ignore
pub fn true_at_radius<T: Float>(p: T, e: T, r: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | `L` | semi-latus rectum | finite and greater than zero |
| `e` | `T` | dimensionless | eccentricity | finite and at least zero |
| `r` | `T` | `L` | required radius | finite and greater than zero |

- **Result:** Nonnegative true anomaly in `[0, pi]` rad; the negative angle gives the other crossing.

- **Errors:** An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::classical::true_at_radius;
println!("{:?}", true_at_radius(7000.0_f64, 0.01, 7000.0));
```

```text
Ok(1.5707963267948966)
```

- **Method:** Inverts the conic radius relation with inverse cosine.

### `mean_longitude_from_true`

- **In plain words:** Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

- **Call:**

```rust,ignore
pub fn mean_longitude_from_true<T: Float>(f: T, g: T, true_longitude: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_longitude` | `T` | rad | true longitude | any finite value |

- **Result:** Mean longitude in `[0, 2 pi)` rad.

- **Errors:** A shape coordinate or longitude is not finite, or the shape is not elliptic. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::equinoctial::mean_longitude_from_true;
println!("{:?}", mean_longitude_from_true(0.01_f64, 0.02, 0.3));
```

```text
Ok(0.33193084029021497)
```

- **Method:** Converts true to eccentric longitude and evaluates the longitude form of Kepler's equation.

### `eccentric_longitude_from_mean`

- **In plain words:** Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

- **Call:**

```rust,ignore
pub fn eccentric_longitude_from_mean<T: Float>(f: T, g: T, mean_longitude: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_longitude` | `T` | rad | mean longitude | any finite value |

- **Result:** Eccentric longitude in `[0, 2 pi)` rad.

- **Errors:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::equinoctial::eccentric_longitude_from_mean;
println!("{:?}", eccentric_longitude_from_mean(0.01_f64, 0.02, 0.3));
```

```text
Ok(0.2835970043243557)
```

- **Method:** Solves the longitude form of Kepler's equation with bounded Newton steps.

### `true_longitude_from_mean`

- **In plain words:** Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

- **Call:**

```rust,ignore
pub fn true_longitude_from_mean<T: Float>(f: T, g: T, mean_longitude: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean_longitude` | `T` | rad | mean longitude | any finite value |

- **Result:** True longitude in `[0, 2 pi)` rad.

- **Errors:** A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::equinoctial::true_longitude_from_mean;
println!("{:?}", true_longitude_from_mean(0.01_f64, 0.02, 0.3));
```

```text
Ok(0.26706671211508337)
```

- **Method:** Solves for eccentric longitude and applies a half-angle correction.

### `lambert`

- **In plain words:** Finds the departure and arrival velocities needed to reach a chosen place at a chosen time. Use it to plan travel with less than one full revolution.

- **Call:**

```rust,ignore
pub fn lambert<T: Float>(r1: [T; 3], r2: [T; 3], tof: T, mu: T, direction: Direction) -> Result<Lambert<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[T; 3]` | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | `[T; 3]` | `L` | ending position vector | three finite parts and a nonzero vector |
| `tof` | `T` | `t` | travel time | finite and greater than zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | `Direction` | none | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |

- **Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

  - `Direction`: the direction of a Lambert transfer about the `z` axis. The enum is non-exhaustive. Fields:

| Field | Type | Meaning |
|---|---|---|
| `Prograde` | `variant` | the `z` part of the angular momentum is at least 0 |
| `Retrograde` | `variant` | the `z` part of the angular momentum is at most 0 |

  - `Lambert<T>`: the two velocities of a Lambert transfer. Fields:

| Field | Type | Meaning |
|---|---|---|
| `v1` | `[T; 3]` | velocity at the first position, in `L/t` |
| `v2` | `[T; 3]` | velocity at the second position, in `L/t` |

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::{Direction, lambert};
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 7500.0, 0.0];
println!(
    "{:?}",
    lambert(r1, r2, 2000.0, 398_600.441_8_f64, Direction::Prograde)
);
```

```text
Ok(Lambert { v1: [1.9348686105218427, 6.842846478466554, 0.0], v2: [-6.386656713235451, -1.4786788452907393, -0.0] })
```

- **Method:** Solves the universal-variable time equation in an interval below the first full revolution.

### `lambert_multi`

- **In plain words:** Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

- **Call:**

```rust,ignore
pub fn lambert_multi<T: Float>(r1: [T; 3], r2: [T; 3], tof: T, mu: T, direction: Direction, revs: u32, right_branch: bool) -> Result<Lambert<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[T; 3]` | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | `[T; 3]` | `L` | ending position vector | three finite parts and a nonzero vector |
| `tof` | `T` | `t` | travel time | finite and greater than zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | `Direction` | none | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |
| `revs` | `u32` | none | number of full revolutions | integer in `[0, 4294967295]`, dimensionless |
| `right_branch` | `bool` | none | Boolean | `true` selects the higher universal-variable solution, `false` the lower; ignored when `revs = 0` |

- **Result:** `Lambert.v1` and `Lambert.v2`, each a velocity vector in `L/t`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::Direction;
use ricemath_orbit::lambert::lambert_multi;
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 7500.0, 0.0];
println!(
    "{:?}",
    lambert_multi(
        r1,
        r2,
        12_000.0,
        398_600.441_8_f64,
        Direction::Prograde,
        1,
        true
    )
);
```

```text
Ok(Lambert { v1: [5.895626150344533, 5.2669229104158894, 0.0], v2: [-4.915794716388163, -5.544497956316806, -0.0] })
```

- **Method:** Finds the minimum travel time in the revolution interval, then bisects the selected side; zero revolutions uses `lambert`.

### `lambert_min_energy`

- **In plain words:** Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

- **Call:**

```rust,ignore
pub fn lambert_min_energy<T: Float>(r1: [T; 3], r2: [T; 3], mu: T, direction: Direction) -> Result<(T, T), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[T; 3]` | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | `[T; 3]` | `L` | ending position vector | three finite parts and a nonzero vector |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | `Direction` | none | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |

- **Result:** A pair `(axis, time)`: semi-major axis in `L` and transfer time in `t`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::Direction;
use ricemath_orbit::lambert::lambert_min_energy;
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 7500.0, 0.0];
println!(
    "{:?}",
    lambert_min_energy(r1, r2, 398_600.441_8_f64, Direction::Prograde)
);
```

```text
Ok((6189.785566085399, 2346.1895223286))
```

- **Method:** Uses endpoint distances and chord length in the minimum-energy ellipse relation.

### `lambert_parabolic_time`

- **In plain words:** Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

- **Call:**

```rust,ignore
pub fn lambert_parabolic_time<T: Float>(r1: [T; 3], r2: [T; 3], mu: T, direction: Direction) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[T; 3]` | `L` | starting position vector | three finite parts and a nonzero vector |
| `r2` | `[T; 3]` | `L` | ending position vector | three finite parts and a nonzero vector |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `direction` | `Direction` | none | `Direction::Prograde` or `Direction::Retrograde` | no physical unit |

- **Result:** Parabolic transfer time in `t`.

- **Errors:** An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::Direction;
use ricemath_orbit::lambert::lambert_parabolic_time;
let r1 = [7000.0_f64, 0.0, 0.0];
let r2 = [0.0, 7500.0, 0.0];
println!(
    "{:?}",
    lambert_parabolic_time(r1, r2, 398_600.441_8_f64, Direction::Prograde)
);
```

```text
Ok(955.5446498867159)
```

- **Method:** Uses the parabolic endpoint distance relation with a factored difference of cubes.

### `hohmann`

- **In plain words:** Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

- **Call:**

```rust,ignore
pub fn hohmann<T: Float>(r1: T, r2: T, mu: T) -> Result<Hohmann<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `T` | `L` | starting circular radius | finite and greater than zero |
| `r2` | `T` | `L` | ending circular radius | finite and greater than zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** `Hohmann.dv1`, `dv2` in `L/t` and `tof` in `t`; inward-transfer changes are negative.

  - `Hohmann<T>`: a Hohmann transfer between two coplanar circular orbits. Fields:

| Field | Type | Meaning |
|---|---|---|
| `dv1` | `T` | velocity change at the first orbit, in `L/t`; less than 0 for a transfer down |
| `dv2` | `T` | velocity change at the second orbit, in `L/t`; less than 0 for a transfer down |
| `tof` | `T` | time of flight: half the period of the transfer ellipse, in `t` |

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::hohmann;
println!("{:?}", hohmann(7000.0_f64, 42_164.0, 398_600.441_8_f64));
```

```text
Ok(Hohmann { dv1: 2.3367957823862033, dv2: 1.4339314509179268, tof: 19178.154205709034 })
```

- **Method:** Uses circular and transfer-ellipse speeds with stable differences and half an ellipse period.

### `bielliptic`

- **In plain words:** Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

- **Call:**

```rust,ignore
pub fn bielliptic<T: Float>(r1: T, rb: T, r2: T, mu: T) -> Result<BiElliptic<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `T` | `L` | starting circular radius | finite and greater than zero |
| `rb` | `T` | `L` | intermediate apoapsis radius | finite and greater than zero. It must be at least both `r1` and `r2` |
| `r2` | `T` | `L` | ending circular radius | finite and greater than zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** `BiElliptic.dv1`, `dv2`, `dv3` in `L/t` and `tof` in `t`; `dv1` is outward, `dv2` follows the radius change, and `dv3` is braking.

  - `BiElliptic<T>`: a bi-elliptic transfer through an intermediate apoapsis radius `rb`. Fields:

| Field | Type | Meaning |
|---|---|---|
| `dv1` | `T` | velocity change at the first orbit, in `L/t` |
| `dv2` | `T` | velocity change at the radius `rb`, in `L/t` |
| `dv3` | `T` | velocity change at the second orbit, in `L/t`; less than 0 for a braking burn |
| `tof` | `T` | time of flight: half the periods of the two transfer ellipses, in `t` |

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::bielliptic;
println!(
    "{:?}",
    bielliptic(7000.0_f64, 100_000.0, 42_164.0, 398_600.441_8_f64)
);
```

```text
Ok(BiElliptic { dv1: 2.7706983772838063, dv2: 0.8154861575466441, dv3: -0.5721859458885347, tof: 155877.92614865105 })
```

- **Method:** Uses speeds at the ends of two transfer ellipses and adds their half periods.

### `plane_change`

- **In plain words:** Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

- **Call:**

```rust,ignore
pub fn plane_change<T: Float>(v: T, angle: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `T` | `L/t` | speed before and after the turn | finite and at least zero |
| `angle` | `T` | rad | angle between the old and new velocity directions | finite in `[0, pi]` |

- **Result:** Nonnegative delta-v magnitude in `L/t`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::plane_change;
println!("{:?}", plane_change(7.5_f64, 0.1));
```

```text
Ok(0.7496875390601749)
```

- **Method:** Uses the sine of half the turn angle.

### `combined_plane_change`

- **In plain words:** Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

- **Call:**

```rust,ignore
pub fn combined_plane_change<T: Float>(v1: T, v2: T, angle: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v1` | `T` | `L/t` | speed before the burn | finite and at least zero |
| `v2` | `T` | `L/t` | speed after the burn | finite and at least zero |
| `angle` | `T` | rad | angle between the old and new velocity directions | finite in `[0, pi]` |

- **Result:** Nonnegative delta-v magnitude in `L/t`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::combined_plane_change;
println!("{:?}", combined_plane_change(7.5_f64, 3.1, 0.5));
```

```text
Ok(5.005238343185834)
```

- **Method:** Combines the speed difference and half-angle turn cost with a hypotenuse.

### `departure_delta_v`

- **In plain words:** Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

- **Call:**

```rust,ignore
pub fn departure_delta_v<T: Float>(r: T, v_inf: T, mu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `T` | `L` | starting circular radius | finite and greater than zero |
| `v_inf` | `T` | `L/t` | speed remaining far from the central body | finite and at least zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Departure delta-v magnitude in `L/t`.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::maneuver::departure_delta_v;
println!(
    "{:?}",
    departure_delta_v(7000.0_f64, 3.0, 398_600.441_8_f64)
);
```

```text
Ok(3.539335314460442)
```

- **Method:** Subtracts circular speed from hyperbolic periapsis speed with a stable quotient.

### `phasing`

- **In plain words:** Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

- **Call:**

```rust,ignore
pub fn phasing<T: Float>(r: T, phase: T, revs: u32, mu: T) -> Result<Hohmann<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `T` | `L` | circular radius | finite and greater than zero |
| `phase` | `T` | rad | target angular lead | finite with magnitude less than mathematical `2 pi`; positive shortens the temporary period |
| `revs` | `u32` | none | temporary-orbit revolution count | integer in `[1, 4294967295]`, dimensionless |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** `Hohmann.dv1` and `dv2` are equal burn magnitudes in `L/t`; `tof` is total time in `t`.

- **Errors:** An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::maneuver::phasing;
println!("{:?}", phasing(42_164.0_f64, 0.1, 2, 398_600.441_8_f64));
```

```text
Ok(Hohmann { dv1: 0.008221267186424517, dv2: 0.008221267186424517, tof: 170955.80528439936 })
```

- **Method:** Chooses an ellipse period from the gap and revolution count, then computes its burns.

### `rendezvous_phase_angle`

- **In plain words:** Tells you how far ahead a target must be when a direct two-burn transfer starts. Use it to time a meeting between circular paths in the same plane.

- **Call:**

```rust,ignore
pub fn rendezvous_phase_angle<T: Float>(r1: T, r2: T, mu: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `T` | `L` | starting circular radius | finite and greater than zero |
| `r2` | `T` | `L` | target circular radius | finite and greater than zero |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |

- **Result:** Target lead angle in rad, without wrapping; a negative value means the target is behind.

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::maneuver::rendezvous_phase_angle;
println!(
    "{:?}",
    rendezvous_phase_angle(7000.0_f64, 42_164.0, 398_600.441_8_f64)
);
```

```text
Ok(1.7430909903677287)
```

- **Method:** Compares the target's circular motion during a Hohmann transfer with half a turn.

### `j2_rates`

- **In plain words:** Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

- **Call:**

```rust,ignore
pub fn j2_rates<T: Float>(a: T, e: T, i: T, mu: T, j2: T, r_eq: T) -> Result<J2Rates<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | `L` | semi-major axis | finite and greater than zero |
| `e` | `T` | dimensionless | eccentricity | finite in `[0, 1)` |
| `i` | `T` | rad | inclination | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | `T` | dimensionless | bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | `T` | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** `J2Rates.raan_dot`, `argp_dot`, and `mean_anomaly_dot` in `rad/t`; the last includes ordinary mean motion.

  - `J2Rates<T>`: first-order secular rates from the J2 term of the gravity field. Fields:

| Field | Type | Meaning |
|---|---|---|
| `raan_dot` | `T` | rate of the right ascension of the ascending node, in rad/t |
| `argp_dot` | `T` | rate of the argument of periapsis, in rad/t |
| `mean_anomaly_dot` | `T` | rate of the mean anomaly, in rad/t; it includes the mean motion |

- **Errors:** An input breaks the limits above, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::j2_rates;
println!(
    "{:?}",
    j2_rates(
        7000.0_f64,
        0.01,
        0.9,
        398_600.441_8_f64,
        1.082_63e-3_f64,
        6_378.137_f64
    )
);
```

```text
Ok(J2Rates { raan_dot: -9.036278026176115e-7, argp_dot: 6.774154397212229e-7, mean_anomaly_dot: 0.0010781233184767995 })
```

- **Method:** Evaluates the first-order secular J2 relations.

### `sun_synchronous_inclination`

- **In plain words:** Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

- **Call:**

```rust,ignore
pub fn sun_synchronous_inclination<T: Float>(a: T, e: T, raan_dot: T, mu: T, j2: T, r_eq: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | `L` | semi-major axis | finite and greater than zero |
| `e` | `T` | dimensionless | eccentricity | finite in `[0, 1)` |
| `raan_dot` | `T` | `rad/t` | desired node longitude rate | any finite value |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | `T` | dimensionless | bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | `T` | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** Inclination in `[0, pi]` rad.

- **Errors:** An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::sun_synchronous_inclination;
println!(
    "{:?}",
    sun_synchronous_inclination(
        7000.0_f64,
        0.0,
        1.99e-7,
        398_600.441_8_f64,
        1.082_63e-3_f64,
        6_378.137_f64
    )
);
```

```text
Ok(1.7081482418070102)
```

- **Method:** Inverts the first-order J2 node rate with inverse cosine.

### `nodal_period`

- **In plain words:** Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

- **Call:**

```rust,ignore
pub fn nodal_period<T: Float>(a: T, e: T, i: T, mu: T, j2: T, r_eq: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | `L` | semi-major axis | finite and greater than zero |
| `e` | `T` | dimensionless | eccentricity | finite in `[0, 1)` |
| `i` | `T` | rad | inclination | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | `T` | dimensionless | bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | `T` | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** Node-to-node period in `t`.

- **Errors:** An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::j2::nodal_period;
println!(
    "{:?}",
    nodal_period(
        7000.0_f64,
        0.01,
        0.9,
        398_600.441_8_f64,
        1.082_63e-3_f64,
        6_378.137_f64
    )
);
```

```text
Ok(5824.231583870788)
```

- **Method:** Divides a full turn by the sum of mean-anomaly and periapsis rates.

### `apsidal_period`

- **In plain words:** Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

- **Call:**

```rust,ignore
pub fn apsidal_period<T: Float>(a: T, e: T, i: T, mu: T, j2: T, r_eq: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | `L` | semi-major axis | finite and greater than zero |
| `e` | `T` | dimensionless | eccentricity | finite in `[0, 1)` |
| `i` | `T` | rad | inclination | finite in `[0, pi]` with mathematical pi as the upper bound |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | `T` | dimensionless | bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | `T` | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** Periapsis rotation period in `t`, using the magnitude of its rate.

- **Errors:** An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::j2::apsidal_period;
println!(
    "{:?}",
    apsidal_period(
        7000.0_f64,
        0.01,
        0.9,
        398_600.441_8_f64,
        1.082_63e-3_f64,
        6_378.137_f64
    )
);
```

```text
Ok(9275231.916422378)
```

- **Method:** Divides a full turn by the magnitude of the periapsis argument rate.

### `sun_synchronous_semi_major_axis`

- **In plain words:** Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

- **Call:**

```rust,ignore
pub fn sun_synchronous_semi_major_axis<T: Float>(e: T, i: T, raan_dot: T, mu: T, j2: T, r_eq: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | dimensionless | eccentricity | finite in `[0, 1)` |
| `i` | `T` | rad | inclination | finite in `[0, pi]` with mathematical pi as the upper bound |
| `raan_dot` | `T` | `rad/t` | desired node longitude rate | any finite value |
| `mu` | `T` | `L^3/t^2` | gravity strength | finite and greater than zero |
| `j2` | `T` | dimensionless | bulge coefficient | any finite value, including zero and either sign |
| `r_eq` | `T` | `L` | equatorial radius of the central body | finite and greater than zero |

- **Result:** Semi-major axis in `L`.

- **Errors:** An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::j2::sun_synchronous_semi_major_axis;
println!(
    "{:?}",
    sun_synchronous_semi_major_axis(
        0.0_f64,
        1.7,
        1.99e-7,
        398_600.441_8_f64,
        1.082_63e-3_f64,
        6_378.137_f64
    )
);
```

```text
Ok(6879.462062483186)
```

- **Method:** Inverts the first-order J2 node rate with a logarithm and exponential.

### `stumpff_c2`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:**

```rust,ignore
pub fn stumpff_c2<T: Float>(psi: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `T` | dimensionless | universal-variable argument `alpha * chi^2` | any finite value |

- **Result:** Dimensionless helper value; at zero the value is one half.

- **Errors:** The input is not finite or the result overflows the selected float type. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::stumpff_c2;
println!("{:?}", stumpff_c2(0.5_f64));
```

```text
Ok(0.4795108058487397)
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `stumpff_c3`

- **In plain words:** Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

- **Call:**

```rust,ignore
pub fn stumpff_c3<T: Float>(psi: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `psi` | `T` | dimensionless | universal-variable argument `alpha * chi^2` | any finite value |

- **Result:** Dimensionless helper value; at zero the value is one sixth.

- **Errors:** The input is not finite or the result overflows the selected float type. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::stumpff_c3;
println!("{:?}", stumpff_c3(0.5_f64));
```

```text
Ok(0.16254926026886307)
```

- **Method:** Uses a series near zero and trigonometric or hyperbolic forms elsewhere.

### `add`

- **In plain words:** Adds two directed amounts. Use it to combine two position changes or two velocity changes.

- **Call:**

```rust,ignore
pub fn add<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3]
```

- **Inputs:**

None.

- **Result:** Three-part sum in the input unit.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::vector::add;
println!("{:?}", add([1.0_f64, 2.0, 3.0], [4.0_f64, 5.0, 6.0]));
```

```text
[5.0, 7.0, 9.0]
```

- **Method:** Adds matching parts.

### `sub`

- **In plain words:** Finds the directed change from one amount to another. Use the new vector first and the old vector second.

- **Call:**

```rust,ignore
pub fn sub<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3]
```

- **Inputs:**

None.

- **Result:** Three-part difference in the input unit.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::vector::sub;
println!("{:?}", sub([1.0_f64, 2.0, 3.0], [4.0_f64, 5.0, 6.0]));
```

```text
[-3.0, -3.0, -3.0]
```

- **Method:** Subtracts matching parts.

### `scale`

- **In plain words:** Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

- **Call:**

```rust,ignore
pub fn scale<T: Float>(s: T, a: [T; 3]) -> [T; 3]
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` | none | multiplier | any float value, with the unit needed for the calculation |
| `a` | `[T; 3]` | none | three-part vector | any float parts in a common unit |

- **Result:** A vector whose unit is the product of the input units.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::vector::scale;
println!("{:?}", scale(2.0_f64, [1.0_f64, 2.0, 3.0]));
```

```text
[2.0, 4.0, 6.0]
```

- **Method:** Multiplies each vector part by the scalar.

### `dot`

- **In plain words:** Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

- **Call:**

```rust,ignore
pub fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T
```

- **Inputs:**

None.

- **Result:** One number with the product of the input units.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::vector::dot;
println!("{:?}", dot([1.0_f64, 2.0, 3.0], [4.0_f64, 5.0, 6.0]));
```

```text
32.0
```

- **Method:** Sums the three matching-part products in a fixed order.

### `cross`

- **In plain words:** Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

- **Call:**

```rust,ignore
pub fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3]
```

- **Inputs:**

None.

- **Result:** A perpendicular vector with the product of the input units.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::vector::cross;
println!("{:?}", cross([1.0_f64, 2.0, 3.0], [4.0_f64, 5.0, 6.0]));
```

```text
[-3.0, 6.0, -3.0]
```

- **Method:** Uses the three cross-product differences in a fixed order.

### `norm`

- **In plain words:** Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

- **Call:**

```rust,ignore
pub fn norm<T: Float>(a: [T; 3]) -> T
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[T; 3]` | none | three-part vector with a common unit | no range checks |

- **Result:** Nonnegative vector length in the input unit for finite inputs.

- **Errors:** It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The function gives `InvalidInput`, `NoValue` or `NoConvergence`; see [Errors](#errors). Correct the input so that it meets the limits in the Inputs table.

- **Example:**

```rust
use ricemath_orbit::vector::norm;
println!("{:?}", norm([1.0_f64, 2.0, 3.0]));
```

```text
3.741657386773941
```

- **Method:** Scales by the largest part before calculating the square root.

### `to_f64`

- **In plain words:** Copies a number into the wider float type. Use it when you need an exact wider copy.

- **Call:**

```rust,ignore
fn to_f64(self) -> f64;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |

- **Result:** The same value as `f64`.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::to_f64(1.5_f32));
```

```text
1.5
```

- **Method:** Uses the exact float conversion.

### `abs`

- **In plain words:** Gives the size of a signed number. Use it when the sign does not matter.

- **Call:**

```rust,ignore
fn abs(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |

- **Result:** The absolute value, in the input unit.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::abs(-2.5_f64));
```

```text
2.5
```

- **Method:** Calls the libm absolute-value function.

### `min`

- **In plain words:** Selects the smaller of two numbers. Use it to apply an upper limit.

- **Call:**

```rust,ignore
fn min(self, other: Self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |
| `other` | `Self` | the same unit as `self` | any float value | none |

- **Result:** The smaller value; `other` is returned when comparison is false, including a NaN input.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::min(1.0_f64, 2.0));
```

```text
1.0
```

- **Method:** Compares the two inputs.

### `max`

- **In plain words:** Selects the larger of two numbers. Use it to apply a lower limit.

- **Call:**

```rust,ignore
fn max(self, other: Self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |
| `other` | `Self` | the same unit as `self` | any float value | none |

- **Result:** The larger value; `other` is returned when comparison is false, including a NaN input.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::max(1.0_f64, 2.0));
```

```text
2.0
```

- **Method:** Compares the two inputs.

### `copysign`

- **In plain words:** Gives one number the sign of another. Use it to retain a direction after a size calculation.

- **Call:**

```rust,ignore
fn copysign(self, sign: Self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |
| `sign` | `Self` | none | any float value | only its sign is used, so its unit does not matter |

- **Result:** The magnitude of `self` with the sign of `sign`, in the unit of `self`.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::copysign(3.0_f64, -1.0));
```

```text
-3.0
```

- **Method:** Calls the libm sign-copy function.

### `round`

- **In plain words:** Finds the nearest whole number. Use it to count full turns in an angle calculation.

- **Call:**

```rust,ignore
fn round(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |

- **Result:** The nearest integer-valued float; halfway values round away from zero.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::round(2.5_f64));
```

```text
3.0
```

- **Method:** Calls the libm rounding function.

### `sqrt`

- **In plain words:** Finds the nonnegative number whose square gives the input. Use it to recover a length from a squared length.

- **Call:**

```rust,ignore
fn sqrt(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | nonnegative for a real result | any physical unit is accepted, and no input check is made |

- **Result:** The square root; its unit is the square root of the input unit.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::sqrt(2.0_f64));
```

```text
1.4142135623730951
```

- **Method:** Calls the libm square-root function.

### `cbrt`

- **In plain words:** Finds the number whose cube gives the input. Use it to recover a length from a volume.

- **Call:**

```rust,ignore
fn cbrt(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |

- **Result:** The real cube root; its unit is the cube root of the input unit.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::cbrt(27.0_f64));
```

```text
3.0
```

- **Method:** Calls the libm cube-root function.

### `hypot`

- **In plain words:** Finds the length from two perpendicular parts. Use it to combine two components without first squaring large numbers.

- **Call:**

```rust,ignore
fn hypot(self, other: Self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |
| `other` | `Self` | the same unit as `self` | any float value | none |

- **Result:** The nonnegative hypotenuse in the input unit.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::hypot(3.0_f64, 4.0));
```

```text
5.0
```

- **Method:** Calls the libm scaled hypotenuse function.

### `exp`

- **In plain words:** Calculates exponential growth from a number. Use it for a mathematical growth factor.

- **Call:**

```rust,ignore
fn exp(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | dimensionless |  | any float value; no input check is made |

- **Result:** The dimensionless natural exponential.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::exp(1.0_f64));
```

```text
2.7182818284590455
```

- **Method:** Calls the libm exponential function.

### `exp_m1`

- **In plain words:** Calculates exponential growth minus its starting value. Use it when the change is small.

- **Call:**

```rust,ignore
fn exp_m1(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | dimensionless |  | any float value; no input check is made |

- **Result:** The dimensionless natural exponential minus one.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::exp_m1(1.0e-3_f64));
```

```text
0.0010005001667083417
```

- **Method:** Calls libm expm1 to retain small differences.

### `ln`

- **In plain words:** Finds the number that gives the input through natural exponential growth. Use it to undo an exponential.

- **Call:**

```rust,ignore
fn ln(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | dimensionless | and positive for a finite real result | no input check is made |

- **Result:** The dimensionless natural logarithm.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::ln(10.0_f64));
```

```text
2.302585092994046
```

- **Method:** Calls the libm natural-logarithm function.

### `ln_1p`

- **In plain words:** Finds the logarithm of one plus a change. Use it when that change is small.

- **Call:**

```rust,ignore
fn ln_1p(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | dimensionless | and greater than -1 for a finite real result | no input check is made |

- **Result:** The dimensionless natural logarithm of one plus the input.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::ln_1p(1.0e-3_f64));
```

```text
0.0009995003330835331
```

- **Method:** Calls libm log1p to retain small changes.

### `sin`

- **In plain words:** Finds the sine of an angle. Use it to find a sideways part of a direction.

- **Call:**

```rust,ignore
fn sin(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | rad | angle | finite for a real result; no input check is made |

- **Result:** The dimensionless sine.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::sin(1.0_f64));
```

```text
0.8414709848078965
```

- **Method:** Calls the libm sine function.

### `cos`

- **In plain words:** Finds the cosine of an angle. Use it to find the part of a direction along a reference axis.

- **Call:**

```rust,ignore
fn cos(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | rad | angle | finite for a real result; no input check is made |

- **Result:** The dimensionless cosine.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::cos(1.0_f64));
```

```text
0.5403023058681398
```

- **Method:** Calls the libm cosine function.

### `tan`

- **In plain words:** Finds the tangent of an angle. Use it to connect a slope to an angle.

- **Call:**

```rust,ignore
fn tan(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | rad | angle | finite and away from odd multiples of pi/2 for a bounded real result; no input check is made |

- **Result:** The dimensionless tangent.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::tan(1.0_f64));
```

```text
1.5574077246549023
```

- **Method:** Calls the libm tangent function.

### `asin`

- **In plain words:** Finds an angle from its sine. Use it when a known component ratio gives the direction.

- **Call:**

```rust,ignore
fn asin(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | [-1, 1] for a real result | dimensionless | no input check is made |

- **Result:** An angle in [-pi/2, pi/2] rad.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::asin(0.5_f64));
```

```text
0.5235987755982989
```

- **Method:** Calls the libm inverse-sine function.

### `acos`

- **In plain words:** Finds an angle from its cosine. Use it to recover a direction from a known ratio.

- **Call:**

```rust,ignore
fn acos(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | [-1, 1] for a real result | dimensionless | no input check is made |

- **Result:** An angle in [0, pi] rad.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::acos(0.5_f64));
```

```text
1.0471975511965979
```

- **Method:** Calls the libm inverse-cosine function.

### `atan`

- **In plain words:** Finds an angle from a slope. Use it when you only need a direction within half a turn.

- **Call:**

```rust,ignore
fn atan(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | dimensionless |  | any float value; no input check is made |

- **Result:** An angle in [-pi/2, pi/2] rad.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::atan(1.0_f64));
```

```text
0.7853981633974483
```

- **Method:** Calls the libm inverse-tangent function.

### `atan2`

- **In plain words:** Finds a full direction from two components. Use it to keep the correct quadrant of an angle.

- **Call:**

```rust,ignore
fn atan2(self, other: Self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | the same unit as `other` | the y component, | any float value; no input check is made |
| `other` | `Self` | the same unit as `self` | x component | any float value |

- **Result:** An angle in [-pi, pi] rad, including signed-zero rules.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::atan2(1.0_f64, 2.0));
```

```text
0.4636476090008061
```

- **Method:** Calls the libm two-argument inverse-tangent function.

### `sinh`

- **In plain words:** Calculates the hyperbolic sine of a helper coordinate. Use it in an open-path calculation.

- **Call:**

```rust,ignore
fn sinh(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | dimensionless |  | any float value; no input check is made |

- **Result:** The dimensionless hyperbolic sine.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::sinh(1.0_f64));
```

```text
1.1752011936438014
```

- **Method:** Calls the libm hyperbolic-sine function.

### `cosh`

- **In plain words:** Calculates the hyperbolic cosine of a helper coordinate. Use it in an open-path calculation.

- **Call:**

```rust,ignore
fn cosh(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | dimensionless |  | any float value; no input check is made |

- **Result:** The dimensionless hyperbolic cosine.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::cosh(1.0_f64));
```

```text
1.543080634815244
```

- **Method:** Calls the libm hyperbolic-cosine function.

### `tanh`

- **In plain words:** Calculates the hyperbolic tangent of a helper coordinate. Use it to connect an open-path coordinate to an angle.

- **Call:**

```rust,ignore
fn tanh(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | dimensionless |  | any float value; no input check is made |

- **Result:** The dimensionless hyperbolic tangent in [-1, 1].

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::tanh(1.0_f64));
```

```text
0.7615941559557649
```

- **Method:** Calls the libm hyperbolic-tangent function.

### `asinh`

- **In plain words:** Finds a helper coordinate from its hyperbolic sine. Use it to undo an open-path relation.

- **Call:**

```rust,ignore
fn asinh(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | dimensionless |  | any float value; no input check is made |

- **Result:** The dimensionless inverse hyperbolic sine.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::asinh(1.0_f64));
```

```text
0.881373587019543
```

- **Method:** Calls the libm inverse-hyperbolic-sine function.

### `atanh`

- **In plain words:** Finds a helper coordinate from its hyperbolic tangent. Use it to undo a bounded open-path relation.

- **Call:**

```rust,ignore
fn atanh(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | (-1, 1) for a finite real result | dimensionless | no input check is made |

- **Result:** The dimensionless inverse hyperbolic tangent.

- **Errors:** It returns no error; inputs outside the real domain can produce NaN, and poles or overflow can produce infinity.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::atanh(0.5_f64));
```

```text
0.5493061443340548
```

- **Method:** Calls the libm inverse-hyperbolic-tangent function.

### `is_nan`

- **In plain words:** Checks whether a number marks an invalid numerical result. Use it to detect NaN.

- **Call:**

```rust,ignore
fn is_nan(self) -> bool;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |

- **Result:** A Boolean, true only for NaN; no physical unit.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::is_nan(f64::NAN));
```

```text
true
```

- **Method:** Uses the primitive float NaN check.

### `is_finite`

- **In plain words:** Checks whether a number has an ordinary finite value. Use it to reject infinity and NaN.

- **Call:**

```rust,ignore
fn is_finite(self) -> bool;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float value | any physical unit is accepted, and no input check is made |

- **Result:** A Boolean, true for finite numbers; no physical unit.

- **Errors:** It returns no error; all float values are accepted, including infinity and NaN.

- **Example:**

```rust
use ricemath_orbit::Float;
println!("{:?}", Float::is_finite(1.0_f64));
```

```text
true
```

- **Method:** Uses the primitive float finiteness check.

---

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

See [the specs](https://github.com/ricemath/ricemath-orbit/tree/main/spec/) and each public function's rustdoc for exact domains and error rules.
Classical angles returned from a state use `i` in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`,
and `nu` in `(-pi, pi]`. Circular states use `argp = 0`; equatorial states use `raan = 0`.
Modified equinoctial elements avoid circular and equatorial singularities but are singular at `i = pi`.
Bounds involving mathematical pi can reject `f32::PI`, which lies above pi; see the function's spec.

## Number types

The sealed `Float` trait supports `f32` and `f64`. Choose the type with a suffix, such as `1.0_f64`
or `1.0_f32`. In each signature, `T` means `f32` or `f64`. All scalar inputs to one call use the same type.
Overflow limits are different for each type. Every function in this page works for both types.
The examples use `f64`. The `Float` methods are in the section [`Float` methods](#to_f64) of this page; they need `use ricemath_orbit::Float;`.

## Accuracy

[The validation report](https://github.com/ricemath/ricemath-orbit/blob/main/docs/validation-report.json) covers 28 root functions for both `f64` and `f32`. Each row is one checked output value, including struct parts and errors.
There are 2,791 `f64` rows (405 error rows) and 2,776 `f32` rows (706 error rows).

- **Main comparison:** each value is compared with a result that mpmath computes with 60 digits. The error is divided by `eps * scale`. The largest value is 49.92 for `f64` and 4.562 for `f32`. Each row has its own bound `k * eps * scale`. This is not a global accuracy guarantee.
- **Second check:** independent reference values are compared with the oracle values. The propagation check also uses numerical integration with 35 digits for a subset of the cases.
- **Third check:** numpy and scipy give `float64` values for 2,055 `f64` rows and 1,763 `f32` rows. This check is partial. Some functions have no such rows.
- **Fourth check:** tests of round trips, conservation laws and limit relations. See [the Rust tests](https://github.com/ricemath/ricemath-orbit/tree/main/tests/).

## Sources

The code uses standard two-body relations: Kepler's and Barker's equations, the conic equation, universal variables with Stumpff functions, the f and g functions, the equinoctial frame, vis-viva and first-order secular J2 rates.
The code is written new from these relations. No code from another library is copied.
Reference values for the tests come from mpmath, numpy and scipy, which the tests call. The books and papers that the project names are cited, not read.
See [PROVENANCE.md](https://github.com/ricemath/ricemath-orbit/blob/main/PROVENANCE.md) for the methods, each source, and whether it was read.

## Release notes

Newest first. Dates are the release dates on crates.io.

### Rust 0.1.1 — 2026-12-08

- This release provides the Rust two-body orbit API on crates.io as `ricemath-orbit`.
- Calculate with `f32` or `f64` values and handle invalid inputs through the `Error` type.
  See [the Rust page](https://github.com/ricemath/ricemath-orbit/blob/main/README.md) for installation and examples.

### Rust 0.1.0 — 2026-12-08

- Calculate positions on circular, oval, and open paths with anomaly conversions and
  the Kepler and Barker equation solvers.
- Predict a later or earlier position and velocity with `propagate`.
- Convert position and velocity to classical or modified equinoctial orbit coordinates,
  and convert those coordinates back to position and velocity.
- Find departure and arrival velocities between two positions with `lambert`, for travel
  without a full revolution.
- Plan two-burn Hohmann transfers, three-burn bi-elliptic transfers, and changes of orbit plane.
- Estimate slow orbit changes from the central body's bulge with the first-order J2 calculations.
- Use all 28 orbital functions from the crate root, plus vector helpers and shared input
  and result types. Stumpff helper functions support universal-variable calculations.
- Use the Rust crate without the standard library through `no_std`. The crate allocates
  no memory and uses `libm` as its only dependency.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-orbit/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on [the issues page](https://github.com/ricemath/ricemath-orbit/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orbit/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
