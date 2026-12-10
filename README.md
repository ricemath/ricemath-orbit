# ricemath-orbit

`ricemath-orbit` calculates two-body orbits in Rust. It is for engineers and scientists.
It solves the Kepler and Barker equations and propagates states with universal variables.
It also solves Lambert transfers, Hohmann and bi-elliptic maneuvers, plane changes and first-order J2 rates.
You use one length unit and one time unit, and angles in radians.

- `no_std`: the crate works without the standard library.
- No allocation: the library allocates nothing. It uses `libm` for transcendental math.
- No unsafe code in the Rust crate.
- `f32` and `f64` through the sealed `Float` trait.
- Every public function returns a `Result`.

## Install

```sh
cargo add ricemath-orbit
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-orbit = "0.1"
```

For `no_std`, use `ricemath-orbit = { version = "0.1", default-features = false }`.

## Example

This example propagates a circular orbit by a quarter period. Length, time and `mu` use normalized units.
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

## What you can calculate

Use the [guide index and question-to-function map](docs/guide/index.md) to choose a calculation.

- [Convert anomalies and solve Kepler and Barker equations](docs/guide/solve-kepler-and-barker-equations.md).
- [Compute Stumpff functions c2 and c3](docs/guide/compute-stumpff-functions.md).
- [Propagate a Cartesian state with universal variables](docs/guide/propagate-orbit-with-universal-variables.md).
- [Convert Cartesian states, classical and modified equinoctial elements](docs/guide/convert-orbital-elements.md).
- [Solve a Lambert transfer with universal variables](docs/guide/solve-lambert-transfer.md).
- [Compute Hohmann, bi-elliptic transfers and plane changes](docs/guide/compute-orbit-transfer-maneuvers.md).
- [Compute J2 secular rates and sun-synchronous inclination](docs/guide/compute-j2-rates-and-sun-synchronous-inclination.md).

## Find a function and its units

Each function that [the crate root](src/lib.rs) exports is in the table below. Each function returns a `Result`.
Use one length unit `L` and one time unit `t` for all inputs. `mu` is the gravitational parameter in `L^3/t^2`.
For example, with km and s, `mu` is in km³/s² and velocities are in km/s.
All angles are in radians. Eccentricity `e`, hyperbolic anomaly `H`, hyperbolic mean anomaly
and parabolic mean anomaly are dimensionless. Elliptic `E`, elliptic `M` and true anomaly `nu`
are angles. The library does no unit conversion.

`State` contains position `r` in `L` and velocity `v` in `L/t`.
`Classical` contains semi-latus rectum `p` in `L`, dimensionless `e`, and angles `i`, `raan`,
`argp`, `nu` in rad. `Equinoctial` contains `p` in `L`, dimensionless `f`, `g`, `h`, `k`,
and true longitude `l` in rad. The table uses these units wherever those types appear.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `true_from_eccentric` | `nu` (rad) | `E` (rad), `e` (dimensionless) | Ellipse; keeps turns. |
| `eccentric_from_true` | `E` (rad) | `nu` (rad), `e` (dimensionless) | Ellipse; keeps turns. |
| `mean_from_eccentric` | `M` (rad) | `E` (rad), `e` (dimensionless) | Stable form of Kepler's equation. |
| `true_from_hyperbolic` | `nu` (rad) | `H`, `e` (dimensionless) | Hyperbolic half-angle map. |
| `hyperbolic_from_true` | `H` (dimensionless) | `nu` (rad), `e` (dimensionless) | Requires a point inside the asymptotes. |
| `mean_from_hyperbolic` | `M` (dimensionless) | `H`, `e` (dimensionless) | Hyperbolic Kepler equation. |
| `classical_to_state` | `State` (`L`, `L/t`) | `Classical` (units above), `mu` (`L^3/t^2`) | Semi-latus rectum allows every conic. |
| `state_to_classical` | `Classical` (units above) | `State` (`L`, `L/t`), `mu` (`L^3/t^2`) | Radial motion has no element set. |
| `classical_to_equinoctial` | `Equinoctial` (units above) | `Classical` (units above) | True longitude keeps turns. |
| `equinoctial_to_classical` | `Classical` (units above) | `Equinoctial` (units above) | Returns principal angular ranges. |
| `equinoctial_to_state` | `State` (`L`, `L/t`) | `Equinoctial` (units above), `mu` (`L^3/t^2`) | Requires positive conic radius. |
| `state_to_equinoctial` | `Equinoctial` (units above) | `State` (`L`, `L/t`), `mu` (`L^3/t^2`) | Singular for radial motion or inclination pi. |
| `j2_rates` | Node, periapsis, mean-anomaly rates (rad/t) | `a`, `r_eq` (`L`), `e`, `j2` (dimensionless), `i` (rad), `mu` (`L^3/t^2`) | First-order J2; mean-anomaly rate includes mean motion. |
| `sun_synchronous_inclination` | Inclination (rad) | `a`, `r_eq` (`L`), `e`, `j2` (dimensionless), `raan_dot` (rad/t), `mu` (`L^3/t^2`) | Caller supplies desired node rate. |
| `eccentric_from_mean` | `E` (rad) | `M` (rad), `e` (dimensionless) | Elliptic Kepler equation; safeguarded Newton steps. |
| `hyperbolic_from_mean` | `H` (dimensionless) | `M`, `e` (dimensionless) | Hyperbolic Kepler equation; safeguarded Newton steps. |
| `true_from_parabolic_mean` | `nu` (rad) | Parabolic `M` (dimensionless) | Solves Barker's equation. |
| `parabolic_mean_from_true` | Parabolic `M` (dimensionless) | `nu` (rad) | Barker map: `D + D^3/3`, `D = tan(nu/2)`. |
| `true_from_mean` | `nu` (rad) | `M` (rad for ellipse, dimensionless otherwise), `e` (dimensionless) | Selects the conic; `e = 1` uses Barker's equation. |
| `lambert` | Endpoint velocities `v1`, `v2` (`L/t`) | `r1`, `r2` (`L`), `tof` (`t`), `mu` (`L^3/t^2`), `Direction` | Universal variables; no full revolution. |
| `hohmann` | Signed `dv1`, `dv2` (`L/t`), `tof` (`t`) | Circular radii `r1`, `r2` (`L`), `mu` (`L^3/t^2`) | Coplanar circular orbits; inward burns are negative. |
| `bielliptic` | Signed `dv1`, `dv2`, `dv3` (`L/t`), `tof` (`t`) | `r1`, `rb`, `r2` (`L`), `mu` (`L^3/t^2`) | Intermediate apoapsis `rb` must reach both radii. |
| `plane_change` | Delta-v magnitude (`L/t`) | Speed `v` (`L/t`), `angle` (rad) | Equal speeds before and after. |
| `combined_plane_change` | Delta-v magnitude (`L/t`) | Speeds `v1`, `v2` (`L/t`), `angle` (rad) | Changes speed and plane together. |
| `universal_anomaly` | `chi` (`sqrt(L)`) | `r0` (`L`), `rv0 = r·v` (`L^2/t`), `alpha` (`1/L`), `dt` (`t`), `mu` (`L^3/t^2`) | `alpha = 2/r0 - v^2/mu`; all conics. |
| `propagate` | `State` (`L`, `L/t`) | `State` (`L`, `L/t`), `dt` (`t`), `mu` (`L^3/t^2`) | Universal-variable f and g propagation; negative steps allowed. |
| `stumpff_c2` | `c2` (dimensionless) | `psi = alpha chi^2` (dimensionless) | Series near zero; `c2(0) = 1/2`. |
| `stumpff_c3` | `c3` (dimensionless) | `psi = alpha chi^2` (dimensionless) | Series near zero; `c3(0) = 1/6`. |

