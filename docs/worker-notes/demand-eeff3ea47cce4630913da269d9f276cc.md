Task ORBIT-FN-DOCS-3-VECTOR: add Usage, Examples and See also rustdoc to the 6 functions of src/vector.rs; docs only.
All 6 are infallible, so no # Errors. There is no spec/vector.yaml; facts come from the code and PLAN.md C7.
vector functions are not re-exported at the crate root (src/lib.rs, not to be changed): doctests use ricemath_orbit::vector::<fn>.
- start: read vector.rs, lib.rs, AGENTS.md; next: edit docs.
- docs for all 6 functions written. Passed: cargo test (37 doctests, 6 in vector), --no-default-features, fmt, clippy, check_lints, check_specs.
- last: tools/gate.sh and cargo doc were refused (approval required), not retried; full gate and rustdoc -D warnings are left to the factory.
