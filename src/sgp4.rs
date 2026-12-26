//! Near-Earth SGP4 from Spacetrack Report 3, section 6, with the numerical
//! safeguards and constants of AIAA 2006-6753 Rev 3, sections IV.A/B/E.
//! Only recovered orbital periods below 225 minutes are supported. Output is
//! TEME of date, in km and km/s; time is minutes from the TLE epoch. No SDP4.
use crate::{State, tle::Tle};
use core::f64::consts::{PI, TAU};

/// Gravity model used throughout initialization and propagation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GravityConstants {
    /// WGS-72, used by the published verification cases (the default).
    #[default]
    Wgs72,
    /// WGS-84; TLEs fitted using WGS-72 generally require WGS-72 instead.
    Wgs84,
}

/// Failure of near-Earth SGP4; an error contains no state vector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Sgp4Error {
    /// Initial or propagated eccentricity is outside its supported range.
    EccentricityOutOfRange,
    /// Mean motion is nonpositive or nonfinite.
    NegativeMeanMotion,
    /// Osculating radius is below one Earth radius, or drag exhausted the orbit.
    DecayedSatellite,
    /// Recovered period is at least 225 minutes; SDP4 is not implemented.
    DeepSpaceNotSupported,
    /// A used angle, drag coefficient, or time is invalid or nonfinite.
    InvalidInput,
    /// The generalized [Kepler equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) did not converge.
    NoConvergence,
}

impl core::fmt::Display for Sgp4Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::EccentricityOutOfRange => "SGP4 eccentricity out of range",
            Self::NegativeMeanMotion => "SGP4 mean motion must be positive and finite",
            Self::DecayedSatellite => "SGP4 satellite has decayed",
            Self::DeepSpaceNotSupported => {
                "SGP4 deep-space orbits (period >= 225 minutes) are not supported"
            }
            Self::InvalidInput => "SGP4 input must be finite and within range",
            Self::NoConvergence => "SGP4 Kepler equation did not converge",
        })
    }
}
impl core::error::Error for Sgp4Error {}

#[derive(Clone, Copy, Debug)]
struct Gravity {
    radius: f64,
    j2: f64,
    j3: f64,
    j4: f64,
    xke: f64,
}
impl Gravity {
    fn new(model: GravityConstants) -> Self {
        let (radius, mu, j2, j3, j4) = match model {
            GravityConstants::Wgs72 => (
                6378.135,
                398_600.8,
                0.001_082_616,
                -0.000_002_538_81,
                -0.000_001_655_97,
            ),
            GravityConstants::Wgs84 => (
                6378.137,
                398_600.441_8,
                0.001_082_629_989_05,
                -0.000_002_532_153_06,
                -0.000_001_610_987_61,
            ),
        };
        Self {
            radius,
            j2,
            j3,
            j4,
            xke: 60.0 / libm::sqrt(radius * radius * radius / mu),
        }
    }
}

/// Immutable initialized near-Earth model. Calls are independent and may use any time order.
/// Construct with [`sgp4_init`]; propagate with [`sgp4_propagate`].
#[derive(Clone, Copy, Debug)]
pub struct Sgp4 {
    gravity: Gravity,
    elements: Elements,
    drag: Drag,
    rates: Rates,
}
#[derive(Clone, Copy, Debug)]
struct Elements {
    a: f64,
    n: f64,
    e: f64,
    i: f64,
    node: f64,
    arg: f64,
    mean: f64,
    bstar: f64,
}
#[derive(Clone, Copy, Debug)]
struct Rates {
    mean: f64,
    arg: f64,
    node: f64,
    node_drag: f64,
}
#[derive(Clone, Copy, Debug)]
struct Drag {
    c1: f64,
    c4: f64,
    c5: f64,
    arg: f64,
    mean: f64,
    eta: f64,
    d2: f64,
    d3: f64,
    d4: f64,
    t3: f64,
    t4: f64,
    t5: f64,
    simple: bool,
}

