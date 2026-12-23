//! The input and result types of the functions.
//!
//! Design point C5 (`PLAN.md`). All types are plain `Copy` structs with public fields, in the
//! units of design point C2: one length unit `L`, one time unit `t` and the gravitational
//! parameter `mu` in `L^3 / t^2`; angles in radians. They are in the seed so that every row and
//! the tests can name them now.

/// A position and a velocity: the Cartesian state of a body in an inertial frame centred on the
/// attracting body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State<T> {
    /// The position `[x, y, z]` in `L`.
    pub r: [T; 3],
    /// The velocity `[vx, vy, vz]` in `L / t`.
    pub v: [T; 3],
}

/// The classical (Keplerian) elements of a conic orbit, with the semi-latus rectum `p` in place
/// of the semi-major axis, so that the set holds for ellipses, parabolas and hyperbolas.
///
/// Ranges of the results of `classical::state_to_classical` (design point C6): `i` in
/// `[0, pi]`; `raan` and `argp` in `[0, 2 pi)`; `nu` in `(-pi, pi]`. An input of
/// `classical::classical_to_state` may hold any finite angle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Classical<T> {
    /// The semi-latus rectum `p = h^2 / mu` in `L` (greater than 0).
    pub p: T,
    /// The eccentricity (at least 0).
    pub e: T,
    /// The inclination.
    pub i: T,
    /// The right ascension (longitude) of the ascending node.
    pub raan: T,
    /// The argument of periapsis.
    pub argp: T,
    /// The true anomaly.
    pub nu: T,
}

/// The modified equinoctial elements (`p`, `f`, `g`, `h`, `k`, `l`) of a conic orbit: no
/// singularity at `e = 0` or `i = 0`; singular only at `i = pi`.
///
/// With the classical elements: `f = e cos(argp + raan)`, `g = e sin(argp + raan)`,
/// `h = tan(i / 2) cos(raan)`, `k = tan(i / 2) sin(raan)`, `l = raan + argp + nu`.
/// Range of `l` in the results of `equinoctial::state_to_equinoctial`: `[0, 2 pi)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Equinoctial<T> {
    /// The semi-latus rectum in `L` (greater than 0).
    pub p: T,
    /// The `x` part of the eccentricity vector in the equinoctial frame.
    pub f: T,
    /// The `y` part of the eccentricity vector in the equinoctial frame.
    pub g: T,
    /// The `x` part of the node vector `tan(i / 2) (cos(raan), sin(raan))`.
    pub h: T,
    /// The `y` part of the node vector.
    pub k: T,
    /// The true longitude `raan + argp + nu`.
    pub l: T,
}

/// The direction of motion of a Lambert transfer about the `z` axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Direction {
    /// The angular momentum of the transfer has a `z` part of at least 0.
    Prograde,
    /// The angular momentum of the transfer has a `z` part of at most 0.
    Retrograde,
}

/// The two velocities of a Lambert transfer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lambert<T> {
    /// The velocity at the first position, at the start of the transfer, in `L / t`.
    pub v1: [T; 3],
    /// The velocity at the second position, at the end of the transfer, in `L / t`.
    pub v2: [T; 3],
}

/// A [Hohmann transfer](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) between two coplanar circular orbits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hohmann<T> {
    /// The velocity change at the first orbit, in `L / t`; less than 0 for a transfer down.
    pub dv1: T,
    /// The velocity change at the second orbit, in `L / t`; less than 0 for a transfer down.
    pub dv2: T,
    /// The time of flight: half the period of the transfer ellipse, in `t`.
    pub tof: T,
}

/// A [bi-elliptic transfer](https://en.wikipedia.org/wiki/Bi-elliptic_transfer) between two coplanar circular orbits through an intermediate apoapsis
/// radius `rb`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiElliptic<T> {
    /// The velocity change at the first orbit, in `L / t`.
    pub dv1: T,
    /// The velocity change at the radius `rb`, in `L / t`; less than 0 when the second orbit is
    /// below the first.
    pub dv2: T,
    /// The velocity change at the second orbit, in `L / t` (less than 0: a braking burn).
    pub dv3: T,
    /// The time of flight: half the periods of the two transfer ellipses, in `t`.
    pub tof: T,
}

/// The secular rates of the angles of an orbit from the `J2` term of the gravity field (first
/// order in `J2`), in radians per `t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct J2Rates<T> {
    /// The rate of the right ascension of the ascending node.
    pub raan_dot: T,
    /// The rate of the argument of periapsis.
    pub argp_dot: T,
    /// The rate of the mean anomaly: the mean motion with its `J2` part.
    pub mean_anomaly_dot: T,
}

#[cfg(test)]
mod tests {
    use super::{BiElliptic, Classical, Direction, Equinoctial, Hohmann, J2Rates, Lambert, State};

    #[test]
    fn types_are_plain_data() {
        let s = State {
            r: [1.0_f64, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        };
        let t = s;
        assert_eq!(s, t);
        let c = Classical {
            p: 1.0_f32,
            e: 0.0,
            i: 0.0,
            raan: 0.0,
            argp: 0.0,
            nu: 0.0,
        };
        let copy = c;
        assert_eq!(c, copy);
        let q = Equinoctial {
            p: 1.0_f64,
            f: 0.0,
            g: 0.0,
            h: 0.0,
            k: 0.0,
            l: 0.0,
        };
        let copy = q;
        assert_eq!(q, copy);
        assert_ne!(Direction::Prograde, Direction::Retrograde);
        let l = Lambert {
            v1: [0.0_f64; 3],
            v2: [1.0; 3],
        };
        assert_ne!(l.v1, l.v2);
        let h = Hohmann {
            dv1: 1.0_f64,
            dv2: 2.0,
            tof: 3.0,
        };
        let copy = h;
        assert_eq!(h, copy);
        let b = BiElliptic {
            dv1: 1.0_f64,
            dv2: 2.0,
            dv3: -1.0,
            tof: 3.0,
        };
        let copy = b;
        assert_eq!(b, copy);
        let j = J2Rates {
            raan_dot: -1.0_f64,
            argp_dot: 1.0,
            mean_anomaly_dot: 2.0,
        };
        let copy = j;
        assert_eq!(j, copy);
    }
}
