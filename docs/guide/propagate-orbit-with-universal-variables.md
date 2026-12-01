# Propagate an orbit state vector with universal variables in Rust

This page computes the position and velocity of a two-body (Kepler) orbit after a time step `dt`,
from a Cartesian state vector, for ellipses, parabolas and hyperbolas. Call
`propagate(state, dt, mu)`: universal-variable propagation with Lagrange `f` and `g` functions.

## Compute the state after a time step

Inputs: `r = [1, 0, 0]` L, `v = [0, 1, 0]` L/t, `dt = pi/2` t, `mu = 1` L^3/t^2 (a circular orbit).

```rust
use ricemath_orbit::{Error, State, propagate};
let start = State {
    r: [1.0_f64, 0.0, 0.0],
    v: [0.0, 1.0, 0.0],
};
let end = propagate(start, core::f64::consts::FRAC_PI_2, 1.0)?;
println!("r = {:?} L, v = {:?} L/t", end.r, end.v);
assert!((end.r[1] - 1.0).abs() < 1e-12);
assert!((end.v[0] + 1.0).abs() < 1e-12);
Ok::<(), Error>(())
```

## Check inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `state.r` | L | finite, not the zero vector | `InvalidInput` `r` |
| `state.v` | L/t | finite | `InvalidInput` `v` |
| `dt` | t | finite; negative goes back in time | `InvalidInput` `dt` |
| `mu` | L^3/t^2 | finite, `> 0` | `InvalidInput` `mu` |

`universal_anomaly(r0, rv0, alpha, dt, mu)` returns `chi` in `sqrt(L)`. It needs `r0 > 0` (L),
finite `rv0 = r·v` (L^2/t), finite `alpha = 2/r0 - v^2/mu` (1/L), finite `dt` and `mu > 0`.

## Handle errors

The result is `Result<State<T>, Error>`. `InvalidInput` names the first bad argument. `NoValue`
means a value is not finite or the search bracket did not close. `NoConvergence` means the
universal anomaly did not converge in 200 Newton steps. Pass errors on with `?`.

## Check accuracy

Largest error against 60-digit mpmath values in the [validation report](../validation-report.json),
in units of `eps * scale` (`scale` includes the condition of the result with respect to its inputs).

| Function | f64 | f32 | Row bound `k` |
|---|---|---|---|
| `propagate` | 49.92 | 4.562 | 128 |
| `universal_anomaly` | 0.5375 | 0.4199 | 64 |

These figures hold for the tested rows (`dt` from `1e-9` periods to 600 periods, and negative).
They are not a global accuracy guarantee.

## Avoid pitfalls

- Use one length unit and one time unit. With km and s, `mu` is in km^3/s^2.
- This is two-body motion only: no `J2`, drag or third body.
- `dt = 0` returns the input state with the same bits.
- A long time step is ill-conditioned: a small input change gives a large position change.
- In `f32`, the type rounds the inputs and overflows earlier than `f64`.

## Related

`universal_anomaly`, `stumpff_c2`, `stumpff_c3`, `state_to_classical`.
Pages: [Stumpff functions](compute-stumpff-functions.md),
[orbital element conversion](convert-orbital-elements.md),
[Lambert transfer](solve-lambert-transfer.md).
