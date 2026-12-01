//! Tests of Hohmann and bi-elliptic transfers and of plane changes: the replay of every fixture
//! row (routes O and X) and the properties of route P.

mod common;

use ricemath_orbit::maneuver::{bielliptic, combined_plane_change, hohmann, plane_change};
use ricemath_orbit::{BiElliptic, Error, Hohmann};

/// `(rows, error rows)` of `hohmann`, `bielliptic`, `plane_change`, `combined_plane_change`.
const COUNTS_F64: [(usize, usize); 4] = [(39, 12), (46, 18), (13, 6), (17, 9)];
const COUNTS_F32: [(usize, usize); 4] = [(39, 12), (46, 18), (13, 7), (17, 10)];

/// Maps a Hohmann field name to the value. An unknown name is `NoValue` `"field"`.
fn pick<T: Copy>(h: &Hohmann<T>, field: &str) -> Result<T, Error> {
    match field {
        "dv1" => Ok(h.dv1),
        "dv2" => Ok(h.dv2),
        "tof" => Ok(h.tof),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

/// Maps a bi-elliptic field name to the value. An unknown name is `NoValue` `"field"`.
fn pick_bi<T: Copy>(b: &BiElliptic<T>, field: &str) -> Result<T, Error> {
    match field {
        "dv1" => Ok(b.dv1),
        "dv2" => Ok(b.dv2),
        "dv3" => Ok(b.dv3),
        "tof" => Ok(b.tof),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

/// `|got - want| <= tol * max(|got|, |want|)` (both zero passes).
fn within(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * got.abs().max(want.abs())
}

fn is_zero(v: f64) -> bool {
    v.abs().to_bits() == 0.0_f64.to_bits()
}

#[test]
fn replay_f64() {
    let hohmann = common::replay::<f64, _>("hohmann", |_, f, a| {
        hohmann(a[0], a[1], a[2]).and_then(|h| pick(&h, f))
    })
    .unwrap();
    let bielliptic = common::replay::<f64, _>("bielliptic", |_, f, a| {
        bielliptic(a[0], a[1], a[2], a[3]).and_then(|b| pick_bi(&b, f))
    })
    .unwrap();
    let plane =
        common::replay::<f64, _>("plane_change", |_, _, a| plane_change(a[0], a[1])).unwrap();
    let combined = common::replay::<f64, _>("combined_plane_change", |_, _, a| {
        combined_plane_change(a[0], a[1], a[2])
    })
    .unwrap();
    assert_eq!(
        [
            (hohmann.rows, hohmann.error_rows),
            (bielliptic.rows, bielliptic.error_rows),
            (plane.rows, plane.error_rows),
            (combined.rows, combined.error_rows),
        ],
        COUNTS_F64
    );
}

#[test]
fn replay_f32() {
    let hohmann = common::replay::<f32, _>("hohmann", |_, f, a| {
        hohmann(a[0], a[1], a[2]).and_then(|h| pick(&h, f))
    })
    .unwrap();
    let bielliptic = common::replay::<f32, _>("bielliptic", |_, f, a| {
        bielliptic(a[0], a[1], a[2], a[3]).and_then(|b| pick_bi(&b, f))
    })
    .unwrap();
    let plane =
        common::replay::<f32, _>("plane_change", |_, _, a| plane_change(a[0], a[1])).unwrap();
    let combined = common::replay::<f32, _>("combined_plane_change", |_, _, a| {
        combined_plane_change(a[0], a[1], a[2])
    })
    .unwrap();
    assert_eq!(
        [
            (hohmann.rows, hohmann.error_rows),
            (bielliptic.rows, bielliptic.error_rows),
            (plane.rows, plane.error_rows),
            (combined.rows, combined.error_rows),
        ],
        COUNTS_F32
    );
}

#[test]
fn unknown_field_is_no_value() {
    let h = Hohmann {
        dv1: 1.0_f64,
        dv2: 2.0,
        tof: 3.0,
    };
    assert!(matches!(
        pick(&h, "x"),
        Err(Error::NoValue { reason: "field" })
    ));
    let b = BiElliptic {
        dv1: 1.0,
        dv2: 2.0,
        dv3: 3.0,
        tof: 4.0,
    };
    assert!(matches!(
        pick_bi(&b, "x"),
        Err(Error::NoValue { reason: "field" })
    ));
}

/// Route P: a transfer between one radius and itself has both burns zero.
#[test]
fn equal_orbit_burns_are_zero() {
    for (r, mu) in [
        (1.0, 1.0),
        (6.6, 1.0),
        (7_000.0, 398_600.441_8),
        (42_164.0, 1.0),
    ] {
        let h = hohmann(r, r, mu).unwrap();
        assert!(is_zero(h.dv1), "r={r} mu={mu} dv1={}", h.dv1);
        assert!(is_zero(h.dv2), "r={r} mu={mu} dv2={}", h.dv2);
    }
}

/// Route P: swapping the radii swaps the burns and changes their sign.
#[test]
fn reversed_transfer_negates_burns() {
    let tol = 4.0 * f64::EPSILON;
    for (r1, r2) in [(1.0, 6.6), (7_000.0, 42_164.0), (2.0, 1.5)] {
        for mu in [1.0, 398_600.441_8] {
            let up = hohmann(r1, r2, mu).unwrap();
            let down = hohmann(r2, r1, mu).unwrap();
            assert!(
                within(down.dv1, -up.dv2, tol),
                "r1={r1} r2={r2} mu={mu}: {} vs {}",
                down.dv1,
                -up.dv2
            );
            assert!(
                within(down.dv2, -up.dv1, tol),
                "r1={r1} r2={r2} mu={mu}: {} vs {}",
                down.dv2,
                -up.dv1
            );
        }
    }
}

/// Route P: a bi-elliptic transfer with `rb = r2` is the Hohmann transfer plus a coast on the
/// second circle (`dv3` is zero).
#[test]
fn bielliptic_with_rb_at_r2_is_hohmann() {
    let tol = 1e-14;
    for (r1, r2) in [(1.0, 1.0), (1.0, 6.6), (7_000.0, 42_164.0), (1.5, 2.0)] {
        for mu in [1.0, 398_600.441_8] {
            let h = hohmann(r1, r2, mu).unwrap();
            let b = bielliptic(r1, r2, r2, mu).unwrap();
            assert!(within(b.dv1, h.dv1, tol), "dv1 r1={r1} r2={r2}");
            assert!(within(b.dv2, h.dv2, tol), "dv2 r1={r1} r2={r2}");
            assert!(is_zero(b.dv3), "dv3 r1={r1} r2={r2}: {}", b.dv3);
            let coast = core::f64::consts::PI * (r2 * r2 * r2 / mu).sqrt();
            assert!(
                within(b.tof, h.tof + coast, tol),
                "tof r1={r1} r2={r2} mu={mu}: {} vs {}",
                b.tof,
                h.tof + coast
            );
        }
    }
}

/// Route P: equal speeds reduce to a pure plane change, and the combined change is at most the
/// speed change plus a plane change at the slower speed.
#[test]
fn combined_plane_change_bounds() {
    let speeds = [
        0.0,
        0.5,
        1.0,
        1.0 + 2.0_f64.powi(-30),
        2.0,
        7.5,
        100.0,
        30_000.0,
    ];
    let angles = [0.0, 1e-9, 0.1, 0.5, 1.0, 2.0, core::f64::consts::PI];
    let tol = 4.0 * f64::EPSILON;
    for &v in &speeds {
        for &angle in &angles {
            let combined = combined_plane_change(v, v, angle).unwrap();
            let pure = plane_change(v, angle).unwrap();
            assert!(
                within(combined, pure, tol),
                "v={v} angle={angle}: {combined} vs {pure}"
            );
        }
    }
    for &v1 in &speeds {
        for &v2 in &speeds {
            for &angle in &angles {
                let combined = combined_plane_change(v1, v2, angle).unwrap();
                let parts =
                    (v1 - v2).abs() + plane_change(v1.min(v2), angle).unwrap() * 1.000_000_1;
                assert!(
                    combined <= parts,
                    "v1={v1} v2={v2} angle={angle}: {combined} > {parts}"
                );
            }
        }
    }
}

/// Route P: an intermediate radius below either orbit, and an angle outside `[0, pi]`.
#[test]
fn bad_inputs() {
    assert!(matches!(
        bielliptic(1.0, 0.5, 2.0, 1.0),
        Err(Error::InvalidInput { name: "rb", .. })
    ));
    assert!(matches!(
        plane_change(1.0, 4.0),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    // `f32::PI` is above the f64 value of pi, so it is outside the domain. The previous f32 is inside.
    let pi = core::f32::consts::PI;
    assert!(matches!(
        plane_change(1.0_f32, pi),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    let below = f32::from_bits(pi.to_bits() - 1);
    assert!(plane_change(1.0_f32, below).is_ok());
}
