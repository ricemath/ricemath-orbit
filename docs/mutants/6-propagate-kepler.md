Mutants not caught before this row: 39; killed by this row: not measured (cargo-mutants could not be run in this session), 21 argued from the new tests; listed as equivalent: 2.

The new tests are in `tests/mutants_6_propagate_kepler.rs`. No line of `src/` is changed.

## Equivalent mutants

| Location | Mutation | Reason |
| --- | --- | --- |
| src/kepler.rs line 80 (`newton`) | `fx > T::ZERO` to `>=` | Line 77 returns when `fx == 0`, so line 80 never sees `fx == 0`. |
| src/propagate.rs line 426 (`secular_positive_angle`) | `signed < T::ZERO` to `<=` | For `signed = ±0` the mutant gives `TAU`, which line 427 maps to `0`, and the real code gives `-0 + 0 = +0`: the same bits. |

## Argued kills (not measured)

| Location | Mutation | Test |
| --- | --- | --- |
| src/propagate.rs line 384 (`propagate_j2_secular`) | `&&` to `\|\|` (col 24 and col 40) | `j2_secular_rejects_a_negative_inclination`: `i = -1` passes the mutated check. |
| src/propagate.rs line 409 (`secular_signed_angle`) | `>` to `==` | `j2_secular_wraps_a_huge_node_into_one_turn`: for `1e300` the round formula leaves a value far outside one turn. |
| src/propagate.rs line 409 (`secular_signed_angle`) | `>` to `>=` | `j2_secular_wraps_two_to_the_52_by_whole_turns_of_the_type`: at exactly `2^52` the real code returns a multiple of 0.5. |
| src/propagate.rs line 417 (`secular_signed_angle`) | `-` to `+`, `-` to `/` | `j2_secular_wraps_odd_multiples_of_pi_to_pi`, if one of the 12000 inputs rounds to `wrapped > PI`. |
| src/propagate.rs line 266 (`new_state`) | `>` to `>=` | `free_fall_from_rest_reaches_the_centre_as_an_error`: at `|r1| = 0` the real code gives the radius error; the mutant divides by 0. |
| src/kepler.rs line 415 (`near_parabolic_time`) | `\|\|` to `&&`; `>` to `==`; `/` to `*` | `time_of_flight_on_a_circle_is_the_angle`: the mutants send `e = 0` to the series, which is not expected to give the exact bits of `nu`. |
| src/propagate.rs lines 155 to 171 (`newton_chi`) | the 13 mutants of the list | `universal_anomaly_of_a_circle_is_the_time` asks for the exact bits `chi = dt`. Not measured; some may survive. |

## Not killed and not shown equivalent

| Location | Mutation | Note |
| --- | --- | --- |
| src/kepler.rs lines 153, 154, 157 (`eccentric_from_mean`) | the 8 seed mutants | They move only the Newton start in `[am, am + e]`; `kepler_roots_satisfy_their_equations` checks the residual but no bits. |
| src/kepler.rs line 163 (`eccentric_from_mean`) | `+` to `*` | The wrong derivative is caught by the safeguard; the root still meets the residual check. |
| src/kepler.rs lines 215, 216, 217 (`hyperbolic_from_mean`) | `/` to `*` (2), `<` to `<=` | Seed changes only. |
| src/kepler.rs line 415 (`near_parabolic_time`) | `>` to `>=` | Differs only at `\|1 - e\| = 1/64` exactly, where both paths give a near time. |
| src/kepler.rs line 423 (`near_parabolic_time`) | `>` to `>=` | Differs only at `\|beta\| D^2 = 1/16` exactly. |
| src/propagate.rs line 266 (`new_state`) | `&&` to `\|\|` | Needs a finite `r1` with `\|r1\|` above `f64::MAX`; in each tried state the Kepler residual or the bracket overflows first. |

## Timeout mutant

src/propagate.rs line 155 (`newton_chi`), `-` to `/`: the loop of `newton_chi` stops after `NEWTON_STEPS = 200` steps, and the bracket loops of `open_bracket` stop after `BRACKET_DOUBLINGS = 2000` steps, so the loop has an iteration limit; the time-out comes from slow test runs, not from an endless loop.
