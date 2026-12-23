//! Near-Earth SGP4 behavior, checked against published TEME vectors.
use ricemath_orbit::tle::parse_tle;
use ricemath_orbit::{GravityConstants, Sgp4Error, sgp4_init, sgp4_propagate};

fn sample() -> ricemath_orbit::tle::Tle {
    parse_tle(
        "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
        "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667",
    )
    .unwrap()
}

#[test]
fn given_invalid_elements_when_initialized_then_named_errors() {
    let mut tle = sample();
    for e in [-0.1, 1.0, f64::NAN, f64::INFINITY] {
        tle.eccentricity = e;
        assert_eq!(
            sgp4_init(&tle, GravityConstants::default()).unwrap_err(),
            Sgp4Error::EccentricityOutOfRange
        );
    }
    tle = sample();
    for n in [-1.0, 0.0, f64::NAN, f64::INFINITY] {
        tle.mean_motion = n;
        assert_eq!(
            sgp4_init(&tle, GravityConstants::default()).unwrap_err(),
            Sgp4Error::NegativeMeanMotion
        );
    }
    tle = sample();
    tle.mean_motion = 1.0;
    assert_eq!(
        sgp4_init(&tle, GravityConstants::default()).unwrap_err(),
        Sgp4Error::DeepSpaceNotSupported
    );
    tle = sample();
    tle.mean_motion = 20.0;
    tle.eccentricity = 0.0;
    let model = sgp4_init(&tle, GravityConstants::default()).unwrap();
    assert_eq!(
        sgp4_propagate(&model, 0.0).unwrap_err(),
        Sgp4Error::DecayedSatellite
    );
}

fn elements(fields: &[&str]) -> ricemath_orbit::tle::Tle {
    let mut tle = sample();
    tle.satnum = fields[2].parse().unwrap();
    tle.inclination = fields[3].parse().unwrap();
    tle.raan = fields[4].parse().unwrap();
    tle.eccentricity = fields[5].parse::<f64>().unwrap() * 1e-7;
    tle.arg_perigee = fields[6].parse().unwrap();
    tle.mean_anomaly = fields[7].parse().unwrap();
    tle.mean_motion = fields[8].parse().unwrap();
    tle.bstar = fields[9].parse().unwrap();
    tle
}

#[test]
fn given_published_near_earth_cases_when_propagated_then_teme_vectors_match() {
    let mut count = 0;
    let mut satellites = std::collections::BTreeSet::new();
    for row in include_str!("data/sgp4.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let f: Vec<_> = row.split('\t').collect();
        if f[0] != "sgp4_propagate" {
            continue;
        }
        let tle = elements(&f);
        let model = sgp4_init(&tle, GravityConstants::default()).unwrap();
        let time = f[10].parse().unwrap();
        let state = sgp4_propagate(&model, time)
            .unwrap_or_else(|e| panic!("{} at {time}: {e}", tle.satnum));
        for (offset, got, bound) in [(11, state.r, f[17]), (14, state.v, f[18])] {
            let bound: f64 = bound.parse().unwrap();
            for (component, got) in got.into_iter().enumerate() {
                let want: f64 = f[offset + component].parse().unwrap();
                assert!(
                    (got - want).abs() <= bound,
                    "{} {} t={time} component {offset}+{component}: {got} != {want}, error {}, bound {bound}",
                    f[1],
                    tle.satnum,
                    (got - want).abs()
                );
            }
        }
        count += 1;
        satellites.insert(tle.satnum);
    }
    assert!(count > 100, "only {count} vectors replayed");
    assert_eq!(satellites.len(), 9);
}

#[test]
fn given_period_boundary_when_initialized_then_deep_space_is_rejected() {
    // The branch uses recovered mean motion, rather than raw rev/day.
    for gravity in [GravityConstants::Wgs72, GravityConstants::Wgs84] {
        let mut tle = sample();
        tle.eccentricity = 0.01;
        tle.inclination = 0.0;
        tle.mean_motion = 1440.0 / 225.0;
        assert_eq!(
            sgp4_init(&tle, gravity).unwrap_err(),
            Sgp4Error::DeepSpaceNotSupported
        );
        tle.mean_motion *= 1.01;
        assert!(sgp4_init(&tle, gravity).is_ok());
        tle.mean_motion *= 0.98;
        assert_eq!(
            sgp4_init(&tle, gravity).unwrap_err(),
            Sgp4Error::DeepSpaceNotSupported
        );
    }
}

