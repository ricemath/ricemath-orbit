//! Delaunay oracle replay and action invariants for both floating-point types.

use ricemath_orbit::classical::{Delaunay, classical_to_delaunay, delaunay_to_classical};
use ricemath_orbit::{Classical, Error};

#[test]
fn circular_actions() -> Result<(), Error> {
    let elements = Classical {
        p: 1.0_f64,
        e: 0.0,
        i: 0.0,
        raan: 0.0,
        argp: 0.0,
        nu: 0.0,
    };
    let d = classical_to_delaunay(elements, 1.0)?;
    assert_eq!(d.big_l.to_bits(), 1.0_f64.to_bits());
    let back = delaunay_to_classical(Delaunay { ..d }, 1.0)?;
    assert_eq!(back.e.to_bits(), 0.0_f64.to_bits());
    Ok(())
}

fn evaluate<T: ricemath_orbit::Float>(function: &str, field: &str, a: [T; 7]) -> Result<T, Error> {
    let [a1, a2, a3, a4, a5, a6, mu] = a;
    if function == "classical_to_delaunay" {
        let d = classical_to_delaunay(
            Classical {
                p: a1,
                e: a2,
                i: a3,
                raan: a4,
                argp: a5,
                nu: a6,
            },
            mu,
        )?;
        Ok(match field {
            "big_l" => d.big_l,
            "big_g" => d.big_g,
            "big_h" => d.big_h,
            "l" => d.l,
            "g" => d.g,
            _ => d.h,
        })
    } else {
        let c = delaunay_to_classical(
            Delaunay {
                big_l: a1,
                big_g: a2,
                big_h: a3,
                l: a4,
                g: a5,
                h: a6,
            },
            mu,
        )?;
        Ok(match field {
            "p" => c.p,
            "e" => c.e,
            "i" => c.i,
            "raan" => c.raan,
            "argp" => c.argp,
            _ => c.nu,
        })
    }
}

fn replay<T>(data: &str) -> Result<(), String>
where
    T: ricemath_orbit::Float + core::str::FromStr,
    T::Err: core::fmt::Debug,
{
    let mut counts = [0_u16; 4];
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cells: [&str; 15] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| format!("bad row: {line}"))?;
        let [
            function,
            field,
            a1,
            a2,
            a3,
            a4,
            a5,
            a6,
            mu,
            error,
            o,
            scale,
            k,
            x,
        ] = cells;
        assert!(matches!(
            function,
            "classical_to_delaunay" | "delaunay_to_classical"
        ));
        let parse = |s: &str| s.parse::<T>().map_err(|e| format!("{s}: {e:?}"));
        let a = [
            parse(a1)?,
            parse(a2)?,
            parse(a3)?,
            parse(a4)?,
            parse(a5)?,
            parse(a6)?,
            parse(mu)?,
        ];
        let result = evaluate(function, field, a);
        if error != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput {name, ..}) if name == error),
                "{line}: {result:?}"
            );
            counts[2] += 1;
            continue;
        }
        let value = result.map_err(|e| format!("{line}: {e}"))?.to_f64();
        let number = |s: &str| s.parse::<f64>().map_err(|e| e.to_string());
        let oracle = number(o)?;
        let scale = number(scale)?;
        let bound = number(k)? * T::EPSILON.to_f64() * scale;
        assert!(
            (value - oracle).abs() <= bound,
            "{line}: got {value}, bound {bound}"
        );
        if x != "-" {
            assert!(
                (number(x)? - oracle).abs() <= 1e-6 * scale,
                "route X: {line}"
            );
            counts[3] += 1;
        }
        if function == "classical_to_delaunay" {
            assert!(matches!(
                field,
                "big_l" | "big_g" | "big_h" | "l" | "g" | "h"
            ));
            counts[0] += 1;
            if field == "big_l" {
                properties(a).map_err(|e| e.to_string())?;
            }
        } else {
            assert!(matches!(field, "p" | "e" | "i" | "raan" | "argp" | "nu"));
            counts[1] += 1;
        }
    }
    let [forward, inverse, errors, crosschecks] = counts;
    assert_eq!((forward, inverse, errors), (240, 240, 5));
    assert!(crosschecks >= 450);
    Ok(())
}

