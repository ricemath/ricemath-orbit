KEY_TAIL: SVERIF-FIX-R2-1-CORE-EDGES
TITLE: SVERIF: complete original core edge and property evidence
SIZE: m
DEPENDS_ON: none
TEXT: F1 (B), D1.23, D2.20, D3.1–D3.9, D3.16–D3.18, D3.22, D4.1–D4.3, D4.6, D4.21, D4.22 and D7.4: check the missing subsets named in report.md for anomaly, Kepler, Stumpff, propagation, maneuvers and vectors. Include signed zeros, subnormals, nonfinite inputs, multiple-invalid-field ordering, caller precision, unit changes and Lagrange determinant evidence. Preserve the distinctions between unavailable error witnesses and exercised paths. No ignored test is enabled by this row; F1's extension witness belongs to rows 2 and 3. Keep each new test under 5 seconds and retain every outstanding subset explicitly if a dependent continuation is needed after 40 minutes of writing.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the listed original-core statements and their missing subsets, when tests/sverif.rs runs the new edge tests, then each sampled crossing and invalid-input ordering agrees with the stated spec in both precisions and every uncompleted subset remains explicit in report.md.
2. Given the listed property statements, when tests/sverif.rs runs inverse, oddness, continuity, determinant, rescaling and vector-range checks, then each property meets its condition-based bound without widening tolerances.
3. Given any numerical failure, when the report is read, then it contains the input, independent proof, grade and a failing ignored SVERIF test; protected implementations remain unchanged.

KEY_TAIL: SVERIF-FIX-R2-2-ELEMENT-EVIDENCE
TITLE: SVERIF: add fresh element extension and singularity checks
SIZE: m
DEPENDS_ON: none
TEXT: F1 (B), D2.3, D2.4, D2.6, D3.8–D3.12, D4.8, D4.10: add fresh O components for conic-point, Delaunay and equinoctial-longitude APIs and check the still-missing element boundaries/properties in report.md. Use existing independent tools/oracle definitions, independently rounded inputs, fixture exclusion and unchanged k rules. No ignored test can yet be enabled by this row alone: recheck_f1_all_spec_functions_have_fresh_points also requires row 3. Keep each new test under 5 seconds.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the nine missing conic-point, Delaunay and longitude APIs, when tests/sverif.rs replays generated fresh values, then all scalar/components meet O bounds for independently rounded f64/f32 inputs absent from the reference fixtures.
2. Given element singularities and action/longitude limits, when tests/sverif.rs runs the new edge/property checks, then the documented canonical angles, valid domains, action identities and continuity agree with the specs, with incomplete subsets explicitly retained.
3. Given available X adapters, when the available-X audit runs, then retained values meet its cutoff and adapter failures remain named as unavailable rather than silently passing.

KEY_TAIL: SVERIF-FIX-R2-3-LAMBERT-J2-EVIDENCE
TITLE: SVERIF: add fresh Lambert and J2 extension checks
SIZE: m
DEPENDS_ON: none
TEXT: F1 (B), D2.8, D2.9, D2.12, D2.13, D3.13–D3.15, D3.19–D3.21, D4.13: add fresh O components for J2 periods/secular propagation and Lambert bounds/multirevolution APIs, plus the missing crossing and revolution-count evidence listed in report.md. Use existing independent oracle definitions and unchanged bounds. Turn on recheck_f1_all_spec_functions_have_fresh_points once all 16 missing APIs, including row 2's nine, have fresh evidence; otherwise retain its ignore and exact remaining names. Keep each new test under 5 seconds. Do not correct the protected Lambert X adapter in this tests-only row; report its zero denominator as unavailable.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the seven missing J2 and Lambert APIs, when tests/sverif.rs replays fresh O rows, then every result component meets the existing bound in both precisions, with both Lambert directions and branches represented.
2. Given time minima, geometry/revolution limits and J2 zero-rate/base boundaries, when tests/sverif.rs runs the new edge/property tests, then each checked case satisfies its spec, including independent period/phase revolution counting; any remaining matrix gap is explicit.
3. Given complete element and J2/Lambert fresh coverage, when recheck_f1_all_spec_functions_have_fresh_points is enabled, then it passes with all 49 spec-defined APIs represented; F1 remains open if other evidence is still missing.

