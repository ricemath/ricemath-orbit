Plan: add _u/_propagate for part-3 functions in src/classical_u.rs, src/equinoctial_u.rs, src/propagate_u.rs (new, private mods re-exported via plain modules), commit per group. Reuse dual.rs D type. Order: simple classical, delaunay, equinoctial, propagate; then tests/uncertain_part3.rs.
- 2026-12-23T19:41:18Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-40aa3a8be57d4a1f8d81ef3e84d36e21.md, src/dual.rs, src/kepler_u.rs.
classical+delaunay done and tested; next equinoctial_u.rs, propagate_u.rs
- 2026-12-23T19:43:19Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-40aa3a8be57d4a1f8d81ef3e84d36e21.md, src/classical.rs, src/conic_u.rs, src/dual.rs, src/kepler_u.rs, src/lib.rs, tests/uncertain_part3.rs.
equinoctial done; next propagate_u.rs (universal_anomaly, propagate, propagate_j2_secular)
propagate done+tested; state_to_equinoctial and propagate out of scope (array fields). next: run gate, fix pages/specs/go pendingGo/csharp
