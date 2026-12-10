// Package sequences calculates named integer sequences with exact arithmetic
// and checked overflow. It is a port of the Rust crate ricemath-sequences.
//
// The package is pure Go and uses only the standard library. It needs no cgo
// and no other module.
//
// # Functions
//
// The package covers Fibonacci and Lucas numbers, combinatorial and figurate
// numbers, factorials, partitions, primes, multiplicative functions, sequence
// transforms, Berlekamp-Massey, linear recurrence terms, and recurrence
// guessing. Values are dimensionless exact integers.
//
// # Types
//
// Generic functions use [Uint] as the output constraint. Choose [U64] or
// [U128]. Signed 128-bit values use [math/big.Int]. A nil pointer result means
// that no index matches or that no recurrence is guessed.
//
// # Errors
//
// Every result is exact. A result that does not fit its type is an error, not
// a wrong value. Use [errors.Is] with [ErrInvalidInput], [ErrOverflow] or
// [ErrNoValue] to classify an error. Use [errors.As] with [InvalidInputError],
// [OverflowError] or [NoValueError] to read the detail.
//
// # Examples
//
// See the executable examples in example_test.go and the guide at
// https://github.com/ricemath/ricemath-sequences/blob/HEAD/docs/go.md.
package sequences
