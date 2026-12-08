# ricemath-sequences

Exact integer sequences, primes, sequence transforms, and Berlekamp-Massey linear recurrence analysis for engineers and scientists using Rust.
Results are dimensionless integers with checked overflow. The crate has no dependencies and allocates no memory.
Methods include counting recurrences, Miller-Rabin primality testing, and Fiduccia's method for modular recurrence terms.

A pure Go port of every function is in `go/` (package `sequences`, standard library only); see [docs/go.md](docs/go.md).
A pure-Perl port is in `perl/` (Math::RiceMath::Sequences, core runtime only); see [docs/perl.md](docs/perl.md).

## What you can compute

Each task has a guide page. See the [guide index](docs/guide/index.md) for a "Which function do I need?" map.

- [Compute Fibonacci and Lucas numbers, prefixes, and membership](docs/guide/fibonacci-and-lucas-numbers.md).
- [Count combinations, Catalan objects, set partitions, and permutations with Stirling numbers](docs/guide/binomial-catalan-bell-and-stirling-numbers.md).
- [Compute factorials, derangements, polygonal and pyramidal numbers](docs/guide/factorials-and-figurate-numbers.md).
- [Count integer partitions and partitions into distinct parts](docs/guide/integer-partition-numbers.md).
- [Test primality and find the next, previous, or nth prime](docs/guide/test-primality-and-find-primes.md).
- [Compute Euler's totient, Moebius (Möbius) function, divisors, and prime-factor counts](docs/guide/totient-mobius-and-divisor-functions.md).
- [Apply and invert binomial, Moebius, and Euler sequence transforms](docs/guide/binomial-mobius-and-euler-transforms.md).
- [Find linear recurrences with Berlekamp-Massey and compute recurrence terms](docs/guide/find-and-evaluate-linear-recurrences.md).

## Status: release 0.1 ready for the owner

All 38 functions of release 0.1 are written. Nothing is on crates.io yet; the crate has
`publish = false` until the owner publishes (`docs/release-checklist-0.1.md`).

## Install

The package is not published. For a local checkout, add this dependency to your application's `Cargo.toml`:

```toml
[dependencies]
ricemath-sequences = { path = "../ricemath-sequences" }
```

Adjust the path to your checkout. Import the crate as `ricemath_sequences`.
Compute a Fibonacci prefix and check each term through the public API:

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

The block is the body of a function returning `Result<(), Error>`.
Its executable copy is in [tests/doc_examples.rs](tests/doc_examples.rs).

## Function coverage

A `-` means that the module doc names no A-number. The A-numbers were not checked against the OEIS.
The `divisor_sigma` A-number is for `k = 1`. Fixture rows are the counts of `docs/validation-report.json`.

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

Every free function exported by [src/lib.rs](src/lib.rs) appears below.
All inputs and outputs are **dimensionless**: counts, indices, integer terms, coefficients, or modular residues; there are no physical units.
`T` is `u64` or `u128`. Fallible scalar results are wrapped in `Result<_, Error>`.
Buffer functions return `Result<(), Error>` and write into caller-owned slices.
Function-specific rules and methods are in the linked module rustdoc and [specifications](spec/).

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

[Error](src/error.rs) is a non-exhaustive enum implementing `Display` and `core::error::Error`.
Match its variants with `..` and include a fallback arm when matching the enum.

- `InvalidInput { name, reason }`: an argument is outside its domain, or a buffer is too short. Input checks run first in the documented order.
- `Overflow { reason }`: the exact result, or a documented intermediate product or partial sum, does not fit. Transforms and exact recurrences can fail even when the final mathematical result would fit.
- `NoValue { reason }`: `prev_prime(n)` has no result for n <= 2. Membership functions instead return `None`; recurrence guessing returns `Ok(None)` when it finds no supported integer recurrence.

Number-theory multiplicative functions require n > 0; polygonal functions require s >= 3.
Stirling functions require n <= 65_535. Binomial transforms accept at most 128 terms.
Transform output buffers must hold the input length. Their indexing is zero-based for binomial transforms and one-based for Moebius and Euler transforms.
Euler transforms also need a work buffer at least as long as the input.
Berlekamp-Massey requires prime p, input residues below p, output length at least N, and work length at least 2N + 2, where N is the input length.
Recurrence guessing needs output length at least N and work length at least 5N + 2; it checks the proposed coefficients against the supplied terms, not unseen future terms.
Exact recurrence evaluation needs nonempty coefficients, the same number of initial terms, and work length at least the recurrence order L.
Modular evaluation permits composite p >= 2, requires coefficients and initial terms below p, and needs work length at least 4L.
Prefix fills accept empty slices. Buffer contents after overflow are unspecified.

There is no `f32` or `f64` API and no rounding tolerance.
Generic unsigned functions accept only the sealed `Uint` types `u64` and `u128`.
Signed transforms and exact recurrences use `i128`; modular functions use `u64` residues.
Disable default features with `default-features = false` in the dependency declaration to use `no_std`.
All sequence storage and scratch space come from the caller.

## Accuracy and validation

Every successful result is exact; the checks use integer equality, not an error tolerance.
[The validation report](docs/validation-report.json) records 54 function/type entries across 38 functions: 4260 fixture replays, including 520 explicit error rows and 386 additional u64 type-overflow rows.
Route O uses exact Python definitions; route S checks those values independently by a second method during fixture generation.
Route X supplies 2596 successful sympy comparisons; repeated checks across u64 and u128 are counted separately.
Route P checks identities, inverse transforms, membership, and type agreement in Rust tests; the report does not count these checks or route S separately.
These counts describe fixture coverage, not a speed benchmark or a proof for all inputs; see [PLAN.md](PLAN.md) for routes and limits.

## Citations

[The specifications](spec/) record these citations with `read: none`; no source text was read and no page or equation locator is claimed:

- Definitions and recurrences for Fibonacci, Lucas, combinatorial, factorial, figurate, multiplicative, binomial-transform and Moebius-transform functions; locator: `missing`.
- Partition generating functions and Euler's pentagonal number theorem; Euler transform definition and recurrence; locator: `missing`.
- J. L. Massey (1969), *Shift-register synthesis and BCH decoding*, IEEE Transactions on Information Theory; locator: `missing`.
- C. M. Fiduccia (1985), *An efficient formula for linear recurrences*, SIAM Journal on Computing; locator: `missing`.
- Miller-Rabin strong probable-prime testing and the deterministic base set for 64-bit integers; locator: `missing`.
- The On-Line Encyclopedia of Integer Sequences (OEIS), CC BY-SA 4.0: A-numbers are references named from memory, unverified; locator: `missing`. No sequence data, formulas, programs, or text were read or copied.
- sympy 1.14.0, BSD-3-Clause: validation values only; recorded locator: `route X values only`. Its source was not read.

[PROVENANCE.md](PROVENANCE.md) records permitted sources and their use. No upstream code is ported.

## C library

`capi/` exposes 38 sequence functions and 3 error/version helpers through a C99 ABI.
The package is not published; build, link and call examples are in [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

`wasm/` exposes all 38 sequence functions through a JavaScript wrapper and a WebAssembly module.
The wrapper and the module form the npm package `@ricemath/sequences` (`wasm/js/`, built by
`wasm/build-npm.sh`); build instructions and a checked Node example are in [docs/wasm.md](docs/wasm.md).

- MATLAB/Octave functions over the C library: [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
## Python

`python/pyrmathsequences/` provides all 38 sequence functions through standard-library ctypes.
The PyPI package name is `pyrmathsequences` (platform wheels with the C library inside).
Setup, install and a checked example are in [docs/python.md](docs/python.md).

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE) for provenance notices.
