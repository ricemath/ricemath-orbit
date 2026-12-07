# SVERIF report: release 0.1 against docs/sverif/dod.md

Date 2026-12-06. Tests-only continuation of F1; production code, specs, release fixtures and plan are unchanged.

`tools/sverif/fresh_points.py` version 2 generates 330 component rows covering all 28 original APIs plus
phasing, departure_delta_v, rendezvous_phase_angle, time_of_flight and true_at_time. Every field of State,
Classical, Equinoctial, Lambert (both directions), Hohmann, BiElliptic and J2Rates is replayed in both types.
The header records Python, mpmath, numpy, scipy availability, date and precision. Cached mpmath 1.4.1
provides route O; system numpy 2.3.5 draws inputs (pinned version 2.5.5). No package source was read or network used.
Scipy is unavailable; the import-only stub supports O. Fresh X and upstream comparison remain SKIPPED.

Cases include elliptic/parabolic/hyperbolic conics, signed universal alpha and dt, short propagation,
both Lambert directions, ascending/descending transfers and signed/tiny phasing. Inputs are independently
rounded before each type's 60-digit oracle evaluation. Scales are `abs(o) + sum abs(ai * doi/dai)`;
central differences use step 1e-25 and 110-digit derivative evaluation near e=1. Exact phasing revs=3
is not differentiated. Existing reference k values and the route O bound in `tests/common/mod.rs` apply:
`abs(y-o) <= k * eps * scale`, including equality when scale is zero. No failed draw is silently dropped.

`tests/sverif.rs` checks fresh O in `fresh_points_f64`/`fresh_points_f32`, every component/scalar and both
Lambert directions in `fresh_component_coverage` (at least two cases each), and absence from release/extension
references after both input roundings in `fresh_inputs_do_not_reuse_reference_cases`. The generator rejects
matches too. `lagrange_determinant_and_propagation_units` reconstructs coefficients by projection and checks
the determinant and length/time rescaling in both types. Existing ignored tests remain unchanged.

Validation pending for this post-check correction: focused replay and lint pass; a full gate is running.
The original coverage test failed against the old scalar schema before the extension. The prior generator
rerun matched the TSV byte-for-byte. Field selection and coverage now share helpers; all cases are retained.

F1, grade B, narrowed: original APIs and five extensions have fresh O evidence. SKIPPED rows below name
remaining gaps; D5–D7 are outside scope. No numerical failure was witnessed, so no new ignored defect test
is needed. Any numerical witness must have a proof and an ignored `SVERIF F<n>` test.

