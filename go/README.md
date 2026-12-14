# sequences

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sequences.svg)](https://pkg.go.dev/ricemath.com/sequences)

## Install

Use Go 1.24 or later. This pure Go package needs no C compiler and no other module.
Go has no registry release as of 2026-12-13. `go get` does not work yet.
Build from a complete checkout:

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences/go
go build ./...
go test ./...
```

Import with `import "ricemath.com/sequences"`.
Put a quick-start program in a new folder, such as `go/cmd/demo/main.go`.
From `go/`, run `go run ./cmd/demo`. Use one program at a time.
The package builds for Linux (amd64, arm64, s390x), macOS (arm64), Windows (amd64),
and JavaScript/WebAssembly. These are build checks; they do not prove runtime support on each target.

## Quick start

Each block is a complete Go program.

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

This program shows how to catch an error:

```go
package main

import (
    "errors"
    "fmt"
    "ricemath.com/sequences"
)

func main() {
    _, err := sequences.Lucas[sequences.U128](185)
    fmt.Printf("overflow: %t\n", errors.Is(err, sequences.ErrOverflow))
    var detail *sequences.OverflowError
    if errors.As(err, &detail) {
        fmt.Printf("reason: %s\n", detail.Reason)
    }
}
```

```text
overflow: true
reason: the term does not fit the output type
```

## Functions

All inputs and outputs have no physical unit. Counts, indices, terms and remainders are dimensionless.

- **Sequence:** a list of numbers in a fixed order, for example 1, 1, 2, 3, 5, 8.
- **Term:** one number in a sequence. The first term has index 0, unless the text says "indexed from 1".
- **Index:** the place of a term in the sequence.
- **Prime number:** a whole number above 1 that only 1 and itself divide with no remainder.
- **Divisor:** a number that divides another number with no remainder. The divisors of 6 are 1, 2, 3 and 6.
- **Factorial:** the product of all whole numbers from 1 up to n. It is written n!.
- **Binomial coefficient:** the number of ways to pick k things from n things when the order does not matter.
- **Partition:** a way to write a number as a sum of smaller whole numbers. The order does not matter.
- **Recurrence:** a rule that gives each term from the terms before it.
- **Modulus:** the number that you divide by to get a remainder. "Modulo p" means "the remainder after division by p".
- **Overflow:** the answer is too big for the number type. The library returns an error and not a wrong number.
- **Transform:** a rule that turns one sequence into another sequence.
- **Buffer:** a list that you give to the function. The function writes its answer into it.


| Name | What it does |
|---|---|
| [`Fibonacci`](#fibonacci) | The Fibonacci number F(n). |
| [`Lucas`](#lucas) | The Lucas number L(n). |
| [`FibonacciInto`](#fibonacciinto) | `out[i]` holds F(i) for each place i. |
| [`FibonacciIndex`](#fibonacciindex) | `Some(n)` when x is the Fibonacci number F(n), and `None` otherwise. |
| [`Binomial`](#binomial) | The binomial coefficient C(n, k). |
| [`Catalan`](#catalan) | The Catalan number C(n). |
| [`Bell`](#bell) | The Bell number B(n). |
| [`Stirling2`](#stirling2) | The Stirling number of the second kind S(n, k). |
| [`Stirling1`](#stirling1) | The unsigned Stirling number of the first kind c(n, k). |
| [`Factorial`](#factorial) | n! |
| [`DoubleFactorial`](#doublefactorial) | n!! |
| [`Subfactorial`](#subfactorial) | The subfactorial !n. |
| [`Polygonal`](#polygonal) | The n-th s-gonal number. |
| [`Pyramidal`](#pyramidal) | The s-gonal pyramidal number. |
| [`PolygonalIndex`](#polygonalindex) | `Some(n)` when x is the n-th s-gonal number, and `None` otherwise. |
| [`PartitionsInto`](#partitionsinto) | `out[n]` holds p(n), the number of partitions of n. |
| [`DistinctPartitionsInto`](#distinctpartitionsinto) | `out[n]` holds q(n), the number of partitions of n into different parts. |
| [`IsPrime`](#isprime) | `true` or `false`. The answer is exact for every `u64`. |
| [`NextPrime`](#nextprime) | The smallest prime above n. |
| [`PrevPrime`](#prevprime) | The largest prime below n. |
| [`PrimesInto`](#primesinto) | `out[i]` holds the (i+1)-th prime, so `out[0]` is 2. |
| [`NthPrime`](#nthprime) | The n-th prime. |
| [`Totient`](#totient) | Euler's totient of n. |
| [`Mobius`](#mobius) | The Moebius value: -1, 0 or 1. |
| [`DivisorCount`](#divisorcount) | The number of divisors of n. |
| [`DivisorSigma`](#divisorsigma) | The sum of d to the power k, over all divisors d of n. |
| [`Omega`](#omega) | The number of different prime factors. |
| [`BigOmega`](#bigomega) | The number of prime factors with repeats. |
| [`BinomialTransform`](#binomialtransform) | `out` holds the transformed terms. |
| [`InverseBinomialTransform`](#inversebinomialtransform) | `out` holds the original terms. |
| [`MobiusTransform`](#mobiustransform) | `out` holds the transformed terms. |
| [`InverseMobiusTransform`](#inversemobiustransform) | `out` holds the summed terms. |
| [`EulerTransform`](#eulertransform) | `out[0]` holds the first output term (index 1). |
| [`InverseEulerTransform`](#inverseeulertransform) | `out[0]` holds the first recovered term (index 1). |
| [`BerlekampMassey`](#berlekampmassey) | The length L of the rule. The first L places of `out` hold its coefficients. |
| [`GuessLinearRecurrence`](#guesslinearrecurrence) | `Some(L)` when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives `None` when no such rule exists. |
| [`LinearRecurrenceNth`](#linearrecurrencenth) | The exact term a(n) as an `i128`. |
| [`LinearRecurrenceNthMod`](#linearrecurrencenthmod) | The term a(n) modulo `p`. |

The coefficient order is `a(i) = c(1)*a(i-1) + ... + c(L)*a(i-L)`.
Initial values start at index zero. Discovery returns order zero for an empty or zero list.
Berlekamp-Massey has a unique rule when `2*L <= N`. An integer guess must pass this length check and match all terms.
Keep input, output and scratch storage separate. A failed fill can leave partial output.
Transforms write only the input-length prefix. Unused output tails stay unchanged.
Binomial transforms start at index zero. Moebius and Euler transforms start at mathematical index one, stored at offset zero.
Euler integer division truncates toward zero.

### `Fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `func Fibonacci[T Uint[T]](n uint32) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | index or count | 0 to 2^32 - 1 |

`n`: the index, a whole number from 0 up. Counting starts at 0, so F(0) is 0 and F(1) is 1. The output type is `U64` (up to n = 93) or `U128` (up to n = 186).

**Result:** T: the exact unsigned term. Unit: none.
The value describes The Fibonacci number F(n).

**Errors:** `ErrOverflow`: The exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Fibonacci[sequences.U64](20)
fmt.Println(value, err)
```

```text
6765 <nil>
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `Lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `func Lucas[T Uint[T]](n uint32) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | index or count | 0 to 2^32 - 1 |

`n`: the index, a whole number from 0 up. L(0) is 2 and L(1) is 1. The output type is `U64` or `U128`.

**Result:** T: the exact unsigned term. Unit: none.
The value describes The Lucas number L(n).

**Errors:** `ErrOverflow`: The exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Lucas[sequences.U64](10)
fmt.Println(value, err)
```

```text
123 <nil>
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `FibonacciInto`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `func FibonacciInto[T Uint[T]](out []T) error`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none | output buffer | empty is allowed; length is the number of terms |

`out`: a buffer that you give. Its length is the number of terms. It can hold at most 94 terms for `U64` or 187 for `U128`.

**Result:** No scalar result. out holds the terms in order. Unit: none.
The value describes `out[i]` holds F(i) for each place i.

**Errors:** `ErrOverflow`: A term does not fit the output type. Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
out := make([]sequences.U64, 5)
err := sequences.FibonacciInto[sequences.U64](out)
fmt.Println(out, err)
```

```text
[0 1 1 2 3] <nil>
```

**Method:** It adds the two previous terms along the buffer.

### `FibonacciIndex`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `func FibonacciIndex(x U128) *uint32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `sequences.U128` | none | number to test | 0 to 2^128 - 1 |

`x`: any `U128` value, 0 or more.

**Result:** *uint32: the first matching index, or nil; one maps to index one. Unit: none.
The value describes a matching index when x is the Fibonacci number F(n), and no match otherwise.

**Errors:** No errors for inputs of the stated types.

**Example:**

```go
index := sequences.FibonacciIndex(sequences.U128{Lo: 55})
fmt.Println(*index)
```

```text
10
```

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

### `Binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `func Binomial[T Uint[T]](n, k uint64) (zero T, err error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none | number of items | 0 to 2^64 - 1 |
| `k` | `uint64` | none | number to choose | 0 to 2^64 - 1; k > n gives zero |

`n`: the number of things, 0 to 2^64 - 1. `k`: the number to pick, 0 to 2^64 - 1. When k is more than n, the answer is 0.

**Result:** T: the number of choices. Unit: none.
The value describes The binomial coefficient C(n, k).

**Errors:** `ErrOverflow`: The exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Binomial[sequences.U64](12, 5)
fmt.Println(value, err)
```

```text
792 <nil>
```

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `Catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `func Catalan[T Uint[T]](n uint32) (zero T, err error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | index or count | 0 to 2^32 - 1 |

`n`: a whole number from 0 up. Values above 1000 always overflow.

**Result:** T: the exact unsigned term. Unit: none.
The value describes The Catalan number C(n).

**Errors:** `ErrOverflow`: The exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Catalan[sequences.U64](5)
fmt.Println(value, err)
```

```text
42 <nil>
```

**Method:** It builds each term from the term before it with an exact division.

### `Bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `func Bell[T Uint[T]](n uint32) (zero T, err error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | index or count | 0 to 2^32 - 1 |

`n`: the size of the set, a whole number. Values of 64 or more always overflow.

**Result:** T: the exact unsigned term. Unit: none.
The value describes The Bell number B(n).

**Errors:** `ErrOverflow`: The exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Bell[sequences.U64](5)
fmt.Println(value, err)
```

```text
52 <nil>
```

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `Stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `func Stirling2[T Uint[T]](n, k uint32) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | number of items | 0 to 65535 |
| `k` | `uint32` | none | number of groups or cycles | 0 to 2^32 - 1; k > n gives zero |

`n`: the number of things, 0 to 65535. `k`: the number of groups, a whole number. When k is more than n, the answer is 0.

**Result:** T: the exact count. Unit: none.
The value describes The Stirling number of the second kind S(n, k).

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Stirling2[sequences.U64](6, 3)
fmt.Println(value, err)
```

```text
90 <nil>
```

**Method:** It updates a narrow band of values with an exact sum for each group.

### `Stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `func Stirling1[T Uint[T]](n, k uint32) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | number of items | 0 to 65535 |
| `k` | `uint32` | none | number of groups or cycles | 0 to 2^32 - 1; k > n gives zero |

`n`: the number of things, 0 to 65535. `k`: the number of cycles, a whole number. When k is more than n, the answer is 0.

**Result:** T: the exact count. Unit: none.
The value describes The unsigned Stirling number of the first kind c(n, k).

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `n` is more than 65535 (invalid input), or the exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Stirling1[sequences.U64](6, 3)
fmt.Println(value, err)
```

```text
225 <nil>
```

**Method:** It updates a narrow band of values with an exact sum for each cycle.

### `Factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `func Factorial[T Uint[T]](n uint32) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | index or count | 0 to 2^32 - 1 |

`n`: a whole number from 0 up. 0! is 1. The last fit is 20! for `U64` and 34! for `U128`.

**Result:** T: the exact unsigned term. Unit: none.
The value describes n!

**Errors:** `ErrOverflow`: The exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Factorial[sequences.U64](10)
fmt.Println(value, err)
```

```text
3628800 <nil>
```

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `DoubleFactorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `func DoubleFactorial[T Uint[T]](n uint32) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | index or count | 0 to 2^32 - 1 |

`n`: a whole number from 0 up. 0!! is 1.

**Result:** T: the exact unsigned term. Unit: none.
The value describes n!!

**Errors:** `ErrOverflow`: The exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.DoubleFactorial[sequences.U64](9)
fmt.Println(value, err)
```

```text
945 <nil>
```

**Method:** It multiplies every second number with checked arithmetic.

### `Subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `func Subfactorial[T Uint[T]](n uint32) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | index or count | 0 to 2^32 - 1 |

`n`: a whole number from 0 to 2^32 - 1.

**Result:** T: the exact unsigned term. Unit: none.
The value describes The subfactorial !n.

**Errors:** `ErrOverflow`: The exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Subfactorial[sequences.U64](6)
fmt.Println(value, err)
```

```text
265 <nil>
```

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `Polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `func Polygonal[T Uint[T]](s uint32, n uint64) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32` | none | number of sides | 3 to 2^32 - 1 |
| `n` | `uint64` | none | index or layer count | 0 to 2^64 - 1 |

`s`: the number of sides, 3 to 2^32 - 1. `n`: the index, 0 to 2^64 - 1.

**Result:** T: the exact dot count. Unit: none.
The value describes The n-th s-gonal number.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Polygonal[sequences.U64](4, 5)
fmt.Println(value, err)
```

```text
25 <nil>
```

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `Pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `func Pyramidal[T Uint[T]](s uint32, n uint64) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32` | none | number of sides | 3 to 2^32 - 1 |
| `n` | `uint64` | none | index or layer count | 0 to 2^64 - 1 |

`s`: the number of sides, 3 to 2^32 - 1. `n`: the number of layers, 0 to 2^64 - 1. Zero layers give 0.

**Result:** T: the exact dot count. Unit: none.
The value describes The s-gonal pyramidal number.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `s` is less than 3 (invalid input), or the exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.Pyramidal[sequences.U64](4, 5)
fmt.Println(value, err)
```

```text
55 <nil>
```

**Method:** It sums the polygon layers with an exact formula.

### `PolygonalIndex`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `func PolygonalIndex(s uint32, x uint64) (*uint64, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32` | none | number of sides | 3 to 2^32 - 1 |
| `x` | `uint64` | none | number to test | 0 to 2^64 - 1 |

`s`: the number of sides, 3 to 2^32 - 1. `x`: the number to test, 0 to 2^64 - 1.

**Result:** *uint64: the matching index, or nil; zero maps to zero. Unit: none.
The value describes a matching index when x is the n-th s-gonal number, and no match otherwise.

**Errors:** `ErrInvalidInput`: `s` is less than 3 (invalid input). Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
value, err := sequences.PolygonalIndex(4, 25)
fmt.Println(*value, err)
```

```text
5 <nil>
```

**Method:** It solves the polygon formula for n and checks the answer.

### `PartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `func PartitionsInto[T Uint[T]](out []T) error`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none | output buffer | empty is allowed; length is the number of terms |

`out`: a buffer that you give. Its length is the number of terms, so the largest n is length minus 1. At most 417 terms fit `U64`, and at most 1459 fit `U128`.

**Result:** No scalar result. out holds the terms in order. Unit: none.
The value describes `out[n]` holds p(n), the number of partitions of n.

**Errors:** `ErrOverflow`: A term does not fit the output type. Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
out := make([]sequences.U64, 5)
err := sequences.PartitionsInto[sequences.U64](out)
fmt.Println(out, err)
```

```text
[1 1 2 3 5] <nil>
```

**Method:** It adds each part size in turn, with exact sums.

### `DistinctPartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `func DistinctPartitionsInto[T Uint[T]](out []T) error`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none | output buffer | empty is allowed; length is the number of terms |

`out`: a buffer that you give. Its length is the number of terms. At most 792 terms fit `U64`, and at most 2822 fit `U128`.

**Result:** No scalar result. out holds the terms in order. Unit: none.
The value describes `out[n]` holds q(n), the number of partitions of n into different parts.

**Errors:** `ErrOverflow`: A term does not fit the output type. Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
out := make([]sequences.U64, 5)
err := sequences.DistinctPartitionsInto[sequences.U64](out)
fmt.Println(out, err)
```

```text
[1 1 1 2 2] <nil>
```

**Method:** It adds each part size in turn, in reverse order, with exact sums.

### `IsPrime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `func IsPrime(n uint64) bool`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none | number to test | 0 to 2^64 - 1 |

`n`: any `U64` value. Numbers below 2 are not prime.

**Result:** bool: true for a prime, false otherwise. Unit: none.
The value describes `true` or `false`. The answer is exact for every `u64`.

**Errors:** No errors for inputs of the stated types.

**Example:**

```go
fmt.Println(sequences.IsPrime(97))
```

```text
true
```

**Method:** It uses a fixed test that is correct for every `u64`.

### `NextPrime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `func NextPrime(n uint64) (uint64, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none | number to test | 0 to 2^64 - 1 |

`n`: any `U64` value. The answer is above n, also when n is prime.

**Result:** uint64: the strict neighboring prime. Unit: none.
The value describes The smallest prime above n.

**Errors:** `ErrOverflow`: No larger prime fits uint64. The largest uint64 prime is 18446744073709551557. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
value, err := sequences.NextPrime(100)
fmt.Println(value, err)
```

```text
101 <nil>
```

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `PrevPrime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `func PrevPrime(n uint64) (uint64, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none | number to test | 0 to 2^64 - 1 |

`n`: a `U64` value of at least 3.

**Result:** uint64: the strict neighboring prime. Unit: none.
The value describes The largest prime below n.

**Errors:** `ErrNoValue`: `n` is 2 or less, because no prime exists below 2 (no value). Correct the named argument or buffer. For overflow, use smaller inputs. Use n >= 3.

**Example:**

```go
value, err := sequences.PrevPrime(100)
fmt.Println(value, err)
```

```text
97 <nil>
```

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `PrimesInto`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `func PrimesInto(out []uint64)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]uint64` | none | output buffer | empty is allowed; length is the number of terms |

`out`: a buffer that you give. Its length is the number of primes, not a limit on their size.

**Result:** No scalar result. out holds the terms in order. Unit: none.
The value describes `out[i]` holds the (i+1)-th prime, so `out[0]` is 2.

**Errors:** No errors for inputs of the stated types.

**Example:**

```go
out := make([]uint64, 5)
sequences.PrimesInto(out)
fmt.Println(out)
```

```text
[2 3 5 7 11]
```

**Method:** It walks the primes in order with a prime test.

### `NthPrime`

**In plain words:** Tells you the n-th prime. The 1st prime is 2. Use it when you know the place and want the prime.

**Call:** `func NthPrime(n uint32) (uint64, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none | prime index, starting at one | 1 to 2^32 - 1 |

`n`: the place, 1 to 2^32 - 1.

**Result:** uint64: the prime at index n. Unit: none.
The value describes The n-th prime.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `n` is 0 (invalid input), or the prime does not fit uint64. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
value, err := sequences.NthPrime(10)
fmt.Println(value, err)
```

```text
29 <nil>
```

**Method:** It walks the primes in order and counts them.

### `Totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `func Totient(n uint64) (uint64, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1. totient(1) is 1.

**Result:** uint64: the count. Unit: none.
The value describes Euler's totient of n.

**Errors:** `ErrInvalidInput`: `n` is 0 (invalid input). Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
value, err := sequences.Totient(12)
fmt.Println(value, err)
```

```text
4 <nil>
```

**Method:** It splits n into prime factors and applies the product formula.

### `Mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `func Mobius(n uint64) (int8, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** int8: the Moebius value, -1, 0, or 1. Unit: none.
The value describes The Moebius value: -1, 0 or 1.

**Errors:** `ErrInvalidInput`: `n` is 0 (invalid input). Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
value, err := sequences.Mobius(12)
fmt.Println(value, err)
```

```text
0 <nil>
```

**Method:** It splits n into prime factors and looks at their powers.

### `DivisorCount`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `func DivisorCount(n uint64) (uint64, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** uint64: the count. Unit: none.
The value describes The number of divisors of n.

**Errors:** `ErrInvalidInput`: `n` is 0 (invalid input). Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
value, err := sequences.DivisorCount(12)
fmt.Println(value, err)
```

```text
6 <nil>
```

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `DivisorSigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `func DivisorSigma[T Uint[T]](k uint32, n uint64) (T, error)`.
Choose `T` as `sequences.U64` or `sequences.U128`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint32` | none | power of each divisor | 0 to 2^32 - 1 |
| `n` | `uint64` | none | number to factor | 1 to 2^64 - 1 |

`k`: the power, 0 to 2^32 - 1. `n`: 1 to 2^64 - 1.

**Result:** T: the sum of divisor powers. Unit: none.
The value describes The sum of d to the power k, over all divisors d of n.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `n` is 0 (invalid input). Or the exact answer does not fit the output type (`U64` or `U128`). Correct the named argument or buffer. For overflow, use smaller inputs or choose `U128` for a `U64` result.

**Example:**

```go
value, err := sequences.DivisorSigma[sequences.U64](1, 12)
fmt.Println(value, err)
```

```text
28 <nil>
```

**Method:** It splits n into prime factors and multiplies the sum for each prime.

### `Omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `func Omega(n uint64) (uint32, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** uint32: the prime-factor count. Unit: none.
The value describes The number of different prime factors.

**Errors:** `ErrInvalidInput`: `n` is 0 (invalid input). Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
value, err := sequences.Omega(12)
fmt.Println(value, err)
```

```text
2 <nil>
```

**Method:** It splits n into prime factors and counts them once each.

### `BigOmega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `func BigOmega(n uint64) (uint32, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none | number to factor | 1 to 2^64 - 1 |

`n`: 1 to 2^64 - 1.

**Result:** uint32: the prime-factor count. Unit: none.
The value describes The number of prime factors with repeats.

**Errors:** `ErrInvalidInput`: `n` is 0 (invalid input). Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
value, err := sequences.BigOmega(12)
fmt.Println(value, err)
```

```text
3 <nil>
```

**Method:** It splits n into prime factors and adds the powers.

### `BinomialTransform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `func BinomialTransform(a, out []big.Int) error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none | input terms; N is their count | each term is i128; N <= 128 |
| `out` | `[]big.Int` | none | output terms | length >= N |

`a`: the input terms, at most 128 whole numbers (i128). `out`: a buffer that is at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
The value describes `out` holds the transformed terms.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit i128. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
a := make([]big.Int, 4)
for i, v := range []int64{1, 1, 1, 1} { a[i].SetInt64(v) }
out := make([]big.Int, 4)
err := sequences.BinomialTransform(a, out)
for i := range out { fmt.Print(out[i].String(), " ") }
fmt.Println(err)
```

```text
1 2 4 8 <nil>
```

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `InverseBinomialTransform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `func InverseBinomialTransform(a, out []big.Int) error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none | input terms; N is their count | each term is i128; N <= 128 |
| `out` | `[]big.Int` | none | output terms | length >= N |

`a`: the input terms, at most 128 whole numbers (i128). `out`: a buffer that is at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
The value describes `out` holds the original terms.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `a` has more than 128 terms, `out` is shorter than `a`, or a value does not fit i128. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
a := make([]big.Int, 4)
for i, v := range []int64{1, 2, 4, 8} { a[i].SetInt64(v) }
out := make([]big.Int, 4)
err := sequences.InverseBinomialTransform(a, out)
for i := range out { fmt.Print(out[i].String(), " ") }
fmt.Println(err)
```

```text
1 1 1 1 <nil>
```

**Method:** It sums each term with its binomial weight and an alternating sign.

### `MobiusTransform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `func MobiusTransform(a, out []big.Int) error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none | input terms; N is their count | each term is i128 |
| `out` | `[]big.Int` | none | output terms | length >= N |

`a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer that is at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
The value describes `out` holds the transformed terms.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `out` is shorter than `a` (invalid input), or a value does not fit i128. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
a := make([]big.Int, 4)
for i, v := range []int64{1, 1, 1, 1} { a[i].SetInt64(v) }
out := make([]big.Int, 4)
err := sequences.MobiusTransform(a, out)
for i := range out { fmt.Print(out[i].String(), " ") }
fmt.Println(err)
```

```text
1 0 0 0 <nil>
```

**Method:** It sums each term with the Moebius value of the quotient.

### `InverseMobiusTransform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `func InverseMobiusTransform(a, out []big.Int) error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none | input terms; N is their count | each term is i128 |
| `out` | `[]big.Int` | none | output terms | length >= N |

`a`: the input terms, indexed from 1. `out`: a buffer that is at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
The value describes `out` holds the summed terms.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `out` is shorter than `a` (invalid input), or a value does not fit i128. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
a := make([]big.Int, 4)
for i, v := range []int64{1, 1, 1, 1} { a[i].SetInt64(v) }
out := make([]big.Int, 4)
err := sequences.InverseMobiusTransform(a, out)
for i := range out { fmt.Print(out[i].String(), " ") }
fmt.Println(err)
```

```text
1 2 2 3 <nil>
```

**Method:** It adds the terms at every divisor of each place.

### `EulerTransform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `func EulerTransform(a, out, work []big.Int) error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none | input terms; N is their count | each term is i128 |
| `out` | `[]big.Int` | none | output terms | length >= N |
| `work` | `[]big.Int` | none | scratch buffer | length >= N |

`a`: the input terms, indexed from 1 (`a[0]` is the first term). `out`: a buffer at least as long as `a`. `work`: a scratch buffer at least as long as `a`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
The value describes `out[0]` holds the first output term (index 1).

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `out` or `work` is shorter than `a` (invalid input), or a value does not fit i128. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
a := make([]big.Int, 4)
for i, v := range []int64{1, 1, 1, 1} { a[i].SetInt64(v) }
out := make([]big.Int, 4)
work := make([]big.Int, 4)
err := sequences.EulerTransform(a, out, work)
for i := range out { fmt.Print(out[i].String(), " ") }
fmt.Println(err)
```

```text
1 2 3 5 <nil>
```

**Method:** It builds the output with a sum over divisors and an exact division.

### `InverseEulerTransform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `func InverseEulerTransform(b, out, work []big.Int) error`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `[]big.Int` | none | input terms; N is their count | each term is i128 |
| `out` | `[]big.Int` | none | output terms | length >= N |
| `work` | `[]big.Int` | none | scratch buffer | length >= N |

`b`: the input terms, indexed from 1. `out`: a buffer at least as long as `b`. `work`: a scratch buffer at least as long as `b`.

**Result:** No scalar result. The first N entries of out hold signed i128 terms. Unit: none.
The value describes `out[0]` holds the first recovered term (index 1).

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `out` or `work` is shorter than `b` (invalid input), or a value does not fit i128. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
a := make([]big.Int, 4)
for i, v := range []int64{1, 2, 3, 5} { a[i].SetInt64(v) }
out := make([]big.Int, 4)
work := make([]big.Int, 4)
err := sequences.InverseEulerTransform(a, out, work)
for i := range out { fmt.Print(out[i].String(), " ") }
fmt.Println(err)
```

```text
1 1 1 1 <nil>
```

**Method:** It solves for each term in turn with exact arithmetic.

### `BerlekampMassey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `func BerlekampMassey(seq []uint64, p uint64, out, work []uint64) (int, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `[]uint64` | none | input terms; N is their count | each term < p |
| `p` | `uint64` | none | prime modulus | prime, 2 to 2^64 - 1 |
| `out` | `[]uint64` | none | output coefficients | length >= N |
| `work` | `[]uint64` | none | scratch buffer | length >= 2*N + 2 |

`seq`: the terms, each from 0 up to below `p`. `p`: a prime from 2 to 2^64 - 1. `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 2 times the length of `seq`, plus 2.

**Result:** int: order L; out holds L coefficients, each below p. Unit: none.
The value describes The length L of the rule. The first L places of `out` hold its coefficients.

**Errors:** `ErrInvalidInput`: `p` is not prime, a term is `p` or more, or a buffer is too short (invalid input). Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
seq := []uint64{0, 1, 1, 2, 3, 5}
out := make([]uint64, len(seq))
work := make([]uint64, 2*len(seq)+2)
order, err := sequences.BerlekampMassey(seq, 101, out, work)
fmt.Println(order, out[:order], err)
```

```text
2 [1 1] <nil>
```

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `GuessLinearRecurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `func GuessLinearRecurrence(seq, out []big.Int, work []uint64) (*int, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `[]big.Int` | none | input terms; N is their count | each term is i128 |
| `out` | `[]big.Int` | none | output coefficients | length >= N |
| `work` | `[]uint64` | none | scratch buffer | length >= 5*N + 2 |

`seq`: the terms (i128). `out`: a buffer with at least as many places as `seq`. `work`: a scratch buffer of at least 5 times the length of `seq`, plus 2.

**Result:** *int: order L, or nil when no rule passes the check; out holds L signed i128 coefficients. Unit: none.
The value describes a matching order when it finds a rule of length L with 2 times L at most the length of `seq`. The first L places of `out` hold the coefficients. It gives no match when no such rule exists.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `out` or `work` is too short (invalid input), or a step of the check does not fit i128. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
seq := make([]big.Int, 6)
for i, v := range []int64{0, 1, 1, 2, 3, 5} { seq[i].SetInt64(v) }
out := make([]big.Int, len(seq))
work := make([]uint64, 5*len(seq)+2)
order, err := sequences.GuessLinearRecurrence(seq, out, work)
fmt.Println(*order, out[0].String(), out[1].String(), err)
```

```text
2 1 1 <nil>
```

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `LinearRecurrenceNth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `func LinearRecurrenceNth(coeffs, init []big.Int, n uint64, work []big.Int) (*big.Int, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]big.Int` | none | coefficients; L is their count | L >= 1; each term is i128 |
| `init` | `[]big.Int` | none | first L terms, starting at index zero | length = L; each term is i128 |
| `n` | `uint64` | none | term index, starting at zero | 0 to 2^64 - 1; takes n steps |
| `work` | `[]big.Int` | none | scratch buffer | length >= L |

`coeffs`: the coefficients, at least 1, with the one for the previous term first. `init`: the first terms, as many as `coeffs`. `n`: the index, from 0. `work`: a scratch buffer at least as long as `coeffs`. It takes n steps, so a very large n is slow.

**Result:** *big.Int: the signed i128 term at index n. Unit: none.
The value describes The exact term a(n) as an i128.

**Errors:** `ErrInvalidInput`; `ErrOverflow`: `coeffs` is empty, `init` has another length, `work` is too short, or a step does not fit i128. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
coeffs := make([]big.Int, 2)
coeffs[0].SetInt64(1)
coeffs[1].SetInt64(1)
init := make([]big.Int, 2)
init[1].SetInt64(1)
work := make([]big.Int, 2)
value, err := sequences.LinearRecurrenceNth(coeffs, init, 20, work)
fmt.Println(value, err)
```

```text
6765 <nil>
```

**Method:** It runs the rule n times with checked arithmetic.

### `LinearRecurrenceNthMod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `func LinearRecurrenceNthMod(coeffs, init []uint64, n, p uint64, work []uint64) (uint64, error)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]uint64` | none | coefficients; L is their count | L >= 1; each term < p |
| `init` | `[]uint64` | none | first L terms, starting at index zero | length = L; each term < p |
| `n` | `uint64` | none | term index, starting at zero | 0 to 2^64 - 1 |
| `p` | `uint64` | none | modulus; may be composite | 2 to 2^64 - 1 |
| `work` | `[]uint64` | none | scratch buffer | length >= 4*L |

`coeffs`: the coefficients, each below `p`. `init`: the first terms, each below `p`, as many as `coeffs`. `n`: the index, from 0. `p`: the modulus, 2 or more. `work`: a scratch buffer of at least 4 times the length of `coeffs`.

**Result:** uint64: the term modulo p, from zero to p-1. Unit: none.
The value describes The term a(n) modulo `p`.

**Errors:** `ErrInvalidInput`: `p` is less than 2, `coeffs` is empty or has a value of `p` or more, `init` has another length or a value of `p` or more, or `work` is too short. Correct the named argument or buffer. For overflow, use smaller inputs.

**Example:**

```go
work := make([]uint64, 8)
value, err := sequences.LinearRecurrenceNthMod([]uint64{1, 1}, []uint64{0, 1}, 20, 101, work)
fmt.Println(value, err)
```

```text
99 <nil>
```

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

## Errors

A returned `error` is `nil` on success. Some functions return a value directly and have no error result.
Use `errors.Is(err, sequences.ErrInvalidInput)`, `errors.Is(err, sequences.ErrOverflow)`,
or `errors.Is(err, sequences.ErrNoValue)` to test the kind, including wrapped errors.
Use `errors.As` to read the detail, as the quick start shows.

| Sentinel | Detail type | Fields |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` |
| `ErrOverflow` | `*OverflowError` | `Reason` |
| `ErrNoValue` | `*NoValueError` | `Reason` |

The message forms are `invalid input {name}: {reason}`, `overflow: {reason}`, and `no value: {reason}`.
Braces stand for the actual field text. A nil membership or guess result means no match. It is a successful absence.

## Number types

`Uint[T]` is the output constraint. Choose `sequences.U64` or `sequences.U128`.
`U64` is a defined uint64 type from zero to 2^64 - 1.
`U128` has two uint64 fields: `Hi` is the high word and `Lo` is the low word.
Its value is `Hi * 2^64 + Lo`, from zero to 2^128 - 1.
Both types have `FromU128` (conversion with a success flag) and `ToU128` (exact widening).
Generic functions take a type argument, such as `Factorial[sequences.U128](10)`.
Signed i128 values use `big.Int` from `math/big`, restricted to -2^127 through 2^127 - 1.
Initialize entries with `SetInt64` or `SetString`. Copy a nonzero `big.Int` with `Set`.
A pointer result such as `*uint64` holds an index; `nil` means no match.
Buffer lengths and recurrence orders use `int`. `Version` is the package version.
Go may allocate memory, including for `math/big`. These APIs still have bounded integer ranges.

No function uses floating point. There is no single-precision or double-precision variant.

## Accuracy

Every successful result is exact. The largest error in a successful comparison is zero.
The tests compare integer results for equality with values computed from the definitions.
Independent exact calculations and sympy supply reference values where available.
The tests also check identities, inverse pairs, membership and boundary errors.
Products and partial sums have range checks. An intermediate step can overflow before
cancellation, even when the final mathematical result would fit.

## Release notes

### Unreleased

The language pages now give plain words for each function.
The Go module has no release as of 2026-12-13.
See the [full release notes](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sequences/issues).

## Technical notes

This pure Go port covers all 38 Rust functions and follows their checked arithmetic steps.
The module path is `ricemath.com/sequences`; the package name is `sequences`.
The version follows the Rust crate. A future release tag has the form `go/vX.Y.Z`.
Version v0 makes no stability promise.
See the [port and validation guide](https://github.com/ricemath/ricemath-sequences/blob/main/docs/go.md) for build checks and executable examples.
The tests replay generated fixtures and compare exact values and typed errors.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
