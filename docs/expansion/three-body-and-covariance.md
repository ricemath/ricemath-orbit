# Three-body points and covariance propagation (Rust)

Modules `three_body` and `covariance`. Specs: `spec/three_body.yaml`, `spec/covariance.yaml`. Oracle: `tools/oracle/gen_three_body.py` (mpmath, 60 digits) to `tests/data/three_body.tsv`. Tests: `tests/three_body_covariance.rs`, `tests/covariance_finite_difference.rs`.

## Signatures (later tasks for other languages read these)

```rust
// three_body
pub fn cr3bp_mass_ratio<T: Float>(m1: T, m2: T) -> Result<T, Error>
pub fn cr3bp_acceleration<T: Float>(r: [T; 3], v: [T; 3], m: T) -> Result<[T; 3], Error>
pub fn jacobi_constant<T: Float>(r: [T; 3], v: [T; 3], m: T) -> Result<T, Error>
pub fn lagrange_points<T: Float>(m: T) -> Result<LagrangePoints<T>, Error>   // l1..l5: [T; 3]
pub fn cr3bp_angular_rate<T: Float>(mu_total: T, a: T) -> Result<T, Error>
pub fn cr3bp_to_si<T: Float>(state: State<T>, a: T, n: T) -> Result<State<T>, Error>
pub fn cr3bp_from_si<T: Float>(state: State<T>, a: T, n: T) -> Result<State<T>, Error>
pub fn cr3bp_time_to_si<T: Float>(t: T, n: T) -> Result<T, Error>
pub fn cr3bp_time_from_si<T: Float>(t: T, n: T) -> Result<T, Error>
// covariance (Matrix6<T> = [[T; 6]; 6], order x y z vx vy vz)
pub fn state_transition_matrix<T: Float>(state: State<T>, dt: T, mu: T) -> Result<Matrix6<T>, Error>
pub fn propagate_covariance<T: Float>(state: State<T>, cov: Matrix6<T>, dt: T, mu: T) -> Result<Matrix6<T>, Error>
pub fn propagate_covariance_with_noise<T: Float>(state: State<T>, cov: Matrix6<T>, noise: Matrix6<T>, dt: T, mu: T) -> Result<Matrix6<T>, Error>
```

## Measured accuracy

Against the oracle (560 rows, `f64`), the largest error is 5.8 `eps` times the scale (the value, or the largest matrix entry for the matrix rows); the test bound is 64 `eps`. The check values of the task text (L1 to L3 and the five Jacobi constants for `m = 0.01215058560962404`) hold to 1e-11 (the text gives 12 digits). The matrix has determinant 1 and `M(-dt) M(dt)` is the identity to 1e-10 (test). The matrix agrees with central differences of `propagate` to 1e-6 relative (route X). A Monte Carlo sample of 20000 states on a circular orbit (start error 1e-6 in each part) agrees with `M P M^T` to 6 percent on each diagonal entry for 1 orbit and for 10 orbits, which is the sampling error.

## Method notes

- The matrix is the forward derivative of the universal-variable step. The anomaly `chi` gets its derivative from the implicit rule of the Kepler equation, as the `_propagate` forms do. This formula is derived (see the spec), not copied. The slope of the Stumpff functions uses the power series for `|psi| < 1` and `c2' = (1 - psi c3 - 2 c2) / (2 psi)`, `c3' = (c2 - 3 c3) / (2 psi)` otherwise.
- L1, L2 and L3 are found in the distance from the near body, so `m = 3e-6` keeps its digits (test).
- The covariance rule is first order. It holds while the uncertainty is small against the curvature of the orbit.

## Left out, with the reason

- `_u` and `_propagate` forms: the inputs and outputs are vectors and matrices; the scalar forms of `crate::uncertain` do not describe them. The covariance functions are the first-order propagation of the uncertainty.
- `_f32` twins: the functions are generic over `f32` and `f64`; `f32` runs through the same code (smoke test for the matrix).
- Halo orbit design, planet ephemerides, Earth orientation and high-order gravity: use Orekit, Brahe or SatKit.
- The twelve functions are in Rust, Go, Ada, WebAssembly with JavaScript, and the Excel add-in (`ORBIT.*` names; a matrix is a 6 by 6 range). The C library and Python (ctypes) have them too (`capi/tests/three_body_covariance.rs`, `python/tests/test_three_body_covariance.py`); the matrix is passed row-major as `rm_orbit_matrix6.m[36]`.
- Not yet: the Excel XLL (`excel-xll/`) and the languages that still list the names as "Not in this language". Check each language folder for its current line.
