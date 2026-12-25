# Relative motion and low thrust

Search of `src/` before the work: no Clohessy-Wiltshire, Edelbaum, Oberth excess-speed or repeat
ground-track function existed. `maneuver::departure_delta_v` (the burn from a circular orbit to a
hyperbola) was present and is not repeated. `j2::nodal_period` is the nodal period with J2.

## New signatures

Module `ricemath_orbit::relative` (`src/relative.rs`), frame `x` radial outward, `y` along the track,
`z` normal to the orbit, target on a circle with mean motion `n`:

```rust
pub type Matrix6<T> = [[T; 6]; 6];            // state order x, y, z, vx, vy, vz
pub type RelativeState<T> = ([T; 3], [T; 3]); // (position, velocity)
pub fn cw_state_transition<T: Float>(n: T, t: T) -> Result<Matrix6<T>, Error>
pub fn cw_propagate<T: Float>(r0: [T; 3], v0: [T; 3], n: T, t: T) -> Result<RelativeState<T>, Error>
pub fn cw_two_impulse<T: Float>(r0: [T; 3], v0: [T; 3], n: T, tof: T) -> Result<([T; 3], [T; 3]), Error>
pub fn hill_drift_per_orbit<T: Float>(da: T) -> Result<T, Error>
pub fn hill_drift_rate<T: Float>(n: T, da: T) -> Result<T, Error>
```

Module `ricemath_orbit::low_thrust` (`src/low_thrust.rs`):

```rust
pub fn edelbaum_delta_v<T: Float>(v0: T, vf: T, di: T) -> Result<T, Error>
pub fn edelbaum_start_yaw<T: Float>(v0: T, vf: T, di: T) -> Result<T, Error>
pub fn constant_acceleration_time<T: Float>(dv: T, a: T) -> Result<T, Error>
pub fn oberth_excess_speed<T: Float>(v_inf: T, dv: T, rp: T, mu: T) -> Result<T, Error>
pub fn ground_track_shift<T: Float>(period: T, omega: T) -> Result<T, Error>
pub fn repeat_ground_track_semi_major_axis<T: Float>(revs: u32, days: u32, omega: T, mu: T) -> Result<T, Error>
```

Units: lengths `L`, times `t` in s, `n` and `omega` in rad/s, angles in rad, speeds `L/t`.
Errors: `InvalidInput` names the argument (`n`, `t`, `tof`, `r0`, `v0`, `da`, `v0`, `vf`, `di`, `dv`, `a`,
`v_inf`, `rp`, `mu`, `period`, `omega`, `revs`, `days`); `NoValue` for a singular position block in
`cw_two_impulse` (`n tof` near `k pi`, or a root of `8 (1 - cos x) - 3 x sin x` other than 0), for a bound
orbit after the burn in `oberth_excess_speed`, and for a result that is not finite.

## Measured accuracy

Reference: `tests/data/relative.tsv`, made by `tools/oracle/gen_relative.py` (mpmath at 60 digits; no crate
code). The generator also checks the closed-form solution against a Runge-Kutta integration of the
differential equations (1e-12). Error in units of `eps * scale` (`scale` is the value plus the sum of
`|a_i d value / d a_i|`), `f64`, worst row of each function (bound of the test: 64):

| Function | Worst error |
| --- | --- |
| `cw_state_transition` | 1.12 |
| `cw_propagate` | 0.77 |
| `cw_two_impulse` | 10.08 |
| `hill_drift_per_orbit` | 0.34 |
| `hill_drift_rate` | 0.00 |
| `edelbaum_delta_v` | 0.38 |
| `edelbaum_start_yaw` | 0.18 |
| `constant_acceleration_time` | 0.00 |
| `oberth_excess_speed` | 0.47 |
| `ground_track_shift` | 0.00 |
| `repeat_ground_track_semi_major_axis` | 0.30 |

Check values of the task text are tests: `cw_propagate` with `n = 0.00113`, `t = 1700`, `r0 = (100, -250, 40)`,
`v0 = (0.2, -0.1, 0.05)` gives `r = (431.46014095872, -1136.9446519209, 27.838508181995)`; Edelbaum with
`v0 = 7.726`, `vf = 3.0747`, `di = 28.5 deg` gives `5.95097410826`; the determinant is 1 and
`M(t1 + t2) = M(t2) M(t1)` (`tests/relative.rs`).

## Sources

Clohessy and Wiltshire (1960) and Edelbaum (1961): `read: via` the task text; Vallado (2013) and Curtis
(2020): `read: none`. Code written from the equations of the task text; no code of another library read.
The formulas of the Hill drift, `oberth_excess_speed` and `repeat_ground_track_semi_major_axis` are derived.

## Left out, with the reason

- `_u` and `_propagate` forms and `_f32` fixture rows: not written in this task (time limit of one
  session). The functions are generic over `f32` and `f64`; a test calls two of them with `f32`. Each has
  a first-order rule (the derivative of the closed forms); `cw_two_impulse` and `oberth_excess_speed` need
  the seam rule at their `NoValue` edges. Rows are in `docs/uncertainty-scope.md` as "out" until then.
- Languages that have the 11 functions now, `double` and `float` where the language has both: the C library (`capi/`, `docs/c-api.md`), C#, Java, Python (ctypes and pyo3), Perl, MATLAB and Octave, R, Fortran and COBOL. The Excel XLL does not have them: the gate harness needs fixture rows in `tests/fixtures/values.tsv` for each registered function (see `docs/excel-xll.md`). WebAssembly and Go: not yet.
- Elliptic targets, large distances, drag and J2 in the relative motion: a numerical propagator such as
  Orekit is the tool. J2 in `repeat_ground_track_semi_major_axis`: use `j2::nodal_period` to correct.
