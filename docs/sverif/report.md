# SVERIF report: release 0.1 against docs/sverif/dod.md

The merged report retains the F1 numerical verification and the subsequent D5–D7 binding/documentation audit. Current fresh-point coverage is described first; earlier counts and gate results are historical. No independent binding accuracy evidence is inferred from parity tests.

## Independent closing recheck (2026-12-31)

Authorized base: `684fa2904b303a665c4d3c05bf36c93662c86aaa`. Current grade: **B**.
This section, the Findings section and the statement table are the current assessment;
earlier rechecks and execution counts below are historical. No implementation,
fixture, tolerance, plan or source licence changed in this recheck.

The word repaired was not accepted as evidence. The focused core command
`nice -n 10 cargo test --offline --locked -j 2 --test sverif --test lambert_izzo --test sgp4 --test relative --test three_body_covariance`
passed respectively 64, 6, 7, 10 and 10 tests, with zero failures or ignored tests.
The SVERIF target took 14.20 seconds. The focused C command
`nice -n 10 cargo test --offline --locked -j 2 -p ricemath-orbit-capi --test replay --test sverif`
passed seven replay tests and the unresolved-separation output/detail/recovery test.
`MW_PROJECT=orbit mw-test --full --test sverif` also passed all 64 tests.
An initial file-list invocation of mw-test attempted pytest collection against Cargo
and failed; it is not counted as validation.

`python3 -I -c 'import mpmath'` succeeds, so no fallback interpreter is needed.
The generator `tools/sverif/lagrange_coefficients.py`, imported with its output
redirected to a temporary file under target/, reproduced all 40 stored rows byte
for byte at 60 digits. The crate was not called to obtain those references.
`python3 -I tools/check_specs.py` reports 25 specs and 78 implemented functions.
`python3 -I tools/bibliography.py --check`, `python3 -I tools/check_fixtures.py`,
`python3 -I tools/check_pages.py` and `python3 -I tools/parts.py --check` pass.
The old command `tools/check_fn_docs.py` is absent; the current path is
`tools/lint/check_fn_docs.py`. Neither spec status nor a documentation-heading
check proves a semantic placeholder or coefficient inventory.

All CHECKED WITH LIMITS statement witnesses in the table were rerun in the
focused suites above. Their sample limits remain, including the uncertainty
seams and multi-revolution geometry limits. D3.29 requires special care:
the fixed code returns NoValue for unresolved tiny-mass collinear coordinates;
it cannot satisfy the literal checklist request for five separated finite points
at f32 MIN_POSITIVE. The regression and C recovery test prove honest failure,
not those impossible coordinates. D3.34 likewise uses the public BadStdDev error,
not the checklist's literal InvalidInput wording. These are explicit limits;
the checklist has not been rewritten to make a pass.

Remaining SKIPPED rows were retried or inspected individually:
D1.23 has passing specs and successful numerical paths but no complete semantic
audit of every generated/handwritten body; D2.20 still lacks a complete
coefficient classification. D1.24 is a source limit: no permitted upstream
inventory is supplied in this offline checkout. Paid standards and denied
licences cannot be used to close it; no unregistered source was read.
D5.14 needs a cross-surface declaration/unsupported-name audit; a token inventory
alone does not establish signatures or exclude binding-only names.
D5.15 records focused current suite execution below, without claiming unrun
surfaces passed. D6.6 needs a per-function audit of the added families: the
55-function F3 witness explicitly excludes those modules and uncertainty forms.
D6.7 is independently rechecked by the bibliography command above.

Current binding execution:

- `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-orbit-capi --test relative --test three_body_covariance --test izzo --test sgp4`: eight tests pass (two per target), covering added-family C replay, errors and published SGP4 vectors.
- After an offline release wasm build and native `fixture_results` generation, `node wasm/tests/replay.mjs target/wasm/fixture_results.tsv target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm` passes 14575 equal-bit rows and 1888 fresh O component/precision checks through raw and named APIs. It includes the public NO_CONVERGENCE witnesses and recovery. The same module passes `wasm/tests/three_body.mjs` (827 rows), `relative.mjs` (567 rows), `izzo.mjs` (agreement), `sgp4.mjs` (vectors/errors) and `tle.mjs` (146 reference rows/examples).
- `GOPROXY=off GOSUMDB=off go -C go test -p 2 -count=1 -run 'TestVectorReplayBothPrecisions|TestRelative|TestCwTransitionSmallAngle|TestThreeBody|TestLambertIzzo' ./...`, with a checkout-local build cache, passes. Its default tags exclude cgo. Separately, after the offline C release build, the same offline environment with `CGO_ENABLED=1 go -C go test -p 2 -tags ricemath_capi -count=1 ./cgo` passes, including its fresh-independent-O subset. Neither pass proves a public Go convergence witness.
- With `PYTHONPATH=python`, bytecode disabled, and `RICEMATH_ORBIT_LIB` and `RICEMATH_ORBIT_RESULTS` pointing to the freshly built C library and native rows, `python3 -m pytest -q -p no:cacheprovider python/tests/test_replay.py` passes 11 tests. This is an existing binding test, not a new Python test. Synthetic error translation is distinct from public-input reachability.
- `MW_PROJECT=orbit mw-test --full --test uncertain_anomaly --test uncertain_j2_kepler --test uncertain_kepler_classical --test uncertain_element_conversions --test uncertain_maneuver_stumpff --test uncertain_part3_propagate --test uncertain_part3_equinoctial --test uncertain_reference_replay` passes all eight targets, including stored independent derivative replay. The initial attempt named absent targets and failed before running tests; it is not a pass.
- `python3 -I tools/sverif/fresh_points.py --check-available-x`: 926 retained, zero dropped, 978 unavailable evaluations. This retries every adapter the command implements; unavailable adapters remain a limit even though the command exits zero. No external upstream comparison was supplied.
- `python3 -I tools/lint/check_fn_docs.py` passes. `python3 -I tools/check_language_functions.py` reports 333 functions in 13 languages; this is a name/token check, not a complete semantic binding audit. `cargo fmt --all -- --check`, `python3 -I tools/lint/check_lints.py`, `python3 -I tools/check_basics.py` and focused `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` pass.

No current execution is claimed for Perl, MATLAB/Octave, Office.js or XLL in this
recheck. Their runtime/build stages are reserved for the factory's full gate;
this is an unrun-stage limit, not an invented missing-tool diagnosis. Their
historical counts and error gaps below remain explicitly limited evidence.
D5.15 is therefore CHECKED WITH GAPS, not a blanket pass across every surface.

The whole gate is reserved for factory validation by this session's rules.
No current `GATE GREEN` result is claimed here. Historical gate failures and
successes below are not results for this base. Grade B is the lowest open grade:
F1 and F2 remain B; F3 through F7 have passing closure witnesses.

## Historical repair evidence (2026-12-31)

This addendum records bounded repairs and remaining work, without assigning a grade. The original acceptance checklist and historical runs remain unchanged. `docs/sverif/followups.md` now gives a disposition for every previously SKIPPED statement, plus F1/F2 and the already repaired F3-F7 witnesses. A disposition marked verification open is not a numerical pass.

Eight new tests in `tests/sverif/closure.rs` cover independent covariance accumulation with noise, phase-volume determinants, all four circular Lagrange coefficients, singular flight times, both body positions, precision extremes for Hill drift, representative uncertainty slopes/deviations, anomaly/solver oddness and signed turns, and shared guide/ledger contracts. Guide and ledger tests first failed on the pre-repair documents, then passed after the edits. Numerical tests extend evidence for existing behavior; no core numerical result changed. The first body-position assertion expected NoValue; the spec requires InvalidInput(r), and the assertion was corrected to that existing contract.

Focused validation: `MW_PROJECT=orbit mw-test --full` selected sverif, the closure target (before it was moved under sverif for package isolation), relative, relative_f32, three_body_covariance, lambert_izzo, sgp4, and all eight uncertainty test targets listed in the worker note; exit 0 in 18 seconds. Bibliography, spec consistency (25 specs, 78 implemented functions), public-function rustdoc and lint-standard checks pass. Focused Clippy passes with warnings denied. Final sverif checks after the move pass: 60 tests, zero failures or ignores in 10.23 seconds; all eight closure tests also pass with no default features. The final helper split is checked again in the worker note. No full gate was run here; factory validation must establish GATE GREEN.

The binding omissions below are historical: `go/vector_test.go::TestVectorReplayBothPrecisions` already checks every vector operation in both types. `wasm/tests/replay.mjs` already invokes every named wrapper alongside raw replay, checks fresh O rows, version/STATUS, unknown names/numbers, arity/type/allocation failures, result clearing and recovery. `python/tests/test_replay.py::test_fresh_independent_o` and `test_error_translation_fallback_and_snapshot` already check fresh rows and injected error translation. `go/cgo/orbitcgo_test.go::TestFreshIndependentO` checks all cgo-exposed functions against fresh O. Presence of those tests is recorded separately from execution; those binding suites have not been run in this repair session.

Panic/UnknownError remain without a real numerical-input witness: no public core input is known to panic, and the current Error variants do not reach the C unknown-error fallback. Synthetic translation tests establish the adapter mapping only. A wasm panic is a trap; NULL_POINTER is not a normal safe-JavaScript caller path. These are API reachability limits, not missing numerical fixture values.

Shared guides `docs/c-api.md`, `docs/wasm.md`, `docs/python.md` and `docs/go.md` now state intermediate precision, numerical-domain delegation and citation provenance explicitly. The older C count of 36 was already 55 at entry; the previous report statement was stale. The 55-function table below describes the original core audit, not the current 78 specified functions. Its citation/precision cells now reflect the already enabled R3-5 documentation witness. Additional-family per-function documentation and shared-item examples remain separate open audits.

## Recheck R5 (2026-12-26)

Base: `649460dee52d857328561e07561e4ac8e141db42`; the earlier check was at `ffc286ea4618cf7c0d4cde2b8befdf444818984e`. Current grade: **C**.
Scope: `src/` grew from 55 to 158 public function names (103 added). `docs/sverif/dod.md` has a new section "Scope added since 2026-12-07" with 44 statements (D1.25 to D1.32, D2.21 to D2.31, D3.23 to D3.35, D4.23 to D4.28, D5.14, D5.15, D6.6, D6.7, D7.9, D7.10); each added name is in one of them. No line of `src/`, `capi/`, `wasm/`, `go/`, `python/`, `spec/`, `tests/fixtures/`, `tests/common/`, `tools/oracle/` was changed.
New fresh points: 138 rows (`edelbaum_*`, `constant_acceleration_time`, `oberth_excess_speed`, `ground_track_shift`, `repeat_ground_track_semi_major_axis`, `hill_drift_*`, `cw_state_transition`, `cw_propagate`, `jacobi_constant`, `cr3bp_acceleration`, `lagrange_points`); the file keeps the 567 older rows byte for byte, so the limit of 400 rows is read as 400 added rows. The generator also had to skip `tle.tsv`, `sgp4.tsv` and `lambert_izzo.tsv` when it reads fixture inputs, and read the `oracle` column of `relative.tsv` and `three_body.tsv`.
Command: `cargo test --offline --test sverif`: 48 passed; 0 failed; 2 ignored (15.6 s). The ignored tests are `delaunay_f32_retrograde_inclination_witness` (F6) and `cw_transition_small_angle_witness` (F7); with `-- --ignored` both fail.
Old statements: all tests behind the old yes rows ran again on the head and pass. The old SKIPPED rows (D1.23, D1.24, D2.20, D3.1 to D3.9, D3.13 to D3.21, D4.1 to D4.3, D4.6 and the others of the table) were not checked again: not checked in this row. They stay SKIPPED with their old reasons; F1 stays open.
Definition note: D3.30 first said that a negative dt is invalid; D4.26 and `spec/covariance.yaml` allow it, so the new statement was corrected before any check (no old statement changed).
Order note: while the signatures were listed, the doc comments of three low-thrust functions and the argument check of `edelbaum_delta_v` were seen before the definitions were written; no other body was read first.
Not checked in this row (SKIPPED in the table): the `_u` and `_propagate` forms against first-order propagation (D2.31, D3.34, D3.35, D4.28), the bindings of the new modules (D5.14, D5.15), the doc audit of the new names (D6.6, D6.7), `lambert_izzo_multi`, the SGP4 error edges, and the CR3BP body-position and singular-time edges.

| Finding | Check and evidence | Status |
|---|---|---|
| F7 (C) | Input: `cw_state_transition(n = 1.6984453778138502, t = 0.0003208948180339685)`, entry [1][0] (`6 (sin(n t) - n t)`). Expected (mpmath, 60 digits): -1.618985126087157e-10. Found (f64): -1.6189851282516488e-10, relative error 1.3e-9; for f32 the entry is 0 where the oracle is -1.6e-10. Second input: n = 0.6947563058839719, t = 0.0009368441570465341: expected -2.7573985330562463e-10, found -2.7573985347632834e-10. The subtraction cancels for n t below about 1e-2. Ignored test `cw_transition_small_angle_witness`. | OPEN, grade C |
| F6 (C) | Unchanged: `delaunay_f32_retrograde_inclination_witness` still fails. | OPEN, grade C |
| F1, F2 (B) | Unchanged; F1 now also covers the SKIPPED rows named above. | OPEN, grade B |