/// Initialize an f64 near-Earth [SGP4 model](https://en.wikipedia.org/wiki/Simplified_perturbations_models) from parsed TLE fields.
/// Use it for orbits whose recovered period is below 225 minutes.
///
/// # Usage
/// Angles in the TLE are degrees; mean motion is rev/day. The recovered period
/// must be below 225 minutes. WGS-72 is [`GravityConstants::default`].
/// The model returns TEME of date position (km) and velocity (km/s).
/// # Errors
/// Returns a named [`Sgp4Error`] for invalid eccentricity, mean motion, angles
/// or drag coefficient, or an unsupported deep-space period (>= 225 minutes).
/// # Examples
/// ```
/// use ricemath_orbit::{sgp4_init, sgp4_propagate, GravityConstants, tle::parse_tle};
/// let tle = parse_tle(
///     "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
///     "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667",
/// )?;
/// let model = sgp4_init(&tle, GravityConstants::default())?;
/// let teme = sgp4_propagate(&model, 360.0)?; // minutes from epoch
/// assert!(teme.r.iter().all(|x| x.is_finite()));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
/// # See also
/// [`crate::tle::parse_tle`], [`sgp4_propagate`].
///
/// # References
///
/// - Hoots and Roehrich (1980), Spacetrack Report No. 3: Models for Propagation of NORAD Element Sets, section 6, printed pp. 10-15 (equations); section 13, pp. 79 and 81 (verification and precision); role: algorithm; read: direct.
/// - Vallado et al. (2006), Revisiting Spacetrack Report #3, sections IV.A/B/E; Table 1; Appendices D/E; role: algorithm; read: direct.
/// - Method: `docs/methods/sgp4.md#sgp4_init`.
/// - Status: complete.
pub fn sgp4_init(tle: &Tle, constants: GravityConstants) -> Result<Sgp4, Sgp4Error> {
    if !tle.eccentricity.is_finite() || !(0.0..1.0).contains(&tle.eccentricity) {
        return Err(Sgp4Error::EccentricityOutOfRange);
    }
    if !tle.mean_motion.is_finite() || tle.mean_motion <= 0.0 {
        return Err(Sgp4Error::NegativeMeanMotion);
    }
    if !tle.bstar.is_finite()
        || !tle.inclination.is_finite()
        || !(0.0..=180.0).contains(&tle.inclination)
        || [tle.raan, tle.arg_perigee, tle.mean_anomaly]
            .iter()
            .any(|x| !x.is_finite())
    {
        return Err(Sgp4Error::InvalidInput);
    }
    let gravity = Gravity::new(constants);
    let i = tle.inclination * (PI / 180.0);
    let e = tle.eccentricity;
    let n0 = tle.mean_motion * (TAU / 1440.0);
    let a1 = libm::pow(gravity.xke / n0, 2.0 / 3.0);
    let beta2 = 1.0 - e * e;
    let c = libm::cos(i);
    let correction = 0.75 * gravity.j2 * (3.0 * c * c - 1.0) / (beta2 * libm::sqrt(beta2));
    let delta1 = correction / (a1 * a1);
    let a0 = a1 * (1.0 - delta1 * (1.0 / 3.0 + delta1 * (1.0 + 134.0 * delta1 / 81.0)));
    let n = n0 / (1.0 + correction / (a0 * a0));
    if !n.is_finite() || n <= 0.0 {
        return Err(Sgp4Error::NegativeMeanMotion);
    }
    if TAU / n >= 225.0 {
        return Err(Sgp4Error::DeepSpaceNotSupported);
    }
    let elements = Elements {
        a: libm::pow(gravity.xke / n, 2.0 / 3.0),
        n,
        e,
        i,
        node: tle.raan * (PI / 180.0),
        arg: tle.arg_perigee * (PI / 180.0),
        mean: tle.mean_anomaly * (PI / 180.0),
        bstar: tle.bstar,
    };
    let drag = Drag::new(elements, gravity);
    let rates = Rates::new(elements, gravity, drag.c1);
    Ok(Sgp4 {
        gravity,
        elements,
        drag,
        rates,
    })
}

