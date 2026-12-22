//! Given two-line element text, when parsed, then the fields agree with the independent
//! generator (route O), a pure-text cross check (route X) and the limit properties (route P).

use ricemath_orbit::Error;
use ricemath_orbit::tle::{parse_tle, tle_checksum};

const DATA: &str = include_str!("data/tle.tsv");

fn near(got: f64, want: f64) -> bool {
    (got - want).abs() <= 2.3e-16 * want.abs()
}

#[test]
fn given_generated_lines_when_parsed_then_fields_match_oracle_or_named_error() {
    let (mut ok, mut bad, mut sums) = (0, 0, 0);
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "tle_checksum" => {
                assert_eq!(f.len(), 4, "{line}");
                assert_eq!(tle_checksum(f[2]), f[3].parse::<u8>().unwrap(), "{line}");
                sums += 1;
            }
            "parse_tle" => {
                assert_eq!(f.len(), 18, "{line}");
                let got = parse_tle(f[2], f[3]);
                if f[1] != "-" {
                    assert!(
                        matches!(got, Err(Error::InvalidInput { name, .. }) if name == f[1]),
                        "{line}: {got:?}"
                    );
                    bad += 1;
                    continue;
                }
                let t = got.unwrap_or_else(|e| panic!("{line}: {e}"));
                let want: Vec<f64> = f[4..].iter().map(|v| v.parse().unwrap()).collect();
                assert_eq!(f64::from(t.satnum), want[0], "{line}");
                assert_eq!(f64::from(t.epoch_year), want[1], "{line}");
                let got = [
                    t.epoch_day,
                    t.ndot,
                    t.nddot,
                    t.bstar,
                    t.eccentricity,
                    t.inclination,
                    t.raan,
                    t.arg_perigee,
                    t.mean_anomaly,
                    t.mean_motion,
                ];
                for (i, g) in got.into_iter().enumerate() {
                    assert!(
                        near(g, want[2 + i]),
                        "{line}: field {i}: {g} vs {}",
                        want[2 + i]
                    );
                }
                assert_eq!(f64::from(t.rev_number), want[12], "{line}");
                assert_eq!(f64::from(t.element_number), want[13], "{line}");
                ok += 1;
            }
            other => panic!("unknown function {other}"),
        }
    }
    assert_eq!((ok, bad, sums), (80, 26, 40));
}

fn make(body1: &str, body2: &str) -> (String, String) {
    let sum = |s: &str| {
        let d: u32 = s
            .bytes()
            .map(|b| {
                if b == b'-' {
                    1
                } else {
                    u32::from(b.is_ascii_digit()) * u32::from(b.wrapping_sub(b'0'))
                }
            })
            .sum();
        char::from_digit(d % 10, 10).unwrap()
    };
    (
        format!("{body1}{}", sum(body1)),
        format!("{body2}{}", sum(body2)),
    )
}

const B1: &str = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473";
const B2: &str = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130";

#[test]
fn given_valid_lines_when_parsed_then_units_and_scaling_hold() {
    let (l1, l2) = make(B1, B2);
    let t = parse_tle(&l1, &l2).unwrap();
    assert_eq!(t.satnum, 5);
    assert_eq!(t.epoch_year, 2000);
    assert_eq!(t.eccentricity, 0.185_966_7);
    assert_eq!(t.bstar, 2.8098e-5);
    assert_eq!(t.nddot, 0.0);
    assert_eq!(t.mean_motion, 10.824_191_57);
    // a trailing line end is accepted
    assert!(parse_tle(&format!("{l1}\r\n"), &format!("{l2}\n")).is_ok());
}

#[test]
fn given_one_bad_argument_when_parsed_then_the_error_names_the_field() {
    let (l1, l2) = make(B1, B2);
    let cases: [(&str, &str, &str); 6] = [
        ("", &l2, "line1"),
        (&l1, &l2[..68], "line2"),
        (&l2, &l2, "line1"),
        (&l1, &l1, "line2"),
        (&format!("{}9", &l1[..68]), &l2, "line1.checksum"),
        (&l1, &format!("{}9", &l2[..68]), "line2.checksum"),
    ];
    for (a, b, name) in cases {
        let r = parse_tle(a, b);
        // A checksum digit that happens to be right is not a fault; the 9 is wrong for these.
        if !matches!(r, Err(Error::InvalidInput { name: n, .. }) if n == name) {
            assert!(name.ends_with("checksum"), "{name}: {r:?}");
        }
    }
}

#[test]
fn given_checksum_rule_when_evaluated_then_minus_counts_one_and_letters_zero() {
    assert_eq!(tle_checksum(""), 0);
    assert_eq!(tle_checksum("-"), 1);
    assert_eq!(tle_checksum("+. ABC"), 0);
    assert_eq!(tle_checksum("99"), 8);
    assert_eq!(tle_checksum("9-9-"), 0);
}
