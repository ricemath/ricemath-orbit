# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-orbit-wasm`, not published) builds the core as a
WebAssembly module with a plain C ABI. It has no import and no `wasm-bindgen`. It uses the error
codes and the detail record of the C library `capi/` (see `c-api.md`).

## Status

| Part | Content | State |
|------|---------|-------|
| 1 | Crate, call exports, calls of `anomaly`, `j2`, `kepler`, `maneuver` (part) and `stumpff` | done |
| 2 | The other calls | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate step: types check and fixture replay | done |
| 5 | This document in full, and the example | done |

## Install from npm

```sh
npm install @ricemath/orbit
```

Use Node 22 or later. The package is an ES module only. The npm page is https://www.npmjs.com/package/@ricemath/orbit.
The source is https://github.com/ricemath/ricemath-orbit.

## Build from source

From the repository root, the owner first installs the target if needed:

```sh
rustup target add wasm32-unknown-unknown
```

Build with the existing Cargo dependencies, without network access:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-orbit-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm`.

## Use from Node

Use Node 22 or later. Import `load` from `wasm/js/orbit.js` and pass the module bytes
from `readFileSync`, as in [the example](../wasm/js/example.mjs). From the repository root:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm
```

Use the returned `f64` or `f32` object to call named members. Catch `OrbitError` to read
`status`, `code`, `input` and `reason`. In a browser, supply an `ArrayBuffer` or typed array
to `load`, or call `load()` with no argument to fetch `orbit.wasm` next to `orbit.js`.

## npm package

`wasm/js` is the npm package `@ricemath/orbit` (`npm install @ricemath/orbit`). `load()` with no
argument loads the `orbit.wasm` file packaged next to `orbit.js` (Node: `node:fs`; browser: `fetch`).
`bash wasm/build-npm.sh` builds the module and copies it, `LICENSE-MIT`, `LICENSE-APACHE` and
`NOTICE` into `wasm/js/`; these copies are git-ignored. `node --test wasm/tests/package.mjs` packs,
installs and loads the package. The workflow `.github/workflows/npm.yml` publishes on a tag
`npm-v*` with npm trusted publishing (OIDC, no token secret).

## Rules

- Use one module instance per thread. Calls in an instance share mutable argument, result
  and error storage; complete each call before the next. Returned JavaScript values are copies.
- The WebAssembly import list is empty: no WASI, host math functions or other imports are needed.
  The wrapper exports `load`, `OrbitError` and `STATUS`.
- The `f32` members round floating inputs inside the module and widen results to JavaScript
  numbers. Counts and selectors are validated before rounding.
- The argument list limit is 16,777,216 values. An oversized list gives `bad_call` (status 100).
  Memory allocation is also subject to the runtime's available memory.
- A module panic traps as `WebAssembly.RuntimeError`; it is not an `OrbitError`.
- The npm package `@ricemath/orbit` has no private flag. Do not publish it by hand; the workflow publishes it.
- Use consistent length and time units and angles in radians, as for the Rust and C APIs.

## Module ABI

All lists hold `f64`. An address is a 32-bit offset in the linear memory of the module.
The `_f32` form rounds each float argument to `f32` before the call; the result is widened to `f64`.

### Exports

| Export | Meaning |
|--------|---------|
| `rm_orbit_wasm_args(count) -> u32` | Set the argument list to `count` zeroed values; return its address (0 when `count` is above 16777216). |
| `rm_orbit_wasm_call(function) -> i32` | Call function number `function` with `f64`; return the status. |
| `rm_orbit_wasm_call_f32(function) -> i32` | The same with each float argument rounded to `f32`. |
| `rm_orbit_wasm_result_ptr() -> u32` | Address of the result list. |
| `rm_orbit_wasm_result_len() -> u32` | Number of result values; 0 after any error. |
| `rm_orbit_wasm_error_ptr() -> u32` | Address of the detail record of the last call. |
| `rm_orbit_wasm_function_count() -> u32` | Number of functions (55). |
| `rm_orbit_wasm_function_name(function) -> u32` | Address of a NUL-terminated name; 0 for an unknown number. |
| `rm_orbit_wasm_status_name(status) -> u32` | Address of a NUL-terminated status name. |
| `rm_orbit_wasm_version() -> u32` | Address of the NUL-terminated version of the core. |

