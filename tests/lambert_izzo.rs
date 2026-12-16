//! Izzo Lambert: replay of the mpmath table in `tests/data/lambert_izzo.tsv`
//! (`tools/oracle/gen_lambert_izzo.py`, rows of `gen_lambert_multi.py`: route O at 60 digits,
//! route X the scipy brentq column) and properties against the universal-variable solver.

use ricemath_orbit::lambert::{lambert, lambert_multi};
use ricemath_orbit::lambert_izzo::{lambert_izzo, lambert_izzo_multi};
use ricemath_orbit::propagate::propagate;
use ricemath_orbit::vector::{dot, norm, sub};
use ricemath_orbit::{Direction, Error, State};

const GEOMETRIES: [([f64; 3], [f64; 3]); 4] = [
    ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ([1.0, 0.0, 0.0], [-0.4, 0.8, 0.2]),
    ([1.0, 0.2, 0.0], [-1.5, -0.3, 0.4]),
    ([1.0, 0.0, 0.1], [1.2, 0.6, -0.1]),
];

fn close(a: [f64; 3], b: [f64; 3], tol: f64) -> bool {
    norm(sub(a, b)) <= tol * (1.0 + norm(b))
}

#[test]
fn zero_revolutions_match_universal_variables() {
    for (r1, r2) in GEOMETRIES {
        for dir in [Direction::Prograde, Direction::Retrograde] {
            for tof in [0.05, 0.5, 2.0, 6.0, 40.0] {
                let a = lambert_izzo(r1, r2, tof, 1.0, dir).unwrap();
                let b = lambert(r1, r2, tof, 1.0, dir).unwrap();
                assert!(close(a.v1, b.v1, 1e-8), "{r1:?} {r2:?} {tof} {a:?} {b:?}");
                assert!(close(a.v2, b.v2, 1e-8), "{r1:?} {r2:?} {tof} {a:?} {b:?}");
            }
        }
    }
}

#[test]
fn propagation_reaches_second_position() {
    for (r1, r2) in GEOMETRIES {
        for dir in [Direction::Prograde, Direction::Retrograde] {
            for tof in [0.5, 2.0, 6.0] {
                let a = lambert_izzo(r1, r2, tof, 1.0, dir).unwrap();
                let s = propagate(State { r: r1, v: a.v1 }, tof, 1.0).unwrap();
                assert!(norm(sub(s.r, r2)) < 1e-8, "{r1:?} {r2:?} {tof}");
                assert!(close(s.v, a.v2, 1e-8));
            }
        }
    }
}

#[test]
fn multi_revolution_roots_propagate_and_match() {
    let (r1, r2) = ([1.0, 0.0, 0.0], [-0.4, 0.8, 0.2]);
    for revs in 1..=3_u32 {
        for dir in [Direction::Prograde, Direction::Retrograde] {
            let tof = 8.0 * f64::from(revs) + 12.0;
            let mut found = Vec::new();
            for right in [false, true] {
                let a = lambert_izzo_multi(r1, r2, tof, 1.0, dir, revs, right).unwrap();
                let s = propagate(State { r: r1, v: a.v1 }, tof, 1.0).unwrap();
                assert!(norm(sub(s.r, r2)) < 1e-7, "N={revs} right={right}");
                found.push(a);
            }
            assert!(!close(found[0].v1, found[1].v1, 1e-6), "two distinct roots");
            for right in [false, true] {
                let b = lambert_multi(r1, r2, tof, 1.0, dir, revs, right).unwrap();
                assert!(found.iter().any(|a| close(a.v1, b.v1, 1e-7)), "N={revs}");
            }
        }
    }
}

#[test]
fn zero_revolutions_delegate() {
    let (r1, r2) = GEOMETRIES[1];
    let a = lambert_izzo(r1, r2, 2.0, 1.0, Direction::Prograde).unwrap();
    let b = lambert_izzo_multi(r1, r2, 2.0, 1.0, Direction::Prograde, 0, true).unwrap();
    assert_eq!(a, b);
}

#[test]
fn errors() {
    let (r1, r2) = GEOMETRIES[0];
    let d = Direction::Prograde;
    assert!(matches!(
        lambert_izzo([0.0; 3], r2, 1.0, 1.0, d),
        Err(Error::InvalidInput { name: "r1", .. })
    ));
    assert!(matches!(
        lambert_izzo(r1, r2, -1.0, 1.0, d),
        Err(Error::InvalidInput { name: "tof", .. })
    ));
    assert!(matches!(
        lambert_izzo(r1, r2, 1.0, 0.0, d),
        Err(Error::InvalidInput { name: "mu", .. })
    ));
    assert!(matches!(
        lambert_izzo(r1, [-2.0, 0.0, 0.0], 1.0, 1.0, d),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        lambert_izzo_multi(r1, r2, 0.5, 1.0, d, 2, false),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        lambert_izzo_multi(r1, r2, 5.0, 1.0, d, 70_000, false),
        Err(Error::InvalidInput { name: "revs", .. })
    ));
}

