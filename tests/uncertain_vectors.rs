//! The hand-written `_u` forms for 3-vectors: value bit for bit, and the standard deviation against an
//! independent forward difference of the plain function.
use ricemath_orbit::uncertain::Measured;
use ricemath_orbit::uncertain_vectors::{
    cr3bp_acceleration_u, cw_propagate_u, cw_two_impulse_u, jacobi_constant_u, scale_u,
};
use ricemath_orbit::{relative, three_body, vector};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

/// Standard deviation of output `j` by a forward difference of `f` for each input.
fn forward<const N: usize>(
    f: impl Fn(&[f64; N]) -> Vec<f64>,
    x: [f64; N],
    u: [f64; N],
    j: usize,
) -> f64 {
    let f0 = f(&x)[j];
    let mut sum = 0.0;
    for i in 0..N {
        let h = 1e-6 * x[i].abs().max(u[i]);
        let mut y = x;
        y[i] += h;
        let d = (f(&y)[j] - f0) / h * u[i];
        sum += d * d;
    }
    sum.sqrt()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-4 * b.abs() + 1e-12, "{a} {b}");
}

#[test]
fn scale_u_has_the_analytic_deviation() {
    let a = [m(0.0, 0.0), m(7.5, 0.01), m(-0.5, 0.02)];
    let r = scale_u(m(10.0, 0.1), a).unwrap();
    let plain = vector::scale(10.0_f64, [0.0, 7.5, -0.5]);
    for (i, o) in r.iter().enumerate() {
        assert_eq!(o.value.to_bits(), plain[i].to_bits());
    }
    let want = ((7.5_f64 * 0.1).powi(2) + (10.0_f64 * 0.01).powi(2)).sqrt();
    assert!((r[1].std_dev - want).abs() <= 1e-12);
}

#[test]
fn jacobi_and_acceleration_agree_with_differences() {
    let (r, v, mu) = ([0.5, 0.1, 0.05], [0.0, 0.5, 0.01], 0.01215);
    let (ur, uv, um) = ([1e-3; 3], [1e-3; 3], 1e-5);
    let c = jacobi_constant_u(r.map(|p| m(p, 1e-3)), v.map(|p| m(p, 1e-3)), m(mu, um)).unwrap();
    assert_eq!(
        c.value.to_bits(),
        three_body::jacobi_constant(r, v, mu).unwrap().to_bits()
    );
    let x = [r[0], r[1], r[2], v[0], v[1], v[2], mu];
    let u = [ur[0], ur[1], ur[2], uv[0], uv[1], uv[2], um];
    let fj = |y: &[f64; 7]| {
        vec![three_body::jacobi_constant([y[0], y[1], y[2]], [y[3], y[4], y[5]], y[6]).unwrap()]
    };
    close(c.std_dev, forward(fj, x, u, 0));
    let a = cr3bp_acceleration_u(r.map(|p| m(p, 1e-3)), v.map(|p| m(p, 1e-3)), m(mu, um)).unwrap();
    let plain = three_body::cr3bp_acceleration(r, v, mu).unwrap();
    let fa = |y: &[f64; 7]| {
        three_body::cr3bp_acceleration([y[0], y[1], y[2]], [y[3], y[4], y[5]], y[6])
            .unwrap()
            .to_vec()
    };
    for j in 0..3 {
        assert_eq!(a[j].value.to_bits(), plain[j].to_bits());
        close(a[j].std_dev, forward(fa, x, u, j));
    }
}

#[test]
fn cw_forms_agree_with_differences() {
    let (r0, v0, n, t) = ([100.0, -250.0, 40.0], [0.2, -0.1, 0.05], 0.00113, 1700.0);
    let x = [r0[0], r0[1], r0[2], v0[0], v0[1], v0[2], n, t];
    let u = [0.1, 0.1, 0.1, 1e-3, 1e-3, 1e-3, 1e-6, 1.0];
    let ms = |i: usize| m(x[i], u[i]);
    let rr = [ms(0), ms(1), ms(2)];
    let vv = [ms(3), ms(4), ms(5)];
    let p = cw_propagate_u(rr, vv, ms(6), ms(7)).unwrap();
    let (pr, pv) = relative::cw_propagate(r0, v0, n, t).unwrap();
    let fp = |y: &[f64; 8]| {
        let (a, b) =
            relative::cw_propagate([y[0], y[1], y[2]], [y[3], y[4], y[5]], y[6], y[7]).unwrap();
        [a, b].concat()
    };
    for j in 0..6 {
        let want = if j < 3 { pr[j] } else { pv[j - 3] };
        assert_eq!(p[j].value.to_bits(), want.to_bits());
        close(p[j].std_dev, forward(fp, x, u, j));
    }
    let x2 = [100.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0011, 2000.0];
    let u2 = [0.1, 0.1, 0.1, 1e-3, 1e-3, 1e-3, 1e-6, 1.0];
    let ms2 = |i: usize| m(x2[i], u2[i]);
    let s = cw_two_impulse_u(
        [ms2(0), ms2(1), ms2(2)],
        [ms2(3), ms2(4), ms2(5)],
        ms2(6),
        ms2(7),
    )
    .unwrap();
    let f2 = |y: &[f64; 8]| {
        let (a, b) =
            relative::cw_two_impulse([y[0], y[1], y[2]], [y[3], y[4], y[5]], y[6], y[7]).unwrap();
        [a, b].concat()
    };
    let (d1, d2) =
        relative::cw_two_impulse::<f64>([100.0, 0.0, 0.0], [0.0; 3], 0.0011, 2000.0).unwrap();
    for j in 0..6 {
        let want: f64 = if j < 3 { d1[j] } else { d2[j - 3] };
        assert_eq!(s[j].value.to_bits(), want.to_bits());
        close(s[j].std_dev, forward(f2, x2, u2, j));
    }
}

#[test]
fn parabolic_time_u_agrees_with_analytic_mass_derivative() {
    use ricemath_orbit::uncertain_vectors::lambert_parabolic_time_u;
    use ricemath_orbit::{Direction, lambert::lambert_parabolic_time};
    let r1 = [7000.0, 0.0, 0.0];
    let r2 = [0.0, 7000.0, 0.0];
    let mu = 398_600.441_8;
    for direction in [Direction::Prograde, Direction::Retrograde] {
        let exact = |v| m(v, 0.0);
        let plain = lambert_parabolic_time(r1, r2, mu, direction).unwrap();
        let result =
            lambert_parabolic_time_u(r1.map(exact), r2.map(exact), m(mu, 400.0), direction)
                .unwrap();
        assert_eq!(result.value.to_bits(), plain.to_bits());
        let want = 0.5 * plain / mu * 400.0;
        assert!((result.std_dev - want).abs() <= 1e-6 * want);
    }
}