F7, grade C, CLOSED (R5-5): the ignored test names it. The grade is the lowest grade of the open findings: C. Follow-ups: docs/sverif/followups.md (R5 rows).
2026-12-26: F7 closed in code: `cw_state_transition` uses a series for `sin(n t) - n t` and the form `1 + 3 omc`, `1 - 4 omc` (no cancellation); tests `cw_transition_small_angle_witness` (no `#[ignore]`, f32 and f64), Go `TestCwTransitionSmallAngle`, Ada `small-angle transition entry`. The grade line is unchanged; a new check gives the grade.

## Recheck R4 (2026-12-07)

Base: `ffc286ea4618cf7c0d4cde2b8befdf444818984e`, after the R3 fix rows (R3-1 to R3-6). Current grade: **C**.
No source, fixture, oracle module or tolerance changed. Command: `cargo test --offline --test sverif`; output: `39 passed; 0 failed; 1 ignored` (7.1 s). The one ignored test is `delaunay_f32_retrograde_inclination_witness` (F6). Run alone with `-- --ignored`, it still fails: `panicked at tests/sverif.rs: i = 3.1415927`.

| Finding | R4 check and evidence | Status |
|---|---|---|
| F1 (B) | R3-6 committed the fresh O rows of the nine element APIs. `fresh_element_component_coverage` and `recheck_f1_all_spec_functions_have_fresh_points` now run without `#[ignore]` and pass; D2.3, D2.4 and D2.6 are yes. R3-3 tests (`unit_change_matrix_all_api_families`, `equinoctial_fresh_round_trips_and_singular_continuity`, `delaunay_fresh_action_identities_and_limits`, `lambert_multi_zero_revolutions_bit_identical_on_fresh_points`, `extension_conic_delaunay_longitude_crossings`, `vectors_every_f32_subnormal_and_f64_subnormal_binades`) pass. Retry of SKIPPED statements: `python3 -I -c 'import mpmath'` succeeds (mpmath 1.3.0), so the tool is present; the remaining statements are SKIPPED because their full matrices or audits are not written, not because a tool is missing. Still SKIPPED: D3.1-D3.9, D3.13-D3.21 (full crossing matrices), D4.1-D4.3 (oddness and signed turns), D4.6 (Lagrange coefficient reconstruction), D1.23 (placeholder audit), D2.20 (coefficient inventory), D1.24 (no permitted upstream inventory; no network). | OPEN, grade B (narrowed) |
| F2 (B) | No change since R3: the Excel XLL and C `lambert_multi` gaps are closed by R3-4; the other D5 rows stay named with their reasons. | OPEN, grade B |
| F3 (B) | `recheck_f3_function_docs_state_precision_and_provenance` passes, not ignored. | CLOSED (core rustdoc) |
| F4 (C) | `core_c3_f32_finite_range_witness` passes, not ignored. | CLOSED |
| F5 (C) | `core_near_parabolic_time_integral_witness` passes, not ignored. | CLOSED |
| F6 (C) | `delaunay_f32_retrograde_inclination_witness` fails without `#[ignore]` (i = 3.1415927 = `f32::consts::PI`, above real pi). No fix row ran for F6. The code is not changed in this row. | OPEN, grade C |

F6, grade C, OPEN (R4): the ignored test stays ignored and names F6. The grade is the lowest open grade: C. Follow-ups: docs/sverif/followups.md (R4 rows).

## Recheck R3 (2026-12-07)

Base: `351a877a1de264347e84a17998ee79bf99fb7b0a`, after the six R2 fix rows. Current grade: **C**.
No source, fixture, oracle module or tolerance changed. Each open finding was rechecked:

| Finding | R3 check and evidence | Status |
|---|---|---|
| F1 (B) | `python3 -I tools/sverif/fresh_points.py` (oracle 60 digits) emits fresh O rows for the nine element APIs (classical_to_delaunay, delaunay_to_classical, flight_path_angle, radius_at_true, speed_at_true, true_at_radius and the three longitude APIs). With that output committed, `fresh_element_component_coverage` and `recheck_f1_all_spec_functions_have_fresh_points` pass, but `tools/gate.sh` fails in `wasm/tests/replay.mjs` (TypeError at line 140: the fresh-row shape table has no entry for the new functions). wasm/ is outside this row, so the committed TSV stays at the base and both tests stay ignored. | OPEN, grade B. The SKIPPED statements of the table and the "remaining subsets" of R2 below stay unchecked: D2.3, D2.4, D2.6 (nine element APIs, see above), D1.24 (no permitted upstream inventory), D4.21 (full unit-change matrix), D3.1–D3.21 full crossing matrices, D4.8/D4.10/D4.13 identities, D4.22 full subnormal range. |
| F2 (B) | C replay stays enabled and passing. R3-4: the Excel XLL `NoConvergence` and `NullPointer` paths are witnessed by `error_witnesses` (`excel-xll/tests/harness.c`); `Panic` and `UnknownError` are named unreachable with reasons in the D5 table. C `lambert_multi` branches are checked in f64 and f32 by `lambert_multi_branches_both_precisions` (`capi/tests/replay.rs`) and `lambert_multi_branches` (`capi/tests/smoke.c`). Other D5 rows stay named with their reasons (no SVERIF F2 ignored test: no numerical defect was witnessed). | CLOSED for the two named gaps; remaining D5 rows stay named |
| F3 (B) | R3-5: each of the 55 `pub fn` items in src/ (49 specified numerical functions and six vector helpers) now has its own `# Precision and provenance` rustdoc section: arithmetic in the caller's type `T` (an `f32` call keeps `f32` intermediates and result; only an input range check may compare an exact `f64` copy of an input), `read: none` with the spec file of the relation, and `locator: missing`. Every citation in spec/ is `read: none`, so no locator is written. Evidence: `recheck_f3_function_docs_state_precision_and_provenance` now reads the rustdoc of every `pub fn` in src/ (not only true_from_eccentric) and passes; it is not ignored. Only rustdoc lines changed in src/. Remaining item, outside this row's files: the shared binding guides (docs/) still contain the stale or incomplete statements named in Findings. | CLOSED, grade B (core rustdoc) |
| F4 (C) | `cargo test --offline --test sverif core_c3_f32_finite_range_witness` passes, not ignored, bound unchanged (16 f32 epsilon relative to the f64 reference). Fix in `src/stumpff.rs`: the overflow branch evaluates `exp(s) / (2 s^3)` as `e * (e / (-psi s) / 2)` with `e = exp(s / 2)`, and corrects the rounding of `s = sqrt(-psi)` with an exact Dekker product. | CLOSED (2026-12-07), evidence `core_c3_f32_finite_range_witness` |
| F5 (C) | Same run: `core_near_parabolic_time_integral_witness` fails with time=0.13044565663746335, integral=0.13044565663774801, error=2.8466118351389014e-13. Fix row ORBIT-SVERIF-FIX-R3-2 (below): `src/kepler.rs` `time_of_flight` now uses a series in D=tan(nu/2) when 0<\|1−e\|≤1/64. Evidence: `core_near_parabolic_time_integral_witness` runs without `#[ignore]` and passes with its bound unchanged. | CLOSED, test `core_near_parabolic_time_integral_witness` |

`cargo test --offline --test sverif` passes 37 tests with 3 ignored (F1: `fresh_element_component_coverage`, `recheck_f1_all_spec_functions_have_fresh_points`; F6: `delaunay_f32_retrograde_inclination_witness`). F4 and F5 are closed. Each ignored test names an open finding. Follow-ups: docs/sverif/followups.md (R3 rows).

### F5 fix (ORBIT-SVERIF-FIX-R3-2, 2026-12-07)

F5 is CLOSED. Evidence: `core_near_parabolic_time_integral_witness` in tests/sverif.rs, enabled, bound
128*eps*condition_scale unchanged. Cause: near e=1 the mean anomaly difference is divided by a small
mean motion n, which magnifies its rounding error. Change: in `time_of_flight`, when 0<|1−e|≤1/64 and
|beta|D²≤1/16 at both ends (beta=(1−e)/(1+e), D=tan(nu/2)), the time from periapsis is the integral of
dt/dnu=sqrt(p³/mu)/(1+e cos nu)² in D, summed as the binomial series
sqrt(p³/mu)(2/(1+e)²) Σ (k+1)(−beta D²)^k (D/(2k+1) + D³/(2k+3)); its k=0 term is Barker's equation.
Other inputs, and e=1 exactly, use the unchanged path. `cargo test --offline` passes with no fixture or
tolerance change. Follow-ups: docs/sverif/followups.md (R3 rows).

## C replay repair R2 (2026-12-06)

The C portion of F2 is repaired: `recheck_f2_c_replay_covers_all_core_functions`
is enabled. `capi/tests/replay.rs::all_operations_replay` executes all 55 core
operations successfully in each precision, using the original generated files,
all nine supplemental generated file pairs, and six vector probes whose inputs
come from an existing generated Lambert row. There are 5648 f64 and 5633 f32
rows, including the vector probes. Each successful call compares every scalar,
vector and record component with exact core transport bits. This is transport
parity, not independent numerical accuracy or fresh independent points (D5.12).
No fixtures, tolerances or production code change. Other F2 binding gaps stay open.

Given generated inputs, when `all_operations_replay` and the enabled F2 check run,
then both precision dispatchers witness successful calls of every operation.
Given success, failure and concurrent calls, when `input_checks`, `metadata`,
`concurrent_replay`, `no_convergence_witness` and the C smoke test run, then
optional per-call details, status names, version and untouched failure outputs
satisfy the tested header contract. Given these results, this report distinguishes
transport parity from independent accuracy and retains the other binding gaps.

The replay independently constructs expected error-detail records from core error
fields/reasons and the test's argument-position map; it does not use the C fault
mapper to compute expected details. Null required pointers are tested for every
operation. All replay calls are repeated with null details, including successes;
input checks cover NaN and both infinities in checked floating inputs. Invalid
Lambert directions and multi-revolution branch flags are tested in both precisions.
The C smoke test reuses a poisoned detail through invalid-input, success, no-value
and null-output calls in both precisions, checking success clears all 208 bytes
and failures preserve outputs. `concurrent_replay` runs four callers with separate
output/detail storage over every operation and generated error category, twice.
These are observed calls, not proof of every source-level write ordering.

Error witnesses are explicit: generated rows produce InvalidInput and NoValue;
`input_checks` produces NullPointer; `no_convergence_witness` calls
`hyperbolic_from_mean(MAX, 1 + EPSILON)` in both precisions and observes
NoConvergence, its exact reason, preserved scalar output and null-detail parity.
The finite inputs overflow the initial upper estimates; this witnesses the
iteration-limit path without asserting an accurate numerical result.
Panic has no supported input witness: std boundaries catch internal panics, while
the current safe arithmetic core exposes no panic-injection argument. Its existing
internal `panic_detail` unit test injects a closure panic; that is not a public C
operation witness. A panic caused by a future defect is not proven impossible;
no_std has no catch-unwind recovery. UnknownError is unreachable with the current
core enum (InvalidInput, NoValue, NoConvergence); its wildcard is future-variant
protection. Metadata lookup of kinds 3/5/6 does not count as an error-call witness.

## R3-3 remaining core subsets

Date 2026-12-07. Tests only; implementation, specs, fixtures and generator unchanged. New tests in `tests/sverif.rs` (f64 and f32): `unit_change_matrix_all_api_families` (D4.21), `equinoctial_fresh_round_trips_and_singular_continuity` (D4.8), `delaunay_fresh_action_identities_and_limits` (D4.10), `lambert_multi_zero_revolutions_bit_identical_on_fresh_points` (D4.13), `extension_conic_delaunay_longitude_crossings` (D3.10-D3.12), `vectors_every_f32_subnormal_and_f64_subnormal_binades` (D4.22). `cargo test --offline --test sverif`: 35 passed, 5 ignored.

F6, grade C, CLOSED (R5-5): f32 `delaunay_to_classical` with L=G=1, H=-1 returns i=`f32::consts::PI`, 8.74e-8 above real pi, outside [0, pi]; `classical_to_state` then rejects it. Ignored witness `delaunay_f32_retrograde_inclination_witness`. D3.1-D3.9 and D3.13-D3.21 full matrices stay SKIPPED with the reasons in the statement table; D1.24 is handled by SVERIF-FIX-R3-5.
2026-12-26: F6 CLOSED in Rust, Go and Ada classical: tests `delaunay_f32_retrograde_inclination_witness` (no `#[ignore]`), `state_to_classical_retrograde_inclination_in_range`, `delaunay_f64_retrograde_inclination_in_range`, Go `TestRetrogradeInclinationStaysInRange`, Ada `Test_Retrograde_Inclination`. Still open: Ada `sun_synchronous_inclination` is not clamped. The grade line is not changed.

## R2 original-core edge and property evidence

Current grade: **C**. F1–F3 remain open at grade B. New F4 and F5 are
numerical witnesses, each grade C, OPEN; implementations remain unchanged.
The R1 and earlier results below are historical. No existing ignored witness
was enabled, and no fixture, oracle generator, tolerance or implementation changed.

