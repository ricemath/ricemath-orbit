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

KEY_TAIL: SVERIF-FIX-R5-1-CW-TRANSITION-SMALL-ANGLE
TITLE: SVERIF: keep relative accuracy of the Clohessy-Wiltshire matrix for small n t
SIZE: m
DEPENDS_ON: none
TEXT: F7 (C): `cw_state_transition(n, t)` entry [1][0] = 6 (sin(n t) - n t) loses relative accuracy for n t below about 1e-2 (f64 relative error 1.3e-9 at n t = 5.4e-4; f32 returns 0). Turn on the ignored test `cw_transition_small_angle_witness`. Check the entry [4][0] = 6 n (cos(n t) - 1) and the entries with (4 sin - 3 n t) and (1 - cos) in the same way, and use a series for small n t.
Files it may change: src/relative.rs, tests/sverif.rs, tests/relative.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given n = 1.6984453778138502 and t = 0.0003208948180339685 in f64 and f32, when `cw_transition_small_angle_witness` runs without `#[ignore]`, then entry [1][0] meets the O bound of the fresh row.
2. Given fresh points of `cw_state_transition` with n t from 1e-6 to 1e-2 for every entry of the matrix, when the fresh replay runs, then every entry meets its bound.
3. Given the existing relative tests and fixtures, when `cargo test --offline` runs, then every test that passed before still passes with unchanged tolerances.
4. Given docs/sverif/report.md, when it is read, then F7 is marked closed with the test name as evidence.

KEY_TAIL: SVERIF-FIX-R5-2-NEW-SCOPE-SKIPPED-CHECKS
TITLE: SVERIF: check the uncertainty forms and the remaining new-scope statements
SIZE: m
DEPENDS_ON: none
TEXT: F1 (B): R5 left D2.28 (M P M^T), D2.30 (`lambert_izzo_multi`), D2.31, D3.26 (singular times), D3.27, D3.28 (position at a body), D3.29 (f32 smallest normal), D3.32, D3.33, D3.34, D3.35, D4.24 (determinant), D4.26 (determinant), D4.28, D5.14, D5.15, D6.6 and D6.7 as SKIPPED with the reason "not checked in this row".
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the `_u` and `_propagate` forms of one function per module, when tests/sverif.rs compares value and standard deviation with the plain function and a central-difference derivative, then each meets its bound or has an ignored test naming a finding (D2.31, D3.34, D3.35, D4.28).
2. Given the covariance, CW and CR3BP functions, when tests/sverif.rs runs the determinant, M P M^T, singular-time and body-position cases, then each passes or has an ignored test naming a finding (D2.28, D3.26, D3.28, D4.24, D4.26).
3. Given `lambert_izzo_multi` and the SGP4 error cases, when tests/sverif.rs runs them, then each passes or has an ignored test naming a finding (D2.30, D3.32, D3.33).
4. Given docs/sverif/report.md, when it is read, then each statement named in TEXT is yes, no with a finding, or SKIPPED with a new reason.