## Handle errors and choose a float type

All orbital functions return `Result<T, Error>` or a result struct wrapped in `Result`.
[Error](src/error.rs) is non-exhaustive and implements `Display` and `core::error::Error`.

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

See [the specs](spec/) and each public function's rustdoc for exact domains and error rules.
Classical angles returned from a state use `i` in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`,
and `nu` in `(-pi, pi]`. Circular states use `argp = 0`; equatorial states use `raan = 0`.
Modified equinoctial elements avoid circular and equatorial singularities but are singular at `i = pi`.
Bounds involving mathematical pi can reject `f32::PI`, which lies above pi; see the function's spec.

The sealed `Float` trait supports `f32` and `f64`. Choose the type with a suffix, such as `1.0_f64`
or `1.0_f32`. All scalar inputs to one call use the same type. Overflow limits are different for each type.

## Check accuracy and validation

[The validation report](docs/validation-report.json) covers 28 root functions for both `f64` and `f32`; rows count scalar outputs, including struct components and errors.
There are 2,791 `f64` rows (405 error rows) and 2,776 `f32` rows (706 error rows).
Route O uses mpmath at 60 digits: `worst` is error divided by `eps * scale`, with maxima 49.92 (`f64`) and 4.562 (`f32`); each row's bound is `k * eps * scale`, not a global accuracy guarantee.
Route S independently checks oracle values; propagation includes numerical integration at 35 digits for the subset described in [the plan](PLAN.md).
Route X supplies numpy/scipy float64 checks for 2,055 `f64` rows and 1,763 `f32` rows; coverage is partial and absent for some functions.
Route P tests round trips, conservation laws and limit relations; see [the Rust tests](tests/) and [validation route definitions](PLAN.md#sources-and-validation-routes).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathorbit`, pyo3 and `ctypes`).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the Rust crate for C (`capi/`, a generated header and a `no_std` static library).
It uses `unsafe` only at the C boundary. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly build of the Rust crate for JavaScript, with `f64` and `f32` members for Node or a browser.
Install: `npm install @ricemath/orbit` (Node 22 or later).
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `orbit`, standard library only, `float32` and `float64`).
Status: complete, not yet published. After the first tag `go/vX.Y.Z`, install with `go get ricemath.com/orbit@latest`. Documentation: https://pkg.go.dev/ricemath.com/orbit. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Orbit`, through `FFI::Platypus`).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in over WebAssembly for Excel.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one MEX gateway).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

[The specs](spec/) record these citations with `read: none`; source locators are `missing`
unless identified as reference-value routes. Listing a citation does not claim its text was read.

- D. A. Vallado, *Fundamentals of Astrodynamics and Applications*: named by the plan;
  `read: none`, locator `missing`.
- D. Izzo, *Revisiting Lambert's problem* (2015): `read: none`, locator `missing`.
  The root Lambert function uses universal variables; it does not implement Izzo's method.
- M. J. H. Walker, B. Ireland and J. Owens, *A set of modified equinoctial orbit elements*
  (1985): `read: none`, locator `missing`.
- poliastro: named by the plan; `read: none`, locator `missing`; no code read or copied,
  and no validation comparison with that package.
- Two-body mathematical relations: `read: none`, locator `missing`; no source text read.
- numpy and scipy: `read: none`; locator is route X reference values only, source not read.
  [Provenance](PROVENANCE.md) also records mpmath as the reference-value source for routes O and S.

Licence: `MIT OR Apache-2.0`, as recorded in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
