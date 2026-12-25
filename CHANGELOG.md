# Release notes

- Add the C exports (`double` and `_f32`) and the Python (ctypes) functions for the three-body and covariance functions: `cr3bp_mass_ratio`, `cr3bp_acceleration`, `jacobi_constant`, `lagrange_points`, `cr3bp_angular_rate`, `cr3bp_to_si`, `cr3bp_from_si`, `cr3bp_time_to_si`, `cr3bp_time_from_si`, `state_transition_matrix`, `propagate_covariance` and `propagate_covariance_with_noise`; the other languages follow.
- Add the modules `three_body` (circular restricted three-body acceleration, Jacobi constant, Lagrange points, unit changes) and `covariance` (two-body state transition matrix and first-order covariance propagation) with oracle rows in `tests/data/three_body.tsv`; existing functions do not change.
- Add the modules `relative` (Clohessy-Wiltshire transition matrix, propagation, two-impulse transfer, Hill drift) and `low_thrust` (Edelbaum delta-v and yaw, constant-acceleration time, Oberth excess speed, ground-track shift and repeat-track axis) with oracle rows in `tests/data/relative.tsv`; existing functions do not change.
- Add measured calls to the C# binding: `Measured`, `UncertainResult` and an overload with the same name for each in-scope function, plus `...Propagate` methods with spans and a correlation matrix, over the C `_propagate` functions. Plain C# calls do not change.
- Add the guide page "Use numbers with an uncertainty" and a later README section on it; the plain calls do not change.
- Add a COBOL user page (`cobol/README.md`), COBOL replay of every case in `tests/data/` (the 29 functions that had no test now have one: `apsidal_period`, `classical_to_delaunay`, `lambert_izzo`, `parse_tle`, `sgp4_init` and the rest), a TLE test and a gate step that builds and runs the COBOL tests. All 29 calls were already in the C library; the COBOL calls use the C names.
- Add `_u` and `_propagate` forms (Rust, C f64 and f32, WebAssembly, MATLAB, R, Python) for `classical_to_equinoctial` and `equinoctial_to_classical`, with oracle reference rows, and a gate check that each in-scope function of `docs/uncertainty-scope.md` has these forms in the C header.
- Add measured COBOL calls (copybook entries ending in `-U` over the C `_propagate` functions, with notes and the text call) and an example program; plain COBOL calls are not changed.
- Add Go `U` and `Propagate` forms for the last functions that the C header has them for (`TrueAtRadius`, `ClassicalToState`, `ClassicalToDelaunay`, `DelaunayToClassical`, `EquinoctialToState`, the three equinoctial longitude functions, `UniversalAnomaly`, `PropagateJ2Secular`) and a test that fails when a function with an uncertainty form in the C header has none in `go/`; plain Go calls do not change.
- Add measured Fortran calls (module `ricemath_orbit_measured`: `orbit_measured` inputs, `orbit_measured_out` results with notes, same names as the plain calls) over the C `_propagate` functions; plain Fortran calls do not change.
- Add the seam rule to the Rust core: near a corner `combined_plane_change` and `phasing` use the larger standard deviation of the two sides, and the wrap of the equinoctial longitudes goes through the same rule. `combined_plane_change` at `v1 = v2` and `angle = 0` now has a value in place of an error. Plain calls and results far from a seam do not change.
- Add a Python source package (the pyo3 module keeps the C functions, so no built C library is needed) and wheels for free-threaded Python 3.14t, built by `wheels.yml` as `extra-` artifacts; neither goes to PyPI yet.
- Add a Fortran section to the function reference page and a test that checks every in-scope function has a plain Fortran procedure over the C library.
- Add C archives for Windows on ARM64 and for the x86-64-v3 and x86-64-v4 levels (Linux and Windows); the normal archives stay baseline.
- Add measured Java overloads (one `Measured` for each input, same method name, `UncertainResult` results) and `...Propagate` methods (arrays and a correlation matrix) for the in-scope orbit functions; plain Java calls do not change.
- Add measured inputs to the Perl functions: pass `{ value => ..., std_dev => ... }` in place of a number, under the same name, and get `value`, `std_dev` and `gradient`. Plain calls do not change.
- Add a gate test (`tests/ada_uncertainty_coverage.rs`) that fails when a C function with a `_u` or `_propagate` form has no same-name Ada overload.
- Add measured Ada calls (`Measured` inputs, `Propagated` results with notes) for the six anomaly functions; plain Ada calls are not changed.
- Add measured Ada calls in `Ricemath_Orbit.Measured_Extra` for `bielliptic`, `classical_to_delaunay`, `delaunay_to_classical`, `classical_to_state`, `equinoctial_to_state`, `true_from_mean`, `time_of_flight`, `true_at_time`, `universal_anomaly` and `propagate_j2_secular`; `Max_Inputs` of `Ricemath_Orbit.Uncertain` is now 10.
- Add measured inputs to the JavaScript functions: pass `{ value, stdDev }` in place of a number, under the same name, and get `value`, `stdDev`, `gradient` and `warnings`. Plain calls do not change.
- Add measured `rm_orbit_<name>_u` and `_f32_u` C calls (a standard deviation for each input) in `ricemath_orbit_uncertain.h`; the plain C header is not changed.
- Add native TLE checksum/parser ports for Go and Ada, with WebAssembly, JavaScript and Excel access; SGP4 is added in the next line.
- Add `sgp4_init`, `sgp4_propagate` and `sgp4_free` (model handle) to WebAssembly and JavaScript, and `SGP4_INIT` and `SGP4_PROPAGATE` to Excel.
- Add `parse_tle`, `tle_checksum` and `sgp4_init` to Python and Perl; `sgp4_propagate` is not in these two languages yet.
- Add `tle_checksum`, `parse_tle` and `sgp4_init` to MATLAB and Octave; Fortran and COBOL are not written yet.
- Add native `sgp4_init` and `sgp4_propagate` ports for Go and Ada (near-Earth only, periods below 225 minutes).

