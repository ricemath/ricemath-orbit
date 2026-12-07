KEY_TAIL: SVERIF-FIX-R4-1-DELAUNAY-F32-RETROGRADE-INCLINATION
TITLE: SVERIF: keep f32 Delaunay inclination inside [0, pi]
SIZE: m
DEPENDS_ON: none
TEXT: F6 (C): f32 `delaunay_to_classical` with L=G=1, H=-1 returns i=`f32::consts::PI`, which is 8.74e-8 above real pi, so `classical_to_state` rejects the output as InvalidInput("i"). Turn on the ignored test `delaunay_f32_retrograde_inclination_witness` in tests/sverif.rs and make it pass without a change of its assertions.
Files it may change: src/classical.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given L=G=1, H=-1 in f32, when `delaunay_f32_retrograde_inclination_witness` runs without `#[ignore]`, then i is at most real pi and `classical_to_state` accepts the output.
2. Given the existing Delaunay tests, fresh rows and fixtures, when `cargo test --offline` runs, then every test that passed before still passes with unchanged tolerances.
3. Given docs/sverif/report.md, when it is read, then F6 is marked closed with the test name as evidence.

KEY_TAIL: SVERIF-FIX-R4-2-CORE-CROSSING-MATRICES
TITLE: SVERIF: check the full core crossing matrices
SIZE: m
DEPENDS_ON: none
TEXT: F1 (B): D3.1-D3.9 and D3.13-D3.21 stay SKIPPED in report.md because the full crossing matrices (extreme values, multiple invalid fields, f32 overflow transitions, endpoint and branch crossings) were not generated. No ignored test exists for this part of F1; a new numerical failure gets a new ignored `SVERIF F<n>` test.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the D3.1-D3.9 statements, when tests/sverif.rs runs the new crossing tests in f32 and f64, then each crossing agrees with its spec or has a new ignored `SVERIF F<n>` test.
2. Given the D3.13-D3.21 statements, when tests/sverif.rs runs the new crossing tests in f32 and f64, then each crossing agrees with its spec or has a new ignored `SVERIF F<n>` test.
3. Given docs/sverif/report.md, when it is read, then each of D3.1-D3.9 and D3.13-D3.21 is yes with a test name or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-3-CORE-ODDNESS-LAGRANGE-COEFFICIENTS
TITLE: SVERIF: check anomaly oddness, Lagrange coefficients and f32 rules
SIZE: m
DEPENDS_ON: none
TEXT: F1 (B): D4.1, D4.2, D4.3 (oddness and signed turns of the anomaly and Kepler solvers), D4.6 (independent reconstruction of the four Lagrange coefficients), D1.23 (placeholder return audit) and D2.20 (coefficient inventory) stay SKIPPED in report.md. No ignored test exists for this part of F1.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh points, when tests/sverif.rs runs the anomaly and Kepler solvers on x and -x and on x plus whole turns, then each result meets the D4.1-D4.3 relation within its condition-based bound.
2. Given fresh propagation points, when tests/sverif.rs rebuilds f, g, fdot and gdot from oracle digits, then each coefficient meets its O bound (D4.6).
3. Given every `pub fn` in src/, when a new audit test reads its source, then no placeholder return and no f64 literal coefficient in a `T` computation is found, or each one is named in report.md (D1.23, D2.20).
4. Given docs/sverif/report.md, when it is read, then D4.1-D4.3, D4.6, D1.23 and D2.20 are yes with evidence or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R4-4-BINDING-REMAINING-GAPS
TITLE: SVERIF: close or name the remaining binding gaps
SIZE: m
DEPENDS_ON: none
TEXT: F2 (B): the D5 table of report.md still names binding gaps after R3-4 (Excel XLL Panic and UnknownError are named unreachable; other rows keep their reasons), and the shared binding guides in docs/ still contain the stale or incomplete statements named in Findings. No ignored test exists for F2.
Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, excel-xll/tests/harness.c, go/*_test.go, wasm/tests/replay.mjs, python/tests/test_replay.py, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each open row of the D5 table, when the binding tests run, then the row is closed with a test name or stays named with a reason that a test in tests/sverif.rs checks.
2. Given the D6 findings on the shared binding guides, when report.md is read, then each finding names the guide file and the statement to correct in a later docs row.
3. Given docs/sverif/report.md, when it is read, then F2 is closed or each remaining gap is named.
