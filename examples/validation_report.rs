//! Replay the reference fixtures and write a deterministic JSON validation report.

#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write;
use core::str::FromStr;
use ricemath_orbit::classical::{
    Delaunay, classical_to_delaunay, delaunay_to_classical, flight_path_angle, radius_at_true,
    speed_at_true, true_at_radius,
};
use ricemath_orbit::equinoctial::{
    eccentric_longitude_from_mean, mean_longitude_from_true, true_longitude_from_mean,
};
use ricemath_orbit::j2::{apsidal_period, nodal_period, sun_synchronous_semi_major_axis};
use ricemath_orbit::kepler::{time_of_flight, true_at_time};
use ricemath_orbit::lambert::{lambert_min_energy, lambert_multi, lambert_parabolic_time};
use ricemath_orbit::lambert_izzo::{lambert_izzo, lambert_izzo_multi};
use ricemath_orbit::maneuver::{departure_delta_v, phasing, rendezvous_phase_angle};
use ricemath_orbit::propagate::propagate_j2_secular;
use ricemath_orbit::tle::{parse_tle, tle_checksum};
use ricemath_orbit::{
    BiElliptic, Classical, Direction, Equinoctial, Error, Float, Hohmann, J2Rates, Lambert, State,
    bielliptic, classical_to_equinoctial, classical_to_state, combined_plane_change,
    eccentric_from_mean, eccentric_from_true, equinoctial_to_classical, equinoctial_to_state,
    hohmann, hyperbolic_from_mean, hyperbolic_from_true, j2_rates, lambert, mean_from_eccentric,
    mean_from_hyperbolic, parabolic_mean_from_true, plane_change, propagate, state_to_classical,
    state_to_equinoctial, stumpff_c2, stumpff_c3, sun_synchronous_inclination, true_from_eccentric,
    true_from_hyperbolic, true_from_mean, true_from_parabolic_mean, universal_anomaly,
};
use ricemath_orbit::{GravityConstants, sgp4_init, sgp4_propagate};

// Module declaration order in lib.rs, then function declaration order in each module.
const FUNCTIONS: [&str; 28] = [
    "true_from_eccentric",
    "eccentric_from_true",
    "mean_from_eccentric",
    "true_from_hyperbolic",
    "hyperbolic_from_true",
    "mean_from_hyperbolic",
    "classical_to_state",
    "state_to_classical",
    "equinoctial_to_state",
    "state_to_equinoctial",
    "classical_to_equinoctial",
    "equinoctial_to_classical",
    "j2_rates",
    "sun_synchronous_inclination",
    "eccentric_from_mean",
    "hyperbolic_from_mean",
    "true_from_parabolic_mean",
    "parabolic_mean_from_true",
    "true_from_mean",
    "lambert",
    "hohmann",
    "bielliptic",
    "plane_change",
    "combined_plane_change",
    "universal_anomaly",
    "propagate",
    "stumpff_c2",
    "stumpff_c3",
];

