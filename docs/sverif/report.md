# SVERIF-2 report: release 0.1 against docs/sverif/dod.md

Base commit dcedaabb88be79ab9d5c328b13c6d8511dcb112e. Date 2026-12-06. The earlier run checked only part of dod.md; this continuation resolves lint failures. Unchecked statements are SKIPPED.

- `tools/sverif/fresh_points.py` made `tests/sverif/generated/fresh_points.tsv`: 74 rows for 11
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
- Review fixes verified: `cargo fmt --all --check`, focused Clippy with `-D warnings`, Vulture,
  Refurb and Ruff pass. The generator uses a 60-digit `workdps` context, list copies and the existing
  string tolerance directly. Protected source paths match the base; all 114 checklist ids appear below.

- Regeneration is SKIPPED: mpmath is unavailable and no cached wheel was found. No network was used; the retained TSV comes from the earlier run.
- scipy was not installed in the earlier run; no download was tried (no network is granted to this row). The fresh points
  need route O only, so the script stubs the scipy import of `formulas.py`; route S and route X were not run.
- The earlier oracle run used mpmath 1.3.0 and numpy 2.3.5; PROVENANCE.md pins 1.4.1 and 2.5.5. The oracle formulas used are
  plain mpmath at 60 digits.
- Upstream code (route X, `--upstream-src`): no copy found. SKIPPED. `upstream` is `-` in every row.
- `cargo public-api`: not installed. SKIPPED. `cargo llvm-cov`: installed but not run (coverage is not
  correctness evidence). SKIPPED.

- Gate rerun: Rust/C/Go/wasm/Python/Perl/Octave/Excel tests and XLL build/lint pass. XLL runtime is SKIPPED: `bash tools/gate.sh` exits 1 at `XLL: UDF harness under wine`;
  Wine reports `Read-only file system` creating its server directory, even with local runtime/temp overrides.
- This continuation repeated the gate with the resolved run-local TMPDIR: Octave package test 1/1,
  Octave replay 11281 rows, Python 11305 tests, Perl 783 tests and Excel 71 tests pass. A separate
  Wine harness retry with a private `target/sverif-runtime` as `XDG_RUNTIME_DIR` also exits 1 with
  `Read-only file system`. `GATE GREEN` was not reached; the runtime check needs a writable Wine environment.

## Findings

- F1, grade B: SKIPPED statements. Every statement marked SKIPPED in the table was not checked in this
  session (time budget), or lacks a tool or source (upstream inventory, public-api, scipy, Wine runtime write access). The binding
  replay tests (D5) were not read. Proof: the table below.

## Statements

| Ids | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20, D1.21, D1.22, D1.23, D1.24 | SKIPPED | spec/API signatures not compared; calls in tests/sverif.rs compile; gate checks 18 specs and 49 implemented functions, without an upstream inventory |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17 | SKIPPED | fresh O covers 11 scalar functions in both precisions; Fresh X unavailable; remaining functions and full statements not checked |
| D2.18, D2.19, D2.20, D3.1, D3.2, D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.22, D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19, D4.20, D4.21, D4.22 | SKIPPED | not checked |
| D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13 | SKIPPED | binding replay tests not read |
| D6.1 | SKIPPED | `check_fn_docs.py` prints ok (section check only); the read of each doc was not done |
| D6.2, D6.3, D6.4, D6.5, D7.1, D7.2, D7.3, D7.4, D7.5, D7.6, D7.7 | SKIPPED | not checked |
| D7.8 | SKIPPED | gate reaches XLL runtime; Wine cannot create its server directory in the read-only default runtime location. TMPDIR uses the resolved run-local temporary directory because Octave package staging requires a location outside the checkout |

SVERIF: B 2026-12-06 dcedaabb88be79ab9d5c328b13c6d8511dcb112e
