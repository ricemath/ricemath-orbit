# Worker notes: ORBIT-PYTHON-PYO3-PYRMORBIT-2 (bloat fix attempt)

Finding: bloat budget, 608 added lines over 400 (functions.rs 335, .pyi 126, parity test 143).
Plan: shrink python/pyo3/src/functions.rs with a declarative macro table, shrink the
parity test by reusing helpers from test_pyo3_errors.py / test_replay.py, and keep the
.pyi stub (owner waived its budget). Then run pytest on python/tests and tools/gate.sh.
- functions.rs 335 -> 282 lines (fields() helper replaces 3 const tables, one-match run(), compact
  Packed/Out); cargo fmt + clippy -D warnings clean.
- parity test 143 -> ~126 lines (shared input constants, CASES dict). Gate running now.
- First gate run GATE GREEN (mid-edit). Further cuts: functions.rs 268, parity test 124;
  without the waived .pyi stub the row adds about 397 lines. Final gate run follows.
- Final gate on the committed head: GATE GREEN; pyo3 error + parity pytest 247 passed in 0.22 s.
- 2026-12-07T22:36:40Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/mutants/5-lambert.md, docs/mutants/6-propagate-kepler.md, docs/worker-notes/demand-7db42ab3713643719edec2ff5eb5f2e8.md, python/pyo3/src/functions.rs, python/pyrmorbit/_native_pyo3.pyi, python/tests/test_pyo3_parity.py, src/lambert.rs, tests/mutants_5_lambert.rs, tests/mutants_6_propagate_kepler.rs.
- 2026-12-07T22:37:40Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/mutants/5-lambert.md, docs/mutants/6-propagate-kepler.md, docs/worker-notes/demand-7db42ab3713643719edec2ff5eb5f2e8.md, python/pyo3/src/functions.rs, python/pyrmorbit/_native_pyo3.pyi, python/tests/test_pyo3_parity.py, src/lambert.rs, tests/mutants_5_lambert.rs, tests/mutants_6_propagate_kepler.rs.
