# Python package

The directory `python/` holds the package `pyrmathorbit`. The wheel uses the compiled pyo3 module
`pyrmathorbit._native_pyo3` (source in `python/pyo3/`). If that module cannot be imported, the package uses
its `ctypes` layer over the C library `capi/` (see `c-api.md`). The public names, error classes and
messages are the same in both. `pyrmathorbit.BACKEND` names the module in use: `"pyrmathorbit._native_pyo3"`
or `"ctypes"`. A function that the pyo3 module does not have yet calls the `ctypes` layer, and its
errors are raised as the error classes of the pyo3 module.

## Install

```sh
pip install pyrmathorbit
```

```python
import pyrmathorbit
```

You need Python 3.11 or later. The installed package has no runtime dependency.
There are wheels for Linux (x86_64, aarch64; manylinux), macOS (x86_64, arm64) and Windows (x64).

### Build from source

You need a checkout of the repository, Rust and maturin. On Linux, run these commands from its root:

```sh
cargo build --release --locked -p ricemath-orbit-capi
mkdir -p python/pyrmathorbit/_lib
cp target/release/libricemath_orbit_capi.so capi/include/ricemath_orbit.h python/pyrmathorbit/_lib/
cd python
maturin build --release --locked --out ../target/wheels
```

On macOS, the library file ends in `.dylib`. On Windows, it is `ricemath_orbit_capi.dll`.
The wheel is in `target/wheels/`. Install it with `pip`.
`tools/gate.sh` does these steps and installs the wheel in a fresh virtual environment.
It then checks that `pyrmathorbit._native_pyo3` is the module in use, and replays the fixtures.

## Wheels

maturin builds the package `pyrmathorbit` as platform wheels (`cp311-abi3-<platform>`).
Each wheel holds the compiled pyo3 module `pyrmathorbit/_native_pyo3` and the `ctypes` layer.
The C library of `capi/` is in `pyrmathorbit/_lib/`.
The workflow `.github/workflows/wheels.yml` builds the wheels with maturin-action.
It replays the fixtures through the pyo3 module and keeps the wheels as artifacts.

## Call overhead: ctypes and pyo3

Both layers call the same Rust code, so the results have equal bits. The difference is the cost of one
call from Python. The `ctypes` layer converts each argument, makes the output and detail structs and
calls through libffi. The pyo3 module converts the arguments in compiled code. For a short call such as
`stumpff_c2`, most of the time is this conversion, so the pyo3 module has the lower call overhead. For a
long call such as `lambert_multi`, the Rust work is most of the time, and the two layers are close. The
measured numbers are in the commit message of the change that made the wheel use the pyo3 module.

## Why ctypes

The C library already returns the bits of the Rust result and has a stable ABI. `ctypes` loads it with
no compiler, no extra package and no second implementation of the maths. The Python layer only
converts arguments, makes the output and detail structs, and raises errors.

## Setup

1. Build the C library: `cargo build --release -p ricemath-orbit-capi`. This makes
   `target/release/libricemath_orbit_capi.so` (`.dylib` on macOS, `.dll` on Windows).
2. Put the package on the path: `PYTHONPATH=python`.
3. To use another library file, set `RICEMATH_ORBIT_LIB` to its path. Without it, the package loads
   `_lib/` next to `_native.py` (an installed wheel), then the release build of this repository.
   If no library loads, import raises `LibraryNotFoundError`, which names all three paths.

Run the example with `PYTHONPATH=python python3 python/examples/example.py`.

## API

Every C function `rm_orbit_<name>` is a Python function `<name>` for `f64`, and `<name>_f32` for `f32`.
Angles are in radians; units follow `c-api.md`. A vector, an element set or a state is a sequence of
numbers in C field order (a state is `r` then `v`). Structured results are flat tuples of floats in
the same order. `revs` and `right_branch` are integers. `direction` is `Direction.PROGRADE` or
`Direction.RETROGRADE`.

