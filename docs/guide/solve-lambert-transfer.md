# Solve Lambert's problem for a transfer orbit in Rust

Lambert's problem gives the velocities `v1`, `v2` (L/t) of the two-body transfer orbit from position
`r1` to position `r2` in a time of flight `tof`. Call `lambert(r1, r2, tof, mu, direction)`: a
universal-variable method with no full revolution. It does not use the method of Izzo.

## Compute transfer velocities from two positions and a time

Inputs: `r1 = [1, 0, 0]` L, `r2 = [0, 1, 0]` L, `tof = pi/2` t, `mu = 1` L^3/t^2, prograde.

```rust
use ricemath_orbit::{Direction, Error, lambert};
let r1 = [1.0_f64, 0.0, 0.0];
let r2 = [0.0, 1.0, 0.0];
let tof = core::f64::consts::FRAC_PI_2;
let transfer = lambert(r1, r2, tof, 1.0, Direction::Prograde)?;
println!("v1 = {:?} L/t, v2 = {:?} L/t", transfer.v1, transfer.v2);
// This is a quarter of the unit circular orbit.
assert!((transfer.v1[1] - 1.0).abs() < 1e-12);
assert!((transfer.v2[0] + 1.0).abs() < 1e-12);
Ok::<(), Error>(())
```

## Check inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `r1` | L | finite, not zero | `InvalidInput` `r1` |
| `r2` | L | finite, not zero | `InvalidInput` `r2` |
| `r1`, `r2` together | L | not collinear | `NoValue` |
| `tof` | t | finite, `> 0` | `InvalidInput` `tof` |
| `mu` | L^3/t^2 | finite, `> 0` | `InvalidInput` `mu` |
| `direction` | none | `Prograde`: angular momentum `z >= 0`; `Retrograde`: `z <= 0` | fixed by the type |

## Handle errors

The result is `Result<Lambert<T>, Error>`. `NoValue` means collinear positions (no transfer plane),
a value that the type cannot hold, or a bracket failure. `NoConvergence` means 300 iterations did
not resolve the root.

## Check accuracy

Largest error of `lambert` against 60-digit mpmath values in the
[validation report](../validation-report.json), in units of `eps * scale`: 3.586 (f64) and
2.420 (f32). The row bound is `k = 128`. The report has no numpy/scipy comparison rows for
`lambert`. These figures hold for the tested rows and are not a global accuracy guarantee.

## Avoid pitfalls

- Positions are vectors from the centre of the attracting body, not altitudes.
- Use one length unit and one time unit; `mu` must match them.
- A transfer angle of exactly 0 or 180 degrees has no unique plane. Near these angles the result
  is sensitive to small input changes.
- `Direction` is relative to the `z` axis of your frame.
- The root `lambert` has no full revolution before arrival.

## Related

`propagate` (check the arrival position), `state_to_classical`, `hohmann`.
Pages: [universal-variable propagation](propagate-orbit-with-universal-variables.md),
[transfer maneuvers](compute-orbit-transfer-maneuvers.md),
[orbital element conversion](convert-orbital-elements.md).
