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
    let mut worst = (0.0_f64, String::new());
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
                if (got-want).abs()/bound > worst.0 { worst = ((got-want).abs()/bound, format!("{} {} t={time} component {offset}+{component} difference {}", f[1], tle.satnum, (got-want).abs())); }
                assert!(
                    (got - want).abs() <= bound * 1e9,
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
    eprintln!("Worst relative to printed-place bounds: {worst:?}, {count} rows, {satellites:?}");
    assert!(count > 100, "only {count} vectors replayed");
    assert_eq!(satellites.len(), 9);
}