impl Rates {
    fn new(el: Elements, g: Gravity, c1: f64) -> Self {
        let c = libm::cos(el.i);
        let c2 = c * c;
        let c4 = c2 * c2;
        let beta2 = 1.0 - el.e * el.e;
        let invp2 = 1.0 / (el.a * el.a * beta2 * beta2);
        let t1 = 1.5 * g.j2 * invp2 * el.n;
        let t2 = 0.5 * t1 * g.j2 * invp2;
        let t3 = -0.46875 * g.j4 * invp2 * invp2 * el.n;
        Self {
            mean: el.n
                + 0.5 * t1 * libm::sqrt(beta2) * (3.0 * c2 - 1.0)
                + 0.0625 * t2 * libm::sqrt(beta2) * (13.0 - 78.0 * c2 + 137.0 * c4),
            arg: -0.5 * t1 * (1.0 - 5.0 * c2)
                + 0.0625 * t2 * (7.0 - 114.0 * c2 + 395.0 * c4)
                + t3 * (3.0 - 36.0 * c2 + 49.0 * c4),
            node: -t1 * c + (0.5 * t2 * (4.0 - 19.0 * c2) + 2.0 * t3 * (3.0 - 7.0 * c2)) * c,
            node_drag: -3.5 * beta2 * t1 * c * c1,
        }
    }
}

impl Drag {
    fn new(el: Elements, g: Gravity) -> Self {
        let perigee = (el.a * (1.0 - el.e) - 1.0) * g.radius;
        let s_height = if perigee < 156.0 {
            (perigee - 78.0).max(20.0)
        } else {
            78.0
        };
        let s = 1.0 + s_height / g.radius;
        let q = libm::pow((120.0 - s_height) / g.radius, 4.0);
        let xi = 1.0 / (el.a - s);
        let eta = el.a * el.e * xi;
        let eta2 = eta * eta;
        let ecc_eta = el.e * eta;
        let psi2 = libm::fabs(1.0 - eta2);
        let coef = q * libm::pow(xi, 4.0) / libm::pow(psi2, 3.5);
        let c = libm::cos(el.i);
        let theta2 = c * c;
        let beta2 = 1.0 - el.e * el.e;
        let c2 = coef
            * el.n
            * (el.a * (1.0 + 1.5 * eta2 + ecc_eta * (4.0 + eta2))
                + 0.375 * g.j2 * xi / psi2
                    * (3.0 * theta2 - 1.0)
                    * (8.0 + 3.0 * eta2 * (8.0 + eta2)));
        let c1 = el.bstar * c2;
        let c3 = if el.e > 1.0e-4 {
            -2.0 * q * libm::pow(xi, 5.0) * g.j3 / g.j2 * el.n * libm::sin(el.i) / el.e
        } else {
            0.0
        };
        let c4 = 2.0
            * el.n
            * coef
            * el.a
            * beta2
            * (eta * (2.0 + 0.5 * eta2) + el.e * (0.5 + 2.0 * eta2)
                - g.j2 * xi / (el.a * psi2)
                    * (-3.0
                        * (3.0 * theta2 - 1.0)
                        * (1.0 + 1.5 * eta2 - ecc_eta * (2.0 + 0.5 * eta2))
                        + 0.75
                            * (1.0 - theta2)
                            * (2.0 * eta2 - ecc_eta * (1.0 + eta2))
                            * libm::cos(2.0 * el.arg)));
        let c5 = 2.0 * coef * el.a * beta2 * (1.0 + 2.75 * (eta2 + ecc_eta) + ecc_eta * eta2);
        let d2 = 4.0 * el.a * xi * c1 * c1;
        let d3 = 4.0 / 3.0 * el.a * xi * xi * (17.0 * el.a + s) * c1 * c1 * c1;
        let d4 = 2.0 / 3.0
            * el.a
            * el.a
            * libm::pow(xi, 3.0)
            * (221.0 * el.a + 31.0 * s)
            * libm::pow(c1, 4.0);
        Self {
            c1,
            c4,
            c5,
            eta,
            d2,
            d3,
            d4,
            simple: perigee < 220.0,
            arg: el.bstar * c3 * libm::cos(el.arg),
            mean: if el.e > 1.0e-4 {
                -2.0 / 3.0 * q * libm::pow(xi, 4.0) * el.bstar / ecc_eta
            } else {
                0.0
            },
            t3: d2 + 2.0 * c1 * c1,
            t4: (3.0 * d3 + 12.0 * c1 * d2 + 10.0 * c1 * c1 * c1) / 4.0,
            t5: (3.0 * d4
                + 12.0 * c1 * d3
                + 6.0 * d2 * d2
                + 30.0 * c1 * c1 * d2
                + 15.0 * libm::pow(c1, 4.0))
                / 5.0,
        }
    }
}