fn properties<T: ricemath_orbit::Float>(a: [T; 7]) -> Result<(), Error> {
    let [p, e, i, raan, argp, nu, mu] = a;
    let c = Classical {
        p,
        e,
        i,
        raan,
        argp,
        nu,
    };
    let d = classical_to_delaunay(c, mu)?;
    let back = delaunay_to_classical(d, mu)?;
    let tolerance = 64.0 * T::EPSILON.to_f64();
    let close = |x: T, y: T, scale: f64| {
        assert!(
            (x.to_f64() - y.to_f64()).abs() <= tolerance * scale,
            "{c:?}: {x} versus {y}, scale {scale}"
        );
    };
    close(d.big_h / d.big_g, i.cos(), 1.0);
    close(
        d.big_l * d.big_l / mu,
        p / ((T::ONE - e) * (T::ONE + e)),
        (p / ((T::ONE - e) * (T::ONE + e))).to_f64().abs(),
    );
    close(back.p, p, p.to_f64());
    close(back.e, e, 1.0 / e.to_f64().max(T::EPSILON.to_f64().sqrt()));
    close(
        back.i,
        i,
        1.0 / i.sin().to_f64().abs().max(T::EPSILON.to_f64().sqrt()),
    );
    close(back.raan, raan, 1.0);
    close(back.argp, argp, 2.0);
    close(back.nu, nu, (1.0 + nu.to_f64().abs()) / (1.0 - e.to_f64()));
    Ok(())
}

#[test]
fn replay_f64() -> Result<(), String> {
    replay::<f64>(include_str!("data/delaunay.tsv"))
}

#[test]
fn replay_f32() -> Result<(), String> {
    replay::<f32>(include_str!("data/delaunay_f32.tsv"))
}

fn invalid_domains<T: ricemath_orbit::Float>() -> Result<(), Error> {
    let unit = [T::ONE, T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ONE];
    for (index, name) in ["p", "e", "i", "raan", "argp", "nu", "mu"]
        .into_iter()
        .enumerate()
    {
        for bad in [T::NAN, T::ONE / T::ZERO, -T::ONE / T::ZERO] {
            let mut a = unit;
            a[index] = bad;
            assert!(matches!(evaluate("classical_to_delaunay", "big_l", a),
                            Err(Error::InvalidInput {name: actual, ..}) if actual == name));
        }
    }
    let actions = [T::ONE, T::ONE, T::ONE, T::ZERO, T::ZERO, T::ZERO, T::ONE];
    for (index, name) in ["big_l", "big_g", "big_h", "l", "g", "h", "mu"]
        .into_iter()
        .enumerate()
    {
        for bad in [T::NAN, T::ONE / T::ZERO, -T::ONE / T::ZERO] {
            let mut a = actions;
            a[index] = bad;
            assert!(matches!(evaluate("delaunay_to_classical", "p", a),
                            Err(Error::InvalidInput {name: actual, ..}) if actual == name));
        }
    }
    for (index, bad) in [
        (0, T::ZERO),
        (0, -T::ONE),
        (1, -T::ONE),
        (1, T::ONE),
        (2, -T::ONE),
        (2, T::from(4)),
        (6, T::ZERO),
    ] {
        let mut a = unit;
        a[index] = bad;
        assert!(matches!(
            evaluate("classical_to_delaunay", "big_l", a),
            Err(Error::InvalidInput { .. })
        ));
    }
    for (index, bad) in [(0, T::ZERO), (1, T::ZERO), (1, -T::ONE), (6, T::ZERO)] {
        let mut a = actions;
        a[index] = bad;
        assert!(matches!(
            evaluate("delaunay_to_classical", "p", a),
            Err(Error::InvalidInput { .. })
        ));
    }
    let d = Delaunay {
        big_l: T::ONE,
        big_g: T::ONE,
        big_h: -T::ONE,
        l: T::ZERO,
        g: T::ZERO,
        h: T::ZERO,
    };
    let retrograde = delaunay_to_classical(d, T::ONE)?;
    assert!((retrograde.i - T::PI).abs() <= T::EPSILON);
    Ok(())
}

#[test]
fn domain_checks_f64() -> Result<(), Error> {
    invalid_domains::<f64>()
}

#[test]
fn domain_checks_f32() -> Result<(), Error> {
    invalid_domains::<f32>()
}
