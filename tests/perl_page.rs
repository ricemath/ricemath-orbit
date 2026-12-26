//! Replays the call in each example block of `docs/perl.md` through the Rust functions and
//! compares the printed result with the text block after it.
//!
//! The Perl binding passes the numbers of the C library straight through, so a replay through
//! the same Rust functions gives the same numbers. `perl/t/22-examples.t` runs the same blocks
//! through the Perl module when `FFI::Platypus` and the C library are present.
//!
//! Print format (the same in both tests): a number is `%.15g`; a vector is `[a b c]`; a hash is
//! `key=value` pairs sorted by key, with a space between them.

use core::fmt::Write;
use std::collections::BTreeMap;

/// An integer argument of a page call, read from a whole number.
fn to_u32(x: f64) -> u32 {
    format!("{x}").parse().expect("a whole number")
}

use ricemath_orbit as ro;
use ro::classical::Delaunay;
use ro::{Classical, Direction, Equinoctial, State};

#[derive(Clone, Debug)]
enum V {
    N(f64),
    Vec([f64; 3]),
    List(Vec<f64>),
    H(BTreeMap<String, V>),
    Rows(Vec<Vec<f64>>),
}

impl V {
    fn n(&self) -> f64 {
        match self {
            V::N(x) => *x,
            other => panic!("expected a number, got {other:?}"),
        }
    }
    fn v(&self) -> [f64; 3] {
        match self {
            V::Vec(x) => *x,
            other => panic!("expected a vector, got {other:?}"),
        }
    }
    fn list(&self) -> &[f64] {
        match self {
            V::List(x) => x,
            other => panic!("expected a list, got {other:?}"),
        }
    }
    fn f(&self, key: &str) -> &V {
        match self {
            V::H(m) => m.get(key).unwrap_or_else(|| panic!("missing key {key}")),
            other => panic!("expected a hash, got {other:?}"),
        }
    }
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && (self.s[self.i] as char).is_whitespace() {
            self.i += 1;
        }
    }
    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.s.get(self.i) == Some(&c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn word(&mut self) -> String {
        self.ws();
        let start = self.i;
        while self.i < self.s.len()
            && (self.s[self.i].is_ascii_alphanumeric() || b"_.+-".contains(&self.s[self.i]))
        {
            self.i += 1;
        }
        String::from_utf8(self.s[start..self.i].to_vec()).unwrap()
    }
    fn value(&mut self) -> V {
        if self.eat(b'[') {
            let mut parts = Vec::new();
            while !self.eat(b']') {
                parts.push(self.value().n());
                self.eat(b',');
            }
            if parts.len() != 3 {
                return V::List(parts);
            }
            return V::Vec([parts[0], parts[1], parts[2]]);
        }
        if self.eat(b'{') {
            let mut map = BTreeMap::new();
            while !self.eat(b'}') {
                let key = self.word();
                assert!(self.eat(b'=') && self.eat(b'>'), "expected =>");
                let value = self.value();
                map.insert(key, value);
                self.eat(b',');
            }
            return V::H(map);
        }
        let w = self.word();
        V::N(w.parse().unwrap_or_else(|_| panic!("bad number {w}")))
    }
}

fn parse_call(call: &str) -> (String, Vec<V>) {
    let mut p = Parser {
        s: call.as_bytes(),
        i: 0,
    };
    let name = p.word();
    assert!(p.eat(b'('), "call needs a bracket: {call}");
    let mut args = Vec::new();
    while !p.eat(b')') {
        args.push(p.value());
        p.eat(b',');
    }
    (name, args)
}

