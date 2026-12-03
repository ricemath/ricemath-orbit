# C API

`capi/` is a thin layer over the Rust crate `ricemath-orbit`. It has no formulas
of its own: each successful result has the bits of the corresponding Rust result,
for the same inputs and float type. It stores no state and allocates nothing.
The C library is not published. Unsafe code is confined to its C boundary;
the core Rust crate forbids unsafe code.

## Build and link

Run commands from the repository root. Build the static and shared libraries:

```sh
cargo build --release -p ricemath-orbit-capi
```

On Linux, compile a C99 program against the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_orbit_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set the library search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_orbit_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller with the `thumbv7em-none-eabihf` target installed:

```sh
cargo rustc --release -p ricemath-orbit-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

This produces `target/thumbv7em-none-eabihf/release/libricemath_orbit_capi.a`.
The `no_std` static library includes a panic handler that loops. Firmware links
one Rust static library and supplies its platform startup and linker configuration.

The public header is [capi/include/ricemath_orbit.h](../capi/include/ricemath_orbit.h).
It supports C99 and C++. Generate it from the Rust C declarations with:

```sh
python3 -I tools/gen_capi.py
```

The gate checks that the committed header equals the generated header.

## Names, arguments and units

`rm_orbit_<function>` uses `double` (`f64`); `rm_orbit_<function>_f32` uses
`float` (`f32`), including the corresponding struct fields. There are 36
mathematical functions in each precision. Arguments follow the Rust function's
order. A `State`, `Classical` or `Equinoctial` input is a pointer to a `const`
struct. Lambert's `r1` and `r2` point to three values each; `direction` is an
`int32_t` code. The final arguments are `out`, then `detail`.
All mathematical calls return an `int32_t` status; their value is written to `out`.
The three status/version helpers described below have no `out` or `detail`.

Use one length unit `L` and one time unit `t` throughout: `mu` is in `L^3/t^2`,
velocities are in `L/t`, and angles are in radians. No units are converted.
For example, km and s require `mu` in km³/s². Hyperbolic and parabolic mean
anomalies are dimensionless; elliptic mean and eccentric anomalies are radians.
Hyperbolic anomaly is dimensionless.

The seven value structs below have the listed fields in declaration order.
Their `_f32` variants replace each `double` with `float`; arrays have three
components. All are plain C structs with no owned memory.

| C type (double variant) | Fields and units |
|---|---|
| `rm_orbit_state` | `r[3]`: position (`L`); `v[3]`: velocity (`L/t`) |
| `rm_orbit_classical` | `p`: semi-latus rectum (`L`); `e`: eccentricity (dimensionless); `i`, `raan`, `argp`, `nu`: inclination, node longitude, periapsis argument, true anomaly (rad) |
| `rm_orbit_equinoctial` | `p` (`L`); `f`, `g`: eccentricity components (dimensionless); `h`, `k`: inclination components (dimensionless); `l`: true longitude (rad) |
| `rm_orbit_lambert_result` | `v1[3]`, `v2[3]`: endpoint velocities (`L/t`) |
| `rm_orbit_hohmann_result` | `dv1`, `dv2`: signed burns (`L/t`); `tof`: transfer time (`t`) |
| `rm_orbit_bielliptic_result` | `dv1`, `dv2`, `dv3`: signed burns (`L/t`); `tof`: total transfer time (`t`) |
| `rm_orbit_j2_rates_result` | `raan_dot`, `argp_dot`, `mean_anomaly_dot`: secular angular rates (rad/t), including mean motion in the last field |

`out` may equal an input struct of the same type, for example propagating a
state in place. Inputs are copied before the output write.

| Direction constant | `int32_t` value |
|---|---|
| `RM_ORBIT_DIRECTION_PROGRADE` | 0 |
| `RM_ORBIT_DIRECTION_RETROGRADE` | 1 |

Other direction values give `invalid_input` for the `direction` argument.

The table omits the common `rm_orbit_` prefix, optional `_f32` suffix, and final
`out, detail` arguments. `1` means dimensionless; struct units are given above.
`M` in `true_from_mean` uses radians for an ellipse and is dimensionless otherwise.
The underlying domains and angular conventions are those of [the Rust API](../README.md).

| Module | Function | Inputs in C order (units) | Result (units) |
|---|---|---|---|
| anomaly | `true_from_eccentric` | `eccentric_anomaly` (rad), `e` (1) | true anomaly (rad) |
| anomaly | `eccentric_from_true` | `true_anomaly` (rad), `e` (1) | eccentric anomaly (rad) |
| anomaly | `mean_from_eccentric` | `eccentric_anomaly` (rad), `e` (1) | elliptic mean anomaly (rad) |
| anomaly | `true_from_hyperbolic` | `hyperbolic_anomaly` (1), `e` (1) | true anomaly (rad) |
| anomaly | `hyperbolic_from_true` | `true_anomaly` (rad), `e` (1) | hyperbolic anomaly (1) |
| anomaly | `mean_from_hyperbolic` | `hyperbolic_anomaly` (1), `e` (1) | hyperbolic mean anomaly (1) |
| stumpff | `stumpff_c2` | `psi` (1) | c2 (1) |
| stumpff | `stumpff_c3` | `psi` (1) | c3 (1) |
| kepler | `eccentric_from_mean` | `mean_anomaly` (rad), `e` (1) | eccentric anomaly (rad) |
| kepler | `hyperbolic_from_mean` | `mean_anomaly` (1), `e` (1) | hyperbolic anomaly (1) |
| kepler | `true_from_parabolic_mean` | `mean_anomaly` (1) | true anomaly (rad) |
| kepler | `parabolic_mean_from_true` | `true_anomaly` (rad) | parabolic mean anomaly (1) |
| kepler | `true_from_mean` | `mean_anomaly` (M), `e` (1) | true anomaly (rad) |
| propagate | `universal_anomaly` | `r0` (L), `rv0` (L²/t), `alpha` (1/L), `dt` (t), `mu` (L³/t²) | chi (sqrt(L)) |
| propagate | `propagate` | `state` (state pointer), `dt` (t), `mu` (L³/t²) | state |
| classical | `classical_to_state` | `elements` (classical pointer), `mu` (L³/t²) | state |
| classical | `state_to_classical` | `state` (state pointer), `mu` (L³/t²) | classical |
| equinoctial | `equinoctial_to_state` | `elements` (equinoctial pointer), `mu` (L³/t²) | state |
| equinoctial | `state_to_equinoctial` | `state` (state pointer), `mu` (L³/t²) | equinoctial |
| equinoctial | `classical_to_equinoctial` | `elements` (classical pointer) | equinoctial |
| equinoctial | `equinoctial_to_classical` | `elements` (equinoctial pointer) | classical |
| lambert | `lambert` | `r1`, `r2` (pointers, L), `tof` (t), `mu` (L³/t²), `direction` (code) | Lambert velocities (L/t) |
| maneuver | `hohmann` | `r1`, `r2` (L), `mu` (L³/t²) | Hohmann burns (L/t), time (t) |
| maneuver | `bielliptic` | `r1`, `rb`, `r2` (L), `mu` (L³/t²) | bi-elliptic burns (L/t), time (t) |
| maneuver | `plane_change` | `v` (L/t), `angle` (rad) | delta-v magnitude (L/t) |
| maneuver | `combined_plane_change` | `v1`, `v2` (L/t), `angle` (rad) | delta-v magnitude (L/t) |
| j2 | `j2_rates` | `a` (L), `e` (1), `i` (rad), `mu` (L³/t²), `j2` (1), `r_eq` (L) | J2 rates (rad/t) |
| j2 | `sun_synchronous_inclination` | `a` (L), `e` (1), `raan_dot` (rad/t), `mu` (L³/t²), `j2` (1), `r_eq` (L) | inclination (rad) |

| j2 | `nodal_period` | `a, e, i, mu, j2, r_eq` (L, t, radians; mu in L³/t²; revs is uint32_t) | time (t) |
| j2 | `apsidal_period` | `a, e, i, mu, j2, r_eq` (L, t, radians; mu in L³/t²; revs is uint32_t) | time (t) |
| j2 | `sun_synchronous_semi_major_axis` | `e, i, raan_dot, mu, j2, r_eq` (L, t, radians; mu in L³/t²; revs is uint32_t) | length (L) |
| kepler | `time_of_flight` | `p, e, nu1, nu2, mu` (L, t, radians; mu in L³/t²; revs is uint32_t) | time (t) |
| kepler | `true_at_time` | `p, e, nu0, dt, mu` (L, t, radians; mu in L³/t²; revs is uint32_t) | angle (rad) |
| maneuver | `departure_delta_v` | `r, v_inf, mu` (L, t, radians; mu in L³/t²; revs is uint32_t) | speed (L/t) |
| maneuver | `rendezvous_phase_angle` | `r1, r2, mu` (L, t, radians; mu in L³/t²; revs is uint32_t) | angle (rad) |
| maneuver | `phasing` | `r, phase, revs, mu` (L, t, radians; mu in L³/t²; revs is uint32_t) | Hohmann burns and time |

For `universal_anomaly`, `r0` is the initial radius, `rv0` is the initial
position dot velocity, and `alpha = 2/r0 - v²/mu` is the reciprocal semi-major axis.

## Status codes and binding stability

Zero means success. Otherwise the code is `kind + 256 * (position + 1)` when
an argument is identified, or `kind` alone when none is identified. Positions
start at zero in the C signature. A field of an input struct counts as the
position of that struct argument. For an encoded position, `code / 256 - 1`
recovers it; do not interpret that expression for a kind-only code.

| Kind | Constant | Name |
|---|---|---|
| 0 | `RM_ORBIT_OK` | `ok` |
| 1 | `RM_ORBIT_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_ORBIT_NO_VALUE` | `no_value` |
| 3 | `RM_ORBIT_NO_CONVERGENCE` | `no_convergence` |
| 4 | `RM_ORBIT_NULL_POINTER` | `null_pointer` |
| 5 | `RM_ORBIT_PANIC` | `panic` |
| 6 | `RM_ORBIT_UNKNOWN_ERROR` | `unknown_error` |

`rm_orbit_error_kind(code)` returns the low byte (`code & 255`).
`rm_orbit_error_kind_name(code)` accepts the complete code and returns the name
above, or `unknown` for an unrecognized kind. `rm_orbit_version()` returns the
core version string. The returned strings have static lifetime, end in a zero
byte, and must never be freed or modified.

These status codes and kind names are stable for bindings, including .NET,
Java, Perl and Ada. Callers can use the integer status without requesting details.

## Caller-owned error details

Every mathematical call accepts `rm_orbit_error_detail *detail` as its last
argument. `rm_orbit_error_kind`, `rm_orbit_error_kind_name` and
`rm_orbit_version` have no detail argument. The same detail type serves both
precisions. Its size is 208 bytes, with this layout:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the return code. `set` holds validity bits for numeric fields:

| Bit constant | Value | Valid field |
|---|---|---|
| `RM_ORBIT_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_ORBIT_DETAIL_FOUND` | 2 | `found` |
| `RM_ORBIT_DETAIL_INDEX` | 4 | `index` |
| `RM_ORBIT_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_ORBIT_DETAIL_FOUND_VALUE` | 16 | `found_value` |

This version always writes `set = 0`: no numeric detail field is valid, and
those fields contain zero. `field` is the core input name, including a field
of an input struct (for example `p`); the status code identifies the C argument.
It is empty when no field applies. `reason` carries the core reason, or is empty
when the core has none. Both strings are UTF-8, end with a zero byte and have
zero-filled trailing bytes; truncation preserves a UTF-8 character boundary.
The whole detail struct is zero on success, even if it previously held an error.

A null `detail` is allowed and never produces a `null_pointer` code. Otherwise
it must point to aligned, writable storage for one struct and must not overlap
any other argument, including `out`. `out` may still equal an input struct of
the same type. Use a separate detail struct for each call in progress: never
share one between concurrent threads or tasks. The library stores no error state.

## Output, pointers, panics and threads

A successful call writes `out` once; errors leave it untouched. The call checks
required pointers for null, invokes the core, writes output on success, writes
details, then returns the status. Null `out` is checked before input evaluation;
a null required input or output gives `null_pointer` with its argument position.
A non-null pointer must be valid and aligned for its type, and Lambert arrays
must each have three readable values. The library cannot validate arbitrary
addresses or detect overlap; callers must satisfy the pointer contract.

With the default `std` feature, an unwinding core panic is caught and reported
as `panic`, leaving output untouched and writing details. Aborting panics cannot
be caught. The `no_std` microcontroller panic handler loops instead of returning.
Normal invalid inputs return status codes.

Concurrent calls are allowed: the library has no shared mutable state. Each
call needs its own output and detail storage, or externally synchronized access;
read-only inputs may be shared.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
It uses km and s with `mu = 398600.4418`, then a normalized Lambert transfer
with `mu = 1`. It also demonstrates a caller-owned detail struct for an invalid
eccentricity. Build and run it using the commands above with `prog.c` replaced
by `capi/examples/example.c`. The gate compiles it against both the static and
shared libraries and compares each output with this block.

<!-- expected output of capi/examples/example.c -->
```text
true_from_mean: 1.5937661331096
true_from_mean_f32: 1.59377
classical_to_state r: -5818.76144880401 -1323.08041215003 2284.33956674775
classical_to_state v: 0.533606787263951 -7.84531023708158 -2.56098622488421
propagate r: -4042.75364585115 -5293.92412003692 295.844913975469
propagate v: 5.03236900534016 -4.87663001958897 -3.75279597115437
hohmann: 2.3367957823862 1.43393145091793 19178.154205709
lambert v1: -0.509776860526508 1.2868613523315 0
lambert v2: -1.2868613523315 0.509776860526508 0
eccentric_from_true error: code=513 kind=1 name=invalid_input position=1 field=e
```
