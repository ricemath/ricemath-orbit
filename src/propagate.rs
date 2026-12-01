//! Kepler propagation of a state by the universal variable (all conics, no reduction to the
//! element sets), and the universal anomaly itself.
//!
//! Status: planned. Row `UNIVERSAL-PROPAGATION` writes this module and its test file
//! `tests/propagate.rs`, and sets `status: implemented` in `spec/propagate.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn universal_anomaly<T: Float>(r0: T, rv0: T, alpha: T, dt: T, mu: T) -> Result<T, Error>
//! pub fn propagate<T: Float>(state: State<T>, dt: T, mu: T) -> Result<State<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`: `universal_anomaly`
//! (variant `-`, arguments `r0 rv0 alpha dt mu`) and `propagate` (variant `r_x`, `r_y`, `r_z`,
//! `v_x`, `v_y`, `v_z`: the field of the result; arguments `r_x r_y r_z v_x v_y v_z dt mu`).
//!
//! Inputs, checked first in the order of the arguments: `r0` finite and greater than 0; `rv0`
//! (the dot product `r . v`), `alpha` (`2 / r0 - v^2 / mu`, the reciprocal of the semi-major
//! axis) and `dt` finite; `mu` finite and greater than 0. `propagate`: each part of
//! `state.r` finite and `state.r` not the zero vector (name `"r"`), each part of `state.v`
//! finite (name `"v"`), `dt` finite, `mu` finite and greater than 0. Use
//! `crate::error::{check_finite, invalid, value}`.
//!
//! Method (design point C9 of `PLAN.md`):
//!
//! 1. The universal Kepler equation in `chi` with `psi = alpha chi^2`, `c2`, `c3` from
//!    `crate::stumpff`:
//!    `F(chi) = (rv0 / sqrt(mu)) chi^2 c2 + (1 - alpha r0) chi^3 c3 + r0 chi - sqrt(mu) dt`.
//!    `F'(chi) = chi^2 c2 + (rv0 / sqrt(mu)) chi (1 - psi c3) + r0 (1 - psi c2)` (the radius,
//!    greater than 0), so `F` rises. `dt == 0` gives 0.
//! 2. Bracket: `lo = 0`, `hi = sqrt(mu) dt / r0`; while `F(hi)` has the sign of `-dt`, set
//!    `lo = hi`, `hi = 2 hi` (at most 2000 times, then `Error::NoValue`). An error of a Stumpff
//!    function (an overflow) passes through as `Error::NoValue`.
//! 3. Newton steps from `hi` with the bracket as a guard: a step outside the bracket takes the
//!    middle; the bracket end on the side of the sign of `F` moves to the new point. Stop when
//!    `F == 0`, when the step is at most `2 EPSILON |chi|`, or when the bracket width is at most
//!    `2 EPSILON max(|lo|, |hi|)`; at most 200 steps, then `Error::NoConvergence`.
//! 4. `propagate`: `r0 = |r|` (`crate::vector::norm`), `rv0 = r . v`, `alpha = 2 / r0 - (v . v)
//!    / mu`, `chi = universal_anomaly(r0, rv0, alpha, dt, mu)`, `psi = alpha chi^2`. Then
//!    `f = 1 - chi^2 c2 / r0` and the stable form
//!    `g = chi (r0 (1 - psi c3) + (rv0 / sqrt(mu)) chi c2) / sqrt(mu)` (the textbook
//!    `dt - chi^3 c3 / sqrt(mu)` subtracts two large terms after many revolutions); `r1 = f r + g v`, `n = |r1|`;
//!    `fdot = sqrt(mu) chi (psi c3 - 1) / (r0 n)`, `gdot = 1 - chi^2 c2 / n`;
//!    `v1 = fdot r + gdot v`. Each part goes through `crate::error::value`.
//!
//! A state with `dt = 0` comes back with the same bits. The tolerance of the rows is `k = 64`
//! (`universal_anomaly`) and `k = 128` (`propagate`) times `eps` times the condition scale.
