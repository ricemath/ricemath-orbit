# Contributing

The Go code is a port. The behaviour comes from the Rust crate and from spec/ in the repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The file .golangci.yml holds the lint settings.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures in the repository. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-orbit/issues.
