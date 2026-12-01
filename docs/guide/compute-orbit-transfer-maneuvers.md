# Compute Hohmann transfer delta-v, bi-elliptic transfers and plane changes in Rust

This page computes the delta-v (L/t) and time of flight (t) of a Hohmann transfer or a bi-elliptic
transfer between coplanar circular orbits, and the delta-v of a simple or combined plane change
(inclination change). Call `hohmann`, `bielliptic`, `plane_change` or `combined_plane_change`.

## Compute delta-v between two circular orbits

Inputs: radii `r1 = 1` L, `r2 = 4` L, intermediate apoapsis `rb = 8` L, `mu = 1` L^3/t^2,
speed `v = 1` L/t, new speed `0.5` L/t, plane angle `0.5` rad.

```rust
use ricemath_orbit::{Error, bielliptic, combined_plane_change, hohmann, plane_change};
let transfer = hohmann(1.0_f64, 4.0, 1.0)?;
let three_burn = bielliptic(1.0_f64, 8.0, 4.0, 1.0)?;
let turn = plane_change(1.0_f64, 0.5)?;
let combined = combined_plane_change(1.0_f64, 0.5, 0.5)?;
println!("{transfer:?}");
println!("{three_burn:?}");
println!("plane change = {turn} L/t, combined = {combined} L/t");
assert!(transfer.dv1 > 0.0 && transfer.dv2 > 0.0);
assert!(three_burn.dv3 < 0.0);
assert!((turn - 2.0 * 0.25_f64.sin()).abs() < 1e-12);
Ok::<(), Error>(())
```

## Check inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `r1`, `r2` | L | finite, `> 0` | `InvalidInput` with the name |
| `rb` | L | finite, `>= max(r1, r2)` | `InvalidInput` `rb` |
| `mu` | L^3/t^2 | finite, `> 0` | `InvalidInput` `mu` |
| `v`, `v1`, `v2` | L/t | finite, `>= 0` | `InvalidInput` with the name |
| `angle` | rad | `[0, pi]` | `InvalidInput` `angle` |

## Handle errors

Each function returns `Result<_, Error>`. `InvalidInput` names the first bad argument.
`NoValue` means a result is not a finite value of the type. These closed forms do not iterate.

## Check accuracy

Largest error against 60-digit mpmath values in the [validation report](../validation-report.json),
in units of `eps * scale`. The row bound is `k = 32` in the same units.

| Function | f64 | f32 |
|---|---|---|
| `hohmann` | 0.3490 | 0.7423 |
| `bielliptic` | 0.6408 | 0.3873 |
| `plane_change` | 0.2277 | 0.1377 |
| `combined_plane_change` | 0.2525 | 0.2161 |

These figures hold for the tested rows. They are not a global accuracy guarantee.

## Avoid pitfalls

- `r1`, `r2`, `rb` are radii from the centre of the body, not altitudes.
- Hohmann burns are signed: a transfer down gives negative `dv1` and `dv2`. Add magnitudes
  (`abs`) for the total delta-v.
- `bielliptic` `dv3` is negative when it brakes.
- Give the angle in radians. `f32::PI` lies above pi and is rejected.
- The burns are impulsive; the transfers are between coplanar circular orbits.

## Related

Pages: [Lambert transfer](solve-lambert-transfer.md) for a transfer with a given time,
[orbital element conversion](convert-orbital-elements.md),
[universal-variable propagation](propagate-orbit-with-universal-variables.md).
