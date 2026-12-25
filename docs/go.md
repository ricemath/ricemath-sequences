# Go package sequences

## Status

The pure Go port covers all 38 public Rust functions.
| Go part | Status |
|---|---|
| 1 | done |
| 2 | done |
| 3 | done |
| 4 | done |
| 5 | done |
| 6 | done |
| 7 | done |
| 8 | done |

## Use

The module path is `ricemath.com/sequences`, and the
package name is `sequences`. Use Go 1.24 or newer. The package uses only the
standard library and has no third-party module dependencies.

Install the released module (v0.1.2) with `go get ricemath.com/sequences@v0.1.2`.
To build from a complete checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-sequences
cd ricemath-sequences/go
go build ./...
go test ./...
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md) for more.

Import it as:

```go
import "ricemath.com/sequences"
```

## API

Every input and output is dimensionless: counts, indices, exact integer terms,
coefficients, and modular residues. There are no physical units.
The function comments in [go/](../go/) state domains, buffer lengths, index origins,
error check order, and checked intermediate steps.

| Rust function | Go function | Result or operation (dimensionless) |
|---|---|---|
| `fibonacci` | `Fibonacci` | Fibonacci number F(n) |
| `lucas` | `Lucas` | Lucas number L(n) |
| `fibonacci_into` | `FibonacciInto` | prefix fill of F |
| `fibonacci_index` | `FibonacciIndex` | membership of F |
| `binomial` | `Binomial` | binomial coefficient C(n, k) |
| `catalan` | `Catalan` | Catalan number |
| `bell` | `Bell` | Bell number |
| `stirling2` | `Stirling2` | Stirling number of the second kind |
| `stirling1` | `Stirling1` | Unsigned Stirling number of the first kind |
| `factorial` | `Factorial` | factorial n! |
| `double_factorial` | `DoubleFactorial` | double factorial n!! |
| `subfactorial` | `Subfactorial` | derangements (subfactorial) !n |
| `polygonal` | `Polygonal` | polygonal number |
| `pyramidal` | `Pyramidal` | pyramidal number |
| `polygonal_index` | `PolygonalIndex` | membership of the polygonal numbers |
| `partitions_into` | `PartitionsInto` | prefix of the partition numbers p(n) |
| `distinct_partitions_into` | `DistinctPartitionsInto` | prefix of q(n), partitions into distinct parts |
| `is_prime` | `IsPrime` | primality of a u64 |
| `next_prime` | `NextPrime` | next prime |
| `prev_prime` | `PrevPrime` | previous prime |
| `primes_into` | `PrimesInto` | first primes |
| `motzkin` | `Motzkin` | Motzkin number |
| `schroeder_large` | `SchroederLarge` | large Schröder number |
| `schroeder_small` | `SchroederSmall` | small Schröder number |
| `zigzag_work_len` | `ZigzagWorkLen` | entries of `work` for the next three functions |
| `zigzag` | `Zigzag` | Euler zigzag number |
| `bernoulli` | `Bernoulli` | Bernoulli number as a `Fraction` (numerator `I128`, denominator `U128`) |
| `genocchi` | `Genocchi` | Genocchi number as `I128` |
| `prime_count_work_len` | `PrimeCountWorkLen` | entries of `work` for `PrimeCount` |
| `prime_count` | `PrimeCount` | number of primes up to x |

The named numbers and the prime count are exact whole numbers with no unit. `Motzkin`,
`SchroederLarge`, `SchroederSmall` and `Zigzag` are generic over `U64` and `U128` (as `Fibonacci`).
`work` is caller memory: a slice of `U128` (`uint64` for `PrimeCount`) of the size that the
`...WorkLen` function gives. A result that does not fit gives `ErrOverflow`; a short `work` gives an
invalid-input error named `work`. `Bernoulli` and `Genocchi` work to n = 38. Example:
`Motzkin[sequences.U64](5)` gives 21. The tests `go/named_numbers_test.go` compare every index
with `tests/generated/named_numbers.tsv` and test one invalid input.
| `nth_prime` | `NthPrime` | n-th prime |
| `totient` | `Totient` | Euler's totient |
| `mobius` | `Mobius` | Moebius function |
| `divisor_count` | `DivisorCount` | number of divisors |
| `divisor_sigma` | `DivisorSigma` | divisor sum sigma_k |
| `omega` | `Omega` | number of distinct prime factors |
| `big_omega` | `BigOmega` | number of prime factors with multiplicity |
| `binomial_transform` | `BinomialTransform` | binomial transform |
| `inverse_binomial_transform` | `InverseBinomialTransform` | inverse binomial transform |
| `mobius_transform` | `MobiusTransform` | Moebius transform |
| `inverse_mobius_transform` | `InverseMobiusTransform` | inverse Moebius transform |
| `euler_transform` | `EulerTransform` | Euler transform |
| `inverse_euler_transform` | `InverseEulerTransform` | inverse Euler transform |
| `berlekamp_massey` | `BerlekampMassey` | shortest linear recurrence over GF(p) |
| `linear_recurrence_nth` | `LinearRecurrenceNth` | n-th term of a linear recurrence, exact i128 |
| `linear_recurrence_nth_mod` | `LinearRecurrenceNthMod` | n-th term of a linear recurrence mod p |
| `guess_linear_recurrence` | `GuessLinearRecurrence` | guess of an integer linear recurrence |

