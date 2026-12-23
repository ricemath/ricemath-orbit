//! The uncertain forms of the `anomaly` functions: value bits, exact inputs, gradients against
//! central differences of the plain call, linked inputs and the near-limit warning.
//!
//! The mpmath reference of the row (`tools/oracle/uncertain_reference.py`) is not in this file.

use ricemath_orbit::anomaly::*;
use ricemath_orbit::uncertain::{Measured, UncertainError, WarningKind};

type Plain = fn(f64, f64) -> Result<f64, ricemath_orbit::Error>;
type Prop = fn(
    [f64; 2],
    [f64; 2],
    Option<&[[f64; 2]; 2]>,
) -> Result<ricemath_orbit::uncertain::Propagated<f64, 2>, UncertainError>;
type U = fn(
    Measured<f64>,
    Measured<f64>,
) -> Result<ricemath_orbit::uncertain::Uncertain<f64>, UncertainError>;

struct Case {
    name: &'static str,
    plain: Plain,
    prop: Prop,
    u: U,
    point: [f64; 2],
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            name: "true_from_eccentric",
            plain: true_from_eccentric,
            prop: true_from_eccentric_propagate,
            u: true_from_eccentric_u,
            point: [0.9, 0.35],
        },
        Case {
            name: "eccentric_from_true",
            plain: eccentric_from_true,
            prop: eccentric_from_true_propagate,
            u: eccentric_from_true_u,
            point: [1.3, 0.55],
        },
        Case {
            name: "mean_from_eccentric",
            plain: mean_from_eccentric,
            prop: mean_from_eccentric_propagate,
            u: mean_from_eccentric_u,
            point: [2.1, 0.2],
        },
        Case {
            name: "true_from_hyperbolic",
            plain: true_from_hyperbolic,
            prop: true_from_hyperbolic_propagate,
            u: true_from_hyperbolic_u,
            point: [0.8, 1.7],
        },
        Case {
            name: "hyperbolic_from_true",
            plain: hyperbolic_from_true,
            prop: hyperbolic_from_true_propagate,
            u: hyperbolic_from_true_u,
            point: [0.6, 1.9],
        },
        Case {
            name: "mean_from_hyperbolic",
            plain: mean_from_hyperbolic,
            prop: mean_from_hyperbolic_propagate,
            u: mean_from_hyperbolic_u,
            point: [1.4, 1.3],
        },
    ]
}

#[test]
fn value_has_the_bits_of_the_plain_result_and_exact_inputs_give_zero() {
    for c in cases() {
        let [a, b] = c.point;
        let plain = (c.plain)(a, b).unwrap();
        let r = (c.u)(Measured::exact(a), Measured::exact(b)).unwrap();
        assert_eq!(r.value.to_bits(), plain.to_bits(), "{}", c.name);
        assert_eq!(r.std_dev.to_bits(), 0, "{}", c.name);
        assert!(r.warning.is_none(), "{}", c.name);
    }
}

#[test]
fn gradient_agrees_with_central_differences() {
    for c in cases() {
        let [a, b] = c.point;
        let g = (c.prop)(c.point, [0.0, 0.0], None).unwrap().gradient;
        let h = 1e-6;
        let da = ((c.plain)(a + h, b).unwrap() - (c.plain)(a - h, b).unwrap()) / (2.0 * h);
        let db = ((c.plain)(a, b + h).unwrap() - (c.plain)(a, b - h).unwrap()) / (2.0 * h);
        assert!(
            (g[0] - da).abs() < 1e-7 * (1.0 + da.abs()),
            "{} d/da {} {}",
            c.name,
            g[0],
            da
        );
        assert!(
            (g[1] - db).abs() < 1e-7 * (1.0 + db.abs()),
            "{} d/db {} {}",
            c.name,
            g[1],
            db
        );
    }
}

#[test]
fn std_dev_uses_the_correlation() {
    for c in cases() {
        let s = [0.01, 0.01];
        let g = (c.prop)(c.point, s, None).unwrap().gradient;
        let ind = (c.prop)(c.point, s, None).unwrap().output.std_dev;
        let r = [[1.0, 0.6], [0.6, 1.0]];
        let linked = (c.prop)(c.point, s, Some(&r)).unwrap().output.std_dev;
        let want =
            ((g[0] * 0.01).powi(2) + (g[1] * 0.01).powi(2) + 2.0 * 0.6 * g[0] * g[1] * 1e-4).sqrt();
        assert!((linked - want).abs() < 1e-15, "{}", c.name);
        assert!((ind - ((g[0] * 0.01).powi(2) + (g[1] * 0.01).powi(2)).sqrt()).abs() < 1e-15);
    }
}

#[test]
fn bad_std_dev_and_bad_matrix_are_errors() {
    let bad = (true_from_eccentric_propagate)([0.5, 0.3], [-1.0, 0.0], None);
    assert!(matches!(
        bad,
        Err(UncertainError::BadStdDev {
            input: "eccentric_anomaly"
        })
    ));
    assert!(Measured::new(0.5_f64, f64::NAN).is_err());
    for m in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 1.5], [1.5, 1.0]],
    ] {
        let r = true_from_eccentric_propagate([0.5, 0.3], [0.1, 0.1], Some(&m));
        assert!(matches!(r, Err(UncertainError::BadCorrelation { .. })));
    }
}

#[test]
fn near_limit_names_the_input() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let r = true_from_eccentric_u(m(0.5, 0.0), m(0.98, 0.02)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "e"));
    let r = true_from_eccentric_u(m(0.5, 0.0), m(0.01, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "e");
    let r = true_from_hyperbolic_u(m(0.5, 0.0), m(1.05, 0.03)).unwrap();
    assert_eq!(r.warning.unwrap().input, "e");
    // Domain edge of hyperbolic_from_true: acos(-1/e) for e = 2 is 2 pi / 3.
    let edge = 2.0 * core::f64::consts::FRAC_PI_3;
    let r = hyperbolic_from_true_u(m(edge - 0.01, 0.01), m(2.0, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "true_anomaly");
    // A nominal value outside the range is an error, as in the plain call.
    assert!(true_from_eccentric_u(m(0.5, 0.0), m(1.2, 0.0)).is_err());
    // Far from any limit: no warning.
    assert!(
        true_from_eccentric_u(m(0.5, 0.01), m(0.4, 0.01))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn display_shows_the_warning() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let r = true_from_eccentric_u(m(0.5, 0.0), m(0.98, 0.02)).unwrap();
    assert!(format!("{r}").ends_with("(warning: near_limit: e)"));
}
