# MATLAB and Octave functions

## Status

The functions are not published. There is no File Exchange upload. The namespace
`ricemath.orbit` calls the Rust core through the C library and one stateless MEX gateway.
The Octave package contains a prebuilt gateway for the platform on which it was built;
rebuild it for a different operating system, architecture or incompatible Octave ABI.

## Build with Octave

Use Octave 8 or later, its development tools (`mkoctfile`), Cargo and Python 3.
Run these commands from the repository root. These are the gate's Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-orbit-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_orbit_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_orbit_mex.mex
```

For use directly from the checkout, run this in Octave from the repository root:

```matlab
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
ricemath.orbit.version()
```

To build and install a binary Octave package instead, start a fresh Octave session
from the repository root. The builder requires an output directory outside the checkout:

```matlab
addpath(fullfile(pwd, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(pwd, 'target', 'matlab', 'ricemath_orbit_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-orbit');
ricemath.orbit.stumpff_c2(0)
```

`build_pkg(out_dir, mex_file)` returns `ricemath-orbit-<version>.tar.gz` under
`out_dir`. Staging stays there and is removed on completion or failure. It includes
`matlab/src`, the generated namespace, the MEX binary, DESCRIPTION, an INDEX made
from `tools/matlab/gen_mex.py --list`, and both license files. Version must match
Cargo.toml. It needs no network and writes nothing into the checkout. Installation
uses Octave's normal package prefix; `test_pkg.m` uses a temporary prefix and list
file in a separate Octave process, loads only installed functions, uninstalls them,
and removes its temporary directories with `onCleanup`.

## Build with MATLAB

Build the C static library as above. With MATLAB's C compiler configured, a Linux
MATLAB session can build the gateway with:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_orbit_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_orbit_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Adjust system link libraries for other platforms. MATLAB is not run by the gate:
no MATLAB license is available. Running MATLAB `checkcode` is an owner step (D54).
The package builder and `pkg` installation are Octave tools; MATLAB uses `addpath`.

## API

Each table row gives the double C export, MATLAB call with arguments in C order,
and result fields. The same MATLAB name selects the `_f32` C export if **any**
numeric input or input field is `single`; otherwise it selects double. Inputs must
be real, full `double` or `single` arrays. Integer selectors are supplied as numeric
values with exact integer values: `direction` is 0 (prograde) or 1 (retrograde),
`revs` is a nonnegative uint32-range count, and `right_branch` is an int32 selector.

Scalar channels broadcast over singleton dimensions. Vectors have leading size 3
(`3-by-...`), with trailing dimensions broadcast. Struct inputs are scalar structs
whose fields hold these arrays; result structs contain arrays in the same layout.
Scalar results are numeric arrays, including empty arrays for empty broadcasts.
Use consistent length and time units and radians, as in [the C API](c-api.md).
No conversion of units occurs.

Input field layouts: state `r`, `v` (three components each); classical elements
`p`, `e`, `i`, `raan`, `argp`, `nu`; equinoctial elements `p`, `f`, `g`, `h`, `k`, `l`;
Delaunay elements `big_l`, `big_g`, `big_h`, `l`, `g`, `h`.
Result vector fields hold three components. Other fields hold scalar channels.

| C export (double) | MATLAB call and arguments | Result fields |
|---|---|---|
| `rm_orbit_true_from_eccentric` | `ricemath.orbit.true_from_eccentric(eccentric_anomaly, e)` | numeric array |
| `rm_orbit_eccentric_from_true` | `ricemath.orbit.eccentric_from_true(true_anomaly, e)` | numeric array |
| `rm_orbit_mean_from_eccentric` | `ricemath.orbit.mean_from_eccentric(eccentric_anomaly, e)` | numeric array |
| `rm_orbit_true_from_hyperbolic` | `ricemath.orbit.true_from_hyperbolic(hyperbolic_anomaly, e)` | numeric array |
| `rm_orbit_hyperbolic_from_true` | `ricemath.orbit.hyperbolic_from_true(true_anomaly, e)` | numeric array |
| `rm_orbit_mean_from_hyperbolic` | `ricemath.orbit.mean_from_hyperbolic(hyperbolic_anomaly, e)` | numeric array |
| `rm_orbit_eccentric_from_mean` | `ricemath.orbit.eccentric_from_mean(mean_anomaly, e)` | numeric array |
| `rm_orbit_hyperbolic_from_mean` | `ricemath.orbit.hyperbolic_from_mean(mean_anomaly, e)` | numeric array |
| `rm_orbit_true_from_parabolic_mean` | `ricemath.orbit.true_from_parabolic_mean(mean_anomaly)` | numeric array |
| `rm_orbit_parabolic_mean_from_true` | `ricemath.orbit.parabolic_mean_from_true(true_anomaly)` | numeric array |
| `rm_orbit_true_from_mean` | `ricemath.orbit.true_from_mean(mean_anomaly, e)` | numeric array |
| `rm_orbit_stumpff_c2` | `ricemath.orbit.stumpff_c2(psi)` | numeric array |
| `rm_orbit_stumpff_c3` | `ricemath.orbit.stumpff_c3(psi)` | numeric array |
| `rm_orbit_classical_to_state` | `ricemath.orbit.classical_to_state(elements, mu)` | `r` (3), `v` (3) |
| `rm_orbit_state_to_classical` | `ricemath.orbit.state_to_classical(state, mu)` | `p`, `e`, `i`, `raan`, `argp`, `nu` |
| `rm_orbit_equinoctial_to_state` | `ricemath.orbit.equinoctial_to_state(elements, mu)` | `r` (3), `v` (3) |
| `rm_orbit_state_to_equinoctial` | `ricemath.orbit.state_to_equinoctial(state, mu)` | `p`, `f`, `g`, `h`, `k`, `l` |
| `rm_orbit_classical_to_equinoctial` | `ricemath.orbit.classical_to_equinoctial(elements)` | `p`, `f`, `g`, `h`, `k`, `l` |
| `rm_orbit_equinoctial_to_classical` | `ricemath.orbit.equinoctial_to_classical(elements)` | `p`, `e`, `i`, `raan`, `argp`, `nu` |
| `rm_orbit_propagate` | `ricemath.orbit.propagate(state, dt, mu)` | `r` (3), `v` (3) |
| `rm_orbit_j2_rates` | `ricemath.orbit.j2_rates(a, e, i, mu, j2, r_eq)` | `raan_dot`, `argp_dot`, `mean_anomaly_dot` |
| `rm_orbit_hohmann` | `ricemath.orbit.hohmann(r1, r2, mu)` | `dv1`, `dv2`, `tof` |
| `rm_orbit_bielliptic` | `ricemath.orbit.bielliptic(r1, rb, r2, mu)` | `dv1`, `dv2`, `dv3`, `tof` |
| `rm_orbit_plane_change` | `ricemath.orbit.plane_change(v, angle)` | numeric array |
| `rm_orbit_combined_plane_change` | `ricemath.orbit.combined_plane_change(v1, v2, angle)` | numeric array |
| `rm_orbit_universal_anomaly` | `ricemath.orbit.universal_anomaly(r0, rv0, alpha, dt, mu)` | numeric array |
| `rm_orbit_sun_synchronous_inclination` | `ricemath.orbit.sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq)` | numeric array |
| `rm_orbit_nodal_period` | `ricemath.orbit.nodal_period(a, e, i, mu, j2, r_eq)` | numeric array |
| `rm_orbit_apsidal_period` | `ricemath.orbit.apsidal_period(a, e, i, mu, j2, r_eq)` | numeric array |
| `rm_orbit_sun_synchronous_semi_major_axis` | `ricemath.orbit.sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq)` | numeric array |
| `rm_orbit_time_of_flight` | `ricemath.orbit.time_of_flight(p, e, nu1, nu2, mu)` | numeric array |
| `rm_orbit_true_at_time` | `ricemath.orbit.true_at_time(p, e, nu0, dt, mu)` | numeric array |
| `rm_orbit_departure_delta_v` | `ricemath.orbit.departure_delta_v(r, v_inf, mu)` | numeric array |
| `rm_orbit_rendezvous_phase_angle` | `ricemath.orbit.rendezvous_phase_angle(r1, r2, mu)` | numeric array |
| `rm_orbit_phasing` | `ricemath.orbit.phasing(r, phase, revs, mu)` | `dv1`, `dv2`, `tof` |
| `rm_orbit_flight_path_angle` | `ricemath.orbit.flight_path_angle(e, nu)` | numeric array |
| `rm_orbit_radius_at_true` | `ricemath.orbit.radius_at_true(p, e, nu)` | numeric array |
| `rm_orbit_speed_at_true` | `ricemath.orbit.speed_at_true(p, e, nu, mu)` | numeric array |
| `rm_orbit_true_at_radius` | `ricemath.orbit.true_at_radius(p, e, r)` | numeric array |
| `rm_orbit_mean_longitude_from_true` | `ricemath.orbit.mean_longitude_from_true(f, g, true_longitude)` | numeric array |
| `rm_orbit_eccentric_longitude_from_mean` | `ricemath.orbit.eccentric_longitude_from_mean(f, g, mean_longitude)` | numeric array |
| `rm_orbit_true_longitude_from_mean` | `ricemath.orbit.true_longitude_from_mean(f, g, mean_longitude)` | numeric array |
| `rm_orbit_propagate_j2_secular` | `ricemath.orbit.propagate_j2_secular(elements, dt, mu, j2, r_eq)` | `p`, `e`, `i`, `raan`, `argp`, `nu` |
| `rm_orbit_add` | `ricemath.orbit.add(a, b)` | `v` (3) |
| `rm_orbit_sub` | `ricemath.orbit.sub(a, b)` | `v` (3) |
| `rm_orbit_scale` | `ricemath.orbit.scale(s, a)` | `v` (3) |
| `rm_orbit_dot` | `ricemath.orbit.dot(a, b)` | numeric array |
| `rm_orbit_cross` | `ricemath.orbit.cross(a, b)` | `v` (3) |
| `rm_orbit_norm` | `ricemath.orbit.norm(a)` | numeric array |
| `rm_orbit_classical_to_delaunay` | `ricemath.orbit.classical_to_delaunay(elements, mu)` | `big_l`, `big_g`, `big_h`, `l`, `g`, `h` |
| `rm_orbit_delaunay_to_classical` | `ricemath.orbit.delaunay_to_classical(d, mu)` | `p`, `e`, `i`, `raan`, `argp`, `nu` |
| `rm_orbit_lambert_multi` | `ricemath.orbit.lambert_multi(r1, r2, tof, mu, direction, revs, right_branch)` | `v1` (3), `v2` (3) |
| `rm_orbit_lambert_min_energy` | `ricemath.orbit.lambert_min_energy(r1, r2, mu, direction)` | `axis`, `time` |
| `rm_orbit_lambert_parabolic_time` | `ricemath.orbit.lambert_parabolic_time(r1, r2, mu, direction)` | numeric array |
| `rm_orbit_lambert` | `ricemath.orbit.lambert(r1, r2, tof, mu, direction)` | `v1` (3), `v2` (3) |
| `rm_orbit_version` | `ricemath.orbit.version()` | version character string |

C's `rm_orbit_error_kind` and `rm_orbit_error_kind_name` are represented by the error
record below, rather than separate MATLAB wrappers. The gateway's internal
`ricemath_orbit_mex('functions')` lists the bound function names.

One output, `value = ricemath.orbit.<name>(...)`, throws on a core error. Two outputs,
`[value, err] = ricemath.orbit.<name>(...)`, return `err = []` on success; on a core
error `value = []` and `err` is a copied detail struct. A failed broadcast returns
no partial result. Gateway argument/shape/type errors always throw, even with two outputs.

The error fields are `code`, `status`, `kind_name`, `field`,
`reason`, `set`, and `message`. Optional fields `expected`, `found`, `index`,
`expected_value`, `found_value` exist only when their C detail flags are set.
The kind number is `mod(err.status, 256)`; when an argument is named, its zero-based
C position is `floor(err.status / 256) - 1`. Identifiers are
`ricemath:orbit:invalid_input`, `ricemath:orbit:no_value`,
`ricemath:orbit:no_convergence`, `ricemath:orbit:null_pointer`,
`ricemath:orbit:panic` and `ricemath:orbit:unknown_error`, according to `kind_name`.
Core error messages use the Rust Display wording. Each call owns its detail record;
later calls cannot change an earlier error.

## Bits

The gateway returns the same result bits, status and detail fields as the C library
and Rust core for the selected precision. It adds no mathematical implementation.
Single precision is selected for the whole call, including mixed-precision inputs.
`test_replay.m` replays every native fixture result in both precisions, including
errors, and compares bits rather than a numerical tolerance. This is a contract
for the numerical channels, not the printed decimal representation.

## Lint and tests

Run `nice -n 10 tools/gate.sh`. Its final success line is `GATE GREEN`.
The gate checks generated files with `python3 -I tools/matlab/gen_mex.py --check`,
runs miss_hit `mh_style`, `mh_lint` and `mh_metric --ci` over `matlab/`, and lints
the C gateway with the configured GCC, clang-tidy and cppcheck steps when available.
Use only `% mh:ignore_style -- <reason>` for a style exception or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` for a metric exception.

