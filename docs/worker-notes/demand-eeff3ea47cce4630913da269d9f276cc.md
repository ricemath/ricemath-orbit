Task ORBIT-FN-DOCS-3-VECTOR: add Usage, Examples and See also rustdoc to the 6 functions of src/vector.rs; docs only.
All 6 are infallible, so no # Errors. There is no spec/vector.yaml; facts come from the code and PLAN.md C7.
vector functions are not re-exported at the crate root (src/lib.rs, not to be changed): doctests use ricemath_orbit::vector::<fn>.
- start: read vector.rs, lib.rs, AGENTS.md; next: edit docs.