New tests in `tests/sverif.rs` run each generic suite for f64 and f32. Inputs
are constructed edge/property probes, not manually entered oracle fixtures.
The existing fresh O replay still uses its unchanged condition-scale bounds.
Property multipliers are 16 (vector/series), 64 (anomalies/maneuvers), or 128
(propagation/elements/time), matching the existing module/spec factors.
Inverse scales include the inverse derivative; they do not imply relative accuracy
for ill-conditioned angles. Time continuity compares fixed p and true anomaly,
not the differently normalized mean anomalies of the three conics.

| Statements | New evidence (test name in tests/sverif.rs) | Explicit remaining subsets |
|---|---|---|
| D1.23, D2.20 | Existing fresh-component replay exercises every original scalar and result component; new properties exercise nonconstant successful paths. Reviewed original anomaly/Stumpff/universal formulas use caller-type arithmetic, integer/rational coefficients and Float constants; real-pi input comparisons intentionally widen only to test domain membership. | A semantic placeholder/coefficient inventory of all extension implementations remains unavailable; these global claims remain SKIPPED. |
| D3.1–D3.3 | `core_edge_invalid_order_both_precisions`: NaN and both infinities in every scalar argument of the original anomaly/Kepler, Stumpff, universal-anomaly, four maneuver APIs; progressively repaired prefixes prove first-invalid ordering. Propagate r/v/dt/mu and zero radius order are exercised. `core_signed_zero_and_subnormal_scalar_inputs` covers ±0, ±smallest subnormal and ±MIN_POSITIVE in scalar maps. | Not all combinations of invalid fields, finite maximum magnitudes, normal/subnormal transitions or all 49 extension APIs. Tiny scalar outputs are checked for finiteness/circular identity, not independent relative accuracy. |
| D3.4, D3.5, D4.1–D4.3 | `core_anomaly_inverse_oddness_turns_and_parabolic_crossing`: all six anomaly maps, elliptic/hyperbolic/Barker solver oddness, forward/inverse samples; e=0, epsilon, 1−epsilon and 1+epsilon; signed turn relation for elliptic maps and solver. Hyperbolic asymptotes crossed on both sides; time continuity at e=1±sqrt(eps) and moderate-e time inversion. | Extreme finite anomaly/mean magnitudes, every principal-turn endpoint and precision overflow crossing remain unswept. Near-parabolic time accuracy has F5; arbitrary mean-anomaly conic continuity is not claimed. |
| D3.6 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_stumpff_joins_and_precision_overflow. Limit: both sides of -1, 0 and 1, independent 24-term recurrence, and logarithmically bracketed overflow in each precision. The 4% psi offset avoids threshold-rounding ambiguity. |
| D3.7, D4.6 | `core_propagation_determinant_conservation_and_units`: alpha negative/zero/positive, rv negative/zero/positive, both dt signs and short arcs; pure radial inward/rest/outward reversal separately. Four Lagrange coefficients are recovered by solving the initial r/v basis from output components; f*gdot−fdot*g=1, energy and angular momentum use 128 eps with product/state scales. | Long-period, collision-adjacent radial and extreme scaling cases remain unswept. Coefficient reconstruction is independent of the universal-variable formulas but still a P test, not an independent trajectory oracle. |
| D3.8, D3.9 | `core_classical_equinoctial_and_time_domain_crossings`: circular/equatorial/near-retrograde states, e below/equal/above one, state agreement; signed hyperbolic inside/outside asymptotes; exact w positive/zero/negative, exactly retrograde/radial rejection; progressively repaired element fields prove ordering. | Every w=0 longitude, exact rounded inclination endpoint and all conversion range/singularity combinations remain unswept. |
| D3.16, D3.17 | `core_maneuver_endpoints_limits_and_units`: zero/tiny/near-pi and caller-rounded pi plane changes, negative/outside angle rejection, equal/adjacent/reversed radii, rb=max(r1,r2) limit, phasing ±2pi inside/outside, apsis positivity crossing and phase/revs order. | All phasing revolution-count boundaries, exact real-2pi representation cases, departure/rendezvous extreme ranges and every bielliptic rb crossing remain unswept. |
| D3.18 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_classical_equinoctial_and_time_domain_crossings; core_near_parabolic_time_integral_witness. Limit: inside/outside each open-orbit asymptote and e below/equal/above one, signed times and period round trips; finite samples. |
| D3.22, D7.4 | Existing InvalidInput plus new explicit NoValue asymptote/radial/retrograde/overflow paths execute. Two new numerical failures were observed before ignoring their witnesses. | No reproducible public-call NoConvergence input was established. Source branches or recognized error codes are not evidence of execution; binding error coverage remains separate and incomplete. |
| D4.21 | Propagation and Hohmann (R2) and the R3-3 `unit_change_matrix_all_api_families` matrix over element, Lambert, rate, angle and extension APIs. | Extreme-magnitude rescalings are not swept. |
| D4.22 | yes | R3-3 `vectors_every_f32_subnormal_and_f64_subnormal_binades`: every f32 subnormal gives exact axis norms, cross antisymmetry, orthogonality and dot symmetry; 3:4:5 norm exact for the 2^21 smallest; every f64 subnormal binade with four mantissas. FMA/operation order is not discriminated by these tests. |

F4, grade C, CLOSED 2026-12-07 (evidence: `core_c3_f32_finite_range_witness` passes, not ignored; see the R3 table above). Original finding: `stumpff_c3(-10570.0_f32)` returns NoValue even though
its result is representable. Independent proof in
`core_c3_f32_finite_range_witness`: widen that exactly representable input to f64,
compute s=sqrt(10570), and evaluate (sinh(s)−s)/s³ in f64. The reference is
finite and below f32::MAX. The implementation instead evaluates exp(s−3 ln s)
before halving it: the intermediate overflows. The ignored witness requires a
finite result and the 16-epsilon relative bound. This is a range loss,
not an unavailable mathematical value. No production correction is authorized.

F5, grade C, OPEN at R2 (CLOSED by ORBIT-SVERIF-FIX-R3-2, see the F5 fix section above): `time_of_flight(1, 1−sqrt(f64::EPSILON), 0, 0.5, 1)`
returns approximately 0.13044565663746335; independent time integration gives
approximately 0.130445656637748. The error is about 2.85e−13, exceeding
128*eps*condition_scale (less than 2.3e−14). The input is well conditioned physically:
dt/dnu=1/(1+e cos nu)^2 on [0,0.5]. The condition scale is bounded by
5*t + 0.5*dt/dnu at the endpoint: t, p and mu contribute 3*t, and
the eccentricity contribution is at most 2*t on this interval.
`core_near_parabolic_time_integral_witness` uses compensated composite Simpson
with 4096 panels, calling no crate formula for its reference. On this interval
1+e cos(nu)>1 and its first four derivatives have magnitude ≤1;
differentiating its inverse square bounds the fourth derivative by
120+144+18+24+2=308. Simpson truncation is at most
(0.5/180)*(0.5/4096)^4*308 < 2e−16; compensated rounding and elementary
f64 evaluation remain well below the stated 128-epsilon bound. Near-parabolic
round-trip discrepancy prompted this independent check; the witness tests time
itself, rather than attributing all error to one leg of a round trip.

R2 focused validation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`
passes 21 tests, 5 ignored, in 0.05 seconds; each new test is below five seconds.
Strict focused Clippy passes with `-D warnings`; rustfmt and diff whitespace checks
pass. Running each new witness by its exact name with `--ignored --exact` exits
101 in 0.00 seconds, as expected. All three original ignored witnesses remain.

Both new witnesses failed when first run without ignores. They remain executable
by filtering each full test name with `--ignored --exact`; no previously ignored
F1–F3 test was changed.
These are test-only findings; sampled passing properties do not close F1's
extension witness, which belongs to the other R2 rows. Outstanding subsets above
remain explicit for continuation; no task plan, board, Petri net or service changed.

## Recheck R1 (2026-12-06; historical execution counts)

Base: `90d7348585da44977daeb88e231c949a289c863d`. Current grade: **B**.
F1, F2 and F3 remain open; none is a witnessed numerical implementation defect.
The earlier passing audit tests prove that gaps were documented, not that they were repaired.
There were no ignored tests on entry. Three new executable gap witnesses were first run
without ignores: all three failed in 0.01 s. They now retain the open finding IDs:

| Finding | Current evidence and ignored test in tests/sverif.rs |
|---|---|
| F1 | `recheck_f1_all_spec_functions_have_fresh_points`: compares the 49 spec names with stored fresh rows; 16 names missing. Original 28 APIs and five extensions retain passing fresh O evidence. |
| F2 | C recheck enabled and passing after R2; 55 successful operations per precision. Other binding/error gaps remain open below. |
| F3 | `recheck_f3_function_docs_state_precision_and_provenance`: the complete local rustdoc of true_from_eccentric lacks citation read/locator and an f32 rule. The existing all-55-functions documentation table remains applicable. |

`nice -n 10 cargo test --offline --locked -j 2 --test sverif` now passes 13 tests, with three ignored finding witnesses, in 0.02 s. `-- --ignored` reproduces all three failures in 0.01 s (expected exit 101). The new report/follow-up consistency test first failed against the old report, then passed after the R1 edits.
New gap witnesses are coverage/documentation checks, not evidence of wrong numerical results.
No production correction is made by this recheck. The six R2 follow-ups partition the
remaining numerical, binding and documentation work; their parent findings stay open.

The system isolated Python lacks mpmath. The prescribed isolated verification environment
successfully imports mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1. Running
`python -I tools/sverif/fresh_points.py` there into a temporary output and comparing all
non-comment TSV dictionaries with the stored file gives **330 identical rows, every column**.
The stored numpy 2.3.5 header remains historical; pinned numpy 2.5.5 reproduces its data.
No generated or release fixture was edited. This closes the package-availability portion
of F1; it does not close its missing-function or edge/property evidence.

`python -I tools/sverif/fresh_points.py --check-available-x` now calls the existing
independent numpy/scipy adapters at separately rounded inputs, without calling the crate.
It reports **554 retained, 0 dropped, 106 unavailable** component/precision evaluations.
Retained values satisfy `abs(X-O) <= 1e-6*scale`; the core's O comparisons separately pass.
Unavailable: equinoctial_to_state (24, no X adapter), true_from_mean (32, no X adapter),
Lambert (48, ZeroDivisionError at the existing X search endpoint), hyperbolic_from_mean
(2, the existing float64 adapter raises OverflowError). These are oracle limitations,
not witnessed core defects. All other stored functions have retained X values for every row.
No upstream inventory or source text is present in the permitted inputs; network is prohibited.
D1.24 remains SKIPPED. No external citation locator is invented.

R1 evidence ledger for every retained SKIPPED statement:

| Statements | Recheck and remaining reason |
|---|---|
| D1.23, D2.20 | check_specs.py reports 18 consistent specs, 49 implemented functions; check_fn_docs.py passes. The panic witness remains test-only. Full placeholder semantics and coefficient classification are not established by these commands, so retain SKIPPED. |
| D2.3, D2.4, D2.6, D2.8, D2.9, D2.12, D2.13 | The new F1 witness lists exactly the 16 missing extension APIs. Their ordinary reference replay passes in the gate, which still does not provide fresh O inputs. |
| D3.1–D3.21 | Existing module edge tests pass in default/no_std gate runs. Re-read anomaly, Kepler, conic-point and longitude edge tests: individual endpoint/error cases do not establish the all-argument matrix or every crossing claimed by these rows. Their precise missing subsets remain in the statement table; no exhaustive sweep was added. |
| D4.1–D4.3 | Re-read anomaly elliptic/hyperbolic and Kepler oddness tests. They cover selected maps/precisions, not every solver's oddness, signed turns or continuity across the parabola. |
| D4.6, D4.8, D4.10, D4.13, D4.21, D4.22 | Existing properties pass; the reviewed propagation, element, multirevolution and vector tests still do not establish the missing coefficient, continuity, action-limit, revolution-count, unit-rescaling or subnormal sweeps named in these rows. |
| D5.1–D5.13, D6.1–D6.5, D7.1–D7.5 | `git diff --quiet cbef8a2c2690e2531c169fb5e42a8d671bff3984 HEAD -- src capi wasm go python docs/c-api.md docs/wasm.md docs/go.md docs/python.md` exits 0. The audited source/guide gaps below are unchanged; passing inventory tests reproduce the C omissions and all 55 doc assessments. Transport parity is still not independent binding accuracy. |

D1.22, D4.9 and D4.11 now have sufficient build/source/property evidence and are marked yes.
No finding is closed as a whole. Missing evidence is retained explicitly rather than inferred
from a green compilation. Historical gate results below describe previous runs only.

R1 validation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`
passes 13 tests, 3 ignored, in 0.02 s. Focused Clippy with `-D warnings`, rustfmt,
Ruff baseline/FURB, lint-standard and fixture-MANIFEST checks pass. Compared with
the base, only the four allowed verification paths and required worker note differ;
stored fresh points and every protected source/spec/fixture path are unchanged.
`recheck_report_and_followups_agree` checks the current finding grades, trailing
marker and R2 block format; all ignored tests explicitly name an open finding.