struct Row<'a, T> {
    function: &'a str,
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
    revs: u32,
    right: bool,
    field: usize,
    error: bool,
    oracle: f64,
    scale: f64,
    k: f64,
    cross: f64,
}

fn number<T: core::str::FromStr>(s: &str) -> T {
    s.parse().ok().unwrap()
}

fn vector<T: core::str::FromStr>(s: &str) -> [T; 3] {
    s.split(',')
        .map(number)
        .collect::<Vec<_>>()
        .try_into()
        .ok()
        .unwrap()
}

fn row<'a, T: core::str::FromStr>(line: &'a str) -> Row<'a, T> {
    let columns: [&str; 14] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
    let [
        function,
        variant,
        r1,
        r2,
        tof,
        mu,
        direction,
        revs,
        branch,
        error,
        o,
        scale,
        k,
        x,
    ] = columns;
    assert!(matches!(function, "lambert_izzo" | "lambert_izzo_multi"));
    let (prefix, field) = variant.split_once('/').unwrap();
    assert_eq!(prefix, direction);
    let field = ["v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"]
        .iter()
        .position(|&name| name == field)
        .unwrap();
    assert!(matches!(branch, "0" | "1"));
    assert!(matches!(error, "-" | "NoValue"));
    Row {
        function,
        r1: vector(r1),
        r2: vector(r2),
        tof: number(tof),
        mu: number(mu),
        direction: match direction {
            "prograde" => Direction::Prograde,
            "retrograde" => Direction::Retrograde,
            _ => panic!("invalid direction"),
        },
        revs: number(revs),
        // Branch 0 is the low universal-variable side. That side is the larger Izzo `x`.
        right: branch == "0",
        field,
        error: error == "NoValue",
        oracle: if error == "-" { number(o) } else { 0.0 },
        scale: if error == "-" { number(scale) } else { 0.0 },
        k: number(k),
        cross: if error == "-" { number(x) } else { 0.0 },
    }
}

fn replay(data: &str) {
    let mut counts = (0, 0);
    for (line_number, line) in data.lines().enumerate() {
        if line.starts_with('#') || line.starts_with("function") {
            continue;
        }
        let r = row::<f64>(line);
        let got = if r.function == "lambert_izzo" {
            assert_eq!(r.revs, 0);
            lambert_izzo(r.r1, r.r2, r.tof, r.mu, r.direction)
        } else {
            lambert_izzo_multi(r.r1, r.r2, r.tof, r.mu, r.direction, r.revs, r.right)
        };
        counts.0 += 1;
        if r.error {
            counts.1 += 1;
            assert!(
                matches!(got, Err(Error::NoValue { .. })),
                "line {}: {got:?}",
                line_number + 1
            );
            continue;
        }
        let got = got.unwrap();
        let values = [
            got.v1[0], got.v1[1], got.v1[2], got.v2[0], got.v2[1], got.v2[2],
        ];
        let error = (values[r.field] - r.oracle).abs();
        let bound = r.k * f64::EPSILON * r.scale;
        assert!(
            error <= bound,
            "line {}: error {error:e}, bound {bound:e}",
            line_number + 1
        );
        assert!((r.cross - r.oracle).abs() <= 1e-6 * r.scale);
        if r.field == 0 {
            let state = propagate(State { r: r.r1, v: got.v1 }, r.tof, r.mu).unwrap();
            let reach = norm(r.r2) + r.tof * (norm(got.v1) + r.scale);
            let reach_bound = r.k * f64::EPSILON * reach;
            assert!(
                norm(sub(state.r, r.r2)) <= reach_bound,
                "propagation line {}",
                line_number + 1
            );
            if r.revs > 0 {
                let alpha = 2.0 / norm(r.r1) - dot(got.v1, got.v1) / r.mu;
                let period = core::f64::consts::TAU / (r.mu * alpha * alpha * alpha).sqrt();
                assert_eq!(
                    (r.tof / period).floor().to_bits(),
                    f64::from(r.revs).to_bits()
                );
            }
        }
    }
    assert_eq!(counts, (1080, 72));
}

#[test]
fn fixture_replay_matches_mpmath() {
    replay(include_str!("data/lambert_izzo.tsv"));
}
