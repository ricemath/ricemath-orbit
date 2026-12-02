I will port the four Lambert entry points into the Go package, preserving Rust checks and numerical operation order.
I will write fixture replay and behavior tests first, then implement only the two authorized Go files.
I will run focused race tests and the declared project gate; the launcher owns commits.
CodeGraph status confirms this checkout, but its index has no symbols; direct repository reads supply the Rust implementation and replay conventions.
- 2026-12-02T20:45:23Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-9221bacae0d14bfd8aa08154c4f3c709.md, go/lambert_test.go.
The new replay and behavior tests fail on the base because all four Go entry points are absent. The first implementation is now written; focused tests will check numeric tolerances before lint cleanup.