fn pick_state<T: Copy>(state: &State<T>, field: &str) -> Result<T, Error> {
    let ([ax, ay, az], [bx, by, bz]) = (state.r, state.v);
    match field {
        "r_x" => Ok(ax),
        "r_y" => Ok(ay),
        "r_z" => Ok(az),
        "v_x" => Ok(bx),
        "v_y" => Ok(by),
        "v_z" => Ok(bz),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}
fn pick_classical<T: Float>(c: &Classical<T>, field: &str) -> Result<T, Error> {
    match field {
        "p" => Ok(c.p),
        "e" => Ok(c.e),
        "i" => Ok(c.i),
        "raan" => Ok(c.raan),
        "argp" => Ok(c.argp),
        "nu" => Ok(c.nu),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}
fn pick_rates<T: Copy>(rates: &J2Rates<T>, field: &str) -> Result<T, Error> {
    match field {
        "raan_dot" => Ok(rates.raan_dot),
        "argp_dot" => Ok(rates.argp_dot),
        "mean_anomaly_dot" => Ok(rates.mean_anomaly_dot),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}
fn pick_hohmann<T: Copy>(h: &Hohmann<T>, field: &str) -> Result<T, Error> {
    match field {
        "dv1" => Ok(h.dv1),
        "dv2" => Ok(h.dv2),
        "tof" => Ok(h.tof),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}
fn pick_bi<T: Copy>(b: &BiElliptic<T>, field: &str) -> Result<T, Error> {
    match field {
        "dv1" => Ok(b.dv1),
        "dv2" => Ok(b.dv2),
        "dv3" => Ok(b.dv3),
        "tof" => Ok(b.tof),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}
fn pick_lambert<T: Float>(l: &Lambert<T>, field: &str) -> Result<T, Error> {
    let ([ax, ay, az], [bx, by, bz]) = (l.v1, l.v2);
    match field {
        "v1_x" => Ok(ax),
        "v1_y" => Ok(ay),
        "v1_z" => Ok(az),
        "v2_x" => Ok(bx),
        "v2_y" => Ok(by),
        "v2_z" => Ok(bz),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}
fn pick_equinoctial<T: Copy>(q: Equinoctial<T>, field: &str) -> Result<T, Error> {
    match field {
        "p" => Ok(q.p),
        "f" => Ok(q.f),
        "g" => Ok(q.g),
        "h" => Ok(q.h),
        "k" => Ok(q.k),
        "l" => Ok(q.l),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn arg<T: Copy>(a: &[T], index: usize) -> Result<T, Error> {
    a.get(index)
        .copied()
        .ok_or(Error::NoValue { reason: "argument" })
}

fn state<T: Copy>(a: &[T]) -> Result<State<T>, Error> {
    Ok(State {
        r: [arg(a, 0)?, arg(a, 1)?, arg(a, 2)?],
        v: [arg(a, 3)?, arg(a, 4)?, arg(a, 5)?],
    })
}

fn classical<T: Copy>(a: &[T]) -> Result<Classical<T>, Error> {
    Ok(Classical {
        p: arg(a, 0)?,
        e: arg(a, 1)?,
        i: arg(a, 2)?,
        raan: arg(a, 3)?,
        argp: arg(a, 4)?,
        nu: arg(a, 5)?,
    })
}

fn equinoctial<T: Copy>(a: &[T]) -> Result<Equinoctial<T>, Error> {
    Ok(Equinoctial {
        p: arg(a, 0)?,
        f: arg(a, 1)?,
        g: arg(a, 2)?,
        h: arg(a, 3)?,
        k: arg(a, 4)?,
        l: arg(a, 5)?,
    })
}

fn dir(option: &str) -> Result<Direction, Error> {
    match option {
        "prograde" => Ok(Direction::Prograde),
        "retrograde" => Ok(Direction::Retrograde),
        _ => Err(Error::NoValue { reason: "option" }),
    }
}

fn evaluate<T: Float>(name: &str, option: &str, field: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "true_from_eccentric" => true_from_eccentric(arg(a, 0)?, arg(a, 1)?),
        "eccentric_from_true" => eccentric_from_true(arg(a, 0)?, arg(a, 1)?),
        "mean_from_eccentric" => mean_from_eccentric(arg(a, 0)?, arg(a, 1)?),
        "true_from_hyperbolic" => true_from_hyperbolic(arg(a, 0)?, arg(a, 1)?),
        "hyperbolic_from_true" => hyperbolic_from_true(arg(a, 0)?, arg(a, 1)?),
        "mean_from_hyperbolic" => mean_from_hyperbolic(arg(a, 0)?, arg(a, 1)?),
        "classical_to_state" => {
            classical_to_state(classical(a)?, arg(a, 6)?).and_then(|s| pick_state(&s, field))
        }
        "state_to_classical" => {
            state_to_classical(state(a)?, arg(a, 6)?).and_then(|c| pick_classical(&c, field))
        }
        "equinoctial_to_state" => {
            equinoctial_to_state(equinoctial(a)?, arg(a, 6)?).and_then(|s| pick_state(&s, field))
        }
        "state_to_equinoctial" => {
            state_to_equinoctial(state(a)?, arg(a, 6)?).and_then(|q| pick_equinoctial(q, field))
        }
        "classical_to_equinoctial" => {
            classical_to_equinoctial(classical(a)?).and_then(|q| pick_equinoctial(q, field))
        }
        "equinoctial_to_classical" => {
            equinoctial_to_classical(equinoctial(a)?).and_then(|c| pick_classical(&c, field))
        }
        "j2_rates" => j2_rates(
            arg(a, 0)?,
            arg(a, 1)?,
            arg(a, 2)?,
            arg(a, 3)?,
            arg(a, 4)?,
            arg(a, 5)?,
        )
        .and_then(|j| pick_rates(&j, field)),
        "sun_synchronous_inclination" => sun_synchronous_inclination(
            arg(a, 0)?,
            arg(a, 1)?,
            arg(a, 2)?,
            arg(a, 3)?,
            arg(a, 4)?,
            arg(a, 5)?,
        ),
        "eccentric_from_mean" => eccentric_from_mean(arg(a, 0)?, arg(a, 1)?),
        "hyperbolic_from_mean" => hyperbolic_from_mean(arg(a, 0)?, arg(a, 1)?),
        "true_from_parabolic_mean" => true_from_parabolic_mean(arg(a, 0)?),
        "parabolic_mean_from_true" => parabolic_mean_from_true(arg(a, 0)?),
        "true_from_mean" => true_from_mean(arg(a, 0)?, arg(a, 1)?),
        "lambert" => lambert(
            state(a)?.r,
            state(a)?.v,
            arg(a, 6)?,
            arg(a, 7)?,
            dir(option)?,
        )
        .and_then(|l| pick_lambert(&l, field)),
        "hohmann" => {
            hohmann(arg(a, 0)?, arg(a, 1)?, arg(a, 2)?).and_then(|h| pick_hohmann(&h, field))
        }
        "bielliptic" => bielliptic(arg(a, 0)?, arg(a, 1)?, arg(a, 2)?, arg(a, 3)?)
            .and_then(|b| pick_bi(&b, field)),
        "plane_change" => plane_change(arg(a, 0)?, arg(a, 1)?),
        "combined_plane_change" => combined_plane_change(arg(a, 0)?, arg(a, 1)?, arg(a, 2)?),
        "universal_anomaly" => {
            universal_anomaly(arg(a, 0)?, arg(a, 1)?, arg(a, 2)?, arg(a, 3)?, arg(a, 4)?)
        }
        "propagate" => {
            propagate(state(a)?, arg(a, 6)?, arg(a, 7)?).and_then(|s| pick_state(&s, field))
        }
        "stumpff_c2" => stumpff_c2(arg(a, 0)?),
        "stumpff_c3" => stumpff_c3(arg(a, 0)?),
        _ => Err(Error::NoValue { reason: "function" }),
    }
}

// ---- Functions whose reference rows are in `tests/data/` (each file has its own column layout).
// The last five columns of every row are `error o scale k x`; the columns between the function
// name and these five are passed to the evaluator as `cells`.

/// The functions that this part of the report adds, in report order.
const EXTRA: [&str; 27] = [
    "classical_to_delaunay",
    "delaunay_to_classical",
    "flight_path_angle",
    "radius_at_true",
    "speed_at_true",
    "true_at_radius",
    "eccentric_longitude_from_mean",
    "mean_longitude_from_true",
    "true_longitude_from_mean",
    "apsidal_period",
    "nodal_period",
    "sun_synchronous_semi_major_axis",
    "time_of_flight",
    "true_at_time",
    "lambert_min_energy",
    "lambert_multi",
    "lambert_parabolic_time",
    "lambert_izzo",
    "lambert_izzo_multi",
    "departure_delta_v",
    "phasing",
    "rendezvous_phase_angle",
    "propagate_j2_secular",
    "sgp4_init",
    "sgp4_propagate",
    "parse_tle",
    "tle_checksum",
];

fn cell<'a>(cells: &[&'a str], index: usize) -> Result<&'a str, Error> {
    cells
        .get(index)
        .copied()
        .ok_or(Error::NoValue { reason: "cell" })
}

fn num<T: FromStr>(cells: &[&str], index: usize) -> Result<T, Error> {
    cell(cells, index)?
        .parse::<T>()
        .map_err(|_| Error::NoValue { reason: "number" })
}

fn vec3<T: FromStr + Copy>(cells: &[&str], index: usize) -> Result<[T; 3], Error> {
    let mut parts = cell(cells, index)?.split(',');
    let mut next = || {
        parts
            .next()
            .and_then(|s| s.parse::<T>().ok())
            .ok_or(Error::NoValue { reason: "vector" })
    };
    Ok([next()?, next()?, next()?])
}

fn direction(cells: &[&str], index: usize) -> Result<Direction, Error> {
    dir(cell(cells, index)?)
}

/// The text after the `/` of a variant such as `prograde/v1_x`.
fn field_of<'a>(cells: &[&'a str], index: usize) -> Result<&'a str, Error> {
    let v = cell(cells, index)?;
    Ok(v.split_once('/').map_or(v, |(_, f)| f))
}

fn wrap(x: f64) -> f64 {
    x.sin().atan2(x.cos())
}

fn text_number(s: &str) -> Result<f64, String> {
    s.parse().map_err(|_| format!("bad number {s:?}"))
}

fn text_row(line: &str) -> Vec<&str> {
    line.split('\t').collect()
}

fn data_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
}

