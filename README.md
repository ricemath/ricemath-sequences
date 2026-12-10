# ricemath-sequences

This crate calculates exact integer sequences, primes, sequence transforms and linear recurrences.
It is for engineers and scientists who use Rust.
It uses counting recurrences, Miller-Rabin primality tests, Berlekamp-Massey analysis and Fiduccia's method.

- Every successful result is exact, and overflow is checked.
- All inputs and outputs are dimensionless integers. There is no `f32` or `f64` API.
- The crate supports `no_std`.
- It does not allocate memory.
- It has no unsafe code.
- It has no dependencies.

## Install

Run this command in your project:

```sh
cargo add ricemath-sequences
```

As an alternative, add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-sequences = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

## Example

This example calculates a Fibonacci prefix and checks each term.
Import the crate as `ricemath_sequences`.

```rust
use ricemath_sequences::{Error, fibonacci, fibonacci_into};

let mut terms = [0_u64; 12];
fibonacci_into(&mut terms)?;
for (n, term) in (0_u32..).zip(terms) {
    assert_eq!(fibonacci::<u64>(n)?, term);
}
assert!(matches!(fibonacci::<u64>(94), Err(Error::Overflow { .. })));
assert!(fibonacci::<u128>(94).is_ok());
Ok::<(), Error>(())
```

The block is the body of a function that returns `Result<(), Error>`.
[tests/doc_examples.rs](tests/doc_examples.rs) contains a copy that runs as a test.

## What you can calculate

Each task has a guide page.
The [guide index](docs/guide/index.md) shows which function you need.

