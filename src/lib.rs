//! Two-body orbital mechanics for `f32` and `f64`.
//!
//! Anomaly conversions and the [Stumpff functions](https://en.wikipedia.org/wiki/Stumpff_function); the solutions of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) for the
//! ellipse, the parabola and the hyperbola; propagation of a state by the universal variable;
//! conversions between a state and the classical or the modified equinoctial elements; the
//! Lambert problem; [Hohmann](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) and [bi-elliptic transfer](https://en.wikipedia.org/wiki/Bi-elliptic_transfer)s and plane changes; and the secular rates
//! of the `J2` term. Every function returns a value or an [`Error`]. The functions are generic
//! over the sealed trait [`Float`].
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is unit-neutral: give all lengths in one unit `L` and all times in one unit `t`;
//! the gravitational parameter `mu` is then in `L^3 / t^2` and a speed in `L / t`. Angles are
//! in radians.
//!
//! Orbital functions are available at the crate root and through their public modules,
//! for example `ricemath_orbit::true_from_eccentric` and
//! `ricemath_orbit::anomaly::true_from_eccentric`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_orbit::{mean_from_eccentric, stumpff_c2, true_from_eccentric};
//! // A circle: all three anomalies are equal.
//! assert_eq!(true_from_eccentric(0.75_f64, 0.0).unwrap(), 0.75);
//! assert_eq!(mean_from_eccentric(0.75_f64, 0.0).unwrap(), 0.75);
//! // c2(0) = 1/2.
//! assert_eq!(stumpff_c2(0.0_f32).unwrap(), 0.5);
//! ```
//!
//! All orbital solvers are also available at the crate root:
//!
//! ```
//! use ricemath_orbit::{
//!     eccentric_from_mean, true_from_mean, universal_anomaly, propagate,
//!     classical_to_state, state_to_classical, equinoctial_to_state, state_to_equinoctial,
//!     classical_to_equinoctial, equinoctial_to_classical, lambert, hohmann, bielliptic,
//!     plane_change, combined_plane_change, j2_rates, sun_synchronous_inclination,
//!     State, Classical, Direction,
//! };
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod anomaly_u;
mod classical_u;
mod conic_u;
mod dual;
mod equinoctial_u;
mod error;
mod float;
mod j2_u;
mod kepler_u;
mod maneuver_u;
mod number;
mod propagate_u;
mod stumpff_u;
mod types;

mod numeric_slope;
#[path = "generated/uncertain_rest.rs"]
pub mod uncertain_rest;
#[path = "uncertain_vectors_u.rs"]
pub mod uncertain_vectors;

pub mod anomaly;
pub mod batch;
pub mod classical;
pub mod covariance;
pub mod equinoctial;
pub mod j2;
pub mod kepler;
pub mod lambert;
pub mod lambert_izzo;
pub mod low_thrust;
pub mod maneuver;
pub mod propagate;
pub mod relative;
pub mod sgp4;
pub mod stumpff;
pub mod three_body;
pub mod tle;
pub mod uncertain;
pub mod vector;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use sgp4::{GravityConstants, Sgp4, Sgp4Error};
pub use types::{BiElliptic, Classical, Direction, Equinoctial, Hohmann, J2Rates, Lambert, State};

// Root-level re-exports of the orbital functions.
pub use anomaly::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
    true_from_eccentric, true_from_hyperbolic,
};
pub use classical::{classical_to_state, state_to_classical};
pub use equinoctial::{
    classical_to_equinoctial, equinoctial_to_classical, equinoctial_to_state, state_to_equinoctial,
};
pub use j2::{j2_rates, sun_synchronous_inclination};
pub use kepler::{
    eccentric_from_mean, hyperbolic_from_mean, parabolic_mean_from_true, true_from_mean,
    true_from_parabolic_mean,
};
pub use lambert::lambert;
pub use maneuver::{bielliptic, combined_plane_change, hohmann, plane_change};
pub use propagate::{propagate, universal_anomaly};
pub use sgp4::{sgp4_init, sgp4_propagate};
pub use stumpff::{stumpff_c2, stumpff_c3};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
