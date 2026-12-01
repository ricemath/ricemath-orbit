Implement Delaunay conversions in the authorized classical module with independent generated oracle data.
Start with replay tests that fail before implementation; preserve shared modules and existing fixtures.
Validate f32/f64, domain errors, and round-trip properties, then run the repository gate.
Read repository rules; CodeGraph has zero indexed files, so direct reads are required. The specified oracle interpreter is absent; checking available packages.
Initial Rust test fails as required: Delaunay API does not exist. Offline package resolution failed; checking existing oracle environments without network.
Implemented elliptic conversions with field-ordered checks and stable action differences. Found an existing Python environment with mpmath, numpy and scipy; generating independent references.
- 2026-12-01T15:43:29Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-dde6419bf1a843da93022ca17ea6d2f4.md, src/classical.rs, tests/data/delaunay.tsv, tests/data/delaunay_f32.tsv, tests/delaunay.rs, tools/oracle/gen_delaunay.py.
Generated both oracle files with 480 value rows and five domain errors each. Added replay, action invariants, round trips and invalid-field tests; focused checks underway.
Both precision replays and domain/property checks pass: five tests in 0.01 seconds. Finishing generator lint and running the complete gate next.
Gate now passes specification, formatting, clippy and lint checks. Full Rust, no_std, documentation and validation-report checks are running.
Completed: gate ended GATE GREEN, including full default/no_std tests, clippy, Python lint, doctests, unchanged validation report, and thumbv7em-none-eabihf build. Initial missing-API failure established the base fails; both generated datasets replay within bounds.