- [Fibonacci and Lucas numbers, prefixes and membership](docs/guide/fibonacci-and-lucas-numbers.md)
- [Combinations, Catalan objects, set partitions and Stirling numbers](docs/guide/binomial-catalan-bell-and-stirling-numbers.md)
- [Factorials, derangements, polygonal and pyramidal numbers](docs/guide/factorials-and-figurate-numbers.md)
- [Integer partitions and partitions into distinct parts](docs/guide/integer-partition-numbers.md)
- [Primality tests and the next, previous or nth prime](docs/guide/test-primality-and-find-primes.md)
- [Euler's totient, Moebius (Möbius) function, divisors and prime-factor counts](docs/guide/totient-mobius-and-divisor-functions.md)
- [Binomial, Moebius and Euler transforms and their inverses](docs/guide/binomial-mobius-and-euler-transforms.md)
- [Linear recurrences with Berlekamp-Massey, and recurrence terms](docs/guide/find-and-evaluate-linear-recurrences.md)

## Function coverage

A `-` means that the module documentation names no A-number.
The A-numbers were not checked against the OEIS.
The `divisor_sigma` A-number is for `k = 1`.
The fixture row counts come from `docs/validation-report.json`.

| Function | What it gives | OEIS | Stated domain | Fixture rows |
|---|---|---|---|---|
| `fibonacci` | Fibonacci number F(n) | A000045 | n: u32; fits u64 to n = 93, u128 to 186 | 203 |
| `lucas` | Lucas number L(n) | A000032 | n: u32; result above the type: Overflow | 203 |
| `fibonacci_into` | prefix fill of F | A000045 | `out.len()` terms; result above the type: Overflow | 10 |
| `fibonacci_index` | membership of F | A000045 | every u128 | 43 |
| `binomial` | binomial coefficient C(n, k) | A007318 | n, k: u64; result above the type: Overflow | 127 |
| `catalan` | Catalan number | A000108 | n: u32; result above the type: Overflow | 83 |
| `bell` | Bell number | A000110 | n: u32; result above the type: Overflow | 63 |
| `stirling2` | Stirling number of the second kind | A008277 | n <= 65535; result above the type: Overflow | 128 |
| `stirling1` | unsigned Stirling number of the first kind | A008275 | n <= 65535; result above the type: Overflow | 128 |
| `factorial` | factorial n! | A000142 | n: u32; result above the type: Overflow | 43 |
| `double_factorial` | double factorial n!! | A006882 | n: u32; result above the type: Overflow | 73 |
| `subfactorial` | derangements (subfactorial) !n | A000166 | n: u32; result above the type: Overflow | 43 |
| `polygonal` | polygonal number | - | s >= 3, n: u64; result above the type: Overflow | 110 |
| `pyramidal` | pyramidal number | - | s >= 3, n: u64; result above the type: Overflow | 110 |
| `polygonal_index` | membership of the polygonal numbers | - | s >= 3, x: u64 | 141 |
| `partitions_into` | prefix of the partition numbers p(n) | A000041 | fits u64 to n = 416, u128 to 1458; else Overflow | 9 |
| `distinct_partitions_into` | prefix of q(n), partitions into distinct parts | A000009 | fits u64 to n = 791, u128 to 2821; else Overflow | 9 |
| `is_prime` | primality of a u64 | A000040 | n: u64 | 215 |
| `next_prime` | next prime | A000040 | n: u64; Overflow above the largest u64 prime | 11 |
| `prev_prime` | previous prime | A000040 | n: u64; NoValue for n <= 2 | 9 |
| `primes_into` | first primes | A000040 | `out.len()` primes | 4 |
| `nth_prime` | n-th prime | A000040 | n >= 1 | 8 |
| `totient` | Euler's totient | A000010 | n >= 1 | 114 |
| `mobius` | Moebius function | A008683 | n >= 1 | 114 |
| `divisor_count` | number of divisors | A000005 | n >= 1 | 114 |
| `divisor_sigma` | divisor sum sigma_k | A000203 | n >= 1, k: u32; result above the type: Overflow | 220 |
| `omega` | number of distinct prime factors | A001221 | n >= 1 | 114 |
| `big_omega` | number of prime factors with multiplicity | A001222 | n >= 1 | 114 |
| `binomial_transform` | binomial transform | - | at most 128 terms, `out` at least as long; Overflow by the stated rule | 13 |
| `inverse_binomial_transform` | inverse binomial transform | - | at most 128 terms, `out` at least as long; Overflow by the stated rule | 13 |
| `mobius_transform` | Moebius transform | - | `out` at least as long; Overflow by the stated rule | 13 |
| `inverse_mobius_transform` | inverse Moebius transform | - | `out` at least as long; Overflow by the stated rule | 13 |
| `euler_transform` | Euler transform | - | indexes from 1; `out`, `work` at least as long; Overflow by the stated rule | 11 |
| `inverse_euler_transform` | inverse Euler transform | - | indexes from 1; `out`, `work` at least as long; Overflow by the stated rule | 10 |
| `berlekamp_massey` | shortest linear recurrence over GF(p) | - | p prime, elements < p; `out` >= len, `work` >= 2 len + 2 | 13 |
| `linear_recurrence_nth` | n-th term of a linear recurrence, exact i128 | - | `coeffs` non-empty, `init` same length L, `work` L; Overflow by the stated rule | 19 |
| `linear_recurrence_nth_mod` | n-th term of a linear recurrence mod p | - | p >= 2, `init` same length L, `work` 4 L | 13 |
| `guess_linear_recurrence` | guess of an integer linear recurrence | - | `out` >= len, `work` >= 5 len + 2; None if none found; Overflow by the stated rule | 17 |

## Function index

This table contains every free function that [src/lib.rs](src/lib.rs) exports.
All inputs and outputs are **dimensionless**. They have no physical units.
They are counts, indices, integer terms, coefficients or modular residues.
`T` is `u64` or `u128`.
A scalar function that can fail returns `Result<_, Error>`.
A buffer function returns `Result<(), Error>` and writes into slices of the caller.
The module rustdoc and the [specifications](spec/) give the rules and methods of each function.

| Function | Returns or writes (dimensionless) | Main inputs (dimensionless) | Note |
|---|---|---|---|
| `fibonacci` | Fibonacci term F(n), `T` | Index n, `u32` | Checked addition recurrence; F(0) = 0. |
| `lucas` | Lucas term L(n), `T` | Index n, `u32` | Same recurrence; L(0) = 2, L(1) = 1. |
| `fibonacci_into` | Fibonacci prefix in `out: &mut [T]` | Output length, a term count | Starts at index 0. |
| `fibonacci_index` | Smallest matching index, `Option<u32>` | Candidate term x, `u128` | `None` for nonmembers; duplicate 1 maps to index 1. |
| `binomial` | Binomial coefficient C(n,k), `T` | Counts n and k, `u64` | Returns 0 for k > n. |
| `catalan` | Catalan number C(n), `T` | Index n, `u32` | Multiplicative Catalan recurrence. |
| `bell` | Number of set partitions, `T` | Set size n, `u32` | Bell triangle. |
| `stirling2` | Partitions into k nonempty sets, `T` | Counts n and k, `u32` | Second kind; n <= 65_535. |
| `stirling1` | Permutations with k cycles, `T` | Counts n and k, `u32` | Unsigned first kind; n <= 65_535. |
| `factorial` | Factorial n!, `T` | Count n, `u32` | Empty product gives 0! = 1. |
| `double_factorial` | Double factorial n!!, `T` | Count n, `u32` | Multiplies every other integer; 0!! = 1. |
| `subfactorial` | Derangement count !n, `T` | Count n, `u32` | Permutations with no fixed points. |
| `polygonal` | Polygonal term P(s,n), `T` | Sides s, `u32`; index n, `u64` | s >= 3; triangular numbers for s = 3. |
| `pyramidal` | Sum of P(s,i) through n, `T` | Sides s, `u32`; index n, `u64` | s >= 3. |
| `polygonal_index` | Matching index, `Option<u64>` | Sides s, `u32`; candidate x, `u64` | s >= 3; `None` for nonmembers. |
| `partitions_into` | Partition counts p(n) in `out: &mut [T]` | Output length, a term count | Starts with p(0); coin-change product. |
| `distinct_partitions_into` | Distinct-part counts q(n) in `out: &mut [T]` | Output length, a term count | Each part occurs at most once. |
| `is_prime` | Primality, `bool` | Candidate n, `u64` | Deterministic Miller-Rabin test for u64. |
| `next_prime` | Smallest prime strictly above n, `u64` | Lower bound n, `u64` | `Overflow` if no larger prime fits. |
| `prev_prime` | Largest prime strictly below n, `u64` | Upper bound n, `u64` | `NoValue` for n <= 2. |
| `primes_into` | First primes in `out: &mut [u64]` | Output length, a prime count | Starts with 2. |
| `nth_prime` | nth prime, `u64` | One-based index n, `u64` | n >= 1; walks candidate integers. |
| `totient` | Euler totient phi(n), `u64` | Positive integer n, `u64` | Counts integers coprime to n. |
| `mobius` | Moebius value mu(n), `i8` | Positive integer n, `u64` | Zero for a repeated prime factor. |
| `divisor_count` | Number of positive divisors, `u64` | Positive integer n, `u64` | Product of prime exponents plus one. |
| `divisor_sigma` | Sum of kth powers of divisors, `T` | Exponent k, `u32`; positive n, `u64` | k = 0 gives the divisor count. |
| `omega` | Distinct prime-factor count, `u32` | Positive integer n, `u64` | Counts each prime once. |
| `big_omega` | Prime-factor count with multiplicity, `u32` | Positive integer n, `u64` | Sums prime exponents. |
| `binomial_transform` | Transformed terms in `out: &mut [i128]` | Terms a, `&[i128]`; output buffer | Zero-based; at most 128 terms. |
| `inverse_binomial_transform` | Recovered terms in `out: &mut [i128]` | Terms a, `&[i128]`; output buffer | Alternating signs; at most 128 terms. |
| `mobius_transform` | Transformed terms in `out: &mut [i128]` | Terms a, `&[i128]`; output buffer | One-based divisor sum weighted by mu(n/d). |
| `inverse_mobius_transform` | Recovered terms in `out: &mut [i128]` | Terms a, `&[i128]`; output buffer | One-based unweighted divisor sum. |
| `euler_transform` | Transformed terms in `out: &mut [i128]` | Terms a, `&[i128]`; output and work buffers | One-based; work has at least a.len() entries. |
| `inverse_euler_transform` | Recovered terms in `out: &mut [i128]` | Terms b, `&[i128]`; output and work buffers | One-based; work has at least b.len() entries. |
| `berlekamp_massey` | Recurrence order L, `usize`; coefficients in `out` | Residues seq, `&[u64]`; prime p, `u64`; buffers | Massey's shortest recurrence over GF(p). |
| `linear_recurrence_nth` | Exact nth term, `i128` | Coefficients and initial terms, `&[i128]`; n, `u64`; work | Steps through terms; work length at least order L. |
| `linear_recurrence_nth_mod` | nth term modulo p, `u64` | Coefficients and initial residues, `&[u64]`; n and p, `u64`; work | Fiduccia's method; work length at least 4L. |
| `guess_linear_recurrence` | Optional order, `Option<usize>`; integer coefficients in `out` | Terms seq, `&[i128]`; output and work buffers | Modular Berlekamp-Massey, Chinese remainder lift, exact check. |

## Errors and input rules

[Error](src/error.rs) is a non-exhaustive enum.
It implements `Display` and `core::error::Error`.
Use `..` when you match a variant.
Include a fallback arm when you match the enum.

- `InvalidInput { name, reason }`: an argument is outside its domain, or a buffer is too short. Input checks run first, in the documented order.
- `Overflow { reason }`: the exact result does not fit. A documented intermediate product or partial sum can also cause it. Transforms and exact recurrences can fail when the final result would fit.
- `NoValue { reason }`: `prev_prime(n)` has no result for n <= 2.

Membership functions return `None` for a nonmember.
Recurrence guessing returns `Ok(None)` when it finds no supported integer recurrence.

Input rules:

- Multiplicative number-theory functions require n > 0.
- Polygonal functions require s >= 3.
- Stirling functions require n <= 65_535.
- Binomial transforms accept at most 128 terms.
- A transform output buffer must hold the input length.
- Binomial transforms use zero-based indexes. Moebius and Euler transforms use one-based indexes.
- Euler transforms also need a work buffer at least as long as the input.
- Berlekamp-Massey requires a prime p and input residues below p. For N input terms, supply output length >= N and work length >= 2N + 2.
- Recurrence guessing needs output length >= N and work length >= 5N + 2. It checks only the terms that you supply, not future terms.
- Exact recurrence evaluation needs nonempty coefficients and the same number of initial terms. Its work length must be at least the order L.
- Modular evaluation permits a composite p >= 2. Coefficients and initial terms must be below p. The work length must be at least 4L.
- Prefix fills accept empty slices.
- Buffer contents after an overflow are unspecified.

### Number types

The crate has no `f32` or `f64` API and no rounding tolerance.
Generic unsigned functions accept only the sealed `Uint` types `u64` and `u128`.
Signed transforms and exact recurrences use `i128`.
Modular functions use `u64` residues.
You supply all sequence storage and work space.

## Accuracy and validation

Every successful result is exact.
The checks use integer equality, not an error tolerance.
[The validation report](docs/validation-report.json) records 54 function and type entries across 38 functions.
It has 4260 fixture replays.
These include 520 explicit error rows and 386 additional u64 type-overflow rows.

- Route O uses exact Python definitions.
- Route S checks those values by a second, independent method when the fixtures are made.
- Route X supplies 2596 successful sympy comparisons. Checks for `u64` and `u128` count separately.
- Route P checks identities, inverse transforms, membership and type agreement in Rust tests.

The report does not count route P or route S separately.
These counts describe fixture coverage.
They are not a speed benchmark or a proof for all inputs.
[PLAN.md](PLAN.md) gives the routes and limits.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (`pyrmathsequences`).
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C (C99, 38 functions and 3 error or version helpers).
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript (`@ricemath/sequences`).
Status: complete, not yet published.
Install it with `npm install @ricemath/sequences`.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `sequences`, standard library only).
Status: complete, not yet published.
Install it with `go get ricemath.com/sequences@latest`.
Documentation: https://pkg.go.dev/ricemath.com/sequences
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl (`Math::RiceMath::Sequences`, core runtime only).
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel (Office add-in).
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in).
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

