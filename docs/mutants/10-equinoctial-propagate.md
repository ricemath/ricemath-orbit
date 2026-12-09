Mutants not caught before this row: 30; killed by this row: 6; listed as equivalent: 6.

# Mutants of `src/equinoctial.rs`, `src/propagate.rs`, `src/classical.rs`, `src/stumpff.rs`, `src/j2.rs` and `src/anomaly.rs`

cargo-mutants 27.1.0 list of commit b795f2df30. The tests of this row are in
`tests/mutants_10_equinoctial_propagate.rs` and in the `#[cfg(test)]` modules of `src/anomaly.rs`
and `src/stumpff.rs`. The cargo-mutants run of this row was not done (the tool needs a permission
that this session does not have); the kills below were checked by reading the code, and the
`c3_large` line by a change made by hand.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `src/anomaly.rs` `beta` | `+` to `*` in `d = 1 + s` | `anomaly::tests::beta_of_the_circle` |
| `src/classical.rs` `state_to_classical` | `nu > pi` to `>=` | `apoapsis_true_anomaly_is_plus_pi` |
| `src/classical.rs` `check_result_vector` | body to `Ok(())` | `classical_to_state_rejects_an_overflowed_position` |
| `src/classical.rs` `delaunay_to_classical` | `big_g > 0` to `>=` | `delaunay_big_g_zero_is_invalid` |
| `src/j2.rs` `nodal_period` | `rate > 0` to `>=` | `nodal_period_with_a_zero_rate_names_the_reason` |
| `src/j2.rs` `apsidal_period` | `rate > 0` to `>=` | `apsidal_period_with_no_rotation_names_the_reason` |

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| `src/equinoctial.rs` `wrap_positive` | `a < 0` to `<=` | Only `a = ±0` changes branch, and then `0 + 2 pi >= 2 pi` gives `ZERO` while the real path gives `(±0).abs() = +0`. |
| `src/equinoctial.rs` `state_to_equinoctial` | `a < 0` to `<=` | Same as `wrap_positive`: `l = 2 pi` becomes `ZERO`, and the real `l = ±0` becomes `l.abs() = +0`. |
| `src/equinoctial.rs` `eccentric_longitude_from_mean` | `residual < 0` to `<=` | `residual == 0` returns on the line before, so the comparison never sees 0. |
| `src/propagate.rs` `secular_positive_angle` | `signed < 0` to `<=` | For `signed = ±0` the real path gives `±0 + 0 = +0` and the mutant gives `2 pi`, which the next test turns into `ZERO = +0`. |
| `src/stumpff.rs` `stumpff_c2` | `psi > 0` to `>=` | The branch is reached only when `abs(psi) > 1`, so `psi` is never 0 there. |
| `src/stumpff.rs` `stumpff_c3` | `psi > 0` to `>=` | Same as `stumpff_c2`: the series returns for `abs(psi) <= 1`. |

## Not killed and not shown equivalent (18)

| Location | Mutation | Reason |
|---|---|---|
| `src/classical.rs` `positive_angle` | `angle < 0` to `<=` | Only `angle = -0.0` tells the two apart: the real code returns `-0.0` (for example `raan` when `hx = -0.0`) and the mutant returns `+0.0`. The other wrap functions return `+0` (`abs`), so the real code may be wrong here; no test pins the `-0.0`. |
| `src/stumpff.rs` `c3_large` | `split + 1` to `split * 1`; to `split - 1` | The new test `c3_large_is_within_a_few_ulps_of_the_oracle` (4 ulps of the fixture oracle) still passes with `* 1` made by hand: at the fixture `psi` the high part still squares exactly. |
| `src/equinoctial.rs` `eccentric_longitude_from_mean` | `eccentric - step` to `+`, `/`; `next > low` to `<`, `==`, `>=`; `next < high` to `<=`, `==`, `>`; `(high - low) * 0.5` to `+` | Each change only moves the guarded Newton step or the bisection point inside a bracket that still closes on the root within 100 steps; the result and the status do not change on the tested inputs, and the step count is not visible. |
| `src/propagate.rs` `newton_chi` | `(next - chi)` to `+` (line 162); `!bisect && ...` to `\|\|`, `(hi - lo)` to `+`, `/`, `>` to `>=` (line 170); `f_next == 0 \|\| ...` to `&&` (line 171) | Each change only alters the bisection schedule or the stop rule; the bracket and the cycle exit still return the same `chi` on the tested inputs, and the step count is not visible. |
