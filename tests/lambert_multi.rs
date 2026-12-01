//! Multi-revolution Lambert fixture replay and propagation properties.

use ricemath_orbit::lambert::{lambert, lambert_multi};
use ricemath_orbit::propagate::propagate;
use ricemath_orbit::vector::{norm, sub};
use ricemath_orbit::{Direction, Error, Float, State};

#[test]
fn zero_revolutions_preserve_bits() {
    for direction in [Direction::Prograde, Direction::Retrograde] {
        for right in [false, true] {
            for tof in [0.01, 2.0, 20.0] {
                let r1 = [1.0_f64, 0.0, 0.0];
                let r2 = [-0.4, 0.8, 0.2];
                let expected = lambert(r1, r2, tof, 1.0, direction).unwrap();
                let got = lambert_multi(r1, r2, tof, 1.0, direction, 0, right).unwrap();
                assert_eq!(got.v1.map(f64::to_bits), expected.v1.map(f64::to_bits));
                assert_eq!(got.v2.map(f64::to_bits), expected.v2.map(f64::to_bits));
            }
        }
    }
}

struct Row<T> {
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

fn row<T: core::str::FromStr>(line: &str) -> Row<T> {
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
    assert_eq!(function, "lambert_multi");
    let (prefix, field) = variant.split_once('/').unwrap();
    assert_eq!(prefix, direction);
    let field = ["v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"]
        .iter()
        .position(|&name| name == field)
        .unwrap();
    assert!(matches!(branch, "0" | "1"));
    assert!(matches!(error, "-" | "NoValue"));
    Row {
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
        right: branch == "1",
        field,
        error: error == "NoValue",
        oracle: if error == "-" { number(o) } else { 0.0 },
        scale: if error == "-" { number(scale) } else { 0.0 },
        k: number(k),
        cross: if error == "-" { number(x) } else { 0.0 },
    }
}

fn replay<T: Float + core::str::FromStr>(data: &str) {
    let mut counts = (0, 0);
    for (line_number, line) in data.lines().enumerate() {
        if line.starts_with('#') || line.starts_with("function") {
            continue;
        }
        let r = row::<T>(line);
        let got = lambert_multi(r.r1, r.r2, r.tof, r.mu, r.direction, r.revs, r.right);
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
        let error = (values[r.field].to_f64() - r.oracle).abs();
        let bound = r.k * T::EPSILON.to_f64() * r.scale;
        assert!(
            error <= bound,
            "line {}: error {error:e}, bound {bound:e}",
            line_number + 1
        );
        assert!((r.cross - r.oracle).abs() <= 1e-6 * r.scale);
        if r.field == 0 {
            let state = propagate(State { r: r.r1, v: got.v1 }, r.tof, r.mu).unwrap();
            let reach = norm(r.r2).to_f64() + r.tof.to_f64() * (norm(got.v1).to_f64() + r.scale);
            let bound = r.k * T::EPSILON.to_f64() * reach;
            assert!(
                norm(sub(state.r, r.r2)).to_f64() <= bound,
                "propagation line {}",
                line_number + 1
            );
            let alpha = T::TWO / norm(r.r1) - ricemath_orbit::vector::dot(got.v1, got.v1) / r.mu;
            if r.revs > 0 {
                let period = T::TAU / (r.mu * alpha * alpha * alpha).sqrt();
                assert_eq!(
                    (r.tof / period).to_f64().floor().to_bits(),
                    f64::from(r.revs).to_bits()
                );
            }
        }
    }
    assert_eq!(counts, (1224, 72));
}

#[test]
fn fixture_replay_f64() {
    replay::<f64>(include_str!("data/lambert_multi.tsv"));
}

#[test]
fn fixture_replay_f32() {
    replay::<f32>(include_str!("data/lambert_multi_f32.tsv"));
}

#[test]
fn invalid_inputs_and_unrepresentable_revolutions() {
    let r1 = [1.0_f64, 0.0, 0.0];
    let r2 = [0.0, 1.0, 0.0];
    for revs in [0, 1, 3] {
        for right in [false, true] {
            for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
                for (tof, mu, name) in [(bad, 1.0, "tof"), (1.0, bad, "mu")] {
                    assert!(
                        matches!(lambert_multi(r1, r2, tof, mu, Direction::Prograde, revs, right),
                        Err(Error::InvalidInput { name: got, .. }) if got == name)
                    );
                }
            }
            for bad in [[0.0; 3], [f64::NAN, 0.0, 0.0]] {
                assert!(matches!(
                    lambert_multi(bad, r2, 0.0, 0.0, Direction::Prograde, revs, right),
                    Err(Error::InvalidInput { name: "r1", .. })
                ));
                assert!(matches!(
                    lambert_multi(r1, bad, 0.0, 0.0, Direction::Prograde, revs, right),
                    Err(Error::InvalidInput { name: "r2", .. })
                ));
            }
            assert!(matches!(
                lambert_multi(r1, r1, 1.0, 1.0, Direction::Prograde, revs, right),
                Err(Error::NoValue { .. })
            ));
        }
    }
    assert!(matches!(
        lambert_multi(
            [1.0_f32, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            1.0,
            1.0,
            Direction::Prograde,
            u32::MAX,
            false
        ),
        Err(Error::NoValue { .. })
    ));
}
