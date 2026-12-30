Plan: pin libm =0.2.16, add tests edge_inputs/properties/api_names. Start by reading AGENTS.md, Cargo.toml, public API.
t1: read API; 154 functions in functions.d registry; next: pin libm, write api_names, edge_inputs (macro per function)
t2: gaps tsv + pins comments done, api_names passes except edge list; writing edge_inputs.rs
t3: edge_inputs.rs passes (no faults found); next properties.rs, libm test, changelog, clippy
t4: properties.rs passes; fixing clippy, then libm test in plain_api_unchanged, changelog
t5: all new tests pass; final commit
