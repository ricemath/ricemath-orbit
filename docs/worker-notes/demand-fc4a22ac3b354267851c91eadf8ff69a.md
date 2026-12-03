Implement the JavaScript WASM wrapper, declarations, and documentation within the named paths.
Inspect the ABI and result layouts; keep all numerical work in the module.
Verify calls, errors, declaration parity, then run the project gate.
ABI inspection complete: 55 functions; runtime name lookup, flat raw calls, structured named calls.
- 2026-12-03T11:35:45Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-fc4a22ac3b354267851c91eadf8ff69a.md.
Wrapper and hand-written declarations added; next check JavaScript lint and build the WASM module.
Focused Node checks pass: core 0.1.0, 0.5, 5; error 513 invalid_input e; 56 declared/runtime members; both precisions and all source forms, frozen records, memory growth pass.
Documentation complete; gate running. Additional checks instrument every export to detach old memory views and verify unknown names call no export.
All 55 named members checked against flat calls in both precisions: 108 successes and 2 matching core errors; zero-export unknown-name check passes, including memory detachment after every export. Documentation example prints 0.5 5, 513 invalid_input e, and 100 bad_call.
Direct strict checking found one misplaced JSDoc rest-parameter annotation; corrected it. Nonzero-offset typed array and DataView loading pass; gate has reached Go checks.
Gate stopped at staticcheck because its default cache is read-only; rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target, without changing project configuration.
Rerun passes Rust, no_std, C, and JavaScript checks; Go linters now use writable caches. Strict JSDoc checking is clean.
- 2026-12-03T11:42:18Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-fc4a22ac3b354267851c91eadf8ff69a.md, wasm/js/orbit.d.ts, wasm/js/orbit.js, wasm/js/package.json.
Go race tests and benchmarks pass; gate is building the cross-platform targets with fresh writable caches.
Complete: tools/gate.sh exits 0 with final line GATE GREEN using writable target caches; WASM release build, strict JSDoc check, all 55-member Node comparisons, errors, declaration parity, and memory-growth checks pass. Changes are ready for the launcher; no git write or publication performed.
