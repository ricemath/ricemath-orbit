# Worker notes: ORBIT-PYTHON-PYO3-PYRMORBIT-2 (bloat fix attempt)

Plan: the bloat budget is 400 lines; the row adds functions.rs (268), the parity test (124), the stub (126).
Cut functions.rs with a declarative macro table, and shorten the parity test by reusing helpers
(_functions.flatten/build, test_pyo3_errors.ctypes_error/shape). Keep the explicit stub (owner waiver).
Then run cargo build of python/pyo3, pytest python/tests, and tools/gate.sh.

- read diff vs dependency head 583d5cc: functions.rs 268, parity 124, stub 126, lib.rs 3, gate.sh 3.
- rewrote functions.rs (merged packed/packed_out/param/convert macros, State via macro): 268 -> ~230.
- rewrote parity test (outcome by module+name, one slice loop, joined PENDING): 124 -> ~110.
- direct cargo needs approval here; running tools/gate.sh in background instead to check fmt/clippy/tests.
- 2026-12-07T22:41:45Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/mutants/5-lambert.md, docs/mutants/6-propagate-kepler.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-7db42ab3713643719edec2ff5eb5f2e8.md, python/pyo3/src/functions.rs, python/pyrmorbit/_native_pyo3.pyi, python/tests/test_pyo3_parity.py, src/lambert.rs, tests/mutants_5_lambert.rs, tests/mutants_6_propagate_kepler.rs.
- 2026-12-07T22:42:45Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/mutants/5-lambert.md, docs/mutants/6-propagate-kepler.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-7db42ab3713643719edec2ff5eb5f2e8.md, python/pyo3/src/functions.rs, python/pyrmorbit/_native_pyo3.pyi, python/tests/test_pyo3_parity.py, src/lambert.rs, tests/mutants_5_lambert.rs, tests/mutants_6_propagate_kepler.rs.
- 2026-12-07T22:43:45Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/mutants/5-lambert.md, docs/mutants/6-propagate-kepler.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-7db42ab3713643719edec2ff5eb5f2e8.md, python/pyo3/src/functions.rs, python/pyrmorbit/_native_pyo3.pyi, python/tests/test_pyo3_parity.py, src/lambert.rs, tests/mutants_5_lambert.rs, tests/mutants_6_propagate_kepler.rs.
- 2026-12-07T22:44:46Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/mutants/5-lambert.md, docs/mutants/6-propagate-kepler.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-7db42ab3713643719edec2ff5eb5f2e8.md, python/pyo3/src/functions.rs, python/pyrmorbit/_native_pyo3.pyi, python/tests/test_pyo3_parity.py, src/lambert.rs, tests/mutants_5_lambert.rs, tests/mutants_6_propagate_kepler.rs.
- 2026-12-07T22:45:46Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/mutants/5-lambert.md, docs/mutants/6-propagate-kepler.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-7db42ab3713643719edec2ff5eb5f2e8.md, python/pyo3/src/functions.rs, python/pyrmorbit/_native_pyo3.pyi, python/tests/test_pyo3_parity.py, src/lambert.rs, tests/mutants_5_lambert.rs, tests/mutants_6_propagate_kepler.rs.
