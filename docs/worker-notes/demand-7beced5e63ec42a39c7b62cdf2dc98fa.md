Start: read capi layout, ABI-1 header, uncertainty modules; plan to add _propagate exports in capi.
- 2026-12-24T00:00:58Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-7beced5e63ec42a39c7b62cdf2dc98fa.md.
Added capi/src/propagate_c.rs with 44 fns x2 exports + phasing; building
tests pass (replay, variance, warn, errors, threads); next clippy+gate, feature file, C99 probe; classical_to_equinoctial/equinoctial_to_classical lack Rust _propagate in src/ (out of scope paths)
- 2026-12-24T00:06:30Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: capi/include/ricemath_orbit_uncertain.h, capi/src/lib.rs, capi/src/propagate_c.rs, capi/tests/propagate.rs, docs/worker-notes/demand-7beced5e63ec42a39c7b62cdf2dc98fa.md, tests/c_probe/propagate_abi.c, tests/features/orbit_uncertain_propagate.feature, tools/capi/propagate_header.py.
