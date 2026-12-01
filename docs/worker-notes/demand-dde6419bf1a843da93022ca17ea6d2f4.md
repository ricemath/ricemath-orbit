Implement Delaunay conversions in the authorized classical module with independent generated oracle data.
Start with replay tests that fail before implementation; preserve shared modules and existing fixtures.
Validate f32/f64, domain errors, and round-trip properties, then run the repository gate.
Read repository rules; CodeGraph has zero indexed files, so direct reads are required. The specified oracle interpreter is absent; checking available packages.
Initial Rust test fails as required: Delaunay API does not exist. Offline package resolution failed; checking existing oracle environments without network.
Implemented elliptic conversions with field-ordered checks and stable action differences. Found an existing Python environment with mpmath, numpy and scipy; generating independent references.
