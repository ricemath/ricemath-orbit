//! Compare the exported ABI with the core on all fixture rows and invalid inputs.
#[cfg(test)]
mod tests {
    use core::{
        ffi::{CStr, c_char},
        ptr,
    };
    use ricemath_orbit::{Error, Float};
    use ricemath_orbit_capi::*;
    use std::collections::BTreeSet;

    trait Number: Float + core::str::FromStr {
        fn bits(self) -> u64;
    }
    impl Number for f64 {
        fn bits(self) -> u64 {
            self.to_bits()
        }
    }
    impl Number for f32 {
        fn bits(self) -> u64 {
            u64::from(self.to_bits())
        }
    }
    trait Output: Copy {
        fn marker() -> Self;
        fn bits(self) -> Vec<u64>;
    }
    impl<T: Number> Output for T {
        fn marker() -> Self {
            T::from(123)
        }
        fn bits(self) -> Vec<u64> {
            vec![Number::bits(self)]
        }
    }
    macro_rules! output {
    ($($ty:ident)::+, $($field:ident),+) => {
        impl<T: Number> Output for $($ty)::+<T> {
            fn marker() -> Self { Self { $($field: T::from(123)),+ } }
            fn bits(self) -> Vec<u64> { vec![$(Number::bits(self.$field)),+] }
        }
    };
    ($($ty:ident)::+; $x:ident, $y:ident) => {
        impl<T: Number> Output for $($ty)::+<T> {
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
    output!(ricemath_orbit::State; r, v);
    output!(ricemath_orbit::Lambert; v1, v2);
    output!(ricemath_orbit::Classical, p, e, i, raan, argp, nu);
    output!(ricemath_orbit::Equinoctial, p, f, g, h, k, l);
    output!(ricemath_orbit::Hohmann, dv1, dv2, tof);
    output!(ricemath_orbit::BiElliptic, dv1, dv2, dv3, tof);
    output!(
        ricemath_orbit::J2Rates,
        raan_dot,
        argp_dot,
        mean_anomaly_dot
    );
    impl<T: Number> Output for [T; 3] {
        fn marker() -> Self {
            [T::from(123); 3]
        }
        fn bits(self) -> Vec<u64> {
            self.into_iter().map(Number::bits).collect()
        }
    }
    impl<T: Number> Output for (T, T) {
        fn marker() -> Self {
            (T::from(123), T::from(123))
        }
        fn bits(self) -> Vec<u64> {
            vec![Number::bits(self.0), Number::bits(self.1)]
        }
    }
    output!(
        ricemath_orbit::classical::Delaunay,
        big_l,
        big_g,
        big_h,
        l,
        g,
        h
    );
    macro_rules! abi_output {
        ($ty:ty; $($field:ident),+) => {
            impl Output for $ty {
                fn marker() -> Self { Self { $($field: 123.0),+ } }
                fn bits(self) -> Vec<u64> { vec![$(Number::bits(self.$field)),+] }
            }
        };
    }
    abi_output!(RmOrbitDelaunay; big_l, big_g, big_h, l, g, h);
    abi_output!(RmOrbitDelaunayF32; big_l, big_g, big_h, l, g, h);
    abi_output!(RmOrbitPair; axis, time);
    abi_output!(RmOrbitPairF32; axis, time);
    macro_rules! vector_output {
        ($ty:ty) => {
            impl Output for $ty {
                fn marker() -> Self {
                    Self { v: [123.0; 3] }
                }
                fn bits(self) -> Vec<u64> {
                    self.v.bits()
                }
            }
        };
    }
    vector_output!(RmOrbitVector);
    vector_output!(RmOrbitVectorF32);
    fn state<T: Copy>(a: &[T]) -> RmOrbitState<T> {
        RmOrbitState {
            r: [a[0], a[1], a[2]],
            v: [a[3], a[4], a[5]],
        }
    }
    macro_rules! elements {
        ($make:ident, $ty:ident; $($field:ident: $index:literal),+) => {
            fn $make<T: Copy>(a: &[T]) -> $ty<T> { $ty { $($field: a[$index]),+ } }
        };
    }
    elements!(classical, RmOrbitClassical; p: 0, e: 1, i: 2, raan: 3, argp: 4, nu: 5);
    elements!(equinoctial, RmOrbitEquinoctial; p: 0, f: 1, g: 2, h: 3, k: 4, l: 5);
    fn text<const N: usize>(s: &str) -> [c_char; N] {
        let mut out = [0; N];
        for (dest, byte) in out.iter_mut().zip(s.bytes()) {
            *dest = c_char::from_ne_bytes([byte]);
        }
        out
    }
    fn detail(code: i32, field: &str, reason: &str) -> RmOrbitErrorDetail {
        RmOrbitErrorDetail {
            code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: text(field),
            reason: text(reason),
        }
    }
    fn offset(position: usize) -> i32 {
        256 * (i32::try_from(position).unwrap() + 1)
    }
    struct Observation {
        core: Result<Vec<u64>, Error>,
        code: i32,
        bits: Vec<u64>,
        marker: Vec<u64>,
        detail: RmOrbitErrorDetail,
        fields: Vec<(&'static str, usize)>,
        pointers: Vec<(&'static str, usize)>,
    }
    fn observe<O: Output>(
        result: Result<Vec<u64>, Error>,
        fields: Vec<(&'static str, usize)>,
        pointers: Vec<(&'static str, usize)>,
        null: Option<usize>,
        no_detail: bool,
        call: impl FnOnce(*mut O, *mut RmOrbitErrorDetail) -> i32,
    ) -> Observation {
        let mut out = O::marker();
        let mut d = RmOrbitErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        };
        let code = call(
            if null == Some(pointers.last().unwrap().1) {
                ptr::null_mut()
            } else {
                &raw mut out
            },
            if no_detail {
                ptr::null_mut()
            } else {
                &raw mut d
            },
        );
        Observation {
            core: result,
            code,
            bits: out.bits(),
            marker: O::marker().bits(),
            detail: d,
            fields,
            pointers,
        }
    }
    impl Observation {
        fn expected(&self) -> RmOrbitErrorDetail {
            match &self.core {
                Ok(_) => detail(0, "", ""),
                Err(e) => {
                    let (field, reason) = match e {
                        Error::InvalidInput { name, reason } => (*name, *reason),
                        Error::NoValue { reason } | Error::NoConvergence { reason } => {
                            ("", *reason)
                        }
                        _ => ("", ""),
                    };
                    let mut d = detail(0, field, reason);
                    d.code = match e {
                        Error::InvalidInput { name, .. } => {
                            1 + self
                                .fields
                                .iter()
                                .find(|(n, _)| n == name)
                                .map_or(0, |(_, p)| offset(*p))
                        }
                        Error::NoValue { .. } => 2,
                        Error::NoConvergence { .. } => 3,
                        _ => 6,
                    };
                    d
                }
            }
        }
        fn matches(&self, expected: &RmOrbitErrorDetail, no_detail: bool) -> bool {
            let bits = match &self.core {
                Ok(bits) if expected.code == 0 => bits,
                _ => &self.marker,
            };
            self.code == expected.code
                && (no_detail
                    || (self.detail == *expected
                        && self.detail.expected_value.to_bits()
                            == expected.expected_value.to_bits()
                        && self.detail.found_value.to_bits() == expected.found_value.to_bits()))
                && self.bits == *bits
        }
    }
    #[derive(Clone)]
    struct Row<'a> {
        function: &'a str,
        variant: &'a str,
        args: Vec<&'a str>,
        error: &'a str,
        direction: Option<&'a str>,
        revs: &'a str,
        branch: &'a str,
    }
    fn rows(source: &str) -> Vec<Row<'_>> {
        let header = source
            .lines()
            .find_map(|line| {
                let line = line.strip_prefix("# ").unwrap_or(line);
                line.starts_with("function\t").then_some(line)
            })
            .unwrap();
        let columns: Vec<_> = header.split('\t').collect();
        let error = columns.iter().position(|c| *c == "error").unwrap();
        let variant = columns.iter().position(|c| *c == "variant");
        source
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("function\t"))
            .map(|line| {
                let cells: Vec<_> = line.split('\t').collect();
                Row {
                    function: cells[0],
                    variant: variant.map_or("-", |v| cells[v]),
                    error: cells[error],
                    args: cells[variant.map_or(1, |v| v + 1)..error]
                        .iter()
                        .zip(&columns[variant.map_or(1, |v| v + 1)..error])
                        .filter(|(cell, col)| {
                            **cell != "-"
                                && !matches!(**col, "direction" | "revs" | "branch")
                                && !(**col == "tof"
                                    && matches!(
                                        cells[0],
                                        "lambert_min_energy" | "lambert_parabolic_time"
                                    ))
                        })
                        .flat_map(|(cell, _)| cell.split(','))
                        .collect(),
                    direction: columns
                        .iter()
                        .position(|c| *c == "direction")
                        .map(|i| cells[i]),
                    revs: columns
                        .iter()
                        .position(|c| *c == "revs")
                        .map_or("0", |i| cells[i]),
                    branch: columns
                        .iter()
                        .position(|c| *c == "branch")
                        .map_or("0", |i| cells[i]),
                }
            })
            .collect()
    }
    macro_rules! outcome {
        (checked, $value:expr) => {
            $value
        };
        (plain, $value:expr) => {
            Ok($value)
        };
    }
    macro_rules! core_arg {
        (direction, $v:ident) => {
            ricemath_orbit_capi::direction($v)?
        };
        (branch, $v:ident) => {
            $v == 1
        };
        (integer, $v:ident) => {
            $v
        };
        (value, $v:ident) => {
            $v
        };
        ($kind:ident, $v:ident) => {
            $v.into()
        };
    }
    macro_rules! c_arg {
        (pointer, $v:ident, $null:ident, $pos:expr) => {
            if $null == Some($pos) {
                ptr::null()
            } else {
                &$v
            }
        };
        ($kind:ident, $v:ident, $null:ident, $pos:expr) => {
            $v
        };
    }
    macro_rules! select {
        (wide, $wide:ident, $narrow:ident) => {
            $wide
        };
        (narrow, $wide:ident, $narrow:ident) => {
            $narrow
        };
    }
    macro_rules! dispatch {
    ($precision:ident, $a:ident, $dir:ident, $row:ident; $( $mode:ident $core:path, $wide:ident, $narrow:ident, $out:ty; $( $param:ident: $kind:ident($expr:expr) [$($field:literal),*] ),+ ; )*) => {
        fn run($row: &Row<'_>, $a: &[Scalar], null: Option<usize>, $dir: i32, no_detail: bool) -> Observation {
            match $row.function {
                $(name if name == stringify!($wide).trim_start_matches("rm_orbit_") => {
                    use $core as function;
                    $(let $param = $expr;)+
                    let names = [$(stringify!($param)),+];
                    let fields = [ $(&[$($field),*][..]),+ ].into_iter().enumerate().flat_map(|(p, fs)| fs.iter().map(move |f| (*f, p))).collect();
                    let mut pointers: Vec<_> = [$(stringify!($kind)),+].into_iter().enumerate().filter(|(_, k)| *k == "pointer").map(|(p, _)| (names[p], p)).collect();
                    pointers.push(("out", names.len()));
                    let call_core = || outcome!($mode, function::<Scalar>($(core_arg!($kind, $param)),+));
                    let result = call_core().map(Output::bits);
                    observe::<$out>(result, fields, pointers, null, no_detail, |out, d| {
                        // SAFETY: objects are live and aligned or tested nulls; detail is disjoint.
                        unsafe { select!($precision, $wide, $narrow)($(c_arg!($kind, $param, null, names.iter().position(|n| *n == stringify!($param)).unwrap())),+, out, d) }
                    })
                },)*
                _ => panic!("unknown fixture function {}",  $row.function),
            }
        }
    };
}

    macro_rules! functions {
    ($precision:ident) => { dispatch! { $precision, inputs, dir, case;
        checked ricemath_orbit::anomaly::true_from_eccentric, rm_orbit_true_from_eccentric, rm_orbit_true_from_eccentric_f32, Scalar; eccentric_anomaly: value(inputs[0]) ["eccentric_anomaly"], e: value(inputs[1]) ["e"];
        checked ricemath_orbit::anomaly::eccentric_from_true, rm_orbit_eccentric_from_true, rm_orbit_eccentric_from_true_f32, Scalar; true_anomaly: value(inputs[0]) ["true_anomaly"], e: value(inputs[1]) ["e"];
        checked ricemath_orbit::anomaly::mean_from_eccentric, rm_orbit_mean_from_eccentric, rm_orbit_mean_from_eccentric_f32, Scalar; eccentric_anomaly: value(inputs[0]) ["eccentric_anomaly"], e: value(inputs[1]) ["e"];
        checked ricemath_orbit::anomaly::true_from_hyperbolic, rm_orbit_true_from_hyperbolic, rm_orbit_true_from_hyperbolic_f32, Scalar; hyperbolic_anomaly: value(inputs[0]) ["hyperbolic_anomaly"], e: value(inputs[1]) ["e"];
        checked ricemath_orbit::anomaly::hyperbolic_from_true, rm_orbit_hyperbolic_from_true, rm_orbit_hyperbolic_from_true_f32, Scalar; true_anomaly: value(inputs[0]) ["true_anomaly"], e: value(inputs[1]) ["e"];
        checked ricemath_orbit::anomaly::mean_from_hyperbolic, rm_orbit_mean_from_hyperbolic, rm_orbit_mean_from_hyperbolic_f32, Scalar; hyperbolic_anomaly: value(inputs[0]) ["hyperbolic_anomaly"], e: value(inputs[1]) ["e"];
        checked ricemath_orbit::kepler::eccentric_from_mean, rm_orbit_eccentric_from_mean, rm_orbit_eccentric_from_mean_f32, Scalar; mean_anomaly: value(inputs[0]) ["mean_anomaly"], e: value(inputs[1]) ["e"];
        checked ricemath_orbit::kepler::hyperbolic_from_mean, rm_orbit_hyperbolic_from_mean, rm_orbit_hyperbolic_from_mean_f32, Scalar; mean_anomaly: value(inputs[0]) ["mean_anomaly"], e: value(inputs[1]) ["e"];
        checked ricemath_orbit::kepler::true_from_parabolic_mean, rm_orbit_true_from_parabolic_mean, rm_orbit_true_from_parabolic_mean_f32, Scalar; mean_anomaly: value(inputs[0]) ["mean_anomaly"];
        checked ricemath_orbit::kepler::parabolic_mean_from_true, rm_orbit_parabolic_mean_from_true, rm_orbit_parabolic_mean_from_true_f32, Scalar; true_anomaly: value(inputs[0]) ["true_anomaly"];
        checked ricemath_orbit::kepler::true_from_mean, rm_orbit_true_from_mean, rm_orbit_true_from_mean_f32, Scalar; mean_anomaly: value(inputs[0]) ["mean_anomaly"], e: value(inputs[1]) ["e"];
        checked ricemath_orbit::stumpff::stumpff_c2, rm_orbit_stumpff_c2, rm_orbit_stumpff_c2_f32, Scalar; psi: value(inputs[0]) ["psi"];
        checked ricemath_orbit::stumpff::stumpff_c3, rm_orbit_stumpff_c3, rm_orbit_stumpff_c3_f32, Scalar; psi: value(inputs[0]) ["psi"];
        checked ricemath_orbit::classical::classical_to_state, rm_orbit_classical_to_state, rm_orbit_classical_to_state_f32, RmOrbitState<Scalar>; elements: pointer(classical(inputs)) ["p", "e", "i", "raan", "argp", "nu"], mu: value(inputs[6]) ["mu"];
        checked ricemath_orbit::classical::state_to_classical, rm_orbit_state_to_classical, rm_orbit_state_to_classical_f32, RmOrbitClassical<Scalar>; state: pointer(state(inputs)) ["r", "r", "r", "v", "v", "v"], mu: value(inputs[6]) ["mu"];
        checked ricemath_orbit::equinoctial::equinoctial_to_state, rm_orbit_equinoctial_to_state, rm_orbit_equinoctial_to_state_f32, RmOrbitState<Scalar>; elements: pointer(equinoctial(inputs)) ["p", "f", "g", "h", "k", "l"], mu: value(inputs[6]) ["mu"];
        checked ricemath_orbit::equinoctial::state_to_equinoctial, rm_orbit_state_to_equinoctial, rm_orbit_state_to_equinoctial_f32, RmOrbitEquinoctial<Scalar>; state: pointer(state(inputs)) ["r", "r", "r", "v", "v", "v"], mu: value(inputs[6]) ["mu"];
        checked ricemath_orbit::equinoctial::classical_to_equinoctial, rm_orbit_classical_to_equinoctial, rm_orbit_classical_to_equinoctial_f32, RmOrbitEquinoctial<Scalar>; elements: pointer(classical(inputs)) ["p", "e", "i", "raan", "argp", "nu"];
        checked ricemath_orbit::equinoctial::equinoctial_to_classical, rm_orbit_equinoctial_to_classical, rm_orbit_equinoctial_to_classical_f32, RmOrbitClassical<Scalar>; elements: pointer(equinoctial(inputs)) ["p", "f", "g", "h", "k", "l"];
        checked ricemath_orbit::propagate::propagate, rm_orbit_propagate, rm_orbit_propagate_f32, RmOrbitState<Scalar>; state: pointer(state(inputs)) ["r", "r", "r", "v", "v", "v"], dt: value(inputs[6]) ["dt"], mu: value(inputs[7]) ["mu"];
        checked ricemath_orbit::propagate::universal_anomaly, rm_orbit_universal_anomaly, rm_orbit_universal_anomaly_f32, Scalar; r0: value(inputs[0]) ["r0"], rv0: value(inputs[1]) ["rv0"], alpha: value(inputs[2]) ["alpha"], dt: value(inputs[3]) ["dt"], mu: value(inputs[4]) ["mu"];
        checked ricemath_orbit::lambert::lambert, rm_orbit_lambert, rm_orbit_lambert_f32, RmOrbitLambert<Scalar>; r1: pointer([inputs[0], inputs[1], inputs[2]]) ["r1", "r1", "r1"], r2: pointer([inputs[3], inputs[4], inputs[5]]) ["r2", "r2", "r2"], tof: value(inputs[6]) ["tof"], mu: value(inputs[7]) ["mu"], direction: direction(dir) [];
        checked ricemath_orbit::maneuver::hohmann, rm_orbit_hohmann, rm_orbit_hohmann_f32, RmOrbitHohmann<Scalar>; r1: value(inputs[0]) ["r1"], r2: value(inputs[1]) ["r2"], mu: value(inputs[2]) ["mu"];
        checked ricemath_orbit::maneuver::bielliptic, rm_orbit_bielliptic, rm_orbit_bielliptic_f32, RmOrbitBiElliptic<Scalar>; r1: value(inputs[0]) ["r1"], rb: value(inputs[1]) ["rb"], r2: value(inputs[2]) ["r2"], mu: value(inputs[3]) ["mu"];
        checked ricemath_orbit::maneuver::plane_change, rm_orbit_plane_change, rm_orbit_plane_change_f32, Scalar; v: value(inputs[0]) ["v"], angle: value(inputs[1]) ["angle"];
        checked ricemath_orbit::maneuver::combined_plane_change, rm_orbit_combined_plane_change, rm_orbit_combined_plane_change_f32, Scalar; v1: value(inputs[0]) ["v1"], v2: value(inputs[1]) ["v2"], angle: value(inputs[2]) ["angle"];
        checked ricemath_orbit::j2::j2_rates, rm_orbit_j2_rates, rm_orbit_j2_rates_f32, RmOrbitJ2Rates<Scalar>; a: value(inputs[0]) ["a"], e: value(inputs[1]) ["e"], i: value(inputs[2]) ["i"], mu: value(inputs[3]) ["mu"], j2: value(inputs[4]) ["j2"], r_eq: value(inputs[5]) ["r_eq"];
        checked ricemath_orbit::j2::sun_synchronous_inclination, rm_orbit_sun_synchronous_inclination, rm_orbit_sun_synchronous_inclination_f32, Scalar; a: value(inputs[0]) ["a"], e: value(inputs[1]) ["e"], raan_dot: value(inputs[2]) ["raan_dot"], mu: value(inputs[3]) ["mu"], j2: value(inputs[4]) ["j2"], r_eq: value(inputs[5]) ["r_eq"];
        checked ricemath_orbit::classical::flight_path_angle, rm_orbit_flight_path_angle, rm_orbit_flight_path_angle_f32, Scalar; e: value(inputs[0]) ["e"], nu: value(inputs[1]) ["nu"];
        checked ricemath_orbit::classical::radius_at_true, rm_orbit_radius_at_true, rm_orbit_radius_at_true_f32, Scalar; p: value(inputs[0]) ["p"], e: value(inputs[1]) ["e"], nu: value(inputs[2]) ["nu"];
        checked ricemath_orbit::classical::speed_at_true, rm_orbit_speed_at_true, rm_orbit_speed_at_true_f32, Scalar; p: value(inputs[0]) ["p"], e: value(inputs[1]) ["e"], nu: value(inputs[2]) ["nu"], mu: value(inputs[3]) ["mu"];
        checked ricemath_orbit::classical::true_at_radius, rm_orbit_true_at_radius, rm_orbit_true_at_radius_f32, Scalar; p: value(inputs[0]) ["p"], e: value(inputs[1]) ["e"], r: value(inputs[2]) ["r"];
        checked ricemath_orbit::equinoctial::mean_longitude_from_true, rm_orbit_mean_longitude_from_true, rm_orbit_mean_longitude_from_true_f32, Scalar; f: value(inputs[0]) ["f"], g: value(inputs[1]) ["g"], true_longitude: value(inputs[2]) ["true_longitude"];
        checked ricemath_orbit::equinoctial::eccentric_longitude_from_mean, rm_orbit_eccentric_longitude_from_mean, rm_orbit_eccentric_longitude_from_mean_f32, Scalar; f: value(inputs[0]) ["f"], g: value(inputs[1]) ["g"], mean_longitude: value(inputs[2]) ["mean_longitude"];
        checked ricemath_orbit::equinoctial::true_longitude_from_mean, rm_orbit_true_longitude_from_mean, rm_orbit_true_longitude_from_mean_f32, Scalar; f: value(inputs[0]) ["f"], g: value(inputs[1]) ["g"], mean_longitude: value(inputs[2]) ["mean_longitude"];
        checked ricemath_orbit::j2::nodal_period, rm_orbit_nodal_period, rm_orbit_nodal_period_f32, Scalar; a: value(inputs[0]) ["a"], e: value(inputs[1]) ["e"], i: value(inputs[2]) ["i"], mu: value(inputs[3]) ["mu"], j2: value(inputs[4]) ["j2"], r_eq: value(inputs[5]) ["r_eq"];
        checked ricemath_orbit::j2::apsidal_period, rm_orbit_apsidal_period, rm_orbit_apsidal_period_f32, Scalar; a: value(inputs[0]) ["a"], e: value(inputs[1]) ["e"], i: value(inputs[2]) ["i"], mu: value(inputs[3]) ["mu"], j2: value(inputs[4]) ["j2"], r_eq: value(inputs[5]) ["r_eq"];
        checked ricemath_orbit::j2::sun_synchronous_semi_major_axis, rm_orbit_sun_synchronous_semi_major_axis, rm_orbit_sun_synchronous_semi_major_axis_f32, Scalar; e: value(inputs[0]) ["e"], i: value(inputs[1]) ["i"], raan_dot: value(inputs[2]) ["raan_dot"], mu: value(inputs[3]) ["mu"], j2: value(inputs[4]) ["j2"], r_eq: value(inputs[5]) ["r_eq"];
        checked ricemath_orbit::kepler::time_of_flight, rm_orbit_time_of_flight, rm_orbit_time_of_flight_f32, Scalar; p: value(inputs[0]) ["p"], e: value(inputs[1]) ["e"], nu1: value(inputs[2]) ["nu1"], nu2: value(inputs[3]) ["nu2"], mu: value(inputs[4]) ["mu"];
        checked ricemath_orbit::kepler::true_at_time, rm_orbit_true_at_time, rm_orbit_true_at_time_f32, Scalar; p: value(inputs[0]) ["p"], e: value(inputs[1]) ["e"], nu0: value(inputs[2]) ["nu0"], dt: value(inputs[3]) ["dt"], mu: value(inputs[4]) ["mu"];
        checked ricemath_orbit::maneuver::departure_delta_v, rm_orbit_departure_delta_v, rm_orbit_departure_delta_v_f32, Scalar; r: value(inputs[0]) ["r"], v_inf: value(inputs[1]) ["v_inf"], mu: value(inputs[2]) ["mu"];
        checked ricemath_orbit::maneuver::rendezvous_phase_angle, rm_orbit_rendezvous_phase_angle, rm_orbit_rendezvous_phase_angle_f32, Scalar; r1: value(inputs[0]) ["r1"], r2: value(inputs[1]) ["r2"], mu: value(inputs[2]) ["mu"];
        checked ricemath_orbit::maneuver::phasing, rm_orbit_phasing, rm_orbit_phasing_f32, RmOrbitHohmann<Scalar>; r: value(inputs[0]) ["r"], phase: value(inputs[1]) ["phase"], revs: integer(case.args[2].parse::<u32>().unwrap()) ["revs"], mu: value(inputs[3]) ["mu"];
        checked ricemath_orbit::classical::classical_to_delaunay, rm_orbit_classical_to_delaunay, rm_orbit_classical_to_delaunay_f32, Delaunay; elements: pointer(classical(inputs)) ["p", "e", "i", "raan", "argp", "nu"], mu: value(inputs[6]) ["mu"];
        checked ricemath_orbit::classical::delaunay_to_classical, rm_orbit_delaunay_to_classical, rm_orbit_delaunay_to_classical_f32, RmOrbitClassical<Scalar>; d: pointer(delaunay(inputs)) ["big_l", "big_g", "big_h", "l", "g", "h"], mu: value(inputs[6]) ["mu"];
        checked ricemath_orbit::propagate::propagate_j2_secular, rm_orbit_propagate_j2_secular, rm_orbit_propagate_j2_secular_f32, RmOrbitClassical<Scalar>; elements: pointer(classical(inputs)) ["p", "e", "i", "raan", "argp", "nu"], dt: value(inputs[6]) ["dt"], mu: value(inputs[7]) ["mu"], j2: value(inputs[8]) ["j2"], r_eq: value(inputs[9]) ["r_eq"];
        checked ricemath_orbit::lambert::lambert_multi, rm_orbit_lambert_multi, rm_orbit_lambert_multi_f32, RmOrbitLambert<Scalar>; r1: pointer([inputs[0], inputs[1], inputs[2]]) ["r1", "r1", "r1"], r2: pointer([inputs[3], inputs[4], inputs[5]]) ["r2", "r2", "r2"], tof: value(inputs[6]) ["tof"], mu: value(inputs[7]) ["mu"], direction: direction(dir) ["direction"], revs: integer(case.revs.parse::<u32>().unwrap()) ["revs"], right_branch: branch(case.branch.parse::<i32>().unwrap()) ["right_branch"];
        checked ricemath_orbit::lambert::lambert_min_energy, rm_orbit_lambert_min_energy, rm_orbit_lambert_min_energy_f32, Pair; r1: pointer([inputs[0], inputs[1], inputs[2]]) ["r1", "r1", "r1"], r2: pointer([inputs[3], inputs[4], inputs[5]]) ["r2", "r2", "r2"], mu: value(inputs[6]) ["mu"], direction: direction(dir) ["direction"];
        checked ricemath_orbit::lambert::lambert_parabolic_time, rm_orbit_lambert_parabolic_time, rm_orbit_lambert_parabolic_time_f32, Scalar; r1: pointer([inputs[0], inputs[1], inputs[2]]) ["r1", "r1", "r1"], r2: pointer([inputs[3], inputs[4], inputs[5]]) ["r2", "r2", "r2"], mu: value(inputs[6]) ["mu"], direction: direction(dir) ["direction"];
        plain ricemath_orbit::vector::add, rm_orbit_add, rm_orbit_add_f32, Vector; a: pointer([inputs[0], inputs[1], inputs[2]]) [], b: pointer([inputs[3], inputs[4], inputs[5]]) [];
        plain ricemath_orbit::vector::sub, rm_orbit_sub, rm_orbit_sub_f32, Vector; a: pointer([inputs[0], inputs[1], inputs[2]]) [], b: pointer([inputs[3], inputs[4], inputs[5]]) [];
        plain ricemath_orbit::vector::cross, rm_orbit_cross, rm_orbit_cross_f32, Vector; a: pointer([inputs[0], inputs[1], inputs[2]]) [], b: pointer([inputs[3], inputs[4], inputs[5]]) [];
        plain ricemath_orbit::vector::dot, rm_orbit_dot, rm_orbit_dot_f32, Scalar; a: pointer([inputs[0], inputs[1], inputs[2]]) [], b: pointer([inputs[3], inputs[4], inputs[5]]) [];
        plain ricemath_orbit::vector::scale, rm_orbit_scale, rm_orbit_scale_f32, Vector; s: value(inputs[0]) [], a: pointer([inputs[1], inputs[2], inputs[3]]) [];
        plain ricemath_orbit::vector::norm, rm_orbit_norm, rm_orbit_norm_f32, Scalar; a: pointer([inputs[0], inputs[1], inputs[2]]) [];
    } };
}
    macro_rules! precision {
    ($module:ident, $t:ty, $precision:ident, $file:literal, $counts:expr, $suffix:literal, $d:ty, $v:ty, $p:ty) => {
        mod $module {
            use super::*;
            type Scalar = $t;
            type Delaunay = $d;
            type Vector = $v;
            type Pair = $p;
            fn delaunay(a: &[Scalar]) -> Delaunay {
                Delaunay { big_l: a[0], big_g: a[1], big_h: a[2], l: a[3], g: a[4], h: a[5] }
            }
            functions!($precision);
            fn all_rows() -> Vec<Row<'static>> {
                let mut all = rows(include_str!($file));
                all.extend(rows(include_str!(concat!("../../tests/data/conic_point", $suffix, ".tsv"))));
                all.extend(rows(include_str!(concat!("../../tests/data/delaunay", $suffix, ".tsv"))));
                all.extend(rows(include_str!(concat!("../../tests/data/equinoctial_longitude", $suffix, ".tsv"))));
                all.extend(rows(include_str!(concat!("../../tests/data/j2_periods", $suffix, ".tsv"))));
                all.extend(rows(include_str!(concat!("../../tests/data/j2_propagation", $suffix, ".tsv"))));
                all.extend(rows(include_str!(concat!("../../tests/data/lambert_bounds", $suffix, ".tsv"))));
                all.extend(rows(include_str!(concat!("../../tests/data/lambert_multi", $suffix, ".tsv"))));
                all.extend(rows(include_str!(concat!("../../tests/data/phasing", $suffix, ".tsv"))));
                all.extend(rows(include_str!(concat!("../../tests/data/time_of_flight", $suffix, ".tsv"))));
                let vector_args = all.iter().find(|r| r.function == "lambert" && r.error == "-").unwrap().args.clone();
                for function in ["add", "sub", "scale", "dot", "cross", "norm"] {
                    all.push(Row { function, variant: "-", args: vector_args.clone(), error: "-", direction: None, revs: "0", branch: "0" });
                }
                all
            }
            pub(super) fn supplemental_replay() {
                let rows = all_rows();
                let mut names = BTreeSet::new();
                let mut successes = BTreeSet::new();
                let mut kinds = BTreeSet::new();
                for row in &rows {
                    let a = args(row);
                    let got = run(row, &a, None, dir(row), false);
                    let expected = got.expected();
                    let kind = match row.error {
                        "-" => 0, "NoValue" => 2, "NoConvergence" => 3, _ => 1,
                    };
                    assert_eq!(rm_orbit_error_kind(got.code), kind, "{} {}", row.function, row.error);
                    if kind == 1 {
                        assert_eq!(expected.field, text(row.error.strip_prefix("InvalidInput:").unwrap_or(row.error)), "{}", row.function);
                    }
                    assert!(got.matches(&expected, false), "{} {} {:?}", row.function, row.variant, row.args);
                    assert!(run(row, &a, None, dir(row), true).matches(&expected, true), "{} null detail", row.function);
                    names.insert(row.function);
                    if got.code == 0 { successes.insert(row.function); }
                    kinds.insert(rm_orbit_error_kind(got.code));
                }
                assert_eq!(names.len(), 55);
                assert_eq!(successes, names, "each operation needs a successful witnessed call");
                assert_eq!(kinds, BTreeSet::from([0, 1, 2]), "witnessed fixture error categories");
                println!("{}: {} complete replay rows; {} successful operations", stringify!($module), rows.len(), successes.len());
            }
            pub(super) fn convergence_witness() {
                let mean = Scalar::MAX.to_string();
                let e = (Scalar::ONE + Scalar::EPSILON).to_string();
                let row = Row { function: "hyperbolic_from_mean", variant: "-", args: vec![&mean, &e], error: "NoConvergence", direction: None, revs: "0", branch: "0" };
                let a = args(&row);
                let got = run(&row, &a, None, 0, false);
                assert!(matches!(got.core, Err(Error::NoConvergence { .. })), "{:?}", got.core);
                assert_eq!(got.code, RM_ORBIT_NO_CONVERGENCE);
                assert!(got.matches(&detail(3, "", "Kepler's equation: the step limit was reached"), false));
                assert!(run(&row, &a, None, 0, true).matches(&got.expected(), true));
            }
            pub(super) fn concurrent_replay() {
                let rows = all_rows();
                let mut seen = BTreeSet::new();
                let probes: Vec<_> = rows.iter().filter(|r| seen.insert((r.function, r.error))).collect();
                std::thread::scope(|scope| {
                    for _ in 0..4 {
                        let probes = &probes;
                        scope.spawn(move || {
                            for _ in 0..2 {
                                for row in probes {
                                    let a = args(row);
                                    let serial = run(row, &a, None, dir(row), false);
                                    assert!(serial.matches(&serial.expected(), false), "{} {}", row.function, row.error);
                                    assert!(run(row, &a, None, dir(row), true).matches(&serial.expected(), true));
                                }
                            }
                        });
                    }
                });
            }
            fn args(row: &Row<'_>) -> Vec<Scalar> {
                row.args.iter().map(|s| {
                    s.parse::<f64>().unwrap();
                    s.parse::<Scalar>().unwrap()
                }).collect()
            }
            fn dir(row: &Row<'_>) -> i32 {
                if row.direction == Some("retrograde") || row.variant.starts_with("retrograde/") { RM_ORBIT_DIRECTION_RETROGRADE } else { RM_ORBIT_DIRECTION_PROGRADE }
            }
            pub(super) fn replay() {
                let start = std::time::Instant::now();
                let rows = rows(include_str!($file));
                let mut failures = Vec::new();
                let mut errors = 0;
                let mut names = BTreeSet::new();
                for row in &rows {
                    names.insert(row.function);
                    let a = args(row);
                    let got = run(row, &a, None, dir(row), false);
                    let expected = got.expected();
                    errors += usize::from(got.code != 0);
                    let kind = if row.error.starts_with("InvalidInput:") { 1 } else if row.error == "NoValue" { 2 } else { 0 };
                    let mut ok = got.matches(&expected, false) && rm_orbit_error_kind(got.code) == kind;
                    if let Some(name) = row.error.strip_prefix("InvalidInput:") {
                        ok &= matches!(&got.core, Err(Error::InvalidInput { name: actual, .. }) if *actual == name);
                    }
                    if expected.code != 0 {
                        ok &= run(row, &a, None, dir(row), true).matches(&expected, true);
                    }
                    if !ok { failures.push(format!("{} {} {} {:?}: code {} expected {}", $file, row.function, row.variant, row.args, got.code, expected.code)); }
                }
                println!("{}: {} rows, {} errors, {} functions, {:.6} seconds", $file, rows.len(), errors, names.len(), start.elapsed().as_secs_f64());
                assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.into_iter().take(20).collect::<Vec<_>>().join("\n"));
                assert_eq!((rows.len(), errors, names.len()), $counts);
            }
            pub(super) fn input_checks() {
                let start = std::time::Instant::now();
                let rows = all_rows();
                let mut seen = BTreeSet::new();
                for row in rows.iter().filter(|r| r.error == "-") {
                    if !seen.insert(row.function) { continue; }
                    let a = args(row);
                    let valid = run(row, &a, None, dir(row), false);
                    assert!(valid.core.is_ok(), "{} first valid row", row.function);
                    for (i, &(field, position)) in valid.fields.iter().enumerate() {
                        if matches!(field, "direction" | "right_branch" | "revs") { continue; }
                        for bad in [Scalar::NAN, Scalar::INFINITY, Scalar::NEG_INFINITY] {
                            let mut a = a.clone();
                            a[i] = bad;
                            let got = run(row, &a, None, dir(row), false);
                            let expected = got.expected();
                            assert_eq!(expected.code, 1 + offset(position), "{} {field}", row.function);
                            assert_eq!(expected.field, text(field));
                            assert!(got.matches(&expected, false), "{} {field} {bad:?}", row.function);
                            assert!(run(row, &a, None, dir(row), true).matches(&expected, true));
                        }
                    }
                    for &(field, position) in &valid.pointers {
                        let got = run(row, &a, Some(position), dir(row), false);
                        let expected = detail(4 + offset(position), field, "the pointer is null");
                        assert!(got.matches(&expected, false), "{} null {field}", row.function);
                        assert!(run(row, &a, Some(position), dir(row), true).matches(&expected, true));
                    }
                    if row.function == "lambert_multi" {
                        for bad in ["-1", "2", "2147483647", "-2147483648"] {
                            let mut row = row.clone();
                            row.branch = bad;
                            let expected = detail(1793, "right_branch", "must be 0 (left) or 1 (right)");
                            let got = run(&row, &a, None, dir(&row), false);
                            assert!(got.matches(&expected, false), "branch {bad}: {:?}", got.detail);
                            assert!(run(&row, &a, None, dir(&row), true).matches(&expected, true));
                        }
                    }
                    if row.function.starts_with("lambert") && valid.fields.iter().any(|(f, _)| *f == "direction") {
                        for bad in [-1, 2] {
                            let got = run(row, &a, None, bad, false);
                            let position = valid.fields.iter().find(|(f, _)| *f == "direction").unwrap().1;
                            assert!(got.matches(&detail(1 + offset(position), "direction", "must be 0 (prograde) or 1 (retrograde)"), false));
                        }
                    }
                }
                assert_eq!(seen.len(), 55);
                println!("{}: input checks {:.6} seconds", $file, start.elapsed().as_secs_f64());
            }
        }
    };
}
    #[rustfmt::skip]
    precision!(f64_checks, f64, wide, "../../tests/fixtures/values.tsv", (2791, 405, 28), "", RmOrbitDelaunay, RmOrbitVector, RmOrbitPair);
    #[rustfmt::skip]
    precision!(f32_checks, f32, narrow, "../../tests/fixtures/values_f32.tsv", (2776, 706, 28), "_f32", RmOrbitDelaunayF32, RmOrbitVectorF32, RmOrbitPairF32);
    /// Given finite extreme hyperbolic inputs, when the iteration budget is exhausted, then convergence details and untouched output cross the ABI.
    #[test]
    fn no_convergence_witness() {
        f64_checks::convergence_witness();
        f32_checks::convergence_witness();
    }
    /// Given status words, when queried, then C names and version match the header and core.
    #[test]
    fn metadata() {
        for (kind, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"no_convergence"),
            (4, c"null_pointer"),
            (5, c"panic"),
            (6, c"unknown_error"),
            (99, c"unknown"),
        ] {
            for position in [0, 1, 7, 255] {
                let code = kind + 256 * position;
                assert_eq!(rm_orbit_error_kind(code), kind);
                // SAFETY: metadata exports return static NUL-terminated strings.
                let actual = unsafe { CStr::from_ptr(rm_orbit_error_kind_name(code)) };
                assert_eq!(actual, name);
            }
        }
        // SAFETY: version is a static NUL-terminated string.
        let version = unsafe { CStr::from_ptr(rm_orbit_version()) };
        assert_eq!(version.to_bytes(), ricemath_orbit::VERSION.as_bytes());
    }
    /// Given generated inputs, when both ABI dispatchers run, then all 55 operations match every core result bit.
    #[test]
    fn all_operations_replay() {
        f64_checks::supplemental_replay();
        f32_checks::supplemental_replay();
    }
    /// Given concurrent calls, when each caller owns its outputs and details, then calls match core with optional details.
    #[test]
    fn concurrent_replay() {
        f64_checks::concurrent_replay();
        f32_checks::concurrent_replay();
    }
    #[test]
    fn replay() {
        f64_checks::replay();
        f32_checks::replay();
    }
    #[test]
    fn input_checks() {
        f64_checks::input_checks();
        f32_checks::input_checks();
    }
    /// Given one multi-revolution geometry, when `lambert_multi` runs with branch 0 and 1 in
    /// f64 and f32, then each C result has the core bits and the two branches differ.
    #[test]
    fn lambert_multi_branches_both_precisions() {
        let (r1, r2) = ([7000.0, 0.0, 0.0], [0.0, 8000.0, 0.0]);
        let (tof, mu) = (20_000.0, 398_600.441_8);
        let mut wide = Vec::new();
        for (code, right) in [(0, false), (1, true)] {
            let core = ricemath_orbit::lambert::lambert_multi(
                r1,
                r2,
                tof,
                mu,
                ricemath_orbit::Direction::Prograde,
                1,
                right,
            )
            .expect("core f64");
            let mut out = RmOrbitLambert {
                v1: [123.0; 3],
                v2: [123.0; 3],
            };
            // SAFETY: inputs and output point to live, aligned, disjoint locals; detail is null.
            let status = unsafe {
                rm_orbit_lambert_multi(
                    &raw const r1,
                    &raw const r2,
                    tof,
                    mu,
                    0,
                    1,
                    code,
                    &raw mut out,
                    ptr::null_mut(),
                )
            };
            assert_eq!(status, RM_ORBIT_OK);
            assert_eq!(out.v1.map(f64::to_bits), core.v1.map(f64::to_bits));
            assert_eq!(out.v2.map(f64::to_bits), core.v2.map(f64::to_bits));
            wide.push(out.v1.map(f64::to_bits));
        }
        assert_ne!(wide[0], wide[1], "f64 branches must differ");
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the f32 case narrows the same f64 inputs"
        )]
        let (n1, n2, ntof, nmu) = (
            r1.map(|x: f64| x as f32),
            r2.map(|x: f64| x as f32),
            tof as f32,
            mu as f32,
        );
        let mut narrow = Vec::new();
        for (code, right) in [(0, false), (1, true)] {
            let core = ricemath_orbit::lambert::lambert_multi(
                n1,
                n2,
                ntof,
                nmu,
                ricemath_orbit::Direction::Prograde,
                1,
                right,
            )
            .expect("core f32");
            let mut out = RmOrbitLambert {
                v1: [123.0_f32; 3],
                v2: [123.0_f32; 3],
            };
            // SAFETY: inputs and output point to live, aligned, disjoint locals; detail is null.
            let status = unsafe {
                rm_orbit_lambert_multi_f32(
                    &raw const n1,
                    &raw const n2,
                    ntof,
                    nmu,
                    0,
                    1,
                    code,
                    &raw mut out,
                    ptr::null_mut(),
                )
            };
            assert_eq!(status, RM_ORBIT_OK);
            assert_eq!(out.v1.map(f32::to_bits), core.v1.map(f32::to_bits));
            assert_eq!(out.v2.map(f32::to_bits), core.v2.map(f32::to_bits));
            narrow.push(out.v1.map(f32::to_bits));
        }
        assert_ne!(narrow[0], narrow[1], "f32 branches must differ");
        for bad in [2, -1] {
            let mut out = RmOrbitLambert {
                v1: [0.0_f32; 3],
                v2: [0.0_f32; 3],
            };
            // SAFETY: as above.
            let status = unsafe {
                rm_orbit_lambert_multi_f32(
                    &raw const n1,
                    &raw const n2,
                    ntof,
                    nmu,
                    0,
                    1,
                    bad,
                    &raw mut out,
                    ptr::null_mut(),
                )
            };
            assert_eq!(status & 255, RM_ORBIT_INVALID_INPUT);
        }
    }
}