| Rust type or variant | Go name or representation | Meaning (dimensionless) |
|---|---|---|
| `Uint` | `Uint[T]` | Sealed unsigned output constraint; choose `U64` or `U128` |
| `u64` as generic output | `U64` | Defined `uint64` type, range 0 through 2^64 - 1 |
| `u128` | `U128` | Words `Hi`, `Lo`; value Hi * 2^64 + Lo |
| `u64`, `u32`, `i8`, `bool` | `uint64`, `uint32`, `int8`, `bool` | Scalar arguments and nongeneric results |
| `i128` | `big.Int` from `math/big` | Signed values constrained to -2^127 through 2^127 - 1 |
| `usize` | `int` | Buffer lengths and recurrence order |
| `Option<u32>`, `Option<u64>`, `Option<usize>` | `*uint32`, `*uint64`, `*int` | `nil` denotes no matching index or no guessed recurrence |
| `Result<T, Error>` | `(T, error)` | `nil` error denotes success |
| `Result<(), Error>` | `error` | Buffer functions report success with `nil` |
| `Error` | `error` | Inspect via the sentinels and concrete pointer types below |
| `Error::InvalidInput` | `ErrInvalidInput`, `*InvalidInputError` | Argument name and reason |
| `Error::Overflow` | `ErrOverflow`, `*OverflowError` | Overflow reason |
| `Error::NoValue` | `ErrNoValue`, `*NoValueError` | Missing-value reason |

`U64` and `U128` implement `FromU128` (exact conversion with a success flag) and
`ToU128` (exact widening). Generic functions require a type argument, for example
`Factorial[sequences.U64]`. Use `sequences.U128` for unsigned 128-bit output.
`Version` names the crate's shared version.

`NthPrime` takes a `uint32` index in Go; the Rust input is `u64`.
`PrimesInto` has no return value in Go. `LinearRecurrenceNth` returns `*big.Int`
and an error. Signed buffer APIs use `[]big.Int`: initialize entries with `SetInt64`
or `SetString`, and use `Set` to copy values rather than copying a nonzero `big.Int`.
Keep input, output, and work storage disjoint as the function comments require.

## Errors

Use `errors.Is(err, sequences.ErrInvalidInput)`,
`errors.Is(err, sequences.ErrOverflow)`, or
`errors.Is(err, sequences.ErrNoValue)` to classify errors, including wrapped errors.
Use `errors.As` to read the concrete detail:

| Sentinel | Detail type | Fields | Text, matching Rust `Display` |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrOverflow` | `*OverflowError` | `Reason` | `overflow: {reason}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |

Braces denote the actual field text. Check the sentinel to classify an error;
its detail text identifies the refused argument or checked arithmetic step.
The example below shows both `errors.Is` and `errors.As` for overflow.
A failed buffer operation may leave partial output, as specified by its API.

## Results

The Go functions follow the Rust algorithms and their specified checked steps,
using the same integer widths. Go represents unsigned 128-bit values with `U128`
and signed 128-bit values with `math/big.Int` plus explicit range checks.
The public sequence API uses no floating-point types; all results are exact integers.
Intermediate products and partial sums are checked where the Rust method checks them,
so cancellation does not bypass an intermediate overflow rule.
Go may allocate memory, including for `math/big`; Rust's no-allocation guarantee
is not a Go guarantee. These are bounded integer APIs, even where Go uses `big.Int`.

The Go tests replay the same generated fixture rows as the Rust tests, compare exact
results, and check typed errors. Independent identity tests cover inverse transforms,
recurrences, membership, combinatorial identities, and prime boundaries.

## Tests

Both languages replay [tests/fixtures/values.tsv](../tests/fixtures/values.tsv).
Its reference values come from the definitions in `tools/oracle/`, with independent
routes and sympy where available. `tests/fixtures/MANIFEST` records hashes of the
fixture and generator sources. No OEIS data is used. The gate verifies the manifest;
the Go tests need neither Python nor sympy to replay the table.

From the repository root, run `tools/gate.sh` for the complete project check.
The Go steps use these commands (run from the repository root unless shown otherwise):

```sh
(cd go && go build ./... && go vet ./...)
gofumpt -l go
goimports -l go
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
```

`golangci-lint` reads [go/.golangci.yml](../go/.golangci.yml) from the Go directory.
The formatter commands must print nothing. The gate skips optional lint tools when
unavailable. With no C compiler, it skips the race detector and uses `CGO_ENABLED=0`
for tests and benchmarks. It also verifies no `go.sum` or `require` dependency exists
in the library's own module (the application's local-use example above is separate).

Cross builds and the big-endian vet check are:

```sh
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

These compile checks do not execute tests on the target platforms.
To check just this page and the executable examples:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

## Example

The snippets below are the bodies of `ExampleTotient` and `Example_errors` in
[go/example_test.go](../go/example_test.go). Put each body in a function and import
`fmt`, `errors`, and `ricemath.com/sequences` as needed.
The tests check each code block and the combined output below against that file.
The other executable examples show factorials, Berlekamp–Massey, and recurrence guessing.
Integers print in exact decimal form; no floating-point rounding is involved.

```go
value, err := sequences.Totient(1)
fmt.Printf("totient: %d (error: %v)\n", value, err)
```

```go
_, err := sequences.Lucas[sequences.U128](185)
fmt.Printf("overflow: %t\n", errors.Is(err, sequences.ErrOverflow))
var detail *sequences.OverflowError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
}
```

<!-- expected output of go/example_test.go -->

```text
totient: 1 (error: <nil>)
overflow: true
reason: the term does not fit the output type
```