### Call order

1. Call `rm_orbit_wasm_args(n)` and write the `n` arguments at the returned address.
   Call it again after any call that grew the memory: an address is valid until the next `args` call.
2. Call `rm_orbit_wasm_call(function)` or `rm_orbit_wasm_call_f32(function)`.
3. If the status is 0, read `rm_orbit_wasm_result_len()` values at `rm_orbit_wasm_result_ptr()`.
   Otherwise read the record at `rm_orbit_wasm_error_ptr()`.

The state is one per thread. A call clears the result list first.

### Record layout

The detail record is `RmOrbitErrorDetail` of `capi/` (`repr(C)`, wasm32): `code` i32 at 0, `set` u32
at 4, `expected` u64 at 8, `found` u64 at 16, `index` u64 at 24, `expected_value` f64 at 32,
`found_value` f64 at 40, `field` 32 bytes at 48, `reason` 128 bytes at 80; size 208. Text is UTF-8
with a trailing NUL. For a bad call (status 100) `field` is empty and `reason` names the cause.

### Status codes

| Status | Name | Meaning |
|--------|------|---------|
| 0 | `ok` | Success. |
| 1 to 6 | `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `panic`, `unknown_error` | Core error; the C code. For `invalid_input` the code is 1 + 256 * (argument position + 1) for a named argument. |
| 100 | `bad_call` | Wrong argument count, unknown function number, a list above 16777216 values. |

### Function numbers

Numbers 0 to 27 follow the order of the C exports in `capi/src/lib.rs`. Numbers 28 to 54 are the
core functions that have no C export yet, in the module order of `src/lib.rs`; a later C row adds
the missing C exports at the end in the same order. Result fields come in field order.
A count argument (`revs`) is a whole number of `u32`. Each vector occupies three values,
and each record is flattened in the field order shown below. `direction` is 0 for prograde
or 1 for retrograde. `right_branch` is 0 for false or 1 for true. These selectors are
validated before float rounding; an invalid direction gives a C input error, and an
invalid count or branch flag gives status 100.

| No. | Function | Arguments | Result |
|-----|----------|-----------|--------|
| 0 | `true_from_eccentric` | eccentric_anomaly, e | value |
| 1 | `eccentric_from_true` | true_anomaly, e | value |
| 2 | `mean_from_eccentric` | eccentric_anomaly, e | value |
| 3 | `true_from_hyperbolic` | hyperbolic_anomaly, e | value |
| 4 | `hyperbolic_from_true` | true_anomaly, e | value |
| 5 | `mean_from_hyperbolic` | hyperbolic_anomaly, e | value |
| 6 | `eccentric_from_mean` | mean_anomaly, e | value |
| 7 | `hyperbolic_from_mean` | mean_anomaly, e | value |
| 8 | `true_from_parabolic_mean` | mean_anomaly | value |
| 9 | `parabolic_mean_from_true` | true_anomaly | value |
| 10 | `true_from_mean` | mean_anomaly, e | value |
| 11 | `stumpff_c2` | psi | value |
| 12 | `stumpff_c3` | psi | value |
| 13 | `classical_to_state` | elements (p, e, i, raan, argp, nu), mu | r (x, y, z), v (x, y, z) |
| 14 | `state_to_classical` | state (r, v), mu | p, e, i, raan, argp, nu |
| 15 | `equinoctial_to_state` | elements (p, f, g, h, k, l), mu | r, v |
| 16 | `state_to_equinoctial` | state (r, v), mu | p, f, g, h, k, l |
| 17 | `classical_to_equinoctial` | elements (p, e, i, raan, argp, nu) | p, f, g, h, k, l |
| 18 | `equinoctial_to_classical` | elements (p, f, g, h, k, l) | p, e, i, raan, argp, nu |
| 19 | `propagate` | state (r, v), dt, mu | r, v |
| 20 | `j2_rates` | a, e, i, mu, j2, r_eq | raan_dot, argp_dot, mean_anomaly_dot |
| 21 | `hohmann` | r1, r2, mu | dv1, dv2, tof |
| 22 | `bielliptic` | r1, rb, r2, mu | dv1, dv2, dv3, tof |
| 23 | `plane_change` | v, angle | value |
| 24 | `combined_plane_change` | v1, v2, angle | value |
| 25 | `universal_anomaly` | r0, rv0, alpha, dt, mu | value |
| 26 | `sun_synchronous_inclination` | a, e, raan_dot, mu, j2, r_eq | value |
| 27 | `lambert` | r1, r2, tof, mu, direction | v1, v2 |
| 28 | `classical_to_delaunay` | elements (p, e, i, raan, argp, nu), mu | big_l, big_g, big_h, l, g, h |
| 29 | `delaunay_to_classical` | d (big_l, big_g, big_h, l, g, h), mu | p, e, i, raan, argp, nu |
| 30 | `flight_path_angle` | e, nu | value |
| 31 | `radius_at_true` | p, e, nu | value |
| 32 | `speed_at_true` | p, e, nu, mu | value |
| 33 | `true_at_radius` | p, e, r | value |
| 34 | `mean_longitude_from_true` | f, g, true_longitude | value |
| 35 | `eccentric_longitude_from_mean` | f, g, mean_longitude | value |
| 36 | `true_longitude_from_mean` | f, g, mean_longitude | value |
| 37 | `nodal_period` | a, e, i, mu, j2, r_eq | value |
| 38 | `apsidal_period` | a, e, i, mu, j2, r_eq | value |
| 39 | `sun_synchronous_semi_major_axis` | e, i, raan_dot, mu, j2, r_eq | value |
| 40 | `time_of_flight` | p, e, nu1, nu2, mu | value |
| 41 | `true_at_time` | p, e, nu0, dt, mu | value |
| 42 | `lambert_multi` | r1, r2, tof, mu, direction, revs, right_branch | v1, v2 |
| 43 | `lambert_min_energy` | r1, r2, mu, direction | semi_major_axis, tof |
| 44 | `lambert_parabolic_time` | r1, r2, mu, direction | value |
| 45 | `departure_delta_v` | r, v_inf, mu | value |
| 46 | `phasing` | r, phase, revs, mu | dv1, dv2, tof |
| 47 | `rendezvous_phase_angle` | r1, r2, mu | value |
| 48 | `propagate_j2_secular` | elements (p, e, i, raan, argp, nu), dt, mu, j2, r_eq | p, e, i, raan, argp, nu |
| 49 | `add` | a, b | x, y, z |
| 50 | `sub` | a, b | x, y, z |
| 51 | `scale` | s, a | x, y, z |
| 52 | `dot` | a, b | value |
| 53 | `cross` | a, b | x, y, z |
| 54 | `norm` | a | value |
| 62 | `cr3bp_mass_ratio` | m1, m2 | value or fields |
| 63 | `cr3bp_acceleration` | r (x, y, z), v (x, y, z), m | value or fields |
| 64 | `jacobi_constant` | r (x, y, z), v (x, y, z), m | value or fields |
| 65 | `lagrange_points` | m | value or fields |
| 66 | `cr3bp_angular_rate` | mu_total, a | value or fields |
| 67 | `cr3bp_to_si` | state (r, v), a, n | value or fields |
| 68 | `cr3bp_from_si` | state (r, v), a, n | value or fields |
| 69 | `cr3bp_time_to_si` | t, n | value or fields |
| 70 | `cr3bp_time_from_si` | t, n | value or fields |
| 71 | `state_transition_matrix` | state (r, v), dt, mu | value or fields |
| 72 | `propagate_covariance` | state (r, v), cov (36 values, by rows), dt, mu | value or fields |
| 73 | `propagate_covariance_with_noise` | state (r, v), cov (36 values), noise (36 values), dt, mu | value or fields |

Numbers 62 to 72 follow the text functions: the Clohessy-Wiltshire and low-thrust functions of
`src/relative.rs` and `src/low_thrust.rs`. A vector occupies three values; the matrix of
number 62 is 36 values, row by row, in the state order `x, y, z, vx, vy, vz`.

| Number | Name | Arguments | Result fields |
|---|---|---|---|
| 62 | `cw_state_transition` | n, t | 36 values, row by row |
| 63 | `cw_propagate` | r0, v0, n, t | r (3), v (3) |
| 64 | `cw_two_impulse` | r0, v0, n, tof | dv1 (3), dv2 (3) |
| 65 | `hill_drift_per_orbit` | da | value |
| 66 | `hill_drift_rate` | n, da | value |
| 67 | `edelbaum_delta_v` | v0, vf, di | value |
| 68 | `edelbaum_start_yaw` | v0, vf, di | value |
| 69 | `constant_acceleration_time` | dv, a | value |
| 70 | `oberth_excess_speed` | v_inf, dv, rp, mu | value |
| 71 | `ground_track_shift` | period, omega | value |
| 72 | `repeat_ground_track_semi_major_axis` | revs, days, omega, mu | value |

## JavaScript wrapper

`wasm/js/orbit.js` is an ES module for Node 22 and browsers. It exports frozen `STATUS`
(C status kinds plus `BAD_CALL: 100`), `OrbitError`, and async `load(source)`.
`load` accepts an `ArrayBuffer`, a typed array (including a Node Buffer slice), or a
`WebAssembly.Module`; it makes no import or network request. Build the module with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-orbit-wasm --target wasm32-unknown-unknown
```

