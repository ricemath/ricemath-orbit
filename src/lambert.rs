//! The Lambert problem: the transfer orbit between two positions in a given time (no full
//! revolution), by the universal-variable method.
//!
//! Status: planned. Row `LAMBERT-UNIVERSAL` writes this module and its test file
//! `tests/lambert.rs`, and sets `status: implemented` in `spec/lambert.yaml`. Nothing else is in
//! this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn lambert<T: Float>(r1: [T; 3], r2: [T; 3], tof: T, mu: T, direction: Direction) -> Result<Lambert<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `lambert`; variant
//! `prograde/<field>` or `retrograde/<field>` with the field `v1_x` .. `v2_z` of the result;
//! arguments `r1_x r1_y r1_z r2_x r2_y r2_z tof mu`.
//!
//! Inputs, checked first in this order: each part of `r1` finite and `r1` not the zero vector
//! (name `"r1"`); the same for `r2` (`"r2"`); `tof` finite and greater than 0; `mu` finite and
//! greater than 0.
//!
//! Method (design point C10 of `PLAN.md`):
//!
//! 1. `n1 = |r1|`, `n2 = |r2|`, `cr = r1 x r2`; `|cr| == 0` (the positions are collinear: the
//!    plane is not fixed) gives `Error::NoValue`. `theta = atan2(|cr|, r1 . r2)` in `(0, pi)`.
//!    `tm = 1` when (`cr_z >= 0`) equals (`direction == Prograde`), else `tm = -1` (the long
//!    way). `A = tm sqrt(2 n1 n2) cos(theta / 2)` (the textbook form
//!    `sin(dnu) sqrt(n1 n2 / (1 - cos(dnu)))` is 0/0 near `dnu = 0`).
//! 2. With `c2`, `c3` of `crate::stumpff`: `y(psi) = n1 + n2 + A (psi c3 - 1) / sqrt(c2)`;
//!    where `y >= 0`, `t(psi) = (chi^3 c3 + A sqrt(y)) / sqrt(mu)` with `chi = sqrt(y / c2)`.
//!    `t` rises with `psi` on `y >= 0`, and goes to infinity at `psi = 4 pi^2`.
//! 3. Bracket: `hi = 4 pi^2 (1 - EPSILON)`; `lo = -4 pi^2`, doubled (`lo = 2 lo`) while
//!    `y(lo) >= 0` and `t(lo) > tof` (at most 2000 times; an error of a Stumpff function or the
//!    limit gives `Error::NoValue`). A point with `y < 0` counts as `t < tof`.
//! 4. Bisection with the Illinois step on `t(psi) - tof` until the bracket width is at most
//!    `2 EPSILON max(|lo|, |hi|, 1)`; at most 300 steps, then `Error::NoConvergence`. `psi` is
//!    the end with the smaller residual.
//! 5. `f = 1 - y / n1`, `g = A sqrt(y / mu)`, `gdot = 1 - y / n2`;
//!    `v1 = (r2 - f r1) / g`, `v2 = (gdot r2 - r1) / g`, each part through
//!    `crate::error::value`.
//!
//! The tolerance of the rows is `k = 128` times `eps` times the condition scale (the scale is
//! large near `theta = pi`, where the plane of the transfer is ill-conditioned).
