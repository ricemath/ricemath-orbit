# Excel XLL add-in

The native add-in registers `ORBIT` functions for 64-bit Windows Excel.
Inputs are doubles or numeric ranges in row order; results are numbers, text
or spilled arrays. See [the XLL guide](../docs/excel-xll.md) for installation,
existing functions, errors and the Wine harness.

The three-body and covariance functions use these cell layouts:

| Excel function | Arguments in order | Result |
| --- | --- | --- |
| `ORBIT.CR3BP_ACCELERATION` | `r` (3 cells), `v` (3 cells), `m` | Row of 3 normalized rotating-frame accelerations |
| `ORBIT.CR3BP_ANGULAR_RATE` | `mu_total` (m³/s²), `a` (m), both positive | Angular rate in rad/s |
| `ORBIT.CR3BP_FROM_SI` | `state` (6 cells), `a` (m), `n` (rad/s) | Row of 6 normalized state components |
| `ORBIT.CR3BP_TIME_FROM_SI` | `t` (seconds), positive `n` (rad/s) | Normalized time |
| `ORBIT.CR3BP_TIME_TO_SI` | Normalized `t`, positive `n` (rad/s) | Seconds |
| `ORBIT.CR3BP_TO_SI` | Normalized `state` (6 cells), `a` (m), `n` (rad/s) | Row of 6: position in m, velocity in m/s |
| `ORBIT.JACOBI_CONSTANT` | `r` (3 cells), `v` (3 cells), `m` | Dimensionless Jacobi constant |
| `ORBIT.LAGRANGE_POINTS` | `m` | 5 rows by 3 columns: L1 through L5, x/y/z |
| `ORBIT.STATE_TRANSITION_MATRIX` | `state`, `dt`, `mu` | 6 by 6 state transition matrix |
| `ORBIT.PROPAGATE_COVARIANCE` | `state`, `cov`, `dt`, `mu` | 6 by 6 covariance |
| `ORBIT.PROPAGATE_COVARIANCE_WITH_NOISE` | `state`, `cov`, `noise`, `dt`, `mu` | 6 by 6 covariance including process noise |
| `ORBIT.VERSION` | No arguments | C library version as text |

The CR3BP mass fraction `m` is in `(0, 0.5]`. Position and velocity use the
normalized rotating frame; body positions are singular inputs. SI conversion
requires positive separation `a` and angular rate `n`. All numeric inputs must
be finite. Signed times are supported.

Covariance functions use state order `x, y, z, vx, vy, vz`, with position in
one length unit `L`, velocity in `L/t`, signed `dt` in `t`, and positive `mu`
in `L³/t²`. `cov` and `noise` contain 36 cells in row order; each matrix must
be finite and symmetric with nonnegative diagonal. Their entries have units
of the corresponding state component products. The linear covariance model
is valid for small errors about the reference orbit.

Bad range sizes or nonnumeric cells give `#VALUE!`. Invalid mathematical
inputs give `#NUM!`. Results use storage local to the calling thread.

`sgp4_init` returns an opaque `rm_orbit_sgp4` record containing 64 unsigned
64-bit words. Excel numeric cells cannot preserve all such words exactly,
and the XLL has no opaque model handle interface. It therefore has no
standalone initialization UDF; see [language coverage](../docs/language-coverage.md).

The harness replays `tests/data/three_body.tsv` using the same inputs and
bounds as the Rust replay, checks array dimensions and error cases, and
compares `ORBIT.VERSION()` with the linked C library version.