[The specifications](spec/) record these citations with `read: none`.
No source text was read, and no page or equation locator is claimed.

- Definitions and recurrences for Fibonacci, Lucas, combinatorial, factorial, figurate, multiplicative, binomial-transform and Moebius-transform functions; locator: `missing`.
- Partition generating functions and Euler's pentagonal number theorem; Euler transform definition and recurrence; locator: `missing`.
- J. L. Massey (1969), *Shift-register synthesis and BCH decoding*, IEEE Transactions on Information Theory; locator: `missing`.
- C. M. Fiduccia (1985), *An efficient formula for linear recurrences*, SIAM Journal on Computing; locator: `missing`.
- Miller-Rabin strong probable-prime testing and the deterministic base set for 64-bit integers; locator: `missing`.
- The On-Line Encyclopedia of Integer Sequences (OEIS), CC BY-SA 4.0: A-numbers are references named from memory, unverified; locator: `missing`. No sequence data, formulas, programs, or text were read or copied.
- sympy 1.14.0, BSD-3-Clause: validation values only; recorded locator: `route X values only`. Its source was not read.

[PROVENANCE.md](PROVENANCE.md) records the permitted sources and their use.
No upstream code is ported.

The licence is **MIT OR Apache-2.0**, as [Cargo.toml](Cargo.toml) declares.
See [NOTICE](NOTICE) for the provenance notices.
