# Contributing

The Go code is a port. Its behaviour comes from the Rust crate and from `spec/` in this repository. A change starts there. Then port the change to Go.

## Test

Run the Go tests from this folder:

```sh
go test ./...
```

Run all checks from the repository root:

```sh
tools/gate.sh
```

## Format and lint

The gate runs `go vet`, `gofumpt`, `goimports`, `staticcheck`, and `golangci-lint`. The settings of `golangci-lint` are in [.golangci.yml](.golangci.yml). Formatters must print nothing.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-units-glue/issues.
