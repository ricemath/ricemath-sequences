# ricemath-sequences

Named integer sequences in Rust with exact `u64` and `u128` results and checked overflow: Fibonacci
and Lucas numbers, binomial, Catalan, Bell and Stirling numbers, factorials and derangements,
figurate numbers, partition numbers, primes, the multiplicative functions of number theory, the
binomial, Moebius and Euler transforms, the Berlekamp-Massey algorithm over GF(p), terms of linear
recurrences, and a guess of an integer linear recurrence from the first terms of a sequence.
`no_std`, no allocation, no unsafe code, no dependency.

OEIS A-numbers are named in the docs as references only. No OEIS data is in this repository: every
test value is computed from the definition by two exact routes and checked against sympy.

## Status: started, nothing published

The repository is seeded: the error type, the output trait `Uint`, the integer helpers, the module
`fibonacci`, the fixture of every planned function and the gate. The SkyBuild factory writes the
other modules row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every result is exact. A result that does not fit its type is `Error::Overflow`, never a wrapped
value; `u64` and `u128` give the same value wherever both can hold it.

```rust
use ricemath_sequences::{fibonacci, fibonacci_index, lucas};

assert_eq!(fibonacci::<u64>(90), Ok(2_880_067_194_370_816_120));
assert!(fibonacci::<u64>(94).is_err()); // above u64::MAX: Error::Overflow
assert_eq!(lucas::<u128>(100), Ok(792_070_839_848_372_253_127));
assert_eq!(fibonacci_index(144), Some(12));
```

## Functions

The release row fills this table (function, OEIS reference, domain, method, fixture rows).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
