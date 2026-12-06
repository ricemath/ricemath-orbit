Mutants not caught before this row: 29; killed by this row: 16 (argued from the new tests, cargo-mutants was not run here); listed as equivalent: 2.

Killed (16): `newton` lines 85 to 87 (10 mutants) by the three `newton_*` tests in `src/kepler.rs`; `true_from_mean` line 335 and `check_conic` line 352 by `true_from_mean_rejects_*` and `conic_functions_reject_*`; `time_of_flight` line 420 by `time_of_flight_between_equal_angles_is_zero_on_an_ellipse`; `true_at_time` lines 461 and 463 by `true_at_time_wraps_a_circle_after_many_turns` and `true_at_time_gives_plus_pi_not_minus_pi`.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/kepler.rs line 80 (`newton`) | `>` to `>=` in `fx > T::ZERO` | `fx == 0` returns at line 77, so the comparison never sees `fx == 0`. |
| src/kepler.rs line 207 (`hyperbolic_from_mean`) | `<` to `<=` in `b < hi` | When `b == hi` the branch sets `hi = b`, which is the value `hi` already has. |

Not killed, not shown equivalent (11): `eccentric_from_mean` lines 148 (2), 149 (3), 152 (3) and 158 (1), and `hyperbolic_from_mean` lines 205 (1) and 206 (1). Each one changes only the start bracket or the derivative of the safeguarded Newton iteration. Every changed bracket stays valid and the iteration reaches the same root, so the public result differs at most in the last bits, if at all. The step count is not visible through the public API, and the file set of this row does not allow a hook in `src/`. A run of cargo-mutants is needed to show which of these still pass.