The required full-gate command was run with `TMPDIR="$PWD/target/sverif-tmp"`
and `XDG_CACHE_HOME="$PWD/target/sverif-cache"`. It exits **1** in Octave:
`test_pkg.m: 0/1 passed`. Default/no_std Rust tests, 56 doctests, microcontroller
builds, specs/fixtures/lints, C smoke (258 checks), Go race/cross builds, wasm
(11281 equal-bit rows), Python (11305 tests) and Perl (783 tests) pass beforehand.
Octave docs/errors/part1 tests pass, and its replay checks 11281 rows with zero
differences. Excel and XLL are not reached in this R1 gate run; their historical
results below are not new validation.

Direct retry, with the same TMPDIR and
`octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/tests'); test('matlab/tests/test_pkg.m', 'verbose');"`, prints:

```text
!!!!! test failed
error: build_pkg: output directory must be outside the checkout
```

The verbose driver itself exits 0 despite that failure; the gate correctly exits 1.
This is the conflict between the required checkout-local staging environment and
the package builder's outside-checkout constraint, not an O/replay discrepancy.
The follow-up binding row includes this delivery blocker. No gate, package builder,
temporary-directory rule or protected path was altered to bypass it. GATE GREEN
cannot be claimed for this run.

## Historical merge validation (2026-12-06)

The resolved `tests/sverif.rs` retains the three documentation/binding audit tests and `fresh_component_coverage`. `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes all 12 tests, with no ignored tests, in 0.02 s. `cargo fmt --all -- --check`, `git diff --check` and conflict-marker checks pass. The full gate first stopped at Go static analysis because its home cache was read-only. Retrying with checkout-local `XDG_CACHE_HOME` and task-local `TMPDIR` passed Rust default/no_std, documentation, C, Go static analysis/race/cross builds, wasm (11281 equal-bit rows), Python (11305 tests), Perl (783 tests), Octave (11281 replay rows, zero differences), Excel (71 tests), and XLL compilation/lint. It exited 1 at `XLL: UDF harness under wine`: `wineserver: mkdir <Wine server directory>: Read-only file system`. The XLL runtime check needs a writable Wine environment; `GATE GREEN` was not reached. No gate or production code was changed.

## Fresh-point continuation (F1)

Date 2026-12-06. Tests-only continuation of F1; production code, specs, release fixtures and plan are unchanged.

Generator version 2 stores 330 component rows: all 28 original APIs plus phasing, departure_delta_v, rendezvous_phase_angle, time_of_flight and true_at_time. Fresh replay covers every field of all seven result structs, including both Lambert directions, in f64/f32.
Cases include elliptic/parabolic/hyperbolic conics, signed universal alpha/dt, short propagation, ascending/descending transfers and signed/tiny phasing. Inputs are rounded independently before 60-digit O evaluation. Scales use central differences at step 1e-25 (110-digit derivative evaluation near e=1); exact revs=3 is excluded. Existing reference k values and the route O bound in `tests/common/mod.rs` apply, including equality for zero scale.
The header records versions/precision. The stored rows used cached mpmath 1.4.1 and numpy 2.3.5 for input draws (pinned numpy 2.5.5). No source was read or network used. Scipy is absent; an import-only stub supports O; Fresh X/upstream comparison remain SKIPPED.
`fresh_points_f64`/`fresh_points_f32` replay every row; `fresh_component_coverage` requires every scalar/component and both Lambert directions, with at least two cases each. The generator rejects reference-input matches after both roundings, retains all fields and aborts on failure. Duplicate Rust freshness bookkeeping and additional propagation property checks were removed to keep this continuation within the size budget; existing property suites remain the evidence below. No ignored test is enabled.

Historical F1 validation: all 9 focused tests pass (0.02 seconds); focused Clippy, Ruff and Refurb pass. The complete gate passed through Excel (71 tests) and XLL compilation/lint, then exited 1 at the Wine harness: `the Wine server directory` is read-only. `GATE GREEN` was not reached; the XLL harness and final gate completion require a writable Wine runtime. No gate step was changed or skipped. The original coverage test failed on the old schema; the prior generator rerun matched the TSV. This correction shares element-field unpacking, inlines the single-use phasing adapter and changes five list iterations to tuples in the generator; mpmath is absent from the current Python environment, so regeneration was not repeated.
F1, grade B, narrowed: original APIs and five extensions have fresh O evidence. No numerical defect was witnessed; any new numerical witness requires a proof and ignored `SVERIF F<n>` test. SKIPPED rows name incomplete evidence; D5–D7 were outside that continuation; their subsequent audit is included below. “Yes” describes the named checks, not all real inputs.

## Earlier scalar verification and audit context

Base commit dcedaabb88be79ab9d5c328b13c6d8511dcb112e. Date 2026-12-06. The earlier run checked only part of dod.md. This continuation audits binding replay tests and public documentation (D5–D7). Historical results below are retained with their limitations; the audit does not turn parity evidence into independent accuracy evidence.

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
- Historical stub search: `grep -rnE 'todo!|unimplemented!|panic!' src/` found one line, `src/kepler.rs:519`
  (`panic!("no result")`); inspection now confirms the panic is inside test code: `#[cfg(test)] mod tests` starts at line 469, and `newton_step_below_the_bracket_becomes_the_midpoint` starts at line 514. It is a failed-test diagnostic, not a production stub.
- Docs: `python3 -I tools/lint/check_fn_docs.py` prints `public function rustdoc sections: ok`.
- Review fixes verified: rustfmt, focused Clippy with `-D warnings`, Vulture, Refurb and Ruff pass. The generator uses 60-digit `workdps`, list copies and the existing string tolerance directly. Protected source paths match the base; all 114 checklist ids appear below.
- Gate rerun: Rust/C/Go/wasm/Python/Perl/Octave/Excel tests and XLL build/lint pass. XLL runtime is SKIPPED: `bash tools/gate.sh` exits 1 at `XLL: UDF harness under wine`;
  Wine reports `Read-only file system` creating its server directory, even with local runtime/temp overrides.
- With resolved run-local TMPDIR: Octave package test 1/1, Octave replay 11281 rows, Python 11305 tests, Perl 783 tests and Excel 71 tests pass.
  A Wine harness retry with private `target/sverif-runtime` as `XDG_RUNTIME_DIR` also exits 1: `Read-only file system`. `GATE GREEN` was not reached; the runtime check needs a writable Wine environment.

## Findings

| Finding | Grade | Status | Current evidence or remaining limit |
|---|---|---|---|
| F1 | B | OPEN | Numerical/structural verification remains incomplete: D1.23 semantic audit, D2.20 coefficient classification, finite crossing/uncertainty samples, and the D1.24 permitted-source limit. D3.29 honest NoValue is verified but differs from the literal checklist. |
| F2 | B | OPEN | Remaining cross-binding declaration/replay and added-family documentation audits (D5.14, D5.15, D6.6), fresh independent accuracy on every surface, unwitnessed errors and per-item documentation gaps. Current transport successes do not imply independent accuracy. |
| F3 | B | CLOSED | `tests/sverif.rs::recheck_f3_function_docs_state_precision_and_provenance` passes for the original 55 functions; added-family docs remain D6.6. Shared guide repairs pass `closure::binding_guides_state_precision_and_provenance`. |
| F4 | C | CLOSED | `tests/sverif.rs::core_c3_f32_finite_range_witness` passes, enabled, bound unchanged. |
| F5 | C | CLOSED | `tests/sverif.rs::core_near_parabolic_time_integral_witness` passes, enabled, bound unchanged. |
| F6 | C | CLOSED | `tests/sverif.rs::delaunay_f32_retrograde_inclination_witness`, `delaunay_f64_retrograde_inclination_in_range` and `state_to_classical_retrograde_inclination_in_range` pass, enabled. |
| F7 | C | CLOSED | `tests/sverif.rs::cw_transition_small_angle_witness` and fresh f32/f64 replay pass, enabled. |

