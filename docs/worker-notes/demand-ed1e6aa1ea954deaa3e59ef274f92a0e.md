# Worker notes: ORBIT-REFACTORY-6 (Go lint findings in 7 files)

Plan: read tools/lint/baseline.txt and check_lints.py to see how Go findings are counted,
fix the gocritic/govet/errcheck/misspell sites in the 7 Go files without changing arithmetic,
lower the baseline counts, then run tools/gate.sh.

- start: reading baseline and lint tooling
- baseline.txt has no Go entries and no //nolint markers exist in go/; a strict golangci-lint run needs approval, so sites were found by reading.
- orbitcgo.go: 36 paramTypeCombine sites combined (types unchanged). govet shadow fixed in anomaly_test.go:214, equinoctial_test.go:144, kepler.go:141.
- fixture.go: Close error now returned via named result (errcheck); j2_test.go: *new(T) -> zero var (newDeref); types.go: centred -> centered.
- running tools/gate.sh in the background next.
- tools/gate.sh, go vet and golangci-lint all need approval in this session, so none ran. Edits checked by reading only (names and scopes checked; no new shadow; no arithmetic touched).
- stop: code complete; the gate run is left to the launcher/review.
