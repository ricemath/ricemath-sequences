# Contributing

The Go code is a port of the Rust crate.
Behaviour comes from the Rust crate and from spec/ in this repository.
A change starts there.

## Test

- Run `go test ./...` in go/.
- Run `tools/gate.sh` in the repository root to check everything.

## Format and lint

The gate runs `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`.
The file .golangci.yml in this folder holds the lint settings.
The library keeps the standard library only: no `require` line and no go.sum.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures in the repository.
The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-sequences/issues.
