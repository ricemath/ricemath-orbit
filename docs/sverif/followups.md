KEY_TAIL: SVERIF-FIX-1-CHECK-REST-OF-FUNCTIONS
TITLE: SVERIF: extend the fresh-point checks to the functions not yet covered (D1 to D4)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B): the statements D1.2 to D1.24, D2.2 to D2.20, D3 and D4 were SKIPPED. Extend tools/sverif/fresh_points.py and tests/sverif.rs to the struct-valued functions (classical, equinoctial, lambert, propagate, j2, phasing, time_of_flight) and check each statement against the code. No ignored test turns on yet. Files it may change: docs/sverif/report.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh inputs for each struct-valued function, when `cargo test --offline --test sverif` runs, then every component meets the route O bound of tests/common/mod.rs for f64 and f32.
2. Given the report, when it is read, then each of D1.2 to D1.24, D2.2 to D2.20, D3 and D4 shows yes, no or SKIPPED with its evidence.
3. Given a statement that fails, when the report is read, then it has a finding with one proof and an `#[ignore = "SVERIF F<n>: ..."]` test that fails today.

KEY_TAIL: SVERIF-FIX-2-BINDINGS-AND-DOCS
TITLE: SVERIF: read the binding replay tests and the public docs (D5, D6, D7)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B): the statements D5.1 to D5.13, D6.2 to D6.5 and D7.1 to D7.8 were SKIPPED. Read capi/tests/mutants_1_branch.rs, capi/tests/replay.rs, go/*_test.go, go/cgo/ and python/tests/, name each function or error variant a replay test does not cover, and read the doc of each public item for units, range, citation and the f32 rule. Check the stub at src/kepler.rs:519 and run `python3 -I tools/check_specs.py`. Files it may change: docs/sverif/report.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding surface present on the base, when its replay test is read, then the report names every function or error variant it does not cover, or says none.
2. Given each public function, when its doc is read, then the report says whether units, range, citation and the f32 rule are stated.
3. Given src/kepler.rs line 519, when it is inspected, then the report says whether the panic is inside test code.