/// Propagate an initialized near-Earth [SGP4 model](https://en.wikipedia.org/wiki/Simplified_perturbations_models) to minutes from epoch.
/// Use positive or negative minutes from the element set's epoch.
///
/// # Usage
/// `minutes` may be positive, negative or zero. Returns position in km and
/// velocity in km/s in the TEME frame of date. Only recovered periods below
/// 225 minutes are supported; deep-space SDP4 is excluded at initialization.
/// Calls do not mutate the model, so time order does not affect results.
/// # Errors
/// Returns [`Sgp4Error`] for a nonfinite time, invalid propagated eccentricity,
/// decay below one Earth radius, a numerical failure, or Kepler nonconvergence.
/// # Examples
/// See the complete initialization and propagation example in [`sgp4_init`].
/// # See also
/// [`sgp4_init`], [`crate::tle::Tle`].
///
/// # References
///
/// - Hoots and Roehrich (1980), Spacetrack Report No. 3: Models for Propagation of NORAD Element Sets, section 6, printed pp. 10-15 (equations); section 13, pp. 79 and 81 (verification and precision); role: algorithm; read: direct.
/// - Vallado et al. (2006), Revisiting Spacetrack Report #3, sections IV.A/B/E; Table 1; Appendices D/E; role: algorithm; read: direct.
/// - Method: `docs/methods/sgp4.md#sgp4_propagate`.
/// - Status: complete.
pub fn sgp4_propagate(model: &Sgp4, minutes: f64) -> Result<State<f64>, Sgp4Error> {
    if !minutes.is_finite() {
        return Err(Sgp4Error::InvalidInput);
    }
    let el = model.secular(minutes)?;
    model.osculating(el)
}

impl Sgp4 {
    fn secular(&self, t: f64) -> Result<Elements, Sgp4Error> {
        let el = self.elements;
        let d = self.drag;
        let mean_df = el.mean + self.rates.mean * t;
        let mut mean = mean_df;
        let mut arg = el.arg + self.rates.arg * t;
        let node = el.node + self.rates.node * t + self.rates.node_drag * t * t;
        let mut a_factor = 1.0 - d.c1 * t;
        let mut e_loss = el.bstar * d.c4 * t;
        let mut longitude = 1.5 * d.c1 * t * t;
        if !d.simple {
            let shift = d.arg * t
                + d.mean
                    * (libm::pow(1.0 + d.eta * libm::cos(mean_df), 3.0)
                        - libm::pow(1.0 + d.eta * libm::cos(el.mean), 3.0));
            mean += shift;
            arg -= shift;
            a_factor -= t * t * (d.d2 + t * (d.d3 + t * d.d4));
            e_loss += el.bstar * d.c5 * (libm::sin(mean) - libm::sin(el.mean));
            longitude += t * t * t * (d.t3 + t * (d.t4 + t * d.t5));
        }
        let a = el.a * a_factor * a_factor;
        if !a.is_finite() || a_factor <= 0.0 || a <= 0.0 {
            return Err(Sgp4Error::DecayedSatellite);
        }
        let e = el.e - e_loss;
        if !e.is_finite() || !(-0.001..1.0).contains(&e) {
            return Err(Sgp4Error::EccentricityOutOfRange);
        }
        Ok(Elements {
            a,
            e: e.max(1.0e-6),
            mean: (mean + el.n * longitude) % TAU,
            arg: arg % TAU,
            node: node % TAU,
            n: self.gravity.xke / libm::pow(a, 1.5),
            ..el
        })
    }

