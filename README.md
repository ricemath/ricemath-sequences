# ricemath-sequences

Named integer sequences in Rust with exact `u64` and `u128` results and checked overflow: Fibonacci
and Lucas numbers, binomial, Catalan, Bell and Stirling numbers, factorials and derangements,
figurate numbers, partition numbers, primes, the multiplicative functions of number theory, the
binomial, Moebius and Euler transforms, the Berlekamp-Massey algorithm over GF(p), terms of linear
recurrences, and a guess of an integer linear recurrence from the first terms of a sequence.
`no_std`, no allocation, no unsafe code, no dependency.

OEIS A-numbers are named in the docs as references only. No OEIS data is in this repository: every
test value is computed from the definition by two exact routes and checked against sympy.

## Status: release 0.1 ready for the owner

All 38 functions of release 0.1 are written. Nothing is on crates.io yet; the crate has
`publish = false` until the owner publishes (`docs/release-checklist-0.1.md`).

Every result is exact. A result that does not fit its type is `Error::Overflow`, never a wrapped
value; `u64` and `u128` give the same value wherever both can hold it.

```rust
use ricemath_sequences::{binomial, fibonacci, fibonacci_index, lucas};

assert_eq!(fibonacci::<u64>(90), Ok(2_880_067_194_370_816_120));
assert!(fibonacci::<u64>(94).is_err()); // above u64::MAX: Error::Overflow
assert_eq!(lucas::<u128>(100), Ok(792_070_839_848_372_253_127));
assert_eq!(fibonacci_index(144), Some(12));
assert_eq!(binomial::<u64>(10, 3), Ok(120));
```

## Functions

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

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