| Python function (f64, f32) | C function (f64) | Result |
|---|---|---|
| `true_from_eccentric`, `true_from_eccentric_f32`, `true_from_eccentric_ratio`, `true_from_eccentric_i64` | `rm_orbit_true_from_eccentric` | float |
| `eccentric_from_true`, `eccentric_from_true_f32`, `eccentric_from_true_ratio`, `eccentric_from_true_i64` | `rm_orbit_eccentric_from_true` | float |
| `mean_from_eccentric`, `mean_from_eccentric_f32`, `mean_from_eccentric_ratio`, `mean_from_eccentric_i64` | `rm_orbit_mean_from_eccentric` | float |
| `true_from_hyperbolic`, `true_from_hyperbolic_f32`, `true_from_hyperbolic_ratio`, `true_from_hyperbolic_i64` | `rm_orbit_true_from_hyperbolic` | float |
| `hyperbolic_from_true`, `hyperbolic_from_true_f32`, `hyperbolic_from_true_ratio`, `hyperbolic_from_true_i64` | `rm_orbit_hyperbolic_from_true` | float |
| `mean_from_hyperbolic`, `mean_from_hyperbolic_f32`, `mean_from_hyperbolic_ratio`, `mean_from_hyperbolic_i64` | `rm_orbit_mean_from_hyperbolic` | float |
| `eccentric_from_mean`, `eccentric_from_mean_f32`, `eccentric_from_mean_ratio`, `eccentric_from_mean_i64` | `rm_orbit_eccentric_from_mean` | float |
| `hyperbolic_from_mean`, `hyperbolic_from_mean_f32`, `hyperbolic_from_mean_ratio`, `hyperbolic_from_mean_i64` | `rm_orbit_hyperbolic_from_mean` | float |
| `true_from_parabolic_mean`, `true_from_parabolic_mean_f32`, `true_from_parabolic_mean_ratio`, `true_from_parabolic_mean_i64` | `rm_orbit_true_from_parabolic_mean` | float |
| `parabolic_mean_from_true`, `parabolic_mean_from_true_f32`, `parabolic_mean_from_true_ratio`, `parabolic_mean_from_true_i64` | `rm_orbit_parabolic_mean_from_true` | float |
| `true_from_mean`, `true_from_mean_f32`, `true_from_mean_ratio`, `true_from_mean_i64` | `rm_orbit_true_from_mean` | float |
| `stumpff_c2`, `stumpff_c2_f32`, `stumpff_c2_ratio`, `stumpff_c2_i64` | `rm_orbit_stumpff_c2` | float |
| `stumpff_c3`, `stumpff_c3_f32`, `stumpff_c3_ratio`, `stumpff_c3_i64` | `rm_orbit_stumpff_c3` | float |
| `j2_rates`, `j2_rates_f32`, `j2_rates_ratio`, `j2_rates_i64` | `rm_orbit_j2_rates` | `J2Rates` |
| `hohmann`, `hohmann_f32`, `hohmann_ratio`, `hohmann_i64` | `rm_orbit_hohmann` | `Hohmann` |
| `bielliptic`, `bielliptic_f32`, `bielliptic_ratio`, `bielliptic_i64` | `rm_orbit_bielliptic` | `BiElliptic` |
| `phasing`, `phasing_f32`, `phasing_ratio`, `phasing_i64` | `rm_orbit_phasing` | `Hohmann` |
| `plane_change`, `plane_change_f32`, `plane_change_ratio`, `plane_change_i64` | `rm_orbit_plane_change` | float |
| `combined_plane_change`, `combined_plane_change_f32`, `combined_plane_change_ratio`, `combined_plane_change_i64` | `rm_orbit_combined_plane_change` | float |
| `sun_synchronous_inclination`, `sun_synchronous_inclination_f32`, `sun_synchronous_inclination_ratio`, `sun_synchronous_inclination_i64` | `rm_orbit_sun_synchronous_inclination` | float |
| `sun_synchronous_semi_major_axis`, `sun_synchronous_semi_major_axis_f32`, `sun_synchronous_semi_major_axis_ratio`, `sun_synchronous_semi_major_axis_i64` | `rm_orbit_sun_synchronous_semi_major_axis` | float |
| `nodal_period`, `nodal_period_f32`, `nodal_period_ratio`, `nodal_period_i64` | `rm_orbit_nodal_period` | float |
| `apsidal_period`, `apsidal_period_f32`, `apsidal_period_ratio`, `apsidal_period_i64` | `rm_orbit_apsidal_period` | float |
| `time_of_flight`, `time_of_flight_f32`, `time_of_flight_ratio`, `time_of_flight_i64` | `rm_orbit_time_of_flight` | float |
| `true_at_time`, `true_at_time_f32`, `true_at_time_ratio`, `true_at_time_i64` | `rm_orbit_true_at_time` | float |
| `departure_delta_v`, `departure_delta_v_f32`, `departure_delta_v_ratio`, `departure_delta_v_i64` | `rm_orbit_departure_delta_v` | float |
| `rendezvous_phase_angle`, `rendezvous_phase_angle_f32`, `rendezvous_phase_angle_ratio`, `rendezvous_phase_angle_i64` | `rm_orbit_rendezvous_phase_angle` | float |
| `cw_state_transition`, `cw_state_transition_f32`, `cw_state_transition_ratio`, `cw_state_transition_i64` | `rm_orbit_cw_state_transition` | tuple of 36 floats |
| `cw_propagate`, `cw_propagate_f32` | `rm_orbit_cw_propagate` | tuple of 6 floats |
| `cw_two_impulse`, `cw_two_impulse_f32` | `rm_orbit_cw_two_impulse` | tuple of floats |
| `hill_drift_per_orbit`, `hill_drift_per_orbit_f32`, `hill_drift_per_orbit_ratio`, `hill_drift_per_orbit_i64` | `rm_orbit_hill_drift_per_orbit` | float |
| `hill_drift_rate`, `hill_drift_rate_f32`, `hill_drift_rate_ratio`, `hill_drift_rate_i64` | `rm_orbit_hill_drift_rate` | float or `Fraction` |
| `edelbaum_delta_v`, `edelbaum_delta_v_f32`, `edelbaum_delta_v_ratio`, `edelbaum_delta_v_i64` | `rm_orbit_edelbaum_delta_v` | float |
| `edelbaum_start_yaw`, `edelbaum_start_yaw_f32`, `edelbaum_start_yaw_ratio`, `edelbaum_start_yaw_i64` | `rm_orbit_edelbaum_start_yaw` | float |
| `constant_acceleration_time`, `constant_acceleration_time_f32`, `constant_acceleration_time_ratio`, `constant_acceleration_time_i64` | `rm_orbit_constant_acceleration_time` | float or `Fraction` |
| `oberth_excess_speed`, `oberth_excess_speed_f32`, `oberth_excess_speed_ratio`, `oberth_excess_speed_i64` | `rm_orbit_oberth_excess_speed` | float |
| `ground_track_shift`, `ground_track_shift_f32`, `ground_track_shift_ratio`, `ground_track_shift_i64` | `rm_orbit_ground_track_shift` | float or `Fraction` |
| `repeat_ground_track_semi_major_axis`, `repeat_ground_track_semi_major_axis_f32`, `repeat_ground_track_semi_major_axis_ratio`, `repeat_ground_track_semi_major_axis_i64` | `rm_orbit_repeat_ground_track_semi_major_axis` | float |
| `add`, `add_f32` | `rm_orbit_add` | tuple of 3 floats |
| `sub`, `sub_f32` | `rm_orbit_sub` | tuple of 3 floats |
| `scale`, `scale_f32` | `rm_orbit_scale` | tuple of 3 floats |
| `dot`, `dot_f32` | `rm_orbit_dot` | float |
| `cross`, `cross_f32` | `rm_orbit_cross` | tuple of 3 floats |
| `norm`, `norm_f32` | `rm_orbit_norm` | float |
| `classical_to_state`, `classical_to_state_f32` | `rm_orbit_classical_to_state` | tuple of 6 floats |
| `state_to_classical`, `state_to_classical_f32` | `rm_orbit_state_to_classical` | tuple of 6 floats |
| `classical_to_delaunay`, `classical_to_delaunay_f32` | `rm_orbit_classical_to_delaunay` | tuple of 6 floats |
| `delaunay_to_classical`, `delaunay_to_classical_f32` | `rm_orbit_delaunay_to_classical` | tuple of 6 floats |
| `equinoctial_to_state`, `equinoctial_to_state_f32` | `rm_orbit_equinoctial_to_state` | tuple of 6 floats |
| `state_to_equinoctial`, `state_to_equinoctial_f32` | `rm_orbit_state_to_equinoctial` | tuple of 6 floats |
| `classical_to_equinoctial`, `classical_to_equinoctial_f32` | `rm_orbit_classical_to_equinoctial` | tuple of 6 floats |
| `equinoctial_to_classical`, `equinoctial_to_classical_f32` | `rm_orbit_equinoctial_to_classical` | tuple of 6 floats |
| `flight_path_angle`, `flight_path_angle_f32`, `flight_path_angle_ratio`, `flight_path_angle_i64` | `rm_orbit_flight_path_angle` | float |
| `radius_at_true`, `radius_at_true_f32`, `radius_at_true_ratio`, `radius_at_true_i64` | `rm_orbit_radius_at_true` | float |
| `speed_at_true`, `speed_at_true_f32`, `speed_at_true_ratio`, `speed_at_true_i64` | `rm_orbit_speed_at_true` | float |
| `true_at_radius`, `true_at_radius_f32`, `true_at_radius_ratio`, `true_at_radius_i64` | `rm_orbit_true_at_radius` | float |
| `mean_longitude_from_true`, `mean_longitude_from_true_f32`, `mean_longitude_from_true_ratio`, `mean_longitude_from_true_i64` | `rm_orbit_mean_longitude_from_true` | float |
| `eccentric_longitude_from_mean`, `eccentric_longitude_from_mean_f32`, `eccentric_longitude_from_mean_ratio`, `eccentric_longitude_from_mean_i64` | `rm_orbit_eccentric_longitude_from_mean` | float |
| `true_longitude_from_mean`, `true_longitude_from_mean_f32`, `true_longitude_from_mean_ratio`, `true_longitude_from_mean_i64` | `rm_orbit_true_longitude_from_mean` | float |
| `lambert`, `lambert_f32` | `rm_orbit_lambert` | tuple of 6 floats (`v1`, `v2`) |
| `lambert_multi`, `lambert_multi_f32` | `rm_orbit_lambert_multi` | tuple of floats |
| `lambert_min_energy`, `lambert_min_energy_f32` | `rm_orbit_lambert_min_energy` | tuple of floats |
| `lambert_parabolic_time`, `lambert_parabolic_time_f32` | `rm_orbit_lambert_parabolic_time` | float |
| `lambert_izzo`, `lambert_izzo_f32` | `rm_orbit_lambert_izzo` | tuple of 6 floats (`v1`, `v2`) |
| `lambert_izzo_multi`, `lambert_izzo_multi_f32` | `rm_orbit_lambert_izzo_multi` | tuple of 6 floats (`v1`, `v2`) |
| `universal_anomaly`, `universal_anomaly_f32`, `universal_anomaly_ratio`, `universal_anomaly_i64` | `rm_orbit_universal_anomaly` | float |
| `propagate`, `propagate_f32` | `rm_orbit_propagate` | tuple of 6 floats |
| `propagate_j2_secular`, `propagate_j2_secular_f32` | `rm_orbit_propagate_j2_secular` | tuple of 6 floats |
| `cr3bp_mass_ratio`, `cr3bp_mass_ratio_f32`, `cr3bp_mass_ratio_ratio`, `cr3bp_mass_ratio_i64` | `rm_orbit_cr3bp_mass_ratio` | float or `Fraction` |
| `cr3bp_acceleration`, `cr3bp_acceleration_f32` | `rm_orbit_cr3bp_acceleration` | tuple of 3 floats |
| `jacobi_constant`, `jacobi_constant_f32` | `rm_orbit_jacobi_constant` | float |
| `lagrange_points`, `lagrange_points_f32`, `lagrange_points_ratio`, `lagrange_points_i64` | `rm_orbit_lagrange_points` | tuple of 15 floats (L1 to L5) |
| `cr3bp_angular_rate`, `cr3bp_angular_rate_f32`, `cr3bp_angular_rate_ratio`, `cr3bp_angular_rate_i64` | `rm_orbit_cr3bp_angular_rate` | float |
| `cr3bp_to_si`, `cr3bp_to_si_f32` | `rm_orbit_cr3bp_to_si` | tuple of 6 floats |
| `cr3bp_from_si`, `cr3bp_from_si_f32` | `rm_orbit_cr3bp_from_si` | tuple of 6 floats |
| `cr3bp_time_to_si`, `cr3bp_time_to_si_f32`, `cr3bp_time_to_si_ratio`, `cr3bp_time_to_si_i64` | `rm_orbit_cr3bp_time_to_si` | float or `Fraction` |
| `cr3bp_time_from_si`, `cr3bp_time_from_si_f32`, `cr3bp_time_from_si_ratio`, `cr3bp_time_from_si_i64` | `rm_orbit_cr3bp_time_from_si` | float or `Fraction` |
| `state_transition_matrix`, `state_transition_matrix_f32` | `rm_orbit_state_transition_matrix` | tuple of 36 floats, row-major |
| `propagate_covariance`, `propagate_covariance_f32` | `rm_orbit_propagate_covariance` | tuple of 36 floats, row-major |
| `propagate_covariance_with_noise`, `propagate_covariance_with_noise_f32` | `rm_orbit_propagate_covariance_with_noise` | tuple of 36 floats, row-major |