fn hash(items: Vec<(&str, V)>) -> V {
    V::H(items.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
fn n(x: f64) -> V {
    V::N(x)
}
fn state_v(s: State<f64>) -> V {
    hash(vec![("r", V::Vec(s.r)), ("v", V::Vec(s.v))])
}
fn classical_v(c: Classical<f64>) -> V {
    hash(vec![
        ("p", n(c.p)),
        ("e", n(c.e)),
        ("i", n(c.i)),
        ("raan", n(c.raan)),
        ("argp", n(c.argp)),
        ("nu", n(c.nu)),
    ])
}
fn equinoctial_v(q: Equinoctial<f64>) -> V {
    hash(vec![
        ("p", n(q.p)),
        ("f", n(q.f)),
        ("g", n(q.g)),
        ("h", n(q.h)),
        ("k", n(q.k)),
        ("l", n(q.l)),
    ])
}
fn lambert_v(l: ro::Lambert<f64>) -> V {
    hash(vec![("v1", V::Vec(l.v1)), ("v2", V::Vec(l.v2))])
}
fn hohmann_v(h: ro::Hohmann<f64>) -> V {
    hash(vec![
        ("dv1", n(h.dv1)),
        ("dv2", n(h.dv2)),
        ("tof", n(h.tof)),
    ])
}
fn state_of(v: &V) -> State<f64> {
    State {
        r: v.f("r").v(),
        v: v.f("v").v(),
    }
}
fn classical_of(v: &V) -> Classical<f64> {
    Classical {
        p: v.f("p").n(),
        e: v.f("e").n(),
        i: v.f("i").n(),
        raan: v.f("raan").n(),
        argp: v.f("argp").n(),
        nu: v.f("nu").n(),
    }
}
fn equinoctial_of(v: &V) -> Equinoctial<f64> {
    Equinoctial {
        p: v.f("p").n(),
        f: v.f("f").n(),
        g: v.f("g").n(),
        h: v.f("h").n(),
        k: v.f("k").n(),
        l: v.f("l").n(),
    }
}
fn direction(v: &V) -> Direction {
    if v.n() == 0.0 {
        Direction::Prograde
    } else {
        Direction::Retrograde
    }
}

fn matrix_of(v: &V) -> ro::covariance::Matrix6<f64> {
    let m = v.f("m").list();
    assert_eq!(m.len(), 36, "a matrix has 36 numbers");
    core::array::from_fn(|i| core::array::from_fn(|j| m[i * 6 + j]))
}
fn matrix_v(m: &ro::covariance::Matrix6<f64>) -> V {
    let flat: Vec<f64> = m.iter().flat_map(|row| row.iter().copied()).collect();
    hash(vec![("m", V::List(flat))])
}

/// Call the named function with the parsed arguments.
fn call_1(name: &str, a: &[V]) -> Option<V> {
    let num = |i: usize| a[i].n();
    let ok = |r: Result<f64, ro::Error>| V::N(r.unwrap_or_else(|e| panic!("{name}: {e:?}")));
    let un = |r: Result<V, ro::Error>| r.unwrap_or_else(|e| panic!("{name}: {e:?}"));
    Some(match name {
        "true_from_eccentric" => ok(ro::true_from_eccentric(num(0), num(1))),
        "eccentric_from_true" => ok(ro::eccentric_from_true(num(0), num(1))),
        "mean_from_eccentric" => ok(ro::mean_from_eccentric(num(0), num(1))),
        "true_from_hyperbolic" => ok(ro::true_from_hyperbolic(num(0), num(1))),
        "hyperbolic_from_true" => ok(ro::hyperbolic_from_true(num(0), num(1))),
        "mean_from_hyperbolic" => ok(ro::mean_from_hyperbolic(num(0), num(1))),
        "eccentric_from_mean" => ok(ro::eccentric_from_mean(num(0), num(1))),
        "hyperbolic_from_mean" => ok(ro::hyperbolic_from_mean(num(0), num(1))),
        "true_from_parabolic_mean" => ok(ro::true_from_parabolic_mean(num(0))),
        "parabolic_mean_from_true" => ok(ro::parabolic_mean_from_true(num(0))),
        "true_from_mean" => ok(ro::true_from_mean(num(0), num(1))),
        "stumpff_c2" => ok(ro::stumpff_c2(num(0))),
        "stumpff_c3" => ok(ro::stumpff_c3(num(0))),
        "j2_rates" => un(
            ro::j2_rates(num(0), num(1), num(2), num(3), num(4), num(5)).map(|r| {
                hash(vec![
                    ("raan_dot", n(r.raan_dot)),
                    ("argp_dot", n(r.argp_dot)),
                    ("mean_anomaly_dot", n(r.mean_anomaly_dot)),
                ])
            }),
        ),
        "hohmann" => un(ro::hohmann(num(0), num(1), num(2)).map(hohmann_v)),
        "bielliptic" => un(ro::bielliptic(num(0), num(1), num(2), num(3)).map(|b| {
            hash(vec![
                ("dv1", n(b.dv1)),
                ("dv2", n(b.dv2)),
                ("dv3", n(b.dv3)),
                ("tof", n(b.tof)),
            ])
        })),
        "phasing" => {
            un(ro::maneuver::phasing(num(0), num(1), to_u32(num(2)), num(3)).map(hohmann_v))
        }
        "plane_change" => ok(ro::plane_change(num(0), num(1))),
        "combined_plane_change" => ok(ro::combined_plane_change(num(0), num(1), num(2))),
        "departure_delta_v" => ok(ro::maneuver::departure_delta_v(num(0), num(1), num(2))),
        "rendezvous_phase_angle" => {
            ok(ro::maneuver::rendezvous_phase_angle(num(0), num(1), num(2)))
        }
        "sun_synchronous_inclination" => ok(ro::sun_synchronous_inclination(
            num(0),
            num(1),
            num(2),
            num(3),
            num(4),
            num(5),
        )),
        _ => return None,
    })
}

fn call_2(name: &str, a: &[V]) -> Option<V> {
    let num = |i: usize| a[i].n();
    let ok = |r: Result<f64, ro::Error>| V::N(r.unwrap_or_else(|e| panic!("{name}: {e:?}")));
    let un = |r: Result<V, ro::Error>| r.unwrap_or_else(|e| panic!("{name}: {e:?}"));
    Some(match name {
        "sun_synchronous_semi_major_axis" => ok(ro::j2::sun_synchronous_semi_major_axis(
            num(0),
            num(1),
            num(2),
            num(3),
            num(4),
            num(5),
        )),
        "nodal_period" => ok(ro::j2::nodal_period(
            num(0),
            num(1),
            num(2),
            num(3),
            num(4),
            num(5),
        )),
        "apsidal_period" => ok(ro::j2::apsidal_period(
            num(0),
            num(1),
            num(2),
            num(3),
            num(4),
            num(5),
        )),
        "time_of_flight" => ok(ro::kepler::time_of_flight(
            num(0),
            num(1),
            num(2),
            num(3),
            num(4),
        )),
        "true_at_time" => ok(ro::kepler::true_at_time(
            num(0),
            num(1),
            num(2),
            num(3),
            num(4),
        )),
        "flight_path_angle" => ok(ro::classical::flight_path_angle(num(0), num(1))),
        "radius_at_true" => ok(ro::classical::radius_at_true(num(0), num(1), num(2))),
        "speed_at_true" => ok(ro::classical::speed_at_true(num(0), num(1), num(2), num(3))),
        "true_at_radius" => ok(ro::classical::true_at_radius(num(0), num(1), num(2))),
        "classical_to_state" => {
            un(ro::classical_to_state(classical_of(&a[0]), num(1)).map(state_v))
        }
        "state_to_classical" => {
            un(ro::state_to_classical(state_of(&a[0]), num(1)).map(classical_v))
        }
        "classical_to_delaunay" => {
            un(
                ro::classical::classical_to_delaunay(classical_of(&a[0]), num(1)).map(|d| {
                    hash(vec![
                        ("big_l", n(d.big_l)),
                        ("big_g", n(d.big_g)),
                        ("big_h", n(d.big_h)),
                        ("l", n(d.l)),
                        ("g", n(d.g)),
                        ("h", n(d.h)),
                    ])
                }),
            )
        }
        _ => return None,
    })
}

fn call_3(name: &str, a: &[V]) -> Option<V> {
    let num = |i: usize| a[i].n();
    let vec3 = |i: usize| a[i].v();
    let ok = |r: Result<f64, ro::Error>| V::N(r.unwrap_or_else(|e| panic!("{name}: {e:?}")));
    let un = |r: Result<V, ro::Error>| r.unwrap_or_else(|e| panic!("{name}: {e:?}"));
    Some(match name {
        "delaunay_to_classical" => {
            let d = Delaunay {
                big_l: a[0].f("big_l").n(),
                big_g: a[0].f("big_g").n(),
                big_h: a[0].f("big_h").n(),
                l: a[0].f("l").n(),
                g: a[0].f("g").n(),
                h: a[0].f("h").n(),
            };
            un(ro::classical::delaunay_to_classical(d, num(1)).map(classical_v))
        }
        "equinoctial_to_state" => {
            un(ro::equinoctial_to_state(equinoctial_of(&a[0]), num(1)).map(state_v))
        }
        "state_to_equinoctial" => {
            un(ro::state_to_equinoctial(state_of(&a[0]), num(1)).map(equinoctial_v))
        }
        "classical_to_equinoctial" => {
            un(ro::classical_to_equinoctial(classical_of(&a[0])).map(equinoctial_v))
        }
        "equinoctial_to_classical" => {
            un(ro::equinoctial_to_classical(equinoctial_of(&a[0])).map(classical_v))
        }
        "mean_longitude_from_true" => ok(ro::equinoctial::mean_longitude_from_true(
            num(0),
            num(1),
            num(2),
        )),
        "eccentric_longitude_from_mean" => ok(ro::equinoctial::eccentric_longitude_from_mean(
            num(0),
            num(1),
            num(2),
        )),
        "true_longitude_from_mean" => ok(ro::equinoctial::true_longitude_from_mean(
            num(0),
            num(1),
            num(2),
        )),
        "lambert" => {
            un(ro::lambert(vec3(0), vec3(1), num(2), num(3), direction(&a[4])).map(lambert_v))
        }
        _ => return None,
    })
}

fn call_4(name: &str, a: &[V]) -> Option<V> {
    let num = |i: usize| a[i].n();
    let vec3 = |i: usize| a[i].v();
    let ok = |r: Result<f64, ro::Error>| V::N(r.unwrap_or_else(|e| panic!("{name}: {e:?}")));
    let un = |r: Result<V, ro::Error>| r.unwrap_or_else(|e| panic!("{name}: {e:?}"));
    Some(match name {
        "lambert_multi" => un(ro::lambert::lambert_multi(
            vec3(0),
            vec3(1),
            num(2),
            num(3),
            direction(&a[4]),
            to_u32(num(5)),
            num(6) != 0.0,
        )
        .map(lambert_v)),
        "lambert_izzo" => {
            un(
                ro::lambert_izzo::lambert_izzo(vec3(0), vec3(1), num(2), num(3), direction(&a[4]))
                    .map(lambert_v),
            )
        }
        "lambert_izzo_multi" => un(ro::lambert_izzo::lambert_izzo_multi(
            vec3(0),
            vec3(1),
            num(2),
            num(3),
            direction(&a[4]),
            to_u32(num(5)),
            num(6) != 0.0,
        )
        .map(lambert_v)),
        "lambert_min_energy" => {
            un(
                ro::lambert::lambert_min_energy(vec3(0), vec3(1), num(2), direction(&a[3]))
                    .map(|(axis, time)| hash(vec![("axis", n(axis)), ("time", n(time))])),
            )
        }
        "lambert_parabolic_time" => ok(ro::lambert::lambert_parabolic_time(
            vec3(0),
            vec3(1),
            num(2),
            direction(&a[3]),
        )),
        "universal_anomaly" => ok(ro::universal_anomaly(
            num(0),
            num(1),
            num(2),
            num(3),
            num(4),
        )),
        "propagate" => un(ro::propagate(state_of(&a[0]), num(1), num(2)).map(state_v)),
        "propagate_j2_secular" => un(ro::propagate::propagate_j2_secular(
            classical_of(&a[0]),
            num(1),
            num(2),
            num(3),
            num(4),
        )
        .map(classical_v)),
        "add" => V::Vec(ro::vector::add(vec3(0), vec3(1))),
        "sub" => V::Vec(ro::vector::sub(vec3(0), vec3(1))),
        "scale" => V::Vec(ro::vector::scale(num(0), vec3(1))),
        "dot" => V::N(ro::vector::dot(vec3(0), vec3(1))),
        "cross" => V::Vec(ro::vector::cross(vec3(0), vec3(1))),
        "norm" => V::N(ro::vector::norm(vec3(0))),
        _ => return None,
    })
}

/// The three-body and covariance functions.
fn call_5(name: &str, a: &[V]) -> Option<V> {
    use ro::covariance as cov;
    use ro::three_body as tb;
    let num = |i: usize| a[i].n();
    let vec3 = |i: usize| a[i].v();
    let ok = |r: Result<f64, ro::Error>| V::N(r.unwrap_or_else(|e| panic!("{name}: {e:?}")));
    let un = |r: Result<V, ro::Error>| r.unwrap_or_else(|e| panic!("{name}: {e:?}"));
    Some(match name {
        "cr3bp_mass_ratio" => ok(tb::cr3bp_mass_ratio(num(0), num(1))),
        "cr3bp_angular_rate" => ok(tb::cr3bp_angular_rate(num(1), num(0))),
        "cr3bp_time_to_si" => ok(tb::cr3bp_time_to_si(num(0), num(1))),
        "cr3bp_time_from_si" => ok(tb::cr3bp_time_from_si(num(0), num(1))),
        "cr3bp_to_si" => un(tb::cr3bp_to_si(state_of(&a[0]), num(1), num(2)).map(state_v)),
        "cr3bp_from_si" => un(tb::cr3bp_from_si(state_of(&a[0]), num(1), num(2)).map(state_v)),
        "cr3bp_acceleration" => un(tb::cr3bp_acceleration(vec3(0), vec3(1), num(2)).map(V::Vec)),
        "jacobi_constant" => ok(tb::jacobi_constant(vec3(0), vec3(1), num(2))),
        "lagrange_points" => un(tb::lagrange_points(num(0)).map(|p| {
            hash(vec![
                ("l1", V::Vec(p.l1)),
                ("l2", V::Vec(p.l2)),
                ("l3", V::Vec(p.l3)),
                ("l4", V::Vec(p.l4)),
                ("l5", V::Vec(p.l5)),
            ])
        })),
        "state_transition_matrix" => {
            un(cov::state_transition_matrix(state_of(&a[0]), num(1), num(2)).map(|m| matrix_v(&m)))
        }
        "propagate_covariance" => {
            un(
                cov::propagate_covariance(state_of(&a[0]), matrix_of(&a[1]), num(2), num(3))
                    .map(|m| matrix_v(&m)),
            )
        }
        "propagate_covariance_with_noise" => un(cov::propagate_covariance_with_noise(
            state_of(&a[0]),
            matrix_of(&a[1]),
            matrix_of(&a[2]),
            num(3),
            num(4),
        )
        .map(|m| matrix_v(&m))),
        _ => return None,
    })
}

/// Relative motion and low thrust (module `relative` and `low_thrust`).
fn call_6(name: &str, a: &[V]) -> Option<V> {
    let num = |i: usize| a[i].n();
    let ok = |r: Result<f64, ro::Error>| V::N(r.unwrap_or_else(|e| panic!("{name}: {e:?}")));
    Some(match name {
        "hill_drift_per_orbit" => ok(ro::relative::hill_drift_per_orbit(num(0))),
        "hill_drift_rate" => ok(ro::relative::hill_drift_rate(num(0), num(1))),
        "edelbaum_delta_v" => ok(ro::low_thrust::edelbaum_delta_v(num(0), num(1), num(2))),
        "edelbaum_start_yaw" => ok(ro::low_thrust::edelbaum_start_yaw(num(0), num(1), num(2))),
        "constant_acceleration_time" => {
            ok(ro::low_thrust::constant_acceleration_time(num(0), num(1)))
        }
        "oberth_excess_speed" => ok(ro::low_thrust::oberth_excess_speed(
            num(0),
            num(1),
            num(2),
            num(3),
        )),
        "ground_track_shift" => ok(ro::low_thrust::ground_track_shift(num(0), num(1))),
        "repeat_ground_track_semi_major_axis" => {
            ok(ro::low_thrust::repeat_ground_track_semi_major_axis(
                to_u32(num(0)),
                to_u32(num(1)),
                num(2),
                num(3),
            ))
        }
        "cw_state_transition" => V::Rows(
            ro::relative::cw_state_transition(num(0), num(1))
                .unwrap_or_else(|e| panic!("{name}: {e:?}"))
                .iter()
                .map(|row| row.to_vec())
                .collect(),
        ),
        "cw_propagate" => {
            let s = state_of(&a[0]);
            let (r, v) = ro::relative::cw_propagate(s.r, s.v, num(1), num(2))
                .unwrap_or_else(|e| panic!("{name}: {e:?}"));
            hash(vec![("r", V::Vec(r)), ("v", V::Vec(v))])
        }
        "cw_two_impulse" => {
            let s = state_of(&a[0]);
            let (v1, v2) = ro::relative::cw_two_impulse(s.r, s.v, num(1), num(2))
                .unwrap_or_else(|e| panic!("{name}: {e:?}"));
            hash(vec![("v1", V::Vec(v1)), ("v2", V::Vec(v2))])
        }
        _ => return None,
    })
}

fn call(name: &str, a: &[V]) -> V {
    call_1(name, a)
        .or_else(|| call_2(name, a))
        .or_else(|| call_3(name, a))
        .or_else(|| call_4(name, a))
        .or_else(|| call_5(name, a))
        .or_else(|| call_6(name, a))
        .unwrap_or_else(|| panic!("no replay for {name}"))
}

/// Format like C `%.{digits}g`.
fn fmt_g(x: f64, digits: usize) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    let sci = format!("{:.*e}", digits - 1, x);
    let (mantissa, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let strip = |s: &str| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s.to_string()
        }
    };
    if exp < -4 || exp >= i32::try_from(digits).unwrap() {
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{}e{}{:02}", strip(mantissa), sign, exp.abs())
    } else {
        strip(&format!(
            "{:.*}",
            (i32::try_from(digits).unwrap() - 1 - exp)
                .try_into()
                .unwrap(),
            x
        ))
    }
}

