Mutants not caught before this row: 13; killed by this row: 0 (not verified); listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| src/equinoctial.rs wrap_positive | `a < 0` to `a <= 0` | At a == 0 the mutant adds TAU, and the next line maps b >= TAU to 0, the same value. |
| src/equinoctial.rs state_to_equinoctial | `a < 0` to `a <= 0` | Same: l = TAU is mapped to 0 by the next comparison, and `l.abs()` removes the sign of -0. |
| src/equinoctial.rs eccentric_longitude_from_mean | `residual < 0` to `<= 0` | A residual equal to 0 returns on the line before, so the comparison never sees it. |

Open: the other 10 mutants (positive_angle, lines 440, 441, 444) are not killed. The Newton and bisection paths reach the same root, so only the count of NoConvergence results differs.
