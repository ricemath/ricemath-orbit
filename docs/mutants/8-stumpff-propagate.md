Mutants not caught before this row: 29; killed by this row: 18; listed as equivalent: 11.

# Mutants of `src/stumpff.rs` and `src/propagate.rs`

cargo-mutants 27.1.0, `-f src/stumpff.rs -f src/propagate.rs`. The tests of this row are in
`tests/mutants_8_stumpff_propagate.rs` and in the `#[cfg(test)]` modules of the two files.

## Equivalent mutants

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/stumpff.rs:84:20` (`stumpff_c2`) | `>` to `>=` | The branch is reached only when `psi.abs() > 1`, so `psi` is never 0 there and `psi > 0` equals `psi >= 0`. |
| `src/stumpff.rs:135:12` (`stumpff_c3`) | `>` to `>=` | The branch is reached only when `psi.abs() > 1`, so `psi` is never 0 there and `psi > 0` equals `psi >= 0`. |
| `src/stumpff.rs:154:19` (`c3_large`) | `+` to `-` | The splitter `2^27 - 1` still cuts `s` into a `hi` of at most 26 significant bits, so `hi * hi`, `2 hi lo` and `lo * lo` stay exact and `q` keeps the same value. |
| `src/stumpff.rs:154:19` (`c3_large`) | `+` to `*` | The splitter `2^27` makes `c = 2^27 s` exact and `hi` is `s` rounded to 26 bits, so the Dekker products stay exact and `q` keeps the same value. |
| `src/propagate.rs:426:39` (`secular_positive_angle`) | `<` to `<=` | For `signed = 0` (or `-0`) the mutant gives `0 + TAU`, which the next test `positive >= TAU` maps to `+0`, the value of the real code. |
| `src/propagate.rs:162:26` (`newton_chi`) | `-` to `+` | `next` and `chi` are in the same bracket on one side of 0, so `abs(next + chi) >= abs(next - chi)`: the step test only stops later, and the bracket-width test then stops on the same root (no test found that sees the extra steps; `newton_chi` does not return its step count). |
| `src/propagate.rs:170:26` (`newton_chi`) | `&&` to `\|\|` | The flag only chooses bisection instead of a Newton step inside the bracket; the bracket keeps the root, so the result meets the same stop rule (no test found; the step count is not returned). |
| `src/propagate.rs:170:33` (`newton_chi`) | `-` to `+` | The flag only chooses bisection instead of a Newton step inside the bracket; the bracket keeps the root, so the result meets the same stop rule (no test found; the step count is not returned). |
| `src/propagate.rs:170:33` (`newton_chi`) | `-` to `/` | The flag only chooses bisection instead of a Newton step inside the bracket; the bracket keeps the root, so the result meets the same stop rule (no test found; the step count is not returned). |
| `src/propagate.rs:170:45` (`newton_chi`) | `>` to `>=` | The flag only chooses bisection instead of a Newton step inside the bracket; equal widths need a step that does not move, which the step test already stops (no test found). |
| `src/propagate.rs:171:38` (`newton_chi`) | `\|\|` to `&&` | Without the 2-ulp stop the loop goes on to the cycle stop at `next == older` within 256 ulps, which returns the same converged root (no test found; the step count is not returned). |
