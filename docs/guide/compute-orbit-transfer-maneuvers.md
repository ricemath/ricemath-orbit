# Compute Hohmann, bi-elliptic transfers and plane changes in Rust

Compute signed burns and flight times for Hohmann or bi-elliptic transfers between circular
orbits, or delta-v magnitudes for simple and combined plane changes. Radii use L, speeds
and delta-v use L/t, flight times use t, and plane-change angles use radians.

## Compute transfer burns and a plane change

Inputs: circular radii `r1 = 1`, `r2 = 2`, intermediate apoapsis `rb = 4` L,
`mu = 1` L^3/t^2; plane-change speeds `v1 = 1`, `v2 = 0.5` L/t and angle `0.1` rad.

```rust
use ricemath_orbit::{Error, bielliptic, combined_plane_change, hohmann, plane_change};
let direct = hohmann(1.0_f64, 2.0, 1.0)?;
let via_apoapsis = bielliptic(1.0_f64, 4.0, 2.0, 1.0)?;
let direct_budget = direct.dv1.abs() + direct.dv2.abs();
let via_budget = via_apoapsis.dv1.abs() + via_apoapsis.dv2.abs() + via_apoapsis.dv3.abs();
let simple = plane_change(1.0_f64, 0.1)?;
let combined = combined_plane_change(1.0_f64, 0.5, 0.1)?;
println!("Hohmann: {direct_budget} L/t, {} t", direct.tof);
println!("bi-elliptic: {via_budget} L/t, {} t", via_apoapsis.tof);
println!("plane change: {simple} L/t; combined: {combined} L/t");
assert!(direct.dv1 > 0.0 && direct.dv2 > 0.0);
assert!(via_apoapsis.dv3 < 0.0);
assert!(combined <= simple + 0.5);
Ok::<(), Error>(())
```

## Check inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `r1`, `rb`, `r2`, `mu` | L; `mu` in L^3/t^2 | finite, `> 0` | `InvalidInput` with the argument name |
| `rb` | L | `>= max(r1, r2)` | `InvalidInput` `rb` |
| `v`, `v1`, `v2` | L/t | finite, `>= 0` | `InvalidInput` with the argument name |
| `angle` | rad | finite, `[0, pi]` | `InvalidInput` `angle` |

## Handle errors

All calls return `Result<_, Error>`. `InvalidInput` names the first invalid argument;
`NoValue` means a result is not finite in the selected float type.
Transfer structs contain signed `dv1`, `dv2` (and `dv3` for bi-elliptic), plus `tof`.
Plane-change functions return a nonnegative delta-v magnitude.

## Check accuracy

Largest error in the [validation report](../validation-report.json), in units of `eps * scale`.
The row bound is `k = 32`; see [the spec](../../spec/maneuver.yaml).

| Function | f64 | f32 |
|---|---|---|
| `hohmann` | 0.3490 | 0.7423 |
| `bielliptic` | 0.6408 | 0.3873 |
| `plane_change` | 0.2277 | 0.1377 |
| `combined_plane_change` | 0.2525 | 0.2161 |

These figures hold for the tested rows. They are not a global accuracy guarantee.

## Avoid pitfalls

- Supply radii from the central body, not altitudes. Transfers assume coplanar circular orbits.
- Sum burn magnitudes for a delta-v budget; downward Hohmann burns are negative.
- `plane_change` keeps speed fixed; `combined_plane_change` changes speed and plane together.
- `f32::PI` is above mathematical pi and is rejected as a plane-change angle.

## Related

[Lambert transfers between specified positions](solve-lambert-transfer.md),
[orbital elements](convert-orbital-elements.md), [guide index](index.md).
