# Worker notes: demand-ea47cc2b820d4efb810d95c1c0d2d9c2

Goal: Add the 12 three-body and covariance functions (cr3bp_*, jacobi_constant, lagrange_points, state_transition_matrix, propagate_covariance, propagate_covariance_with_noise; f64 and f32) to C#, Java, Perl, and MATLAB, with replay tests against tests/data/three_body.tsv and invalid-input tests, plus docs sections with gate-checked examples, fixing SGP4 notes in docs/perl.md and docs/python.md, and adding a CHANGELOG.md line.
Plan: Inspect C header, existing bindings, generators, and gate.sh steps for csharp, java, perl, matlab, and docs; implement missing functions + tests + docs per language; run focused gate steps for each language and docs; commit frequently.
- Turn 1: Starting reconnaissance of C header, bindings layout, generators, and tools/gate.sh.
- 2026-12-26T01:22:33Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ea47cc2b820d4efb810d95c1c0d2d9c2.md.
