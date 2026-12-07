Read the plan and verification report to identify the original-core evidence gaps.
Add test-only edge and property evidence in tests/sverif.rs without changing implementations or fixtures.
Keep unavailable witnesses distinct from exercised paths and update the report with exact coverage.
Run focused SVERIF tests and tools/gate.sh, recording any remaining subsets.
Read the original-core gaps and contracts; adding paired-precision tests with algebraic/property bounds, preserving broad SKIPPED claims and unavailable convergence evidence.
First focused run exposed an underconditioned hyperbolic inverse assertion and a Stumpff range failure; investigating the mathematical conditioning and overflow proof before classifying defects.
Propagation determinant/conservation/unit changes and vector subnormal checks pass. Confirmed caller-rounded f32 PI rejection is documented; corrected inverse conditioning. Investigating f32 c3 overflow and near-parabolic time inversion with independent proofs.
New both-precision element/asymptote/w crossings and scalar tiny-input tests pass. Two independently proved numerical failures retained as ignored F4/F5 witnesses; full gate started without modifying its checks.
Report now records F4/F5 at grade C, independent proofs and every remaining sampled/global gap. First gate stopped on new test lint; split helpers and made Copy ownership explicit without exceptions, then reran focused checks.
Focused suite passes 21 tests with five ignored witnesses; strict Clippy passes after helper splits. Exact F4 and F5 ignored runs reproduce each numerical failure separately. Gate rerun has passed Clippy, fixture/spec checks and lint standard and continues through binding checks.
Final focused checks remain green (21 passing, five ignored, 0.05 s); both numerical witnesses fail independently as required. Full gate has reached Rust workspace tests; all edits remain tests/report/required note only.
Fixture MANIFEST and whitespace checks pass again. Gate remains in Rust workspace compilation/test phase without a new error; waiting for its result before recording final validation.
- 2026-12-07T03:00:25Z launcher: no commit for 61 s; 558 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-bcc23118ebac4c02a7a86b2d63a3ac4f.md, tests/sverif.rs.
Workspace Rust tests and all 56 doctests pass, and generated validation report matches. Gate is now building no_std host tests; no additional code changes are needed.
no_std unit tests pass; no_std integration suites continue passing. Full gate remains active; no new numerical failure outside the two documented ignored witnesses.
Full default and no_std tests, doctests and validation-report comparison pass. Gate now checks rustdoc and cross-target builds; protected implementations and gate remain unchanged.
