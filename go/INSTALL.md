# Install

## Requirements

- Go 1.24 or newer (the `go` line of go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/orbit@latest
```

To fix a version, use `go get ricemath.com/orbit@v0.1.1`.

Import the package:

```go
import "ricemath.com/orbit"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/orbit"
)

func main() {
	nu, _ := orbit.TrueFromEccentric(0.0, 0.0)
	fmt.Println(nu, orbit.Version)
}
```

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your application. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-orbit
cd ricemath-orbit/go
go test ./...
```

The tests that need the repository run only in a clone.

## For maintainers

The folder cgo holds an optional package, `ricemath.com/orbit/cgo`. It uses the build tag `ricemath_capi` and the Rust static library.
