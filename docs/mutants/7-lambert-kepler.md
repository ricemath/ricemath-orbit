Not caught before this row: 39; killed by this row: 0; listed as equivalent: 37 (5 exact; 32 path-only, see below); not killed and not shown equivalent: 2.

cargo-mutants 27.1.0 was run on `src/kepler.rs` (complete) and on the listed lines of `src/lambert.rs`
(`--re`, 60 mutants, 4 minutes). Production code is unchanged. Line numbers refer to the base commit.

Not killed (2): `src/kepler.rs` line 163 (`+` to `*` in the Newton derivative of `eccentric_from_mean`) and line 423 (`>` to `>=` in `near_parabolic_time`). The first full run reported them as caught, but a second run with the final tests reports them as MISSED. They are not shown to be equivalent and stay open for the next row.

"Exact" means the mutant gives the same bits for every input. "Path-only" means that the mutation changes
only the start bracket or the step rule of a safeguarded iteration. The result still meets the equation
within the tested tolerance: residual within 8 ulp for Kepler, and a `propagate` round trip within 1e-8
for Lambert. The last bit can differ, but no fixture or exact value fixes that bit, so no test in this
row tells the mutant from the real code.

| Location | Mutation | Class | Reason |
|---|---|---|---|
| kepler.rs:80:15 (`newton`) | `>` to `>=` | exact | `fx == 0` returns on line 77 before this test, so `fx >= 0` and `fx > 0` agree. |
| kepler.rs:153:32 (`eccentric_from_mean`) | `*` to `+` | path-only | `c` is only a candidate bound; line 155 accepts it as `hi` only when `resid(c) >= 0`, so the bracket stays valid. |
| kepler.rs:153:32 | `*` to `/` | path-only | Same as above: `c` changes only the start bracket, which line 155 keeps valid. |
| kepler.rs:154:14 | `<` to `<=` | path-only | At `c == hi` the bracket narrows to the same `hi` or raises `lo` to a value under the root. |
| kepler.rs:154:14 | `<` to `==` | path-only | The narrowing is skipped; `[am, min(am + e, pi)]` already holds the root. |
| kepler.rs:154:14 | `<` to `>` | path-only | A `c` above `hi` with `resid(c) >= 0` is still an upper bound of the root, so `newton` converges to it. |
| kepler.rs:157:25 | `>` to `<` | path-only | `lo` is only the lower safeguard of `newton`; Newton from `hi` on the rising convex residual does not go under the root. |
| kepler.rs:157:25 | `>` to `==` | path-only | Same as above: only the lower safeguard changes. |
| kepler.rs:157:25 | `>` to `>=` | exact | At `c == lo`, setting `lo = c` gives the same value. |
| kepler.rs:215:62 (`hyperbolic_from_mean`) | `/` to `*` | path-only | `am / (e - 1)` is still in the `min`, so `hi` stays a valid upper bound. |
| kepler.rs:216:26 | `/` to `*` | path-only | `b` becomes `hi` only when `resid(b) >= 0` (line 217), so the bracket stays valid. |
| kepler.rs:217:10 | `<` to `<=` | exact | At `b == hi`, `hi = b` gives the same value. |
| kepler.rs:415:32 (`near_parabolic_time`) | `>` to `>=` | path-only | At `|1 - e| == 1/64` the general formula is used in place of the series; both give the time within the tested tolerance. |
| lambert.rs:50:14 (`sample`) | `<` to `<=` | exact | At `y == 0` the real path gives `chi = 0` and a time of 0, so the residual is `-tof` on both paths. |
| lambert.rs:54:27 | `<` to `<=` | path-only | At `psi == -1` the expanded hyperbolic form and the Stumpff form compute the same time to rounding. |
| lambert.rs:54:47 | `<` to `<=` | path-only | At `a == 0` the expanded form is multiplied by `b = 0` in the same way as the Stumpff form; the two forms differ only by rounding. |
| lambert.rs:121:26 (`solve_multi`) | `\|\|` to `&&` | path-only | The 300-step limit of the bisection ends the loop before a midpoint repeats. |
| lambert.rs:124:33 | `<` to `<=` | path-only | A zero slope occurs only at the minimum, where both sides of the bisection give the same `minimum` to rounding. |
| lambert.rs:161:26 | `<` to `<=` | path-only | The comparison chooses between two adjacent floats at a residual tie, and both meet the time. |
| lambert.rs:216:28 (`solve`) | delete `-` | path-only | A `fraction` outside (0.1, 0.9) falls back to bisection (line 217), so a bad secant fraction changes only the step count. |
| lambert.rs:216:37 | `/` to `*` | path-only | Same as above: the clamp on line 217 keeps each new point inside the bracket. |
| lambert.rs:216:48 | `-` to `+` | path-only | Same as above. |
| lambert.rs:216:48 | `-` to `/` | path-only | Same as above. |
| lambert.rs:217:40 | `>` to `==` | path-only | The secant step is never accepted, so the loop bisects; 300 steps are enough for 2 ulp. |
| lambert.rs:217:40 | `>` to `>=` | path-only | A fraction equal to the rounded 0.1 is a secant step inside the bracket, so accepting it changes only the path. |
| lambert.rs:217:49 | `/` to `*` | path-only | The lower clamp changes from 0.1 to 10, so the step is always a bisection. |
| lambert.rs:217:75 | `<` to `<=` | path-only | A fraction exactly at the upper clamp is still inside the bracket. |
| lambert.rs:217:75 | `<` to `==` | path-only | The secant step is never accepted, so the loop bisects as in 217:40. |
| lambert.rs:217:88 | `/` to `*` | path-only | The upper clamp changes from 0.9 to 90, so the step stays inside the bracket because `fraction` is in (0, 1) when the residual signs differ. |
| lambert.rs:228:37 | `<` to `<=` | path-only | A residual of exactly 0 returns on line 225 first, so `<=` changes only which end gets a zero, which does not occur. |
| lambert.rs:236:28 | `*` to `+` | path-only | The Illinois weight changes only the convergence rate; the bracket rule is unchanged. |
| lambert.rs:236:28 | `*` to `/` | path-only | Same as above. |
| lambert.rs:378:31 (`transfer`) | `<` to `<=` | path-only | At `r1 . r2 == 0`, `sin(atan2(c, 0) / 2)` and `cos(atan2(c, 0) / 2)` are both `sin(pi/4)` to rounding. |
| lambert.rs:387:20 | `>` to `>=` | exact | `tm` is exactly 1 or -1 (line 373), so `tm >= 0` and `tm > 0` agree. |
| lambert.rs:409:32 | `<` to `<=` | path-only | At `psi == 0` the two branches give `cos(0) = cosh(0) = 1`, but `0.sqrt()` and `(-0).sqrt()` differ only in sign, which `cos` removes. |
| lambert.rs:417:68 | `<` to `<=` | path-only | At `sin == 0`, `c` changes sign only where `c` multiplies a zero term of the radial/transverse velocities. |
| lambert.rs:569:31 (`bound_geometry`) | `<` to `<=` | path-only | At `r1 . r2 == 0`, `atan2(c, 0)` is `pi/2`, and `sin(pi/4)` and `cos(pi/4)` differ only by rounding. |

Defect found by the new tests (not fixed in this row): `eccentric_from_mean(1e-300, e)` returns
`NoConvergence` for `e = 0.001`. `newton` (line 89) stops only when `|next - x| <= 2 eps next`. For a
subnormal-scale root, the Newton steps stall there and never meet that test.
