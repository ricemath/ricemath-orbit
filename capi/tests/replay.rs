//! Compare the exported ABI with the core on all fixture rows and invalid inputs.
use core::{ffi::c_char, ptr};
use ricemath_orbit::{Error, Float};
use ricemath_orbit_capi::*;
use std::collections::BTreeSet;

trait Number: Float + core::str::FromStr { fn bits(self) -> u64; }
impl Number for f64 { fn bits(self) -> u64 { self.to_bits() } }
impl Number for f32 { fn bits(self) -> u64 { u64::from(self.to_bits()) } }
trait Output: Copy { fn marker() -> Self; fn bits(self) -> Vec<u64>; }
impl<T: Number> Output for T {
    fn marker() -> Self { T::from(123) }
    fn bits(self) -> Vec<u64> { vec![Number::bits(self)] }
}
macro_rules! output {
    ($ty:ident, $($field:ident),+) => {
        impl<T: Number> Output for $ty<T> {
            fn marker() -> Self { Self { $($field: T::from(123)),+ } }
            fn bits(self) -> Vec<u64> { vec![$(Number::bits(self.$field)),+] }
        }
    };
    ($ty:ident; $x:ident, $y:ident) => {
        impl<T: Number> Output for $ty<T> {
            fn marker() -> Self { Self { $x: [T::from(123); 3], $y: [T::from(123); 3] } }
            fn bits(self) -> Vec<u64> { self.$x.into_iter().chain(self.$y).map(Number::bits).collect() }
        }
    };
}
output!(RmOrbitState; r, v);
output!(RmOrbitLambert; v1, v2);
output!(RmOrbitClassical, p, e, i, raan, argp, nu);
output!(RmOrbitEquinoctial, p, f, g, h, k, l);
output!(RmOrbitHohmann, dv1, dv2, tof);
output!(RmOrbitBiElliptic, dv1, dv2, dv3, tof);
output!(RmOrbitJ2Rates, raan_dot, argp_dot, mean_anomaly_dot);
fn state<T: Copy>(a: &[T]) -> RmOrbitState<T> { RmOrbitState { r: [a[0], a[1], a[2]], v: [a[3], a[4], a[5]] } }
fn classical<T: Copy>(a: &[T]) -> RmOrbitClassical<T> { RmOrbitClassical { p: a[0], e: a[1], i: a[2], raan: a[3], argp: a[4], nu: a[5] } }
fn equinoctial<T: Copy>(a: &[T]) -> RmOrbitEquinoctial<T> { RmOrbitEquinoctial { p: a[0], f: a[1], g: a[2], h: a[3], k: a[4], l: a[5] } }
fn text<const N: usize>(s: &str) -> [c_char; N] {
    let mut out = [0; N];
    for (dest, byte) in out.iter_mut().zip(s.bytes()) { *dest = c_char::from_ne_bytes([byte]); }
    out
}
fn detail(code: i32, field: &str, reason: &str) -> RmOrbitErrorDetail {
    RmOrbitErrorDetail { code, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: text(field), reason: text(reason) }
}
fn offset(position: usize) -> i32 { 256 * (i32::try_from(position).unwrap() + 1) }
struct Observation {
    core: Result<Vec<u64>, Error>, code: i32, bits: Vec<u64>, marker: Vec<u64>, detail: RmOrbitErrorDetail,
    fields: Vec<(&'static str, usize)>, pointers: Vec<(&'static str, usize)>,
}
fn observe<O: Output>(
    core: Result<O, Error>, fields: Vec<(&'static str, usize)>, pointers: Vec<(&'static str, usize)>,
    null: Option<usize>, no_detail: bool, call: impl FnOnce(*mut O, *mut RmOrbitErrorDetail) -> i32,
) -> Observation {
    let mut out = O::marker();
    let mut d = RmOrbitErrorDetail { code: -1, set: u32::MAX, expected: 1, found: 2, index: 3, expected_value: 4.0, found_value: 5.0, field: [1; 32], reason: [1; 128] };
    let code = call(if null == Some(pointers.last().unwrap().1) { ptr::null_mut() } else { &raw mut out }, if no_detail { ptr::null_mut() } else { &raw mut d });
    Observation { core: core.map(Output::bits), code, bits: out.bits(), marker: O::marker().bits(), detail: d, fields, pointers }
}
impl Observation {
    fn expected(&self) -> RmOrbitErrorDetail {
        match &self.core {
            Ok(_) => detail(0, "", ""),
            Err(e) => {
                let names: Vec<_> = self.fields.iter().map(|(n, _)| *n).collect();
                let mut d = fault_of(e, &names).detail();
                d.code = match e {
                    Error::InvalidInput { name, .. } => 1 + self.fields.iter().find(|(n, _)| n == name).map_or(0, |(_, p)| offset(*p)),
                    Error::NoValue { .. } => 2, Error::NoConvergence { .. } => 3, _ => 6,
                };
                d
            }
        }
    }
    fn matches(&self, expected: &RmOrbitErrorDetail, no_detail: bool) -> bool {
        let bits = match &self.core { Ok(bits) if expected.code == 0 => bits, _ => &self.marker };
        self.code == expected.code && (no_detail || self.detail == *expected) && self.bits == *bits
    }
}
struct Row<'a> { function: &'a str, variant: &'a str, args: Vec<&'a str>, error: &'a str }
fn rows(source: &str) -> Vec<Row<'_>> {
    let mut lines = source.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name: &str| columns.iter().position(|c| *c == name).unwrap();
    lines.map(|line| {
        let cells: Vec<_> = line.split('\t').collect();
        Row { function: cells[col("function")], variant: cells[col("variant")], error: cells[col("error")],
            args: (1..=8).map(|i| cells[col(&format!("a{i}"))]).filter(|s| *s != "-").collect() }
    }).collect()
}
macro_rules! core_arg {
    (direction, $v:ident) => { direction($v)? };
    ($kind:ident, $v:ident) => { $v.into() };
}
macro_rules! c_arg {
    (pointer, $v:ident, $null:ident, $pos:expr) => { if $null == Some($pos) { ptr::null() } else { &$v } };
    ($kind:ident, $v:ident, $null:ident, $pos:expr) => { $v };
}
macro_rules! select {
    (wide, $wide:ident, $narrow:ident) => { $wide };
    (narrow, $wide:ident, $narrow:ident) => { $narrow };
}
macro_rules! dispatch {
    ($precision:ident, $a:ident, $dir:ident; $( $core:path, $wide:ident, $narrow:ident, $out:ty; $( $param:ident: $kind:ident($expr:expr) [$($field:literal),*] ),+ ; )*) => {
        fn run(row: &Row<'_>, $a: &[Scalar], null: Option<usize>, $dir: i32, no_detail: bool) -> Observation {
            match row.function {
                $(name if name == stringify!($wide).trim_start_matches("rm_orbit_") => {
                    $(let $param = $expr;)+
                    let names = [$(stringify!($param)),+];
                    let fields = [ $(&[$($field),*][..]),+ ].into_iter().enumerate().flat_map(|(p, fs)| fs.iter().map(move |f| (*f, p))).collect();
                    let mut pointers: Vec<_> = [$(stringify!($kind)),+].into_iter().enumerate().filter(|(_, k)| *k == "pointer").map(|(p, _)| (names[p], p)).collect();
                    pointers.push(("out", names.len()));
                    let core: Result<$out, Error> = (|| Ok($core($(core_arg!($kind, $param)),+)?.into()))();
                    observe(core, fields, pointers, null, no_detail, |out, d| {
                        // SAFETY: objects are live and aligned or tested nulls; detail is disjoint.
                        unsafe { select!($precision, $wide, $narrow)($(c_arg!($kind, $param, null, names.iter().position(|n| *n == stringify!($param)).unwrap())),+, out, d) }
                    })
                },)*
                _ => panic!("unknown fixture function {}", row.function),
            }
        }
    };
}