/// Replays one `tests/data` file: route O inside `k * eps * scale` (angles modulo 2 pi when
/// `angle(function)`), route X inside `1e-6 * scale`, and the named error on error rows.
fn replay_file<T, F>(
    file: &str,
    angle: fn(&str) -> bool,
    eval: F,
) -> Result<Vec<(String, common::Report)>, String>
where
    T: Float + FromStr,
    F: Fn(&str, &[&str]) -> Result<T, Error>,
{
    let path = format!("{}/tests/data/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let mut out: Vec<(String, common::Report)> = Vec::new();
    let mut failures = Vec::new();
    for line in data_lines(&text) {
        let row = text_row(line);
        let n = row.len();
        let (Some(function), Some(tail), Some(cells)) = (
            row.first().copied(),
            n.checked_sub(5).and_then(|s| row.get(s..)),
            n.checked_sub(5).and_then(|s| row.get(1..s)),
        ) else {
            return Err(format!("{file}: bad row {line:?}"));
        };
        let [error, o, scale, k, x] = tail else {
            return Err(format!("{file}: bad row {line:?}"));
        };
        let at = out.iter().position(|(name, _)| name == function);
        let index = at.unwrap_or(out.len());
        if at.is_none() {
            out.push((function.to_string(), common::Report::default()));
        }
        let Some((_, report)) = out.get_mut(index) else {
            return Err("report index".to_string());
        };
        report.rows += 1;
        let got = eval(function, cells);
        if *error != "-" {
            report.error_rows += 1;
            let ok = match error.strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None if *error == "NoValue" => matches!(got, Err(Error::NoValue { .. })),
                None => matches!(got, Err(Error::InvalidInput { name, .. }) if name == *error),
            };
            if !ok {
                failures.push(format!("{file} {function}: expected {error}, got {got:?}"));
            }
            continue;
        }
        let (o, scale, k) = (text_number(o)?, text_number(scale)?, text_number(k)?);
        let y = match got {
            Ok(y) => y.to_f64(),
            Err(e) => {
                failures.push(format!("{file} {function}: expected {o:e}, got {e:?}"));
                continue;
            }
        };
        let gap = |a: f64, b: f64| if angle(function) { wrap(a - b) } else { a - b };
        let unit = T::EPSILON.to_f64() * scale;
        let err = gap(y, o).abs();
        if unit > 0.0 {
            report.worst = report.worst.max(err / unit);
        }
        if err.is_nan() || err > k * unit {
            failures.push(format!("{file} {function}: got {y:e}, oracle {o:e}"));
        }
        if *x != "-" {
            report.x_rows += 1;
            let cross = text_number(x)?;
            if gap(cross, o).abs().is_nan() || gap(cross, o).abs() > 1e-6 * scale {
                failures.push(format!("{file} {function}: route X {cross:e}"));
            }
        }
    }
    if failures.is_empty() {
        Ok(out)
    } else {
        Err(format!(
            "{file}: {} failed rows:\n{}",
            failures.len(),
            failures.join("\n")
        ))
    }
}

