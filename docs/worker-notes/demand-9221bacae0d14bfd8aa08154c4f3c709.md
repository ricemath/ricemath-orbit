This attempt addresses the Lambert post-check line-budget finding.
I will preserve numerical behavior and required replay coverage while reducing duplication.
Only the two Lambert Go files will change, apart from this required work record.
I will run focused race tests and the declared project gate.
The index is empty; direct inspection found repeated scalar error handling and endpoint validation. Consolidating those first.
- 2026-12-02T20:52:28Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-9221bacae0d14bfd8aa08154c4f3c709.md, go/lambert.go, go/lambert_test.go.
Focused race tests passed all original cases. Reusing existing vector, input, and finite-result helpers; sharing multi-revolution bisection next.
Sharing bisection and equation evaluations reduces implementation size. An existing vector check permits zero vectors, so the Lambert nonzero check remains explicit.
All 3,124 replay rows pass after consolidation. The packet permits omitting property-test ports to fit the budget; those omissions will be listed in the final answer.
All fixture replays pass; Go lint reports zero issues. The source is now below 400 lines combined; running the full declared gate next.
The full gate stopped because staticcheck cannot write its default cache. Rerunning unchanged gate with writable cache directories under /tmp.
Finished: Lambert Go files total 392 lines; all 3,124 replay rows and the full gate pass (GATE GREEN). Only the two Lambert files and this required record changed.
Budget-permitted omitted Rust property-test ports: angular_momentum_and_energy, quarter_circle_and_long_way, invalid_and_collinear_inputs, f32_agrees_with_f64, propagation_through_cancellation_cases.
