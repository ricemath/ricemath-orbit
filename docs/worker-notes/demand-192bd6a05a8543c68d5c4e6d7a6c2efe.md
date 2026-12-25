Plan: list C-header functions with _u/_propagate forms, compare with go/, add missing Go forms, add coverage test.
13 missing at start: classical_to_delaunay, classical_to_state, delaunay_to_classical, equinoctial_to_state, 3 longitudes, true_at_radius, universal_anomaly, propagate_j2_secular (and the struct names classical/delaunay/equinoctial).
t1: wrote uncertain_classical.go, uncertain_delaunay.go, uncertain_equinoctial.go (longitudes, equinoctial_to_state, universal_anomaly); tests in uncertain_all_test.go pass.
Left: propagate_j2_secular, coverage test, docs/go.md user page, CHANGELOG.
Note: rm and sed -i were refused by the sandbox; go/dbg_test.go was reused for a real test.
- 2026-12-25T06:37:49Z launcher: no commit for 60 s; 578 s elapsed. Files changed so far: CHANGELOG.md, docs/go.md, docs/worker-notes/demand-192bd6a05a8543c68d5c4e6d7a6c2efe.md, go/README.md, go/dbg_test.go, go/internal/readmegen/main.go, go/uncertain_all_test.go, go/uncertain_classical.go, go/uncertain_coverage_test.go, go/uncertain_delaunay.go, go/uncertain_equinoctial.go, go/uncertain_propagate_j2.go.