fn no_angle(_: &str) -> bool {
    false
}
fn is_angle(function: &str) -> bool {
    matches!(
        function,
        "true_at_time"
            | "mean_longitude_from_true"
            | "eccentric_longitude_from_mean"
            | "true_longitude_from_mean"
    )
}

fn delaunay_eval<T: Float + FromStr>(function: &str, c: &[&str]) -> Result<T, Error> {
    let a = |i| num::<T>(c, i);
    let mu = a(7)?;
    if function == "classical_to_delaunay" {
        let d = classical_to_delaunay(
            Classical {
                p: a(1)?,
                e: a(2)?,
                i: a(3)?,
                raan: a(4)?,
                argp: a(5)?,
                nu: a(6)?,
            },
            mu,
        )?;
        match cell(c, 0)? {
            "big_l" => Ok(d.big_l),
            "big_g" => Ok(d.big_g),
            "big_h" => Ok(d.big_h),
            "l" => Ok(d.l),
            "g" => Ok(d.g),
            "h" => Ok(d.h),
            _ => Err(Error::NoValue { reason: "field" }),
        }
    } else {
        let q = delaunay_to_classical(
            Delaunay {
                big_l: a(1)?,
                big_g: a(2)?,
                big_h: a(3)?,
                l: a(4)?,
                g: a(5)?,
                h: a(6)?,
            },
            mu,
        )?;
        pick_classical(&q, cell(c, 0)?)
    }
}

