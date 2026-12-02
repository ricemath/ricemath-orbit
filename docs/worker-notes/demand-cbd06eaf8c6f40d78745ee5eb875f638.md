Will reduce the existing Go port to the enforced 400-line budget.
Preserve public behavior and fixture coverage; use compact shared test structure.
Run focused Go tests and the declared project gate after edits.
Reduced duplicate test dispatch and omitted optional property ports; sizing the retained replay coverage next.
Focused race tests started; preserving early Rust error checks while reducing test boilerplate.
Retained fixture replays now use shared checks; fixed dispatcher handling of error-only rows. Reducing remaining 35 lines without changing public semantics.
Shared Stumpff dispatch and adjacent finite-result checks; focused replays passed before these behavior-preserving reductions.
Six Go files reduced to under 400 lines; all Go race tests passed. Starting full project gate.
Omitted optional Rust property ports: double_angle_identity, falling_and_positive, branches_join_and_f32_agrees, values_at_zero_and_series_join, identity_and_large_negative_psi, norm_scales, round_trips_and_energy, f32_agrees_with_f64, circular_equatorial_and_retrograde, asymptote_and_radial_orbits_have_no_value, properties_both_precisions, circular_actions, domain_checks_f64, domain_checks_f32. Lambert tests deferred until the Lambert Go row.
Gate reached Go lint but staticcheck cache was read-only. Rerunning with writable caches under /tmp.
Finished: six Go files total 399 lines (was 771); focused and full race tests pass, formatting and lint pass, project gate exits 0 with GATE GREEN. No git writes performed.
