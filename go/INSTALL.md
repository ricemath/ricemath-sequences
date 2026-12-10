# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The package needs no cgo.

## Get the module

```sh
go get ricemath.com/sequences@latest
```

To use a fixed version, use `@v<version>`, for example `go get ricemath.com/sequences@v0.1.1`.

Import the package:

```go
import "ricemath.com/sequences"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/sequences"
)

func main() {
	v, err := sequences.Totient(1)
	fmt.Println(v, err)
}
```

The program prints `1 <nil>`.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later.
The ricemath.com go-import page names the go/ folder of the repository.
Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access.
Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

If the folder go/cgo exists, it holds the cgo package.
Build it with the tag `ricemath_capi`.
