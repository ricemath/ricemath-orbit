# Solve Kepler's equation and Barker's equation in Rust

This page finds the true anomaly `nu` (rad) from the mean anomaly `M` for an elliptic orbit (Kepler's
equation `E - e sin E = M`), a parabolic orbit (Barker's equation `M = D + D^3/3`, `D = tan(nu/2)`)
and a hyperbolic orbit (`e sinh H - H = M`). Call `true_from_mean(M, e)`; `e` selects the conic.

## Compute true anomaly from mean anomaly

Inputs: `M = 1` rad on an ellipse with `e = 0.5`; parabolic `M = 1` and hyperbolic `M = 1` (dimensionless).

```rust
use ricemath_orbit::{Error, eccentric_from_mean, mean_from_eccentric, true_from_mean};
let (m, e) = (1.0_f64, 0.5);
let big_e = eccentric_from_mean(m, e)?;
let nu = true_from_mean(m, e)?;
let nu_parabola = true_from_mean(1.0_f64, 1.0)?;
let nu_hyperbola = true_from_mean(1.0_f64, 2.0)?;
println!("E = {big_e} rad, nu = {nu} rad");
println!("parabola nu = {nu_parabola} rad, hyperbola nu = {nu_hyperbola} rad");
assert!((mean_from_eccentric(big_e, e)? - m).abs() < 1e-12);
Ok::<(), Error>(())
```

## Check inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `M` | rad (ellipse), dimensionless (parabola, hyperbola) | finite | `InvalidInput` `mean_anomaly` |
| `e`, `true_from_mean` | dimensionless | `e >= 0` | `InvalidInput` `e` |
| `e`, `eccentric_from_mean` | dimensionless | `0 <= e < 1` | `InvalidInput` `e` |
| `e`, `hyperbolic_from_mean` | dimensionless | `e > 1` | `InvalidInput` `e` |
| `nu`, `parabolic_mean_from_true` | rad | `\|nu\| < pi` | `NoValue` |

## Handle errors

Each function returns `Result<T, Error>`. `InvalidInput` names the first bad argument. `NoValue`
means the result is not finite. `NoConvergence` means a Kepler solver reached its limit of 100 steps.
Pass errors on with `?`, or `match` on them; `Error` is non-exhaustive, so keep a `_` arm.

## Check accuracy

Largest error against 60-digit mpmath values in the [validation report](../validation-report.json),
in units of `eps * scale` (`scale` includes the condition of the result with respect to its inputs).

| Function | f64 | f32 | Row bound `k` |
|---|---|---|---|
| `eccentric_from_mean` | 0.5345 | 0.4783 | 64 |
| `hyperbolic_from_mean` | 0.4489 | 0.5217 | 64 |
| `true_from_mean` | 0.3202 | 0.3131 | 64 |
| `true_from_parabolic_mean` | 0.4787 | 0.4123 | 32 |
| `parabolic_mean_from_true` | 0.3463 | 0.2775 | 32 |

These figures hold for the tested rows. They are not a global accuracy guarantee.

## Avoid pitfalls

- Give angles in radians, not degrees.
- The parabolic `M` is `sqrt(mu / (2 q^3)) (t - tp)`, with periapsis radius `q`; it is not an elliptic mean anomaly.
- The parabola is selected only when `e` is exactly 1.
- Near `e = 1` the root is ill-conditioned with respect to `M` and `e`.
- `f32::PI` lies above pi, so `parabolic_mean_from_true` returns `NoValue` for it.
- Elliptic results keep the number of turns of `M`.

## Related

`true_from_eccentric`, `eccentric_from_true`, `mean_from_eccentric`, `true_from_hyperbolic`,
`hyperbolic_from_true`, `mean_from_hyperbolic`.
Pages: [Stumpff functions](compute-stumpff-functions.md),
[universal-variable propagation](propagate-orbit-with-universal-variables.md).
