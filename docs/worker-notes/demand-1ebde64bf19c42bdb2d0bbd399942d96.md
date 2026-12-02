Implement the Go user guide, executable examples, and document consistency tests.
Read repository rules and the existing Go API before writing examples.
Keep changes within the four task files plus this required worker record.
Run focused Go tests, demonstrate document mismatch detection, then run the declared gate.
The index contains no symbols; direct reads established signatures and the 55-function coverage map. Added examples and consistency tests first; initial focused run is in progress before writing the guide.
Initial tests failed for the missing guide and unfinished output blocks as intended. Wrote the guide and README paragraph; fixed marker/output comment separation so Go executes all five examples. Checking formatting and focused tests next.
All five examples now execute and pass. Corrected coverage-name extraction for Go generic runtime names and corrected supplemental fixture filenames. Linter cache needs a writable temporary location; the full gate will use one.
Focused race tests passed: all five examples and both document tests. Changing the documented true-anomaly output failed at docs/go.md:264 with actual and expected text; the original was restored. Full gate is running; initial Rust checks passed.
The gate passed Rust, no_std, C checks, Go build/vet and formatting, then staticcheck failed on its read-only default cache. Rerunning unchanged checks with XDG_CACHE_HOME in /tmp and a writable golangci-lint cache.
The rerun reached staticcheck and golangci-lint after passing all earlier gate steps again. No source changes were needed for the cache issue; waiting for Go lint, race tests, and cross builds.
Full gate exited 0 and ended GATE GREEN, including zero Go lint issues, race tests, benchmarks, and all five cross builds. Completed the guide, five checked examples, two document tests, and the exact README paragraph; output mutation detection was verified. Work is ready for launcher snapshot; no git writes were run.
