//! The C ABI of the TLE and SGP4 exports agrees with the published vectors of tests/data/sgp4.tsv.
use ricemath_orbit_capi::{
    RM_ORBIT_GRAVITY_WGS72, RM_ORBIT_INVALID_INPUT, RM_ORBIT_OK, RmOrbitErrorDetail, RmOrbitSgp4,
    RmOrbitState, RmOrbitTle, rm_orbit_parse_tle, rm_orbit_sgp4_init, rm_orbit_sgp4_propagate,
    rm_orbit_tle_checksum,
};

const L1: &str = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753";
const L2: &str = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667";

fn detail() -> RmOrbitErrorDetail {
    // SAFETY: the detail struct holds only integers, floats and character arrays; zero is valid.
    unsafe { core::mem::zeroed() }
}

fn parse() -> RmOrbitTle {
    // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
    let (mut tle, mut d) = (unsafe { core::mem::zeroed::<RmOrbitTle>() }, detail());
    // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
    let code = unsafe {
        rm_orbit_parse_tle(
            L1.as_ptr().cast(),
            L1.len() as u64,
            L2.as_ptr().cast(),
            L2.len() as u64,
            &raw mut tle,
            &raw mut d,
        )
    };
    assert_eq!(code, RM_ORBIT_OK);
    tle
}

/// Given the AIAA satellite 5 vectors, when propagated through the C exports, then all match.
#[test]
fn published_vectors_match() {
    let mut tle = parse();
    assert_eq!((tle.satnum, tle.epoch_year), (5, 2000));
    let mut count = 0;
    for row in include_str!("../../tests/data/sgp4.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let f: Vec<_> = row.split('\t').collect();
        if f[0] != "sgp4_propagate" || f[2] != "5" || f[1] != "aiaa" {
            continue;
        }
        tle.inclination = f[3].parse().unwrap();
        tle.raan = f[4].parse().unwrap();
        tle.eccentricity = f[5].parse::<f64>().unwrap() * 1e-7;
        tle.arg_perigee = f[6].parse().unwrap();
        tle.mean_anomaly = f[7].parse().unwrap();
        tle.mean_motion = f[8].parse().unwrap();
        tle.bstar = f[9].parse().unwrap();
        let (mut model, mut d) = (RmOrbitSgp4 { words: [0; 64] }, detail());
        assert_eq!(
            // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
            unsafe {
                rm_orbit_sgp4_init(
                    &raw const tle,
                    RM_ORBIT_GRAVITY_WGS72,
                    &raw mut model,
                    &raw mut d,
                )
            },
            RM_ORBIT_OK
        );
        let mut state = RmOrbitState {
            r: [0.0; 3],
            v: [0.0; 3],
        };
        let time: f64 = f[10].parse().unwrap();
        assert_eq!(
            // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
            unsafe { rm_orbit_sgp4_propagate(&raw const model, time, &raw mut state, &raw mut d) },
            RM_ORBIT_OK
        );
        for (offset, got, bound) in [(11, state.r, f[17]), (14, state.v, f[18])] {
            let bound: f64 = bound.parse().unwrap();
            for (k, got) in got.into_iter().enumerate() {
                let want: f64 = f[offset + k].parse().unwrap();
                assert!(
                    (got - want).abs() <= bound,
                    "t={time} {offset}+{k}: {got} != {want}"
                );
            }
        }
        count += 1;
    }
    assert!(count >= 5, "only {count} vectors replayed");
}

/// Given a line and bad inputs, when called, then the checksum is a digit and errors name the input.
#[test]
fn checksum_and_errors() {
    let (mut sum, mut d) = (0_u8, detail());
    // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
    let code = unsafe { rm_orbit_tle_checksum(L1.as_ptr().cast(), 68, &raw mut sum, &raw mut d) };
    assert_eq!((code, sum), (RM_ORBIT_OK, 3));
    let mut tle = parse();
    let (mut model, mut state) = (
        RmOrbitSgp4 { words: [0; 64] },
        RmOrbitState {
            r: [0.0; 3],
            v: [0.0; 3],
        },
    );
    tle.eccentricity = 1.0;
    // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
    let code = unsafe { rm_orbit_sgp4_init(&raw const tle, 0, &raw mut model, &raw mut d) };
    assert_eq!(code, RM_ORBIT_INVALID_INPUT + 256);
    assert_eq!(
        // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
        unsafe { rm_orbit_sgp4_init(&raw const tle, 7, &raw mut model, &raw mut d) },
        RM_ORBIT_INVALID_INPUT + 256 * 2
    );
    tle.eccentricity = 0.1;
    assert_eq!(
        // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
        unsafe { rm_orbit_sgp4_init(&raw const tle, 0, &raw mut model, &raw mut d) },
        RM_ORBIT_OK
    );
    let code =
        // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
        unsafe { rm_orbit_sgp4_propagate(&raw const model, f64::NAN, &raw mut state, &raw mut d) };
    assert_eq!(code, RM_ORBIT_INVALID_INPUT + 256 * 2);
    // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
    let mut bad = unsafe { core::mem::zeroed::<RmOrbitTle>() };
    // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
    let code = unsafe {
        rm_orbit_parse_tle(
            L1.as_ptr().cast(),
            10,
            L2.as_ptr().cast(),
            L2.len() as u64,
            &raw mut bad,
            &raw mut d,
        )
    };
    assert_eq!(code & 255, RM_ORBIT_INVALID_INPUT);
    // SAFETY: pointers refer to live, aligned locals or valid buffers of the stated length.
    let code = unsafe {
        rm_orbit_parse_tle(
            core::ptr::null(),
            10,
            L2.as_ptr().cast(),
            69,
            &raw mut bad,
            &raw mut d,
        )
    };
    assert_eq!(code & 255, 4);
}