The gate builds the gateway and native replay data, then runs every
`matlab/tests/test_*.m` through `matlab/tests/run_tests.m`. To repeat that step:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-orbit-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ORBIT_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` compares the example source and captured output with this document,
names the first differing output line, tests that a changed line fails, and checks
coverage of every `--list` function. `test_pkg.m` builds, installs, loads and removes
the binary package in temporary directories. These Octave tests run in under one minute.

## Example

Run `eval(fileread('matlab/examples/example.m'))` with the checkout paths above.
The script uses normalized units and prints each number with `%.12g`.

```matlab
% Example calls with normalized length and time units; angles are radians.
% Copyright (c) 2026 Kevin J. Rice
nu = ricemath.orbit.true_from_mean(1, 0.3);
fprintf('true_from_mean: %.12g\n', nu);
c2 = ricemath.orbit.stumpff_c2(single(0));
fprintf('stumpff_c2 (single): %.12g\n', c2);
transfer = ricemath.orbit.hohmann(1, 2, 1);
fprintf('hohmann: %.12g %.12g %.12g\n', transfer.dv1, transfer.dv2, transfer.tof);
initial = struct('r', [1; 0; 0], 'v', [0; 1; 0]);
state = ricemath.orbit.propagate(initial, 1, 1);
fprintf('propagate r: %.12g %.12g %.12g\n', state.r);
fprintf('propagate v: %.12g %.12g %.12g\n', state.v);
[value, err] = ricemath.orbit.eccentric_from_true(0, 1);
fprintf('eccentric_from_true error: %.12g %s %s\n', err.code, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
true_from_mean: 1.59376613311
stumpff_c2 (single): 0.5
hohmann: 0.154700538379 0.129756511997 5.77147423573
propagate r: 0.540302305868 0.841470984808 0
propagate v: -0.841470984808 0.540302305868 0
eccentric_from_true error: 513 invalid_input e
```
