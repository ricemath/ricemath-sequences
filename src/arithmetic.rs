//! The multiplicative functions of number theory for u64: Euler's totient, the Moebius function, the number and the sums of divisors, and the numbers of prime factors.
//!
//! Status: planned. Row `MULTIPLICATIVE-FUNCTIONS` writes this module and its test file `tests/arithmetic.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! OEIS references (A-numbers only; no OEIS data is used): A000010 (totient), A008683 (Moebius), A000005 (number of divisors), A000203 (sum of divisors, k = 1), A001221 (omega), A001222 (big omega).
//!
//! Functions to write (keep each signature exactly; `Error` is `crate::Error`, `Uint` is
//! `crate::Uint`; the spec file holds the definition, the citations and the routes):
//!
//! ```text
//! pub fn totient(n: u64) -> Result<u64, Error>
//! pub fn mobius(n: u64) -> Result<i8, Error>
//! pub fn divisor_count(n: u64) -> Result<u64, Error>
//! pub fn divisor_sigma<T: Uint>(k: u32, n: u64) -> Result<T, Error>
//! pub fn omega(n: u64) -> Result<u32, Error>
//! pub fn big_omega(n: u64) -> Result<u32, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/arithmetic.yaml` | `totient`, `mobius`, `divisor_count`, `divisor_sigma`, `omega`, `big_omega` | `values.tsv` |
//!
//! Input rules and results:
//! Every function refuses `n = 0`: `crate::error::invalid("n", ...)`. For `n = 1` the empty
//! factorization gives `totient` 1, `mobius` 1, `divisor_count` 1, `divisor_sigma` 1, `omega` 0
//! and `big_omega` 0.
//! `divisor_sigma` gives `sum over d | n of d^k` (k = 0 is the divisor count); above `T` it is
//! `Error::Overflow`.
//!
//! Method (keep it: the fixture rows and the overflow rules were made for it):
//!
//! ```text
//! Factor n once with the seed helper `crate::arith::factor(n, &mut f)`
//! (`f: crate::arith::Factors`, ascending primes with exponents; it returns the count). Then:
//! totient = product of p^(e-1) (p - 1); mobius = 0 if some e > 1, else (-1)^(count);
//! divisor_count = product of (e + 1) (far below u64::MAX);
//! divisor_sigma = product over p of (1 + p^k + p^2k + ... + p^ek), each term and each partial
//! sum and product checked in u128 (every intermediate is at most the result), then `fit`;
//! omega = count; big_omega = sum of e.
//! ```
