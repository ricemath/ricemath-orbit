//! Replay the reference fixtures and write a deterministic JSON validation report.

#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write;
use ricemath_orbit::{
    BiElliptic, Classical, Direction, Equinoctial, Error, Float, Hohmann, J2Rates, Lambert, State,
    bielliptic, classical_to_equinoctial, classical_to_state, combined_plane_change,
    eccentric_from_mean, eccentric_from_true, equinoctial_to_classical, equinoctial_to_state,
    hohmann, hyperbolic_from_mean, hyperbolic_from_true, j2_rates, lambert, mean_from_eccentric,
    mean_from_hyperbolic, parabolic_mean_from_true, plane_change, propagate, state_to_classical,
    state_to_equinoctial, stumpff_c2, stumpff_c3, sun_synchronous_inclination, true_from_eccentric,
    true_from_hyperbolic, true_from_mean, true_from_parabolic_mean, universal_anomaly,
};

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
        let entries: Vec<_> = report
            .lines()
            .filter(|line| line.starts_with("  {"))
            .collect();
        assert_eq!(entries.len(), 56);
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
                assert_eq!(
                    entries
                        .iter()
                        .filter(|line| line.starts_with(&prefix))
                        .count(),
                    1
                );
            }
        }
    }
}