“Yes” describes the named checks, not all real inputs. SKIPPED means the full statement is unestablished.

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
| D1.22 | SKIPPED | Core declares no_std and forbids unsafe; gate builds without default features. A complete allocation/dependency/transcendental audit was not performed in this continuation. |
| D1.23 | SKIPPED | `check_specs.py` reports all 49 implemented; the apparent kepler panic at src/kepler.rs:519 is inside cfg(test). No complete semantic audit for placeholder returns was performed. |
| D1.24 | SKIPPED | No permitted upstream inventory is available; no network/source download was attempted. |
| D2.1 | yes | Fresh O covers every function/component of `anomaly` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.2 | yes | Fresh O covers every function/component of `classical` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.3 | SKIPPED | Existing `tests/conic_point.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.4 | SKIPPED | Existing `tests/delaunay.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.5 | yes | Fresh O covers every function/component of `equinoctial` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.6 | SKIPPED | Existing `tests/equinoctial_longitude.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.7 | yes | Fresh O covers every function/component of `j2` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.8 | SKIPPED | Existing `tests/j2_periods.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.9 | SKIPPED | Existing `tests/j2_propagation.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.10 | yes | Fresh O covers every function/component of `kepler` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.11 | yes | Fresh O covers every function/component of `lambert` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.12 | SKIPPED | Existing `tests/lambert_bounds.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.13 | SKIPPED | Existing `tests/lambert_multi.rs` reference replay is not fresh-point evidence; no fresh O/X rows added for this extension. |
| D2.14 | yes | Fresh O covers every function/component of `maneuver` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.15 | yes | Fresh O covers every function/component of `phasing` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.16 | yes | Fresh O covers every function/component of `propagate` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.17 | yes | Fresh O covers every function/component of `stumpff` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.18 | yes | Fresh O covers every function/component of `time_of_flight` in both precisions; exact coverage assertions in `tests/sverif.rs`. Fresh X unavailable (scipy absent). |
| D2.19 | yes | Read stable anomaly residuals in src/anomaly.rs and src/kepler.rs, Stumpff series/half-angle branches, universal bracket and stable g in src/propagate.rs, safeguarded Illinois weights in src/lambert.rs, quotient burns/hypot in src/maneuver.rs; these implement C8–C12. |
| D2.20 | SKIPPED | The reviewed numerical algorithms use T arithmetic. No published f64-coefficient formula was identified; a complete coefficient inventory was not performed. |
| D3.1 | SKIPPED | The complete extreme matrix over 49 APIs and six vector operations was not generated. Fresh O cases are finite valid inputs; edge tests cover only subsets. |
| D3.2 | SKIPPED | Existing error replays cover named individual errors; not every multiple-invalid-field combination was checked. |
| D3.3 | SKIPPED | Fresh O evaluates rounded inputs independently for f32, but does not exhaust f32 overflow/resolution transitions. |
| D3.4 | SKIPPED | Anomaly fixtures and `tests/anomaly.rs` round trips cover near-one eccentricities; full endpoint/turn matrix not newly checked. |
| D3.5 | SKIPPED | `tests/kepler.rs::true_from_mean_dispatch` and fresh conic cases cover dispatch; full endpoint overflow matrix not checked. |
| D3.6 | SKIPPED | `tests/stumpff.rs::branches_join_and_f32_agrees` and fresh near-zero/large-negative cases cover branches; precision-specific overflow boundary sweep not done. |
| D3.7 | SKIPPED | Fresh universal_anomaly crosses alpha=0 and both dt signs; `tests/propagate.rs` preserves zero dt. The full radial and rv0 crossing matrix is not checked. |
| D3.8 | SKIPPED | Fresh classical_to_state includes e=1 and e>1; `tests/classical.rs::circular_equatorial_and_retrograde` and `asymptote_and_radial_orbits_have_no_value` cover singularities; full crossing matrix not done. |
| D3.9 | SKIPPED | `tests/equinoctial.rs::circular_equatorial_and_domain_rules` covers retrograde and circular rules; not every w=0 and inclination-limit crossing checked. |
| D3.10 | SKIPPED | `tests/conic_point.rs::properties_both_precisions` covers domain limits; full just-inside/on/outside asymptote matrix not audited. |
| D3.11 | SKIPPED | `tests/delaunay.rs::domain_checks_f64` and `domain_checks_f32` exist; full action-limit matrix not audited. |
| D3.12 | SKIPPED | `tests/equinoctial_longitude.rs::circular_turns_extreme_angles_and_input_order` exists; complete eccentricity-boundary matrix not audited. |
| D3.13 | SKIPPED | `tests/lambert.rs::invalid_and_collinear_inputs` and fresh inclined transfers in both directions; vertical-plane and all near-collinear limits not checked. |
| D3.14 | SKIPPED | Fresh moderate-tof Lambert solves meet O bounds; arbitrarily short/long time and unrepresentable limits not swept. |
| D3.15 | SKIPPED | `tests/lambert_multi.rs::invalid_inputs_and_unrepresentable_revolutions` exists; all requested minima/branch crossings not audited. |
| D3.16 | SKIPPED | `tests/maneuver.rs` equal-orbit, swap, rb=r2 and bad-input tests exist; complete endpoint matrix not audited. |
| D3.17 | SKIPPED | Fresh signed and small phasing covers revs=3; existing phasing replay includes u32 maximum and invalid revs; full +/-2pi and apsis crossing sweep not done. |
| D3.18 | SKIPPED | Fresh time-of-flight/true_at_time includes e below/equal/above one; existing round-trip tests cross periods. Full asymptote crossing sweep not done. |
| D3.19 | SKIPPED | `tests/j2.rs` sign, critical inclination, inverse and rejection tests exist; full K/rate boundary sweep not audited. |
| D3.20 | SKIPPED | Existing `tests/j2_periods.rs` replay checks errors; full zero-rate/base crossing sweep not audited. |
| D3.21 | SKIPPED | `tests/j2_propagation.rs` checks dt=0, negative dt, j2=0 and wraps; complete invalid-element matrix not audited. |
| D3.22 | yes | InvalidInput witness: true_from_eccentric(0.5,1). NoValue witness: collinear Lambert endpoints. No reproducible public-call NoConvergence witness established; reachability evidence missing. |
| D4.1 | SKIPPED | `tests/anomaly.rs::elliptic_round_trips`, `mean_anomaly_rises`; full oddness and signed-turn evidence not audited. |
| D4.2 | SKIPPED | `tests/anomaly.rs::hyperbolic_relations` covers inversion, growth and asymptotes; oddness evidence not established. |
| D4.3 | SKIPPED | `tests/kepler.rs::elliptic_odd_and_bounded` covers ellipse bounds; all-solver oddness and near-parabolic continuity not established. |
| D4.4 | yes | `tests/stumpff.rs::double_angle_identity`, `falling_and_positive`, `branches_join_and_f32_agrees`; new fresh O and exact-zero tests. |
| D4.5 | yes | `tests/propagate.rs::dt_zero_is_the_same_bits`, `forward_then_back`, `energy_and_angular_momentum`; fresh O both types. |
| D4.6 | yes | New `tests/sverif.rs::lagrange_determinant_and_propagation_units` reconstructs coefficients from output projections and checks determinant for both precisions and signed dt. |
| D4.7 | yes | `tests/classical.rs::round_trips_and_energy`, `circular_equatorial_and_retrograde`; fresh six-field output replay both types. |
| D4.8 | SKIPPED | `tests/equinoctial.rs::state_round_trips_and_precision`, `classical_round_trips`, `circular_equatorial_and_domain_rules`; no continuity sweep approaching both singular limits. |
| D4.9 | SKIPPED | Existing conic-point state properties and inverse tests; complete vector-derived flight-path identity was not audited. |
| D4.10 | SKIPPED | Existing Delaunay replay/properties; complete circular/retrograde action identities not audited. |
| D4.11 | SKIPPED | Existing longitude inverse/equation tests; all stated lp=0 and turn identities not audited. |
| D4.12 | yes | `tests/lambert.rs::angular_momentum_and_energy`, `quarter_circle_and_long_way`; fresh both-direction six-velocity replay. |
| D4.13 | SKIPPED | `tests/lambert_multi.rs::zero_revolutions_preserve_bits` and endpoint replays exist; independent revolution-count proof not established. |
| D4.14 | yes | `tests/lambert_bounds.rs::replay_both_precisions` runs properties: energy at minimum-energy time and sign at 0.99/1.01 parabolic time. |
| D4.15 | yes | `tests/maneuver.rs::equal_orbit_burns_are_zero`, `reversed_transfer_negates_burns`, `bielliptic_with_rb_at_r2_is_hohmann`, `combined_plane_change_bounds`. |
| D4.16 | yes | `tests/phasing.rs::physical_limits` checks both types: zero-phase periods/burns, escape limit and equal-radius rendezvous angle. |
| D4.17 | yes | `tests/time_of_flight.rs::round_trip_and_period_sum` checks all conics and ellipse forward/reverse period sum in both precisions. |
| D4.18 | yes | `tests/j2.rs::nodal_rate_sign`, `critical_inclination`, `sun_synchronous_round_trip`. |
| D4.19 | yes | `tests/j2_periods.rs::sun_synchronous_round_trip`, `zero_j2_gives_the_kepler_period`, both precisions. |
| D4.20 | yes | `tests/j2_propagation.rs::given_oracles_when_replayed_then_all_bounds_errors_and_properties_hold` invokes properties/edges for both types, including j2=0 Cartesian comparison and time reversal. |
| D4.21 | SKIPPED | New propagation unit-rescaling check covers positions/speeds/mu/time in both types; no full API rate/angle/element rescaling matrix. |
| D4.22 | SKIPPED | src/vector.rs uses explicit operation order and scaled norm; full representable-subnormal range and identity matrix not audited. |

D5.1–D5.13, D6.1–D6.5 and D7.1–D7.8: SKIPPED in this continuation; binding and release audits remain outside its scope. The gate result alone does not prove their full statements.

SVERIF: B 2026-12-06
