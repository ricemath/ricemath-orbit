// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Forms with uncertainty that are written from the plain functions by a tool.
use crate::numeric_slope::std_devs;
use crate::uncertain::UncertainError;
use crate::uncertain::{Measured, Uncertain};

/// [`edelbaum_delta_v`](crate::low_thrust::edelbaum_delta_v) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::edelbaum_delta_v_u(m(7.0, 0.01), m(7.0, 0.01), m(0.1, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn edelbaum_delta_v_u(
    v0: Measured<f64>,
    vf: Measured<f64>,
    di: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::low_thrust::edelbaum_delta_v::<f64>(v0.value(), vf.value(), di.value())?;
    let (spread, warning) = std_devs(
        |[v0, vf, di]: &[f64; 3]| {
            crate::low_thrust::edelbaum_delta_v::<f64>(*v0, *vf, *di)
                .ok()
                .map(|r| [r])
        },
        &["v0", "vf", "di"],
        &[v0.value(), vf.value(), di.value()],
        &[v0.std_dev(), vf.std_dev(), di.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`edelbaum_start_yaw`](crate::low_thrust::edelbaum_start_yaw) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::edelbaum_start_yaw_u(m(7.0, 0.01), m(7.0, 0.01), m(0.1, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn edelbaum_start_yaw_u(
    v0: Measured<f64>,
    vf: Measured<f64>,
    di: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result =
        crate::low_thrust::edelbaum_start_yaw::<f64>(v0.value(), vf.value(), di.value())?;
    let (spread, warning) = std_devs(
        |[v0, vf, di]: &[f64; 3]| {
            crate::low_thrust::edelbaum_start_yaw::<f64>(*v0, *vf, *di)
                .ok()
                .map(|r| [r])
        },
        &["v0", "vf", "di"],
        &[v0.value(), vf.value(), di.value()],
        &[v0.std_dev(), vf.std_dev(), di.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`constant_acceleration_time`](crate::low_thrust::constant_acceleration_time) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::constant_acceleration_time_u(m(3.0, 0.01), m(1.0e-3, 0.000_003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn constant_acceleration_time_u(
    dv: Measured<f64>,
    a: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::low_thrust::constant_acceleration_time::<f64>(dv.value(), a.value())?;
    let (spread, warning) = std_devs(
        |[dv, a]: &[f64; 2]| {
            crate::low_thrust::constant_acceleration_time::<f64>(*dv, *a)
                .ok()
                .map(|r| [r])
        },
        &["dv", "a"],
        &[dv.value(), a.value()],
        &[dv.std_dev(), a.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`oberth_excess_speed`](crate::low_thrust::oberth_excess_speed) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::oberth_excess_speed_u(m(1.0, 0.002), m(1.0, 0.002), m(7000.0, 7.0), m(398_600.441_8, 0.4)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn oberth_excess_speed_u(
    v_inf: Measured<f64>,
    dv: Measured<f64>,
    rp: Measured<f64>,
    mu: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::low_thrust::oberth_excess_speed::<f64>(
        v_inf.value(),
        dv.value(),
        rp.value(),
        mu.value(),
    )?;
    let (spread, warning) = std_devs(
        |[v_inf, dv, rp, mu]: &[f64; 4]| {
            crate::low_thrust::oberth_excess_speed::<f64>(*v_inf, *dv, *rp, *mu)
                .ok()
                .map(|r| [r])
        },
        &["v_inf", "dv", "rp", "mu"],
        &[v_inf.value(), dv.value(), rp.value(), mu.value()],
        &[v_inf.std_dev(), dv.std_dev(), rp.std_dev(), mu.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`ground_track_shift`](crate::low_thrust::ground_track_shift) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::ground_track_shift_u(m(5400.0, 10.0), m(7.292_115_9e-5, 1.0e-7)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn ground_track_shift_u(
    period: Measured<f64>,
    omega: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::low_thrust::ground_track_shift::<f64>(period.value(), omega.value())?;
    let (spread, warning) = std_devs(
        |[period, omega]: &[f64; 2]| {
            crate::low_thrust::ground_track_shift::<f64>(*period, *omega)
                .ok()
                .map(|r| [r])
        },
        &["period", "omega"],
        &[period.value(), omega.value()],
        &[period.std_dev(), omega.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`repeat_ground_track_semi_major_axis`](crate::low_thrust::repeat_ground_track_semi_major_axis) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::repeat_ground_track_semi_major_axis_u(15, 1, m(7.292_115_9e-5, 1.0e-8), m(398_600.441_8, 0.4)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn repeat_ground_track_semi_major_axis_u(
    revs: u32,
    days: u32,
    omega: Measured<f64>,
    mu: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::low_thrust::repeat_ground_track_semi_major_axis::<f64>(
        revs,
        days,
        omega.value(),
        mu.value(),
    )?;
    let (spread, warning) = std_devs(
        |[omega, mu]: &[f64; 2]| {
            crate::low_thrust::repeat_ground_track_semi_major_axis::<f64>(revs, days, *omega, *mu)
                .ok()
                .map(|r| [r])
        },
        &["omega", "mu"],
        &[omega.value(), mu.value()],
        &[omega.std_dev(), mu.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`hill_drift_per_orbit`](crate::relative::hill_drift_per_orbit) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::hill_drift_per_orbit_u(m(1.0, 0.003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn hill_drift_per_orbit_u(da: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::relative::hill_drift_per_orbit::<f64>(da.value())?;
    let (spread, warning) = std_devs(
        |[da]: &[f64; 1]| {
            crate::relative::hill_drift_per_orbit::<f64>(*da)
                .ok()
                .map(|r| [r])
        },
        &["da"],
        &[da.value()],
        &[da.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`hill_drift_rate`](crate::relative::hill_drift_rate) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::hill_drift_rate_u(m(0.001, 0.000_003), m(10.0, 0.03)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn hill_drift_rate_u(
    n: Measured<f64>,
    da: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::relative::hill_drift_rate::<f64>(n.value(), da.value())?;
    let (spread, warning) = std_devs(
        |[n, da]: &[f64; 2]| {
            crate::relative::hill_drift_rate::<f64>(*n, *da)
                .ok()
                .map(|r| [r])
        },
        &["n", "da"],
        &[n.value(), da.value()],
        &[n.std_dev(), da.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`cr3bp_mass_ratio`](crate::three_body::cr3bp_mass_ratio) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::cr3bp_mass_ratio_u(m(81.0, 0.2), m(1.0, 0.003)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn cr3bp_mass_ratio_u(
    m1: Measured<f64>,
    m2: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::three_body::cr3bp_mass_ratio::<f64>(m1.value(), m2.value())?;
    let (spread, warning) = std_devs(
        |[m1, m2]: &[f64; 2]| {
            crate::three_body::cr3bp_mass_ratio::<f64>(*m1, *m2)
                .ok()
                .map(|r| [r])
        },
        &["m1", "m2"],
        &[m1.value(), m2.value()],
        &[m1.std_dev(), m2.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`cr3bp_angular_rate`](crate::three_body::cr3bp_angular_rate) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::cr3bp_angular_rate_u(m(4.0e14, 1.0e12), m(3.84e8, 1.0e6)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn cr3bp_angular_rate_u(
    mu_total: Measured<f64>,
    a: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::three_body::cr3bp_angular_rate::<f64>(mu_total.value(), a.value())?;
    let (spread, warning) = std_devs(
        |[mu_total, a]: &[f64; 2]| {
            crate::three_body::cr3bp_angular_rate::<f64>(*mu_total, *a)
                .ok()
                .map(|r| [r])
        },
        &["mu_total", "a"],
        &[mu_total.value(), a.value()],
        &[mu_total.std_dev(), a.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`cr3bp_time_to_si`](crate::three_body::cr3bp_time_to_si) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::cr3bp_time_to_si_u(m(2.0, 0.005), m(0.5, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn cr3bp_time_to_si_u(
    t: Measured<f64>,
    n: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::three_body::cr3bp_time_to_si::<f64>(t.value(), n.value())?;
    let (spread, warning) = std_devs(
        |[t, n]: &[f64; 2]| {
            crate::three_body::cr3bp_time_to_si::<f64>(*t, *n)
                .ok()
                .map(|r| [r])
        },
        &["t", "n"],
        &[t.value(), n.value()],
        &[t.std_dev(), n.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`cr3bp_time_from_si`](crate::three_body::cr3bp_time_from_si) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences
/// that are checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is
/// different on the two sides.
///
/// # Usage
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_orbit::uncertain_rest::cr3bp_time_from_si_u(m(4.0, 0.01), m(0.5, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn cr3bp_time_from_si_u(
    t: Measured<f64>,
    n: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let plain_result = crate::three_body::cr3bp_time_from_si::<f64>(t.value(), n.value())?;
    let (spread, warning) = std_devs(
        |[t, n]: &[f64; 2]| {
            crate::three_body::cr3bp_time_from_si::<f64>(*t, *n)
                .ok()
                .map(|r| [r])
        },
        &["t", "n"],
        &[t.value(), n.value()],
        &[t.std_dev(), n.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}