fn conic_eval<T: Float + FromStr>(function: &str, c: &[&str]) -> Result<T, Error> {
    let a = |i| num::<T>(c, i);
    match function {
        "flight_path_angle" => flight_path_angle(a(1)?, a(2)?),
        "radius_at_true" => radius_at_true(a(1)?, a(2)?, a(3)?),
        "speed_at_true" => speed_at_true(a(1)?, a(2)?, a(3)?, a(4)?),
        "true_at_radius" => true_at_radius(a(1)?, a(2)?, a(3)?),
        _ => Err(Error::NoValue { reason: "function" }),
    }
}

fn equinoctial_eval<T: Float + FromStr>(function: &str, c: &[&str]) -> Result<T, Error> {
    let (f, g, angle) = (num::<T>(c, 0)?, num::<T>(c, 1)?, num::<T>(c, 2)?);
    match function {
        "mean_longitude_from_true" => mean_longitude_from_true(f, g, angle),
        "eccentric_longitude_from_mean" => eccentric_longitude_from_mean(f, g, angle),
        "true_longitude_from_mean" => true_longitude_from_mean(f, g, angle),
        _ => Err(Error::NoValue { reason: "function" }),
    }
}

fn periods_eval<T: Float + FromStr>(function: &str, c: &[&str]) -> Result<T, Error> {
    let a = |i| num::<T>(c, i);
    let args = (a(1)?, a(2)?, a(3)?, a(4)?, a(5)?, a(6)?);
    match function {
        "nodal_period" => nodal_period(args.0, args.1, args.2, args.3, args.4, args.5),
        "apsidal_period" => apsidal_period(args.0, args.1, args.2, args.3, args.4, args.5),
        "sun_synchronous_semi_major_axis" => {
            sun_synchronous_semi_major_axis(args.0, args.1, args.2, args.3, args.4, args.5)
        }
        _ => Err(Error::NoValue { reason: "function" }),
    }
}

fn secular_eval<T: Float + FromStr>(_: &str, c: &[&str]) -> Result<T, Error> {
    let a = |i| num::<T>(c, i);
    let elements = Classical {
        p: a(1)?,
        e: a(2)?,
        i: a(3)?,
        raan: a(4)?,
        argp: a(5)?,
        nu: a(6)?,
    };
    let out = propagate_j2_secular(elements, a(7)?, a(8)?, a(9)?, a(10)?)?;
    pick_classical(&out, cell(c, 0)?)
}

