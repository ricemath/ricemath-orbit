Not caught before this row: 52; killed by this row: measurement pending; listed as equivalent: 3.

The production solver is unchanged. Tests cover circular solutions in both precisions,
the derivative against a central difference, the exact parabolic threshold, the
multi-revolution minimum, integer limb conversion, and singular endpoint selection.
Reference velocities follow the exact unit circular orbit, with a rounding bound
that grows with the number of revolutions.

The complete 524-mutant scan was started twice but interrupted to prioritize the
52 supplied survivors within the session limit. A filtered cargo-mutants 27.1.0
run measures those survivors against the final tests, with two workers as required
by the repository CPU limit. No full-scan completion is claimed.

| Location | Mutation | Reason for equivalence |
| --- | --- | --- |
| `src/lambert.rs:161:26` | `<` to `<=` | Zero residual returns before this comparison, so both comparisons see only nonzero residuals. |
| `src/lambert.rs:228:37` | `<` to `<=` | Zero residual returns before this comparison, so both comparisons see only nonzero residuals. |
| `src/lambert.rs:377:20` | `>` to `>=` | `tm` is exactly either positive one or negative one and cannot be zero. |

Remaining measured survivors will be recorded below; surviving a test is not a proof
of equivalence, especially when an iteration change can alter the returned bits.
