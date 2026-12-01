//! The solutions of Kepler's equation: the eccentric, hyperbolic and true anomaly from the mean
//! anomaly, for the ellipse, the parabola and the hyperbola.
//!
//! Status: planned. Row `KEPLER-EQUATION` writes this module and its test file
//! `tests/kepler.rs`, and sets `status: implemented` in `spec/kepler.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn eccentric_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error>
//! pub fn hyperbolic_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error>
//! pub fn true_from_parabolic_mean<T: Float>(mean_anomaly: T) -> Result<T, Error>
//! pub fn parabolic_mean_from_true<T: Float>(true_anomaly: T) -> Result<T, Error>
//! pub fn true_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (variant `-`).
//!
//! Inputs, checked first in this order: the anomaly finite (`crate::error::check_finite`, name
//! `"mean_anomaly"` or `"true_anomaly"`); then `e`: `eccentric_from_mean`
//! `crate::error::check_elliptic_e`, `hyperbolic_from_mean` `crate::error::check_hyperbolic_e`,
//! `true_from_mean` finite and at least 0 (`crate::error::invalid("e", ..)`). Each result goes
//! through `crate::error::value`.
//!
//! Method (design point C8 of `PLAN.md`):
//!
//! 1. `eccentric_from_mean`: the root `E` of `E - e sin E = M` with the same number of turns.
//!    `e == 0`: `E = M`. Else `n = round(M / (2 pi))`, `m = M - n 2 pi` (in `[-pi, pi]`),
//!    solve for `|m|` and give the sign of `m`, then `E = E_m + n 2 pi`. For `0 < x <= pi` the
//!    function `f(x) = mean_from_eccentric(x, e) - |m|` (the stable form of
//!    `crate::anomaly::mean_from_eccentric`) rises and is convex, so Newton steps from a point
//!    with `f >= 0` fall to the root without overshoot. Start: `hi = min(|m| + e, pi)`,
//!    `lo = |m|`; `c = cbrt(6 |m|)`: when `c < hi` and `f(c) >= 0`, `hi = c`, else when
//!    `c > lo`, `lo = c`. Iterate from `x = hi`: `x' = x - f(x) / f'(x)` with
//!    `f'(x) = (1 - e) + 2 e sin^2(x / 2)`; when `x'` is not inside `[lo, x]`, take
//!    `(lo + x) / 2`. Stop when `f(x) == 0` or `|x' - x| <= 2 EPSILON x'`; at most 100 steps,
//!    then `Error::NoConvergence`. `m == 0` gives 0; `|m| == pi` gives `pi`.
//! 2. `hyperbolic_from_mean`: the root `H` of `e sinh H - H = M`; odd in `M` (solve for `|M|`).
//!    `M == 0` gives 0. `f(x) = mean_from_hyperbolic(x, e) - |M|` rises and is convex for
//!    `x >= 0`. Bounds: `lo = asinh(|M| / e)`, `hi = min(|M| / (e - 1), cbrt(6 |M| / e))`; when
//!    `b = asinh(2 |M| / e) < hi` and `f(b) >= 0`, `hi = b`. Newton steps from `x = hi` as in 1,
//!    with `f'(x) = (e - 1) + 2 e sinh^2(x / 2)` (the stable form of `e cosh x - 1`); at most
//!    100 steps.
//! 3. `true_from_parabolic_mean`: the parabolic mean anomaly is `M = D + D^3 / 3` with
//!    `D = tan(nu / 2)` (that is `M = sqrt(mu / (2 q^3)) (t - tp)`, `q` the periapsis radius).
//!    `D = 2 sinh(asinh(3 M / 2) / 3)` (the real root of the cubic), `nu = 2 atan(D)`.
//! 4. `parabolic_mean_from_true`: `|nu| >= pi` gives `Error::NoValue`; else `D = tan(nu / 2)`,
//!    `M = D + D^3 / 3` computed as `D (1 + D^2 / 3)`; an overflow gives `Error::NoValue`.
//! 5. `true_from_mean`: `e < 1`: `crate::anomaly::true_from_eccentric(eccentric_from_mean(M, e),
//!    e)`; `e == 1`: `true_from_parabolic_mean(M)` (`M` is then the parabolic mean anomaly of
//!    3); `e > 1`: `crate::anomaly::true_from_hyperbolic(hyperbolic_from_mean(M, e), e)`.
//!
//! The stable residual keeps the relative accuracy of the root at `e` near 1 and a small `M`
//! (the textbook residual `E - e sin E - M` loses it there). The tolerance of a solver row is
//! `k = 64` times `eps` times the condition scale of the row; that scale holds the condition of
//! the root with respect to `M` and `e`, which is large at `e` near 1.