## Rust, not yet released

- Add `tle::parse_tle` and `tle::tle_checksum` for two-line element sets (Rust only; the SGP4 propagator is not built yet).

## Rust 0.1.2 and Python 0.1.2 — 2026-12-14

- Read the [plain-language function guide](docs/pages/functions.md) for input units,
  limits, results, and error causes for each public Rust function and float method.
- Find the current language pages from the shared language links in that guide.
  [Planned language packages](docs/pages/under-construction.md) link to pages you can use now.

## Python 0.1.1 — 2026-12-11

- Install `pyrmathorbit` from PyPI to calculate two-body orbits from Python.
- Use the Python interface to the Rust calculations through the C library.
  See [the Python page](docs/python.md) for installation, examples, and error handling.

## JavaScript 0.1.1 — 2026-12-10

- Install `@ricemath/orbit` from npm to calculate two-body orbits from JavaScript or TypeScript.
- Use the WebAssembly calculations with `f64` or `f32` values in Node or a browser.
  See [the JavaScript page](wasm/js/README.md) for installation and examples.

## Rust 0.1.1 — 2026-12-08

- This release provides the Rust two-body orbit API on crates.io as `ricemath-orbit`.
- Calculate with `f32` or `f64` values and handle invalid inputs through the `Error` type.
  See [the Rust page](README.md) for installation and examples.

## Rust 0.1.0 — 2026-12-08

- Calculate positions on circular, oval, and open paths with anomaly conversions and
  the Kepler and Barker equation solvers.
- Predict a later or earlier position and velocity with `propagate`.
- Convert position and velocity to classical or modified equinoctial orbit coordinates,
  and convert those coordinates back to position and velocity.
- Find departure and arrival velocities between two positions with `lambert`, for travel
  without a full revolution.
- Plan two-burn Hohmann transfers, three-burn bi-elliptic transfers, and changes of orbit plane.
- Estimate slow orbit changes from the central body's bulge with the first-order J2 calculations.
- Use all 28 orbital functions from the crate root, plus vector helpers and shared input
  and result types. Stumpff helper functions support universal-variable calculations.
- Use the Rust crate without the standard library through `no_std`. The crate allocates
  no memory and uses `libm` as its only dependency.

## Build other language interfaces from a checkout

These interfaces are available in this repository rather than a package registry:

- [C](docs/c-api.md): build static or shared libraries with both float sizes.
- [Perl](docs/perl.md): call the C library through `FFI::Platypus`.
- [MATLAB and Octave](docs/matlab.md): call the C library through one MEX gateway.
- [Excel](docs/excel.md): use the Office add-in, or build the Windows
  [XLL add-in](docs/excel-xll.md).

The [Go page](docs/go.md) explains how to build the Go port from a checkout.
Install the Go module with `go get ricemath.com/orbit@v0.1.2`, or build it from a checkout.
