# Repair evidence and remaining limits

This ledger repairs missing dispositions. It does not declare every verification claim proved. Entries marked verification open retain work for the next independent check. The original task blocks below remain unchanged.

F1: repaired evidence for the named crossing samples, independent conic Lagrange coefficients, covariance, phase volume, body positions, drift extremes and uncertainty seams is linked below. The unresolved-collinear-separation defect is repaired with a regression that failed on the base. Full semantic/coefficient audits and exhaustive extreme combinations remain open; no grade is assigned.

F2: repaired C unresolved-separation output/detail/recovery and wasm public convergence witnesses are listed below. Repaired shared binding precision/provenance guidance is checked by `tests/sverif.rs::closure::binding_guides_state_precision_and_provenance`. Existing wasm named-wrapper/fresh/transport checks, Go vector replay and Python fresh replay contradict the older omission list; see the report addendum. Unreachable panic/fallback statuses and remaining binding execution limits are stated there. F2 is not represented as a complete fresh binding audit.

F3: repaired core precision/provenance witness remains enabled. F4: repaired finite-range witness remains enabled. F5: repaired near-parabolic time witness remains enabled. F6 and F7: repaired witnesses already run without ignore at the task base; no ignore is removed by this change.

| Statement | Disposition and evidence |
|---|---|
| D1.23 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D1.23. Limit: A complete semantic audit of all handwritten and generated public bodies is still required. Successful numeric replay and token checks cannot prove absence of plausible constant placeholders. Existing record: `check_specs.py` reports all 49 implemented; the apparent kepler panic at src/kepler.rs:519 is inside cfg(test). No complete semantic audit for placeholder returns was performed. |
| D1.24 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D1.24. Limit: Cannot close in this offline repository: no permitted upstream inventory or source text is supplied. Licence and provenance must be established before a source is read; do not infer an inventory from memory. Existing record: No permitted upstream inventory is available; no network/source download was attempted. |
| D2.20 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D2.20. Limit: A complete coefficient inventory is still required. Caller-type execution in sampled formulas does not classify every coefficient in extension or generated code. Existing record: The reviewed numerical algorithms use T arithmetic. No published f64-coefficient formula was identified; a complete coefficient inventory was not performed. |
| D3.1 | repaired evidence: `tests/sverif.rs::core_signed_zero_and_subnormal_scalar_inputs`; `tests/sverif.rs::core_vectors_subnormal_to_large_and_signed_zero`; `tests/sverif.rs::vectors_every_f32_subnormal_and_f64_subnormal_binades`. Limit: finite scalar samples and all f32 subnormal norm magnitudes, not all combinations of every argument. Full cross-product verification remains open. |
| D3.2 | repaired evidence: `tests/sverif.rs::core_edge_invalid_order_both_precisions`; `tests/sverif.rs::core_classical_equinoctial_and_time_domain_crossings`. Limit: NaN/infinity argument-order sweeps and suffix-invalid element fields in both precisions; not every simultaneous invalid bit pattern. |
| D3.3 | repaired evidence: `tests/sverif.rs::core_stumpff_joins_and_precision_overflow`; `tests/sverif.rs::core_c3_f32_finite_range_witness`; `tests/sverif.rs::core_signed_zero_and_subnormal_scalar_inputs`. Limit: precision-specific Stumpff overflow brackets and scalar subnormal samples, not every API resolution transition. |
| D3.4 | repaired evidence: `tests/sverif.rs::core_anomaly_inverse_oddness_turns_and_parabolic_crossing`; `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns`. Limit: both precisions, near-one eccentricities, signed turns and hyperbolic asymptote crossings; bounded samples do not prove every real input. |
| D3.5 | repaired evidence: `tests/sverif.rs::core_anomaly_inverse_oddness_turns_and_parabolic_crossing`. Limit: elliptic/parabolic/hyperbolic dispatch and signed small means, with Barker round trips; finite samples only. |
| D3.6 | repaired evidence: `tests/sverif.rs::core_stumpff_joins_and_precision_overflow`. Limit: both sides of -1, 0 and 1, independent 24-term recurrence, and logarithmically bracketed overflow in each precision. The 4% psi offset avoids threshold-rounding ambiguity. |
| D3.7 | repaired evidence: `tests/sverif.rs::core_propagation_determinant_conservation_and_units`. Limit: alpha and radial-velocity sign crossings, signed dt and radial motion in f32/f64; conservation and determinant bounds on the tested states. |
| D3.8 | repaired evidence: `tests/sverif.rs::core_classical_equinoctial_and_time_domain_crossings`. Limit: e=0, e=1, both sides of the hyperbolic asymptote, radial rejection and invalid-field order in both precisions. |
| D3.9 | repaired evidence: `tests/sverif.rs::core_classical_equinoctial_and_time_domain_crossings`; `tests/sverif.rs::equinoctial_fresh_round_trips_and_singular_continuity`. Limit: w crosses zero at l=0, f=-1; exact retrograde/radial states reject; circular and equatorial samples cover both precisions. |
| D3.13 | repaired evidence: `tests/sverif.rs::lambert_geometry_energy_and_time_limits`. Limit: inclined, vertical and near-collinear geometries in both directions and precisions; no exhaustive geometry claim. |
| D3.14 | repaired evidence: `tests/sverif.rs::lambert_geometry_energy_and_time_limits`. Limit: sampled short/long times and unrepresentable limits; not arbitrarily extreme real times. |
| D3.15 | repaired evidence: `tests/sverif.rs::lambert_multi_crosses_time_minima`; `tests/sverif.rs::lambert_multi_endpoints_and_independent_revolution_count`; `tests/sverif.rs::lambert_multi_zero_revolutions_bit_identical_on_fresh_points`. Limit: both directions/branches, revolutions 0 to 3 and rejected unrepresentable revolution ranges; finite geometries. |
| D3.16 | repaired evidence: `tests/sverif.rs::core_maneuver_endpoints_limits_and_units`. Limit: equal/reversed radii, rb=max(r1,r2), zero speeds, angle endpoints and radius perturbations in both precisions. |
| D3.17 | repaired evidence: `tests/sverif.rs::core_maneuver_endpoints_limits_and_units`. Limit: both signs near 2pi, revs=0 argument ordering, and apsis positivity boundary; u32 maximum remains covered by the phasing replay. |
| D3.18 | repaired evidence: `tests/sverif.rs::core_classical_equinoctial_and_time_domain_crossings`; `tests/sverif.rs::core_near_parabolic_time_integral_witness`. Limit: inside/outside each open-orbit asymptote and e below/equal/above one, signed times and period round trips; finite samples. |
| D3.19 | repaired evidence: `tests/sverif.rs::j2_zero_rate_and_base_crossings`. Limit: zero/negative J2, inclination endpoints, attainable-rate crossings in both precisions. |
| D3.20 | repaired evidence: `tests/sverif.rs::j2_zero_rate_and_base_crossings`. Limit: zero apsidal rate, nodal sum and inverse-axis base crossings in both precisions. |
| D3.21 | repaired evidence: `tests/sverif.rs::j2_secular_wraps_and_invalid_elements`. Limit: zero/signed dt, zero J2, angle wraps and invalid elements in both precisions. |
| D4.1 | repaired evidence: `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns`. Limit: eight principal arguments, eccentricities 0, 1/2, 1-eps and 1+eps, 2, 4; signed turns -2, -1, 1, 2 where periodic. Both f32 and f64. Bounds include result and turn magnitude because shifted-input range reduction rounds. Extreme mean magnitudes and all near-parabolic continuity seams remain a separate matrix. |
| D4.2 | repaired evidence: `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns`. Limit: eight principal arguments, eccentricities 0, 1/2, 1-eps and 1+eps, 2, 4; signed turns -2, -1, 1, 2 where periodic. Both f32 and f64. Bounds include result and turn magnitude because shifted-input range reduction rounds. Extreme mean magnitudes and all near-parabolic continuity seams remain a separate matrix. |
| D4.3 | repaired evidence: `tests/sverif.rs::closure::all_anomaly_solver_oddness_and_signed_turns`. Limit: eight principal arguments, eccentricities 0, 1/2, 1-eps and 1+eps, 2, 4; signed turns -2, -1, 1, 2 where periodic. Both f32 and f64. Bounds include result and turn magnitude because shifted-input range reduction rounds. Extreme mean magnitudes and all near-parabolic continuity seams remain a separate matrix. |
| D4.6 | repaired evidence: `tests/sverif.rs::closure::conic_lagrange_coefficients_match_independent_projection`. Limit: 40 independent mpmath cases: four speeds, five signed times and separately rounded f32/f64 inputs. All four coefficients use condition scales from central differences plus the Gram-projection rounding scale. No collinear basis is used. |
| D2.28 | repaired evidence: `tests/sverif.rs::closure::covariance_matches_independent_double_sum_and_noise`. Limit: f64 correlated covariance and diagonal Q at three signed times; no independent oracle of M is claimed. |
| D2.30 | repaired evidence: `tests/lambert_izzo.rs::multi_revolution_roots_propagate_and_match`. Limit: one inclined geometry, revs 1 to 3, both directions and branches; SGP4 has its own published-case replay in tests/sgp4.rs. |
| D2.31 | repaired evidence: `tests/sverif.rs::closure::uncertainty_modules_match_differences_and_reject_bad_deviations`. Limit: one smooth member in each of eight original modules; central differences balance truncation and rounding with h=eps^(1/3); stored mpmath derivatives replay separately. |
| D3.26 | repaired evidence: `tests/sverif.rs::closure::singular_times_body_positions_and_drift_extremes`. Limit: n tof = pi, 2pi, 3pi, 4pi in f32/f64; arbitrary roots of the planar determinant remain outside this sample. |
| D3.27 | repaired evidence: `tests/sverif.rs::closure::singular_times_body_positions_and_drift_extremes`. Limit: signed minimum subnormal, minimum normal and maximum finite da in each precision; overflow must give NoValue. |
| D3.28 | repaired evidence: `tests/sverif.rs::closure::singular_times_body_positions_and_drift_extremes`. Limit: both body positions at m=1/2 in f32/f64; spec requires InvalidInput(r), not a finite acceleration. |
| D3.29 | repaired evidence: `tests/sverif.rs::closure::lagrange_points_reject_unrepresentable_collinear_separation`. Limit: smallest normal and subnormal m in both precisions now give NoValue; L1/L2 separations round to the secondary coordinate, so returning five distinct rest points is impossible in that output representation. Resolved epsilon-scale and half-mass cases retain strict ordering. C transport proof: capi/tests/sverif.rs::unresolved_lagrange_points_preserve_output_and_recover. |
| D3.32 | repaired evidence: `tests/sgp4.rs::given_invalid_elements_when_initialized_then_named_errors`. Limit: also period-boundary, nonfinite-input and decaying-case tests in that file; no full orbital-element sweep. |
| D3.33 | repaired evidence: `tests/lambert_izzo.rs::errors`. Limit: revolution range and geometry rejection are checked alongside the multi-revolution endpoint test; no exhaustive bit-pattern claim. |
| D3.34 | repaired evidence: `tests/sverif.rs::closure::uncertainty_modules_match_differences_and_reject_bad_deviations`. Limit: zero, negative, NaN and infinite deviations for one member per original module; actual error is UncertainError::BadStdDev, not core InvalidInput. |
| D3.35 | repaired evidence: `tests/sverif.rs::closure::forward_uncertainty_is_continuous_at_smooth_regime_crossings`. Limit: f32/f64 c2 across zero and radius_at_true across e=1, checked against analytic derivative limits. A single anomaly coordinate across different conics is not a continuous shared parametrization; endpoint/jump exclusions remain tested in tests/uncertain_part3.rs and tests/uncertain_part3_propagate.rs. |
| D4.24 | repaired evidence: `tests/sverif.rs::closure::cw_and_two_body_preserve_phase_volume`. Limit: f64 determinant by pivoted elimination at five signed times; tests/relative.rs covers semigroup and rendezvous separately. |
| D4.26 | repaired evidence: `tests/sverif.rs::closure::cw_and_two_body_preserve_phase_volume`. Limit: f64 two-body determinant at five signed times; tests/three_body_covariance.rs covers inverse, symmetry and diagonal. |
| D4.28 | repaired evidence: `tests/sverif.rs::closure::uncertainty_modules_match_differences_and_reject_bad_deviations`. Limit: eight representative propagate forms; tests/uncertain_anomaly.rs and tests/uncertain_maneuver_stumpff.rs separately test u-form value bits. |
| D5.14 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D5.14. Limit: Current added-family binding inventories still need a complete cross-surface audit; older counts of 55 are historical and are not the current API size. Existing record: not checked in this row. |
| D5.15 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D5.15. Limit: Added-family binding suites must still be executed or individually named unavailable. Historical replay success is not a run on this head. Existing record: not checked in this row. |
| D6.6 | repaired disposition; verification open. Evidence: `docs/sverif/report.md` statement D6.6. Limit: A per-function audit of the added-family rustdoc is still required. Shared guide repairs do not establish every local citation, unit and precision statement. Existing record: not checked in this row. |
| D6.7 | repaired evidence: `python3 -I tools/bibliography.py --check`. Limit: register and method anchors only; this command cannot supply unread source text. |