fn kepler_eval<T: Float + FromStr>(function: &str, c: &[&str]) -> Result<T, Error> {
    let a = |i| num::<T>(c, i);
    match function {
        "time_of_flight" => time_of_flight(a(1)?, a(2)?, a(3)?, a(4)?, a(5)?),
        "true_at_time" => true_at_time(a(1)?, a(2)?, a(3)?, a(4)?, a(5)?),
        _ => Err(Error::NoValue { reason: "function" }),
    }
}

fn lambert_eval<T: Float + FromStr>(function: &str, c: &[&str]) -> Result<T, Error> {
    // Columns: variant r1 r2 tof mu direction revs branch.
    let (r1, r2, tof, mu) = (
        vec3::<T>(c, 1)?,
        vec3::<T>(c, 2)?,
        num::<T>(c, 3)?,
        num::<T>(c, 4)?,
    );
    let d = direction(c, 5)?;
    let revs = num::<u32>(c, 6)?;
    let branch = cell(c, 7)?;
    let l = match function {
        "lambert_min_energy" => {
            let (axis, time) = lambert_min_energy(r1, r2, mu, d)?;
            return if cell(c, 0)? == "a_m" {
                Ok(axis)
            } else {
                Ok(time)
            };
        }
        "lambert_parabolic_time" => return lambert_parabolic_time(r1, r2, mu, d),
        "lambert_multi" => lambert_multi(r1, r2, tof, mu, d, revs, branch == "1")?,
        "lambert_izzo" => lambert_izzo(r1, r2, tof, mu, d)?,
        "lambert_izzo_multi" => lambert_izzo_multi(r1, r2, tof, mu, d, revs, branch == "0")?,
        _ => return Err(Error::NoValue { reason: "function" }),
    };
    pick_lambert(&l, field_of(c, 0)?)
}

fn maneuver_eval<T: Float + FromStr>(function: &str, c: &[&str]) -> Result<T, Error> {
    let a = |i| num::<T>(c, i);
    match function {
        "departure_delta_v" => departure_delta_v(a(1)?, a(2)?, a(3)?),
        "rendezvous_phase_angle" => rendezvous_phase_angle(a(1)?, a(2)?, a(3)?),
        "phasing" => phasing(a(1)?, a(2)?, num::<u32>(c, 3)?, a(4)?)
            .and_then(|h| pick_hohmann(&h, cell(c, 0)?)),
        _ => Err(Error::NoValue { reason: "function" }),
    }
}

type Reports = Vec<(String, common::Report)>;

fn lambert_files(f32_file: bool) -> Result<Reports, String> {
    let suffix = if f32_file { "_f32" } else { "" };
    let mut all = Vec::new();
    for stem in ["lambert_bounds", "lambert_multi"] {
        let file = format!("{stem}{suffix}.tsv");
        all.extend(if f32_file {
            replay_file::<f32, _>(&file, no_angle, lambert_eval)?
        } else {
            replay_file::<f64, _>(&file, no_angle, lambert_eval)?
        });
    }
    Ok(all)
}

/// One precision of every file that has an f32 twin.
fn twin_files<T: Float + FromStr>(suffix: &str) -> Result<Reports, String> {
    let mut all = Vec::new();
    let file = |stem: &str| format!("{stem}{suffix}.tsv");
    all.extend(replay_file::<T, _>(
        &file("delaunay"),
        no_angle,
        delaunay_eval,
    )?);
    all.extend(replay_file::<T, _>(
        &file("conic_point"),
        no_angle,
        conic_eval,
    )?);
    all.extend(replay_file::<T, _>(
        &file("equinoctial_longitude"),
        is_angle,
        equinoctial_eval,
    )?);
    all.extend(replay_file::<T, _>(
        &file("j2_periods"),
        no_angle,
        periods_eval,
    )?);
    all.extend(replay_file::<T, _>(
        &file("time_of_flight"),
        is_angle,
        kepler_eval,
    )?);
    all.extend(replay_file::<T, _>(
        &file("phasing"),
        no_angle,
        maneuver_eval,
    )?);
    all.extend(replay_file::<T, _>(
        &file("j2_propagation"),
        no_angle,
        secular_eval,
    )?);
    Ok(all)
}

