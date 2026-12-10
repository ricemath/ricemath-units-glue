# Install

## Requirements

- Go 1.24 or later (the `go` line of `go.mod`).
- No C compiler.

## Add the module

```sh
go get ricemath.com/units-glue@latest
```

To use a fixed version, write `@v0.1.1`:

```sh
go get ricemath.com/units-glue@v0.1.1
```

Import the package with this line:

```go
import "ricemath.com/units-glue"
```

## Check the install

```go
package main

import (
	"fmt"

	unitsglue "ricemath.com/units-glue"
)

func main() { fmt.Println(unitsglue.Version) }
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The go-import page of ricemath.com names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-units-glue
cd ricemath-units-glue/go
go test ./...
```

Some tests run only in a clone of the repository.

## For maintainers

The release is the git tag `go/v<version>`. If a `go/cgo` folder exists, its tests use the build tag `ricemath_capi`.
