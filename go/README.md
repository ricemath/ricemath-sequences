# sequences

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sequences.svg)](https://pkg.go.dev/ricemath.com/sequences)

This package calculates named integer sequences with exact arithmetic and checked overflow.
It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/sequences@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	sequences "ricemath.com/sequences"
)

func main() {
	value, err := sequences.Totient(1)
	fmt.Printf("totient: %d (error: %v)\n", value, err)
}
```

```text
totient: 1 (error: <nil>)
```

## Functions

| Name | What it does |
|---|---|
| `Fibonacci` | Fibonacci number F(n) |
| `Lucas` | Lucas number L(n) |
| `FibonacciInto` | prefix fill of F |
| `FibonacciIndex` | membership of F |
| `Binomial` | binomial coefficient C(n, k) |
| `Catalan` | Catalan number |
| `Bell` | Bell number |
| `Stirling2` | Stirling number of the second kind |
| `Stirling1` | unsigned Stirling number of the first kind |
| `Factorial` | factorial n! |
| `DoubleFactorial` | double factorial n!! |
| `Subfactorial` | derangements (subfactorial) !n |
| `Polygonal` | polygonal number |
| `Pyramidal` | pyramidal number |
| `PolygonalIndex` | membership of the polygonal numbers |
| `PartitionsInto` | prefix of the partition numbers p(n) |
| `DistinctPartitionsInto` | prefix of q(n), partitions into distinct parts |
| `IsPrime` | primality of a u64 |
| `NextPrime` | next prime |
| `PrevPrime` | previous prime |
| `PrimesInto` | first primes |
| `NthPrime` | n-th prime |
| `Totient` | Euler's totient |
| `Mobius` | Moebius function |
| `DivisorCount` | number of divisors |
| `DivisorSigma` | divisor sum sigma_k |
| `Omega` | number of distinct prime factors |
| `BigOmega` | number of prime factors with multiplicity |
| `BinomialTransform` | binomial transform |
| `InverseBinomialTransform` | inverse binomial transform |
| `MobiusTransform` | Moebius transform |
| `InverseMobiusTransform` | inverse Moebius transform |
| `EulerTransform` | Euler transform |
| `InverseEulerTransform` | inverse Euler transform |
| `BerlekampMassey` | shortest linear recurrence over GF(p) |
| `LinearRecurrenceNth` | n-th term of a linear recurrence, exact i128 |
| `LinearRecurrenceNthMod` | n-th term of a linear recurrence mod p |
| `GuessLinearRecurrence` | guess of an integer linear recurrence |
| `Uint[T]` | sealed output constraint; choose `U64` or `U128` |
| `U64` | unsigned 64-bit integer type |
| `U128` | unsigned 128-bit integer type with words `Hi` and `Lo` |

## Errors

Every function reports an error as a Go `error`.
Use `errors.Is` with `ErrInvalidInput`, `ErrOverflow` or `ErrNoValue` to classify an error.
Use `errors.As` with `*InvalidInputError`, `*OverflowError` or `*NoValueError` to read the detail.
An overflow is an error. The package never returns a wrong value.

## Accuracy

All results are exact integers. The public API uses no floating-point type.
The Go tests replay the same generated fixture rows as the Rust tests.
They compare exact results and check typed errors.
Intermediate products and partial sums are checked where the Rust method checks them.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`.
The version is the version of the Rust crate.
Version v0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/sequences
- https://github.com/ricemath/ricemath-sequences/blob/HEAD/docs/go.md

## Licence

This package has the licence MIT OR Apache-2.0.
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
