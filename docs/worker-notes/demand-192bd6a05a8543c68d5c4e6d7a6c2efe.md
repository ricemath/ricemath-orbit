Plan: list C-header functions with _u/_propagate forms, compare with go/, add missing Go forms, add coverage test.
13 missing at start: classical_to_delaunay, classical_to_state, delaunay_to_classical, equinoctial_to_state, 3 longitudes, true_at_radius, universal_anomaly, propagate_j2_secular (and the struct names classical/delaunay/equinoctial).
t1: wrote uncertain_classical.go, uncertain_delaunay.go, uncertain_equinoctial.go (longitudes, equinoctial_to_state, universal_anomaly); tests in uncertain_all_test.go pass.
Left: propagate_j2_secular, coverage test, docs/go.md user page, CHANGELOG.
Note: rm and sed -i were refused by the sandbox; go/dbg_test.go was reused for a real test.