Result types: the frozen dataclasses `Hohmann` (`dv1`, `dv2`, `tof`), `BiElliptic` (`dv1`, `dv2`,
`dv3`, `tof`) and `J2Rates` (`raan_dot`, `argp_dot`, `mean_anomaly_dot`); the enum `Direction`. A measured call (see the section below) gives `MeasuredTuple` for tuple
results and warns with `NearLimitWarning`.

Errors: a nonzero C status raises a subclass of `OrbitError`: `InvalidInputError` and
`NullPointerError` (also `ValueError`), `NoValueError`, `NoConvergenceError`, `PanicError` and
`UnknownError` (also `ArithmeticError`). `LibraryNotFoundError` (an `OSError`) is raised at import.
An error has the fields `status`, `kind`, `kind_name`, `position` (the zero-based argument, or `None`),
`name` (the field), `reason`, and `expected`, `found`, `index`, `expected_value`, `found_value`
(each `None` when the C detail does not set it). Each error copies its details, so later calls do not
change it.

### Two-line element sets

These three functions take text and records, so they are written by hand in `pyrmathorbit/_tle.py`.
They have no `_f32` form. SGP4 propagation (`sgp4_propagate`) is not in Python yet.

- `tle_checksum` (`tle_checksum(line)`): input one TLE line as `str`. Result: the checksum digit as `int`, 0 to 9.
  Error: none from the library (it never fails); `TypeError` if the input is not a `str`.
  Pass the first 68 characters of the line; the digit sum covers them.
