KEY_TAIL: SVERIF-FIX-R3-1-STUMPFF-C3-F32-RANGE
TITLE: SVERIF: keep finite f32 Stumpff c3 values in range
SIZE: m
DEPENDS_ON: none
TEXT: F4 (C): `stumpff_c3(-10570.0_f32)` returns NoValue although its value is finite in f32, because an intermediate exp overflows. Turn on the ignored test `core_c3_f32_finite_range_witness` in tests/sverif.rs and make it pass without a change of its bound.
Files it may change: src/stumpff.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given psi = -10570.0_f32, when `core_c3_f32_finite_range_witness` runs without `#[ignore]`, then `stumpff_c3` returns a finite value within 16 epsilon relative of the f64 reference (sinh(s)-s)/s^3.
2. Given the existing stumpff tests and fixtures, when `cargo test --offline` runs, then every test that passed before still passes with unchanged tolerances.
3. Given docs/sverif/report.md, when it is read, then F4 is marked closed with the test name as evidence.

KEY_TAIL: SVERIF-FIX-R3-2-NEAR-PARABOLIC-TIME
TITLE: SVERIF: meet the time bound near the parabolic limit
SIZE: m
DEPENDS_ON: none
TEXT: F5 (C): `time_of_flight(1, 1-sqrt(f64::EPSILON), 0, 0.5, 1)` has an error of about 2.85e-13 against an independent Simpson integral, above the bound 128*eps*condition_scale. Turn on the ignored test `core_near_parabolic_time_integral_witness` in tests/sverif.rs and make it pass without a change of its bound.
Files it may change: src/kepler.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given e = 1-sqrt(f64::EPSILON) on [0, 0.5], when `core_near_parabolic_time_integral_witness` runs without `#[ignore]`, then the time of flight is within 128*eps*condition_scale of the independent integral.
2. Given the existing Kepler time tests and fixtures, when `cargo test --offline` runs, then every test that passed before still passes with unchanged tolerances.
3. Given docs/sverif/report.md, when it is read, then F5 is marked closed with the test name as evidence.

KEY_TAIL: SVERIF-FIX-R3-3-CORE-REMAINING-SUBSETS
TITLE: SVERIF: check the remaining core crossing and identity subsets
SIZE: m
DEPENDS_ON: none
TEXT: F1 (B): the SKIPPED statements and remaining subsets of report.md stay unchecked: D4.21 (full unit-change matrix), D3.1-D3.21 full crossing matrices, D4.8/D4.10/D4.13 identities and D4.22 full subnormal range. D1.24 is handled by SVERIF-FIX-R3-5. No ignored test exists for F1; a new numerical failure gets a new ignored `SVERIF F<n>` test.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the element, Lambert, rate, angle and extension APIs, when tests/sverif.rs runs the unit-change matrix, then every output field scales as D4.21 states.
2. Given the D3 crossing matrices named in report.md, when tests/sverif.rs runs the new crossing tests, then each crossing agrees with its spec or has a new ignored `SVERIF F<n>` test.
3. Given the D4.8, D4.10 and D4.13 identities, when tests/sverif.rs runs them on fresh points, then each identity meets its condition-based bound.
4. Given docs/sverif/report.md, when it is read, then each statement is yes with evidence or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-4-BINDING-ERROR-PATHS
TITLE: SVERIF: witness the remaining binding error and branch paths
SIZE: m
DEPENDS_ON: none
TEXT: F2 (B): the D5 table of report.md still lists binding gaps, for example the Excel XLL replay has no error-path witness (NoConvergence, NullPointer, Panic, UnknownError) and C `lambert_multi` branch spot tests are f64 only. No ignored test exists for F2.
Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, excel-xll/tests/replay.c, excel-xll/tests/harness.c, go/*_test.go, wasm/tests/replay.mjs, python/tests/test_replay.py, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the Excel XLL replay, when its tests run, then each reachable error status is witnessed and each unreachable one is named with a reason in report.md.
2. Given C `lambert_multi`, when the C tests run, then both branches are checked in f32 and f64.
3. Given each binding gap of the D5 table, when report.md is read, then it is closed with a test name or stays named with a reason.

KEY_TAIL: SVERIF-FIX-R3-5-FUNCTION-DOC-PROVENANCE
TITLE: SVERIF: give every core function precision and provenance docs
SIZE: m
DEPENDS_ON: none
TEXT: F3 (B), and F1 D1.24: src/ has 6 `# Precision and provenance` sections for 55 `pub fn` items. Give each public core function local citation provenance and an explicit f32 computation rule. No ignored test exists for F3.
Files it may change: src/*.rs (rustdoc only), tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every `pub fn` in src/, when a new tests/sverif.rs audit test reads its rustdoc, then each one states its f32 rule and citation provenance or links to a section that does.
2. Given the changed rustdoc, when `cargo test --offline --doc` runs, then all doctests pass and no code line outside rustdoc is changed.
3. Given docs/sverif/report.md, when it is read, then F3 is closed with the audit test as evidence, or the remaining items are named.

KEY_TAIL: SVERIF-FIX-R3-6-FRESH-ELEMENT-ROWS-IN-BINDINGS
TITLE: SVERIF: commit fresh element rows and replay them in bindings
SIZE: m
DEPENDS_ON: none
TEXT: F1 (B), D2.3, D2.4, D2.6: `tools/sverif/fresh_points.py` emits fresh O rows for classical_to_delaunay, delaunay_to_classical, flight_path_angle, radius_at_true, speed_at_true, true_at_radius and the three longitude APIs. With these rows committed, `wasm/tests/replay.mjs` fails at its fresh-row shape table (TypeError at line 140). Teach each binding replay that reads the TSV the new functions and their components, commit the generated TSV, and turn on the ignored tests `fresh_element_component_coverage` and `recheck_f1_all_spec_functions_have_fresh_points` in tests/sverif.rs.
Files it may change: tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, wasm/tests/replay.mjs, go/cgo/orbitcgo_test.go, python/tests/test_replay.py, perl/t/10-replay.t, matlab/tests/test_replay.m, excel/tests/replay.test.ts, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the TSV from `python3 -I tools/sverif/fresh_points.py` with mpmath, when it is committed and `cargo test --offline --test sverif` runs, then `fresh_element_component_coverage` and `recheck_f1_all_spec_functions_have_fresh_points` pass without `#[ignore]`.
2. Given the new fresh rows, when each binding replay that reads the TSV runs, then every component of the nine APIs meets its O bound in each exposed precision, or the binding skips the row with a named reason.
3. Given docs/sverif/report.md, when it is read, then D2.3, D2.4 and D2.6 are yes with the test names as evidence.
