Implement the remaining 28 numbered WebAssembly calls in the existing ABI.
Write native bit-comparison and error tests first; preserve core behavior.
Update only the ABI module and its documentation, plus this required work record.
Build the import-free wasm module and run the declared project gate.
- 2026-12-03T10:40:37Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-b0b7d3a4c81241deabac2af6526d18e2.md.
Added tests for all 28 calls in both precisions, both Lambert directions and multi-revolution branches; checking the expected base failure.
Confirmed both new tests fail on the base with status 100. Implemented dispatch and documented all numbers; resolving formatting and lint checks next.
Focused tests pass: all six tests, including every new call in f64 and f32, complete in 0.01 seconds. Building wasm and checking clippy.
Wasm release build succeeded. Node reports WebAssembly.Module.imports: []; module size: 329842 bytes. Fixed clippy naming and assertion findings; full gate is running.
Gate passed formatting, workspace clippy, fixture checks, and lint checks; workspace Rust tests are running. Reviewed final dispatch and ABI table against the original base.
Full gate passed workspace tests but doctest compilation failed with No space left on device in the task temporary directory. Checking available temporary storage for a retry.
The shared /tmp filesystem is 99% full; the checkout filesystem has 47 GB free. Retrying the unchanged gate with TMPDIR set to task-owned target/tmp, without deleting files or changing repository configuration.
Retry passed every workspace test and all 56 core doctests after moving temporary compilation to target/tmp. Gate continues with no_std, documentation, C, and Go checks.
Gate now passed no_std tests and builds, Rust documentation, and C smoke/example checks. Go checks are running; no source changes were needed after the temporary-storage retry.
Second gate attempt passed Rust and C checks, then Go staticcheck failed because its default cache is read-only. Retrying with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under task-owned target/, preserving all repository settings.
- 2026-12-03T10:47:42Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-b0b7d3a4c81241deabac2af6526d18e2.md, wasm/src/lib.rs.
Go staticcheck and golangci-lint now pass with task-local caches (0 issues). The final gate steps are Go race tests, benchmarks, and cross builds.
Go race tests and benchmarks pass. Waiting for the gate cross builds on six target platforms; all implementation and review checks remain clean.
Cross builds are still running without reported failures. The wasm evidence for the launcher commit is imports=[] and size=329842 bytes.
Complete: all 28 calls and native tests are implemented; docs list every ABI number. Full gate exited 0 with final line GATE GREEN using task-local temporary/cache paths. Wasm imports=[]; release module size=329842 bytes. No git writes or publication were performed; the launcher handles commits.
