# Release notes
- Add the notebook `notebooks/first_steps.ipynb` (first steps with `pyrmathorbit`, made by `tools/gen_notebook.py` from `notebooks/first_steps.md`, with stored outputs). `python/README.md` links it. Nobody has opened the Colab link yet. `tools/check_notebook.py` runs the notebook and compares each stored output; both run in `tools/gate.sh`.
- The NuGet workflow builds and tests the package `RiceMath.Orbit` and uploads it as the artifact `nuget-package`; it publishes nothing. The package is not on nuget.org yet (ricemath/ricemath-publish uploads it). `csharp/pack.sh` writes `target/csharp/pkg/`.
- The C library names itself: a program that links with the shared library of the C archives finds it where it is installed, not in the build folder of the build machine (Linux SONAME `libricemath_orbit_capi.so`, macOS install name `@rpath/libricemath_orbit_capi.dylib`); the release workflow checks both and runs the library from a copied folder.
- NOTICE carries the licence texts of the crates that compiled packages contain (`tools/third_party_notices.py`, checked by `tools/gate.sh`); libm is MIT only. The wheel carries NOTICE with its licence files.

- Add pages for Kotlin, PHP, Swift and Visual Basic (package in preparation); the Languages line of each page links to them.
- The crate package holds only tests that run with no other file and no other program (no python3, node or git); `tools/gate.sh` and `release-ci.yml` test the unpacked package, and the tests of the repository itself (documents, bindings, lint) run in `tools/gate.sh` only. No test is deleted; no `src/` change.
- Fix SVERIF F7: `cw_state_transition` keeps its accuracy for a small `n t` (series for `sin(n t) - n t`; `1 + 3 omc` and `1 - 4 omc` for the cosine entries) in Rust, Go and Ada; no reference file changed.
- Rust API change (for release 0.2.0; the package version does not change): `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` of `uncertain` are now the shared types of `ricemath-core` (alias `num_core`, the checked copy in `vendor/generated/num-core/`), so a measured value goes to another ricemath library with no conversion; `Fraction` is also exported, and `Measured::new` gives the shared `num_core::measured::UncertainError`, which `UncertainError` of this library accepts with `From`. The private `Float` trait has `MeasuredFloat` as a supertrait. Fields of `Measured` are read with `value()` and `std_dev()`. No result, warning or error text changes. `tools/check_core_snapshot.py` checks the copy in the gate.
- Fix SVERIF F6: an f32 inclination of an exactly retrograde orbit is never above the real pi (`delaunay_to_classical`, `state_to_classical`, `sun_synchronous_inclination`, `equinoctial_to_classical` in Rust; the same in Go and Ada classical); f64 results and reference files do not change.
- Add the 12 three-body and covariance functions (`cr3bp_mass_ratio` to `propagate_covariance_with_noise`) to Fortran (`fortran/test/test_three_body.f90`, checked example) and to COBOL (replay of `tests/data/three_body.tsv`, checked example `cobol/example/THREEBODY.cob`); both pages no longer list them as not offered.
- Add the three-body and covariance functions (`cr3bp_mass_ratio`, `cr3bp_angular_rate`, `cr3bp_time_to_si`, `cr3bp_time_from_si`, `cr3bp_to_si`, `cr3bp_from_si`, `cr3bp_acceleration`, `jacobi_constant`, `lagrange_points`, `state_transition_matrix`, `propagate_covariance` and `propagate_covariance_with_noise`, `double` and `float` forms) to C#, Java, Perl and MATLAB with replay tests and documentation.
- Add the eleven relative-motion and low-thrust functions to Excel (`ORBIT.CW_PROPAGATE` and ten more), tested against `tests/data/relative.tsv`.
- Complete the bibliography register, part 2 of 2: entries and method sections for `Measured`, the vector functions, `relative`, `low_thrust`, `three_body` and `covariance`, and same-as entries for the `_u` and `_propagate` forms; no reason "next part" is left. Only doc comments in `src/` change; no result changes.
- Add the 11 `relative` and `low_thrust` functions to COBOL (replay of `tests/data/relative.tsv` and the page `cobol/README.md`) and to the Excel XLL (`ORBIT.CW_STATE_TRANSITION` and 10 more, `docs/excel-xll.md`); the XLL takes a state as one range and returns the 6 by 6 matrix as one range.
- Add the bibliography register (`docs/bibliography/`, `docs/methods/`, `docs/missing-citations.txt`) and `tools/bibliography.py --check`, part 1 of 2: 55 public functions of 12 modules have an entry and a method section, 16 are complete and 39 stay in the gap list; the other public functions are in the gap list with the reason "next part". Only doc comments in `src/` change; no result changes.
- Remove `docs/sources/aiaa-2006-6753-rev3.pdf` from the repository: `PROVENANCE.md` keeps its address and sha256; `tools/oracle/gen_sgp4.py` stops with the address and sha256 when the file is absent (no gate step or test needed it). Data and formulas unchanged.
- Add the 11 `relative` and `low_thrust` functions to the C library (`double` and `float`, `docs/c-api.md`), C#, Java, Python, Perl, MATLAB and Octave, R, Fortran and COBOL; the Excel XLL, WebAssembly and Go follow.
- Add the C exports (`double` and `_f32`) and the Python (ctypes) functions for the three-body and covariance functions: `cr3bp_mass_ratio`, `cr3bp_acceleration`, `jacobi_constant`, `lagrange_points`, `cr3bp_angular_rate`, `cr3bp_to_si`, `cr3bp_from_si`, `cr3bp_time_to_si`, `cr3bp_time_from_si`, `state_transition_matrix`, `propagate_covariance` and `propagate_covariance_with_noise`; the other languages follow.
- Add the Excel and Excel XLL `_U` forms of `classical_to_equinoctial` and `equinoctial_to_classical`, generated by `excel/tools/gen_uncertain.mjs`. `sgp4_init` and `sgp4_propagate` have no form with an uncertainty in the C library, so they have none in Excel or Excel XLL.
- Add the modules `three_body` (circular restricted three-body acceleration, Jacobi constant, Lagrange points, unit changes) and `covariance` (two-body state transition matrix and first-order covariance propagation) with oracle rows in `tests/data/three_body.tsv`; existing functions do not change.
- Add the three-body and covariance functions to Go, Ada, WebAssembly and JavaScript, and the Excel add-in (`ORBIT.JACOBI_CONSTANT`, `ORBIT.LAGRANGE_POINTS`, `ORBIT.PROPAGATE_COVARIANCE` and nine more), with tests against `tests/data/three_body.tsv`.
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

- The GitHub `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated on the local machines before merge. Runs for the same ref replace each other, except tags and release branches.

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