The returned object has exactly `version`, `exports` (the raw WASM exports), `functionNames`
(the frozen module name list), `f64`, and `f32`. Function numbers are looked up in that list.
Both precision objects have the members below, with positional arguments in the ABI table order.
Vectors are three-number arrays; records use Rust field names, including nested `r` and `v` vectors.
`direction` is numeric 0 or 1; `right_branch` is numeric 0 or 1, and `revs` is a whole u32.
Scalar results are numbers. Vectors, records, and their nested vectors are frozen copies.
`lambertMinEnergy` returns `{ semi_major_axis, tof }`; `phasing` returns `{ dv1, dv2, tof }`.
The wrapper only copies and labels module values; f32 rounding occurs inside the module.

| Member | Module function |
|--------|-----------------|
| `trueFromEccentric` | `true_from_eccentric` |
| `eccentricFromTrue` | `eccentric_from_true` |
| `meanFromEccentric` | `mean_from_eccentric` |
| `trueFromHyperbolic` | `true_from_hyperbolic` |
| `hyperbolicFromTrue` | `hyperbolic_from_true` |
| `meanFromHyperbolic` | `mean_from_hyperbolic` |
| `eccentricFromMean` | `eccentric_from_mean` |
| `hyperbolicFromMean` | `hyperbolic_from_mean` |
| `trueFromParabolicMean` | `true_from_parabolic_mean` |
| `parabolicMeanFromTrue` | `parabolic_mean_from_true` |
| `trueFromMean` | `true_from_mean` |
| `stumpffC2` | `stumpff_c2` |
| `stumpffC3` | `stumpff_c3` |
| `classicalToState` | `classical_to_state` |
| `stateToClassical` | `state_to_classical` |
| `equinoctialToState` | `equinoctial_to_state` |
| `stateToEquinoctial` | `state_to_equinoctial` |
| `classicalToEquinoctial` | `classical_to_equinoctial` |
| `equinoctialToClassical` | `equinoctial_to_classical` |
| `propagate` | `propagate` |
| `j2Rates` | `j2_rates` |
| `hohmann` | `hohmann` |
| `bielliptic` | `bielliptic` |
| `planeChange` | `plane_change` |
| `combinedPlaneChange` | `combined_plane_change` |
| `universalAnomaly` | `universal_anomaly` |
| `sunSynchronousInclination` | `sun_synchronous_inclination` |
| `lambert` | `lambert` |
| `classicalToDelaunay` | `classical_to_delaunay` |
| `delaunayToClassical` | `delaunay_to_classical` |
| `flightPathAngle` | `flight_path_angle` |
| `radiusAtTrue` | `radius_at_true` |
| `speedAtTrue` | `speed_at_true` |
| `trueAtRadius` | `true_at_radius` |
| `meanLongitudeFromTrue` | `mean_longitude_from_true` |
| `eccentricLongitudeFromMean` | `eccentric_longitude_from_mean` |
| `trueLongitudeFromMean` | `true_longitude_from_mean` |
| `nodalPeriod` | `nodal_period` |
| `apsidalPeriod` | `apsidal_period` |
| `sunSynchronousSemiMajorAxis` | `sun_synchronous_semi_major_axis` |
| `cr3bpMassRatio` | `cr3bp_mass_ratio` |
| `cr3bpAcceleration` | `cr3bp_acceleration` |
| `jacobiConstant` | `jacobi_constant` |
| `lagrangePoints` | `lagrange_points` |
| `cr3bpAngularRate` | `cr3bp_angular_rate` |
| `cr3bpToSi` | `cr3bp_to_si` |
| `cr3bpFromSi` | `cr3bp_from_si` |
| `cr3bpTimeToSi` | `cr3bp_time_to_si` |
| `cr3bpTimeFromSi` | `cr3bp_time_from_si` |
| `stateTransitionMatrix` | `state_transition_matrix` |
| `propagateCovariance` | `propagate_covariance` |
| `propagateCovarianceWithNoise` | `propagate_covariance_with_noise` |
| `timeOfFlight` | `time_of_flight` |
| `trueAtTime` | `true_at_time` |
| `lambertMulti` | `lambert_multi` |
| `lambertMinEnergy` | `lambert_min_energy` |
| `lambertParabolicTime` | `lambert_parabolic_time` |
| `departureDeltaV` | `departure_delta_v` |
| `phasing` | `phasing` |
| `rendezvousPhaseAngle` | `rendezvous_phase_angle` |
| `propagateJ2Secular` | `propagate_j2_secular` |
| `add` | `add` |
| `sub` | `sub` |
| `scale` | `scale` |
| `dot` | `dot` |
| `cross` | `cross` |
| `norm` | `norm` |

