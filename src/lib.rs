//! Two-body orbital mechanics for `f32` and `f64`.
//!
//! Anomaly conversions and the Stumpff functions; the solutions of Kepler's equation for the
//! ellipse, the parabola and the hyperbola; propagation of a state by the universal variable;
//! conversions between a state and the classical or the modified equinoctial elements; the
//! Lambert problem; Hohmann and bi-elliptic transfers and plane changes; and the secular rates
//! of the `J2` term. Every function returns a value or an [`Error`]. The functions are generic
//! over the sealed trait [`Float`].
//!
//! The crate is unit-neutral: give all lengths in one unit `L` and all times in one unit `t`;
//! the gravitational parameter `mu` is then in `L^3 / t^2` and a speed in `L / t`. Angles are
//! in radians.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`anomaly`], [`stumpff`] and [`vector`] are written. Each other function
//! module holds the description of the functions that a row writes; functions are called by
//! their module path, for example `ricemath_orbit::anomaly::true_from_eccentric`.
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

mod error;
mod float;
mod types;

pub mod anomaly;
pub mod classical;
pub mod equinoctial;
pub mod j2;
pub mod kepler;
pub mod lambert;
pub mod maneuver;
pub mod propagate;
pub mod stumpff;
pub mod vector;

pub use error::Error;
pub use float::Float;
pub use types::{BiElliptic, Classical, Direction, Equinoctial, Hohmann, J2Rates, Lambert, State};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use anomaly::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
    true_from_eccentric, true_from_hyperbolic,
};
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
