Not caught before this row: 52; killed by this row: 25; listed as equivalent: 4.

The final targeted results leave 23 unresolved survivors, listed below; this row is partial.

Production code is unchanged. Twelve new tests cover exact circular orbits in both
precisions, derivatives, parabolic and minimum-time boundaries, integer limbs,
representable intervals, singular endpoints, time residuals, and endpoint ties.

cargo-mutants 27.1.0 measured all 52 supplied survivors, then rechecked the missed
mutations after strengthening the tests: 12 caught on the first pass, 11 more on
the second, and 2 more on the last, with no timeouts or unviable mutants.
Both unrestricted 524-mutant scans were interrupted; no full-scan completion is
claimed. Every scan used two workers to respect the repository CPU limit.

| Location | Mutation | Reason for equivalence |
| --- | --- | --- |
| `src/lambert.rs:50:14` | replace < with <= | On the zero-revolution search interval c2 is positive, so y equal to zero gives time zero and the same pair (y, -tof) through either path. |
| `src/lambert.rs:161:26` | replace < with <= | A zero residual returns before this comparison, so both comparisons see only nonzero residuals. |
| `src/lambert.rs:228:37` | replace < with <= | A zero residual returns before this comparison, so both comparisons see only nonzero residuals. |
| `src/lambert.rs:377:20` | replace > with >= | tm is exactly either positive one or negative one and cannot be zero. |

These measured survivors still need a distinguishing test or a proof of equivalence.

| Location | Mutation | Remaining issue |
| --- | --- | --- |
| `src/lambert.rs:54:27` | replace < with <= | This changes the hyperbolic evaluation formula at an equality boundary; agreement within tolerance does not prove identical rounded bits. |
| `src/lambert.rs:54:47` | replace < with <= | This changes the hyperbolic evaluation formula at an equality boundary; agreement within tolerance does not prove identical rounded bits. |
| `src/lambert.rs:121:26` | replace `\|\|` with `&&` | This changes slope bisection at stagnation or zero slope; the current minimum tests do not establish equivalence for every geometry. |
| `src/lambert.rs:124:33` | replace < with <= | This changes slope bisection at stagnation or zero slope; the current minimum tests do not establish equivalence for every geometry. |
| `src/lambert.rs:150:55` | replace < with == | This changes selection between the two final branch coordinates; the current tests do not distinguish every residual tie or ordering. |
| `src/lambert.rs:150:55` | replace < with > | This changes selection between the two final branch coordinates; the current tests do not distinguish every residual tie or ordering. |
| `src/lambert.rs:150:55` | replace < with <= | This changes selection between the two final branch coordinates; the current tests do not distinguish every residual tie or ordering. |
| `src/lambert.rs:216:37` | replace / with * | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:216:28` | delete - | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:216:48` | replace - with + | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:216:48` | replace - with / | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:217:40` | replace > with == | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:217:40` | replace > with >= | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:217:49` | replace / with * | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:217:75` | replace < with == | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:217:75` | replace < with <= | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:217:88` | replace / with * | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:236:28` | replace * with + | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:236:28` | replace * with / | This changes the safeguarded Illinois proposal or weight; the current root tests accept its converged answer, but bit-level equivalence is unproved. |
| `src/lambert.rs:368:31` | replace < with <= | This selects a different half-angle evaluation when the endpoint dot product is zero; the existing accuracy checks do not distinguish the rounded bits. |
| `src/lambert.rs:399:32` | replace < with <= | This switches velocity reconstruction when half_cos equals one half; the two formulas can have different rounding. |
| `src/lambert.rs:407:68` | replace < with <= | This changes the sign guard when the multi-revolution half-angle sine is zero; reachability of that rounded equality remains unproved. |
| `src/lambert.rs:549:31` | replace < with <= | This selects a different half-angle evaluation when the endpoint dot product is zero; the existing accuracy checks do not distinguish the rounded bits. |

The remaining work is to resolve those 23 entries and finish an unrestricted scan.
No production defect requiring a solver change was established.

Focused integration tests, no_std unit tests, and workspace clippy pass; each new
check completes in less than one second. The full gate passes through XLL build
and lint, then Wine cannot create its server socket under read-only
`/run/user/1000/wine`. Writable cache overrides fixed an earlier staticcheck cache
failure, but runtime-directory overrides did not fix Wine. `GATE GREEN` was not
reached; neither the gate nor system configuration was modified.
