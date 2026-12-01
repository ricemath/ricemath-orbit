//! The secular rates of the node, the periapsis and the mean anomaly from the `J2` term of the
//! gravity field (first order), and the inclination of a sun-synchronous orbit.
//!
//! Status: planned. Row `J2-SECULAR-RATES` writes this module and its test file `tests/j2.rs`,
//! and sets `status: implemented` in `spec/j2.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn j2_rates<T: Float>(a: T, e: T, i: T, mu: T, j2: T, r_eq: T) -> Result<J2Rates<T>, Error>
//! pub fn sun_synchronous_inclination<T: Float>(a: T, e: T, raan_dot: T, mu: T, j2: T, r_eq: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; `j2_rates` (variant
//! `raan_dot`, `argp_dot`, `mean_anomaly_dot`) and `sun_synchronous_inclination` (variant `-`).
//!
//! Inputs, checked first in the order of the arguments: `a` finite and greater than 0; `e`
//! (`crate::error::check_elliptic_e`); `i` finite in `[0, pi]`; `raan_dot` finite; `mu`
//! finite and greater than 0; `j2` finite (any sign); `r_eq` finite and greater than 0.
//!
//! Method (design point C12 of `PLAN.md`): `n = sqrt(mu / a) / a`, `p = a (1 - e) (1 + e)`,
//! `q = r_eq / p`, `K = 3 n j2 q^2 / 2`, `eta = sqrt((1 - e) (1 + e))`, `c = cos i`:
//!
//! ```text
//! raan_dot         = -K c
//! argp_dot         = K (5 c^2 - 1) / 2
//! mean_anomaly_dot = n + K eta (3 c^2 - 1) / 2
//! sun-synchronous: c = -raan_dot / K; K == 0 or |c| > 1 gives Error::NoValue; i = acos(c)
//! ```
//!
//! The tolerance of the rows is `k = 32` times `eps` times the condition scale (the
//! cancellation of `5 c^2 - 1` at the critical inclination is in the scale: it comes from the
//! rounding of `i`).