/// `sgp4_init` or `sgp4_propagate` rows: build the model, propagate to the row time, compare with the published
/// vector. The unit of `worst` is the tolerance of the row (1 is the limit).
fn sgp4_report(function: &str) -> Result<common::Report, String> {
    let path = format!("{}/tests/data/sgp4.tsv", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let mut report = common::Report::default();
    let template = parse_tle(
        "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
        "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667",
    )
    .map_err(|e| e.to_string())?;
    for line in data_lines(&text) {
        let f = text_row(line);
        if f.first() != Some(&function) {
            continue;
        }
        let g =
            |i: usize| -> Result<f64, String> { text_number(f.get(i).ok_or("short sgp4 row")?) };
        let mut tle = template;
        tle.satnum = f
            .get(2)
            .ok_or("short sgp4 row")?
            .parse()
            .map_err(|_| "satnum")?;
        tle.inclination = g(3)?;
        tle.raan = g(4)?;
        tle.eccentricity = g(5)? * 1e-7;
        tle.arg_perigee = g(6)?;
        tle.mean_anomaly = g(7)?;
        tle.mean_motion = g(8)?;
        tle.bstar = g(9)?;
        let model = sgp4_init(&tle, GravityConstants::default()).map_err(|e| e.to_string())?;
        let state = sgp4_propagate(&model, g(10)?).map_err(|e| e.to_string())?;
        report.rows += 1;
        for (offset, got, bound) in [(11, state.r, g(17)?), (14, state.v, g(18)?)] {
            for (n, value) in got.into_iter().enumerate() {
                let err = (value - g(offset + n)?).abs();
                if err.is_nan() || err > bound {
                    return Err(format!(
                        "sgp4_init: row {line:?} error {err:e} bound {bound:e}"
                    ));
                }
                report.worst = report.worst.max(err / bound);
            }
        }
    }
    Ok(report)
}

/// `parse_tle` and `tle_checksum` rows. The unit of `worst` for `parse_tle` is `2.3e-16`
/// relative (the bound of the test); the checksum is exact.
fn tle_reports() -> Result<[common::Report; 2], String> {
    let path = format!("{}/tests/data/tle.tsv", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let (mut parse, mut sum) = (common::Report::default(), common::Report::default());
    for line in data_lines(&text) {
        let f = text_row(line);
        let at = |i: usize| f.get(i).copied().ok_or("short tle row");
        match at(0)? {
            "tle_checksum" => {
                sum.rows += 1;
                if u32::from(tle_checksum(at(2)?)) != at(3)?.parse::<u32>().map_err(|_| "sum")? {
                    return Err(format!("tle_checksum: {line:?}"));
                }
            }
            "parse_tle" => {
                parse.rows += 1;
                let got = parse_tle(at(2)?, at(3)?);
                if at(1)? != "-" {
                    parse.error_rows += 1;
                    if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == at(1)?) {
                        return Err(format!("parse_tle: {line:?}: {got:?}"));
                    }
                    continue;
                }
                let t = got.map_err(|e| e.to_string())?;
                let want = |i: usize| text_number(at(4 + i)?);
                for (i, value) in [(0, f64::from(t.satnum)), (1, f64::from(t.epoch_year))]
                    .into_iter()
                    .chain([
                        (12, f64::from(t.rev_number)),
                        (13, f64::from(t.element_number)),
                    ])
                {
                    if value.to_bits() != want(i)?.to_bits() {
                        return Err(format!("parse_tle: {line:?}: integer field {i}"));
                    }
                }
                let reals = [
                    t.epoch_day,
                    t.ndot,
                    t.nddot,
                    t.bstar,
                    t.eccentricity,
                    t.inclination,
                    t.raan,
                    t.arg_perigee,
                    t.mean_anomaly,
                    t.mean_motion,
                ];
                for (i, value) in reals.into_iter().enumerate() {
                    let w = want(2 + i)?;
                    let err = (value - w).abs();
                    if w != 0.0 {
                        parse.worst = parse.worst.max(err / (2.3e-16 * w.abs()));
                    }
                    if err.is_nan() || err > 2.3e-16 * w.abs() {
                        return Err(format!("parse_tle: {line:?}: field {i}"));
                    }
                }
            }
            other => return Err(format!("tle.tsv: unknown function {other}")),
        }
    }
    Ok([parse, sum])
}

/// The new entries as `(name, f64 report, f32 report or None)` in `EXTRA` order.
type Extra = Vec<(&'static str, common::Report, Option<common::Report>)>;

fn extra() -> Result<Extra, String> {
    let mut r64 = twin_files::<f64>("")?;
    r64.extend(lambert_files(false)?);
    r64.extend(replay_file::<f64, _>(
        "lambert_izzo.tsv",
        no_angle,
        lambert_eval,
    )?);
    let mut r32 = twin_files::<f32>("_f32")?;
    r32.extend(lambert_files(true)?);
    let sgp4 = sgp4_report("sgp4_init")?;
    let sgp4_prop = sgp4_report("sgp4_propagate")?;
    let [parse, sum] = tle_reports()?;
    let mut out = Vec::new();
    for name in EXTRA {
        let find = |list: &Reports| list.iter().find(|(n, _)| n == name).map(|(_, r)| *r);
        let (a, b) = match name {
            "sgp4_init" => (Some(sgp4), None),
            "sgp4_propagate" => (Some(sgp4_prop), None),
            "parse_tle" => (Some(parse), None),
            "tle_checksum" => (Some(sum), None),
            _ => (find(&r64), find(&r32)),
        };
        let a = a.ok_or_else(|| format!("no f64 rows of {name}"))?;
        let both = !matches!(name, "lambert_izzo" | "lambert_izzo_multi");
        if both
            && b.is_none()
            && !matches!(
                name,
                "sgp4_init" | "sgp4_propagate" | "parse_tle" | "tle_checksum"
            )
        {
            return Err(format!("no f32 rows of {name}"));
        }
        out.push((name, a, b));
    }
    Ok(out)
}

fn entry(out: &mut String, name: &str, ty: &str, r: common::Report) -> Result<(), String> {
    write!(out,
        "  {{\"name\":\"{name}\",\"type\":\"{ty}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst).map_err(|e| e.to_string())
}

fn render() -> Result<String, String> {
    let mut out = String::from("[\n");
    let mut first = true;
    for name in FUNCTIONS {
        let r64 = common::replay::<f64, _>(name, |o, f, a| evaluate(name, o, f, a))?;
        let r32 = common::replay::<f32, _>(name, |o, f, a| evaluate(name, o, f, a))?;
        for (ty, report) in [("f64", r64), ("f32", r32)] {
            if !first {
                out.push_str(",\n");
            }
            first = false;
            entry(&mut out, name, ty, report)?;
        }
    }
    for (name, r64, r32) in extra()? {
        for (ty, report) in [("f64", Some(r64)), ("f32", r32)] {
            if let Some(report) = report {
                out.push_str(",\n");
                entry(&mut out, name, ty, report)?;
            }
        }
    }
    out.push_str("\n]\n");
    Ok(out)
}

fn main() -> Result<(), String> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected an output path")?;
    std::fs::write(path, render()?).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn report_covers_every_fixture_function_for_both_types() {
        let report = super::render().unwrap();
        assert_eq!(report, super::render().unwrap());
        assert_eq!(
            report
                .lines()
                .filter(|line| line.starts_with("  {"))
                .count(),
            104
        );
        let fixture = include_str!("../tests/fixtures/values.tsv");
        let names: std::collections::BTreeSet<_> = fixture
            .lines()
            .filter(|line| !line.starts_with('#'))
            .skip(1)
            .filter_map(|line| line.split('\t').next())
            .collect();
        assert_eq!(names.len(), 28);
        for name in names {
            for ty in ["f64", "f32"] {
                let prefix = format!("  {{\"name\":\"{name}\",\"type\":\"{ty}\",");
                assert_eq!(report.matches(&prefix).count(), 1);
            }
        }
    }
}
