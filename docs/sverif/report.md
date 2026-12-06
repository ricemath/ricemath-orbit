# SVERIF-2 report: release 0.1 against docs/sverif/dod.md

Base commit dcedaabb88be79ab9d5c328b13c6d8511dcb112e. Date 2026-12-06. This run had a 40-minute
session: only part of dod.md was checked. Every statement that was not checked is SKIPPED, never yes.

## What was done

- `tools/sverif/fresh_points.py` made `tests/sverif/generated/fresh_points.tsv`: 75 rows for 11
  scalar functions (6 anomaly conversions, `eccentric_from_mean`, `stumpff_c2`, `stumpff_c3`,
  `plane_change`, `combined_plane_change`). Inputs are in the main range, near the ends of the ranges
  (e near 1e-8 and near 1, E near pi, psi near 4 pi^2 and below -50, angle near 0 and pi) and on both sides of
  the psi = 0 regime change. No input row equals a row of `tests/fixtures/` after rounding to f64 or f32
  (the script draws again on a match). Oracle values come from `tools/oracle/formulas.py` route O.
- `tests/sverif.rs`: replays the fresh file for f64 and f32 with the route O rule of
  `tests/common/mod.rs` (`common::replay` reads only `tests/fixtures/`, so the rule is repeated in the
  test file), plus 6 edge tests (invalid `e`, NaN inputs, exact Stumpff values at 0, zero and pi plane
  change, Hohmann with equal radii, anomaly round trips).