- `parse_tle` (`parse_tle(line1, line2)`): input the two lines, 69 ASCII characters each. Result: a frozen `Tle`
  (angles in degrees, `mean_motion` in revolutions per day, `bstar` in 1/Earth radius).
  Error: `InvalidInputError`; its `name` is the bad field (for example `line1`).
- `sgp4_init` (`sgp4_init(tle, gravity="wgs72")`): input a `Tle` and `"wgs72"` or `"wgs84"`. Result: an opaque `Sgp4`
  object. Error: `InvalidInputError` for a bad eccentricity or a deep-space orbit (period 225 minutes or more);
  `ValueError` for another `gravity` text.

```python
>>> orbit.tle_checksum("1 05745U 98067A   77356.54280437  .58790894 -53430-6 -15512-6 0 55604")
8
>>> orbit.parse_tle("1 x", "2 y")
InvalidInputError: invalid_input: line1: must be 69 ASCII characters
```

`parse_tle` of the first reference pair gives `Tle(satnum=5745, classification='U', designator='98067A',
epoch_year=1977, epoch_day=356.54280437, ..., inclination=105.5573, ..., rev_number=19816)`.


### Table batches

`eccentric_from_mean_batch`, `true_from_mean_batch`, `stumpff_c2_batch`, and
`cr3bp_angular_rate_batch` accept one one-dimensional native-double buffer per
input and a writable result buffer as `out` (or the last positional argument).
All lengths must match. Inputs may be read-only or strided; output may be strided.
Successful rows have the scalar result bits. Invalid rows receive NaN, processing
continues, and the first error is raised as `OrbitError` with its zero-based
`.index`. Length errors leave output untouched. These are f64 table calls.
See [batch contracts and SIMD decisions](benchmarks.md#batch-calls-for-tables-and-simd-decisions).


## Numbers with an uncertainty

Plain calls do not change: the signatures, the errors, the result types and the bits stay as above.
Pass a number object of your own, with the attributes `nominal` and `std_dev`, in place of a plain
number, and the function gives your own number type back. It uses your operators and the `_propagate`
form of the C library (see `c-api.md`), so the package needs no other library. The package does not
import a number library.

Plain call and measured call, side by side:

```python
r1 = Number(6778.0, {"r1": 1.0})   # your class: nominal, std_dev, +, - and *
plain = orbit.hohmann(6778.0, 42164.0, 398600.4418)
measured = orbit.hohmann(r1, 42164.0, 398600.4418)
```

Each output is `value + sum(g[i] * (x[i] - x[i].nominal))`. `g` comes from C. A field with no
standard deviation is `None`, and `unavailable` names the reason. `NearLimitWarning` (a `UserWarning`)
names an input near a limit. An error uses the binding error class and names the input, the output or
`std_dev`. The array functions raise `TypeError` for a measured number. `classical_to_equinoctial` and
`equinoctial_to_classical` have no measured form yet. The tests are in `python/tests/test_uncertain.py`.

## Threads

Calls may run from many threads at once. The C library has no state, each call makes its own output
and detail struct, and `ctypes` releases the interpreter lock during the call. `python/tests/test_threads.py`
runs every fixture call 4 times on 8 threads and compares each with the serial result.

## Equal bits

Each function returns the bits of the Rust core result, and each error has the same status and
field. `python/tests/test_replay.py` replays every fixture row of the native results and compares the
bits, the status and the field.

## Example

The program is [python/examples/example.py](../python/examples/example.py). It makes the same calls
as the C example and prints the same lines. `python/tests/test_example.py` runs it and compares its
output with this block, and this block with the block in `c-api.md`.

<!-- expected output of python/examples/example.py -->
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

## Numerical precision and provenance

The plain f32 API rounds inputs to f32 before the Rust calculation. Arithmetic and transcendental results remain in the caller float type; libm supplies transcendental functions. The f64 API uses f64 arithmetic. An exact widening of an input for a domain check does not change this rule.

The numerical domains, units, singularities and error rules are those of the corresponding core function and its spec under `spec/`. Each method and its citation status are indexed under `docs/methods/` and `docs/bibliography/`. A binding transport test establishes agreement with the core, not an independent mathematical reference. Fresh oracle tests are identified separately in `docs/sverif/report.md`.

For the original two-body relations, source-text provenance is `read: none`, `locator: missing`. Later methods can have a different recorded read status; consult the method entry rather than assuming a source was read. No citation locator is supplied by this shared binding convention.
