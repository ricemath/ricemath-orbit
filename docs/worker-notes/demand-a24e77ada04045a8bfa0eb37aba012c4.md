# ORBIT-EQUINOCTIAL-ELEMENTS

Continue from the merged head. Gate failed twice: check_specs says equinoctial functions do not exist while status is implemented, and `from_classical64` fails (`cargo test` exit 101).

Plan: read AGENTS.md, PLAN.md, src/equinoctial.rs, tests/equinoctial.rs, spec/equinoctial.yaml, and how check_specs decides a function exists. Fix the implementation so both gate checks pass without editing forbidden files.

Next: open those files and the failing test output.
- Only `from_classical64` fails: `i == f64::PI` returns NoValue, but the fixture value row expects finite `h` and `k` (`f64::PI` is below true pi; `f32::PI` is InvalidInput). Removing that early return and updating the route P test.
- Equinoctial tests: 11 passed. Next: `tools/gate.sh`.
- `tools/gate.sh` exits 0, last line GATE GREEN. `from_classical64` passes because `f64::PI` is converted with `tan(i/2)` instead of `NoValue`. Retrograde states still return `NoValue`.
- 2026-12-01T09:13:49Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-a24e77ada04045a8bfa0eb37aba012c4.md, spec/classical.yaml, src/classical.rs, tests/classical.rs.
- 2026-12-01T09:14:49Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-a24e77ada04045a8bfa0eb37aba012c4.md, spec/classical.yaml, src/classical.rs, tests/classical.rs.
- 2026-12-01T09:15:49Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-a24e77ada04045a8bfa0eb37aba012c4.md, spec/classical.yaml, src/classical.rs, tests/classical.rs.
- 2026-12-01T09:16:49Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-a24e77ada04045a8bfa0eb37aba012c4.md, spec/classical.yaml, src/classical.rs, tests/classical.rs.
- 2026-12-01T09:17:49Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-a24e77ada04045a8bfa0eb37aba012c4.md, spec/classical.yaml, src/classical.rs, tests/classical.rs.
