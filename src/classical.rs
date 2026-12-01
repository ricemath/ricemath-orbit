//! Conversions between a state and the classical elements (with the semi-latus rectum `p`).
//!
//! Status: planned. Row `CLASSICAL-ELEMENTS` writes this module and its test file
//! `tests/classical.rs`, and sets `status: implemented` in `spec/classical.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn classical_to_state<T: Float>(elements: Classical<T>, mu: T) -> Result<State<T>, Error>
//! pub fn state_to_classical<T: Float>(state: State<T>, mu: T) -> Result<Classical<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`: `classical_to_state`
//! (variant: the field `r_x` .. `v_z` of the result; arguments `p e i raan argp nu mu`) and
//! `state_to_classical` (variant: the field `p`, `e`, `i`, `raan`, `argp`, `nu`; arguments
//! `r_x r_y r_z v_x v_y v_z mu`).
//!
//! Inputs, checked first in this order. `classical_to_state`: `p` finite and greater than 0;
//! `e` finite and at least 0; `i` finite in `[0, pi]`; `raan`, `argp`, `nu` finite; `mu`
//! finite and greater than 0 (names: the field names, and `"mu"`). Then `d = 1 + e cos(nu)`:
//! `d <= 0`, or `e >= 1` with `|nu| >= pi`, gives `Error::NoValue` (no point of the conic).
//! `state_to_classical`: each part of `state.r` finite and `state.r` not the zero vector (name
//! `"r"`), each part of `state.v` finite (`"v"`), `mu` finite and greater than 0.
//!
//! Method of `classical_to_state` (design point C6 of `PLAN.md`): `r = p / d`; `u = argp + nu`;
//! radial and transverse unit vectors
//! `rhat = [cO cu - sO su ci, sO cu + cO su ci, su si]`,
//! `that = [-cO su - sO cu ci, -sO su + cO cu ci, cu si]` (`cO = cos(raan)`, `su = sin(u)`,
//! ...); `k = sqrt(mu / p)`; position `r rhat`; velocity `(k e sin nu) rhat + (k d) that`.
//!
//! Method of `state_to_classical`: `h = r x v`, `hn = |h|` (`crate::vector`); `hn == 0` gives
//! `Error::NoValue` (a straight-line orbit). `p = hn^2 / mu`. `i = atan2(hypot(hx, hy), hz)`
//! (the textbook `acos(hz / hn)` loses the small inclinations). Node: `nn = hypot(hx, hy)`; when
//! `nn > 0`: `raan = atan2(hx, -hy)` and `xhat = [-hy, hx, 0] / nn`; when `nn == 0`: `raan = 0`
//! and `xhat = [1, 0, 0]`. `yhat = (h / hn) x xhat`. Eccentricity vector
//! `ev = (v x h) / mu - r / |r|`, `e = |ev|`; `argp = atan2(ev . yhat, ev . xhat)` (0 when
//! `e == 0`); argument of latitude `u = atan2(r . yhat, r . xhat)`; `nu = u - argp`. Ranges:
//! `raan` and `argp` in `[0, 2 pi)` (add `2 pi` to a value below 0; a sum that rounds to
//! `2 pi` is 0), `nu` in `(-pi, pi]` (add or take away `2 pi` once).
//!
//! The tolerance of the rows is `k = 128` times `eps` times the condition scale of the row;
//! the scale of an angle of a nearly circular or nearly equatorial orbit is large (the angle
//! is ill-conditioned there), and the fixtures have no result within `1e-6` of a range edge.
