//! Primality, the next and the previous prime, the first primes and the n-th prime, for u64.
//!
//! Status: planned. Row `PRIMES` writes this module and its test file `tests/primes.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! OEIS references (A-numbers only; no OEIS data is used): A000040 (the prime numbers).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn is_prime(n: u64) -> bool
//! pub fn next_prime(n: u64) -> Result<u64, Error>
//! pub fn prev_prime(n: u64) -> Result<u64, Error>
//! pub fn primes_into(out: &mut [u64])
//! pub fn nth_prime(n: u32) -> Result<u64, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/primes.yaml` | `is_prime`, `next_prime`, `prev_prime`, `primes_into`, `nth_prime` | `values.tsv` |
//!
//! Input rules and results:
//! `next_prime(n)` is the smallest prime above `n`; `Error::Overflow` when there is none in u64
//! (`n >= 18_446_744_073_709_551_557`, the largest prime below 2^64). `prev_prime(n)` is the
//! largest prime below `n`; `Error::NoValue` for `n <= 2`. `nth_prime(1) = 2`; `n = 0` is
//! `crate::error::invalid("n", ...)`. `primes_into(out)` fills the first `out.len()` primes.
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! is_prime:    crate::arith::is_prime (deterministic for every u64; seed helper)
//! next_prime:  test n + 1, n + 2, ... with is_prime (checked increment: past u64::MAX is
//!              Overflow); prev_prime: test n - 1, n - 2, ... down to 2
//! primes_into: 2, then the odd numbers 3, 5, 7, ... with is_prime
//! nth_prime:   the same walk, counting primes; about n ln n numbers are tested (n = 100_000
//!              tests about 650_000 odd numbers: a few seconds in a debug test build). Prime counting and the n-th prime at large n
//!              are later work (PLAN.md).
//! ```
