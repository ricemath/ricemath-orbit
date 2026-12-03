Mutants not caught before this row: 55; killed by this row: not measured (cargo-mutants could not be run); listed as equivalent: 2.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/lambert.rs line 161 (`TimeEquation::solve_multi`) | `<` to `<=` in `(residual < T::ZERO) == right` | A zero residual returns at line 158, so the comparison never sees `residual == 0`. |
| src/lambert.rs line 228 (`TimeEquation::solve`) | `<` to `<=` in `residual < T::ZERO` | A zero residual returns at line 225, so the comparison never sees `residual == 0`. |
