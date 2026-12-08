//! temporary probe
#![allow(trivial_numeric_casts)]
use ricemath_orbit::lambert::{lambert, lambert_min_energy, lambert_multi, lambert_parabolic_time};
use ricemath_orbit::{Direction, eccentric_from_mean, hyperbolic_from_mean};
use ricemath_orbit::kepler::time_of_flight;

macro_rules! probe {
    ($name:ident, $t:ty, $exp:expr, $eps:expr) => {
        #[test]
        fn $name() {
            let show = |r: Result<$t, ricemath_orbit::Error>| match r {
                Ok(v) => format!("{:x}", v.to_bits()),
                Err(e) => format!("E{}", format!("{e:?}").replace(' ', "_")),
            };
            let pi = std::f64::consts::PI as $t;
            let mut mags: Vec<$t> = Vec::new();
            for k in -$exp..$exp {
                for f in [1.0, 1.7, 3.1, 6.0] {
                    mags.push((f as $t) * (10.0 as $t).powi(k));
                }
            }
            for k in 1..64 {
                mags.push(k as $t * pi / 64.0);
            }
            let es: [$t; 12] = [$eps, 1e-6, 0.01, 0.2, 0.5, 0.8, 0.9, 0.97, 0.999, 1.0 - 1e-5, 1.0 - 4.0 * $eps, 1.0 - $eps];
            for &e in &es {
                for &m in &mags {
                    println!("P ke e{e:e}_m{m:e} {}", show(eccentric_from_mean(m, e)));
                }
            }
            let hs: [$t; 11] = [1.0 + $eps, 1.0 + 4.0 * $eps, 1.0001, 1.01, 1.5, 2.0, 3.0, 10.0, 1e3, 1e8, 1e30];
            for &e in &hs {
                for &m in &mags {
                    println!("P kh e{e:e}_m{m:e} {}", show(hyperbolic_from_mean(m, e)));
                }
            }
            for d in [1.0 / 64.0, -1.0 / 64.0, 1.0 / 128.0] {
                for k in -60..60 {
                    let nu = k as $t * 0.05;
                    println!("P np d{d}_nu{k} {}", show(time_of_flight(1.0, 1.0 - d as $t, 0.0, nu, 1.0)));
                }
            }
            let angles: [$t; 14] = [1e-4, 0.01, 0.3, 1.0, 1.5, pi / 2.0, 2.0, 2.5, 3.0, pi - 1e-3, 3.5, 4.5, 3.0 * pi / 2.0, 6.0];
            let radii: [$t; 5] = [1.0, 0.5, 2.0, 100.0, 1e-3];
            let tofs: [$t; 22] = [1e-30, 1e-12, 1e-6, 1e-3, 0.03, 0.1, 0.3, 0.7, 1.0, 1.5, 2.0, 3.0, 5.0, 8.0, 13.0, 20.0, 50.0, 100.0, 1e3, 1e6, 1e12, 1e30];
            let mut geo: Vec<([$t; 3], [$t; 3])> = Vec::new();
            for &a in &angles {
                for &r in &radii {
                    geo.push(([1.0, 0.0, 0.0], [r * a.cos(), r * a.sin(), 0.0]));
                }
            }
            for r in radii {
                geo.push(([1.0, 0.0, 0.0], [0.0, r, 0.0]));
                geo.push(([0.0, 1.0, 0.0], [-r, 0.0, 0.0]));
                geo.push(([1.0, 0.0, 0.0], [0.0, 0.0, r]));
            }
            for (i, &(r1, r2)) in geo.iter().enumerate() {
                for dir in [Direction::Prograde, Direction::Retrograde] {
                    let pt = lambert_parabolic_time(r1, r2, 1.0, dir);
                    println!("P lp g{i}{dir:?} {}", show(pt));
                    println!("P le g{i}{dir:?} {:?}", lambert_min_energy(r1, r2, 1.0, dir).map(|x| format!("{x:?}").replace(' ', "")));
                    let mut ts = tofs.to_vec();
                    if let Ok(p) = pt {
                        ts.extend([p, p * (1.0 + $eps), p * (1.0 - $eps), p * 1.001, p * 0.999]);
                    }
                    for (j, &t) in ts.iter().enumerate() {
                        for (n, right) in [(0, false), (1, false), (1, true), (3, true)] {
                            let r = lambert_multi(r1, r2, t, 1.0, dir, n, right);
                            let s = match r {
                                Ok(l) => l.v1.iter().chain(l.v2.iter()).map(|v| format!("{:x},", v.to_bits())).collect::<String>(),
                                Err(e) => format!("E{}", format!("{e:?}").replace(' ', "_")),
                            };
                            println!("P ll g{i}{dir:?}_t{j}_n{n}{right} {s}");
                        }
                    }
                    let _ = lambert(r1, r2, 1.0, 1.0, dir);
                }
            }
        }
    };
}
probe!(probe64, f64, 300, f64::EPSILON);
probe!(probe32, f32, 38, f32::EPSILON);
