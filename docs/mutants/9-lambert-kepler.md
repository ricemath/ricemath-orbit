Not caught before this row: 39; killed by this row: 25; listed as equivalent: 10; not killed and not shown equivalent: 4.

Line numbers are those of the code before this row; the test modules are added at the ends of the files.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/kepler.rs:80:15 (`newton`) | `>` to `>=` | `fx == 0` returns just before this test, so `>=` and `>` agree. |
| src/kepler.rs:154:14 (`eccentric_from_mean`) | `<` to `<=` | At `c == hi` the mutant can only set `hi` to itself or set `lo = hi`, and `newton` sets `lo = x = hi` itself on its first step when `f(hi) < 0`. |
| src/kepler.rs:157:25 (`eccentric_from_mean`) | `>` to `>=` | At `c == lo` the assignment `lo = c` does not change `lo`. |
| src/kepler.rs:217:10 (`hyperbolic_from_mean`) | `<` to `<=` | At `b == hi` the assignment `hi = b` does not change `hi`. |
| src/lambert.rs:50:14 (`sample`) | `<` to `<=` | At `y == 0` every factor of the time contains `y` or `sqrt(y)`, so the residual is `-tof`, the value of the early return. |
| src/lambert.rs:121:26 (`solve_multi`) | `\|\|` to `&&` | A midpoint equal to an end of the bracket was already classified by the sign of its slope (the minimum is inside the interval), so the extra steps leave the bracket as it is. |
| src/lambert.rs:161:26 (`solve_multi`) | `<` to `<=` | A residual of zero returns just before this test, so `<=` and `<` agree. |
| src/lambert.rs:228:37 (`solve`) | `<` to `<=` | A residual of zero returns just before this test, so `<=` and `<` agree. |
| src/lambert.rs:387:20 (`transfer`) | `>` to `>=` | `tm` is exactly 1 or -1. |
| src/lambert.rs:417:68 (`transfer`) | `<` to `<=` | With revolutions, `psi.sqrt() / 2` is at least about pi, and the sine of a non-zero floating-point number is not zero. |

## Not killed

These are not shown to be equivalent.

| Location | Mutation | Reason that no test was found |
|---|---|---|
| src/kepler.rs:157:25 (`eccentric_from_mean`) | `>` to `<` | `lo` acts only when a Newton step falls below it, which exact arithmetic excludes, and the inputs searched gave equal bits. |
| src/kepler.rs:157:25 (`eccentric_from_mean`) | `>` to `==` | The same safeguard as in the line above, with equal bits on the inputs searched. |
| src/lambert.rs:124:33 (`solve_multi`) | `<` to `<=` | It differs only when the computed slope is exactly zero, and no such input was found. |
| src/lambert.rs:217:75 (`solve`) | `<` to `<=` | It differs only when the secant fraction is exactly 0.9; some `f64` results change, but no reference fixes their last bits. |
