//! temporary probe
#![allow(trivial_numeric_casts, clippy::all)]
use ricemath_orbit::kepler::time_of_flight;
use ricemath_orbit::lambert::{lambert, lambert_parabolic_time};
use ricemath_orbit::{Direction, hyperbolic_from_mean};

fn ulp(a: f32, b: f64) -> u32 {
    (a.to_bits() as i64 - (b as f32).to_bits() as i64).unsigned_abs().min(999) as u32
}
fn w(v: [f32; 3]) -> [f64; 3] {
    v.map(f64::from)
}
fn both(r1: [f32; 3], r2: [f32; 3], t: f32, d: Direction) -> Option<u32> {
    let a = lambert(r1, r2, t, 1.0, d).ok()?;
    let b = lambert(w(r1), w(r2), f64::from(t), 1.0, d).ok()?;
    Some((0..3).map(|k| ulp(a.v1[k], b.v1[k]) + ulp(a.v2[k], b.v2[k])).sum())
}

#[test]
fn probe32() {
    let mut s = 12345_u64;
    let mut rnd = move |n: u64| {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((s >> 33) % n) as i64
    };
    for i in 0..40000 {
        let r2: [f32; 3] = [(rnd(33) - 16) as f32 / 8.0, (rnd(33) - 16) as f32 / 8.0, 0.0];
        let t = (1 + rnd(256)) as f32 / 32.0;
        for d in [Direction::Prograde, Direction::Retrograde] {
            if let Some(e) = both([1.0, 0.0, 0.0], r2, t, d) {
                println!("P ll {}_{}_{t}_{d:?} {e}", r2[0], r2[1]);
            }
            if i < 3000 {
                let r1: [f32; 3] = [(1 + rnd(32)) as f32 / 8.0, 0.0, 0.0];
                let r2: [f32; 3] = [0.0, (1 + rnd(64)) as f32 / 8.0, 0.0];
                if let (Ok(a), Ok(b)) = (lambert_parabolic_time(r1, r2, 1.0, d), lambert_parabolic_time(w(r1), w(r2), 1.0, d)) {
                    println!("P lp {}_{}_{d:?} {}", r1[0], r2[1], ulp(a, b));
                }
            }
        }
    }
    let y0 = (3.0_f32.sqrt() / 2.0).to_bits();
    for k in [1.0_f32, 0.5, 2.0, 4.0] {
        for dy in 0..40 {
            let r2 = [-0.5 * k, f32::from_bits(y0 + dy - 20) * k, 0.0];
            for j in 1..40 {
                let t = j as f32 / 4.0;
                if let Some(e) = both([1.0, 0.0, 0.0], r2, t, Direction::Prograde) {
                    println!("P lh {k}_{}_{t} {e}", r2[1].to_bits());
                }
            }
        }
    }
    for e in [1.0_f32 + f32::EPSILON, 1.0 + 1.0 / 1024.0, 1.0 + 1.0 / 64.0, 1.125] {
        for j in 1..400 {
            let m = j as f32 / 256.0;
            if let (Ok(a), Ok(b)) = (hyperbolic_from_mean(m, e), hyperbolic_from_mean(f64::from(m), f64::from(e))) {
                println!("P kh {e}_{m} {}", ulp(a, b));
            }
        }
    }
    for e in [63.0_f32 / 64.0, 65.0 / 64.0] {
        for j in 1..40 {
            let nu = j as f32 / 32.0;
            if let (Ok(a), Ok(b)) = (time_of_flight(1.0, e, 0.0, nu, 1.0), time_of_flight(1.0, f64::from(e), 0.0, f64::from(nu), 1.0)) {
                println!("P np {e}_{nu} {}", ulp(a, b));
            }
        }
    }
}