Focused execution results are recorded in the report addendum. Full gate execution belongs to the factory. A missing tool or an unrun suite is never counted as a pass.

## Focused execution for this repair

- Retained page-contract review: repaired `docs/c-api.md` by moving the numerical precision and provenance section before Technical notes. The exact footer is again last, and Technical notes is the last section. `python3 -I tools/check_pages.py` failed with both reported diagnostics before the move and exits 0 after it; `python3 -I tools/check_pages.py --self-test` passes. The precision and provenance text is unchanged. Focused rerun: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes all 64 tests, with zero ignored, in 15.56 seconds; this includes the binding-guide and repair-ledger checks. The page and user-text checks, including their self-tests, pass. The full gate remains for the factory under the session rule.

- Generator post-check repair: `pyright tools/sverif/lagrange_coefficients.py` previously reported two string-join errors; `refurb tools/sverif/lagrange_coefficients.py` reported four FURB109 findings. Explicit string conversion and tuple loop iterables repair these findings without adding functions or changing reference arithmetic. The same commands, the focused Ruff check and byte-identical regeneration check verify the repair.

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test three_body_covariance --test uncertain_part3 --test uncertain_part3_propagate`: 64 + 10 + 5 + 3 passed; zero ignored. The added tests each finish below one second.
- `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-orbit-capi --test sverif`: the output/detail/recovery regression passes. The C replay suite also passes all 7 tests. The base failed the corresponding core regression for f32 MIN_POSITIVE before the source repair.
- `node wasm/tests/replay.mjs target/wasm/fixture_results.tsv target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm`: 14575 equal-bit rows and 1888 independent fresh component/precision checks pass, including the new public convergence witnesses.
- `node wasm/tests/three_body.mjs target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm`: 827 rows pass.
- Python replay with the freshly built C library and native R rows: `python3 -m pytest -q -p no:cacheprovider python/tests/test_replay.py`: 11 pass. This includes fresh independent O and synthetic error-translation fallback/snapshot checks.
- `go -C go test -p 2 -run 'TestVectorReplayBothPrecisions|TestThreeBody' ./...` with offline module lookup and a workspace build cache: pass. The cgo package was excluded by its normal build tags and is not counted as a cgo pass.
- Focused Clippy with warnings denied passes for both new Rust test targets; the core no-default-features check passes. The wasm type check passes (86 Functions members), and the extra Go public API inventory test passes.
- Parts, specs, fixture MANIFEST, bibliography, rustdoc section, lint-baseline, complete number-form, rustfmt and Ruff checks pass. No fixture MANIFEST or original fixture value was changed.

Remaining independent work is explicitly retained in the table: complete semantic/coefficient audits (D1.23/D2.20), permitted upstream inventory (D1.24), complete current cross-binding inventory (D5.14), all added-family suite runs (D5.15), and per-function added-family rustdoc audit (D6.6). The new finite tests are proof of their samples, not a replacement for those audits. No new grade is assigned. Full-gate execution is deferred to factory validation as the work packet requires.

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