Each precision also has `call(name, args)`: pass a module function name and a flat numeric
argument list; receive a frozen flat result list. Unknown names throw status 100 before any
module call. The wrapper recreates memory views after exports, so memory growth is supported.
Raw exports share mutable argument/result storage; returned JavaScript copies remain valid.

`OrbitError extends Error` has `status` (the full numeric C code), `code` (the module status
name), `input` (the detail record's field), and `reason`. For example, an invalid second
argument `e` has status 513, code `invalid_input`, and input `e`. Wrapper call errors use
status 100, code `bad_call`, and an empty input. Use `status % 256` to compare C kinds.
`orbit.d.ts` declares all members and exports result types without runtime type exports. The private package has no dependencies or scripts; it is not published.

From the repository root, run this Node example (in a browser, supply bytes yourself):

```js
import { readFileSync } from 'node:fs';
import { load, OrbitError } from './wasm/js/orbit.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm'));
console.log(m.f64.stumpffC2(0), m.f64.norm([3, 4, 0])); // 0.5 5
for (const run of [() => m.f64.eccentricFromMean(0, -1), () => m.f64.call('unknown', [])]) {
  try { run(); } catch (e) {
    if (!(e instanceof OrbitError)) throw e;
    console.log(e.status, e.code, JSON.stringify(e.input));
  }
}
// 513 invalid_input "e"
// 100 bad_call ""
```

For declaration parity, compare the sorted `Functions` member names with `Object.keys(m.f64).sort()`: both have 56 members (55 functions plus `call`). The same interface describes `f32`. The gate checks both precision interfaces automatically.

## Measured numbers

Plain calls do not change: numbers in, numbers out, the same bits, the same errors. This section is for inputs that come from measurements.

The module has three more exports for this: `rm_orbit_wasm_call_u(function)`, `rm_orbit_wasm_call_f32_u(function)` and `rm_orbit_wasm_reason_ptr(k)`. The argument list holds the real inputs in plain order (for `phasing` the whole number `revs` first, then the real inputs), then their standard deviations. The result list holds, for each output, `value`, `std_dev`, a note and one gradient entry for each real input. The note is 0, `1 + 256 * (input + 1)` for a `near_limit` warning, or 2 when the output has no deviation; `rm_orbit_wasm_reason_ptr(k)` then gives the reason of output `k` as NUL-terminated text.

In the wrapper, give `{ value, stdDev }` in place of a number, under the same function name. The wrapper first tries the plain call; it looks at records only when that check fails.

```js
const plain = f64.trueFromMean(1.0, 0.1);
const r = f64.trueFromMean({ value: 1.0, stdDev: 0.01 }, { value: 0.1, stdDev: 0.002 });
// plain: 1.179469; r.value 1.179469, r.stdDev 0.011584, r.gradient [1.094108, 1.903097]
```

The inputs of this call are independent. For correlated inputs, keep the whole gradient `g`: the variance of the output is the sum of `g[i] * g[j] * u[i] * u[j] * r[i][j]` over all input pairs, with the identity matrix as the default. See `wasm/js/README.md` for the full example. A result of an earlier measured call is refused as an input, because its correlation with the other inputs would be lost.

## Tests and proof of equal bits

`tools/gate.sh` builds the release module for `wasm32-unknown-unknown` and copies it to
`target/wasm/ricemath_orbit_wasm.wasm`. This step prints `SKIPPED:` when Node or the target
is absent. It uses only the Node standard library and the existing Cargo dependencies.

`wasm/tests/check-types.mjs` compares JavaScript value exports with the imported module
and declaration value exports, checks every `Functions` member against both precision
objects, and verifies that the package is private and has no dependencies.

`wasm/examples/fixture_results.rs` includes all 20 fixture tables and calls the native
wrapper on every row. It rejects unexpected successes, error kinds or input fields, and
bad calls. It emits 11,269 fixture rows plus 12 vector probes derived from the first valid
propagation state in each precision, covering all 55 function numbers. Each tab-separated
`R` line gives precision, number, case, argument bits, result bits, status and detail field;
the final line is `END 11281`. All floating values use 16 hexadecimal digits, including
widened f32 values. No fixture or reference result is changed.

The gate writes this output to `target/wasm/fixture_results.tsv`, then runs
`wasm/tests/replay.mjs`. The replay checks that the module has no imports and compares
status, detail field and every result bit, including NaNs and signed zero. It requires the
END count and coverage of every function number in each precision, prints at most 20
differences, and compares three named members with flat calls: `trueFromEccentric`,
`hohmann` and `cross`. Success prints `wasm replay: 11281 fixture rows with equal bits`.

## Example

The complete [Node example](../wasm/js/example.mjs) prints results from the Kepler,
Stumpff, classical-element, maneuver and J2 modules, then an invalid-input error.
All printed numbers come from the module. Inputs use normalized length and time units.
Run it with the command in [Use from Node](#use-from-node).

The gate compares its output exactly with this block. Like the fixture replay, the example
step prints `SKIPPED:` if Node or the WebAssembly target is absent.

<!-- expected output of wasm/js/example.mjs -->
```text
trueFromMean: 2.030806214849156
stumpffC2: 0.5
classicalToState: {"r":[1,0,0],"v":[0,1,0]}
hohmann: {"dv1":0.15470053837925152,"dv2":0.12975651199692176,"tof":5.7714742357283875}
j2Rates: {"raan_dot":-0.0015,"argp_dot":0.003,"mean_anomaly_dot":1.0015}
error: status=513 code=invalid_input input=e reason=must be finite and at least 0
```


## Two-line element text

[tleChecksum](#tlechecksum) | [parseTle](#parsetle)

These functions read mean elements. SGP4 propagation to a TEME position and velocity is unavailable because the Rust core does not provide it.

### tleChecksum

**In plain words:** Gives the check digit of one line of a two-line element set. Use it to test a line or to add the last digit to a line you build.

**Call:** `orbit.f64.tleChecksum("1 -5-")`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line` | text | none | Text without the stored check digit | Normally 68 characters |

**Result:** A check digit from 0 to 9.

**Errors:** None for text input.

**Example:**

`orbit.f64.tleChecksum("1 -5-")` returns `8`.

**Method:** Adds decimal digits and minus signs modulo ten.

### parseTle

**In plain words:** Reads the two lines of a two-line element set into named numbers. Use it before you propagate a satellite with its mean elements.

**Call:** `orbit.f64.parseTle(line1, line2)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `line1`, `line2` | text | none | The two TLE lines | 69 ASCII characters each, with valid check digits and matching satellite numbers |

**Result:** A Tle record with satellite number, classification, eight-character designator (blanks kept), epoch year and day, ndot, nddot, bstar, ephemeris type, element number, inclination, node, eccentricity, argument of perigee, mean anomaly, mean motion and revolution number. Angles use degrees, mean motion uses rev/day, and bstar uses inverse Earth radii. Ndot and nddot retain the file divisions by two and six. The two-digit year cutoff is 57.

**Errors:** Invalid input for bad text. The first bad field is named. Trailing CR and LF are removed; other characters are checked as in Rust.

**Example:**

Use these line bodies and append the digit from `tleChecksum` to each:

```text
1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473
2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130
```

`orbit.f64.parseTle(line1, line2)` returns satellite number `5` and epoch year `2000`. Read them as `result.satnum` and `result.epoch_year`. Both the f64 and f32 interfaces return the same f64 parsed fields; there is no f32 parser in Rust.

**Method:** Calls the Rust fixed-column parser through WebAssembly.

The raw module function numbers 57 and 58 accept UTF-8 bytes as exact integer f64 values. For `tle_checksum`, pass the bytes alone. For `parse_tle`, pass the first line byte count, then the first line bytes and the second line bytes. The 24 results are satnum, classification byte, eight designator bytes, epoch_year, epoch_day, ndot, nddot, bstar, ephemeris_type, element_number, inclination, raan, eccentricity, arg_perigee, mean_anomaly, mean_motion, rev_number. Both precision exports retain f64 parser values. The JavaScript methods handle this encoding.

The functions 62 to 73 are the three-body and covariance functions. A matrix is 36 numbers by rows in the module and an array of six rows in JavaScript. `lagrange_points` returns the points `l1` to `l5` as 15 numbers.

## SGP4 model handle

`sgp4_init(gravity, line1 length, line1 bytes, line2 bytes)` makes a model that the module keeps. It returns a whole-number handle. `sgp4_propagate(handle, minutes)` gives x, y, z in km and vx, vy, vz in km/s (TEME) at that time from the TLE epoch. `sgp4_free(handle)` frees the model.

**Inputs:** gravity 0 is WGS-72 and 1 is WGS-84. Each line is 69 ASCII characters with a valid check digit. Minutes is finite and may be negative.

**Errors:** a bad line, a bad gravity value or an unknown handle throws `OrbitError`. No error crosses the module call as a trap.

**JavaScript:** `sgp4Init(line1, line2, gravity = 0)` returns a frozen object with the handle. Use `sgp4Propagate(model, minutes)` (fields `r` and `v`) and `sgp4Free(model)`. The test `wasm/tests/sgp4.mjs` replays `tests/data/sgp4.tsv`.

## Numerical precision and provenance

The plain f32 API rounds inputs to f32 before the Rust calculation. Arithmetic and transcendental results remain in the caller float type; libm supplies transcendental functions. The f64 API uses f64 arithmetic. An exact widening of an input for a domain check does not change this rule.

The numerical domains, units, singularities and error rules are those of the corresponding core function and its spec under `spec/`. Each method and its citation status are indexed under `docs/methods/` and `docs/bibliography/`. A binding transport test establishes agreement with the core, not an independent mathematical reference. Fresh oracle tests are identified separately in `docs/sverif/report.md`.

For the original two-body relations, source-text provenance is `read: none`, `locator: missing`. Later methods can have a different recorded read status; consult the method entry rather than assuming a source was read. No citation locator is supplied by this shared binding convention.
