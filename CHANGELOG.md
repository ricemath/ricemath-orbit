# Changelog

## Unreleased

- Private Python package `python/` (ctypes over the C library, not published), with a thread test and a gate-checked example in [docs/python.md](docs/python.md).
- Private WebAssembly module and JavaScript wrapper, with build instructions and a gate-checked Node example in [docs/wasm.md](docs/wasm.md).
- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_orbit.h`, every function in f64 and f32, not published).

## 0.1.0 (not yet published)

- Shared API: sealed `Float` trait for f32 and f64 through libm, `Error`, `State`, `Classical`,
  `Equinoctial`, `Lambert`, `Hohmann`, `BiElliptic`, `J2Rates`, `Direction` and vector helpers.
- Anomalies: `true_from_eccentric`, `eccentric_from_true`, `mean_from_eccentric`,
  `true_from_hyperbolic`, `hyperbolic_from_true`, `mean_from_hyperbolic`.
- Stumpff functions: `stumpff_c2`, `stumpff_c3`.
- Kepler solvers: `eccentric_from_mean`, `hyperbolic_from_mean`, `true_from_parabolic_mean`,
  `parabolic_mean_from_true`, `true_from_mean`.
- Universal variables: `universal_anomaly`, `propagate`.
- Classical elements: `classical_to_state`, `state_to_classical`.
- Modified equinoctial elements: `equinoctial_to_state`, `state_to_equinoctial`,
  `classical_to_equinoctial`, `equinoctial_to_classical`.
- Zero-revolution Lambert transfer: `lambert`.
- Maneuvers: `hohmann`, `bielliptic`, `plane_change`, `combined_plane_change`.
- J2: `j2_rates`, `sun_synchronous_inclination`.
- All 28 orbital functions are re-exported at the crate root, with f64 and f32 fixture replays and
  property tests. [The validation report](docs/validation-report.json) records route O errors and
  route X coverage; the gate checks its committed output against `examples/validation_report.rs`.
- `no_std`, no allocation, libm as the only dependency; lint standard v1 and offline gate.
- [Owner release checklist](docs/release-checklist-0.1.md); publishing remains disabled.