macro_rules! functions {
    ($precision:ident) => { dispatch! { $precision, a, dir;
        ricemath_orbit::anomaly::true_from_eccentric, rm_orbit_true_from_eccentric, rm_orbit_true_from_eccentric_f32, Scalar; eccentric_anomaly: value(a[0]) ["eccentric_anomaly"], e: value(a[1]) ["e"];
        ricemath_orbit::anomaly::eccentric_from_true, rm_orbit_eccentric_from_true, rm_orbit_eccentric_from_true_f32, Scalar; true_anomaly: value(a[0]) ["true_anomaly"], e: value(a[1]) ["e"];
        ricemath_orbit::anomaly::mean_from_eccentric, rm_orbit_mean_from_eccentric, rm_orbit_mean_from_eccentric_f32, Scalar; eccentric_anomaly: value(a[0]) ["eccentric_anomaly"], e: value(a[1]) ["e"];
        ricemath_orbit::anomaly::true_from_hyperbolic, rm_orbit_true_from_hyperbolic, rm_orbit_true_from_hyperbolic_f32, Scalar; hyperbolic_anomaly: value(a[0]) ["hyperbolic_anomaly"], e: value(a[1]) ["e"];
        ricemath_orbit::anomaly::hyperbolic_from_true, rm_orbit_hyperbolic_from_true, rm_orbit_hyperbolic_from_true_f32, Scalar; true_anomaly: value(a[0]) ["true_anomaly"], e: value(a[1]) ["e"];
        ricemath_orbit::anomaly::mean_from_hyperbolic, rm_orbit_mean_from_hyperbolic, rm_orbit_mean_from_hyperbolic_f32, Scalar; hyperbolic_anomaly: value(a[0]) ["hyperbolic_anomaly"], e: value(a[1]) ["e"];
        ricemath_orbit::kepler::eccentric_from_mean, rm_orbit_eccentric_from_mean, rm_orbit_eccentric_from_mean_f32, Scalar; mean_anomaly: value(a[0]) ["mean_anomaly"], e: value(a[1]) ["e"];
        ricemath_orbit::kepler::hyperbolic_from_mean, rm_orbit_hyperbolic_from_mean, rm_orbit_hyperbolic_from_mean_f32, Scalar; mean_anomaly: value(a[0]) ["mean_anomaly"], e: value(a[1]) ["e"];
        ricemath_orbit::kepler::true_from_parabolic_mean, rm_orbit_true_from_parabolic_mean, rm_orbit_true_from_parabolic_mean_f32, Scalar; mean_anomaly: value(a[0]) ["mean_anomaly"];
        ricemath_orbit::kepler::parabolic_mean_from_true, rm_orbit_parabolic_mean_from_true, rm_orbit_parabolic_mean_from_true_f32, Scalar; true_anomaly: value(a[0]) ["true_anomaly"];
        ricemath_orbit::kepler::true_from_mean, rm_orbit_true_from_mean, rm_orbit_true_from_mean_f32, Scalar; mean_anomaly: value(a[0]) ["mean_anomaly"], e: value(a[1]) ["e"];
        ricemath_orbit::stumpff::stumpff_c2, rm_orbit_stumpff_c2, rm_orbit_stumpff_c2_f32, Scalar; psi: value(a[0]) ["psi"];
        ricemath_orbit::stumpff::stumpff_c3, rm_orbit_stumpff_c3, rm_orbit_stumpff_c3_f32, Scalar; psi: value(a[0]) ["psi"];
        ricemath_orbit::classical::classical_to_state, rm_orbit_classical_to_state, rm_orbit_classical_to_state_f32, RmOrbitState<Scalar>; elements: pointer(classical(a)) ["p", "e", "i", "raan", "argp", "nu"], mu: value(a[6]) ["mu"];
        ricemath_orbit::classical::state_to_classical, rm_orbit_state_to_classical, rm_orbit_state_to_classical_f32, RmOrbitClassical<Scalar>; state: pointer(state(a)) ["r", "r", "r", "v", "v", "v"], mu: value(a[6]) ["mu"];
        ricemath_orbit::equinoctial::equinoctial_to_state, rm_orbit_equinoctial_to_state, rm_orbit_equinoctial_to_state_f32, RmOrbitState<Scalar>; elements: pointer(equinoctial(a)) ["p", "f", "g", "h", "k", "l"], mu: value(a[6]) ["mu"];
        ricemath_orbit::equinoctial::state_to_equinoctial, rm_orbit_state_to_equinoctial, rm_orbit_state_to_equinoctial_f32, RmOrbitEquinoctial<Scalar>; state: pointer(state(a)) ["r", "r", "r", "v", "v", "v"], mu: value(a[6]) ["mu"];
        ricemath_orbit::equinoctial::classical_to_equinoctial, rm_orbit_classical_to_equinoctial, rm_orbit_classical_to_equinoctial_f32, RmOrbitEquinoctial<Scalar>; elements: pointer(classical(a)) ["p", "e", "i", "raan", "argp", "nu"];
        ricemath_orbit::equinoctial::equinoctial_to_classical, rm_orbit_equinoctial_to_classical, rm_orbit_equinoctial_to_classical_f32, RmOrbitClassical<Scalar>; elements: pointer(equinoctial(a)) ["p", "f", "g", "h", "k", "l"];
        ricemath_orbit::propagate::propagate, rm_orbit_propagate, rm_orbit_propagate_f32, RmOrbitState<Scalar>; state: pointer(state(a)) ["r", "r", "r", "v", "v", "v"], dt: value(a[6]) ["dt"], mu: value(a[7]) ["mu"];
        ricemath_orbit::propagate::universal_anomaly, rm_orbit_universal_anomaly, rm_orbit_universal_anomaly_f32, Scalar; r0: value(a[0]) ["r0"], rv0: value(a[1]) ["rv0"], alpha: value(a[2]) ["alpha"], dt: value(a[3]) ["dt"], mu: value(a[4]) ["mu"];
        ricemath_orbit::lambert::lambert, rm_orbit_lambert, rm_orbit_lambert_f32, RmOrbitLambert<Scalar>; r1: pointer([a[0], a[1], a[2]]) ["r1", "r1", "r1"], r2: pointer([a[3], a[4], a[5]]) ["r2", "r2", "r2"], tof: value(a[6]) ["tof"], mu: value(a[7]) ["mu"], direction: direction(dir) [];
        ricemath_orbit::maneuver::hohmann, rm_orbit_hohmann, rm_orbit_hohmann_f32, RmOrbitHohmann<Scalar>; r1: value(a[0]) ["r1"], r2: value(a[1]) ["r2"], mu: value(a[2]) ["mu"];
        ricemath_orbit::maneuver::bielliptic, rm_orbit_bielliptic, rm_orbit_bielliptic_f32, RmOrbitBiElliptic<Scalar>; r1: value(a[0]) ["r1"], rb: value(a[1]) ["rb"], r2: value(a[2]) ["r2"], mu: value(a[3]) ["mu"];
        ricemath_orbit::maneuver::plane_change, rm_orbit_plane_change, rm_orbit_plane_change_f32, Scalar; v: value(a[0]) ["v"], angle: value(a[1]) ["angle"];
        ricemath_orbit::maneuver::combined_plane_change, rm_orbit_combined_plane_change, rm_orbit_combined_plane_change_f32, Scalar; v1: value(a[0]) ["v1"], v2: value(a[1]) ["v2"], angle: value(a[2]) ["angle"];
        ricemath_orbit::j2::j2_rates, rm_orbit_j2_rates, rm_orbit_j2_rates_f32, RmOrbitJ2Rates<Scalar>; a: value(a[0]) ["a"], e: value(a[1]) ["e"], i: value(a[2]) ["i"], mu: value(a[3]) ["mu"], j2: value(a[4]) ["j2"], r_eq: value(a[5]) ["r_eq"];
        ricemath_orbit::j2::sun_synchronous_inclination, rm_orbit_sun_synchronous_inclination, rm_orbit_sun_synchronous_inclination_f32, Scalar; a: value(a[0]) ["a"], e: value(a[1]) ["e"], raan_dot: value(a[2]) ["raan_dot"], mu: value(a[3]) ["mu"], j2: value(a[4]) ["j2"], r_eq: value(a[5]) ["r_eq"];
    } };
}
