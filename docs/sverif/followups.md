# Repair evidence and remaining limits

This ledger repairs missing dispositions. It does not declare every verification claim proved. Entries marked verification open retain work for the next independent check. The original task blocks below remain unchanged.

F1: repaired evidence for covariance, Lagrange coefficients, phase volume, body positions, drift extremes and representative uncertainty propagation is linked below. Full extreme/crossing and semantic audits remain open; no grade is assigned.

F2: repaired shared binding precision/provenance guidance is checked by `tests/sverif.rs::closure::binding_guides_state_precision_and_provenance`. Existing wasm named-wrapper/fresh/transport checks, Go vector replay and Python fresh replay contradict the older omission list; see the report addendum. Unreachable panic/fallback statuses and remaining binding execution limits are stated there. F2 is not represented as a complete fresh binding audit.

F3: repaired core precision/provenance witness remains enabled. F4: repaired finite-range witness remains enabled. F5: repaired near-parabolic time witness remains enabled. F6 and F7: repaired witnesses already run without ignore at the task base; no ignore is removed by this change.

| Statement | Disposition and evidence |
|---|---|
| D1.23 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D1.23. Limit: A complete semantic audit of all handwritten and generated public bodies is still required. Successful numeric replay and token checks cannot prove absence of plausible constant placeholders. Existing record: `check_specs.py` reports all 49 implemented; the apparent kepler panic at src/kepler.rs:519 is inside cfg(test). No complete semantic audit for placeholder returns was performed. |
| D1.24 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D1.24. Limit: Cannot close in this offline repository: no permitted upstream inventory or source text is supplied. Licence and provenance must be established before a source is read; do not infer an inventory from memory. Existing record: No permitted upstream inventory is available; no network/source download was attempted. |
| D2.20 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D2.20. Limit: A complete coefficient inventory is still required. Caller-type execution in sampled formulas does not classify every coefficient in extension or generated code. Existing record: The reviewed numerical algorithms use T arithmetic. No published f64-coefficient formula was identified; a complete coefficient inventory was not performed. |
| D3.1 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.1. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: The complete extreme matrix over 49 APIs and six vector operations was not generated. Fresh O cases are finite valid inputs; edge tests cover only subsets. |
| D3.2 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.2. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: Existing error replays cover named individual errors; not every multiple-invalid-field combination was checked. |
| D3.3 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.3. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: Fresh O evaluates rounded inputs independently for f32, but does not exhaust f32 overflow/resolution transitions. |
| D3.4 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.4. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: Anomaly fixtures and `tests/anomaly.rs` round trips cover near-one eccentricities; full endpoint/turn matrix not newly checked. |
| D3.5 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.5. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: `tests/kepler.rs::true_from_mean_dispatch` and fresh conic cases cover dispatch; full endpoint overflow matrix not checked. |
| D3.6 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.6. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: `tests/stumpff.rs::branches_join_and_f32_agrees` and fresh near-zero/large-negative cases cover branches; precision-specific overflow boundary sweep not done. |
| D3.7 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.7. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: Fresh universal_anomaly crosses alpha=0 and both dt signs; `tests/propagate.rs` preserves zero dt. The full radial and rv0 crossing matrix is not checked. |
| D3.8 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.8. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: Fresh classical_to_state includes e=1 and e>1; `tests/classical.rs::circular_equatorial_and_retrograde` and `asymptote_and_radial_orbits_have_no_value` cover singularities; full crossing matrix not done. |
| D3.9 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.9. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: `tests/equinoctial.rs::circular_equatorial_and_domain_rules` covers retrograde and circular rules; not every w=0 and inclination-limit crossing checked. |
| D3.13 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.13. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: `tests/lambert.rs::invalid_and_collinear_inputs` and fresh inclined transfers in both directions; vertical-plane and all near-collinear limits not checked. |
| D3.14 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.14. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: Fresh moderate-tof Lambert solves meet O bounds; arbitrarily short/long time and unrepresentable limits not swept. |
| D3.15 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.15. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: `tests/lambert_multi.rs::invalid_inputs_and_unrepresentable_revolutions` exists; all requested minima/branch crossings not audited. |
| D3.16 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.16. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: `tests/maneuver.rs` equal-orbit, swap, rb=r2 and bad-input tests exist; complete endpoint matrix not audited. |
| D3.17 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.17. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: Fresh signed and small phasing covers revs=3; existing phasing replay includes u32 maximum and invalid revs; full +/-2pi and apsis crossing sweep not done. |
| D3.18 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.18. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: Fresh time-of-flight/true_at_time includes e below/equal/above one; existing round-trip tests cross periods. Full asymptote crossing sweep not done. |
| D3.19 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.19. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: `tests/j2.rs` sign, critical inclination, inverse and rejection tests exist; full K/rate boundary sweep not audited. |
| D3.20 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.20. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: Existing `tests/j2_periods.rs` replay checks errors; full zero-rate/base crossing sweep not audited. |
| D3.21 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.21. Limit: The full crossing matrix remains unwritten. Existing bounded evidence is retained below; it does not establish every endpoint or precision transition. Existing record: `tests/j2_propagation.rs` checks dt=0, negative dt, j2=0 and wraps; complete invalid-element matrix not audited. |
| D4.1 | repaired evidence: `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns`. Limit: eight principal arguments, eccentricities 0, 1/2, 1-eps and 1+eps, 2, 4; signed turns -2, -1, 1, 2 where periodic. Both f32 and f64. Bounds include result and turn magnitude because shifted-input range reduction rounds. Extreme mean magnitudes and all near-parabolic continuity seams remain a separate matrix. |
| D4.2 | repaired evidence: `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns`. Limit: eight principal arguments, eccentricities 0, 1/2, 1-eps and 1+eps, 2, 4; signed turns -2, -1, 1, 2 where periodic. Both f32 and f64. Bounds include result and turn magnitude because shifted-input range reduction rounds. Extreme mean magnitudes and all near-parabolic continuity seams remain a separate matrix. |
| D4.3 | repaired evidence: `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns`. Limit: eight principal arguments, eccentricities 0, 1/2, 1-eps and 1+eps, 2, 4; signed turns -2, -1, 1, 2 where periodic. Both f32 and f64. Bounds include result and turn magnitude because shifted-input range reduction rounds. Extreme mean magnitudes and all near-parabolic continuity seams remain a separate matrix. |
| D4.6 | repaired evidence: `tests/sverif.rs::closure::circular_lagrange_coefficients_match_analytic_rotation`. Limit: unit circular orbit at five signed times; independent analytic rotation checks all four coefficients, not the full conic family. |
| D2.28 | repaired evidence: `tests/sverif.rs::closure::covariance_matches_independent_double_sum_and_noise`. Limit: f64 correlated covariance and diagonal Q at three signed times; no independent oracle of M is claimed. |
| D2.30 | repaired evidence: `tests/lambert_izzo.rs::multi_revolution_roots_propagate_and_match`. Limit: one inclined geometry, revs 1 to 3, both directions and branches; SGP4 has its own published-case replay in tests/sgp4.rs. |
| D2.31 | repaired evidence: `tests/sverif.rs::closure::uncertainty_modules_match_differences_and_reject_bad_deviations`. Limit: one smooth member in each of eight original modules; central differences balance truncation and rounding with h=eps^(1/3); stored mpmath derivatives replay separately. |
| D3.26 | repaired evidence: `tests/sverif.rs::closure::singular_times_body_positions_and_drift_extremes`. Limit: n tof = pi, 2pi, 3pi, 4pi in f32/f64; arbitrary roots of the planar determinant remain outside this sample. |
| D3.27 | repaired evidence: `tests/sverif.rs::closure::singular_times_body_positions_and_drift_extremes`. Limit: signed minimum subnormal, minimum normal and maximum finite da in each precision; overflow must give NoValue. |
| D3.28 | repaired evidence: `tests/sverif.rs::closure::singular_times_body_positions_and_drift_extremes`. Limit: both body positions at m=1/2 in f32/f64; spec requires InvalidInput(r), not a finite acceleration. |
| D3.29 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.29. Limit: The smallest-normal mass ratio still needs a dedicated representability audit: near-unit L1/L2 separation can be smaller than one f32 spacing. Strict ordering is not implied by finite output. Existing record: not checked in this row: m = 3e-6, 0.01215, 0.3, 0.5 pass; the f32 smallest normal m was not run. |
| D3.32 | repaired evidence: `tests/sgp4.rs::given_invalid_elements_when_initialized_then_named_errors`. Limit: also period-boundary, nonfinite-input and decaying-case tests in that file; no full orbital-element sweep. |
| D3.33 | repaired evidence: `tests/lambert_izzo.rs::errors`. Limit: revolution range and geometry rejection are checked alongside the multi-revolution endpoint test; no exhaustive bit-pattern claim. |
| D3.34 | repaired evidence: `tests/sverif.rs::closure::uncertainty_modules_match_differences_and_reject_bad_deviations`. Limit: zero, negative, NaN and infinite deviations for one member per original module; actual error is UncertainError::BadStdDev, not core InvalidInput. |
| D3.35 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D3.35. Limit: Paired uncertainty continuity across all specified regime boundaries is still required. Smooth-point finite differences do not establish continuity at a seam. Existing record: not checked in this row. |
| D4.24 | repaired evidence: `tests/sverif.rs::closure::cw_and_two_body_preserve_phase_volume`. Limit: f64 determinant by pivoted elimination at five signed times; tests/relative.rs covers semigroup and rendezvous separately. |
| D4.26 | repaired evidence: `tests/sverif.rs::closure::cw_and_two_body_preserve_phase_volume`. Limit: f64 two-body determinant at five signed times; tests/three_body_covariance.rs covers inverse, symmetry and diagonal. |
| D4.28 | repaired evidence: `tests/sverif.rs::closure::uncertainty_modules_match_differences_and_reject_bad_deviations`. Limit: eight representative propagate forms; tests/uncertain_anomaly.rs and tests/uncertain_maneuver_stumpff.rs separately test u-form value bits. |
| D5.14 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D5.14. Limit: Current added-family binding inventories still need a complete cross-surface audit; older counts of 55 are historical and are not the current API size. Existing record: not checked in this row. |
| D5.15 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D5.15. Limit: Added-family binding suites must still be executed or individually named unavailable. Historical replay success is not a run on this head. Existing record: not checked in this row. |
| D6.6 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D6.6. Limit: A per-function audit of the added-family rustdoc is still required. Shared guide repairs do not establish every local citation, unit and precision statement. Existing record: not checked in this row. |
| D6.7 | repaired evidence: `python3 -I tools/bibliography.py --check`. Limit: register and method anchors only; this command cannot supply unread source text. |

Focused execution results are recorded in the report addendum. Full gate execution belongs to the factory. A missing tool or an unrun suite is never counted as a pass.

## Original continuation packets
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
