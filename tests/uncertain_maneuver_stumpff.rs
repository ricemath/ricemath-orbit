//! Given the `_u` forms of the maneuver and stumpff functions, when they run, then the value has the
//! bits of the plain result, exact inputs give `std_dev` 0, limits give `near_limit`, a slope that
//! depends on the direction is unavailable, and the `std_dev` agrees with a fixed-seed Monte Carlo run.

use ricemath_orbit::maneuver::*;
use ricemath_orbit::stumpff::*;
use ricemath_orbit::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn x(v: f64) -> Measured<f64> {
    Measured::exact(v)
}

/// Fixed-seed generator of standard normal numbers (xorshift and Box-Muller).
struct Normal(u64);

impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }

    fn next(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

fn spread(values: &[f64]) -> f64 {
    let n = f64::from(u32::try_from(values.len()).unwrap_or(1));
    let mean = values.iter().sum::<f64>() / n;
    (values.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (n - 1.0)).sqrt()
}

#[test]
fn value_bits_equal_plain_and_exact_gives_zero() {
    let h = hohmann_u(x(1.0), x(2.0), x(1.0)).unwrap();
    let p = hohmann(1.0_f64, 2.0, 1.0).unwrap();
    assert_eq!(h.dv1.unwrap().value.to_bits(), p.dv1.to_bits());
    assert_eq!(h.dv2.unwrap().value.to_bits(), p.dv2.to_bits());
    assert_eq!(h.tof.unwrap().value.to_bits(), p.tof.to_bits());
    assert_eq!(h.dv1.unwrap().std_dev, 0.0);
    let h = hohmann_u(m(1.0, 0.01), x(2.0), x(1.0)).unwrap();
    assert_eq!(h.dv1.unwrap().value.to_bits(), p.dv1.to_bits());
    assert!(h.dv1.unwrap().std_dev > 0.0);
    let b = bielliptic_u(m(1.0, 0.01), x(5.0), x(3.0), x(1.0)).unwrap();
    let q = bielliptic(1.0_f64, 5.0, 3.0, 1.0).unwrap();
    assert_eq!(b.dv3.unwrap().value.to_bits(), q.dv3.to_bits());
    assert_eq!(b.tof.unwrap().value.to_bits(), q.tof.to_bits());
    let c = combined_plane_change_u(m(7.0, 0.01), x(5.0), x(0.5)).unwrap();
    assert_eq!(
        c.value.to_bits(),
        combined_plane_change(7.0_f64, 5.0, 0.5).unwrap().to_bits()
    );
    let d = departure_delta_v_u(m(1.0, 0.01), x(0.5), x(1.0)).unwrap();
    assert_eq!(
        d.value.to_bits(),
        departure_delta_v(1.0_f64, 0.5, 1.0).unwrap().to_bits()
    );
    let r = rendezvous_phase_angle_u(m(1.0, 0.01), x(2.0), x(1.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        rendezvous_phase_angle(1.0_f64, 2.0, 1.0).unwrap().to_bits()
    );
    let ph = phasing_u(m(1.0, 0.01), x(0.5), 2, x(1.0)).unwrap();
    assert_eq!(
        ph.tof.unwrap().value.to_bits(),
        phasing(1.0_f64, 0.5, 2, 1.0).unwrap().tof.to_bits()
    );
    for psi in [0.5_f64, -0.7, 2.5, -3.0, 30.0] {
        let c2 = stumpff_c2_u(m(psi, 0.01)).unwrap();
        let c3 = stumpff_c3_u(m(psi, 0.01)).unwrap();
        assert_eq!(c2.value.to_bits(), stumpff_c2(psi).unwrap().to_bits());
        assert_eq!(c3.value.to_bits(), stumpff_c3(psi).unwrap().to_bits());
        assert_eq!(stumpff_c2_u(x(psi)).unwrap().std_dev, 0.0);
    }
    assert_eq!(plane_change_u(x(7.0), x(0.5)).unwrap().std_dev, 0.0);
}

#[test]
fn std_dev_matches_monte_carlo_with_a_correlation() {
    let (sr1, sr2) = (0.01, 0.02);
    let rho = 0.6;
    let corr = [[1.0, rho, 0.0], [rho, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let p = hohmann_propagate([1.0_f64, 2.0, 1.0], [sr1, sr2, 0.0], Some(&corr)).unwrap();
    let got = p.dv1.unwrap().output.std_dev;
    let mut rng = Normal(0x9E37_79B9_7F4A_7C15);
    let mut samples = Vec::new();
    for _ in 0..20000 {
        let (a, b) = (rng.next(), rng.next());
        let r1 = 1.0 + sr1 * a;
        let r2 = 2.0 + sr2 * (rho * a + (1.0 - rho * rho).sqrt() * b);
        samples.push(hohmann(r1, r2, 1.0).unwrap().dv1);
    }
    let mc = spread(&samples);
    assert!((got - mc).abs() <= 0.03 * mc, "{got} vs {mc}");
    // Without the correlation the answer differs.
    let q = hohmann_propagate([1.0_f64, 2.0, 1.0], [sr1, sr2, 0.0], None).unwrap();
    assert!((q.dv1.unwrap().output.std_dev - got).abs() > 1e-6);
}

#[test]
fn std_dev_matches_monte_carlo_for_four_more_functions() {
    let mut rng = Normal(12345);
    let n = 20000;
    let mut s_plane = Vec::new();
    let mut s_dep = Vec::new();
    let mut s_rdv = Vec::new();
    let mut s_c3 = Vec::new();
    for _ in 0..n {
        let (a, b) = (rng.next(), rng.next());
        s_plane.push(plane_change(7.0 + 0.02 * a, 0.5 + 0.01 * b).unwrap());
        s_dep.push(departure_delta_v(1.0 + 0.01 * a, 0.5 + 0.01 * b, 1.0).unwrap());
        s_rdv.push(rendezvous_phase_angle(1.0 + 0.01 * a, 2.0 + 0.01 * b, 1.0).unwrap());
        s_c3.push(stumpff_c3(2.5 + 0.05 * a).unwrap());
    }
    let near = |a: f64, b: f64| assert!((a - b).abs() <= 0.03 * b, "{a} vs {b}");
    near(
        plane_change_u(m(7.0, 0.02), m(0.5, 0.01)).unwrap().std_dev,
        spread(&s_plane),
    );
    near(
        departure_delta_v_u(m(1.0, 0.01), m(0.5, 0.01), x(1.0))
            .unwrap()
            .std_dev,
        spread(&s_dep),
    );
    near(
        rendezvous_phase_angle_u(m(1.0, 0.01), m(2.0, 0.01), x(1.0))
            .unwrap()
            .std_dev,
        spread(&s_rdv),
    );
    near(stumpff_c3_u(m(2.5, 0.05)).unwrap().std_dev, spread(&s_c3));
}

#[test]
fn limits_give_near_limit_and_names_the_input() {
    let w = hohmann_u(m(0.015, 0.01), x(2.0), x(1.0))
        .unwrap()
        .dv1
        .unwrap()
        .warning
        .unwrap();
    assert_eq!(w.kind, WarningKind::NearLimit);
    assert_eq!(w.input, "r1");
    let w = plane_change_u(x(7.0), m(3.13, 0.01))
        .unwrap()
        .warning
        .unwrap();
    assert_eq!(w.input, "angle");
    let w = bielliptic_u(x(1.0), m(3.01, 0.01), x(3.0), x(1.0))
        .unwrap()
        .dv1
        .unwrap()
        .warning
        .unwrap();
    assert_eq!(w.input, "rb");
    // A phasing corner at phase = 0 warns and keeps the std_dev of the full gradient.
    let w = phasing_u(x(1.0), m(0.005, 0.01), 1, x(1.0))
        .unwrap()
        .dv1
        .unwrap();
    assert_eq!(w.warning.unwrap().input, "phase");
    assert!(w.std_dev > 0.0);
    // The seam of the stumpff series at psi = 1.
    assert_eq!(
        stumpff_c2_u(m(1.01, 0.01)).unwrap().warning.unwrap().input,
        "psi"
    );
    assert!(stumpff_c2_u(m(0.5, 0.01)).unwrap().warning.is_none());
    // Nominal value outside the range is an error as in the plain call.
    assert!(plane_change_u(x(7.0), m(4.0, 0.01)).is_err());
}

#[test]
fn no_slope_points_are_unavailable() {
    // v1 = v2 and angle = 0 is a corner: it has a value (see the seam rule tests below).
    assert!(combined_plane_change_u(m(5.0, 0.01), x(5.0), x(0.0)).is_ok());
    assert!(combined_plane_change_u(m(5.0, 0.01), x(5.0), m(0.001, 0.001)).is_ok());
    // All inputs exact: the plain value with std_dev 0.
    let c = combined_plane_change_u(x(5.0), x(5.0), x(0.0)).unwrap();
    assert_eq!((c.value, c.std_dev), (0.0, 0.0));
    // The reason names the input of a square root at 0 (v = 0 in sqrt(v1 v2)).
    let e = combined_plane_change_u(m(0.0, 0.01), x(5.0), x(0.5)).unwrap_err();
    assert!(e.to_string().contains("v1"), "{e}");
    // A multi-output function: the other outputs stay normal.
    let h = hohmann_u(m(1.0, 0.01), m(1.0, 0.01), x(1.0)).unwrap();
    assert!(h.dv1.is_ok() && h.dv2.is_ok() && h.tof.is_ok());
}

#[test]
fn bad_std_dev_and_correlation_are_refused() {
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    assert!(matches!(
        stumpff_c2_propagate([1.0_f64], [f64::NAN], None),
        Err(UncertainError::BadStdDev { .. })
    ));
    let bad = [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(hohmann_propagate([1.0_f64, 2.0, 1.0], [0.01; 3], Some(&bad)).is_err());
    let diag = [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(hohmann_propagate([1.0_f64, 2.0, 1.0], [0.01; 3], Some(&diag)).is_err());
}

#[test]
fn gradient_holds_the_derivative_of_an_exact_input() {
    let p = hohmann_propagate([1.0_f64, 2.0, 1.0], [0.0; 3], None).unwrap();
    let q = p.dv1.unwrap();
    assert_eq!(q.output.std_dev, 0.0);
    assert!(q.gradient.iter().all(|g| *g != 0.0));
}

// ---- seam rule (corner, jump, near seams, correlated inputs) ----

#[test]
fn combined_plane_change_corner_takes_larger_side() {
    // Given v1 = v2 and angle = 0, when v1 has a std_dev, then the corner gives that std_dev.
    let r = combined_plane_change_u(m(5.0, 0.01), x(5.0), x(0.0)).unwrap();
    assert_eq!(r.value.to_bits(), 0);
    assert!(
        r.std_dev >= 0.01 && r.std_dev <= 0.0100001 * 2.0,
        "{}",
        r.std_dev
    );
    // Given a small angle spread too, then both terms add and the larger side wins.
    let q = combined_plane_change_u(m(5.0, 0.01), x(5.0), m(0.001, 0.001)).unwrap();
    assert!(q.std_dev >= r.std_dev);
    // _propagate with exact inputs at the corner has no std_dev to add: the gradient is finite.
    let p = combined_plane_change_propagate([5.0_f64, 5.0, 0.0], [0.0; 3], None).unwrap();
    assert_eq!(p.output.std_dev.to_bits(), 0);
}

#[test]
fn combined_plane_change_far_from_seam_is_unchanged() {
    // Far from the seam the standard deviation is the plain gradient one: v1 sensitivity 1 at v2 << v1.
    let r = combined_plane_change_u(m(7.0, 0.01), x(5.0), x(0.5)).unwrap();
    let p = combined_plane_change_propagate([7.0_f64, 5.0, 0.5], [0.01, 0.0, 0.0], None).unwrap();
    assert_eq!(r.std_dev.to_bits(), p.output.std_dev.to_bits());
}

#[test]
fn phasing_corner_takes_larger_side_and_keeps_other_outputs() {
    // Given phase = 0, then the burns have std_dev of the larger side and tof is the plain one.
    let a = phasing_u(x(1.0), m(0.0, 0.01), 1, x(1.0)).unwrap();
    let dv = a.dv1.unwrap();
    assert!(dv.std_dev > 0.0);
    assert_eq!(dv.value.to_bits(), 0);
    assert!(a.tof.unwrap().std_dev > 0.0);
    // Correlated inputs: the same chosen side applies and the std_dev equals the gradient one.
    let corr = [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let p = phasing_propagate([1.0_f64, 0.0, 1.0], 1, [0.01, 0.01, 0.0], Some(&corr)).unwrap();
    let d = p.dv1.unwrap();
    let g = d.gradient;
    let var = (g[0] * 0.01).powi(2) + (g[1] * 0.01).powi(2) + 2.0 * 0.5 * g[0] * g[1] * 1e-4;
    assert!((d.output.std_dev - var.sqrt()).abs() <= 1e-12 * d.output.std_dev.max(1e-300));
}
