//! Concurrent calls must reproduce serial output bits and caller-owned details.
use ricemath_orbit_capi::{
    RmOrbitErrorDetail, RmOrbitLambert, RmOrbitState, rm_orbit_error_kind_name, rm_orbit_lambert,
    rm_orbit_propagate, rm_orbit_sun_synchronous_inclination, rm_orbit_true_from_mean,
    rm_orbit_version,
};

struct Row<'a> {
    function: &'a str,
    variant: &'a str,
    args: Vec<f64>,
    error: &'a str,
}
fn rows(source: &str) -> Vec<Row<'_>> {
    let mut lines = source.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name: &str| columns.iter().position(|c| *c == name).unwrap();
    lines
        .filter_map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            let function = cells[col("function")];
            matches!(
                function,
                "true_from_mean" | "propagate" | "lambert" | "sun_synchronous_inclination"
            )
            .then(|| Row {
                function,
                variant: cells[col("variant")],
                error: cells[col("error")],
                args: (1..=8)
                    .map(|i| cells[col(&format!("a{i}"))])
                    .filter(|s| *s != "-")
                    .map(|s| s.parse().unwrap())
                    .collect(),
            })
        })
        .collect()
}
fn detail_marker() -> RmOrbitErrorDetail {
    RmOrbitErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 1,
        found: 2,
        index: 3,
        expected_value: 4.0,
        found_value: 5.0,
        field: [90; 32],
        reason: [90; 128],
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Observation {
    code: i32,
    bits: Vec<u64>,
    detail: Vec<u8>,
}
// Serialize every field's bytes without reading padding or using raw memory.
fn detail_bytes(d: RmOrbitErrorDetail) -> Vec<u8> {
    d.code
        .to_ne_bytes()
        .into_iter()
        .chain(d.set.to_ne_bytes())
        .chain(d.expected.to_ne_bytes())
        .chain(d.found.to_ne_bytes())
        .chain(d.index.to_ne_bytes())
        .chain(d.expected_value.to_ne_bytes())
        .chain(d.found_value.to_ne_bytes())
        .chain(d.field.into_iter().flat_map(core::ffi::c_char::to_ne_bytes))
        .chain(
            d.reason
                .into_iter()
                .flat_map(core::ffi::c_char::to_ne_bytes),
        )
        .collect()
}
fn observe(row: &Row<'_>) -> Observation {
    let a = &row.args;
    let mut d = detail_marker();
    let mut scalar = 123.0_f64;
    let mut state = RmOrbitState {
        r: [123.0; 3],
        v: [123.0; 3],
    };
    let mut lam = RmOrbitLambert {
        v1: [123.0; 3],
        v2: [123.0; 3],
    };
    // SAFETY: each pointer refers to a live aligned object of the declared type;
    // inputs, output and this call's detail have disjoint storage.
    let (code, values) = unsafe {
        match row.function {
            "true_from_mean" => (
                rm_orbit_true_from_mean(a[0], a[1], &raw mut scalar, &raw mut d),
                vec![scalar],
            ),
            "sun_synchronous_inclination" => (
                rm_orbit_sun_synchronous_inclination(
                    a[0],
                    a[1],
                    a[2],
                    a[3],
                    a[4],
                    a[5],
                    &raw mut scalar,
                    &raw mut d,
                ),
                vec![scalar],
            ),
            "propagate" => {
                let input = RmOrbitState {
                    r: [a[0], a[1], a[2]],
                    v: [a[3], a[4], a[5]],
                };
                let code =
                    rm_orbit_propagate(&raw const input, a[6], a[7], &raw mut state, &raw mut d);
                (code, state.r.into_iter().chain(state.v).collect())
            }
            "lambert" => {
                let r1 = [a[0], a[1], a[2]];
                let r2 = [a[3], a[4], a[5]];
                let direction = i32::from(row.variant.starts_with("retrograde"));
                let code = rm_orbit_lambert(
                    &raw const r1,
                    &raw const r2,
                    a[6],
                    a[7],
                    direction,
                    &raw mut lam,
                    &raw mut d,
                );
                (code, lam.v1.into_iter().chain(lam.v2).collect())
            }
            _ => unreachable!("filtered row"),
        }
    };
    let detail = detail_bytes(d);
    assert_eq!(detail.len(), 208);
    if code == 0 {
        assert!(detail.iter().all(|b| *b == 0));
    }
    Observation {
        code,
        bits: values.into_iter().map(f64::to_bits).collect(),
        detail,
    }
}
#[test]
fn concurrent_calls_match_serial_bits_and_details() {
    let rows = rows(include_str!("../../tests/fixtures/values.tsv"));
    for function in [
        "true_from_mean",
        "propagate",
        "lambert",
        "sun_synchronous_inclination",
    ] {
        assert!(
            rows.iter()
                .any(|r| r.function == function && r.error == "-")
        );
        assert!(
            rows.iter()
                .any(|r| r.function == function && r.error.starts_with("InvalidInput"))
        );
    }
    assert!(rows.iter().any(|r| r.error == "NoValue"));
    let expected: Vec<_> = rows.iter().map(observe).collect();
    std::thread::scope(|scope| {
        for thread in 0..4 {
            let rows = &rows;
            let expected = &expected;
            scope.spawn(move || {
                assert!(core::ptr::eq(rm_orbit_version(), rm_orbit_version()));
                for code in 0..=6 {
                    assert!(core::ptr::eq(
                        rm_orbit_error_kind_name(code),
                        rm_orbit_error_kind_name(code)
                    ));
                }
                for round in 0..3 {
                    for offset in 0..rows.len() {
                        let index = (thread * rows.len() / 4 + offset) % rows.len();
                        assert_eq!(
                            observe(&rows[index]),
                            expected[index],
                            "thread {thread}, round {round}, row {index}"
                        );
                    }
                }
            });
        }
    });
}