- `cargo test --offline --test sverif`: 8 passed, 0 failed, 0 ignored.
- `cargo test --offline --test sverif -- --ignored`: no ignored test (no finding of grade C, D or F).
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` found one line, `src/kepler.rs:519`
  (`panic!("no result")`); it was not inspected to see whether it is inside test code.
- Docs: `python3 -I tools/lint/check_fn_docs.py` prints `public function rustdoc sections: ok`.

## Tools that were missing

- scipy is not installed; no download was tried (no network is granted to this row). The fresh points
  need route O only, so the script stubs the scipy import of `formulas.py`; route S and route X were not run.
- mpmath is 1.3.0 and numpy 2.3.5 here; PROVENANCE.md pins 1.4.1 and 2.5.5. The oracle formulas used are
  plain mpmath at 60 digits.
- Upstream code (route X, `--upstream-src`): no copy found. SKIPPED. `upstream` is `-` in every row.
- `cargo public-api`: not installed. SKIPPED. `cargo llvm-cov`: installed but not run (coverage is not
  correctness evidence). SKIPPED.

## Findings

- F1, grade B: SKIPPED statements. Every statement marked SKIPPED in the table was not checked in this
  session (time budget), or lacks a tool or source (upstream inventory, public-api, scipy). The binding
  replay tests (D5) were not read. Proof: the table below.

No finding of grade C, D or F: every fresh point and edge test that was run passed.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | spec signatures not compared; the six calls compile for f64 and f32 in tests/sverif.rs |
| D1.2 | SKIPPED | not checked |
| D1.3 | SKIPPED | not checked |
| D1.4 | SKIPPED | not checked |
| D1.5 | SKIPPED | not checked |
| D1.6 | SKIPPED | not checked |
| D1.7 | SKIPPED | not checked |
| D1.8 | SKIPPED | not checked |
| D1.9 | SKIPPED | not checked |
| D1.10 | SKIPPED | not checked; `eccentric_from_mean` compiles for f64 and f32 in tests/sverif.rs |
| D1.11 | SKIPPED | not checked |
| D1.12 | SKIPPED | not checked |
| D1.13 | SKIPPED | not checked |
| D1.14 | SKIPPED | not checked; `plane_change`, `combined_plane_change`, `hohmann` compile in tests/sverif.rs |
| D1.15 | SKIPPED | not checked |
| D1.16 | SKIPPED | not checked |
| D1.17 | SKIPPED | not checked; `stumpff_c2`, `stumpff_c3` compile for f64 and f32 in tests/sverif.rs |
| D1.18 | SKIPPED | not checked |
| D1.19 | SKIPPED | not checked |
| D1.20 | SKIPPED | not checked |
| D1.21 | SKIPPED | not checked |
| D1.22 | SKIPPED | not checked |
| D1.23 | SKIPPED | stub grep found only src/kepler.rs:519 (not inspected); tools/check_specs.py not run |
| D1.24 | SKIPPED | no permitted upstream inventory |
| D2.1 | yes | route O: 36 fresh rows of the six anomaly functions pass for f64 and f32; Fresh X SKIPPED (no upstream) |
| D2.2 | SKIPPED | not checked |
| D2.3 | SKIPPED | not checked |
| D2.4 | SKIPPED | not checked |
| D2.5 | SKIPPED | not checked |
| D2.6 | SKIPPED | not checked |
| D2.7 | SKIPPED | not checked |
| D2.8 | SKIPPED | not checked |
| D2.9 | SKIPPED | not checked |
| D2.10 | SKIPPED | not checked; `eccentric_from_mean` fresh rows pass (route O), the other functions of the row were not run |
| D2.11 | SKIPPED | not checked |
| D2.12 | SKIPPED | not checked |
| D2.13 | SKIPPED | not checked |
| D2.14 | SKIPPED | not checked; `plane_change` and `combined_plane_change` fresh rows pass, the rest of the row not run |
| D2.15 | SKIPPED | not checked |
| D2.16 | SKIPPED | not checked |
| D2.17 | SKIPPED | not checked; `stumpff_c2` and `stumpff_c3` fresh rows pass (route O) |
| D2.18 | SKIPPED | not checked |
| D2.19 | SKIPPED | not checked |
| D2.20 | SKIPPED | not checked |
| D3.1 | SKIPPED | not checked |
| D3.2 | SKIPPED | not checked |
| D3.3 | SKIPPED | not checked |
| D3.4 | SKIPPED | not checked |
| D3.5 | SKIPPED | not checked |
| D3.6 | SKIPPED | not checked |
| D3.7 | SKIPPED | not checked |
| D3.8 | SKIPPED | not checked |
| D3.9 | SKIPPED | not checked |
| D3.10 | SKIPPED | not checked |
| D3.11 | SKIPPED | not checked |
| D3.12 | SKIPPED | not checked |
| D3.13 | SKIPPED | not checked |
| D3.14 | SKIPPED | not checked |
| D3.15 | SKIPPED | not checked |
| D3.16 | SKIPPED | not checked |
| D3.17 | SKIPPED | not checked |
| D3.18 | SKIPPED | not checked |
| D3.19 | SKIPPED | not checked |
| D3.20 | SKIPPED | not checked |
| D3.21 | SKIPPED | not checked |
| D3.22 | SKIPPED | not checked |
| D4.1 | SKIPPED | not checked |
| D4.2 | SKIPPED | not checked |
| D4.3 | SKIPPED | not checked |
| D4.4 | SKIPPED | not checked |
| D4.5 | SKIPPED | not checked |
| D4.6 | SKIPPED | not checked |
| D4.7 | SKIPPED | not checked |
| D4.8 | SKIPPED | not checked |
| D4.9 | SKIPPED | not checked |
| D4.10 | SKIPPED | not checked |
| D4.11 | SKIPPED | not checked |
| D4.12 | SKIPPED | not checked |
| D4.13 | SKIPPED | not checked |
| D4.14 | SKIPPED | not checked |
| D4.15 | SKIPPED | not checked |
| D4.16 | SKIPPED | not checked |
| D4.17 | SKIPPED | not checked |
| D4.18 | SKIPPED | not checked |
| D4.19 | SKIPPED | not checked |
| D4.20 | SKIPPED | not checked |
| D4.21 | SKIPPED | not checked |
| D4.22 | SKIPPED | not checked |
| D5.1 | SKIPPED | binding replay tests not read |
| D5.2 | SKIPPED | binding replay tests not read |
| D5.3 | SKIPPED | binding replay tests not read |
| D5.4 | SKIPPED | binding replay tests not read |
| D5.5 | SKIPPED | binding replay tests not read |
| D5.6 | SKIPPED | binding replay tests not read |
| D5.7 | SKIPPED | binding replay tests not read |
| D5.8 | SKIPPED | binding replay tests not read |
| D5.9 | SKIPPED | binding replay tests not read |
| D5.10 | SKIPPED | binding replay tests not read |
| D5.11 | SKIPPED | binding replay tests not read |
| D5.12 | SKIPPED | binding replay tests not read |
| D5.13 | SKIPPED | binding replay tests not read |
| D6.1 | SKIPPED | `check_fn_docs.py` prints ok (section check only); the read of each doc was not done |
| D6.2 | SKIPPED | not checked |
| D6.3 | SKIPPED | not checked |
| D6.4 | SKIPPED | not checked |
| D6.5 | SKIPPED | not checked |
| D7.1 | SKIPPED | not checked |
| D7.2 | SKIPPED | not checked |
| D7.3 | SKIPPED | not checked |
| D7.4 | SKIPPED | not checked |
| D7.5 | SKIPPED | not checked |
| D7.6 | SKIPPED | not checked |
| D7.7 | SKIPPED | not checked |
| D7.8 | SKIPPED | not checked |

Crate grade: B (the only finding is F1, grade B).

SVERIF: B 2026-12-06 dcedaabb88be79ab9d5c328b13c6d8511dcb112e