    fn osculating(&self, el: Elements) -> Result<State<f64>, Sgp4Error> {
        let g = self.gravity;
        let c = libm::cos(el.i);
        let s = libm::sin(el.i);
        let invp = 1.0 / (el.a * (1.0 - el.e * el.e));
        // The 180-degree singularity safeguard is described in AIAA IV.A.
        let divisor = if libm::fabs(1.0 + c) > 1.5e-12 {
            1.0 + c
        } else {
            1.5e-12
        };
        let ax = el.e * libm::cos(el.arg);
        let ay = el.e * libm::sin(el.arg) - 0.5 * g.j3 / g.j2 * s * invp;
        let u = (el.mean + el.arg - 0.25 * g.j3 / g.j2 * s * (3.0 + 5.0 * c) / divisor * ax * invp)
            % TAU;
        let ecc_arg = solve_kepler(u, ax, ay)?;
        let (se, ce) = (libm::sin(ecc_arg), libm::cos(ecc_arg));
        let ecos = ax * ce + ay * se;
        let esin = ax * se - ay * ce;
        let beta2 = 1.0 - ax * ax - ay * ay;
        let p = el.a * beta2;
        if !p.is_finite() || p <= 0.0 {
            return Err(Sgp4Error::EccentricityOutOfRange);
        }
        let r = el.a * (1.0 - ecos);
        let beta = libm::sqrt(beta2);
        let cosu = el.a / r * (ce - ax + ay * esin / (1.0 + beta));
        let sinu = el.a / r * (se - ay - ax * esin / (1.0 + beta));
        let sine_double = 2.0 * sinu * cosu;
        let cosine_double = 1.0 - 2.0 * sinu * sinu;
        let k2p = 0.5 * g.j2 / p;
        let k2p2 = k2p / p;
        let radius = r * (1.0 - 1.5 * k2p2 * beta * (3.0 * c * c - 1.0))
            + 0.5 * k2p * (1.0 - c * c) * cosine_double;
        if !radius.is_finite() || radius < 1.0 {
            return Err(Sgp4Error::DecayedSatellite);
        }
        let uk = libm::atan2(sinu, cosu) - 0.25 * k2p2 * (7.0 * c * c - 1.0) * sine_double;
        let node = el.node + 1.5 * k2p2 * c * sine_double;
        let inclination = el.i + 1.5 * k2p2 * c * s * cosine_double;
        let radial = g.xke * libm::sqrt(el.a) * esin / r - k2p * el.n * (1.0 - c * c) * sine_double;
        let transverse = g.xke * libm::sqrt(p) / r
            + k2p * el.n * ((1.0 - c * c) * cosine_double + 1.5 * (3.0 * c * c - 1.0));
        let (direction, tangent) = orientation(uk, node, inclination);
        let result = State {
            r: direction.map(|x| x * radius * g.radius),
            v: core::array::from_fn(|index| {
                let x = direction.get(index).copied().unwrap_or(0.0);
                let y = tangent.get(index).copied().unwrap_or(0.0);
                (radial * x + transverse * y) * (g.radius / 60.0)
            }),
        };
        if result
            .r
            .iter()
            .chain(result.v.iter())
            .any(|x| !x.is_finite())
        {
            return Err(Sgp4Error::InvalidInput);
        }
        Ok(result)
    }
}

fn solve_kepler(u: f64, ax: f64, ay: f64) -> Result<f64, Sgp4Error> {
    let mut value = u;
    for _ in 0..20 {
        let (s, c) = (libm::sin(value), libm::cos(value));
        let delta = ((u - ay * c + ax * s - value) / (1.0 - ay * s - ax * c)).clamp(-0.95, 0.95);
        value += delta;
        if libm::fabs(delta) <= 1.0e-12 {
            return Ok(value);
        }
    }
    Err(Sgp4Error::NoConvergence)
}

fn orientation(u: f64, node: f64, i: f64) -> ([f64; 3], [f64; 3]) {
    let (su, cu) = (libm::sin(u), libm::cos(u));
    let (sn, cn) = (libm::sin(node), libm::cos(node));
    let (si, ci) = (libm::sin(i), libm::cos(i));
    (
        [cn * cu - sn * ci * su, sn * cu + cn * ci * su, si * su],
        [-cn * su - sn * ci * cu, -sn * su + cn * ci * cu, si * cu],
    )
}
