# ORBIT-EQUINOCTIAL-ELEMENTS

Continue from the merged head. Gate failed twice: check_specs says equinoctial functions do not exist while status is implemented, and `from_classical64` fails (`cargo test` exit 101).

Plan: read AGENTS.md, PLAN.md, src/equinoctial.rs, tests/equinoctial.rs, spec/equinoctial.yaml, and how check_specs decides a function exists. Fix the implementation so both gate checks pass without editing forbidden files.

Next: open those files and the failing test output.
