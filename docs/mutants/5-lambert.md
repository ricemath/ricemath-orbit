Not caught before this row: 23; killed by this row: 3; listed as equivalent: 6; not killed, no independent reference: 14.

`cargo mutants` could not be run in this session, so each mutant was applied by hand, the tests were
run, and the change was undone. Production code is unchanged. Line numbers refer to `src/lambert.rs`.

## Killed

| Location | Mutation | Test |
|---|---|---|
| 150:55 `solve_multi` | `<` to `>` | `mutation_tests::resolved_multi_bracket_returns_the_smaller_residual_end` |
| 150:55 `solve_multi` | `<` to `==` | same test |
| 150:55 `solve_multi` | `<` to `<=` | same test (it finds and checks an exact residual tie) |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| 50:14 `sample` | `<` to `<=` | At `y == 0`, `chi` and `sqrt(y)` are zero, so the time is zero and the residual is `-tof`, the same value the early return gives. |
| 121:26 `solve_multi` | `\|\|` to `&&` | When `mid` equals an end, the update sets that end to itself, so more iterations of the 300-step loop leave `lo` and `hi` unchanged. |
| 161:26 `solve_multi` | `<` to `<=` | A zero residual returns on line 158, so `residual == 0` never reaches line 161. |
| 228:37 `solve` | `<` to `<=` | A zero residual returns on line 225, so `residual == 0` never reaches line 228. |
| 387:20 `transfer` | `>` to `>=` | `tm` is set to exactly `1` or `-1` on line 373, so it is never zero. |
| 417:68 `transfer` | `<` to `<=` | In a multi-revolution transfer, `psi > 4 pi^2`, and `sin` of a nonzero finite float is never exactly zero. |

## Not killed: the change is visible only in rounding, with no independent reference

These mutants change which of two mathematically equal formulas runs, or change the path of the
bracketing method. Hand runs show that the result bits change, but the results stay within the
fixture tolerance and no exact value tells the two apart. At the boundaries of lines 378 and 409,
the mutant is closer to the exact circular velocity than the real code.

| Location | Mutation | What changes |
|---|---|---|
| 54:27 `sample` | `<` to `<=` | At `psi == -1`, the expanded hyperbolic time is used instead of the Stumpff form; both give the same time. |
| 54:47 `sample` | `<` to `<=` | At `a == 0` (not reachable from the public API, because `a == 0` needs collinear ends), only the form of the time changes. |
| 124:33 `solve_multi` | `<` to `<=` | It differs only when the slope is exactly zero at a bisection point; this was not seen in 240 hand cases. |
| 216:48 `solve` | `-` to `+` | Illinois fraction; the guard on line 217 falls back to bisection, which gives a different end in the same bracket. |
| 216:48 `solve` | `-` to `/` | Same as above. |
| 217:40 `solve` | `>` to `==` | The step is nearly always bisection; it gives a different end within the 2 EPSILON bracket. |
| 217:40 `solve` | `>` to `>=` | It differs only when the fraction is exactly the rounded 0.1; no change was seen in the hand cases. |
| 217:49 `solve` | `/` to `*` | The lower guard becomes 10, so the step is always bisection; the same resolution is reached. |
| 217:88 `solve` | `/` to `*` | The upper guard becomes 90; a false-position fraction is already below 1. |
| 236:28 `solve` | `*` to `+` | The Illinois weight changes, which changes only the path. |
| 236:28 `solve` | `*` to `/` | Same as above. |
| 378:31 `transfer` | `<` to `<=` | At `r1 . r2 == 0`, `sin(pi/4)` is used instead of `cos(pi/4)`; the right-angle fixture row stays within tolerance either way. |
| 409:32 `transfer` | `<` to `<=` | At a half-angle cosine of exactly 1/2 (120 degrees), the f and g form is used instead of the radial/transverse form; both are exact formulas. |
| 569:31 `bound_geometry` | `<` to `<=` | At `r1 . r2 == 0`, `sin` and `cos` of the rounded `pi/4` give the same bound in the hand run. |

## Mutants that timed out (over 120 s)

| Location | Mutation | Loop limit |
|---|---|---|
| 216:28 `solve` | delete `-` | Bounded: the fraction is negative, so every step bisects; the bracket loop stops at 2000 and the Illinois loop at 300 steps. |
| 216:37 `solve` | `/` to `*` | Bounded by the same limits of 2000 and 300 steps. |
| 217:75 `solve` | `<` to `<=` | Bounded by the same limits; it differs only at a fraction of exactly 0.9. |
| 217:75 `solve` | `<` to `==` | Bounded by the same limits; nearly every step bisects. |

No changed line can make a loop run with no limit. The time-outs come from slower convergence in
the large test sets, not from an unbounded loop.
