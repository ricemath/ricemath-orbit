# Compute J2 secular rates and sun-synchronous inclination in Rust

Compute first-order J2 nodal precession (RAAN rate), periapsis precession and mean-anomaly
rate in rad/t, or solve for a sun-synchronous inclination in radians at a supplied node rate.
Use `j2_rates` for rates and `sun_synchronous_inclination` for the inverse problem.

## Compute inclination for a required node rate

Inputs in normalized units: semi-major axis `a = 1` L, `e = 0`, `mu = 1` L^3/t^2,
`j2 = 0.001`, equatorial radius `r_eq = 1` L, required `raan_dot = 0.0001` rad/t.
These are illustrative inputs, not constants for a particular planet or solar year.

```rust
use ricemath_orbit::{Error, j2_rates, sun_synchronous_inclination};
let target = 0.0001_f64;
let inclination = sun_synchronous_inclination(1.0, 0.0, target, 1.0, 0.001, 1.0)?;
let rates = j2_rates(1.0, 0.0, inclination, 1.0, 0.001, 1.0)?;
println!("inclination = {inclination} rad");
println!(
    "node = {}, periapsis = {} rad/t",
    rates.raan_dot, rates.argp_dot
);
println!("mean anomaly = {} rad/t", rates.mean_anomaly_dot);
assert!(inclination > core::f64::consts::FRAC_PI_2);
assert!((rates.raan_dot - target).abs() <= 32.0 * f64::EPSILON * target);
Ok::<(), Error>(())
```

## Check inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `a`, `r_eq` | L | finite, `> 0` | `InvalidInput` with the argument name |
| `e` | dimensionless | finite, `[0, 1)` | `InvalidInput` `e` |
| `i` for `j2_rates` | rad | finite, `[0, pi]` | `InvalidInput` `i` |
| `mu` | L^3/t^2 | finite, `> 0` | `InvalidInput` `mu` |
| `j2` | dimensionless | finite, either sign | `InvalidInput` `j2` |
| `raan_dot` for the inverse | rad/t | finite, either sign | `InvalidInput` `raan_dot` |

## Handle errors

Both functions return `Result<_, Error>`. `InvalidInput` names the first bad argument.
`NoValue` covers nonfinite results. The inverse also returns `NoValue` when `K = 0` or
`abs(raan_dot / K) > 1`, with `K = 3 n J2 (r_eq/p)^2 / 2`, `p = a(1-e^2)`,
`n = sqrt(mu/a)/a`: no inclination can supply that rate.

## Check accuracy

Largest error in the [validation report](../validation-report.json), in units of `eps * scale`.
The row bound is `k = 32`; see [the spec](../../spec/j2.yaml).

| Function | f64 | f32 |
|---|---|---|
| `j2_rates` | 0.2954 | 0.1702 |
| `sun_synchronous_inclination` | 0.3651 | 0.4032 |

These figures hold for the tested rows. They are not a global accuracy guarantee.

## Avoid pitfalls

- Use semi-major axis `a`, not semi-latus rectum `p`, and supply your desired solar node rate.
- Use the same time unit in `mu` and `raan_dot`; the crate supplies no calendar conversion.
- `mean_anomaly_dot` includes Keplerian mean motion, not just the J2 correction.
- These are first-order secular rates for ellipses, not a perturbed state propagator.
- `f32::PI` is above mathematical pi and is rejected as `i`.

## Related

[Convert state vectors and orbital elements](convert-orbital-elements.md),
[propagate two-body motion](propagate-orbit-with-universal-variables.md), [guide index](index.md).