#[test]
fn given_limiting_geometry_when_propagated_then_finite_and_repeatable() {
    for gravity in [GravityConstants::Wgs72, GravityConstants::Wgs84] {
        for inclination in [0.0, 1e-9, 90.0, 179.999_999, 180.0] {
            for eccentricity in [0.0, 1e-6, 1e-4, 0.1] {
                let mut tle = sample();
                tle.inclination = inclination;
                tle.eccentricity = eccentricity;
                let model = sgp4_init(&tle, gravity).unwrap();
                let baseline = sgp4_propagate(&model, -120.0).unwrap();
                for time in [1440.0, -1440.0, 0.0, 120.0, -120.0] {
                    let state = sgp4_propagate(&model, time).unwrap();
                    assert!(state.r.iter().chain(state.v.iter()).all(|x| x.is_finite()));
                }
                let repeated = sgp4_propagate(&model, -120.0).unwrap();
                assert_eq!(baseline.r.map(f64::to_bits), repeated.r.map(f64::to_bits));
                assert_eq!(baseline.v.map(f64::to_bits), repeated.v.map(f64::to_bits));
            }
        }
    }
    let tle = sample();
    let w72 = sgp4_init(&tle, GravityConstants::Wgs72).unwrap();
    let default = sgp4_init(&tle, GravityConstants::default()).unwrap();
    let w84 = sgp4_init(&tle, GravityConstants::Wgs84).unwrap();
    let state = sgp4_propagate(&w72, 0.0).unwrap();
    assert_eq!(
        state.r.map(f64::to_bits),
        sgp4_propagate(&default, 0.0).unwrap().r.map(f64::to_bits)
    );
    assert_ne!(
        state.r.map(f64::to_bits),
        sgp4_propagate(&w84, 0.0).unwrap().r.map(f64::to_bits)
    );
}

#[test]
fn given_nonfinite_inputs_when_used_then_no_state_is_returned() {
    let model = sgp4_init(&sample(), GravityConstants::default()).unwrap();
    for time in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            sgp4_propagate(&model, time).unwrap_err(),
            Sgp4Error::InvalidInput
        );
    }
    for field in 0..5 {
        let mut tle = sample();
        match field {
            0 => tle.inclination = f64::NAN,
            1 => tle.raan = f64::INFINITY,
            2 => tle.arg_perigee = f64::NAN,
            3 => tle.mean_anomaly = f64::INFINITY,
            _ => tle.bstar = f64::NAN,
        }
        assert_eq!(
            sgp4_init(&tle, GravityConstants::default()).unwrap_err(),
            Sgp4Error::InvalidInput
        );
    }
    assert!(sgp4_propagate(&model, f64::MAX).is_err());
    assert!(sgp4_propagate(&model, -f64::MAX).is_err());
}

#[test]
fn given_decaying_published_cases_when_beyond_lifetime_then_named_errors() {
    let data = include_str!("data/sgp4.tsv");
    for (satnum, time, error) in [
        (28872, 55.0, Sgp4Error::DecayedSatellite),
        (29141, 440.0, Sgp4Error::DecayedSatellite),
        (28350, 1500.0, Sgp4Error::EccentricityOutOfRange),
    ] {
        let fields: Vec<_> = data
            .lines()
            .filter(|s| !s.starts_with('#'))
            .map(|s| s.split('\t').collect::<Vec<_>>())
            .find(|f| f[2].parse::<u32>().unwrap() == satnum)
            .unwrap();
        let model = sgp4_init(&elements(&fields), GravityConstants::default()).unwrap();
        assert_eq!(sgp4_propagate(&model, time).unwrap_err(), error, "{satnum}");
    }
}

#[test]
fn given_exported_propagator_when_documentation_checked_then_scope_and_units_are_explicit() {
    for text in [
        include_str!("../README.md"),
        include_str!("../src/sgp4.rs"),
        include_str!("../spec/sgp4.yaml"),
    ] {
        for required in ["sgp4_init", "sgp4_propagate", "TEME", "km/s", "225 minutes"] {
            assert!(text.contains(required), "missing {required}");
        }
    }
    let error: &dyn core::error::Error = &Sgp4Error::DeepSpaceNotSupported;
    assert!(error.to_string().contains("deep-space"));
}