KEY_TAIL: SVERIF-FIX-R2-4-C-REPLAY
TITLE: SVERIF: complete C operation replay and error metadata checks
SIZE: m
DEPENDS_ON: none
TEXT: F2 (B), D5.2–D5.4, D5.12, D5.13, D7.3–D7.5: add the 27 missing C replay operations named in report.md in both precisions, using the supplemental generated inputs. Cover metadata/status names, optional details, untouched outputs and concurrency using the existing C test mechanisms. Establish reachable error witnesses or explicitly document why each absent error is unreachable; never equate dispatcher support with a witnessed call. Turn on recheck_f2_c_replay_covers_all_core_functions. Keep each new test under 5 seconds.
Files it may change: capi/tests/replay.rs, capi/tests/mutants_1_branch.rs, capi/tests/smoke.c, capi/tests/threads.c, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all 55 core operations, when C replay runs and tests/sverif.rs enables recheck_f2_c_replay_covers_all_core_functions, then both precision dispatchers exercise every component with exact core transport bits and no missing operation.
2. Given success/failure and repeated/concurrent calls, when the C tests run, then metadata, per-call detail, null-detail handling and untouched failure outputs satisfy the header contract; unexercised error paths remain explicit.
3. Given transport parity results, when report.md is read, then it distinguishes exact-bit replay from independent accuracy and never closes unrelated F2 binding gaps.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-EVIDENCE
TITLE: SVERIF: complete non-C binding evidence and local package staging
SIZE: m
DEPENDS_ON: none
TEXT: F2 (B), D5.1, D5.5–D5.13, D7.1–D7.5, and F1 D7.8: address the per-surface inventory in report.md: Go vector replay/error metadata, cgo metadata/errors, wasm named wrappers and transport misuse, Python/Perl/MATLAB/Excel error fallbacks, and fresh independent binding points. Reuse generated O values rather than calling core to create expectations. Absent APIs and unrepresentable errors need explicit reasons. Resolve the witnessed Octave package-staging conflict: the required checkout-local TMPDIR currently fails build_pkg with output directory must be outside the checkout. Permit isolated target staging while preserving rejection of staging in source paths, and prove that packaging leaves the source tree unchanged. No numerical implementation changes. No ignored test is enabled here; the F2 witness is the C-specific row 4 responsibility. Keep each new test under 5 seconds; if the surface inventory exceeds 40 minutes of writing, retain its exact unfinished surfaces for a dependent continuation.
Files it may change: go/*_test.go, go/cgo/orbitcgo_test.go, wasm/tests/replay.mjs, python/tests/test_replay.py, perl/t/, matlab/tests/, matlab/pkg/build_pkg.m, excel/tests/, excel-xll/tests/, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each present binding's named gaps, when its language replay/metadata tests run, then operation, field order, error and repeated-call behavior meet its public contract, and excluded/unreachable cases have explicit reasons in report.md.
2. Given independently generated fresh O inputs, when the same binding tests replay them in each exposed precision, then every output component meets the unchanged core route bounds without deriving expectations from core calls.
3. Given checkout-local temporary/cache directories, when matlab/tests/test_pkg.m and the full gate run, then package installation passes without changing the source tree or permitting staging in matlab/ source paths.
4. Given the updated inventory, when report.md is read, then it names remaining gaps per surface, including XLL runtime availability, and distinguishes raw transport from named-wrapper coverage.

KEY_TAIL: SVERIF-FIX-R2-6-PUBLIC-DOCS
TITLE: SVERIF: state local provenance and precision contracts
SIZE: m
DEPENDS_ON: none
TEXT: F3 (B), D6.1–D6.5, and F1 D1.24: give all 55 core free functions and shared public items explicit or linked units, domains, citation provenance, caller-type precision rules and checked examples. Correct the C function count and missing binding guide statements inventoried in report.md. Record stale PLAN deferrals without changing the plan. For unavailable upstream inventories retain SKIPPED and the concrete missing source; read no unapproved source and invent no locator. Turn on recheck_f3_function_docs_state_precision_and_provenance. Keep each new test under 5 seconds. This row changes documentation only, even in source files.
Files it may change: src/*.rs (rustdoc only), docs/c-api.md, docs/wasm.md, docs/go.md, docs/python.md, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public function/type/field/constant, when its docs and examples are checked by Rust doctests and the existing binding example tests, then units, domains, applicability, truthful read/locator provenance and actual intermediate precision are stated with a valid example or explicit shared reference.
2. Given the updated local anomaly docs, when tests/sverif.rs enables recheck_f3_function_docs_state_precision_and_provenance, then it passes, and the all-55-functions audit reports each item separately rather than extrapolating from one function.
3. Given stale binding counts, scope deferrals and unavailable upstream inventories, when report.md and the binding guides are read, then corrections or explicit unresolved reasons agree with the actual API without editing PLAN.md or claiming unread source evidence.
