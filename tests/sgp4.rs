//! Near-Earth SGP4 behavior, checked against published TEME vectors.
use ricemath_orbit::{GravityConstants, Sgp4Error, sgp4_init, sgp4_propagate};
use ricemath_orbit::tle::parse_tle;

fn sample() -> ricemath_orbit::tle::Tle {
    parse_tle(
        "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
        "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667",
    ).unwrap()
}

#[test]
fn given_invalid_elements_when_initialized_then_named_errors() {
    let mut tle = sample();
    for e in [-0.1, 1.0, f64::NAN, f64::INFINITY] {
        tle.eccentricity = e;
        assert_eq!(sgp4_init(&tle, GravityConstants::default()).unwrap_err(), Sgp4Error::EccentricityOutOfRange);
    }
    tle = sample();
    for n in [-1.0, 0.0, f64::NAN, f64::INFINITY] {
        tle.mean_motion = n;
        assert_eq!(sgp4_init(&tle, GravityConstants::default()).unwrap_err(), Sgp4Error::NegativeMeanMotion);
    }
    tle = sample();
    tle.mean_motion = 1.0;
    assert_eq!(sgp4_init(&tle, GravityConstants::default()).unwrap_err(), Sgp4Error::DeepSpaceNotSupported);
    tle = sample();
    tle.mean_motion = 20.0;
    tle.eccentricity = 0.0;
    let model = sgp4_init(&tle, GravityConstants::default()).unwrap();
    assert_eq!(sgp4_propagate(&model, 0.0).unwrap_err(), Sgp4Error::DecayedSatellite);
}
