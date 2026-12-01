//! Impulsive transfers between circular orbits (Hohmann and bi-elliptic) and plane changes.
//!
//! Status: planned. Row `TRANSFERS-AND-PLANE-CHANGES` writes this module and its test file
//! `tests/maneuver.rs`, and sets `status: implemented` in `spec/maneuver.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn hohmann<T: Float>(r1: T, r2: T, mu: T) -> Result<Hohmann<T>, Error>
//! pub fn bielliptic<T: Float>(r1: T, rb: T, r2: T, mu: T) -> Result<BiElliptic<T>, Error>
//! pub fn plane_change<T: Float>(v: T, angle: T) -> Result<T, Error>
//! pub fn combined_plane_change<T: Float>(v1: T, v2: T, angle: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; variant: the field (`dv1`, `dv2`, `dv3`, `tof`) or `-`.
//!
//! Inputs, checked first in the order of the arguments: `r1`, `rb`, `r2`, `mu` finite and
//! greater than 0; `bielliptic` then `rb >= max(r1, r2)`, else `InvalidInput` `"rb"`; `v`,
//! `v1`, `v2` finite and at least 0; `angle` finite in `[0, pi]`.
//!
//! Method (design point C11 of `PLAN.md`; each difference of two square roots is written as a
//! quotient, so that a transfer between two near radii keeps its relative accuracy):
//!
//! 1. `hohmann`: `s = r1 + r2`, `d = (r2 - r1) / s`, `q1 = sqrt(2 r2 / s)`, `q2 = sqrt(2 r1 / s)`;
//!    `dv1 = sqrt(mu / r1) d / (q1 + 1)` (= `sqrt(mu / r1) (q1 - 1)`),
//!    `dv2 = sqrt(mu / r2) d / (1 + q2)` (= `sqrt(mu / r2) (1 - q2)`),
//!    `tof = pi a sqrt(a / mu)` with `a = s / 2`.
//! 2. `bielliptic`: `dv1` as `hohmann` from `r1` to `rb`; `dv3 = -(sqrt(mu / r2) (rb - r2) / (r2 +
//!    rb) / (1 + sqrt(2 rb / (r2 + rb))))`; `dv2 = sqrt(2 mu / rb) (x - y) / (sqrt(x) + sqrt(y))`
//!    with `x = r2 / (r2 + rb)`, `y = r1 / (r1 + rb)` and `x - y = rb (r2 - r1) / ((r2 + rb)
//!    (r1 + rb))`; `tof = pi (a1 sqrt(a1 / mu) + a2 sqrt(a2 / mu))`, `a1 = (r1 + rb) / 2`,
//!    `a2 = (r2 + rb) / 2`.
//! 3. `plane_change`: `2 v sin(angle / 2)`.
//! 4. `combined_plane_change`: `hypot(v1 - v2, 2 sqrt(v1 v2) sin(angle / 2))` (the law of
//!    cosines `sqrt(v1^2 + v2^2 - 2 v1 v2 cos(angle))` cancels at a small angle and near speeds).
//!
//! The tolerance of the rows is `k = 32` times `eps` times the condition scale.
