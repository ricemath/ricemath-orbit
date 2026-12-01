//! The modified equinoctial elements: conversions with a state and with the classical elements.
//!
//! Status: planned. Row `EQUINOCTIAL-ELEMENTS` writes this module and its test file
//! `tests/equinoctial.rs`, and sets `status: implemented` in `spec/equinoctial.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn equinoctial_to_state<T: Float>(elements: Equinoctial<T>, mu: T) -> Result<State<T>, Error>
//! pub fn state_to_equinoctial<T: Float>(state: State<T>, mu: T) -> Result<Equinoctial<T>, Error>
//! pub fn classical_to_equinoctial<T: Float>(elements: Classical<T>) -> Result<Equinoctial<T>, Error>
//! pub fn equinoctial_to_classical<T: Float>(elements: Equinoctial<T>) -> Result<Classical<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; variant: the field of the result (`r_x` .. `v_z`, `p f g h k l`, or
//! `p e i raan argp nu`); arguments: the fields of the input struct in declaration order, then
//! `mu` where the signature has it.
//!
//! Inputs, checked first in this order: `Equinoctial`: `p` finite and greater than 0, `f`, `g`,
//! `h`, `k`, `l` finite; `Classical`: as in `crate::classical` (`p`, `e`, `i` in `[0, pi]`,
//! `raan`, `argp`, `nu`); `State`: each part finite, `r` not the zero vector (names `"r"`,
//! `"v"`); `mu` finite and greater than 0. Names: the field names.
//!
//! Method (design point C6 of `PLAN.md`). Frame vectors with `s2 = 1 + h^2 + k^2`:
//! `fhat = [1 - k^2 + h^2, 2 h k, -2 k] / s2`, `ghat = [2 h k, 1 + k^2 - h^2, 2 h] / s2`.
//!
//! 1. `equinoctial_to_state`: `w = 1 + f cos l + g sin l`; `w <= 0` gives `Error::NoValue`;
//!    `r = p / w`; position `r (cos l fhat + sin l ghat)`; velocity
//!    `sqrt(mu / p) (-(g + sin l) fhat + (f + cos l) ghat)`.
//! 2. `state_to_equinoctial`: `hv = r x v`, `hn = |hv|`; `hn == 0` gives `Error::NoValue`.
//!    `c = hn + hz` when `hz >= 0`, else `c = (hx^2 + hy^2) / (hn - hz)` (the same value without
//!    cancellation); `c == 0` (`i = pi`) gives `Error::NoValue`. `h = -hy / c`, `k = hx / c`,
//!    `p = hn^2 / mu`; `ev = (v x hv) / mu - r / |r|`; `f = ev . fhat`, `g = ev . ghat`;
//!    `l = atan2(r . ghat, r . fhat)` in `[0, 2 pi)` (rule of `crate::classical`).
//! 3. `classical_to_equinoctial`: `i == pi` gives `Error::NoValue`; `t = tan(i / 2)`,
//!    `lp = argp + raan`; `f = e cos lp`, `g = e sin lp`, `h = t cos raan`, `k = t sin raan`,
//!    `l = raan + argp + nu` (no reduction).
//! 4. `equinoctial_to_classical`: `e = hypot(f, g)`, `t = hypot(h, k)`, `i = 2 atan(t)`;
//!    `raan = atan2(k, h)` (0 when `t == 0`); `lp = atan2(g, f)` (0 when `e == 0`);
//!    `argp = lp - raan` and `raan` in `[0, 2 pi)`, `nu = l - lp` in `(-pi, pi]`.
//!
//! The tolerance of the rows is `k = 128` (state functions) and `k = 64` (element functions)
//! times `eps` times the condition scale of the row.
