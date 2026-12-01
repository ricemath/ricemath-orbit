# Solve a Lambert transfer with universal variables in Rust

Compute departure and arrival velocities from two position vectors and a time of flight with
`lambert(r1, r2, tof, mu, direction)`, the universal-variable Lambert method without a full
revolution. Positions use L, time uses t, and velocities use L/t.

## Compute velocities between two positions

Inputs: `r1 = [1, 0, 0]` L, `r2 = [0, 1, 0]` L, `tof = pi/2` t,
`mu = 1` L^3/t^2, prograde motion. This is a quarter circular orbit in normalized units.

```rust
use ricemath_orbit::{Direction, Error, State, lambert, propagate};
let r1 = [1.0_f64, 0.0, 0.0];
let r2 = [0.0, 1.0, 0.0];
let tof = core::f64::consts::FRAC_PI_2;
let transfer = lambert(r1, r2, tof, 1.0, Direction::Prograde)?;
println!("v1 = {:?} L/t, v2 = {:?} L/t", transfer.v1, transfer.v2);
let arrival = propagate(
    State {
        r: r1,
        v: transfer.v1,
    },
    tof,
    1.0,
)?;
assert!((transfer.v1[1] - 1.0).abs() <= 128.0 * f64::EPSILON);
assert!((arrival.r[1] - r2[1]).abs() <= 128.0 * f64::EPSILON);
Ok::<(), Error>(())
```

## Check inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `r1`, `r2` | L | finite components, nonzero vectors | `InvalidInput` with the argument name |
| `tof` | t | finite, `> 0` | `InvalidInput` `tof` |
| `mu` | L^3/t^2 | finite, `> 0` | `InvalidInput` `mu` |
| `direction` | dimensionless | `Direction::Prograde` or `Direction::Retrograde` | enum selects motion about z |

## Handle errors

The result is `Result<Lambert<T>, Error>`, with fields `v1` and `v2`.
`InvalidInput` names the first bad argument. `NoValue` covers collinear endpoints,
a bracket that cannot be found, or nonfinite arithmetic. `NoConvergence` means the
iteration limit was reached. Pass errors on with `?`.

## Check accuracy

Largest error in the [validation report](../validation-report.json), in units of `eps * scale`.

| Function | f64 | f32 | Row bound `k` |
|---|---|---|---|
| `lambert` | 3.586 | 2.420 | 128 |

These figures hold for the tested rows. They are not a global accuracy guarantee.
The report has no route X rows for `lambert`; see [the spec](../../spec/lambert.yaml)
for the oracle and conservation checks.

## Avoid pitfalls

- `v1` and `v2` are velocities, not burns. Subtract your orbit velocities to obtain burns.
- Prograde and retrograde refer to angular momentum about z, not a fixed short or long way.
- Collinear endpoints have no value, including exactly opposite position vectors.
- This entry point uses universal variables, not the Izzo method named in the citations.
- Keep one length unit and one time unit; no unit conversion is performed.

## Related

[Propagate the departure state](propagate-orbit-with-universal-variables.md),
[compute Stumpff functions](compute-stumpff-functions.md),
[compare circular-orbit maneuvers](compute-orbit-transfer-maneuvers.md), [guide index](index.md).
