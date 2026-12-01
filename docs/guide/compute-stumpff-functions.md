# Compute Stumpff functions c2 and c3 in Rust

The Stumpff functions `c2(psi) = (1 - cos sqrt(psi)) / psi` and
`c3(psi) = (sqrt(psi) - sin sqrt(psi)) / sqrt(psi)^3` (also written `C(z)` and `S(z)`) are the
dimensionless functions of the universal-variable form of Kepler motion. Call `stumpff_c2(psi)` and
`stumpff_c3(psi)`. They continue to `psi <= 0` with `sinh` and `cosh` forms.

## Compute c2 and c3 from psi

Inputs: `psi = alpha chi^2` (dimensionless), here `0` and `pi^2`.

```rust
use ricemath_orbit::{Error, stumpff_c2, stumpff_c3};
let pi = core::f64::consts::PI;
let at_zero = (stumpff_c2(0.0_f64)?, stumpff_c3(0.0_f64)?);
let c2 = stumpff_c2(pi * pi)?;
let c3 = stumpff_c3(pi * pi)?;
println!("c2(0) = {}, c3(0) = {}", at_zero.0, at_zero.1);
println!("c2(pi^2) = {c2}, c3(pi^2) = {c3}");
assert!((c2 - 2.0 / (pi * pi)).abs() < 1e-15);
assert!((c3 - 1.0 / (pi * pi)).abs() < 1e-15);
Ok::<(), Error>(())
```

## Check inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `psi` | dimensionless | finite | `InvalidInput` `psi` |
| `psi`, `c2` result | dimensionless | above about `-5.24e5` (f64), `-9.7e3` (f32) | `NoValue` below |
| `psi`, `c3` result | dimensionless | above about `-5.33e5` (f64), `-1.07e4` (f32) | `NoValue` below |

## Handle errors

Both functions return `Result<T, Error>`. `InvalidInput` means `psi` is `NaN` or infinite.
`NoValue` means the result is above the largest value of the type: use `f64`, or check the sign and
size of `psi` (a large negative `psi` is a long hyperbolic arc).

## Check accuracy

Largest error against 60-digit mpmath values in the [validation report](../validation-report.json),
in units of `eps * scale`. The row bound is `k = 32` in the same units.

| Function | f64 | f32 |
|---|---|---|
| `stumpff_c2` | 1.702 | 2.199 |
| `stumpff_c3` | 1.852 | 1.791 |

These figures hold for the tested rows. They are not a global accuracy guarantee.

## Avoid pitfalls

- Do not write your own `(1 - cos s) / psi` near `psi = 0`: it cancels. The crate uses a series for
  `|psi| <= 1` and half-angle forms elsewhere for `c2`.
- `psi` is `alpha chi^2`, not the anomaly `chi` and not an angle in degrees.
- `c2` is zero at `psi = 4 pi^2`; do not divide by it there without a check.
- `f32` overflows at a much smaller `|psi|` than `f64`.

## Related

`universal_anomaly`, `propagate`, `lambert` use these functions.
Pages: [universal-variable propagation](propagate-orbit-with-universal-variables.md),
[Lambert transfer](solve-lambert-transfer.md),
[Kepler and Barker equations](solve-kepler-and-barker-equations.md).