fn show(v: &V) -> String {
    match v {
        V::N(x) => fmt_g(*x, 15),
        V::Vec(x) => format!(
            "[{} {} {}]",
            fmt_g(x[0], 15),
            fmt_g(x[1], 15),
            fmt_g(x[2], 15)
        ),
        V::List(x) => format!(
            "[{}]",
            x.iter()
                .map(|y| fmt_g(*y, 15))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        V::Rows(rows) => rows
            .iter()
            .map(|row| {
                let cells: Vec<String> = row.iter().map(|x| fmt_g(*x, 15)).collect();
                format!("[{}]", cells.join(" "))
            })
            .collect::<Vec<_>>()
            .join("\n"),
        V::H(m) => m
            .iter()
            .map(|(k, v)| format!("{k}={}", show(v)))
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// Pairs of (perl call, text after it) taken from the function sections.
fn example_pairs(doc: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut rest = doc;
    while let Some((_, tail)) = rest.split_once("\n```perl\n") {
        let (code, after) = tail.split_once("```\n").expect("unclosed perl block");
        rest = after;
        let first = code.trim();
        let is_call = !first.contains('\n')
            && first.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && !first.starts_with("use ")
            && !first.starts_with("my ")
            && first.ends_with(')');
        if !is_call {
            continue;
        }
        let after = after.trim_start_matches('\n');
        let body = after
            .strip_prefix("```text\n")
            .expect("a text block follows a call block");
        let (shown, _) = body.split_once("```").expect("unclosed text block");
        pairs.push((first.to_string(), shown.trim_end().to_string()));
    }
    pairs
}

#[test]
fn format_g_matches_c_printf() {
    assert_eq!(fmt_g(1.0, 15), "1");
    assert_eq!(fmt_g(0.5, 15), "0.5");
    assert_eq!(fmt_g(1.593_766_133_109_6, 15), "1.5937661331096");
    assert_eq!(fmt_g(1.0e-5, 15), "1e-05");
    assert_eq!(fmt_g(123_456.0, 3), "1.23e+05");
}

#[test]
fn every_perl_function_has_an_example_that_matches_the_page() {
    let doc = std::fs::read_to_string("docs/perl.md").expect("docs/perl.md");
    let pairs = example_pairs(&doc);
    let mut names: Vec<String> = Vec::new();
    let mut actuals = String::new();
    let mut outputs = Vec::new();
    for (code, _) in &pairs {
        let (name, args) = parse_call(code);
        let actual = show(&call(&name, &args));
        writeln!(actuals, "{code}\n{actual}").unwrap();
        outputs.push(actual);
        names.push(name);
    }
    if std::path::Path::new("target").is_dir() {
        let path = "target/perl-page-actual.txt";
        std::fs::write(path, &actuals).unwrap();
    }
    for ((code, shown), actual) in pairs.iter().zip(&outputs) {
        assert_eq!(actual, shown, "example output differs for {code}");
    }
    // Each public function of the page index has one example.
    let index = std::fs::read_to_string("docs/perl.md").unwrap();
    for line in index.lines().filter(|l| l.starts_with("| [`")) {
        let name = line
            .split("](#")
            .nth(1)
            .and_then(|s| s.split(')').next())
            .unwrap();
        assert!(names.iter().any(|n| n == name), "no example for {name}");
    }
}