F1, grade B, OPEN. F2, grade B, OPEN. F3, grade B, CLOSED.
F4, grade C, CLOSED. F5, grade C, CLOSED. F6, grade C, CLOSED. F7, grade C, CLOSED.
No numerical failure remains ignored in the SVERIF target. A source limit keeps
its grade; it is not silently converted to a pass. Follow-ups name the open work.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | `spec/anomaly.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/anomaly.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.2 | yes | `spec/classical.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/classical.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.3 | yes | `spec/conic_point.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/conic_point.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.4 | yes | `spec/delaunay.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/delaunay.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.5 | yes | `spec/equinoctial.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/equinoctial.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.6 | yes | `spec/equinoctial_longitude.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/equinoctial_longitude.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.7 | yes | `spec/j2.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/j2.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.8 | yes | `spec/j2_periods.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/j2_periods.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.9 | yes | `spec/j2_propagation.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/j2_propagation.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.10 | yes | `spec/kepler.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/kepler.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.11 | yes | `spec/lambert.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/lambert.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.12 | yes | `spec/lambert_bounds.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/lambert_bounds.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.13 | yes | `spec/lambert_multi.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/lambert_multi.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.14 | yes | `spec/maneuver.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/maneuver.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.15 | yes | `spec/phasing.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/phasing.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.16 | yes | `spec/propagate.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/propagate.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.17 | yes | `spec/stumpff.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/stumpff.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.18 | yes | `spec/time_of_flight.yaml` signatures compared with its declared source module (whitespace normalized; secular J2 directly); existing `tests/time_of_flight.rs` compile both precisions. `check_specs.py`: 49 implemented functions, 18 consistent specs. |
| D1.19 | yes | `src/types.rs` Copy derives and public C5 fields; `types::tests::types_are_plain_data`; fresh replay accesses all seven result structs and both Direction variants. |
| D1.20 | yes | `src/float.rs` private sealed implementations for f32/f64 and C1 members; `src/error.rs` exposes the three variants, Display and core::error::Error; workspace compilation. |
| D1.21 | yes | `src/lib.rs` re-exports the 28 distinct numerical names; vector functions compile through existing property tests; VERSION is `env!("CARGO_PKG_VERSION")`. |
| D1.22 | yes | Recheck R1: core default/no_std host builds and thumbv7em-none-eabihf build pass in the gate; Cargo.toml has only libm. Read Float implementations: both macro invocations use libm. Production-token scan of every src module finds no allocation or unsafe; lib.rs std token is its conditional feature attribute. |
| D1.23 | SKIPPED | Current specs: 25 consistent, 78 implemented; reported_kepler_panic_is_test_only passes. No complete semantic audit of all handwritten/generated bodies. F1 remains B; token and successful-path checks do not prove this claim. |
| D1.24 | SKIPPED | LIMIT, F1 grade B: no permitted upstream inventory/source text is supplied offline. Paid standards and denied licences cannot be substituted. Inspection of the supplied provenance and checklist establishes absence of that validation route, not completeness. |
| D2.1 | yes | Fresh O covers every function/component of `anomaly` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.2 | yes | Fresh O covers every function/component of `classical` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.3 | yes | R3-6: fresh O rows for flight_path_angle, radius_at_true, speed_at_true and true_at_radius from `python3 -I tools/sverif/fresh_points.py` are committed in `tests/sverif/generated/fresh_points.tsv`, both precisions. Evidence: `tests/sverif.rs` `fresh_element_component_coverage`, `recheck_f1_all_spec_functions_have_fresh_points`, `fresh_points_f64`, `fresh_points_f32`; binding replays `wasm/tests/replay.mjs` (fresh O), `python/tests/test_replay.py::test_fresh_independent_o`, `perl/t/10-replay.t` (fresh O bounds), `matlab/tests/test_replay.m` (`fresh_o`), `excel/tests/replay.test.ts` (fresh independent O). `go/cgo/orbitcgo_test.go` `TestFreshIndependentO` replays only its `agreementFunctions` table, which has no conic-point entry. |
| D2.4 | yes | R3-6: fresh O rows for every component of classical_to_delaunay and delaunay_to_classical are committed in `tests/sverif/generated/fresh_points.tsv`, both precisions. Evidence: `tests/sverif.rs` `fresh_element_component_coverage`, `recheck_f1_all_spec_functions_have_fresh_points`, `fresh_points_f64`, `fresh_points_f32`; binding replays `wasm/tests/replay.mjs` (fresh O, Delaunay shapes), `python/tests/test_replay.py::test_fresh_independent_o`, `perl/t/10-replay.t`, `matlab/tests/test_replay.m` (`fresh_o`), `excel/tests/replay.test.ts` (Delaunay shapes). `go/cgo/orbitcgo_test.go` `TestFreshIndependentO` replays only its `agreementFunctions` table, which has no Delaunay entry. |
| D2.5 | yes | Fresh O covers every function/component of `equinoctial` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.6 | yes | R3-6: fresh O rows for mean_longitude_from_true, eccentric_longitude_from_mean and true_longitude_from_mean are committed in `tests/sverif/generated/fresh_points.tsv`, both precisions. Evidence: `tests/sverif.rs` `fresh_element_component_coverage`, `recheck_f1_all_spec_functions_have_fresh_points`, `fresh_points_f64`, `fresh_points_f32`; binding replays `wasm/tests/replay.mjs` (fresh O), `python/tests/test_replay.py::test_fresh_independent_o`, `perl/t/10-replay.t`, `matlab/tests/test_replay.m` (`fresh_o`), `excel/tests/replay.test.ts` (fresh independent O). `go/cgo/orbitcgo_test.go` `TestFreshIndependentO` replays only its `agreementFunctions` table, which has no longitude entry. |
| D2.7 | yes | Fresh O covers every function/component of `j2` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.8 | yes (R3: fresh O rows, see Recheck R3) | Before R3: `tests/j2_periods.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.9 | yes (R3: fresh O rows, see Recheck R3) | Before R3: `tests/j2_propagation.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.10 | yes | Fresh O covers every function/component of `kepler` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.11 | yes | Fresh O covers every function/component of `lambert` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.12 | yes (R3: fresh O rows, see Recheck R3) | Before R3: `tests/lambert_bounds.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.13 | yes (R3: fresh O rows, see Recheck R3) | Before R3: `tests/lambert_multi.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.14 | yes | Fresh O covers every function/component of `maneuver` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.15 | yes | Fresh O covers every function/component of `phasing` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.16 | yes | Fresh O covers every function/component of `propagate` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.17 | yes | Fresh O covers every function/component of `stumpff` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.18 | yes | Fresh O covers every function/component of `time_of_flight` in both precisions; exact coverage assertions in `tests/sverif.rs`. Available X retried with scipy 1.18.1; see Recheck R1 counts and explicit adapter limitations. |
| D2.19 | yes | Read stable anomaly residuals in src/anomaly.rs and src/kepler.rs, Stumpff series/half-angle branches, universal bracket and stable g in src/propagate.rs, safeguarded Illinois weights in src/lambert.rs, quotient burns/hypot in src/maneuver.rs; these implement C8–C12. |
| D2.20 | SKIPPED | Current numerical replay passes, but no complete per-coefficient source/precision classification exists. F1 grade B. Caller-type behavior on samples does not prove the global inventory. |
| D3.1 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_signed_zero_and_subnormal_scalar_inputs; core_vectors_subnormal_to_large_and_signed_zero; vectors_every_f32_subnormal_and_f64_subnormal_binades. Limit: finite scalar samples and all f32 subnormal norm magnitudes, not all combinations of every argument. Full cross-product verification remains open. |
| D3.2 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_edge_invalid_order_both_precisions; core_classical_equinoctial_and_time_domain_crossings. Limit: NaN/infinity argument-order sweeps and suffix-invalid element fields in both precisions; not every simultaneous invalid bit pattern. |
| D3.3 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_stumpff_joins_and_precision_overflow; core_c3_f32_finite_range_witness; core_signed_zero_and_subnormal_scalar_inputs. Limit: precision-specific Stumpff overflow brackets and scalar subnormal samples, not every API resolution transition. |
| D3.4 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_anomaly_inverse_oddness_turns_and_parabolic_crossing; closure::all_anomaly_solver_oddness_and_signed_turns. Limit: both precisions, near-one eccentricities, signed turns and hyperbolic asymptote crossings; bounded samples do not prove every real input. |
| D3.5 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_anomaly_inverse_oddness_turns_and_parabolic_crossing. Limit: elliptic/parabolic/hyperbolic dispatch and signed small means, with Barker round trips; finite samples only. |
| D3.6 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_stumpff_joins_and_precision_overflow. Limit: both sides of -1, 0 and 1, independent 24-term recurrence, and logarithmically bracketed overflow in each precision. The 4% psi offset avoids threshold-rounding ambiguity. |
| D3.7 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_propagation_determinant_conservation_and_units. Limit: alpha and radial-velocity sign crossings, signed dt and radial motion in f32/f64; conservation and determinant bounds on the tested states. |
| D3.8 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_classical_equinoctial_and_time_domain_crossings. Limit: e=0, e=1, both sides of the hyperbolic asymptote, radial rejection and invalid-field order in both precisions. |
| D3.9 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_classical_equinoctial_and_time_domain_crossings; equinoctial_fresh_round_trips_and_singular_continuity. Limit: w crosses zero at l=0, f=-1; exact retrograde/radial states reject; circular and equatorial samples cover both precisions. |
| D3.10 | yes | R3-3 `extension_conic_delaunay_longitude_crossings` (f64, f32): e=0 radius/speed/angle, ellipse apsides, true_at_radius just inside/outside both ends of [rp, ra] with forward-map round trip, circular rejection, parabola lower limit, hyperbola asymptote inside/outside for both signs. Overflow-scale inputs are not swept. |
| D3.11 | yes | R3-3 `extension_conic_delaunay_longitude_crossings`: G=L (e=0), H=+G (i=0), H=-G (i=pi), e near 1 (G=eps^(1/4)); G>L, \|H\|>G, G=0, L=0 rejected. G=sqrt(eps) gives NoValue (e rounds to 1). f32 retrograde output i exceeds real pi: F6. |
| D3.12 | yes | R3-3 `extension_conic_delaunay_longitude_crossings`: all three longitude maps with f=g=0 equal reduced inputs across 2pi wraps of both signs and 100 rad, outputs in [0,2pi); hypot just below 1 accepted, e=1 rejected, f-then-g InvalidInput order. The 100-iteration safeguard was not re-read. |
| D3.13 | CHECKED WITH LIMITS | `tests/sverif.rs`: lambert_geometry_energy_and_time_limits. Limit: inclined, vertical and near-collinear geometries in both directions and precisions; no exhaustive geometry claim. |
| D3.14 | CHECKED WITH LIMITS | `tests/sverif.rs`: lambert_geometry_energy_and_time_limits. Limit: sampled short/long times and unrepresentable limits; not arbitrarily extreme real times. |
| D3.15 | CHECKED WITH LIMITS | `tests/sverif.rs`: lambert_multi_crosses_time_minima; lambert_multi_endpoints_and_independent_revolution_count; lambert_multi_zero_revolutions_bit_identical_on_fresh_points. Limit: both directions/branches, revolutions 0 to 3 and rejected unrepresentable revolution ranges; finite geometries. |
| D3.16 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_maneuver_endpoints_limits_and_units. Limit: equal/reversed radii, rb=max(r1,r2), zero speeds, angle endpoints and radius perturbations in both precisions. |
| D3.17 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_maneuver_endpoints_limits_and_units. Limit: both signs near 2pi, revs=0 argument ordering, and apsis positivity boundary; u32 maximum remains covered by the phasing replay. |
| D3.18 | CHECKED WITH LIMITS | `tests/sverif.rs`: core_classical_equinoctial_and_time_domain_crossings; core_near_parabolic_time_integral_witness. Limit: inside/outside each open-orbit asymptote and e below/equal/above one, signed times and period round trips; finite samples. |
| D3.19 | CHECKED WITH LIMITS | `tests/sverif.rs`: j2_zero_rate_and_base_crossings. Limit: zero/negative J2, inclination endpoints, attainable-rate crossings in both precisions. |
| D3.20 | CHECKED WITH LIMITS | `tests/sverif.rs`: j2_zero_rate_and_base_crossings. Limit: zero apsidal rate, nodal sum and inverse-axis base crossings in both precisions. |
| D3.21 | CHECKED WITH LIMITS | `tests/sverif.rs`: j2_secular_wraps_and_invalid_elements. Limit: zero/signed dt, zero J2, angle wraps and invalid elements in both precisions. |
| D3.22 | yes | Public-call NoConvergence is now witnessed in both precisions by capi/tests/replay.rs::tests::no_convergence_witness using hyperbolic_from_mean(MAX, 1+EPSILON). InvalidInput and NoValue remain exercised by SVERIF edge tests. This supersedes the historical missing-witness claim. |
| D4.1 | CHECKED WITH LIMITS | `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns` passes in f32/f64: all six anomaly maps, elliptic/hyperbolic root solvers and both Barker maps; eight arguments, eccentricities 0, 1/2, 1-eps and 1+eps, 2, 4; periodic maps preserve turns -2, -1, 1, 2. Oddness bound 64 eps (1+abs(positive)+abs(negative)); signed-turn bound 128 eps (1+abs(expected)) includes shifted-input range reduction. Arbitrarily large means and complete near-parabolic continuity matrices remain unproved. |
| D4.2 | CHECKED WITH LIMITS | `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns` passes in f32/f64: all six anomaly maps, elliptic/hyperbolic root solvers and both Barker maps; eight arguments, eccentricities 0, 1/2, 1-eps and 1+eps, 2, 4; periodic maps preserve turns -2, -1, 1, 2. Oddness bound 64 eps (1+abs(positive)+abs(negative)); signed-turn bound 128 eps (1+abs(expected)) includes shifted-input range reduction. Arbitrarily large means and complete near-parabolic continuity matrices remain unproved. |
| D4.3 | CHECKED WITH LIMITS | `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns` passes in f32/f64: all six anomaly maps, elliptic/hyperbolic root solvers and both Barker maps; eight arguments, eccentricities 0, 1/2, 1-eps and 1+eps, 2, 4; periodic maps preserve turns -2, -1, 1, 2. Oddness bound 64 eps (1+abs(positive)+abs(negative)); signed-turn bound 128 eps (1+abs(expected)) includes shifted-input range reduction. Arbitrarily large means and complete near-parabolic continuity matrices remain unproved. |
| D4.4 | yes | `tests/stumpff.rs::double_angle_identity`, `falling_and_positive`, `branches_join_and_f32_agrees`; new fresh O and exact-zero tests. |
| D4.5 | yes | `tests/propagate.rs::dt_zero_is_the_same_bits`, `forward_then_back`, `energy_and_angular_momentum`; fresh O both types. |
| D4.6 | CHECKED WITH LIMITS | `tests/sverif.rs`: closure::conic_lagrange_coefficients_match_independent_projection. Limit: 40 independent mpmath cases: four speeds, five signed times and separately rounded f32/f64 inputs. All four coefficients use condition scales from central differences plus the Gram-projection rounding scale. No collinear basis is used. |
| D4.7 | yes | `tests/classical.rs::round_trips_and_energy`, `circular_equatorial_and_retrograde`; fresh six-field output replay both types. |
| D4.8 | yes | R3-3 `equinoctial_fresh_round_trips_and_singular_continuity`: every fresh classical_to_state point closes classical/equinoctial/state round trips within 128 (256 for the state round trip) eps times the oracle condition scale of each component; e and i each in 1/16, 1/4096, sqrt(eps), eps and 0 over 12 node/periapsis orientations stay within 4(e+i) of the e=i=0 state, and the wrapped true longitude matches raan+argp+nu. |
| D4.9 | yes | Recheck R1: read tests/conic_point.rs::state_property (dot(r,v).atan2(norm(cross(r,v))), state norms), replay_both_precisions and properties_both_precisions (nonnegative inverse). These tests pass for both types in gate default/no_std runs. |
| D4.10 | yes | R3-3 `delaunay_fresh_action_identities_and_limits`: on every fresh elliptic point L^2/mu=a, G^2/mu=p, H=G cos i and the state round trip meet condition bounds; hyperbolic points are rejected; circular G=L and retrograde H=-G limits close. F6 (f32 retrograde i above real pi) is an ignored witness. |
| D4.11 | yes | Recheck R1: read tests/equinoctial_longitude.rs::properties: mean/true inverse, eccentric equation and lp=0 comparison for both precisions; boundary_properties checks turns and circular reduction. Both corresponding test entry points pass in default/no_std gate runs. |
| D4.12 | yes | `tests/lambert.rs::angular_momentum_and_energy`, `quarter_circle_and_long_way`; fresh both-direction six-velocity replay. |
| D4.13 | yes | R3-3 `lambert_multi_zero_revolutions_bit_identical_on_fresh_points`: N=0 equals lambert bit for bit on both branches and directions for every fresh Lambert point; `lambert_multi_endpoints_and_independent_revolution_count` checks fresh N=1..3 endpoints by propagation and the revolution count by independent period/phase. |
| D4.14 | yes | `tests/lambert_bounds.rs::replay_both_precisions` runs properties: energy at minimum-energy time and sign at 0.99/1.01 parabolic time. |
| D4.15 | yes | `tests/maneuver.rs::equal_orbit_burns_are_zero`, `reversed_transfer_negates_burns`, `bielliptic_with_rb_at_r2_is_hohmann`, `combined_plane_change_bounds`. |
| D4.16 | yes | `tests/phasing.rs::physical_limits` checks both types: zero-phase periods/burns, escape limit and equal-radius rendezvous angle. |
| D4.17 | yes | `tests/time_of_flight.rs::round_trip_and_period_sum` checks all conics and ellipse forward/reverse period sum in both precisions. |
| D4.18 | yes | `tests/j2.rs::nodal_rate_sign`, `critical_inclination`, `sun_synchronous_round_trip`. |
| D4.19 | yes | `tests/j2_periods.rs::sun_synchronous_round_trip`, `zero_j2_gives_the_kepler_period`, both precisions. |
| D4.20 | yes | `tests/j2_propagation.rs::given_oracles_when_replayed_then_all_bounds_errors_and_properties_hold` invokes properties/edges for both types, including j2=0 Cartesian comparison and time reversal. |
| D4.21 | yes | R3-3 `unit_change_matrix_all_api_families` (f64, f32): L x8, t x4 for classical/equinoctial/Delaunay conversions, conic-point, time of flight, Lambert, multi-revolution Lambert, min-energy/parabolic time, J2 rates, periods, sun-synchronous inverses, J2 secular propagation, bielliptic, departure, phasing, rendezvous and combined plane change; every output field scales by L, L/t, L^2/t, t or 1/t, or is invariant. Pure-angle APIs have only dimensionless inputs. |
| D4.22 | yes | R3-3 `vectors_every_f32_subnormal_and_f64_subnormal_binades`: every f32 subnormal gives exact axis norms, cross antisymmetry, orthogonality and dot symmetry; 3:4:5 norm exact for the 2^21 smallest; every f64 subnormal binade with four mantissas. FMA/operation order is not discriminated by these tests. |
| D5.1–D5.13 | CHECKED WITH GAPS | Binding inventory below distinguishes replay, spot tests, unavailable errors, named wrappers and transport parity. Fresh independent O points from `tests/sverif/generated/fresh_points.tsv` are replayed by wasm (raw transport and named wrappers, f64/f32) and Excel custom functions (f64) against the unchanged core bounds; remaining per-surface gaps are listed below. |
| D6.1 | CHECKED WITH GAPS | All 55 core public free-function docs read; per-function table below. Shared item and binding doc limitations are explicit. |
| D6.2–D6.5 | CHECKED WITH GAPS | Examples and doc-contract inspection below; section headings alone do not establish completeness. Citation and precision statements are missing per function. |
| D7.1–D7.5 | CHECKED WITH GAPS | Oracle provenance, parity dependence, tolerance rules, missing error cases and skips reviewed below; no new independent oracle generation is claimed. |
| D7.6, D7.7 | CHECKED | Three new audit tests run below one minute; only report/tests and the required worker note changed. No board access or Petri change. Checklist structure retained. |
| D7.8 | CHECKED | `build_pkg.m` accepts staging only under the checkout's `target/` tree and still rejects source paths, `..` and `target-sibling`; `matlab/tests/test_pkg.m` stages in `target/matlab-pkg-test` and checks the source tree is unchanged. Recheck 2026-12-07: `tools/gate.sh` exits 0 with last line `GATE GREEN`, including XLL (55 registrations, 0 failures). |
| D1.25 | yes | `src/uncertain.rs:46,71,95,116` define `Measured::new`, `exact`, `value`, `std_dev`; `tests/uncertain_part3.rs` calls them for f32 and f64. |
| D1.26 | yes | `tests/sverif.rs` `call_added` compiles all eleven for f32 and f64 (`fresh_points_f32`, `fresh_points_f64`); signature text not diffed against the spec in this row. |
| D1.27 | yes | `call_added` and `tests/sverif.rs::added::three_body_edges_scales_and_lagrange_points` call nine items (f64; f32 by `fresh_points_f32` for `jacobi_constant`, `cr3bp_acceleration`, `lagrange_points`). |
| D1.28 | yes | `tests/sverif.rs::added::covariance_edges_and_properties` calls all three in f64; f32 not newly compiled in this row. |
| D1.29 | yes | `tests/sverif.rs::added::tle_checksum_and_bad_lines`, `tests/sverif.rs::added::izzo_reaches_the_end_point` (f64); `tests/sgp4.rs` calls the SGP4 pair. f32 of the Lambert items not newly compiled. |
| D1.30 | yes | `git grep` on HEAD lists every name in `src/kepler_u.rs`, `src/anomaly_u.rs`; the crate builds with them public (`cargo test --offline` compiles all tests). |
| D1.31 | yes | Same `git grep` list: all 34 names are `pub fn` in `src/conic_u.rs`, `src/classical_u.rs`, `src/equinoctial_u.rs`, `src/stumpff_u.rs`, `src/propagate_u.rs`. |
| D1.32 | yes | Same `git grep` list: all 20 names are `pub fn` in `src/maneuver_u.rs`, `src/j2_u.rs`. |
| D2.21 | yes | `fresh_points_f64`, `fresh_points_f32` (rows `edelbaum_delta_v`, `edelbaum_start_yaw`: 6 each, incl. di near 0 and near 2). |
| D2.22 | yes | `fresh_points_f64`, `fresh_points_f32` (rows `constant_acceleration_time`, `ground_track_shift`, `repeat_ground_track_semi_major_axis`). |
| D2.23 | yes | `fresh_points_f64`, `fresh_points_f32` (4 `oberth_excess_speed` rows, one with v_inf near 0). |
| D2.24 | yes | F7 closed (R5-5): `cw_state_transition` entry [1][0] at n t below 1e-2 keeps relative accuracy (`cw_transition_small_angle_witness`, passes). All other sampled entries and `cw_propagate` pass. |
| D2.25 | yes | `tests/sverif.rs::added::clohessy_wiltshire_edges_and_properties` (burns reach the origin at rest); fresh rows `hill_drift_per_orbit`, `hill_drift_rate`. |
| D2.26 | yes | Fresh rows `jacobi_constant`, `cr3bp_acceleration`, `lagrange_points` pass in f32 and f64; acceleration residual at each point below 1e-9 in `tests/sverif.rs::added::three_body_edges_scales_and_lagrange_points`. |
| D2.27 | yes | `tests/sverif.rs::added::three_body_edges_scales_and_lagrange_points` (single points, not fresh rows): mass ratio, angular rate and unit round trips. |
| D2.28 | yes | `tests/sverif.rs::closure::covariance_matches_independent_double_sum_and_noise` independently accumulates all 36 terms of M P M^T and adds Q for a correlated covariance at signed and zero times. M central differences remain in `added::covariance_edges_and_properties`. Bound: 128 eps times the sum of absolute product terms, accounting for 36 accumulations and different grouping. |
| D2.29 | yes | `tests/sverif.rs::added::tle_checksum_and_bad_lines`: independent checksum over the first 68 characters equals check digit and `tle_checksum` on both lines. |
| D2.30 | CHECKED WITH LIMITS | `tests/lambert_izzo.rs::multi_revolution_roots_propagate_and_match` passes for revs 1 to 3, both directions and branches; `tests/sgp4.rs` published-case replay and errors pass. This is existing reference/property evidence, not newly generated independent points for every branch. |
| D2.31 | CHECKED WITH LIMITS | `tests/sverif.rs::closure::uncertainty_modules_match_differences_and_reject_bad_deviations` checks one member in each of eight original modules against central differences and sqrt(sum(g_i s_i)^2). Step eps^(1/3) balances truncation and cancellation; bound 128 eps^(2/3) (1+abs(slope)). `tests/uncertain_reference_replay.rs` independently replays stored mpmath derivatives. All forms and seams remain a larger audit. |
| D3.23 | yes | `tests/sverif.rs::added::low_thrust_invalid_inputs_and_edges` (f64). |
| D3.24 | yes | `tests/sverif.rs::added::edelbaum_ends_and_growth`. |
| D3.25 | yes | `tests/sverif.rs::added::low_thrust_invalid_inputs_and_edges`. |
| D3.26 | yes | `tests/sverif.rs::closure::singular_times_body_positions_and_drift_extremes` rejects n tof = k pi, k=1 to 4 in f32/f64; existing `added::clohessy_wiltshire_edges_and_properties` covers invalid arguments and zero-time identity. This finite sample does not sweep every planar-determinant root. |
| D3.27 | yes | `tests/sverif.rs::closure::singular_times_body_positions_and_drift_extremes` exercises signed minimum subnormal, minimum normal and maximum finite da in f32/f64; finite small drifts and explicit NoValue on overflow. Existing invalid-input tests remain enabled. |
| D3.28 | yes | `tests/sverif.rs::closure::singular_times_body_positions_and_drift_extremes` calls acceleration and Jacobi at both bodies, m=1/2, in f32/f64; each returns InvalidInput(r), as spec/three_body.yaml requires. Existing added-family tests cover other invalid scales and parts. |
| D3.29 | CHECKED WITH LIMITS | closure::lagrange_points_reject_unrepresentable_collinear_separation and capi/tests/sverif.rs::unresolved_lagrange_points_preserve_output_and_recover pass. LIMIT: at minimum normal/subnormal mass ratios, NoValue replaces unresolved coordinates; the literal checklist requirement for ordered finite points at f32 MIN_POSITIVE remains unsatisfied. Resolvable samples retain order; F1 grade B. |
| D3.30 | yes | `tests/sverif.rs::added::covariance_edges_and_properties`: dt = 0 identity, skew, negative diagonal, NaN entry, mu = 0, NaN dt. |
| D3.31 | yes | `tests/sverif.rs::added::tle_checksum_and_bad_lines`. |
| D3.32 | yes | `tests/sgp4.rs` passes all seven tests, including `given_invalid_elements_when_initialized_then_named_errors`, period-boundary rejection, nonfinite inputs and decaying published cases. |
| D3.33 | CHECKED WITH LIMITS | `tests/lambert_izzo.rs::errors` and `multi_revolution_roots_propagate_and_match` pass. They witness revolution-range rejection and distinct branches reaching their endpoints; they do not exhaust the full accepted revolution range. |
| D3.34 | CHECKED WITH LIMITS | `tests/sverif.rs::closure::uncertainty_modules_match_differences_and_reject_bad_deviations` checks zero, negative, NaN and infinite deviations in eight modules. The public uncertainty error is BadStdDev, not core InvalidInput. Full plain-error parity remains open. |
| D3.35 | CHECKED WITH LIMITS | `tests/sverif.rs`: closure::forward_uncertainty_is_continuous_at_smooth_regime_crossings. Limit: f32/f64 c2 across zero and radius_at_true across e=1, checked against analytic derivative limits. A single anomaly coordinate across different conics is not a continuous shared parametrization; endpoint/jump exclusions remain tested in tests/uncertain_part3.rs and tests/uncertain_part3_propagate.rs. |
| D4.23 | yes | `tests/sverif.rs::added::edelbaum_ends_and_growth` (40 steps monotone, symmetry bit for bit, di = 1 gives hypot). |
| D4.24 | yes | `tests/sverif.rs::closure::cw_and_two_body_preserve_phase_volume` independently computes the CW determinant by pivoted elimination at five signed times. `tests/relative.rs::matrix_has_determinant_one_and_composes` and `two_impulse_reaches_the_origin_at_rest` pass separately. Bound: 4096 eps for matrix evaluation and six elimination steps at these well-conditioned times. |
| D4.25 | yes | `tests/sverif.rs::added::jacobi_constant_is_conserved_along_a_path` (RK4, 2000 steps, drift below 1e-9) and the unit round trips. |
| D4.26 | yes | `tests/sverif.rs::closure::cw_and_two_body_preserve_phase_volume` computes two-body determinants at five signed times with the same 4096 eps rounding budget; `tests/three_body_covariance.rs::matrix_determinant_inverse_and_identity` and `covariance_errors_and_symmetry` pass. The inverse uses the propagated endpoint as its initial state. |
| D4.27 | yes | `tests/sverif.rs::added::ground_track_and_hill_properties`. |
| D4.28 | CHECKED WITH LIMITS | The same eight-module closure test checks propagate-form value bits; enabled tests in `tests/uncertain_anomaly.rs` and `tests/uncertain_maneuver_stumpff.rs` separately check measured u-form bits. Other element/rate suites also pass; no blanket all-form claim is made. |
| D5.14 | SKIPPED | Current language-name and page checks are retried, but a complete C/wasm/Go/Python declaration, signature and unsupported-name comparison is not established. Python replay explicitly excludes 23 relative/low-thrust/three-body/covariance functions. F2 remains B. |
| D5.15 | CHECKED WITH GAPS | Current core/C and binding runs are recorded in the closing recheck. Unrun added-family surfaces and unreachable-error paths retain explicit limits; historical success is not a current run. F2 remains B. |
| D6.6 | SKIPPED | Inspection confirms the passing 55-function F3 audit excludes low_thrust, relative, three_body, covariance, tle, sgp4, lambert_izzo and *_u modules. A complete per-function units/domain/error/precision/read-status audit of those bodies is still required. F2 grade B. |
| D6.7 | yes | `python3 -I tools/bibliography.py --check` passes on this head. This checks register entries and method anchors; it supplies no unread citation locator. |
| D7.9 | yes | `cargo test --offline --test sverif` ran in 15.6 s in all; the nine new tests ran in 0.01 s; `git diff` shows no change in `src/`. |
| D7.10 | yes | First line of `tests/sverif/generated/fresh_points.tsv` names the generator, date and mpmath version; the oracle is `tools/oracle` (mpmath at 60 digits); new rows 138. |


## Binding replay audit (D5; original scope, refreshed where executed)

Read `capi/tests/replay.rs` (`replay`, `input_checks`),
`capi/tests/mutants_1_branch.rs` (both tests), Go's module replay adapters in
`go/*_test.go`, `go/cgo/orbitcgo_test.go`, all five `python/tests/test_*.py`,
and `wasm/tests/replay.mjs`. D5's base includes these five surfaces; the additional
Perl, MATLAB/Octave and Excel surfaces present here are included below too.
Names in the inventory use Rust spelling; C adds `rm_orbit_` and optional `_f32`,
Go uses exported CamelCase (constructors `NewHohmann`, `NewJ2Rates`, `NewLambert`),
and wasm exposes snake-case `call` plus CamelCase members.

“None” means no missing numerical function within the stated surface/precision;
it does not mean every error path or metadata helper is replayed.

| Surface / replay | Functions missing from replay | Error variants missing from replay | Evidence / limits |
|---|---|---|---|
| C ABI replay | None (55 scalar calls in both precisions; four f64 batch calls) | `Panic`, `UnknownError`; `NullPointer` is in `input_checks`; `NoConvergence` is witnessed by `no_convergence_witness` | `all_operations_replay`: 5648 f64 and 5633 f32 rows; exact core bits for every component, independently constructed entire details and unchanged output markers. Successful calls required for all 55 scalar names per precision. `capi/tests/batch.rs` checks the four f64 batch calls against scalar bits for lengths 0, 1, 63, 64, 65 and 200, plus invalid rows, lengths and null pointers. |
| C branch spot tests | All except `lambert_multi` (now f64 and f32) | All except `InvalidInput` | `capi/tests/replay.rs` `lambert_multi_branches_both_precisions` compares both velocity arrays with core bits for branch 0 and 1 in f64 and f32, requires the branches to differ and rejects branch 2/-1 in f32; `capi/tests/smoke.c` `lambert_multi_branches` calls both branches from C in both precisions (success, finite, distinct, f32 within 1e-3 relative of f64, branch 2 returns invalid input at position 6). `capi/tests/mutants_1_branch.rs` `branch_zero_and_one_match_core` compares both velocity arrays with core, selects both branches; `branch_out_of_range_is_invalid_input` tests 2, -1, i32 extremes and argument position 6 / field `right_branch`. Does not close fixture-replay gaps. |
| Go pure replay | None of the original 55 functions in the named tests | Public-input `NoConvergenceError` remains unwitnessed | Current `TestVectorReplayBothPrecisions` passes in float32/float64; original vector omissions are closed. Current added-family tests pass as listed in the closing recheck. This does not certify every error category or every independent accuracy route. |
| Go cgo agreement | None of its 28 exposed operations | `NoConvergenceError`; no C NullPointer/Panic/UnknownError case | `TestFixtureAgreement` compares both implementations with O bounds in both precisions; cross-implementation difference permits 2*bound, not bit identity. `TestInvalidInputAgreement` injects NaN in numeric fields; `TestConcurrentCalls` mixes valid/invalid f64 calls in eight workers. |
| Python ctypes replay | None in its replay inventory (original 55 plus Izzo pair); 23 added relative/low-thrust/three-body/covariance operations are explicitly unsupported by this replay | Public-input `NoConvergenceError`, `PanicError`, `UnknownError` remain unproved by this run | Current 11-test replay passes equal-bit rows, coverage, fresh O and synthetic fallback/snapshot tests. Synthetic categories are not public input witnesses. NullPointer and missing-library spot tests are historical unless explicitly rerun. |
| wasm raw call replay | None in current native-row inventory; both precisions | No public-input `PANIC` or `UNKNOWN_ERROR` witness | Current raw and named replay: 14575 equal-bit rows, 1888 fresh O checks; public NO_CONVERGENCE, clearing/recovery and transport metadata assertions execute. Panic remains a trap without a supported input witness. Independent accuracy is only the named fresh rows. |
| Perl FFI replay | None (55, both precisions) | `NoConvergence`, `NullPointer`, `Panic`, `UnknownError` | `perl/t/10-replay.t` and `perl/t/lib/Replay.pm`: all names required in each precision, status/detail/bits compared; malformed transport and wrong expected bits/field/position are rejected. |
| MATLAB/Octave replay | None (55, both precisions) | `no_convergence`, `null_pointer`, `panic`, `unknown_error` | `matlab/tests/test_replay.m`: all catalog names required; status, result bits, field, reason/display consistency. Throwing form checked in error mode. Generated catalog/header packing is shared, so inventory is not an independent ABI declaration. |
| Excel Office.js replay | None of its 55 f64 custom functions; f32 is not exposed | `NoConvergence`, `NullPointer`, `Panic`, `UnknownError` | `excel/tests/replay.test.ts`: every f64 R row, all exported functions seen, custom-function registration checked. InvalidInput/NoValue collapse to #NUM!, other failures to #VALUE!: detail/category preservation is not claimed. |
| Excel XLL replay | None of its 55 f64 UDFs in the harness inventory; f32 is not exposed | `Panic`, `UnknownError`: unreachable, see reasons. `NoConvergence` and `NullPointer` are witnessed by `error_witnesses` | `excel-xll/tests/replay.c`: every successful UDF must be seen; missing symbols may initially be skipped but `missing_valid` fails them. f32 rows explicitly bypassed. Errors compare Excel #NUM!/#VALUE!, not original field/reason. `excel-xll/tests/harness.c` `error_witnesses`: `xll_hyperbolic_from_mean(DBL_MAX, 1+DBL_EPSILON)` returns #VALUE! while the core status kind is `no_convergence` (same input as the C witness `no_convergence_witness`); `xll_dot` with a NULL range in either position returns #VALUE!, the mapping of the `NULL_POINTER` status that the XLL adapters return for an unreadable range (core `rm_orbit_dot(NULL, ...)` kind is checked as `null_pointer`). `Panic` is unreachable: the XLL calls the C ABI, which converts a core panic to `RM_ORBIT_PANIC` through `catch_unwind`, and no public input is known to make the core panic, so a witness would need a fault injection that the tests-only scope does not allow. `UnknownError` is unreachable: the C ABI returns it only from the fallback arm of its error mapping (`capi/src/lib.rs`), which no current core `Error` variant reaches. Runtime execution is subject to D7.8; 2026-12-07 Wine run: 55 registrations, 0 failures. |

Go cgo intentionally has no wrappers for the 27 operations added to C replay in R2
(the supplemental numerical operations and six vector helpers). `go/cgo/doc.go` lists them as pure-Go-only; these are absent API,
not untested cgo exports. No pyo3 or SIMD surface is present.

The historical wasm named-wrapper and metadata omissions are superseded by the
current `wasm/tests/replay.mjs` run above: its raw/named fresh checks, metadata,
bad transport and clearing/recovery assertions execute. This does not create a
numerical witness for PANIC/UNKNOWN_ERROR. C metadata/concurrent/null-detail
checks pass in the seven-test C replay; Go cgo and Python replay pass as named
above. No suite establishes every possible source-level write order or sequence.

## Public documentation audit (D6)

The original audit covers 55 scalar free-function rustdoc blocks. The four f64
batch calls are now included below and in the inventory and provenance tests.
Their scalar definitions retain the numerical method and validation; dedicated
C and Python batch tests check column transport separately from scalar fixtures.
`Yes` records a stated unit/domain; `Via` records an explicit link or enclosing
crate/module convention, rather than a fully repeated local statement.
`No` under citation means no source/read/locator provenance in that function's
rustdoc (a formula or See also link is not a citation). Specs and README do
record citations separately. `No` under f32 means no explicit per-function
computation/rounding rule. Mentions of f32::PI, overflow or result type alone
do not state whether intermediates use f32 or f64. No published-f64-coefficient
exception is identified by these docs; its absence is not evidence that one applies.

| Function | Units | Range | Citation | f32 computation rule | Rustdoc source |
|---|---|---|---|---|---|
| `eccentric_from_mean_batch` | Via | Via | Yes | f64 only; no f32 batch | `src/batch.rs` |
| `true_from_mean_batch` | Via | Via | Yes | f64 only; no f32 batch | `src/batch.rs` |
| `stumpff_c2_batch` | Via | Via | Yes | f64 only; no f32 batch | `src/batch.rs` |
| `cr3bp_angular_rate_batch` | Via | Via | Yes | f64 only; no f32 batch | `src/batch.rs` |
| `true_from_eccentric` | Yes | Yes | Yes | Yes | `src/anomaly.rs:88` |
| `eccentric_from_true` | Yes | Yes | Yes | Yes | `src/anomaly.rs:124` |
| `mean_from_eccentric` | Yes | Yes | Yes | Yes | `src/anomaly.rs:161` |
| `true_from_hyperbolic` | Yes | Yes | Yes | Yes | `src/anomaly.rs:201` |
| `hyperbolic_from_true` | Yes | Yes | Yes | Yes | `src/anomaly.rs:239` |
| `mean_from_hyperbolic` | Yes | Yes | Yes | Yes | `src/anomaly.rs:283` |
| `classical_to_state` | Yes | Yes | Yes | Yes | `src/classical.rs:78` |
| `state_to_classical` | Yes | Yes | Yes | Yes | `src/classical.rs:159` |
| `classical_to_delaunay` | Yes | Yes | Yes | Yes | `src/classical.rs:285` |
| `delaunay_to_classical` | Yes | Yes | Yes | Yes | `src/classical.rs:352` |
| `flight_path_angle` | Yes | Yes | Yes | Yes | `src/classical.rs:412` |
| `radius_at_true` | Yes | Yes | Yes | Yes | `src/classical.rs:434` |
| `speed_at_true` | Yes | Yes | Yes | Yes | `src/classical.rs:457` |
| `true_at_radius` | Yes | Yes | Yes | Yes | `src/classical.rs:481` |
| `equinoctial_to_state` | Yes | Yes | Yes | Yes | `src/equinoctial.rs:118` |
| `state_to_equinoctial` | Yes | Yes | Yes | Yes | `src/equinoctial.rs:173` |
| `classical_to_equinoctial` | Yes | Yes | Yes | Yes | `src/equinoctial.rs:252` |
| `equinoctial_to_classical` | Yes | Yes | Yes | Yes | `src/equinoctial.rs:317` |
| `mean_longitude_from_true` | Yes | Yes | Yes | Yes | `src/equinoctial.rs:360` |
| `eccentric_longitude_from_mean` | Via | Via | Yes | Yes | `src/equinoctial.rs:386` |
| `true_longitude_from_mean` | Via | Via | Yes | Yes | `src/equinoctial.rs:435` |
| `j2_rates` | Yes | Yes | Yes | Yes | `src/j2.rs:96` |
| `sun_synchronous_inclination` | Yes | Yes | Yes | Yes | `src/j2.rs:149` |
| `nodal_period` | Via | Via | Yes | Yes | `src/j2.rs:200` |
| `apsidal_period` | Via | Via | Yes | Yes | `src/j2.rs:237` |
| `sun_synchronous_semi_major_axis` | Via | Via | Yes | Yes | `src/j2.rs:274` |
| `eccentric_from_mean` | Yes | Yes | Yes | Yes | `src/kepler.rs:131` |
| `hyperbolic_from_mean` | Yes | Yes | Yes | Yes | `src/kepler.rs:196` |
| `true_from_parabolic_mean` | Yes | Yes | Yes | Yes | `src/kepler.rs:246` |
| `parabolic_mean_from_true` | Yes | Yes | Yes | Yes | `src/kepler.rs:282` |
| `true_from_mean` | Yes | Yes | Yes | Yes | `src/kepler.rs:333` |
| `time_of_flight` | Via | Yes | Yes | Yes | `src/kepler.rs:410` |
| `true_at_time` | Via | Via | Yes | Yes | `src/kepler.rs:455` |
| `lambert` | Yes | Yes | Yes | Yes | `src/lambert.rs:285` |
| `lambert_multi` | Yes | Yes | Yes | Yes | `src/lambert.rs:328` |
| `lambert_min_energy` | Yes | Yes | Yes | Yes | `src/lambert.rs:480` |
| `lambert_parabolic_time` | Yes | Yes | Yes | Yes | `src/lambert.rs:513` |
| `hohmann` | Yes | Yes | Yes | Yes | `src/maneuver.rs:107` |
| `bielliptic` | Yes | Yes | Yes | Yes | `src/maneuver.rs:166` |
| `plane_change` | Yes | Yes | Yes | Yes | `src/maneuver.rs:227` |
| `combined_plane_change` | Yes | Yes | Yes | Yes | `src/maneuver.rs:267` |
| `departure_delta_v` | Yes | Yes | Yes | Yes | `src/maneuver.rs:303` |
| `phasing` | Yes | Yes | Yes | Yes | `src/maneuver.rs:347` |
| `rendezvous_phase_angle` | Yes | Yes | Yes | Yes | `src/maneuver.rs:406` |
| `universal_anomaly` | Yes | Yes | Yes | Yes | `src/propagate.rs:221` |
| `propagate` | Yes | Yes | Yes | Yes | `src/propagate.rs:316` |
| `propagate_j2_secular` | Yes | Yes | Yes | Yes | `src/propagate.rs:358` |
| `stumpff_c2` | Yes | Yes | Yes | Yes | `src/stumpff.rs:70` |
| `stumpff_c3` | Yes | Yes | Yes | Yes | `src/stumpff.rs:116` |
| `add` | Yes | Yes | Yes | Yes | `src/vector.rs:35` |
| `sub` | Yes | Yes | Yes | Yes | `src/vector.rs:66` |
| `scale` | Yes | Yes | Yes | Yes | `src/vector.rs:96` |
| `dot` | Yes | Yes | Yes | Yes | `src/vector.rs:127` |
| `cross` | Yes | Yes | Yes | Yes | `src/vector.rs:158` |
| `norm` | Yes | Yes | Yes | Yes | `src/vector.rs:191` |

Shared public items were also read: `State`, `Classical`, `Equinoctial`,
`Direction`, `Lambert`, `Hohmann`, `BiElliptic`, `J2Rates` and their fields in
`src/types.rs`; `classical::Delaunay` and its six fields;
`Error` and its three variants;
`Float`, its constants and methods; and `VERSION`. Units are given for dimensional
result fields, with radians inherited from module docs for angles. These plain
records do not enforce input ranges; function docs define validation. Classical
and equinoctial invariants and singularities are described. Direction and errors
have categorical invariants and no physical units. VERSION is metadata.
Float constants have value descriptions and method docs name libm and mathematical
operations, but do not systematically state domains, angle units, citations or
per-operation f32 evaluation. None of these shared items has local citation
provenance or a comprehensive f32 rule. Per-item runnable examples are also absent
for many fields/constants/methods: D6.1/D6.2 are not blanket passes.

Historical binding doc observations (superseded for the four shared guides by
`closure::binding_guides_state_precision_and_provenance` in the closing recheck):
`docs/c-api.md` gives common units, each function's input
and result units, ABI field order, status kinds, optional detail and f32 types;
it delegates numerical domains to Rust/README and has no per-function citation or
intermediate precision rule. Its claim of 36 mathematical functions is stale
against 55 numerical/vector exports. `docs/wasm.md` states radians, consistent units,
f32 input narrowing/result widening, instance-local mutable transport, and panic
traps, but not intermediate precision or per-member citations/domains.
`docs/go.md` states units, typed errors and float32 transcendental evaluation in
float64 followed by rounding, and lists all pure-Go operations and cgo exclusions;
that shared statement is not repeated per function. `docs/python.md` lists all
55 functions and both precisions, units by C doc reference, error categories and
per-call details, but lacks local domains, citations and intermediate precision.
Generated Python function docstrings state the operation name, L/t/radians convention and OrbitError on C failure; they do not state domains, citations or intermediate precision.
These are documentation gaps, not authorization to change implementation/docs
outside this report.

D6.3: `src/error.rs` documents argument-order validation and the distinction
between InvalidInput, NoValue and NoConvergence. Structured function docs name
field validation; classical/equinoctial docs state circular/equatorial conventions,
radial and retrograde singularities and output wraps. Maneuver docs distinguish
signed Hohmann/bi-elliptic burns from magnitudes. `true_at_time` documents NoValue
but does not explicitly mention the propagated NoConvergence category of
`true_from_mean`. D6.4: README/spec citations use `read: none` / `locator: missing`
and make no claim to have read source texts; no new external source was consulted.
PLAN's later-work list still defers Python, more element sets and multirevolution
Lambert despite present ctypes, Delaunay and universal-variable multirevolution
APIs. Izzo/Gooding algorithms remain deferred. The original plan is unchanged.
D6.5 fails the strict per-function precision-documentation requirement above.

D6.2 examples are exercised by the gate's Rust doctests and checked C, Go, wasm
and Python examples. A successful example for a package does not supply an example
for every public item or every binding function. No such universal claim is made.

## Validation interpretation (D7)

D7.1/D7.2: `PROVENANCE.md`, PLAN C13/C14, fixture headers and
`wasm/examples/fixture_results.rs` were read. O/S/X references originate outside
the Rust core; the native R-row producer calls the core after reading fixture
inputs and validates error categories, then serializes core result bits. It is
appropriate for binding transport parity, not an independent validation route.
Binding tests do not satisfy D5.12's fresh-independent-point requirement: the
fresh SVERIF scalar oracle points are exercised only by core Rust tests. Historical
oracle version mismatches and unavailable upstream inventory remain as recorded
above. No fixture, generator, expected number, or tolerance was changed here.

D7.3: C and Python/wasm parity tests require exact bits for every transported
component, with no numerical tolerance. Go's shared replay helper uses the
fixture k, precision epsilon (2^-52 / 2^-23), and scale; a zero scale yields a zero
bound. Its X check uses k*eps*scale + abs(x-o), only where X is present.
The cgo agreement checks O for both implementations and allows 2*bound between
them; it does not run X. Some supplemental Go adapters intentionally compare
angles modulo a turn (longitude replay and true_at_time). Longitude replay additionally checks its principal range; the modulo comparison alone for true_at_time is not proof of that range.

D7.4/D7.5: the original fixture pair contains InvalidInput and NoValue but no
NoConvergence rows; the native transport producer accepts those same categories
for supplemental files. R2 separately witnesses a C NoConvergence call in each
precision; other surfaces retain their listed gaps. A dispatcher recognizing a convergence code
is not evidence it occurred. Coverage gaps and non-replay spot tests are named in
the binding table. Independent route X, properties, all invalid-argument cases
and fresh wrap-edge properties for every function are not established by reading
binding replay tests; full D7.4 remains incomplete. No ignored test was introduced.
XLL f32 is excluded because its public surface is f64; Wine runtime availability
is reported independently of build success. Source/inventory checks here neither
read a task board nor modify a Petri net.

The delivery criteria are proved in `tests/sverif.rs`:
`binding_replay_audit_names_c_gaps_and_checks_python_inventory`,
`public_function_documentation_audit_is_complete`, and
`reported_kepler_panic_is_test_only`. Each failed against the pre-audit report;
results after the audit and the full gate are recorded below.

Focused validation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes all 11 tests, 0 ignored, in 0.02 s. `python3 -I tools/check_specs.py` passes: 18 specs, 49 functions, 49 implemented, all consistent. The gate also passes rustdoc section checks, rustfmt and Clippy with warnings as errors.

Ignored-test check: `cargo test --offline --locked -j 2 --test sverif -- --ignored` runs zero tests (11 filtered out), confirming no ignored SVERIF tests. Gate Go static analysis reports 0 issues.

Final gate rerun (2026-12-06): `nice -n 10 bash tools/gate.sh`, with
`TMPDIR=<run-local temporary directory>`,
`XDG_RUNTIME_DIR=<run-local runtime directory>`
and checkout-local `XDG_CACHE_HOME=target/sverif-cache`, exits 1 at the last runtime
stage. Rust default/no_std, 56 doctests, specs, fixtures, formatting/lints, C,
Go race tests and cross builds, wasm (11281 rows with equal bits), Python, Perl
(783 tests), Octave package (1/1) and replay (11281 rows, zero differences),
Excel (71 tests), and XLL cross build/lint all pass. An earlier run with TMPDIR
inside the checkout failed Octave package staging; external task-local staging
resolved that failure. Wine still reports:

```text
wineserver: mkdir <Wine server directory>: Read-only file system
```

The private XDG_RUNTIME_DIR did not move Wine's server directory. No protected
runtime path, gate, source implementation, fixture or plan was changed to bypass
this check. XLL runtime requires a writable environment; no full-gate success is
claimed. The report and all three requested audit criteria are complete.

Post-check correction (2026-12-06): the fresh-point audit now annotates its
optional X descriptor with an explicit protocol instead of `object`. Pyright
with the isolated oracle interpreter reports zero errors and zero warnings;
Ruff also passes. The available-X audit again reports 554 retained, zero dropped
and 106 unavailable evaluations. The focused Rust suite passes 13 tests with
three ignored witnesses; explicitly running those witnesses reproduces F1–F3
in 0.01 s. Their grades and the six R2 follow-ups remain applicable.
Regenerating the fresh oracle output in memory reproduces all 330 stored data
rows, every column. The prescribed gate command with checkout-local temporary
and cache directories exits 1 at Octave: `test_pkg.m: 0/1 passed`.
The other Octave tests pass, including all 11281 replay rows with zero
differences. Earlier stages pass, including Pyright's separately run check,
Rust default/no_std, C, Go, wasm, 11305 Python tests and 783 Perl tests.
This run does not reach the later Excel/XLL stages or `GATE GREEN`; the existing
staging limitation remains. No gate or protected implementation is changed.

Recheck R2-5 (2026-12-07): the Excel fresh-point test now reads all ten input
columns and passes the Lambert direction, revolution count and branch selectors
from the variant, as the wasm replay does; it covers `lambert_multi`,
`lambert_min_energy` and `propagate_j2_secular` components. Excel replays f64
only, because the add-in exposes no f32 entry point. `tools/gate.sh` exits 0
with `GATE GREEN`; the XLL runtime stage ran (55 registrations, 0 failures).
XLL runtime availability still depends on a writable Wine environment; where
that is absent the stage is SKIPPED, not passed.

SVERIF: C 2026-12-06 90d7348585da44977daeb88e231c949a289c863d (historical R1 line)

SVERIF: C 2026-12-07 351a877a1de264347e84a17998ee79bf99fb7b0a (historical R3 line)

SVERIF: C 2026-12-07 ffc286ea4618cf7c0d4cde2b8befdf444818984e

SVERIF: C 2026-12-26 649460dee52d857328561e07561e4ac8e141db42

## Recheck R5-5 (2026-12-26)

Closing check of F6 and F7 on the head after the repair rows. No line of `src/`, `go/` or `ada/` is changed in this row.
New fresh points: `tools/sverif/fresh_points.py` (function `extra_rows`, own generator seed, mpmath 60 digits, never the crate) adds 248 rows to `tests/sverif/generated/fresh_points.tsv`; the older rows are unchanged. They are 16 inputs of `cw_state_transition` (two for each window of n t: 1e-8 to 1e-6, 1e-6 to 1e-4, 1e-4 to 1e-2, 1e-2 to 0.3, 0.45 to 0.4999, 0.5001 to 0.55, 0.55 to 0.9, 0.9 to 1; the series and the direct form of `sin(x) - x` change at n t = 1/2, so both sides of it are covered) and 12 inputs of `delaunay_to_classical` with H = -G exactly (retrograde), all in f32 and f64.
- F7 closed: `cw_transition_small_angle_witness` runs without `#[ignore]` and passes on the old rows and on the 6 new inputs of entry [1][0] with n t below 1e-2 (two of them below 1e-6); `fresh_points_f64` and `fresh_points_f32` pass for every other entry and every window.
- F6 closed: `delaunay_f32_retrograde_inclination_witness` runs without `#[ignore]` and passes; `state_to_classical_retrograde_inclination_in_range` and `delaunay_f64_retrograde_inclination_in_range` pass; the 12 new retrograde inputs (component `i` and the five others) pass in f32 and f64 through `fresh_points_f32` and `fresh_points_f64`.
- Other statements: the code changed in `src/classical.rs` and `src/relative.rs` only (plus the shared-type work in `src/float.rs` and `src/uncertain.rs`, which no statement of `docs/sverif/dod.md` names); the statements that name those two files are the ones behind the tests above and the F6 and F7 rows. No other finding is closed here.
Command: `cargo test --offline --test sverif`: 52 passed; 0 failed; 0 ignored. The whole gate is run by the factory.
Open findings: F1 and F2 (grade B). The lowest grade of the open findings is B.
## Open-findings repair evidence (2026-12-31)

The statement table above now names existing executable crossing evidence instead of the stale claim that those tests are unwritten. CHECKED WITH LIMITS means exactly the named finite samples; it does not certify all arguments. The independent assessment recorded below is historical and is not reassigned by this repair.

D3.29: the new regression failed on the base for f32 MIN_POSITIVE. The repaired implementation refuses unresolved L1/L2 coordinates with NoValue, with a coordinate-resolution reason; it also checks the final collinear ordering. This changes an unresolved result/iteration failure to a named representability error. The C regression checks preserved output, optional detail, reason transport and subsequent success.

D4.6: `python3 -I tools/sverif/lagrange_coefficients.py` writes 40 rows from the independent mpmath propagator in `tools/oracle/gen_three_body.py`, using 60 digits and separately rounded caller inputs. It does not call Rust. All four coefficients are obtained by projection onto the initial basis; their condition scales are computed by central differences. The projection adds an absolute unit scale for cancellation at zero time. mpmath 1.3.0 was available for this new file, as recorded in its header; older reference files were not regenerated.

D5/D7 updates: `wasm/tests/replay.mjs` now witnesses NO_CONVERGENCE with a public call in each precision, checks result clearing and recovery. Existing named-wrapper/fresh/metadata tests supersede the historical wasm omission list; Go `TestVectorReplayBothPrecisions` supersedes the historical vector omission. Synthetic Python fallback tests establish translation, not public-input reachability of Panic/UnknownError/NullPointer. Those statuses cannot be forced through safe numeric arguments without fault injection, which would change the production contract.

Remaining limits: D1.23 and D2.20 still need complete semantic/coefficient audits; token checks and successful replay cannot substitute for them. D1.24 and Fresh X/upstream completeness cannot be established from absent permitted upstream source inventories. D5.14 and D6.6 require a complete current added-family inventory and per-function documentation audit. This repair does not claim those audits complete. The full gate is reserved for the factory by this task session.

Focused execution results are listed in `docs/sverif/followups.md`; an unrun check is never a pass.


SVERIF: B 2026-12-31 684fa2904b303a665c4d3c05bf36c93662c86aaa
