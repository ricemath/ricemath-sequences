# sequences, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sequences.svg)](https://pkg.go.dev/ricemath.com/sequences)

**Languages:** [Rust](https://github.com/ricemath/ricemath-sequences/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sequences/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sequences/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sequences/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-sequences/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sequences/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sequences/blob/main/docs/pages/under-construction.md#vb)

This library works with whole numbers and with lists of whole numbers. It gives exact answers. It never rounds, and it never gives a wrong number by accident. If an answer is too big for the number type that you chose, the library tells you so.

Say that you want to know how many ways exist to pick 5 players from a team of 12. Or you want to know if a large number is prime. Or you want the 50th number of a famous list. This library answers these questions, and many like them.

Students, teachers, programmers and puzzle fans use it. Anyone who needs exact counting numbers can use it.

Example: `binomial(12, 5)` gives 792. This is the number of ways to pick 5 players from 12.

**Words to know**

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

This page is for the Go package `sequences` (module `ricemath.com/sequences`). The package has 38 functions. It uses only the Go standard library.

## Install

Use Go 1.24 or newer. The package needs no cgo and no other module. It builds on Linux, macOS and Windows, and on 64-bit and 32-bit processors.

The Go package is not released yet. The command `go get` does not work for it yet. Build it from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences/go
go test ./...
```

To use the package in your own program, point your module at the checkout. Replace the path with the real path of your clone:

```sh
go mod init example
go mod edit -require=ricemath.com/sequences@v0.0.0
go mod edit -replace=ricemath.com/sequences=/path/to/ricemath-sequences/go
```

Import the package in your code with the line `import sequences "ricemath.com/sequences"`.

## Quick start

A program that gets a result:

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

A program that shows an error. The number F(186) fits `U128`, but `Lucas(185)` does not:

```go
package main

import (
	"errors"
	"fmt"

	sequences "ricemath.com/sequences"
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

Each name in the table links to its section.

| Function | What it does |
|---|---|
| [`Fibonacci`](#fibonacci) | Tells you the n-th Fibonacci number. |
| [`Lucas`](#lucas) | Tells you the n-th Lucas number. |
| [`FibonacciInto`](#fibonacciinto) | Fills a list with the first Fibonacci numbers. |
| [`FibonacciIndex`](#fibonacciindex) | Tells you if a number is a Fibonacci number, and which one. |
| [`Binomial`](#binomial) | Tells you how many ways exist to pick k things from n things when the order does not matter. |
| [`Catalan`](#catalan) | Tells you the n-th Catalan number. |
| [`Bell`](#bell) | Tells you how many ways exist to split a set of n things into groups. |
| [`Stirling2`](#stirling2) | Tells you how many ways exist to split n things into exactly k non-empty groups. |
| [`Stirling1`](#stirling1) | Tells you how many ways exist to seat n people at k round tables. |
| [`Factorial`](#factorial) | Tells you the product of all whole numbers from 1 up to n. |
| [`DoubleFactorial`](#doublefactorial) | Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. |
| [`Subfactorial`](#subfactorial) | Tells you how many ways exist to put n things in a new order so that none stays in its old place. |
| [`Polygonal`](#polygonal) | Tells you the n-th number of a polygon family. |
| [`Pyramidal`](#pyramidal) | Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. |
| [`PolygonalIndex`](#polygonalindex) | Tells you if a number is a polygon number for a given number of sides, and which one. |
| [`PartitionsInto`](#partitionsinto) | Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. |
| [`DistinctPartitionsInto`](#distinctpartitionsinto) | Fills a list with the number of ways to write each whole number as a sum of different whole numbers. |
| [`IsPrime`](#isprime) | Tells you if a number is prime. |
| [`NextPrime`](#nextprime) | Tells you the first prime above a number. |
| [`PrevPrime`](#prevprime) | Tells you the last prime below a number. |
| [`PrimesInto`](#primesinto) | Fills a list with the first primes in order. |
| [`NthPrime`](#nthprime) | Tells you the n-th prime. |
| [`Totient`](#totient) | Tells you how many numbers from 1 to n share no factor with n. |
| [`Mobius`](#mobius) | Tells you 0 if a square divides n. |
| [`DivisorCount`](#divisorcount) | Tells you how many numbers divide n with no remainder. |
| [`Omega`](#omega) | Tells you how many different primes divide n. |
| [`BigOmega`](#bigomega) | Tells you how many prime factors n has when you count repeats. |
| [`DivisorSigma`](#divisorsigma) | Tells you the sum of the k-th powers of all divisors of n. |
| [`BinomialTransform`](#binomialtransform) | Turns one list of numbers into another with binomial weights. |
| [`InverseBinomialTransform`](#inversebinomialtransform) | Undoes the binomial transform. |
| [`MobiusTransform`](#mobiustransform) | Turns a list into a new list by a signed sum over the divisors of each place. |
| [`InverseMobiusTransform`](#inversemobiustransform) | Turns a list into a new list by adding the terms at the divisors of each place. |
| [`EulerTransform`](#eulertransform) | Turns a list of counts into the list of counts of the whole. |
| [`InverseEulerTransform`](#inverseeulertransform) | Undoes the Euler transform. |
| [`BerlekampMassey`](#berlekampmassey) | Finds the shortest rule that makes a list of remainders. |
| [`GuessLinearRecurrence`](#guesslinearrecurrence) | Guesses a rule with whole-number coefficients that makes a list of whole numbers. |
| [`LinearRecurrenceNth`](#linearrecurrencenth) | Tells you the n-th term of a sequence that follows a rule on its earlier terms. |
| [`LinearRecurrenceNthMod`](#linearrecurrencenthmod) | Tells you the remainder of the n-th term of a sequence that follows a rule. |

Each section below shows the Go call, the inputs, the result, the errors, an example and the method. A function with a type argument `T` needs `sequences.U64` or `sequences.U128`, for example `sequences.Factorial[sequences.U64](10)`.

**Fibonacci and Lucas numbers**

### `Fibonacci`

**In plain words:** Tells you the n-th Fibonacci number. Each of these numbers is the sum of the two before it. Use it for growth patterns such as rabbit counts or spirals.

**Call:** `func Fibonacci[T Uint[T]](n uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (index) | Index of the term. F(0) is 0 and F(1) is 1. | 0 up. Fits `U64` up to 93 and `U128` up to 186. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. F(n).

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
v, err := sequences.Fibonacci[sequences.U64](10)
fmt.Println(v, err)
```

```text
55 <nil>
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `Lucas`

**In plain words:** Tells you the n-th Lucas number. These numbers follow the same adding rule as the Fibonacci numbers, but they start with 2 and 1. Use it when a problem names the Lucas numbers.

**Call:** `func Lucas[T Uint[T]](n uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (index) | Index of the term. L(0) is 2 and L(1) is 1. | 0 up. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. L(n).

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
v, err := sequences.Lucas[sequences.U64](10)
fmt.Println(v, err)
```

```text
123 <nil>
```

**Method:** It adds the two previous terms, step by step, with checked arithmetic.

### `FibonacciInto`

**In plain words:** Fills a list with the first Fibonacci numbers. Use it when you need many of them at once.

**Call:** `func FibonacciInto[T Uint[T]](out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none (count) | Buffer that you give. Its length is the number of terms. | At most 94 terms for `U64`, 187 for `U128`. May be empty. |

**Result:** `error`. On success `out[i]` holds F(i).

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
out := make([]sequences.U64, 8)
err := sequences.FibonacciInto(out)
fmt.Println(out, err)
```

```text
[0 1 1 2 3 5 8 13] <nil>
```

**Method:** It adds the two previous terms along the buffer.

### `FibonacciIndex`

**In plain words:** Tells you if a number is a Fibonacci number, and which one. Use it to test a number from a list.

**Call:** `func FibonacciIndex(x U128) *uint32`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `sequences.U128` | none (value) | The number to test. | 0 up to 2^128 - 1. |

**Result:** `*uint32`. Unit: none. A pointer to the index n when x is F(n), and `nil` otherwise.

**Errors:** None. This function gives no error value.

**Example:**

```go
idx := sequences.FibonacciIndex(sequences.U128{Lo: 55})
fmt.Println(*idx)
fmt.Println(sequences.FibonacciIndex(sequences.U128{Lo: 56}) == nil)
```

```text
10
true
```

**Method:** It walks up the Fibonacci numbers until it reaches or passes x.

**Counting numbers**

### `Binomial`

**In plain words:** Tells you how many ways exist to pick k things from n things when the order does not matter. Use it for teams, cards and lottery odds.

**Call:** `func Binomial[T Uint[T]](n, k uint64) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none (count) | Number of things. | 0 up to 2^64 - 1. |
| `k` | `uint64` | none (count) | Number to pick. If k is more than n, the result is 0. | 0 up to 2^64 - 1. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. C(n, k).

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
v, err := sequences.Binomial[sequences.U64](12, 5)
fmt.Println(v, err)
```

```text
792 <nil>
```

**Method:** It multiplies and divides in exact steps. Each step stays at or below the result.

### `Catalan`

**In plain words:** Tells you the n-th Catalan number. It counts, for example, the ways to place n pairs of brackets correctly. Use it for such nesting problems.

**Call:** `func Catalan[T Uint[T]](n uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (count) | Size or index. | 0 up. Above 1000 it always overflows. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. Catalan number C(n).

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
v, err := sequences.Catalan[sequences.U64](10)
fmt.Println(v, err)
```

```text
16796 <nil>
```

**Method:** It builds each term from the term before it with an exact division.

### `Bell`

**In plain words:** Tells you how many ways exist to split a set of n things into groups. The order of the groups does not matter. Use it to count ways to sort things into piles.

**Call:** `func Bell[T Uint[T]](n uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (count) | Size or index. | 0 up. From 64 up it always overflows `U64`. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. Bell number B(n).

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
v, err := sequences.Bell[sequences.U64](10)
fmt.Println(v, err)
```

```text
115975 <nil>
```

**Method:** It builds a triangle of sums, row by row, and reads the last entry.

### `Stirling2`

**In plain words:** Tells you how many ways exist to split n things into exactly k non-empty groups. Use it when the number of groups is fixed.

**Call:** `func Stirling2[T Uint[T]](n, k uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (count) | Number of things. | 0 to 65535. |
| `k` | `uint32` | none (count) | Number of groups. If k is more than n, the result is 0. | 0 up. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. S(n, k), the Stirling number of the second kind.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `n` is more than 65535. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.Stirling2[sequences.U64](5, 2)
fmt.Println(v, err)
```

```text
15 <nil>
```

**Method:** It updates a narrow band of values with an exact sum for each group.

### `Stirling1`

**In plain words:** Tells you how many ways exist to seat n people at k round tables. Only the order around each table counts. Use it for such cycle counts.

**Call:** `func Stirling1[T Uint[T]](n, k uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (count) | Number of things. | 0 to 65535. |
| `k` | `uint32` | none (count) | Number of cycles. If k is more than n, the result is 0. | 0 up. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. c(n, k), the unsigned Stirling number of the first kind.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `n` is more than 65535. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.Stirling1[sequences.U64](5, 2)
fmt.Println(v, err)
```

```text
50 <nil>
```

**Method:** It updates a narrow band of values with an exact sum for each cycle.

**Factorials and figurate numbers**

### `Factorial`

**In plain words:** Tells you the product of all whole numbers from 1 up to n. Use it to count the orders in which n different things can stand in a row.

**Call:** `func Factorial[T Uint[T]](n uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (count) | The number. | 0 up. 20! is the last that fits `U64`. 34! is the last that fits `U128`. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. n!.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
v, err := sequences.Factorial[sequences.U64](10)
fmt.Println(v, err)
```

```text
3628800 <nil>
```

**Method:** It multiplies the numbers from 2 up to n with checked arithmetic.

### `DoubleFactorial`

**In plain words:** Tells you the product of n, n-2, n-4 and so on, down to 1 or 2. Use it when a formula asks for n!!.

**Call:** `func DoubleFactorial[T Uint[T]](n uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (count) | The number. | 0 up. 0!! is 1. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. n!!.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
v, err := sequences.DoubleFactorial[sequences.U64](9)
fmt.Println(v, err)
```

```text
945 <nil>
```

**Method:** It multiplies every second number with checked arithmetic.

### `Subfactorial`

**In plain words:** Tells you how many ways exist to put n things in a new order so that none stays in its old place. Use it for gift-swap puzzles.

**Call:** `func Subfactorial[T Uint[T]](n uint32) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (count) | The number. | 0 up to 4294967295. !0 is 1. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. !n, the number of derangements.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
v, err := sequences.Subfactorial[sequences.U64](5)
fmt.Println(v, err)
```

```text
44 <nil>
```

**Method:** It uses the rule that !n is n times !(n-1), plus or minus 1.

### `Polygonal`

**In plain words:** Tells you the n-th number of a polygon family. A square family gives 1, 4, 9, 16. Use it to count dots in a polygon pattern.

**Call:** `func Polygonal[T Uint[T]](s uint32, n uint64) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32` | none (count) | Number of sides. | 3 up to 4294967295. |
| `n` | `uint64` | none (count) | Index. | 0 up to 2^64 - 1. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. The n-th s-gonal number.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `s` is less than 3. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.Polygonal[sequences.U64](5, 10)
fmt.Println(v, err)
```

```text
145 <nil>
```

**Method:** It uses the closed formula for the sum of an arithmetic series.

### `Pyramidal`

**In plain words:** Tells you how many dots stand in a pyramid with n layers when each layer is a polygon. Use it to count stacked balls.

**Call:** `func Pyramidal[T Uint[T]](s uint32, n uint64) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32` | none (count) | Number of sides. | 3 up to 4294967295. |
| `n` | `uint64` | none (count) | Number of layers. Zero layers give 0. | 0 up to 2^64 - 1. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. The s-gonal pyramidal number: the sum of the first n s-gonal numbers.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `s` is less than 3. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.Pyramidal[sequences.U64](3, 4)
fmt.Println(v, err)
```

```text
20 <nil>
```

**Method:** It sums the polygon layers with an exact formula.

### `PolygonalIndex`

**In plain words:** Tells you if a number is a polygon number for a given number of sides, and which one. Use it to test if a dot pattern can form a polygon.

**Call:** `func PolygonalIndex(s uint32, x uint64) (*uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `uint32` | none (count) | Number of sides. | 3 up to 4294967295. |
| `x` | `uint64` | none (value) | The number to test. | 0 up to 2^64 - 1. |

**Result:** `(*uint64, error)`. A pointer to the index n when x is the n-th s-gonal number, and `nil` otherwise.

**Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `s` is less than 3. Correct the argument that `Name` gives.

**Example:**

```go
idx, err := sequences.PolygonalIndex(5, 35)
fmt.Println(*idx, err)
```

```text
5 <nil>
```

**Method:** It solves the polygon formula for n and checks the answer.

**Partition numbers**

### `PartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of smaller whole numbers. The order does not matter. Use it to see how fast these counts grow.

**Call:** `func PartitionsInto[T Uint[T]](out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none (count) | Buffer that you give. Its length is the number of terms. | At most 417 terms for `U64`, 1459 for `U128`. May be empty. |

**Result:** `error`. On success `out[n]` holds p(n), the number of partitions of n.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
out := make([]sequences.U64, 10)
err := sequences.PartitionsInto(out)
fmt.Println(out, err)
```

```text
[1 1 2 3 5 7 11 15 22 30] <nil>
```

**Method:** It adds each part size in turn, with exact sums.

### `DistinctPartitionsInto`

**In plain words:** Fills a list with the number of ways to write each whole number as a sum of different whole numbers. Each part may appear only once. Use it to count such sums.

**Call:** `func DistinctPartitionsInto[T Uint[T]](out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]T` | none (count) | Buffer that you give. Its length is the number of terms. | At most 792 terms for `U64`, 2822 for `U128`. May be empty. |

**Result:** `error`. On success `out[n]` holds q(n), the number of partitions of n into different parts.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.

**Example:**

```go
out := make([]sequences.U64, 10)
err := sequences.DistinctPartitionsInto(out)
fmt.Println(out, err)
```

```text
[1 1 1 2 2 3 4 5 6 8] <nil>
```

**Method:** It adds each part size in turn, in reverse order, with exact sums.

**Prime numbers**

### `IsPrime`

**In plain words:** Tells you if a number is prime. Use it to test one number quickly.

**Call:** `func IsPrime(n uint64) bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none (value) | The number to test. | 0 up to 2^64 - 1. |

**Result:** `bool`. `true` when n is prime.

**Errors:** None. This function gives no error value.

**Example:**

```go
fmt.Println(sequences.IsPrime(97), sequences.IsPrime(91))
```

```text
true false
```

**Method:** It uses a fixed test that is correct for every `u64`.

### `NextPrime`

**In plain words:** Tells you the first prime above a number. Use it to pick a prime size for a table.

**Call:** `func NextPrime(n uint64) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none (value) | The start number. The answer is above n, also when n is prime. | 0 up to 2^64 - 1. |

**Result:** `(uint64, error)`. Unit: none. The smallest prime above n.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): No prime above n fits `uint64`. The largest `uint64` prime is 18446744073709551557.

**Example:**

```go
p, err := sequences.NextPrime(100)
fmt.Println(p, err)
```

```text
101 <nil>
```

**Method:** It tests n+1, n+2 and so on until it finds a prime.

### `PrevPrime`

**In plain words:** Tells you the last prime below a number. Use it to find a prime just under a limit.

**Call:** `func PrevPrime(n uint64) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none (value) | The start number. | 3 up to 2^64 - 1. |

**Result:** `(uint64, error)`. Unit: none. The largest prime below n.

**Errors:**

- `ErrNoValue` (`*NoValueError`, field `Reason`): `n` is 2 or less, because no prime exists below 2. Pass 3 or more.

**Example:**

```go
p, err := sequences.PrevPrime(100)
fmt.Println(p, err)
```

```text
97 <nil>
```

**Method:** It tests n-1, n-2 and so on down until it finds a prime.

### `PrimesInto`

**In plain words:** Fills a list with the first primes in order. Use it to get a table of small primes.

**Call:** `func PrimesInto(out []uint64)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | `[]uint64` | none (count) | Buffer that you give. Its length is the number of primes. | Any length. It limits the count, not the size, of the primes. |

**Result:** No value. `out[i]` holds the (i+1)-th prime, so `out[0]` is 2.

**Errors:** None. This function gives no error value.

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

**Call:** `func NthPrime(n uint32) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | none (index) | The place of the prime, counted from 1. | 1 up to 4294967295. |

**Result:** `(uint64, error)`. Unit: none. The n-th prime.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The n-th prime does not fit `uint64`.
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `n` is 0. Correct the argument that `Name` gives.

**Example:**

```go
p, err := sequences.NthPrime(10)
fmt.Println(p, err)
```

```text
29 <nil>
```

**Method:** It walks the primes in order and counts them.

**Divisors and multiplicative functions**

### `Totient`

**In plain words:** Tells you how many numbers from 1 to n share no factor with n. Use it in number theory and in some codes.

**Call:** `func Totient(n uint64) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** `(uint64, error)`. Unit: none. Euler's totient of n.

**Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `n` is 0. Pass 1 or more. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.Totient(36)
fmt.Println(v, err)
```

```text
12 <nil>
```

**Method:** It splits n into prime factors and applies the product formula.

### `Mobius`

**In plain words:** Tells you 0 if a square divides n. Otherwise it tells you 1 or -1, by the parity of the number of prime factors. Use it to sieve and to invert sums over divisors.

**Call:** `func Mobius(n uint64) (int8, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** `(int8, error)`. Unit: none. The Moebius value: -1, 0 or 1.

**Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `n` is 0. Pass 1 or more. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.Mobius(30)
fmt.Println(v, err)
```

```text
-1 <nil>
```

**Method:** It splits n into prime factors and looks at their powers.

### `DivisorCount`

**In plain words:** Tells you how many numbers divide n with no remainder. Use it to find numbers with many divisors.

**Call:** `func DivisorCount(n uint64) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** `(uint64, error)`. Unit: none. The number of divisors of n.

**Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `n` is 0. Pass 1 or more. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.DivisorCount(12)
fmt.Println(v, err)
```

```text
6 <nil>
```

**Method:** It splits n into prime factors and multiplies the powers plus 1.

### `Omega`

**In plain words:** Tells you how many different primes divide n. Use it to see how composite a number is.

**Call:** `func Omega(n uint64) (uint32, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** `(uint32, error)`. Unit: none. The number of different prime factors of n.

**Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `n` is 0. Pass 1 or more. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.Omega(60)
fmt.Println(v, err)
```

```text
3 <nil>
```

**Method:** It splits n into prime factors and counts them once each.

### `BigOmega`

**In plain words:** Tells you how many prime factors n has when you count repeats. For 12 the answer is 3 (2, 2 and 3).

**Call:** `func BigOmega(n uint64) (uint32, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** `(uint32, error)`. Unit: none. The number of prime factors of n, with repeats.

**Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `n` is 0. Pass 1 or more. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.BigOmega(60)
fmt.Println(v, err)
```

```text
4 <nil>
```

**Method:** It splits n into prime factors and adds the powers.

### `DivisorSigma`

**In plain words:** Tells you the sum of the k-th powers of all divisors of n. With k = 1 it is the plain sum of the divisors. Use it to find perfect numbers.

**Call:** `func DivisorSigma[T Uint[T]](k uint32, n uint64) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint32` | none (count) | The power. | 0 up to 4294967295. |
| `n` | `uint64` | none (count) | The number. | 1 up to 2^64 - 1. |

**Result:** `(T, error)`. `T` is `sequences.U64` or `sequences.U128`; you choose it with the type argument. Unit: none. The sum of d to the power k over all divisors d of n.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): The exact answer does not fit `T`. Use `sequences.U128`, or a smaller input.
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `n` is 0. Correct the argument that `Name` gives.

**Example:**

```go
v, err := sequences.DivisorSigma[sequences.U64](1, 12)
fmt.Println(v, err)
```

```text
28 <nil>
```

**Method:** It splits n into prime factors and multiplies the sum for each prime.

**Transforms of sequences**

### `BinomialTransform`

**In plain words:** Turns one list of numbers into another with binomial weights. Use it to move between two common ways to describe a sequence.

**Call:** `func BinomialTransform(a, out []big.Int) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none (value) | The input terms, counted from index 0. | At most 128 terms. Each term in -2^127 to 2^127 - 1. |
| `out` | `[]big.Int` | none (value) | Buffer that you give. | At least as long as `a`. |

**Result:** `error`. On success `out` holds the binomial transform of a.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `a` has more than 128 terms, or `out` is shorter than `a`. Correct the argument that `Name` gives.

**Example:**

```go
a := make([]big.Int, 4)
a[0].SetInt64(1)
a[1].SetInt64(1)
a[2].SetInt64(1)
a[3].SetInt64(1)
out := make([]big.Int, len(a))
err := sequences.BinomialTransform(a, out)
for i := range out {
	fmt.Print(out[i].String(), " ")
}
fmt.Println()
fmt.Println(err)
```

```text
1 2 4 8 
<nil>
```

**Method:** It sums each term with its binomial weight, with checked arithmetic.

### `InverseBinomialTransform`

**In plain words:** Undoes the binomial transform. It turns the transformed list back into the first list.

**Call:** `func InverseBinomialTransform(a, out []big.Int) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none (value) | The input terms, counted from index 0. | At most 128 terms. Each term in -2^127 to 2^127 - 1. |
| `out` | `[]big.Int` | none (value) | Buffer that you give. | At least as long as `a`. |

**Result:** `error`. On success `out` holds the input terms of a binomial transform, back again.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `a` has more than 128 terms, or `out` is shorter than `a`. Correct the argument that `Name` gives.

**Example:**

```go
a := make([]big.Int, 4)
a[0].SetInt64(1)
a[1].SetInt64(2)
a[2].SetInt64(4)
a[3].SetInt64(8)
out := make([]big.Int, len(a))
err := sequences.InverseBinomialTransform(a, out)
for i := range out {
	fmt.Print(out[i].String(), " ")
}
fmt.Println()
fmt.Println(err)
```

```text
1 1 1 1 
<nil>
```

**Method:** It sums each term with its binomial weight and an alternating sign.

### `MobiusTransform`

**In plain words:** Turns a list into a new list by a signed sum over the divisors of each place. Use it to undo a sum over divisors.

**Call:** `func MobiusTransform(a, out []big.Int) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none (value) | The input terms, counted from index 1. | Each term in -2^127 to 2^127 - 1. |
| `out` | `[]big.Int` | none (value) | Buffer that you give. | At least as long as `a`. |

**Result:** `error`. On success `out` holds the Moebius transform of a. Index 1 is `a[0]`.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `out` is shorter than `a`. Correct the argument that `Name` gives.

**Example:**

```go
a := make([]big.Int, 6)
a[0].SetInt64(1)
a[1].SetInt64(2)
a[2].SetInt64(3)
a[3].SetInt64(4)
a[4].SetInt64(5)
a[5].SetInt64(6)
out := make([]big.Int, len(a))
err := sequences.MobiusTransform(a, out)
for i := range out {
	fmt.Print(out[i].String(), " ")
}
fmt.Println()
fmt.Println(err)
```

```text
1 1 2 2 4 2 
<nil>
```

**Method:** It sums each term with the Moebius value of the quotient.

### `InverseMobiusTransform`

**In plain words:** Turns a list into a new list by adding the terms at the divisors of each place. It undoes the Moebius transform.

**Call:** `func InverseMobiusTransform(a, out []big.Int) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none (value) | The input terms, counted from index 1. | Each term in -2^127 to 2^127 - 1. |
| `out` | `[]big.Int` | none (value) | Buffer that you give. | At least as long as `a`. |

**Result:** `error`. On success `out` holds the sums of a over the divisors. Index 1 is `a[0]`.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `out` is shorter than `a`. Correct the argument that `Name` gives.

**Example:**

```go
a := make([]big.Int, 6)
a[0].SetInt64(1)
a[1].SetInt64(-1)
a[2].SetInt64(-1)
a[3].SetInt64(0)
a[4].SetInt64(-1)
a[5].SetInt64(1)
out := make([]big.Int, len(a))
err := sequences.InverseMobiusTransform(a, out)
for i := range out {
	fmt.Print(out[i].String(), " ")
}
fmt.Println()
fmt.Println(err)
```

```text
1 0 0 0 0 0 
<nil>
```

**Method:** It adds the terms at every divisor of each place.

### `EulerTransform`

**In plain words:** Turns a list of counts into the list of counts of the whole. Say a[k] kinds of parts of size k exist. The result tells you how many ways exist to build each total.

**Call:** `func EulerTransform(a, out, work []big.Int) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `[]big.Int` | none (value) | The input terms, counted from index 1. | Each term in -2^127 to 2^127 - 1. |
| `out` | `[]big.Int` | none (value) | Buffer that you give. | At least as long as `a`. |
| `work` | `[]big.Int` | none (value) | Scratch buffer. | At least as long as `a`. |

**Result:** `error`. On success `out` holds the Euler transform of a, from index 1.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `out` or `work` is shorter than `a`. Correct the argument that `Name` gives.

**Example:**

```go
a := make([]big.Int, 6)
a[0].SetInt64(1)
a[1].SetInt64(1)
a[2].SetInt64(1)
a[3].SetInt64(1)
a[4].SetInt64(1)
a[5].SetInt64(1)
out := make([]big.Int, len(a))
work := make([]big.Int, len(a))
err := sequences.EulerTransform(a, out, work)
for i := range out {
	fmt.Print(out[i].String(), " ")
}
fmt.Println()
fmt.Println(err)
```

```text
1 2 3 5 7 11 
<nil>
```

**Method:** It builds the output with a sum over divisors and an exact division.

### `InverseEulerTransform`

**In plain words:** Undoes the Euler transform. It turns the counts of the whole back into the counts of each part size.

**Call:** `func InverseEulerTransform(b, out, work []big.Int) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `[]big.Int` | none (value) | The input terms, counted from index 1. | Each term in -2^127 to 2^127 - 1. |
| `out` | `[]big.Int` | none (value) | Buffer that you give. | At least as long as `b`. |
| `work` | `[]big.Int` | none (value) | Scratch buffer. | At least as long as `b`. |

**Result:** `error`. On success `out` holds the terms that an Euler transform turned into b, from index 1.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `out` or `work` is shorter than `b`. Correct the argument that `Name` gives.

**Example:**

```go
b := make([]big.Int, 6)
b[0].SetInt64(1)
b[1].SetInt64(2)
b[2].SetInt64(3)
b[3].SetInt64(5)
b[4].SetInt64(7)
b[5].SetInt64(11)
out := make([]big.Int, len(b))
work := make([]big.Int, len(b))
err := sequences.InverseEulerTransform(b, out, work)
for i := range out {
	fmt.Print(out[i].String(), " ")
}
fmt.Println()
fmt.Println(err)
```

```text
1 1 1 1 1 1 
<nil>
```

**Method:** It solves for each term in turn with exact arithmetic.

**Recurrences**

### `BerlekampMassey`

**In plain words:** Finds the shortest rule that makes a list of remainders. Use it when you see a list and want the rule behind it.

**Call:** `func BerlekampMassey(seq []uint64, p uint64, out, work []uint64) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `[]uint64` | none (value) | The terms. | Each below `p`. |
| `p` | `uint64` | none (count) | The prime modulus. | A prime, 2 up to 2^64 - 1. |
| `out` | `[]uint64` | none (value) | Buffer for the coefficients. | At least as long as `seq`. |
| `work` | `[]uint64` | none (value) | Scratch buffer. | At least 2 times the length of `seq`, plus 2. |

**Result:** `(int, error)`. The length L of the shortest rule. The first L places of `out` hold its coefficients.

**Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `p` is not prime, a term is `p` or more, or a buffer is too short. Correct the argument that `Name` gives.

**Example:**

```go
seq := []uint64{1, 1, 2, 3, 5, 8, 13, 21}
out := make([]uint64, len(seq))
work := make([]uint64, 2*len(seq)+2)
order, err := sequences.BerlekampMassey(seq, 1000000007, out, work)
fmt.Println(order, out[:order], err)
```

```text
2 [1 1] <nil>
```

**Method:** It uses the Berlekamp-Massey method over the field of remainders modulo `p`.

### `GuessLinearRecurrence`

**In plain words:** Guesses a rule with whole-number coefficients that makes a list of whole numbers. Use it to find the rule behind a list.

**Call:** `func GuessLinearRecurrence(seq, out []big.Int, work []uint64) (*int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seq` | `[]big.Int` | none (value) | The terms. | Each term in -2^127 to 2^127 - 1. |
| `out` | `[]big.Int` | none (value) | Buffer for the coefficients. | At least as long as `seq`. |
| `work` | `[]uint64` | none (value) | Scratch buffer. | At least 5 times the length of `seq`, plus 2. |

**Result:** `(*int, error)`. A pointer to the length L of the rule, or `nil` when no rule with 2 times L at most the length of `seq` exists. The first L places of `out` hold the coefficients.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `out` or `work` is too short. Correct the argument that `Name` gives.

**Example:**

```go
seq := make([]big.Int, 8)
seq[0].SetInt64(1)
seq[1].SetInt64(1)
seq[2].SetInt64(2)
seq[3].SetInt64(3)
seq[4].SetInt64(5)
seq[5].SetInt64(8)
seq[6].SetInt64(13)
seq[7].SetInt64(21)
out := make([]big.Int, len(seq))
work := make([]uint64, 5*len(seq)+2)
order, err := sequences.GuessLinearRecurrence(seq, out, work)
fmt.Println(*order, err)
for i := 0; i < *order; i++ {
	fmt.Print(out[i].String(), " ")
}
fmt.Println()
```

```text
2 <nil>
1 1 
```

**Method:** It runs Berlekamp-Massey for two primes, lifts the result, and checks it exactly.

### `LinearRecurrenceNth`

**In plain words:** Tells you the n-th term of a sequence that follows a rule on its earlier terms. Use it to get one exact term without a list.

**Call:** `func LinearRecurrenceNth(coeffs, init []big.Int, n uint64, work []big.Int) (*big.Int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]big.Int` | none (value) | The coefficients, the one for the previous term first. | At least 1. Each in -2^127 to 2^127 - 1. |
| `init` | `[]big.Int` | none (value) | The first terms. | As many as `coeffs`. |
| `n` | `uint64` | none (index) | The index of the term, from 0. | 0 up to 2^64 - 1. It takes n steps, so a very large n is slow. |
| `work` | `[]big.Int` | none (value) | Scratch buffer. | At least as long as `coeffs`. |

**Result:** `(*big.Int, error)`. Unit: none. The exact term a(n), in -2^127 to 2^127 - 1.

**Errors:**

- `ErrOverflow` (`*OverflowError`, field `Reason`): A value, or a checked step, does not fit `i128` (-2^127 to 2^127 - 1).
- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `coeffs` is empty, `init` has another length, or `work` is too short. Correct the argument that `Name` gives.

**Example:**

```go
coeffs := make([]big.Int, 2)
coeffs[0].SetInt64(1)
coeffs[1].SetInt64(1)
init := make([]big.Int, 2)
init[0].SetInt64(0)
init[1].SetInt64(1)
work := make([]big.Int, 2)
v, err := sequences.LinearRecurrenceNth(coeffs, init, 10, work)
fmt.Println(v, err)
```

```text
55 <nil>
```

**Method:** It runs the rule n times with checked arithmetic.

### `LinearRecurrenceNthMod`

**In plain words:** Tells you the remainder of the n-th term of a sequence that follows a rule. It is fast also for a very large n.

**Call:** `func LinearRecurrenceNthMod(coeffs, init []uint64, n, p uint64, work []uint64) (uint64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `[]uint64` | none (value) | The coefficients. | At least 1. Each below `p`. |
| `init` | `[]uint64` | none (value) | The first terms. | As many as `coeffs`. Each below `p`. |
| `n` | `uint64` | none (index) | The index of the term, from 0. | 0 up to 2^64 - 1. |
| `p` | `uint64` | none (count) | The modulus. | 2 up to 2^64 - 1. |
| `work` | `[]uint64` | none (value) | Scratch buffer. | At least 4 times the length of `coeffs`. |

**Result:** `(uint64, error)`. Unit: none. The term a(n) modulo p.

**Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, fields `Name` and `Reason`): `p` is less than 2, `coeffs` is empty, a value is `p` or more, `init` has another length, or `work` is too short. Correct the argument that `Name` gives.

**Example:**

```go
coeffs := []uint64{1, 1}
init := []uint64{0, 1}
work := make([]uint64, 8)
v, err := sequences.LinearRecurrenceNthMod(coeffs, init, 1000, 1000000007, work)
fmt.Println(v, err)
```

```text
517691607 <nil>
```

**Method:** It uses Fiduccia's method: it raises x to the power n in modular polynomial arithmetic.

## Errors

A function that can fail gives an `error` as its last result. The value `nil` means success. Three kinds of error exist:

| Kind | Test with `errors.Is` | Detail type for `errors.As` | Fields | Text |
|---|---|---|---|---|
| Invalid input | `sequences.ErrInvalidInput` | `*sequences.InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| Overflow | `sequences.ErrOverflow` | `*sequences.OverflowError` | `Reason` | `overflow: {reason}` |
| No value | `sequences.ErrNoValue` | `*sequences.NoValueError` | `Reason` | `no value: {reason}` |

Use `errors.Is` to find the kind. It also works on an error that you wrapped with `fmt.Errorf` and `%w`. Use `errors.As` to read the fields. The package never gives a wrong value: an answer that does not fit is an error. A failed call that writes into a buffer can leave some of the buffer changed. Do not use the buffer after an error.

## Number types

- **`sequences.U64`:** an unsigned 64-bit whole number, 0 to 2^64 - 1. It is a defined type with the base type `uint64`.
- **`sequences.U128`:** an unsigned 128-bit whole number, 0 to 2^128 - 1. It has two fields, `Hi` and `Lo`. The value is `Hi * 2^64 + Lo`.
- **`T`:** the type argument of a generic function. You choose `sequences.U64` or `sequences.U128`. A result that does not fit `T` is an overflow error.
- **`uint32`, `uint64`, `int8`, `int` and `bool`:** the plain Go types for small arguments and results. `int` is the length of a buffer or the length of a rule.
- **`big.Int` (from `math/big`):** a signed whole number. The library limits it to -2^127 to 2^127 - 1. Start each element with `SetInt64` or `SetString`. Copy a value with `Set`, not with `=`.
- **Pointers:** a result such as `*uint32` is `nil` when no answer exists. Test it with `== nil` before you read it.
- **Buffers:** you make the slice and the function fills it. Use separate slices for input, output and scratch space.

## Accuracy

All results are exact whole numbers. The library does not use floating-point numbers, so it never rounds. The tests compare each function with a table of reference values. A separate program made this table from the definitions of the sequences. The tests compare every value digit by digit. The largest error is 0. Any difference fails a test. Other tests check rules that must hold, such as: an inverse transform undoes its transform.

## Release notes

Newest first. Only changes that a Go user can see are listed.

- **Unreleased:** each page now has a plain-language section for every function.
- **Version 0.1.1:** the first Go version. It is in this repository and not in a package registry. It has Fibonacci and Lucas numbers, counting numbers, factorials, polygonal and pyramidal numbers, partition numbers, prime functions, divisor functions, the transforms and their inverses, and the four recurrence functions.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sequences/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-sequences/issues).

## Technical notes

This part is for people who work on the package.

- The package is a pure Go port of the Rust crate. It has no cgo and no module dependency. It builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x. These builds only compile; they do not run the tests on the target.
- Go may allocate memory, also for `math/big`. The Rust no-allocation rule does not hold in Go.
- The Go tests replay the same reference table as the Rust tests. They check typed errors, and they check that the examples on this page print the shown text. The test `TestDocsFunctionExamples` runs each example block of this page and compares its output with the text block after it.
- To run all checks from the repository root, run `tools/gate.sh`. To run only the Go tests, run `cd go && go test -race -count=1 ./...`.
- More detail is in [docs/go.md](https://github.com/ricemath/ricemath-sequences/blob/main/docs/go.md) and [go/INSTALL.md](https://github.com/ricemath/ricemath-sequences/blob/main/go/INSTALL.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sequences/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
